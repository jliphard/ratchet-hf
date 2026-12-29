//! Ratchet core: everything the modem and the channel simulator share.
//!
//! The crate has no dependencies. Modules, from the bottom up:
//! `rng`, `cplx`, `fft` (small utilities), `fec` (convolutional code, Viterbi,
//! checksums), `ofdm` (the data waveform), `sync` (chirp preambles), `ack`
//! (acknowledgement bursts), `frame` (headers, packets, speed levels),
//! `channel` (the two-path fading model), `link` (the station logic),
//! `sound` (a one-way sequence of known frames, and the reading of it),
//! `fountain` (a message as pieces, any sufficient set of which rebuilds it),
//! `message` (such a message sent one way, and the reading of it) and
//! `resample` (conversion to and from a sound card's sample rate).

// Style lints left off on purpose: the plain forms compile on older toolchains.
#![allow(
    clippy::manual_is_multiple_of,
    clippy::manual_repeat_n,
    clippy::manual_range_contains,
    clippy::needless_range_loop
)]

pub mod ack;
pub mod channel;
pub mod cplx;
pub mod fec;
pub mod fft;
pub mod fountain;
pub mod frame;
pub mod link;
pub mod message;
pub mod ofdm;
pub mod resample;
pub mod rng;
pub mod shift;
pub mod sound;
pub mod sync;
pub mod tone;

/// Audio sample rate in Hz. Every interface carries real samples at this rate.
pub const FS: usize = 8000;
/// Root-mean-square level of every transmitted waveform, full scale being 1.0.
pub const TX_RMS: f32 = 0.1;
/// How far above `TX_RMS` the preamble and the acknowledgement tones are
/// sent, dB. Their peaks stand only 3 dB above their average, where a data
/// transmission's stand 12 dB above, so a transmitter limited by its peak
/// power has this much to spare for them, and they are what a weak link
/// loses first.
pub const BURST_BOOST_DB: f32 = 6.0;

/// The amplitude of a steady tone or sweep sent `BURST_BOOST_DB` above `TX_RMS`.
pub fn burst_amp() -> f32 {
    TX_RMS * std::f32::consts::SQRT_2 * 10f32.powf(BURST_BOOST_DB / 20.0)
}
/// Samples exchanged with the audio interface per call.
pub const BLOCK: usize = 160;
