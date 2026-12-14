//! Test-only host producers for strict C: WGPU carriers on the noop backend and a real native
//! raster Canvas host. Production C receives these values from its embedding; this module is built
//! only with `stand-in-wgpu-host` and is never part of the default library or generated header.

// flight-lint: allow-file(f64) stand-in host: target sizes and shape coordinates are the SDK's f64 lanes

use std::future::Future;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, RwLock};
use std::task::{Context, Poll, Waker};

use flight_sdk::render_wgpu::contract::{
    WgpuRenderTarget, begin_wgpu_render_pass, create_wgpu_native_device, create_wgpu_render_state,
    create_wgpu_texture_render_target, end_wgpu_render_pass, get_wgpu_render_state_runtime,
};

use crate::FlightNode;

/// Creates the real raster Canvas host used to prove the native-handle constructor from strict C.
/// This is a test-only producer and is never part of the default library or generated header.
#[unsafe(no_mangle)]
pub(crate) extern "C" fn flight_stand_in_create_native_canvas_host()
-> *mut flight_host_canvas::NativeCanvasHost {
    return Box::into_raw(Box::new(flight_host_canvas::create_native_canvas_host(
        None,
    )));
}

/// Borrows a real host's Canvas capability. The host must outlive the returned pointer.
#[unsafe(no_mangle)]
pub(crate) unsafe extern "C" fn flight_stand_in_get_native_canvas_host_capability(
    host: *const flight_host_canvas::NativeCanvasHost,
) -> *const flight_sdk::HostCanvasCapability {
    if host.is_null() {
        return std::ptr::null();
    }
    return flight_host_canvas::get_native_canvas_host_capability(unsafe { &*host });
}

/// Creates a real host-owned raster surface. Release the returned handle with
/// `flight_free_canvas_surface_ref` after destroying its drawable through this host.
#[unsafe(no_mangle)]
pub(crate) unsafe extern "C" fn flight_stand_in_create_native_canvas_surface(
    host: *const flight_host_canvas::NativeCanvasHost,
    width: f64,
    height: f64,
) -> *mut flight_sdk::Ref<flight_sdk::CanvasSurface> {
    if host.is_null() {
        return std::ptr::null_mut();
    }
    let capability = flight_host_canvas::get_native_canvas_host_capability(unsafe { &*host });
    let Some(surface) = (capability.create_surface)(width, height) else {
        return std::ptr::null_mut();
    };
    return Box::into_raw(Box::new(surface));
}

/// Copies the pixels and extent of a live real raster surface. A foreign or destroyed surface, a
/// short output buffer or any NULL argument returns false without copying.
#[unsafe(no_mangle)]
pub(crate) unsafe extern "C" fn flight_stand_in_read_native_canvas_surface_pixels(
    host: *const flight_host_canvas::NativeCanvasHost,
    surface: *const flight_sdk::Ref<flight_sdk::CanvasSurface>,
    out: *mut u8,
    capacity: usize,
    width: *mut u32,
    height: *mut u32,
) -> bool {
    if host.is_null() || surface.is_null() || out.is_null() || width.is_null() || height.is_null() {
        return false;
    }
    let erased: flight_sdk::SurfaceRef = unsafe { &*surface }.clone();
    let mut pixels = Vec::new();
    let Some((surface_width, surface_height)) =
        flight_host_canvas::read_native_canvas_surface_pixels(
            &mut pixels,
            unsafe { &*host },
            &erased,
        )
    else {
        return false;
    };
    if capacity < pixels.len() {
        return false;
    }
    unsafe {
        std::ptr::copy_nonoverlapping(pixels.as_ptr(), out, pixels.len());
        *width = surface_width;
        *height = surface_height;
    }
    return true;
}

/// Destroys the host-owned drawable behind a real raster surface. The caller still owns the
/// surface handle and releases it separately with `flight_free_canvas_surface_ref`.
#[unsafe(no_mangle)]
pub(crate) unsafe extern "C" fn flight_stand_in_destroy_native_canvas_surface(
    host: *const flight_host_canvas::NativeCanvasHost,
    surface: *const flight_sdk::Ref<flight_sdk::CanvasSurface>,
) -> bool {
    if host.is_null() || surface.is_null() {
        return false;
    }
    let capability = flight_host_canvas::get_native_canvas_host_capability(unsafe { &*host });
    (capability.destroy_surface)(unsafe { &*surface });
    return true;
}

/// Releases a real test-only raster host; NULL is a no-op.
#[unsafe(no_mangle)]
pub(crate) unsafe extern "C" fn flight_stand_in_destroy_native_canvas_host(
    host: *mut flight_host_canvas::NativeCanvasHost,
) {
    if !host.is_null() {
        drop(unsafe { Box::from_raw(host) });
    }
}

struct StandInCanvasHost {
    capability: flight_sdk::HostCanvasCapability,
    live: Arc<AtomicBool>,
    destroyed: Arc<AtomicUsize>,
}

std::thread_local! {
    static STAND_IN_CANVAS_HOSTS: std::cell::RefCell<std::collections::BTreeMap<usize, Box<StandInCanvasHost>>> = const { std::cell::RefCell::new(std::collections::BTreeMap::new()) };
}

/// Issues a creator-thread canvas capability for the strict-C CanvasHostSurfaces proof. This is a
/// test-only stand-in, never part of the default library or generated header.
#[unsafe(no_mangle)]
pub(crate) extern "C" fn flight_stand_in_create_canvas_host_capability()
-> *const flight_sdk::HostCanvasCapability {
    let creator = std::thread::current().id();
    let live = Arc::new(AtomicBool::new(true));
    let destroyed = Arc::new(AtomicUsize::new(0));
    let create_live = live.clone();
    let destroy_live = live.clone();
    let destroy_count = destroyed.clone();
    let capability = flight_sdk::HostCanvasCapability {
        provider: Arc::new("flight-ffi-stand-in-canvas-host"),
        acquire: Arc::new(|_, _| None),
        create: Arc::new(|_, _, _, _| None),
        create_surface: Arc::new(move |width, height| {
            if std::thread::current().id() != creator
                || !create_live.load(Ordering::SeqCst)
                || !width.is_finite()
                || !height.is_finite()
                || width <= 0.0
                || height <= 0.0
            {
                return None;
            }
            return Some(flight_sdk::allocate_surface::<flight_sdk::CanvasSurface>(
                None,
            ));
        }),
        destroy_surface: Arc::new(move |_| {
            if std::thread::current().id() == creator && destroy_live.load(Ordering::SeqCst) {
                destroy_count.fetch_add(1, Ordering::SeqCst);
            }
        }),
        release: Arc::new(|_| {}),
        set_text_raster: None,
    };
    let host = Box::new(StandInCanvasHost {
        capability,
        live,
        destroyed,
    });
    let capability = &raw const host.capability;
    STAND_IN_CANVAS_HOSTS.with(|hosts| {
        hosts.borrow_mut().insert(capability.addr(), host);
    });
    return capability;
}

/// Invalidates and releases a stand-in canvas host on its creator thread.
#[unsafe(no_mangle)]
pub(crate) unsafe extern "C" fn flight_stand_in_destroy_canvas_host_capability(
    capability: *const flight_sdk::HostCanvasCapability,
) -> bool {
    if capability.is_null() {
        return false;
    }
    return STAND_IN_CANVAS_HOSTS.with(|hosts| {
        let Some(host) = hosts.borrow_mut().remove(&capability.addr()) else {
            return false;
        };
        host.live.store(false, Ordering::SeqCst);
        true
    });
}

/// Reads how many routed surfaces this stand-in host has destroyed.
#[unsafe(no_mangle)]
pub(crate) unsafe extern "C" fn flight_stand_in_canvas_host_destroy_count(
    capability: *const flight_sdk::HostCanvasCapability,
) -> usize {
    if capability.is_null() {
        return 0;
    }
    return STAND_IN_CANVAS_HOSTS.with(|hosts| {
        hosts
            .borrow()
            .get(&capability.addr())
            .map_or(0, |host| host.destroyed.load(Ordering::SeqCst))
    });
}

/// What a live sequence and its reference compare after each step: the pass records, the open
/// encoders and target, the encoder count, the uniform, quad-batch and shape-mesh pipeline writes
/// the draw made, and every 2D proxy's kind, visibility, alpha, frame stamps, renderer data and
/// world transform.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct FlightStandInWgpuRenderReport {
    pub pass_depth: u32,
    pub encoder_open: bool,
    pub render_pass_open: bool,
    pub target_bound: bool,
    pub encoder_serial: u64,
    pub uniform_offset: u32,
    pub quad_batch_count: u32,
    pub uniform_hash: u64,
    pub shape_mesh_pipeline_count: u32,
    pub proxy_count: u32,
    pub proxy_hash: u64,
}

pub(crate) fn create_stand_in_render_state() -> Option<flight_sdk::WgpuRenderState> {
    let mut descriptor = wgpu::InstanceDescriptor::new_without_display_handle();
    descriptor.backends = wgpu::Backends::NOOP;
    descriptor.backend_options.noop.enable = true;
    let instance = wgpu::Instance::new(descriptor);
    let adapter =
        block_on(instance.request_adapter(&wgpu::RequestAdapterOptions::default())).ok()?;
    let (device, queue) =
        block_on(adapter.request_device(&wgpu::DeviceDescriptor::default())).ok()?;
    let spawn = flight_sdk::HostSpawnCapability {
        provider: Arc::new("flight-ffi-stand-in-wgpu-host"),
        spawn: Arc::new(|_future| {}),
    };
    let device = flight_sdk::WgpuDevice {
        provider: Arc::new("flight-ffi-stand-in-wgpu-host"),
        handle: Arc::new(create_wgpu_native_device(device, queue, spawn)),
    };
    return Some(create_wgpu_render_state(&device, None));
}

fn create_stand_in_texture_target(
    state: &flight_sdk::WgpuRenderState,
    width: f64,
    height: f64,
) -> WgpuRenderTarget {
    return WgpuRenderTarget::Texture(Arc::new(RwLock::new(create_wgpu_texture_render_target(
        state, width, height, None, None, None,
    ))));
}

fn block_on<F: Future>(future: F) -> F::Output {
    let mut future = Box::pin(future);
    let mut context = Context::from_waker(Waker::noop());
    loop {
        if let Poll::Ready(value) = future.as_mut().poll(&mut context) {
            return value;
        }
        std::thread::yield_now();
    }
}

/// Creates a shape node holding one solid `color` rectangle, so a C scene has content the 2D
/// renderer draws: shape commands are generic over the node type and have no C lowering. Release
/// it with `flight_free_node`.
#[unsafe(no_mangle)]
pub(crate) extern "C" fn flight_stand_in_create_solid_shape(
    color: u32,
    x: f64,
    y: f64,
    width: f64,
    height: f64,
) -> *mut FlightNode {
    let shape = flight_sdk::create_shape();
    let bounds_state = shape.read().unwrap().data.bounds_state.clone();
    flight_sdk::register_default_shape_bounds_commands(&bounds_state);
    flight_sdk::append_shape_begin_fill(&shape, color, None);
    flight_sdk::append_shape_rectangle(&shape, x, y, width, height);
    flight_sdk::append_shape_end_fill(&shape);
    return Box::into_raw(Box::new(crate::ffi_node_from_concrete_2d(shape)));
}

/// Creates an unregistered render state on wgpu's noop backend. Release it with
/// `flight_stand_in_destroy_wgpu_render_state`; returns NULL when no noop device is available.
#[unsafe(no_mangle)]
pub(crate) extern "C" fn flight_stand_in_create_wgpu_render_state()
-> *mut flight_sdk::WgpuRenderState {
    let Some(state) = create_stand_in_render_state() else {
        return std::ptr::null_mut();
    };
    return Box::into_raw(Box::new(state));
}

/// Creates a `width` by `height` texture target on `state`'s device. Release it with
/// `flight_stand_in_destroy_wgpu_render_target`; a NULL state returns NULL.
#[unsafe(no_mangle)]
pub(crate) unsafe extern "C" fn flight_stand_in_create_wgpu_texture_target(
    state: *const flight_sdk::WgpuRenderState,
    width: f64,
    height: f64,
) -> *mut WgpuRenderTarget {
    if state.is_null() {
        return std::ptr::null_mut();
    }
    let target = create_stand_in_texture_target(unsafe { &*state }, width, height);
    return Box::into_raw(Box::new(target));
}

/// Creates a bare texture target for `state` at `width` x `height`, released by the generated
/// `flight_free_wgpu_texture_render_target`. NULL state returns NULL.
#[unsafe(no_mangle)]
pub(crate) unsafe extern "C" fn flight_stand_in_create_wgpu_texture_render_target(
    state: *const flight_sdk::WgpuRenderState,
    width: f64,
    height: f64,
) -> *mut flight_sdk::WgpuTextureRenderTarget {
    if state.is_null() {
        return std::ptr::null_mut();
    }
    let target =
        create_wgpu_texture_render_target(unsafe { &*state }, width, height, None, None, None);
    return Box::into_raw(Box::new(target));
}

/// Releases a state from `flight_stand_in_create_wgpu_render_state`; NULL is a no-op.
#[unsafe(no_mangle)]
pub(crate) unsafe extern "C" fn flight_stand_in_destroy_wgpu_render_state(
    state: *mut flight_sdk::WgpuRenderState,
) {
    if !state.is_null() {
        drop(unsafe { Box::from_raw(state) });
    }
}

/// Releases a target from `flight_stand_in_create_wgpu_texture_target`; NULL is a no-op.
#[unsafe(no_mangle)]
pub(crate) unsafe extern "C" fn flight_stand_in_destroy_wgpu_render_target(
    target: *mut WgpuRenderTarget,
) {
    if !target.is_null() {
        drop(unsafe { Box::from_raw(target) });
    }
}

/// Writes the report of `state` and its 2D `proxies` (from
/// `flight_create_wgpu_scene_2d_render_proxies`) to `out`. Returns false for a NULL argument.
#[unsafe(no_mangle)]
pub(crate) unsafe extern "C" fn flight_stand_in_report_wgpu_render_state(
    state: *const flight_sdk::WgpuRenderState,
    proxies: *const std::ffi::c_void,
    out: *mut FlightStandInWgpuRenderReport,
) -> bool {
    if state.is_null() || proxies.is_null() || out.is_null() {
        return false;
    }
    let proxies = unsafe { &*proxies.cast::<WgpuProxies>() };
    unsafe { *out = get_stand_in_report(&*state, proxies) };
    return true;
}

/// Runs the reference sequence natively on a fresh stand-in state for `source`: prepare, begin
/// loading every aspect, draw the 2D scene, end. Writes the report after begin, after the draw and after end to
/// `reports[0..3]`. Returns false for a NULL argument or when no noop device is available.
#[unsafe(no_mangle)]
pub(crate) unsafe extern "C" fn flight_stand_in_run_wgpu_reference_sequence(
    source: *const FlightNode,
    width: f64,
    height: f64,
    reports: *mut FlightStandInWgpuRenderReport,
) -> bool {
    if source.is_null() || reports.is_null() {
        return false;
    }
    let source = unsafe { &*source }.node.clone();
    let Some(mut state) = create_stand_in_render_state() else {
        return false;
    };
    flight_sdk::register_wgpu_standard_material(&mut state);
    flight_sdk::register_standard_wgpu_texture_resolvers(&mut state);
    flight_sdk::register_wgpu_scene2d_render_preset(&mut state);
    let target = create_stand_in_texture_target(&state, width, height);
    let mut proxies = WgpuProxies::default();
    flight_sdk::prepare_scene_2d_render(&mut state, &mut proxies, &source);
    let mut pass = begin_wgpu_render_pass(&mut state, &target, None);
    unsafe { *reports = get_stand_in_report(pass.state, &proxies) };
    flight_sdk::render_wgpu_scene2d(&mut pass, &mut proxies, &source, None);
    unsafe { *reports.add(1) = get_stand_in_report(pass.state, &proxies) };
    end_wgpu_render_pass(pass);
    flight_sdk::submit_wgpu_frame(&mut state);
    unsafe { *reports.add(2) = get_stand_in_report(&state, &proxies) };
    flight_sdk::destroy_render_state(&mut state, &mut proxies);
    return true;
}

fn get_stand_in_report(
    state: &flight_sdk::WgpuRenderState,
    proxies: &WgpuProxies,
) -> FlightStandInWgpuRenderReport {
    let runtime = get_wgpu_render_state_runtime(state);
    let mut uniform_hash = FNV_OFFSET;
    for value in &runtime.uniform_data {
        uniform_hash = hash_stand_in_bytes(uniform_hash, &value.to_bits().to_le_bytes());
    }
    let mut proxy_count = 0;
    let mut proxy_hash = FNV_OFFSET;
    for proxy in proxies.entries.iter().flatten() {
        proxy_count += 1;
        let transform = &proxy.transform_2d;
        proxy_hash = hash_stand_in_bytes(proxy_hash, proxy.proxy.kind.as_bytes());
        for value in [
            transform.a,
            transform.b,
            transform.c,
            transform.d,
            transform.tx,
            transform.ty,
        ] {
            proxy_hash = hash_stand_in_bytes(proxy_hash, &value.to_bits().to_le_bytes());
        }
        proxy_hash = hash_stand_in_bytes(proxy_hash, &proxy.proxy.alpha.to_bits().to_le_bytes());
        proxy_hash = hash_stand_in_bytes(
            proxy_hash,
            &[
                u8::from(proxy.proxy.visible),
                u8::from(proxy.proxy.renderer_data.is_some()),
                u8::from(proxy.traverse_children),
            ],
        );
        for stamp in [
            proxy.proxy.transform_frame_id,
            proxy.proxy.appearance_frame_id,
        ] {
            proxy_hash = hash_stand_in_bytes(proxy_hash, &stamp.to_le_bytes());
        }
    }
    return FlightStandInWgpuRenderReport {
        pass_depth: runtime.pass_stack.len() as u32,
        encoder_open: runtime.command_encoder.is_some(),
        render_pass_open: runtime.render_pass.is_some(),
        target_bound: runtime.current_render_target.is_some(),
        encoder_serial: runtime.command_encoder_serial,
        uniform_offset: runtime.uniform_offset,
        quad_batch_count: runtime.quad_batch_writer_count,
        uniform_hash,
        shape_mesh_pipeline_count: runtime
            .shape_mesh_pipelines
            .as_ref()
            .map_or(0, |pipelines| pipelines.len() as u32),
        proxy_count,
        proxy_hash,
    };
}

// FNV-1a over `bytes`, continuing from `hash`, so equal values compare equal byte for byte.
fn hash_stand_in_bytes(hash: u64, bytes: &[u8]) -> u64 {
    let mut hash = hash;
    for byte in bytes {
        hash = (hash ^ u64::from(*byte)).wrapping_mul(0x0100_0000_01b3);
    }
    return hash;
}

const FNV_OFFSET: u64 = 0xcbf2_9ce4_8422_2325;

type WgpuProxies = flight_sdk::RenderProxies2D<flight_sdk::WgpuRenderState>;
