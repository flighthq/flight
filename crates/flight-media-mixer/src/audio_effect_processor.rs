//! flight-compiler: rust-only

use std::f32::consts::PI;
use std::sync::Arc;

use flight_audio_effects::{
    AudioCompressorEffect, AudioDelayEffect, AudioEffect, AudioFilterEffect, AudioFilterType,
    AudioReverbEffect,
};

/// The running state of one effect in one bus or source chain: built by its kind's factory when the
/// chain is set, owned by that chain alone, and run on the audio thread. `process` works in place
/// over interleaved stereo frames and must not allocate, block or touch the mixer.
pub trait SoftwareAudioEffectProcessor: Send {
    fn process(&mut self, frames: &mut [f32]);

    /// Apply a matching descriptor without discarding history. Runs on the setter thread between
    /// render blocks under the graph lock. Like process, must not allocate, block or reenter.
    fn update(&mut self, effect: &dyn AudioEffect, sample_rate: f32);
}

// flight-lint: allow(contract-vocabulary) the open processor family is a boxed trait object built by a shared factory callback, the Rust shape of a caller-supplied engine extension
/// Builds a fresh processor for one effect descriptor at the device's sample rate, or `None` when
/// the descriptor type is unsupported. A declined slot stays bypassed until the chain shape changes.
/// The setter thread calls the factory outside the graph lock so it can allocate storage up front.
pub type SoftwareAudioEffectProcessorFactory = Arc<
    dyn Fn(&dyn AudioEffect, f32) -> Option<Box<dyn SoftwareAudioEffectProcessor>> + Send + Sync,
>;

/// A feedback delay line per channel.
struct AudioDelayProcessor {
    damping: f32,
    low: [f32; 2],
    feedback: f32,
    lines: Vec<[f32; 2]>,
    taps: [usize; 2],
    mix: f32,
    position: usize,
}

/// A second-order filter in direct form I, one history per channel.
struct AudioFilterProcessor {
    a1: f32,
    a2: f32,
    b0: f32,
    b1: f32,
    b2: f32,
    history: [[f32; 4]; 2],
}

struct Compressor {
    attack: f32,
    knee: f32,
    reduction: f32,
    release: f32,
    slope: f32,
    threshold: f32,
}

struct Reflection {
    samples: Vec<f32>,
    cursor: usize,
    feedback: f32,
    low: f32,
}

struct Reverb {
    pre_delay: Vec<[f32; 2]>,
    tap: usize,
    cursor: usize,
    lines: [Reflection; 4],
    damping: f32,
    mix: f32,
}

// Up to ten seconds of line, and feedback held below 1 so the repeats always die away.
fn create_audio_delay_processor(
    effect: &AudioDelayEffect,
    sample_rate: f32,
) -> AudioDelayProcessor {
    let rate = finite_or(sample_rate, 48_000.0).clamp(1.0, 384_000.0);
    // The write head advances independently of both taps. Moving a tap can reach older samples
    // even after a sweep through shorter times, without resizing or copying a line.
    let mut delay = AudioDelayProcessor {
        damping: 0.0,
        low: [0.0; 2],
        feedback: 0.0,
        lines: vec![[0.0; 2]; (rate * 10.0).round() as usize],
        taps: [1; 2],
        mix: 0.0,
        position: 0,
    };
    delay.update(effect, rate);
    return delay;
}

// The coefficients are the standard second-order audio equalizer forms, normalized by a0. The shelves
// use a slope of 1, as the browser's shelves do, so `q` shapes only the pass, peak and notch types.
fn create_audio_filter_processor(
    effect: &AudioFilterEffect,
    sample_rate: f32,
) -> AudioFilterProcessor {
    let nyquist = sample_rate * 0.5;
    let frequency = finite_or(effect.frequency, 1_000.0).clamp(1.0, nyquist * 0.999);
    let q = finite_or(effect.q, std::f32::consts::FRAC_1_SQRT_2).max(1.0e-4);
    let gain = finite_or(effect.gain, 0.0);
    let omega = 2.0 * PI * frequency / sample_rate;
    let (sin, cos) = omega.sin_cos();
    let alpha = sin / (2.0 * q);
    let amplitude = 10.0_f32.powf(gain / 40.0);
    let shelf_alpha = sin / 2.0 * std::f32::consts::SQRT_2;
    let root = 2.0 * amplitude.sqrt() * shelf_alpha;
    let (b0, b1, b2, a0, a1, a2) = match effect.filter_type {
        AudioFilterType::LowPass => (
            (1.0 - cos) / 2.0,
            1.0 - cos,
            (1.0 - cos) / 2.0,
            1.0 + alpha,
            -2.0 * cos,
            1.0 - alpha,
        ),
        AudioFilterType::HighPass => (
            (1.0 + cos) / 2.0,
            -(1.0 + cos),
            (1.0 + cos) / 2.0,
            1.0 + alpha,
            -2.0 * cos,
            1.0 - alpha,
        ),
        AudioFilterType::BandPass => (alpha, 0.0, -alpha, 1.0 + alpha, -2.0 * cos, 1.0 - alpha),
        AudioFilterType::Notch => (1.0, -2.0 * cos, 1.0, 1.0 + alpha, -2.0 * cos, 1.0 - alpha),
        AudioFilterType::Peak => (
            1.0 + alpha * amplitude,
            -2.0 * cos,
            1.0 - alpha * amplitude,
            1.0 + alpha / amplitude,
            -2.0 * cos,
            1.0 - alpha / amplitude,
        ),
        AudioFilterType::LowShelf => (
            amplitude * ((amplitude + 1.0) - (amplitude - 1.0) * cos + root),
            2.0 * amplitude * ((amplitude - 1.0) - (amplitude + 1.0) * cos),
            amplitude * ((amplitude + 1.0) - (amplitude - 1.0) * cos - root),
            (amplitude + 1.0) + (amplitude - 1.0) * cos + root,
            -2.0 * ((amplitude - 1.0) + (amplitude + 1.0) * cos),
            (amplitude + 1.0) + (amplitude - 1.0) * cos - root,
        ),
        AudioFilterType::HighShelf => (
            amplitude * ((amplitude + 1.0) + (amplitude - 1.0) * cos + root),
            -2.0 * amplitude * ((amplitude - 1.0) + (amplitude + 1.0) * cos),
            amplitude * ((amplitude + 1.0) + (amplitude - 1.0) * cos - root),
            (amplitude + 1.0) - (amplitude - 1.0) * cos + root,
            2.0 * ((amplitude - 1.0) - (amplitude + 1.0) * cos),
            (amplitude + 1.0) - (amplitude - 1.0) * cos - root,
        ),
    };
    return AudioFilterProcessor {
        a1: a1 / a0,
        a2: a2 / a0,
        b0: b0 / a0,
        b1: b1 / a0,
        b2: b2 / a0,
        history: [[0.0; 4]; 2],
    };
}

fn create_compressor(effect: &AudioCompressorEffect, sample_rate: f32) -> Compressor {
    let coefficient = |seconds: f32| {
        if seconds > 0.0 {
            (-1.0 / (seconds * sample_rate.max(1.0))).exp()
        } else {
            0.0
        }
    };
    return Compressor {
        attack: coefficient(finite_or(effect.attack, 0.003)),
        knee: finite_or(effect.knee, 6.0).clamp(0.0, 40.0),
        reduction: 0.0,
        release: coefficient(finite_or(effect.release, 0.25)),
        slope: 1.0 - 1.0 / finite_or(effect.ratio, 4.0).clamp(1.0, 20.0),
        threshold: finite_or(effect.threshold, -24.0).clamp(-100.0, 0.0),
    };
}

// flight-lint: allow(contract-vocabulary) the registry owns boxed effect processors
/// Builds a stereo-linked compressor with a soft knee and attack/release smoothing in dB.
pub fn create_software_audio_compressor_effect_processor(
    effect: &dyn AudioEffect,
    sample_rate: f32,
) -> Option<Box<dyn SoftwareAudioEffectProcessor>> {
    let any: &dyn std::any::Any = effect;
    let effect = any.downcast_ref::<AudioCompressorEffect>()?;
    return Some(Box::new(create_compressor(effect, sample_rate)));
}

// flight-lint: allow(contract-vocabulary) returns the boxed processor the registry's factory type requires
/// The built-in delay processor for an `AudioDelayEffect` at `sample_rate`: a feedback line per
/// channel at `delay_time`, with `feedback` and `mix`. Any other descriptor returns `None`.
pub fn create_software_audio_delay_effect_processor(
    effect: &dyn AudioEffect,
    sample_rate: f32,
) -> Option<Box<dyn SoftwareAudioEffectProcessor>> {
    let any: &dyn std::any::Any = effect;
    let delay = any.downcast_ref::<AudioDelayEffect>()?;
    return Some(Box::new(create_audio_delay_processor(delay, sample_rate)));
}

// flight-lint: allow(contract-vocabulary) returns the boxed processor the registry's factory type requires
/// The built-in filter processor for an `AudioFilterEffect` at `sample_rate`: a second-order filter
/// per channel. Any other descriptor returns `None`.
pub fn create_software_audio_filter_effect_processor(
    effect: &dyn AudioEffect,
    sample_rate: f32,
) -> Option<Box<dyn SoftwareAudioEffectProcessor>> {
    let any: &dyn std::any::Any = effect;
    let filter = any.downcast_ref::<AudioFilterEffect>()?;
    return Some(Box::new(create_audio_filter_processor(filter, sample_rate)));
}

// flight-lint: allow(contract-vocabulary) the registry owns boxed effect processors
/// Builds a damped feedback network with each path scaled to fall 60 dB over the decay time.
pub fn create_software_audio_reverb_effect_processor(
    effect: &dyn AudioEffect,
    sample_rate: f32,
) -> Option<Box<dyn SoftwareAudioEffectProcessor>> {
    let any: &dyn std::any::Any = effect;
    let effect = any.downcast_ref::<AudioReverbEffect>()?;
    let rate = finite_or(sample_rate, 48_000.0).clamp(1.0, 384_000.0);
    let lines = [0.0137, 0.0173, 0.0199, 0.0239].map(|seconds: f32| {
        let length = (seconds * rate).round().max(1.0) as usize;
        Reflection {
            samples: vec![0.0; length],
            cursor: 0,
            feedback: 0.0,
            low: 0.0,
        }
    });
    let mut reverb = Reverb {
        pre_delay: vec![[0.0; 2]; rate.round() as usize],
        tap: 0,
        cursor: 0,
        lines,
        damping: 0.0,
        mix: 0.0,
    };
    reverb.update(effect, rate);
    return Some(Box::new(reverb));
}

fn finite_or(value: f32, fallback: f32) -> f32 {
    return if value.is_finite() { value } else { fallback };
}

fn process_audio_delay(delay: &mut AudioDelayProcessor, frames: &mut [f32]) {
    for frame in frames.chunks_exact_mut(2) {
        for (channel, sample) in frame.iter_mut().enumerate() {
            let read =
                (delay.position + delay.lines.len() - delay.taps[channel]) % delay.lines.len();
            let repeat = delay.lines[read][channel];
            let low = repeat * (1.0 - delay.damping) + delay.low[channel] * delay.damping;
            delay.low[channel] = low;
            delay.lines[delay.position][channel] = *sample + low * delay.feedback;
            *sample = *sample * (1.0 - delay.mix) + repeat * delay.mix;
        }
        delay.position = (delay.position + 1) % delay.lines.len();
    }
}

// History per channel: [x1, x2, y1, y2].
fn process_audio_filter(filter: &mut AudioFilterProcessor, frames: &mut [f32]) {
    for frame in frames.chunks_exact_mut(2) {
        for (channel, sample) in frame.iter_mut().enumerate() {
            let [x1, x2, y1, y2] = filter.history[channel];
            let x = *sample;
            let y =
                filter.b0 * x + filter.b1 * x1 + filter.b2 * x2 - filter.a1 * y1 - filter.a2 * y2;
            filter.history[channel] = [x, x1, y, y1];
            *sample = y;
        }
    }
}

fn process_audio_compressor(compressor: &mut Compressor, frames: &mut [f32]) {
    for frame in frames.chunks_exact_mut(2) {
        // Link the channels so a peak on one side cannot move the stereo image.
        let peak = frame[0].abs().max(frame[1].abs()).max(1.0e-12);
        let over = 20.0 * peak.log10() - compressor.threshold;
        let half = compressor.knee * 0.5;
        let target = compressor.slope
            * if over <= -half {
                0.0
            } else if over >= half {
                over
            } else {
                (over + half).powi(2) / (2.0 * compressor.knee)
            };
        let smoothing = if target > compressor.reduction {
            compressor.attack
        } else {
            compressor.release
        };
        compressor.reduction = target + smoothing * (compressor.reduction - target);
        let gain = 10.0_f32.powf(-compressor.reduction / 20.0);
        frame[0] *= gain;
        frame[1] *= gain;
    }
}

fn process_audio_reverb(reverb: &mut Reverb, frames: &mut [f32]) {
    for frame in frames.chunks_exact_mut(2) {
        let dry = [frame[0], frame[1]];
        let length = reverb.pre_delay.len();
        let input = if reverb.tap == 0 {
            dry
        } else {
            reverb.pre_delay[(reverb.cursor + length - reverb.tap) % length]
        };
        reverb.pre_delay[reverb.cursor] = dry;
        reverb.cursor = (reverb.cursor + 1) % length;
        // Orthogonal feedback mixes four unequal paths without adding loop gain.
        let [a, b, c, d] = reverb
            .lines
            .each_ref()
            .map(|line| line.samples[line.cursor]);
        let paths = [a + b + c + d, a - b + c - d, a + b - c - d, a - b - c + d];
        for (i, line) in reverb.lines.iter_mut().enumerate() {
            line.low += (1.0 - reverb.damping) * (0.5 * paths[i] - line.low);
            line.samples[line.cursor] = input[i % 2] + line.feedback * line.low;
            line.cursor = (line.cursor + 1) % line.samples.len();
        }
        for (i, tail) in [a + c, b + d].into_iter().enumerate() {
            let wet = 0.25 * (input[i] + tail);
            frame[i] += reverb.mix * (wet - frame[i]);
        }
    }
}

fn update_audio_reverb(reverb: &mut Reverb, effect: &dyn AudioEffect, sample_rate: f32) {
    let any: &dyn std::any::Any = effect;
    let Some(effect) = any.downcast_ref::<AudioReverbEffect>() else {
        return;
    };
    let rate = finite_or(sample_rate, 48_000.0).clamp(1.0, 384_000.0);
    let decay = finite_or(effect.decay_time, 1.5).clamp(0.01, 30.0);
    let pre_delay = finite_or(effect.pre_delay, 0.02).clamp(0.0, 1.0);
    reverb.tap = ((rate * pre_delay).round() as usize).min(reverb.pre_delay.len());
    reverb.damping = finite_or(effect.damping, 0.5).clamp(0.0, 0.99);
    reverb.mix = finite_or(effect.mix, 0.3).clamp(0.0, 1.0);
    for line in &mut reverb.lines {
        line.feedback = 0.001_f32.powf(line.samples.len() as f32 / (rate * decay));
    }
}

impl SoftwareAudioEffectProcessor for AudioDelayProcessor {
    fn process(&mut self, frames: &mut [f32]) {
        process_audio_delay(self, frames);
    }

    fn update(&mut self, effect: &dyn AudioEffect, sample_rate: f32) {
        let any: &dyn std::any::Any = effect;
        let Some(effect) = any.downcast_ref::<AudioDelayEffect>() else {
            return;
        };
        let seconds = finite_or(effect.delay_time, 0.0).clamp(0.0, 10.0);
        let rate = finite_or(sample_rate, 48_000.0).clamp(1.0, 384_000.0);
        self.taps = [effect.left_delay_time, effect.right_delay_time].map(|tap| {
            let time = if tap.is_finite() && tap > 0.0 {
                tap.min(10.0)
            } else {
                seconds
            };
            ((time * rate).round() as usize).clamp(1, self.lines.len())
        });
        self.damping = finite_or(effect.damping, 0.0).clamp(0.0, 0.99);
        self.feedback = finite_or(effect.feedback, 0.0).clamp(0.0, 0.99);
        self.mix = finite_or(effect.mix, 0.0).clamp(0.0, 1.0);
    }
}

impl SoftwareAudioEffectProcessor for AudioFilterProcessor {
    fn process(&mut self, frames: &mut [f32]) {
        process_audio_filter(self, frames);
    }

    fn update(&mut self, effect: &dyn AudioEffect, sample_rate: f32) {
        let any: &dyn std::any::Any = effect;
        if let Some(effect) = any.downcast_ref::<AudioFilterEffect>() {
            *self = AudioFilterProcessor {
                history: self.history,
                ..create_audio_filter_processor(effect, sample_rate)
            };
        }
    }
}

impl SoftwareAudioEffectProcessor for Compressor {
    fn process(&mut self, frames: &mut [f32]) {
        process_audio_compressor(self, frames);
    }

    fn update(&mut self, effect: &dyn AudioEffect, sample_rate: f32) {
        let any: &dyn std::any::Any = effect;
        if let Some(effect) = any.downcast_ref::<AudioCompressorEffect>() {
            *self = Compressor {
                reduction: self.reduction,
                ..create_compressor(effect, sample_rate)
            };
        }
    }
}

impl SoftwareAudioEffectProcessor for Reverb {
    fn process(&mut self, frames: &mut [f32]) {
        process_audio_reverb(self, frames);
    }

    fn update(&mut self, effect: &dyn AudioEffect, sample_rate: f32) {
        update_audio_reverb(self, effect, sample_rate);
    }
}
