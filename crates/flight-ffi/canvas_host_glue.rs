// This file is included in the feature's generated host section.
// The registry of live native canvas hosts and of the Canvas 2D capability each one lends to C. A
// host handle and a lent capability handle are registry tokens (registry_tokens.rs), never
// dereferenced: a consumer resolves a capability handle to a clone of the capability for the length
// of the call. Destroying a host removes both handles, so a handle used afterwards, or one forged,
// stale or of another family, resolves to nothing and the consumer returns its refusal value.
// Surfaces the capability created keep their pixels until destroyed through the surface routes.
// Calls may come from any thread: one registry lock serializes them.
pub struct FfiNativeCanvasHostHandle {
    _token_only: [u8; 0],
}

struct FfiNativeCanvasHostEntry {
    host: flight_host_canvas::NativeCanvasHost,
    capability: usize,
}

struct FfiNativeCanvasHostRegistry {
    hosts: std::collections::BTreeMap<usize, FfiNativeCanvasHostEntry>,
    lent: std::collections::BTreeMap<usize, flight_sdk::HostCanvasCapability>,
}

static FFI_NATIVE_CANVAS_HOSTS: std::sync::Mutex<FfiNativeCanvasHostRegistry> =
    std::sync::Mutex::new(FfiNativeCanvasHostRegistry {
        hosts: std::collections::BTreeMap::new(),
        lent: std::collections::BTreeMap::new(),
    });

// A critical section only inserts, removes or reads plain values and clones, or copies a surface's
// pixels, so a lock poisoned by a contained panic still guards a consistent registry and is
// recovered.
fn ffi_native_canvas_hosts() -> std::sync::MutexGuard<'static, FfiNativeCanvasHostRegistry> {
    return FFI_NATIVE_CANVAS_HOSTS
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
}

fn ffi_resolve_native_canvas_lent_capability(
    handle: *const flight_sdk::HostCanvasCapability,
) -> Option<flight_sdk::HostCanvasCapability> {
    let token = handle.addr();
    if !ffi_is_registry_token(token, FFI_NATIVE_CANVAS_CAPABILITY_TOKEN_TAG) {
        return None;
    }
    return ffi_native_canvas_hosts().lent.get(&token).cloned();
}

// Creates a native canvas host over `glyphs` and registers it with its lent capability; NULL when
// creation panics or the handle sequence is exhausted.
fn ffi_register_native_canvas_host(
    glyphs: Option<&flight_sdk::HostGlyphCapabilities>,
) -> *mut FfiNativeCanvasHostHandle {
    let Ok(host) = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        flight_host_canvas::create_native_canvas_host(glyphs)
    })) else {
        return std::ptr::null_mut();
    };
    let capability = flight_host_canvas::get_native_canvas_host_capability(&host).clone();
    let (Some(token), Some(lent)) = (
        ffi_mint_registry_token(FFI_NATIVE_CANVAS_HOST_TOKEN_TAG),
        ffi_mint_registry_token(FFI_NATIVE_CANVAS_CAPABILITY_TOKEN_TAG),
    ) else {
        return std::ptr::null_mut();
    };
    let mut registry = ffi_native_canvas_hosts();
    registry.lent.insert(lent, capability);
    registry.hosts.insert(
        token,
        FfiNativeCanvasHostEntry {
            host,
            capability: lent,
        },
    );
    return std::ptr::without_provenance_mut(token);
}

#[doc = "flight-ffi section|FLIGHT_HOST_CANVAS"]
#[doc = "flight-ffi contract|Creates a native software Canvas 2D host and returns an owned opaque host; release it with flight_destroy_native_canvas_host. Its lent capability creates offscreen canvas surfaces (flight_create_canvas_host_surface) that draw the full Canvas 2D contract in software; this host is created without a glyph rasterizer, so text on its surfaces draws and measures nothing (flight_create_native_canvas_host_with_text_host, built with FLIGHT_HOST_TEXT, draws text). Creation holds no OS resource; it returns NULL only when the handle sequence is exhausted. The handle is a registry token, never a pointer to memory: a destroyed, unknown, forged or other-family handle makes every host call fail closed."]
#[doc = "flight-ffi ownership|owned-return|flight_destroy_native_canvas_host|FfiNativeCanvasHostHandle"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_create_native_canvas_host() -> *mut FfiNativeCanvasHostHandle {
    return ffi_register_native_canvas_host(None);
}

#[doc = "flight-ffi section|FLIGHT_HOST_CANVAS"]
#[doc = "flight-ffi contract|Destroys a native canvas host and retires its lent capability, after which consumers given that capability refuse it and its surfaces read nothing through flight_read_native_canvas_surface_pixels. NULL, an already destroyed, unknown or foreign handle is ignored."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_destroy_native_canvas_host(host: *mut FfiNativeCanvasHostHandle) {
    let token = host.addr();
    if !ffi_is_registry_token(token, FFI_NATIVE_CANVAS_HOST_TOKEN_TAG) {
        return;
    }
    let mut registry = ffi_native_canvas_hosts();
    let Some(entry) = registry.hosts.remove(&token) else {
        return;
    };
    registry.lent.remove(&entry.capability);
}

#[doc = "flight-ffi section|FLIGHT_HOST_CANVAS"]
#[doc = "flight-ffi contract|Lends the host's Canvas 2D capability for flight_create_canvas_host_surface and the other canvas consumers. Returns NULL for a destroyed, unknown or foreign host."]
#[doc = "flight-ffi ownership|borrowed|the host is not destroyed; flight_destroy_native_canvas_host retires it"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_get_native_canvas_host_capability(
    host: *mut FfiNativeCanvasHostHandle,
) -> *const flight_sdk::HostCanvasCapability {
    let token = host.addr();
    if !ffi_is_registry_token(token, FFI_NATIVE_CANVAS_HOST_TOKEN_TAG) {
        return std::ptr::null();
    }
    return ffi_native_canvas_hosts()
        .hosts
        .get(&token)
        .map_or(std::ptr::null(), |entry| {
            std::ptr::without_provenance(entry.capability)
        });
}

#[doc = "flight-ffi section|FLIGHT_HOST_CANVAS"]
#[doc = "flight-ffi contract|Copies a live canvas surface this host created into out as tightly packed straight-alpha RGBA8 rows, top row first, writes its device extent to width and height, and returns true. Returns false without writing for a destroyed, unknown or foreign host, a NULL pointer, a surface another host created or one already destroyed, or out_len short of width * height * 4. The surface is the handle flight_create_canvas_host_surface returned and stays owned by the caller. A Rust panic is contained and returns false."]
#[doc = "flight-ffi lowering|param|width|out-values|width"]
#[doc = "flight-ffi lowering|param|height|out-values|height"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_read_native_canvas_surface_pixels(
    host: *mut FfiNativeCanvasHostHandle,
    surface: *const std::ffi::c_void,
    out: *mut u8,
    out_len: usize,
    width: *mut u32,
    height: *mut u32,
) -> bool {
    let token = host.addr();
    if !ffi_is_registry_token(token, FFI_NATIVE_CANVAS_HOST_TOKEN_TAG)
        || surface.is_null()
        || out.is_null()
        || width.is_null()
        || height.is_null()
    {
        return false;
    }
    let registry = ffi_native_canvas_hosts();
    let Some(entry) = registry.hosts.get(&token) else {
        return false;
    };
    return std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        // Keep the erased input cast visible to the shared C surface description.
        let surface = unsafe { &*(surface as *const flight_sdk::Ref<flight_sdk::CanvasSurface>) };
        let erased: flight_sdk::SurfaceRef = surface.clone();
        let mut pixels = Vec::new();
        let Some((surface_width, surface_height)) =
            flight_host_canvas::read_native_canvas_surface_pixels(&mut pixels, &entry.host, &erased)
        else {
            return false;
        };
        if out_len < pixels.len() {
            return false;
        }
        unsafe {
            std::ptr::copy_nonoverlapping(pixels.as_ptr(), out, pixels.len());
            width.write(surface_width);
            height.write(surface_height);
        }
        return true;
    }))
    .unwrap_or(false);
}

#[doc = "flight-ffi section|FLIGHT_HOST_CANVAS"]
#[doc = "flight-ffi contract|Sets the canvas host a canvas render state created from these options draws offscreen surfaces and textures through, or clears it for NULL, and returns true. The capability is a live host's lent capability or an owned one; the options keep their own clone and the caller keeps its handle. Returns false without writing for NULL options or a destroyed, unknown or foreign lent capability."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_set_canvas_render_state_options_canvas_host(
    options: *mut flight_sdk::CanvasRenderStateOptions,
    capability: *const flight_sdk::HostCanvasCapability,
) -> bool {
    if options.is_null() {
        return false;
    }
    let canvas_host = if capability.is_null() {
        None
    } else if ffi_is_registry_token_shaped(capability.addr()) {
        let Some(lent) = ffi_resolve_native_canvas_lent_capability(capability) else {
            return false;
        };
        Some(lent)
    } else {
        Some(unsafe { &*capability }.clone())
    };
    unsafe { &mut *options }.canvas_host = canvas_host;
    return true;
}

#[doc = "flight-ffi section|FLIGHT_HOST_CANVAS"]
#[doc = "flight-ffi contract|Registers the standard canvas shape commands (beginFill, beginGradientFill, cubicCurveTo, drawCircle, drawEllipse, drawPath, drawRectangle, drawRoundedRectangle, endFill, lineGradientStyle, lineStyle, lineTo, moveTo and quadraticCurveTo) on a WGPU render state, replacing any registered under the same keys, so the shape rasterizer from flight_create_wgpu_canvas_shape_rasterizer replays every command a shape records. Returns without touching state when state is NULL, another call on any thread holds state, or an open render pass handle borrows state."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_register_standard_wgpu_canvas_shape_commands(
    state: *mut flight_sdk::WgpuRenderState,
) {
    let Some(_state_claim) = ffi_claim_wgpu_render_state(state, true) else {
        return;
    };
    if state.is_null() {
        return;
    }
    flight_sdk::register_canvas_shape_commands::<flight_sdk::WgpuRenderState>(
        unsafe { &mut *state },
        &flight_sdk::create_canvas_shape_commands(),
    );
}
