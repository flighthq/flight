//! flight-compiler: rust-only

// flight-lint: allow-file(contract-vocabulary, hidden-state) native library binding: the NDK MediaCodec entry points and the constants its C API defines

use std::ffi::{c_char, c_int, c_long, c_void};

/// The NDK MediaCodec and MediaFormat entry points the decoders call, as plain C function pointers.
/// `load_mediacodec_api` fills it from `libmediandk.so` at run time, so building Flight never needs
/// the NDK, and a table of other functions with the same signatures drives the same decode loop.
#[derive(Clone, Copy)]
pub struct MediaCodecApi {
    pub codec_configure:
        unsafe extern "C" fn(*mut c_void, *const c_void, *mut c_void, *mut c_void, u32) -> c_int,
    pub codec_create_decoder_by_type: unsafe extern "C" fn(*const c_char) -> *mut c_void,
    pub codec_delete: unsafe extern "C" fn(*mut c_void) -> c_int,
    pub codec_dequeue_input_buffer: unsafe extern "C" fn(*mut c_void, i64) -> isize,
    pub codec_dequeue_output_buffer:
        unsafe extern "C" fn(*mut c_void, *mut MediaCodecBufferInfo, i64) -> isize,
    pub codec_get_input_buffer: unsafe extern "C" fn(*mut c_void, usize, *mut usize) -> *mut u8,
    pub codec_get_output_buffer: unsafe extern "C" fn(*mut c_void, usize, *mut usize) -> *mut u8,
    pub codec_get_output_format: unsafe extern "C" fn(*mut c_void) -> *mut c_void,
    // The offset is `off_t`, which is `long` on every Android ABI.
    pub codec_queue_input_buffer:
        unsafe extern "C" fn(*mut c_void, usize, c_long, usize, u64, u32) -> c_int,
    pub codec_release_output_buffer: unsafe extern "C" fn(*mut c_void, usize, bool) -> c_int,
    pub codec_start: unsafe extern "C" fn(*mut c_void) -> c_int,
    pub codec_stop: unsafe extern "C" fn(*mut c_void) -> c_int,
    pub format_delete: unsafe extern "C" fn(*mut c_void) -> c_int,
    pub format_get_int32: unsafe extern "C" fn(*mut c_void, *const c_char, *mut i32) -> bool,
    pub format_new: unsafe extern "C" fn() -> *mut c_void,
    pub format_set_int32: unsafe extern "C" fn(*mut c_void, *const c_char, i32),
    pub format_set_string: unsafe extern "C" fn(*mut c_void, *const c_char, *const c_char),
}

/// `AMediaCodecBufferInfo` as the NDK lays it out; `AMediaCodec_dequeueOutputBuffer` fills it. The
/// field order is the C declaration order and must not be sorted.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct MediaCodecBufferInfo {
    pub offset: i32,
    pub size: i32,
    pub presentation_time_us: i64,
    pub flags: u32,
}

/// Why `load_mediacodec_api` returned `None`, or `Ready` when it loads.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u32)]
pub enum MediaCodecApiExplanationReason {
    Ready = 0,
    LibraryMissing = 1,
    EntryPointMissing = 2,
}

pub(crate) const MEDIACODEC_BUFFER_FLAG_CODEC_CONFIG: u32 = 2;
pub(crate) const MEDIACODEC_BUFFER_FLAG_END_OF_STREAM: u32 = 4;
pub(crate) const MEDIACODEC_INFO_OUTPUT_BUFFERS_CHANGED: isize = -3;
pub(crate) const MEDIACODEC_INFO_OUTPUT_FORMAT_CHANGED: isize = -2;
pub(crate) const MEDIACODEC_INFO_TRY_AGAIN_LATER: isize = -1;
pub(crate) const MEDIA_STATUS_OK: c_int = 0;

const MEDIACODEC_LIBRARY_NAMES: &[&str] = &["libmediandk.so"];

/// Reports why `load_mediacodec_api` returns `None`, or `Ready` when it loads.
pub fn explain_mediacodec_api() -> MediaCodecApiExplanationReason {
    return match read_mediacodec_api() {
        Ok(_) => MediaCodecApiExplanationReason::Ready,
        Err(reason) => reason,
    };
}

/// Opens the NDK media library and reads every entry point. `None` where the library is absent
/// (every platform but Android) or lacks an entry point; `explain_mediacodec_api` says which. The
/// library stays loaded for the life of the process, because the returned pointers would dangle
/// if it were unloaded.
pub fn load_mediacodec_api() -> Option<MediaCodecApi> {
    return read_mediacodec_api().ok();
}

fn read_mediacodec_api() -> Result<MediaCodecApi, MediaCodecApiExplanationReason> {
    let library = MEDIACODEC_LIBRARY_NAMES
        .iter()
        // SAFETY: opening the NDK media library runs only its own initialisers.
        .find_map(|name| unsafe { libloading::Library::new(name) }.ok())
        .ok_or(MediaCodecApiExplanationReason::LibraryMissing)?;
    macro_rules! entry {
        ($name:literal) => {
            // SAFETY: the symbol is declared with the signature the NDK media C API gives it.
            *unsafe { library.get(concat!($name, "\0").as_bytes()) }
                .map_err(|_| MediaCodecApiExplanationReason::EntryPointMissing)?
        };
    }
    let api = MediaCodecApi {
        codec_configure: entry!("AMediaCodec_configure"),
        codec_create_decoder_by_type: entry!("AMediaCodec_createDecoderByType"),
        codec_delete: entry!("AMediaCodec_delete"),
        codec_dequeue_input_buffer: entry!("AMediaCodec_dequeueInputBuffer"),
        codec_dequeue_output_buffer: entry!("AMediaCodec_dequeueOutputBuffer"),
        codec_get_input_buffer: entry!("AMediaCodec_getInputBuffer"),
        codec_get_output_buffer: entry!("AMediaCodec_getOutputBuffer"),
        codec_get_output_format: entry!("AMediaCodec_getOutputFormat"),
        codec_queue_input_buffer: entry!("AMediaCodec_queueInputBuffer"),
        codec_release_output_buffer: entry!("AMediaCodec_releaseOutputBuffer"),
        codec_start: entry!("AMediaCodec_start"),
        codec_stop: entry!("AMediaCodec_stop"),
        format_delete: entry!("AMediaFormat_delete"),
        format_get_int32: entry!("AMediaFormat_getInt32"),
        format_new: entry!("AMediaFormat_new"),
        format_set_int32: entry!("AMediaFormat_setInt32"),
        format_set_string: entry!("AMediaFormat_setString"),
    };
    // The table holds raw pointers into the library; leaking the handle keeps them valid.
    std::mem::forget(library);
    return Ok(api);
}
