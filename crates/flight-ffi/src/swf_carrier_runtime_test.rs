use super::*;

#[test]
fn swf_parse_options_reach_merge_consumer() {
    unsafe {
        let options = flight_create_swf_parse_options_with_all_handlers();
        assert!(!options.is_null());
        assert_eq!(
            (*options).tags.as_ref().unwrap().len(),
            flight_sdk::swf::contract::SWF_ALL_TAG_HANDLERS.len(),
        );

        let inputs = [options.cast::<std::ffi::c_void>().cast_const()];
        let merged = flight_merge_swf_parse_options(inputs.as_ptr(), inputs.len());
        assert!(!merged.is_null());
        assert_eq!(
            (*merged).tags.as_ref().unwrap().len(),
            flight_sdk::swf::contract::SWF_ALL_TAG_HANDLERS.len(),
        );

        flight_free_swf_parse_options(merged);
        flight_free_swf_parse_options(options);
    }
}

#[test]
fn swf_reader_reaches_frame_action_consumer() {
    unsafe {
        let bytes = [0x07, 0x00];
        let source = flight_create_uint8_array_ref(bytes.as_ptr(), bytes.len());
        assert!(!source.is_null());

        let reader = flight_create_swf_reader(source.cast(), 0, bytes.len());
        assert!(!reader.is_null());
        let actions = flight_read_swf_frame_actions(reader);
        assert!(!actions.is_null());

        flight_free_frame_script(actions);
        flight_free_swf_reader(reader);
        flight_free_uint8_array_ref(source.cast());
    }
}

#[test]
fn swf_filter_outputs_reach_filter_list_consumer() {
    unsafe {
        let bytes = [0x00];
        let source = flight_create_uint8_array_ref(bytes.as_ptr(), bytes.len());
        let reader = flight_create_swf_reader(source.cast(), 0, bytes.len());
        let guard_state = flight_create_swf_guard_state();
        let effects = flight_vec_ref_dyn_effect_create();
        let adjustments = flight_vec_ref_dyn_adjustment_create();
        assert!(!source.is_null());
        assert!(!reader.is_null());
        assert!(!guard_state.is_null());
        assert!(!effects.is_null());
        assert!(!adjustments.is_null());

        assert!(flight_read_swf_filter_list(
            guard_state,
            reader,
            effects,
            adjustments,
            std::ptr::null_mut(),
        ));
        assert_eq!(flight_vec_ref_dyn_effect_len(effects), 0);
        assert_eq!(flight_vec_ref_dyn_adjustment_len(adjustments), 0);

        flight_vec_ref_dyn_adjustment_free(adjustments);
        flight_vec_ref_dyn_effect_free(effects);
        flight_free_swf_guard_state_ref(guard_state);
        flight_free_swf_reader(reader);
        flight_free_uint8_array_ref(source.cast());
    }
}
