use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;

const COMMITTED_DUAL_REPORT: &str = include_str!("ffi_dual_produced_types.tsv");
const GENERATED_DUAL_REPORT: &str =
    include_str!(concat!(env!("OUT_DIR"), "/ffi_dual_produced_types.tsv"));
const GENERATED_REACHABILITY_GRAPH: &str =
    include_str!(concat!(env!("OUT_DIR"), "/ffi_reachability_graph.tsv"));
const NODE_CONSUMER_MIGRATION: &str = include_str!("ffi_node_consumer_migration.tsv");

fn generated(name: &str) -> String {
    fs::read_to_string(Path::new(env!("OUT_DIR")).join(name)).unwrap()
}

// A node data field still waiting on a carrier: either still in the census with that cause, or
// generated once its blocker lands. Generating it is an improvement, never a failure.
fn assert_blocked_or_generated(census: &str, package: &str, root: &str, cause: &str) {
    let blocked = format!("{package}\t{root}\tactionable\t{cause}");
    let generated = format!("{package}\t{root}\tgenerated\t");
    assert!(
        census
            .lines()
            .any(|actual| actual == blocked || actual == generated),
        "missing {blocked}"
    );
}

fn wrapper<'a>(wrappers: &'a str, name: &str) -> &'a str {
    wrappers
        .split_once(&format!("fn {name}("))
        .unwrap_or_else(|| panic!("missing generated wrapper {name}"))
        .1
        .split("#[unsafe(no_mangle)]")
        .next()
        .unwrap()
}

#[test]
fn one_node_carrier_covers_concrete_abstract_nullable_array_and_callback_paths() {
    let header = generated("flight_ffi.h");
    let wrappers = generated("ffi_generated.rs");

    for line in [
        "typedef struct FlightNode FlightNode;",
        "typedef struct FlightNodeArray FlightNodeArray;",
        "FlightNode * flight_create_sprite(void);",
        "FlightNode * flight_add_node_child(const FlightNode * arg0, const FlightNode * arg1);",
        "void * flight_connect_interaction_signal(void * arg0, const FlightNode * arg1, uint32_t arg2, void (*arg3)(void *, void *), void * arg4, void (*arg5)(void *), void * arg6);",
        "void flight_compute_node_bounds_rectangle(void * arg0, const FlightNode * arg1, const FlightNode * arg2);",
        "void flight_add_node_children(const FlightNode * arg0, const FlightNodeArray * arg1);",
        "void flight_get_node_children(FlightNodeArray * arg0, const FlightNode * arg1);",
        "void flight_for_each_node_child(const FlightNode * arg0, bool (*arg1)(void *, const FlightNode *, size_t), void * arg2);",
        "void flight_free_node(FlightNode * arg0);",
        "void flight_free_node_array(FlightNodeArray * arg0);",
    ] {
        assert!(
            header.lines().any(|actual| actual == line),
            "missing {line}"
        );
    }
    for obsolete in [
        "flight_free_node_ref",
        "flight_free_node2_d_ref",
        "flight_free_node3_d_ref",
        "flight_free_sprite_ref",
        "flight_free_shape_ref",
        "flight_free_text_label_ref",
    ] {
        assert!(!header.contains(obsolete), "obsolete node free {obsolete}");
    }
    assert_eq!(header.matches("void flight_free_node(").count(), 1);

    for fragment in [
        "pub struct FfiNodeHandle {",
        "node: flight_sdk::NodeRef,",
        "node2d: Option<flight_sdk::Node2DRef>,",
        "node3d: Option<flight_sdk::Node3DRef>,",
        "concrete: Option<Box<dyn std::any::Any + Send + Sync>>",
        "std::sync::Arc::ptr_eq(&a.node, &b.node)",
        "flight_sdk::downcast_node_ref::<T>(&node.node)",
        "&ffi_node_from_node_ref(__a0.clone()) as *const FlightNode",
    ] {
        assert!(
            wrappers.contains(fragment),
            "missing generated fragment {fragment}"
        );
    }
    assert!(
        wrapper(&wrappers, "flight_get_text_label_string")
            .contains("ffi_node_concrete::<flight_sdk::TextLabel>")
    );
    assert!(
        wrapper(&wrappers, "flight_get_text_label_string").contains("return std::ptr::null_mut();")
    );
}

#[test]
fn generated_node_wrappers_have_no_raw_fat_ref_casts() {
    let wrappers = generated("ffi_generated.rs");
    for (line_number, line) in wrappers.lines().enumerate() {
        let normalized = line.replace("flight_sdk::", "");
        for pointer in ["*const", "*mut"] {
            for target in [
                "Ref<dyn Node>",
                "Ref<dyn Node2D>",
                "Ref<dyn Node3D>",
                "NodeRef",
                "Node2DRef",
                "Node3DRef",
            ] {
                let raw_cast = format!("as {pointer} {target}");
                assert!(
                    !normalized.contains(&raw_cast),
                    "generated raw node-ref cast at line {}: {line}",
                    line_number + 1
                );
            }
        }
    }
}

#[test]
fn node_data_optional_ref_accessors_pin_handle_ownership_and_reachability() {
    let header = generated("flight_ffi.h");
    let wrappers = generated("ffi_generated.rs");

    for line in [
        "void * flight_get_sprite_texture(const FlightNode * arg0);",
        "bool flight_set_sprite_texture(FlightNode * arg0, void * arg1);",
        "void * flight_get_scale9_sprite_texture(const FlightNode * arg0);",
        "bool flight_set_scale9_sprite_texture(FlightNode * arg0, void * arg1);",
    ] {
        assert!(
            header.lines().any(|actual| actual == line),
            "missing {line}"
        );
    }
    for contract in [
        "Returns an owned clone of Sprite.data.texture",
        "Release a non-NULL result with flight_free_texture_ref",
        "a non-NULL Texture handle remains caller-owned and is cloned",
    ] {
        assert!(header.contains(contract), "missing contract: {contract}");
    }

    let getter = wrapper(&wrappers, "flight_get_sprite_texture");
    assert!(getter.contains("ffi_node_concrete::<flight_sdk::Sprite>(node)"));
    assert!(getter.contains("data.texture.clone()"));
    assert!(getter.contains("Box::into_raw(Box::new(value))"));
    let setter = wrapper(&wrappers, "flight_set_sprite_texture");
    assert!(setter.contains("ffi_node_concrete::<flight_sdk::Sprite>(node)"));
    assert!(setter.contains("value as *const flight_sdk::Ref<flight_sdk::Texture>"));
    assert!(setter.contains("data.texture = value"));

    for row in [
        "function|flight_get_sprite_texture|surface|reachable|-",
        "consume|flight_get_sprite_texture|Box<FlightNode>",
        "function|flight_set_sprite_texture|surface|reachable|-",
        "consume|flight_set_sprite_texture|Box<FlightNode>",
        "consume|flight_set_sprite_texture|Box<flight_sdk::Ref<flight_sdk::Texture>>",
        "function|flight_get_scale9_sprite_texture|surface|reachable|-",
        "consume|flight_get_scale9_sprite_texture|Box<FlightNode>",
        "function|flight_set_scale9_sprite_texture|surface|reachable|-",
        "consume|flight_set_scale9_sprite_texture|Box<FlightNode>",
        "consume|flight_set_scale9_sprite_texture|Box<flight_sdk::Ref<flight_sdk::Texture>>",
    ] {
        assert!(
            GENERATED_REACHABILITY_GRAPH
                .lines()
                .any(|actual| actual == row),
            "missing reachability row: {row}"
        );
    }
}

#[test]
fn scene2d_value_node_data_accessors_use_owned_copies_and_sdk_setters() {
    let header = generated("flight_ffi.h");
    let wrappers = generated("ffi_generated.rs");
    let census = generated("ffi_root_census.tsv");

    for root in [
        "HtmlView.data.height",
        "HtmlView.data.width",
        "Scale9Sprite.data.scale9_grid",
    ] {
        let row = format!("scene2d\t{root}\tgenerated\t");
        assert!(census.lines().any(|actual| actual == row), "missing {row}");
    }
    assert!(
        census.lines().any(|row| row.starts_with(
            "scene2d\tHtmlView.data.element\tby_design\tbrowser_runtime: mounts the caller's live HTMLElement"
        )),
        "the live DOM element needs an exact browser-runtime reason"
    );
    for symbol in [
        "flight_get_html_view_element(",
        "flight_set_html_view_element(",
    ] {
        assert!(
            !header.contains(symbol),
            "unexpected DOM element ABI: {symbol}"
        );
    }
    for symbol in ["flight_create_html_view(", "flight_set_html_view_size("] {
        assert!(header.contains(symbol), "missing HtmlView ABI: {symbol}");
    }

    for contract in [
        "Assigns HtmlView.data.height through set_html_view_size",
        "Assigns HtmlView.data.width through set_html_view_size",
        "Returns a caller-owned copy of Scale9Sprite.data.scale9_grid",
        "call flight_free_rectangle when done",
    ] {
        assert!(header.contains(contract), "missing contract: {contract}");
    }
    for setter in ["flight_set_html_view_height", "flight_set_html_view_width"] {
        assert!(wrapper(&wrappers, setter).contains("flight_sdk::set_html_view_size(&view"));
    }
    let grid_getter = wrapper(&wrappers, "flight_get_scale9_sprite_scale9_grid");
    assert!(grid_getter.contains("data.scale9_grid.clone()"));
    assert!(grid_getter.contains("Box::into_raw(Box::new(value))"));
    let grid_setter = wrapper(&wrappers, "flight_set_scale9_sprite_scale9_grid");
    assert!(grid_setter.contains("let value = unsafe { &*scale9_grid }.clone()"));
}

#[test]
fn text_node_data_accessors_copy_values_and_keep_owned_carriers() {
    let header = generated("flight_ffi.h");
    let wrappers = generated("ffi_generated.rs");
    let census = generated("ffi_root_census.tsv");

    for (node, fields) in [
        (
            "NativeText",
            &["auto_size", "height", "text", "vertical_align", "width"][..],
        ),
        (
            "RichText",
            &[
                "auto_size",
                "background",
                "background_color",
                "border",
                "border_color",
                "condense_white",
                "height",
                "max_chars",
                "mouse_wheel_enabled",
                "multiline",
                "scroll_h",
                "scroll_v",
                "selectable",
                "text",
                "text_color",
                "text_format",
                "text_format_ranges",
                "vertical_align",
                "width",
                "word_wrap",
            ][..],
        ),
        (
            "TextLabel",
            &[
                "auto_size",
                "height",
                "text",
                "text_format",
                "vertical_align",
                "width",
            ][..],
        ),
    ] {
        for field in fields {
            let row = format!("text\t{node}.data.{field}\tgenerated\t");
            assert!(census.lines().any(|actual| actual == row), "missing {row}");
        }
    }

    for contract in [
        "Returns an owned copy of TextLabel.data.text",
        "Release it with flight_free_string",
        "Returns an owned clone of TextLabel.data.text_format",
        "Caller owns the return value; call flight_free_text_format_ref when done.",
        "Returns an owned snapshot of RichText.data.text_format_ranges",
        "Caller owns the return value; call flight_vec_text_format_range_free when done.",
    ] {
        assert!(header.contains(contract), "missing contract: {contract}");
    }

    let text_getter = wrapper(&wrappers, "flight_get_text_label_text");
    assert!(text_getter.contains("data.text.clone()"));
    assert!(text_getter.contains("CString::new(text)"));
    let text_setter = wrapper(&wrappers, "flight_set_text_label_text");
    let text_copy = text_setter.find("let text = text.to_string();").unwrap();
    let text_lock = text_setter.find("view.write()").unwrap();
    assert!(
        text_copy < text_lock,
        "borrowed text is copied after locking the node"
    );

    let format_setter = wrapper(&wrappers, "flight_set_text_label_text_format");
    let resolved = format_setter
        .find("ffi_resolve_text_format(value)")
        .unwrap();
    let format_lock = format_setter.find("view.write()").unwrap();
    assert!(
        resolved < format_lock,
        "TextFormat is not validated before node mutation"
    );
    assert!(!format_setter.contains("value as *const flight_sdk::Ref"));
    let format_getter = wrapper(&wrappers, "flight_get_text_label_text_format");
    assert!(format_getter.contains("data.text_format.clone()"));
    assert!(format_getter.contains("ffi_issue_text_format(value)"));

    let ranges_setter = wrapper(&wrappers, "flight_set_rich_text_text_format_ranges");
    let list_copy = ranges_setter.find("let values = values.clone();").unwrap();
    let list_lock = ranges_setter.find("view.write()").unwrap();
    assert!(
        list_copy < list_lock,
        "range records are cloned after locking the node"
    );
    let ranges_getter = wrapper(&wrappers, "flight_get_rich_text_text_format_ranges");
    assert!(ranges_getter.contains("data.text_format_ranges.clone()"));
    assert!(ranges_getter.contains("FfiVecHandle { tag:"));

    for row in [
        "function|flight_get_text_label_text|surface|reachable|-",
        "function|flight_get_text_label_text_format|surface|reachable|-",
        "produce|flight_get_text_label_text_format|Box<flight_sdk::Ref<flight_sdk::TextFormat>>",
        "function|flight_get_rich_text_text_format_ranges|surface|reachable|-",
        "function|flight_set_rich_text_text_format_ranges|surface|reachable|-",
    ] {
        assert!(
            GENERATED_REACHABILITY_GRAPH
                .lines()
                .any(|actual| actual == row),
            "missing reachability row: {row}"
        );
    }
}

#[test]
fn particle_emitter_node_data_accessors_copy_lists_and_clone_atlas_handles() {
    let header = generated("flight_ffi.h");
    let wrappers = generated("ffi_generated.rs");
    let census = generated("ffi_root_census.tsv");
    let fields = [
        "alphas",
        "atlas",
        "colors",
        "ids",
        "particle_count",
        "positions_z",
        "transforms",
        "velocities",
        "world_space",
    ];

    for node in ["ParticleEmitter2D", "ParticleEmitter3D"] {
        for field in fields {
            let row = format!("particleemitter\t{node}.data.{field}\tgenerated\t");
            assert!(census.lines().any(|actual| actual == row), "missing {row}");
        }
    }

    for contract in [
        "Reports the ParticleEmitter2D.data.alphas length",
        "Replaces ParticleEmitter3D.data.ids with a copy",
        "Returns an owned clone of ParticleEmitter2D.data.atlas",
        "Caller owns the return value; call flight_free_texture_atlas_ref when done.",
    ] {
        assert!(header.contains(contract), "missing contract: {contract}");
    }

    let list_getter = wrapper(&wrappers, "flight_get_particle_emitter2_d_alphas");
    assert!(list_getter.contains("ffi_node_concrete::<flight_sdk::ParticleEmitter2D>"));
    assert!(list_getter.contains("value.data.alphas.iter().take(capacity)"));
    let list_setter = wrapper(&wrappers, "flight_set_particle_emitter2_d_alphas");
    let list_copy = list_setter
        .find("ffi_slice_from_raw_parts(values, len) }.to_vec()")
        .unwrap();
    let node_lookup = list_setter.find("ffi_node_handle(node)").unwrap();
    let list_lock = list_setter.find("view.write()").unwrap();
    assert!(list_copy < node_lookup && node_lookup < list_lock);

    let atlas_setter = wrapper(&wrappers, "flight_set_particle_emitter3_d_atlas");
    let kind_check = atlas_setter
        .find("ffi_node_concrete::<flight_sdk::ParticleEmitter3D>")
        .unwrap();
    let atlas_clone = atlas_setter
        .find("value as *const flight_sdk::Ref<flight_sdk::TextureAtlas>")
        .unwrap();
    let atlas_lock = atlas_setter.find("view.write()").unwrap();
    assert!(kind_check < atlas_clone && atlas_clone < atlas_lock);
    let atlas_getter = wrapper(&wrappers, "flight_get_particle_emitter3_d_atlas");
    assert!(atlas_getter.contains("data.atlas.clone()"));
    assert!(atlas_getter.contains("Box::into_raw(Box::new(value))"));
}

#[test]
fn shape_node_data_accessors_clone_refs_and_preserve_morph_binding_ownership() {
    let header = generated("flight_ffi.h");
    let wrappers = generated("ffi_generated.rs");
    let census = generated("ffi_root_census.tsv");

    for root in [
        "MorphShape.data.bounds_state",
        "MorphShape.data.commands",
        "MorphShape.data.morph",
        "MorphShape.data.paint_bindings",
        "MorphShape.data.path",
        "MorphShape.data.path_bindings",
        "MorphShape.data.progress",
        "Scale9Shape.data.bounds_state",
        "Scale9Shape.data.commands",
        "Scale9Shape.data.scale9_grid",
        "Shape.data.bounds_state",
        "Shape.data.commands",
    ] {
        let row = format!("shape\t{root}\tgenerated\t");
        assert!(census.lines().any(|actual| actual == row), "missing {row}");
    }
    for accessor in [
        "FlightMorphShapePaintBindings * flight_get_morph_shape_paint_bindings(",
        "FlightMorphShapePathBindings * flight_get_morph_shape_path_bindings(",
        "flight_free_morph_shape_paint_bindings(",
        "flight_free_morph_shape_path_bindings(",
    ] {
        assert!(
            header.contains(accessor),
            "missing typed accessor: {accessor}"
        );
    }

    for contract in [
        "Returns an owned clone of Shape.data.bounds_state",
        "call flight_free_shape_bounds_state_ref when done",
        "Returns an owned clone of MorphShape.data.path",
        "call flight_free_path_ref when done",
        "Returns MorphShape.data.progress",
    ] {
        assert!(header.contains(contract), "missing contract: {contract}");
    }

    let state_setter = wrapper(&wrappers, "flight_set_scale9_shape_bounds_state");
    let state_kind = state_setter
        .find("ffi_node_concrete::<flight_sdk::Scale9Shape>")
        .unwrap();
    let state_clone = state_setter
        .find("value as *const flight_sdk::Ref<flight_sdk::ShapeBoundsState>")
        .unwrap();
    let state_lock = state_setter.find("view.write()").unwrap();
    assert!(state_kind < state_clone && state_clone < state_lock);

    let path_setter = wrapper(&wrappers, "flight_set_morph_shape_path");
    assert!(path_setter.contains("ffi_node_concrete::<flight_sdk::MorphShape>"));
    assert!(path_setter.contains("flight_sdk::Ref<flight_sdk::Path>"));
    let progress_setter = wrapper(&wrappers, "flight_set_morph_shape_progress");
    assert!(progress_setter.contains("ffi_node_concrete::<flight_sdk::MorphShape>"));
    assert!(progress_setter.contains("flight_sdk::set_morph_shape_progress"));
}

#[test]
fn generic_node_roots_have_concrete_owned_producer_coverage() {
    let census = generated("ffi_root_census.tsv");
    let residual = generated("ffi_root_census_residual.tsv");
    let graph = generated("ffi_reachability_graph.tsv");
    let header = generated("flight_ffi.h");
    let wrappers = generated("ffi_generated.rs");
    for (package, root, symbol, concrete_call, projection) in [
        (
            "node",
            "createNode",
            "flight_create_node",
            "create_node::<flight_sdk::NodeFields>(kind)",
            "ffi_node_from_concrete(node)",
        ),
        (
            "scene2d",
            "createNode2D",
            "flight_create_node2d",
            "create_node2d::<flight_sdk::DisplayObject>(kind, None)",
            "ffi_node_from_concrete_2d(node)",
        ),
        (
            "scene3d",
            "createNode3D",
            "flight_create_node3d",
            "create_node3d::<flight_sdk::scene3d::contract::Node3DFields>(Some(kind))",
            "ffi_node_from_concrete_3d(node)",
        ),
    ] {
        let row = format!("{package}\t{root}\tgenerated\t");
        assert!(census.lines().any(|actual| actual == row), "missing {row}");
        assert!(
            !residual
                .lines()
                .any(|actual| actual.starts_with(&format!("{package}\t{root}\t"))),
            "{package} {root} retained an actionable row after its concrete projection"
        );
        let declaration = format!("FlightNode * {symbol}(");
        assert!(header.contains(&declaration), "missing {declaration}");
        let body = wrapper(&wrappers, symbol);
        assert!(
            body.contains(concrete_call),
            "{symbol} lost {concrete_call}"
        );
        assert!(body.contains(projection), "{symbol} lost {projection}");
        assert!(
            graph
                .lines()
                .any(|actual| actual == format!("function|{symbol}|surface|reachable|-")),
            "{symbol} is not reachable"
        );
        assert!(
            graph
                .lines()
                .any(|actual| actual == format!("produce|{symbol}|Box<FlightNode>")),
            "{symbol} is not an owned FlightNode producer"
        );
    }
}

#[test]
fn bitmap_text_node_data_getters_match_sdk_setter_contracts() {
    let header = generated("flight_ffi.h");
    let wrappers = generated("ffi_generated.rs");
    let census = generated("ffi_root_census.tsv");

    for field in [
        "align",
        "ellipsis",
        "glyph_source",
        "letter_spacing",
        "line_height",
        "max_lines",
        "text",
        "wrap_width",
    ] {
        let row = format!("bitmaptext\tBitmapText.data.{field}\tgenerated\t");
        assert!(census.lines().any(|actual| actual == row), "missing {row}");
    }

    for contract in [
        "Returns an owned copy of BitmapText.data.ellipsis",
        "Returns an owned copy of BitmapText.data.text",
        "Release it with flight_free_string",
        "Returns an owned clone of BitmapText.data.glyph_source",
        "call flight_free_glyph_source_ref when done",
        "Returns BitmapText.data.max_lines, or -1 when absent",
        "Returns BitmapText.data.wrap_width, or NaN when absent",
    ] {
        assert!(header.contains(contract), "missing contract: {contract}");
    }

    let align = wrapper(&wrappers, "flight_get_bitmap_text_align");
    assert!(align.contains("data.align as u32"));
    let ellipsis = wrapper(&wrappers, "flight_get_bitmap_text_ellipsis");
    assert!(ellipsis.contains("data.ellipsis.clone()"));
    assert!(ellipsis.contains("CString::new(text)"));
    let glyph_source = wrapper(&wrappers, "flight_get_bitmap_text_glyph_source");
    assert!(glyph_source.contains("data.glyph_source.clone()"));
    assert!(glyph_source.contains("Box::into_raw(Box::new(value))"));
    let max_lines = wrapper(&wrappers, "flight_get_bitmap_text_max_lines");
    assert!(max_lines.contains("value.map_or(-1"));
    assert!(max_lines.contains("i64::try_from(value).unwrap_or(i64::MAX)"));
    let wrap_width = wrapper(&wrappers, "flight_get_bitmap_text_wrap_width");
    assert!(wrap_width.contains("value.unwrap_or(f32::NAN)"));

    let align_setter = wrapper(&wrappers, "flight_set_bitmap_text_align");
    assert!(align_setter.contains("flight_sdk::set_bitmap_text_align"));
    let glyph_setter = wrapper(&wrappers, "flight_set_bitmap_text_glyph_source");
    assert!(glyph_setter.contains("flight_sdk::set_bitmap_text_glyph_source"));
    assert!(glyph_setter.contains("Ref<flight_sdk::GlyphSource>"));
    let max_lines_setter = wrapper(&wrappers, "flight_set_bitmap_text_max_lines");
    assert!(max_lines_setter.contains("if max_lines < 0 { None }"));
    let wrap_width_setter = wrapper(&wrappers, "flight_set_bitmap_text_wrap_width");
    assert!(wrap_width_setter.contains("if wrap_width.is_nan() { None }"));
}

#[test]
fn tilemap_node_data_accessors_include_the_shared_material_list() {
    let header = generated("flight_ffi.h");
    let wrappers = generated("ffi_generated.rs");
    let census = generated("ffi_root_census.tsv");

    for field in [
        "atlas",
        "columns",
        "material_data",
        "rows",
        "tile_height",
        "tile_width",
        "tiles",
    ] {
        let row = format!("tilemap\tTilemap.data.{field}\tgenerated\t");
        assert!(census.lines().any(|actual| actual == row), "missing {row}");
    }
    for contract in [
        "Returns an owned clone of Tilemap.data.atlas",
        "call flight_free_texture_atlas_ref when done",
        "Returns Tilemap.data.columns",
        "Reports the Tilemap.data.tiles length",
    ] {
        assert!(header.contains(contract), "missing contract: {contract}");
    }

    let atlas_getter = wrapper(&wrappers, "flight_get_tilemap_atlas");
    assert!(atlas_getter.contains("data.atlas.clone()"));
    assert!(atlas_getter.contains("Box::into_raw(Box::new(value))"));
    let atlas_setter = wrapper(&wrappers, "flight_set_tilemap_atlas");
    let atlas_clone = atlas_setter
        .find("value as *const flight_sdk::Ref<flight_sdk::TextureAtlas>")
        .unwrap();
    let atlas_lock = atlas_setter.find("view.write()").unwrap();
    assert!(atlas_clone < atlas_lock);

    let tiles_getter = wrapper(&wrappers, "flight_get_tilemap_tiles");
    assert!(tiles_getter.contains("value.data.tiles.iter().take(capacity)"));
    let tiles_setter = wrapper(&wrappers, "flight_set_tilemap_tiles");
    assert!(tiles_setter.contains("flight_sdk::set_tilemap_tiles"));
    assert!(tiles_setter.contains("ffi_slice_from_raw_parts(ids_ptr, ids_len)"));
    let resize = wrapper(&wrappers, "flight_resize_tilemap");
    assert!(resize.contains("flight_sdk::resize_tilemap"));
    for setter in ["flight_set_tilemap_columns", "flight_set_tilemap_rows"] {
        let body = wrapper(&wrappers, setter);
        assert!(body.contains("value.checked_mul(other)"));
        assert!(body.contains("flight_sdk::resize_tilemap"));
        assert!(!body.contains("data.columns = value"));
        assert!(!body.contains("data.rows = value"));
    }
}

#[test]
fn quad_batch_node_data_accessors_preserve_buffer_layout_and_material_identity() {
    let header = generated("flight_ffi.h");
    let wrappers = generated("ffi_generated.rs");
    let census = generated("ffi_root_census.tsv");

    for field in [
        "atlas",
        "ids",
        "instance_count",
        "material_data",
        "transform_type",
        "transforms",
    ] {
        let row = format!("quadbatch\tQuadBatch.data.{field}\tgenerated\t");
        assert!(census.lines().any(|actual| actual == row), "missing {row}");
    }
    for contract in [
        "Returns an owned clone of QuadBatch.data.atlas",
        "call flight_free_texture_atlas_ref when done",
        "Returns QuadBatch.data.instance_count",
        "Returns the QuadBatch.data.transform_type discriminant",
    ] {
        assert!(header.contains(contract), "missing contract: {contract}");
    }

    let atlas_getter = wrapper(&wrappers, "flight_get_quad_batch_atlas");
    assert!(atlas_getter.contains("data.atlas.clone()"));
    assert!(atlas_getter.contains("Box::into_raw(Box::new(value))"));

    let transform_type_getter = wrapper(&wrappers, "flight_get_quad_batch_transform_type");
    assert!(transform_type_getter.contains("data.transform_type as u32"));
    let transform_type_setter = wrapper(&wrappers, "flight_set_quad_batch_transform_type");
    assert!(transform_type_setter.contains("flight_sdk::set_quad_batch_transform_type"));
    let append = wrapper(&wrappers, "flight_append_quad_batch_instance");
    assert!(append.contains("flight_sdk::append_quad_batch_instance"));
    let instance_count_setter = wrapper(&wrappers, "flight_set_quad_batch_instance_count");
    assert!(instance_count_setter.contains("flight_sdk::resize_quad_batch"));
    assert!(!instance_count_setter.contains("data.instance_count = value"));
    for field in ["ids", "transforms"] {
        let body = wrapper(&wrappers, &format!("flight_set_quad_batch_{field}"));
        assert!(body.contains(&format!("len != target.data.{field}.len()")));
        assert!(body.contains("copy_from_slice(values)"));
        assert!(body.contains("local_bounds_id.wrapping_add(1)"));
    }
    assert!(header.contains(
        "FlightNodeMaterialDataList * flight_get_quad_batch_material_data(const FlightNode * arg0);"
    ));
}

#[test]
fn node_consumer_census_has_exact_expected_outcomes() {
    let mut fixture = NODE_CONSUMER_MIGRATION.lines();
    assert_eq!(fixture.next(), Some("format|ffi-node-consumer-migration|1"));
    assert_eq!(
        fixture.next(),
        Some("source|ffi_reachability_graph.tsv|base|f56ed33887f1f426f01fe78d5efacb95fadc9d8f")
    );
    assert_eq!(
        fixture.next(),
        Some("columns|function|base_carrier|expected_outcome")
    );

    let graph_rows: BTreeSet<_> = GENERATED_REACHABILITY_GRAPH.lines().collect();
    let generated_functions: BTreeSet<_> = GENERATED_REACHABILITY_GRAPH
        .lines()
        .filter_map(|line| {
            let mut fields = line.split('|');
            (fields.next()? == "function").then(|| fields.next().unwrap())
        })
        .collect();
    let wrappers = generated("ffi_generated.rs");
    let header = generated("flight_ffi.h");
    let mut names = BTreeSet::new();
    let mut base_carriers = BTreeMap::new();
    let mut outcomes = BTreeMap::new();

    for (index, line) in fixture.enumerate() {
        let fields: Vec<_> = line.split('|').collect();
        assert_eq!(
            fields.len(),
            4,
            "malformed census row {}: {line}",
            index + 4
        );
        assert_eq!(fields[0], "consumer", "malformed census row: {line}");
        let function = fields[1];
        let base_carrier = fields[2];
        let expected = fields[3];
        assert!(
            names.insert(function),
            "duplicate census function: {function}"
        );
        *base_carriers.entry(base_carrier).or_insert(0usize) += 1;
        *outcomes.entry(expected).or_insert(0usize) += 1;

        let old_edge = format!("consume|{function}|{base_carrier}");
        match expected {
            "FlightNode" => {
                assert!(
                    graph_rows.contains(format!("consume|{function}|Box<FlightNode>").as_str()),
                    "{function} did not migrate to FlightNode"
                );
                assert!(!graph_rows.contains(old_edge.as_str()));
            }
            "FlightNodeArray" => {
                assert!(
                    graph_rows
                        .contains(format!("consume|{function}|Box<FlightNodeArray>").as_str()),
                    "{function} did not migrate to FlightNodeArray"
                );
                assert!(!graph_rows.contains(old_edge.as_str()));
            }
            "retired" => {
                assert!(!generated_functions.contains(function));
                assert!(!wrappers.contains(&format!("fn {function}(")));
                assert!(!header.contains(function));
            }
            "FlightNodeOptionalArray" => {
                assert_eq!(function, "flight_create_rive_animation_clips");
                assert_eq!(
                    base_carrier,
                    "*const Option<flight_sdk::Ref<dyn flight_sdk::Node2D>>"
                );
                assert!(
                    graph_rows.contains(format!("consume|{function}|Box<FlightNode>").as_str())
                );
                assert!(!graph_rows.contains(old_edge.as_str()));
                let body = wrapper(&wrappers, function);
                assert!(body.contains("nodes_ptr: *const *const FlightNode"));
                assert!(body.contains("Vec<Option<flight_sdk::Node2DRef>>"));
                assert!(body.contains("if handle.is_null()"));
                assert!(!body.contains("as *const Option<"));
                assert!(header.lines().any(|line| line == "void * flight_create_rive_animation_clips(void * arg0, size_t arg1, void * arg2, const FlightNode * const * arg3, size_t arg4, void * arg5, void * arg6, void * arg7, void * arg8);"));
                assert!(header.contains("Parameter nodes is a borrowed FlightNode pointer array: nodes_ptr may be NULL only when nodes_len is 0; NULL elements become None; every non-NULL element must provide the Node2D view or the function returns its invalid-parameter sentinel without calling the SDK. The array and every handle remain caller-owned and need only stay alive for this call."));
            }
            _ => panic!("unknown census outcome {expected} for {function}"),
        }
    }

    assert_eq!(names.len(), 162);
    assert_eq!(
        base_carriers["Box<flight_sdk::Ref<dyn flight_sdk::Node>>"],
        153
    );
    assert_eq!(
        base_carriers["Box<flight_sdk::Ref<dyn flight_sdk::Node2D>>"],
        8
    );
    assert_eq!(
        base_carriers["*const Option<flight_sdk::Ref<dyn flight_sdk::Node2D>>"],
        1
    );
    assert_eq!(outcomes["FlightNode"], 155);
    assert_eq!(outcomes["FlightNodeArray"], 4);
    assert_eq!(outcomes["retired"], 2);
    assert_eq!(outcomes["FlightNodeOptionalArray"], 1);
}

#[test]
fn node_fields_are_locked_complete_and_setter_collisions_preserve_both_semantics() {
    let header = generated("flight_ffi.h");
    let wrappers = generated("ffi_generated.rs");
    assert!(!header.contains("NodeFields *"));
    assert!(!header.contains("Node2DFields *"));
    assert!(!header.contains("Node3DFields *"));

    for field in ["enabled", "kind", "name"] {
        assert!(
            header.contains(&format!("flight_get_node_{field}(")),
            "missing NodeFields getter for {field}"
        );
        assert!(
            header.contains(&format!("flight_set_node_{field}(")),
            "missing NodeFields setter for {field}"
        );
    }
    for field in [
        "alpha",
        "pivot_x",
        "pivot_y",
        "rotation",
        "scale_x",
        "scale_y",
        "skew_x",
        "skew_y",
        "visible",
        "x",
        "y",
        "blend_mode",
        "clip",
        "material",
        "material_data",
    ] {
        assert!(
            header.contains(&format!("flight_get_node2d_{field}(")),
            "missing Node2DFields getter for {field}"
        );
        assert!(
            header.contains(&format!("flight_set_node2d_{field}(")),
            "missing Node2DFields setter for {field}"
        );
    }
    assert!(header.contains("flight_has_node2d_blend_mode("));
    for field in ["alpha", "visible"] {
        assert!(header.contains(&format!("flight_get_node3d_{field}(")));
        assert!(header.contains(&format!("flight_set_node3d_{field}(")));
    }
    for field in [
        "position_x",
        "position_y",
        "position_z",
        "rotation_x",
        "rotation_y",
        "rotation_z",
        "rotation_w",
        "scale_x",
        "scale_y",
        "scale_z",
    ] {
        assert!(header.contains(&format!("flight_get_node3d_{field}(")));
        assert!(header.contains(&format!("flight_set_node3d_{field}(")));
    }

    for setter in [
        "flight_set_node_name",
        "flight_set_node2d_x",
        "flight_set_node2d_blend_mode",
        "flight_set_node3d_position_x",
    ] {
        let body = wrapper(&wrappers, setter);
        assert!(body.contains(".write()"), "{setter} does not lock");
        assert!(
            !body.contains("invalidate_"),
            "{setter} implicitly invalidates"
        );
    }

    for obsolete in [
        "flight_get_node_fields_",
        "flight_set_node_fields_",
        "flight_get_node2_dfields_",
        "flight_set_node2_dfields_",
        "flight_has_node2_dfields_",
        "flight_get_node3_dfields_",
        "flight_set_node3_dfields_",
    ] {
        assert!(!header.contains(obsolete), "obsolete field ABI {obsolete}");
    }

    for exact in [
        "bool flight_set_node_enabled(FlightNode * arg0, bool arg1);",
        "bool flight_set_node_enabled_field(FlightNode * arg0, bool arg1);",
        "bool flight_set_node2d_x(FlightNode * arg0, double arg1);",
        "bool flight_set_node2d_clip(FlightNode * arg0, void * arg1);",
        "bool flight_set_node3d_alpha(FlightNode * arg0, float arg1);",
        "bool flight_set_node3d_alpha_field(FlightNode * arg0, float arg1);",
        "bool flight_set_node3d_position_x(FlightNode * arg0, double arg1);",
    ] {
        assert!(header.lines().any(|line| line == exact), "missing {exact}");
    }

    let enabled = wrapper(&wrappers, "flight_set_node_enabled");
    assert!(enabled.contains("flight_sdk::set_node_enabled(&node.node, value)"));
    let enabled_field = wrapper(&wrappers, "flight_set_node_enabled_field");
    assert!(enabled_field.contains("node_fields_mut().enabled = value"));
    assert!(!enabled_field.contains("flight_sdk::set_node_enabled"));

    let alpha = wrapper(&wrappers, "flight_set_node3d_alpha");
    assert!(alpha.contains("flight_sdk::set_node3d_alpha(&node.node, value)"));
    let alpha_field = wrapper(&wrappers, "flight_set_node3d_alpha_field");
    assert!(alpha_field.contains("node3d_fields_mut().alpha = value"));
    assert!(!alpha_field.contains("flight_sdk::set_node3d_alpha"));
}

#[test]
fn generated_node_contracts_pin_ownership_sentinels_and_setter_results() {
    let header = generated("flight_ffi.h");
    for contract in [
        "FlightNode is an owned handle containing one shared reference",
        "flight_node_equals compares the underlying allocation, not handle addresses; NULL compares false",
        "FlightNodeArray is the owned node-slice carrier",
        "Appends exactly one shared node reference",
        "Returns -1 when absent, NULL, or wrong-kind; returns -2 for an unknown SDK value",
        "values 0..5 select ADD, DARKEN, LIGHTEN, MULTIPLY, NORMAL, SCREEN",
        "NULL clears the optional name",
        "interior-NUL stored name",
        "Releases a non-NULL owned string returned by flight-ffi",
        "Releases only this owned FlightNode handle and its shared reference",
        "Releases this owned FlightNodeArray and its stored shared references",
        "Calls the SDK set_node_enabled verb, assigning node.enabled and invalidating the node's appearance, local bounds, local content, local transform, parent reference and world bounds",
        "Assigns node.enabled through the handle's write lock without implicit invalidation",
        "Calls the SDK set_node3d_alpha verb, assigning node3d.alpha and invalidating node appearance",
        "Assigns node3d.alpha through the handle's write lock without implicit invalidation",
        "Calls the SDK set_node2d_clip verb and invalidates node appearance",
    ] {
        assert!(
            header.contains(contract),
            "missing generated contract: {contract}"
        );
    }
}

#[test]
fn aliased_ref_only_borrows_compare_allocations_before_locking() {
    let wrappers = generated("ffi_generated.rs");
    let mutable = wrapper(&wrappers, "flight_apply_physics2d_impulse");
    assert!(mutable.contains("std::sync::Arc::ptr_eq(arc_body_a, arc_body_b) { return; }"));
    assert!(mutable.contains("std::sync::Arc::as_ptr(arc_body_a)"));
    assert!(mutable.contains("std::sync::Arc::as_ptr(arc_body_b)"));

    for (name, fallback) in [
        (
            "flight_is_rigid_body2d_pair_awake",
            ".as_deref().unwrap_or(&guard_",
        ),
        (
            "flight_relative_normal_velocity",
            ".as_deref().unwrap_or(&guard_",
        ),
        (
            "flight_is_physics2d_pair_ordered",
            ".as_deref().unwrap_or(&guard_",
        ),
        (
            "flight_default_node_runtime_can_add_child",
            ".as_deref().unwrap_or(&*guard_",
        ),
    ] {
        let body = wrapper(&wrappers, name);
        assert!(
            body.contains("std::sync::Arc::ptr_eq("),
            "{name} omits allocation comparison"
        );
        assert!(
            body.contains("std::sync::Arc::as_ptr("),
            "{name} does not order distinct allocations by identity"
        );
        assert!(
            body.contains(fallback),
            "{name} does not reuse the first read guard"
        );
    }
}

#[test]
fn physics3d_body_alias_borrows_the_shared_ref_handle_without_raw_inner_pointers() {
    let wrappers = generated("ffi_generated.rs");
    let graph = generated("ffi_reachability_graph.tsv");

    for (name, lock) in [
        ("flight_assert_physics_3d_body_not_stepping", ".read()"),
        ("flight_clear_rigid_body_3d_forces", ".write()"),
        ("flight_integrate_rigid_body_3d_pose", ".write()"),
        ("flight_refresh_rigid_body_3d_world_inertia", ".write()"),
        ("flight_get_rigid_body3_d_x", ".read()"),
        ("flight_set_rigid_body3_d_x", ".write()"),
    ] {
        let body = wrapper(&wrappers, name);
        assert!(
            body.contains("flight_sdk::Ref<flight_sdk::RigidBody3D>"),
            "{name} does not borrow the shared RigidBody3D handle"
        );
        assert!(
            body.contains(lock),
            "{name} does not take the expected lock"
        );
        assert!(
            !body.contains("*const flight_sdk::RigidBody3D")
                && !body.contains("*mut flight_sdk::RigidBody3D"),
            "{name} exposes the unlocked inner body"
        );
    }

    let mutable_pair = wrapper(&wrappers, "flight_apply_physics_3d_joint_impulse");
    assert!(mutable_pair.contains("std::sync::Arc::ptr_eq(arc_a, arc_b) { return; }"));
    assert!(mutable_pair.contains("std::sync::Arc::as_ptr(arc_a)"));
    assert!(mutable_pair.contains("std::sync::Arc::as_ptr(arc_b)"));

    let read_pair = wrapper(&wrappers, "flight_is_rigid_body_3d_pair_awake");
    assert!(read_pair.contains("std::sync::Arc::ptr_eq(arc_a, arc_b)"));
    assert!(read_pair.contains("std::sync::Arc::as_ptr(arc_a)"));
    assert!(read_pair.contains("std::sync::Arc::as_ptr(arc_b)"));
    assert!(read_pair.contains(".as_deref().unwrap_or(&guard_"));

    assert!(
        !graph.contains("|*const flight_sdk::RigidBody3D\n")
            && !graph.contains("|*mut flight_sdk::RigidBody3D\n"),
        "reachability graph still publishes unlocked RigidBody3D pointers"
    );
}

#[test]
fn physics3d_ref_lowering_makes_body_consumers_and_accessors_reachable() {
    let graph = generated("ffi_reachability_graph.tsv");
    let census = generated("ffi_root_census.tsv");

    for function in [
        "flight_assert_physics_3d_body_not_stepping",
        "flight_clear_rigid_body_3d_forces",
        "flight_integrate_rigid_body_3d_pose",
        "flight_integrate_rigid_body_3d_velocity",
        "flight_is_rigid_body_3d_pair_awake",
        "flight_refresh_rigid_body_3d_world_inertia",
        "flight_update_rigid_body_3d_mass_data",
        "flight_write_rigid_body_3d_world_center",
        "flight_get_rigid_body3_d_x",
        "flight_set_rigid_body3_d_x",
    ] {
        assert!(
            graph.contains(&format!("function|{function}|surface|reachable|-\n")),
            "RigidBody3D consumer remains unreachable: {function}"
        );
        assert!(
            graph.contains(&format!(
                "consume|{function}|Box<flight_sdk::Ref<flight_sdk::RigidBody3D>>\n"
            )),
            "RigidBody3D consumer lacks its shared-handle edge: {function}"
        );
    }

    for export in [
        "assertPhysics3DBodyNotStepping",
        "clearRigidBody3DForces",
        "integrateRigidBody3DPose",
        "integrateRigidBody3DVelocity",
        "isRigidBody3DPairAwake",
        "refreshRigidBody3DWorldInertia",
        "updateRigidBody3DMassData",
        "writeRigidBody3DWorldCenter",
    ] {
        assert!(
            census
                .lines()
                .any(|line| line == format!("physics3d\t{export}\tgenerated\t")),
            "Physics3D root row was not removed from the residual: {export}"
        );
    }
}

#[test]
fn node_carrier_support_has_no_side_registry_or_leaked_static_state() {
    let wrappers = generated("ffi_generated.rs");
    let support = wrappers
        .split_once("pub struct FfiNodeHandle")
        .unwrap()
        .1
        .split_once("// Caller-owned implementation of the open ShapeBoundsContext trait.")
        .unwrap()
        .0;
    for forbidden in [
        "static ",
        "static mut",
        "OnceLock",
        "thread_local!",
        "lazy_static",
        "Box::leak",
        "transmute",
        "unsafe impl",
    ] {
        assert!(
            !support.contains(forbidden),
            "node carrier support contains {forbidden}"
        );
    }
}

#[test]
fn ref_only_values_borrow_ref_handles_and_no_carrier_is_dual_produced() {
    let wrappers = generated("ffi_generated.rs");
    for name in ["flight_get_clock_elapsed", "flight_set_clock_elapsed"] {
        let body = wrapper(&wrappers, name);
        assert!(body.contains("flight_sdk::Ref<flight_sdk::Clock>"));
        assert!(body.contains(if name.contains("set_") {
            ".write()"
        } else {
            ".read()"
        }));
    }

    assert_eq!(GENERATED_DUAL_REPORT, COMMITTED_DUAL_REPORT);
    let mut types: Vec<_> = GENERATED_DUAL_REPORT
        .lines()
        .skip(1)
        .map(|line| line.split('\t').next().unwrap())
        .collect();
    let original = types.clone();
    types.sort_unstable();
    assert_eq!(
        original, types,
        "dual-produced report must be deterministic"
    );
    assert!(original.is_empty(), "dual-produced carriers: {original:?}");

    // The wgpu cache state reaches C through its value seam as the one plain carrier.
    let cache = wrapper(&wrappers, "flight_create_wgpu_cache_state");
    assert!(cache.contains("-> *mut flight_sdk::WgpuRenderState {"));
    assert!(cache.contains("contract::create_wgpu_cache_state_value("));
    assert!(cache.contains("ffi_claim_wgpu_render_state(owner_state, true)"));
    assert!(!wrappers.contains("flight_sdk::Ref<flight_sdk::WgpuRenderState>"));
    assert!(!wrappers.contains("fn flight_free_wgpu_render_state_ref("));
}

#[test]
fn monomorphized_ref_only_trait_borrows_lock_the_ref_handle() {
    let wrappers = generated("ffi_generated.rs");
    for (name, concrete) in [
        (
            "flight_write_physics2d_joint_reaction__physics2_ddistance_joint",
            "Physics2DDistanceJoint",
        ),
        (
            "flight_write_physics2d_abi_set_joint_command__physics2_dwheel_joint",
            "Physics2DWheelJoint",
        ),
    ] {
        let body = wrapper(&wrappers, name);
        assert!(body.contains(&format!("*const flight_sdk::Ref<flight_sdk::{concrete}>")));
        assert!(body.contains(".read()"));
        assert!(body.contains("as &dyn flight_sdk::Physics2DJoint"));
    }
}

#[test]
fn hashlink_keeps_node_carriers_opaque_bytes() {
    let shim = generated("flight_hl.c");
    for line in [
        "DEFINE_PRIM(_BOOL, flight_node_equals, _BYTES _BYTES);",
        "DEFINE_PRIM(_BYTES, flight_node_array_create, _NO_ARG);",
        "DEFINE_PRIM(_BYTES, flight_node_array_get, _BYTES _I32);",
        "DEFINE_PRIM(_BOOL, flight_node_array_push, _BYTES _BYTES);",
        "DEFINE_PRIM(_BYTES, flight_create_sprite, _NO_ARG);",
        "DEFINE_PRIM(_F64, flight_get_node2d_x, _BYTES);",
        "DEFINE_PRIM(_BOOL, flight_set_node2d_blend_mode, _BYTES _I32 _BOOL);",
        "DEFINE_PRIM(_VOID, flight_get_node_children, _BYTES _BYTES);",
    ] {
        assert!(shim.lines().any(|actual| actual == line), "missing {line}");
    }
}
