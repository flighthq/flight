// This file is included in the feature's generated host section.
// The registry of live GL canvas image hosts and of the image capability each one lends to C. A
// host handle and a lent capability handle are registry tokens (registry_tokens.rs), never
// dereferenced: a consumer resolves a capability handle to a clone of the capability for the length
// of the call. Destroying a host removes both handles before failing its callbacks closed, so a
// handle used afterwards, or one forged, stale or of another family, resolves to nothing. Images
// the host already issued keep reading their surfaces. Calls may come from any thread: one registry
// lock serializes them.
pub struct FfiGlCanvasImageHostHandle {
    _token_only: [u8; 0],
}

struct FfiGlCanvasImageHostEntry {
    capability: usize,
    host: flight_host_canvas_gl::GlCanvasImageHost,
}

struct FfiGlCanvasImageHostRegistry {
    capabilities: std::collections::BTreeMap<usize, flight_sdk::HostImageCapability>,
    hosts: std::collections::BTreeMap<usize, FfiGlCanvasImageHostEntry>,
}

static FFI_GL_CANVAS_IMAGE_HOSTS: std::sync::Mutex<FfiGlCanvasImageHostRegistry> =
    std::sync::Mutex::new(FfiGlCanvasImageHostRegistry {
        capabilities: std::collections::BTreeMap::new(),
        hosts: std::collections::BTreeMap::new(),
    });

// A critical section only inserts, removes or reads plain values and clones, so a lock poisoned by a
// contained panic still guards a consistent registry and is recovered.
fn ffi_gl_canvas_image_hosts() -> std::sync::MutexGuard<'static, FfiGlCanvasImageHostRegistry>
{
    return FFI_GL_CANVAS_IMAGE_HOSTS
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
}

fn ffi_resolve_gl_canvas_image_lent_capability(
    handle: *const flight_sdk::HostImageCapability,
) -> Option<flight_sdk::HostImageCapability> {
    let token = handle.addr();
    if !ffi_is_registry_token(token, FFI_GL_CANVAS_IMAGE_CAPABILITY_TOKEN_TAG) {
        return None;
    }
    return ffi_gl_canvas_image_hosts()
        .capabilities
        .get(&token)
        .cloned();
}

#[doc = "flight-ffi section|FLIGHT_HOST_CANVAS_GL"]
#[doc = "flight-ffi contract|Creates a GL canvas image host and returns an owned opaque host; release it with flight_destroy_gl_canvas_image_host. canvas is a native canvas host's lent capability (flight_get_native_canvas_host_capability) and images is a WGPU image host's lent capability (flight_get_wgpu_image_host_capability). The host's own lent capability (flight_get_gl_canvas_image_host_capability) makes bitmap and URL images through images, and makes an image of any surface canvas created as a live GL external image of that surface: a GL renderer drawing rich text or a canvas-rasterized shape uploads the surface's current pixels on its context thread. Bitmap images from images are WGPU sources, which a GL renderer does not upload. Both capabilities are cloned; the caller keeps its handles and their owners. Returns NULL for a NULL, destroyed, unknown or foreign capability, a contained panic, or an exhausted handle sequence."]
#[doc = "flight-ffi ownership|owned-return|flight_destroy_gl_canvas_image_host|FfiGlCanvasImageHostHandle"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_create_gl_canvas_image_host(
    canvas: *const std::ffi::c_void,
    images: *const std::ffi::c_void,
) -> *mut FfiGlCanvasImageHostHandle {
    let (Some(canvas), Some(images)) = (
        ffi_resolve_native_canvas_lent_capability(canvas.cast()),
        ffi_resolve_wgpu_image_lent_capability(images.cast()),
    ) else {
        return std::ptr::null_mut();
    };
    let Ok(host) = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        flight_host_canvas_gl::create_gl_canvas_image_host(&canvas, &images)
    })) else {
        return std::ptr::null_mut();
    };
    let capability = flight_host_canvas_gl::get_gl_canvas_image_host_capability(&host).clone();
    let (Some(token), Some(lent)) = (
        ffi_mint_registry_token(FFI_GL_CANVAS_IMAGE_HOST_TOKEN_TAG),
        ffi_mint_registry_token(FFI_GL_CANVAS_IMAGE_CAPABILITY_TOKEN_TAG),
    ) else {
        flight_host_canvas_gl::destroy_gl_canvas_image_host(&host);
        return std::ptr::null_mut();
    };
    let mut registry = ffi_gl_canvas_image_hosts();
    registry.capabilities.insert(lent, capability);
    registry.hosts.insert(
        token,
        FfiGlCanvasImageHostEntry {
            capability: lent,
            host,
        },
    );
    return std::ptr::without_provenance_mut(token);
}

#[doc = "flight-ffi section|FLIGHT_HOST_CANVAS_GL"]
#[doc = "flight-ffi contract|Destroys a GL canvas image host: its lent capability stops resolving, then every callback a state or options already cloned fails closed. Images it already issued keep reading their surfaces. NULL, an already destroyed, unknown or foreign handle is ignored."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_destroy_gl_canvas_image_host(
    host: *mut FfiGlCanvasImageHostHandle,
) {
    let token = host.addr();
    if !ffi_is_registry_token(token, FFI_GL_CANVAS_IMAGE_HOST_TOKEN_TAG) {
        return;
    }
    let entry = {
        let mut registry = ffi_gl_canvas_image_hosts();
        let Some(entry) = registry.hosts.remove(&token) else {
            return;
        };
        registry.capabilities.remove(&entry.capability);
        entry
    };
    flight_host_canvas_gl::destroy_gl_canvas_image_host(&entry.host);
}

#[doc = "flight-ffi section|FLIGHT_HOST_CANVAS_GL"]
#[doc = "flight-ffi contract|Lends the host's image capability for flight_set_gl_render_state_options_canvas_image_host and the other image consumers. Returns NULL for a destroyed, unknown or foreign host."]
#[doc = "flight-ffi ownership|borrowed|the host is not destroyed; flight_destroy_gl_canvas_image_host retires it"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_get_gl_canvas_image_host_capability(
    host: *mut FfiGlCanvasImageHostHandle,
) -> *const flight_sdk::HostImageCapability {
    let token = host.addr();
    if !ffi_is_registry_token(token, FFI_GL_CANVAS_IMAGE_HOST_TOKEN_TAG) {
        return std::ptr::null();
    }
    return ffi_gl_canvas_image_hosts()
        .hosts
        .get(&token)
        .map_or(std::ptr::null(), |entry| {
            std::ptr::without_provenance(entry.capability)
        });
}

#[doc = "flight-ffi section|FLIGHT_HOST_CANVAS_GL"]
#[doc = "flight-ffi contract|Whether host was destroyed: true for a destroyed, unknown or foreign handle, false for a live host."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_is_gl_canvas_image_host_destroyed(
    host: *mut FfiGlCanvasImageHostHandle,
) -> bool {
    let token = host.addr();
    if !ffi_is_registry_token(token, FFI_GL_CANVAS_IMAGE_HOST_TOKEN_TAG) {
        return true;
    }
    return ffi_gl_canvas_image_hosts()
        .hosts
        .get(&token)
        .is_none_or(|entry| {
            flight_host_canvas_gl::is_gl_canvas_image_host_destroyed(&entry.host)
        });
}

#[doc = "flight-ffi section|FLIGHT_HOST_CANVAS_GL"]
#[doc = "flight-ffi contract|Sets the canvas host and image host a GL render state created from these options draws offscreen canvas content through, and returns true: canvas is a native canvas host's lent capability, images a GL canvas image host's lent capability (flight_get_gl_canvas_image_host_capability). Rich text and canvas-rasterized shapes then draw into canvas surfaces and upload through images. The options keep their own clones and the caller keeps its handles. Returns false without writing for NULL options or a NULL, destroyed, unknown or foreign capability."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_set_gl_render_state_options_canvas_image_host(
    options: *mut flight_sdk::GlRenderStateOptions,
    canvas: *const std::ffi::c_void,
    images: *const flight_sdk::HostImageCapability,
) -> bool {
    if options.is_null() {
        return false;
    }
    let (Some(canvas), Some(images)) = (
        ffi_resolve_native_canvas_lent_capability(canvas.cast()),
        ffi_resolve_gl_canvas_image_lent_capability(images),
    ) else {
        return false;
    };
    let options = unsafe { &mut *options };
    options.canvas_host = Some(canvas);
    options.image_host = Some(images);
    return true;
}

#[doc = "flight-ffi section|FLIGHT_HOST_CANVAS_GL"]
#[doc = "flight-ffi contract|Registers the standard canvas shape commands (beginFill, beginGradientFill, cubicCurveTo, drawCircle, drawEllipse, drawPath, drawRectangle, drawRoundedRectangle, endFill, lineGradientStyle, lineStyle, lineTo, moveTo and quadraticCurveTo) on a GL render state, replacing any registered under the same keys, so the shape rasterizer from flight_create_gl_canvas_shape_rasterizer replays every command a shape records. The state is a handle the SDL GL host lent: a NULL, forged, stale, other-thread or destroyed handle, or one whose host's GL context is not current, is ignored."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_register_standard_gl_canvas_shape_commands(
    state: *mut flight_sdk::GlRenderState,
) {
    if state.is_null() {
        return;
    }
    let Some(state) = ffi_resolve_sdl_gl_render_state(state) else {
        return;
    };
    flight_sdk::register_canvas_shape_commands::<flight_sdk::GlRenderState>(
        unsafe { &mut *state },
        &flight_sdk::create_canvas_shape_commands(),
    );
}
