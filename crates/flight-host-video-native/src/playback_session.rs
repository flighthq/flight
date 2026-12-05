use std::sync::atomic::Ordering;
use std::time::Instant;

use flight_video_codec::DecodedVideo;

use crate::types::{VideoPlaybackState, NativeVideoSession};

#[cfg(test)]
mod tests {
    use flight_video_codec::{DecodedVideo, DecodedVideoFrame};

    use super::*;

    // flight-lint: allow(hidden-state) test fixture snapshots a monotonic instant only to initialize an idle session
    fn session() -> NativeVideoSession {
        return create_video_session(
            DecodedVideo {
                frame_rate_den: 1,
                frame_rate_num: 1,
                frames: vec![DecodedVideoFrame {
                    data: vec![255, 0, 0, 255].into_boxed_slice(),
                }]
                .into_boxed_slice(),
                height: 1,
                width: 1,
            },
            false,
            Instant::now(),
        )
        .unwrap();
    }

    #[test]
    fn release_frees_decoded_storage_exactly_once() {
        let session = session();
        release_video_session(&session);
        release_video_session(&session);
        assert_eq!(session.release_count.load(Ordering::Acquire), 1);
        assert!(session.decoded.read().unwrap().is_none());
        assert!(!is_video_session_ready(&session));
    }
}

// flight-lint: allow(f64) D1: host video current time and duration are canonical JS-number seconds
pub(crate) fn create_video_session(
    decoded: DecodedVideo,
    muted: bool,
    now: Instant,
) -> Option<NativeVideoSession> {
    let frame_bytes = decoded.width.checked_mul(decoded.height)?.checked_mul(4)?;
    if decoded.width == 0
        || decoded.height == 0
        || decoded.frame_rate_num == 0
        || decoded.frame_rate_den == 0
        || decoded.frames.is_empty()
        || decoded
            .frames
            .iter()
            .any(|frame| frame.data.len() != frame_bytes)
    {
        return None;
    }
    return Some(NativeVideoSession {
        decoded: std::sync::RwLock::new(Some(decoded)),
        playback: std::sync::Mutex::new(VideoPlaybackState {
            current_time: 0.0,
            looped: false,
            muted,
            playback_rate: 1.0,
            playing: false,
            started_at: now,
            started_time: 0.0,
            volume: 1.0,
        }),
        release_count: std::sync::atomic::AtomicU32::new(0),
        released: std::sync::atomic::AtomicBool::new(false),
    });
}

// flight-lint: allow(f64) D1: frame choice derives from the canonical host video clock seconds
pub(crate) fn get_video_session_current_frame_index(
    session: &NativeVideoSession,
    now: Instant,
) -> Option<usize> {
    if is_video_session_released(session) {
        return None;
    }
    let duration = get_video_session_duration(session);
    let current_time = {
        let mut playback = session.playback.lock().unwrap();
        synchronize_playback(&mut playback, duration, now);
        playback.current_time
    };
    let decoded = session.decoded.read().unwrap();
    let decoded = decoded.as_ref()?;
    let rate = f64::from(decoded.frame_rate_num) / f64::from(decoded.frame_rate_den);
    let index = (current_time * rate).floor() as usize;
    return Some(index.min(decoded.frames.len() - 1));
}

// flight-lint: allow(f64) D1: host video current time is canonical JS-number seconds
pub(crate) fn get_video_session_current_time(session: &NativeVideoSession, now: Instant) -> f64 {
    if is_video_session_released(session) {
        return 0.0;
    }
    let duration = get_video_session_duration(session);
    let mut playback = session.playback.lock().unwrap();
    synchronize_playback(&mut playback, duration, now);
    return playback.current_time;
}

// flight-lint: allow(f64) D1: host video duration is canonical JS-number seconds
pub(crate) fn get_video_session_duration(session: &NativeVideoSession) -> f64 {
    let decoded = session.decoded.read().unwrap();
    let Some(decoded) = decoded.as_ref() else {
        return 0.0;
    };
    return decoded.frames.len() as f64 * f64::from(decoded.frame_rate_den)
        / f64::from(decoded.frame_rate_num);
}

pub(crate) fn get_video_session_height(session: &NativeVideoSession) -> u32 {
    if is_video_session_released(session) {
        return 0;
    }
    let decoded = session.decoded.read().unwrap();
    return decoded
        .as_ref()
        .and_then(|decoded| u32::try_from(decoded.height).ok())
        .unwrap_or(0);
}

pub(crate) fn get_video_session_looped(session: &NativeVideoSession) -> bool {
    return !is_video_session_released(session) && session.playback.lock().unwrap().looped;
}

pub(crate) fn get_video_session_muted(session: &NativeVideoSession) -> bool {
    return !is_video_session_released(session) && session.playback.lock().unwrap().muted;
}

pub(crate) fn get_video_session_playback_rate(session: &NativeVideoSession) -> f32 {
    return if is_video_session_released(session) {
        0.0
    } else {
        session.playback.lock().unwrap().playback_rate
    };
}

pub(crate) fn get_video_session_volume(session: &NativeVideoSession) -> f32 {
    return if is_video_session_released(session) {
        0.0
    } else {
        session.playback.lock().unwrap().volume
    };
}

pub(crate) fn get_video_session_width(session: &NativeVideoSession) -> u32 {
    if is_video_session_released(session) {
        return 0;
    }
    let decoded = session.decoded.read().unwrap();
    return decoded
        .as_ref()
        .and_then(|decoded| u32::try_from(decoded.width).ok())
        .unwrap_or(0);
}

pub(crate) fn is_video_session_ready(session: &NativeVideoSession) -> bool {
    return !is_video_session_released(session) && session.decoded.read().unwrap().is_some();
}

pub(crate) fn is_video_session_released(session: &NativeVideoSession) -> bool {
    return session.released.load(Ordering::Acquire);
}

// flight-lint: allow(f64) D1: host video pause synchronizes canonical JS-number seconds
pub(crate) fn pause_video_session(session: &NativeVideoSession, now: Instant) {
    if is_video_session_released(session) {
        return;
    }
    let duration = get_video_session_duration(session);
    let mut playback = session.playback.lock().unwrap();
    synchronize_playback(&mut playback, duration, now);
    playback.playing = false;
}

// flight-lint: allow(f64) D1: host video play synchronizes canonical JS-number seconds
pub(crate) fn play_video_session(session: &NativeVideoSession, now: Instant) -> bool {
    if is_video_session_released(session) {
        return false;
    }
    let duration = get_video_session_duration(session);
    let mut playback = session.playback.lock().unwrap();
    synchronize_playback(&mut playback, duration, now);
    if playback.current_time >= duration && duration > 0.0 {
        playback.current_time = 0.0;
    }
    playback.playing = true;
    playback.started_at = now;
    playback.started_time = playback.current_time;
    return true;
}

pub(crate) fn release_video_session(session: &NativeVideoSession) {
    if !session.released.swap(true, Ordering::AcqRel) {
        session.release_count.fetch_add(1, Ordering::AcqRel);
        *session.decoded.write().unwrap() = None;
        session.playback.lock().unwrap().playing = false;
    }
}

// flight-lint: allow(f64) D1: host video current time is canonical JS-number seconds
pub(crate) fn set_video_session_current_time(
    session: &NativeVideoSession,
    value: f64,
    now: Instant,
) {
    if is_video_session_released(session) || !value.is_finite() {
        return;
    }
    let duration = get_video_session_duration(session);
    let mut playback = session.playback.lock().unwrap();
    playback.current_time = value.clamp(0.0, duration);
    playback.started_at = now;
    playback.started_time = playback.current_time;
}

pub(crate) fn set_video_session_looped(session: &NativeVideoSession, value: bool) {
    if !is_video_session_released(session) {
        session.playback.lock().unwrap().looped = value;
    }
}

pub(crate) fn set_video_session_muted(session: &NativeVideoSession, value: bool) {
    if !is_video_session_released(session) {
        session.playback.lock().unwrap().muted = value;
    }
}

// flight-lint: allow(f64) D1: host video playback rate synchronizes canonical JS-number seconds
pub(crate) fn set_video_session_playback_rate(
    session: &NativeVideoSession,
    value: f32,
    now: Instant,
) {
    if is_video_session_released(session) || !value.is_finite() || value <= 0.0 {
        return;
    }
    let duration = get_video_session_duration(session);
    let mut playback = session.playback.lock().unwrap();
    synchronize_playback(&mut playback, duration, now);
    playback.playback_rate = value;
    playback.started_at = now;
    playback.started_time = playback.current_time;
}

pub(crate) fn set_video_session_volume(session: &NativeVideoSession, value: f32) {
    if !is_video_session_released(session) && value.is_finite() {
        session.playback.lock().unwrap().volume = value.clamp(0.0, 1.0);
    }
}

// flight-lint: allow(f64) D1: host video playback advances in canonical JS-number seconds
fn synchronize_playback(playback: &mut VideoPlaybackState, duration: f64, now: Instant) {
    if !playback.playing || duration <= 0.0 {
        return;
    }
    let elapsed = now.duration_since(playback.started_at).as_secs_f64();
    let next = playback.started_time + elapsed * f64::from(playback.playback_rate);
    if playback.looped {
        playback.current_time = next % duration;
        playback.started_at = now;
        playback.started_time = playback.current_time;
    } else if next >= duration {
        playback.current_time = duration;
        playback.playing = false;
    } else {
        playback.current_time = next;
    }
}
