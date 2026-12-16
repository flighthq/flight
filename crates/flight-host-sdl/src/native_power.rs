//! SDL's process-wide display sleep inhibition, applied on the video thread.
//! flight-compiler: target-native

use std::sync::{Arc, Mutex};

use flight_host::ProviderRef;
use flight_power::{
    HostPowerKeepAwakeCapability, PowerKeepAwakeAcquireReason, PowerKeepAwakeAcquireResult,
    PowerKeepAwakeMode, PowerKeepAwakeReleaseReason, PowerKeepAwakeReleaseResult,
};
use futures::channel::oneshot;

#[cfg(test)]
mod screen_saver_hold_test;

pub(crate) enum SdlKeepAwakeCommand {
    Acquire(oneshot::Sender<PowerKeepAwakeAcquireReason>),
    Release(oneshot::Sender<PowerKeepAwakeReleaseReason>),
    Destroy,
}

/// One owner's keep-awake hold. The screen-saver switch it votes on is process-wide, so the
/// owner records only whether it holds; [`SDL_SCREEN_SAVER_HOLDS`] decides when SDL changes.
#[derive(Default)]
pub(crate) struct SdlKeepAwakeState {
    closed: bool,
    held: bool,
}

/// One SDL owner (the window host or a service host) that holds keep-awake on its creator thread.
/// Calls from that thread settle at once; other threads queue a command for the owner's pump.
pub(crate) trait SdlKeepAwakeOwner: Send + Sync + 'static {
    /// Queues a command for the creator-thread pump, or drops it once the owner is dead so a
    /// waiting future settles as refused.
    fn enqueue_keep_awake(&self, command: SdlKeepAwakeCommand);
    fn is_alive(&self) -> bool;
    fn is_creator_thread(&self) -> bool;
    fn keep_awake(&self) -> &Mutex<SdlKeepAwakeState>;
}

struct SdlScreenSaverHolds {
    count: usize,
    restore_enabled: bool,
}

/// The process screen-saver switch the holds vote on: SDL's in production.
struct SdlScreenSaverSwitch {
    disable: fn() -> bool,
    enable: fn() -> bool,
    is_enabled: fn() -> bool,
}

/// Builds the display keep-awake capability an SDL owner lends. App suspension is not an SDL
/// facility, so that mode is refused as unavailable.
pub(crate) fn create_sdl_keep_awake_capability<O: SdlKeepAwakeOwner>(
    owner: &Arc<O>,
    provider: &ProviderRef,
) -> HostPowerKeepAwakeCapability {
    let acquire = owner.clone();
    let release = owner.clone();
    let active = owner.clone();
    let destroy = owner.clone();
    return HostPowerKeepAwakeCapability {
        acquire: Arc::new(move |mode| {
            let owner = acquire.clone();
            Box::pin(async move {
                let reason =
                    if mode == PowerKeepAwakeMode::PreventAppSuspension || !owner.is_alive() {
                        PowerKeepAwakeAcquireReason::Unavailable
                    } else if owner.is_creator_thread() {
                        acquire_sdl_keep_awake(&mut owner.keep_awake().lock().unwrap())
                    } else {
                        let (sender, receiver) = oneshot::channel();
                        owner.enqueue_keep_awake(SdlKeepAwakeCommand::Acquire(sender));
                        receiver
                            .await
                            .unwrap_or(PowerKeepAwakeAcquireReason::Unavailable)
                    };
                return PowerKeepAwakeAcquireResult { reason };
            })
        }),
        destroy: Some(Arc::new(move || {
            if !destroy.is_alive() {
                return;
            }
            if destroy.is_creator_thread() {
                destroy_sdl_keep_awake_state(&mut destroy.keep_awake().lock().unwrap());
            } else {
                close_sdl_keep_awake_state(&mut destroy.keep_awake().lock().unwrap());
                destroy.enqueue_keep_awake(SdlKeepAwakeCommand::Destroy);
            }
        })),
        is_active: Arc::new(move || {
            active.is_alive() && is_sdl_keep_awake_active(&active.keep_awake().lock().unwrap())
        }),
        provider: provider.clone(),
        release: Arc::new(move || {
            let owner = release.clone();
            Box::pin(async move {
                let reason = if !owner.is_alive() {
                    PowerKeepAwakeReleaseReason::Inactive
                } else if owner.is_creator_thread() {
                    release_sdl_keep_awake(&mut owner.keep_awake().lock().unwrap())
                } else {
                    let (sender, receiver) = oneshot::channel();
                    owner.enqueue_keep_awake(SdlKeepAwakeCommand::Release(sender));
                    receiver
                        .await
                        .unwrap_or(PowerKeepAwakeReleaseReason::Inactive)
                };
                return PowerKeepAwakeReleaseResult { reason };
            })
        }),
    };
}

fn acquire_screen_saver_hold(
    state: &mut SdlKeepAwakeState,
    holds: &mut SdlScreenSaverHolds,
    switch: &SdlScreenSaverSwitch,
) -> PowerKeepAwakeAcquireReason {
    if state.closed {
        return PowerKeepAwakeAcquireReason::Unavailable;
    }
    if state.held {
        return PowerKeepAwakeAcquireReason::Ok;
    }
    if holds.count == 0 {
        let enabled = (switch.is_enabled)();
        if !(switch.disable)() {
            // SDL flips its switch before the driver refuses, so put it back: no hold was taken.
            let _ = enabled && (switch.enable)();
            return PowerKeepAwakeAcquireReason::Failed;
        }
        holds.restore_enabled = enabled;
    }
    holds.count += 1;
    state.held = true;
    return PowerKeepAwakeAcquireReason::Ok;
}

pub(crate) fn acquire_sdl_keep_awake(state: &mut SdlKeepAwakeState) -> PowerKeepAwakeAcquireReason {
    return acquire_screen_saver_hold(
        state,
        &mut SDL_SCREEN_SAVER_HOLDS.lock().unwrap(),
        &SDL_SCREEN_SAVER_SWITCH,
    );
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

fn disable_sdl_screen_saver() -> bool {
    // SAFETY: the owner has initialized SDL video and applies changes on its creator thread.
    return unsafe { sdl3::sys::video::SDL_DisableScreenSaver() };
}

fn enable_sdl_screen_saver() -> bool {
    // SAFETY: the owner has initialized SDL video and applies changes on its creator thread.
    return unsafe { sdl3::sys::video::SDL_EnableScreenSaver() };
}

/// SDL otherwise starts video with the screen saver suspended, before any owner takes a hold.
pub(crate) fn initialize_sdl_video(sdl: &sdl3::Sdl) -> Result<sdl3::VideoSubsystem, sdl3::Error> {
    use sdl3::sys::init::{SDL_INIT_VIDEO, SDL_WasInit};

    // SAFETY: SDL_WasInit only queries the initialized subsystems.
    let first_start = unsafe { SDL_WasInit(SDL_INIT_VIDEO) }.value() == 0;
    let use_default = first_start && sdl3::hint::get("SDL_VIDEO_ALLOW_SCREENSAVER").is_none();
    // Let SDL finish X11 startup before changing the switch. Setting the hint up front
    // can leave the initial clipboard formats unavailable on the first service pump.
    let video = sdl.video()?;
    if use_default {
        let _ = enable_sdl_screen_saver();
    }
    return Ok(video);
}

pub(crate) fn is_sdl_keep_awake_active(state: &SdlKeepAwakeState) -> bool {
    return state.held;
}

fn is_sdl_screen_saver_enabled() -> bool {
    // SAFETY: the owner has initialized SDL video and queries it on its creator thread.
    return unsafe { sdl3::sys::video::SDL_ScreenSaverEnabled() };
}

fn release_screen_saver_hold(
    state: &mut SdlKeepAwakeState,
    holds: &mut SdlScreenSaverHolds,
    switch: &SdlScreenSaverSwitch,
) -> PowerKeepAwakeReleaseReason {
    if !state.held {
        return PowerKeepAwakeReleaseReason::Inactive;
    }
    // Another owner still holding keeps the screen saver off; only the last hold restores it.
    if holds.count == 1 && holds.restore_enabled && !(switch.enable)() {
        // The hold remains, so the switch SDL flipped before the driver refused goes back off.
        let _ = (switch.disable)();
        return PowerKeepAwakeReleaseReason::Failed;
    }
    holds.count -= 1;
    state.held = false;
    return PowerKeepAwakeReleaseReason::Ok;
}

pub(crate) fn release_sdl_keep_awake(state: &mut SdlKeepAwakeState) -> PowerKeepAwakeReleaseReason {
    return release_screen_saver_hold(
        state,
        &mut SDL_SCREEN_SAVER_HOLDS.lock().unwrap(),
        &SDL_SCREEN_SAVER_SWITCH,
    );
}

// SDL keeps one screen-saver switch per process, shared by the window host and every service
// host, so the holds against it are counted process-wide: the first hold records the state to
// restore, and only the last release puts it back.
// flight-lint: allow(hidden-state) mirrors SDL's own process-wide screen-saver switch, which every SDL owner shares
static SDL_SCREEN_SAVER_HOLDS: Mutex<SdlScreenSaverHolds> = Mutex::new(SdlScreenSaverHolds {
    count: 0,
    restore_enabled: false,
});
const SDL_SCREEN_SAVER_SWITCH: SdlScreenSaverSwitch = SdlScreenSaverSwitch {
    disable: disable_sdl_screen_saver,
    enable: enable_sdl_screen_saver,
    is_enabled: is_sdl_screen_saver_enabled,
};
