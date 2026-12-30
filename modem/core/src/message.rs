//! A message sent one way as pieces, and the reading of it. Experimental.
//!
//! The sender does not know who is listening or what they hold, so it sends
//! pieces of the message (see `fountain`), each a data packet at one level,
//! with an identification before, after, and every few minutes between. Any
//! receiver, or several pooling what they heard, rebuilds the message from
//! any sufficient set of pieces.
//!
//! A piece is told from every other frame by its header: mode 3, which no
//! session uses, with the bit set that a sounding leaves clear. The header's
//! packet number is the low six bits of the piece number, so that two
//! recordings of one piece can be matched even where neither could read it.

use crate::fec::{crc8_bits, encode, send_order, viterbi, TAIL};
use crate::fountain::{Added, Id, Label, Receiver, Sender, LABEL_LEN};
use crate::frame::{self, Kind, CONTROL_INFO};
use crate::ofdm::{payload_bits, Ofdm, HDR_INFO, HDR_SYMS, NSYM_FULL, OFFSET_LEAD, SYM};
use crate::sound::{find_shift, preambles, GAP};
use crate::sync::{chirp, CHIRP_LEN};
use crate::FS;
use std::collections::BTreeMap;

/// The low three bits of a piece's header: mode 3 and the bit above it.
pub const MARK: u32 = 7;
/// The longest stretch of pieces between identifications, in samples.
pub const ID_EVERY: usize = 8 * 60 * FS;

/// Bytes of the message in each piece sent at `level`.
pub fn piece_size(level: usize) -> usize {
    frame::capacity(level) - LABEL_LEN
}

/// Samples from the start of one piece's preamble to the start of the next.
pub fn period() -> usize {
    CHIRP_LEN + NSYM_FULL * SYM + GAP
}

/// The 24 header bits of piece number `piece` sent at `level`.
pub fn header_bits(level: usize, piece: usize) -> Vec<u8> {
    let v: u32 = ((level as u32) << 12) | (((piece & 63) as u32) << 6) | MARK;
    let mut bits: Vec<u8> = (0..16).map(|i| ((v >> (15 - i)) & 1) as u8).collect();
    let c = crc8_bits(&bits);
    bits.extend((0..8).map(|i| (c >> (7 - i)) & 1));
    bits
}

/// Reads 24 header bits as a piece's: its level and the low bits of its number.
pub fn parse_header(bits: &[u8]) -> Option<(usize, u8)> {
    let c = bits[16..].iter().fold(0u8, |a, &b| (a << 1) | b);
    if bits.len() != HDR_INFO || crc8_bits(&bits[..16]) != c {
        return None;
    }
    let v = bits[..16].iter().fold(0u32, |a, &b| (a << 1) | b as u32);
    let level = (v >> 12) as usize;
    (v & 7 == MARK && (v >> 3) & 7 == 0 && level < frame::LEVELS.len()).then(|| (level, ((v >> 6) & 63) as u8))
}

/// A message ready to go out.
pub struct Plan {
    pub wave: Vec<f32>,
    /// The samples each transmission occupies, and what it is.
    pub spans: Vec<(usize, usize)>,
    pub lines: Vec<String>,
    pub id: Id,
    /// Pieces the message is cut into: the fewest that can rebuild it.
    pub k: usize,
}

fn id_frame(ofdm: &mut Ofdm, my_call: &str) -> Vec<f32> {
    let mut w = chirp(true);
    let code = encode(&frame::build_control(Kind::Id, "", my_call, 0));
    let order = send_order(CONTROL_INFO + TAIL);
    let bits: Vec<u8> = (0..payload_bits(HDR_SYMS, 2)).map(|i| code[order[i % order.len()] as usize]).collect();
    ofdm.trim = frame::CONTROL_TRIM;
    w.extend(ofdm.modulate(&encode(&frame::control_header_bits(Kind::Id)), &bits, HDR_SYMS, 2));
    w
}

/// `count` pieces of `message`, starting at piece number `from`, sent at
/// `level` by the station `my_call`. None if the message is empty or too
/// long, or the level is not one of the ordinary ones.
pub fn transmit(my_call: &str, message: &[u8], level: usize, from: usize, count: usize) -> Option<Plan> {
    if level >= frame::LEVELS.len() {
        return None;
    }
    let sender = Sender::new(message, piece_size(level))?;
    let mut ofdm = Ofdm::new();
    let (mut wave, mut spans, mut lines) = (Vec::new(), Vec::new(), Vec::new());
    let mut add = |w: Vec<f32>, line: String, wave: &mut Vec<f32>| {
        spans.push((wave.len(), wave.len() + w.len()));
        lines.push(line);
        wave.extend(w);
        wave.extend(std::iter::repeat(0.0).take(GAP));
    };
    let id_line = || format!("identification, {my_call}");
    add(id_frame(&mut ofdm, my_call), id_line(), &mut wave);
    let mut last_id = 0;
    let order = send_order(frame::info_bits(level) + TAIL);
    let bps = frame::spec(level).bps;
    for n in from..from + count {
        if wave.len() - last_id > ID_EVERY {
            last_id = wave.len();
            add(id_frame(&mut ofdm, my_call), id_line(), &mut wave);
        }
        let code = encode(&frame::build_info(&sender.piece(n), 0, level, (n & 63) as u8));
        let bits: Vec<u8> = (0..payload_bits(NSYM_FULL, bps)).map(|i| code[order[i % order.len()] as usize]).collect();
        let mut w = chirp(true);
        ofdm.trim = frame::trim(level);
        w.extend(ofdm.modulate(&encode(&header_bits(level, n)), &bits, NSYM_FULL, bps));
        add(w, format!("piece {n} of a message of {}", sender.k()), &mut wave);
    }
    add(id_frame(&mut ofdm, my_call), id_line(), &mut wave);
    wave.truncate(wave.len() - GAP);
    Some(Plan { wave, spans, lines, id: sender.id(), k: sender.k() })
}

/// A piece whose header was read and whose contents were not.
#[derive(Clone, Debug)]
pub struct Unread {
    pub level: usize,
    /// The low six bits of its number.
    pub number: u8,
    /// Where its symbols begin in the recording, in samples.
    pub at: usize,
    pub snr_db: f32,
    soft: Vec<f32>,
}

/// What one recording held.
#[derive(Clone, Debug, Default)]
pub struct Heard {
    /// Call signs read from identifications.
    pub calls: Vec<String>,
    pub preambles: usize,
    /// Pieces whose header was read.
    pub headers: usize,
    /// Pieces read whole, each with its label in front.
    pub pieces: Vec<Vec<u8>>,
    pub unread: Vec<Unread>,
    /// How far the signal sat from where it was sent, Hz.
    pub offset_hz: Option<f32>,
    /// How far the recording was moved before it could be read, Hz.
    pub moved_hz: f32,
}

enum Read {
    Nothing,
    Id(String),
    Piece(Vec<u8>),
    Unread(Unread),
}

fn decode(level: usize, number: u8, softs: &[&[f32]]) -> Option<Vec<u8>> {
    let k = frame::info_bits(level);
    let order = send_order(k + TAIL);
    let mut sum = vec![0f32; 3 * (k + TAIL)];
    for soft in softs {
        for (i, v) in soft.iter().enumerate() {
            sum[order[i % order.len()] as usize] += v;
        }
    }
    let bits = viterbi(&sum, k + TAIL);
    let (_, data) = frame::parse_info(&bits[..k], level, number)?;
    let label = Label::parse(&data)?;
    (data.len() == frame::capacity(level) && (label.piece & 63) as u8 == number).then_some(data)
}

fn read_at(ofdm: &mut Ofdm, s: &[f32], start: usize, near: Option<f32>, cfo: &mut Vec<f32>) -> Read {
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
    let Some((level, number)) = parse_header(&bits[..HDR_INFO]) else {
        return Read::Nothing;
    };
    if begin + NSYM_FULL * SYM > s.len() {
        return Read::Nothing;
    }
    ofdm.arrangement = 0;
    let soft = ofdm.demodulate(&s[begin..begin + NSYM_FULL * SYM], NSYM_FULL, frame::spec(level).bps);
    cfo.push(ofdm.cfo_hz);
    match decode(level, number, &[&soft.payload]) {
        Some(piece) => Read::Piece(piece),
        None => Read::Unread(Unread { level, number, at: begin, snr_db: frame::reference_snr(soft.snr_db, level), soft: soft.payload }),
    }
}

fn read_as_is(s: &[f32]) -> Heard {
    let mut ofdm = Ofdm::new();
    let found = preambles(s);
    // Once knowing nothing about the offset, then again knowing roughly
    // where the signal sits, as the reading of a sounding does.
    let mut cfo = Vec::new();
    for &pos in &found {
        read_at(&mut ofdm, s, pos + CHIRP_LEN, None, &mut cfo);
    }
    cfo.sort_by(|a, b| a.total_cmp(b));
    let near = cfo.get(cfo.len() / 2).copied();
    let mut heard = Heard { preambles: found.len(), offset_hz: near, ..Heard::default() };
    let mut again = Vec::new();
    for &pos in &found {
        match read_at(&mut ofdm, s, pos + CHIRP_LEN, near, &mut again) {
            Read::Id(call) => {
                if !heard.calls.contains(&call) {
                    heard.calls.push(call);
                }
            }
            Read::Piece(p) => {
                heard.headers += 1;
                heard.pieces.push(p);
            }
            Read::Unread(u) => {
                heard.headers += 1;
                heard.unread.push(u);
            }
            Read::Nothing => {}
        }
    }
    heard
}

/// Reads a recording: one channel at 8 kHz. One too far off frequency to
/// read is moved first, as a sounding's is.
pub fn read(s: &[f32]) -> Heard {
    let moved = find_shift(s);
    if moved == 0.0 {
        return read_as_is(s);
    }
    let mut h = read_as_is(&crate::shift::shifted(s, moved));
    h.offset_hz = h.offset_hz.map(|hz| hz - moved);
    h.moved_hz = moved;
    h
}

/// How far apart, in samples, two recordings may place the same piece: they
/// need not have started together.
pub const TOGETHER: usize = 20 * FS;

/// Pieces that no one recording could read but that come out when the
/// recordings' soft values for them are added: the same transmission heard
/// in more than one place. Pieces are matched by level, the low bits of
/// their number, and roughly when they came. A wrong match adds noise and
/// fails the packet's checksum, so it costs nothing.
pub fn together(heard: &[&Heard]) -> Vec<Vec<u8>> {
    let mut out: Vec<Vec<u8>> = Vec::new();
    for (i, first) in heard.iter().enumerate() {
        for u in &first.unread {
            let mut softs: Vec<&[f32]> = vec![&u.soft];
            for other in &heard[i + 1..] {
                let near = other
                    .unread
                    .iter()
                    .filter(|o| o.level == u.level && o.number == u.number && o.at.abs_diff(u.at) < TOGETHER)
                    .min_by_key(|o| o.at.abs_diff(u.at));
                if let Some(o) = near {
                    softs.push(&o.soft);
                }
            }
            if softs.len() < 2 {
                continue;
            }
            if let Some(piece) = decode(u.level, u.number, &softs) {
                if !out.contains(&piece) {
                    out.push(piece);
                }
            }
        }
    }
    out
}

/// Pieces from any number of recordings, sorted by the message they belong to.
#[derive(Default)]
pub struct Pool {
    messages: BTreeMap<(Id, usize), Receiver>,
}

impl Pool {
    pub fn new() -> Pool {
        Pool::default()
    }

    /// Takes a labelled piece. `Added::Other` if it is not one.
    pub fn add(&mut self, piece: &[u8]) -> Added {
        let Some(label) = Label::parse(piece) else { return Added::Other };
        // A message sent at two levels has pieces of two sizes; they do not mix.
        let key = (label.id, piece.len());
        if !self.messages.contains_key(&key) {
            match Receiver::for_piece(piece) {
                Some(r) => self.messages.insert(key, r),
                None => return Added::Other,
            };
        }
        self.messages.get_mut(&key).map_or(Added::Other, |r| r.add(piece))
    }

    /// Every piece of a recording; how many told the pool something new.
    pub fn add_all(&mut self, heard: &Heard) -> usize {
        heard.pieces.iter().filter(|p| self.add(p) == Added::New).count()
    }

    /// Each message begun: its identifier, pieces held, pieces needed, and
    /// the message itself once it is whole.
    pub fn messages(&self) -> Vec<(Id, usize, usize, Option<Vec<u8>>)> {
        self.messages.values().map(|r| (r.id(), r.held(), r.k(), r.message())).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::channel::Watterson;
    use crate::rng::Rng;

    fn text(len: usize, seed: u64) -> Vec<u8> {
        let mut r = Rng::new(seed);
        (0..len).map(|_| r.next_u64() as u8).collect()
    }

    fn padded(wave: &[f32]) -> Vec<f32> {
        let mut x = vec![0f32; 4000];
        x.extend(wave);
        x.extend(vec![0f32; 4000]);
        x
    }

    fn through(x: &[f32], snr: f32, doppler: f32, seed: u64) -> Vec<f32> {
        let mut ch = Watterson::new(snr, doppler, 1.0, seed, 900 + seed);
        let mut y = vec![0f32; x.len()];
        ch.process(x, &mut y);
        y
    }

    #[test]
    fn a_header_comes_back_and_nobody_else_takes_it() {
        for level in 0..frame::LEVELS.len() {
            for piece in [0usize, 1, 63, 64, 1000] {
                let bits = header_bits(level, piece);
                assert_eq!(parse_header(&bits), Some((level, (piece & 63) as u8)));
                assert_eq!(frame::parse_frame(&bits), None, "a station in a session must not take this for a packet");
            }
        }
        let h = frame::Header { level: 4, pkt: 1, txn: 0, last: true, mode: frame::Mode::Ir };
        assert_eq!(parse_header(&h.to_bits()), None);
    }

    #[test]
    fn a_clean_recording_gives_the_message_back() {
        for (level, len) in [(0usize, 300usize), (1, 1000), (2, 1000), (4, 3000), (9, 5000)] {
            let msg = text(len, len as u64);
            let k = crate::fountain::blocks(len, piece_size(level));
            let plan = transmit("W6AAA", &msg, level, 0, k).unwrap();
            assert_eq!(plan.k, k);
            let heard = read(&padded(&plan.wave));
            assert_eq!(heard.calls, vec!["W6AAA".to_string()]);
            assert_eq!(heard.pieces.len(), k, "level {level}");
            let mut pool = Pool::new();
            assert_eq!(pool.add_all(&heard), k);
            let got = pool.messages();
            assert_eq!(got.len(), 1);
            assert_eq!(got[0].3.as_deref(), Some(&msg[..]), "level {level}");
        }
    }

    #[test]
    fn a_sounding_reader_makes_nothing_of_pieces() {
        let plan = transmit("W6AAA", &text(600, 3), 2, 0, 4).unwrap();
        let r = crate::sound::analyse(&padded(&plan.wave));
        assert!(r.slots.iter().all(|s| s.parts.iter().all(|p| !p.found)));
        assert_eq!((r.discard.packets, r.chase.packets, r.ir.packets), (0, 0, 0));
    }

    #[test]
    fn two_receivers_on_a_fading_path_finish_between_them() {
        // A slow fade, at a strength where each receiver loses a good part
        // of what is sent. Twice the pieces the message needs go out.
        let msg = text(1500, 11);
        let level = 1;
        let k = crate::fountain::blocks(msg.len(), piece_size(level));
        let plan = transmit("W6AAA", &msg, level, 0, 2 * k).unwrap();
        let x = padded(&plan.wave);
        let a = read(&through(&x, -5.5, 0.1, 21));
        let b = read(&through(&x, -5.5, 0.1, 22));
        println!("of {} sent and {k} needed: one receiver read {}, the other {}", 2 * k, a.pieces.len(), b.pieces.len());
        assert!(a.pieces.len() < 2 * k && b.pieces.len() < 2 * k, "the path must lose something");
        let mut pool = Pool::new();
        pool.add_all(&a);
        pool.add_all(&b);
        assert_eq!(pool.messages()[0].3.as_deref(), Some(&msg[..]));
    }

    #[test]
    fn two_recordings_added_read_pieces_neither_read_alone() {
        // Weaker still, so that a good part of the pieces are read by
        // neither receiver. Adding what the two heard recovers some.
        let msg = text(4000, 13);
        let level = 1;
        let plan = transmit("W6AAA", &msg, level, 0, 30).unwrap();
        let x = padded(&plan.wave);
        let a = read(&through(&x, -9.0, 0.1, 41));
        let b = read(&through(&x, -9.0, 0.1, 42));
        let mut whole = Pool::new();
        whole.add_all(&a);
        whole.add_all(&b);
        let before = whole.messages().first().map_or(0, |m| m.1);
        let added = together(&[&a, &b]);
        let new = added.iter().filter(|p| whole.add(p) == Added::New).count();
        println!("of 30 sent: {} and {} read alone, {before} between them, {} more from the two added ({new} new)", a.pieces.len(), b.pieces.len(), added.len());
        assert!(before < 30, "the path must lose something");
        assert!(new >= 1, "adding the recordings should recover something");
    }

    #[test]
    fn pieces_from_a_later_run_finish_what_an_earlier_one_began() {
        let msg = text(2000, 5);
        let level = 2;
        let k = crate::fountain::blocks(msg.len(), piece_size(level));
        let mut pool = Pool::new();
        // The first run is cut off before the last piece; the second starts
        // where the first stopped counting, at another strength.
        let first = transmit("W6AAA", &msg, level, 0, k - 1).unwrap();
        pool.add_all(&read(&through(&padded(&first.wave), 12.0, 0.0, 31)));
        assert!(pool.messages()[0].3.is_none());
        let second = transmit("W6AAA", &msg, level, k - 1, 3).unwrap();
        pool.add_all(&read(&through(&padded(&second.wave), 12.0, 0.0, 32)));
        assert_eq!(pool.messages()[0].3.as_deref(), Some(&msg[..]));
    }

    #[test]
    fn a_long_run_identifies_along_the_way() {
        let plan = transmit("W6AAA", &text(4000, 9), 0, 0, 120).unwrap();
        let ids: Vec<usize> = plan.lines.iter().enumerate().filter(|(_, l)| l.starts_with("identification")).map(|(i, _)| plan.spans[i].0).collect();
        assert!(ids.len() >= 3, "{} identifications in {:.0} s", ids.len(), plan.wave.len() as f32 / FS as f32);
        assert!(ids.windows(2).all(|w| w[1] - w[0] < 10 * 60 * FS), "never ten minutes without one");
        assert_eq!(*plan.lines.last().unwrap(), "identification, W6AAA");
    }
}
