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

impl SdlKeepAwakeState {
    pub(crate) fn acquire(&mut self) -> PowerKeepAwakeAcquireReason {
        if self.closed {
            return PowerKeepAwakeAcquireReason::Unavailable;
        }
        if self.restore_screen_saver.is_some() {
            return PowerKeepAwakeAcquireReason::Ok;
        }
        // SAFETY: the SDL host has initialized video and calls this on its creator thread.
        let enabled = unsafe { sdl3::sys::video::SDL_ScreenSaverEnabled() };
        // SAFETY: SDL applies screen-saver changes on the video thread.
        if !unsafe { sdl3::sys::video::SDL_DisableScreenSaver() } {
            return PowerKeepAwakeAcquireReason::Failed;
        }
        self.restore_screen_saver = Some(enabled);
        return PowerKeepAwakeAcquireReason::Ok;
    }

    pub(crate) fn is_active(&self) -> bool {
        return self.restore_screen_saver.is_some();
    }

    pub(crate) fn release(&mut self) -> PowerKeepAwakeReleaseReason {
        let Some(restore) = self.restore_screen_saver else {
            return PowerKeepAwakeReleaseReason::Inactive;
        };
        // SAFETY: SDL applies screen-saver changes on the video thread.
        if restore && !unsafe { sdl3::sys::video::SDL_EnableScreenSaver() } {
            return PowerKeepAwakeReleaseReason::Failed;
        }
        self.restore_screen_saver = None;
        return PowerKeepAwakeReleaseReason::Ok;
    }

    pub(crate) fn destroy(&mut self) {
        self.close();
        let _ = self.release();
    }

    pub(crate) fn close(&mut self) {
        self.closed = true;
    }

    pub(crate) fn apply(&mut self, command: SdlKeepAwakeCommand) {
        match command {
            SdlKeepAwakeCommand::Acquire(result) => {
                if result.is_canceled() {
                    return;
                }
                let held = self.is_active();
                let reason = self.acquire();
                if result.send(reason).is_err() && !held && self.is_active() {
                    let _ = self.release();
                }
            }
            SdlKeepAwakeCommand::Release(result) => {
                let _ = result.send(self.release());
            }
            SdlKeepAwakeCommand::Destroy => self.destroy(),
        }
    }
}
