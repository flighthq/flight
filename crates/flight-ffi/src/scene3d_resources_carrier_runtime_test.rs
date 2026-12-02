use super::*;

#[test]
fn scene_coverage_entry_list_refuses_another_vec_family() {
    unsafe {
        let entries = flight_vec_scene_coverage_entry_create();
        assert!(!entries.is_null());
        assert_eq!(flight_vec_scene_coverage_entry_len(entries), 0);
        assert!(flight_vec_scene_coverage_entry_get(entries, 0).is_null());

        let wrong = flight_vec_three_ds_chunk_count_create();
        assert!(!wrong.is_null());
        let wrong_as_entries = wrong.cast();
        assert_eq!(flight_vec_scene_coverage_entry_len(wrong_as_entries), 0);
        assert!(flight_vec_scene_coverage_entry_get(wrong_as_entries, 0).is_null());
        flight_vec_scene_coverage_entry_free(wrong_as_entries);

        flight_vec_three_ds_chunk_count_free(wrong);
        flight_vec_scene_coverage_entry_free(entries);
    }
}
