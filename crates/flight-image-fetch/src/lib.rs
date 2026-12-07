//! flight-compiler: target-native

//! Image URL loading for native image hosts: base64 PNG and JPEG data URLs, and HTTP(S) images
//! fetched through a host net capability, decoded by MIME type through host decode capabilities.
//! Each image host keeps its own backend sources; this crate only turns a URL into RGBA pixels.

mod image_fetch;

pub use crate::image_fetch::*;
