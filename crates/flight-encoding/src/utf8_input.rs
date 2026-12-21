//! flight-compiler: target-native
//! JavaScript numbers and strings can carry values outside Rust's usize and char domains.

pub(crate) fn assert_utf8_window(byte_length: usize, offset: usize, length: usize) {
    if offset
        .checked_add(length)
        .map_or(true, |end| end > byte_length)
    {
        flight_entity::throw_range_error("decodeUTF8 window is outside the byte array");
    }
}

pub(crate) fn utf8_scalar_value(c: char) -> u32 {
    return c as u32;
}
