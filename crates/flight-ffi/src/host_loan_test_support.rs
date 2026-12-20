//! Test-only host loans. With a host section built in, a wrapper accepts its host-only capability
//! only as a registry token the host lent, never as a raw SDK pointer. Runtime tests that drive a
//! wrapper with a stub capability register the stub where that host would and pass its token.
//! Without the section, the wrapper reads the SDK pointer itself, so the stub's address is passed.
//! A loan lives until the test process exits, like the stub capabilities the tests leak.

pub(crate) trait HostLoanForTest: Clone + 'static {
    /// The pointer a C caller of this build would hold for `self`.
    fn lend_for_test(&self) -> *const Self;
}

// The text host's font loader loan.
fn lend_font_loading_for_test(
    capability: &flight_sdk::HostFontLoadingCapability,
) -> *const flight_sdk::HostFontLoadingCapability {
    #[cfg(feature = "host-text")]
    {
        let token = crate::ffi_mint_registry_token(crate::FFI_TEXT_LOADER_TOKEN_TAG)
            .expect("a text loader token");
        crate::ffi_text_hosts()
            .loader
            .insert(token, capability.clone());
        return std::ptr::without_provenance(token);
    }
    #[cfg(not(feature = "host-text"))]
    return std::ptr::from_ref(capability);
}

// The WGPU image host's capability loan.
fn lend_image_for_test(
    capability: &flight_sdk::HostImageCapability,
) -> *const flight_sdk::HostImageCapability {
    #[cfg(feature = "host-image-wgpu")]
    {
        let token = crate::ffi_mint_registry_token(crate::FFI_WGPU_IMAGE_CAPABILITY_TOKEN_TAG)
            .expect("an image capability token");
        crate::ffi_wgpu_image_hosts()
            .capabilities
            .insert(token, capability.clone());
        return std::ptr::without_provenance(token);
    }
    #[cfg(not(feature = "host-image-wgpu"))]
    return std::ptr::from_ref(capability);
}

// Registers `carrier` under a fresh service host entry with no live SDL host, as the services host
// lends its carriers, on this thread.
#[cfg(feature = "host-sdl-services")]
fn lend_sdl_service_for_test<T>(carrier: crate::FfiSdlServiceCarrier) -> *const T {
    let host = crate::ffi_mint_registry_token(crate::FFI_SDL_SERVICE_HOST_TOKEN_TAG)
        .expect("a service host token");
    let token = crate::ffi_mint_registry_token(crate::FFI_SDL_SERVICE_CARRIER_TOKEN_TAG)
        .expect("a service carrier token");
    crate::FFI_SDL_SERVICE_HOSTS.with(|hosts| {
        hosts.borrow_mut().insert(
            host,
            std::rc::Rc::new(crate::FfiSdlServiceEntry {
                host: std::cell::RefCell::new(None),
                carriers: vec![(token, carrier)],
            }),
        );
    });
    return std::ptr::without_provenance(token);
}

// The video host's capability loan: the WGPU video host's when built in, else the GL one's.
fn lend_video_for_test(
    capability: &flight_sdk::HostVideoCapability,
) -> *const flight_sdk::HostVideoCapability {
    #[cfg(feature = "host-video-wgpu")]
    {
        let token = crate::ffi_mint_registry_token(crate::FFI_WGPU_VIDEO_CAPABILITY_TOKEN_TAG)
            .expect("a video capability token");
        crate::ffi_wgpu_video_hosts()
            .capabilities
            .insert(token, capability.clone());
        return std::ptr::without_provenance(token);
    }
    #[cfg(all(feature = "host-video-gl", not(feature = "host-video-wgpu")))]
    {
        let token = crate::ffi_mint_registry_token(crate::FFI_GL_VIDEO_CAPABILITY_TOKEN_TAG)
            .expect("a video capability token");
        crate::ffi_gl_video_hosts()
            .capabilities
            .insert(token, capability.clone());
        return std::ptr::without_provenance(token);
    }
    #[cfg(not(any(feature = "host-video-gl", feature = "host-video-wgpu")))]
    return std::ptr::from_ref(capability);
}

impl HostLoanForTest for flight_sdk::HostFontLoadingCapability {
    fn lend_for_test(&self) -> *const Self {
        return lend_font_loading_for_test(self);
    }
}

impl HostLoanForTest for flight_sdk::HostImageCapability {
    fn lend_for_test(&self) -> *const Self {
        return lend_image_for_test(self);
    }
}

impl HostLoanForTest for flight_sdk::HostVideoCapability {
    fn lend_for_test(&self) -> *const Self {
        return lend_video_for_test(self);
    }
}

macro_rules! sdl_service_loan {
    ($capability:ident, $carrier:ident) => {
        impl HostLoanForTest for flight_sdk::$capability {
            fn lend_for_test(&self) -> *const Self {
                #[cfg(feature = "host-sdl-services")]
                return lend_sdl_service_for_test(crate::FfiSdlServiceCarrier::$carrier(
                    self.clone(),
                ));
                #[cfg(not(feature = "host-sdl-services"))]
                return std::ptr::from_ref(self);
            }
        }
    };
}

sdl_service_loan!(HostAudioDeviceCapability, AudioDevice);
sdl_service_loan!(HostAudioMixerCapability, AudioMixer);
sdl_service_loan!(HostClipboardTextCapability, ClipboardText);
sdl_service_loan!(HostFileSystemCapability, FileSystem);
sdl_service_loan!(HostPowerKeepAwakeCapability, PowerKeepAwake);
sdl_service_loan!(HostPreferencesCapability, Preferences);
sdl_service_loan!(HostSpawnCapability, Spawn);
