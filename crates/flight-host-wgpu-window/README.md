# flight-host-wgpu-window

Use this host when an application already owns its window and event loop. Pass a
`wgpu::SurfaceTargetUnsafe::RawHandle`, positive physical dimensions and a power
preference to `create_wgpu_window_host`. Keep the native objects alive on the
creating thread. The host selects a compatible adapter, creates a device and
provides Flight's wgpu, surface resize and screen render target capabilities.

Call `poll_wgpu_window_host` from the application loop to advance device-loss
tasks. Resize the backing store through the resize capability after a native
resize. Finish and submit frames before resizing or dropping the host.

Call `suspend_wgpu_window_host_surface` before releasing a window. An outstanding
frame prevents suspension. After success, bind a compatible replacement with
`rebind_wgpu_window_host_surface`. The same device, surface identity and cached
render target survive. A failed rebind leaves the host suspended for another try.

The Linux integration test uses two caller-managed X11 windows. Run it with
`xvfb-run -a cargo test --locked -p flight-host-wgpu-window` on a machine with
a working wgpu backend.
