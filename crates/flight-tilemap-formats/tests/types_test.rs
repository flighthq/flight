//! flight-compiler: rust-only

use flight_tilemap_formats::*;

mod create_tiled_map {
    use super::*;

    #[test]
    fn creates_an_empty_authorable_orthogonal_map() {
        let map = create_tiled_map();
        assert_eq!(map.version, "1.0");
        assert_eq!(map.orientation, TiledOrientation::Orthogonal);
        assert_eq!(map.render_order, TiledRenderOrder::RightDown);
        assert_eq!((map.width, map.height), (0, 0));
        assert!(map.layers.is_empty());
        assert!(map.tilesets.is_empty());
        assert!(map.properties.is_empty());
    }
}

mod create_tiled_tileset {
    use super::*;

    #[test]
    fn creates_an_empty_authorable_tileset() {
        let tileset = create_tiled_tileset();
        assert_eq!(tileset.object_alignment, TiledObjectAlignment::Unspecified);
        assert_eq!((tileset.tile_width, tileset.tile_height), (0, 0));
        assert!(tileset.image.is_none());
        assert!(tileset.tiles.is_empty());
        assert!(tileset.properties.is_empty());
    }
}

mod get_tiled_compression_str {
    use super::*;

    #[test]
    fn returns_gzip() {
        assert_eq!(get_tiled_compression_str(&TiledCompression::Gzip), "gzip");
    }
}

mod get_tiled_layer_base {
    use super::*;

    #[test]
    fn returns_base_from_tile_layer() {
        let base = TiledLayerBase {
            class: String::new(),
            id: 1,
            name: "test".to_string(),
            offset_x: 0.0,
            offset_y: 0.0,
            opacity: 1.0,
            parallax_x: 1.0,
            parallax_y: 1.0,
            properties: vec![],
            tint_color: None,
            visible: true,
        };
        let layer = TiledLayer::TileLayer(TiledTileLayerData {
            base: base.clone(),
            data: vec![],
            height: 0,
            width: 0,
        });
        assert_eq!(get_tiled_layer_base(&layer).name, "test");
    }
}

mod get_tiled_layer_data_failure_str {
    use super::*;

    #[test]
    fn returns_inflate_failed() {
        assert_eq!(
            get_tiled_layer_data_failure_str(&TiledLayerDataFailure::InflateFailed),
            "inflate-failed"
        );
    }
}

mod get_tiled_layer_type {
    use super::*;

    #[test]
    fn returns_tilelayer() {
        let base = TiledLayerBase {
            class: String::new(),
            id: 1,
            name: String::new(),
            offset_x: 0.0,
            offset_y: 0.0,
            opacity: 1.0,
            parallax_x: 1.0,
            parallax_y: 1.0,
            properties: vec![],
            tint_color: None,
            visible: true,
        };
        let layer = TiledLayer::TileLayer(TiledTileLayerData {
            base,
            data: vec![],
            height: 0,
            width: 0,
        });
        assert_eq!(get_tiled_layer_type(&layer), "tilelayer");
    }
}

mod get_tiled_map_height {
    use super::*;

    #[test]
    fn returns_positive_and_zero_heights_from_parsed_maps() {
        let tall = parse_tiled_tmj(r#"{"height":70003}"#, None, None).unwrap();
        let zero = parse_tiled_tmj(r#"{"height":0}"#, None, None).unwrap();
        assert_eq!(get_tiled_map_height(&tall), 70_003);
        assert_eq!(get_tiled_map_height(&zero), 0);
    }
}

mod get_tiled_map_infinite {
    use super::*;

    #[test]
    fn distinguishes_parsed_finite_and_infinite_maps() {
        let finite = parse_tiled_tmj(r#"{"infinite":false}"#, None, None).unwrap();
        let infinite = parse_tiled_tmj(r#"{"infinite":true}"#, None, None).unwrap();
        assert!(!get_tiled_map_infinite(&finite));
        assert!(get_tiled_map_infinite(&infinite));
    }
}

mod get_tiled_map_optional_background_color {
    use super::*;

    #[test]
    fn preserves_present_and_absent_background_colors() {
        let white = parse_tiled_tmj(r##"{"backgroundcolor":"#ffffffff"}"##, None, None).unwrap();
        let absent = parse_tiled_tmj("{}", None, None).unwrap();
        assert_eq!(
            get_tiled_map_optional_background_color(&white),
            Some(u32::MAX)
        );
        assert_eq!(get_tiled_map_optional_background_color(&absent), None);
    }
}

mod get_tiled_map_optional_hex_side_length {
    use super::*;

    #[test]
    fn preserves_present_and_absent_hex_side_lengths() {
        let hexagonal = parse_tiled_tmj(
            r#"{"orientation":"hexagonal","hexsidelength":9}"#,
            None,
            None,
        )
        .unwrap();
        let orthogonal = parse_tiled_tmj(r#"{"orientation":"orthogonal"}"#, None, None).unwrap();
        assert_eq!(get_tiled_map_optional_hex_side_length(&hexagonal), Some(9));
        assert_eq!(get_tiled_map_optional_hex_side_length(&orthogonal), None);
    }
}

mod get_tiled_map_optional_stagger_axis {
    use super::*;

    #[test]
    fn preserves_present_and_absent_stagger_axes() {
        let staggered = parse_tiled_tmj(
            r#"{"orientation":"staggered","staggeraxis":"x","staggerindex":"odd"}"#,
            None,
            None,
        )
        .unwrap();
        let orthogonal = parse_tiled_tmj(r#"{"orientation":"orthogonal"}"#, None, None).unwrap();
        assert_eq!(
            get_tiled_map_optional_stagger_axis(&staggered),
            Some(TiledStaggerAxis::X)
        );
        assert_eq!(get_tiled_map_optional_stagger_axis(&orthogonal), None);
    }
}

mod get_tiled_map_optional_stagger_index {
    use super::*;

    #[test]
    fn preserves_present_and_absent_stagger_indices() {
        let staggered = parse_tiled_tmj(
            r#"{"orientation":"staggered","staggeraxis":"y","staggerindex":"even"}"#,
            None,
            None,
        )
        .unwrap();
        let orthogonal = parse_tiled_tmj(r#"{"orientation":"orthogonal"}"#, None, None).unwrap();
        assert_eq!(
            get_tiled_map_optional_stagger_index(&staggered),
            Some(TiledStaggerIndex::Even)
        );
        assert_eq!(get_tiled_map_optional_stagger_index(&orthogonal), None);
    }
}

mod get_tiled_map_optional_tiled_version {
    use super::*;

    #[test]
    fn preserves_present_and_absent_tiled_versions() {
        let present = parse_tiled_tmj(
            r#"{"version":"1.10","tiledversion":"1.11.2-\u03b2"}"#,
            None,
            None,
        )
        .unwrap();
        let absent = parse_tiled_tmj(r#"{"version":"1.10"}"#, None, None).unwrap();
        assert_eq!(
            get_tiled_map_optional_tiled_version(&present),
            Some("1.11.2-β")
        );
        assert_eq!(get_tiled_map_optional_tiled_version(&absent), None);
    }
}

mod get_tiled_map_orientation {
    use super::*;

    #[test]
    fn returns_the_orientation_recorded_by_the_parser() {
        let isometric = parse_tiled_tmj(r#"{"orientation":"isometric"}"#, None, None).unwrap();
        assert_eq!(
            get_tiled_map_orientation(&isometric),
            TiledOrientation::Isometric
        );

        let staggered = parse_tiled_tmj(r#"{"orientation":"staggered"}"#, None, None).unwrap();
        assert_eq!(
            get_tiled_map_orientation(&staggered),
            TiledOrientation::Staggered
        );
    }
}

mod get_tiled_map_render_order {
    use super::*;

    #[test]
    fn returns_the_render_order_recorded_by_the_parser() {
        let right_up = parse_tiled_tmj(r#"{"renderorder":"right-up"}"#, None, None).unwrap();
        assert_eq!(
            get_tiled_map_render_order(&right_up),
            TiledRenderOrder::RightUp
        );

        let left_down = parse_tiled_tmj(r#"{"renderorder":"left-down"}"#, None, None).unwrap();
        assert_eq!(
            get_tiled_map_render_order(&left_down),
            TiledRenderOrder::LeftDown
        );
    }
}

mod get_tiled_map_tile_height {
    use super::*;

    #[test]
    fn returns_positive_and_zero_tile_heights_from_parsed_maps() {
        let tall = parse_tiled_tmj(r#"{"tileheight":70007}"#, None, None).unwrap();
        let zero = parse_tiled_tmj(r#"{"tileheight":0}"#, None, None).unwrap();
        assert_eq!(get_tiled_map_tile_height(&tall), 70_007);
        assert_eq!(get_tiled_map_tile_height(&zero), 0);
    }
}

mod get_tiled_map_tile_width {
    use super::*;

    #[test]
    fn returns_positive_and_zero_tile_widths_from_parsed_maps() {
        let wide = parse_tiled_tmj(r#"{"tilewidth":70005}"#, None, None).unwrap();
        let zero = parse_tiled_tmj(r#"{"tilewidth":0}"#, None, None).unwrap();
        assert_eq!(get_tiled_map_tile_width(&wide), 70_005);
        assert_eq!(get_tiled_map_tile_width(&zero), 0);
    }
}

mod get_tiled_map_version {
    use super::*;

    #[test]
    fn returns_the_version_recorded_by_the_parser() {
        let map = parse_tiled_tmj(
            r#"{"version":"1.10.2-\u03b2","tiledversion":"1.11.0"}"#,
            None,
            None,
        )
        .unwrap();
        assert_eq!(get_tiled_map_version(&map), "1.10.2-β");
    }
}

mod get_tiled_map_width {
    use super::*;

    #[test]
    fn returns_positive_and_zero_widths_from_parsed_maps() {
        let wide = parse_tiled_tmj(r#"{"width":70001}"#, None, None).unwrap();
        let zero = parse_tiled_tmj(r#"{"width":0}"#, None, None).unwrap();
        assert_eq!(get_tiled_map_width(&wide), 70_001);
        assert_eq!(get_tiled_map_width(&zero), 0);
    }
}

mod get_tiled_object_alignment_str {
    use super::*;

    #[test]
    fn returns_center() {
        assert_eq!(
            get_tiled_object_alignment_str(&TiledObjectAlignment::Center),
            "center"
        );
    }
}

mod get_tiled_orientation_str {
    use super::*;

    #[test]
    fn returns_orthogonal() {
        assert_eq!(
            get_tiled_orientation_str(&TiledOrientation::Orthogonal),
            "orthogonal"
        );
    }
}

mod get_tiled_property_type_str {
    use super::*;

    #[test]
    fn returns_string() {
        assert_eq!(
            get_tiled_property_type_str(&TiledPropertyType::String),
            "string"
        );
    }
}

mod get_tiled_render_order_str {
    use super::*;

    #[test]
    fn returns_right_down() {
        assert_eq!(
            get_tiled_render_order_str(&TiledRenderOrder::RightDown),
            "right-down"
        );
    }
}

mod get_tiled_stagger_axis_str {
    use super::*;

    #[test]
    fn returns_x() {
        assert_eq!(get_tiled_stagger_axis_str(&TiledStaggerAxis::X), "x");
    }
}

mod get_tiled_stagger_index_str {
    use super::*;

    #[test]
    fn returns_even() {
        assert_eq!(
            get_tiled_stagger_index_str(&TiledStaggerIndex::Even),
            "even"
        );
    }
}

mod get_tiled_tileset_columns {
    use super::*;

    #[test]
    fn copies_positive_and_zero_column_counts_from_parsed_tilesets() {
        let positive = parse_tiled_tileset_json(r#"{"columns":70009}"#, None, None).unwrap();
        let zero = parse_tiled_tileset_json(r#"{"columns":0}"#, None, None).unwrap();
        let positive_columns: i32 = get_tiled_tileset_columns(&positive);
        let zero_columns: i32 = get_tiled_tileset_columns(&zero);
        drop(positive);
        drop(zero);
        assert_eq!(positive_columns, 70_009);
        assert_eq!(zero_columns, 0);
    }
}

mod get_tiled_tileset_image_height {
    use super::*;

    #[test]
    fn copies_positive_and_zero_image_heights_from_parsed_tilesets() {
        let positive =
            parse_tiled_tileset_json(r#"{"imageheight":70011,"tileheight":32}"#, None, None)
                .unwrap();
        let zero =
            parse_tiled_tileset_json(r#"{"imageheight":0,"tileheight":32}"#, None, None).unwrap();
        let positive_height: i32 = get_tiled_tileset_image_height(&positive);
        let zero_height: i32 = get_tiled_tileset_image_height(&zero);
        drop(positive);
        drop(zero);
        assert_eq!(positive_height, 70_011);
        assert_eq!(zero_height, 0);
    }
}

mod get_tiled_tileset_image_width {
    use super::*;

    #[test]
    fn copies_positive_and_zero_image_widths_from_parsed_tilesets() {
        let positive =
            parse_tiled_tileset_json(r#"{"imagewidth":70013,"tilewidth":32}"#, None, None).unwrap();
        let zero =
            parse_tiled_tileset_json(r#"{"imagewidth":0,"tilewidth":32}"#, None, None).unwrap();
        let positive_width: i32 = get_tiled_tileset_image_width(&positive);
        let zero_width: i32 = get_tiled_tileset_image_width(&zero);
        drop(positive);
        drop(zero);
        assert_eq!(positive_width, 70_013);
        assert_eq!(zero_width, 0);
    }
}

mod get_tiled_tileset_margin {
    use super::*;

    #[test]
    fn copies_positive_and_zero_margins_from_parsed_tilesets() {
        let positive =
            parse_tiled_tileset_json(r#"{"margin":70015,"spacing":2}"#, None, None).unwrap();
        let zero = parse_tiled_tileset_json(r#"{"margin":0,"spacing":2}"#, None, None).unwrap();
        let positive_margin: i32 = get_tiled_tileset_margin(&positive);
        let zero_margin: i32 = get_tiled_tileset_margin(&zero);
        drop(positive);
        drop(zero);
        assert_eq!(positive_margin, 70_015);
        assert_eq!(zero_margin, 0);
    }
}

mod get_tiled_tileset_object_alignment {
    use super::*;

    #[test]
    fn copies_explicit_and_default_object_alignments_from_parsed_tilesets() {
        let explicit =
            parse_tiled_tileset_json(r#"{"objectalignment":"bottomright"}"#, None, None).unwrap();
        let omitted = parse_tiled_tileset_json("{}", None, None).unwrap();
        let explicit_alignment = get_tiled_tileset_object_alignment(&explicit);
        let default_alignment = get_tiled_tileset_object_alignment(&omitted);
        drop(explicit);
        drop(omitted);
        assert_eq!(explicit_alignment, TiledObjectAlignment::BottomRight);
        assert_eq!(default_alignment, TiledObjectAlignment::Unspecified);
    }
}

mod get_tiled_tileset_name {
    use super::*;

    #[test]
    fn returns_the_unicode_name_recorded_by_the_parser() {
        let tileset =
            parse_tiled_tileset_json(r#"{"name":"Caf\u00e9 \u5c71"}"#, None, None).unwrap();
        assert_eq!(get_tiled_tileset_name(&tileset), "Café 山");
    }
}

mod get_tiled_tileset_optional_image {
    use super::*;

    #[test]
    fn preserves_present_and_absent_image_paths_from_parsed_tilesets() {
        let present =
            parse_tiled_tileset_json(r#"{"image":"tiles/\u5c71-\u03b2.png"}"#, None, None).unwrap();
        let absent = parse_tiled_tileset_json("{}", None, None).unwrap();
        assert_eq!(
            get_tiled_tileset_optional_image(&present),
            Some("tiles/山-β.png")
        );
        assert_eq!(get_tiled_tileset_optional_image(&absent), None);
    }
}

mod get_tiled_tileset_ref_first_gid {
    use super::*;

    #[test]
    fn copies_the_first_gid_from_a_parsed_map_tileset_reference() {
        let map = parse_tiled_tmj(
            r#"{"tilesets":[{"firstgid":70029,"source":"atlas.tsj"}]}"#,
            None,
            None,
        )
        .unwrap();
        let tileset_ref = get_tiled_tileset_ref_for_gid(&map, 70_030).unwrap();
        let first_gid: i32 = get_tiled_tileset_ref_first_gid(tileset_ref);
        drop(map);
        assert_eq!(first_gid, 70_029);
    }
}

mod get_tiled_tileset_ref_optional_source {
    use super::*;

    #[test]
    fn preserves_present_and_absent_sources_from_parsed_map_tileset_references() {
        let map = parse_tiled_tmj(
            concat!(
                r#"{"tilesets":[{"firstgid":1,"source":"tiles/\u5c71-\u03b2.tsj"},"#,
                r#"{"firstgid":8,"name":"embedded","tilewidth":32,"tileheight":32}]}"#,
            ),
            None,
            None,
        )
        .unwrap();
        let external = get_tiled_tileset_ref_for_gid(&map, 1).unwrap();
        let embedded = get_tiled_tileset_ref_for_gid(&map, 8).unwrap();
        assert_eq!(
            get_tiled_tileset_ref_optional_source(external),
            Some("tiles/山-β.tsj")
        );
        assert_eq!(get_tiled_tileset_ref_optional_source(embedded), None);
    }
}

mod get_tiled_tileset_ref_optional_tileset {
    use super::*;

    #[test]
    fn borrows_the_embedded_tileset_from_a_parsed_map_reference() {
        let map = parse_tiled_tmj(
            concat!(
                r#"{"tilesets":[{"firstgid":1,"source":"atlas.tsj"},"#,
                r#"{"firstgid":8,"name":"embedded","tilewidth":32,"tileheight":32,"columns":70031}]}"#,
            ),
            None,
            None,
        )
        .unwrap();
        let external = get_tiled_tileset_ref_for_gid(&map, 1).unwrap();
        let embedded = get_tiled_tileset_ref_for_gid(&map, 8).unwrap();
        assert!(get_tiled_tileset_ref_optional_tileset(external).is_none());
        let tileset = get_tiled_tileset_ref_optional_tileset(embedded).unwrap();
        assert_eq!(get_tiled_tileset_columns(tileset), 70_031);
    }
}

mod get_tiled_tileset_spacing {
    use super::*;

    #[test]
    fn copies_positive_and_zero_spacing_from_parsed_tilesets() {
        let positive =
            parse_tiled_tileset_json(r#"{"spacing":70017,"margin":2}"#, None, None).unwrap();
        let zero = parse_tiled_tileset_json(r#"{"spacing":0,"margin":2}"#, None, None).unwrap();
        let positive_spacing: i32 = get_tiled_tileset_spacing(&positive);
        let zero_spacing: i32 = get_tiled_tileset_spacing(&zero);
        drop(positive);
        drop(zero);
        assert_eq!(positive_spacing, 70_017);
        assert_eq!(zero_spacing, 0);
    }
}

mod get_tiled_tileset_tile_count {
    use super::*;

    #[test]
    fn copies_positive_and_zero_tile_counts_from_parsed_tilesets() {
        let positive =
            parse_tiled_tileset_json(r#"{"tilecount":70023,"columns":7}"#, None, None).unwrap();
        let zero = parse_tiled_tileset_json(r#"{"tilecount":0,"columns":7}"#, None, None).unwrap();
        let positive_count: i32 = get_tiled_tileset_tile_count(&positive);
        let zero_count: i32 = get_tiled_tileset_tile_count(&zero);
        drop(positive);
        drop(zero);
        assert_eq!(positive_count, 70_023);
        assert_eq!(zero_count, 0);
    }
}

mod get_tiled_tileset_tile_height {
    use super::*;

    #[test]
    fn copies_positive_and_zero_tile_heights_from_parsed_tilesets() {
        let positive =
            parse_tiled_tileset_json(r#"{"tileheight":70025,"imageheight":2}"#, None, None)
                .unwrap();
        let zero =
            parse_tiled_tileset_json(r#"{"tileheight":0,"imageheight":2}"#, None, None).unwrap();
        let positive_height: i32 = get_tiled_tileset_tile_height(&positive);
        let zero_height: i32 = get_tiled_tileset_tile_height(&zero);
        drop(positive);
        drop(zero);
        assert_eq!(positive_height, 70_025);
        assert_eq!(zero_height, 0);
    }
}

mod get_tiled_tileset_tile_offset_x {
    use super::*;

    #[test]
    fn copies_negative_and_zero_horizontal_offsets_from_parsed_tilesets() {
        let negative =
            parse_tiled_tileset_json(r#"{"tileoffset":{"x":-70019,"y":23}}"#, None, None).unwrap();
        let zero =
            parse_tiled_tileset_json(r#"{"tileoffset":{"x":0,"y":23}}"#, None, None).unwrap();
        let negative_offset: i32 = get_tiled_tileset_tile_offset_x(&negative);
        let zero_offset: i32 = get_tiled_tileset_tile_offset_x(&zero);
        drop(negative);
        drop(zero);
        assert_eq!(negative_offset, -70_019);
        assert_eq!(zero_offset, 0);
    }
}

mod get_tiled_tileset_tile_offset_y {
    use super::*;

    #[test]
    fn copies_negative_and_zero_vertical_offsets_from_parsed_tilesets() {
        let negative =
            parse_tiled_tileset_json(r#"{"tileoffset":{"x":23,"y":-70021}}"#, None, None).unwrap();
        let zero =
            parse_tiled_tileset_json(r#"{"tileoffset":{"x":23,"y":0}}"#, None, None).unwrap();
        let negative_offset: i32 = get_tiled_tileset_tile_offset_y(&negative);
        let zero_offset: i32 = get_tiled_tileset_tile_offset_y(&zero);
        drop(negative);
        drop(zero);
        assert_eq!(negative_offset, -70_021);
        assert_eq!(zero_offset, 0);
    }
}

mod get_tiled_tileset_tile_width {
    use super::*;

    #[test]
    fn copies_positive_and_zero_tile_widths_from_parsed_tilesets() {
        let positive =
            parse_tiled_tileset_json(r#"{"tilewidth":70027,"imagewidth":2}"#, None, None).unwrap();
        let zero =
            parse_tiled_tileset_json(r#"{"tilewidth":0,"imagewidth":2}"#, None, None).unwrap();
        let positive_width: i32 = get_tiled_tileset_tile_width(&positive);
        let zero_width: i32 = get_tiled_tileset_tile_width(&zero);
        drop(positive);
        drop(zero);
        assert_eq!(positive_width, 70_027);
        assert_eq!(zero_width, 0);
    }
}
