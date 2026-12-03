use super::*;

// Each public value crosses C in the shape its type allows: a caller-owned copy of an owned carrier,
// a read-only borrow of any other record static, a new shared handle of a `Ref`, and a list as a
// length and an indexed element.

#[test]
fn an_owned_carrier_value_crosses_as_a_fresh_copy_the_caller_frees() {
    unsafe {
        let first = flight_get_matrix_identity();
        let second = flight_get_matrix_identity();
        assert!(!first.is_null() && first != second);
        assert_eq!(*first, *flight_sdk::geometry::MATRIX_IDENTITY);
        (*first).tx = 5.0;
        assert_eq!(*second, *flight_sdk::geometry::MATRIX_IDENTITY);
        flight_free_matrix(first);
        flight_free_matrix(second);
    }
}

#[test]
fn a_record_static_is_lent_by_its_own_address_for_the_process() {
    let lent = flight_get_physics_3d_hinge_joint_solver();
    let solver: &flight_sdk::Physics3DJointSolver =
        &flight_sdk::physics3d::PHYSICS_3D_HINGE_JOINT_SOLVER;
    assert!(std::ptr::eq(lent, solver));
    assert!(std::ptr::eq(
        lent,
        flight_get_physics_3d_hinge_joint_solver()
    ));
}

#[test]
fn a_shared_ref_value_crosses_as_a_new_handle_to_the_same_value() {
    unsafe {
        let handle = flight_get_awd2_mesh_instance_handler()
            as *mut flight_sdk::Ref<flight_sdk::Awd2BlockHandler>;
        assert!(std::sync::Arc::ptr_eq(
            &*handle,
            &flight_sdk::scene3d_formats::AWD2_MESH_INSTANCE_HANDLER
        ));
        flight_free_awd2_block_handler_ref(handle);
    }
}

#[test]
fn a_shared_ref_value_registers_through_its_c_consumer() {
    unsafe {
        let registry = flight_create_modifier_registry();
        let definition = flight_get_fog_modifier_definition();
        flight_register_modifier(registry, definition);
        let kind = flight_get_fog_modifier_kind();
        let resolved = flight_resolve_modifier(registry, kind)
            as *mut flight_sdk::Ref<flight_sdk::ModifierDefinition>;
        assert!(!resolved.is_null());
        assert!(std::sync::Arc::ptr_eq(
            &*resolved,
            &*(definition as *const flight_sdk::Ref<flight_sdk::ModifierDefinition>)
        ));
        flight_free_modifier_definition_ref(resolved);
        flight_free_modifier_definition_ref(
            definition as *mut flight_sdk::Ref<flight_sdk::ModifierDefinition>,
        );
        flight_free_string(kind);
        flight_free_modifier_registry(registry);
    }
}

#[test]
fn a_text_list_crosses_as_its_length_and_owned_element_copies() {
    unsafe {
        let names = flight_sdk::scene3d_formats::MD2_FEATURE_NAMES;
        assert_eq!(flight_get_md2_feature_names_len(), names.len());
        for (index, name) in names.iter().enumerate() {
            let text = flight_get_md2_feature_names_at(index);
            assert_eq!(std::ffi::CStr::from_ptr(text).to_str().unwrap(), *name);
            flight_free_string(text);
        }
        assert!(flight_get_md2_feature_names_at(names.len()).is_null());
    }
}

#[test]
fn a_shared_ref_list_crosses_as_new_handles_to_each_element() {
    unsafe {
        let handlers = &*flight_sdk::scene3d_formats::MD2_ALL_SECTION_HANDLERS;
        assert_eq!(flight_get_md2_all_section_handlers_len(), handlers.len());
        for (index, expected) in handlers.iter().enumerate() {
            let handle = flight_get_md2_all_section_handlers_at(index)
                as *mut flight_sdk::Ref<flight_sdk::Md2SectionHandler>;
            assert!(std::sync::Arc::ptr_eq(&*handle, expected));
            flight_free_md2_section_handler_ref(handle);
        }
        assert!(flight_get_md2_all_section_handlers_at(handlers.len()).is_null());
    }
}

#[test]
fn a_value_namespace_table_crosses_as_its_names_and_values() {
    unsafe {
        let table = flight_sdk::materials::BLEND_MODE;
        assert_eq!(flight_get_blend_mode_len(), table.len());
        for (index, (name, value)) in table.iter().enumerate() {
            let name_text = flight_get_blend_mode_name_at(index);
            let value_text = flight_get_blend_mode_value_at(index);
            assert_eq!(std::ffi::CStr::from_ptr(name_text).to_str().unwrap(), *name);
            assert_eq!(
                std::ffi::CStr::from_ptr(value_text).to_str().unwrap(),
                *value
            );
            flight_free_string(name_text);
            flight_free_string(value_text);
        }
        assert!(flight_get_blend_mode_name_at(table.len()).is_null());
        assert!(flight_get_blend_mode_value_at(table.len()).is_null());
    }
}

#[test]
fn an_enum_type_value_crosses_as_one_discriminant_accessor_per_variant() {
    assert_eq!(
        flight_get_fog_modifier_mode_exponential(),
        flight_sdk::FogModifierMode::Exponential as u32
    );
    assert_eq!(
        flight_get_fog_modifier_mode_exponential2(),
        flight_sdk::FogModifierMode::Exponential2 as u32
    );
    assert_eq!(
        flight_get_fog_modifier_mode_linear(),
        flight_sdk::FogModifierMode::Linear as u32
    );
}
