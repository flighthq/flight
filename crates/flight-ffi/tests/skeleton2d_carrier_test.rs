//! The canonical empty rig is the root carrier for Skeleton2D value APIs.

use std::fs;
use std::path::Path;

fn generated(name: &str) -> String {
    return fs::read_to_string(Path::new(env!("OUT_DIR")).join(name)).unwrap();
}

#[test]
fn empty_skeleton_unlocks_owned_skeleton_consumers() {
    let wrappers = generated("ffi_generated.rs");
    let header = generated("flight_ffi.h");
    let graph = generated("ffi_reachability_graph.tsv");
    let census = generated("ffi_root_census.tsv");

    let create = wrappers
        .split_once("fn flight_create_empty_skeleton_2d(")
        .unwrap()
        .1
        .split_once("\n}")
        .unwrap()
        .0;
    assert!(create.contains("create_skeleton_2d(Vec::new())"));
    assert!(create.contains("Box::into_raw"));
    assert!(header.contains("flight_create_empty_skeleton_2d"));
    assert_eq!(
        header
            .lines()
            .filter(|line| line.starts_with("void flight_free_skeleton_2d("))
            .count(),
        1
    );
    assert!(
        !header
            .lines()
            .any(|line| line.starts_with("void flight_free_skeleton2_d("))
    );

    for row in [
        "function|flight_create_empty_skeleton_2d|support|reachable|-",
        "produce|flight_create_empty_skeleton_2d|Box<flight_sdk::Skeleton2D>",
        "function|flight_clone_skeleton_2d|surface|reachable|-",
        "function|flight_compute_skeleton_2d_world_transforms|surface|reachable|-",
        "function|flight_equals_skeleton_2d|surface|reachable|-",
        "function|flight_free_skeleton_2d|support|reachable|-",
    ] {
        assert!(graph.lines().any(|actual| actual == row), "missing {row}");
    }

    for root in [
        "cloneSkeleton2D",
        "computeSkeleton2DBoneMatrices",
        "computeSkeleton2DBoneWorldTransform",
        "computeSkeleton2DWorldTransforms",
        "disposeSkeleton2D",
        "equalsSkeleton2D",
        "getSkeleton2DBoneIndexByName",
        "getSkeleton2DBoneWorldMatrix",
        "getSkeleton2DSkin",
        "resetSkeleton2DToSetup",
        "setSkeleton2DBindPose",
        "setSkeleton2DSkin",
        "skinSkeleton2DAttachmentPoints",
        "validateSkeleton2D",
    ] {
        let row = format!("skeleton2d\t{root}\tgenerated\t");
        assert!(census.lines().any(|actual| actual == row), "missing {row}");
    }
}

#[test]
fn animation_target_registry_unlocks_binder_consumers() {
    let wrappers = generated("ffi_generated.rs");
    let header = generated("flight_ffi.h");
    let graph = generated("ffi_reachability_graph.tsv");
    let census = generated("ffi_root_census.tsv");

    assert!(wrappers.contains("fn flight_create_skeleton_2d_animation_target_registry("));
    assert!(wrappers.contains("create_skeleton_2d_animation_target_registry()"));
    assert!(header.contains("flight_create_skeleton_2d_animation_target_registry"));
    assert!(header.contains("flight_free_skeleton_2d_animation_target_registry"));

    for row in [
        "function|flight_create_skeleton_2d_animation_target_registry|support|reachable|-",
        "produce|flight_create_skeleton_2d_animation_target_registry|Box<flight_sdk::Skeleton2DAnimationTargetBinderRegistry>",
        "function|flight_get_skeleton_2d_animation_target_binder_kinds|surface|reachable|-",
        "function|flight_register_skeleton_2d_draw_order_animation_binder|surface|reachable|-",
        "function|flight_unregister_skeleton_2d_draw_order_animation_binder|surface|reachable|-",
        "function|flight_free_skeleton_2d_animation_target_registry|support|reachable|-",
    ] {
        assert!(graph.lines().any(|actual| actual == row), "missing {row}");
    }

    for root in [
        "getSkeleton2DAnimationTargetBinder",
        "getSkeleton2DAnimationTargetBinderKinds",
        "registerSkeleton2DDeformAnimationTarget",
        "registerSkeleton2DDrawOrderAnimationBinder",
        "unregisterSkeleton2DAnimationTargetBinder",
        "unregisterSkeleton2DDrawOrderAnimationBinder",
    ] {
        let row = format!("skeleton2d\t{root}\tgenerated\t");
        assert!(census.lines().any(|actual| actual == row), "missing {row}");
    }
}

#[test]
fn concrete_constraint_carriers_unlock_matching_solvers() {
    let wrappers = generated("ffi_generated.rs");
    let header = generated("flight_ffi.h");
    let graph = generated("ffi_reachability_graph.tsv");
    let census = generated("ffi_root_census.tsv");

    for (create, default) in [
        (
            "flight_create_skeleton_2d_ik_constraint",
            "Skeleton2DIkConstraint::default()",
        ),
        (
            "flight_create_skeleton_2d_path_constraint",
            "Skeleton2DPathConstraint::default()",
        ),
        (
            "flight_create_skeleton_2d_transform_constraint",
            "Skeleton2DTransformConstraint::default()",
        ),
    ] {
        assert!(wrappers.contains(&format!("fn {create}(")));
        assert!(wrappers.contains(default));
        assert!(header.contains(create));
    }

    for row in [
        "function|flight_create_skeleton_2d_ik_constraint|support|reachable|-",
        "produce|flight_create_skeleton_2d_ik_constraint|Box<flight_sdk::Skeleton2DIkConstraint>",
        "function|flight_create_skeleton_2d_path_constraint|support|reachable|-",
        "produce|flight_create_skeleton_2d_path_constraint|Box<flight_sdk::Skeleton2DPathConstraint>",
        "function|flight_create_skeleton_2d_transform_constraint|support|reachable|-",
        "produce|flight_create_skeleton_2d_transform_constraint|Box<flight_sdk::Skeleton2DTransformConstraint>",
        "function|flight_solve_skeleton_2d_ik_constraint__skeleton2_dik_constraint|surface|reachable|-",
        "function|flight_solve_skeleton_2d_path_constraint__skeleton2_dpath_constraint|surface|reachable|-",
        "function|flight_solve_skeleton_2d_transform_constraint__skeleton2_dtransform_constraint|surface|reachable|-",
        "function|flight_free_skeleton_2d_ik_constraint|support|reachable|-",
        "function|flight_free_skeleton_2d_path_constraint|support|reachable|-",
        "function|flight_free_skeleton_2d_transform_constraint|support|reachable|-",
    ] {
        assert!(graph.lines().any(|actual| actual == row), "missing {row}");
    }

    for root in [
        "solveSkeleton2DIkConstraint",
        "solveSkeleton2DPathConstraint",
        "solveSkeleton2DTransformConstraint",
    ] {
        let row = format!("skeleton2d\t{root}\tgenerated\t");
        assert!(census.lines().any(|actual| actual == row), "missing {row}");
    }
}

#[test]
fn point_attachment_carrier_unlocks_world_space_consumers() {
    let wrappers = generated("ffi_generated.rs");
    let header = generated("flight_ffi.h");
    let graph = generated("ffi_reachability_graph.tsv");
    let census = generated("ffi_root_census.tsv");

    let create = wrappers
        .split_once("fn flight_create_point_attachment_2d(")
        .unwrap()
        .1
        .split_once("\n}")
        .unwrap()
        .0;
    assert!(create.contains("PointAttachment2D::default()"));
    assert!(create.contains("point_attachment_2d_kind()"));
    assert!(header.contains("flight_create_point_attachment_2d"));
    assert!(header.contains("flight_free_point_attachment_2d"));

    for row in [
        "function|flight_create_point_attachment_2d|support|reachable|-",
        "produce|flight_create_point_attachment_2d|Box<flight_sdk::skeleton2d::contract::PointAttachment2D>",
        "function|flight_compute_skeleton_2d_point_attachment_position|surface|reachable|-",
        "function|flight_compute_skeleton_2d_point_attachment_rotation|surface|reachable|-",
        "function|flight_free_point_attachment_2d|support|reachable|-",
    ] {
        assert!(graph.lines().any(|actual| actual == row), "missing {row}");
    }

    for root in [
        "computeSkeleton2DPointAttachmentPosition",
        "computeSkeleton2DPointAttachmentRotation",
    ] {
        let row = format!("skeleton2d\t{root}\tgenerated\t");
        assert!(census.lines().any(|actual| actual == row), "missing {row}");
    }
}

#[test]
fn attachment_records_unlock_their_world_space_consumers() {
    let wrappers = generated("ffi_generated.rs");
    let graph = generated("ffi_reachability_graph.tsv");
    let census = generated("ffi_root_census.tsv");

    for (stem, record) in [
        ("bounding_box_attachment_2d", "BoundingBoxAttachment2D"),
        ("clipping_attachment_2d", "ClippingAttachment2D"),
        ("mesh_attachment_2d", "MeshAttachment2D"),
        ("path_attachment_2d", "PathAttachment2D"),
        ("region_attachment_2d", "RegionAttachment2D"),
    ] {
        let create = wrappers
            .split_once(&format!("fn flight_create_{stem}("))
            .unwrap()
            .1
            .split_once("\n}")
            .unwrap()
            .0;
        assert!(create.contains(&format!("{record}::default()")));
        assert!(create.contains(&format!("{stem}_kind()")));
        for row in [
            format!("function|flight_create_{stem}|support|reachable|-"),
            format!("produce|flight_create_{stem}|Box<flight_sdk::skeleton2d::contract::{record}>"),
            format!("function|flight_free_{stem}|support|reachable|-"),
        ] {
            assert!(graph.lines().any(|actual| actual == row), "missing {row}");
        }
        // Accessors spell the owner as the bindings generator derives it from the type name, so
        // each accessor family matches its source field there.
        let owner = stem.replace("_2d", "2_d");
        assert!(wrappers.contains(&format!("fn flight_get_{owner}_name(")));
        assert!(!wrappers.contains(&format!("fn flight_get_{stem}_name(")));
    }
    assert!(wrappers.contains("fn flight_get_skeleton2_dclipping_attachment_slot_range_start("));
    assert!(wrappers.contains("fn flight_get_skeleton2_dclipping_attachment_slot_range_end("));

    for root in [
        "computeSkeleton2DBoundingBoxAttachmentVertices",
        "computeSkeleton2DClippingAttachmentVertices",
        "computeSkeleton2DRegionAttachmentVertices",
        "deformSkeleton2DMeshAttachment",
        "deformSkeleton2DPathAttachment",
        "getSkeleton2DClippingAttachmentSlotRange",
    ] {
        let row = format!("skeleton2d\t{root}\tgenerated\t");
        assert!(census.lines().any(|actual| actual == row), "missing {row}");
    }
}

#[test]
fn callback_and_shared_constraint_carriers_unlock_solvers_binders_and_draw_order() {
    let wrappers = generated("ffi_generated.rs");
    let graph = generated("ffi_reachability_graph.tsv");
    let census = generated("ffi_root_census.tsv");

    for publish in [
        "flight_publish_skeleton_2d_ik_constraint",
        "flight_publish_skeleton_2d_path_constraint",
        "flight_publish_skeleton_2d_transform_constraint",
    ] {
        assert!(wrappers.contains(&format!("fn {publish}(")));
        let row = format!("produce|{publish}|Box<flight_sdk::Skeleton2DConstraintRef>");
        assert!(graph.lines().any(|actual| actual == row), "missing {row}");
    }
    // A slice of constraints or draw-order moves crosses as an array of handles, never by value.
    assert!(wrappers.contains("constraints_ptr: *const *const std::ffi::c_void"));
    assert!(wrappers.contains("moves_ptr: *const *const std::ffi::c_void"));

    for row in [
        "function|flight_create_skeleton_2d_animation_target_binder|support|reachable|-",
        "produce|flight_create_skeleton_2d_animation_target_binder|Box<flight_sdk::Skeleton2DAnimationTargetBinder>",
        "function|flight_create_skeleton_2d_constraint_solver|support|reachable|-",
        "produce|flight_create_skeleton_2d_constraint_solver|Box<flight_sdk::skeleton2d::contract::Skeleton2DConstraintSolver>",
        "function|flight_create_spine_draw_order_move|support|reachable|-",
        "function|flight_register_skeleton_2d_animation_target_binder|surface|reachable|-",
        "function|flight_register_skeleton_2d_constraint_solver|surface|reachable|-",
        "function|flight_solve_skeleton_2d_constraints|surface|reachable|-",
        "function|flight_resolve_spine_draw_ordering|surface|reachable|-",
    ] {
        assert!(graph.lines().any(|actual| actual == row), "missing {row}");
    }

    for (lane, root) in [
        ("skeleton2d", "registerSkeleton2DAnimationTargetBinder"),
        ("skeleton2d", "registerSkeleton2DConstraintSolver"),
        ("skeleton2d", "solveSkeleton2DConstraints"),
        ("skeleton2d-formats", "resolveSpineDrawOrdering"),
    ] {
        let row = format!("{lane}\t{root}\tgenerated\t");
        assert!(census.lines().any(|actual| actual == row), "missing {row}");
    }
}

#[test]
fn format_callbacks_and_shared_draw_order_lists_unlock_their_consumers() {
    let graph = generated("ffi_reachability_graph.tsv");
    let census = generated("ffi_root_census.tsv");

    for row in [
        "produce|flight_create_skeleton_2d_format_detector|Box<flight_sdk::Skeleton2DFormatDetector>",
        "produce|flight_create_skeleton_2d_format_parser|Box<flight_sdk::Skeleton2DFormatParser>",
        "produce|flight_create_skeleton_2d_slot_nodes|Box<flight_sdk::Ref<Vec<Option<flight_sdk::Ref<dyn flight_sdk::Node>>>>>",
        "produce|flight_share_node_order_list|Box<flight_sdk::Ref<flight_sdk::NodeOrderList>>",
        "function|flight_register_skeleton_2d_format|surface|reachable|-",
        "function|flight_create_skeleton_2d_draw_order_animation_target|surface|reachable|-",
        "function|flight_create_skeleton_2d_draw_order_channel|surface|reachable|-",
        "function|flight_clone_shared_node_order_list|support|reachable|-",
    ] {
        assert!(graph.lines().any(|actual| actual == row), "missing {row}");
    }

    for (lane, root) in [
        ("skeleton2d", "createSkeleton2DDrawOrderAnimationTarget"),
        ("skeleton2d", "createSkeleton2DDrawOrderChannel"),
        ("skeleton2d-formats", "registerSkeleton2DFormat"),
    ] {
        let row = format!("{lane}\t{root}\tgenerated\t");
        assert!(census.lines().any(|actual| actual == row), "missing {row}");
    }
}
