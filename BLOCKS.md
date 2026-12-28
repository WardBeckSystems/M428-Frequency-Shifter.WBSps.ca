# Block diagrams: Frequency-Shifter.WBSps.ca

Written from `blocks.json` by `tools/block_diagrams.py`; do not edit by hand. Solid lines: audio or data. Dotted lines: side chain or control.

## M428 Frequency Shifter

Read from: [rust/src/lib.rs](rust/src/lib.rs)

```mermaid
flowchart LR
    M428__input(["RECEIVER"])
    M428__rack{{"RACK ON"}}
    M428__pre[/"PRE GAIN AND DRIVE"\]
    M428__in{{"IN"}}
    M428__in_phase["IN PHASE ALL PASS"]
    M428__align["ONE SAMPLE DELAY"]
    M428__quadrature["QUADRATURE ALL PASS"]
    M428__oscillator(["QUADRATURE OSCILLATOR"])
    M428__sideband(("SINGLE SIDEBAND"))
    M428__mix(("MIX"))
    M428__post[/"DRIVE OUT AND TRIM"\]
    M428__output(["SHIFTED FLOW"])
    M428__input --> M428__rack
    M428__rack --> M428__pre
    M428__pre --> M428__in
    M428__in --> M428__in_phase
    M428__in_phase --> M428__align
    M428__align --> M428__sideband
    M428__sideband --> M428__mix
    M428__mix --> M428__post
    M428__post --> M428__output
    M428__in --> M428__quadrature
    M428__quadrature --> M428__sideband
    M428__rack --> M428__output
    M428__in --> M428__post
    M428__align --> M428__mix
    M428__oscillator -.-> M428__sideband
```

| Block | Role | What it does | Parameters |
|---|---|---|---|
| RECEIVER | input | The source flow, 1 to 64 channels, read by the Tap racks worker (apps/racks) | – |
| RACK ON | switch | Audio pass-through (host: Audio Tap racks) | `racks/m428/on` |
| PRE GAIN AND DRIVE | gain | Host preamp: gain -20 to +40 dB, then soft clip tanh(k x)/tanh(k), k = drive/10 (Plugin-Core inserts/src/lib.rs) | `racks/m428/pre_gain_db` `racks/m428/pre_drive` |
| IN | switch | IN out: straight through | `racks/m428/insert` |
| IN PHASE ALL PASS | filter | Four all-pass sections in z squared (Niemitalo pair) | – |
| ONE SAMPLE DELAY | delay | Lines the in-phase chain up with the quadrature chain | – |
| QUADRATURE ALL PASS | filter | Four all-pass sections, 90 degrees behind from about 15 Hz to 0.45 x rate | – |
| QUADRATURE OSCILLATOR | generator | Rotating cosine and sine, -2000 to +2000 Hz, renormalized every block | `racks/m428/shift_hz` |
| SINGLE SIDEBAND | mixer | in-phase x cosine + quadrature x sine | – |
| MIX | mixer | (1 - MIX) x in-phase signal + MIX x shifted, 0 to 100 percent | `racks/m428/mix_pct` |
| DRIVE OUT AND TRIM | gain | Host output stage: soft clip (drive 0 to 100 percent), then -20 to +20 dB (Plugin-Core inserts/src/lib.rs) | `racks/m428/out_drive` `racks/m428/out_db` |
| SHIFTED FLOW | output | The output flow of the module | – |
