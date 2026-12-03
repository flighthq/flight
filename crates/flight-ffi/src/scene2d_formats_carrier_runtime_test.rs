use super::*;

#[test]
fn json_value_reaches_lottie_document_consumers() {
    unsafe {
        let source = std::ffi::CString::new(
            r#"{"v":"5.0.0","fr":30,"ip":0,"op":30,"w":1,"h":1,"layers":[]}"#,
        )
        .unwrap();
        let value = flight_create_json_value(source.as_ptr());
        assert!(!value.is_null());

        let imported = flight_create_scene2d_from_lottie_document(
            value,
            std::ptr::null_mut(),
            std::ptr::null(),
        );
        assert!(!imported.is_null());
        assert_eq!(
            flight_get_lottie_document_import_result_duration(imported),
            1.0
        );
        assert_eq!(
            flight_get_lottie_document_import_result_frame_rate(imported),
            30.0
        );

        let registry = flight_create_lottie_registry();
        assert!(!registry.is_null());
        flight_register_all_lottie_handlers(registry);
        let imported_with_registry = flight_create_scene2d_from_lottie_document_with_registry(
            value,
            registry,
            std::ptr::null_mut(),
            std::ptr::null(),
        );
        assert!(!imported_with_registry.is_null());
        assert_eq!(
            flight_get_lottie_document_import_result_duration(imported_with_registry),
            1.0,
        );
        assert_eq!(
            flight_get_lottie_document_import_result_frame_rate(imported_with_registry),
            30.0,
        );

        flight_free_lottie_document_import_result(imported_with_registry);
        flight_free_lottie_registry(registry);
        flight_free_lottie_document_import_result(imported);
        flight_free_json_value(value);
    }
}

#[test]
fn synthetic_rive_linear_animation_reaches_clip_consumer() {
    unsafe {
        let object = flight_create_synthetic_rive_linear_animation_object();
        assert!(!object.is_null());
        assert_eq!((*object).type_key, 31);

        let range = flight_create_rive_object_range(0, 1);
        let artboard = flight_create_rive_artboard_graph();
        let rebuilds = flight_create_empty_rive_rebuild_map();
        assert!(!range.is_null());
        assert!(!artboard.is_null());
        assert!(!rebuilds.is_null());

        let result = flight_create_rive_animation_clips(
            object,
            1,
            range,
            std::ptr::null(),
            0,
            artboard,
            rebuilds.cast(),
            std::ptr::null(),
            std::ptr::null_mut(),
        );
        assert!(!result.is_null());
        assert_eq!(flight_create_rive_animation_clips_result_len(result), 1);

        let clip = flight_create_rive_animation_clips_result_get(result, 0);
        assert!(!clip.is_null());
        assert_eq!(flight_get_rive_animation_clip_speed(clip), 1.5);
        let name = flight_get_rive_animation_clip_name(clip);
        assert!(!name.is_null());
        assert_eq!(std::ffi::CStr::from_ptr(name).to_str().unwrap(), "walk");

        flight_free_string(name);
        flight_create_rive_animation_clips_result_free(result.cast());
        flight_free_rive_rebuild_map(rebuilds);
        flight_free_rive_artboard_graph(artboard);
        flight_free_rive_object_range(range);
        flight_free_rive_core_object(object);
    }
}

#[test]
fn synthetic_rive_document_reaches_object_graph_consumer() {
    unsafe {
        let document = flight_create_synthetic_rive_document();
        assert!(!document.is_null());
        let document_ref = &*document;
        assert_eq!(document_ref.header.major_version, 7);
        assert_eq!(document_ref.objects.len(), 1);
        assert_eq!(document_ref.objects[0].type_key, 1);

        let graph = flight_create_rive_object_graph(document, std::ptr::null_mut());
        assert!(!graph.is_null());
        let graph_ref = &*graph;
        assert_eq!(graph_ref.artboards.len(), 1);
        assert_eq!(graph_ref.artboards[0].objects.len(), 1);
        assert_eq!(graph_ref.artboards[0].parent_indices, [-1]);

        flight_free_rive_object_graph(graph);
        flight_free_rive_document(document);
    }
}

#[test]
fn synthetic_rive_parametric_object_reaches_path_consumer() {
    unsafe {
        let object = flight_create_synthetic_rive_parametric_path_object();
        assert!(!object.is_null());
        assert_eq!((*object).type_key, 15);

        let artboard = flight_create_rive_artboard_graph();
        assert!(!artboard.is_null());
        let path = flight_create_rive_path(object, artboard, 0, std::ptr::null_mut());
        assert!(!path.is_null());

        let mut commands = [0_u8; 5];
        let mut command_len = 0;
        assert!(flight_get_path_commands(
            path,
            commands.as_mut_ptr(),
            commands.len(),
            &mut command_len,
        ));
        assert_eq!(command_len, 5);
        assert_eq!(commands, [1, 2, 2, 2, 7]);

        flight_free_path_ref(path.cast());
        flight_free_rive_artboard_graph(artboard);
        flight_free_rive_core_object(object);
    }
}

#[test]
fn rive_weighted_point_reaches_skin_consumer() {
    unsafe {
        let point = flight_create_rive_weighted_point(0, 0, 4.0, 5.0);
        assert!(!point.is_null());
        assert_eq!(flight_get_rive_weighted_point_vertex(point), 0);

        let points = flight_vec_rive_weighted_point_create();
        assert!(!points.is_null());
        assert!(flight_vec_rive_weighted_point_push(points, point));

        let artboard = flight_create_synthetic_rive_skin_artboard_graph();
        assert!(!artboard.is_null());
        let skin = flight_create_rive_skin_2d(
            artboard,
            0,
            std::ptr::null(),
            0,
            points,
            std::ptr::null_mut(),
        );
        assert!(!skin.is_null());
        let skin_ref = &*skin;
        assert_eq!(skin_ref.influence_counts, [0]);
        assert!(skin_ref.influences.is_empty());

        flight_free_skin2_d(skin);
        flight_free_rive_artboard_graph(artboard);
        flight_vec_rive_weighted_point_free(points);
        flight_free_rive_weighted_point(point);
    }
}

#[test]
fn rive_path_record_reaches_shape_geometry_and_paint_consumers() {
    unsafe {
        let commands = [1_u8, 2, 7];
        let data = [0.0_f64, 0.0, 10.0, 0.0];
        let record = flight_create_rive_path_record_from_commands(
            commands.as_ptr(),
            commands.len(),
            data.as_ptr(),
            data.len(),
            3,
            0,
        );
        assert!(!record.is_null());
        assert_eq!(flight_get_rive_path_record_path_index(record), 3);

        let records = flight_vec_rive_path_record_create();
        assert!(!records.is_null());
        assert!(flight_vec_rive_path_record_push(records, record));
        assert_eq!(flight_vec_rive_path_record_len(records), 1);

        let shape = flight_create_shape();
        assert!(!shape.is_null());
        assert!(flight_is_shape_empty(shape));
        flight_append_rive_shape_geometry(shape, records);
        let geometry_count = flight_get_shape_command_count(shape);
        assert!(geometry_count > 0);
        assert!(!flight_is_shape_empty(shape));

        let artboard = flight_create_rive_artboard_graph();
        assert!(!artboard.is_null());
        flight_append_rive_shape_paint(shape, artboard, 0, records, std::ptr::null_mut());
        assert!(flight_get_shape_command_count(shape) > geometry_count);

        flight_free_rive_artboard_graph(artboard);
        flight_free_node(shape);
        flight_vec_rive_path_record_free(records);
        flight_free_rive_path_record(record);
    }
}
