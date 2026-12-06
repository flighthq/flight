//! The provider-pinned DownloadedUpdate C installs.
//!
//! A DownloadedUpdate carries the provider that produced it in its entity runtime slot, and a
//! clone starts with an empty slot. So C installs the record inside its own check outcome, lent in
//! place, never a copy such as the payload flight_get_app_update_check_outcome_downloaded returns.

pub const SOURCE: &str = r#"#[doc = "flight-ffi contract|Lends the DownloadedUpdate inside a Downloaded check outcome, the record flight_install_downloaded_update takes. It keeps the provider that produced it, which a copy of the payload does not. The handle is valid while outcome is alive and holds the same variant; C never frees it. NULL or another variant returns NULL."]
#[doc = "flight-ffi ownership|borrowed|the AppUpdateCheckOutcome input handle remains alive"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_get_app_update_check_outcome_downloaded_update(outcome: *mut flight_sdk::AppUpdateCheckOutcome) -> *mut flight_sdk::DownloadedUpdate {
    if outcome.is_null() {
        return std::ptr::null_mut();
    }
    match unsafe { &mut *outcome } {
        flight_sdk::AppUpdateCheckOutcome::Downloaded(payload) => std::ptr::from_mut(&mut payload.update),
        _ => std::ptr::null_mut(),
    }
}
"#;
