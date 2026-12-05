use super::*;

fn read(blob: &flight_sdk::Blob) -> flight_sdk::ArrayBuffer {
    let reader = blob
        .array_buffer_reader
        .as_ref()
        .expect("a byte blob has a reader");
    return futures::executor::block_on(reader()).ok().unwrap();
}

#[test]
fn c_byte_blobs_serve_a_fresh_copy_to_every_read() {
    let bytes = [1_u8, 2, 3];
    let blob = unsafe {
        flight_create_blob_from_bytes(
            c"application/octet-stream".as_ptr(),
            bytes.as_ptr(),
            bytes.len(),
        )
    };
    assert!(!blob.is_null());
    {
        let blob = unsafe { &*blob };
        assert_eq!(blob.mime_type, "application/octet-stream");
        assert_eq!(blob.size, 3);
        let first = read(blob);
        let second = read(blob);
        assert!(
            !flight_sdk::equals_array_buffer(&first, &second),
            "each read is a new buffer"
        );
        let storage = flight_sdk::get_array_buffer_storage(&first);
        assert_eq!(&**storage.read().unwrap(), &bytes);
        storage.write().unwrap()[0] = 9;
        let third = read(blob);
        assert_eq!(
            flight_sdk::get_array_buffer_storage(&third).read().unwrap()[0],
            1,
            "a read cannot change the blob"
        );
    }
    unsafe { flight_free_blob_ref(blob) };

    let empty = unsafe { flight_create_blob_from_bytes(std::ptr::null(), std::ptr::null(), 0) };
    assert_eq!(unsafe { &*empty }.mime_type, "");
    unsafe { flight_free_blob_ref(empty) };
    assert!(
        unsafe { flight_create_blob_from_bytes(std::ptr::null(), std::ptr::null(), 1) }.is_null()
    );
    assert!(
        unsafe { flight_create_blob_from_bytes(c"\xff".as_ptr(), bytes.as_ptr(), 1) }.is_null()
    );
}
