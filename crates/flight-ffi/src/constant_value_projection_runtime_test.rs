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
fn a_value_namespace_table_crosses_as_its_keys_and_values() {
    unsafe {
        let table = flight_sdk::materials::BLEND_MODE;
        assert_eq!(flight_get_blend_mode_len(), table.len());
        for (index, (name, value)) in table.iter().enumerate() {
            let name_text = flight_get_blend_mode_key_at(index);
            let value_text = flight_get_blend_mode_value_at(index);
            assert_eq!(std::ffi::CStr::from_ptr(name_text).to_str().unwrap(), *name);
            assert_eq!(
                std::ffi::CStr::from_ptr(value_text).to_str().unwrap(),
                *value
            );
            flight_free_string(name_text);
            flight_free_string(value_text);
        }
        assert!(flight_get_blend_mode_key_at(table.len()).is_null());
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

#[test]
fn a_closure_list_crosses_as_handles_that_register_the_same_closure() {
    unsafe {
        let handlers = &*flight_sdk::scene2d_formats::SVG_ALL_ELEMENT_HANDLERS;
        assert_eq!(flight_get_svg_all_element_handlers_len(), handlers.len());
        let registry = flight_create_svg_registry();
        let handler = flight_get_svg_all_element_handlers_at(0);
        assert!(std::sync::Arc::ptr_eq(&*handler, &handlers[0]));
        let kind = c"projected-element";
        flight_register_svg_element_handler(registry, kind.as_ptr(), handler);
        let registered = flight_get_svg_element_handler(registry, kind.as_ptr());
        assert!(std::sync::Arc::ptr_eq(&*registered, &handlers[0]));
        flight_free_svg_element_handler(registered);
        flight_free_svg_element_handler(handler);
        assert!(flight_get_svg_all_element_handlers_at(handlers.len()).is_null());
        flight_free_svg_registry(registry);
    }
}

#[test]
fn a_function_list_is_invoked_in_place_on_a_record_c_owns() {
    unsafe {
        let mut expected = flight_sdk::create_rive_import_registry();
        for registrar in flight_sdk::scene2d_formats::RIVE_ALL_REGISTRARS.iter() {
            registrar(&mut expected);
        }
        let registry = flight_create_rive_import_registry();
        assert_eq!(
            flight_get_rive_all_registrars_len(),
            flight_sdk::scene2d_formats::RIVE_ALL_REGISTRARS.len()
        );
        for index in 0..flight_get_rive_all_registrars_len() {
            assert!(flight_call_rive_all_registrars_at(index, registry));
        }
        assert!(!expected.handlers.is_empty());
        assert_eq!((*registry).handlers.len(), expected.handlers.len());
        assert!(!flight_call_rive_all_registrars_at(0, std::ptr::null_mut()));
        assert!(!flight_call_rive_all_registrars_at(
            flight_get_rive_all_registrars_len(),
            registry
        ));
        flight_free_rive_import_registry(registry);
    }
}

#[test]
fn a_numeric_key_table_crosses_its_keys_through_out_pointers() {
    unsafe {
        let table = flight_sdk::swf::SWF_TAG_NAMES;
        assert_eq!(flight_get_swf_tag_names_len(), table.len());
        let mut key = 0u32;
        assert!(flight_get_swf_tag_names_key_at(0, &mut key));
        assert_eq!(key, table[0].0);
        let value = flight_get_swf_tag_names_value_at(0);
        assert_eq!(
            std::ffi::CStr::from_ptr(value).to_str().unwrap(),
            table[0].1
        );
        flight_free_string(value);
        assert!(!flight_get_swf_tag_names_key_at(table.len(), &mut key));
    }
}

#[test]
fn a_record_table_lends_its_entries_and_a_scalar_array_list_writes_whole_elements() {
    unsafe {
        let modes = flight_sdk::skeleton2d::TRANSFORM_MODE_2D;
        assert_eq!(flight_get_transform_mode_2d_len(), modes.len());
        // A const slice is 'static, though each use may name its own promoted copy.
        for (index, (_, mode)) in modes.iter().enumerate() {
            assert_eq!(*flight_get_transform_mode_2d_value_at(index), *mode);
        }
        assert!(flight_get_transform_mode_2d_value_at(modes.len()).is_null());

        let normals = flight_sdk::scene3d_formats::MD2_ANORMS;
        assert_eq!(flight_get_md2_anorms_len(), normals.len());
        let mut normal = [0.0f64; 3];
        assert!(flight_get_md2_anorms_at(5, normal.as_mut_ptr()));
        assert_eq!(normal, normals[5]);
        assert!(!flight_get_md2_anorms_at(
            normals.len(),
            normal.as_mut_ptr()
        ));
    }
}

#[test]
fn a_function_pointer_constant_crosses_as_an_owned_value_of_its_callable_alias() {
    unsafe {
        let registry = flight_create_spine_binary_registry();
        let reader = flight_get_spine_binary_bones_section_reader();
        assert!(!reader.is_null());
        let kind = c"projected-bones";
        flight_register_spine_binary_section_handler(registry, kind.as_ptr(), reader);
        flight_free_spine_binary_section_handler(reader);
        let entries = flight_get_spine_binary_registry_section_handlers_len(registry);
        let mut found = false;
        for index in 0..entries {
            let entry = flight_get_spine_binary_registry_section_handlers_at(registry, index);
            let entry_kind = flight_get_spine_binary_section_handler_entry_kind(entry);
            found |= std::ffi::CStr::from_ptr(entry_kind).to_bytes() == kind.to_bytes();
            flight_free_string(entry_kind);
        }
        assert!(found);
        flight_free_spine_binary_registry(registry);
    }
}

#[test]
fn spine_json_readers_parse_after_the_caller_frees_its_handles() {
    unsafe {
        let registry = flight_create_spine_json_registry();
        let bones = flight_get_spine_json_bones_section_reader();
        let animations = flight_get_spine_json_animations_section_reader();
        let bone = flight_get_spine_json_bone_timeline_reader();
        assert!(!bones.is_null() && !animations.is_null() && !bone.is_null());
        flight_register_spine_json_section_handler(registry, c"bones".as_ptr(), bones);
        flight_register_spine_json_section_handler(
            registry,
            c"animations".as_ptr(),
            animations,
        );
        flight_register_spine_json_timeline_handler(registry, c"bone".as_ptr(), bone);
        flight_free_spine_json_section_handler(bones);
        flight_free_spine_json_section_handler(animations);
        flight_free_spine_json_timeline_handler(bone);

        let registry_value = &*registry.cast::<flight_sdk::SpineJsonRegistry>();
        let parsed = flight_sdk::parse_spine_skeleton_with_registry(
            r#"{
                "bones": [{"name": "root"}],
                "animations": {"turn": {"bones": {"root": {"rotate": [{"time": 0, "value": 90}]}}}}
            }"#,
            registry_value,
            None,
        )
        .unwrap();
        assert_eq!(parsed.skeleton.bones[0].name.as_deref(), Some("root"));
        assert_eq!(parsed.animations[0].name, "turn");
        assert_eq!(parsed.animations[0].clip.channels.len(), 1);
        flight_free_spine_json_registry(registry);
    }
}

#[test]
fn a_kind_map_table_crosses_its_kinds_in_insertion_order_and_lends_each_value() {
    unsafe {
        let table = &*flight_sdk::render_wgpu::STANDARD_WGPU_TEXTURE_RESOLVERS;
        assert_eq!(
            flight_get_standard_wgpu_texture_resolvers_len(),
            table.key_order.len()
        );
        for (index, kind) in table.key_order.iter().enumerate() {
            let key = flight_get_standard_wgpu_texture_resolvers_key_at(index);
            assert_eq!(std::ffi::CStr::from_ptr(key).to_str().unwrap(), kind);
            flight_free_string(key);
            let resolver = flight_get_standard_wgpu_texture_resolvers_value_at(index);
            assert!(std::ptr::eq(resolver, &table.entries[kind]));
        }
        let past = table.key_order.len();
        assert!(flight_get_standard_wgpu_texture_resolvers_key_at(past).is_null());
        assert!(flight_get_standard_wgpu_texture_resolvers_value_at(past).is_null());
    }
}

#[test]
fn a_kind_map_of_records_lends_each_record_from_the_static() {
    unsafe {
        let table = &*flight_sdk::shape_formats::DEFAULT_SHAPE_COMMAND_SCHEMAS;
        assert_eq!(
            flight_get_default_shape_command_schemas_len(),
            table.key_order.len()
        );
        for (index, kind) in table.key_order.iter().enumerate() {
            let schema = flight_get_default_shape_command_schemas_value_at(index);
            assert!(std::ptr::eq(schema, &table.entries[kind]));
        }
    }
}
