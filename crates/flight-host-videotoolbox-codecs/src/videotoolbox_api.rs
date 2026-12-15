//! flight-compiler: rust-only

// flight-lint: allow-file(contract-vocabulary, hidden-state) native library binding: the CoreFoundation, CoreMedia, CoreVideo and VideoToolbox entry points and the constants their C APIs define

use std::ffi::{c_int, c_void};

/// The CoreFoundation, CoreMedia, CoreVideo and VideoToolbox entry points and constants the
/// decoders use, as plain C function pointers and symbol addresses. `load_videotoolbox_api` fills
/// it from the system frameworks at run time, so building Flight never links them, and a table of
/// other functions with the same signatures drives the same decode loop.
#[derive(Clone, Copy)]
pub struct VideoToolboxApi {
    pub block_buffer_create_with_memory_block: unsafe extern "C" fn(
        *const c_void,
        *mut c_void,
        usize,
        *const c_void,
        *const c_void,
        usize,
        usize,
        u32,
        *mut *mut c_void,
    ) -> i32,
    pub block_buffer_replace_data_bytes:
        unsafe extern "C" fn(*const c_void, *mut c_void, usize, usize) -> i32,
    pub buffer_get_attachment:
        unsafe extern "C" fn(*mut c_void, *const c_void, *mut u32) -> *const c_void,
    pub dictionary_create: unsafe extern "C" fn(
        *const c_void,
        *const *const c_void,
        *const *const c_void,
        isize,
        *const c_void,
        *const c_void,
    ) -> *const c_void,
    /// The address of `kCFTypeDictionaryKeyCallBacks`, passed to `dictionary_create` as is.
    pub dictionary_key_callbacks: VideoToolboxSymbol,
    /// The address of `kCFTypeDictionaryValueCallBacks`, passed to `dictionary_create` as is.
    pub dictionary_value_callbacks: VideoToolboxSymbol,
    pub equal: unsafe extern "C" fn(*const c_void, *const c_void) -> u8,
    pub format_description_create_from_h264_parameter_sets: unsafe extern "C" fn(
        *const c_void,
        usize,
        *const *const u8,
        *const usize,
        c_int,
        *mut *mut c_void,
    ) -> i32,
    pub format_description_create_from_hevc_parameter_sets: unsafe extern "C" fn(
        *const c_void,
        usize,
        *const *const u8,
        *const usize,
        c_int,
        *const c_void,
        *mut *mut c_void,
    ) -> i32,
    pub number_create: unsafe extern "C" fn(*const c_void, isize, *const c_void) -> *const c_void,
    pub pixel_buffer_get_base_address_of_plane: unsafe extern "C" fn(*mut c_void, usize) -> *mut u8,
    pub pixel_buffer_get_bytes_per_row_of_plane: unsafe extern "C" fn(*mut c_void, usize) -> usize,
    pub pixel_buffer_get_height: unsafe extern "C" fn(*mut c_void) -> usize,
    pub pixel_buffer_get_pixel_format_type: unsafe extern "C" fn(*mut c_void) -> u32,
    /// The value of `kCVPixelBufferPixelFormatTypeKey`.
    pub pixel_buffer_pixel_format_type_key: VideoToolboxSymbol,
    pub pixel_buffer_get_width: unsafe extern "C" fn(*mut c_void) -> usize,
    pub pixel_buffer_lock_base_address: unsafe extern "C" fn(*mut c_void, u64) -> i32,
    pub pixel_buffer_unlock_base_address: unsafe extern "C" fn(*mut c_void, u64) -> i32,
    pub release: unsafe extern "C" fn(*const c_void),
    pub sample_buffer_create_ready: unsafe extern "C" fn(
        *const c_void,
        *mut c_void,
        *mut c_void,
        isize,
        isize,
        *const VideoToolboxSampleTimingInfo,
        isize,
        *const usize,
        *mut *mut c_void,
    ) -> i32,
    pub session_create: unsafe extern "C" fn(
        *const c_void,
        *mut c_void,
        *const c_void,
        *const c_void,
        *const VideoToolboxOutputCallbackRecord,
        *mut *mut c_void,
    ) -> i32,
    pub session_decode_frame:
        unsafe extern "C" fn(*mut c_void, *mut c_void, u32, *mut c_void, *mut u32) -> i32,
    pub session_finish_delayed_frames: unsafe extern "C" fn(*mut c_void) -> i32,
    pub session_invalidate: unsafe extern "C" fn(*mut c_void),
    pub session_wait_for_asynchronous_frames: unsafe extern "C" fn(*mut c_void) -> i32,
    /// The value of `kCVImageBufferYCbCrMatrixKey`.
    pub ycbcr_matrix_key: VideoToolboxSymbol,
    /// The value of `kCVImageBufferYCbCrMatrix_ITU_R_709_2`.
    pub ycbcr_matrix_itu_r_709: VideoToolboxSymbol,
}

/// Why `load_videotoolbox_api` returned `None`, or `Ready` when it loads.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u32)]
pub enum VideoToolboxApiExplanationReason {
    Ready = 0,
    FrameworkMissing = 1,
    EntryPointMissing = 2,
}

/// `VTDecompressionOutputCallbackRecord`: the function VideoToolbox calls with each decoded image
/// and the pointer it passes back. The field order is the C declaration order.
#[repr(C)]
pub struct VideoToolboxOutputCallbackRecord {
    pub callback: unsafe extern "C" fn(
        *mut c_void,
        *mut c_void,
        i32,
        u32,
        *mut c_void,
        VideoToolboxTime,
        VideoToolboxTime,
    ),
    pub refcon: *mut c_void,
}

/// `CMSampleTimingInfo`. The field order is the C declaration order and must not be sorted.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct VideoToolboxSampleTimingInfo {
    pub duration: VideoToolboxTime,
    pub presentation_time_stamp: VideoToolboxTime,
    pub decode_time_stamp: VideoToolboxTime,
}

/// A framework constant: the address of a CoreFoundation callback table, or the value of a
/// CoreFoundation string constant. Immutable for the life of the process, so it may be shared
/// between threads.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct VideoToolboxSymbol(pub *const c_void);

/// `CMTime`. The field order is the C declaration order and must not be sorted.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct VideoToolboxTime {
    pub value: i64,
    pub timescale: i32,
    pub flags: u32,
    pub epoch: i64,
}

/// Reports why `load_videotoolbox_api` returns `None`, or `Ready` when it loads.
pub fn explain_videotoolbox_api() -> VideoToolboxApiExplanationReason {
    return match read_videotoolbox_api() {
        Ok(_) => VideoToolboxApiExplanationReason::Ready,
        Err(reason) => reason,
    };
}

/// Opens the four system frameworks and reads every entry point and constant. `None` where a
/// framework is absent (every platform but macOS and iOS) or lacks a symbol;
/// `explain_videotoolbox_api` says which. The frameworks stay loaded for the life of the process,
/// because the returned pointers would dangle if they were unloaded.
pub fn load_videotoolbox_api() -> Option<VideoToolboxApi> {
    return read_videotoolbox_api().ok();
}

fn open_framework(path: &str) -> Result<libloading::Library, VideoToolboxApiExplanationReason> {
    // SAFETY: opening a system framework runs only its own initialisers.
    return unsafe { libloading::Library::new(path) }
        .map_err(|_| VideoToolboxApiExplanationReason::FrameworkMissing);
}

fn read_videotoolbox_api() -> Result<VideoToolboxApi, VideoToolboxApiExplanationReason> {
    let foundation = open_framework(CORE_FOUNDATION_PATH)?;
    let media = open_framework(CORE_MEDIA_PATH)?;
    let video = open_framework(CORE_VIDEO_PATH)?;
    let toolbox = open_framework(VIDEO_TOOLBOX_PATH)?;
    macro_rules! entry {
        ($library:expr, $name:literal) => {
            // SAFETY: the symbol is declared with the signature Apple's C headers give it.
            *unsafe { $library.get(concat!($name, "\0").as_bytes()) }
                .map_err(|_| VideoToolboxApiExplanationReason::EntryPointMissing)?
        };
    }
    macro_rules! address {
        ($library:expr, $name:literal) => {{
            // SAFETY: the symbol names framework data; only its address is taken.
            let symbol: libloading::Symbol<*const c_void> =
                unsafe { $library.get(concat!($name, "\0").as_bytes()) }
                    .map_err(|_| VideoToolboxApiExplanationReason::EntryPointMissing)?;
            VideoToolboxSymbol(*symbol)
        }};
    }
    macro_rules! value {
        ($library:expr, $name:literal) => {{
            let address = address!($library, $name);
            // SAFETY: the symbol is a CoreFoundation string constant: a pointer-sized value.
            VideoToolboxSymbol(unsafe { *(address.0 as *const *const c_void) })
        }};
    }
    let api = VideoToolboxApi {
        block_buffer_create_with_memory_block: entry!(media, "CMBlockBufferCreateWithMemoryBlock"),
        block_buffer_replace_data_bytes: entry!(media, "CMBlockBufferReplaceDataBytes"),
        buffer_get_attachment: entry!(video, "CVBufferGetAttachment"),
        dictionary_create: entry!(foundation, "CFDictionaryCreate"),
        dictionary_key_callbacks: address!(foundation, "kCFTypeDictionaryKeyCallBacks"),
        dictionary_value_callbacks: address!(foundation, "kCFTypeDictionaryValueCallBacks"),
        equal: entry!(foundation, "CFEqual"),
        format_description_create_from_h264_parameter_sets: entry!(
            media,
            "CMVideoFormatDescriptionCreateFromH264ParameterSets"
        ),
        format_description_create_from_hevc_parameter_sets: entry!(
            media,
            "CMVideoFormatDescriptionCreateFromHEVCParameterSets"
        ),
        number_create: entry!(foundation, "CFNumberCreate"),
        pixel_buffer_get_base_address_of_plane: entry!(video, "CVPixelBufferGetBaseAddressOfPlane"),
        pixel_buffer_get_bytes_per_row_of_plane: entry!(
            video,
            "CVPixelBufferGetBytesPerRowOfPlane"
        ),
        pixel_buffer_get_height: entry!(video, "CVPixelBufferGetHeight"),
        pixel_buffer_get_pixel_format_type: entry!(video, "CVPixelBufferGetPixelFormatType"),
        pixel_buffer_pixel_format_type_key: value!(video, "kCVPixelBufferPixelFormatTypeKey"),
        pixel_buffer_get_width: entry!(video, "CVPixelBufferGetWidth"),
        pixel_buffer_lock_base_address: entry!(video, "CVPixelBufferLockBaseAddress"),
        pixel_buffer_unlock_base_address: entry!(video, "CVPixelBufferUnlockBaseAddress"),
        release: entry!(foundation, "CFRelease"),
        sample_buffer_create_ready: entry!(media, "CMSampleBufferCreateReady"),
        session_create: entry!(toolbox, "VTDecompressionSessionCreate"),
        session_decode_frame: entry!(toolbox, "VTDecompressionSessionDecodeFrame"),
        session_finish_delayed_frames: entry!(toolbox, "VTDecompressionSessionFinishDelayedFrames"),
        session_invalidate: entry!(toolbox, "VTDecompressionSessionInvalidate"),
        session_wait_for_asynchronous_frames: entry!(
            toolbox,
            "VTDecompressionSessionWaitForAsynchronousFrames"
        ),
        ycbcr_matrix_key: value!(video, "kCVImageBufferYCbCrMatrixKey"),
        ycbcr_matrix_itu_r_709: value!(video, "kCVImageBufferYCbCrMatrix_ITU_R_709_2"),
    };
    // The table holds raw pointers into the frameworks; leaking the handles keeps them valid.
    std::mem::forget(foundation);
    std::mem::forget(media);
    std::mem::forget(video);
    std::mem::forget(toolbox);
    return Ok(api);
}

// SAFETY: a symbol addresses immutable framework data that CoreFoundation documents as usable from
// any thread.
unsafe impl Send for VideoToolboxSymbol {}

// SAFETY: as above.
unsafe impl Sync for VideoToolboxSymbol {}

pub(crate) const VIDEOTOOLBOX_TIME_FLAG_VALID: u32 = 1;

const CORE_FOUNDATION_PATH: &str =
    "/System/Library/Frameworks/CoreFoundation.framework/CoreFoundation";
const CORE_MEDIA_PATH: &str = "/System/Library/Frameworks/CoreMedia.framework/CoreMedia";
const CORE_VIDEO_PATH: &str = "/System/Library/Frameworks/CoreVideo.framework/CoreVideo";
const VIDEO_TOOLBOX_PATH: &str = "/System/Library/Frameworks/VideoToolbox.framework/VideoToolbox";
