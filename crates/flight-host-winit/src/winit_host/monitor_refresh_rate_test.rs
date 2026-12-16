use super::monitor_refresh_rate;

#[test]
fn converts_fractional_hertz_and_preserves_unknown_rates() {
    assert_eq!(monitor_refresh_rate(Some(59_940)), 59.94);
    assert_eq!(monitor_refresh_rate(Some(0)), -1.0);
    assert_eq!(monitor_refresh_rate(None), -1.0);
}
