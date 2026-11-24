//! flight-compiler: rust-only

use std::sync::Arc;

use flight_camera::Camera2D;
use flight_entity::{EntityRuntimeSlot, Ref};
use flight_geometry::{Rectangle, Vector2};
use flight_node::NodeRef;
use flight_scene2d::Scene2D;
use flight_selection::SelectionState;
use flight_signals::Signal;

/// The edge or center line used to align a set of bounds (TS `GizmoAlignment`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u32)]
pub enum GizmoAlignment {
    Bottom,
    HorizontalCenter,
    Left,
    Right,
    Top,
    VerticalCenter,
}

// flight-lint: allow(conform-extra) D9e: exact Rust string table for the TS GizmoAlignment union
pub fn get_gizmo_alignment_string(value: GizmoAlignment) -> &'static str {
    return match value {
        GizmoAlignment::Bottom => "bottom",
        GizmoAlignment::HorizontalCenter => "horizontal-center",
        GizmoAlignment::Left => "left",
        GizmoAlignment::Right => "right",
        GizmoAlignment::Top => "top",
        GizmoAlignment::VerticalCenter => "vertical-center",
    };
}

// flight-lint: allow(conform-extra) D9e: exact Rust parser for the TS GizmoAlignment union
pub fn parse_gizmo_alignment(value: &str) -> Option<GizmoAlignment> {
    return match value {
        "bottom" => Some(GizmoAlignment::Bottom),
        "horizontal-center" => Some(GizmoAlignment::HorizontalCenter),
        "left" => Some(GizmoAlignment::Left),
        "right" => Some(GizmoAlignment::Right),
        "top" => Some(GizmoAlignment::Top),
        "vertical-center" => Some(GizmoAlignment::VerticalCenter),
        _ => None,
    };
}

/// The closest vertical and horizontal smart guides for one moving bounds rectangle.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct GizmoSmartGuideResult {
    pub delta_x: f64,
    pub delta_y: f64,
    pub guide_x: Option<f64>,
    pub guide_y: Option<f64>,
}

/// Projects graph features required by the 2D gizmo without narrowing selection identity to one
/// concrete node kind (TS `GizmoNode2DFeatures`).
// flight-lint: allow(contract-vocabulary) The source contract is an open callback adapter over hierarchy node identity
#[derive(Clone)]
pub struct GizmoNode2DFeatures {
    pub get_world_bounds_rectangle: Arc<dyn Fn(&mut Rectangle, &NodeRef) -> bool + Send + Sync>,
    pub get_world_origin: Arc<dyn Fn(&mut Vector2, &NodeRef) + Send + Sync>,
    pub get_world_rotation: Arc<dyn Fn(&NodeRef) -> f64 + Send + Sync>,
}

/// Semantic identity of one interactive gizmo handle (TS `GizmoHandleKind`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u32)]
pub enum GizmoHandleKind {
    Rotate,
    ScaleX,
    ScaleXy,
    ScaleY,
    TranslateX,
    TranslateXy,
    TranslateY,
}

// flight-lint: allow(conform-extra) D9e: exact Rust string table for the TS GizmoHandleKind union
pub fn get_gizmo_handle_kind_string(value: GizmoHandleKind) -> &'static str {
    return match value {
        GizmoHandleKind::Rotate => "rotate",
        GizmoHandleKind::ScaleX => "scale-x",
        GizmoHandleKind::ScaleXy => "scale-xy",
        GizmoHandleKind::ScaleY => "scale-y",
        GizmoHandleKind::TranslateX => "translate-x",
        GizmoHandleKind::TranslateXy => "translate-xy",
        GizmoHandleKind::TranslateY => "translate-y",
    };
}

// flight-lint: allow(conform-extra) D9e: exact Rust parser for the TS GizmoHandleKind union
pub fn parse_gizmo_handle_kind(value: &str) -> Option<GizmoHandleKind> {
    return match value {
        "rotate" => Some(GizmoHandleKind::Rotate),
        "scale-x" => Some(GizmoHandleKind::ScaleX),
        "scale-xy" => Some(GizmoHandleKind::ScaleXy),
        "scale-y" => Some(GizmoHandleKind::ScaleY),
        "translate-x" => Some(GizmoHandleKind::TranslateX),
        "translate-xy" => Some(GizmoHandleKind::TranslateXy),
        "translate-y" => Some(GizmoHandleKind::TranslateY),
        _ => None,
    };
}

/// Active gizmo tool, including the outline-only disabled state (TS `GizmoMode`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u32)]
pub enum GizmoMode {
    None,
    Rotate,
    Scale,
    Translate,
}

// flight-lint: allow(conform-extra) D9e: exact Rust string table for the TS GizmoMode union
pub fn get_gizmo_mode_string(value: GizmoMode) -> &'static str {
    return match value {
        GizmoMode::None => "none",
        GizmoMode::Rotate => "rotate",
        GizmoMode::Scale => "scale",
        GizmoMode::Translate => "translate",
    };
}

// flight-lint: allow(conform-extra) D9e: exact Rust parser for the TS GizmoMode union
pub fn parse_gizmo_mode(value: &str) -> Option<GizmoMode> {
    return match value {
        "none" => Some(GizmoMode::None),
        "rotate" => Some(GizmoMode::Rotate),
        "scale" => Some(GizmoMode::Scale),
        "translate" => Some(GizmoMode::Translate),
        _ => None,
    };
}

/// Pivot source used by rotate and scale modes (TS `GizmoPivot`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u32)]
pub enum GizmoPivot {
    Center,
    Custom,
    Origin,
}

// flight-lint: allow(conform-extra) D9e: exact Rust string table for the TS GizmoPivot union
pub fn get_gizmo_pivot_string(value: GizmoPivot) -> &'static str {
    return match value {
        GizmoPivot::Center => "center",
        GizmoPivot::Custom => "custom",
        GizmoPivot::Origin => "origin",
    };
}

// flight-lint: allow(conform-extra) D9e: exact Rust parser for the TS GizmoPivot union
pub fn parse_gizmo_pivot(value: &str) -> Option<GizmoPivot> {
    return match value {
        "center" => Some(GizmoPivot::Center),
        "custom" => Some(GizmoPivot::Custom),
        "origin" => Some(GizmoPivot::Origin),
        _ => None,
    };
}

/// Coordinate system used for axis-constrained handles (TS `GizmoSpace`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u32)]
pub enum GizmoSpace {
    Local,
    World,
}

/// A transform-producing mode; unlike `GizmoMode`, this cannot be disabled.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u32)]
pub enum GizmoTransformMode {
    Rotate,
    Scale,
    Translate,
}

// flight-lint: allow(conform-extra) D9e: exact Rust string table for the TS GizmoTransformMode union
pub fn get_gizmo_transform_mode_string(value: GizmoTransformMode) -> &'static str {
    return match value {
        GizmoTransformMode::Rotate => "rotate",
        GizmoTransformMode::Scale => "scale",
        GizmoTransformMode::Translate => "translate",
    };
}

// flight-lint: allow(conform-extra) D9e: exact Rust parser for the TS GizmoTransformMode union
pub fn parse_gizmo_transform_mode(value: &str) -> Option<GizmoTransformMode> {
    return match value {
        "rotate" => Some(GizmoTransformMode::Rotate),
        "scale" => Some(GizmoTransformMode::Scale),
        "translate" => Some(GizmoTransformMode::Translate),
        _ => None,
    };
}

/// Live dependencies and viewport dimensions used to create a gizmo controller (TS
/// `GizmoCreateOptions`).
// flight-lint: allow(contract-vocabulary) The source options retain live entity and open callback identities
#[derive(Clone)]
pub struct GizmoCreateOptions {
    pub camera: Ref<Camera2D>,
    pub features: GizmoNode2DFeatures,
    pub overlay_scene: Ref<Scene2D>,
    pub selection: Ref<SelectionState>,
    pub viewport_height: f64,
    pub viewport_width: f64,
}

/// Transform command signals emitted by the gizmo controller (TS `GizmoSignals`).
#[derive(Clone)]
pub struct GizmoSignals {
    pub on_rotate: Signal<f64>,
    pub on_scale: Signal<(f64, f64)>,
    pub on_transform_begin: Signal<()>,
    pub on_transform_end: Signal<()>,
    pub on_translate: Signal<(f64, f64)>,
}

/// Opaque gizmo controller state. Configure it through setters and call `update_gizmo` while
/// selection or camera data changes (TS `GizmoState`).
pub struct GizmoState {
    runtime: EntityRuntimeSlot,
    pub(crate) state: Option<Ref<crate::gizmo_state::GizmoRuntime>>,
}

// flight-lint: allow(conform-extra) D9e: exact Rust string table for the TS GizmoSpace union
pub fn get_gizmo_space_string(value: GizmoSpace) -> &'static str {
    return match value {
        GizmoSpace::Local => "local",
        GizmoSpace::World => "world",
    };
}

// flight-lint: allow(conform-extra) D9e: exact Rust parser for the TS GizmoSpace union
pub fn parse_gizmo_space(value: &str) -> Option<GizmoSpace> {
    return match value {
        "local" => Some(GizmoSpace::Local),
        "world" => Some(GizmoSpace::World),
        _ => None,
    };
}

impl Default for GizmoState {
    fn default() -> Self {
        return GizmoState {
            runtime: EntityRuntimeSlot::default(),
            state: None,
        };
    }
}

flight_entity::impl_entity!(GizmoState);
