# Block diagrams: Parametric-EQ.WBSps.ca

Written from `blocks.json` by `tools/block_diagrams.py`; do not edit by hand. Solid lines: audio or data. Dotted lines: side chain or control.

## M462P Parametric Equalizer

Read from: [rust/src/lib.rs](rust/src/lib.rs)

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

| Block | Role | What it does | Parameters |
|---|---|---|---|
| RECEIVER | input | The source flow, 1 to 64 channels, read by the Tap racks worker (apps/racks) | – |
| RACK ON | switch | Audio pass-through (host: Audio Tap racks) | `racks/m462p/on` |
| PRE GAIN AND DRIVE | gain | Host preamp: gain -20 to +40 dB, then soft clip tanh(k x)/tanh(k), k = drive/10 (Plugin-Core inserts/src/lib.rs) | `racks/m462p/pre_gain_db` `racks/m462p/pre_drive` |
| SELECTED BAND KNOBS | control | Band 1 to 32; frequency 10 Hz to 22 kHz, Q 0.1 to 30, gain +/-18 dB | `racks/m462p/sel` `racks/m462p/hz` `racks/m462p/q` `racks/m462p/gain_db` |
| SECTION DESIGN | control | Each band: bell, low or high shelf, notch or flat top (two high shelves); flat bands give no section | – |
| IN | switch | IN out: straight through | `racks/m462p/insert` |
| 32 BAND CASCADE | filter | Up to 64 magnitude-matched second order sections in series | – |
| DRIVE OUT AND TRIM | gain | Host output stage: soft clip (drive 0 to 100 percent), then -20 to +20 dB (Plugin-Core inserts/src/lib.rs) | `racks/m462p/out_drive` `racks/m462p/out_db` |
| FILTERED FLOW | output | The output flow of the module | – |
