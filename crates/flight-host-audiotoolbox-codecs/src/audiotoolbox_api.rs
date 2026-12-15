//! flight-compiler: rust-only

// flight-lint: allow-file(contract-vocabulary, hidden-state) native library binding: the AudioToolbox entry points and the constants its C API defines

use crate::types::{AudioToolboxApi, AudioToolboxApiExplanationReason};

/// Reports why `load_audiotoolbox_api` returns `None`, or `Ready` when it loads.
pub fn explain_audiotoolbox_api() -> AudioToolboxApiExplanationReason {
    return match read_audiotoolbox_api() {
        Ok(_) => AudioToolboxApiExplanationReason::Ready,
        Err(reason) => reason,
    };
}

/// Opens the AudioToolbox framework and reads every entry point the decoder calls. `None` where
/// the framework is absent (every platform but macOS and iOS) or lacks an entry point;
/// `explain_audiotoolbox_api` says which. The framework stays loaded for the life of the process,
/// because the returned pointers would dangle if it were unloaded.
pub fn load_audiotoolbox_api() -> Option<AudioToolboxApi> {
    return read_audiotoolbox_api().ok();
}

fn read_audiotoolbox_api() -> Result<AudioToolboxApi, AudioToolboxApiExplanationReason> {
    // SAFETY: opening a system framework runs only its own initialisers.
    let library = unsafe { libloading::Library::new(AUDIO_TOOLBOX_PATH) }
        .map_err(|_| AudioToolboxApiExplanationReason::FrameworkMissing)?;
    macro_rules! entry {
        ($name:literal) => {
            // SAFETY: the symbol is declared with the signature Apple's C headers give it.
            *unsafe { library.get(concat!($name, "\0").as_bytes()) }
                .map_err(|_| AudioToolboxApiExplanationReason::EntryPointMissing)?
        };
    }
    let api = AudioToolboxApi {
        audio_file_close: entry!("AudioFileClose"),
        audio_file_open_with_callbacks: entry!("AudioFileOpenWithCallbacks"),
        ext_audio_file_dispose: entry!("ExtAudioFileDispose"),
        ext_audio_file_get_property: entry!("ExtAudioFileGetProperty"),
        ext_audio_file_read: entry!("ExtAudioFileRead"),
        ext_audio_file_set_property: entry!("ExtAudioFileSetProperty"),
        ext_audio_file_wrap_audio_file_id: entry!("ExtAudioFileWrapAudioFileID"),
    };
    // The table holds raw pointers into the framework; leaking the handle keeps them valid.
    std::mem::forget(library);
    return Ok(api);
}

const AUDIO_TOOLBOX_PATH: &str = "/System/Library/Frameworks/AudioToolbox.framework/AudioToolbox";
