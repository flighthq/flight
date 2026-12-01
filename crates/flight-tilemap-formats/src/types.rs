//! flight-compiler: rust-only

//! Tiled document model types: faithful representations of TMX/TMJ/TSX/TSJ
//! documents and the format registry entries that detect and parse them.

use std::collections::HashMap;
use std::sync::Arc;

use flight_entity::Kind;
use flight_geometry::Vector2;
use flight_importdiagnostics::ImportDiagnostic;

// ── Format kind constants ──────────────────────────────────────────────────

pub const TILEMAP_FORMAT_KIND_TILED_TMJ: &str = "tiled.tmj";
pub const TILEMAP_FORMAT_KIND_TILED_TMX: &str = "tiled.tmx";
pub const TILEMAP_FORMAT_KIND_TILED_TSJ: &str = "tiled.tsj";
pub const TILEMAP_FORMAT_KIND_TILED_TSX: &str = "tiled.tsx";

pub type TilemapFormatKind = Kind;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u32)]
pub enum TiledCompression {
    Gzip,
    Zlib,
    Zstd,
}

// flight-lint: allow(f64) Tiled properties store f64 values per the TMJ/TMX spec
#[derive(Clone, Debug, PartialEq)]
pub enum TiledPropertyValue {
    String(String),
    Number(f64),
    Bool(bool),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u32)]
pub enum TiledLayerDataFailure {
    CompressedWithoutInflate,
    InflateFailed,
}

#[derive(Clone, Debug, PartialEq, Eq)]
#[repr(u32)]
pub enum TiledOrientation {
    Orthogonal,
    Isometric,
    Staggered,
    Hexagonal,
}

#[derive(Clone, Debug, PartialEq, Eq)]
#[repr(u32)]
pub enum TiledRenderOrder {
    RightDown,
    RightUp,
    LeftDown,
    LeftUp,
}

#[derive(Clone, Debug, PartialEq, Eq)]
#[repr(u32)]
pub enum TiledStaggerAxis {
    X,
    Y,
}

#[derive(Clone, Debug, PartialEq, Eq)]
#[repr(u32)]
pub enum TiledStaggerIndex {
    Even,
    Odd,
}

#[derive(Clone, Debug, PartialEq, Eq)]
#[repr(u32)]
pub enum TiledObjectAlignment {
    Unspecified,
    TopLeft,
    Top,
    TopRight,
    Left,
    Center,
    Right,
    BottomLeft,
    Bottom,
    BottomRight,
}

#[derive(Clone, Debug, PartialEq, Eq)]
#[repr(u32)]
pub enum TiledPropertyType {
    String,
    Int,
    Float,
    Bool,
    Color,
    File,
    Object,
}

#[derive(Clone, Debug, PartialEq)]
pub struct TiledTileLayerData {
    pub base: TiledLayerBase,
    pub data: Vec<u32>,
    pub height: i32,
    pub width: i32,
}

#[derive(Clone, Debug, PartialEq)]
pub struct TiledObjectGroupData {
    pub base: TiledLayerBase,
    pub objects: Vec<TiledObject>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct TiledImageLayerData {
    pub base: TiledLayerBase,
    pub image: String,
    pub repeat_x: bool,
    pub repeat_y: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub struct TiledGroupData {
    pub base: TiledLayerBase,
    pub layers: Vec<TiledLayer>,
}

#[derive(Clone, Debug, PartialEq)]
pub enum TiledLayer {
    TileLayer(TiledTileLayerData),
    ObjectGroup(TiledObjectGroupData),
    ImageLayer(TiledImageLayerData),
    Group(TiledGroupData),
}

pub type TiledInflate = Arc<dyn Fn(&[u8], TiledCompression) -> Option<Vec<u8>> + Send + Sync>;

pub type TiledTilesetResolver =
    Arc<dyn Fn(&TiledTilesetRef) -> Option<TiledTilesetLayout> + Send + Sync>;

#[derive(Clone, Debug, PartialEq)]
pub struct TiledLayerDataExplanation {
    pub preserved_as_zero_grid: bool,
    pub reason: String,
}

#[derive(Clone, Debug, PartialEq)]
pub struct TiledGid {
    pub flip_diagonal: bool,
    pub flip_horizontal: bool,
    pub flip_vertical: bool,
    pub tile_id: u32,
}

// flight-lint: allow(f64) Tiled layer offsets, opacity, parallax factors are fractional real numbers per the TMX spec
#[derive(Clone, Debug, PartialEq)]
pub struct TiledLayerBase {
    pub class: String,
    pub id: i32,
    pub name: String,
    pub offset_x: f64,
    pub offset_y: f64,
    pub opacity: f64,
    pub parallax_x: f64,
    pub parallax_y: f64,
    pub properties: Vec<TiledProperty>,
    pub tint_color: Option<u32>,
    pub visible: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub struct TiledMap {
    pub background_color: Option<u32>,
    pub height: i32,
    pub hex_side_length: Option<i32>,
    pub infinite: bool,
    pub layers: Vec<TiledLayer>,
    pub orientation: TiledOrientation,
    pub properties: Vec<TiledProperty>,
    pub render_order: TiledRenderOrder,
    pub stagger_axis: Option<TiledStaggerAxis>,
    pub stagger_index: Option<TiledStaggerIndex>,
    pub tile_height: i32,
    pub tile_width: i32,
    pub tiled_version: Option<String>,
    pub tilesets: Vec<TiledTilesetRef>,
    pub version: String,
    pub width: i32,
}

// flight-lint: allow(f64) Tiled object x/y/width/height/rotation are fractional coordinates per the TMX spec
#[derive(Clone, Debug, PartialEq)]
pub struct TiledObject {
    pub ellipse: bool,
    pub gid: Option<u32>,
    pub height: f64,
    pub id: i32,
    pub name: String,
    pub point: bool,
    pub polygon: Option<Vec<Vector2>>,
    pub polyline: Option<Vec<Vector2>>,
    pub properties: Vec<TiledProperty>,
    pub rotation: f64,
    pub object_type: String,
    pub visible: bool,
    pub width: f64,
    pub x: f64,
    pub y: f64,
}

// flight-lint: allow(conform-extra) D5: guard field is caller-owned shared state replacing module-level _guard variable
pub struct TiledParseOptions {
    pub inflate: Option<TiledInflate>,
    pub guard: Option<crate::tiled_layer_data::TiledGuardState>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct TiledProperty {
    pub name: String,
    pub property_type: TiledPropertyType,
    pub value: TiledPropertyValue,
}

#[derive(Clone, Debug, PartialEq)]
pub struct TiledTileset {
    pub columns: i32,
    pub image: Option<String>,
    pub image_height: i32,
    pub image_width: i32,
    pub margin: i32,
    pub name: String,
    pub object_alignment: TiledObjectAlignment,
    pub properties: Vec<TiledProperty>,
    pub spacing: i32,
    pub tile_offset_x: i32,
    pub tile_offset_y: i32,
    pub tile_count: i32,
    pub tile_height: i32,
    pub tile_width: i32,
    pub tiles: Vec<TiledTilesetTile>,
}

// flight-lint: allow(f64) in-memory tile sizes are f64 spatial values parsed from the text format
pub struct TiledTilesetLayout {
    pub atlas: Option<flight_entity::Ref<flight_textureatlas::TextureAtlas>>,
    pub tile_height: f64,
    pub tile_width: f64,
}

#[derive(Clone, Debug, PartialEq)]
pub struct TiledTilesetRef {
    pub first_gid: i32,
    pub source: Option<String>,
    pub tileset: Option<TiledTileset>,
}

/// Creates an empty orthogonal map that callers can author through its public fields.
// flight-lint: allow(conform-extra) D12: Rust and C need an explicit producer for the source structural object
// flight-ffi: root-state-seam
pub fn create_tiled_map() -> TiledMap {
    return TiledMap {
        background_color: None,
        height: 0,
        hex_side_length: None,
        infinite: false,
        layers: Vec::new(),
        orientation: TiledOrientation::Orthogonal,
        properties: Vec::new(),
        render_order: TiledRenderOrder::RightDown,
        stagger_axis: None,
        stagger_index: None,
        tile_height: 0,
        tile_width: 0,
        tiled_version: None,
        tilesets: Vec::new(),
        version: "1.0".to_string(),
        width: 0,
    };
}

/// Creates an empty tileset that callers can author through its public fields.
// flight-lint: allow(conform-extra) D12: Rust and C need an explicit producer for the source structural object
// flight-ffi: root-state-seam
pub fn create_tiled_tileset() -> TiledTileset {
    return TiledTileset {
        columns: 0,
        image: None,
        image_height: 0,
        image_width: 0,
        margin: 0,
        name: String::new(),
        object_alignment: TiledObjectAlignment::Unspecified,
        properties: Vec::new(),
        spacing: 0,
        tile_offset_x: 0,
        tile_offset_y: 0,
        tile_count: 0,
        tile_height: 0,
        tile_width: 0,
        tiles: Vec::new(),
    };
}

#[derive(Clone, Debug, PartialEq)]
pub struct TiledTilesetTile {
    pub animation: Option<Vec<TiledTilesetTileFrame>>,
    pub id: i32,
    pub image: Option<String>,
    pub objects: Option<Vec<TiledObject>>,
    pub properties: Vec<TiledProperty>,
    pub tile_type: String,
}

#[derive(Clone, Debug, PartialEq)]
pub struct TiledTilesetTileFrame {
    pub duration: i32,
    pub tile_id: i32,
}

pub struct TilemapImportOptions {
    pub map_formats: Option<Vec<TilemapFormatDescriptor>>,
    pub tileset_formats: Option<Vec<TilesetFormatDescriptor>>,
}

#[derive(Clone)]
pub struct TilemapFormatEntry {
    pub detect: Arc<dyn Fn(&str) -> bool + Send + Sync>,
    pub parse: Arc<
        dyn Fn(
                &str,
                Option<&TiledParseOptions>,
                Option<&mut Vec<ImportDiagnostic>>,
            ) -> Option<TiledMap>
            + Send
            + Sync,
    >,
}

pub struct TilemapFormatDescriptor {
    pub kind: TilemapFormatKind,
    pub entry: TilemapFormatEntry,
}

#[derive(Clone)]
pub struct TilesetFormatEntry {
    pub detect: Arc<dyn Fn(&str) -> bool + Send + Sync>,
    pub parse: Arc<
        dyn Fn(
                &str,
                Option<&TiledParseOptions>,
                Option<&mut Vec<ImportDiagnostic>>,
            ) -> Option<TiledTileset>
            + Send
            + Sync,
    >,
}

pub struct TilesetFormatDescriptor {
    pub kind: TilemapFormatKind,
    pub entry: TilesetFormatEntry,
}

// ── Free functions for enum discriminants ─────────────────────────────────

pub(crate) fn detail_map(
    entries: &[(&str, flight_importdiagnostics::ImportDiagnosticDetailValue)],
) -> Option<HashMap<String, flight_importdiagnostics::ImportDiagnosticDetailValue>> {
    let mut map = HashMap::new();
    for (k, v) in entries {
        map.insert(k.to_string(), v.clone());
    }
    return Some(map);
}

// flight-lint: allow(conform-extra) D9: enum discriminant serialization table; transpiler emits these from the Rust enum
pub fn get_tiled_compression_str(value: &TiledCompression) -> &'static str {
    return match value {
        TiledCompression::Gzip => "gzip",
        TiledCompression::Zlib => "zlib",
        TiledCompression::Zstd => "zstd",
    };
}

// flight-lint: allow(conform-extra) D9: enum discriminant accessor; transpiler emits from the Rust enum
pub fn get_tiled_layer_base(layer: &TiledLayer) -> &TiledLayerBase {
    return match layer {
        TiledLayer::TileLayer(d) => &d.base,
        TiledLayer::ObjectGroup(d) => &d.base,
        TiledLayer::ImageLayer(d) => &d.base,
        TiledLayer::Group(d) => &d.base,
    };
}

// flight-lint: allow(conform-extra) D9: enum discriminant serialization table; transpiler emits these from the Rust enum
pub fn get_tiled_layer_data_failure_str(value: &TiledLayerDataFailure) -> &'static str {
    return match value {
        TiledLayerDataFailure::CompressedWithoutInflate => "compressed-without-inflate",
        TiledLayerDataFailure::InflateFailed => "inflate-failed",
    };
}

// flight-lint: allow(conform-extra) D9: enum discriminant serialization table; transpiler emits these from the Rust enum
pub fn get_tiled_layer_type(layer: &TiledLayer) -> &'static str {
    return match layer {
        TiledLayer::TileLayer(_) => "tilelayer",
        TiledLayer::ObjectGroup(_) => "objectgroup",
        TiledLayer::ImageLayer(_) => "imagelayer",
        TiledLayer::Group(_) => "group",
    };
}

/// Returns the height in tiles recorded in a parsed Tiled map.
pub fn get_tiled_map_height(map: &TiledMap) -> i32 {
    return map.height;
}

/// Returns whether a parsed Tiled map is infinite.
pub fn get_tiled_map_infinite(map: &TiledMap) -> bool {
    return map.infinite;
}

/// Returns the packed RGBA background color when it is recorded in a parsed Tiled map.
pub fn get_tiled_map_optional_background_color(map: &TiledMap) -> Option<u32> {
    return map.background_color;
}

/// Returns the hex side length in pixels when it is recorded in a parsed Tiled map.
pub fn get_tiled_map_optional_hex_side_length(map: &TiledMap) -> Option<i32> {
    return map.hex_side_length;
}

/// Returns the stagger axis when it is recorded in a parsed Tiled map.
pub fn get_tiled_map_optional_stagger_axis(map: &TiledMap) -> Option<TiledStaggerAxis> {
    return map.stagger_axis.clone();
}

/// Returns the stagger index when it is recorded in a parsed Tiled map.
pub fn get_tiled_map_optional_stagger_index(map: &TiledMap) -> Option<TiledStaggerIndex> {
    return map.stagger_index.clone();
}

/// Returns the Tiled editor version when it is recorded in a parsed Tiled map.
pub fn get_tiled_map_optional_tiled_version(map: &TiledMap) -> Option<&str> {
    return map.tiled_version.as_deref();
}

/// Returns the orientation recorded in a parsed Tiled map.
pub fn get_tiled_map_orientation(map: &TiledMap) -> TiledOrientation {
    return map.orientation.clone();
}

/// Returns the render order recorded in a parsed Tiled map.
pub fn get_tiled_map_render_order(map: &TiledMap) -> TiledRenderOrder {
    return map.render_order.clone();
}

/// Returns the height in pixels of a tile in a parsed Tiled map.
pub fn get_tiled_map_tile_height(map: &TiledMap) -> i32 {
    return map.tile_height;
}

/// Returns the width in pixels of a tile in a parsed Tiled map.
pub fn get_tiled_map_tile_width(map: &TiledMap) -> i32 {
    return map.tile_width;
}

/// Returns the format version recorded in a parsed Tiled map.
pub fn get_tiled_map_version(map: &TiledMap) -> &str {
    return map.version.as_str();
}

/// Returns the width in tiles recorded in a parsed Tiled map.
pub fn get_tiled_map_width(map: &TiledMap) -> i32 {
    return map.width;
}

// flight-lint: allow(conform-extra) D9: enum discriminant serialization table; transpiler emits these from the Rust enum
pub fn get_tiled_object_alignment_str(value: &TiledObjectAlignment) -> &'static str {
    return match value {
        TiledObjectAlignment::Unspecified => "unspecified",
        TiledObjectAlignment::TopLeft => "topleft",
        TiledObjectAlignment::Top => "top",
        TiledObjectAlignment::TopRight => "topright",
        TiledObjectAlignment::Left => "left",
        TiledObjectAlignment::Center => "center",
        TiledObjectAlignment::Right => "right",
        TiledObjectAlignment::BottomLeft => "bottomleft",
        TiledObjectAlignment::Bottom => "bottom",
        TiledObjectAlignment::BottomRight => "bottomright",
    };
}

// flight-lint: allow(conform-extra) D9: enum discriminant serialization table; transpiler emits these from the Rust enum
pub fn get_tiled_orientation_str(value: &TiledOrientation) -> &'static str {
    return match value {
        TiledOrientation::Orthogonal => "orthogonal",
        TiledOrientation::Isometric => "isometric",
        TiledOrientation::Staggered => "staggered",
        TiledOrientation::Hexagonal => "hexagonal",
    };
}

// flight-lint: allow(conform-extra) D9: enum discriminant serialization table; transpiler emits these from the Rust enum
pub fn get_tiled_property_type_str(value: &TiledPropertyType) -> &'static str {
    return match value {
        TiledPropertyType::String => "string",
        TiledPropertyType::Int => "int",
        TiledPropertyType::Float => "float",
        TiledPropertyType::Bool => "bool",
        TiledPropertyType::Color => "color",
        TiledPropertyType::File => "file",
        TiledPropertyType::Object => "object",
    };
}

// flight-lint: allow(conform-extra) D9: enum discriminant serialization table; transpiler emits these from the Rust enum
pub fn get_tiled_render_order_str(value: &TiledRenderOrder) -> &'static str {
    return match value {
        TiledRenderOrder::RightDown => "right-down",
        TiledRenderOrder::RightUp => "right-up",
        TiledRenderOrder::LeftDown => "left-down",
        TiledRenderOrder::LeftUp => "left-up",
    };
}

// flight-lint: allow(conform-extra) D9: enum discriminant serialization table; transpiler emits these from the Rust enum
pub fn get_tiled_stagger_axis_str(value: &TiledStaggerAxis) -> &'static str {
    return match value {
        TiledStaggerAxis::X => "x",
        TiledStaggerAxis::Y => "y",
    };
}

// flight-lint: allow(conform-extra) D9: enum discriminant serialization table; transpiler emits these from the Rust enum
pub fn get_tiled_stagger_index_str(value: &TiledStaggerIndex) -> &'static str {
    return match value {
        TiledStaggerIndex::Even => "even",
        TiledStaggerIndex::Odd => "odd",
    };
}

/// Returns the number of columns recorded in a parsed Tiled tileset.
pub fn get_tiled_tileset_columns(tileset: &TiledTileset) -> i32 {
    return tileset.columns;
}

/// Returns the image height in pixels recorded in a parsed Tiled tileset.
pub fn get_tiled_tileset_image_height(tileset: &TiledTileset) -> i32 {
    return tileset.image_height;
}

/// Returns the image width in pixels recorded in a parsed Tiled tileset.
pub fn get_tiled_tileset_image_width(tileset: &TiledTileset) -> i32 {
    return tileset.image_width;
}

/// Returns the margin in pixels recorded in a parsed Tiled tileset.
pub fn get_tiled_tileset_margin(tileset: &TiledTileset) -> i32 {
    return tileset.margin;
}

/// Returns the object alignment recorded in a parsed Tiled tileset.
pub fn get_tiled_tileset_object_alignment(tileset: &TiledTileset) -> TiledObjectAlignment {
    return tileset.object_alignment.clone();
}

/// Returns the name recorded in a parsed Tiled tileset.
pub fn get_tiled_tileset_name(tileset: &TiledTileset) -> &str {
    return tileset.name.as_str();
}

/// Returns the image path when it is recorded in a parsed Tiled tileset.
pub fn get_tiled_tileset_optional_image(tileset: &TiledTileset) -> Option<&str> {
    return tileset.image.as_deref();
}

/// Returns the first global tile ID recorded in a parsed Tiled tileset reference.
pub fn get_tiled_tileset_ref_first_gid(tileset_ref: &TiledTilesetRef) -> i32 {
    return tileset_ref.first_gid;
}

/// Returns the source path when it is recorded in a parsed Tiled tileset reference.
pub fn get_tiled_tileset_ref_optional_source(tileset_ref: &TiledTilesetRef) -> Option<&str> {
    return tileset_ref.source.as_deref();
}

/// Borrows the embedded tileset from a parsed Tiled tileset reference, when present.
pub fn get_tiled_tileset_ref_optional_tileset(
    tileset_ref: &TiledTilesetRef,
) -> Option<&TiledTileset> {
    return tileset_ref.tileset.as_ref();
}

/// Returns the spacing in pixels recorded in a parsed Tiled tileset.
pub fn get_tiled_tileset_spacing(tileset: &TiledTileset) -> i32 {
    return tileset.spacing;
}

/// Returns the tile count recorded in a parsed Tiled tileset.
pub fn get_tiled_tileset_tile_count(tileset: &TiledTileset) -> i32 {
    return tileset.tile_count;
}

/// Returns the tile height in pixels recorded in a parsed Tiled tileset.
pub fn get_tiled_tileset_tile_height(tileset: &TiledTileset) -> i32 {
    return tileset.tile_height;
}

/// Returns the signed horizontal tile offset in pixels recorded in a parsed Tiled tileset.
pub fn get_tiled_tileset_tile_offset_x(tileset: &TiledTileset) -> i32 {
    return tileset.tile_offset_x;
}

/// Returns the signed vertical tile offset in pixels recorded in a parsed Tiled tileset.
pub fn get_tiled_tileset_tile_offset_y(tileset: &TiledTileset) -> i32 {
    return tileset.tile_offset_y;
}

/// Returns the tile width in pixels recorded in a parsed Tiled tileset.
pub fn get_tiled_tileset_tile_width(tileset: &TiledTileset) -> i32 {
    return tileset.tile_width;
}

// ── Impl sugar (delegates to free functions) ─────────────────────────────

#[cfg(feature = "object-api")]
impl TiledCompression {
    pub fn as_str(&self) -> &'static str {
        return get_tiled_compression_str(self);
    }
}

#[cfg(feature = "object-api")]
impl TiledLayer {
    pub fn base(&self) -> &TiledLayerBase {
        return get_tiled_layer_base(self);
    }

    pub fn layer_type(&self) -> &'static str {
        return get_tiled_layer_type(self);
    }
}

#[cfg(feature = "object-api")]
impl TiledLayerDataFailure {
    pub fn as_str(&self) -> &'static str {
        return get_tiled_layer_data_failure_str(self);
    }
}

#[cfg(feature = "object-api")]
impl TiledObjectAlignment {
    pub fn as_str(&self) -> &'static str {
        return get_tiled_object_alignment_str(self);
    }
}

#[cfg(feature = "object-api")]
impl TiledOrientation {
    pub fn as_str(&self) -> &'static str {
        return get_tiled_orientation_str(self);
    }
}

#[cfg(feature = "object-api")]
impl TiledPropertyType {
    pub fn as_str(&self) -> &'static str {
        return get_tiled_property_type_str(self);
    }
}

#[cfg(feature = "object-api")]
impl TiledRenderOrder {
    pub fn as_str(&self) -> &'static str {
        return get_tiled_render_order_str(self);
    }
}

#[cfg(feature = "object-api")]
impl TiledStaggerAxis {
    pub fn as_str(&self) -> &'static str {
        return get_tiled_stagger_axis_str(self);
    }
}

#[cfg(feature = "object-api")]
impl TiledStaggerIndex {
    pub fn as_str(&self) -> &'static str {
        return get_tiled_stagger_index_str(self);
    }
}
