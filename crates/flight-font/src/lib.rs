//! flight-compiler: target-native

mod _font_face_load;
mod font_format;
mod font_resource;
mod font_resource_from;
mod font_shorthand;
mod font_status;
mod glyph_outline_source;
mod host_explain;
mod sugar;
mod types;

pub mod contract;

pub use contract::FontFace;
pub use contract::FontFaceLoadFuture;
pub use contract::FontFaceSource;
pub use contract::FontFaceSourceData;
pub use contract::FontFaceSourceUrl;
pub use contract::FontFacesLoadFuture;
pub use contract::FontFormatArrayBuffer;
pub use contract::FontFormatData;
pub use contract::FontFormatUint8Array;
pub use contract::FontResource;
pub use contract::FontUrl;
pub use contract::FontVariationAxis;
pub use contract::GlyphMetrics;
pub use contract::GlyphOutlineMetrics;
pub use contract::GlyphOutlineSource;
pub use contract::GlyphRasterizeFontWeight;
pub use contract::GlyphRasterizeFontWeightNumber;
pub use contract::GlyphRasterizeFontWeightString;
pub use contract::GlyphRasterizeOptions;
pub use contract::GlyphRasterizedBitmap;
pub use contract::GlyphRasterizerOperation;
pub use contract::HostFontCapabilities;
pub use contract::HostFontLoadingCapability;
pub use contract::HostGlyphCapabilities;
pub use contract::HostGlyphRasterizerCapability;
pub use contract::allocate_glyph_rasterizer_backend_from_glyph_outline_source;
pub use contract::create_font_resource;
pub use contract::detect_font_format;
pub use contract::get_font_shorthand;
pub use contract::get_glyph_rasterizer_operation_string;
pub use contract::infer_font_format_from_url;
pub use contract::initialize_font_resource;
pub use contract::is_font_loaded;
pub use contract::load_font_resource_from_bytes;
pub use contract::load_font_resource_from_name;
pub use contract::load_font_resource_from_url;
pub use contract::load_font_resource_from_urls;
pub use contract::parse_glyph_rasterizer_operation;
pub use contract::when_fonts_ready;

pub use contract::create_glyph_outline_source;
pub use contract::initialize_glyph_outline_source;
