//! Native directory snapshots for desktop window hosts.
//! flight-compiler: target-native

use std::path::PathBuf;
use std::sync::Arc;

use flight_app::{AppPathKind, HostAppPathCapability};
use flight_host::ProviderRef;

/// Uses the executable stem as the application identifier. Queries never create directories.
/// A path that the OS cannot supply is represented by the empty string.
pub fn create_native_app_path_capability(provider: &ProviderRef) -> HostAppPathCapability {
    let executable = std::env::current_exe().unwrap_or_default();
    let app = executable
        .parent()
        .unwrap_or_else(|| std::path::Path::new(""))
        .to_string_lossy()
        .into_owned();
    let name = executable.file_stem().unwrap_or_default();
    let (data, state) = user_directories();
    let data = data.map(|root| root.join(name));
    let state = state.map(|root| root.join(name));
    HostAppPathCapability {
        provider: provider.clone(),
        get_app_path: Arc::new(move || app.clone()),
        get_executable_path: Arc::new(move || executable.to_string_lossy().into_owned()),
        get_app_directory_path: Arc::new(move |kind| {
            match kind {
                AppPathKind::UserData => data.clone(),
                AppPathKind::Logs => state.as_ref().map(|root| root.join("logs")),
                AppPathKind::CrashDumps => state.as_ref().map(|root| root.join("crash-dumps")),
            }
            .map(|path| path.to_string_lossy().into_owned())
            .unwrap_or_default()
        }),
    }
}

#[cfg(windows)]
fn user_directories() -> (Option<PathBuf>, Option<PathBuf>) {
    let data = std::env::var_os("APPDATA")
        .map(PathBuf::from)
        .filter(|path| path.is_absolute());
    let state = std::env::var_os("LOCALAPPDATA")
        .map(PathBuf::from)
        .filter(|path| path.is_absolute());
    (data, state)
}

#[cfg(target_os = "macos")]
fn user_directories() -> (Option<PathBuf>, Option<PathBuf>) {
    let data = std::env::home_dir().map(|home| home.join("Library/Application Support"));
    (data.clone(), data)
}

#[cfg(not(any(windows, target_os = "macos")))]
fn user_directories() -> (Option<PathBuf>, Option<PathBuf>) {
    let resolve = |variable: &str, fallback: &str| {
        std::env::var_os(variable)
            .map(PathBuf::from)
            .filter(|path| path.is_absolute())
            .or_else(|| std::env::home_dir().map(|home| home.join(fallback)))
    };
    (
        resolve("XDG_DATA_HOME", ".local/share"),
        resolve("XDG_STATE_HOME", ".local/state"),
    )
}
