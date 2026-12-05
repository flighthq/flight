//! The node appearance and fit inputs C builds: shared color adjustments and a Scene2D fit context.
//!
//! Each concrete adjustment's constructor returns a caller-owned record; publishing moves that record
//! into the shared `AdjustmentRef` a node's pointwise stack holds, the identity TypeScript keeps in
//! its `Adjustment[]`. The fit context is plain data whose root is a shared node and whose align is
//! a byte enum, neither of which its generated accessors can set, so C builds it in one call.

use std::fmt::Write;

/// Every `impl_adjustment!` implementer as (record, constructor stem).
const ADJUSTMENTS: &[(&str, &str)] = &[
    (
        "BrightnessContrastAdjustment",
        "brightness_contrast_adjustment",
    ),
    ("ChannelMixerAdjustment", "channel_mixer_adjustment"),
    (
        "ColorBlindSimulationAdjustment",
        "color_blind_simulation_adjustment",
    ),
    ("ColorGradeAdjustment", "color_grade_adjustment"),
    ("ColorMatrixAdjustment", "color_matrix_adjustment"),
    ("ColorScaleBiasAdjustment", "color_scale_bias_adjustment"),
    ("ExposureAdjustment", "exposure_adjustment"),
    ("GrayscaleAdjustment", "grayscale_adjustment"),
    ("HueSaturationAdjustment", "hue_saturation_adjustment"),
    ("InvertAdjustment", "invert_adjustment"),
    ("LiftGammaGainAdjustment", "lift_gamma_gain_adjustment"),
    (
        "LookupTableGradeAdjustment",
        "lookup_table_grade_adjustment",
    ),
    ("SepiaAdjustment", "sepia_adjustment"),
    ("TintAdjustment", "tint_adjustment"),
];

const SHARED: &str = "flight_sdk::Ref<dyn flight_sdk::Adjustment>";

pub fn source() -> String {
    let mut out = String::new();
    for (record, stem) in ADJUSTMENTS {
        writeln!(
            out,
            r#"#[doc = "flight-ffi contract|Moves a {record} from flight_create_{stem} into a caller-owned shared adjustment handle for a node's color adjustment stack; record is consumed. NULL returns NULL."]
#[doc = "flight-ffi ownership|owned-return|flight_free_adjustment_ref|{SHARED}"]
#[doc = "ffi-param record: ownership transferred; do not use or free after call"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_publish_{stem}(record: *mut flight_sdk::{record}) -> *mut {SHARED} {{
    if record.is_null() {{
        return std::ptr::null_mut();
    }}
    let record = unsafe {{ *Box::from_raw(record) }};
    let shared: {SHARED} = std::sync::Arc::new(std::sync::RwLock::new(record));
    Box::into_raw(Box::new(shared))
}}"#
        )
        .unwrap();
    }
    out.push_str(SHARED_SOURCE);
    out.push_str(FIT_SOURCE);
    return out;
}

const SHARED_SOURCE: &str = r#"#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_free_adjustment_ref(adjustment: *mut flight_sdk::Ref<dyn flight_sdk::Adjustment>) {
    if !adjustment.is_null() {
        unsafe { drop(Box::from_raw(adjustment)); }
    }
}
"#;

const FIT_SOURCE: &str = r#"#[doc = "flight-ffi contract|Creates a caller-owned Scene2DFitContext for flight_compute_scene2d_fit_transform: root (NULL for none) is shared, so the caller keeps and still frees its node handle; scale_mode is a ViewportScaleMode and align a ViewportAlign discriminant. An unknown scale_mode or align returns NULL."]
#[doc = "flight-ffi ownership|owned-return|flight_free_scene2_dfit_context|flight_sdk::Scene2DFitContext"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_create_scene2d_fit_context(root: *const FlightNode, scale_mode: u32, align: u32) -> *mut flight_sdk::Scene2DFitContext {
    let Some(scale_mode) = ffi_enum_from_u32!(scale_mode, [flight_sdk::ViewportScaleMode::ExactFit, flight_sdk::ViewportScaleMode::NoBorder, flight_sdk::ViewportScaleMode::NoScale, flight_sdk::ViewportScaleMode::ShowAll]) else {
        return std::ptr::null_mut();
    };
    let Some(align) = ffi_enum_from_u32!(align, [flight_sdk::ViewportAlign::Bottom, flight_sdk::ViewportAlign::BottomLeft, flight_sdk::ViewportAlign::BottomRight, flight_sdk::ViewportAlign::Left, flight_sdk::ViewportAlign::Right, flight_sdk::ViewportAlign::Top, flight_sdk::ViewportAlign::TopLeft, flight_sdk::ViewportAlign::TopRight]) else {
        return std::ptr::null_mut();
    };
    let root = unsafe { ffi_node_handle(root) }.map(|node| node.node.clone());
    Box::into_raw(Box::new(flight_sdk::Scene2DFitContext { align, root, scale_mode }))
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_free_scene2_dfit_context(context: *mut flight_sdk::Scene2DFitContext) {
    if !context.is_null() {
        unsafe { drop(Box::from_raw(context)); }
    }
}
"#;
