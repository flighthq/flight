//! flight-compiler: rust-only — TypeScript exposes the corresponding constants directly.

use super::physics3d_abi_layout::*;

/// Returns the value of an exact `Physics3DAbiBodyFlag` key (`TypeMask`, `FixedRotation`, `Bullet`,
/// `Sleeping`, `SleepEnabled`), or `None` for an unknown key.
// flight-lint: allow(conform-extra) exposes the TypeScript Physics3DAbiBodyFlag value namespace to native callers
pub fn physics3d_abi_body_flag(label: &str) -> Option<u32> {
    return match label {
        "TypeMask" => Some(PHYSICS3D_ABI_BODY_FLAG_TYPE_MASK),
        "FixedRotation" => Some(PHYSICS3D_ABI_BODY_FLAG_FIXED_ROTATION),
        "Bullet" => Some(PHYSICS3D_ABI_BODY_FLAG_BULLET),
        "Sleeping" => Some(PHYSICS3D_ABI_BODY_FLAG_SLEEPING),
        "SleepEnabled" => Some(PHYSICS3D_ABI_BODY_FLAG_SLEEP_ENABLED),
        _ => None,
    };
}

/// Returns the value of an exact `Physics3DAbiBodyType` key (`Dynamic`, `Kinematic`, `Static`), or
/// `None` for an unknown key.
// flight-lint: allow(conform-extra) exposes the TypeScript Physics3DAbiBodyType value namespace to native callers
pub fn physics3d_abi_body_type(label: &str) -> Option<u32> {
    return match label {
        "Dynamic" => Some(PHYSICS3D_ABI_BODY_TYPE_DYNAMIC),
        "Kinematic" => Some(PHYSICS3D_ABI_BODY_TYPE_KINEMATIC),
        "Static" => Some(PHYSICS3D_ABI_BODY_TYPE_STATIC),
        _ => None,
    };
}

/// Returns the slot index of an exact `Physics3DAbiBodyValue` key (`X` through `SleepTimer`) within a
/// body's value record, or `None` for an unknown key.
// flight-lint: allow(conform-extra) exposes the TypeScript Physics3DAbiBodyValue value namespace to native callers
pub fn physics3d_abi_body_value(label: &str) -> Option<u32> {
    let index = match label {
        "X" => PHYSICS3D_ABI_BODY_VALUE_X,
        "Y" => PHYSICS3D_ABI_BODY_VALUE_Y,
        "Z" => PHYSICS3D_ABI_BODY_VALUE_Z,
        "OrientationX" => PHYSICS3D_ABI_BODY_VALUE_ORIENTATION_X,
        "OrientationY" => PHYSICS3D_ABI_BODY_VALUE_ORIENTATION_Y,
        "OrientationZ" => PHYSICS3D_ABI_BODY_VALUE_ORIENTATION_Z,
        "OrientationW" => PHYSICS3D_ABI_BODY_VALUE_ORIENTATION_W,
        "VelocityX" => PHYSICS3D_ABI_BODY_VALUE_VELOCITY_X,
        "VelocityY" => PHYSICS3D_ABI_BODY_VALUE_VELOCITY_Y,
        "VelocityZ" => PHYSICS3D_ABI_BODY_VALUE_VELOCITY_Z,
        "AngularVelocityX" => PHYSICS3D_ABI_BODY_VALUE_ANGULAR_VELOCITY_X,
        "AngularVelocityY" => PHYSICS3D_ABI_BODY_VALUE_ANGULAR_VELOCITY_Y,
        "AngularVelocityZ" => PHYSICS3D_ABI_BODY_VALUE_ANGULAR_VELOCITY_Z,
        "ForceX" => PHYSICS3D_ABI_BODY_VALUE_FORCE_X,
        "ForceY" => PHYSICS3D_ABI_BODY_VALUE_FORCE_Y,
        "ForceZ" => PHYSICS3D_ABI_BODY_VALUE_FORCE_Z,
        "TorqueX" => PHYSICS3D_ABI_BODY_VALUE_TORQUE_X,
        "TorqueY" => PHYSICS3D_ABI_BODY_VALUE_TORQUE_Y,
        "TorqueZ" => PHYSICS3D_ABI_BODY_VALUE_TORQUE_Z,
        "Mass" => PHYSICS3D_ABI_BODY_VALUE_MASS,
        "InertiaXX" => PHYSICS3D_ABI_BODY_VALUE_INERTIA_XX,
        "InertiaYY" => PHYSICS3D_ABI_BODY_VALUE_INERTIA_YY,
        "InertiaZZ" => PHYSICS3D_ABI_BODY_VALUE_INERTIA_ZZ,
        "InertiaXY" => PHYSICS3D_ABI_BODY_VALUE_INERTIA_XY,
        "InertiaXZ" => PHYSICS3D_ABI_BODY_VALUE_INERTIA_XZ,
        "InertiaYZ" => PHYSICS3D_ABI_BODY_VALUE_INERTIA_YZ,
        "CenterX" => PHYSICS3D_ABI_BODY_VALUE_CENTER_X,
        "CenterY" => PHYSICS3D_ABI_BODY_VALUE_CENTER_Y,
        "CenterZ" => PHYSICS3D_ABI_BODY_VALUE_CENTER_Z,
        "LinearDamping" => PHYSICS3D_ABI_BODY_VALUE_LINEAR_DAMPING,
        "AngularDamping" => PHYSICS3D_ABI_BODY_VALUE_ANGULAR_DAMPING,
        "GravityScale" => PHYSICS3D_ABI_BODY_VALUE_GRAVITY_SCALE,
        "SleepTimer" => PHYSICS3D_ABI_BODY_VALUE_SLEEP_TIMER,
        _ => return None,
    };
    return u32::try_from(index).ok();
}

/// Returns `PHYSICS3D_ABI_BODY_VALUE_STRIDE`.
// flight-lint: allow(conform-extra) exposes the corresponding TypeScript constant as a native value
pub fn physics3d_abi_body_value_stride() -> usize {
    return PHYSICS3D_ABI_BODY_VALUE_STRIDE;
}

/// Returns the value of an exact `Physics3DAbiCapability` key (`ContactHooks`, `PersistentWorlds`,
/// `Queries`, `SelectiveReadback`), or `None` for an unknown key.
// flight-lint: allow(conform-extra) exposes the TypeScript Physics3DAbiCapability value namespace to native callers
pub fn physics3d_abi_capability(label: &str) -> Option<u32> {
    return match label {
        "ContactHooks" => Some(PHYSICS3D_ABI_CAPABILITY_CONTACT_HOOKS),
        "PersistentWorlds" => Some(PHYSICS3D_ABI_CAPABILITY_PERSISTENT_WORLDS),
        "Queries" => Some(PHYSICS3D_ABI_CAPABILITY_QUERIES),
        "SelectiveReadback" => Some(PHYSICS3D_ABI_CAPABILITY_SELECTIVE_READBACK),
        _ => None,
    };
}

/// Returns the record byte length of an exact `Physics3DAbiCommandByteLength` key (`SetGravity`,
/// `SetSolverConfig`, `SetBody`, `DestroyBody`, `SetColliderMinimum`, `DestroyCollider`, `SetJoint`,
/// `DestroyJoint`, `BodyAction`, `WakeBody`), or `None` for an unknown key.
// flight-lint: allow(conform-extra) exposes the TypeScript Physics3DAbiCommandByteLength value namespace to native callers
pub fn physics3d_abi_command_byte_length(label: &str) -> Option<u32> {
    let length = match label {
        "SetGravity" => PHYSICS3D_ABI_COMMAND_BYTE_LENGTH_SET_GRAVITY,
        "SetSolverConfig" => PHYSICS3D_ABI_COMMAND_BYTE_LENGTH_SET_SOLVER_CONFIG,
        "SetBody" => PHYSICS3D_ABI_COMMAND_BYTE_LENGTH_SET_BODY,
        "DestroyBody" => PHYSICS3D_ABI_COMMAND_BYTE_LENGTH_DESTROY_BODY,
        "SetColliderMinimum" => PHYSICS3D_ABI_COMMAND_BYTE_LENGTH_SET_COLLIDER_MINIMUM,
        "DestroyCollider" => PHYSICS3D_ABI_COMMAND_BYTE_LENGTH_DESTROY_COLLIDER,
        "SetJoint" => PHYSICS3D_ABI_COMMAND_BYTE_LENGTH_SET_JOINT,
        "DestroyJoint" => PHYSICS3D_ABI_COMMAND_BYTE_LENGTH_DESTROY_JOINT,
        "BodyAction" => PHYSICS3D_ABI_COMMAND_BYTE_LENGTH_BODY_ACTION,
        "WakeBody" => PHYSICS3D_ABI_COMMAND_BYTE_LENGTH_WAKE_BODY,
        _ => return None,
    };
    return u32::try_from(length).ok();
}

/// Returns `PHYSICS3D_ABI_COMMAND_HEADER_BYTE_LENGTH`.
// flight-lint: allow(conform-extra) exposes the corresponding TypeScript constant as a native value
pub fn physics3d_abi_command_header_byte_length() -> usize {
    return PHYSICS3D_ABI_COMMAND_HEADER_BYTE_LENGTH;
}

/// Returns the byte offset of an exact `Physics3DAbiCommandHeaderOffset` key (`Magic`, `Version`,
/// `ByteLength`, `CommandCount`), or `None` for an unknown key.
// flight-lint: allow(conform-extra) exposes the TypeScript Physics3DAbiCommandHeaderOffset value namespace to native callers
pub fn physics3d_abi_command_header_offset(label: &str) -> Option<u32> {
    let offset = match label {
        "Magic" => PHYSICS3D_ABI_COMMAND_HEADER_OFFSET_MAGIC,
        "Version" => PHYSICS3D_ABI_COMMAND_HEADER_OFFSET_VERSION,
        "ByteLength" => PHYSICS3D_ABI_COMMAND_HEADER_OFFSET_BYTE_LENGTH,
        "CommandCount" => PHYSICS3D_ABI_COMMAND_HEADER_OFFSET_COMMAND_COUNT,
        _ => return None,
    };
    return u32::try_from(offset).ok();
}

/// Returns the value of an exact `Physics3DAbiCommandKind` key (`SetGravity` through `WakeBody`),
/// or `None` for an unknown key.
// flight-lint: allow(conform-extra) exposes the TypeScript Physics3DAbiCommandKind value namespace to native callers
pub fn physics3d_abi_command_kind(label: &str) -> Option<u32> {
    return match label {
        "SetGravity" => Some(PHYSICS3D_ABI_COMMAND_KIND_SET_GRAVITY),
        "SetSolverConfig" => Some(PHYSICS3D_ABI_COMMAND_KIND_SET_SOLVER_CONFIG),
        "SetBody" => Some(PHYSICS3D_ABI_COMMAND_KIND_SET_BODY),
        "DestroyBody" => Some(PHYSICS3D_ABI_COMMAND_KIND_DESTROY_BODY),
        "SetCollider" => Some(PHYSICS3D_ABI_COMMAND_KIND_SET_COLLIDER),
        "DestroyCollider" => Some(PHYSICS3D_ABI_COMMAND_KIND_DESTROY_COLLIDER),
        "SetJoint" => Some(PHYSICS3D_ABI_COMMAND_KIND_SET_JOINT),
        "DestroyJoint" => Some(PHYSICS3D_ABI_COMMAND_KIND_DESTROY_JOINT),
        "ApplyForce" => Some(PHYSICS3D_ABI_COMMAND_KIND_APPLY_FORCE),
        "ApplyForceAtPoint" => Some(PHYSICS3D_ABI_COMMAND_KIND_APPLY_FORCE_AT_POINT),
        "ApplyLinearImpulse" => Some(PHYSICS3D_ABI_COMMAND_KIND_APPLY_LINEAR_IMPULSE),
        "ApplyLinearImpulseAtPoint" => {
            Some(PHYSICS3D_ABI_COMMAND_KIND_APPLY_LINEAR_IMPULSE_AT_POINT)
        }
        "ApplyTorque" => Some(PHYSICS3D_ABI_COMMAND_KIND_APPLY_TORQUE),
        "WakeBody" => Some(PHYSICS3D_ABI_COMMAND_KIND_WAKE_BODY),
        _ => None,
    };
}

/// Returns `PHYSICS3D_ABI_COMMAND_MAGIC`.
// flight-lint: allow(conform-extra) exposes the corresponding TypeScript constant as a native value
pub fn physics3d_abi_command_magic() -> u32 {
    return PHYSICS3D_ABI_COMMAND_MAGIC;
}

/// Returns `PHYSICS3D_ABI_COMMAND_RECORD_HEADER_BYTE_LENGTH`.
// flight-lint: allow(conform-extra) exposes the corresponding TypeScript constant as a native value
pub fn physics3d_abi_command_record_header_byte_length() -> usize {
    return PHYSICS3D_ABI_COMMAND_RECORD_HEADER_BYTE_LENGTH;
}

/// Returns the byte offset of an exact `Physics3DAbiCommandRecordOffset` key (`Kind`, `ByteLength`,
/// `ObjectId`, `RelatedId`), or `None` for an unknown key.
// flight-lint: allow(conform-extra) exposes the TypeScript Physics3DAbiCommandRecordOffset value namespace to native callers
pub fn physics3d_abi_command_record_offset(label: &str) -> Option<u32> {
    let offset = match label {
        "Kind" => PHYSICS3D_ABI_COMMAND_RECORD_OFFSET_KIND,
        "ByteLength" => PHYSICS3D_ABI_COMMAND_RECORD_OFFSET_BYTE_LENGTH,
        "ObjectId" => PHYSICS3D_ABI_COMMAND_RECORD_OFFSET_OBJECT_ID,
        "RelatedId" => PHYSICS3D_ABI_COMMAND_RECORD_OFFSET_RELATED_ID,
        _ => return None,
    };
    return u32::try_from(offset).ok();
}

/// Returns the value of an exact `Physics3DAbiContactFlag` key (`Enabled`, `Sensor`, `Touching`),
/// or `None` for an unknown key.
// flight-lint: allow(conform-extra) exposes the TypeScript Physics3DAbiContactFlag value namespace to native callers
pub fn physics3d_abi_contact_flag(label: &str) -> Option<u32> {
    return match label {
        "Enabled" => Some(PHYSICS3D_ABI_CONTACT_FLAG_ENABLED),
        "Sensor" => Some(PHYSICS3D_ABI_CONTACT_FLAG_SENSOR),
        "Touching" => Some(PHYSICS3D_ABI_CONTACT_FLAG_TOUCHING),
        _ => None,
    };
}

/// Returns the slot index of an exact `Physics3DAbiContactId` key (`BodyA`, `BodyB`, `ColliderA`,
/// `ColliderB`) within a contact's id record, or `None` for an unknown key.
// flight-lint: allow(conform-extra) exposes the TypeScript Physics3DAbiContactId value namespace to native callers
pub fn physics3d_abi_contact_id(label: &str) -> Option<u32> {
    let index = match label {
        "BodyA" => PHYSICS3D_ABI_CONTACT_ID_BODY_A,
        "BodyB" => PHYSICS3D_ABI_CONTACT_ID_BODY_B,
        "ColliderA" => PHYSICS3D_ABI_CONTACT_ID_COLLIDER_A,
        "ColliderB" => PHYSICS3D_ABI_CONTACT_ID_COLLIDER_B,
        _ => return None,
    };
    return u32::try_from(index).ok();
}

/// Returns `PHYSICS3D_ABI_CONTACT_ID_STRIDE`.
// flight-lint: allow(conform-extra) exposes the corresponding TypeScript constant as a native value
pub fn physics3d_abi_contact_id_stride() -> usize {
    return PHYSICS3D_ABI_CONTACT_ID_STRIDE;
}

/// Returns the slot index of an exact `Physics3DAbiContactPointValue` key (`X`, `Y`, `Z`, `Depth`,
/// `RelativeAX`, `RelativeAY`, `RelativeAZ`, `RelativeBX`, `RelativeBY`, `RelativeBZ`) within a
/// contact point's value record, or `None` for an unknown key.
// flight-lint: allow(conform-extra) exposes the TypeScript Physics3DAbiContactPointValue value namespace to native callers
pub fn physics3d_abi_contact_point_value(label: &str) -> Option<u32> {
    let index = match label {
        "X" => PHYSICS3D_ABI_CONTACT_POINT_VALUE_X,
        "Y" => PHYSICS3D_ABI_CONTACT_POINT_VALUE_Y,
        "Z" => PHYSICS3D_ABI_CONTACT_POINT_VALUE_Z,
        "Depth" => PHYSICS3D_ABI_CONTACT_POINT_VALUE_DEPTH,
        "RelativeAX" => PHYSICS3D_ABI_CONTACT_POINT_VALUE_RELATIVE_AX,
        "RelativeAY" => PHYSICS3D_ABI_CONTACT_POINT_VALUE_RELATIVE_AY,
        "RelativeAZ" => PHYSICS3D_ABI_CONTACT_POINT_VALUE_RELATIVE_AZ,
        "RelativeBX" => PHYSICS3D_ABI_CONTACT_POINT_VALUE_RELATIVE_BX,
        "RelativeBY" => PHYSICS3D_ABI_CONTACT_POINT_VALUE_RELATIVE_BY,
        "RelativeBZ" => PHYSICS3D_ABI_CONTACT_POINT_VALUE_RELATIVE_BZ,
        _ => return None,
    };
    return u32::try_from(index).ok();
}

/// Returns `PHYSICS3D_ABI_CONTACT_POINT_VALUE_STRIDE`.
// flight-lint: allow(conform-extra) exposes the corresponding TypeScript constant as a native value
pub fn physics3d_abi_contact_point_value_stride() -> usize {
    return PHYSICS3D_ABI_CONTACT_POINT_VALUE_STRIDE;
}

/// Returns the slot index of an exact `Physics3DAbiContactValue` key (`NormalX`, `NormalY`,
/// `NormalZ`, `Friction`, `Restitution`) within a contact's value record, or `None` for an unknown
/// key.
// flight-lint: allow(conform-extra) exposes the TypeScript Physics3DAbiContactValue value namespace to native callers
pub fn physics3d_abi_contact_value(label: &str) -> Option<u32> {
    let index = match label {
        "NormalX" => PHYSICS3D_ABI_CONTACT_VALUE_NORMAL_X,
        "NormalY" => PHYSICS3D_ABI_CONTACT_VALUE_NORMAL_Y,
        "NormalZ" => PHYSICS3D_ABI_CONTACT_VALUE_NORMAL_Z,
        "Friction" => PHYSICS3D_ABI_CONTACT_VALUE_FRICTION,
        "Restitution" => PHYSICS3D_ABI_CONTACT_VALUE_RESTITUTION,
        _ => return None,
    };
    return u32::try_from(index).ok();
}

/// Returns `PHYSICS3D_ABI_CONTACT_VALUE_STRIDE`.
// flight-lint: allow(conform-extra) exposes the corresponding TypeScript constant as a native value
pub fn physics3d_abi_contact_value_stride() -> usize {
    return PHYSICS3D_ABI_CONTACT_VALUE_STRIDE;
}

/// Returns the value of an exact `Physics3DAbiJointFlag` key (`CollideConnected`, `Broken`), or
/// `None` for an unknown key.
// flight-lint: allow(conform-extra) exposes the TypeScript Physics3DAbiJointFlag value namespace to native callers
pub fn physics3d_abi_joint_flag(label: &str) -> Option<u32> {
    return match label {
        "CollideConnected" => Some(PHYSICS3D_ABI_JOINT_FLAG_COLLIDE_CONNECTED),
        "Broken" => Some(PHYSICS3D_ABI_JOINT_FLAG_BROKEN),
        _ => None,
    };
}

/// Returns the value of an exact `Physics3DAbiJointKind` key (`BallAndSocket`, `Distance`, `Fixed`,
/// `Hinge`, `Slider`, `ConeTwist`, `Generic6Dof`), or `None` for an unknown key.
// flight-lint: allow(conform-extra) exposes the TypeScript Physics3DAbiJointKind value namespace to native callers
pub fn physics3d_abi_joint_kind(label: &str) -> Option<u32> {
    return match label {
        "BallAndSocket" => Some(PHYSICS3D_ABI_JOINT_KIND_BALL_AND_SOCKET),
        "Distance" => Some(PHYSICS3D_ABI_JOINT_KIND_DISTANCE),
        "Fixed" => Some(PHYSICS3D_ABI_JOINT_KIND_FIXED),
        "Hinge" => Some(PHYSICS3D_ABI_JOINT_KIND_HINGE),
        "Slider" => Some(PHYSICS3D_ABI_JOINT_KIND_SLIDER),
        "ConeTwist" => Some(PHYSICS3D_ABI_JOINT_KIND_CONE_TWIST),
        "Generic6Dof" => Some(PHYSICS3D_ABI_JOINT_KIND_GENERIC_6_DOF),
        _ => None,
    };
}

/// Returns the slot index of an exact `Physics3DAbiJointValue` key (`ForceX`, `ForceY`, `ForceZ`,
/// `TorqueX`, `TorqueY`, `TorqueZ`) within a joint's value record, or `None` for an unknown key.
// flight-lint: allow(conform-extra) exposes the TypeScript Physics3DAbiJointValue value namespace to native callers
pub fn physics3d_abi_joint_value(label: &str) -> Option<u32> {
    let index = match label {
        "ForceX" => PHYSICS3D_ABI_JOINT_VALUE_FORCE_X,
        "ForceY" => PHYSICS3D_ABI_JOINT_VALUE_FORCE_Y,
        "ForceZ" => PHYSICS3D_ABI_JOINT_VALUE_FORCE_Z,
        "TorqueX" => PHYSICS3D_ABI_JOINT_VALUE_TORQUE_X,
        "TorqueY" => PHYSICS3D_ABI_JOINT_VALUE_TORQUE_Y,
        "TorqueZ" => PHYSICS3D_ABI_JOINT_VALUE_TORQUE_Z,
        _ => return None,
    };
    return u32::try_from(index).ok();
}

/// Returns `PHYSICS3D_ABI_JOINT_VALUE_STRIDE`.
// flight-lint: allow(conform-extra) exposes the corresponding TypeScript constant as a native value
pub fn physics3d_abi_joint_value_stride() -> usize {
    return PHYSICS3D_ABI_JOINT_VALUE_STRIDE;
}

/// Returns `PHYSICS3D_ABI_MAX_CONTACT_POINTS`.
// flight-lint: allow(conform-extra) exposes the corresponding TypeScript constant as a native value
pub fn physics3d_abi_max_contact_points() -> usize {
    return PHYSICS3D_ABI_MAX_CONTACT_POINTS;
}

/// Returns the slot index of an exact `Physics3DAbiQueryValue` key (`Fraction`, `X`, `Y`, `Z`,
/// `NormalX`, `NormalY`, `NormalZ`) within a query hit's value record, or `None` for an unknown key.
// flight-lint: allow(conform-extra) exposes the TypeScript Physics3DAbiQueryValue value namespace to native callers
pub fn physics3d_abi_query_value(label: &str) -> Option<u32> {
    let index = match label {
        "Fraction" => PHYSICS3D_ABI_QUERY_VALUE_FRACTION,
        "X" => PHYSICS3D_ABI_QUERY_VALUE_X,
        "Y" => PHYSICS3D_ABI_QUERY_VALUE_Y,
        "Z" => PHYSICS3D_ABI_QUERY_VALUE_Z,
        "NormalX" => PHYSICS3D_ABI_QUERY_VALUE_NORMAL_X,
        "NormalY" => PHYSICS3D_ABI_QUERY_VALUE_NORMAL_Y,
        "NormalZ" => PHYSICS3D_ABI_QUERY_VALUE_NORMAL_Z,
        _ => return None,
    };
    return u32::try_from(index).ok();
}

/// Returns `PHYSICS3D_ABI_QUERY_VALUE_STRIDE`.
// flight-lint: allow(conform-extra) exposes the corresponding TypeScript constant as a native value
pub fn physics3d_abi_query_value_stride() -> usize {
    return PHYSICS3D_ABI_QUERY_VALUE_STRIDE;
}

/// Returns the byte offset of an exact `Physics3DAbiSetBodyPayloadOffset` key (`Flags`, `Reserved`,
/// `Values`), or `None` for an unknown key.
// flight-lint: allow(conform-extra) exposes the TypeScript Physics3DAbiSetBodyPayloadOffset value namespace to native callers
pub fn physics3d_abi_set_body_payload_offset(label: &str) -> Option<u32> {
    let offset = match label {
        "Flags" => PHYSICS3D_ABI_SET_BODY_PAYLOAD_OFFSET_FLAGS,
        "Reserved" => PHYSICS3D_ABI_SET_BODY_PAYLOAD_OFFSET_RESERVED,
        "Values" => PHYSICS3D_ABI_SET_BODY_PAYLOAD_OFFSET_VALUES,
        _ => return None,
    };
    return u32::try_from(offset).ok();
}

/// Returns the byte offset of an exact `Physics3DAbiSetColliderPayloadOffset` key (`Flags`,
/// `CategoryBits`, `MaskBits`, `GroupIndex`, `Density`, `Friction`, `Restitution`, `Shape`), or
/// `None` for an unknown key.
// flight-lint: allow(conform-extra) exposes the TypeScript Physics3DAbiSetColliderPayloadOffset value namespace to native callers
pub fn physics3d_abi_set_collider_payload_offset(label: &str) -> Option<u32> {
    let offset = match label {
        "Flags" => PHYSICS3D_ABI_SET_COLLIDER_PAYLOAD_OFFSET_FLAGS,
        "CategoryBits" => PHYSICS3D_ABI_SET_COLLIDER_PAYLOAD_OFFSET_CATEGORY_BITS,
        "MaskBits" => PHYSICS3D_ABI_SET_COLLIDER_PAYLOAD_OFFSET_MASK_BITS,
        "GroupIndex" => PHYSICS3D_ABI_SET_COLLIDER_PAYLOAD_OFFSET_GROUP_INDEX,
        "Density" => PHYSICS3D_ABI_SET_COLLIDER_PAYLOAD_OFFSET_DENSITY,
        "Friction" => PHYSICS3D_ABI_SET_COLLIDER_PAYLOAD_OFFSET_FRICTION,
        "Restitution" => PHYSICS3D_ABI_SET_COLLIDER_PAYLOAD_OFFSET_RESTITUTION,
        "Shape" => PHYSICS3D_ABI_SET_COLLIDER_PAYLOAD_OFFSET_SHAPE,
        _ => return None,
    };
    return u32::try_from(offset).ok();
}

/// Returns the byte offset of an exact `Physics3DAbiSetJointPayloadOffset` key (`Kind`, `BodyA`,
/// `BodyB`, `Flags`, `CommonValues`, `KindValues`), or `None` for an unknown key.
// flight-lint: allow(conform-extra) exposes the TypeScript Physics3DAbiSetJointPayloadOffset value namespace to native callers
pub fn physics3d_abi_set_joint_payload_offset(label: &str) -> Option<u32> {
    let offset = match label {
        "Kind" => PHYSICS3D_ABI_SET_JOINT_PAYLOAD_OFFSET_KIND,
        "BodyA" => PHYSICS3D_ABI_SET_JOINT_PAYLOAD_OFFSET_BODY_A,
        "BodyB" => PHYSICS3D_ABI_SET_JOINT_PAYLOAD_OFFSET_BODY_B,
        "Flags" => PHYSICS3D_ABI_SET_JOINT_PAYLOAD_OFFSET_FLAGS,
        "CommonValues" => PHYSICS3D_ABI_SET_JOINT_PAYLOAD_OFFSET_COMMON_VALUES,
        "KindValues" => PHYSICS3D_ABI_SET_JOINT_PAYLOAD_OFFSET_KIND_VALUES,
        _ => return None,
    };
    return u32::try_from(offset).ok();
}

/// Returns the byte offset of an exact `Physics3DAbiSetSolverConfigPayloadOffset` key (`Flags`,
/// `Substeps`, `MaxCcdSubsteps`, `MaxCcdRotationSubsteps`, `VelocityIterations`,
/// `PositionIterations`, `Reserved0`, `Reserved1`, `Values`), or `None` for an unknown key.
// flight-lint: allow(conform-extra) exposes the TypeScript Physics3DAbiSetSolverConfigPayloadOffset value namespace to native callers
pub fn physics3d_abi_set_solver_config_payload_offset(label: &str) -> Option<u32> {
    let offset = match label {
        "Flags" => PHYSICS3D_ABI_SET_SOLVER_CONFIG_PAYLOAD_OFFSET_FLAGS,
        "Substeps" => PHYSICS3D_ABI_SET_SOLVER_CONFIG_PAYLOAD_OFFSET_SUBSTEPS,
        "MaxCcdSubsteps" => PHYSICS3D_ABI_SET_SOLVER_CONFIG_PAYLOAD_OFFSET_MAX_CCD_SUBSTEPS,
        "MaxCcdRotationSubsteps" => {
            PHYSICS3D_ABI_SET_SOLVER_CONFIG_PAYLOAD_OFFSET_MAX_CCD_ROTATION_SUBSTEPS
        }
        "VelocityIterations" => PHYSICS3D_ABI_SET_SOLVER_CONFIG_PAYLOAD_OFFSET_VELOCITY_ITERATIONS,
        "PositionIterations" => PHYSICS3D_ABI_SET_SOLVER_CONFIG_PAYLOAD_OFFSET_POSITION_ITERATIONS,
        "Reserved0" => PHYSICS3D_ABI_SET_SOLVER_CONFIG_PAYLOAD_OFFSET_RESERVED0,
        "Reserved1" => PHYSICS3D_ABI_SET_SOLVER_CONFIG_PAYLOAD_OFFSET_RESERVED1,
        "Values" => PHYSICS3D_ABI_SET_SOLVER_CONFIG_PAYLOAD_OFFSET_VALUES,
        _ => return None,
    };
    return u32::try_from(offset).ok();
}

/// Returns `PHYSICS3D_ABI_SHAPE_HEADER_BYTE_LENGTH`.
// flight-lint: allow(conform-extra) exposes the corresponding TypeScript constant as a native value
pub fn physics3d_abi_shape_header_byte_length() -> usize {
    return PHYSICS3D_ABI_SHAPE_HEADER_BYTE_LENGTH;
}

/// Returns the byte offset of an exact `Physics3DAbiShapeHeaderOffset` key (`Kind`, `ScalarCount`,
/// `IntegerCount`, `Version`, `Scalars`), or `None` for an unknown key.
// flight-lint: allow(conform-extra) exposes the TypeScript Physics3DAbiShapeHeaderOffset value namespace to native callers
pub fn physics3d_abi_shape_header_offset(label: &str) -> Option<u32> {
    let offset = match label {
        "Kind" => PHYSICS3D_ABI_SHAPE_HEADER_OFFSET_KIND,
        "ScalarCount" => PHYSICS3D_ABI_SHAPE_HEADER_OFFSET_SCALAR_COUNT,
        "IntegerCount" => PHYSICS3D_ABI_SHAPE_HEADER_OFFSET_INTEGER_COUNT,
        "Version" => PHYSICS3D_ABI_SHAPE_HEADER_OFFSET_VERSION,
        "Scalars" => PHYSICS3D_ABI_SHAPE_HEADER_OFFSET_SCALARS,
        _ => return None,
    };
    return u32::try_from(offset).ok();
}

/// Returns the value of an exact `Physics3DAbiShapeKind` key (`Sphere`, `Aabb`, `Box`, `Capsule`,
/// `Cylinder`, `Cone`, `Convex`, `TriangleMesh`, `Heightfield`), or `None` for an unknown key.
// flight-lint: allow(conform-extra) exposes the TypeScript Physics3DAbiShapeKind value namespace to native callers
pub fn physics3d_abi_shape_kind(label: &str) -> Option<u32> {
    return match label {
        "Sphere" => Some(PHYSICS3D_ABI_SHAPE_KIND_SPHERE),
        "Aabb" => Some(PHYSICS3D_ABI_SHAPE_KIND_AABB),
        "Box" => Some(PHYSICS3D_ABI_SHAPE_KIND_BOX),
        "Capsule" => Some(PHYSICS3D_ABI_SHAPE_KIND_CAPSULE),
        "Cylinder" => Some(PHYSICS3D_ABI_SHAPE_KIND_CYLINDER),
        "Cone" => Some(PHYSICS3D_ABI_SHAPE_KIND_CONE),
        "Convex" => Some(PHYSICS3D_ABI_SHAPE_KIND_CONVEX),
        "TriangleMesh" => Some(PHYSICS3D_ABI_SHAPE_KIND_TRIANGLE_MESH),
        "Heightfield" => Some(PHYSICS3D_ABI_SHAPE_KIND_HEIGHTFIELD),
        _ => None,
    };
}

/// Returns `PHYSICS3D_ABI_VERSION`.
// flight-lint: allow(conform-extra) exposes the corresponding TypeScript constant as a native value
pub fn physics3d_abi_version() -> u32 {
    return PHYSICS3D_ABI_VERSION;
}
