// Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca).
//! M428, the Frequency Shifter: moves every frequency of the input by the same number of hertz (not a pitch shift:
//! the harmonics stop being harmonic). A few hertz up calms a ringing PA (Public Address) system, a pass-by sounds like
//! one, large shifts are an effect.
//!
//! A free number in the M42x range (DSP (Digital Signal Processing) Modules Audit 2026-12-13, 2026|59, item 3.4,
//! XTM.WBSps.ca#141; user, 2026-12-13: "use WBS catalogue model numbers", WBS (Ward-Beck Systems),
//! "each deserves its own repository"). This repository's DSP, wrapped as an insert by Ward-Beck-Plugin-Core
//! (`inserts/src/repo_modules.rs`) and run by the Audio Tap's racks; the face stands in the XTM's (Ward-Beck XTM
//! console's) REVERB bucket 3 (EFFECTS ▸ REVERB).
//!
//! The signal, per channel:
//!
//! 1. The analytic signal: two chains of four first-order-in-z² all-pass sections whose outputs are 90° apart from
//!    about 15 hertz to 0.45 × the rate (a 90° phase-difference network: in-phase and quadrature). The coefficients
//!    are the published polyphase IIR (Infinite Impulse Response) Hilbert pair (Niemitalo, 2001), each section
//!    output[now] = coefficient² (input[now] + output[now − 2]) − input[now − 2], the in-phase chain one sample later.
//! 2. The shift: out = in-phase × cos ωt + quadrature × sin ωt (the quadrature lags the in-phase by 90°), ω = 2π SHIFT
//!    (−2000 … +2000 hertz, 0.01 hertz steps): one sideband, the other cancelled (the image, at least 40 decibels down
//!    across the speech band).
//! 3. The oscillator: a quadrature pair rotated each sample, renormalised every block. Why: no drift, no table.
//! 4. The output: (1 − MIX) × the input + MIX × the shifted (MIX 0 … 100 percent).
//!
//! IN out: straight through.

use serde_json::{json, Map, Value};

// The ranges of the controls (lowest, highest). Why: `set` checks each against them, and the face draws them.
/// The range of SHIFT, hertz.
pub const SHIFT_HERTZ: (f32, f32) = (-2000.0, 2000.0);
/// The range of MIX, percent: 0 dry, 100 wet.
pub const MIX_PERCENT: (f32, f32) = (0.0, 100.0);

/// The all-pass coefficients of the two chains (before squaring). Why: 90° apart over the audio band.
const IN_PHASE_COEFFICIENTS: [f64; 4] = [0.692_387_851_334_623_8, 0.936_065_432_295_9, 0.988_229_522_686_0, 0.998_748_845_273_7];
const QUADRATURE_COEFFICIENTS: [f64; 4] = [0.402_192_116_242_6, 0.856_171_088_242_0, 0.972_290_954_565_1, 0.995_288_479_127_8];

/// Why: a flag setting, checked (the insert grammar of Ward-Beck-Plugin-Core).
fn flag(name: &str, value: &Value) -> Result<bool, String> {
    value.as_bool().ok_or_else(|| format!("{name} must be true or false"))
}

/// Why: a number setting, checked against the panel's range.
fn number(name: &str, value: &Value, (lowest, highest): (f32, f32)) -> Result<f32, String> {
    let number = value.as_f64().ok_or_else(|| format!("{name} must be a number"))? as f32;
    if !(lowest..=highest).contains(&number) {
        return Err(format!("{name} must be {lowest} … {highest}"));
    }
    Ok(number)
}

/// One chain of four all-pass sections in z², with its state. Why: the in-phase and the quadrature each one.
#[derive(Clone, Copy, Default)]
struct Chain {
    squared_coefficients: [f64; 4],
    /// per section: the input one and two samples ago, the output one and two samples ago
    state: [[f64; 4]; 4],
}

impl Chain {
    fn new(coefficients: &[f64; 4]) -> Chain {
        Chain { squared_coefficients: coefficients.map(|coefficient| coefficient * coefficient), state: [[0.0; 4]; 4] }
    }
    #[inline]
    fn run(&mut self, mut sample: f64) -> f64 {
        for (section, section_state) in self.state.iter_mut().enumerate() {
            let output = self.squared_coefficients[section] * (sample + section_state[3]) - section_state[1];
            *section_state = [sample, section_state[0], output, section_state[2]];
            sample = output;
        }
        sample
    }
}

/// The 90° network of one channel: the two chains and the in-phase chain's one-sample delay.
#[derive(Clone, Copy)]
struct Hilbert {
    in_phase: Chain,
    quadrature: Chain,
    delayed_in_phase: f64,
}

impl Hilbert {
    fn new() -> Hilbert {
        Hilbert { in_phase: Chain::new(&IN_PHASE_COEFFICIENTS), quadrature: Chain::new(&QUADRATURE_COEFFICIENTS), delayed_in_phase: 0.0 }
    }
    /// Gives (in-phase, quadrature) of `sample`.
    #[inline]
    fn run(&mut self, sample: f64) -> (f64, f64) {
        let in_phase = self.delayed_in_phase;
        self.delayed_in_phase = self.in_phase.run(sample);
        (in_phase, self.quadrature.run(sample))
    }
}

/// The M428: its controls, the networks, the oscillator.
pub struct M428 {
    insert: bool,
    shift_hertz: f32,
    mix_percent: f32,
    networks: Vec<Hilbert>,
    /// the oscillator: (cosine, sine) of ωt
    oscillator: (f64, f64),
}

impl Default for M428 {
    fn default() -> M428 {
        M428::new()
    }
}

impl M428 {
    /// In, SHIFT +5 hertz, MIX 100 percent. Why: the feedback calmer, the first use on a job.
    pub fn new() -> M428 {
        M428 { insert: true, shift_hertz: 5.0, mix_percent: 100.0, networks: Vec::new(), oscillator: (1.0, 0.0) }
    }

    /// Shifts `channels` (planar, in place).
    pub fn process(&mut self, sample_rate: u32, channels: &mut [&mut [f32]]) {
        if sample_rate == 0 || channels.is_empty() || !self.insert {
            return;
        }
        if self.networks.len() != channels.len() {
            self.networks = vec![Hilbert::new(); channels.len()];
        }
        let step = std::f64::consts::TAU * self.shift_hertz as f64 / sample_rate as f64;
        let (step_cosine, step_sine) = (step.cos(), step.sin());
        let (wet, dry) = (self.mix_percent as f64 / 100.0, 1.0 - self.mix_percent as f64 / 100.0);
        let frames = channels[0].len();
        for frame in 0..frames {
            let (cosine, sine) = self.oscillator;
            for (channel_index, channel) in channels.iter_mut().enumerate() {
                let input = channel[frame] as f64;
                let (in_phase, quadrature) = self.networks[channel_index].run(input);
                // the dry is delayed as the in-phase is not: the mix uses the in-phase, the input as the network passes
                // it (all-pass, 0 decibels)
                let shifted = in_phase * cosine + quadrature * sine;
                channel[frame] = (dry * in_phase + wet * shifted) as f32;
            }
            self.oscillator = (cosine * step_cosine - sine * step_sine, sine * step_cosine + cosine * step_sine);
        }
        // renormalise: |oscillator| = 1, so rounding never grows or shrinks the shift's level
        let magnitude = (self.oscillator.0 * self.oscillator.0 + self.oscillator.1 * self.oscillator.1).sqrt();
        self.oscillator = (self.oscillator.0 / magnitude, self.oscillator.1 / magnitude);
    }

    /// The settings, as the insert grammar has them.
    pub fn settings(&self) -> Value {
        json!({"insert": self.insert, "shift_hz": self.shift_hertz, "mix_pct": self.mix_percent})
    }

    /// Changes any of the settings, each checked; nothing changes if one is wrong.
    pub fn set(&mut self, changes: &Map<String, Value>) -> Result<(), String> {
        let (mut insert, mut shift, mut mix) = (self.insert, self.shift_hertz, self.mix_percent);
        for (name, value) in changes {
            match name.as_str() {
                "insert" => insert = flag(name, value)?,
                "shift_hz" => shift = number(name, value, SHIFT_HERTZ)?,
                "mix_pct" => mix = number(name, value, MIX_PERCENT)?,
                _ => return Err(format!("M428 has no setting '{name}'")),
            }
        }
        (self.insert, self.shift_hertz, self.mix_percent) = (insert, shift, mix);
        Ok(())
    }

    /// The meters: `shift_hz`, `lamp` (IN).
    pub fn meters(&self) -> Value {
        json!({"shift_hz": self.shift_hertz, "lamp": self.insert})
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The level (decibels, relative to a 0 dBFS peak) of `frequency` in `samples` (48 kilohertz): a Hann-windowed
    /// single-bin DFT (Discrete Fourier Transform). Why: reads 1005 hertz and its image at 995 hertz apart (4 seconds:
    /// 0.25 hertz bins; Hann's sidelobes at 40 bins are far under −100 decibels).
    fn level_decibels(samples: &[f32], frequency: f64) -> f64 {
        let sample_count = samples.len();
        let (mut real, mut imaginary, mut window_sum) = (0.0f64, 0.0f64, 0.0f64);
        for (index, sample) in samples.iter().enumerate() {
            let window = 0.5 - 0.5 * (std::f64::consts::TAU * index as f64 / sample_count as f64).cos();
            let phase = std::f64::consts::TAU * frequency * index as f64 / 48000.0;
            real += window * *sample as f64 * phase.cos();
            imaginary -= window * *sample as f64 * phase.sin();
            window_sum += window;
        }
        20.0 * (2.0 * (real * real + imaginary * imaginary).sqrt() / window_sum).log10()
    }

    fn shifted(module: &mut M428, frequency: f64, seconds: f64) -> Vec<f32> {
        let sample_count = (48000.0 * seconds) as usize;
        let mut samples: Vec<f32> = (0..sample_count).map(|index| (0.5 * (std::f64::consts::TAU * frequency * index as f64 / 48000.0).sin()) as f32).collect();
        for block in samples.chunks_mut(256) {
            module.process(48000, &mut [block]);
        }
        samples
    }

    #[test]
    fn one_kilohertz_shifted_up_5_hertz_reads_1005_with_the_image_40_decibels_down() {
        // The done-when of XTM.WBSps.ca#141: a 1 kilohertz tone at −6 dBFS, SHIFT +5 hertz: the output is at 1005 hertz
        // (the strongest of 990 … 1010 hertz in 0.25 hertz steps, at −6 decibels ± 0.1), the image at 995 hertz under
        // −40 decibels relative to it, and what is left of 1000 hertz too.
        let mut module = M428::new();
        let output = shifted(&mut module, 1000.0, 5.0);
        let tail = &output[48000..];
        let best = (0..=80).map(|step| 990.0 + 0.25 * step as f64).max_by(|first, second| level_decibels(tail, *first).total_cmp(&level_decibels(tail, *second))).unwrap();
        assert_eq!(best, 1005.0);
        let main = level_decibels(tail, 1005.0);
        assert!((main + 6.02).abs() < 0.1, "{main:.2} dB");
        let image = level_decibels(tail, 995.0) - main;
        let carrier = level_decibels(tail, 1000.0) - main;
        assert!(image < -40.0 && carrier < -40.0, "image {image:.1} dB, 1 kHz {carrier:.1} dB");
    }

    #[test]
    fn image_stays_down_across_the_band_and_shifts_down() {
        // 100 hertz … 10 kilohertz, SHIFT −50 hertz: the wanted line 50 hertz under the tone, the image 50 hertz over it
        // at least 40 decibels down
        let mut module = M428::new();
        module.set(json!({"shift_hz": -50.0}).as_object().unwrap()).unwrap();
        for frequency in [100.0, 300.0, 1000.0, 3000.0, 10000.0] {
            let output = shifted(&mut module, frequency, 2.0);
            let tail = &output[24000..];
            let (wanted, image) = (level_decibels(tail, frequency - 50.0), level_decibels(tail, frequency + 50.0));
            assert!((wanted + 6.02).abs() < 0.1 && image - wanted < -40.0, "{frequency} Hz: {wanted:.2} dB, image {:.1}", image - wanted);
        }
    }

    #[test]
    fn network_is_90_degrees_and_settings() {
        // the in-phase and quadrature of a 2 kilohertz sine: equal level, a quarter turn apart (to 1.2°: the
        // correlation under 0.02)
        let mut network = Hilbert::new();
        let (mut in_phase_energy, mut quadrature_energy, mut cross_product) = (0.0, 0.0, 0.0);
        for sample_index in 0..48000 {
            let (in_phase, quadrature) = network.run((std::f64::consts::TAU * 2000.0 * sample_index as f64 / 48000.0).sin());
            if sample_index > 4800 {
                in_phase_energy += in_phase * in_phase;
                quadrature_energy += quadrature * quadrature;
                cross_product += in_phase * quadrature;
            }
        }
        assert!(
            (in_phase_energy / quadrature_energy - 1.0).abs() < 1e-3 && (cross_product / (in_phase_energy * quadrature_energy).sqrt()).abs() < 0.02,
            "{in_phase_energy} {quadrature_energy} {cross_product}"
        );
        let mut module = M428::new();
        assert!(module.set(json!({"shift_hz": 2500.0}).as_object().unwrap()).is_err());
        module.set(json!({"insert": false}).as_object().unwrap()).unwrap();
        let mut samples = vec![0.25f32; 100];
        module.process(48000, &mut [&mut samples]);
        assert!(samples.iter().all(|sample| *sample == 0.25));
    }
}
