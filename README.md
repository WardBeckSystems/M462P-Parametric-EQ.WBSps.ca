# M462P Parametric Equalizer

<!-- made:blocks -->
## Block diagrams

Solid lines: audio or data. Dotted lines: side chain or control. What each block does: [BLOCKS.md](BLOCKS.md).

### M462P Parametric Equalizer

```mermaid
flowchart LR
    M462P__input(["RECEIVER"])
    M462P__rack{{"RACK ON"}}
    M462P__pre[/"PRE GAIN AND DRIVE"\]
    M462P__selected[["SELECTED BAND KNOBS"]]
    M462P__design[["SECTION DESIGN"]]
    M462P__in{{"IN"}}
    M462P__bands["32 BAND CASCADE"]
    M462P__post[/"DRIVE OUT AND TRIM"\]
    M462P__output(["FILTERED FLOW"])
    M462P__input --> M462P__rack
    M462P__rack --> M462P__pre
    M462P__pre --> M462P__in
    M462P__in --> M462P__bands
    M462P__bands --> M462P__post
    M462P__post --> M462P__output
    M462P__rack --> M462P__output
    M462P__in --> M462P__post
    M462P__selected -.-> M462P__design
    M462P__design -.-> M462P__bands
```

<!-- /made:blocks -->

<!-- made:top -->
| Module | What it does | Live module | Archive document | Core code |
|---|---|---|---|---|
| **M462P Parametric Equalizer** | 32 BANDS AND THEIR CURVE | [#filters-4](https://xtm.wbsps.ca/#filters-4) | new; from [M462](https://github.com/WardBeckSystems/MODULES.FILTERS.M462-Equalizer-Module) | [wbs-parametric-eq](https://github.com/WardBeckSystems/M462P-Parametric-EQ.WBSps.ca/tree/main/rust/src) |
<!-- /made:top -->

The **M462P Parametric Equalizer** of the Ward-Beck XTM (FILTERS → FILTERS, bucket 4, two modules wide): the M462B's
sections made 32. An insert on any flow (1 … 64 channels) run by the
[Ward-Beck Audio Tap](https://github.com/WardBeckSystems/Ward-Beck-Audio-Tap). From the DSP Modules Audit of 2026-12-13
(2026\|59), issue [XTM.WBSps.ca#125](https://github.com/WardBeckSystems/XTM.WBSps.ca/issues/125) (was PEQ-32).

It tunes a PA zone or a room, or corrects a feed, where the four bands of the M462B are not enough.

## Manual

<!-- made:manual -->
The same manual is in the console: put the pointer on the module and press **?**.

### M462P Parametric Equalizer

#### What it is for

The M462P changes the tone in up to 32 bands, and a curve shows the result. Use it for exact work: a room, a loudspeaker or a difficult recording.

#### How it works

The Audio Tap runs the M462P as an insert on one flow of 1 to 64 channels. The result goes into a new flow, named after the source with .Equalized at the end; the source flow does not change. The knobs work on the band that the band screen shows. All bands that are on work together, one after the other.

#### On the face

| No. | Control | What it does |
|---|---|---|
| 1 | **RECEIVER** | In the drawer under the bottom screw. Selects the flow that the module takes. The drawer also shows the name of the output flow, which ends in .Equalized, and the level bars. The IN bars are above and the OUT bars are below, one bar for each channel. |
| 2 | **Curve screen** | Shows the sum of all bands, low tones at the left and high tones at the right. |
| 3 | **◄ and ►** | Select the band that the knobs work on. |
| 4 | **Band screen** | Shows the number and the shape of the selected band, for example 01 BELL. |
| 5 | **SHAPE** | Sets the shape of the band: BELL, LS (low shelf), HS (high shelf), N (notch) or FLAT. It starts at BELL. FLAT is a band with a level top. |
| 6 | **FREQ** | Sets the frequency of the band, from 10 Hz to 22 kHz. At the start, the bands are spread from 20 Hz to 20 kHz. |
| 7 | **GAIN** | Sets the gain of the band, from −18 to +18 dB. It starts at 0 dB. A notch does not use it. |
| 8 | **Q** | Sets the width of the band, from 0.1 to 30. It starts at 1.41. A higher value is narrower. |
| 9 | **BAND** | The white key puts the selected band on or off. It starts on, and the green lamp lights. |
| 10 | **IN lamp** | The red lamp lights while the module is in. |
| 11 | **PEQ** | The red key puts the module in or out. It starts in. When it is out, the sound goes straight through. |

#### How to remove a ringing tone

1. Push the bottom screw, pick the source at RECEIVER, then push the screw again.
2. Push PEQ until the IN lamp lights.
3. Step with ► to a band that has 0 dB.
4. Set SHAPE to BELL, Q to 10 and GAIN to +12 dB.
5. Turn FREQ slowly until the ringing is loudest.
6. Turn GAIN below 0 until the ringing is away.

**Result:** The curve shows a narrow dip at the frequency of the ringing.

#### How to lift all high tones

1. Step with ◄ or ► to a free band.
2. Set SHAPE to HS.
3. Turn FREQ to 8 kHz.
4. Turn GAIN up by 2 dB.
5. At an M470W, pick the .Equalized flow at HEADPHONE and push LISTEN.

**Result:** The curve rises at the right side, and the sound is more open.

#### How to compare with one band off

1. Step to the band.
2. Push BAND until its green lamp goes out.
3. Listen, then push BAND again.

**Result:** You hear what this one band does, and its settings stay.

#### If something is wrong

| What you see or hear | Why | What to do |
|---|---|---|
| GAIN does nothing on a band. | SHAPE is at N, or BAND is out. | Set SHAPE to BELL, and push BAND until the green lamp lights. |
| The curve has a dip that you do not find. | A different band makes it. | Step through the bands with ► and read GAIN on each. |
| The controls move, but the sound does not change. | You listen to the source flow, or PEQ is out. | Pick the .Equalized flow at the listener, and push PEQ until its lamp lights. |
| The face is dark and nothing moves. | The Audio Tap does not run on this computer. | Start the Ward-Beck Audio Tap. |
<!-- /made:manual -->

## Front

<!-- made:front -->
<img src="docs/front.png" alt="The front of the M462P Parametric Equalizer" height="560">
<!-- /made:front -->

## In its bucket

<!-- made:bucket -->
<img src="docs/bucket.png" alt="The whole bucket: FILTERS in the XTM" width="100%">
<!-- /made:bucket -->

## Its board

<!-- made:board -->
Hold the model number M462P for 0.6 s: the board opens.

<img src="docs/pcb.png" alt="The board: IN, GUIDE, CIRCUIT, SETTINGS, OUT" width="100%">
<!-- /made:board -->

## How to use

<!-- made:use -->
Open the XTM at [#filters-4](https://xtm.wbsps.ca/#filters-4). The [Ward-Beck Audio Tap](https://github.com/WardBeckSystems/Ward-Beck-Audio-Tap) must run on the same computer.

1. PUSH the bottom screw.
2. PICK the source at RECEIVER.
3. PUSH the screw again to close it.
4. PUSH PEQ until its lamp lights.
5. TURN FREQ to the frequency.
6. TURN GAIN up or down.
7. WATCH the curve move as the tone changes.
<!-- /made:use -->

The knobs work on one band at a time: the band on the red screen. Start with a low shelf on band 1 and a high shelf on
band 32. Use a notch on a ring. Push BAND to hear the sound without that band.

## Controls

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

## Ins and outs

<!-- made:io -->
| Module |  | Flow | Channels | Rate |
|---|---|---|---|---|
| M462P | in | any MXL flow (RECEIVER) | 1 … 64 | the rate of the flow |
| M462P | out | `wbs-rack-m462p`, named `<source>.Equalized` | as the input | as the input |

Control by a protocol: each line of [Parameters](#parameters) has the same path in NMOS IS-12, NMOS IS-07 (a tally), Ember+ and SMPTE ST 2138. By RPC, `racks/m462p/hz` is `GetRacksM462pHz` and `SetRacksM462pHz`; by OSC, the address `/racks/m462p/hz`.
<!-- /made:io -->

## API

<!-- made:api -->
The Tap answers on `http://localhost:8467`. A second copy has the id `M462P.2`, and so on.

**`GET /api/racks`** gives each insert that runs: `{ "modules": […], "racks": { "<id>": { … } }, "max_channels": 64 }`. One entry of `racks`:

```json
{
  "id": "M462P",
  "module": "M462P",
  "on": true,
  "source": "wbs-flow-ref-tone",
  "source_label": "Ward-Beck POD-33 Precision Tone Flow (Float32 5.1)",
  "keyed": false,
  "key": "",
  "key_label": "",
  "key_dbfs": [],
  "key_db": 0,
  "channels": 6,
  "rate": 48000,
  "settings": {
    "insert": true,
    "sel": 1,
    "on": true,
    "shape": "bell",
    "hz": 20,
    "q": 1.41421,
    "gain_db": 0,
    "bands": [{ "…": "5 keys" }, "… 31 more"],
    "…": "4 more keys"
  },
  "…": "7 more keys",
  "in_dbfs": ["…"],
  "out_dbfs": ["…"]
}
```

**`POST /api/racks`** changes one module. The answer is its entry of `racks`.

```sh
curl -s localhost:8467/api/racks -d '{"id":"M462P","source":"wbs-flow-ref-tone"}'   # the source
curl -s localhost:8467/api/racks -d '{"id":"M462P","settings":{"hz":20}}'
curl -s localhost:8467/api/racks -d '{"id":"M462P","on":false}'   # out: straight through
```
<!-- /made:api -->

## Parameters

<!-- made:params -->
| Path | Label | Kind | Range | Unit | Step |  |
|---|---|---|---|---|---|---|
| `racks/m462p/on` | M462P · IN | bool | true, false | – | – | get, set |
| `racks/m462p/insert` | M462P · INSERT | bool | true, false | – | – | get, set |
| `racks/m462p/sel` | M462P · SEL | number | 1 … 32 | – | 1 | get, set |
| `racks/m462p/hz` | M462P · HZ | number | 10 … 22000 | – | – | get, set |
| `racks/m462p/q` | M462P · Q | number | 0.1 … 30 | – | – | get, set |
| `racks/m462p/gain_db` | M462P · GAIN DB | number | −18 … 18 | – | – | get, set |
| `racks/m462p/pre_gain_db` | M462P · PRE GAIN | number | −20 … 40 | dB | 0.5 | get, set |
| `racks/m462p/pre_drive` | M462P · PRE DRIVE | number | 0 … 100 | % | 1 | get, set |
| `racks/m462p/out_drive` | M462P · OUT DRIVE | number | 0 … 100 | % | 1 | get, set |
| `racks/m462p/out_db` | M462P · OUT | number | −20 … 20 | dB | 0.5 | get, set |

The same names, without `racks/<id>/`, are the keys of `settings` in `POST /api/racks` (`on` is beside them). A range that is not here is not stated by the registry; the DSP refuses a value that is out of its range and says why.

All of them, with their values now: `GET /api/params`.
<!-- /made:params -->

## Hooks and handles

<!-- made:hooks -->
### DSP and engine

Crate [`wbs-parametric-eq`](https://github.com/WardBeckSystems/M462P-Parametric-EQ.WBSps.ca/tree/main/rust/src). The code states no latency.

| Public item | What it does |
|---|---|
| `const BANDS: usize = 32` | The bands of one module. |
| `enum Shape` | The shape of a band. |
| `fn word(self) -> &'static str` (`Shape`) | The short name the API (Application Programming Interface) and the face use. |
| `fn from_word(word: &str) -> Option<Shape>` (`Shape`) | Reads a short name. |
| `struct Band` | One band. |
| `fn flat_edges(frequency: f64, quality_factor: f64) -> (f64, f64)` | Gives the two edges of a flat-top at `frequency` with `quality_factor`: frequency · 2^(∓octaves/2), octaves = 2·asinh(1/(2·Q)) / the natural logarithm of 2 (a … |
| `fn at(frequency: f64) -> Band` (`Band`) | Gives the band at its default: on, a flat bell (0 decibels) at `frequency`, Q 1.41 (one octave). |
| `fn sections(&self, rate: f64, out: &mut [Coef]) -> usize` (`Band`) | Writes the band's sections at `rate` into `out`, giving how many (0 … 2). |
| `fn analogue_decibels(&self, frequency: f64) -> f64` (`Band`) | Gives the band's analogue prototype at `frequency`, decibels. |
| `struct M462P` | The M462P insert. |
| `fn new() -> M462P` (`M462P`) | Makes the insert IN, its 32 bands flat bells spread 20 hertz … 20 kilohertz (a third of an octave apart). |
| `fn process(&mut self, sample_rate: u32, channels: &mut [&mut [f32]])` (`M462P`) | Runs planar audio in place (nothing while out). |
| `fn response_decibels(&self, frequency: f64) -> f64` (`M462P`) | Gives the magnitude of the running design at `frequency`, decibels. |
| `fn analogue_decibels(&self, frequency: f64) -> f64` (`M462P`) | Gives the summed analogue prototypes at `frequency`, decibels. |
| `fn settings(&self) -> Value` (`M462P`) | Gives the settings: IN, the selected band and its controls (what the knobs show), and every band. |
| `fn set(&mut self, changes: &Map<String, Value>) -> Result<(), String>` (`M462P`) | Changes controls; nothing changes when one is wrong. |
| `fn meters(&self) -> Value` (`M462P`) | Gives the meters: `lamp` (IN), `bands_on` (bands that change the sound). |

Insert id: `M462P`, in the list `MODULES` of [`wbs-inserts`](https://github.com/WardBeckSystems/Ward-Beck-Plugin-Core/tree/main/inserts). Each one has the same hooks there (`Dsp`): `process`, `settings`, `set`, `meters`. Its meters: `lamp`, `bands_on`.

### Face

| Export | File | What it is |
|---|---|---|
| `m462p(id)` | [web/M462P.ts](web/M462P.ts) | Makes an M462P face with id `id`. |

The bucket shell of the XTM (`src/modules/insert-rack.ts`) draws the panel and puts `data-ir-mod="<id>"` and `data-ir-key="<setting>"` on each control. The settings on this face: `sel`, `shape`, `hz`, `gain_db`, `q`, `on`, `insert`.

`data-*` marks (the face writes them; the XTM's shell or CSS reads them): `data-ir-key`, `data-ir-kind`, `data-ir-max`, `data-ir-min`, `data-ir-mod`, `data-ir-step`.
<!-- /made:hooks -->

## Build with it

<!-- made:build -->
In `Cargo.toml`:

```toml
[dependencies]
wbs-parametric-eq = { git = "https://github.com/WardBeckSystems/M462P-Parametric-EQ.WBSps.ca" }
```

The example [rust/examples/use_it.rs](rust/examples/use_it.rs):

```rust
//! Lifts 1 kilohertz by 6 decibels with one band of the M462P Parametric Equalizer.

use serde_json::json;
use wbs_parametric_eq::M462P;

fn main() {
    let mut equalizer = M462P::new();
    // `sel`: the band to change, 1 … 32; shape: "bell", "ls" (low shelf), "hs" (high shelf), "notch" or "flat"
    equalizer.set(json!({"sel": 1, "shape": "bell", "hz": 1000.0, "q": 1.4, "gain_db": 6.0}).as_object().unwrap()).unwrap();
    let mut mono: Vec<f32> =
        (0..48_000).map(|sample_index| 0.1 * (std::f32::consts::TAU * sample_index as f32 / 48.0).sin()).collect();
    equalizer.process(48_000, &mut [&mut mono]);
    let peak = mono[24_000..].iter().fold(0.0_f32, |peak, sample| peak.max(sample.abs()));
    println!("peak in 0.100, out {peak:.3}; the design says {:.2} dB at 1 kHz", equalizer.response_decibels(1000.0));
    assert!((20.0 * (peak / 0.1).log10() - 6.0).abs() < 0.1);
}
```

Build and test:

```sh
cargo test --manifest-path rust/Cargo.toml
cargo run --manifest-path rust/Cargo.toml --example use_it

# the face, in the XTM
git clone --recurse-submodules https://github.com/WardBeckSystems/XTM.WBSps.ca && cd XTM.WBSps.ca
npm install && npx vite
```
<!-- /made:build -->

## Reuse it

<!-- made:reuse -->
- **As a crate**: `wbs-parametric-eq` depends on no host. Add the Cargo line above to any Rust program.
- **As an insert**: `M462P` is an id of [`wbs-inserts`](https://github.com/WardBeckSystems/Ward-Beck-Plugin-Core/tree/main/inserts). The Audio Tap runs it on any flow (`/api/racks`), and the same DSP runs in a browser as WebAssembly ([`web-dsp`](https://github.com/WardBeckSystems/Ward-Beck-Plugin-Core/tree/main/web-dsp)).
- **As a plugin**: `M462P` is in the bundle `wbs-modules` (VST3, CLAP): `cargo xtask bundle wbs-modules --release` in [Ward-Beck-Plugin-Core](https://github.com/WardBeckSystems/Ward-Beck-Plugin-Core).
- **As a face**: the XTM mounts this repo as `Parametric-EQ.WBSps.ca/`. The face imports the parts that it shares (the module shell, the dot screens) from the `src/` of the XTM, so it runs inside the XTM or a page with that folder. The XTM uses it so (`src/views/filters-view.ts`):

  ```ts
  import { m462p } from '../../Parametric-EQ.WBSps.ca/web';
  ```
- **Licence**: Apache 2.0 ([LICENSE](LICENSE), [NOTICE](NOTICE)). Keep the notices. Ward-Beck Systems is a trademark; the licence does not cover the name.
<!-- /made:reuse -->

- The crate adds no latency. A flat band costs nothing.
- Change the bands through `set`. `settings` gives all 32 bands, and `set` takes them back as `bands`.
- `response_db` gives the curve of the running design; `Band::analogue_db` gives the curve of one band without audio.

## Test

<!-- made:test -->
The tests and the procedure by hand: [TEST.md](TEST.md). From the XTM's folder:

```sh
node tools/module-test.mjs Parametric-EQ.WBSps.ca
```
<!-- /made:test -->

## DSP

[`rust/`](rust/Cargo.toml), crate `wbs-parametric-eq`: each band is the M462 family's section from
[Ward-Beck-Plugin-Core](https://github.com/WardBeckSystems/Ward-Beck-Plugin-Core) `filter-design` `rbj.rs`, **magnitude-matched** to
its analogue prototype up to Nyquist (a bell at 12 kHz keeps its width at 48 kHz). A flat band costs nothing (no section).
The design runs into a fixed cascade (no allocation on the audio thread). Settings: `insert`, `sel` (1 … 32), the
selected band's `on` `shape` `hz` `q` `gain_db`, and `bands` (all 32, as saved). Ward-Beck-Plugin-Core `inserts`
(`repo_modules.rs`) lists it as the insert `M462P`.

## Face

[`web/M462P.ts`](web/M462P.ts) and [`web/peq.css`](web/peq.css); the curve is the XTM shell's `src/modules/eq-curve.ts`: drawn and
driven by the XTM's `src/modules/insert-rack.ts` (`units: 2`); the FILTERS bucket (the XTM's `src/views/filters-view.ts`) pairs three with
M464V Variable Filters in bucket 4. The curve is shared with the M402G Graphic Equalizer.

## Install

The plugin is part of the Ward-Beck Audio Tap. To install the Tap, obey its
[Quick Start](https://github.com/WardBeckSystems/Ward-Beck-Audio-Tap#-quick-start).

The Tap gets this DSP (Digital Signal Processing) crate through `wbs-inserts`, from the git address of this repository.
To use a change in the Tap:

1. Push this repository.
2. In the Tap, run `cargo update -p wbs-parametric-eq`.
3. Build and install the Tap (`linux/install.sh` on Linux).

In the WBSps.ca workspace, `.cargo/config.toml` uses the local clone instead of the git address.

The face is part of the XTM. At [xtm.wbsps.ca](https://xtm.wbsps.ca) you install nothing.
To make a local build, run these commands in a clone of the XTM with its submodules:

```sh
npm install
npm run build
npm run preview
```

To publish a change:

1. Commit the change in this repository.
2. Move the submodule pointer in the XTM.
3. The owner of the site runs `deploy.sh` in the XTM.

## MIDI 2.0

MIDI (Musical Instrument Digital Interface) 2.0 profile: [midi/README.md](midi/README.md) and
[midi/profile.json](midi/profile.json). The profile is a **draft**. It is not registered with the MIDI Association.
The module is part of the Tap plugin `racks`. Thus the profile lists the parameters of all inserts. The parameters of
this module are `racks/m462p/…`. The profile puts `racks` in bucket CONTROL (`7D 00 00 13 01`).
`tools/midi2_profiles.py` in the WBSps.ca workspace writes the two files. Do not edit them by hand.

## Licence

Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca).
