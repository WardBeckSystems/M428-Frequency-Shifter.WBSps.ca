# M428 Frequency Shifter

<!-- made:blocks -->
## Block diagrams

Solid lines: audio or data. Dotted lines: side chain or control. What each block does: [BLOCKS.md](BLOCKS.md).

### M428 Frequency Shifter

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

<!-- /made:blocks -->

<!-- made:top -->
| Module | What it does | Live module | Archive document | Core code |
|---|---|---|---|---|
| **M428 Frequency Shifter** | MOVES ALL FREQUENCIES BY THE SAME HERTZ | [#reverb-3](https://xtm.wbsps.ca/#reverb-3) | new module | [wbs-frequency-shifter](https://github.com/WardBeckSystems/M428-Frequency-Shifter.WBSps.ca/tree/main/rust/src) |
<!-- /made:top -->

A frequency shifter for the Ward-Beck XTM and the Ward-Beck Audio Tap: every frequency of the input moved by the same number of hertz (one sideband; not a pitch shift). A few hertz up calms a ringing PA (Public Address) system, a pass-by sounds like one, large shifts are an effect.

A free number in the M42x range. From the DSP Modules Audit of 2026-12-13 (2026|59), item 3.4
([XTM.WBSps.ca#141](https://github.com/WardBeckSystems/XTM.WBSps.ca/issues/141)); it stands in the XTM's REVERB bucket 3 (EFFECTS ▸ REVERB).

## Manual

<!-- made:manual -->
The same manual is in the console: put the pointer on the module and press **?**.

### M428 Frequency Shifter

#### What it is for

The M428 moves all tones up or down by the same number of Hz. A few Hz help against feedback in a hall, and many Hz give a metal effect. It is not a pitch shifter: a big shift puts a melody out of tune.

#### How it works

The Audio Tap runs the M428 as an insert on one flow of 1 to 64 channels. The result goes into a new flow, named after the source with .FreqShifted at the end; the source flow does not change. A tone of 1000 Hz with a shift of +5 Hz becomes 1005 Hz, and a tone of 100 Hz becomes 105 Hz.

#### On the face

| No. | Control | What it does |
|---|---|---|
| 1 | **RECEIVER** | In the drawer under the bottom screw. Selects the flow that the module takes. The drawer also shows the name of the output flow, which ends in .FreqShifted, and the level bars. The IN bars are above and the OUT bars are below, one bar for each channel. |
| 2 | **Shift screen** | Shows the shift in Hz. |
| 3 | **SHIFT Hz** | Sets the shift, from −2000 to +2000 Hz in steps of 10 Hz. It starts at +5 Hz. |
| 4 | **FINE Hz** | The keys ▲ and ▼ change the shift by 1, 0.1 or 0.01 Hz. |
| 5 | **MIX %** | Sets the balance between the source and the shifted sound, from DRY to WET. It starts at WET. |
| 6 | **Masking tape** | A strip to write on. Click it to write, to colour it or to draw on it. |
| 7 | **IN lamp** | The red lamp lights while the module is in. |
| 8 | **FREQ** | The red key puts the module in or out. It starts in. When it is out, the sound goes straight through. |

#### How to get more level before feedback in a hall

1. Push the bottom screw, pick the microphone at RECEIVER, then push the screw again.
2. Push FREQ until the IN lamp lights.
3. Set MIX % to WET.
4. Double-click SHIFT Hz, or push the FINE Hz keys, until the screen shows +5.00 HZ.
5. Send the .FreqShifted flow to the loudspeakers.

**Result:** The ringing starts at a higher level than before.

#### How to make a metal voice

1. Turn SHIFT Hz to +200 or more.
2. Turn MIX % to 50.
3. At an M470W, pick the .FreqShifted flow at HEADPHONE and push LISTEN.

**Result:** The voice sounds like a machine.

#### If something is wrong

| What you see or hear | Why | What to do |
|---|---|---|
| Music sounds out of tune. | All tones move by the same number of Hz. | Push the FINE Hz keys for a smaller shift, or push FREQ out. |
| The sound pulses slowly. | MIX % mixes the source with a shift of a few Hz. | Turn MIX % to WET. |
| The controls move, but the sound does not change. | You listen to the source flow, or FREQ is out. | Pick the .FreqShifted flow at the listener, and push FREQ until its lamp lights. |
| The face is dark and nothing moves. | The Audio Tap does not run on this computer. | Start the Ward-Beck Audio Tap. |
<!-- /made:manual -->

## Front

<!-- made:front -->
<img src="docs/front.png" alt="The front of the M428 Frequency Shifter" height="560">
<!-- /made:front -->

## In its bucket

<!-- made:bucket -->
<img src="docs/bucket.png" alt="The whole bucket: REVERB in the XTM" width="100%">
<!-- /made:bucket -->

## Its board

<!-- made:board -->
Hold the model number M428 for 0.6 s: the board opens.

<img src="docs/pcb.png" alt="The board: IN, GUIDE, CIRCUIT, SETTINGS, OUT" width="100%">
<!-- /made:board -->

## How to use

<!-- made:use -->
Open the XTM at [#reverb-3](https://xtm.wbsps.ca/#reverb-3). The [Ward-Beck Audio Tap](https://github.com/WardBeckSystems/Ward-Beck-Audio-Tap) must run on the same computer.

1. PUSH the bottom screw.
2. PICK the source at RECEIVER.
3. PUSH the screw again to close it.
4. TURN SHIFT for steps of 10 Hz.
5. PUSH a FINE key for small steps.
6. TURN MIX to WET.
7. LISTEN to the .FreqShifted flow at an M470W.
<!-- /made:use -->

The red screen shows the exact shift.

- A few hertz up calms a ringing PA. The module starts at +5 Hz.
- A large shift makes a voice metallic. It does not make it higher: for that, use the M426 Pitch Shifter.
- Keep MIX at WET for a clean shift. Between DRY and WET the two sounds beat against each other.
- Push the red key (IN, lettered FREQ) to compare with the input.

## Controls

| Control | Range | What it does |
|---------|-------|--------------|
| IN         | in / out | out: straight through |
| SHIFT      | −2000 … +2000 Hz | the big knob in 10 Hz steps, ▲ ▼ keys of 1, 0.1 and 0.01 Hz (default +5) |
| MIX        | 0 … 100 % | dry … wet |

Meters: `shift_hz`, `lamp`.

## Ins and outs

<!-- made:io -->
| Module |  | Flow | Channels | Rate |
|---|---|---|---|---|
| M428 | in | any MXL flow (RECEIVER) | 1 … 64 | the rate of the flow |
| M428 | out | `wbs-rack-m428`, named `<source>.FreqShifted` | as the input | as the input |

Control by a protocol: each line of [Parameters](#parameters) has the same path in NMOS IS-12, NMOS IS-07 (a tally), Ember+ and SMPTE ST 2138. By RPC, `racks/m428/shift_hz` is `GetRacksM428ShiftHz` and `SetRacksM428ShiftHz`; by OSC, the address `/racks/m428/shift_hz`.
<!-- /made:io -->

## API

<!-- made:api -->
The Tap answers on `http://localhost:8467`. A second copy has the id `M428.2`, and so on.

**`GET /api/racks`** gives each insert that runs: `{ "modules": […], "racks": { "<id>": { … } }, "max_channels": 64 }`. One entry of `racks`:

```json
{
  "id": "M428",
  "module": "M428",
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
    "shift_hz": 5,
    "mix_pct": 100,
    "pre_gain_db": 0,
    "pre_drive": 0,
    "out_drive": 0,
    "out_db": 0
  },
  "…": "7 more keys",
  "in_dbfs": ["…"],
  "out_dbfs": ["…"]
}
```

**`POST /api/racks`** changes one module. The answer is its entry of `racks`.

```sh
curl -s localhost:8467/api/racks -d '{"id":"M428","source":"wbs-flow-ref-tone"}'   # the source
curl -s localhost:8467/api/racks -d '{"id":"M428","settings":{"shift_hz":5}}'
curl -s localhost:8467/api/racks -d '{"id":"M428","on":false}'   # out: straight through
```
<!-- /made:api -->

## Parameters

<!-- made:params -->
| Path | Label | Kind | Range | Unit | Step |  |
|---|---|---|---|---|---|---|
| `racks/m428/on` | M428 · IN | bool | true, false | – | – | get, set |
| `racks/m428/insert` | M428 · INSERT | bool | true, false | – | – | get, set |
| `racks/m428/shift_hz` | M428 · SHIFT | number | −2000 … 2000 | Hz | 0.01 | get, set |
| `racks/m428/mix_pct` | M428 · MIX | number | 0 … 100 | % | 1 | get, set |
| `racks/m428/pre_gain_db` | M428 · PRE GAIN | number | −20 … 40 | dB | 0.5 | get, set |
| `racks/m428/pre_drive` | M428 · PRE DRIVE | number | 0 … 100 | % | 1 | get, set |
| `racks/m428/out_drive` | M428 · OUT DRIVE | number | 0 … 100 | % | 1 | get, set |
| `racks/m428/out_db` | M428 · OUT | number | −20 … 20 | dB | 0.5 | get, set |

The same names, without `racks/<id>/`, are the keys of `settings` in `POST /api/racks` (`on` is beside them). A range that is not here is not stated by the registry; the DSP refuses a value that is out of its range and says why.

All of them, with their values now: `GET /api/params`.
<!-- /made:params -->

## Hooks and handles

<!-- made:hooks -->
### DSP and engine

Crate [`wbs-frequency-shifter`](https://github.com/WardBeckSystems/M428-Frequency-Shifter.WBSps.ca/tree/main/rust/src). The code states no latency.

| Public item | What it does |
|---|---|
| `const SHIFT_HERTZ: (f32, f32) = (-2000.0, 2000.0)` | The range of SHIFT, hertz. |
| `const MIX_PERCENT: (f32, f32) = (0.0, 100.0)` | The range of MIX, percent: 0 dry, 100 wet. |
| `struct M428` | The M428: its controls, the networks, the oscillator. |
| `fn new() -> M428` (`M428`) | In, SHIFT +5 hertz, MIX 100 percent. |
| `fn process(&mut self, sample_rate: u32, channels: &mut [&mut [f32]])` (`M428`) | Shifts `channels` (planar, in place). |
| `fn settings(&self) -> Value` (`M428`) | The settings, as the insert grammar has them. |
| `fn set(&mut self, changes: &Map<String, Value>) -> Result<(), String>` (`M428`) | Changes any of the settings, each checked; nothing changes if one is wrong. |
| `fn meters(&self) -> Value` (`M428`) | The meters: `shift_hz`, `lamp` (IN). |

Insert id: `M428`, in the list `MODULES` of [`wbs-inserts`](https://github.com/WardBeckSystems/Ward-Beck-Plugin-Core/tree/main/inserts). Each one has the same hooks there (`Dsp`): `process`, `settings`, `set`, `meters`. Its meters: `shift_hz`, `lamp`.

### Face

| Export | File | What it is |
|---|---|---|
| `m428(id, rackBreak)` | [web/M428.ts](web/M428.ts) | Makes an M428 face with id `id`. |

The bucket shell of the XTM (`src/modules/insert-rack.ts`) draws the panel and puts `data-ir-mod="<id>"` and `data-ir-key="<setting>"` on each control. The settings on this face: `shift_hz`, `mix_pct`, `insert`.

`data-*` marks (the face writes them; the XTM's shell or CSS reads them): `data-ir-key`, `data-ir-kind`, `data-ir-max`, `data-ir-min`, `data-ir-mod`, `data-ir-step`.
<!-- /made:hooks -->

## Build with it

<!-- made:build -->
In `Cargo.toml`:

```toml
[dependencies]
wbs-frequency-shifter = { git = "https://github.com/WardBeckSystems/M428-Frequency-Shifter.WBSps.ca" }
```

The example [rust/examples/use_it.rs](rust/examples/use_it.rs):

```rust
//! The M428 Frequency Shifter in a program of your own: make it, set it, give it a block of audio.

use serde_json::json;

fn main() -> Result<(), String> {
    let mut shifter = wbs_frequency_shifter::M428::new();
    // 5 hertz up, all wet: calms a ringing PA (Public Address) system
    shifter.set(json!({"shift_hz": 5.0, "mix_pct": 100.0}).as_object().unwrap())?;
    // one block of 256 samples at 48 kilohertz, stereo: one slice for each channel, changed in place
    let (mut left, mut right) = (vec![0.1f32; 256], vec![0.1f32; 256]);
    shifter.process(48_000, &mut [&mut left, &mut right]);
    println!("settings: {}", shifter.settings());
    println!("meters: {}", shifter.meters());
    Ok(())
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
- **As a crate**: `wbs-frequency-shifter` depends on no host. Add the Cargo line above to any Rust program.
- **As an insert**: `M428` is an id of [`wbs-inserts`](https://github.com/WardBeckSystems/Ward-Beck-Plugin-Core/tree/main/inserts). The Audio Tap runs it on any flow (`/api/racks`), and the same DSP runs in a browser as WebAssembly ([`web-dsp`](https://github.com/WardBeckSystems/Ward-Beck-Plugin-Core/tree/main/web-dsp)).
- **As a face**: the XTM mounts this repo as `Frequency-Shifter.WBSps.ca/`. The face imports the parts that it shares (the module shell, the dot screens) from the `src/` of the XTM, so it runs inside the XTM or a page with that folder. The XTM uses it so (`src/views/reverb-view.ts`):

  ```ts
  import { m428 } from '../../Frequency-Shifter.WBSps.ca/web/M428';
  ```
- **Licence**: Apache 2.0 ([LICENSE](LICENSE), [NOTICE](NOTICE)). Keep the notices. Ward-Beck Systems is a trademark; the licence does not cover the name.
<!-- /made:reuse -->

Use one `M428` for each flow: it keeps the filters of all the channels of that flow, and one oscillator for them all.
`process` works in place, on blocks of any length and any number of channels. A new channel count starts with empty
filters. At MIX 0 the level is the same, but the phase is not: the dry sound passes the all-pass filters. With IN out the
input is not touched.

## Test

<!-- made:test -->
The tests and the procedure by hand: [TEST.md](TEST.md). From the XTM's folder:

```sh
node tools/module-test.mjs Frequency-Shifter.WBSps.ca
```
<!-- /made:test -->

## How it works

1. The analytic signal: two chains of four all-pass sections in z², 90° apart over the audio band (the published polyphase IIR Hilbert pair).
2. The shift: I cos ωt + Q sin ωt: one sideband, the image cancelled.
3. A quadrature oscillator rotated each sample, renormalised each block.

## Layout

- `rust/`: the DSP, crate `wbs-frequency-shifter` (its own workspace). Ward-Beck-Plugin-Core's inserts take it by git URL as the
  insert `M428`; the Audio Tap runs it in its buckets (`/api/racks`, ids `M428`, `M428.2` …, output
  `<source>.FreqShifted`).
- `rust/examples/use_it.rs`: the DSP in a program of your own.
- `web/M428.ts`: the face, for the XTM.
- [module.json](module.json): the card of the module: its number, its engine and its guide.
- [TEST.md](TEST.md), [test/module-test.json](test/module-test.json): the tests.

## MIDI 2.0

The MIDI (Musical Instrument Digital Interface) 2.0 profile is a draft: [midi/README.md](midi/README.md) and
[midi/profile.json](midi/profile.json). `tools/midi2_profiles.py` writes these files. Do not edit them by hand.
The profile is for the Tap plugin `racks`. It lists the parameters of all inserts. For this module, use the
`racks/m428/…` paths.

## Install and deploy

- **Audio Tap:** the Tap does not build this folder directly. Ward-Beck-Plugin-Core (`wbs-inserts`) takes the crate
  by its git URL, and the Tap builds `wbs-inserts`. A change here gets to the Tap only after these steps:
  1. Push this repository.
  2. Update the lock file in Ward-Beck-Plugin-Core and in the Tap (`cargo update -p wbs-frequency-shifter`).
  3. Run `cargo build --release` in the Tap.
- **Install the Tap:** obey the "Quick Start" steps in the Tap's README.
- **XTM (Ward-Beck XTM console):** this repository is the submodule `Frequency-Shifter.WBSps.ca`. Run `npm run build`
  in the XTM. The XTM maintainer publishes the site with `./deploy.sh`.

## Licence

Apache License 2.0. Copyright (c) 2016 Tony Kuzub, contributor and maintainer. Ward-Beck Systems is a trademark.
