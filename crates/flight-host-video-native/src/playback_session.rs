use std::sync::atomic::Ordering;
use std::time::Instant;

use flight_video_codec::{DecodedVideo, TimedVideoFrame};

use crate::types::{
    NativeVideoSession, NativeVideoTimedFrame, NativeVideoTimeline, VideoPlaybackState,
};

#[cfg(test)]
mod tests {
    use flight_video_codec::{DecodedVideo, DecodedVideoFrame};

    use super::*;

    // flight-lint: allow(hidden-state) test fixture snapshots a monotonic instant only to initialize an idle session
    fn session() -> NativeVideoSession {
        return create_video_session(
            create_y4m_video_timeline(DecodedVideo {
                frame_rate_den: 1,
                frame_rate_num: 1,
                frames: vec![DecodedVideoFrame {
                    data: vec![255, 0, 0, 255].into_boxed_slice(),
                }]
                .into_boxed_slice(),
                height: 1,
                width: 1,
            })
            .unwrap(),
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

// Presentation-ordered stream frames on a timeline whose zero is the earliest timestamp. Each frame
// lasts until the next one starts; the last lasts its own duration, else the gap before it, else
// one thirtieth of a second.
// flight-lint: allow(f64) D1: stream microseconds become canonical JS-number seconds
pub(crate) fn create_stream_video_timeline(
    mut frames: Vec<TimedVideoFrame>,
) -> Option<NativeVideoTimeline> {
    frames.sort_by_key(|frame| frame.timestamp_us);
    let origin = frames.first()?.timestamp_us;
    let to_seconds = |timestamp_us: i64| (timestamp_us - origin) as f64 / 1_000_000.0;
    let last = frames.last()?;
    let last_start = to_seconds(last.timestamp_us);
    let previous_gap = frames
        .len()
        .checked_sub(2)
        .map(|index| last_start - to_seconds(frames[index].timestamp_us))
        .filter(|gap| *gap > 0.0);
    let last_duration = last
        .duration_us
        .filter(|value| *value > 0)
        .map(|value| value as f64 / 1_000_000.0)
        .or(previous_gap)
        .unwrap_or(1.0 / 30.0);
    let duration = last_start + last_duration;
    let frames = frames
        .into_iter()
        .map(|frame| NativeVideoTimedFrame {
            start: to_seconds(frame.timestamp_us),
            data: frame.data,
            height: frame.height,
            width: frame.width,
        })
        .collect();
    return Some(NativeVideoTimeline {
        duration,
        fixed_rate: None,
        frames,
    });
}

pub(crate) fn create_video_session(
    timeline: NativeVideoTimeline,
    muted: bool,
    now: Instant,
) -> Option<NativeVideoSession> {
    if !is_video_timeline_valid(&timeline) {
        return None;
    }
    return Some(NativeVideoSession {
        decoded: std::sync::RwLock::new(Some(timeline)),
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

// Y4M frames at their exact constant rate, so frame selection and duration match the whole-file
// decoder's fixed frame clock.
// flight-lint: allow(f64) D1: Y4M frame times are canonical JS-number seconds
pub(crate) fn create_y4m_video_timeline(decoded: DecodedVideo) -> Option<NativeVideoTimeline> {
    if decoded.frame_rate_num == 0 || decoded.frame_rate_den == 0 {
        return None;
    }
    let rate_den = f64::from(decoded.frame_rate_den);
    let rate_num = f64::from(decoded.frame_rate_num);
    let duration = decoded.frames.len() as f64 * rate_den / rate_num;
    let (width, height) = (decoded.width, decoded.height);
    let frames = decoded
        .frames
        .into_vec()
        .into_iter()
        .enumerate()
        .map(|(index, frame)| NativeVideoTimedFrame {
            data: frame.data,
            height,
            start: index as f64 * rate_den / rate_num,
            width,
        })
        .collect();
    return Some(NativeVideoTimeline {
        duration,
        fixed_rate: Some((decoded.frame_rate_num, decoded.frame_rate_den)),
        frames,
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
    let timeline = decoded.as_ref()?;
    let index = match timeline.fixed_rate {
        Some((rate_num, rate_den)) => {
            let rate = f64::from(rate_num) / f64::from(rate_den);
            (current_time * rate).floor() as usize
        }
        None => timeline
            .frames
            .partition_point(|frame| frame.start <= current_time)
            .saturating_sub(1),
    };
    return Some(index.min(timeline.frames.len() - 1));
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
    return decoded.as_ref().map_or(0.0, |timeline| timeline.duration);
}

// The height of the frame showing at `now`: a stream may change size between frames.
pub(crate) fn get_video_session_height(session: &NativeVideoSession, now: Instant) -> u32 {
    let Some(index) = get_video_session_current_frame_index(session, now) else {
        return 0;
    };
    let decoded = session.decoded.read().unwrap();
    return decoded
        .as_ref()
        .and_then(|timeline| timeline.frames.get(index))
        .and_then(|frame| u32::try_from(frame.height).ok())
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

// The width of the frame showing at `now`: a stream may change size between frames.
pub(crate) fn get_video_session_width(session: &NativeVideoSession, now: Instant) -> u32 {
    let Some(index) = get_video_session_current_frame_index(session, now) else {
        return 0;
    };
    let decoded = session.decoded.read().unwrap();
    return decoded
        .as_ref()
        .and_then(|timeline| timeline.frames.get(index))
        .and_then(|frame| u32::try_from(frame.width).ok())
        .unwrap_or(0);
}

pub(crate) fn is_video_session_ready(session: &NativeVideoSession) -> bool {
    return !is_video_session_released(session) && session.decoded.read().unwrap().is_some();
}

pub(crate) fn is_video_session_released(session: &NativeVideoSession) -> bool {
    return session.released.load(Ordering::Acquire);
}

// flight-lint: allow(f64) D1: frame starts and duration are canonical JS-number seconds
fn is_video_timeline_valid(timeline: &NativeVideoTimeline) -> bool {
    if timeline.frames.is_empty() || !timeline.duration.is_finite() || timeline.duration <= 0.0 {
        return false;
    }
    let mut previous_start = 0.0;
    for frame in &timeline.frames {
        let frame_bytes = frame
            .width
            .checked_mul(frame.height)
            .and_then(|pixels| pixels.checked_mul(4));
        if frame.width == 0
            || frame.height == 0
            || frame_bytes != Some(frame.data.len())
            || !frame.start.is_finite()
            || frame.start < previous_start
        {
            return false;
        }
        previous_start = frame.start;
    }
    return true;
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
