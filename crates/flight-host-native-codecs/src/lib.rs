//! Expose only the codec crates shipped by this platform. Cargo selects these
//! dependencies for the compilation target, including when cross-compiling.

#[cfg(any(target_os = "macos", target_os = "ios"))]
pub use flight_host_audiotoolbox_codecs;

#[cfg(any(target_os = "macos", target_os = "ios"))]
pub use flight_host_videotoolbox_codecs;

#[cfg(target_os = "android")]
pub use flight_host_mediacodec_codecs;

#[cfg(target_os = "windows")]
pub use flight_host_media_foundation_codecs;
