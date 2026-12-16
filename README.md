# Parametric-EQ.WBSps.ca

The **M462P Parametric Equalizer** of the Ward-Beck XTM (PROCESSING → FILTERS, bucket 4, two modules wide): the M462B's
sections made 32. An insert on any flow (1 … 64 channels) run by the
[Ward-Beck Audio Tap](https://github.com/WardBeckSystems/Ward-Beck-Audio-Tap). From the DSP Modules Audit of 2026-12-13
(2026\|59), issue [XTM.WBSps.ca#125](https://github.com/WardBeckSystems/XTM.WBSps.ca/issues/125) (was PEQ-32).

| Control | |
|---|---|
| curve | the 32 bands summed, ±18 dB, 20 Hz … 20 kHz, white on clear glass; a dot on the band in hand |
| ◄ 07 BELL ► | red screen: the band the knobs work on and its shape; ◄ ► step through the 32 |
| SHAPE | BELL · LS (low shelf) · HS (high shelf) · N (notch) · FLAT (flat-top: a plateau between two edges, a pair of high shelves) |
| FREQ | 10 Hz … 22 kHz |
| GAIN | ±18 dB (a notch has none) |
| Q | 0.1 … 30 (a shelf: its mid-slope; a flat-top: its edges are where a bell of that Q is at half gain) |
| BAND | this band on / off, its green lamp lit while on |
| IN | in / out (out: straight through) |

Out flow `<source>.Equalized`. The 32 bands start as flat bells a third of an octave apart (20 Hz … 20 kHz).

**DSP** ([`rust/`](rust), crate `wbs-parametric-eq`): each band is the M462 family's section from
[Ward-Beck-Plugin-Core](https://github.com/WardBeckSystems/Ward-Beck-Plugin-Core) `filter-design` `rbj.rs`, **magnitude-matched** to
its analogue prototype up to Nyquist (a bell at 12 kHz keeps its width at 48 kHz). A flat band costs nothing (no section).
The design runs into a fixed cascade (no allocation on the audio thread). Settings: `insert`, `sel` (1 … 32), the
selected band's `on` `shape` `hz` `q` `gain_db`, and `bands` (all 32, as saved). Ward-Beck-Plugin-Core `inserts`
(`repo_modules.rs`) lists it as the insert `M462P`.

**Face** ([`web/M462P.ts`](web/M462P.ts), the curve is the XTM shell's `src/modules/eq-curve.ts`, [`web/peq.css`](web/peq.css)): drawn and
driven by the XTM's `src/modules/insert-rack.ts` (`units: 2`); the FILTERS bucket (the XTM's `src/views/filters-view.ts`) pairs three with
M464V Variable Filters in bucket 4. The curve is shared with the M402G Graphic Equalizer.

Test procedure and link check: [TEST.md](TEST.md).

Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca).
