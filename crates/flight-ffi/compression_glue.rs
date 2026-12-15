// Compression plain-data records for C. The generator lowers a DEFLATE decode result's consumed
// length; this glue reads the decoded bytes, a byte field it does not lower, in the same copy-out form
// as the AMF byte array.

#[doc = "flight-ffi contract|Copies up to capacity decoded bytes into out and writes their full length to len (each nullable), so a first call with a NULL out sizes the buffer. A NULL result returns false."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_get_deflate_decode_result_data(
    result: *const flight_sdk::DeflateDecodeResult,
    out: *mut u8,
    capacity: usize,
    len: *mut usize,
) -> bool {
    if result.is_null() {
        return false;
    }
    let data = unsafe { &(*result).data };
    if !len.is_null() {
        unsafe { *len = data.len() };
    }
    if !out.is_null() {
        let count = data.len().min(capacity);
        unsafe { std::ptr::copy_nonoverlapping(data.as_ptr(), out, count) };
    }
    return true;
}
