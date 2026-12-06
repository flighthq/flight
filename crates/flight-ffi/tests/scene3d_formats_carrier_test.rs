//! Focused reachability proofs for scene3d-formats carrier families.

use std::fs;
use std::path::Path;

fn generated(name: &str) -> String {
    return fs::read_to_string(Path::new(env!("OUT_DIR")).join(name)).unwrap();
}

#[test]
fn collada_carriers_unlock_counting_and_decoder_parse() {
    let wrappers = generated("ffi_generated.rs");
    let header = generated("flight_ffi.h");
    let graph = generated("ffi_reachability_graph.tsv");
    let census = generated("ffi_root_census.tsv");

    assert!(wrappers.contains("fn flight_clone_collada_animation_decoder("));
    assert!(wrappers.contains("COLLADA_ANIMATION_DECODER.clone()"));
    assert!(wrappers.contains("fn flight_vec_collada_element_count_create("));
    assert!(wrappers.contains("fn flight_vec_collada_element_count_get("));
    assert!(header.contains("flight_free_collada_element_decoder_ref"));
    assert!(header.contains("flight_vec_collada_element_count_free"));

    for row in [
        "function|flight_clone_collada_animation_decoder|support|reachable|-",
        "produce|flight_clone_collada_animation_decoder|Box<flight_sdk::Ref<flight_sdk::ColladaElementDecoder>>",
        "function|flight_vec_collada_element_count_create|support|reachable|-",
        "produce|flight_vec_collada_element_count_create|Box<FfiVecHandle<flight_sdk::ColladaElementCount>>",
        "function|flight_collect_collada_element_counts|surface|reachable|-",
        "function|flight_parse_collada_with_decoders|surface|reachable|-",
    ] {
        assert!(graph.lines().any(|actual| actual == row), "missing {row}");
    }

    for root in ["collectColladaElementCounts", "parseColladaWithDecoders"] {
        let row = format!("scene3d-formats\t{root}\tgenerated\t");
        assert!(census.lines().any(|actual| actual == row), "missing {row}");
    }
}

#[test]
fn gltf_draco_registry_unlocks_decoder_slot_consumers() {
    let wrappers = generated("ffi_generated.rs");
    let header = generated("flight_ffi.h");
    let graph = generated("ffi_reachability_graph.tsv");
    let census = generated("ffi_root_census.tsv");

    assert!(wrappers.contains("fn flight_create_gltf_draco_registry("));
    assert!(wrappers.contains("GltfDracoRegistry { decoder: None }"));
    assert!(wrappers.contains("fn flight_create_gltf_draco_mesh_ref("));
    assert!(wrappers.contains(
        "decoder_fn: Option<extern \"C\" fn(*mut std::ffi::c_void, *const flight_sdk::ArrayBufferView, *const std::ffi::c_void) -> *mut flight_sdk::Ref<flight_sdk::GltfDracoMesh>>"
    ));
    assert!(wrappers.contains("flight_read_array_buffer_view_bytes"));
    assert!(wrappers.contains("flight_get_gltf_draco_attribute_id("));
    assert!(wrappers.contains("fn flight_set_gltf_import_options_draco_registry("));
    assert!(wrappers.contains("fn flight_get_scene3_ddocument_mesh_vertex_position("));
    assert!(header.contains("flight_create_gltf_draco_registry"));
    assert!(header.contains("flight_free_gltf_draco_registry"));
    assert!(header.contains("flight_create_gltf_draco_mesh_ref"));
    assert!(header.contains("flight_set_gltf_draco_mesh_attribute"));
    assert!(header.contains("flight_set_gltf_draco_mesh_indices"));
    assert!(header.contains("flight_set_gltf_import_options_draco_registry"));
    assert!(header.contains("flight_get_scene3_ddocument_mesh_count"));
    assert!(header.contains("flight_get_scene3_ddocument_mesh_vertex_count"));
    assert!(header.contains("flight_get_scene3_ddocument_mesh_index_count"));
    assert!(header.contains("flight_get_scene3_ddocument_mesh_vertex_position"));

    for row in [
        "function|flight_create_gltf_draco_registry|support|reachable|-",
        "produce|flight_create_gltf_draco_registry|Box<flight_sdk::GltfDracoRegistry>",
        "function|flight_create_gltf_draco_mesh_ref|support|reachable|-",
        "produce|flight_create_gltf_draco_mesh_ref|Box<flight_sdk::Ref<flight_sdk::GltfDracoMesh>>",
        "function|flight_get_gltf_draco_decoder|surface|reachable|-",
        "function|flight_has_gltf_draco_decoder|surface|reachable|-",
        "function|flight_register_gltf_draco_decoder|surface|reachable|-",
        "function|flight_unregister_gltf_draco_decoder|surface|reachable|-",
        "function|flight_free_gltf_draco_registry|support|reachable|-",
        "function|flight_set_gltf_import_options_draco_registry|support|reachable|-",
        "consume|flight_set_gltf_import_options_draco_registry|Box<flight_sdk::GltfDracoRegistry>",
        "consume|flight_set_gltf_import_options_draco_registry|Box<flight_sdk::GltfImportOptions>",
        "function|flight_get_scene3_ddocument_mesh_count|support|reachable|-",
        "consume|flight_get_scene3_ddocument_mesh_count|Box<flight_sdk::Ref<flight_sdk::Scene3DDocument>>",
        "function|flight_get_scene3_ddocument_mesh_vertex_count|support|reachable|-",
        "function|flight_get_scene3_ddocument_mesh_index_count|support|reachable|-",
        "function|flight_get_scene3_ddocument_mesh_vertex_position|support|reachable|-",
    ] {
        assert!(graph.lines().any(|actual| actual == row), "missing {row}");
    }

    for root in [
        "getGltfDracoDecoder",
        "hasGltfDracoDecoder",
        "registerGltfDracoDecoder",
        "unregisterGltfDracoDecoder",
    ] {
        let row = format!("scene3d-formats\t{root}\tgenerated\t");
        assert!(census.lines().any(|actual| actual == row), "missing {row}");
    }
}

#[test]
fn gltf_handler_refs_unlock_direct_registrars() {
    let wrappers = generated("ffi_generated.rs");
    let header = generated("flight_ffi.h");
    let graph = generated("ffi_reachability_graph.tsv");
    let census = generated("ffi_root_census.tsv");

    assert!(wrappers.contains("fn flight_clone_gltf_animations_core_feature_handler("));
    assert!(wrappers.contains("GLTF_ANIMATIONS_CORE_FEATURE_HANDLER.clone()"));
    assert!(wrappers.contains("fn flight_clone_gltf_unlit_extension_handler("));
    assert!(wrappers.contains("GLTF_UNLIT_EXTENSION_HANDLER.clone()"));
    assert!(header.contains("flight_free_gltf_core_feature_handler_ref"));
    assert!(header.contains("flight_free_gltf_extension_handler_ref"));

    for row in [
        "function|flight_clone_gltf_animations_core_feature_handler|support|reachable|-",
        "produce|flight_clone_gltf_animations_core_feature_handler|Box<flight_sdk::Ref<flight_sdk::GltfCoreFeatureHandler>>",
        "function|flight_clone_gltf_unlit_extension_handler|support|reachable|-",
        "produce|flight_clone_gltf_unlit_extension_handler|Box<flight_sdk::Ref<flight_sdk::GltfExtensionHandler>>",
        "function|flight_register_gltf_core_feature_handler|surface|reachable|-",
        "function|flight_register_gltf_extension_handler|surface|reachable|-",
    ] {
        assert!(graph.lines().any(|actual| actual == row), "missing {row}");
    }

    for root in [
        "registerGltfCoreFeatureHandler",
        "registerGltfExtensionHandler",
    ] {
        let row = format!("scene3d-formats\t{root}\tgenerated\t");
        assert!(census.lines().any(|actual| actual == row), "missing {row}");
    }
}

#[test]
fn gltf_json_sources_and_handler_slices_reach_real_importers() {
    let wrappers = generated("ffi_generated.rs");
    let header = generated("flight_ffi.h");
    let graph = generated("ffi_reachability_graph.tsv");
    let census = generated("ffi_root_census.tsv");

    assert!(wrappers.contains("let ffi_gltf_source = flight_sdk::GltfSource::Json("));
    assert!(wrappers.contains("fn flight_get_scene3_ddocument_camera_count("));
    for function in [
        "flight_collect_gltf_features",
        "flight_create_scene3d_from_gltf",
        "flight_create_scene3d_from_gltf_with_core_feature_handlers",
        "flight_create_scene3ds_from_gltf",
        "flight_parse_gltf",
        "flight_parse_gltf_requirements",
        "flight_parse_gltf_with_core_feature_handlers",
        "flight_get_scene3_ddocument_camera_count",
        "flight_get_scene3_d_root_child_count",
    ] {
        assert!(header.contains(function), "missing {function}");
    }

    for function in [
        "flight_collect_gltf_features",
        "flight_create_scene3d_from_gltf",
        "flight_create_scene3d_from_gltf_with_core_feature_handlers",
        "flight_create_scene3ds_from_gltf",
        "flight_parse_gltf",
        "flight_parse_gltf_requirements",
        "flight_parse_gltf_with_core_feature_handlers",
    ] {
        let row = format!("function|{function}|surface|reachable|-");
        assert!(graph.lines().any(|actual| actual == row), "missing {row}");
    }
    for function in [
        "flight_get_scene3_ddocument_camera_count",
        "flight_get_scene3_d_root_child_count",
    ] {
        let row = format!("function|{function}|support|reachable|-");
        assert!(graph.lines().any(|actual| actual == row), "missing {row}");
    }

    for root in [
        "collectGltfFeatures",
        "createScene3DFromGltf",
        "createScene3DFromGltfWithCoreFeatureHandlers",
        "createScene3DsFromGltf",
        "parseGltf",
        "parseGltfRequirements",
        "parseGltfWithCoreFeatureHandlers",
    ] {
        let row = format!("scene3d-formats\t{root}\tgenerated\t");
        assert!(census.lines().any(|actual| actual == row), "missing {row}");
    }
}

#[test]
fn stl_optional_counts_preserve_none_and_reach_c() {
    let wrappers = generated("ffi_generated.rs");
    let header = generated("flight_ffi.h");
    let graph = generated("ffi_reachability_graph.tsv");
    let census = generated("ffi_root_census.tsv");

    for function in [
        "flight_count_ascii_stl_facets",
        "flight_read_binary_stl_triangle_count",
    ] {
        assert!(
            wrappers.contains(&format!("fn {function}(")),
            "missing {function} wrapper"
        );
        assert!(
            header.contains(&format!("int64_t {function}(")),
            "missing {function} declaration"
        );
        let row = format!("function|{function}|surface|reachable|-");
        assert!(graph.lines().any(|actual| actual == row), "missing {row}");
    }
    assert!(wrappers.contains("Some(v) => i64::try_from(v).unwrap_or(i64::MAX)"));
    assert!(wrappers.contains("None => -1"));

    for root in ["countAsciiStlFacets", "readBinaryStlTriangleCount"] {
        let row = format!("scene3d-formats\t{root}\tgenerated\t");
        assert!(census.lines().any(|actual| actual == row), "missing {row}");
    }
}

#[test]
fn drop_tallies_use_typed_output_lists_and_owned_detail_maps() {
    let wrappers = generated("ffi_generated.rs");
    let header = generated("flight_ffi.h");
    let graph = generated("ffi_reachability_graph.tsv");
    let census = generated("ffi_root_census.tsv");

    for (function, slug, entry) in [
        (
            "flight_tally_md5_drop",
            "md5_drop_tally_entry",
            "Md5DropTallyEntry",
        ),
        (
            "flight_tally_three_ds_drop",
            "three_ds_drop_tally_entry",
            "ThreeDsDropTallyEntry",
        ),
    ] {
        assert!(wrappers.contains(&format!(
            "fn {function}(tallies: *mut FfiVecHandle<flight_sdk::{entry}>"
        )));
        assert!(wrappers.contains(&format!("ffi_vec_{slug}_values(tallies)")));
        for suffix in ["create", "free", "get", "len"] {
            assert!(header.contains(&format!("flight_vec_{slug}_{suffix}")));
        }
        assert!(header.contains(&format!("flight_get_{slug}_value")));
        let row = format!("function|{function}|surface|reachable|-");
        assert!(graph.lines().any(|actual| actual == row), "missing {row}");
    }
    assert!(wrappers.contains("let ffi_owned_first_detail = if first_detail.is_null()"));

    for root in ["tallyMd5Drop", "tallyThreeDsDrop"] {
        let row = format!("scene3d-formats\t{root}\tgenerated\t");
        assert!(census.lines().any(|actual| actual == row), "missing {row}");
    }
}

#[test]
fn canonical_parser_handler_refs_unlock_section_parsers() {
    let wrappers = generated("ffi_generated.rs");
    let header = generated("flight_ffi.h");
    let graph = generated("ffi_reachability_graph.tsv");
    let census = generated("ffi_root_census.tsv");

    for (function, canonical, free) in [
        (
            "flight_clone_md2_animation_section_handler",
            "MD2_ANIMATION_HANDLER.clone()",
            "flight_free_md2_section_handler_ref",
        ),
        (
            "flight_clone_md5_skeleton_section_handler",
            "MD5_SKELETON_HANDLER.clone()",
            "flight_free_md5_section_handler_ref",
        ),
        (
            "flight_clone_obj_blinn_phong_material_handler",
            "OBJ_BLINN_PHONG_MATERIAL_HANDLER.clone()",
            "flight_free_obj_material_handler_ref",
        ),
    ] {
        assert!(wrappers.contains(&format!("fn {function}(")));
        assert!(wrappers.contains(canonical));
        assert!(header.contains(free));
    }

    for row in [
        "produce|flight_clone_md2_animation_section_handler|Box<flight_sdk::Ref<flight_sdk::Md2SectionHandler>>",
        "produce|flight_clone_md5_skeleton_section_handler|Box<flight_sdk::Ref<flight_sdk::Md5SectionHandler>>",
        "produce|flight_clone_obj_blinn_phong_material_handler|Box<flight_sdk::Ref<flight_sdk::ObjMaterialHandler>>",
        "function|flight_parse_md2_with_section_handlers|surface|reachable|-",
        "function|flight_parse_md5_mesh_with_section_handlers|surface|reachable|-",
        "function|flight_parse_obj_with_material_handlers|surface|reachable|-",
    ] {
        assert!(graph.lines().any(|actual| actual == row), "missing {row}");
    }

    for root in [
        "parseMd2WithSectionHandlers",
        "parseMd5MeshWithSectionHandlers",
        "parseObjWithMaterialHandlers",
    ] {
        let row = format!("scene3d-formats\t{root}\tgenerated\t");
        assert!(census.lines().any(|actual| actual == row), "missing {row}");
    }
}

#[test]
fn mutable_scene3d_records_unlock_collectors_and_packers() {
    let wrappers = generated("ffi_generated.rs");
    let header = generated("flight_ffi.h");
    let graph = generated("ffi_reachability_graph.tsv");
    let census = generated("ffi_root_census.tsv");

    assert!(wrappers.contains("fn flight_create_stl_features_output("));
    assert!(wrappers.contains("variant: flight_sdk::StlVariant::Ascii"));
    assert!(wrappers.contains("fn flight_create_skin_influence("));
    assert!(wrappers.contains("SkinInfluence { joint_index, weight }"));
    assert!(header.contains("flight_free_stl_features"));
    assert!(header.contains("flight_free_skin_influence"));

    for row in [
        "produce|flight_create_stl_features_output|Box<flight_sdk::StlFeatures>",
        "produce|flight_create_skin_influence|Box<flight_sdk::SkinInfluence>",
        "function|flight_collect_stl_features|surface|reachable|-",
        "function|flight_pack_skin_influences|surface|reachable|-",
        "function|flight_get_stl_features_triangle_count|surface|reachable|-",
        "function|flight_get_skin_influence_weight|surface|reachable|-",
    ] {
        assert!(graph.lines().any(|actual| actual == row), "missing {row}");
    }

    for root in ["collectStlFeatures", "packSkinInfluences"] {
        let row = format!("scene3d-formats\t{root}\tgenerated\t");
        assert!(census.lines().any(|actual| actual == row), "missing {row}");
    }
}

#[test]
fn empty_md5_joint_unlocks_skeleton_builder_and_fields() {
    let wrappers = generated("ffi_generated.rs");
    let header = generated("flight_ffi.h");
    let graph = generated("ffi_reachability_graph.tsv");
    let census = generated("ffi_root_census.tsv");

    assert!(wrappers.contains("fn flight_create_empty_md5_joint("));
    assert!(wrappers.contains("parent_index: -1"));
    assert!(header.contains("flight_create_empty_md5_joint"));
    assert!(header.contains("flight_free_md5_joint"));

    for row in [
        "function|flight_create_empty_md5_joint|support|reachable|-",
        "produce|flight_create_empty_md5_joint|Box<flight_sdk::Md5Joint>",
        "function|flight_build_md5_skeleton_document|surface|reachable|-",
        "function|flight_get_md5_joint_name|surface|reachable|-",
        "function|flight_set_md5_joint_parent_index|surface|reachable|-",
        "function|flight_free_md5_joint|support|reachable|-",
    ] {
        assert!(graph.lines().any(|actual| actual == row), "missing {row}");
    }

    assert!(
        census
            .lines()
            .any(|actual| actual == "scene3d-formats\tbuildMd5SkeletonDocument\tgenerated\t")
    );
}

#[test]
fn tagged_collada_output_lists_unlock_material_collection() {
    let wrappers = generated("ffi_generated.rs");
    let header = generated("flight_ffi.h");
    let graph = generated("ffi_reachability_graph.tsv");
    let census = generated("ffi_root_census.tsv");

    for slug in [
        "collada_index_entry",
        "image_resource_reference",
        "scene3_ddocument_material",
    ] {
        assert!(wrappers.contains(&format!("fn flight_vec_{slug}_create(")));
        assert!(wrappers.contains(&format!("fn flight_vec_{slug}_get(")));
        assert!(header.contains(&format!("flight_vec_{slug}_free")));
    }

    for row in [
        "produce|flight_vec_collada_index_entry_create|Box<FfiVecHandle<flight_sdk::scene3d_formats::contract::ColladaIndexEntry>>",
        "produce|flight_vec_image_resource_reference_create|Box<FfiVecHandle<flight_sdk::ImageResourceReference>>",
        "produce|flight_vec_scene3_ddocument_material_create|Box<FfiVecHandle<flight_sdk::Scene3DDocumentMaterial>>",
        "function|flight_append_collada_materials|surface|reachable|-",
    ] {
        assert!(graph.lines().any(|actual| actual == row), "missing {row}");
    }

    let body = wrappers
        .split_once("fn flight_append_collada_materials(")
        .unwrap()
        .1
        .split_once("\n}\n")
        .unwrap()
        .0;
    for helper in [
        "ffi_vec_collada_index_entry_values(material_indices)",
        "ffi_vec_image_resource_reference_values(resources)",
        "ffi_vec_scene3_ddocument_material_values(materials)",
    ] {
        assert!(body.contains(helper), "missing {helper}");
    }

    assert!(
        census
            .lines()
            .any(|actual| actual == "scene3d-formats\tappendColladaMaterials\tgenerated\t")
    );
}

#[test]
fn concrete_pbr_extensions_bridge_into_shared_extension_refs() {
    let wrappers = generated("ffi_generated.rs");
    let header = generated("flight_ffi.h");
    let graph = generated("ffi_reachability_graph.tsv");
    let census = generated("ffi_root_census.tsv");

    for (slug, variant) in [
        ("anisotropy", "Anisotropy"),
        ("clearcoat", "Clearcoat"),
        ("iridescence", "Iridescence"),
        ("sheen", "Sheen"),
        ("specular", "Specular"),
        ("transmission_volume", "TransmissionVolume"),
        ("wrapped_diffuse", "WrappedDiffuse"),
    ] {
        let function = format!("flight_{slug}_pbr_extension_into_ref");
        assert!(wrappers.contains(&format!("fn {function}(")));
        assert!(wrappers.contains(&format!("PbrExtension::{variant}(extension)")));
        assert!(header.contains(&function));
    }
    assert!(header.contains("flight_free_pbr_extension_ref"));

    for row in [
        "function|flight_sheen_pbr_extension_into_ref|support|reachable|-",
        "consume|flight_sheen_pbr_extension_into_ref|Box<flight_sdk::SheenPbrExtension>",
        "produce|flight_sheen_pbr_extension_into_ref|Box<flight_sdk::Ref<flight_sdk::PbrExtension>>",
        "function|flight_attach_gltf_pbr_extension|surface|reachable|-",
        "function|flight_free_pbr_extension_ref|support|reachable|-",
    ] {
        assert!(graph.lines().any(|actual| actual == row), "missing {row}");
    }

    assert!(
        census
            .lines()
            .any(|actual| actual == "scene3d-formats\tattachGltfPbrExtension\tgenerated\t")
    );
}

#[test]
fn obj_material_library_accessor_unlocks_material_consumers() {
    let wrappers = generated("ffi_generated.rs");
    let header = generated("flight_ffi.h");
    let graph = generated("ffi_reachability_graph.tsv");
    let census = generated("ffi_root_census.tsv");

    assert!(wrappers.contains("fn flight_get_obj_material_library_length("));
    assert!(wrappers.contains("fn flight_get_obj_material_library_material("));
    assert!(wrappers.contains("fn flight_get_obj_material_library_material_mut("));
    assert!(header.contains("flight_get_obj_material_library_length"));
    assert!(header.contains("flight_get_obj_material_library_material"));
    assert!(header.contains("flight_get_obj_material_library_material_mut"));
    assert!(header.contains("re-lending or reading a material ends every earlier mutable lend"));

    for row in [
        "function|flight_get_obj_material_library_length|support|reachable|-",
        "function|flight_get_obj_material_library_material|support|reachable|-",
        "produce|flight_get_obj_material_library_material|*const flight_sdk::ObjMaterial",
        "function|flight_get_obj_material_library_material_mut|support|reachable|-",
        "produce|flight_get_obj_material_library_material_mut|*mut flight_sdk::ObjMaterial",
        "function|flight_has_obj_pbr_directives|surface|reachable|-",
        "function|flight_obj_material_to_blinn_phong|surface|reachable|-",
        "function|flight_obj_material_to_standard_pbr|surface|reachable|-",
    ] {
        assert!(graph.lines().any(|actual| actual == row), "missing {row}");
    }

    for root in [
        "hasObjPbrDirectives",
        "objMaterialToBlinnPhong",
        "objMaterialToStandardPbr",
    ] {
        let row = format!("scene3d-formats\t{root}\tgenerated\t");
        assert!(census.lines().any(|actual| actual == row), "missing {row}");
    }

    let lines: Vec<_> = graph.lines().collect();
    let mutable_material_consumers: Vec<_> = lines
        .windows(2)
        .filter(|pair| pair[1].ends_with("|*mut flight_sdk::ObjMaterial"))
        .map(|pair| pair[0])
        .filter(|line| line.starts_with("function|"))
        .collect();
    assert_eq!(mutable_material_consumers.len(), 36);
    assert!(
        mutable_material_consumers
            .iter()
            .all(|line| line.ends_with("|surface|reachable|-"))
    );
}

#[test]
fn byte_backed_array_buffer_view_unlocks_glb_consumers() {
    let wrappers = generated("ffi_generated.rs");
    let header = generated("flight_ffi.h");
    let graph = generated("ffi_reachability_graph.tsv");
    let census = generated("ffi_root_census.tsv");

    assert!(wrappers.contains("fn flight_create_array_buffer_view_from_bytes("));
    assert!(wrappers.contains("create_array_buffer_from_bytes"));
    assert!(wrappers.contains("ArrayBufferViewKind::Uint8Array"));
    assert!(header.contains("flight_create_array_buffer_view_from_bytes"));
    assert!(header.contains("flight_free_array_buffer_view"));

    for row in [
        "function|flight_create_array_buffer_view_from_bytes|support|reachable|-",
        "produce|flight_create_array_buffer_view_from_bytes|Box<flight_sdk::ArrayBufferView>",
        "function|flight_create_scene3d_from_glb|surface|reachable|-",
        "function|flight_create_scene3d_from_glb_with_core_feature_handlers|surface|reachable|-",
        "function|flight_create_scene3ds_from_glb|surface|reachable|-",
        "function|flight_parse_glb|surface|reachable|-",
        "function|flight_parse_glb_with_core_feature_handlers|surface|reachable|-",
        "optional|flight_parse_glb_with_core_feature_handlers|Box<flight_sdk::Ref<Vec<flight_sdk::ImportDiagnostic>>>",
        "function|flight_free_array_buffer_view|support|reachable|-",
    ] {
        assert!(graph.lines().any(|actual| actual == row), "missing {row}");
    }

    for root in [
        "createScene3DFromGlb",
        "createScene3DFromGlbWithCoreFeatureHandlers",
        "createScene3DsFromGlb",
        "parseGlb",
        "parseGlbWithCoreFeatureHandlers",
    ] {
        let row = format!("scene3d-formats\t{root}\tgenerated\t");
        assert!(census.lines().any(|actual| actual == row), "missing {row}");
    }
}

#[test]
fn uint8_array_ref_alias_unlocks_awd2_rehydration() {
    let wrappers = generated("ffi_generated.rs");
    let graph = generated("ffi_reachability_graph.tsv");
    let census = generated("ffi_root_census.tsv");

    assert!(wrappers.contains("Ref<Box<[u8]>>"));
    assert!(wrappers.contains("let values: Box<[u8]>"));
    for row in [
        "produce|flight_create_uint8_array_ref|Box<flight_sdk::Ref<Box<[u8]>>>",
        "function|flight_rehydrate_awd2_body|surface|reachable|-",
    ] {
        assert!(graph.lines().any(|actual| actual == row), "missing {row}");
    }
    assert!(
        census
            .lines()
            .any(|actual| actual.starts_with("scene3d-formats\trehydrateAwd2Body\tgenerated\t"))
    );
}

#[test]
fn awd2_options_unlock_parse_scene_and_merge_consumers() {
    let wrappers = generated("ffi_generated.rs");
    let header = generated("flight_ffi.h");
    let graph = generated("ffi_reachability_graph.tsv");
    let census = generated("ffi_root_census.tsv");

    assert!(wrappers.contains("fn flight_create_awd2_parse_options_with_all_handlers("));
    assert!(wrappers.contains("AWD2_ALL_BLOCK_HANDLERS.iter().cloned().collect()"));
    assert!(wrappers.contains("fn flight_create_empty_awd2_parse_options_fragment("));
    assert!(header.contains("flight_free_awd2_parse_options"));
    assert!(header.contains("flight_free_awd2_parse_options_fragment"));

    for row in [
        "function|flight_create_awd2_parse_options_with_all_handlers|support|reachable|-",
        "produce|flight_create_awd2_parse_options_with_all_handlers|Box<flight_sdk::Awd2ParseOptions>",
        "function|flight_create_empty_awd2_parse_options_fragment|support|reachable|-",
        "produce|flight_create_empty_awd2_parse_options_fragment|Box<flight_sdk::Awd2ParseOptionsFragment>",
        "function|flight_create_scene3d_from_awd2|surface|reachable|-",
        "function|flight_merge_awd2_parse_options|surface|reachable|-",
        "function|flight_parse_awd2|surface|reachable|-",
    ] {
        assert!(graph.lines().any(|actual| actual == row), "missing {row}");
    }
    for root in [
        "createScene3DFromAwd2",
        "mergeAwd2ParseOptions",
        "parseAwd2",
    ] {
        let row = format!("scene3d-formats\t{root}\tgenerated\t");
        assert!(census.lines().any(|actual| actual == row), "missing {row}");
    }
}

#[test]
fn awd2_properties_read_accessor_unlocks_property_consumers() {
    let wrappers = generated("ffi_generated.rs");
    let header = generated("flight_ffi.h");
    let graph = generated("ffi_reachability_graph.tsv");
    let census = generated("ffi_root_census.tsv");

    assert!(wrappers.contains("fn flight_get_awd2_properties_read_length("));
    assert!(wrappers.contains("fn flight_get_awd2_properties_read_entry("));
    assert!(header.contains("flight_get_awd2_properties_read_length"));
    assert!(header.contains("flight_get_awd2_properties_read_entry"));

    for row in [
        "function|flight_get_awd2_properties_read_length|support|reachable|-",
        "function|flight_get_awd2_properties_read_entry|support|reachable|-",
        "produce|flight_get_awd2_properties_read_entry|*const flight_sdk::Awd2PropertyEntry",
        "function|flight_read_awd_property_float32|surface|reachable|-",
        "function|flight_read_awd_property_number|surface|reachable|-",
        "function|flight_read_awd_property_uint32|surface|reachable|-",
        "function|flight_read_awd_property_uint8|surface|reachable|-",
    ] {
        assert!(graph.lines().any(|actual| actual == row), "missing {row}");
    }

    for root in [
        "readAwdPropertyFloat32",
        "readAwdPropertyNumber",
        "readAwdPropertyUint32",
        "readAwdPropertyUint8",
    ] {
        let row = format!("scene3d-formats\t{root}\tgenerated\t");
        assert!(census.lines().any(|actual| actual == row), "missing {row}");
    }
}

#[test]
fn three_ds_dispatch_and_canonical_handlers_unlock_dispatch_consumers() {
    let wrappers = generated("ffi_generated.rs");
    let header = generated("flight_ffi.h");
    let graph = generated("ffi_reachability_graph.tsv");
    let census = generated("ffi_root_census.tsv");

    assert!(wrappers.contains("fn flight_create_empty_three_ds_chunk_dispatch("));
    assert!(wrappers.contains("fn flight_clone_three_ds_camera_chunk_handler("));
    assert!(wrappers.contains("fn flight_clone_three_ds_all_chunk_handler("));
    assert!(wrappers.contains("THREE_DS_ALL_CHUNK_HANDLERS.get(index)"));
    assert!(header.contains("flight_free_three_ds_chunk_dispatch"));
    assert!(header.contains("flight_free_three_ds_chunk_handler_ref"));

    for row in [
        "function|flight_create_empty_three_ds_chunk_dispatch|support|reachable|-",
        "produce|flight_create_empty_three_ds_chunk_dispatch|Box<flight_sdk::ThreeDsChunkDispatch>",
        "function|flight_clone_three_ds_all_chunk_handler|support|reachable|-",
        "function|flight_clone_three_ds_camera_chunk_handler|support|reachable|-",
        "produce|flight_clone_three_ds_camera_chunk_handler|Box<flight_sdk::Ref<flight_sdk::ThreeDsChunkHandler>>",
        "function|flight_build_three_ds_chunk_dispatch|surface|reachable|-",
        "function|flight_parse_three_ds_document_with_dispatch|surface|reachable|-",
    ] {
        assert!(graph.lines().any(|actual| actual == row), "missing {row}");
    }

    for root in [
        "buildThreeDsChunkDispatch",
        "parseThreeDsDocumentWithDispatch",
    ] {
        let row = format!("scene3d-formats\t{root}\tgenerated\t");
        assert!(census.lines().any(|actual| actual == row), "missing {row}");
    }
}

#[test]
fn three_ds_output_lists_unlock_collectors() {
    let wrappers = generated("ffi_generated.rs");
    let header = generated("flight_ffi.h");
    let graph = generated("ffi_reachability_graph.tsv");
    let census = generated("ffi_root_census.tsv");

    assert!(wrappers.contains("fn flight_vec_three_ds_chunk_count_create("));
    assert!(wrappers.contains("fn flight_vec_three_ds_chunk_count_get("));
    assert!(wrappers.contains("fn flight_vec_three_ds_pivot_entry_create("));
    assert!(wrappers.contains("fn flight_vec_three_ds_pivot_entry_get("));
    assert!(header.contains("flight_vec_three_ds_chunk_count_free"));
    assert!(header.contains("flight_vec_three_ds_pivot_entry_free"));

    for row in [
        "function|flight_vec_three_ds_chunk_count_create|support|reachable|-",
        "produce|flight_vec_three_ds_chunk_count_create|Box<FfiVecHandle<flight_sdk::ThreeDsChunkCount>>",
        "function|flight_vec_three_ds_pivot_entry_create|support|reachable|-",
        "produce|flight_vec_three_ds_pivot_entry_create|Box<FfiVecHandle<flight_sdk::ThreeDsPivotEntry>>",
        "function|flight_collect_three_ds_chunk_counts|surface|reachable|-",
        "function|flight_collect_three_ds_pivots|surface|reachable|-",
    ] {
        assert!(graph.lines().any(|actual| actual == row), "missing {row}");
    }

    for root in ["collectThreeDsChunkCounts", "collectThreeDsPivots"] {
        let row = format!("scene3d-formats\t{root}\tgenerated\t");
        assert!(census.lines().any(|actual| actual == row), "missing {row}");
    }
}
