//! Pins the physics-3D joint-frame record to one owned producer and its generated operations.

const GENERATED: &str = include_str!(concat!(env!("OUT_DIR"), "/ffi_generated.rs"));
const GRAPH: &str = include_str!(concat!(env!("OUT_DIR"), "/ffi_reachability_graph.tsv"));
const HEADER: &str = include_str!(concat!(env!("OUT_DIR"), "/flight_ffi.h"));
const RESIDUAL: &str = include_str!(concat!(env!("OUT_DIR"), "/ffi_root_census_residual.tsv"));
const ROOT_CENSUS: &str = include_str!(concat!(env!("OUT_DIR"), "/ffi_root_census.tsv"));

#[test]
fn physics_3d_joint_frames_have_one_owned_producer() {
    let value = "flight_sdk::Physics3DJointFrames";
    assert!(GENERATED.contains(&format!(
        "fn flight_create_physics_3d_joint_frames() -> *mut {value}"
    )));
    assert!(GENERATED.contains(&format!(
        "fn flight_read_frame_bases(out_a: *mut f64, out_b: *mut f64, a: *const std::ffi::c_void, b: *const std::ffi::c_void, frames: *const {value})"
    )));
    assert!(GENERATED.contains(&format!(
        "fn flight_read_frame_rotations(out_a: *mut f64, out_b: *mut f64, a: *const std::ffi::c_void, b: *const std::ffi::c_void, frames: *const {value})"
    )));

    for line in [
        format!("produce|flight_create_physics_3d_joint_frames|Box<{value}>"),
        "function|flight_create_physics_3d_joint_frames|surface|reachable|-".to_string(),
        "function|flight_read_frame_bases|surface|reachable|-".to_string(),
        "function|flight_read_frame_rotations|surface|reachable|-".to_string(),
        "function|flight_swap_physics_3d_joint_frames|surface|reachable|-".to_string(),
        "function|flight_free_physics3_djoint_frames|support|reachable|-".to_string(),
    ] {
        assert!(GRAPH.lines().any(|candidate| candidate == line), "{line}");
    }
    for symbol in [
        "flight_create_physics_3d_joint_frames",
        "flight_read_frame_bases",
        "flight_read_frame_rotations",
        "flight_swap_physics_3d_joint_frames",
        "flight_get_physics3_djoint_frames_local_rotation_ax",
        "flight_get_physics3_djoint_frames_local_rotation_ay",
        "flight_get_physics3_djoint_frames_local_rotation_az",
        "flight_get_physics3_djoint_frames_local_rotation_aw",
        "flight_get_physics3_djoint_frames_local_rotation_bx",
        "flight_get_physics3_djoint_frames_local_rotation_by",
        "flight_get_physics3_djoint_frames_local_rotation_bz",
        "flight_get_physics3_djoint_frames_local_rotation_bw",
        "flight_set_physics3_djoint_frames_local_rotation_ax",
        "flight_set_physics3_djoint_frames_local_rotation_ay",
        "flight_set_physics3_djoint_frames_local_rotation_az",
        "flight_set_physics3_djoint_frames_local_rotation_aw",
        "flight_set_physics3_djoint_frames_local_rotation_bx",
        "flight_set_physics3_djoint_frames_local_rotation_by",
        "flight_set_physics3_djoint_frames_local_rotation_bz",
        "flight_set_physics3_djoint_frames_local_rotation_bw",
        "flight_free_physics3_djoint_frames",
    ] {
        assert!(HEADER.contains(symbol), "{symbol}");
    }
    for line in [
        "physics3d\tcreatePhysics3DJointFrames\tgenerated\t",
        "physics3d\treadFrameBases\tgenerated\t",
        "physics3d\treadFrameRotations\tgenerated\t",
        "physics3d\tswapPhysics3DJointFrames\tgenerated\t",
    ] {
        assert!(
            ROOT_CENSUS.lines().any(|candidate| candidate == line),
            "{line}"
        );
    }
    for export in [
        "readFrameBases",
        "readFrameRotations",
        "swapPhysics3DJointFrames",
    ] {
        assert!(
            !RESIDUAL
                .lines()
                .any(|line| line.starts_with(&format!("physics3d\t{export}\t"))),
            "{export}"
        );
    }
}
