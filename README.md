# Ratchet

Ratchet is an experimental data modem for HF radio. When a frame fails to decode, it keeps what it heard and asks for a short top-up, where a conventional link throws the frame away and sends it again.

![A conventional link discards a failed frame and sends it again; Ratchet keeps it and adds a short top-up](docs/ratchet.svg)

It works in simulation, through a laptop's loudspeaker and microphone, and, since 25 December 2026, through one real transmitter: a 10 W radio sent a test sequence from its antenna and a second local receiver decoded all of it. On 27 December its data crossed the ionosphere for the first time: public receivers 1,180 and 1,220 km away decoded packets of up to 881 bytes sent on 14.108 MHz, and some of those decoded only when a failed copy and a later one were put together, which is the idea the project is built on. Since then packets have been decoded on 7 MHz too, and a 991-byte message sent one way as numbered pieces was rebuilt from the six that arrived. **No two stations have exchanged data on the air yet.** That is the next experiment, and it needs people with radios.

![Four transmissions of a test sequence on a waterfall display: blocks of 61 carriers filling 1.9 kHz](docs/on-air.png)

*What it looks like on the air: four transmissions of a test sequence leaving a 10 W radio on 7.113 MHz, seen by a second receiver a few metres away. Each block is 61 carriers across 1.9 kHz; the newest is at the top. Every packet in this recording decoded.*

## What's new?

Ratchet combines known, tested ideas from radar, PACTOR and modern mobile phone networks. Each has decades of use behind it in its own field. Radar has swept chirps since the 1950s. PACTOR has kept failed frames to combine with their repeats since the early 1990s. Every LTE and 5G handset asks for a short top-up where older links asked for a repeat.

What we haven't seen before is all of them together in an open HF modem that anyone can read, run and measure. That leaves one question open: how much is each idea worth on a real HF path? Anyone with a radio can help find out.

- From radar, the chirp. Every Ratchet transmission opens with a sweep across the whole band, 600 to 2400 Hz in 0.16 s. A fade or an interfering carrier can take out part of a sweep and leave the rest, the receiver learns where the transmission starts to within a millisecond, and a radio tuned 100 Hz off still finds it. Data sweeps upward and acknowledgements sweep downward, so a station knows which it is hearing before it has decoded anything. LoRa, the radio under Meshtastic, builds its whole signal out of chirps. Ratchet uses one to mark the start and then switches to OFDM, because HF has only a few kilohertz to give and spreading would spend them.
- From PACTOR, memory: a frame that fails to decode is kept, and what arrives next is combined with it. Two damaged copies often decode where neither would alone.
- From mobile phone networks, the top-up. The sender doesn't repeat the frame. It sends a short piece of new error-correction information, a quarter or half the length, which is usually all the receiver was missing. Engineers call this hybrid ARQ with incremental redundancy.
- From Meshtastic, a host interface on one connection with typed messages, at the suggestion of the author of the Winlink client Pat. It has a repository of its own, [Tincan](https://github.com/jliphard/tincan), so that other modems can use it.

## How to help

Pick a friend with a radio, and a frequency. Have them run

```
./ratchet-modem --test --mycall THEIRCALL --audio-in "USB Audio" --audio-out "USB Audio" --vox-tone 100
```

while you run

```
./ratchet-modem --test --mycall YOURCALL --call THEIRCALL --audio-in "USB Audio" --audio-out "USB Audio" --vox-tone 100
```

The two commands need adjusting to your radio and sound interface. [Settings for common radios](docs/testing-on-air.md#settings-for-common-radios) has the menu settings and the exact commands for the Icom IC-7300 and IC-705, the Yaesu FT-991A, the Xiegu G90 and the Lab599 TX-500.

Not sure where to meet? These are places US stations can try, all with the radio's dial on upper sideband. The signal sits 0.6 to 2.4 kHz above the dial frequency.

| Band | Dial frequency | Good for |
|---|---|---|
| 80 m | 3.581 MHz | evenings and nights, up to about 500 km |
| 40 m | 7.113 MHz | evenings, about 500 to 2,500 km; daytime, a few hundred km |
| 20 m | 14.113 MHz | daytime, about 800 to 4,000 km; stations closer than that usually can't hear each other |
| 10 m | 28.110 MHz | two stations in the same town, any time |

They are suggestions, not channels. Check that your licence and your country's band plan allow data there, listen before you transmit, and move a few kilohertz if someone is using the spot.

Each of you gets a folder named `ratchet-test-…`. Zip it and email it to **test.hf.ratchet@proton.me**, or post it under [test results](https://github.com/jliphard/ratchet-hf/discussions/categories/test-results). That's the whole job, and it counts whether the test worked or not.

No friend with a radio? Find one on the [test partners board](https://github.com/jliphard/ratchet-hf/discussions/categories/test-partners). The program is a download from the [latest release](https://github.com/jliphard/ratchet-hf/releases/latest), and [Getting set up](#getting-set-up) walks through the rest.

## Getting set up

This is the longer version of the section above: from nothing to a working station. Allow half an hour the first time.

**1. Download.** On the [latest release](https://github.com/jliphard/ratchet-hf/releases/latest) page, under Assets, take the zip for your computer and unpack it anywhere. Nothing is installed, and deleting the folder removes everything.

| Your computer | Zip with this in its name |
|---|---|
| Windows | `windows` |
| Mac with an Apple chip (2020 or later) | `macos-arm64` |
| Linux | `linux-x86_64` |

**2. Let it run.** The programs aren't signed, so your computer will object once. Open a terminal in the unpacked folder (on Windows, type `cmd` in the folder window's address bar).

- On a Mac, run `xattr -d com.apple.quarantine ratchet-modem ratchet-channel`.
- On Windows, if a SmartScreen warning appears when you first run the program, choose "More info", then "Run anyway".
- On Linux there is nothing to do.

**3. Check it starts.** Run `./ratchet-modem --list-audio` (on Windows, `ratchet-modem --list-audio`, without the `./`, here and everywhere else). It lists your sound devices. Find the one that connects to your radio and note a word from its name, such as `CODEC` or `USB PnP`: that word replaces `USB Audio` in the commands.

**4. Set up the radio.** Put it in its data mode on upper sideband with the widest filter, and decide how it will be keyed. [Settings for common radios](docs/testing-on-air.md#settings-for-common-radios) gives the menu items and the exact commands for five radios; for any other, the [tester's guide](docs/testing-on-air.md) explains what to look for.

**5. Set the transmit level.** Turn the computer's output down until the radio's ALC meter doesn't move while the modem transmits. This matters more than anything else you can adjust.

**6. Rehearse, if you like.** You can check your whole transmit side alone, into a dummy load, before anyone is waiting for you: see [Rehearse alone](docs/testing-on-air.md#rehearse-alone-into-a-dummy-load).

**7. Run the test** with your partner, using the two commands in "How to help", and send in the folder it makes.

A known file goes each way and is checked at both ends, in a minute or two on a good path. The two radios don't need to be tuned exactly alike, both stations identify in plain text, and Ctrl-C stops the modem and unkeys the transmitter at any time. A recording of a failure is the most useful thing we could receive, because we can replay it through the receiver until we understand what went wrong.

Found a fault in the program itself? [Open an issue](https://github.com/jliphard/ratchet-hf/issues). Prefer to build from source? Install Rust from <https://rustup.rs> and run `cargo build --release -p ratchet-modem --features soundcard` in the `modem` folder.

## Try it without a radio

Two minutes, no radio and no licence needed. Unpack the download, turn your speakers to a moderate volume, and open two terminal windows in that folder. In the first:

```
./ratchet-modem --test --mycall TEST1 --audio
```

and in the second:

```
./ratchet-modem --test --mycall TEST2 --call TEST1 --audio
```

You'll hear one modem call the other across the room: a chirp, bursts of hiss, short answering tones. About a minute later both report that every byte arrived. On a Mac, run `xattr -d com.apple.quarantine ratchet-modem ratchet-channel` once first, since the programs aren't signed.

## What we have found so far

Ratchet began with one question: how much faster does an adaptive HF link get if it stops discarding failed frames? In our simulated ionosphere, with every scheme tuned to its best:

| Average signal-to-noise ratio | Discard and resend | Keep and repeat (Chase) | Keep and top up (incremental redundancy) |
|---|---|---|---|
| 0 dB | 204 bit/s | 318 bit/s (+56%) | 322 bit/s (+58%) |
| 6 dB | 559 bit/s | 731 bit/s (+31%) | 778 bit/s (+39%) |
| 12 dB | 1247 bit/s | 1400 bit/s (+12%) | 1560 bit/s (+25%) |

The gain is largest where HF is hardest: weak signals, and fading that changes about as fast as the link can measure it. With bursts of interference it is 27 to 32%. At the top speed, on a channel that never fails a frame, it is nothing.

Some of what we learned on the way surprised us:

- Our first figures were larger. Each time we made the receiver or the baseline better, the baseline gained more than Ratchet's scheme did. An early 67% became 39%, and a 146% on one difficult channel became 48% once the receiver could follow that channel. The numbers above are what survived.
- Repeating the same bits on the same carriers wastes the repeat when a narrow signal is interfering. Moving them on each repeat raised throughput there by up to 85%.
- When part of the band is jammed, the fast lightly protected speeds fail where a slower heavily protected one gets through, and a link that picks its speed from one signal-to-noise figure can't know that.

These figures are from simulation. The first soundings over a real path, ten of them on one morning, agree in kind: adding a failed copy to its repeat delivered 32 of 60 packets where discarding delivered 27. Top-ups did no better than discarding there. A simulation of that morning's slow fading now shows the same thing, and why: a top-up sent two seconds after a failure meets the fade that caused it. Ten soundings is few, and that's why the tests above matter.

What the air has taught us since is mostly about the transmitter:

- A radio's power follows the envelope of the audio it is given, which peaks higher than the audio's own samples do. Trimming the samples, as we first did, left 2 dB on the table and once sent peaks 2 dB higher than we meant. Trimming the envelope gave every speed 1 to 2 dB more reach. Sent side by side, eleven seconds apart, over two days on three bands, the new form decoded where the old did not in 26 pairs and the reverse in 16, with nearly all of the difference at the middle speeds.
- A low-power station's antenna decides which bands exist for it. Ours, a short vertical, reaches 1,200 km on 20 m by day and has never had a packet decoded on 80 m.
- A battery that sags, an antenna left tuned for another band, and a sound card that drops off the USB bus each cost an evening. The setup command for our radio can now check for each before a test.

## An experiment: a message that finishes when it can

HF paths open and close. A session that loses its path has to be picked up again by both ends, on a frequency both can still use. We are trying something different for the case where the sender cannot know what arrived: cut a message into numbered pieces, each a mixture of its blocks, such that any sufficient set rebuilds it. Then it does not matter which pieces got through, or which receiver heard them, or whether they came today or tomorrow.

A 991-byte text sent this way on 14.108 MHz was rebuilt 1,180 km away from the six pieces that arrived out of fourteen; sent block by block, the same transmissions would have left it one block short. Sent again at the slowest speed in two runs twenty minutes apart, it was rebuilt from pieces of both. `--message` and `--message-read` do this now, and section 14.9 of [the protocol](docs/protocol.md) says how. It is early, it is one-way, and it may change.

## Going deeper

- [The technical report](docs/report.md): why HF is a hard channel, the timing argument behind the gain, and every table.
- [The protocol](docs/protocol.md): exactly what Ratchet transmits, so that anyone can build a compatible modem or check ours.
- [Running the modem](modem/README.md): simulations, the room test, every option. Every figure here can be reproduced on a laptop with the commands there, and the outputs are in [`modem/results`](modem/results).
- [Connecting a program](docs/host-interface.md): one socket, typed messages, for anyone writing a mail client or a chat program on top. The protocol and a Go client are in [Tincan](https://github.com/jliphard/tincan). The Winlink client [Pat](https://github.com/la5nta/pat) has a Ratchet transport built on it, merged into Pat's development branch on 27 December 2026 and not yet in a Pat release. It has been tested between simulated modems only.
- [Open questions](ROADMAP.md): what we'd like to find out next, and where help is welcome.
- [The changelog](CHANGELOG.md): what changed and what we got wrong, in order.

The modem is about 12,000 lines of Rust, tests included, and depends on nothing but a sound-card library. To build it: install Rust from <https://rustup.rs>, then `cargo build --release -p ratchet-modem --features soundcard` in the `modem` folder.

## What Ratchet is not

- It isn't finished or supported. It's a research project: measurements, and the code that reproduces them. Versions may not talk to each other.
- It isn't VARA and can't talk to VARA. It began as a study of what hybrid ARQ would add to a link like VARA, the widely used modem by Jose Alberto Nieto Ros (EA5HVK), and became a modem of its own design. It contains no VARA code or data, and isn't affiliated with or endorsed by its author.
- It isn't encrypted. "Ratchet" also names a family of encryption schemes; this is not one. Everything it sends is in the clear, as amateur radio requires.

The name: a ratchet turns one way only. Every transmission moves a packet forward, and nothing slips back. The project was called Braza until December 2026.

## Licence

MIT. See [LICENSE](LICENSE).
