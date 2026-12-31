# Receivers that have worked

Public KiwiSDR receivers that someone on the project has recorded from, and what the recording showed. Use it to pick a receiver for a [sounding](testing-on-air.md#sound-the-path-alone). Many receivers on the public lists do not answer, are full, or refuse recordings, so one that worked last week is a better bet than one picked from the map.

These belong to the people who run them and are shared as a courtesy. Connect shortly before you need one, record, and leave.

| Where | Address | From San Francisco Bay, about | Filter as recorded | Tuning error | Notes |
|---|---|---|---|---|---|
| Ukiah, California | `http://22049.proxy.kiwisdr.com:8073` | 220 km | as asked | 0.00 Hz | |
| Washoe Valley, Nevada | `http://96.38.139.10:8073` | 300 km | as asked | 5.5 Hz high | Not locked to GPS, by the look of it. Well inside what the modem allows for. |
| Mojave Desert, California | `http://21214.proxy.kiwisdr.com:8073` | 430 km | as asked | 0.05 Hz low | |
| Crooked River Ranch, Oregon | `http://kk6pr.ddns.net:8077` | 790 km | as asked | 0.08 Hz low | |
| Tempe, Arizona | `http://22738.proxy.kiwisdr.com:8073` | 1,020 km | as asked | 0.00 Hz | |
| Lake Chelan, Washington | `http://k7abj.proxy.kiwisdr.com:8073` | 1,180 km | as asked | 0.75 Hz low | |
| Western Montana (W0AY) | `http://22033.proxy.kiwisdr.com:8073` | 1,220 km | as asked | 0.15 Hz high | |
| Berthoud, Colorado (K0LTO) | `http://w0air.ddns.net:8073` | 1,500 km | 250 to 2,750 Hz | 0.12 Hz low | |
| Northern Colorado | `http://149.106.103.200:8073` | 1,510 km | 250 to 2,750 Hz | 1.1 Hz low | |
| Lubbock, Texas | `http://skhicks.proxy.kiwisdr.com:8073` | 1,880 km | 200 to 2,800 Hz | 0.09 Hz low | Records at 20,250 samples a second, which the reader takes as it comes. |
| Lamont, Alberta (VE6JY) | `http://ciw321.cfars.ca:8173` | 1,950 km | 250 to 2,750 Hz | 0.02 Hz | A second receiver at the site is on port 8174. |
| Lincoln, Nebraska (K0IDT) | `http://k0idt-kiwi2.ddns.net:8074` | 2,220 km | 250 to 2,750 Hz | 0.07 Hz | |
| Shrewsbury, Vermont (K1VL) | `http://sdr.k1vl.com:8077` | 4,160 km | as asked | 0.02 Hz | Session time is limited. Several receivers at this site. |

The five from Colorado to Nebraska were added on 2026-12-27 (UTC) for the night, when 40 m skips over everything within about 500 km and favours 1,000 to 3,000 km; their distances are worked out from the town named. The rest were checked on 2026-12-25 (UTC) with `tools/sound-listen --survey 4999`, which asks for a filter of 300 to 2,700 Hz; "as asked" means the recording showed that filter. They write 16-bit, single-channel WAV files at about 12,000 samples a second (the file says 11,998 or 11,999), which `--sound-read` and `--replay` take as they are. Automatic gain control was on.

## Nearer in, and for the night

Added on 2026-12-31 (UTC), when the receivers above heard little after dark. Checked the same way on 4,999 kHz; all gave a filter of 250 to 2,750 Hz. Distances are worked out from the town named and are rough.

| Where | Address | From San Francisco Bay, about | Tuning error | Notes |
|---|---|---|---|---|
| Point Reyes, California (KPH) | `http://kphsdr.com:8073` | 60 km | 0.45 Hz high | |
| San Jose, California (W6REK) | `http://sybil.yak.net:8073` | 60 km | 0.10 Hz high | Covers 0 to 15 MHz only. |
| Lodi, California | `http://22036.proxy.kiwisdr.com:8073` | 110 km | 0.03 Hz low | Listed as "Lodi Farm"; taken to be Lodi, California. |
| Culver City, California | `http://23085.proxy.kiwisdr.com:8073` | 520 km | 0.10 Hz high | |
| Southern California mountains (WA7CCA) | `http://socalmtns.proxy.kiwisdr.com:8073` | 550 km | 0.15 Hz high | Site not stated. Read a call sign on 7 MHz after dark on the day it was added. |
| Creswell, Oregon (K9CZI) | `http://k9czi-1.proxy.kiwisdr.com:8073` | 700 km | 0.35 Hz high | Likewise. A second receiver is at `k9czi-2`. |
| New Plymouth, Idaho (K7SPS) | `http://21426.proxy.kiwisdr.com:8073` | 850 km | 0.05 Hz high | |
| Government Camp, Oregon | `http://21113.proxy.kiwisdr.com:8073` | 870 km | 0.15 Hz high | |
| Beaverton, Oregon (K7CMA) | `http://21613.proxy.kiwisdr.com:8073` | 870 km | 2.2 Hz high | |

Two that answered and are left out of the list: Irvine, California (`22161.proxy.kiwisdr.com:8073`) sat 34 Hz high, and Mountain House, California (`73.66.163.172:8073`) 26 Hz low and stopped after 13 seconds.

A receiver a few tens of kilometres away is not a strong one. The project's station, 5 W into a short vertical, was 8 to 17 dB under the noise at Point Reyes and San Jose on 3.6 and 7 MHz.

## From a browser only

These close the connection on `tools/sound-listen`, most likely because their owners do not admit automatic clients. They can still be used by hand: tune in a browser, record with the receiver's own button, and read the file with `--sound-read`.

| Where | Address | Notes |
|---|---|---|
| Grande Prairie, Alberta (VA6MPJ) | `http://172.219.42.8:8073` | Asks for a call sign, then records well. Recorded by hand: filter about 200 to 3,000 Hz whatever is typed after the frequency, tuning 0.44 Hz low. |
| Oakland, California (KN6TYF) | `http://bayarea.proxy.kiwisdr.com:8073` | Not tried by hand. |
| Northern California (KR6LA) | `http://kr6la.proxy.kiwisdr.com:8073` | Not tried by hand. |
| Northern Utah, no. 2 | `http://kiwisdr2.sdrutah.org:8074` | Not tried by hand. |
| Northern Utah, no. 1 | `http://kiwisdr1.sdrutah.org:8073` | Not tried by hand. |
| College Place, Washington (KB7GF) | `http://22959.proxy.kiwisdr.com:8073` | Not tried by hand. |
| Eureka, Montana | `http://sdr2.eurekasdr.org:8074` | Not tried by hand. |
| Rocky Mountain House, Alberta (VE6DDD) | `http://ve6ddd.proxy.kiwisdr.com:8073` | Not tried by hand. |
| Crowley, Texas (W2DB) | `http://22969.proxy.kiwisdr.com:8073` | Not tried by hand. |
| Republic, Missouri (N0BQV) | `http://22201.proxy.kiwisdr.com:8073` | Not tried by hand. |
| Half Moon Bay, California (KFS) | `http://kiwisdr.kfsdr.com:8073` | Not tried by hand. Three more receivers at the site, ports 8074 to 8076. |
| Madera, California (N6LED) | `http://22485.proxy.kiwisdr.com:8073` | Not tried by hand. |
| Stauffer, California (KB6C) | `http://kb6c.proxy.kiwisdr.com:8073` | Not tried by hand. |
| Roseburg, Oregon | `http://47.39.40.148:8073` | Not tried by hand. |
| Northern Utah, no. 3 | `http://kiwisdr3.sdrutah.org:8075` | Not tried by hand. |

## What to write down for a new one

- Where it is and its address.
- The date, and the name of the file it wrote: KiwiSDR names carry the receiver, the time, the frequency and the mode.
- The filter the green marker showed, and whether you changed it.
- Anything that got in the way: a full receiver, a time limit, a recording that would not save.

To measure a receiver's tuning and filter, record a minute of WWV with the dial 1 kHz below the carrier (4999, 9999 or 14999 kHz, upper sideband) and send the file with your notes to **test.hf.ratchet@proton.me**, or add a row here.
