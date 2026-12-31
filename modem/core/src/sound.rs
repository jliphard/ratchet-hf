//! Sounding: a fixed sequence of known frames sent one way, and the reading
//! of a recording of it.
//!
//! A session needs two stations. A sounding needs one station and any
//! receiver that can record: because the receiving end knows what was sent,
//! it can say for each packet whether it would have got through at once,
//! after extra code bits, or after a repeat, and so what each way of
//! repeating would have delivered over that path at that moment.
//!
//! The sequence is an identification, six packets, and an identification
//! again. Each packet goes out as four transmissions, exactly as a session
//! would send them:
//!
//! - `First`: the packet's first transmission, 125 symbols.
//! - `Top1` and `Top2`: the two top-ups incremental redundancy would send
//!   next, 31 and 62 symbols of further code bits.
//! - `Again`: the whole packet once more, as Chase combining arranges a
//!   repeat. Alone, it is also the second try of discard-and-resend.
//!
//! The header of a sounding transmission carries 3 in the two bits that name
//! the way of repeating. A station that is not reading a sounding takes no
//! such header for a packet, so nothing answers.

use crate::fec::{crc8_bits, encode, send_order, viterbi, TAIL};
use crate::frame::{self, Kind, Mode, CONTROL_INFO};
use crate::ofdm::{payload_bits, Ofdm, HDR_INFO, HDR_SYMS, NSYM_FULL, OFFSET_LEAD, SYM};
use crate::rng::Rng;
use crate::sync::{chirp, Detector, CHIRP_LEN, DETECT};
use crate::FS;

/// The speed levels sounded, slowest first, in the order they are sent. The
/// two slowest were added after the first soundings over the ionosphere, where
/// headers were read and no packet at level 2 could be: a weak path has to be
/// able to show a decode.
pub const LEVELS: [usize; 6] = [0, 1, 2, 4, 7, 9];
/// The number each packet carries in its header. Levels 2, 4, 7 and 9 keep
/// the numbers they had when they were the only four, so a reader from before
/// reads those four from a sounding of today and passes over the others, and
/// today's reader reads a recording from before.
const NUMBERS: [u32; 6] = [4, 5, 0, 1, 2, 3];
/// Silence between transmissions, in samples: room to unkey and key again.
pub const GAP: usize = 6 * FS / 10;
/// What the header's two mode bits say in a sounding transmission.
pub const MODE_BITS: u32 = 3;
/// What a session spends between transmissions that a sounding does not: two
/// pauses and an acknowledgement. Counted when working out rates.
pub const TURNAROUND: usize = 2 * crate::link::GAP as usize + crate::ack::ACK_LEN;

/// The four transmissions of each packet.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Part {
    First = 0,
    Top1 = 1,
    Top2 = 2,
    Again = 3,
}

pub const PARTS: [Part; 4] = [Part::First, Part::Top1, Part::Top2, Part::Again];

impl Part {
    /// Symbols in this transmission.
    pub fn nsym(self, level: usize) -> usize {
        match self {
            Part::First | Part::Again => NSYM_FULL,
            Part::Top1 => frame::nsym_for(Mode::Ir, 1, level),
            Part::Top2 => frame::nsym_for(Mode::Ir, 2, level),
        }
    }
    /// Where in the packet's send order its bits begin.
    fn first_bit(self, level: usize) -> usize {
        match self {
            Part::First | Part::Again => 0,
            Part::Top1 => frame::start_for(Mode::Ir, 1, level),
            Part::Top2 => frame::start_for(Mode::Ir, 2, level),
        }
    }
    /// Which arrangement of bits on cells it uses: a repeat uses the second.
    fn arrangement(self) -> usize {
        (self == Part::Again) as usize
    }
    /// Samples on the air, preamble included.
    pub fn samples(self, level: usize) -> usize {
        CHIRP_LEN + self.nsym(level) * SYM
    }
}

/// The user bytes of the packet sounded at `level`: the same at every station.
pub fn payload(level: usize) -> Vec<u8> {
    let mut r = Rng::new(0x5EED_50D0 + level as u64);
    (0..frame::capacity(level)).map(|_| r.next_u64() as u8).collect()
}

/// The 24 header bits of a sounding transmission: level, the packet's place
/// in the sequence, which of its transmissions this is, and the sounding mark.
fn header_bits(slot: usize, part: Part) -> Vec<u8> {
    let v: u32 = ((LEVELS[slot] as u32) << 12) | (NUMBERS[slot] << 6) | ((part as u32) << 3) | MODE_BITS;
    let mut bits: Vec<u8> = (0..16).map(|i| ((v >> (15 - i)) & 1) as u8).collect();
    let c = crc8_bits(&bits);
    bits.extend((0..8).map(|i| (c >> (7 - i)) & 1));
    bits
}

/// Reads 24 header bits as a sounding header: the packet's place and the part.
fn parse_header(bits: &[u8]) -> Option<(usize, Part)> {
    let c = bits[16..].iter().fold(0u8, |a, &b| (a << 1) | b);
    if bits.len() != HDR_INFO || crc8_bits(&bits[..16]) != c {
        return None;
    }
    let v = bits[..16].iter().fold(0u32, |a, &b| (a << 1) | b as u32);
    let (level, number, part) = ((v >> 12) as usize, (v >> 6) & 63, ((v >> 3) & 7) as usize);
    let slot = LEVELS.iter().position(|l| *l == level)?;
    (v & 3 == MODE_BITS && v & 4 == 0 && NUMBERS[slot] == number && part < PARTS.len()).then(|| (slot, PARTS[part]))
}

/// One transmission of the sequence.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Item {
    Id,
    Data(usize, Part),
}

/// The sequence: each transmission and the sample at which its preamble begins.
pub fn sequence() -> Vec<(Item, usize, usize)> {
    let mut out = Vec::new();
    let mut at = 0;
    let mut add = |item: Item, len: usize| {
        out.push((item, at, len));
        at += len + GAP;
    };
    let id = CHIRP_LEN + HDR_SYMS * SYM;
    add(Item::Id, id);
    for slot in 0..LEVELS.len() {
        for part in PARTS {
            add(Item::Data(slot, part), part.samples(LEVELS[slot]));
        }
    }
    add(Item::Id, id);
    out
}

/// Samples from the first of the sequence to its last.
pub fn length() -> usize {
    sequence().last().map(|&(_, at, len)| at + len).unwrap_or(0)
}

/// A packet as the sender holds it: coded bits and the order they go out in.
struct Packet {
    level: usize,
    code: Vec<u8>,
    order: Vec<u32>,
}

impl Packet {
    fn new(slot: usize) -> Packet {
        let level = LEVELS[slot];
        Packet {
            level,
            code: encode(&frame::build_info(&payload(level), 0, level, NUMBERS[slot] as u8)),
            order: send_order(frame::info_bits(level) + TAIL),
        }
    }
}

/// The whole sequence as audio, for the station `my_call`, and the span of
/// samples each transmission occupies.
pub fn transmit(my_call: &str) -> (Vec<f32>, Vec<(usize, usize)>) {
    transmit_as(my_call, false)
}

/// Whether, in a comparing sounding, this transmission goes out with the trim
/// of releases up to 0.6.0. A packet's first transmission and its repeat are
/// the same bits eleven seconds apart: one of the two gets the old trim, and
/// which one alternates from packet to packet, so that a path on its way up
/// or down favours neither. Top-ups keep today's trim.
pub fn before(slot: usize, part: Part) -> bool {
    match part {
        Part::First => slot % 2 == 1,
        Part::Again => slot % 2 == 0,
        _ => false,
    }
}

/// The sequence with the two trims side by side: see `before`. A reader needs
/// no telling to read it; it needs telling to compare.
pub fn transmit_compared(my_call: &str) -> (Vec<f32>, Vec<(usize, usize)>) {
    transmit_as(my_call, true)
}

fn transmit_as(my_call: &str, compare: bool) -> (Vec<f32>, Vec<(usize, usize)>) {
    let mut ofdm = Ofdm::new();
    let mut wave = vec![0f32; length()];
    let mut spans = Vec::new();
    for (item, at, len) in sequence() {
        let mut w = chirp(true);
        match item {
            Item::Id => {
                let code = encode(&frame::build_control(Kind::Id, "", my_call, 0));
                let order = send_order(CONTROL_INFO + TAIL);
                let bits: Vec<u8> = (0..payload_bits(HDR_SYMS, 2)).map(|i| code[order[i % order.len()] as usize]).collect();
                ofdm.trim = frame::CONTROL_TRIM;
                w.extend(ofdm.modulate(&encode(&frame::control_header_bits(Kind::Id)), &bits, HDR_SYMS, 2));
            }
            Item::Data(slot, part) => {
                let p = Packet::new(slot);
                let (nsym, bps) = (part.nsym(p.level), frame::spec(p.level).bps);
                let first = part.first_bit(p.level);
                let bits: Vec<u8> = (0..payload_bits(nsym, bps)).map(|i| p.code[p.order[(first + i) % p.order.len()] as usize]).collect();
                ofdm.arrangement = part.arrangement();
                ofdm.trim = if compare && before(slot, part) { frame::trim_before(p.level) } else { frame::trim(p.level) };
                w.extend(ofdm.modulate(&encode(&header_bits(slot, part)), &bits, nsym, bps));
                ofdm.arrangement = 0;
            }
        }
        debug_assert_eq!(w.len(), len);
        wave[at..at + len].copy_from_slice(&w);
        spans.push((at, at + len));
    }
    (wave, spans)
}

/// What was made of one transmission in a recording.
#[derive(Clone, Debug, Default)]
pub struct Heard {
    /// The preamble was found and the header read.
    pub found: bool,
    /// Signal-to-noise ratio the receiver measured, dB in 3 kHz.
    pub snr_db: f32,
    /// It was not found by its own preamble and header, but looked for where
    /// the schedule put it, and its header agreed with the one expected there.
    pub placed: bool,
    soft: Vec<f32>,
}

/// One packet of the sequence, as received.
#[derive(Clone, Debug, Default)]
pub struct Slot {
    pub level: usize,
    /// User bytes the packet carries.
    pub bytes: usize,
    pub parts: [Heard; 4],
    /// Decoded from its first transmission alone.
    pub first: bool,
    /// Decoded from the repeat alone: discard's second try.
    pub again: bool,
    /// Decoded from the first transmission and the repeat added: Chase.
    pub chase: bool,
    /// Decoded from the first transmission and one top-up, and and two.
    pub ir1: bool,
    pub ir2: bool,
}

/// What a way of repeating would have delivered over the packets sounded.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Tally {
    pub packets: usize,
    pub bytes: usize,
    /// Air time it would have used, turnarounds included, in seconds.
    pub seconds: f32,
}

impl Tally {
    pub fn bit_rate(&self) -> f32 {
        if self.seconds > 0.0 {
            8.0 * self.bytes as f32 / self.seconds
        } else {
            0.0
        }
    }
}

/// The reading of a recording.
#[derive(Clone, Debug, Default)]
pub struct Report {
    /// Call signs in the identifications heard.
    pub calls: Vec<String>,
    /// Preambles found in the recording, of any kind.
    pub preambles: usize,
    /// How far the signal sat from where it was sent, Hz; None if nothing was read.
    pub offset_hz: Option<f32>,
    /// How far the recording was moved to read it, Hz; zero if it was not.
    pub moved_hz: f32,
    /// Packets the tallies count: all of them, or the four of a sounding from
    /// before the two slowest were added.
    pub sounded: usize,
    /// Preambles that fell where the schedule has one, once the sequence was
    /// placed in the recording; zero if it could not be placed.
    pub on_schedule: usize,
    pub slots: Vec<Slot>,
    pub discard: Tally,
    pub chase: Tally,
    pub ir: Tally,
}

/// Every place in `s` where a rising preamble starts, as the live receiver
/// would find them.
pub(crate) fn preambles(s: &[f32]) -> Vec<usize> {
    const PEAK_SEARCH: usize = 48;
    let det = Detector::new(true);
    let mut out = Vec::new();
    let mut cand: Option<(usize, usize, f32)> = None;
    let mut at = 0;
    while at + CHIRP_LEN <= s.len() {
        if let Some((first, pos, _)) = cand {
            if at > first + PEAK_SEARCH {
                out.push(pos);
                cand = None;
                // Nothing else starts inside this preamble.
                at = pos + CHIRP_LEN;
                continue;
            }
        }
        let rho = det.rho(&s[at..at + CHIRP_LEN]);
        if rho > DETECT {
            match &mut cand {
                Some((_, pos, best)) if rho > *best => {
                    *pos = at;
                    *best = rho;
                }
                None => cand = Some((at, at, rho)),
                _ => {}
            }
        }
        at += 2;
    }
    if let Some((_, pos, _)) = cand {
        out.push(pos);
    }
    out
}

/// What a header at `start` (the first sample after a preamble) turned out to be.
enum Read {
    Nothing,
    Id(String),
    Data(usize, Part, Heard),
}

/// Reads the transmission whose symbols begin at `start`, as a station in a
/// session would: offset first, then header, then the rest.
fn read(ofdm: &mut Ofdm, s: &[f32], start: usize, near: Option<f32>, cfo: &mut Vec<f32>) -> Read {
    let head = HDR_SYMS * SYM;
    if start < OFFSET_LEAD || start + head + OFFSET_LEAD > s.len() {
        return Read::Nothing;
    }
    let (hz, late) = ofdm.offset(&s[start - OFFSET_LEAD..start + head + OFFSET_LEAD], near);
    let begin = start as i64 + late;
    if begin < 0 || begin as usize + head > s.len() {
        return Read::Nothing;
    }
    let begin = begin as usize;
    ofdm.cfo_hz = hz;
    ofdm.fine = true;
    let soft = ofdm.header(&s[begin..begin + head]);
    if soft.iter().all(|v| *v == 0.0) {
        return Read::Nothing;
    }
    let bits = viterbi(&soft, HDR_INFO + TAIL);
    ofdm.cfo_hz = ofdm.cfo_used();
    if let Some(frame::Frame::Control(Kind::Id)) = frame::parse_frame(&bits[..HDR_INFO]) {
        let soft = ofdm.demodulate(&s[begin..begin + head], HDR_SYMS, 2);
        let order = send_order(CONTROL_INFO + TAIL);
        let mut sum = vec![0f32; order.len()];
        for (i, v) in soft.payload.iter().enumerate() {
            sum[order[i % order.len()] as usize] += v;
        }
        let bits = viterbi(&sum, CONTROL_INFO + TAIL);
        return match frame::parse_control(&bits[..CONTROL_INFO], Kind::Id) {
            Some((_, from, _)) => {
                cfo.push(ofdm.cfo_hz);
                Read::Id(from)
            }
            None => Read::Nothing,
        };
    }
    let Some((slot, part)) = parse_header(&bits[..HDR_INFO]) else {
        return Read::Nothing;
    };
    let level = LEVELS[slot];
    let nsym = part.nsym(level);
    if begin + nsym * SYM > s.len() {
        return Read::Nothing;
    }
    ofdm.arrangement = part.arrangement();
    let soft = ofdm.demodulate(&s[begin..begin + nsym * SYM], nsym, frame::spec(level).bps);
    ofdm.arrangement = 0;
    cfo.push(ofdm.cfo_hz);
    Read::Data(slot, part, Heard { found: true, snr_db: frame::reference_snr(soft.snr_db, level), placed: false, soft: soft.payload })
}

/// Preambles of the sequence that must be found before it is placed.
const PLACE_MIN: usize = 5;
/// How far, in samples, a preamble may be from where the schedule has it.
const PLACE_REACH: usize = 80;
/// How well a header must agree with the one expected, of 1.
const AGREE: f32 = 0.35;

/// How well a header's soft bits agree with the header expected, -1 to 1.
/// Asking whether these are the 24 bits expected takes far less signal than
/// asking which 24 bits they are.
fn agreement(soft: &[f32], slot: usize, part: Part) -> f32 {
    let want = encode(&header_bits(slot, part));
    let (mut dot, mut all) = (0f32, 0f32);
    for (v, b) in soft.iter().zip(&want) {
        dot += if *b == 0 { *v } else { -*v };
        all += v.abs();
    }
    if all > 0.0 {
        dot / all
    } else {
        0.0
    }
}

/// Where the sequence sits in the recording, from the preambles found: where
/// its first sample is, and how much faster the recording's clock runs than
/// the sender's. A sounding is sent to a fixed schedule, so a handful of
/// preambles in the right pattern place all the rest.
fn place(found: &[usize]) -> Option<(f64, f64, usize)> {
    let items = sequence();
    let near = |start: i64, t: usize| -> Option<usize> {
        let want = start + t as i64;
        found.iter().copied().find(|&d| (d as i64 - want).unsigned_abs() as usize <= PLACE_REACH)
    };
    let mut best: Option<(usize, i64)> = None;
    for &d in found {
        for &(_, t, _) in &items {
            let start = d as i64 - t as i64;
            let n = items.iter().filter(|&&(_, t, _)| near(start, t).is_some()).count();
            if best.is_none_or(|(m, _)| n > m) {
                best = Some((n, start));
            }
        }
    }
    let (n, start) = best.filter(|&(n, _)| n >= PLACE_MIN)?;
    // A line through the matches: the two clocks need not agree.
    let pts: Vec<(f64, f64)> = items.iter().filter_map(|&(_, t, _)| near(start, t).map(|d| (t as f64, d as f64))).collect();
    let (mt, md) = (pts.iter().map(|p| p.0).sum::<f64>() / n as f64, pts.iter().map(|p| p.1).sum::<f64>() / n as f64);
    let var: f64 = pts.iter().map(|p| (p.0 - mt).powi(2)).sum();
    let slope = if var > 0.0 { pts.iter().map(|p| (p.0 - mt) * (p.1 - md)).sum::<f64>() / var } else { 1.0 };
    let slope = slope.clamp(1.0 - 3e-4, 1.0 + 3e-4);
    Some((md - slope * mt, slope, n))
}

/// Looks for every transmission not yet found where the schedule puts it.
/// A station in a session is in the same position: it knows when the next
/// transmission is due and what its header should say.
fn by_schedule(ofdm: &mut Ofdm, s: &[f32], found: &[usize], mut cfo: Option<f32>, report: &mut Report) {
    let Some((first, slope, n)) = place(found) else {
        return;
    };
    report.on_schedule = n;
    let det = Detector::new(true);
    let head = HDR_SYMS * SYM;
    // Where a transmission's preamble starts: the one found there, or else
    // the best fit of a preamble within reach of where it should be.
    let preamble = |t: usize| -> Option<usize> {
        let want = (first + slope * t as f64).round() as i64;
        if let Some(d) = found.iter().copied().find(|&d| (d as i64 - want).unsigned_abs() as usize <= PLACE_REACH) {
            return Some(d);
        }
        let (lo, hi) = (want - PLACE_REACH as i64, want + PLACE_REACH as i64);
        if lo < 0 || hi as usize + CHIRP_LEN > s.len() {
            return None;
        }
        (lo as usize..=hi as usize).map(|p| (p, det.rho(&s[p..p + CHIRP_LEN]))).max_by(|a, b| a.1.total_cmp(&b.1)).map(|(p, _)| p)
    };
    // Twice if the offset was not known: the first time finds it.
    for _ in 0..2 {
        let mut seen = Vec::new();
        for (item, t, _) in sequence() {
            let Some(pos) = preamble(t) else { continue };
            let start = pos + CHIRP_LEN;
            let (slot, part) = match item {
                Item::Data(slot, part) => (slot, part),
                Item::Id => {
                    if report.calls.is_empty() {
                        if let Read::Id(call) = read(ofdm, s, start, cfo, &mut seen) {
                            report.calls.push(call);
                        }
                    }
                    continue;
                }
            };
            if report.slots[slot].parts[part as usize].found {
                continue;
            }
            let level = LEVELS[slot];
            let nsym = part.nsym(level);
            if start < OFFSET_LEAD || start + nsym * SYM + OFFSET_LEAD > s.len() {
                continue;
            }
            // Two ways to line it up: measured on this transmission alone,
            // or taken from the preamble and the offset already known.
            let (hz, late) = ofdm.offset(&s[start - OFFSET_LEAD..start + head + OFFSET_LEAD], cfo);
            let mut tries = vec![(hz, (start as i64 + late) as usize)];
            if let Some(known) = cfo {
                tries.push((known, start));
            }
            let mut best: Option<(f32, f32, usize)> = None;
            for (hz, begin) in tries {
                if begin + nsym * SYM > s.len() {
                    continue;
                }
                ofdm.cfo_hz = hz;
                ofdm.fine = true;
                let agree = agreement(&ofdm.header(&s[begin..begin + head]), slot, part);
                if best.is_none_or(|(a, _, _)| agree > a) {
                    best = Some((agree, hz, begin));
                }
            }
            let Some((_, hz, begin)) = best.filter(|&(a, _, _)| a >= AGREE) else { continue };
            ofdm.cfo_hz = hz;
            ofdm.fine = true;
            ofdm.arrangement = part.arrangement();
            let soft = ofdm.demodulate(&s[begin..begin + nsym * SYM], nsym, frame::spec(level).bps);
            ofdm.arrangement = 0;
            seen.push(ofdm.cfo_hz);
            report.slots[slot].parts[part as usize] =
                Heard { found: true, snr_db: frame::reference_snr(soft.snr_db, level), placed: true, soft: soft.payload };
        }
        if cfo.is_some() || seen.is_empty() {
            break;
        }
        // Start over with the offset these agree on.
        seen.sort_by(|a, b| a.total_cmp(b));
        cfo = Some(seen[seen.len() / 2]);
        report.offset_hz = cfo;
        for slot in &mut report.slots {
            for part in &mut slot.parts {
                if part.placed {
                    *part = Heard::default();
                }
            }
        }
    }
}

/// Whether the packet in `slot` decodes from these of its transmissions added together.
fn decodes(slot: usize, parts: &[(Part, &Heard)]) -> bool {
    let level = LEVELS[slot];
    let k = frame::info_bits(level);
    let order = send_order(k + TAIL);
    let mut sum = vec![0f32; 3 * (k + TAIL)];
    let mut any = false;
    for (part, heard) in parts {
        if !heard.found {
            continue;
        }
        any = true;
        let first = part.first_bit(level);
        for (i, v) in heard.soft.iter().enumerate() {
            sum[order[(first + i) % order.len()] as usize] += v;
        }
    }
    if !any {
        return false;
    }
    let bits = viterbi(&sum, k + TAIL);
    matches!(frame::parse_info(&bits[..k], level, NUMBERS[slot] as u8), Some((0, data)) if data == payload(level))
}

/// How far a recording may be moved before it is read, Hz, in the order tried.
/// With what the reader follows by itself, that reaches about 390 Hz each way.
pub const SHIFTS: [f32; 4] = [150.0, -150.0, 300.0, -300.0];

/// How many control frames in `s` (calls, answers, identifications) can be
/// read whole: header and contents, each with its own check.
fn controls_read(s: &[f32]) -> (usize, usize) {
    let mut ofdm = Ofdm::new();
    let head = HDR_SYMS * SYM;
    let found = preambles(s);
    let mut read = 0;
    for &pos in &found {
        let start = pos + CHIRP_LEN;
        if start < OFFSET_LEAD || start + head + OFFSET_LEAD > s.len() {
            continue;
        }
        let (hz, late) = ofdm.offset(&s[start - OFFSET_LEAD..start + head + OFFSET_LEAD], None);
        let begin = start as i64 + late;
        if begin < 0 || begin as usize + head > s.len() {
            continue;
        }
        let begin = begin as usize;
        ofdm.cfo_hz = hz;
        ofdm.fine = true;
        let soft = ofdm.header(&s[begin..begin + head]);
        if soft.iter().all(|v| *v == 0.0) {
            continue;
        }
        let bits = viterbi(&soft, HDR_INFO + TAIL);
        let Some(frame::Frame::Control(kind)) = frame::parse_frame(&bits[..HDR_INFO]) else {
            continue;
        };
        ofdm.cfo_hz = ofdm.cfo_used();
        let soft = ofdm.demodulate(&s[begin..begin + head], HDR_SYMS, 2);
        let order = send_order(CONTROL_INFO + TAIL);
        let mut sum = vec![0f32; order.len()];
        for (i, v) in soft.payload.iter().enumerate() {
            sum[order[i % order.len()] as usize] += v;
        }
        let bits = viterbi(&sum, CONTROL_INFO + TAIL);
        if frame::parse_control(&bits[..CONTROL_INFO], kind).is_some() {
            read += 1;
        }
    }
    (read, found.len())
}

/// How far to move a recording, in Hz, so that it can be read: zero if it
/// reads as it is, or if it reads nowhere within reach.
///
/// A receiver can be further off frequency than a live station follows. The
/// preambles are still found then, but nothing after them makes sense. So
/// the recording is moved by each of `SHIFTS` in turn, and the first move
/// after which a control frame can be read whole is the one to use. Only a
/// whole frame counts: a header alone can pass its short check by chance,
/// and far enough off frequency the pilots line up with other pilots.
pub fn find_shift(s: &[f32]) -> f32 {
    let (read, found) = controls_read(s);
    if read > 0 || found == 0 {
        return 0.0;
    }
    let mut best = (0usize, 0f32);
    for hz in SHIFTS {
        let (read, _) = controls_read(&crate::shift::shifted(s, hz));
        if read > best.0 {
            best = (read, hz);
        }
    }
    best.1
}

/// Reads a recording of the sequence: one channel at 8 kHz. A recording too
/// far off frequency to read is moved first (see `find_shift`); the report
/// says by how much, and its offset is the recording's own.
pub fn analyse(s: &[f32]) -> Report {
    let moved = find_shift(s);
    if moved == 0.0 {
        return analyse_as_is(s);
    }
    let mut r = analyse_as_is(&crate::shift::shifted(s, moved));
    r.offset_hz = r.offset_hz.map(|hz| hz - moved);
    r.moved_hz = moved;
    r
}

fn analyse_as_is(s: &[f32]) -> Report {
    analyse_with(s, true)
}

/// `schedule`: whether to look for what was not found where the schedule puts it.
fn analyse_with(s: &[f32], schedule: bool) -> Report {
    let mut ofdm = Ofdm::new();
    let found = preambles(s);
    // Once through with nothing known about the offset, as a station hearing
    // another for the first time; then again knowing roughly where the signal
    // sits, as a station in a session does after the first exchange.
    let mut cfo = Vec::new();
    for &pos in &found {
        read(&mut ofdm, s, pos + CHIRP_LEN, None, &mut cfo);
    }
    cfo.sort_by(|a, b| a.total_cmp(b));
    let near = cfo.get(cfo.len() / 2).copied();

    let mut report = Report { preambles: found.len(), offset_hz: near, ..Report::default() };
    report.slots = LEVELS
        .iter()
        .map(|&level| Slot { level, bytes: frame::capacity(level), ..Slot::default() })
        .collect();
    let mut again = Vec::new();
    for &pos in &found {
        match read(&mut ofdm, s, pos + CHIRP_LEN, near, &mut again) {
            Read::Id(call) => {
                if !report.calls.contains(&call) {
                    report.calls.push(call);
                }
            }
            // A sequence heard twice in one recording counts once: the first time.
            Read::Data(slot, part, heard) if !report.slots[slot].parts[part as usize].found => {
                report.slots[slot].parts[part as usize] = heard;
            }
            _ => {}
        }
    }

    if schedule {
        by_schedule(&mut ofdm, s, &found, near, &mut report);
    }

    // A sounding from before levels 0 and 1 were added has none of their
    // transmissions and some of the others. One of today's over a path too
    // weak for level 2 would show the reverse.
    let heard = |slot: &Slot| slot.parts.iter().any(|p| p.found);
    let older = report.slots.iter().filter(|s| s.level < 2).all(|s| !heard(s)) && report.slots.iter().any(heard);
    report.sounded = if older { LEVELS.iter().filter(|l| **l >= 2).count() } else { LEVELS.len() };
    for (i, slot) in report.slots.iter_mut().enumerate() {
        if older && slot.level < 2 {
            continue;
        }
        let p = slot.parts.clone();
        let (f, t1, t2, a) = (&p[0], &p[1], &p[2], &p[3]);
        slot.first = decodes(i, &[(Part::First, f)]);
        slot.again = decodes(i, &[(Part::Again, a)]);
        slot.chase = slot.first || decodes(i, &[(Part::First, f), (Part::Again, a)]);
        slot.ir1 = slot.first || decodes(i, &[(Part::First, f), (Part::Top1, t1)]);
        slot.ir2 = slot.ir1 || decodes(i, &[(Part::First, f), (Part::Top1, t1), (Part::Top2, t2)]);

        let secs = |part: Part| (part.samples(slot.level) + TURNAROUND) as f32 / FS as f32;
        let full = secs(Part::First);
        // Discard and Chase: the packet, and once more if that failed.
        for (tally, got) in [(&mut report.discard, slot.first || slot.again), (&mut report.chase, slot.chase)] {
            tally.seconds += if slot.first { full } else { 2.0 * full };
            tally.packets += got as usize;
            tally.bytes += if got { slot.bytes } else { 0 };
        }
        // Incremental redundancy: the packet, then top-ups while it fails.
        report.ir.seconds += full + if slot.first { 0.0 } else { secs(Part::Top1) + if slot.ir1 { 0.0 } else { secs(Part::Top2) } };
        report.ir.packets += slot.ir2 as usize;
        report.ir.bytes += if slot.ir2 { slot.bytes } else { 0 };
    }
    report
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The sequence through a steady path at `snr`, with a second of noise either side.
    fn weak(snr: f32, seed: u64) -> Vec<f32> {
        let (wave, _) = transmit("W6AAA");
        let mut x = vec![0f32; 8000];
        x.extend(&wave);
        x.extend(vec![0f32; 8000]);
        let mut y = vec![0f32; x.len()];
        crate::channel::Watterson::new(snr, 0.0, 1.0, 50 + seed, 90 + seed).process(&x, &mut y);
        y
    }

    #[test]
    fn a_comparing_sounding_sends_both_trims_and_reads_like_any_other() {
        let (wave, spans) = transmit_compared("W6AAA");
        let (mut old, mut new) = (0, 0);
        for ((item, _, _), (b, e)) in sequence().into_iter().zip(spans) {
            let Item::Data(slot, part) = item else { continue };
            let body = &wave[b + CHIRP_LEN..e];
            let db = 10.0 * (body.iter().map(|v| v * v).sum::<f32>() / body.len() as f32 / (crate::TX_RMS * crate::TX_RMS)).log10();
            let trim = if before(slot, part) { frame::trim_before(LEVELS[slot]) } else { frame::trim(LEVELS[slot]) };
            assert!((db - trim.boost_db).abs() < 0.1, "slot {slot} {part:?}: {db} dB, wanted {}", trim.boost_db);
            if before(slot, part) { old += 1 } else { new += 1 }
        }
        // One full transmission of each packet with the old trim.
        assert_eq!((old, new), (6, 18));
        let mut x = vec![0f32; 4000];
        x.extend(&wave);
        x.extend(vec![0f32; 4000]);
        let r = analyse(&x);
        assert!(r.slots.iter().all(|s| s.first && s.again && s.ir2 && s.chase));
    }

    #[test]
    fn the_schedule_finds_what_preamble_and_header_could_not() {
        let got = |r: &Report| (r.slots.iter().map(|s| s.parts.iter().filter(|p| p.found).count()).sum::<usize>(), r.slots[0].ir2 || r.slots[0].chase);
        let (mut plain, mut placed) = ((0, 0), (0, 0));
        for seed in 0..3 {
            let y = weak(-14.5, seed);
            let (a, b) = (got(&analyse_with(&y, false)), got(&analyse_with(&y, true)));
            assert!(b.0 >= a.0 && b.1 >= a.1, "the schedule must not lose anything: {a:?} {b:?}");
            plain = (plain.0 + a.0, plain.1 + a.1 as usize);
            placed = (placed.0 + b.0, placed.1 + b.1 as usize);
        }
        // Of 72 transmissions and 3 slowest packets.
        assert!(placed.0 >= plain.0 + 15, "headers: {plain:?} {placed:?}");
        assert!(placed.1 == 3 && plain.1 < 3, "slowest packet: {plain:?} {placed:?}");
    }

    #[test]
    fn the_schedule_allows_for_a_recorder_whose_clock_runs_off() {
        // One sample in 8000 dropped: 125 parts in a million, a poor sound card.
        let y: Vec<f32> = weak(-11.0, 1).into_iter().enumerate().filter(|(i, _)| i % 8000 != 7999).map(|(_, v)| v).collect();
        let r = analyse(&y);
        assert!(r.on_schedule >= 20, "{} on the schedule", r.on_schedule);
        assert!(r.slots[0].ir2 || r.slots[0].chase);
    }

    #[test]
    fn nothing_is_placed_without_enough_preambles() {
        // Four preambles of the sequence are not enough to say where the rest are.
        let (wave, _) = transmit("W6AAA");
        let cut = sequence()[4].1;
        let mut s = vec![0f32; 4000];
        s.extend(&wave[..cut]);
        s.extend(vec![0f32; 200_000]);
        let r = analyse(&s);
        assert_eq!(r.on_schedule, 0);
        assert!(r.slots.iter().all(|s| s.parts.iter().all(|p| !p.placed)));
    }

    #[test]
    fn headers_come_back_and_ordinary_receivers_refuse_them() {
        for slot in 0..LEVELS.len() {
            for part in PARTS {
                let bits = header_bits(slot, part);
                assert_eq!(parse_header(&bits), Some((slot, part)));
                assert_eq!(frame::parse_frame(&bits), None, "a station in a session must not take this for a packet");
            }
        }
        // The four packets there were at first keep their numbers.
        for (level, number) in [(2u32, 0u32), (4, 1), (7, 2), (9, 3)] {
            let slot = LEVELS.iter().position(|l| *l == level as usize).unwrap();
            let v = header_bits(slot, Part::First)[..16].iter().fold(0u32, |a, &b| (a << 1) | b as u32);
            assert_eq!((v >> 12, (v >> 6) & 63), (level, number));
        }
        // And an ordinary header is not taken for a sounding one.
        let h = frame::Header { level: 4, pkt: 1, txn: 0, last: false, mode: Mode::Ir };
        assert_eq!(parse_header(&h.to_bits()), None);
    }

    #[test]
    fn the_sequence_takes_about_a_hundred_seconds() {
        let secs = length() as f32 / FS as f32;
        assert!((100.0..108.0).contains(&secs), "{secs} s");
        let longest = sequence().iter().map(|&(_, _, len)| len).max().unwrap();
        assert!(longest < 6 * FS, "no transmission holds the key for long");
    }

    #[test]
    fn a_clean_recording_gives_everything_back() {
        let (wave, _) = transmit("W6AAA");
        let mut s = vec![0f32; 4000];
        s.extend(&wave);
        s.extend(vec![0f32; 4000]);
        let r = analyse(&s);
        assert_eq!(r.calls, vec!["W6AAA".to_string()]);
        assert!(r.preambles >= sequence().len());
        for slot in &r.slots {
            assert!(slot.parts.iter().all(|p| p.found), "level {}", slot.level);
            assert!(slot.first && slot.again && slot.chase && slot.ir1 && slot.ir2, "level {}", slot.level);
        }
        // Nothing needed a repeat, so the three come out the same.
        assert_eq!(r.discard, r.chase);
        assert_eq!(r.discard, r.ir);
        assert_eq!(r.discard.packets, LEVELS.len());
    }

    #[test]
    fn silence_and_noise_give_nothing() {
        assert_eq!(analyse(&vec![0f32; 80_000]).discard.packets, 0);
        let mut r = Rng::new(7);
        let noise: Vec<f32> = (0..160_000).map(|_| 0.1 * r.gauss() as f32).collect();
        let rep = analyse(&noise);
        assert!(rep.calls.is_empty());
        assert_eq!((rep.discard.packets, rep.chase.packets, rep.ir.packets), (0, 0, 0));
    }
}
