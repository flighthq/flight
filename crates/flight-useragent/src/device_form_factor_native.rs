//! flight-compiler: rust-only
//! TypeScript exports the labels directly as constants.

use crate::device_form_factor::*;

/// Returns the `Car` device form-factor label.
// flight-lint: allow(conform-extra) exposes the corresponding TypeScript constant as a native value
pub fn device_form_factor_car() -> &'static str {
    return DEVICE_FORM_FACTOR_CAR;
}

/// Returns the `Desktop` device form-factor label.
// flight-lint: allow(conform-extra) exposes the corresponding TypeScript constant as a native value
pub fn device_form_factor_desktop() -> &'static str {
    return DEVICE_FORM_FACTOR_DESKTOP;
}

/// Returns the `Phone` device form-factor label.
// flight-lint: allow(conform-extra) exposes the corresponding TypeScript constant as a native value
pub fn device_form_factor_phone() -> &'static str {
    return DEVICE_FORM_FACTOR_PHONE;
}

/// Returns the `Tablet` device form-factor label.
// flight-lint: allow(conform-extra) exposes the corresponding TypeScript constant as a native value
pub fn device_form_factor_tablet() -> &'static str {
    return DEVICE_FORM_FACTOR_TABLET;
}

/// Returns the `TV` device form-factor label.
// flight-lint: allow(conform-extra) exposes the corresponding TypeScript constant as a native value
pub fn device_form_factor_tv() -> &'static str {
    return DEVICE_FORM_FACTOR_TV;
}

/// Returns the `Unknown` device form-factor label.
// flight-lint: allow(conform-extra) exposes the corresponding TypeScript constant as a native value
pub fn device_form_factor_unknown() -> &'static str {
    return DEVICE_FORM_FACTOR_UNKNOWN;
}

/// Returns the `Watch` device form-factor label.
// flight-lint: allow(conform-extra) exposes the corresponding TypeScript constant as a native value
pub fn device_form_factor_watch() -> &'static str {
    return DEVICE_FORM_FACTOR_WATCH;
}
