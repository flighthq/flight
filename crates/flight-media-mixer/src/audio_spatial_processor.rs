//! flight-compiler: rust-only

use std::f32::consts::{FRAC_PI_2, PI};

use flight_media::{AudioDistanceModel, AudioEmitter, AudioListener};

/// A listener's placement, copied when the host is given it.
#[derive(Clone, Copy)]
pub(crate) struct AudioListenerPlacement {
    forward: [f32; 3],
    position: [f32; 3],
    up: [f32; 3],
}

/// An emitter's fields, copied when the host is given it.
#[derive(Clone, Copy)]
pub(crate) struct AudioEmitterPlacement {
    cone_inner_angle: f32,
    cone_outer_angle: f32,
    cone_outer_gain: f32,
    direction: [f32; 3],
    distance_model: AudioDistanceModel,
    max_distance: f32,
    position: [f32; 3],
    reference_distance: f32,
    rolloff: f32,
}

/// The level and stereo placement of one positioned source for one mix: a gain from distance and
/// cone, and the equal-power pan gains for its azimuth.
#[derive(Clone, Copy)]
pub(crate) struct AudioSpatialGains {
    azimuth: f32,
    gain: f32,
}

pub(crate) fn create_audio_emitter_placement(emitter: &AudioEmitter) -> AudioEmitterPlacement {
    return AudioEmitterPlacement {
        cone_inner_angle: emitter.cone_inner_angle,
        cone_outer_angle: emitter.cone_outer_angle,
        cone_outer_gain: emitter.cone_outer_gain,
        direction: [
            emitter.direction_x,
            emitter.direction_y,
            emitter.direction_z,
        ],
        distance_model: emitter.distance_model,
        max_distance: emitter.max_distance,
        position: [emitter.x, emitter.y, emitter.z],
        reference_distance: emitter.reference_distance,
        rolloff: emitter.rolloff,
    };
}

pub(crate) fn create_audio_listener_placement(listener: &AudioListener) -> AudioListenerPlacement {
    return AudioListenerPlacement {
        forward: [listener.forward_x, listener.forward_y, listener.forward_z],
        position: [listener.x, listener.y, listener.z],
        up: [listener.up_x, listener.up_y, listener.up_z],
    };
}

/// Runs a stereo frame through the gains: the equal-power panning of a stereo input, which leaves a
/// source straight ahead as it was and folds the far channel into the near one as it turns.
pub(crate) fn apply_audio_spatial_gains(
    gains: AudioSpatialGains,
    left: f32,
    right: f32,
) -> (f32, f32) {
    let azimuth = gains.azimuth;
    let x = if azimuth <= 0.0 {
        (azimuth + 90.0) / 90.0
    } else {
        azimuth / 90.0
    };
    let (gain_right, gain_left) = (x * FRAC_PI_2).sin_cos();
    let (out_left, out_right) = if azimuth <= 0.0 {
        (left + right * gain_left, right * gain_right)
    } else {
        (left * gain_left, right + left * gain_right)
    };
    return (out_left * gains.gain, out_right * gains.gain);
}

// Zero when the source is at the listener or the listener's facing is degenerate.
fn compute_audio_azimuth(listener: &AudioListenerPlacement, offset: [f32; 3]) -> f32 {
    let Some(direction) = normalize(offset) else {
        return 0.0;
    };
    let (Some(forward), Some(right)) = (
        normalize(listener.forward),
        normalize(cross(listener.forward, listener.up)),
    ) else {
        return 0.0;
    };
    let up = cross(right, forward);
    let up_projection = dot(direction, up);
    let Some(projected) = normalize(subtract(direction, scale(up, up_projection))) else {
        return 0.0;
    };
    let mut azimuth = dot(projected, right).clamp(-1.0, 1.0).acos() * 180.0 / PI;
    if dot(projected, forward) < 0.0 {
        azimuth = 360.0 - azimuth;
    }
    azimuth = if (0.0..=270.0).contains(&azimuth) {
        90.0 - azimuth
    } else {
        450.0 - azimuth
    };
    // Behind the listener mirrors to the front, so the pan stays within a quarter turn either side.
    if azimuth < -90.0 {
        azimuth = -180.0 - azimuth;
    } else if azimuth > 90.0 {
        azimuth = 180.0 - azimuth;
    }
    return azimuth;
}

// Full level inside the inner cone, `cone_outer_gain` outside the outer cone, blended between.
fn compute_audio_cone_gain(
    emitter: &AudioEmitterPlacement,
    listener: &AudioListenerPlacement,
) -> f32 {
    if emitter.cone_inner_angle >= 360.0 && emitter.cone_outer_angle >= 360.0 {
        return 1.0;
    }
    let (Some(axis), Some(toward)) = (
        normalize(emitter.direction),
        normalize(subtract(listener.position, emitter.position)),
    ) else {
        return 1.0;
    };
    let angle = dot(axis, toward).clamp(-1.0, 1.0).acos() * 180.0 / PI;
    let inner = emitter.cone_inner_angle.abs() / 2.0;
    let outer = emitter.cone_outer_angle.abs() / 2.0;
    if angle <= inner {
        return 1.0;
    }
    if angle >= outer {
        return emitter.cone_outer_gain;
    }
    let x = (angle - inner) / (outer - inner);
    return (1.0 - x) + emitter.cone_outer_gain * x;
}

// The level of the emitter at `distance` by its model, at full level within the reference distance.
fn compute_audio_distance_gain(emitter: &AudioEmitterPlacement, distance: f32) -> f32 {
    let reference = emitter.reference_distance.max(0.0);
    let rolloff = emitter.rolloff.max(0.0);
    return match emitter.distance_model {
        AudioDistanceModel::Linear => {
            let max = emitter.max_distance.max(reference);
            if max <= reference {
                return 1.0;
            }
            let clamped = distance.clamp(reference, max);
            1.0 - rolloff.min(1.0) * (clamped - reference) / (max - reference)
        }
        AudioDistanceModel::Inverse => {
            let clamped = distance.max(reference);
            let denominator = reference + rolloff * (clamped - reference);
            if denominator <= 0.0 {
                1.0
            } else {
                reference / denominator
            }
        }
        AudioDistanceModel::Exponential => {
            if reference <= 0.0 {
                return 1.0;
            }
            (distance.max(reference) / reference).powf(-rolloff)
        }
    };
}

/// The gains of `emitter` heard by `listener`: the azimuth in degrees, folded into [-90, 90] with
/// positive to the listener's right, and the product of the distance and cone gains.
pub(crate) fn compute_audio_spatial_gains(
    listener: &AudioListenerPlacement,
    emitter: &AudioEmitterPlacement,
) -> AudioSpatialGains {
    let offset = subtract(emitter.position, listener.position);
    let distance = length(offset);
    let gain =
        compute_audio_distance_gain(emitter, distance) * compute_audio_cone_gain(emitter, listener);
    let gain = if gain.is_finite() { gain.max(0.0) } else { 0.0 };
    return AudioSpatialGains {
        azimuth: compute_audio_azimuth(listener, offset),
        gain,
    };
}

fn cross(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    return [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ];
}

fn dot(a: [f32; 3], b: [f32; 3]) -> f32 {
    return a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
}

/// The listener a graph hears from until it is given one: at the origin, facing -z with +y up.
pub(crate) fn get_default_audio_listener_placement() -> AudioListenerPlacement {
    return AudioListenerPlacement {
        forward: [0.0, 0.0, -1.0],
        position: [0.0, 0.0, 0.0],
        up: [0.0, 1.0, 0.0],
    };
}

fn length(a: [f32; 3]) -> f32 {
    return dot(a, a).sqrt();
}

fn normalize(a: [f32; 3]) -> Option<[f32; 3]> {
    let size = length(a);
    if !size.is_finite() || size <= 1.0e-12 {
        return None;
    }
    return Some(scale(a, 1.0 / size));
}

fn scale(a: [f32; 3], factor: f32) -> [f32; 3] {
    return [a[0] * factor, a[1] * factor, a[2] * factor];
}

fn subtract(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    return [a[0] - b[0], a[1] - b[1], a[2] - b[2]];
}
