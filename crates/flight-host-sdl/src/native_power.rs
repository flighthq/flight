//! SDL's process-wide display sleep inhibition, applied on the video thread.
//! flight-compiler: target-native

use flight_power::{PowerKeepAwakeAcquireReason, PowerKeepAwakeReleaseReason};
use futures::channel::oneshot;

pub(crate) enum SdlKeepAwakeCommand {
    Acquire(oneshot::Sender<PowerKeepAwakeAcquireReason>),
    Release(oneshot::Sender<PowerKeepAwakeReleaseReason>),
    Destroy,
}

#[derive(Default)]
pub(crate) struct SdlKeepAwakeState {
    closed: bool,
    restore_screen_saver: Option<bool>,
}

pub(crate) fn acquire_sdl_keep_awake(state: &mut SdlKeepAwakeState) -> PowerKeepAwakeAcquireReason {
    if state.closed {
        return PowerKeepAwakeAcquireReason::Unavailable;
    }
    if state.restore_screen_saver.is_some() {
        return PowerKeepAwakeAcquireReason::Ok;
    }
    // SAFETY: the SDL host has initialized video and calls this on its creator thread.
    let enabled = unsafe { sdl3::sys::video::SDL_ScreenSaverEnabled() };
    // SAFETY: SDL applies screen-saver changes on the video thread.
    if !unsafe { sdl3::sys::video::SDL_DisableScreenSaver() } {
        return PowerKeepAwakeAcquireReason::Failed;
    }
    state.restore_screen_saver = Some(enabled);
    return PowerKeepAwakeAcquireReason::Ok;
}

pub(crate) fn apply_sdl_keep_awake_command(
    state: &mut SdlKeepAwakeState,
    command: SdlKeepAwakeCommand,
) {
    match command {
        SdlKeepAwakeCommand::Acquire(result) => {
            if result.is_canceled() {
                return;
            }
            let held = is_sdl_keep_awake_active(state);
            let reason = acquire_sdl_keep_awake(state);
            if result.send(reason).is_err() && !held && is_sdl_keep_awake_active(state) {
                let _ = release_sdl_keep_awake(state);
            }
        }
        SdlKeepAwakeCommand::Release(result) => {
            let _ = result.send(release_sdl_keep_awake(state));
        }
        SdlKeepAwakeCommand::Destroy => destroy_sdl_keep_awake_state(state),
    }
}

pub(crate) fn close_sdl_keep_awake_state(state: &mut SdlKeepAwakeState) {
    state.closed = true;
}

pub(crate) fn destroy_sdl_keep_awake_state(state: &mut SdlKeepAwakeState) {
    close_sdl_keep_awake_state(state);
    let _ = release_sdl_keep_awake(state);
}

pub(crate) fn is_sdl_keep_awake_active(state: &SdlKeepAwakeState) -> bool {
    return state.restore_screen_saver.is_some();
}

pub(crate) fn release_sdl_keep_awake(state: &mut SdlKeepAwakeState) -> PowerKeepAwakeReleaseReason {
    let Some(restore) = state.restore_screen_saver else {
        return PowerKeepAwakeReleaseReason::Inactive;
    };
    // SAFETY: SDL applies screen-saver changes on the video thread.
    if restore && !unsafe { sdl3::sys::video::SDL_EnableScreenSaver() } {
        return PowerKeepAwakeReleaseReason::Failed;
    }
    state.restore_screen_saver = None;
    return PowerKeepAwakeReleaseReason::Ok;
}
