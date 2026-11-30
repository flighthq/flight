//! flight-compiler: target-native

// flight-lint: allow-file(f64) D1: the step dt is flight-physics2d's f64 timestep (TS number)
//! The ABI's world lifecycle, execution, step and readback entry points (TS `physics2DAbi.ts`):
//! thin free functions over the backend seam, so every caller is backend-neutral.

use flight_entity::{Uint32Array, allocate_entity};

use crate::physics2d_abi_layout::{
    PHYSICS2D_ABI_BODY_FLAG_BULLET, PHYSICS2D_ABI_BODY_FLAG_FIXED_ROTATION,
    PHYSICS2D_ABI_BODY_FLAG_SLEEP_ENABLED, PHYSICS2D_ABI_BODY_FLAG_SLEEPING,
    PHYSICS2D_ABI_BODY_FLAG_TYPE_MASK, PHYSICS2D_ABI_BODY_TYPE_DYNAMIC,
    PHYSICS2D_ABI_BODY_TYPE_KINEMATIC, PHYSICS2D_ABI_BODY_TYPE_STATIC,
    PHYSICS2D_ABI_BODY_VALUE_ANGLE, PHYSICS2D_ABI_BODY_VALUE_ANGULAR_DAMPING,
    PHYSICS2D_ABI_BODY_VALUE_ANGULAR_VELOCITY, PHYSICS2D_ABI_BODY_VALUE_CENTER_X,
    PHYSICS2D_ABI_BODY_VALUE_CENTER_Y, PHYSICS2D_ABI_BODY_VALUE_FORCE_X,
    PHYSICS2D_ABI_BODY_VALUE_FORCE_Y, PHYSICS2D_ABI_BODY_VALUE_GRAVITY_SCALE,
    PHYSICS2D_ABI_BODY_VALUE_INERTIA, PHYSICS2D_ABI_BODY_VALUE_LINEAR_DAMPING,
    PHYSICS2D_ABI_BODY_VALUE_MASS, PHYSICS2D_ABI_BODY_VALUE_SLEEP_TIMER,
    PHYSICS2D_ABI_BODY_VALUE_STRIDE, PHYSICS2D_ABI_BODY_VALUE_TORQUE,
    PHYSICS2D_ABI_BODY_VALUE_VELOCITY_X, PHYSICS2D_ABI_BODY_VALUE_VELOCITY_Y,
    PHYSICS2D_ABI_BODY_VALUE_X, PHYSICS2D_ABI_BODY_VALUE_Y, PHYSICS2D_ABI_CAPABILITY_CONTACT_HOOKS,
    PHYSICS2D_ABI_CAPABILITY_PERSISTENT_WORLDS, PHYSICS2D_ABI_CAPABILITY_QUERIES,
    PHYSICS2D_ABI_CAPABILITY_SELECTIVE_READBACK, PHYSICS2D_ABI_COMMAND_BYTE_LENGTH_BODY_ACTION,
    PHYSICS2D_ABI_COMMAND_BYTE_LENGTH_DESTROY_BODY,
    PHYSICS2D_ABI_COMMAND_BYTE_LENGTH_DESTROY_COLLIDER,
    PHYSICS2D_ABI_COMMAND_BYTE_LENGTH_DESTROY_JOINT, PHYSICS2D_ABI_COMMAND_BYTE_LENGTH_SET_BODY,
    PHYSICS2D_ABI_COMMAND_BYTE_LENGTH_SET_COLLIDER_MINIMUM,
    PHYSICS2D_ABI_COMMAND_BYTE_LENGTH_SET_GRAVITY, PHYSICS2D_ABI_COMMAND_BYTE_LENGTH_SET_JOINT,
    PHYSICS2D_ABI_COMMAND_BYTE_LENGTH_SET_SOLVER_CONFIG,
    PHYSICS2D_ABI_COMMAND_BYTE_LENGTH_WAKE_BODY, PHYSICS2D_ABI_COMMAND_HEADER_BYTE_LENGTH,
    PHYSICS2D_ABI_COMMAND_HEADER_OFFSET_BYTE_LENGTH,
    PHYSICS2D_ABI_COMMAND_HEADER_OFFSET_COMMAND_COUNT, PHYSICS2D_ABI_COMMAND_HEADER_OFFSET_MAGIC,
    PHYSICS2D_ABI_COMMAND_HEADER_OFFSET_VERSION, PHYSICS2D_ABI_COMMAND_KIND_APPLY_FORCE,
    PHYSICS2D_ABI_COMMAND_KIND_APPLY_FORCE_AT_POINT,
    PHYSICS2D_ABI_COMMAND_KIND_APPLY_LINEAR_IMPULSE,
    PHYSICS2D_ABI_COMMAND_KIND_APPLY_LINEAR_IMPULSE_AT_POINT,
    PHYSICS2D_ABI_COMMAND_KIND_APPLY_TORQUE, PHYSICS2D_ABI_COMMAND_KIND_DESTROY_BODY,
    PHYSICS2D_ABI_COMMAND_KIND_DESTROY_COLLIDER, PHYSICS2D_ABI_COMMAND_KIND_DESTROY_JOINT,
    PHYSICS2D_ABI_COMMAND_KIND_SET_BODY, PHYSICS2D_ABI_COMMAND_KIND_SET_COLLIDER,
    PHYSICS2D_ABI_COMMAND_KIND_SET_GRAVITY, PHYSICS2D_ABI_COMMAND_KIND_SET_JOINT,
    PHYSICS2D_ABI_COMMAND_KIND_SET_SOLVER_CONFIG, PHYSICS2D_ABI_COMMAND_KIND_WAKE_BODY,
    PHYSICS2D_ABI_COMMAND_MAGIC, PHYSICS2D_ABI_COMMAND_RECORD_HEADER_BYTE_LENGTH,
    PHYSICS2D_ABI_COMMAND_RECORD_OFFSET_BYTE_LENGTH, PHYSICS2D_ABI_COMMAND_RECORD_OFFSET_KIND,
    PHYSICS2D_ABI_COMMAND_RECORD_OFFSET_OBJECT_ID, PHYSICS2D_ABI_COMMAND_RECORD_OFFSET_RELATED_ID,
    PHYSICS2D_ABI_CONTACT_FLAG_ENABLED, PHYSICS2D_ABI_CONTACT_FLAG_SENSOR,
    PHYSICS2D_ABI_CONTACT_FLAG_TOUCHING, PHYSICS2D_ABI_CONTACT_ID_BODY_A,
    PHYSICS2D_ABI_CONTACT_ID_BODY_B, PHYSICS2D_ABI_CONTACT_ID_COLLIDER_A,
    PHYSICS2D_ABI_CONTACT_ID_COLLIDER_B, PHYSICS2D_ABI_CONTACT_ID_STRIDE,
    PHYSICS2D_ABI_CONTACT_POINT_VALUE_DEPTH, PHYSICS2D_ABI_CONTACT_POINT_VALUE_RELATIVE_AX,
    PHYSICS2D_ABI_CONTACT_POINT_VALUE_RELATIVE_AY, PHYSICS2D_ABI_CONTACT_POINT_VALUE_RELATIVE_BX,
    PHYSICS2D_ABI_CONTACT_POINT_VALUE_RELATIVE_BY, PHYSICS2D_ABI_CONTACT_POINT_VALUE_STRIDE,
    PHYSICS2D_ABI_CONTACT_POINT_VALUE_X, PHYSICS2D_ABI_CONTACT_POINT_VALUE_Y,
    PHYSICS2D_ABI_CONTACT_VALUE_FRICTION, PHYSICS2D_ABI_CONTACT_VALUE_NORMAL_X,
    PHYSICS2D_ABI_CONTACT_VALUE_NORMAL_Y, PHYSICS2D_ABI_CONTACT_VALUE_RESTITUTION,
    PHYSICS2D_ABI_CONTACT_VALUE_STRIDE, PHYSICS2D_ABI_JOINT_COMMON_VALUE_BREAK_FORCE,
    PHYSICS2D_ABI_JOINT_COMMON_VALUE_BREAK_TORQUE,
    PHYSICS2D_ABI_JOINT_COMMON_VALUE_LOCAL_ANCHOR_AX,
    PHYSICS2D_ABI_JOINT_COMMON_VALUE_LOCAL_ANCHOR_AY,
    PHYSICS2D_ABI_JOINT_COMMON_VALUE_LOCAL_ANCHOR_BX,
    PHYSICS2D_ABI_JOINT_COMMON_VALUE_LOCAL_ANCHOR_BY, PHYSICS2D_ABI_JOINT_FLAG_BROKEN,
    PHYSICS2D_ABI_JOINT_FLAG_COLLIDE_CONNECTED, PHYSICS2D_ABI_JOINT_FLAG_ENABLE_LIMIT,
    PHYSICS2D_ABI_JOINT_FLAG_ENABLE_LIMIT_SPRING, PHYSICS2D_ABI_JOINT_FLAG_ENABLE_MOTOR,
    PHYSICS2D_ABI_JOINT_FLAG_LINEAR_COORDINATE_A, PHYSICS2D_ABI_JOINT_FLAG_LINEAR_COORDINATE_B,
    PHYSICS2D_ABI_JOINT_KIND_DISTANCE, PHYSICS2D_ABI_JOINT_KIND_GEAR,
    PHYSICS2D_ABI_JOINT_KIND_MOUSE, PHYSICS2D_ABI_JOINT_KIND_PRISMATIC,
    PHYSICS2D_ABI_JOINT_KIND_PULLEY, PHYSICS2D_ABI_JOINT_KIND_REVOLUTE,
    PHYSICS2D_ABI_JOINT_KIND_ROPE, PHYSICS2D_ABI_JOINT_KIND_VALUE_COUNT,
    PHYSICS2D_ABI_JOINT_KIND_WELD, PHYSICS2D_ABI_JOINT_KIND_WHEEL,
    PHYSICS2D_ABI_JOINT_VALUE_FORCE_X, PHYSICS2D_ABI_JOINT_VALUE_FORCE_Y,
    PHYSICS2D_ABI_JOINT_VALUE_STRIDE, PHYSICS2D_ABI_JOINT_VALUE_TORQUE,
    PHYSICS2D_ABI_MAX_CONTACT_POINTS, PHYSICS2D_ABI_QUERY_VALUE_STRIDE,
    PHYSICS2D_ABI_SET_BODY_PAYLOAD_OFFSET_FLAGS, PHYSICS2D_ABI_SET_BODY_PAYLOAD_OFFSET_RESERVED,
    PHYSICS2D_ABI_SET_BODY_PAYLOAD_OFFSET_VALUES,
    PHYSICS2D_ABI_SET_COLLIDER_PAYLOAD_OFFSET_CATEGORY_BITS,
    PHYSICS2D_ABI_SET_COLLIDER_PAYLOAD_OFFSET_DENSITY,
    PHYSICS2D_ABI_SET_COLLIDER_PAYLOAD_OFFSET_FLAGS,
    PHYSICS2D_ABI_SET_COLLIDER_PAYLOAD_OFFSET_FRICTION,
    PHYSICS2D_ABI_SET_COLLIDER_PAYLOAD_OFFSET_GROUP_INDEX,
    PHYSICS2D_ABI_SET_COLLIDER_PAYLOAD_OFFSET_MASK_BITS,
    PHYSICS2D_ABI_SET_COLLIDER_PAYLOAD_OFFSET_RESTITUTION,
    PHYSICS2D_ABI_SET_COLLIDER_PAYLOAD_OFFSET_SHAPE, PHYSICS2D_ABI_SET_JOINT_PAYLOAD_OFFSET_BODY_A,
    PHYSICS2D_ABI_SET_JOINT_PAYLOAD_OFFSET_BODY_B,
    PHYSICS2D_ABI_SET_JOINT_PAYLOAD_OFFSET_COMMON_VALUES,
    PHYSICS2D_ABI_SET_JOINT_PAYLOAD_OFFSET_FLAGS, PHYSICS2D_ABI_SET_JOINT_PAYLOAD_OFFSET_KIND,
    PHYSICS2D_ABI_SET_JOINT_PAYLOAD_OFFSET_KIND_VALUES,
    PHYSICS2D_ABI_SET_SOLVER_CONFIG_PAYLOAD_OFFSET_FLAGS,
    PHYSICS2D_ABI_SET_SOLVER_CONFIG_PAYLOAD_OFFSET_MAX_CCD_ROTATION_SUBSTEPS,
    PHYSICS2D_ABI_SET_SOLVER_CONFIG_PAYLOAD_OFFSET_MAX_CCD_SUBSTEPS,
    PHYSICS2D_ABI_SET_SOLVER_CONFIG_PAYLOAD_OFFSET_POSITION_ITERATIONS,
    PHYSICS2D_ABI_SET_SOLVER_CONFIG_PAYLOAD_OFFSET_RESERVED0,
    PHYSICS2D_ABI_SET_SOLVER_CONFIG_PAYLOAD_OFFSET_RESERVED1,
    PHYSICS2D_ABI_SET_SOLVER_CONFIG_PAYLOAD_OFFSET_RESERVED2,
    PHYSICS2D_ABI_SET_SOLVER_CONFIG_PAYLOAD_OFFSET_VALUES,
    PHYSICS2D_ABI_SET_SOLVER_CONFIG_PAYLOAD_OFFSET_VELOCITY_ITERATIONS,
    PHYSICS2D_ABI_SHAPE_HEADER_BYTE_LENGTH, PHYSICS2D_ABI_SHAPE_HEADER_OFFSET_INTEGER_COUNT,
    PHYSICS2D_ABI_SHAPE_HEADER_OFFSET_KIND, PHYSICS2D_ABI_SHAPE_HEADER_OFFSET_SCALAR_COUNT,
    PHYSICS2D_ABI_SHAPE_HEADER_OFFSET_SCALARS, PHYSICS2D_ABI_SHAPE_HEADER_OFFSET_VERSION,
    PHYSICS2D_ABI_SHAPE_KIND_AABB, PHYSICS2D_ABI_SHAPE_KIND_CAPSULE,
    PHYSICS2D_ABI_SHAPE_KIND_CIRCLE, PHYSICS2D_ABI_SHAPE_KIND_OBB, PHYSICS2D_ABI_SHAPE_KIND_POINT,
    PHYSICS2D_ABI_SHAPE_KIND_POLYGON, PHYSICS2D_ABI_SHAPE_KIND_SEGMENT,
    PHYSICS2D_ABI_SOLVER_CONFIG_FLAG_ALLOW_SLEEPING,
    PHYSICS2D_ABI_SOLVER_CONFIG_FLAG_CONTINUOUS_COLLISION,
    PHYSICS2D_ABI_SOLVER_CONFIG_FLAG_WARM_STARTING, PHYSICS2D_ABI_VERSION,
};
use crate::reference_physics2d_abi::initialize_reference_physics2d_abi;
use crate::types::*;

/// Creates the executable reference ABI (TS `createPhysics2DAbi`). A drop-in backend shadows this
/// one constructor and returns the same seam over its own storage; every codec and wrapper stays
/// shared, which keeps the wire contract upstream-first.
pub fn create_physics2d_abi() -> Physics2DAbi {
    let mut out: Physics2DAbi = allocate_entity();
    initialize_physics2d_abi(&mut out);
    return out;
}

/// Allocates a world; `0` when the backend cannot (TS `createPhysics2DAbiWorld`).
pub fn create_physics2d_abi_world(abi: &Physics2DAbi) -> Physics2DAbiWorldHandle {
    return (abi.create_world)();
}

/// Installs the default backend into `out` (the construction initializer of
/// `create_physics2d_abi`).
// flight-lint: allow(conform-extra) D23 sweep (Principal 21f7557f): the construction initializer of the source create
pub fn initialize_physics2d_abi(out: &mut Physics2DAbi) {
    initialize_reference_physics2d_abi(out);
}

/// Destroys a world; false for a stale or busy handle (TS `destroyPhysics2DAbiWorld`).
pub fn destroy_physics2d_abi_world(abi: &Physics2DAbi, world: Physics2DAbiWorldHandle) -> bool {
    return (abi.destroy_world)(world);
}

/// Executes a command stream in order, stopping at the first failure, which `out` locates (TS
/// `executePhysics2DAbiCommands`).
// flight-lint: allow(conform-params) D9b: out first
pub fn execute_physics2d_abi_commands(
    out: &mut Physics2DAbiExecutionResult,
    abi: &Physics2DAbi,
    world: Physics2DAbiWorldHandle,
    commands: &Physics2DAbiCommandBuffer,
) -> bool {
    return (abi.execute)(world, commands, out);
}

/// Whether a handle names a live, idle world (TS `getPhysics2DAbiWorldStatus`).
pub fn get_physics2d_abi_world_status(
    abi: &Physics2DAbi,
    world: Physics2DAbiWorldHandle,
) -> Physics2DAbiWorldStatus {
    return (abi.get_world_status)(world);
}

/// Returns the wire body type mask, then the fixed rotation, bullet, sleeping, and sleep enabled bits.
// flight-lint: allow(contract-vocabulary, conform-extra) projects all five source constants as native scalar outputs
pub fn physics2d_abi_body_flag() -> (u32, u32, u32, u32, u32) {
    return (
        PHYSICS2D_ABI_BODY_FLAG_TYPE_MASK,
        PHYSICS2D_ABI_BODY_FLAG_FIXED_ROTATION,
        PHYSICS2D_ABI_BODY_FLAG_BULLET,
        PHYSICS2D_ABI_BODY_FLAG_SLEEPING,
        PHYSICS2D_ABI_BODY_FLAG_SLEEP_ENABLED,
    );
}

/// Returns the wire body type discriminants in dynamic, kinematic, static order.
// flight-lint: allow(conform-extra) exposes the corresponding TypeScript constant group as a native value
pub fn physics2d_abi_body_type() -> (u32, u32, u32) {
    return (
        PHYSICS2D_ABI_BODY_TYPE_DYNAMIC,
        PHYSICS2D_ABI_BODY_TYPE_KINEMATIC,
        PHYSICS2D_ABI_BODY_TYPE_STATIC,
    );
}

/// Returns the body readback value indexes in record order: x, y, angle, velocity x and y, angular
/// velocity, force x and y, torque, mass, inertia, center x and y, linear damping, angular damping,
/// gravity scale and sleep timer.
// flight-lint: allow(conform-extra) exposes the corresponding TypeScript constant group as a native value
pub fn physics2d_abi_body_value() -> (
    usize,
    usize,
    usize,
    usize,
    usize,
    usize,
    usize,
    usize,
    usize,
    usize,
    usize,
    usize,
    usize,
    usize,
    usize,
    usize,
    usize,
) {
    return (
        PHYSICS2D_ABI_BODY_VALUE_X,
        PHYSICS2D_ABI_BODY_VALUE_Y,
        PHYSICS2D_ABI_BODY_VALUE_ANGLE,
        PHYSICS2D_ABI_BODY_VALUE_VELOCITY_X,
        PHYSICS2D_ABI_BODY_VALUE_VELOCITY_Y,
        PHYSICS2D_ABI_BODY_VALUE_ANGULAR_VELOCITY,
        PHYSICS2D_ABI_BODY_VALUE_FORCE_X,
        PHYSICS2D_ABI_BODY_VALUE_FORCE_Y,
        PHYSICS2D_ABI_BODY_VALUE_TORQUE,
        PHYSICS2D_ABI_BODY_VALUE_MASS,
        PHYSICS2D_ABI_BODY_VALUE_INERTIA,
        PHYSICS2D_ABI_BODY_VALUE_CENTER_X,
        PHYSICS2D_ABI_BODY_VALUE_CENTER_Y,
        PHYSICS2D_ABI_BODY_VALUE_LINEAR_DAMPING,
        PHYSICS2D_ABI_BODY_VALUE_ANGULAR_DAMPING,
        PHYSICS2D_ABI_BODY_VALUE_GRAVITY_SCALE,
        PHYSICS2D_ABI_BODY_VALUE_SLEEP_TIMER,
    );
}

/// Returns the number of scalar values per body readback record.
// flight-lint: allow(conform-extra) exposes the corresponding TypeScript constant as a native value
pub fn physics2d_abi_body_value_stride() -> usize {
    return PHYSICS2D_ABI_BODY_VALUE_STRIDE;
}

/// Returns capability bits for contact hooks, persistent worlds, queries, and selective readback
/// in that order.
// flight-lint: allow(conform-extra) exposes the corresponding TypeScript constant group as a native value
pub fn physics2d_abi_capability() -> (u32, u32, u32, u32) {
    return (
        PHYSICS2D_ABI_CAPABILITY_CONTACT_HOOKS,
        PHYSICS2D_ABI_CAPABILITY_PERSISTENT_WORLDS,
        PHYSICS2D_ABI_CAPABILITY_QUERIES,
        PHYSICS2D_ABI_CAPABILITY_SELECTIVE_READBACK,
    );
}

/// Returns the command record byte lengths in command kind order: set gravity, set solver config,
/// set body, destroy body, set collider minimum, destroy collider, set joint, destroy joint, body
/// action and wake body.
// flight-lint: allow(conform-extra) exposes the corresponding TypeScript constant group as a native value
pub fn physics2d_abi_command_byte_length() -> (
    usize,
    usize,
    usize,
    usize,
    usize,
    usize,
    usize,
    usize,
    usize,
    usize,
) {
    return (
        PHYSICS2D_ABI_COMMAND_BYTE_LENGTH_SET_GRAVITY,
        PHYSICS2D_ABI_COMMAND_BYTE_LENGTH_SET_SOLVER_CONFIG,
        PHYSICS2D_ABI_COMMAND_BYTE_LENGTH_SET_BODY,
        PHYSICS2D_ABI_COMMAND_BYTE_LENGTH_DESTROY_BODY,
        PHYSICS2D_ABI_COMMAND_BYTE_LENGTH_SET_COLLIDER_MINIMUM,
        PHYSICS2D_ABI_COMMAND_BYTE_LENGTH_DESTROY_COLLIDER,
        PHYSICS2D_ABI_COMMAND_BYTE_LENGTH_SET_JOINT,
        PHYSICS2D_ABI_COMMAND_BYTE_LENGTH_DESTROY_JOINT,
        PHYSICS2D_ABI_COMMAND_BYTE_LENGTH_BODY_ACTION,
        PHYSICS2D_ABI_COMMAND_BYTE_LENGTH_WAKE_BODY,
    );
}

/// Returns the size in bytes of the command stream header.
// flight-lint: allow(conform-extra) exposes the corresponding TypeScript constant as a native value
pub fn physics2d_abi_command_header_byte_length() -> usize {
    return PHYSICS2D_ABI_COMMAND_HEADER_BYTE_LENGTH;
}

/// Returns the command buffer header byte offsets: magic, version, byte length and command count.
// flight-lint: allow(conform-extra) exposes the corresponding TypeScript constant group as a native value
pub fn physics2d_abi_command_header_offset() -> (usize, usize, usize, usize) {
    return (
        PHYSICS2D_ABI_COMMAND_HEADER_OFFSET_MAGIC,
        PHYSICS2D_ABI_COMMAND_HEADER_OFFSET_VERSION,
        PHYSICS2D_ABI_COMMAND_HEADER_OFFSET_BYTE_LENGTH,
        PHYSICS2D_ABI_COMMAND_HEADER_OFFSET_COMMAND_COUNT,
    );
}

/// Returns wire command discriminants in set gravity, set solver config, set body, destroy body,
/// set collider, destroy collider, set joint, destroy joint, apply force, apply force at point,
/// apply linear impulse, apply linear impulse at point, apply torque, and wake body order.
// flight-lint: allow(contract-vocabulary, conform-extra) projects all fourteen source constants as native scalar outputs
pub fn physics2d_abi_command_kind() -> (
    u32,
    u32,
    u32,
    u32,
    u32,
    u32,
    u32,
    u32,
    u32,
    u32,
    u32,
    u32,
    u32,
    u32,
) {
    return (
        PHYSICS2D_ABI_COMMAND_KIND_SET_GRAVITY,
        PHYSICS2D_ABI_COMMAND_KIND_SET_SOLVER_CONFIG,
        PHYSICS2D_ABI_COMMAND_KIND_SET_BODY,
        PHYSICS2D_ABI_COMMAND_KIND_DESTROY_BODY,
        PHYSICS2D_ABI_COMMAND_KIND_SET_COLLIDER,
        PHYSICS2D_ABI_COMMAND_KIND_DESTROY_COLLIDER,
        PHYSICS2D_ABI_COMMAND_KIND_SET_JOINT,
        PHYSICS2D_ABI_COMMAND_KIND_DESTROY_JOINT,
        PHYSICS2D_ABI_COMMAND_KIND_APPLY_FORCE,
        PHYSICS2D_ABI_COMMAND_KIND_APPLY_FORCE_AT_POINT,
        PHYSICS2D_ABI_COMMAND_KIND_APPLY_LINEAR_IMPULSE,
        PHYSICS2D_ABI_COMMAND_KIND_APPLY_LINEAR_IMPULSE_AT_POINT,
        PHYSICS2D_ABI_COMMAND_KIND_APPLY_TORQUE,
        PHYSICS2D_ABI_COMMAND_KIND_WAKE_BODY,
    );
}

/// Returns the little-endian `P2DA` command stream magic.
// flight-lint: allow(conform-extra) exposes the corresponding TypeScript constant as a native value
pub fn physics2d_abi_command_magic() -> u32 {
    return PHYSICS2D_ABI_COMMAND_MAGIC;
}

/// Returns the size in bytes of each command record header.
// flight-lint: allow(conform-extra) exposes the corresponding TypeScript constant as a native value
pub fn physics2d_abi_command_record_header_byte_length() -> usize {
    return PHYSICS2D_ABI_COMMAND_RECORD_HEADER_BYTE_LENGTH;
}

/// Returns the command record header byte offsets: kind, byte length, object id and related id.
// flight-lint: allow(conform-extra) exposes the corresponding TypeScript constant group as a native value
pub fn physics2d_abi_command_record_offset() -> (usize, usize, usize, usize) {
    return (
        PHYSICS2D_ABI_COMMAND_RECORD_OFFSET_KIND,
        PHYSICS2D_ABI_COMMAND_RECORD_OFFSET_BYTE_LENGTH,
        PHYSICS2D_ABI_COMMAND_RECORD_OFFSET_OBJECT_ID,
        PHYSICS2D_ABI_COMMAND_RECORD_OFFSET_RELATED_ID,
    );
}

/// Returns the wire contact flag bits in enabled, sensor, touching order.
// flight-lint: allow(conform-extra) exposes the corresponding TypeScript constant group as a native value
pub fn physics2d_abi_contact_flag() -> (u32, u32, u32) {
    return (
        PHYSICS2D_ABI_CONTACT_FLAG_ENABLED,
        PHYSICS2D_ABI_CONTACT_FLAG_SENSOR,
        PHYSICS2D_ABI_CONTACT_FLAG_TOUCHING,
    );
}

/// Returns the contact readback id indexes: body a, body b, collider a and collider b.
// flight-lint: allow(conform-extra) exposes the corresponding TypeScript constant group as a native value
pub fn physics2d_abi_contact_id() -> (usize, usize, usize, usize) {
    return (
        PHYSICS2D_ABI_CONTACT_ID_BODY_A,
        PHYSICS2D_ABI_CONTACT_ID_BODY_B,
        PHYSICS2D_ABI_CONTACT_ID_COLLIDER_A,
        PHYSICS2D_ABI_CONTACT_ID_COLLIDER_B,
    );
}

/// Returns the number of ID values per contact readback record.
// flight-lint: allow(conform-extra) exposes the corresponding TypeScript constant as a native value
pub fn physics2d_abi_contact_id_stride() -> usize {
    return PHYSICS2D_ABI_CONTACT_ID_STRIDE;
}

/// Returns the contact point readback value indexes: x, y, depth, relative a x and y, and relative
/// b x and y.
// flight-lint: allow(conform-extra) exposes the corresponding TypeScript constant group as a native value
pub fn physics2d_abi_contact_point_value() -> (usize, usize, usize, usize, usize, usize, usize) {
    return (
        PHYSICS2D_ABI_CONTACT_POINT_VALUE_X,
        PHYSICS2D_ABI_CONTACT_POINT_VALUE_Y,
        PHYSICS2D_ABI_CONTACT_POINT_VALUE_DEPTH,
        PHYSICS2D_ABI_CONTACT_POINT_VALUE_RELATIVE_AX,
        PHYSICS2D_ABI_CONTACT_POINT_VALUE_RELATIVE_AY,
        PHYSICS2D_ABI_CONTACT_POINT_VALUE_RELATIVE_BX,
        PHYSICS2D_ABI_CONTACT_POINT_VALUE_RELATIVE_BY,
    );
}

/// Returns the number of scalar values per contact point readback record.
// flight-lint: allow(conform-extra) exposes the corresponding TypeScript constant as a native value
pub fn physics2d_abi_contact_point_value_stride() -> usize {
    return PHYSICS2D_ABI_CONTACT_POINT_VALUE_STRIDE;
}

/// Returns the contact readback value indexes: normal x, normal y, friction and restitution.
// flight-lint: allow(conform-extra) exposes the corresponding TypeScript constant group as a native value
pub fn physics2d_abi_contact_value() -> (usize, usize, usize, usize) {
    return (
        PHYSICS2D_ABI_CONTACT_VALUE_NORMAL_X,
        PHYSICS2D_ABI_CONTACT_VALUE_NORMAL_Y,
        PHYSICS2D_ABI_CONTACT_VALUE_FRICTION,
        PHYSICS2D_ABI_CONTACT_VALUE_RESTITUTION,
    );
}

/// Returns the number of scalar values per contact readback record.
// flight-lint: allow(conform-extra) exposes the corresponding TypeScript constant as a native value
pub fn physics2d_abi_contact_value_stride() -> usize {
    return PHYSICS2D_ABI_CONTACT_VALUE_STRIDE;
}

/// Returns the joint common value indexes: local anchor a x and y, local anchor b x and y, break
/// force and break torque.
// flight-lint: allow(conform-extra) exposes the corresponding TypeScript constant group as a native value
pub fn physics2d_abi_joint_common_value() -> (usize, usize, usize, usize, usize, usize) {
    return (
        PHYSICS2D_ABI_JOINT_COMMON_VALUE_LOCAL_ANCHOR_AX,
        PHYSICS2D_ABI_JOINT_COMMON_VALUE_LOCAL_ANCHOR_AY,
        PHYSICS2D_ABI_JOINT_COMMON_VALUE_LOCAL_ANCHOR_BX,
        PHYSICS2D_ABI_JOINT_COMMON_VALUE_LOCAL_ANCHOR_BY,
        PHYSICS2D_ABI_JOINT_COMMON_VALUE_BREAK_FORCE,
        PHYSICS2D_ABI_JOINT_COMMON_VALUE_BREAK_TORQUE,
    );
}

/// Returns the joint flags in collide connected, broken, enable motor, enable limit, enable limit
/// spring, linear coordinate A, and linear coordinate B order.
///
/// Gear joints reuse the motor and limit bit positions for their linear coordinates.
// flight-lint: allow(contract-vocabulary, conform-extra) projects all seven source constants as native scalar outputs
pub fn physics2d_abi_joint_flag() -> (u32, u32, u32, u32, u32, u32, u32) {
    return (
        PHYSICS2D_ABI_JOINT_FLAG_COLLIDE_CONNECTED,
        PHYSICS2D_ABI_JOINT_FLAG_BROKEN,
        PHYSICS2D_ABI_JOINT_FLAG_ENABLE_MOTOR,
        PHYSICS2D_ABI_JOINT_FLAG_ENABLE_LIMIT,
        PHYSICS2D_ABI_JOINT_FLAG_ENABLE_LIMIT_SPRING,
        PHYSICS2D_ABI_JOINT_FLAG_LINEAR_COORDINATE_A,
        PHYSICS2D_ABI_JOINT_FLAG_LINEAR_COORDINATE_B,
    );
}

/// Returns wire joint discriminants in distance, revolute, prismatic, weld, wheel, rope, mouse,
/// pulley, and gear order.
// flight-lint: allow(contract-vocabulary, conform-extra) projects all nine source constants as native scalar outputs
pub fn physics2d_abi_joint_kind() -> (u32, u32, u32, u32, u32, u32, u32, u32, u32) {
    return (
        PHYSICS2D_ABI_JOINT_KIND_DISTANCE,
        PHYSICS2D_ABI_JOINT_KIND_REVOLUTE,
        PHYSICS2D_ABI_JOINT_KIND_PRISMATIC,
        PHYSICS2D_ABI_JOINT_KIND_WELD,
        PHYSICS2D_ABI_JOINT_KIND_WHEEL,
        PHYSICS2D_ABI_JOINT_KIND_ROPE,
        PHYSICS2D_ABI_JOINT_KIND_MOUSE,
        PHYSICS2D_ABI_JOINT_KIND_PULLEY,
        PHYSICS2D_ABI_JOINT_KIND_GEAR,
    );
}

/// Returns the number of kind-specific scalar slots in a set-joint command.
// flight-lint: allow(conform-extra) exposes the corresponding TypeScript constant as a native value
pub fn physics2d_abi_joint_kind_value_count() -> usize {
    return PHYSICS2D_ABI_JOINT_KIND_VALUE_COUNT;
}

/// Returns the joint readback value indexes: force x, force y and torque.
// flight-lint: allow(conform-extra) exposes the corresponding TypeScript constant group as a native value
pub fn physics2d_abi_joint_value() -> (usize, usize, usize) {
    return (
        PHYSICS2D_ABI_JOINT_VALUE_FORCE_X,
        PHYSICS2D_ABI_JOINT_VALUE_FORCE_Y,
        PHYSICS2D_ABI_JOINT_VALUE_TORQUE,
    );
}

/// Returns the number of scalar values per joint readback record.
// flight-lint: allow(conform-extra) exposes the corresponding TypeScript constant as a native value
pub fn physics2d_abi_joint_value_stride() -> usize {
    return PHYSICS2D_ABI_JOINT_VALUE_STRIDE;
}

/// Returns the maximum number of points per contact.
// flight-lint: allow(conform-extra) exposes the corresponding TypeScript constant as a native value
pub fn physics2d_abi_max_contact_points() -> usize {
    return PHYSICS2D_ABI_MAX_CONTACT_POINTS;
}

/// Returns the number of scalar values per query hit.
// flight-lint: allow(conform-extra) exposes the corresponding TypeScript constant as a native value
pub fn physics2d_abi_query_value_stride() -> usize {
    return PHYSICS2D_ABI_QUERY_VALUE_STRIDE;
}

/// Returns the set-body command payload byte offsets: flags, reserved and values.
// flight-lint: allow(conform-extra) exposes the corresponding TypeScript constant group as a native value
pub fn physics2d_abi_set_body_payload_offset() -> (usize, usize, usize) {
    return (
        PHYSICS2D_ABI_SET_BODY_PAYLOAD_OFFSET_FLAGS,
        PHYSICS2D_ABI_SET_BODY_PAYLOAD_OFFSET_RESERVED,
        PHYSICS2D_ABI_SET_BODY_PAYLOAD_OFFSET_VALUES,
    );
}

/// Returns the set-collider command payload byte offsets: flags, category bits, mask bits, group
/// index, density, friction, restitution and shape.
// flight-lint: allow(conform-extra) exposes the corresponding TypeScript constant group as a native value
pub fn physics2d_abi_set_collider_payload_offset()
-> (usize, usize, usize, usize, usize, usize, usize, usize) {
    return (
        PHYSICS2D_ABI_SET_COLLIDER_PAYLOAD_OFFSET_FLAGS,
        PHYSICS2D_ABI_SET_COLLIDER_PAYLOAD_OFFSET_CATEGORY_BITS,
        PHYSICS2D_ABI_SET_COLLIDER_PAYLOAD_OFFSET_MASK_BITS,
        PHYSICS2D_ABI_SET_COLLIDER_PAYLOAD_OFFSET_GROUP_INDEX,
        PHYSICS2D_ABI_SET_COLLIDER_PAYLOAD_OFFSET_DENSITY,
        PHYSICS2D_ABI_SET_COLLIDER_PAYLOAD_OFFSET_FRICTION,
        PHYSICS2D_ABI_SET_COLLIDER_PAYLOAD_OFFSET_RESTITUTION,
        PHYSICS2D_ABI_SET_COLLIDER_PAYLOAD_OFFSET_SHAPE,
    );
}

/// Returns the set-joint command payload byte offsets: kind, body a, body b, flags, common values
/// and kind values.
// flight-lint: allow(conform-extra) exposes the corresponding TypeScript constant group as a native value
pub fn physics2d_abi_set_joint_payload_offset() -> (usize, usize, usize, usize, usize, usize) {
    return (
        PHYSICS2D_ABI_SET_JOINT_PAYLOAD_OFFSET_KIND,
        PHYSICS2D_ABI_SET_JOINT_PAYLOAD_OFFSET_BODY_A,
        PHYSICS2D_ABI_SET_JOINT_PAYLOAD_OFFSET_BODY_B,
        PHYSICS2D_ABI_SET_JOINT_PAYLOAD_OFFSET_FLAGS,
        PHYSICS2D_ABI_SET_JOINT_PAYLOAD_OFFSET_COMMON_VALUES,
        PHYSICS2D_ABI_SET_JOINT_PAYLOAD_OFFSET_KIND_VALUES,
    );
}

/// Returns the set-solver-config command payload byte offsets: flags, reserved 0, max CCD substeps,
/// max CCD rotation substeps, velocity iterations, position iterations, reserved 1, reserved 2 and
/// values.
// flight-lint: allow(conform-extra) exposes the corresponding TypeScript constant group as a native value
pub fn physics2d_abi_set_solver_config_payload_offset() -> (
    usize,
    usize,
    usize,
    usize,
    usize,
    usize,
    usize,
    usize,
    usize,
) {
    return (
        PHYSICS2D_ABI_SET_SOLVER_CONFIG_PAYLOAD_OFFSET_FLAGS,
        PHYSICS2D_ABI_SET_SOLVER_CONFIG_PAYLOAD_OFFSET_RESERVED0,
        PHYSICS2D_ABI_SET_SOLVER_CONFIG_PAYLOAD_OFFSET_MAX_CCD_SUBSTEPS,
        PHYSICS2D_ABI_SET_SOLVER_CONFIG_PAYLOAD_OFFSET_MAX_CCD_ROTATION_SUBSTEPS,
        PHYSICS2D_ABI_SET_SOLVER_CONFIG_PAYLOAD_OFFSET_VELOCITY_ITERATIONS,
        PHYSICS2D_ABI_SET_SOLVER_CONFIG_PAYLOAD_OFFSET_POSITION_ITERATIONS,
        PHYSICS2D_ABI_SET_SOLVER_CONFIG_PAYLOAD_OFFSET_RESERVED1,
        PHYSICS2D_ABI_SET_SOLVER_CONFIG_PAYLOAD_OFFSET_RESERVED2,
        PHYSICS2D_ABI_SET_SOLVER_CONFIG_PAYLOAD_OFFSET_VALUES,
    );
}

/// Returns the size in bytes of a packed collision shape header.
// flight-lint: allow(conform-extra) exposes the corresponding TypeScript constant as a native value
pub fn physics2d_abi_shape_header_byte_length() -> usize {
    return PHYSICS2D_ABI_SHAPE_HEADER_BYTE_LENGTH;
}

/// Returns the shape header byte offsets: kind, scalar count, integer count, version and scalars.
// flight-lint: allow(conform-extra) exposes the corresponding TypeScript constant group as a native value
pub fn physics2d_abi_shape_header_offset() -> (usize, usize, usize, usize, usize) {
    return (
        PHYSICS2D_ABI_SHAPE_HEADER_OFFSET_KIND,
        PHYSICS2D_ABI_SHAPE_HEADER_OFFSET_SCALAR_COUNT,
        PHYSICS2D_ABI_SHAPE_HEADER_OFFSET_INTEGER_COUNT,
        PHYSICS2D_ABI_SHAPE_HEADER_OFFSET_VERSION,
        PHYSICS2D_ABI_SHAPE_HEADER_OFFSET_SCALARS,
    );
}

/// Returns wire shape discriminants in circle, AABB, OBB, capsule, polygon, segment, and point order.
// flight-lint: allow(contract-vocabulary, conform-extra) projects all seven source constants as native scalar outputs
pub fn physics2d_abi_shape_kind() -> (u32, u32, u32, u32, u32, u32, u32) {
    return (
        PHYSICS2D_ABI_SHAPE_KIND_CIRCLE,
        PHYSICS2D_ABI_SHAPE_KIND_AABB,
        PHYSICS2D_ABI_SHAPE_KIND_OBB,
        PHYSICS2D_ABI_SHAPE_KIND_CAPSULE,
        PHYSICS2D_ABI_SHAPE_KIND_POLYGON,
        PHYSICS2D_ABI_SHAPE_KIND_SEGMENT,
        PHYSICS2D_ABI_SHAPE_KIND_POINT,
    );
}

/// Returns the solver configuration bits in allow sleeping, continuous collision, warm starting order.
// flight-lint: allow(conform-extra) exposes the corresponding TypeScript constant group as a native value
pub fn physics2d_abi_solver_config_flag() -> (u32, u32, u32) {
    return (
        PHYSICS2D_ABI_SOLVER_CONFIG_FLAG_ALLOW_SLEEPING,
        PHYSICS2D_ABI_SOLVER_CONFIG_FLAG_CONTINUOUS_COLLISION,
        PHYSICS2D_ABI_SOLVER_CONFIG_FLAG_WARM_STARTING,
    );
}

/// Returns the wire version used by the command stream and backend.
// flight-lint: allow(conform-extra) exposes the corresponding TypeScript constant as a native value
pub fn physics2d_abi_version() -> u32 {
    return PHYSICS2D_ABI_VERSION;
}

/// Packs the selected bodies (all, in id order, for `None`) into `out` (TS
/// `readPhysics2DAbiBodies`).
// flight-lint: allow(conform-params) D9b: out first
pub fn read_physics2d_abi_bodies(
    out: &mut Physics2DAbiBodyBuffer,
    abi: &Physics2DAbi,
    world: Physics2DAbiWorldHandle,
    body_ids: Option<&Uint32Array>,
) -> bool {
    return (abi.read_bodies)(world, body_ids, out);
}

/// Packs the selected contacts and their points into `out` (TS `readPhysics2DAbiContacts`).
// flight-lint: allow(conform-params) D9b: out first
pub fn read_physics2d_abi_contacts(
    out: &mut Physics2DAbiContactBuffer,
    abi: &Physics2DAbi,
    world: Physics2DAbiWorldHandle,
    selection: Physics2DAbiContactSelection,
) -> bool {
    return (abi.read_contacts)(world, selection, out);
}

/// Packs joint reactions, then the joints broken by the last step, into `out` (TS
/// `readPhysics2DAbiJoints`).
// flight-lint: allow(conform-params) D9b: out first
pub fn read_physics2d_abi_joints(
    out: &mut Physics2DAbiJointBuffer,
    abi: &Physics2DAbi,
    world: Physics2DAbiWorldHandle,
) -> bool {
    return (abi.read_joints)(world, out);
}

/// Advances a world by `dt`, running the optional contact hooks synchronously (TS
/// `stepPhysics2DAbiWorld`).
pub fn step_physics2d_abi_world(
    abi: &Physics2DAbi,
    world: Physics2DAbiWorldHandle,
    dt: f64,
    hooks: Option<&Physics2DAbiContactHooks>,
) -> Physics2DAbiStepStatus {
    return (abi.step)(world, dt, hooks);
}
