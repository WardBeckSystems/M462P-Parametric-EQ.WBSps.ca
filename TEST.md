# Test: M462P Parametric Equalizer

## Automated

From a clone of this repository alone: `node test/run.mjs` (it fetches the shell that
[module-interface.json](module-interface.json) names and writes `test/results/`; the guide is "Test a module" in the XTM's
[docs/SDK.md](https://github.com/WardBeckSystems/XTM.WBSps.ca/blob/main/docs/SDK.md#test-a-module)).

DSP, in [`rust/`](rust): `cargo test --release`.

| Test | Holds |
|---|---|
| `a_32_band_setting_matches_its_analytic_response` | the issue's known answer: a 32-band tuning (shelves at both ends, bells Q 0.5 … 8, four notches, four flat-tops) runs within **±0.3 dB** of the summed analogue prototypes at the 31 third-octave points and every 1/12 octave 20 Hz … 20 kHz, at 48 and 96 kHz (points inside a notch, where that notch alone is down over 0.5 dB, left out: their dB run to −∞) |
| `one_bell_reads_its_gain_at_its_centre_through_audio` | +9 dB at 1 kHz through the running insert, ± 0.05 dB |
| `a_flat_top_is_flat_on_top` | a wide flat-top holds its gain across its middle, 0 dB far outside |
| `settings_round_trip_and_are_checked` | saved settings load back the same; out-of-range values change nothing |
| `out_is_straight_through_and_flat_costs_nothing` | all flat: no section runs |

The sections themselves are held to their prototypes in Ward-Beck-Plugin-Core `filter-design` (`rbj.rs`, `matched.rs`).

The insert, in [Ward-Beck-Plugin-Core](https://github.com/WardBeckSystems/Ward-Beck-Plugin-Core): `cargo test -p wbs-inserts`
(M462P listed, +12 dB at its band) and the golden file `inserts/tests/golden/M462P.json`.

Face, from the XTM ([XTM.WBSps.ca](https://github.com/WardBeckSystems/XTM.WBSps.ca)):

```sh
node tools/module-test.mjs Parametric-EQ.WBSps.ca
```

It runs what [test/module-test.json](test/module-test.json) lists: links, the XTM headless on FILTERS → FILTERS (M462P
shown), and `/api/racks` when the Tap answers.

## By hand

Start the Audio Tap and open the XTM, FILTERS → FILTERS, bucket 4.

1. On an M462P pick a flow on the RECEIVER (the screw below the module); `<source>.Equalized` appears.
2. ◄ ► to a band, GAIN up: the curve rises there; the sound follows.
3. SHAPE to LS / HS at the ends, N on a ring, FLAT for a broad lift; Q narrows or widens each.
4. BAND off: that band leaves the curve and the sound. IN off: straight through.
