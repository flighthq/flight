//! flight-compiler: target-native

use flight_collision::MAX_COLLISION_CONTACT_POINTS_3D;
use flight_physics3d_abi::contract::*;

// These constants ARE the wire contract. A test that recomputed them from the source would agree
// with any change, so every number here is written out literally: changing one has to be a
// deliberate edit in two places, which is what makes a version bump a decision.

// A dense index map: its indices are exactly 0..stride, so the stride is the largest index + 1.
fn assert_dense(indices: &[usize], stride: usize) {
    let expected: Vec<usize> = (0..indices.len()).collect();
    assert_eq!(indices, expected.as_slice());
    assert_eq!(indices.iter().max().unwrap() + 1, stride);
}

mod physics3d_abi_body_flag {
    use super::*;

    #[test]
    fn maps_each_exact_key_to_its_layout_constant() {
        for (label, value) in [
            ("TypeMask", PHYSICS3D_ABI_BODY_FLAG_TYPE_MASK),
            ("FixedRotation", PHYSICS3D_ABI_BODY_FLAG_FIXED_ROTATION),
            ("Bullet", PHYSICS3D_ABI_BODY_FLAG_BULLET),
            ("Sleeping", PHYSICS3D_ABI_BODY_FLAG_SLEEPING),
            ("SleepEnabled", PHYSICS3D_ABI_BODY_FLAG_SLEEP_ENABLED),
        ] {
            assert_eq!(physics3d_abi_body_flag(label), Some(value));
        }
        assert_eq!(physics3d_abi_body_flag("bullet"), None);
        assert_eq!(physics3d_abi_body_flag(""), None);
    }
}

mod physics3d_abi_body_type {
    use super::*;

    #[test]
    fn maps_each_exact_key_to_its_layout_constant() {
        assert_eq!(
            physics3d_abi_body_type("Dynamic"),
            Some(PHYSICS3D_ABI_BODY_TYPE_DYNAMIC)
        );
        assert_eq!(
            physics3d_abi_body_type("Kinematic"),
            Some(PHYSICS3D_ABI_BODY_TYPE_KINEMATIC)
        );
        assert_eq!(
            physics3d_abi_body_type("Static"),
            Some(PHYSICS3D_ABI_BODY_TYPE_STATIC)
        );
        assert_eq!(physics3d_abi_body_type("dynamic"), None);
        assert_eq!(physics3d_abi_body_type(""), None);
    }
}

mod physics3d_abi_body_value {
    use super::*;

    #[test]
    fn maps_each_exact_key_to_its_slot_index() {
        let keys = [
            ("X", PHYSICS3D_ABI_BODY_VALUE_X),
            ("Y", PHYSICS3D_ABI_BODY_VALUE_Y),
            ("Z", PHYSICS3D_ABI_BODY_VALUE_Z),
            ("OrientationX", PHYSICS3D_ABI_BODY_VALUE_ORIENTATION_X),
            ("OrientationY", PHYSICS3D_ABI_BODY_VALUE_ORIENTATION_Y),
            ("OrientationZ", PHYSICS3D_ABI_BODY_VALUE_ORIENTATION_Z),
            ("OrientationW", PHYSICS3D_ABI_BODY_VALUE_ORIENTATION_W),
            ("VelocityX", PHYSICS3D_ABI_BODY_VALUE_VELOCITY_X),
            ("VelocityY", PHYSICS3D_ABI_BODY_VALUE_VELOCITY_Y),
            ("VelocityZ", PHYSICS3D_ABI_BODY_VALUE_VELOCITY_Z),
            (
                "AngularVelocityX",
                PHYSICS3D_ABI_BODY_VALUE_ANGULAR_VELOCITY_X,
            ),
            (
                "AngularVelocityY",
                PHYSICS3D_ABI_BODY_VALUE_ANGULAR_VELOCITY_Y,
            ),
            (
                "AngularVelocityZ",
                PHYSICS3D_ABI_BODY_VALUE_ANGULAR_VELOCITY_Z,
            ),
            ("ForceX", PHYSICS3D_ABI_BODY_VALUE_FORCE_X),
            ("ForceY", PHYSICS3D_ABI_BODY_VALUE_FORCE_Y),
            ("ForceZ", PHYSICS3D_ABI_BODY_VALUE_FORCE_Z),
            ("TorqueX", PHYSICS3D_ABI_BODY_VALUE_TORQUE_X),
            ("TorqueY", PHYSICS3D_ABI_BODY_VALUE_TORQUE_Y),
            ("TorqueZ", PHYSICS3D_ABI_BODY_VALUE_TORQUE_Z),
            ("Mass", PHYSICS3D_ABI_BODY_VALUE_MASS),
            ("InertiaXX", PHYSICS3D_ABI_BODY_VALUE_INERTIA_XX),
            ("InertiaYY", PHYSICS3D_ABI_BODY_VALUE_INERTIA_YY),
            ("InertiaZZ", PHYSICS3D_ABI_BODY_VALUE_INERTIA_ZZ),
            ("InertiaXY", PHYSICS3D_ABI_BODY_VALUE_INERTIA_XY),
            ("InertiaXZ", PHYSICS3D_ABI_BODY_VALUE_INERTIA_XZ),
            ("InertiaYZ", PHYSICS3D_ABI_BODY_VALUE_INERTIA_YZ),
            ("CenterX", PHYSICS3D_ABI_BODY_VALUE_CENTER_X),
            ("CenterY", PHYSICS3D_ABI_BODY_VALUE_CENTER_Y),
            ("CenterZ", PHYSICS3D_ABI_BODY_VALUE_CENTER_Z),
            ("LinearDamping", PHYSICS3D_ABI_BODY_VALUE_LINEAR_DAMPING),
            ("AngularDamping", PHYSICS3D_ABI_BODY_VALUE_ANGULAR_DAMPING),
            ("GravityScale", PHYSICS3D_ABI_BODY_VALUE_GRAVITY_SCALE),
            ("SleepTimer", PHYSICS3D_ABI_BODY_VALUE_SLEEP_TIMER),
        ];
        assert_eq!(keys.len(), PHYSICS3D_ABI_BODY_VALUE_STRIDE);
        for (label, index) in keys {
            assert_eq!(
                physics3d_abi_body_value(label).map(|value| value as usize),
                Some(index)
            );
        }
        assert_eq!(physics3d_abi_body_value("mass"), None);
        assert_eq!(physics3d_abi_body_value(""), None);
    }
}

mod physics3d_abi_body_value_stride {
    use super::*;

    #[test]
    fn returns_the_layout_constant() {
        assert_eq!(
            physics3d_abi_body_value_stride(),
            PHYSICS3D_ABI_BODY_VALUE_STRIDE
        );
    }
}

mod physics3d_abi_capability {
    use super::*;

    #[test]
    fn maps_each_exact_key_to_its_layout_constant() {
        for (label, value) in [
            ("ContactHooks", PHYSICS3D_ABI_CAPABILITY_CONTACT_HOOKS),
            (
                "PersistentWorlds",
                PHYSICS3D_ABI_CAPABILITY_PERSISTENT_WORLDS,
            ),
            ("Queries", PHYSICS3D_ABI_CAPABILITY_QUERIES),
            (
                "SelectiveReadback",
                PHYSICS3D_ABI_CAPABILITY_SELECTIVE_READBACK,
            ),
        ] {
            assert_eq!(physics3d_abi_capability(label), Some(value));
        }
        assert_eq!(physics3d_abi_capability("queries"), None);
        assert_eq!(physics3d_abi_capability(""), None);
    }
}

mod physics3d_abi_command_byte_length {
    use super::*;

    #[test]
    fn maps_each_exact_key_to_its_record_byte_length() {
        for (label, length) in [
            ("SetGravity", PHYSICS3D_ABI_COMMAND_BYTE_LENGTH_SET_GRAVITY),
            (
                "SetSolverConfig",
                PHYSICS3D_ABI_COMMAND_BYTE_LENGTH_SET_SOLVER_CONFIG,
            ),
            ("SetBody", PHYSICS3D_ABI_COMMAND_BYTE_LENGTH_SET_BODY),
            (
                "DestroyBody",
                PHYSICS3D_ABI_COMMAND_BYTE_LENGTH_DESTROY_BODY,
            ),
            (
                "SetColliderMinimum",
                PHYSICS3D_ABI_COMMAND_BYTE_LENGTH_SET_COLLIDER_MINIMUM,
            ),
            (
                "DestroyCollider",
                PHYSICS3D_ABI_COMMAND_BYTE_LENGTH_DESTROY_COLLIDER,
            ),
            ("SetJoint", PHYSICS3D_ABI_COMMAND_BYTE_LENGTH_SET_JOINT),
            (
                "DestroyJoint",
                PHYSICS3D_ABI_COMMAND_BYTE_LENGTH_DESTROY_JOINT,
            ),
            ("BodyAction", PHYSICS3D_ABI_COMMAND_BYTE_LENGTH_BODY_ACTION),
            ("WakeBody", PHYSICS3D_ABI_COMMAND_BYTE_LENGTH_WAKE_BODY),
        ] {
            assert_eq!(
                physics3d_abi_command_byte_length(label).map(|value| value as usize),
                Some(length)
            );
        }
        assert_eq!(physics3d_abi_command_byte_length("setBody"), None);
        assert_eq!(physics3d_abi_command_byte_length(""), None);
    }
}

mod physics3d_abi_command_header_byte_length {
    use super::*;

    #[test]
    fn returns_the_layout_constant() {
        assert_eq!(
            physics3d_abi_command_header_byte_length(),
            PHYSICS3D_ABI_COMMAND_HEADER_BYTE_LENGTH
        );
    }
}

mod physics3d_abi_command_header_offset {
    use super::*;

    #[test]
    fn maps_each_exact_key_to_its_layout_offset() {
        for (label, offset) in [
            ("Magic", PHYSICS3D_ABI_COMMAND_HEADER_OFFSET_MAGIC),
            ("Version", PHYSICS3D_ABI_COMMAND_HEADER_OFFSET_VERSION),
            (
                "ByteLength",
                PHYSICS3D_ABI_COMMAND_HEADER_OFFSET_BYTE_LENGTH,
            ),
            (
                "CommandCount",
                PHYSICS3D_ABI_COMMAND_HEADER_OFFSET_COMMAND_COUNT,
            ),
        ] {
            assert_eq!(
                physics3d_abi_command_header_offset(label).map(|value| value as usize),
                Some(offset)
            );
        }
        assert_eq!(physics3d_abi_command_header_offset("magic"), None);
        assert_eq!(physics3d_abi_command_header_offset(""), None);
    }
}

mod physics3d_abi_command_kind {
    use super::*;

    #[test]
    fn maps_each_exact_key_to_its_layout_constant() {
        for (label, value) in [
            ("SetGravity", PHYSICS3D_ABI_COMMAND_KIND_SET_GRAVITY),
            (
                "SetSolverConfig",
                PHYSICS3D_ABI_COMMAND_KIND_SET_SOLVER_CONFIG,
            ),
            ("SetBody", PHYSICS3D_ABI_COMMAND_KIND_SET_BODY),
            ("DestroyBody", PHYSICS3D_ABI_COMMAND_KIND_DESTROY_BODY),
            ("SetCollider", PHYSICS3D_ABI_COMMAND_KIND_SET_COLLIDER),
            (
                "DestroyCollider",
                PHYSICS3D_ABI_COMMAND_KIND_DESTROY_COLLIDER,
            ),
            ("SetJoint", PHYSICS3D_ABI_COMMAND_KIND_SET_JOINT),
            ("DestroyJoint", PHYSICS3D_ABI_COMMAND_KIND_DESTROY_JOINT),
            ("ApplyForce", PHYSICS3D_ABI_COMMAND_KIND_APPLY_FORCE),
            (
                "ApplyForceAtPoint",
                PHYSICS3D_ABI_COMMAND_KIND_APPLY_FORCE_AT_POINT,
            ),
            (
                "ApplyLinearImpulse",
                PHYSICS3D_ABI_COMMAND_KIND_APPLY_LINEAR_IMPULSE,
            ),
            (
                "ApplyLinearImpulseAtPoint",
                PHYSICS3D_ABI_COMMAND_KIND_APPLY_LINEAR_IMPULSE_AT_POINT,
            ),
            ("ApplyTorque", PHYSICS3D_ABI_COMMAND_KIND_APPLY_TORQUE),
            ("WakeBody", PHYSICS3D_ABI_COMMAND_KIND_WAKE_BODY),
        ] {
            assert_eq!(physics3d_abi_command_kind(label), Some(value));
        }
        assert_eq!(physics3d_abi_command_kind("setBody"), None);
        assert_eq!(physics3d_abi_command_kind(""), None);
    }
}

mod physics3d_abi_command_magic {
    use super::*;

    #[test]
    fn returns_the_layout_constant() {
        assert_eq!(physics3d_abi_command_magic(), PHYSICS3D_ABI_COMMAND_MAGIC);
    }
}

mod physics3d_abi_command_record_header_byte_length {
    use super::*;

    #[test]
    fn returns_the_layout_constant() {
        assert_eq!(
            physics3d_abi_command_record_header_byte_length(),
            PHYSICS3D_ABI_COMMAND_RECORD_HEADER_BYTE_LENGTH
        );
    }
}

mod physics3d_abi_command_record_offset {
    use super::*;

    #[test]
    fn maps_each_exact_key_to_its_layout_offset() {
        for (label, offset) in [
            ("Kind", PHYSICS3D_ABI_COMMAND_RECORD_OFFSET_KIND),
            (
                "ByteLength",
                PHYSICS3D_ABI_COMMAND_RECORD_OFFSET_BYTE_LENGTH,
            ),
            ("ObjectId", PHYSICS3D_ABI_COMMAND_RECORD_OFFSET_OBJECT_ID),
            ("RelatedId", PHYSICS3D_ABI_COMMAND_RECORD_OFFSET_RELATED_ID),
        ] {
            assert_eq!(
                physics3d_abi_command_record_offset(label).map(|value| value as usize),
                Some(offset)
            );
        }
        assert_eq!(physics3d_abi_command_record_offset("kind"), None);
        assert_eq!(physics3d_abi_command_record_offset(""), None);
    }
}

mod physics3d_abi_contact_flag {
    use super::*;

    #[test]
    fn maps_each_exact_key_to_its_layout_constant() {
        assert_eq!(
            physics3d_abi_contact_flag("Enabled"),
            Some(PHYSICS3D_ABI_CONTACT_FLAG_ENABLED)
        );
        assert_eq!(
            physics3d_abi_contact_flag("Sensor"),
            Some(PHYSICS3D_ABI_CONTACT_FLAG_SENSOR)
        );
        assert_eq!(
            physics3d_abi_contact_flag("Touching"),
            Some(PHYSICS3D_ABI_CONTACT_FLAG_TOUCHING)
        );
        assert_eq!(physics3d_abi_contact_flag("touching"), None);
        assert_eq!(physics3d_abi_contact_flag(""), None);
    }
}

mod physics3d_abi_contact_id {
    use super::*;

    #[test]
    fn maps_each_exact_key_to_its_slot_index() {
        for (label, index) in [
            ("BodyA", PHYSICS3D_ABI_CONTACT_ID_BODY_A),
            ("BodyB", PHYSICS3D_ABI_CONTACT_ID_BODY_B),
            ("ColliderA", PHYSICS3D_ABI_CONTACT_ID_COLLIDER_A),
            ("ColliderB", PHYSICS3D_ABI_CONTACT_ID_COLLIDER_B),
        ] {
            assert_eq!(
                physics3d_abi_contact_id(label).map(|value| value as usize),
                Some(index)
            );
        }
        assert_eq!(physics3d_abi_contact_id("bodyA"), None);
        assert_eq!(physics3d_abi_contact_id(""), None);
    }
}

mod physics3d_abi_contact_id_stride {
    use super::*;

    #[test]
    fn returns_the_layout_constant() {
        assert_eq!(
            physics3d_abi_contact_id_stride(),
            PHYSICS3D_ABI_CONTACT_ID_STRIDE
        );
    }
}

mod physics3d_abi_contact_point_value {
    use super::*;

    #[test]
    fn maps_each_exact_key_to_its_slot_index() {
        for (label, index) in [
            ("X", PHYSICS3D_ABI_CONTACT_POINT_VALUE_X),
            ("Y", PHYSICS3D_ABI_CONTACT_POINT_VALUE_Y),
            ("Z", PHYSICS3D_ABI_CONTACT_POINT_VALUE_Z),
            ("Depth", PHYSICS3D_ABI_CONTACT_POINT_VALUE_DEPTH),
            ("RelativeAX", PHYSICS3D_ABI_CONTACT_POINT_VALUE_RELATIVE_AX),
            ("RelativeAY", PHYSICS3D_ABI_CONTACT_POINT_VALUE_RELATIVE_AY),
            ("RelativeAZ", PHYSICS3D_ABI_CONTACT_POINT_VALUE_RELATIVE_AZ),
            ("RelativeBX", PHYSICS3D_ABI_CONTACT_POINT_VALUE_RELATIVE_BX),
            ("RelativeBY", PHYSICS3D_ABI_CONTACT_POINT_VALUE_RELATIVE_BY),
            ("RelativeBZ", PHYSICS3D_ABI_CONTACT_POINT_VALUE_RELATIVE_BZ),
        ] {
            assert_eq!(
                physics3d_abi_contact_point_value(label).map(|value| value as usize),
                Some(index)
            );
        }
        assert_eq!(physics3d_abi_contact_point_value("depth"), None);
        assert_eq!(physics3d_abi_contact_point_value(""), None);
    }
}

mod physics3d_abi_contact_point_value_stride {
    use super::*;

    #[test]
    fn returns_the_layout_constant() {
        assert_eq!(
            physics3d_abi_contact_point_value_stride(),
            PHYSICS3D_ABI_CONTACT_POINT_VALUE_STRIDE
        );
    }
}

mod physics3d_abi_contact_value {
    use super::*;

    #[test]
    fn maps_each_exact_key_to_its_slot_index() {
        for (label, index) in [
            ("NormalX", PHYSICS3D_ABI_CONTACT_VALUE_NORMAL_X),
            ("NormalY", PHYSICS3D_ABI_CONTACT_VALUE_NORMAL_Y),
            ("NormalZ", PHYSICS3D_ABI_CONTACT_VALUE_NORMAL_Z),
            ("Friction", PHYSICS3D_ABI_CONTACT_VALUE_FRICTION),
            ("Restitution", PHYSICS3D_ABI_CONTACT_VALUE_RESTITUTION),
        ] {
            assert_eq!(
                physics3d_abi_contact_value(label).map(|value| value as usize),
                Some(index)
            );
        }
        assert_eq!(physics3d_abi_contact_value("friction"), None);
        assert_eq!(physics3d_abi_contact_value(""), None);
    }
}

mod physics3d_abi_contact_value_stride {
    use super::*;

    #[test]
    fn returns_the_layout_constant() {
        assert_eq!(
            physics3d_abi_contact_value_stride(),
            PHYSICS3D_ABI_CONTACT_VALUE_STRIDE
        );
    }
}

mod physics3d_abi_joint_flag {
    use super::*;

    #[test]
    fn maps_each_exact_key_to_its_layout_constant() {
        assert_eq!(
            physics3d_abi_joint_flag("CollideConnected"),
            Some(PHYSICS3D_ABI_JOINT_FLAG_COLLIDE_CONNECTED)
        );
        assert_eq!(
            physics3d_abi_joint_flag("Broken"),
            Some(PHYSICS3D_ABI_JOINT_FLAG_BROKEN)
        );
        assert_eq!(physics3d_abi_joint_flag("broken"), None);
        assert_eq!(physics3d_abi_joint_flag(""), None);
    }
}

mod physics3d_abi_joint_kind {
    use super::*;

    #[test]
    fn maps_each_exact_key_to_its_layout_constant() {
        for (label, value) in [
            ("BallAndSocket", PHYSICS3D_ABI_JOINT_KIND_BALL_AND_SOCKET),
            ("Distance", PHYSICS3D_ABI_JOINT_KIND_DISTANCE),
            ("Fixed", PHYSICS3D_ABI_JOINT_KIND_FIXED),
            ("Hinge", PHYSICS3D_ABI_JOINT_KIND_HINGE),
            ("Slider", PHYSICS3D_ABI_JOINT_KIND_SLIDER),
            ("ConeTwist", PHYSICS3D_ABI_JOINT_KIND_CONE_TWIST),
            ("Generic6Dof", PHYSICS3D_ABI_JOINT_KIND_GENERIC_6_DOF),
        ] {
            assert_eq!(physics3d_abi_joint_kind(label), Some(value));
        }
        assert_eq!(physics3d_abi_joint_kind("hinge"), None);
        assert_eq!(physics3d_abi_joint_kind(""), None);
    }
}

mod physics3d_abi_joint_value {
    use super::*;

    #[test]
    fn maps_each_exact_key_to_its_slot_index() {
        for (label, index) in [
            ("ForceX", PHYSICS3D_ABI_JOINT_VALUE_FORCE_X),
            ("ForceY", PHYSICS3D_ABI_JOINT_VALUE_FORCE_Y),
            ("ForceZ", PHYSICS3D_ABI_JOINT_VALUE_FORCE_Z),
            ("TorqueX", PHYSICS3D_ABI_JOINT_VALUE_TORQUE_X),
            ("TorqueY", PHYSICS3D_ABI_JOINT_VALUE_TORQUE_Y),
            ("TorqueZ", PHYSICS3D_ABI_JOINT_VALUE_TORQUE_Z),
        ] {
            assert_eq!(
                physics3d_abi_joint_value(label).map(|value| value as usize),
                Some(index)
            );
        }
        assert_eq!(physics3d_abi_joint_value("forceX"), None);
        assert_eq!(physics3d_abi_joint_value(""), None);
    }
}

mod physics3d_abi_joint_value_stride {
    use super::*;

    #[test]
    fn returns_the_layout_constant() {
        assert_eq!(
            physics3d_abi_joint_value_stride(),
            PHYSICS3D_ABI_JOINT_VALUE_STRIDE
        );
    }
}

mod physics3d_abi_max_contact_points {
    use super::*;

    #[test]
    fn returns_the_layout_constant() {
        assert_eq!(
            physics3d_abi_max_contact_points(),
            PHYSICS3D_ABI_MAX_CONTACT_POINTS
        );
    }
}

mod physics3d_abi_query_value {
    use super::*;

    #[test]
    fn maps_each_exact_key_to_its_slot_index() {
        for (label, index) in [
            ("Fraction", PHYSICS3D_ABI_QUERY_VALUE_FRACTION),
            ("X", PHYSICS3D_ABI_QUERY_VALUE_X),
            ("Y", PHYSICS3D_ABI_QUERY_VALUE_Y),
            ("Z", PHYSICS3D_ABI_QUERY_VALUE_Z),
            ("NormalX", PHYSICS3D_ABI_QUERY_VALUE_NORMAL_X),
            ("NormalY", PHYSICS3D_ABI_QUERY_VALUE_NORMAL_Y),
            ("NormalZ", PHYSICS3D_ABI_QUERY_VALUE_NORMAL_Z),
        ] {
            assert_eq!(
                physics3d_abi_query_value(label).map(|value| value as usize),
                Some(index)
            );
        }
        assert_eq!(physics3d_abi_query_value("fraction"), None);
        assert_eq!(physics3d_abi_query_value(""), None);
    }
}

mod physics3d_abi_query_value_stride {
    use super::*;

    #[test]
    fn returns_the_layout_constant() {
        assert_eq!(
            physics3d_abi_query_value_stride(),
            PHYSICS3D_ABI_QUERY_VALUE_STRIDE
        );
    }
}

mod physics3d_abi_set_body_payload_offset {
    use super::*;

    #[test]
    fn maps_each_exact_key_to_its_layout_offset() {
        for (label, offset) in [
            ("Flags", PHYSICS3D_ABI_SET_BODY_PAYLOAD_OFFSET_FLAGS),
            ("Reserved", PHYSICS3D_ABI_SET_BODY_PAYLOAD_OFFSET_RESERVED),
            ("Values", PHYSICS3D_ABI_SET_BODY_PAYLOAD_OFFSET_VALUES),
        ] {
            assert_eq!(
                physics3d_abi_set_body_payload_offset(label).map(|value| value as usize),
                Some(offset)
            );
        }
        assert_eq!(physics3d_abi_set_body_payload_offset("flags"), None);
        assert_eq!(physics3d_abi_set_body_payload_offset(""), None);
    }
}

mod physics3d_abi_set_collider_payload_offset {
    use super::*;

    #[test]
    fn maps_each_exact_key_to_its_layout_offset() {
        for (label, offset) in [
            ("Flags", PHYSICS3D_ABI_SET_COLLIDER_PAYLOAD_OFFSET_FLAGS),
            (
                "CategoryBits",
                PHYSICS3D_ABI_SET_COLLIDER_PAYLOAD_OFFSET_CATEGORY_BITS,
            ),
            (
                "MaskBits",
                PHYSICS3D_ABI_SET_COLLIDER_PAYLOAD_OFFSET_MASK_BITS,
            ),
            (
                "GroupIndex",
                PHYSICS3D_ABI_SET_COLLIDER_PAYLOAD_OFFSET_GROUP_INDEX,
            ),
            ("Density", PHYSICS3D_ABI_SET_COLLIDER_PAYLOAD_OFFSET_DENSITY),
            (
                "Friction",
                PHYSICS3D_ABI_SET_COLLIDER_PAYLOAD_OFFSET_FRICTION,
            ),
            (
                "Restitution",
                PHYSICS3D_ABI_SET_COLLIDER_PAYLOAD_OFFSET_RESTITUTION,
            ),
            ("Shape", PHYSICS3D_ABI_SET_COLLIDER_PAYLOAD_OFFSET_SHAPE),
        ] {
            assert_eq!(
                physics3d_abi_set_collider_payload_offset(label).map(|value| value as usize),
                Some(offset)
            );
        }
        assert_eq!(physics3d_abi_set_collider_payload_offset("shape"), None);
        assert_eq!(physics3d_abi_set_collider_payload_offset(""), None);
    }
}

mod physics3d_abi_set_joint_payload_offset {
    use super::*;

    #[test]
    fn maps_each_exact_key_to_its_layout_offset() {
        for (label, offset) in [
            ("Kind", PHYSICS3D_ABI_SET_JOINT_PAYLOAD_OFFSET_KIND),
            ("BodyA", PHYSICS3D_ABI_SET_JOINT_PAYLOAD_OFFSET_BODY_A),
            ("BodyB", PHYSICS3D_ABI_SET_JOINT_PAYLOAD_OFFSET_BODY_B),
            ("Flags", PHYSICS3D_ABI_SET_JOINT_PAYLOAD_OFFSET_FLAGS),
            (
                "CommonValues",
                PHYSICS3D_ABI_SET_JOINT_PAYLOAD_OFFSET_COMMON_VALUES,
            ),
            (
                "KindValues",
                PHYSICS3D_ABI_SET_JOINT_PAYLOAD_OFFSET_KIND_VALUES,
            ),
        ] {
            assert_eq!(
                physics3d_abi_set_joint_payload_offset(label).map(|value| value as usize),
                Some(offset)
            );
        }
        assert_eq!(physics3d_abi_set_joint_payload_offset("kind"), None);
        assert_eq!(physics3d_abi_set_joint_payload_offset(""), None);
    }
}

mod physics3d_abi_set_solver_config_payload_offset {
    use super::*;

    #[test]
    fn maps_each_exact_key_to_its_layout_offset() {
        for (label, offset) in [
            (
                "Flags",
                PHYSICS3D_ABI_SET_SOLVER_CONFIG_PAYLOAD_OFFSET_FLAGS,
            ),
            (
                "Substeps",
                PHYSICS3D_ABI_SET_SOLVER_CONFIG_PAYLOAD_OFFSET_SUBSTEPS,
            ),
            (
                "MaxCcdSubsteps",
                PHYSICS3D_ABI_SET_SOLVER_CONFIG_PAYLOAD_OFFSET_MAX_CCD_SUBSTEPS,
            ),
            (
                "MaxCcdRotationSubsteps",
                PHYSICS3D_ABI_SET_SOLVER_CONFIG_PAYLOAD_OFFSET_MAX_CCD_ROTATION_SUBSTEPS,
            ),
            (
                "VelocityIterations",
                PHYSICS3D_ABI_SET_SOLVER_CONFIG_PAYLOAD_OFFSET_VELOCITY_ITERATIONS,
            ),
            (
                "PositionIterations",
                PHYSICS3D_ABI_SET_SOLVER_CONFIG_PAYLOAD_OFFSET_POSITION_ITERATIONS,
            ),
            (
                "Reserved0",
                PHYSICS3D_ABI_SET_SOLVER_CONFIG_PAYLOAD_OFFSET_RESERVED0,
            ),
            (
                "Reserved1",
                PHYSICS3D_ABI_SET_SOLVER_CONFIG_PAYLOAD_OFFSET_RESERVED1,
            ),
            (
                "Values",
                PHYSICS3D_ABI_SET_SOLVER_CONFIG_PAYLOAD_OFFSET_VALUES,
            ),
        ] {
            assert_eq!(
                physics3d_abi_set_solver_config_payload_offset(label).map(|value| value as usize),
                Some(offset)
            );
        }
        assert_eq!(
            physics3d_abi_set_solver_config_payload_offset("flags"),
            None
        );
        assert_eq!(physics3d_abi_set_solver_config_payload_offset(""), None);
    }
}

mod physics3d_abi_shape_header_byte_length {
    use super::*;

    #[test]
    fn returns_the_layout_constant() {
        assert_eq!(
            physics3d_abi_shape_header_byte_length(),
            PHYSICS3D_ABI_SHAPE_HEADER_BYTE_LENGTH
        );
    }
}

mod physics3d_abi_shape_header_offset {
    use super::*;

    #[test]
    fn maps_each_exact_key_to_its_layout_offset() {
        for (label, offset) in [
            ("Kind", PHYSICS3D_ABI_SHAPE_HEADER_OFFSET_KIND),
            (
                "ScalarCount",
                PHYSICS3D_ABI_SHAPE_HEADER_OFFSET_SCALAR_COUNT,
            ),
            (
                "IntegerCount",
                PHYSICS3D_ABI_SHAPE_HEADER_OFFSET_INTEGER_COUNT,
            ),
            ("Version", PHYSICS3D_ABI_SHAPE_HEADER_OFFSET_VERSION),
            ("Scalars", PHYSICS3D_ABI_SHAPE_HEADER_OFFSET_SCALARS),
        ] {
            assert_eq!(
                physics3d_abi_shape_header_offset(label).map(|value| value as usize),
                Some(offset)
            );
        }
        assert_eq!(physics3d_abi_shape_header_offset("kind"), None);
        assert_eq!(physics3d_abi_shape_header_offset(""), None);
    }
}

mod physics3d_abi_shape_kind {
    use super::*;

    #[test]
    fn maps_each_exact_key_to_its_layout_constant() {
        for (label, value) in [
            ("Sphere", PHYSICS3D_ABI_SHAPE_KIND_SPHERE),
            ("Aabb", PHYSICS3D_ABI_SHAPE_KIND_AABB),
            ("Box", PHYSICS3D_ABI_SHAPE_KIND_BOX),
            ("Capsule", PHYSICS3D_ABI_SHAPE_KIND_CAPSULE),
            ("Cylinder", PHYSICS3D_ABI_SHAPE_KIND_CYLINDER),
            ("Cone", PHYSICS3D_ABI_SHAPE_KIND_CONE),
            ("Convex", PHYSICS3D_ABI_SHAPE_KIND_CONVEX),
            ("TriangleMesh", PHYSICS3D_ABI_SHAPE_KIND_TRIANGLE_MESH),
            ("Heightfield", PHYSICS3D_ABI_SHAPE_KIND_HEIGHTFIELD),
        ] {
            assert_eq!(physics3d_abi_shape_kind(label), Some(value));
        }
        assert_eq!(physics3d_abi_shape_kind("sphere"), None);
        assert_eq!(physics3d_abi_shape_kind(""), None);
    }
}

mod physics3d_abi_version {
    use super::*;

    #[test]
    fn returns_the_layout_constant() {
        assert_eq!(physics3d_abi_version(), PHYSICS3D_ABI_VERSION);
    }
}

mod physics3d_abi_wire_layout {
    use super::*;

    #[test]
    fn locks_the_version_magic_bytes_and_record_framing() {
        assert_eq!(&PHYSICS3D_ABI_COMMAND_MAGIC.to_le_bytes(), b"P3DA");
        assert_eq!(PHYSICS3D_ABI_VERSION, 1);
        assert_eq!(PHYSICS3D_ABI_COMMAND_HEADER_BYTE_LENGTH, 16);
        assert_eq!(PHYSICS3D_ABI_COMMAND_RECORD_HEADER_BYTE_LENGTH, 16);
    }

    #[test]
    fn locks_command_shape_and_joint_discriminants_independently() {
        assert_eq!(
            [
                PHYSICS3D_ABI_COMMAND_KIND_SET_GRAVITY,
                PHYSICS3D_ABI_COMMAND_KIND_SET_SOLVER_CONFIG,
                PHYSICS3D_ABI_COMMAND_KIND_SET_BODY,
                PHYSICS3D_ABI_COMMAND_KIND_DESTROY_BODY,
                PHYSICS3D_ABI_COMMAND_KIND_SET_COLLIDER,
                PHYSICS3D_ABI_COMMAND_KIND_DESTROY_COLLIDER,
                PHYSICS3D_ABI_COMMAND_KIND_SET_JOINT,
                PHYSICS3D_ABI_COMMAND_KIND_DESTROY_JOINT,
                PHYSICS3D_ABI_COMMAND_KIND_APPLY_FORCE,
                PHYSICS3D_ABI_COMMAND_KIND_APPLY_FORCE_AT_POINT,
                PHYSICS3D_ABI_COMMAND_KIND_APPLY_LINEAR_IMPULSE,
                PHYSICS3D_ABI_COMMAND_KIND_APPLY_LINEAR_IMPULSE_AT_POINT,
                PHYSICS3D_ABI_COMMAND_KIND_APPLY_TORQUE,
                PHYSICS3D_ABI_COMMAND_KIND_WAKE_BODY,
            ],
            [1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14]
        );
        assert_eq!(
            [
                PHYSICS3D_ABI_SHAPE_KIND_SPHERE,
                PHYSICS3D_ABI_SHAPE_KIND_AABB,
                PHYSICS3D_ABI_SHAPE_KIND_BOX,
                PHYSICS3D_ABI_SHAPE_KIND_CAPSULE,
                PHYSICS3D_ABI_SHAPE_KIND_CYLINDER,
                PHYSICS3D_ABI_SHAPE_KIND_CONE,
                PHYSICS3D_ABI_SHAPE_KIND_CONVEX,
                PHYSICS3D_ABI_SHAPE_KIND_TRIANGLE_MESH,
                PHYSICS3D_ABI_SHAPE_KIND_HEIGHTFIELD,
            ],
            [1, 2, 3, 4, 5, 6, 7, 8, 9]
        );
        assert_eq!(
            [
                PHYSICS3D_ABI_JOINT_KIND_BALL_AND_SOCKET,
                PHYSICS3D_ABI_JOINT_KIND_DISTANCE,
                PHYSICS3D_ABI_JOINT_KIND_FIXED,
                PHYSICS3D_ABI_JOINT_KIND_HINGE,
                PHYSICS3D_ABI_JOINT_KIND_SLIDER,
                PHYSICS3D_ABI_JOINT_KIND_CONE_TWIST,
                PHYSICS3D_ABI_JOINT_KIND_GENERIC_6_DOF,
            ],
            [1, 2, 3, 4, 5, 6, 7]
        );
    }

    #[test]
    fn keeps_every_structure_of_arrays_index_map_dense_and_stride_terminated() {
        assert_dense(
            &[
                PHYSICS3D_ABI_BODY_VALUE_X,
                PHYSICS3D_ABI_BODY_VALUE_Y,
                PHYSICS3D_ABI_BODY_VALUE_Z,
                PHYSICS3D_ABI_BODY_VALUE_ORIENTATION_X,
                PHYSICS3D_ABI_BODY_VALUE_ORIENTATION_Y,
                PHYSICS3D_ABI_BODY_VALUE_ORIENTATION_Z,
                PHYSICS3D_ABI_BODY_VALUE_ORIENTATION_W,
                PHYSICS3D_ABI_BODY_VALUE_VELOCITY_X,
                PHYSICS3D_ABI_BODY_VALUE_VELOCITY_Y,
                PHYSICS3D_ABI_BODY_VALUE_VELOCITY_Z,
                PHYSICS3D_ABI_BODY_VALUE_ANGULAR_VELOCITY_X,
                PHYSICS3D_ABI_BODY_VALUE_ANGULAR_VELOCITY_Y,
                PHYSICS3D_ABI_BODY_VALUE_ANGULAR_VELOCITY_Z,
                PHYSICS3D_ABI_BODY_VALUE_FORCE_X,
                PHYSICS3D_ABI_BODY_VALUE_FORCE_Y,
                PHYSICS3D_ABI_BODY_VALUE_FORCE_Z,
                PHYSICS3D_ABI_BODY_VALUE_TORQUE_X,
                PHYSICS3D_ABI_BODY_VALUE_TORQUE_Y,
                PHYSICS3D_ABI_BODY_VALUE_TORQUE_Z,
                PHYSICS3D_ABI_BODY_VALUE_MASS,
                PHYSICS3D_ABI_BODY_VALUE_INERTIA_XX,
                PHYSICS3D_ABI_BODY_VALUE_INERTIA_YY,
                PHYSICS3D_ABI_BODY_VALUE_INERTIA_ZZ,
                PHYSICS3D_ABI_BODY_VALUE_INERTIA_XY,
                PHYSICS3D_ABI_BODY_VALUE_INERTIA_XZ,
                PHYSICS3D_ABI_BODY_VALUE_INERTIA_YZ,
                PHYSICS3D_ABI_BODY_VALUE_CENTER_X,
                PHYSICS3D_ABI_BODY_VALUE_CENTER_Y,
                PHYSICS3D_ABI_BODY_VALUE_CENTER_Z,
                PHYSICS3D_ABI_BODY_VALUE_LINEAR_DAMPING,
                PHYSICS3D_ABI_BODY_VALUE_ANGULAR_DAMPING,
                PHYSICS3D_ABI_BODY_VALUE_GRAVITY_SCALE,
                PHYSICS3D_ABI_BODY_VALUE_SLEEP_TIMER,
            ],
            PHYSICS3D_ABI_BODY_VALUE_STRIDE,
        );
        assert_dense(
            &[
                PHYSICS3D_ABI_CONTACT_ID_BODY_A,
                PHYSICS3D_ABI_CONTACT_ID_BODY_B,
                PHYSICS3D_ABI_CONTACT_ID_COLLIDER_A,
                PHYSICS3D_ABI_CONTACT_ID_COLLIDER_B,
            ],
            PHYSICS3D_ABI_CONTACT_ID_STRIDE,
        );
        assert_dense(
            &[
                PHYSICS3D_ABI_CONTACT_VALUE_NORMAL_X,
                PHYSICS3D_ABI_CONTACT_VALUE_NORMAL_Y,
                PHYSICS3D_ABI_CONTACT_VALUE_NORMAL_Z,
                PHYSICS3D_ABI_CONTACT_VALUE_FRICTION,
                PHYSICS3D_ABI_CONTACT_VALUE_RESTITUTION,
            ],
            PHYSICS3D_ABI_CONTACT_VALUE_STRIDE,
        );
        assert_dense(
            &[
                PHYSICS3D_ABI_CONTACT_POINT_VALUE_X,
                PHYSICS3D_ABI_CONTACT_POINT_VALUE_Y,
                PHYSICS3D_ABI_CONTACT_POINT_VALUE_Z,
                PHYSICS3D_ABI_CONTACT_POINT_VALUE_DEPTH,
                PHYSICS3D_ABI_CONTACT_POINT_VALUE_RELATIVE_AX,
                PHYSICS3D_ABI_CONTACT_POINT_VALUE_RELATIVE_AY,
                PHYSICS3D_ABI_CONTACT_POINT_VALUE_RELATIVE_AZ,
                PHYSICS3D_ABI_CONTACT_POINT_VALUE_RELATIVE_BX,
                PHYSICS3D_ABI_CONTACT_POINT_VALUE_RELATIVE_BY,
                PHYSICS3D_ABI_CONTACT_POINT_VALUE_RELATIVE_BZ,
            ],
            PHYSICS3D_ABI_CONTACT_POINT_VALUE_STRIDE,
        );
        assert_dense(
            &[
                PHYSICS3D_ABI_JOINT_VALUE_FORCE_X,
                PHYSICS3D_ABI_JOINT_VALUE_FORCE_Y,
                PHYSICS3D_ABI_JOINT_VALUE_FORCE_Z,
                PHYSICS3D_ABI_JOINT_VALUE_TORQUE_X,
                PHYSICS3D_ABI_JOINT_VALUE_TORQUE_Y,
                PHYSICS3D_ABI_JOINT_VALUE_TORQUE_Z,
            ],
            PHYSICS3D_ABI_JOINT_VALUE_STRIDE,
        );
        assert_dense(
            &[
                PHYSICS3D_ABI_QUERY_VALUE_FRACTION,
                PHYSICS3D_ABI_QUERY_VALUE_X,
                PHYSICS3D_ABI_QUERY_VALUE_Y,
                PHYSICS3D_ABI_QUERY_VALUE_Z,
                PHYSICS3D_ABI_QUERY_VALUE_NORMAL_X,
                PHYSICS3D_ABI_QUERY_VALUE_NORMAL_Y,
                PHYSICS3D_ABI_QUERY_VALUE_NORMAL_Z,
            ],
            PHYSICS3D_ABI_QUERY_VALUE_STRIDE,
        );
    }

    #[test]
    fn ties_variable_collider_framing_and_hook_capacity_to_their_structural_bounds() {
        assert_eq!(
            PHYSICS3D_ABI_COMMAND_BYTE_LENGTH_SET_COLLIDER_MINIMUM,
            PHYSICS3D_ABI_COMMAND_RECORD_HEADER_BYTE_LENGTH
                + PHYSICS3D_ABI_SET_COLLIDER_PAYLOAD_OFFSET_SHAPE
                + PHYSICS3D_ABI_SHAPE_HEADER_BYTE_LENGTH
        );
        assert_eq!(
            PHYSICS3D_ABI_MAX_CONTACT_POINTS,
            MAX_COLLISION_CONTACT_POINTS_3D
        );
    }
}
