//! NativeActivity entry point. The APK supplies android_main and passes its AndroidApp here.
//! flight-compiler: rust-only

use super::android_capabilities::{asset_capability, keyboard_capability};
use super::*;
use flight_keyboard::HostSoftKeyboardVisibilityCapability;
use flight_net::HostNetCapability;
use std::ffi::CString;
use std::io::Read;
use winit::platform::android::EventLoopBuilderExtAndroid;
pub use winit::platform::android::activity::AndroidApp;

/// APK-local asset requests and soft input requests for the lifetime of the activity.
pub struct AndroidCapabilities {
    pub assets: HostNetCapability,
    pub keyboard: HostSoftKeyboardVisibilityCapability,
}

struct Activity<F> {
    app: AndroidApp,
    options: WinitHostOptions,
    start: Option<F>,
    host: Option<WinitHost>,
    error: Option<WinitHostFailure>,
}

fn capabilities(app: AndroidApp, state: &Arc<ProviderState>) -> AndroidCapabilities {
    let weak = Arc::downgrade(state);
    let keyboard_app = app.clone();
    let keyboard = keyboard_capability(move |show| {
        let Some(state) = weak.upgrade() else {
            return false;
        };
        if !state.alive.load(Ordering::Acquire) || state.surface().is_none() {
            return false;
        }
        if show {
            keyboard_app.show_soft_input(false);
        } else {
            keyboard_app.hide_soft_input(false);
        }
        return true;
    });
    let weak = Arc::downgrade(state);
    let assets = asset_capability(state.provider.clone(), move |path| {
        if !weak.upgrade()?.alive.load(Ordering::Acquire) {
            return None;
        }
        let name = CString::new(path).ok()?;
        let manager = app.asset_manager();
        let mut asset = manager.open(&name)?;
        let mut bytes = Vec::new();
        asset.read_to_end(&mut bytes).ok()?;
        return Some(bytes);
    });
    return AndroidCapabilities { assets, keyboard };
}

fn restore_surface(state: &ProviderState) -> Result<(), WinitHostFailure> {
    if state.surface().is_some() {
        return Ok(());
    }
    let window = state
        .window()
        .ok_or_else(|| failure(WinitHostFailureKind::Window, "activity closed"))?;
    let size = window.inner_size();
    let surface = state
        .gpu
        ._instance
        .create_surface(window.clone())
        .map_err(|error| failure(WinitHostFailureKind::Surface, error))?;
    let caps = surface.get_capabilities(&state.gpu._adapter);
    {
        let config = state.gpu.configuration.lock().unwrap();
        if !caps.formats.contains(&config.format)
            || !caps.usages.contains(config.usage)
            || !caps.present_modes.contains(&config.present_mode)
            || !caps.alpha_modes.contains(&config.alpha_mode)
        {
            return Err(failure(
                WinitHostFailureKind::Surface,
                "incompatible replacement Android surface",
            ));
        }
    }
    *state.surface.write().unwrap() = Some(Arc::new(surface));
    state.reconfigure_surface(size.width, size.height);
    state.host_redraw_pending.store(false, Ordering::Release);
    state.set_lifecycle(AppLifecycleState::Active);
    state.request_host_redraw(&window);
    return Ok(());
}

impl<F, R> ApplicationHandler for Activity<F>
where
    F: FnOnce(&WinitHost, AndroidCapabilities) -> R,
    R: FnMut(f64) -> bool + 'static,
{
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        let result = if let Some(host) = &self.host {
            restore_surface(&host.application.state)
        } else {
            let shared = Rc::new(WinitEventLoopShared {
                created_thread: std::thread::current().id(),
                event_loop: RefCell::new(None),
                windows: RefCell::new(Vec::new()),
            });
            event_loop
                .create_window(window_attributes(&self.options))
                .map_err(|error| failure(WinitHostFailureKind::Window, error))
                .and_then(|window| create_host_for_window(&shared, &self.options, Arc::new(window)))
                .map(|mut host| {
                    let start = self.start.take().expect("first resume");
                    let services = capabilities(self.app.clone(), &host.application.state);
                    let frame = start(&host, services);
                    host.application.run_frame = Some(Box::new(frame));
                    self.host = Some(host);
                })
        };
        if let Err(error) = result {
            self.error = Some(error);
            event_loop.exit();
        }
    }

    fn suspended(&mut self, _: &ActiveEventLoop) {
        if let Some(host) = &self.host {
            let state = &host.application.state;
            drop(state.surface.write().unwrap().take());
            state.set_lifecycle(AppLifecycleState::Background);
        }
    }

    fn window_event(&mut self, event_loop: &ActiveEventLoop, id: WindowId, event: WindowEvent) {
        if let Some(host) = &mut self.host
            && host.application.state.surface().is_some()
        {
            host.application.window_event(event_loop, id, event);
        }
    }

    fn device_event(&mut self, event_loop: &ActiveEventLoop, id: DeviceId, event: DeviceEvent) {
        if let Some(host) = &mut self.host
            && host.application.state.surface().is_some()
        {
            host.application.device_event(event_loop, id, event);
        }
    }

    fn about_to_wait(&mut self, event_loop: &ActiveEventLoop) {
        if let Some(host) = &mut self.host
            && host.application.state.surface().is_some()
        {
            host.application.about_to_wait(event_loop);
        }
    }

    fn exiting(&mut self, event_loop: &ActiveEventLoop) {
        if let Some(mut host) = self.host.take() {
            host.application.exiting(event_loop);
        }
    }
}

/// Runs on the NativeActivity thread. Initialize once on the first valid native window.
/// Complete or discard each acquired frame before returning from the frame callback.
pub fn run_android_activity<F, R>(
    app: AndroidApp,
    options: WinitHostOptions,
    start: F,
) -> Result<(), WinitHostFailure>
where
    F: FnOnce(&WinitHost, AndroidCapabilities) -> R,
    R: FnMut(f64) -> bool + 'static,
{
    let event_loop = EventLoop::builder()
        .with_android_app(app.clone())
        .build()
        .map_err(|error| failure(WinitHostFailureKind::EventLoop, error))?;
    let mut activity = Activity {
        app,
        options,
        start: Some(start),
        host: None,
        error: None,
    };
    event_loop
        .run_app(&mut activity)
        .map_err(|error| failure(WinitHostFailureKind::RunLoop, error))?;
    return activity.error.map_or(Ok(()), Err);
}
