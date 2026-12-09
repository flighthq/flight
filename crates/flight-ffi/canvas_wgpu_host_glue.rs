// This file is included in the feature's generated host section.
// The registry of live WGPU canvas image hosts and of the image capability each one lends to C. A
// host handle and a lent capability handle are registry tokens (registry_tokens.rs), never
// dereferenced: a consumer resolves a capability handle to a clone of the capability for the length
// of the call. Destroying a host removes both handles before failing its callbacks closed, so a
// handle used afterwards, or one forged, stale or of another family, resolves to nothing. Images
// the host already issued keep reading their surfaces. Calls may come from any thread: one registry
// lock serializes them.
pub struct FfiWgpuCanvasImageHostHandle {
    _token_only: [u8; 0],
}

struct FfiWgpuCanvasImageHostEntry {
    capability: usize,
    host: flight_host_canvas_wgpu::WgpuCanvasImageHost,
}

struct FfiWgpuCanvasImageHostRegistry {
    capabilities: std::collections::BTreeMap<usize, flight_sdk::HostImageCapability>,
    hosts: std::collections::BTreeMap<usize, FfiWgpuCanvasImageHostEntry>,
}

static FFI_WGPU_CANVAS_IMAGE_HOSTS: std::sync::Mutex<FfiWgpuCanvasImageHostRegistry> =
    std::sync::Mutex::new(FfiWgpuCanvasImageHostRegistry {
        capabilities: std::collections::BTreeMap::new(),
        hosts: std::collections::BTreeMap::new(),
    });

// A critical section only inserts, removes or reads plain values and clones, so a lock poisoned by a
// contained panic still guards a consistent registry and is recovered.
fn ffi_wgpu_canvas_image_hosts() -> std::sync::MutexGuard<'static, FfiWgpuCanvasImageHostRegistry>
{
    return FFI_WGPU_CANVAS_IMAGE_HOSTS
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
}

fn ffi_resolve_wgpu_canvas_image_lent_capability(
    handle: *const flight_sdk::HostImageCapability,
) -> Option<flight_sdk::HostImageCapability> {
    let token = handle.addr();
    if !ffi_is_registry_token(token, FFI_WGPU_CANVAS_IMAGE_CAPABILITY_TOKEN_TAG) {
        return None;
    }
    return ffi_wgpu_canvas_image_hosts()
        .capabilities
        .get(&token)
        .cloned();
}

#[doc = "flight-ffi section|FLIGHT_HOST_CANVAS_WGPU"]
#[doc = "flight-ffi contract|Creates a WGPU canvas image host and returns an owned opaque host; release it with flight_destroy_wgpu_canvas_image_host. canvas is a native canvas host's lent capability (flight_get_native_canvas_host_capability) and images is a WGPU image host's lent capability (flight_get_wgpu_image_host_capability). The host's own lent capability (flight_get_wgpu_canvas_image_host_capability) makes bitmap and URL images through images, and makes an image of any surface canvas created as a live WGPU external image of that surface: a renderer drawing rich text or a canvas-rasterized shape uploads the surface's current pixels. Both capabilities are cloned; the caller keeps its handles and their owners. Returns NULL for a NULL, destroyed, unknown or foreign capability, a contained panic, or an exhausted handle sequence."]
#[doc = "flight-ffi ownership|owned-return|flight_destroy_wgpu_canvas_image_host|FfiWgpuCanvasImageHostHandle"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_create_wgpu_canvas_image_host(
    canvas: *const std::ffi::c_void,
    images: *const std::ffi::c_void,
) -> *mut FfiWgpuCanvasImageHostHandle {
    let (Some(canvas), Some(images)) = (
        ffi_resolve_native_canvas_lent_capability(canvas.cast()),
        ffi_resolve_wgpu_image_lent_capability(images.cast()),
    ) else {
        return std::ptr::null_mut();
    };
    let Ok(host) = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        flight_host_canvas_wgpu::create_wgpu_canvas_image_host(&canvas, &images)
    })) else {
        return std::ptr::null_mut();
    };
    let capability = flight_host_canvas_wgpu::get_wgpu_canvas_image_host_capability(&host).clone();
    let (Some(token), Some(lent)) = (
        ffi_mint_registry_token(FFI_WGPU_CANVAS_IMAGE_HOST_TOKEN_TAG),
        ffi_mint_registry_token(FFI_WGPU_CANVAS_IMAGE_CAPABILITY_TOKEN_TAG),
    ) else {
        flight_host_canvas_wgpu::destroy_wgpu_canvas_image_host(&host);
        return std::ptr::null_mut();
    };
    let mut registry = ffi_wgpu_canvas_image_hosts();
    registry.capabilities.insert(lent, capability);
    registry.hosts.insert(
        token,
        FfiWgpuCanvasImageHostEntry {
            capability: lent,
            host,
        },
    );
    return std::ptr::without_provenance_mut(token);
}

#[doc = "flight-ffi section|FLIGHT_HOST_CANVAS_WGPU"]
#[doc = "flight-ffi contract|Destroys a WGPU canvas image host: its lent capability stops resolving, then every callback a state or options already cloned fails closed. Images it already issued keep reading their surfaces. NULL, an already destroyed, unknown or foreign handle is ignored."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_destroy_wgpu_canvas_image_host(
    host: *mut FfiWgpuCanvasImageHostHandle,
) {
    let token = host.addr();
    if !ffi_is_registry_token(token, FFI_WGPU_CANVAS_IMAGE_HOST_TOKEN_TAG) {
        return;
    }
    let entry = {
        let mut registry = ffi_wgpu_canvas_image_hosts();
        let Some(entry) = registry.hosts.remove(&token) else {
            return;
        };
        registry.capabilities.remove(&entry.capability);
        entry
    };
    flight_host_canvas_wgpu::destroy_wgpu_canvas_image_host(&entry.host);
}

#[doc = "flight-ffi section|FLIGHT_HOST_CANVAS_WGPU"]
#[doc = "flight-ffi contract|Lends the host's image capability for flight_set_wgpu_render_state_options_canvas_image_host and the other image consumers. Returns NULL for a destroyed, unknown or foreign host."]
#[doc = "flight-ffi ownership|borrowed|the host is not destroyed; flight_destroy_wgpu_canvas_image_host retires it"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_get_wgpu_canvas_image_host_capability(
    host: *mut FfiWgpuCanvasImageHostHandle,
) -> *const flight_sdk::HostImageCapability {
    let token = host.addr();
    if !ffi_is_registry_token(token, FFI_WGPU_CANVAS_IMAGE_HOST_TOKEN_TAG) {
        return std::ptr::null();
    }
    return ffi_wgpu_canvas_image_hosts()
        .hosts
        .get(&token)
        .map_or(std::ptr::null(), |entry| {
            std::ptr::without_provenance(entry.capability)
        });
}

#[doc = "flight-ffi section|FLIGHT_HOST_CANVAS_WGPU"]
#[doc = "flight-ffi contract|Whether host was destroyed: true for a destroyed, unknown or foreign handle, false for a live host."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_is_wgpu_canvas_image_host_destroyed(
    host: *mut FfiWgpuCanvasImageHostHandle,
) -> bool {
    let token = host.addr();
    if !ffi_is_registry_token(token, FFI_WGPU_CANVAS_IMAGE_HOST_TOKEN_TAG) {
        return true;
    }
    return ffi_wgpu_canvas_image_hosts()
        .hosts
        .get(&token)
        .is_none_or(|entry| {
            flight_host_canvas_wgpu::is_wgpu_canvas_image_host_destroyed(&entry.host)
        });
}

#[doc = "flight-ffi section|FLIGHT_HOST_CANVAS_WGPU"]
#[doc = "flight-ffi contract|Sets the canvas host and image host a WGPU render state created from these options draws offscreen canvas content through, and returns true: canvas is a native canvas host's lent capability, images a WGPU canvas image host's lent capability (flight_get_wgpu_canvas_image_host_capability). Rich text and canvas-rasterized shapes then draw into canvas surfaces and upload through images. The options keep their own clones and the caller keeps its handles. Returns false without writing for NULL options or a NULL, destroyed, unknown or foreign capability."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_set_wgpu_render_state_options_canvas_image_host(
    options: *mut flight_sdk::WgpuRenderStateOptions,
    canvas: *const std::ffi::c_void,
    images: *const flight_sdk::HostImageCapability,
) -> bool {
    if options.is_null() {
        return false;
    }
    let (Some(canvas), Some(images)) = (
        ffi_resolve_native_canvas_lent_capability(canvas.cast()),
        ffi_resolve_wgpu_canvas_image_lent_capability(images),
    ) else {
        return false;
    };
    let options = unsafe { &mut *options };
    options.canvas_host = Some(canvas);
    options.image_host = Some(images);
    return true;
}
