/// `ticks * num / den` seconds expressed in microseconds, or `None` when it leaves `i64`.
pub(crate) fn convert_video_ticks_to_microseconds(ticks: u64, num: u32, den: u32) -> Option<i64> {
    if den == 0 {
        return None;
    }
    let scaled = u128::from(ticks) * u128::from(num) * 1_000_000 / u128::from(den);
    return i64::try_from(scaled).ok();
}
