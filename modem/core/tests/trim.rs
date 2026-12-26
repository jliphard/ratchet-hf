//! Trimming the peaks: nothing may come out higher than an untrimmed
//! transmission's peaks, nothing may appear outside the carriers, and the
//! receiver's SNR must still describe the path.

use ratchet_core::channel::Watterson;
use ratchet_core::cplx::C;
use ratchet_core::fec::{encode, send_order};
use ratchet_core::fec::TAIL;
use ratchet_core::fft::Fft;
use ratchet_core::frame::{self, Header, Mode, Trim, LEVELS};
use ratchet_core::ofdm::{payload_bits, Ofdm, BIN0, NCP, NFFT, NSYM_FULL, NUSED, SYM};
use ratchet_core::sync::chirp;
use ratchet_core::{ack, TX_RMS};

fn wave(level: usize, trim: Trim, pkt: u8) -> Vec<f32> {
    let k = frame::info_bits(level);
    let data: Vec<u8> = (0..frame::capacity(level)).map(|i| (i * 29 + 7 * pkt as usize) as u8).collect();
    let code = encode(&frame::build_info(&data, 0, level, pkt));
    let order = send_order(k + TAIL);
    let bps = LEVELS[level].bps;
    let bits: Vec<u8> = (0..payload_bits(NSYM_FULL, bps)).map(|i| code[order[i % order.len()] as usize]).collect();
    let mut ofdm = Ofdm::new();
    ofdm.trim = trim;
    let hdr = Header { level, pkt, txn: 0, last: false, mode: Mode::Chase };
    ofdm.modulate(&encode(&hdr.to_bits()), &bits, NSYM_FULL, bps)
}

fn rms(x: &[f32]) -> f32 {
    (x.iter().map(|v| v * v).sum::<f32>() / x.len() as f32).sqrt()
}

/// The largest value between the samples as well as on them.
fn peak(x: &[f32]) -> f32 {
    const H: i32 = 24;
    let pi = std::f32::consts::PI;
    let mut top = 0f32;
    for n in H as usize..x.len() - H as usize {
        for ph in 0..4 {
            let t = ph as f32 / 4.0;
            let mut acc = 0f32;
            for k in -H + 1..=H {
                let d = k as f32 - t;
                let sinc = if d.abs() < 1e-6 { 1.0 } else { (pi * d).sin() / (pi * d) };
                acc += x[(n as i32 + k) as usize] * sinc * (0.5 + 0.5 * (pi * d / H as f32).cos());
            }
            top = top.max(acc.abs());
        }
    }
    top
}

#[test]
fn nothing_peaks_higher_than_before() {
    // The ceiling is where untrimmed transmissions already reach.
    // Untrimmed transmissions reach 12 to 13.5 dB above the standard level.
    let ceiling = TX_RMS * 10f32.powf(12.5 / 20.0);
    assert!((7..LEVELS.len()).all(|l| peak(&wave(l, Trim::NONE, 0)) > 0.9 * ceiling));
    for level in (0..LEVELS.len()).filter(|l| frame::trim(*l) != Trim::NONE) {
        for pkt in 0..3 {
            let w = wave(level, frame::trim(level), pkt);
            let want = TX_RMS * 10f32.powf(frame::trim(level).boost_db / 20.0);
            assert!((rms(&w) / want - 1.0).abs() < 0.01, "level {level}: rms {}", rms(&w));
            assert!(peak(&w) <= ceiling, "level {level}: peak {} above {ceiling}", peak(&w));
        }
    }
    assert!(peak(&chirp(true)) <= ceiling && peak(&ack::modulate(3)) <= ceiling);
}

#[test]
fn slow_levels_gain_at_least_three_db() {
    for level in 0..=4 {
        let (plain, trimmed) = (wave(level, Trim::NONE, 1), wave(level, frame::trim(level), 1));
        let gain = 20.0 * (rms(&trimmed) / rms(&plain)).log10();
        assert!(gain >= 3.0 && peak(&trimmed) <= peak(&plain), "level {level}: {gain} dB");
    }
}

#[test]
fn trimming_puts_nothing_outside_the_carriers() {
    let w = wave(2, frame::trim(2), 0);
    let fft = Fft::new(NFFT);
    for sym in w.chunks(SYM) {
        let mut x: Vec<C> = sym[NCP..].iter().map(|v| C::new(*v, 0.0)).collect();
        fft.forward(&mut x);
        let (mut inside, mut outside) = (0f32, 0f32);
        for (b, v) in x.iter().enumerate() {
            let c = b.min(NFFT - b);
            let p = v.re * v.re + v.im * v.im;
            if (BIN0..BIN0 + NUSED).contains(&c) { inside += p } else { outside += p }
        }
        assert!(outside < 1e-8 * inside);
    }
}

#[test]
fn reported_snr_is_the_paths_at_every_level() {
    // A receiver hears a trimmed level louder; what it reports must not depend on that.
    for snr in [-6.0f32, 0.0, 4.0, 8.0, 12.0, 16.0, 24.0] {
        for level in [0usize, 4, 6, 8] {
            let bps = LEVELS[level].bps;
            let mut sum = 0f32;
            for pkt in 0..6u8 {
                let mut x = wave(level, frame::trim(level), pkt);
                x.extend(std::iter::repeat_n(0.0, 200));
                let mut y = vec![0.0; x.len()];
                Watterson::new(snr, 0.0, 1.0, 1, 40 + pkt as u64).process(&x, &mut y);
                let soft = Ofdm::new().demodulate(&y[63..63 + NSYM_FULL * SYM], NSYM_FULL, bps);
                sum += frame::reference_snr(soft.snr_db, level);
            }
            let got = sum / 6.0;
            println!("path {snr:+5.1} dB, level {level}: reported {got:+5.1}");
            // The measurement reads low on weak signals, trimmed or not, and
            // is held back near the clipping's floor.
            let low = if snr < 0.0 { 5.0 } else { 1.5 };
            assert!(got < snr + 1.0 && got > (snr - low).min(13.0), "level {level} at {snr} dB reported {got}");
        }
    }
}
