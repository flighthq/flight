use super::*;
use std::sync::Arc;

// A selected open-file result read through its readers yields the selection as an owned copy, and
// each handle as an owned clone of the same shared handle the host issued; the reads outlive the
// result and are released by their own frees.
#[test]
fn reads_selected_file_handles_out_of_an_open_file_result() {
    let first = flight_sdk::create_file_dialog_handle(
        flight_sdk::FileDialogHandleKind::File,
        "a.txt",
        Some("/tmp/a.txt"),
        None,
    );
    let second = flight_sdk::create_file_dialog_handle(
        flight_sdk::FileDialogHandleKind::File,
        "b.txt",
        None,
        None,
    );
    let result = Box::into_raw(Box::new(flight_sdk::FileOpenDialogResult::Selected(
        flight_sdk::FileDialogSelection { handles: vec![first.clone(), second.clone()] },
    )));
    unsafe {
        assert_eq!(flight_get_file_open_dialog_result_variant(result), 0);
        let selection = flight_get_file_open_dialog_result_selected(result);
        assert!(!selection.is_null());
        flight_free_file_open_dialog_result(result);
        assert_eq!(flight_get_file_dialog_selection_handles_len(selection), 2);
        let handle = flight_get_file_dialog_selection_handles_at(selection, 1);
        assert!(Arc::ptr_eq(&*handle, &second));
        assert!(flight_get_file_dialog_selection_handles_at(selection, 2).is_null());
        flight_free_file_dialog_selection(selection);
        assert!(Arc::ptr_eq(&*handle, &second));
        flight_free_file_dialog_handle_ref(handle);
    }
    assert_eq!(Arc::strong_count(&first), 1);
    assert_eq!(Arc::strong_count(&second), 1);
}

// A directory result carries one handle, read the same way through its selection.
#[test]
fn reads_the_handle_out_of_a_selected_directory_result() {
    let folder = flight_sdk::create_file_dialog_handle(
        flight_sdk::FileDialogHandleKind::Directory,
        "folder",
        None,
        None,
    );
    let result = Box::into_raw(Box::new(flight_sdk::DirectoryOpenDialogResult::Selected(
        flight_sdk::FileDialogHandleSelection { handle: folder.clone() },
    )));
    unsafe {
        let selection = flight_get_directory_open_dialog_result_selected(result);
        let handle = flight_get_file_dialog_handle_selection_handle(selection);
        assert!(Arc::ptr_eq(&*handle, &folder));
        flight_free_file_dialog_handle_selection(selection);
        flight_free_directory_open_dialog_result(result);
        flight_free_file_dialog_handle_ref(handle);
    }
    assert_eq!(Arc::strong_count(&folder), 1);
}
