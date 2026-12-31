## Do two stations hold a session on the air?

One station has sent tones, soundings and messages to public receivers up to 1,950 km away, and packets have decoded on 14 and 7 MHz. Nothing has come back: a session, where each end answers the other and the link picks its own speed, has only run in simulation and across a room. [The tester's guide](docs/testing-on-air.md) says how to try. Things we expect to learn at once:

- Whether stations answering each other 200 ms after a transmission ends suits real radios' switching between transmit and receive.
- Whether measuring and correcting the tuning difference between two radios works as it does in simulation, where it handles up to about 100 Hz. One-way, receivers a few hertz off have been no trouble.
- Whether keying by a tone, or through Hamlib, is reliable across radios. So far it has been used with one.
- Whether the Winlink client Pat, which has a Ratchet transport, carries mail over it.

## Do the gains survive a real ionosphere?

Partly known. On one morning's soundings, adding a failed copy to its repeat beat discarding it, and short top-ups did not. Simulation says the top-ups arrived inside the fade that caused the failure, and that sending them later helps a packet without making a session faster. Sending the same file in the three modes (`--mode ir`, `chase`, `discard`) over the same path between two stations, a few minutes apart, is still the comparison this project exists to make.

## Is a message sent as pieces worth having?

`--message` sends a file one way as pieces any sufficient set of which rebuilds it, and it has worked over the ionosphere to one receiver. Not yet tried: pieces pooled from two receivers that each heard some, a message finished on a second day or a second band, and a store that keeps unfinished messages until they complete. Inside a working session pieces cost more than they give, because each end already knows what the other holds. Where they pay is a one-way path, several receivers, or a path that keeps closing.

## How much reach is left in the transmitter?

Trimming the envelope's peaks gave 1 to 2 dB. The trimmed signal still peaks 7 to 10 dB above its average, and what remains comes back after the trimming's own filter. Other ways of shaping the peaks, reserving a few carriers for it or choosing among several scramblings of each symbol, have not been tried.

## What does a low-power station need at night?

Ours, 5 W into a short vertical, reaches 1,200 km on 20 m by day and is weak everywhere after dark: heard on 80 m, never decoded. More power and an antenna with some length to it are the obvious answers and neither has been measured.

## Why does the top speed need more signal in a real room than in simulation?

Through a loudspeaker and microphone the fastest level needed about 2.5 dB more than the simulator says, and results changed with the heating fan running. We think moving air shifts the acoustic path during a frame, as the ionosphere does to a radio path, but haven't measured it. A recording with the fan on would settle it.

## Can the receiver choose its speed better under interference?

When part of the band is jammed, speeds stop failing in order: lightly protected ones fail where a heavily protected, denser one gets through. `--learn-levels` learns this from experience and helps by 2 to 29%, at a small cost when there is no interference. A rule that predicts it from the measured spectrum would be better.

## Would a stronger code change the picture?

The modem uses a 1970s convolutional code because it is simple. A modern code (LDPC or turbo) would raise every speed's efficiency, and the link-level model says it would raise the gain from incremental redundancy too. Nobody has tried it here.

## Smaller things

- Data frames carry no address, so a station in a session can be confused by a third station on the frequency.
- A station can't interrupt the other while it is sending.
- A message slightly too long for a short packet costs a full five-second frame.
- Keying through a serial port's RTS or DTR line, which many simple interfaces use.
- The sample-level modem gets about two-thirds of what the link-level model predicts, and the gap has never been broken down.
- The station setup command, `tools/preflight`, knows one radio.

## Not planned

Ratchet isn't trying to become a supported product or to be adopted by mail gateways. Anyone building a modem for daily use is welcome to the findings and the code.
