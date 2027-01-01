# Changelog

All notable changes to Ratchet are recorded here. The project was called Braza up to release 0.3.0, and entries from that time keep the names then in use. Versions below 1.0 make no promise of compatibility: the protocol and the interfaces will change.

## Unreleased

### A longer antenna, and the first packets on 80 m

- The project's station changed its antenna on 31 December, from an 18-foot vertical to a 60-foot wire as an inverted V. Its tone at a receiver in San Jose, close by, went from −17.0 to +10.1 dB on 7.113 MHz and from −14.3 to +5.0 dB on 3.587 MHz, against readings from the evening before. At 430 km on 7 MHz it read −0.3 dB both times, and at 1,180 km it was weaker. A short vertical sends little upward and radiates poorly on the low bands; it had been reaching 1,200 km on 14 MHz and almost nothing nearby
- An hour before sunset that day, Point Reyes decoded packets on 3.587 MHz in each of three soundings: the first Ratchet data on 80 m. Levels 0, 1 and 2 decoded from one transmission every time and level 4, 881 bytes, once. With top-ups, five of one sounding's six packets were delivered, a 1,328-byte packet at 16-QAM among them
- San Jose on the same band faded by 20 dB in ten minutes as the sun went down, so a receiver that near is not a steady path
- After dark the same evening, six more soundings on 3.587 MHz. Point Reyes delivered five of six packets in one of them, 2,956 bytes and a 1,328-byte packet at 16-QAM among them, at about 440 bit/s: the most from any sounding on any band. Discarding failed copies would have delivered three packets and 110 bit/s from the same transmissions. In the next sounding but one, four packets decoded from their first transmissions and all three ways of repeating gave 270 bit/s
- The southern California mountains, 550 km, decoded one packet and Mojave, 430 km, one by top-ups: the first data on 80 m beyond the nearest receivers
- The tone on 3.587 MHz at 18:34 local time, against the vertical at 18:32 the evening before: Point Reyes +9.2 dB against −8.2, San Jose −0.1 against −14.3, Washoe Valley −14.1 against −22.2, the southern California mountains −5.5 against −11.1, Creswell −11.9 against −19.3, Mojave −10.5 both times, western Montana −17.4 against −14.9. Two evenings, so the middle distances are better by several decibels and no closer than that
- The close receivers swung by 5 to 10 dB from one reading to the next all evening and did not fade out after sunset. A tone read minutes before a sounding was a poor guide to it

### The two trims, counted over everything

- Every comparing sounding so far, at every receiver: 34 soundings on 30 and 31 December on 3.6, 7 and 14 MHz. Of the pairs that decoded with one trim only, 26 were today's and 16 were 0.6.0's. Equal trims would do that or better for today's about one time in twelve
- An earlier entry gave 17 to 5 and one time in 120. That left out the four soundings of 30 December, which went 3 to 5 the other way, and stopped before the evening of the 31st, which went 3 to 4. Counted whole, the evidence is weaker than that entry said
- By level it is less even than the total. At levels 0 and 1: 12 pairs for today's trim, 11 for 0.6.0's. At levels 2 and 4: 14 and 4. That split was looked for after the count and not before, so it is a thing to test and not a result. If it holds, the slowest levels are limited by something the trim does not touch, and finding the transmission at all is the likely candidate
- On 20 m in the morning, where levels 2 and 4 sat on their thresholds, it was 12 to 4. On 80 m after dark, where the path was either strong or in a deep fade, 3 to 4

### The tone reader took another station for the tone

- On 3.587 MHz on the evening of 31 December a teletype station came up 40 to 50 dB above the noise, and the reader reported a tone at six receivers, 12 to 447 Hz from where one was sent and as strong as +14 dB, one of them in Vermont. At Point Reyes the real tone was there, at −1.5 dB and 0.7 Hz off, and the reader passed over it for a stronger stretch of the other signal
- Two changes. A tone found within 25 Hz of where it was sent is now believed before one found further out, however strong that one is. And a note has to be one frequency: what lies 8 and 12 Hz to either side must be well below it, three times below near where it was sent and ten times below further out. A keyed signal fails that; a tone smeared by the path passes
- Read again, all six false tones are gone and Point Reyes reads the real one. Of 48 other tones in a sample of recordings from five days and three bands, 47 read as before. The one lost was a 14-second recording with a wide signal across it
- The guide said the reader had never claimed a tone in a recording that held none. That is no longer true and the sentence is changed
- `tools/sound-listen` now also compares the receivers with each other: one transmitter arrives everywhere the same few hertz off, and a tone elsewhere is named as another station's

### A radio left on the wrong frequency

- The station's radio was left in another mode after listening, a tone run sent nothing, and on going back to its data mode the radio returned to 7.074 MHz, where it had last been used in that mode. The next run would have transmitted there had it not been told to run the preflight
- `tools/sound-listen --transmit` now runs `tools/preflight` in a short form before every transmission, asked or not, wherever an earlier preflight set the station up (its `rigctld` is still running). It checks the sound card, the levels, and the radio's mode and frequency, and leaves out the filter measurement. `--no-preflight` skips it
- The receivers are now named by place and distance in what `sound-listen` prints, from `docs/receivers.md`

## 0.7.0 (2026-12-31)

### Downloads

- No zip is built for Macs with an Intel chip from this release on. The program still builds there from source

### The envelope trimmed, between the samples: 1 to 2 dB for every level

This changes the transmitted signal. A first form went through the radio and was found wanting; the final form went through it the same evening and did what was predicted. Two days later it was compared with 0.6.0's trim on the air, and came out ahead.

- The peak trim clipped the 8 kHz samples. Two things got past it. The peaks that reach the transmitter fall between the samples as often as on them. And a sideband transmitter's power follows the envelope, the signal and its quadrature together, which can peak where the signal itself does not
- First attempt: clip the signal at four times the sample rate and smooth the joins between symbols. On paper the signal's own peak fell from 8.5 to 6.25 dB over average for the slowest level, and the boost went from 3.5 to 6.0 dB. Sent through the TX-500 and recorded on the HackRF beside it on 29 December, the peak over average was 7.9 dB against 8.4 dB for 0.6.0: a gain of half a decibel, not two. The recording was right and the measure was wrong. The envelope of that waveform peaks at 8.4 dB, 2 dB above its samples. That one sounding went out with envelope peaks about 2 dB higher than 0.6.0's
- Now the envelope itself is held to the limit, at four times the sample rate, with the joins smoothed as before: the first four samples of each symbol's prefix are blended from the symbol before. A receiver's window starts later than that and does not see it
- Envelope peak over average: hard trim 7.4 dB (0.6.0: 9.1), gentle 9.0 dB, and a new light trim for 16-QAM 10.5 dB (untrimmed: 13 to 14). The trimming's own noise is where it was
- The ceiling is the envelope peak of 0.6.0's slow levels, 12.6 dB above the standard level, and the test that enforces it now measures the envelope. Under it the boosts go from 3.5 to 5.0 dB for levels 0 to 4, from 2.0 to 3.5 dB for levels 5 and 6, and from nothing to 2.0 dB for 16-QAM, whose peaks also come down by more than a decibel
- Thresholds recalibrated in the decoder: −11.0, −8.0, −4.5, −2.0, 0.5, 2.0, 2.5, 6.0, 8.5, 9.5, 11.0 dB. That is 1 to 2 dB lower at every level, in half-decibel steps
- A sounding from the new sender read the same in the 0.6.0 reader as in the new one, and a 0.6.0 sounding reads in the new one
- The final form through the TX-500 on 29 December, one sounding recorded on the HackRF beside it: the envelope's peak over average, taken as the level passed one time in ten thousand, was 6.9 dB for the slow levels against 8.4 dB for 0.6.0 on 26 December, and 10.2 dB for 16-QAM against 12.4 dB. The digital waveform predicted 6.8 and 10.1 dB. Power beyond the carriers was the same to within half a decibel. All 24 transmissions decoded
- In the first attempt's recording the 16-QAM transmissions measured about 21 dB where 0.6.0's measured 27 to 29 dB. With the final form they measured 24 to 26 dB, so that was the first waveform's higher peaks in the transmitter and not the recording
- A first try at that comparison, 30 December on 7.113 MHz around sunset, six soundings alternating this build and 0.6.0, read at Mojave: this build delivered 3 and 2 packets, 0.6.0 delivered 4 and 2, and the last sounding of each found nothing. The path fell by more than 20 dB in those twelve minutes, so the counts say nothing about 1.5 dB. Two packets of this build decoded alone at measured strengths below what 0.6.0 needs for them, level 0 at −11.7 dB and level 1 at −9.4 dB; that is what the change predicts, and two packets do not show it
- Those were the first Ratchet packets decoded on 40 m. Lamont, Alberta, 1,950 km, found 21 of 26 chirps in one of the soundings and no data
- For that comparison on a path that will not hold still, `--sound --compare` sends the two trims side by side: each packet's first transmission and its repeat, the same bits eleven seconds apart, go out one with each trim, and which goes first alternates from packet to packet. `--sound-read --compare` and `tools/sound-listen --compare` count what decoded from each. In simulation at a path strength of −4 dB, thirty such soundings decoded 49 packets with 0.6.0's trim and 65 with today's on slow fading, and 62 and 72 on fast; at −10 dB, 17 and 16. It takes many soundings on a marginal path to show
- First use on the air, 30 December on 7.113 MHz after dark: four comparing soundings read at Creswell, Oregon, the southern California mountains and western Montana, eleven readings and 66 pairs of transmissions. The paths were weaker than a tone beforehand had suggested and only ten transmissions decoded alone: six with 0.6.0's trim, four with today's. Too few to tell the trims apart either way; the simulation gives 17 against 16 from thirty soundings on a path that weak
- The comparison on a path of the right strength, 31 December on 14.108 MHz in late morning: thirteen comparing soundings read at Lake Chelan (tone beforehand +5.2 dB) and western Montana (+3.7 dB), 156 pairs of transmissions. Decoded from one transmission: 71 with 0.6.0's trim, 79 with today's. Levels 0 and 1 came through either way, 24 and 24, 24 and 25 of 26. The difference is at the levels on their thresholds: level 2, 16 against 21; level 4, 6 against 9
- Pair by pair, the same bits eleven seconds apart: 68 pairs decoded with both trims and 74 with neither. Of the 14 that decoded with one only, 11 were today's trim and 3 were 0.6.0's. If the trims were equal, a split that lopsided or more would turn up about one time in thirty-five. That is the first evidence from the air that the change helps, and it is one morning on one band
- Five tests sat at a signal strength where the old sender just struggled; each moved down 1.5 dB to stay on the hard case
- Protocol section 9.1 gives the procedure and the new table

### Preflight measures the receive filter

- `tools/preflight` now reports which of the TX-500's receive and transmit filters are selected, and measures how wide the receive filter is: it records three seconds of band noise through the modem and finds the edges where the noise falls away. Narrower than the 560 to 2,440 Hz the modem needs is marked NO, with which cut to move. The radio's `FL` command gives the filter's number and not its width, which is why it is measured
- Where the noise shows no edges, with no antenna or a dummy load, it says the width could not be told and goes on. `--filter N` selects a receive filter first; `--no-filter-check` skips the measurement
- The transmit filter is not checked: that would need a transmission
- Tried on the project's TX-500MP on 14.108 MHz, one run each: receive filter 1 measured 380 to 3,170 Hz and passed, receive filter 2 measured 340 to 2,220 Hz and was marked NO. Two runs on one band is a first check, not a calibration

### Why top-ups did no better than discarding on the air

- The ten soundings of 27 December gave discard and resend 27 packets, incremental redundancy 27 and Chase combining 32, where every simulation had put incremental redundancy level with Chase and well ahead of discarding. The simulator gives the same pattern once its fading is slowed. With the sounding sent through it at that morning's signal levels: on a steady path, of 16 soundings, discard 35 packets, top-ups 47, Chase 48; fading at 1 Hz, 43, 51 and 53; at 0.2 Hz, of 24 soundings, 61, 78 and 79; at 0.1 Hz, 70, 73 and 79.
- The reason is when things are sent. A top-up follows the failed packet by two seconds, and on a path whose fades outlast a transmission it lands in the same fade. A sounding's repeat follows by about ten seconds, when the path has often come back, and discarding gains from that delay as much as Chase does.
- The simulations behind the published comparisons faded faster than this path did. Their figures stand for the paths they model. How top-ups compare with whole repeats depends on how fast the path fades, and the one real path measured so far was slow.
- To be considered, and simulated before anything is built: on a slowly fading path, wait before sending a top-up, or send something else first. A station already sees how the signal moves from one transmission to the next.
- These are 16 to 24 simulated soundings a row and 10 real ones. A difference of a few packets is within what chance gives.
- That idea, simulated. One packet and five ways of following a failed first transmission went through the same 200 fading paths. On a slow fade (0.1 Hz), packets delivered of 200 at levels 1, 2 and 4: nothing more, 125, 134 and 75; top-ups at once, as the modem sends them, 174, 183 and 177; the same top-ups 10 seconds later, 184, 191 and 185; one at 10 and one at 20 seconds, 186, 193 and 189; a whole repeat at once, 187, 192 and 183; a whole repeat after 10 seconds, 189, 195 and 187. On a fast fade (1 Hz) every one delivered 198 to 200.
- So on a slow fade top-ups sent later rescue more, 59 of 75 failed packets at level 1 where sending at once rescues 49, and do as well as a whole repeat for about a third of the air time. On a fast fade waiting costs nothing. A session need not wait in silence: it can send the next packet and come back.
- That needs the receiver to keep what it has of two packets at once. Today it keeps one, and starts afresh when another packet arrives, so a 0.6.0 receiver would lose by it. Both ends have to know. To be planned, and simulated as a whole session, before anything is built.
- Simulated as a session, and it gains nothing. With acknowledgements taken as perfect and the level held, 1,600 packets a case went out one at a time, as now, and with two and three in flight, the one that had waited longest going next. On a slow fade (0.1 Hz) at levels 1, 2 and 4: 205, 439 and 773 bit/s as now; 205, 441 and 760 with two in flight; 203, 441 and 768 with three. On a fast fade (1 Hz): 253, 516 and 756; 252, 515 and 750; 253, 519 and 755. No packet was given up in any of them. The packet sent in place of the top-up goes into the same fade and fails in its turn: a fade costs the same air time whichever packet is spent on it. The single-packet figures above count what is delivered within a fixed number of transmissions, which is a sounding's rule and a one-way message's, and not a session's, which keeps going. So this will not be built. It also explains the soundings of 27 December better than the timing alone did: there a packet was allowed two top-ups or one repeat and no more.

### The transmitter measured by its own meters

- `tools/preflight FREQ --transmit-test CALL` keys the radio for about 15 seconds, has the modem send notes at 600, 1100, 1500, 1900 and 2400 Hz and an identification (`ratchet-modem --steps`), and reads the radio's meters over its serial port while each note lasts: power at each note, the SWR meter, and the supply voltage keyed and unkeyed. It complains when a note is more than 1.5 dB under the strongest, or the supply sags by more than half a volt.
- The reason: on 28 December the tone read 5 W on its 1100 Hz note and 3 W on its 1900 Hz note, where the day before both read 6 W, and with the notes swapped the readings swapped. Something in the transmit path had been changed between the two days. The radio says which transmit filter is selected and not how wide it is, so the width has to be measured, and this measures it.
- Tried on the project's TX-500MP that evening, beside a video of the radio's display. The dots are the segments of the display's power bar, about three quarters of a watt each; the voltage read as the display showed it; and the SWR meter read 5 dots with the display at 2.7 and none at 1.0 to 1.1. Four dots or more now fails the test.
- What it found: the antenna had been left tuned for another band, twice, and the radio was transmitting into an SWR of 2.7. Both transmit filters measured the same, within a dot, so the filter was not the cause of anything. Power fell by about 1 dB from 600 to 1900 Hz and 2 to 3 dB by 2400 Hz, with either filter, matched or not, at 13.8 or 14.6 V. About half of that was the modem's own (next entry). Matching the antenna and raising the supply changed the power by nothing, so the audio drive is what sets it, at about 4.5 W.
- The modem's conversion from its 8 kHz to a sound card's rate is not level: it loses 0.2 dB at 1500 Hz, 0.5 dB at 2000 Hz, 1.2 dB at 2500 Hz and 4 dB at 3500 Hz, at any card rate. Every transmission so far has gone out with its top carriers about 1 dB weak. It is put right: a short filter at 8 kHz gives back beforehand what the cubic interpolator takes, and what is sent now leaves within 0.02 dB of level to 2.7 kHz and 0.3 dB to 3.6 kHz, at 44.1, 48 and 96 kHz. Receiving needed nothing. A data transmission is about 0.3 dB stronger for it and its peaks at the sound card about 0.6 dB higher. Measured on the way: a trimmed transmission's peaks at the sound card stand 2.8 dB above its peaks at 8 kHz, because the waveform between samples rises above them; an untrimmed one's by 0.8 dB. A trimmed transmission is still 3.2 dB stronger than an untrimmed one with peaks 1.4 dB lower, so the trim holds, by less than its 8 kHz figures say.
- `--transmit-test CALL --wide` sends eight notes from 300 to 3500 Hz. On the TX-500MP in DIG, with each transmit filter in turn, the meter read 6, 6, 6, 6, 5, 5, 4 and 0 dots at 300, 500, 1000, 1500, 2000, 2500, 3000 and 3500 Hz: the same note for note. So the transmitter passes from below 300 Hz to a little over 3 kHz and nothing at 3.5 kHz, much as its receive filter measures (380 to 3,170 Hz), and is level to within one dot across the modem's band. The two transmit filters either are set alike or do not act in DIG; which is not known.
- How hard the radio is driven, measured. With the Mac's output at -5 dB, the 600 Hz note read 6 to 7 dots at DIG gain 50, 10 at 60, 13 at 70 and 16 at 80: about 5, 7.5, 10 and 12 W, rising with the square of the gain. The radio shows no ceiling up to 12 W and nothing in it holds it to its rated 10 W. The tone has no peaks, and data has: at the standard settings an untrimmed transmission's peaks reach about twice the tone's power, which is the radio's 10 W. So gain 50 is right, and more would put every data peak over the rating.
- To be considered: the trimmed levels, 0 to 4, peak at about 7 W at those settings where the untrimmed ones reach 10 W, because of what the waveform does between samples (above). They could be sent about 1.4 dB stronger with no peak higher than the radio already carries. That changes a figure both stations use when they judge a signal's strength, so it needs working out against 0.6.0 first. Trimming at a higher sample rate would get the same room another way.
- `--tx-filter N` selects a transmit filter. The preflight's advice on filters now depends on the radio: the TX-500MP's are chosen by number and their edges cannot be moved, as the original TX-500's can.
- `--tune` has the TX-500MP's built-in tuner tune on the frequency and waits for it, and `tools/sound-listen --preflight --tune` passes it on. Tried by going from 7.113 to 3.587 MHz and back: the radio reported tuning and finished within a second each time, and the test that followed read no SWR on either band. On 3.587 MHz the same drive gave 8 dots, about 6 W, where 7.113 MHz gives 6 or 7.
- That evening the tone went out on 3.587 MHz for the first time and was heard at Mojave, western Montana, Lake Chelan and Tempe, at -13.5 dB at best. On 7.113 MHz one receiver heard it, at -10.6 dB. Neither would have carried data.

### A message as pieces (experimental, first part)

- A new module, `fountain`, turns a message into numbered pieces of which any sufficient set rebuilds it. The first pieces are the message's own blocks; later ones are combinations of all of them, with multipliers that follow from the message's identifier and the piece number, so sender and receiver share nothing else. A message's identifier is the first 8 bytes of the SHA-256 of its contents, and each piece carries a 14-byte label: identifier, message length, piece number.
- The code is a dense random linear code over bytes. In 1,000 trials on messages of 1 to 59 pieces, picked at random from three times as many, every message was rebuilt from one piece more than its blocks.
- Why: a one-way sender cannot know what a receiver holds. In simulation on a slowly fading path, a message 50 packets long needed 80 to 105 packets sent this way, where sending its blocks in rotation needed 224 to 306, and two receivers pooling what they held needed 59 to 68. One simulated hour a case.

### Sending a message as pieces, and pooling what receivers heard (experimental)

- `--message FILE` sends a file one way as pieces, alone or after `--tone`, at `--level N`, with `--pieces M` and `--from N` to say how many and where their numbering starts. It identifies at the start, at the end, and at least every eight minutes. A piece is told from every other frame by its header, which a 0.6.0 station ignores, in a session and when reading a sounding.
- `--message-read FILE`, given once for each recording, pools what any number of recordings hold, from any receivers and any runs, and writes each message that comes out whole. A message is taken only if its contents give its identifier.
- Pieces that no one recording could read are tried with the recordings' soft values added together. In simulation at -7.5 dB on a slow fade, of 30 pieces sent, two receivers read 6 each and 10 between them, and 9 more came out of the two recordings added.
- Through the command line, in simulation at -6 dB: a 1,500-byte text needing 8 pieces was sent as exactly 8 to two receivers. One read 5 and the other 3, 6 between them; adding the recordings gave the other 2, and the text came back whole.
- `tools/sound-listen FREQ --message FILE` does it in one command: records on every receiver, transmits with `--transmit`, pools every recording, and compares the result with the file sent. `--how-long` lets it ask the modem how long a transmission will take.
- The format is in the protocol document, section 14.9, marked as under trial.
- Through the real transmitter, 28 December on 7.113 MHz: a 991-byte text, 6 pieces at level 1, sent as 14. A HackRF beside the transmitter recorded it, and `--message-read` read all 14 pieces and gave back the text, the same byte for byte. `tools/sound-listen --message` ran the whole of it against ten public receivers, which after dark heard next to nothing: western Montana, with the tone at -11 dB, read one piece's header.
- Over the ionosphere, 29 December (01:29 UTC on the 30th), 14.108 MHz, half an hour after sunset: the same 991-byte text, 6 pieces at level 1, sent as 14 in 100 seconds. Lake Chelan, 1,180 km, with the tone at +5.5 dB, read the headers of 13 and the contents of 6: pieces 2, 3, 4, 6, 7 and 13. Six is what the message needs, and it came back whole, the same byte for byte. This is the first Ratchet message delivered over the ionosphere, and nothing was listening for it but a public receiver.
- Three of the six were the message's own blocks and three were combinations. Blocks 0, 1 and 5 never arrived as themselves. Had the six blocks been sent in rotation over the same 14 transmissions, the transmissions that got through would have carried blocks 0, 1, 2, 3, 4 and 1 again: five of six, and no message. The path faded as the run went on: the seven pieces not read arrived 4 to 10 dB under what level 1 needs.
- One run, one receiver. Seven other receivers recorded and heard nothing, so nothing was pooled.
- Two runs, minutes later, with the tone down to +0.5 dB and the band closing: the same text at level 0, where it is 12 pieces. The first run sent 8, which cannot complete it, and Lake Chelan read all 8. The second sent 16 more, numbered on from the first, and it read 14. Read together, the two recordings gave the message from the first run's 8 and 4 of the second's. The second run's 14 were enough alone as well, so this shows pieces from two runs adding up and does not show a case where neither run would have done.
- Level 0 lost 2 pieces of 24 on a path where level 1, five minutes before and 5 dB stronger at the start, lost 7 of 13.
- Not yet tried: pooling across real receivers, which needs two that hear the same run.

### Pat

- Pat's Ratchet transport, built on Tincan's Go client, was merged into Pat's development branch on 27 December 2026 ([la5nta/pat#594](https://github.com/la5nta/pat/pull/594)). It is not in a Pat release yet, and has carried messages between simulated modems only.

## 0.6.0 (2026-12-27)

### A tone, to find out whether a path exists

- `--tone` sends an identification, ten seconds of steady tone and an identification. `--tone-read FILE` reads any receiver's recording of it: whether it was heard, how strong against the noise, how far off frequency, how much the path spread it, and which of a sounding's packets could be read at that strength. `--tone --sound` sends both in 86 seconds, and one recording can be read for both. `tools/sound-listen` takes `--tone` and `--both`.
- The reason is the first evening on the air: seven receivers answered "no sounding heard", which does not tell a dead path from one 10 dB short. The tone carries all of the transmitter's power at one frequency, 7 dB above a data transmission's average, and is looked for in a slice 1 Hz wide. In simulation it is found, steady or fading, with data at -28 dB, which is 22 dB below the slowest packet a sounding sends; its strength reads within about 1 dB and its frequency within 0.1 Hz.
- It is two notes, 1100 Hz and then 1900 Hz. A single tone at 1500 Hz, tried first, was "found" in 13 of 19 real recordings that held none: the bands are full of steady carriers. Two notes in turn, and a rule that a weak pair must sit within 25 Hz of where it was sent, brought that to 0 of 19. A pair further out, up to 450 Hz, is accepted only when strong, which is the case of an uncalibrated receiver beside its transmitter.
- Nineteen recordings is few.

### The tone on the air, and what it said

- On 26 December 2026, at midday on 7.113 MHz, the project's 10 W station sent the tone three times with eight public receivers recording. Two heard it every time, Mojave at 430 km and western Montana at 1,220 km, and a third, Lake Chelan at 1,180 km, heard it once at the edge of what the reader will claim. Each time the receivers that heard it agreed on when it started and on its frequency to a few tenths of a hertz. This is the first Ratchet transmission received over the ionosphere.
- It measured the transmitter: 0.8 to 1.1 Hz high at 7.113 MHz by three GPS-referenced receivers, which is 0.15 parts in a million. The 145 Hz of the evening before was all the HackRF's.
- It found a fault no decode could have. The radio's power meter read 3 W on the first note where a tone should drive a 10 W radio to nearly 10 W: the drive was 5 dB low, and everything sent the evening before had gone out averaging about 0.6 W. With the computer's output raised 5 dB the notes read 7 W and 3 W, and the tone at Mojave rose from about -10 dB to -4 dB in 3 kHz.
- The two notes differ by more than 3 dB at the radio's meter, so the transmit audio path loses that much between 1100 and 1900 Hz. Not yet measured properly.
- It says where data stands. Properly driven, data from this station would arrive at Mojave near -11 dB, and the modem's slowest mode needs about -6 dB. So at 10 W, at midday, on its best path, this station is about 5 dB short of the modem working at all and 11 dB short of the slowest packet in a sounding. That is the first measurement of how far a low-power station is from being able to use Ratchet, and an argument for a slower mode.

### The first frame read whole, at 1,220 km, and a reader that uses the schedule

- With the radio on an external supply, which holds 13.6 V where the battery sagged, the evening run on 7.113 MHz was heard at four receivers. Western Montana, 1,220 km away, read the station's call sign from an identification: the first Ratchet frame read whole, contents and checksum, after crossing the ionosphere. It also read five data headers. The tone reached Vermont, 4,160 km, at -23 dB. Everything within 500 km had gone, as 40 m does at night. No packet decoded: the tone put data at Montana near -15 dB, and level 0 needs -9 dB.
- A sounding is sent to a fixed schedule, so a reader that has found five or more of its preambles in the right pattern knows where the rest are. `--sound-read` now looks there for every transmission it did not find by preamble and header, and takes one when its header agrees with the header expected in that place, which needs far less signal than reading 24 unknown bits. Such transmissions are marked `*`. A station in a session knows as much about what is coming next, and the modem will be taught the same.
- In simulation the slowest packet decodes from a sounding at -13 dB on a steady path every time, where it had decoded half the time, and three times as often at -11 dB with fading: about 2 dB. On that evening's Montana recording it confirmed 13 headers where 5 had been read, and still decoded nothing, which the signal's strength explains.

### A session that knows what is due

- A station in a session now takes a header it cannot read alone for the one that was due, if it agrees well enough with one of the few that can come next: the packet in hand again, the one before it again, the next packet, or the other station identifying or leaving. That is some seventy possibilities where a header read cold is one of sixty-five thousand, and it takes about 2 dB less signal. Noise passes the test about once in four hundred tries, much as it passes the header's own checksum, and whatever follows a header has a checksum of its own. Nothing on the air changes.
- A packet at the slowest level gets up to twelve transmissions where it got six. There is no slower level to retreat to, and giving the packet up threw away everything the receiver had added together. The ninth and later carry the header's last transmission number and are the eighth again.
- Measured before building: knowing the other station's frequency offset, which a station in a session already does, is worth as much as being told exactly where a transmission starts. So nothing was needed there.
- In simulation a steady path at -14 dB carries about 38 bit/s where it carried 18, and at -16 dB about 7 bit/s where it carried none. With fading, -12 dB carries about 34 bit/s (22) and -14 dB about 10 (1). The floor is about 2 dB lower, on top of the 4 dB from trimming peaks.
- Left for later: lowering the preamble's detection threshold, which needs a long count of false alarms first.

### Through the real transmitter, and after dark

- A HackRF beside the transmitter recorded two soundings in the new form and a tone, with the radio at full power on its new supply. Both soundings gave the call sign and all six packets from their first transmission. The tone's carrier was 59 dB down, its other sideband 61 to 66 dB, and its harmonics at the recording's floor. The data signal's skirts were what the modem makes, about -20 dB within 300 Hz of the band's edge, and nothing was added by the radio. Sidebands 60, 120 and 240 Hz from the tone, 45 dB down, are mains hum from the supply or the recording's own wiring; which is not known.
- Five receivers from 1,500 to 2,220 km were added to the list for the night, when 40 m skips over everything within about 500 km. The tone was heard at Lamont in Alberta, 1,950 km, and Lincoln in Nebraska, 2,220 km. Three more soundings went out that evening. Western Montana, whose tone read -3.7 dB at its best, found 8 to 22 preambles of each and no packet: data there was about 5 dB under what the slowest level needs.
- A picture of the signal on a waterfall display is in the README.

### The first data over the ionosphere

- On 27 December 2026, late in the morning, the station sent the six-packet sounding five times on 14.108 MHz. Lake Chelan, 1,180 km, and western Montana, 1,220 km, decoded data packets from all five. These are the first Ratchet data packets read after crossing the ionosphere. The tone beforehand read +6.6 dB at Montana and predicted which levels would decode and which would not.
- Of the ten soundings those two receivers heard, level 0 (100 bytes) and level 1 (212 bytes) decoded from their first transmission in nine, level 2 (435 bytes) in six, and level 4 (881 bytes) in none. Level 4 was delivered three times: twice only by adding its repeat to its first copy, once with two top-ups or by its repeat. Levels 7 and 9 never decoded.
- Over those 60 packets, discard and resend delivered 27 (6,834 bytes), Chase combining 32 (9,678 bytes) and incremental redundancy 27 (6,946 bytes), each as the sounding counts it: one repeat allowed, or two top-ups. Building on a failed copy with a whole repeat delivered 42% more bytes than discarding it. Building on it with top-ups delivered about the same as discarding. That is not what simulation gave, where top-ups led. The likely reason is the fading seen in these recordings, 10 dB and more within seconds: a short top-up sent into a fade adds little, and a full repeat is long enough and late enough to land outside one. Ten soundings on one path on one morning cannot settle it.
- Lamont in Alberta, 1,950 km, decoded one level 0 packet from its first top-up, having missed the first transmission.
- The transmitter's offset read +3 Hz at 14 MHz against +1 Hz at 7 MHz, as an oscillator a fixed fraction off should, and rose to +5.6 Hz over twenty minutes of soundings as the radio warmed.
- The Digirig's sound card left the USB bus once, mid-sounding. The radio stayed keyed, silent, until the modem's 30-second timer released it. The modem now stops and unkeys as soon as a sound device reports that it has gone, or when the input has delivered nothing for a second. Tried by pulling the Digirig's plug during a tone: the modem stopped within a second.
- On 7.113 MHz the same day, the tone at Mojave read -11.8 dB at 10:50 local time, 10 dB weaker than at 13:08 the day before, and was not heard at 11:30, with the transmitter's power and match unchanged. Nothing decoded there. The 14 MHz soundings fell between those two runs.

### Host interface, version 2

- The host interface follows [Tincan](https://github.com/jliphard/tincan) to its version 2, which answers what the author of Pat asked for when he proposed Tincan to the Mercury modem: bandwidth, more than one call sign, liveness, and a stated rule for a host that stops reading. Everything is a new field or the one new message `Ping`; a version 1 host is served exactly as before, and all 610 checks of the version 1 test still pass against this modem.
- Bandwidth: `Welcome` lists what the modem can use, `Configure` and `Connect` choose, `Connected` reports. Ratchet has one, lists it as 1900 Hz, and refuses any other.
- Auxiliary call signs: up to four, set with `Configure`. A station called by one of them answers, identifies and says goodbye as that one for the session, and `Connected.called` says which it was. On a version 2 connection every call says who is calling, in `Connect.call_as`: the station's own call sign, or any other it may use, such as its own with the `-T` Pat adds for a radio-only session. Calling as a call sign does not make the station answer to it.
- Liveness: the modem says something to its host at least every 10 seconds, its `Status` again if nothing else. A host may promise the same in `Hello`, and one that then stays silent for three of its intervals is treated as gone: its session is aborted and the station stops listening, so a hung host program cannot leave a transmitter in a session.
- A host that stops reading was already dropped once 4 MiB waited for it; `Welcome` now says so.
- `host_test.py` checks all of it from outside, more than 800 checks in all, and the Go client in the Tincan repository has sent a file each way between two of these modems with pings and heartbeats running.

### What gives out first on a weak path, and 4 dB got back

- The tone put this station's data at Mojave near -11 to -14 dB and the modem's floor near -6 dB. Before building a slower mode we measured, in simulation, which part of a link gives out first. It was not the data. On a steady path at -12 dB a header was read 13% of the time and a preamble found 70% of the time, while the acknowledgement's tones still read 99% of the time once found, and eight added-up transmissions of the slowest packet decoded every time if the receiver was told where they began. End to end the link carried 30 to 40 bit/s at -10 dB and nothing at -12 dB. The entry above that calls the result "an argument for a slower mode" was wrong about the remedy.
- Peaks are now trimmed (protocol 9.1). A symbol's carriers now and then line up into a peak 12 dB above the average, and a 10 W radio has to leave room for it. Each symbol is clipped and what the clipping put outside the carriers is removed, so the bandwidth is unchanged; the peaks come down to about 8.5 dB and the transmission is sent 3.5 dB louder with peaks no higher than before. The slow levels lose about 0.5 dB to the clipping's own noise. QPSK at rates 3/4 and 5/6 gets a gentler trim and 2 dB; 16-QAM, which loses more than it gains, gets none.
- The preamble and the acknowledgement's tones go out 6 dB louder. Their peaks are 3 dB above their average, so they had 9 dB of room that was not being used, and they are what failed first.
- In simulation, at -12 dB on a steady path, headers read 95% of the time (13% before), preambles are found every time (70%), and a link carries about 60 bit/s (none). The floor moves from about -10 dB to -14 dB steady, and with fading from about -8 dB to -12 dB. Thresholds for levels 0 to 4 fall by 2.5 to 3 dB.
- This pays only at a transmitter limited by its peak power, which a radio rated in watts PEP is. Not yet tried on the air.
- A receiver measures more SNR on a trimmed level because it is louder, and less near 11 dB because the clipping's noise is in the way. The modem corrects for both, and the SNR it logs and reports now means the same at every level: what an untrimmed transmission would show.
- Stations on 0.5.3 and earlier read the new signal unchanged. Mixed pairs choose levels less well, because the older station does not know the slow levels are louder.
- Tried on the air the same afternoon, on 7.113 MHz with the same eight receivers. Mojave, at 430 km, found 19 preambles and read the headers of eight data transmissions, where every earlier run had found no preamble on any distant receiver. These are the first Ratchet data headers read after crossing the ionosphere. Western Montana found ten preambles and Oregon one. No packet decoded: measured from the recording, data reached Mojave near -12 dB, and the slowest packet a sounding sends, level 2, needs -3 dB. Level 0 needs -9 dB, and a sounding does not send it.
- Data arrived 3 to 4 dB weaker than the tone had predicted, and the receiver's own SNR figures read 3 to 5 dB lower still at that strength. The second is a known bias of the estimate on weak signals. The first is open: the tone's second note has read weaker than its first every time, at the radio's meter and at the receivers, but a recording made beside the transmitter on 25 December shows its audio path flat to within 2 dB. `--tone-swapped` sends the notes the other way round to tell a radio that is weaker at 1900 Hz from one that loses power while it stays keyed.
- The radio was on its battery, and its supply voltage fell while it transmitted. That is the weaker second note, and it means every figure measured on the air so far understates the station: the tone's first note goes out at nearly full power and what follows does not. The next runs use an external supply.
- A sounding now has six packets: levels 0 and 1 go out before the four there were, so a path too weak for level 2 can show a decode. It lasts 104 seconds where it lasted 70. The four older packets are unchanged and keep their numbers, so 0.5.3 reads them from a new sounding and this version reads an older recording, saying that it is one.
- On the fourth run of the tone, Mojave read -6.8 dB, western Montana -14.3 dB and Crooked River Ranch in Oregon, at 790 km, heard it for the first time at -20.3 dB.

### A station made ready by one command

- `tools/preflight` gets a Lab599 TX-500 on a Digirig, on a Mac, ready to transmit: it checks that the sound card is there, sets the computer's levels for it in decibels, asks the radio how it is set and puts right its mode, frequency, power and DIG gain, and starts `rigctld`. It transmits nothing. Each of those was got wrong by hand on the first evening.
- `tools/mac-audio.swift` reads and sets one sound device's level on a Mac, by name, in decibels. macOS's own controls act on the selected output, which is usually the speakers, and show no numbers.
- `tools/sound-listen --transmit` starts the transmission itself once the receivers are recording, so one command records, sends and reads.
- The preflight script's radio commands were tried against a stand-in for the radio, and have since run on the radio.
- The protocol gains section 14.8.

### Corrections

- The guide said to judge transmit drive on the Lab599 TX-500 by its ALC meter. On that radio the ALC is protection against a bad antenna match and says nothing about drive. The entry now says so, and what to go by.

## 0.5.3 (2026-12-25)

### The first time through a radio

- A sounding went from the modem through a Digirig, a Lab599 TX-500MP at 10 W and an antenna on 7.110 MHz, and was recorded by a HackRF in the same house. Read back, it gave the station's call sign from both identifications, all sixteen data transmissions at about 30 dB, and all four packets from their first transmission, the fastest included. That is the first Ratchet signal to pass through a real transmitter and a different receiver. It is a path of a few metres with no ionosphere in it, so it says the signal survives the radio and says nothing about fading.
- The same evening seven public receivers 220 to 4,160 km away recorded three soundings from that station and heard none of them. The first two went out with almost no power because the radio's own input gain for data was set low; the third was at full drive. A 10 W radio sends this signal at about 2 W on average, because the signal's peaks are about ten times its average, and that was not enough on those paths at that hour. Nothing has yet been decoded after crossing the ionosphere.
- The HackRF was 145 Hz off frequency, and the modem as it stood could not read the recording: it found all eighteen preambles and no headers. Hence the next change.

### Recordings from receivers that are off frequency

- `--sound-read` and `--replay` now read a recording whose receiver was up to about 390 Hz off frequency. A live station follows a signal up to about 94 Hz either way, which covers any radio's dial; an inexpensive software receiver can be 150 Hz out at 7 MHz. A recording that cannot be read as it is, is moved by 150 or 300 Hz either way until a call, an answer or an identification in it reads whole, then read from there. `--sound-read` says how far the recording was off and that it was moved.
- This needs one control frame in the recording to be readable. A recording too weak for that is read only where it was sent.
- Checked on the recording above, which now reads without help, and in simulation at offsets of -330 to +360 Hz. Over six fading paths, reading 150 Hz away delivered the same packets as reading in place.

### The project's own station

- The Lab599 TX-500 entry in the tester's guide is now from experience: keying through the Digirig's control line, the radio's data input gain, where macOS keeps the volume that matters, and setting power from the computer. The other radios' entries are still from manuals.

### The host interface becomes Tincan

- The host interface has moved to a repository of its own, [Tincan](https://github.com/jliphard/tincan), with its specification and a Go client whose message types are generated from the schema. Nothing on the wire changed: a 0.5.2 modem is a Tincan modem.
- The Winlink client Pat, on a working branch, has delivered messages between two Ratchet modems through the simulated ionosphere at 14 and 6 dB. A call nobody answers, a transfer aborted halfway and sent again, and a modem restarted under a listening Pat all behaved. Nothing has been on the air.
- The suggestion for a single-connection, protobuf host interface came from Martin Hebnes Pedersen (LA5NTA), Pat's author.

### Sounding: a test that needs one station

- `--sound` sends a fixed sequence, one way, in 70 seconds: an identification, four known packets at levels 2, 4, 7 and 9, and an identification again. Each packet goes out as its first transmission, the two top-ups incremental redundancy would send, and the repeat Chase would send. Nothing answers: the header carries a mark that every station in or out of a session takes for unreadable.
- `--sound-read FILE` reads any receiver's recording of that sequence and says what was heard of each transmission, which packets decoded from which combinations, and what discarding, Chase and incremental redundancy would each have delivered over that path. One station and a public receiver can now compare the three on a real path.
- In simulation over twelve fading paths at 4 to 13 dB, 30 of 48 packets decoded by discard and resend, 42 by Chase and 42 by incremental redundancy. Through what a KiwiSDR does to the audio the same recordings gave 29, 41 and 41, and with automatic gain control 29, 40 and 40. Nothing has been tried on the air.
- It compares the ways of repeating on packets at fixed speeds. A session also chooses its speed, which a sounding does not, so these are not session throughputs.
- The protocol gains section 14.7 and the meaning of mode 3 in the header. Nothing else about it changes: 0.5.2 stations work with this one, and log a sounding as frames with unreadable headers.

### Hearing your own signal somewhere else

- `tools/sound-listen` records a sounding on several public KiwiSDR receivers at once, through the KiwiSDR project's own recording program, and reads each recording: one transmission, several paths. With `--survey` it records WWV instead and reports each receiver's tuning error and filter. `docs/receivers.md` lists receivers that have worked.
- Two real KiwiSDR recordings, of WWV, have been read by the modem without trouble: 16-bit, 12,000 samples a second. One receiver was 0.02 Hz off frequency and the other 0.44 Hz. Neither held a sounding, so reading a real one is still untried.

- `--replay` reads any ordinary WAV file, not only the modem's own recordings: 8, 16, 24 or 32-bit whole numbers or 32-bit floating point, one channel or several (the first is used), at 8 kHz or any higher rate. A recording made by another receiver, such as one of the public KiwiSDR receivers, can be decoded directly.
- Checked in simulation: a recording of ten calls, put through what such a receiver does to audio (12 kHz, 300 to 2,700 Hz, 16 bits, with and without automatic gain control), gave all ten calls back. So did the same audio with the receiver's clock 100 parts in a million fast and slow, which is the first check that a sound card running slightly off speed does no harm. No file from a real receiver has been tried.
- The tester's guide says how to listen for your own transmission on a distant receiver.

## 0.5.2 (2026-12-23)

No change to the modem or the protocol: a station running 0.5.2 works with one running 0.5.1. This release brings the downloads up to date with the documents.

### Programs

- When a `--test` run ends, the program now says to email the folder to test.hf.ratchet@proton.me or attach it to an issue. The programs of 0.5.1 named only the issues page.
- The tester's guide packed with each download is the current one.

### Documents

- The README is now a front door: what Ratchet is, how to help test it, how to try it without a radio, and what has been found. The explanation it used to carry is in `docs/report.md`, where it already was.
- `ROADMAP.md` is rewritten as a list of open questions. The old one described work finished weeks ago.
- `CONTRIBUTING.md` says how to send test results and changes. Its rules about VARA material are unchanged.
- Out-of-date statements about tuning error removed from the report, the protocol and the modem's README.
- Testers can find each other without anyone in between: a test partners board and a test results board in the repository's Discussions, each with a form, and the README and the guide point to them.
- The tester's guide has settings for common radios: Icom IC-7300 and IC-705, Yaesu FT-991A, Xiegu G90 and Lab599 TX-500 with a Digirig. They are taken from the makers' manuals and Hamlib's list of radios and none has been tried on the air.
- The README opens with a short "How to help": two commands, example frequencies for US stations, and where to send the result.
- The tester's guide says how to rehearse alone into a dummy load, and how to decode your own transmission with a second receiver. The decoding part was checked in simulation: a listener with a different call sign logs each call it hears and stays silent.
- Test results can be sent by email, to test.hf.ratchet@proton.me. The README and the tester's guide say so.

## 0.5.1 (2026-12-23)

### For a first test on the air

- Radios tuned apart. Two radios are never on exactly the same frequency, and until now the modem assumed they were: 3 Hz of offset made a 30 dB signal read as 7 dB, and 8 Hz left nothing. In a session the receiver now measures the offset of every transmission, up to about 100 Hz either way, and takes it out, along with the shift in timing that an offset gives the preamble. Eighty simulated sessions at random offsets up to 80 Hz took the same time as the same sessions with none. Without call signs nothing changes.
- `--test`: one command per station for an on-air test. It sends a known file each way, checks what arrives, and leaves a folder with a log of every frame and a recording of what the receiver heard.
- Programs to download. A workflow builds `ratchet-modem` and `ratchet-channel` for Linux, macOS and Windows when a version is tagged. It has not run yet: this release is its first trial.
- `docs/testing-on-air.md`, a guide for testers: what to connect, how to set levels, what to run, what to send back.
- `ratchet-channel --offset HZ` simulates two radios tuned apart.
- Still true: nothing has been tried with a radio.

### The room, after 0.5.0

- One run through a laptop's loudspeaker and microphone had the receiver of 0.5.0 slower than the one before it (1,521 against 1,814 bit/s, minutes apart, both losing most first transmissions at the top level). The next run of the same code went through without a single repeat, at 2,309 bit/s. The room varies from run to run by more than the receivers differ.
- That clean run was recorded and decoded again with noise added, by both receivers, on identical audio: the new one decoded 71 of 144 top-level frames across four noise levels and the earlier one 63. On this evidence the new receiver is no worse in a real room, and the slow run is not explained.
- The recording shows why the room is touchy. The microphone's own noise is 37 dB below the signal, yet the receiver reports 20 dB: what limits the link is distortion and reverberation, not noise. The top level needed about 15 dB there, against 12.5 dB on a clean simulated channel, which leaves little to spare.
- `--record` writes what a station hears to a WAV file and `--replay` decodes it again, so that a transfer over a real path can be studied afterwards. `run_acoustic.sh` takes `--record` for its receiver. Recordings are kept out of the repository by `.gitignore`: one made through a microphone holds whatever else was audible.

## 0.5.0 (2026-12-23)

### Receiver

- The channel estimate is fitted across frequency by least squares, for a spread of path delay the receiver picks for each transmission, where it used to draw straight lines between pilots. Nothing on the air changes.
- The thresholds of eight of the eleven levels fall by 0.5 to 1 dB.
- With two paths 2 ms apart, the old receiver could not use its fast levels at any SNR. On the poor-multipath profile at 20 dB the baseline rises from 675 to 1,657 bit/s and incremental redundancy from 1,664 to 2,446.
- Every published figure is rerun. The better receiver helps the baseline most, so hybrid ARQ's gain is smaller than reported before: 58%, 39% and 25% at 0, 6 and 12 dB for incremental redundancy, where it was 59%, 47% and 38%; 27 to 32% with bursts, where it was 35 to 38%.
- The room measurements (`rooms.tsv`) are not rerun.

### Chase repeats

- A Chase repeat now puts its bits on other carriers than the transmission before it. It used to put the same bits on the same carriers, so those under a narrow interfering signal stayed under it and combining gained nothing there. This changes what Chase mode transmits from the second transmission of a packet on; discard and incremental redundancy are untouched, and their figures are identical.
- With an interfering signal in the band Chase carries 20 to 85% more than before (729 to 1,259 bit/s in the case that prompted it). Without one it is unchanged within 3%.
- It had looked as if plain discard beat Chase under interference. Most of that was the margins: discard's default is 4 dB more cautious, and with the same margin the three modes were level.
- With part of the band jammed, the levels no longer fail in order: the lightly coded ones (rates 3/4 and 5/6) fail at an SNR where 16-QAM at rate 1/2 gets through, and one margin for all levels cannot say so.
- `--learn-levels`, off by default: the receiver also keeps a margin for each level, raised when that level fails although the SNR measured on the failed transmission says it should have worked. With an interfering signal in the band this adds 29% for discard, 10% for Chase and 2% for incremental redundancy over six cases. Without one it is within 2% for discard and Chase and costs incremental redundancy 0.5% on average, 4% at worst. Measured by `margins 900 2 levels`, in `modem/results/levels.tsv`. With the option off, all 60 cases are identical to before.

### For on-air tests

- Sound devices can be chosen by name: `--audio-in`, `--audio-out`, and `--list-audio` to see them.
- Keying a transmitter through Hamlib's `rigctld` (`--rigctld`, with `--ptt-lead-ms` and `--ptt-tail-ms`). The modem unkeys when it starts, when it stops and when it is interrupted, and never holds the transmitter keyed for more than 30 s.
- A tone before each transmission for radios keyed by VOX (`--vox-tone`).
- `modem/ptt_test.py` checks keying against a stand-in for rigctld. None of this has met a radio.
- `profiles` takes a Doppler spread and a delay, to measure a channel of your choosing.

### Direction

- Ratchet is a research project and says so in the README: measurements and code that reproduces them, with no support and no plan to seek gateway adoption.
- A new measurement, `cargo run --release --example profiles`: the three repeat modes on white noise, good multipath (0.5 ms, 0.1 Hz) and poor multipath (2 ms, 1 Hz) from 0 to 20 dB. Results in `modem/results/profiles.tsv`.

### Host interface

- The host interface is built. `ratchet-modem --host-port 7300` waits for a host program, which sets the call sign, listens or calls, sends and receives, and closes, all over one connection of Protocol Buffers messages (`docs/host-interface.md`, `docs/host.proto`).
- The modem encodes and decodes the messages with its own code and still has no dependencies. That code is tested byte for byte against 60 messages written by the standard Protocol Buffers library.
- An example host in Python, `modem/host-example/ratchet_host.py`, and `modem/run_host.sh`, which runs two of them against two modems and the simulated ionosphere.
- `modem/host-example/host_test.py` checks the interface's rules from outside on every message: refusals, a full queue, data both ways, `Disconnect` with data still queued, `Abort`, an unanswered call, a host that vanishes. It needs Python and is not part of `cargo test`.
- A running station takes commands: call, listen or not, abort, identify now, and settings. A station is no longer a caller or a listener for life: the same one can take a call, then make one.
- A station told to leave at once sends one goodbye, and reports what the other station confirmed.
- A station that missed the goodbye is told again when it next identifies. In 400 stress exchanges with deaf spells none ended with a station timing out, where ten of 2,200 had before.
- The key lead: a set time between deciding to transmit and the first sample, 50 ms for a host unless it asks otherwise, so that the host can key a transmitter. Tested at 50 and 300 ms.
- Changes to the draft: `Progress.delivered` may step back when a false acknowledgement is repaired; `CLOSED_BY_HOST` no longer promises that nothing was lost, the counts say; `Heard` reports every control frame decoded.
- Not yet tested: the host port with a sound card, any real host program, and keying a real transmitter.
- The one-way regression grid is still identical in all 84 cases.

### Short messages and verified delivery

- Short packets. In a session a message of up to 364 bytes goes in a packet a quarter of a frame long. A short exchange takes about 2.3 s per message at 20 and 6 dB and 3.8 s at 0 dB, where it took about 7 s.
- A count of bytes received, under a checksum, in every control frame. A station that learns the other has fewer of its bytes than the acknowledgements led it to believe sends them again, and a station checks the count before it closes a session. A stream with a hole in it is now repaired where it used to end the session.
- Acknowledgements are checked more strictly in a session, so that the other station's data is not mistaken for one. A stress run had shown exactly that: a falsely heard "accepted" lost 62 bytes without any sign.
- A session that closes without the last bytes being confirmed says so: "closed, delivery not confirmed".
- A false preamble heard while a station waits before repeating no longer makes it transmit at once, which had put two stations in step for good in one stress case.
- Sixteen tests of sessions and two-way data. One-off stress runs of 2,200 exchanges, with both stations deaf at random for up to 20 s on channels down to 0 dB, lost no byte and stalled nowhere; ten ended with one station timing out, having been deaf through the other's goodbye.
- The one-way regression grid is still identical in all 84 cases.

### Modem

- Sessions. Stations given call signs (`--mycall`, and `--call` for the sender) open a session with a call and an answer, and close it with a goodbye from each. A listener answers only calls addressed to it.
- Station identification. The frames that open and close a session carry both call signs in plain text, and both stations identify at least every ten minutes.
- An idle session is kept alive, and a station that hears nothing for two minutes says goodbye and leaves.
- Control frames, the new frame type that carries all of this, are as robust as the slowest data level.
- Data in both directions. Inside a session either station may send. One has the turn at a time: it passes with the last packet of a message, and a station with nothing to send offers it, at intervals that grow from 1.5 to 30 s. Either station may close the session.
- Recovery when the handover goes wrong: a lost acknowledgement, two stations that each believe they have the turn, or neither. The turn changes hands only on a packet whose checksum is good.
- A session ends, and says why, if a station finds a hole in the byte stream. It never hands its host one.
- Digital silence, as from a muted sound device, is no longer read as a valid header.
- Without call signs nothing changes, on the air or in any figure: the 84 cases of the regression grid are identical.
- Fourteen tests of sessions and two-way data, among them 60 exchanges with each station deaf at a random moment. One-off runs of 900 such exchanges on steady and fading channels, with deaf spells of up to 20 s, lost no byte and stalled nowhere.

### Known limits

- Nothing has been tried with a radio: keying, device selection and the whole modem have met only simulations, stand-ins and a loudspeaker.
- Two radios some hertz apart in frequency are not allowed for.
- The room measurements are from before the new channel estimate.
- Data transmissions carry no address, so a station in a session acknowledges data from a third station on the same frequency.
- A station cannot ask for the turn while the other is sending.
- A message just too long for a short packet costs a full frame, about 7 s.

## 0.4.0 (2026-12-22)

The project is renamed Ratchet, and the receiver learns to cope with interference. Simulation and bench use only; not for use on the air.

### Renamed

- The project is now Ratchet, and the repository is `jliphard/ratchet-hf`. A ratchet turns one way only: a failed transmission is kept and built on. The earlier name leaned on another modem's; this one describes what the modem does. Nothing is encrypted.
- The programs are `ratchet-modem` and `ratchet-channel`, and the library is `ratchet-core`. `sim/braza_sim.py` is `sim/ratchet_sim.py`.
- The audio socket's opening bytes are `RATCH` and interface version 2, where they were `BRAZA` and version 1. Programs from before and after this release do not connect to each other.
- Nothing transmitted has changed. The waveform, framing and seed constants are as in 0.3.0.

### Modem

- The receiver weighs each symbol by its own noise. Until now one noise figure covered a whole frame, so the symbols hit by a short burst of interference were trusted as much as the clean ones. Their wrong values spoiled the frame, and in the combining modes they spoiled the stored copy that later transmissions were added to. A symbol with more than 2.5 times the frame's usual noise is now given its own, larger, noise figure.
- The SNR the receiver reports leaves out symbols hit by a burst. A frame that lost one second to a burst used to report about −5 dB on a 20 dB channel, and the receiver then asked for the slowest level.
- After a preamble that leads to no readable header, the receiver resumes its search 20 ms past the false start. It used to skip the whole header length, 1.24 s, and so missed a real frame starting inside that stretch.
- Tests that fail if one burst costs more than about one frame, or if a station that hears its own reply late leaves the next frame unanswered.
- `examples/burst.rs` measures what one burst costs at each point of the frame cycle. Its output is in `modem/results/burst.txt`.

### Narrow interfering signals

- The receiver measures noise for each carrier as well as for each symbol. It used one figure for all 61 carriers, so a signal spoiling three or four of them was trusted like the rest. A steady signal 100 Hz wide and as strong as the wanted signal cut a 20 dB channel from 2900 bit/s to between 60 and 122; it now leaves 811 to 1633. A carrier 10 Hz wide left 4 to 42 bit/s and now leaves 769 to 1446.
- A pilot under an interfering signal is left out of the channel estimate, and the reported SNR counts each carrier at its own noise.
- Fading, steady and burst channels without such a signal are unchanged. The simulated room gains 8 to 43%.
- `margins ... interferer` runs these cases; results are in `modem/results/interferer.tsv`, with the earlier receiver's in `interferer-before.tsv`. A test fails if a strong tone in the band stops the link.
- Open: under a strong steady interferer discard beats Chase, which is not yet understood.

### What went wrong in the room

- Two stations sharing a loudspeaker and microphone hear their own transmissions a little late. The last 15 ms of a "not accepted" reply asking for level 10 passes for a frame preamble. The receiver then spent 1.24 s reading a header that was not there, and the sender's real repeat, which began inside that stretch, went unanswered. In a run with a television playing, six of eight "not accepted" replies were followed by exactly this: 22 transmissions for 8 packets.
- This cost the modes that repeat most. It explains much of the room result reported in 0.2.0 and 0.3.0, and most of what the simulated room was showing, which 0.3.0 put down to echo. In the simulated room, with default margins, discard goes from 1376 to 1863 bit/s, Chase from 1406 to 1653 and incremental redundancy from 1930 to 2492.
- Measured in the same room with the television on, before and after: 1067 bit/s with 22 transmissions for 8 packets, then 1957 bit/s with 12. The false starts still happen, four in the second run, but each real frame was read 0.4 s later and none went unanswered.
- It does not arise between two radios, where a station does not hear itself. Fading, steady and burst channels are unchanged to the last digit.

### Measured

- One 1 s burst on a steady 20 dB channel used to cost about 12 s in discard mode (a failed frame, then a frame at the slowest level) and about 12 s with incremental redundancy (three further transmissions). It now costs one frame, 6 s, in discard mode, and 2 to 6 s with incremental redundancy. Chase is unchanged at 6 s.
- On channels with repeated bursts, throughput rises by 7 to 50%. On steady and fading channels it is unchanged within 2%. `modem/results/default-and-learned.tsv` is updated; the 0.3.0 values are in that release.
- With repeated bursts, incremental redundancy carries 35 to 38% more than discard (2251 against 1673 bit/s, and 1547 against 1123).

## 0.3.0 (2026-12-21)

A fairer baseline, corrected figures, and corrections to what 0.2.0 said about the room. Simulation and bench use only; not for use on the air.

### Modem

- Discard mode follows the receiver after a failure. It used to repeat a failed frame at the same speed level; it now resends the bytes at the level the receiver asks for. This makes the baseline 10 to 20% faster at 6 and 12 dB on fading channels.
- `--learn-margin`: the receiver steers its safety margin so that a set share of first transmissions fail. Off by default; `run_acoustic.sh` turns it on.
- `examples/margins.rs` measures throughput for every mode and margin on steady, interrupted, fading and reverberant channels. Its output is in `modem/results`.

### Changed figures

- Because the baseline improved, and because figures are now averaged over thirty simulated minutes instead of one file transfer, the tuned results at 0.2 Hz Doppler spread are 195, 311 and 311 bit/s at 0 dB (Chase +59%, incremental redundancy +59%), 519, 671 and 763 bit/s at 6 dB (+29%, +47%), and 1091, 1321 and 1509 bit/s at 12 dB (+21%, +38%). Release 0.2.0 reported +55% at 0 dB and +67% at 6 dB for incremental redundancy.

### Corrections

- The 0.2.0 notes put the room result down to the channel being steady. Simulation does not support that: on steady noise, with or without bursts of interference, the negative margins still win. A simulated room with strong echo reproduces it, but the real room, once quiet, ran every mode at the top level without a failure (2307 and 2321 bit/s for incremental redundancy and discard). The losses came with the television on and their cause is not pinned down.
- A later run was reported as "RECEIVED FILE DIFFERS". The transfer was correct: the file being sent was edited on disk while the test ran.
- The 0.2.0 notes called Chase's extra transmissions in the room unexplained. The counts show two packets abandoned after six failed transmissions each.

### Measured in a room

- With no other sound in the room, SNR held at 21 dB and every frame decoded first time at the top level in all three modes: 2307 to 2321 bit/s for a 13 kB file.
- One notification beep from the same computer cost four extra transmissions, about 27 s, two of them frames whose header could not be read. Lost headers appear in every run that went badly and are the next thing to examine.
- The learned margin has not yet met real interference.

## 0.2.0 (2026-12-21)

The modem leaves the simulator for the first time: two stations can talk through a room. Simulation and bench use only; not for use on the air.

### Modem

- Sound-card audio, behind the `soundcard` build feature: with `--audio` a modem uses the default speaker and microphone, and two modems on one computer can talk through the room (`modem/run_acoustic.sh`).
- Sample-rate conversion between a sound card's rate and the modem's 8 kHz.
- The receiver measures noise inside the band as well as above it, so that echoes and interference lower its SNR estimate.
- The receiver learns its safety margin from results: repeated failures of a packet raise it, quick successes lower it. Plain repeats no longer stall against a steady echo.
- Results no longer depend on which modem connects to the channel simulator first.
- A test that runs two stations sharing one speaker and microphone in a simulated reverberant room.

### Changed figures

- With the receiver changes above, the tuned results at 0.2 Hz Doppler spread are 172, 290 and 266 bit/s at 0 dB and 451, 671 and 754 bit/s at 6 dB, for discard, Chase and incremental redundancy. Release 0.1.0 reported 186, 293, 291 and 493, 671, 727.

### Measured in a room

A first test on real hardware: a MacBook Pro's built-in speaker and microphone, with a television playing in the room. A 12 kB file was sent once in each mode, with default margins. All three arrived intact.

| Mode | Throughput | Transmissions for 7 packets | Frames or acknowledgements lost |
|---|---|---|---|
| Discard | 2207 bit/s | 7 | 0 |
| Incremental redundancy | 1090 bit/s | 18 | 2 |
| Chase | 794 bit/s | 19 | 5 |

The classical scheme was twice as fast as either form of hybrid ARQ. One run per mode with changing interference is too little to rank them, but the direction has a plain explanation. The room is a steady channel at about 20 dB with no fading, so nothing the sender is told goes stale. A cautious margin then picks a level that works every time, and the negative margins that pay on a fading channel pick levels that fail on the first try whenever interference lowers the SNR. This result says nothing for or against the HF case, which rests on fading. It does show two faults in this version:

- The default margins for Chase and incremental redundancy are wrong for a steady channel.
- The receiver's learned margin backs off only after a packet fails twice, so it learned nothing from packets that needed one repeat.

Chase also lost five frame headers where discard lost none. That is unexplained.

### Known limits

- Sound-card audio uses the default devices only, with no device selection and no transmit keying. Its only test on real hardware is the one described above: one computer, one room, five transfers.
- Carrier frequency and sample rate are assumed exact.
- Data flows one way per session.
- No station identification and no connection setup.

## 0.1.0 (2026-12-21)

First release. Simulation and bench use only; not for use on the air.

### Analysis and simulation

- Technical report: the ionospheric channel, automatic repeat request, the timing mismatch between fading and speed selection, and results (`docs/report.md`).
- Link-level simulator of a generic adaptive HF link, comparing discard, Chase combining and incremental redundancy (`sim/braza_sim.py`).
- Sensitivity runs over channel realisations, ladder spacing, capacity gap, code rate and level-change limits, and the ten ITU-R F.1487 test channels (`sim/sensitivity.py`).
- Sample-level test modem in Python (`sim/modem.py`).

### Modem

- Three Rust programs with no outside dependencies (`modem/`): two stations and a simulated two-path fading channel, exchanging 8 kHz audio over local sockets.
- OFDM waveform: 61 carriers in 1.9 kHz, 5 s frames, pilot-based channel estimation.
- Rate-1/3 convolutional code with soft-decision Viterbi decoding; 11 speed levels from QPSK rate 1/12 to 16-QAM rate 5/6.
- Chirp preambles for frame detection; tone-burst acknowledgements.
- Stop-and-wait repeat in three modes: discard, Chase combining, incremental redundancy.
- Speed adaptation from the receiver's measured SNR.
- File transfer from the command line and a local data port for byte streams.
- Protocol specification (`docs/protocol.md`) and interface specification (`docs/interface.md`).

### Known limits

- The audio path is a socket to the simulator; there is no sound-card support yet.
- Carrier frequency and sample rate are assumed exact.
- Data flows one way per session.
- No station identification and no connection setup.
