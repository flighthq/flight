//! flight-compiler: rust-only

// flight-lint: allow-file(contract-vocabulary, hidden-state) native library binding: the GStreamer core and app entry points and the constants their C API defines

use std::ffi::{c_char, c_int, c_uint, c_void};

/// The GStreamer core and app-library entry points the decoders call, as plain C function
/// pointers. `load_gstreamer_api` fills it from the installed shared libraries at run time, so
/// building Flight never needs GStreamer and a machine without it simply has no provider.
#[derive(Clone, Copy)]
pub struct GstreamerApi {
    pub app_sink_is_eos: unsafe extern "C" fn(*mut c_void) -> c_int,
    pub app_sink_try_pull_sample: unsafe extern "C" fn(*mut c_void, u64) -> *mut c_void,
    pub app_src_end_of_stream: unsafe extern "C" fn(*mut c_void) -> c_int,
    pub app_src_push_buffer: unsafe extern "C" fn(*mut c_void, *mut c_void) -> c_int,
    pub bin_get_by_name: unsafe extern "C" fn(*mut c_void, *const c_char) -> *mut c_void,
    pub buffer_fill: unsafe extern "C" fn(*mut c_void, usize, *const c_void, usize) -> usize,
    pub buffer_map: unsafe extern "C" fn(*mut c_void, *mut GstreamerMapInfo, c_uint) -> c_int,
    pub buffer_new_allocate: unsafe extern "C" fn(*mut c_void, usize, *mut c_void) -> *mut c_void,
    pub buffer_unmap: unsafe extern "C" fn(*mut c_void, *mut GstreamerMapInfo),
    pub bus_pop_filtered: unsafe extern "C" fn(*mut c_void, c_uint) -> *mut c_void,
    pub caps_get_structure: unsafe extern "C" fn(*mut c_void, c_uint) -> *mut c_void,
    pub element_factory_make: unsafe extern "C" fn(*const c_char, *const c_char) -> *mut c_void,
    pub element_get_bus: unsafe extern "C" fn(*mut c_void) -> *mut c_void,
    pub element_set_state: unsafe extern "C" fn(*mut c_void, c_int) -> c_int,
    pub init_check:
        unsafe extern "C" fn(*mut c_int, *mut *mut *mut c_char, *mut *mut c_void) -> c_int,
    pub mini_object_unref: unsafe extern "C" fn(*mut c_void),
    pub object_unref: unsafe extern "C" fn(*mut c_void),
    pub parse_launch: unsafe extern "C" fn(*const c_char, *mut *mut c_void) -> *mut c_void,
    pub sample_get_buffer: unsafe extern "C" fn(*mut c_void) -> *mut c_void,
    pub sample_get_caps: unsafe extern "C" fn(*mut c_void) -> *mut c_void,
    pub structure_get_int: unsafe extern "C" fn(*mut c_void, *const c_char, *mut c_int) -> c_int,
    pub structure_get_string: unsafe extern "C" fn(*mut c_void, *const c_char) -> *const c_char,
}

/// `GstMapInfo` as the GStreamer 1.x ABI lays it out; `gst_buffer_map` fills it. The field order
/// is the C declaration order and must not be sorted.
#[repr(C)]
pub struct GstreamerMapInfo {
    pub memory: *mut c_void,
    pub flags: c_uint,
    pub data: *mut u8,
    pub size: usize,
    pub maxsize: usize,
    pub user_data: [*mut c_void; 4],
    pub reserved: [*mut c_void; 4],
}

/// Why `load_gstreamer_api` returned `None`, or `Ready` when it loads.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u32)]
pub enum GstreamerApiExplanationReason {
    Ready = 0,
    CoreLibraryMissing = 1,
    AppLibraryMissing = 2,
    EntryPointMissing = 3,
    InitializationFailed = 4,
}

pub(crate) const GST_MAP_READ: c_uint = 1;
pub(crate) const GST_MESSAGE_ERROR: c_uint = 1 << 1;
pub(crate) const GST_STATE_NULL: c_int = 1;
pub(crate) const GST_STATE_PLAYING: c_int = 4;
pub(crate) const GST_STATE_CHANGE_FAILURE: c_int = 0;
pub(crate) const GST_FLOW_OK: c_int = 0;

const GSTREAMER_APP_LIBRARY_NAMES: &[&str] = &["libgstapp-1.0.so.0", "libgstapp-1.0.so"];
const GSTREAMER_CORE_LIBRARY_NAMES: &[&str] = &["libgstreamer-1.0.so.0", "libgstreamer-1.0.so"];

/// Reports why `load_gstreamer_api` returns `None`, or `Ready` when it loads.
pub fn explain_gstreamer_api() -> GstreamerApiExplanationReason {
    return match read_gstreamer_api() {
        Ok(_) => GstreamerApiExplanationReason::Ready,
        Err(reason) => reason,
    };
}

/// Opens the installed GStreamer core and app libraries, reads every entry point and initializes
/// GStreamer once. `None` when either library is absent, lacks an entry point or fails to
/// initialize; `explain_gstreamer_api` says which. The libraries stay loaded for the life of the
/// process, because the returned pointers would dangle if they were unloaded.
pub fn load_gstreamer_api() -> Option<GstreamerApi> {
    return read_gstreamer_api().ok();
}

fn open_library(names: &[&str]) -> Option<libloading::Library> {
    for name in names {
        // SAFETY: opening GStreamer runs only its own initialisers, which have no preconditions.
        if let Ok(opened) = unsafe { libloading::Library::new(name) } {
            return Some(opened);
        }
    }
    return None;
}

fn read_gstreamer_api() -> Result<GstreamerApi, GstreamerApiExplanationReason> {
    let core = open_library(GSTREAMER_CORE_LIBRARY_NAMES)
        .ok_or(GstreamerApiExplanationReason::CoreLibraryMissing)?;
    let app = open_library(GSTREAMER_APP_LIBRARY_NAMES)
        .ok_or(GstreamerApiExplanationReason::AppLibraryMissing)?;
    macro_rules! entry {
        ($library:expr, $name:literal) => {
            // SAFETY: the symbol is declared with the signature the GStreamer C API gives it.
            *unsafe { $library.get(concat!($name, "\0").as_bytes()) }
                .map_err(|_| GstreamerApiExplanationReason::EntryPointMissing)?
        };
    }
    let api = GstreamerApi {
        app_sink_is_eos: entry!(app, "gst_app_sink_is_eos"),
        app_sink_try_pull_sample: entry!(app, "gst_app_sink_try_pull_sample"),
        app_src_end_of_stream: entry!(app, "gst_app_src_end_of_stream"),
        app_src_push_buffer: entry!(app, "gst_app_src_push_buffer"),
        bin_get_by_name: entry!(core, "gst_bin_get_by_name"),
        buffer_fill: entry!(core, "gst_buffer_fill"),
        buffer_map: entry!(core, "gst_buffer_map"),
        buffer_new_allocate: entry!(core, "gst_buffer_new_allocate"),
        buffer_unmap: entry!(core, "gst_buffer_unmap"),
        bus_pop_filtered: entry!(core, "gst_bus_pop_filtered"),
        caps_get_structure: entry!(core, "gst_caps_get_structure"),
        element_factory_make: entry!(core, "gst_element_factory_make"),
        element_get_bus: entry!(core, "gst_element_get_bus"),
        element_set_state: entry!(core, "gst_element_set_state"),
        init_check: entry!(core, "gst_init_check"),
        mini_object_unref: entry!(core, "gst_mini_object_unref"),
        object_unref: entry!(core, "gst_object_unref"),
        parse_launch: entry!(core, "gst_parse_launch"),
        sample_get_buffer: entry!(core, "gst_sample_get_buffer"),
        sample_get_caps: entry!(core, "gst_sample_get_caps"),
        structure_get_int: entry!(core, "gst_structure_get_int"),
        structure_get_string: entry!(core, "gst_structure_get_string"),
    };
    // SAFETY: gst_init_check accepts null argument and error pointers and may be called repeatedly.
    let initialized = unsafe {
        (api.init_check)(
            std::ptr::null_mut(),
            std::ptr::null_mut(),
            std::ptr::null_mut(),
        )
    };
    if initialized == 0 {
        return Err(GstreamerApiExplanationReason::InitializationFailed);
    }
    // The table holds raw pointers into both libraries; leaking the handles keeps them valid.
    std::mem::forget(core);
    std::mem::forget(app);
    return Ok(api);
}
