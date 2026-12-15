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

/// The video table plus the NDK extractor, custom data-source and format-string entry points the
/// audio decoder calls. The custom data source needs Android 9 (API 28), so it is loaded
/// separately by `load_mediacodec_audio_api` and the video decoders keep working on older
/// releases.
#[derive(Clone, Copy)]
pub struct MediaCodecAudioApi {
    pub codec: MediaCodecApi,
    pub data_source_delete: unsafe extern "C" fn(*mut c_void),
    pub data_source_new: unsafe extern "C" fn() -> *mut c_void,
    pub data_source_set_close: unsafe extern "C" fn(*mut c_void, MediaCodecDataSourceClose),
    pub data_source_set_get_size: unsafe extern "C" fn(*mut c_void, MediaCodecDataSourceGetSize),
    pub data_source_set_read_at: unsafe extern "C" fn(*mut c_void, MediaCodecDataSourceReadAt),
    pub data_source_set_userdata: unsafe extern "C" fn(*mut c_void, *mut c_void),
    pub extractor_advance: unsafe extern "C" fn(*mut c_void) -> bool,
    pub extractor_delete: unsafe extern "C" fn(*mut c_void) -> c_int,
    pub extractor_get_sample_time: unsafe extern "C" fn(*mut c_void) -> i64,
    pub extractor_get_track_count: unsafe extern "C" fn(*mut c_void) -> usize,
    pub extractor_get_track_format: unsafe extern "C" fn(*mut c_void, usize) -> *mut c_void,
    pub extractor_new: unsafe extern "C" fn() -> *mut c_void,
    pub extractor_read_sample_data: unsafe extern "C" fn(*mut c_void, *mut u8, usize) -> isize,
    pub extractor_select_track: unsafe extern "C" fn(*mut c_void, usize) -> c_int,
    pub extractor_set_data_source_custom: unsafe extern "C" fn(*mut c_void, *mut c_void) -> c_int,
    pub format_get_string:
        unsafe extern "C" fn(*mut c_void, *const c_char, *mut *const c_char) -> bool,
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

/// `AMediaDataSourceClose`: called once when the extractor is done with the source.
pub type MediaCodecDataSourceClose = unsafe extern "C" fn(*mut c_void);

/// `AMediaDataSourceGetSize`: the total input length, or -1 when unknown.
pub type MediaCodecDataSourceGetSize = unsafe extern "C" fn(*mut c_void) -> isize;

/// `AMediaDataSourceReadAt`: writes up to `size` bytes from `offset` and returns how many, or -1 at
/// the end of the input.
pub type MediaCodecDataSourceReadAt =
    unsafe extern "C" fn(*mut c_void, i64, *mut c_void, usize) -> isize;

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

/// Reports why `load_mediacodec_audio_api` returns `None`, or `Ready` when it loads.
pub fn explain_mediacodec_audio_api() -> MediaCodecApiExplanationReason {
    return match read_mediacodec_audio_api() {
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

/// Opens the NDK media library and reads the video entry points plus the extractor and custom
/// data-source ones the audio decoder needs. `None` where the library is absent or older than
/// Android 9 (API 28); `explain_mediacodec_audio_api` says which.
pub fn load_mediacodec_audio_api() -> Option<MediaCodecAudioApi> {
    return read_mediacodec_audio_api().ok();
}

fn open_mediacodec_library() -> Result<libloading::Library, MediaCodecApiExplanationReason> {
    return MEDIACODEC_LIBRARY_NAMES
        .iter()
        // SAFETY: opening the NDK media library runs only its own initialisers.
        .find_map(|name| unsafe { libloading::Library::new(name) }.ok())
        .ok_or(MediaCodecApiExplanationReason::LibraryMissing);
}

fn read_mediacodec_api() -> Result<MediaCodecApi, MediaCodecApiExplanationReason> {
    let library = open_mediacodec_library()?;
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

fn read_mediacodec_audio_api() -> Result<MediaCodecAudioApi, MediaCodecApiExplanationReason> {
    let codec = read_mediacodec_api()?;
    let library = open_mediacodec_library()?;
    macro_rules! entry {
        ($name:literal) => {
            // SAFETY: the symbol is declared with the signature the NDK media C API gives it.
            *unsafe { library.get(concat!($name, "\0").as_bytes()) }
                .map_err(|_| MediaCodecApiExplanationReason::EntryPointMissing)?
        };
    }
    let api = MediaCodecAudioApi {
        codec,
        data_source_delete: entry!("AMediaDataSource_delete"),
        data_source_new: entry!("AMediaDataSource_new"),
        data_source_set_close: entry!("AMediaDataSource_setClose"),
        data_source_set_get_size: entry!("AMediaDataSource_setGetSize"),
        data_source_set_read_at: entry!("AMediaDataSource_setReadAt"),
        data_source_set_userdata: entry!("AMediaDataSource_setUserdata"),
        extractor_advance: entry!("AMediaExtractor_advance"),
        extractor_delete: entry!("AMediaExtractor_delete"),
        extractor_get_sample_time: entry!("AMediaExtractor_getSampleTime"),
        extractor_get_track_count: entry!("AMediaExtractor_getTrackCount"),
        extractor_get_track_format: entry!("AMediaExtractor_getTrackFormat"),
        extractor_new: entry!("AMediaExtractor_new"),
        extractor_read_sample_data: entry!("AMediaExtractor_readSampleData"),
        extractor_select_track: entry!("AMediaExtractor_selectTrack"),
        extractor_set_data_source_custom: entry!("AMediaExtractor_setDataSourceCustom"),
        format_get_string: entry!("AMediaFormat_getString"),
    };
    // The table holds raw pointers into the library; leaking the handle keeps them valid.
    std::mem::forget(library);
    return Ok(api);
}
