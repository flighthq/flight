//! Native platform host lifetime and capability getters.

use std::sync::Arc;

use flight_host::ProviderRef;
use flight_platform::{
    HostPlatformCapabilities, HostPlatformCapability, PlatformEndianness, PlatformInfo,
    PlatformKind, PlatformName, PlatformRuntime,
};

use crate::types::*;

/// The provider value behind a native platform host's capability: identity only, no state.
struct NativePlatformHostProvider;

/// Creates a native platform host. Creation reads nothing and cannot fail; every `get_info` call
/// reads a fresh snapshot.
pub fn create_native_platform_host() -> NativePlatformHost {
    let provider: ProviderRef = Arc::new(NativePlatformHostProvider);
    let info = HostPlatformCapability {
        provider: provider.clone(),
        get_info: Arc::new(fill_native_platform_info),
    };
    return NativePlatformHost {
        capabilities: HostPlatformCapabilities {
            info: Some(info.clone()),
        },
        info,
    };
}

/// Borrows the platform capability group, with its `info` slot filled.
pub fn get_native_platform_host_capabilities(
    host: &NativePlatformHost,
) -> &HostPlatformCapabilities {
    return &host.capabilities;
}

/// Borrows the platform identity capability.
pub fn get_native_platform_host_capability(host: &NativePlatformHost) -> &HostPlatformCapability {
    return &host.info;
}

// The platform name the compile-time target maps to: `Unknown` for a target Flight has no name for.
fn get_native_platform_name() -> PlatformName {
    if cfg!(target_os = "linux") {
        return PlatformName::Linux;
    }
    if cfg!(target_os = "macos") {
        return PlatformName::MacOs;
    }
    if cfg!(target_os = "windows") {
        return PlatformName::Windows;
    }
    if cfg!(target_os = "ios") {
        return PlatformName::Ios;
    }
    if cfg!(target_os = "android") {
        return PlatformName::Android;
    }
    return PlatformName::Unknown;
}

fn fill_native_platform_info(out: &mut PlatformInfo) {
    let name = get_native_platform_name();
    out.name = name;
    out.kind = match name {
        PlatformName::Linux | PlatformName::MacOs | PlatformName::Windows => PlatformKind::Desktop,
        PlatformName::Android | PlatformName::Ios => PlatformKind::Mobile,
        PlatformName::Web | PlatformName::Unknown => PlatformKind::Unknown,
    };
    out.runtime = PlatformRuntime::Native;
    out.arch = get_native_platform_arch().to_string();
    out.endianness = if cfg!(target_endian = "little") {
        PlatformEndianness::Little
    } else {
        PlatformEndianness::Big
    };
    out.pointer_width = if cfg!(target_pointer_width = "64") {
        64
    } else if cfg!(target_pointer_width = "32") {
        32
    } else {
        -1
    };
    out.is_touch = matches!(name, PlatformName::Android | PlatformName::Ios);
    #[cfg(target_os = "linux")]
    fill_linux_platform_info(out);
}

#[cfg(target_os = "linux")]
fn fill_linux_platform_info(out: &mut PlatformInfo) {
    if let Ok(release) = std::fs::read_to_string("/proc/sys/kernel/osrelease") {
        out.version = release.trim().to_string();
    }
    if let Ok(build) = std::fs::read_to_string("/proc/sys/kernel/version") {
        out.os_build = build.trim().to_string();
    }
    let os_release = std::fs::read_to_string("/etc/os-release")
        .or_else(|_| std::fs::read_to_string("/usr/lib/os-release"))
        .unwrap_or_default();
    for line in os_release.lines() {
        let Some((key, value)) = line.split_once('=') else {
            continue;
        };
        let value = value
            .trim()
            .trim_matches('"')
            .trim_matches('\'')
            .to_string();
        match key.trim() {
            "ID" => out.distro = value,
            "VERSION_ID" => out.distro_version = value,
            _ => {}
        }
    }
}

// The architecture in the platform vocabulary ("x64", "arm64", ...); an architecture with no
// established spelling keeps Rust's own target name.
fn get_native_platform_arch() -> &'static str {
    return match std::env::consts::ARCH {
        "x86_64" => "x64",
        "x86" => "ia32",
        "aarch64" => "arm64",
        arch => arch,
    };
}
