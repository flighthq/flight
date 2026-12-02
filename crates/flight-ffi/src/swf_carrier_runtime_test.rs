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
