//! flight-compiler: rust-only

use std::f32::consts::PI;

use flight_audio_effects::{
    AUDIO_DELAY_EFFECT_KIND, AUDIO_FILTER_EFFECT_KIND, AudioDelayEffect, AudioEffect,
    AudioFilterEffect, AudioFilterType,
};

/// The running state of one effect in a bus chain, built from its descriptor at the device rate.
pub(crate) enum AudioEffectProcessor {
    Delay(AudioDelayProcessor),
    Filter(AudioFilterProcessor),
}

/// A feedback delay line per channel.
pub(crate) struct AudioDelayProcessor {
    feedback: f32,
    lines: [Vec<f32>; 2],
    mix: f32,
    position: usize,
}

/// A second-order filter in direct form I, one history per channel.
pub(crate) struct AudioFilterProcessor {
    a1: f32,
    a2: f32,
    b0: f32,
    b1: f32,
    b2: f32,
    history: [[f32; 4]; 2],
}

// Up to ten seconds of line, and feedback held below 1 so the repeats always die away.
fn create_audio_delay_processor(
    effect: &AudioDelayEffect,
    sample_rate: f32,
) -> AudioDelayProcessor {
    let seconds = if effect.delay_time.is_finite() {
        effect.delay_time.clamp(0.0, 10.0)
    } else {
        0.0
    };
    let length = ((seconds * sample_rate).round() as usize).max(1);
    return AudioDelayProcessor {
        feedback: finite_or(effect.feedback, 0.0).clamp(0.0, 0.99),
        lines: [vec![0.0; length], vec![0.0; length]],
        mix: finite_or(effect.mix, 0.0).clamp(0.0, 1.0),
        position: 0,
    };
}

/// The processor for `effect` at `sample_rate`, or `None` for a kind this mixer has no handler for.
pub(crate) fn create_audio_effect_processor(
    effect: &dyn AudioEffect,
    sample_rate: f32,
) -> Option<AudioEffectProcessor> {
    let any: &dyn std::any::Any = effect;
    if let Some(filter) = any.downcast_ref::<AudioFilterEffect>() {
        return Some(AudioEffectProcessor::Filter(create_audio_filter_processor(
            filter,
            sample_rate,
        )));
    }
    if let Some(delay) = any.downcast_ref::<AudioDelayEffect>() {
        return Some(AudioEffectProcessor::Delay(create_audio_delay_processor(
            delay,
            sample_rate,
        )));
    }
    return None;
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

fn finite_or(value: f32, fallback: f32) -> f32 {
    return if value.is_finite() { value } else { fallback };
}

/// Whether this mixer applies effects of `kind`.
pub(crate) fn is_audio_effect_kind_processed(kind: &str) -> bool {
    return kind == AUDIO_DELAY_EFFECT_KIND || kind == AUDIO_FILTER_EFFECT_KIND;
}

fn process_audio_delay(delay: &mut AudioDelayProcessor, frames: &mut [f32]) {
    let length = delay.lines[0].len();
    for frame in frames.chunks_exact_mut(2) {
        for (channel, sample) in frame.iter_mut().enumerate() {
            let repeat = delay.lines[channel][delay.position];
            delay.lines[channel][delay.position] = *sample + repeat * delay.feedback;
            *sample = *sample * (1.0 - delay.mix) + repeat * delay.mix;
        }
        delay.position = (delay.position + 1) % length;
    }
}

/// Runs `processor` in place over interleaved stereo `frames`.
pub(crate) fn process_audio_effect(processor: &mut AudioEffectProcessor, frames: &mut [f32]) {
    match processor {
        AudioEffectProcessor::Delay(delay) => process_audio_delay(delay, frames),
        AudioEffectProcessor::Filter(filter) => process_audio_filter(filter, frames),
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
