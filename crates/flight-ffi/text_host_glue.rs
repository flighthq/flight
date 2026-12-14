// This file is included in the feature's generated host section.
// The registry of live text hosts and of the capabilities each one lends to C: the shaper slot of
// its HostTextShaperCapabilities and the loader slot of its HostFontCapabilities. A host handle and
// a lent handle are registry tokens (registry_tokens.rs), never dereferenced: a consumer such as
// flight_shape_text_run resolves a lent handle to a clone of the capability, whose closures share
// the host's loaded faces for the length of the call. Disposing a host removes its handles first,
// so a handle used afterwards, or one forged, stale or of another family, resolves to nothing and
// the consumer returns its failure value; a closure a call already holds fails closed because the
// host is marked disposed. Text host calls may come from any thread: one registry lock serializes
// them.
pub struct FfiTextHostHandle {
    _token_only: [u8; 0],
}

struct FfiTextHostEntry {
    host: flight_host_text::TextHost,
    shaper: usize,
    loader: usize,
}

struct FfiTextHostRegistry {
    hosts: std::collections::BTreeMap<usize, FfiTextHostEntry>,
    shaper: std::collections::BTreeMap<usize, flight_sdk::HostTextShaperCapability>,
    loader: std::collections::BTreeMap<usize, flight_sdk::HostFontLoadingCapability>,
}

static FFI_TEXT_HOSTS: std::sync::Mutex<FfiTextHostRegistry> =
    std::sync::Mutex::new(FfiTextHostRegistry {
        hosts: std::collections::BTreeMap::new(),
        shaper: std::collections::BTreeMap::new(),
        loader: std::collections::BTreeMap::new(),
    });

// A critical section only inserts, removes or reads plain values and clones, so a lock poisoned by a
// contained panic still guards a consistent registry and is recovered.
fn ffi_text_hosts() -> std::sync::MutexGuard<'static, FfiTextHostRegistry> {
    return FFI_TEXT_HOSTS
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
}

// Runs `body` with the live host `host` names, under the registry lock and inside a panic boundary;
// `None` for NULL, a handle of another family, a handle no live host holds, or a contained panic.
fn ffi_with_text_host<R>(
    host: *mut FfiTextHostHandle,
    body: impl FnOnce(&FfiTextHostEntry) -> R,
) -> Option<R> {
    let token = host.addr();
    if !ffi_is_registry_token(token, FFI_TEXT_HOST_TOKEN_TAG) {
        return None;
    }
    let registry = ffi_text_hosts();
    let entry = registry.hosts.get(&token)?;
    return std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| body(entry))).ok();
}

fn ffi_resolve_text_lent_shaper(
    handle: *const flight_sdk::HostTextShaperCapability,
) -> Option<flight_sdk::HostTextShaperCapability> {
    let token = handle.addr();
    if !ffi_is_registry_token(token, FFI_TEXT_SHAPER_TOKEN_TAG) {
        return None;
    }
    return ffi_text_hosts().shaper.get(&token).cloned();
}

fn ffi_resolve_text_lent_loader(
    handle: *const flight_sdk::HostFontLoadingCapability,
) -> Option<flight_sdk::HostFontLoadingCapability> {
    let token = handle.addr();
    if !ffi_is_registry_token(token, FFI_TEXT_LOADER_TOKEN_TAG) {
        return None;
    }
    return ffi_text_hosts().loader.get(&token).cloned();
}

fn ffi_text_owned_c_string(text: &str) -> *mut std::ffi::c_char {
    return std::ffi::CString::new(text.replace('\0', ""))
        .map_or(std::ptr::null_mut(), std::ffi::CString::into_raw);
}

// Runs an explanation probe on the live host and boxes its answer; NULL when the host is not live.
fn ffi_text_explanation(
    host: *mut FfiTextHostHandle,
    probe: impl FnOnce(&flight_host_text::TextHost) -> flight_host_text::TextHostOperationExplanation,
) -> *mut flight_host_text::TextHostOperationExplanation {
    return ffi_with_text_host(host, |entry| probe(&entry.host))
        .map_or(std::ptr::null_mut(), |explanation| {
            Box::into_raw(Box::new(explanation))
        });
}

#[doc = "flight-ffi section|FLIGHT_HOST_TEXT"]
#[doc = "flight-ffi contract|Creates a native text host: OpenType and WOFF font loading from bytes, system font discovery, shaping, metrics and glyph rasterizing (options NULL takes flight_create_text_host_options defaults), and returns an owned opaque host; release it with flight_dispose_text_host. options is borrowed for this call only. Returns NULL only when the handle sequence is exhausted or the host panics. The handle is a registry token, never a pointer to memory: a disposed, unknown, forged or other-family handle makes every host call fail closed. Text host calls may come from any thread: one registry lock serializes them."]
#[doc = "flight-ffi ownership|owned-return|flight_dispose_text_host|FfiTextHostHandle"]
#[doc = "flight-ffi nullable|options"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_create_text_host(
    options: *const flight_host_text::TextHostOptions,
) -> *mut FfiTextHostHandle {
    let options = unsafe { options.as_ref() }.cloned();
    let Ok(mut host) =
        std::panic::catch_unwind(|| flight_host_text::create_text_host(options.as_ref()))
    else {
        return std::ptr::null_mut();
    };
    let shaper = flight_host_text::get_text_host_shaper_capabilities(&host)
        .shaper
        .clone();
    let loader = flight_host_text::get_text_host_font_capabilities(&host)
        .loader
        .clone();
    let (Some(shaper), Some(loader), Some(token), Some(shaper_token), Some(loader_token)) = (
        shaper,
        loader,
        ffi_mint_registry_token(FFI_TEXT_HOST_TOKEN_TAG),
        ffi_mint_registry_token(FFI_TEXT_SHAPER_TOKEN_TAG),
        ffi_mint_registry_token(FFI_TEXT_LOADER_TOKEN_TAG),
    ) else {
        let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            flight_host_text::dispose_text_host(&mut host);
        }));
        return std::ptr::null_mut();
    };
    let mut registry = ffi_text_hosts();
    registry.shaper.insert(shaper_token, shaper);
    registry.loader.insert(loader_token, loader);
    registry.hosts.insert(
        token,
        FfiTextHostEntry {
            host,
            shaper: shaper_token,
            loader: loader_token,
        },
    );
    return std::ptr::without_provenance_mut(token);
}

#[doc = "flight-ffi section|FLIGHT_HOST_TEXT"]
#[doc = "flight-ffi contract|Creates a caller-owned shared TextLayoutContext whose host text shaper is this live text host's: text labels and rich text created with it (flight_create_text_label, flight_create_rich_text) measure with the host and take each line's ascent and descent from the loaded font's own metrics rather than an approximation from the size. Release it with flight_free_text_layout_context_ref. The context keeps the shaper, not the host: once the host is disposed, layout through the context measures nothing. Returns NULL for a NULL, disposed, unknown or foreign host, or a contained panic."]
#[doc = "flight-ffi ownership|owned-return|flight_free_text_layout_context_ref|flight_sdk::Ref<flight_sdk::text::contract::TextLayoutContext>"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_create_text_layout_context_with_text_host(
    host: *mut FfiTextHostHandle,
) -> *mut flight_sdk::Ref<flight_sdk::text::contract::TextLayoutContext> {
    let Some(shaper) = ffi_with_text_host(host, |entry| {
        return flight_host_text::get_text_host_shaper_capabilities(&entry.host)
            .shaper
            .clone();
    })
    .flatten() else {
        return std::ptr::null_mut();
    };
    let Ok(context) = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        return flight_sdk::text::contract::create_text_layout_context(Some(shaper));
    })) else {
        return std::ptr::null_mut();
    };
    return Box::into_raw(Box::new(context));
}

#[doc = "flight-ffi section|FLIGHT_HOST_TEXT"]
#[doc = "flight-ffi contract|Returns owned default face options: face 0 of a collection. Set the face with flight_set_text_host_face_options_face_index."]
#[doc = "flight-ffi ownership|owned-return|flight_free_text_host_face_options|flight_host_text::TextHostFaceOptions"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_create_text_host_face_options()
-> *mut flight_host_text::TextHostFaceOptions {
    return Box::into_raw(Box::new(flight_host_text::create_text_host_face_options()));
}

#[doc = "flight-ffi section|FLIGHT_HOST_TEXT"]
#[doc = "flight-ffi contract|Returns owned default text host options: bounded limits and the platform's system font directories. Set limits with the flight_set_text_host_options_* accessors; the discovery directories are not settable from C, and byte loading does not depend on them."]
#[doc = "flight-ffi ownership|owned-return|flight_free_text_host_options|flight_host_text::TextHostOptions"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_create_text_host_options() -> *mut flight_host_text::TextHostOptions
{
    return Box::into_raw(Box::new(flight_host_text::create_text_host_options()));
}

#[doc = "flight-ffi section|FLIGHT_HOST_TEXT"]
#[doc = "flight-ffi contract|Finds family (UTF-8) among the system fonts and loads it into the host, so the lent shaper can shape it by that family name; returns whether a face was loaded. Returns false for a disposed, unknown or foreign host, NULL or invalid UTF-8 family, a font that is not found, or a contained panic; flight_explain_text_host_discover says why. Text host calls may come from any thread: one registry lock serializes them."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_discover_system_font_with_text_host(
    host: *mut FfiTextHostHandle,
    family: *const std::ffi::c_char,
) -> bool {
    let Some(family) = (unsafe { ffi_c_str(family) }) else {
        return false;
    };
    return ffi_with_text_host(host, |entry| {
        flight_host_text::discover_system_font_with_text_host(&entry.host, family).is_some()
    })
    .unwrap_or(false);
}

#[doc = "flight-ffi section|FLIGHT_HOST_TEXT"]
#[doc = "flight-ffi contract|Disposes the host now and releases its handle. Its lent handles stop resolving first, so a shaper or loader used afterwards makes its consumer return its failure value; a closure a call already holds fails closed. NULL, a disposed, unknown or foreign handle is a no-op, so disposing twice is safe. A Rust panic inside the host is contained."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_dispose_text_host(host: *mut FfiTextHostHandle) {
    let token = host.addr();
    if !ffi_is_registry_token(token, FFI_TEXT_HOST_TOKEN_TAG) {
        return;
    }
    let mut entry = {
        let mut registry = ffi_text_hosts();
        let Some(entry) = registry.hosts.remove(&token) else {
            return;
        };
        registry.shaper.remove(&entry.shaper);
        registry.loader.remove(&entry.loader);
        entry
    };
    let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        flight_host_text::dispose_text_host(&mut entry.host);
    }));
}

#[doc = "flight-ffi section|FLIGHT_HOST_TEXT"]
#[doc = "flight-ffi contract|Explains why flight_discover_system_font_with_text_host would fail for family (UTF-8), or Ready, and returns an owned explanation. Returns NULL for a disposed, unknown or foreign host, invalid arguments, or a contained panic."]
#[doc = "flight-ffi ownership|owned-return|flight_free_text_host_operation_explanation|flight_host_text::TextHostOperationExplanation"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_explain_text_host_discover(
    host: *mut FfiTextHostHandle,
    family: *const std::ffi::c_char,
) -> *mut flight_host_text::TextHostOperationExplanation {
    let Some(family) = (unsafe { ffi_c_str(family) }) else {
        return std::ptr::null_mut();
    };
    return ffi_text_explanation(host, |host| {
        flight_host_text::explain_text_host_discover(host, family)
    });
}

#[doc = "flight-ffi section|FLIGHT_HOST_TEXT"]
#[doc = "flight-ffi contract|Explains why flight_load_font_bytes_with_text_host would fail for the same arguments, or Ready, and returns an owned explanation. Nothing is loaded. Returns NULL for a disposed, unknown or foreign host, invalid arguments, or a contained panic."]
#[doc = "flight-ffi ownership|owned-return|flight_free_text_host_operation_explanation|flight_host_text::TextHostOperationExplanation"]
#[doc = "flight-ffi nullable|face_options"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_explain_text_host_load(
    host: *mut FfiTextHostHandle,
    family: *const std::ffi::c_char,
    bytes: *const u8,
    len: usize,
    face_options: *const flight_host_text::TextHostFaceOptions,
) -> *mut flight_host_text::TextHostOperationExplanation {
    if bytes.is_null() && len != 0 {
        return std::ptr::null_mut();
    }
    let Some(family) = (unsafe { ffi_c_str(family) }) else {
        return std::ptr::null_mut();
    };
    let bytes = unsafe { ffi_slice_from_raw_parts(bytes, len) };
    let face_options = unsafe { face_options.as_ref() };
    return ffi_text_explanation(host, |host| {
        flight_host_text::explain_text_host_load(host, family, bytes, face_options)
    });
}

#[doc = "flight-ffi section|FLIGHT_HOST_TEXT"]
#[doc = "flight-ffi contract|Explains why the lent shaper cannot measure format (a TextFormat handle), or Ready, and returns an owned explanation. Returns NULL for a disposed, unknown or foreign host, invalid arguments, or a contained panic."]
#[doc = "flight-ffi ownership|owned-return|flight_free_text_host_operation_explanation|flight_host_text::TextHostOperationExplanation"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_explain_text_host_metrics(
    host: *mut FfiTextHostHandle,
    format: *const std::ffi::c_void,
) -> *mut flight_host_text::TextHostOperationExplanation {
    if format.is_null() {
        return std::ptr::null_mut();
    }
    let Some(format) = ffi_resolve_text_format(format) else {
        return std::ptr::null_mut();
    };
    let format = unsafe { &*format }
        .read()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
        .clone();
    return ffi_text_explanation(host, |host| {
        flight_host_text::explain_text_host_metrics(host, &format)
    });
}

#[doc = "flight-ffi section|FLIGHT_HOST_TEXT"]
#[doc = "flight-ffi contract|Explains why the lent shaper cannot shape text (UTF-8) in format (a TextFormat handle) with options (NULL for none), or Ready, and returns an owned explanation. Returns NULL for a disposed, unknown or foreign host, invalid arguments, or a contained panic."]
#[doc = "flight-ffi ownership|owned-return|flight_free_text_host_operation_explanation|flight_host_text::TextHostOperationExplanation"]
#[doc = "flight-ffi nullable|options"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_explain_text_host_shape(
    host: *mut FfiTextHostHandle,
    text: *const std::ffi::c_char,
    format: *const std::ffi::c_void,
    options: *const flight_sdk::TextShaperOptions,
) -> *mut flight_host_text::TextHostOperationExplanation {
    let Some(text) = (unsafe { ffi_c_str(text) }) else {
        return std::ptr::null_mut();
    };
    if format.is_null() {
        return std::ptr::null_mut();
    }
    let Some(format) = ffi_resolve_text_format(format) else {
        return std::ptr::null_mut();
    };
    let format = unsafe { &*format }
        .read()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
        .clone();
    let options = unsafe { options.as_ref() };
    return ffi_text_explanation(host, |host| {
        flight_host_text::explain_text_host_shape(host, text, &format, options)
    });
}

#[doc = "flight-ffi section|FLIGHT_HOST_TEXT"]
#[doc = "flight-ffi contract|Releases the owned value. NULL is a no-op."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_free_text_host_face_options(
    ptr: *mut flight_host_text::TextHostFaceOptions,
) {
    if !ptr.is_null() {
        unsafe {
            drop(Box::from_raw(ptr));
        }
    }
}

#[doc = "flight-ffi section|FLIGHT_HOST_TEXT"]
#[doc = "flight-ffi contract|Releases the owned value. NULL is a no-op."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_free_text_host_operation_explanation(
    ptr: *mut flight_host_text::TextHostOperationExplanation,
) {
    if !ptr.is_null() {
        unsafe {
            drop(Box::from_raw(ptr));
        }
    }
}

#[doc = "flight-ffi section|FLIGHT_HOST_TEXT"]
#[doc = "flight-ffi contract|Releases the owned value. NULL is a no-op."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_free_text_host_options(
    ptr: *mut flight_host_text::TextHostOptions,
) {
    if !ptr.is_null() {
        unsafe {
            drop(Box::from_raw(ptr));
        }
    }
}

#[doc = "flight-ffi section|FLIGHT_HOST_TEXT"]
#[doc = "flight-ffi contract|Returns the face index the options select in a collection, or 0 for NULL."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_get_text_host_face_options_face_index(
    ptr: *const flight_host_text::TextHostFaceOptions,
) -> u32 {
    return unsafe { ptr.as_ref() }.map_or(0, |options| options.face_index);
}

#[doc = "flight-ffi section|FLIGHT_HOST_TEXT"]
#[doc = "flight-ffi contract|Lends the loader slot of the host's font capability group: the HostFontLoadingCapability flight_is_font_loaded and the other font-loading consumers take. Every call on a live host returns the same handle. The handle is a registry token, never a pointer: consumers resolve it to the capability the live host still holds, and after flight_dispose_text_host, or for a forged, stale or other-family handle, they return their failure value. Returns NULL for a disposed, unknown or foreign host."]
#[doc = "flight-ffi ownership|borrowed|the host is not disposed; flight_dispose_text_host releases it"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_get_text_host_font_capabilities(
    host: *mut FfiTextHostHandle,
) -> *const flight_sdk::HostFontLoadingCapability {
    return ffi_with_text_host(host, |entry| entry.loader)
        .map_or(std::ptr::null(), std::ptr::without_provenance);
}

#[doc = "flight-ffi section|FLIGHT_HOST_TEXT"]
#[doc = "flight-ffi contract|Returns an owned copy of the explanation message (empty for Ready), or NULL for NULL."]
#[doc = "flight-ffi ownership|owned-return|flight_free_string|std::ffi::c_char"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_get_text_host_operation_explanation_message(
    ptr: *const flight_host_text::TextHostOperationExplanation,
) -> *mut std::ffi::c_char {
    return unsafe { ptr.as_ref() }.map_or(std::ptr::null_mut(), |explanation| {
        ffi_text_owned_c_string(&explanation.message)
    });
}

#[doc = "flight-ffi section|FLIGHT_HOST_TEXT"]
#[doc = "flight-ffi contract|Returns why the explained operation would fail: 0 Ready, 1 Disposed, 2 EmptyInput, 3 InputTooLarge, 4 MalformedFont, 5 UnsupportedFont, 6 FaceIndexOutOfRange, 7 FaceLimitExceeded, 8 FontFamilyNotLoaded, 9 DiscoveryUnavailable, 10 FontNotFound, 11 InvalidCodePoint, 12 GlyphNotFound, 13 InvalidSize, 14 ResourceLimitExceeded, 15 UnsupportedDirection, 16 InvalidFeature, 17 BackendPanicked; 4294967295 for NULL."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_get_text_host_operation_explanation_reason(
    ptr: *const flight_host_text::TextHostOperationExplanation,
) -> u32 {
    return unsafe { ptr.as_ref() }.map_or(u32::MAX, |explanation| explanation.reason as u32);
}

#[doc = "flight-ffi section|FLIGHT_HOST_TEXT"]
#[doc = "flight-ffi contract|Returns the most cmap groups one face may declare, or 0 for NULL."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_get_text_host_options_max_cmap_groups(
    ptr: *const flight_host_text::TextHostOptions,
) -> usize {
    return unsafe { ptr.as_ref() }.map_or(0, |options| options.max_cmap_groups);
}

#[doc = "flight-ffi section|FLIGHT_HOST_TEXT"]
#[doc = "flight-ffi contract|Returns the most cmap lookups one operation may make, or 0 for NULL."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_get_text_host_options_max_cmap_operations(
    ptr: *const flight_host_text::TextHostOptions,
) -> usize {
    return unsafe { ptr.as_ref() }.map_or(0, |options| options.max_cmap_operations);
}

#[doc = "flight-ffi section|FLIGHT_HOST_TEXT"]
#[doc = "flight-ffi contract|Returns the most font files system discovery reads, or 0 for NULL."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_get_text_host_options_max_discovery_files(
    ptr: *const flight_host_text::TextHostOptions,
) -> usize {
    return unsafe { ptr.as_ref() }.map_or(0, |options| options.max_discovery_files);
}

#[doc = "flight-ffi section|FLIGHT_HOST_TEXT"]
#[doc = "flight-ffi contract|Returns the most faces the host holds, or 0 for NULL."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_get_text_host_options_max_faces(
    ptr: *const flight_host_text::TextHostOptions,
) -> usize {
    return unsafe { ptr.as_ref() }.map_or(0, |options| options.max_faces);
}

#[doc = "flight-ffi section|FLIGHT_HOST_TEXT"]
#[doc = "flight-ffi contract|Returns the most bytes one font may have, or 0 for NULL."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_get_text_host_options_max_font_bytes(
    ptr: *const flight_host_text::TextHostOptions,
) -> usize {
    return unsafe { ptr.as_ref() }.map_or(0, |options| options.max_font_bytes);
}

#[doc = "flight-ffi section|FLIGHT_HOST_TEXT"]
#[doc = "flight-ffi contract|Returns the largest font size an operation accepts, or 0 for NULL."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_get_text_host_options_max_font_size(
    ptr: *const flight_host_text::TextHostOptions,
) -> f32 {
    return unsafe { ptr.as_ref() }.map_or(0.0, |options| options.max_font_size);
}

#[doc = "flight-ffi section|FLIGHT_HOST_TEXT"]
#[doc = "flight-ffi contract|Returns the most pixels one rasterized glyph may have, or 0 for NULL."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_get_text_host_options_max_glyph_pixels(
    ptr: *const flight_host_text::TextHostOptions,
) -> usize {
    return unsafe { ptr.as_ref() }.map_or(0, |options| options.max_glyph_pixels);
}

#[doc = "flight-ffi section|FLIGHT_HOST_TEXT"]
#[doc = "flight-ffi contract|Returns the most decoded bytes one WOFF font may expand to, or 0 for NULL."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_get_text_host_options_max_woff_decoded_bytes(
    ptr: *const flight_host_text::TextHostOptions,
) -> usize {
    return unsafe { ptr.as_ref() }.map_or(0, |options| options.max_woff_decoded_bytes);
}

#[doc = "flight-ffi section|FLIGHT_HOST_TEXT"]
#[doc = "flight-ffi contract|Returns the most tables one WOFF font may declare, or 0 for NULL."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_get_text_host_options_max_woff_tables(
    ptr: *const flight_host_text::TextHostOptions,
) -> usize {
    return unsafe { ptr.as_ref() }.map_or(0, |options| options.max_woff_tables);
}

#[doc = "flight-ffi section|FLIGHT_HOST_TEXT"]
#[doc = "flight-ffi contract|Lends the shaper slot of the host's shaper capability group: the HostTextShaperCapability flight_shape_text_run, flight_measure_text, flight_get_font_metrics and the other shaping consumers take, over every face the host has loaded. Every call on a live host returns the same handle. The handle is a registry token, never a pointer: consumers resolve it to the capability the live host still holds, and after flight_dispose_text_host, or for a forged, stale or other-family handle, they return their failure value. Returns NULL for a disposed, unknown or foreign host."]
#[doc = "flight-ffi ownership|borrowed|the host is not disposed; flight_dispose_text_host releases it"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_get_text_host_shaper_capabilities(
    host: *mut FfiTextHostHandle,
) -> *const flight_sdk::HostTextShaperCapability {
    return ffi_with_text_host(host, |entry| entry.shaper)
        .map_or(std::ptr::null(), std::ptr::without_provenance);
}

#[doc = "flight-ffi section|FLIGHT_HOST_TEXT"]
#[doc = "flight-ffi contract|Returns the glyph index the loaded face format (a TextFormat handle) selects maps code_point to, the face the lent shaper and font metrics read; feed it to flight_get_glyph_outline_with_text_host. Returns -1 when no loaded face matches, the face has no glyph for code_point, or for a disposed, unknown or foreign host, a NULL or stale format, or a contained panic."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_get_glyph_index_for_code_point_with_text_host(
    host: *mut FfiTextHostHandle,
    format: *const std::ffi::c_void,
    code_point: u32,
) -> i32 {
    if format.is_null() {
        return -1;
    }
    let Some(format) = ffi_resolve_text_format(format) else {
        return -1;
    };
    let format = unsafe { &*format }
        .read()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
        .clone();
    return ffi_with_text_host(host, |entry| {
        flight_host_text::get_glyph_index_for_code_point_with_text_host(
            &entry.host,
            &format,
            code_point,
        )
    })
    .unwrap_or(-1);
}

#[doc = "flight-ffi section|FLIGHT_HOST_TEXT"]
#[doc = "flight-ffi contract|Returns the horizontal advance of glyph glyph_index in the face format (a TextFormat handle) selects, in font units; scale by the format size over the face units per em from flight_get_font_metrics. Returns -1 when no loaded face matches, the index is past the face's glyphs, or for a disposed, unknown or foreign host, a NULL or stale format, or a contained panic."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_get_glyph_outline_advance_with_text_host(
    host: *mut FfiTextHostHandle,
    format: *const std::ffi::c_void,
    glyph_index: i32,
) -> f32 {
    if format.is_null() {
        return -1.0;
    }
    let Some(format) = ffi_resolve_text_format(format) else {
        return -1.0;
    };
    let format = unsafe { &*format }
        .read()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
        .clone();
    return ffi_with_text_host(host, |entry| {
        flight_host_text::get_glyph_outline_advance_with_text_host(
            &entry.host,
            &format,
            glyph_index,
        )
    })
    .unwrap_or(-1.0);
}

#[doc = "flight-ffi section|FLIGHT_HOST_TEXT"]
#[doc = "flight-ffi contract|Replaces the commands and data of out (a Path handle from flight_create_path) with the outline of glyph glyph_index in the face format (a TextFormat handle) selects, in font units with y down, and returns true; a glyph without contours, such as a space, leaves out empty and returns true. Read it with flight_get_path_commands and flight_get_path_data. Returns false, with out unchanged, when no loaded face matches, the index is past the face's glyphs, or for a disposed, unknown or foreign host, a NULL out, a NULL or stale format, or a contained panic."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_get_glyph_outline_with_text_host(
    host: *mut FfiTextHostHandle,
    out: *mut std::ffi::c_void,
    format: *const std::ffi::c_void,
    glyph_index: i32,
) -> bool {
    if out.is_null() {
        return false;
    }
    if format.is_null() {
        return false;
    }
    let Some(format) = ffi_resolve_text_format(format) else {
        return false;
    };
    let format = unsafe { &*format }
        .read()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
        .clone();
    let out = unsafe { &*(out as *const flight_sdk::Ref<flight_sdk::Path>) };
    return ffi_with_text_host(host, |entry| {
        let mut path = out.write().unwrap_or_else(std::sync::PoisonError::into_inner);
        flight_host_text::get_glyph_outline_with_text_host(
            &entry.host,
            &mut path,
            &format,
            glyph_index,
        )
    })
    .unwrap_or(false);
}

#[doc = "flight-ffi section|FLIGHT_HOST_TEXT"]
#[doc = "flight-ffi contract|Returns whether host no longer names a live host: true after flight_dispose_text_host, and for NULL, unknown or foreign handles."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_is_text_host_disposed(host: *mut FfiTextHostHandle) -> bool {
    return ffi_with_text_host(host, |entry| {
        flight_host_text::is_text_host_disposed(&entry.host)
    })
    .unwrap_or(true);
}

#[doc = "flight-ffi section|FLIGHT_HOST_TEXT"]
#[doc = "flight-ffi contract|Parses len bytes of an OpenType, TrueType, collection or WOFF font and loads the face options select (NULL for face 0) into the host under family (UTF-8), so the lent shaper shapes it by that family name; returns whether the face was loaded. The bytes are copied. Returns false for a disposed, unknown or foreign host, NULL bytes with a nonzero len, NULL or invalid UTF-8 family, an invalid or unsupported font, an exceeded limit, or a contained panic; flight_explain_text_host_load says why. Text host calls may come from any thread: one registry lock serializes them."]
#[doc = "flight-ffi nullable|face_options"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_load_font_bytes_with_text_host(
    host: *mut FfiTextHostHandle,
    family: *const std::ffi::c_char,
    bytes: *const u8,
    len: usize,
    face_options: *const flight_host_text::TextHostFaceOptions,
) -> bool {
    if bytes.is_null() && len != 0 {
        return false;
    }
    let Some(family) = (unsafe { ffi_c_str(family) }) else {
        return false;
    };
    let bytes = unsafe { ffi_slice_from_raw_parts(bytes, len) };
    let face_options = unsafe { face_options.as_ref() };
    return ffi_with_text_host(host, |entry| {
        flight_host_text::load_font_bytes_with_text_host(&entry.host, family, bytes, face_options)
            .is_some()
    })
    .unwrap_or(false);
}

#[doc = "flight-ffi section|FLIGHT_HOST_TEXT"]
#[doc = "flight-ffi contract|Sets the face index the options select in a collection and returns the value set; NULL returns 0 and sets nothing."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_set_text_host_face_options_face_index(
    ptr: *mut flight_host_text::TextHostFaceOptions,
    value: u32,
) -> u32 {
    let Some(options) = (unsafe { ptr.as_mut() }) else {
        return 0;
    };
    options.face_index = value;
    return value;
}

#[doc = "flight-ffi section|FLIGHT_HOST_TEXT"]
#[doc = "flight-ffi contract|Sets the most cmap groups one face may declare and returns the value set; NULL returns 0 and sets nothing."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_set_text_host_options_max_cmap_groups(
    ptr: *mut flight_host_text::TextHostOptions,
    value: usize,
) -> usize {
    let Some(options) = (unsafe { ptr.as_mut() }) else {
        return 0;
    };
    options.max_cmap_groups = value;
    return value;
}

#[doc = "flight-ffi section|FLIGHT_HOST_TEXT"]
#[doc = "flight-ffi contract|Sets the most cmap lookups one operation may make and returns the value set; NULL returns 0 and sets nothing."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_set_text_host_options_max_cmap_operations(
    ptr: *mut flight_host_text::TextHostOptions,
    value: usize,
) -> usize {
    let Some(options) = (unsafe { ptr.as_mut() }) else {
        return 0;
    };
    options.max_cmap_operations = value;
    return value;
}

#[doc = "flight-ffi section|FLIGHT_HOST_TEXT"]
#[doc = "flight-ffi contract|Sets the most font files system discovery reads and returns the value set; NULL returns 0 and sets nothing."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_set_text_host_options_max_discovery_files(
    ptr: *mut flight_host_text::TextHostOptions,
    value: usize,
) -> usize {
    let Some(options) = (unsafe { ptr.as_mut() }) else {
        return 0;
    };
    options.max_discovery_files = value;
    return value;
}

#[doc = "flight-ffi section|FLIGHT_HOST_TEXT"]
#[doc = "flight-ffi contract|Sets the most faces the host holds and returns the value set; NULL returns 0 and sets nothing."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_set_text_host_options_max_faces(
    ptr: *mut flight_host_text::TextHostOptions,
    value: usize,
) -> usize {
    let Some(options) = (unsafe { ptr.as_mut() }) else {
        return 0;
    };
    options.max_faces = value;
    return value;
}

#[doc = "flight-ffi section|FLIGHT_HOST_TEXT"]
#[doc = "flight-ffi contract|Sets the most bytes one font may have and returns the value set; NULL returns 0 and sets nothing."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_set_text_host_options_max_font_bytes(
    ptr: *mut flight_host_text::TextHostOptions,
    value: usize,
) -> usize {
    let Some(options) = (unsafe { ptr.as_mut() }) else {
        return 0;
    };
    options.max_font_bytes = value;
    return value;
}

#[doc = "flight-ffi section|FLIGHT_HOST_TEXT"]
#[doc = "flight-ffi contract|Sets the largest font size an operation accepts and returns the value set; NULL returns 0 and sets nothing."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_set_text_host_options_max_font_size(
    ptr: *mut flight_host_text::TextHostOptions,
    value: f32,
) -> f32 {
    let Some(options) = (unsafe { ptr.as_mut() }) else {
        return 0.0;
    };
    options.max_font_size = value;
    return value;
}

#[doc = "flight-ffi section|FLIGHT_HOST_TEXT"]
#[doc = "flight-ffi contract|Sets the most pixels one rasterized glyph may have and returns the value set; NULL returns 0 and sets nothing."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_set_text_host_options_max_glyph_pixels(
    ptr: *mut flight_host_text::TextHostOptions,
    value: usize,
) -> usize {
    let Some(options) = (unsafe { ptr.as_mut() }) else {
        return 0;
    };
    options.max_glyph_pixels = value;
    return value;
}

#[doc = "flight-ffi section|FLIGHT_HOST_TEXT"]
#[doc = "flight-ffi contract|Sets the most decoded bytes one WOFF font may expand to and returns the value set; NULL returns 0 and sets nothing."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_set_text_host_options_max_woff_decoded_bytes(
    ptr: *mut flight_host_text::TextHostOptions,
    value: usize,
) -> usize {
    let Some(options) = (unsafe { ptr.as_mut() }) else {
        return 0;
    };
    options.max_woff_decoded_bytes = value;
    return value;
}

#[doc = "flight-ffi section|FLIGHT_HOST_TEXT"]
#[doc = "flight-ffi contract|Sets the most tables one WOFF font may declare and returns the value set; NULL returns 0 and sets nothing."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_set_text_host_options_max_woff_tables(
    ptr: *mut flight_host_text::TextHostOptions,
    value: usize,
) -> usize {
    let Some(options) = (unsafe { ptr.as_mut() }) else {
        return 0;
    };
    options.max_woff_tables = value;
    return value;
}
