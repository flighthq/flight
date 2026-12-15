//! flight-compiler: rust-only

// flight-lint: allow-file(contract-vocabulary, hidden-state) native library binding: the Media Foundation and shell entry points, read from system DLLs at run time

use std::ffi::c_void;

use windows::Win32::Media::MediaFoundation::{
    IMFActivate, IMFMediaType, IMFSample, MF_VERSION, MFSTARTUP_LITE, MFT_ENUM_FLAG_LOCALMFT,
    MFT_ENUM_FLAG_SORTANDFILTER, MFT_ENUM_FLAG_SYNCMFT, MFT_REGISTER_TYPE_INFO,
};
use windows::Win32::System::Com::{COINIT_MULTITHREADED, CoInitializeEx, CoTaskMemFree};
use windows::core::{GUID, HRESULT, Interface};

use crate::types::MediaFoundationApiExplanationReason;

/// The entry points read from `mfplat.dll`, `mfreadwrite.dll` and `shlwapi.dll`. Each is a plain C
/// function pointer, so the table is `Copy` and outlives no library: the libraries are never
/// unloaded once read.
#[derive(Clone, Copy)]
pub(crate) struct MediaFoundationEntries {
    pub(crate) create_media_type: unsafe extern "system" fn(*mut *mut c_void) -> HRESULT,
    pub(crate) create_memory_buffer: unsafe extern "system" fn(u32, *mut *mut c_void) -> HRESULT,
    pub(crate) create_mf_byte_stream_on_stream:
        unsafe extern "system" fn(*mut c_void, *mut *mut c_void) -> HRESULT,
    pub(crate) create_sample: unsafe extern "system" fn(*mut *mut c_void) -> HRESULT,
    pub(crate) create_source_reader_from_byte_stream:
        unsafe extern "system" fn(*mut c_void, *mut c_void, *mut *mut c_void) -> HRESULT,
    pub(crate) sh_create_mem_stream: unsafe extern "system" fn(*const u8, u32) -> *mut c_void,
    pub(crate) transform_enum: unsafe extern "system" fn(
        GUID,
        u32,
        *const MFT_REGISTER_TYPE_INFO,
        *const MFT_REGISTER_TYPE_INFO,
        *mut *mut *mut c_void,
        *mut u32,
    ) -> HRESULT,
}

pub(crate) fn create_media_foundation_media_type(
    entries: &MediaFoundationEntries,
) -> Option<IMFMediaType> {
    let mut raw = std::ptr::null_mut();
    // SAFETY: MFCreateMediaType writes an owned IMFMediaType on success.
    if unsafe { (entries.create_media_type)(&mut raw) }.is_err() || raw.is_null() {
        return None;
    }
    // SAFETY: `raw` is an owned, non-null IMFMediaType reference.
    return Some(unsafe { IMFMediaType::from_raw(raw) });
}

/// A sample holding one memory buffer of `capacity` bytes, the buffer's current length zero.
pub(crate) fn create_media_foundation_sample(
    entries: &MediaFoundationEntries,
    capacity: u32,
) -> Option<IMFSample> {
    let mut raw_sample = std::ptr::null_mut();
    let mut raw_buffer = std::ptr::null_mut();
    // SAFETY: both constructors write owned references on success.
    unsafe {
        if (entries.create_sample)(&mut raw_sample).is_err() || raw_sample.is_null() {
            return None;
        }
        let sample = IMFSample::from_raw(raw_sample);
        if (entries.create_memory_buffer)(capacity.max(1), &mut raw_buffer).is_err()
            || raw_buffer.is_null()
        {
            return None;
        }
        let buffer = windows::Win32::Media::MediaFoundation::IMFMediaBuffer::from_raw(raw_buffer);
        sample.AddBuffer(&buffer).ok()?;
        return Some(sample);
    }
}

/// Activates the first registered synchronous decoder that accepts `major`/`subtype` input, in
/// Media Foundation's merit order. `None` when none is registered.
pub(crate) fn activate_media_foundation_decoder<T: Interface>(
    entries: &MediaFoundationEntries,
    category: GUID,
    major: GUID,
    subtype: GUID,
) -> Option<T> {
    let activates = enumerate_media_foundation_decoders(entries, category, major, subtype);
    for activate in &activates {
        // SAFETY: the activation object is live; ActivateObject returns an owned interface.
        if let Ok(object) = unsafe { activate.ActivateObject::<T>() } {
            return Some(object);
        }
    }
    return None;
}

/// Makes the calling thread a COM multithreaded-apartment member for the life of the process
/// thread. A thread already in a single-threaded apartment keeps it: Media Foundation's software
/// decoders and the synchronous source reader work in either.
pub(crate) fn ensure_media_foundation_thread() {
    // SAFETY: CoInitializeEx has no preconditions; a repeat or a mode clash only returns a code.
    let _ = unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) };
}

/// Every registered synchronous, local decoder that accepts `major`/`subtype` input.
pub(crate) fn enumerate_media_foundation_decoders(
    entries: &MediaFoundationEntries,
    category: GUID,
    major: GUID,
    subtype: GUID,
) -> Vec<IMFActivate> {
    let input = MFT_REGISTER_TYPE_INFO {
        guidMajorType: major,
        guidSubtype: subtype,
    };
    let flags =
        (MFT_ENUM_FLAG_SYNCMFT.0 | MFT_ENUM_FLAG_LOCALMFT.0 | MFT_ENUM_FLAG_SORTANDFILTER.0) as u32;
    let mut array: *mut *mut c_void = std::ptr::null_mut();
    let mut count = 0u32;
    // SAFETY: MFTEnumEx writes a CoTaskMemAlloc'd array of `count` owned IMFActivate references.
    let result = unsafe {
        (entries.transform_enum)(
            category,
            flags,
            &input,
            std::ptr::null(),
            &mut array,
            &mut count,
        )
    };
    let mut activates = Vec::new();
    if result.is_err() || array.is_null() {
        return activates;
    }
    for index in 0..count as usize {
        // SAFETY: each element is an owned IMFActivate reference that the Vec now releases.
        let raw = unsafe { *array.add(index) };
        if !raw.is_null() {
            activates.push(unsafe { IMFActivate::from_raw(raw) });
        }
    }
    // SAFETY: the array itself was allocated by MFTEnumEx with CoTaskMemAlloc.
    unsafe { CoTaskMemFree(Some(array as *const c_void)) };
    return activates;
}

fn open_system_library(name: &str) -> Option<libloading::Library> {
    // SAFETY: opening a system DLL runs only its own initialisers. `load_with_flags` restricts the
    // search to System32 so a same-named DLL beside the executable is never loaded instead.
    return unsafe {
        libloading::os::windows::Library::load_with_flags(
            name,
            libloading::os::windows::LOAD_LIBRARY_SEARCH_SYSTEM32,
        )
    }
    .ok()
    .map(libloading::Library::from);
}

pub(crate) fn read_media_foundation_entries()
-> Result<MediaFoundationEntries, MediaFoundationApiExplanationReason> {
    let platform = open_system_library("mfplat.dll")
        .ok_or(MediaFoundationApiExplanationReason::PlatformLibraryMissing)?;
    let reader = open_system_library("mfreadwrite.dll")
        .ok_or(MediaFoundationApiExplanationReason::ReaderLibraryMissing)?;
    let shell = open_system_library("shlwapi.dll")
        .ok_or(MediaFoundationApiExplanationReason::EntryPointMissing)?;
    macro_rules! entry {
        ($library:expr, $name:literal) => {
            // SAFETY: the symbol is declared with the signature the Windows SDK gives it.
            *unsafe { $library.get(concat!($name, "\0").as_bytes()) }
                .map_err(|_| MediaFoundationApiExplanationReason::EntryPointMissing)?
        };
    }
    let startup: unsafe extern "system" fn(u32, u32) -> HRESULT = entry!(platform, "MFStartup");
    let entries = MediaFoundationEntries {
        create_media_type: entry!(platform, "MFCreateMediaType"),
        create_memory_buffer: entry!(platform, "MFCreateMemoryBuffer"),
        create_mf_byte_stream_on_stream: entry!(platform, "MFCreateMFByteStreamOnStream"),
        create_sample: entry!(platform, "MFCreateSample"),
        create_source_reader_from_byte_stream: entry!(reader, "MFCreateSourceReaderFromByteStream"),
        sh_create_mem_stream: entry!(shell, "SHCreateMemStream"),
        transform_enum: entry!(platform, "MFTEnumEx"),
    };
    // SAFETY: MFStartup may be called repeatedly; each successful call is a process-lifetime start
    // the provider never shuts down, because retained decoders may outlive any one caller.
    if unsafe { startup(MF_VERSION, MFSTARTUP_LITE) }.is_err() {
        return Err(MediaFoundationApiExplanationReason::StartupFailed);
    }
    // The table holds raw pointers into each library; leaking the handles keeps them valid.
    std::mem::forget(platform);
    std::mem::forget(reader);
    std::mem::forget(shell);
    return Ok(entries);
}
