#![cfg(target_os = "linux")]

use std::sync::Arc;

use flight_host_wgpu_window::*;
use flight_render_wgpu::{
    WgpuCanvasContext, WgpuDeviceLostReason, WgpuNativeDevice, get_wgpu_native_device_lost,
};
use futures::FutureExt;
use winit::event_loop::EventLoop;
use winit::platform::x11::EventLoopBuilderExtX11;
use winit::raw_window_handle::{HasDisplayHandle, HasWindowHandle};
use winit::window::Window;

fn target(window: &Window) -> wgpu::SurfaceTargetUnsafe {
    return wgpu::SurfaceTargetUnsafe::RawHandle {
        raw_display_handle: Some(window.display_handle().unwrap().as_raw()),
        raw_window_handle: window.window_handle().unwrap().as_raw(),
    };
}

#[test]
#[allow(deprecated)] // The test owns both windows before it creates the presentation host.
fn presents_and_rebinds_without_replacing_the_device() {
    if std::env::var_os("DISPLAY").is_none() {
        eprintln!("requires an X11 display");
        return;
    }
    let mut builder = EventLoop::builder();
    builder.with_x11().with_any_thread(true);
    let events = builder.build().unwrap();
    let window = |size: u32| {
        events
            .create_window(
                Window::default_attributes()
                    .with_inner_size(winit::dpi::PhysicalSize::new(size, size)),
            )
            .unwrap()
    };
    let first = window(96);
    let second = window(128);
    // SAFETY: both native windows outlive their respective surface bindings on this thread.
    let host = unsafe {
        create_wgpu_window_host(target(&first), 96, 96, wgpu::PowerPreference::default())
    }
    .unwrap();
    let capability = get_wgpu_window_host_capability(&host).clone();
    let surface = get_wgpu_window_host_surface(&host);
    let device = get_wgpu_window_host_device(&host);
    let screen = get_wgpu_window_host_render_target(&host).unwrap();
    let acquisition =
        futures::executor::block_on((capability.acquire)(surface, &Default::default())).unwrap();
    assert!(Arc::ptr_eq(&device.handle, &acquisition.device.handle));
    let canvas = acquisition
        .context
        .handle
        .downcast_ref::<Arc<dyn WgpuCanvasContext>>()
        .unwrap();
    let native = device.handle.downcast_ref::<WgpuNativeDevice>().unwrap();
    let present = || {
        let frame = canvas.get_current_texture().unwrap();
        assert!(has_wgpu_window_host_frame(&host));
        assert!(!suspend_wgpu_window_host_surface(&host));
        let view = frame.texture.create_view(&Default::default());
        let mut encoder = native.device.create_command_encoder(&Default::default());
        drop(encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: None,
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: &view,
                depth_slice: None,
                resolve_target: None,
                ops: wgpu::Operations {
                    load: wgpu::LoadOp::Clear(wgpu::Color::BLACK),
                    store: wgpu::StoreOp::Store,
                },
            })],
            depth_stencil_attachment: None,
            timestamp_writes: None,
            occlusion_query_set: None,
            multiview_mask: None,
        }));
        native.queue.submit([encoder.finish()]);
        canvas.present(native, frame);
        assert!(!has_wgpu_window_host_frame(&host));
        assert!(poll_wgpu_window_host(&host));
    };
    present();
    let resize = get_wgpu_window_host_surface_resize_capability(&host);
    (resize.resize)(surface, 80.0, 72.0);
    assert_eq!((acquisition.surface.width)(), 80.0);
    assert_eq!((acquisition.surface.height)(), 72.0);
    assert!(suspend_wgpu_window_host_surface(&host));
    assert!(suspend_wgpu_window_host_surface(&host));
    assert!(canvas.get_current_texture().is_err());
    drop(first);
    // SAFETY: second outlives the host and all acquired frames.
    unsafe {
        assert!(!rebind_wgpu_window_host_surface(
            &host,
            target(&second),
            0,
            128
        ));
        assert!(rebind_wgpu_window_host_surface(
            &host,
            target(&second),
            128,
            128
        ));
    }
    assert_eq!((acquisition.surface.width)(), 128.0);
    assert!(std::ptr::eq(
        screen,
        get_wgpu_window_host_render_target(&host).unwrap()
    ));
    assert!(Arc::ptr_eq(
        &acquisition.device.handle,
        &get_wgpu_window_host_device(&host).handle
    ));
    present();
    assert!(suspend_wgpu_window_host_surface(&host));
    native.device.destroy();
    let _ = native.device.poll(wgpu::PollType::wait_indefinitely());
    assert!(poll_wgpu_window_host(&host));
    let loss = get_wgpu_native_device_lost(native).now_or_never().unwrap();
    assert_eq!(loss.reason, WgpuDeviceLostReason::Destroyed);
    drop(host);
    assert!(!(capability.is_supported)());
}
