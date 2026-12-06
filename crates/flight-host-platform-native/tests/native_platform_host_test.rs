use std::sync::Arc;

use flight_host_platform_native::*;
use flight_platform::{
    PlatformEndianness, PlatformKind, PlatformName, PlatformRuntime, create_platform_info,
    get_platform_info, get_platform_name, is_platform_desktop, is_platform_native,
};

mod create_native_platform_host {
    use super::*;

    #[test]
    fn reads_the_compile_time_target() {
        let host = create_native_platform_host();
        let mut info = create_platform_info();
        get_platform_info(&mut info, get_native_platform_host_capability(&host));
        let expected = if cfg!(target_os = "linux") {
            PlatformName::Linux
        } else if cfg!(target_os = "macos") {
            PlatformName::MacOs
        } else if cfg!(target_os = "windows") {
            PlatformName::Windows
        } else if cfg!(target_os = "ios") {
            PlatformName::Ios
        } else if cfg!(target_os = "android") {
            PlatformName::Android
        } else {
            PlatformName::Unknown
        };
        assert_eq!(info.name, expected);
        assert_eq!(info.runtime, PlatformRuntime::Native);
        assert_eq!(info.pointer_width, usize::BITS as i32);
        let endianness = if cfg!(target_endian = "little") {
            PlatformEndianness::Little
        } else {
            PlatformEndianness::Big
        };
        assert_eq!(info.endianness, endianness);
        if cfg!(target_arch = "x86_64") {
            assert_eq!(info.arch, "x64");
        }
        if cfg!(target_arch = "aarch64") {
            assert_eq!(info.arch, "arm64");
        }
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn reports_linux_as_a_native_desktop_with_its_kernel_release() {
        let host = create_native_platform_host();
        let capability = get_native_platform_host_capability(&host);
        assert_eq!(get_platform_name(capability), PlatformName::Linux);
        assert!(is_platform_desktop(capability));
        assert!(is_platform_native(capability));
        let mut info = create_platform_info();
        get_platform_info(&mut info, capability);
        assert_eq!(info.kind, PlatformKind::Desktop);
        assert!(!info.is_touch);
        let release = std::fs::read_to_string("/proc/sys/kernel/osrelease").unwrap();
        assert_eq!(info.version, release.trim());
    }
}

mod get_native_platform_host_capabilities {
    use super::*;

    #[test]
    fn fills_the_info_slot_with_the_lent_capability() {
        let host = create_native_platform_host();
        let group = get_native_platform_host_capabilities(&host);
        let info = group.info.as_ref().unwrap();
        assert!(Arc::ptr_eq(
            &info.provider,
            &get_native_platform_host_capability(&host).provider
        ));
        let other = create_native_platform_host();
        assert!(!Arc::ptr_eq(
            &info.provider,
            &get_native_platform_host_capability(&other).provider
        ));
    }
}
