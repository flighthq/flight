//! flight-compiler: target-native

use std::sync::Arc;

use flight_materials::{
    BLEND_MODE_ADD, BLEND_MODE_DARKEN, BLEND_MODE_LIGHTEN, BLEND_MODE_MULTIPLY, BLEND_MODE_NORMAL,
    BLEND_MODE_SCREEN, BlendMode,
};
use flight_registry::{KindMap, with_kind_map_entry};

use crate::WgpuRenderState;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(u32)]
pub enum WgpuBlendFactor {
    Zero,
    One,
    Constant,
    Dst,
    DstAlpha,
    OneMinusConstant,
    OneMinusDst,
    OneMinusDstAlpha,
    OneMinusSrc,
    OneMinusSrcAlpha,
    OneMinusSrc1,
    OneMinusSrc1Alpha,
    Src,
    SrcAlpha,
    SrcAlphaSaturated,
    Src1,
    Src1Alpha,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(u32)]
pub enum WgpuBlendOperation {
    Add,
    Max,
    Min,
    ReverseSubtract,
    Subtract,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct WgpuBlendComponentRealization {
    pub dst_factor: WgpuBlendFactor,
    pub operation: WgpuBlendOperation,
    pub src_factor: WgpuBlendFactor,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct WgpuBlendRealization {
    pub alpha: WgpuBlendComponentRealization,
    pub color: WgpuBlendComponentRealization,
}

pub fn create_wgpu_blend_component_realization(
    src_factor: WgpuBlendFactor,
    dst_factor: WgpuBlendFactor,
    operation: WgpuBlendOperation,
) -> WgpuBlendComponentRealization {
    return WgpuBlendComponentRealization {
        dst_factor,
        operation,
        src_factor,
    };
}

pub fn create_wgpu_blend_realization(
    color_src_factor: WgpuBlendFactor,
    color_dst_factor: WgpuBlendFactor,
    color_operation: WgpuBlendOperation,
    alpha_src_factor: WgpuBlendFactor,
    alpha_dst_factor: WgpuBlendFactor,
    alpha_operation: WgpuBlendOperation,
) -> WgpuBlendRealization {
    return WgpuBlendRealization {
        alpha: create_wgpu_blend_component_realization(
            alpha_src_factor,
            alpha_dst_factor,
            alpha_operation,
        ),
        color: create_wgpu_blend_component_realization(
            color_src_factor,
            color_dst_factor,
            color_operation,
        ),
    };
}

use WgpuBlendFactor::{Dst, One, OneMinusSrc, OneMinusSrcAlpha};
use WgpuBlendOperation::{Add, Max, Min, ReverseSubtract};

const fn shared_blend(
    src_factor: WgpuBlendFactor,
    dst_factor: WgpuBlendFactor,
    operation: WgpuBlendOperation,
) -> WgpuBlendRealization {
    let component = WgpuBlendComponentRealization {
        src_factor,
        dst_factor,
        operation,
    };
    return WgpuBlendRealization {
        alpha: component,
        color: component,
    };
}

const NORMAL_BLEND: WgpuBlendRealization = shared_blend(One, OneMinusSrcAlpha, Add);
const DEFAULT_BLENDS: [(&str, WgpuBlendRealization); 7] = [
    (BLEND_MODE_ADD, shared_blend(One, One, Add)),
    (BLEND_MODE_DARKEN, shared_blend(One, One, Min)),
    (BLEND_MODE_LIGHTEN, shared_blend(One, One, Max)),
    (
        BLEND_MODE_MULTIPLY,
        shared_blend(Dst, OneMinusSrcAlpha, Add),
    ),
    (BLEND_MODE_NORMAL, NORMAL_BLEND),
    (BLEND_MODE_SCREEN, shared_blend(One, OneMinusSrc, Add)),
    ("Subtract", shared_blend(One, One, ReverseSubtract)),
];

pub fn standard_wgpu_blend_realizations() -> KindMap<WgpuBlendRealization> {
    return KindMap {
        entries: DEFAULT_BLENDS
            .into_iter()
            .map(|(mode, value)| (mode.to_string(), value))
            .collect(),
        key_order: DEFAULT_BLENDS
            .into_iter()
            .map(|(mode, _)| mode.to_string())
            .collect(),
    };
}

pub fn register_default_wgpu_blend_modes(state: &mut WgpuRenderState) {
    for (mode, realization) in DEFAULT_BLENDS {
        register_wgpu_blend_mode(state, mode.to_string(), realization);
    }
}

pub fn register_wgpu_blend_mode(
    state: &mut WgpuRenderState,
    mode: BlendMode,
    realization: WgpuBlendRealization,
) {
    let table = state
        .runtime
        .registries
        .blend_realizations
        .get_or_insert_with(|| {
            Arc::new(KindMap {
                entries: Default::default(),
                key_order: Vec::new(),
            })
        });
    *table = Arc::new(with_kind_map_entry(table, mode, realization));
}

pub fn is_wgpu_blend_mode_supported(state: &WgpuRenderState, mode: &str) -> bool {
    return state
        .runtime
        .registries
        .blend_realizations
        .as_ref()
        .is_some_and(|table| table.entries.contains_key(mode));
}

pub fn explain_wgpu_blend_mode(state: &WgpuRenderState, mode: &str) -> Option<String> {
    return (!is_wgpu_blend_mode_supported(state, mode))
        .then(|| format!("WGPU blend mode \"{mode}\" is unregistered; using normal blending"));
}

pub fn resolve_wgpu_blend_realization(
    state: &WgpuRenderState,
    mode: Option<&BlendMode>,
) -> WgpuBlendRealization {
    return mode
        .and_then(|mode| {
            state
                .runtime
                .registries
                .blend_realizations
                .as_ref()?
                .entries
                .get(mode)
        })
        .copied()
        .unwrap_or(NORMAL_BLEND);
}

pub fn get_wgpu_blend_realization_key(realization: &WgpuBlendRealization) -> String {
    return format!("{realization:?}");
}

pub fn get_default_wgpu_blend_realization(mode: Option<&BlendMode>) -> WgpuBlendRealization {
    return mode
        .and_then(|mode| {
            DEFAULT_BLENDS
                .iter()
                .find(|(name, _)| *name == mode.as_str())
        })
        .map_or(NORMAL_BLEND, |(_, blend)| *blend);
}

// flight-lint: allow(conform-extra) the TS realization is structurally assignable to the WebGPU descriptor.
pub fn to_wgpu_blend_state(realization: &WgpuBlendRealization) -> wgpu::BlendState {
    return wgpu::BlendState {
        alpha: to_wgpu_blend_component(realization.alpha),
        color: to_wgpu_blend_component(realization.color),
    };
}

fn to_wgpu_blend_component(component: WgpuBlendComponentRealization) -> wgpu::BlendComponent {
    return wgpu::BlendComponent {
        dst_factor: to_wgpu_blend_factor(component.dst_factor),
        operation: match component.operation {
            WgpuBlendOperation::Add => wgpu::BlendOperation::Add,
            WgpuBlendOperation::Max => wgpu::BlendOperation::Max,
            WgpuBlendOperation::Min => wgpu::BlendOperation::Min,
            WgpuBlendOperation::ReverseSubtract => wgpu::BlendOperation::ReverseSubtract,
            WgpuBlendOperation::Subtract => wgpu::BlendOperation::Subtract,
        },
        src_factor: to_wgpu_blend_factor(component.src_factor),
    };
}

fn to_wgpu_blend_factor(factor: WgpuBlendFactor) -> wgpu::BlendFactor {
    return match factor {
        WgpuBlendFactor::Constant => wgpu::BlendFactor::Constant,
        WgpuBlendFactor::Dst => wgpu::BlendFactor::Dst,
        WgpuBlendFactor::DstAlpha => wgpu::BlendFactor::DstAlpha,
        WgpuBlendFactor::One => wgpu::BlendFactor::One,
        WgpuBlendFactor::OneMinusConstant => wgpu::BlendFactor::OneMinusConstant,
        WgpuBlendFactor::OneMinusDst => wgpu::BlendFactor::OneMinusDst,
        WgpuBlendFactor::OneMinusDstAlpha => wgpu::BlendFactor::OneMinusDstAlpha,
        WgpuBlendFactor::OneMinusSrc => wgpu::BlendFactor::OneMinusSrc,
        WgpuBlendFactor::OneMinusSrcAlpha => wgpu::BlendFactor::OneMinusSrcAlpha,
        WgpuBlendFactor::OneMinusSrc1 => wgpu::BlendFactor::OneMinusSrc1,
        WgpuBlendFactor::OneMinusSrc1Alpha => wgpu::BlendFactor::OneMinusSrc1Alpha,
        WgpuBlendFactor::Src => wgpu::BlendFactor::Src,
        WgpuBlendFactor::SrcAlpha => wgpu::BlendFactor::SrcAlpha,
        WgpuBlendFactor::SrcAlphaSaturated => wgpu::BlendFactor::SrcAlphaSaturated,
        WgpuBlendFactor::Src1 => wgpu::BlendFactor::Src1,
        WgpuBlendFactor::Src1Alpha => wgpu::BlendFactor::Src1Alpha,
        WgpuBlendFactor::Zero => wgpu::BlendFactor::Zero,
    };
}
