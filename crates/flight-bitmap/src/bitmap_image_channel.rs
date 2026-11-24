//! flight-compiler: target-native

// Re-exports ImageChannel from the types module.
pub use crate::types::ImageChannel;

/// Returns the value of an exact `ImageChannel` key (`Red`, `Green`, `Blue`, `Alpha`), which is the
/// channel's byte offset within an RGBA8 pixel, or `None` for an unknown key.
// flight-lint: allow(conform-extra) exposes the TypeScript ImageChannel value namespace to native callers
pub fn image_channel(label: &str) -> Option<u32> {
    let channel = match label {
        "Alpha" => ImageChannel::Alpha,
        "Blue" => ImageChannel::Blue,
        "Green" => ImageChannel::Green,
        "Red" => ImageChannel::Red,
        _ => return None,
    };
    return Some(channel as u32);
}
