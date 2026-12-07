use super::*;

use std::ffi::{CStr, CString, c_void};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, RwLock};

struct DracoProbe {
    calls: AtomicUsize,
    releases: Arc<AtomicUsize>,
    saw_attribute_ids: AtomicBool,
    saw_payload: AtomicBool,
    mesh: flight_sdk::Ref<flight_sdk::GltfDracoMesh>,
}

extern "C" fn decode_draco(
    ctx: *mut c_void,
    bytes: *const flight_sdk::ArrayBufferView,
    attribute_ids: *const c_void,
) -> *mut flight_sdk::Ref<flight_sdk::GltfDracoMesh> {
    if ctx.is_null() || bytes.is_null() || attribute_ids.is_null() {
        return std::ptr::null_mut();
    }
    let probe = unsafe { &*ctx.cast::<DracoProbe>() };
    let mut payload = [0_u8; 3];
    let payload_len = unsafe {
        flight_read_array_buffer_view_bytes(bytes, 0, payload.as_mut_ptr(), payload.len())
    };
    probe
        .saw_payload
        .store(payload_len == 3 && payload == [9, 8, 7], Ordering::SeqCst);

    let position = CString::new("POSITION").unwrap();
    let normal = CString::new("NORMAL").unwrap();
    let mut position_id = -1.0;
    let mut normal_id = -1.0;
    let count = unsafe { flight_get_gltf_draco_attribute_id_count(attribute_ids) };
    let first = unsafe { flight_get_gltf_draco_attribute_id_key(attribute_ids, 0) };
    let second = unsafe { flight_get_gltf_draco_attribute_id_key(attribute_ids, 1) };
    let keys_match = !first.is_null()
        && !second.is_null()
        && unsafe { CStr::from_ptr(first) }.to_bytes() == b"NORMAL"
        && unsafe { CStr::from_ptr(second) }.to_bytes() == b"POSITION";
    unsafe {
        flight_free_string(first);
        flight_free_string(second);
    }
    let ids_match = unsafe {
        flight_get_gltf_draco_attribute_id(attribute_ids, position.as_ptr(), &mut position_id)
            && flight_get_gltf_draco_attribute_id(attribute_ids, normal.as_ptr(), &mut normal_id)
    };
    probe.saw_attribute_ids.store(
        count == 2 && keys_match && ids_match && position_id == 0.0 && normal_id == 1.0,
        Ordering::SeqCst,
    );
    probe.calls.fetch_add(1, Ordering::SeqCst);
    return Box::into_raw(Box::new(probe.mesh.clone()));
}

extern "C" fn release_draco(ctx: *mut c_void) {
    if ctx.is_null() {
        return;
    }
    let probe = unsafe { Box::from_raw(ctx.cast::<DracoProbe>()) };
    probe.releases.fetch_add(1, Ordering::SeqCst);
}

#[test]
fn gltf_draco_registry_reaches_non_host_registry_consumers() {
    unsafe {
        let registry = flight_create_gltf_draco_registry();
        assert!(!registry.is_null());
        assert!(!flight_has_gltf_draco_decoder(registry));
        assert!(flight_get_gltf_draco_decoder(registry).is_null());

        flight_unregister_gltf_draco_decoder(registry);
        assert!(!flight_has_gltf_draco_decoder(registry));

        flight_free_gltf_draco_registry(registry);
    }
}

#[test]
fn retained_c_draco_decoder_receives_payload_and_returns_a_real_mesh() {
    unsafe {
        let mesh = flight_create_gltf_draco_mesh_ref();
        assert!(!mesh.is_null());
        let positions = [0.0_f32, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0, 0.0];
        let normals = [0.0_f32, 0.0, 1.0, 0.0, 0.0, 1.0, 0.0, 0.0, 1.0];
        let indices = [0_u32, 1, 2];
        let position = CString::new("POSITION").unwrap();
        let normal = CString::new("NORMAL").unwrap();
        assert!(flight_set_gltf_draco_mesh_attribute(
            mesh,
            position.as_ptr(),
            positions.as_ptr(),
            positions.len(),
        ));
        assert!(flight_set_gltf_draco_mesh_attribute(
            mesh,
            normal.as_ptr(),
            normals.as_ptr(),
            normals.len(),
        ));
        assert!(flight_set_gltf_draco_mesh_indices(
            mesh,
            indices.as_ptr(),
            indices.len(),
        ));
        assert!(flight_set_gltf_draco_mesh_vertex_count_ref(mesh, 3));

        let releases = Arc::new(AtomicUsize::new(0));
        let probe = Box::new(DracoProbe {
            calls: AtomicUsize::new(0),
            releases: releases.clone(),
            saw_attribute_ids: AtomicBool::new(false),
            saw_payload: AtomicBool::new(false),
            mesh: (*mesh).clone(),
        });
        let probe_ptr = Box::into_raw(probe);
        let registry = flight_create_gltf_draco_registry();
        assert!(!registry.is_null());
        flight_register_gltf_draco_decoder(
            registry,
            Some(decode_draco),
            probe_ptr.cast::<c_void>(),
            Some(release_draco),
        );
        assert!(flight_has_gltf_draco_decoder(registry));

        let decoder = flight_get_gltf_draco_decoder(registry);
        assert!(!decoder.is_null());
        let buffer = flight_sdk::create_array_buffer_from_bytes(
            vec![0xa5, 9, 8, 7, 0xee].into_boxed_slice(),
        );
        let view = flight_sdk::create_array_buffer_view(
            &buffer,
            1,
            3,
            flight_sdk::ArrayBufferViewKind::Uint8Array,
        )
        .unwrap();
        let mut ids = flight_sdk::Record::default();
        flight_sdk::set_record_value(&mut ids, "NORMAL".to_string(), 1.0);
        flight_sdk::set_record_value(&mut ids, "POSITION".to_string(), 0.0);
        let ids = Arc::new(RwLock::new(ids));
        let returned = (&*decoder)(&view, &ids).unwrap();
        let returned_mesh = returned.read().unwrap();
        assert_eq!(returned_mesh.vertex_count, 3);
        assert_eq!(
            returned_mesh
                .indices
                .as_ref()
                .unwrap()
                .read()
                .unwrap()
                .as_ref(),
            indices
        );
        let attributes = returned_mesh.attributes.read().unwrap();
        assert_eq!(
            flight_sdk::get_record_value(&attributes, "POSITION")
                .unwrap()
                .read()
                .unwrap()
                .as_ref(),
            positions
        );
        drop(attributes);
        drop(returned_mesh);
        assert_eq!((*probe_ptr).calls.load(Ordering::SeqCst), 1);
        assert!((*probe_ptr).saw_payload.load(Ordering::SeqCst));
        assert!((*probe_ptr).saw_attribute_ids.load(Ordering::SeqCst));

        flight_unregister_gltf_draco_decoder(registry);
        assert_eq!(releases.load(Ordering::SeqCst), 0);
        flight_free_gltf_draco_decoder(decoder);
        assert_eq!(releases.load(Ordering::SeqCst), 1);
        flight_free_gltf_draco_registry(registry);
        flight_free_gltf_draco_mesh_ref(mesh);
    }
}

#[test]
fn obj_material_library_exposes_borrowed_material_consumers() {
    unsafe {
        let source = std::ffi::CString::new("newmtl Matte\nKd 1 0 0\n").unwrap();
        let library = flight_parse_obj_material_library(source.as_ptr(), std::ptr::null_mut());
        assert!(!library.is_null());
        assert_eq!(flight_get_obj_material_library_length(library), 1);

        let material = flight_get_obj_material_library_material(library, 0);
        assert!(!material.is_null());
        assert!(flight_get_obj_material_library_material(library, 1).is_null());
        assert!(!flight_has_obj_pbr_directives(material));

        let name = flight_get_obj_material_name(material);
        assert!(!name.is_null());
        assert_eq!(std::ffi::CStr::from_ptr(name).to_bytes(), b"Matte");
        flight_free_string(name);
        flight_free_obj_material_library(library);
    }
}

#[test]
fn byte_backed_array_buffer_view_reaches_glb_consumers() {
    unsafe {
        let view = flight_create_array_buffer_view_from_bytes(std::ptr::null(), 0);
        assert!(!view.is_null());
        assert_eq!(flight_get_array_buffer_view_byte_offset(view), 0);
        assert_eq!(flight_get_array_buffer_view_byte_length(view), 0);

        let document = flight_parse_glb(view, std::ptr::null(), std::ptr::null());
        let scene = flight_create_scene3d_from_glb(view, std::ptr::null(), std::ptr::null());
        let scenes = flight_create_scene3ds_from_glb(view, std::ptr::null(), std::ptr::null());
        assert!(!document.is_null());
        assert!(!scene.is_null());
        assert!(!scenes.is_null());

        flight_create_scene3ds_from_glb_result_free(scenes.cast());
        flight_free_scene3_d(scene);
        flight_free_scene3_ddocument_ref(document.cast());
        flight_free_array_buffer_view(view);
    }
}

#[test]
fn uint8_array_ref_reaches_awd2_rehydration() {
    unsafe {
        let source = flight_create_uint8_array_ref(std::ptr::null(), 0);
        assert!(!source.is_null());
        assert!(
            flight_rehydrate_awd2_body(
                source,
                std::ptr::null(),
                std::ptr::null(),
                std::ptr::null(),
            )
            .is_null()
        );
        flight_free_uint8_array_ref(source.cast());
    }
}

#[test]
fn awd2_options_reach_parse_scene_and_merge_consumers() {
    unsafe {
        let source = flight_create_uint8_array_ref(std::ptr::null(), 0);
        let options = flight_create_awd2_parse_options_with_all_handlers();
        let fragment = flight_create_empty_awd2_parse_options_fragment();
        assert!(!source.is_null());
        assert!(!options.is_null());
        assert!(!fragment.is_null());

        let document = flight_parse_awd2(source, options, std::ptr::null());
        let scene = flight_create_scene3d_from_awd2(source, options, std::ptr::null());
        assert!(!document.is_null());
        assert!(!scene.is_null());
        flight_merge_awd2_parse_options(options, fragment, 1);

        flight_free_scene3_d(scene);
        flight_free_scene3_ddocument_ref(document.cast());
        flight_free_awd2_parse_options_fragment(fragment);
        flight_free_awd2_parse_options(options);
        flight_free_uint8_array_ref(source.cast());
    }
}
