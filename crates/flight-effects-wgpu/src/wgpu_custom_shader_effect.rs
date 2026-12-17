//! flight-compiler: target-native

// flight-lint: allow-file(conform-extra) Section E authorizes native WGSL fullscreen effects
// flight-lint: allow-file(contract-vocabulary) Native effect pipelines use wgpu resources and validation diagnostics

use std::num::NonZeroU64;
use std::sync::Arc;

use flight_effects::{CustomShaderEffect, CustomShaderUniformValue, Effect};
use flight_registry::{KindMap, with_kind_map_entry};
use flight_render_wgpu::{
    WgpuBindGroupRecord, WgpuCommandRecord, WgpuCustomShaderEffectSource,
    WgpuCustomShaderEffectUniformBinding, WgpuEffectContext, WgpuNativeDevice, WgpuRenderState,
    WgpuTextureRenderTarget, bind_wgpu_bitmap_texture, get_wgpu_render_state_native_device,
    get_wgpu_render_state_runtime, get_wgpu_render_state_runtime_mut, record_wgpu_command,
};

pub use flight_render_wgpu::WgpuCustomShaderEffectBindings;

use crate::types::WgpuEffectBlendMode;
use crate::wgpu_effect_blit_shader::BLIT_WGSL;
use crate::wgpu_effect_pass::{
    EFFECT_UNIFORM_SLOTS, EFFECT_UNIFORM_STRIDE, EFFECT_VERTEX_WGSL, acquire_effect_uniform_span,
    begin_effect_pass, draw_wgpu_effect_pass, get_effect_pass_state, get_wgpu_effect_pass_state,
    write_effect_uniform_bytes,
};
use crate::wgpu_effect_program_cache::get_wgpu_effect_pipeline;
use crate::wgpu_effect_registry::register_wgpu_effect;
use crate::wgpu_effect_runtime::{
    create_wgpu_effect_pipeline_layout, create_wgpu_effect_render_pipeline_with_fragment,
    create_wgpu_effect_shader_module, draw_wgpu_effect_fullscreen_quad,
    get_wgpu_effect_blend_state, get_wgpu_effect_runtime, set_wgpu_effect_pass_bind_group,
    set_wgpu_effect_pass_pipeline,
};

pub(crate) struct WgpuChainInputs {
    step_views: std::collections::HashMap<String, wgpu::TextureView>,
    retained: Vec<flight_entity::Ref<WgpuTextureRenderTarget>>,
}

#[derive(Clone)]
pub(crate) struct WgpuCustomShaderEffectPipeline {
    source: Arc<WgpuCustomShaderEffectSource>,
    pipeline: wgpu::RenderPipeline,
    texture_layout: wgpu::BindGroupLayout,
    // Group 0: the state's effect uniform ring, bound once at the uniform struct's size and moved
    // per draw by a dynamic offset, so a draw allocates no buffer or uniform bind group.
    uniform_bind_group: wgpu::BindGroup,
}

pub(crate) fn create_wgpu_chain_inputs(original: wgpu::TextureView) -> WgpuChainInputs {
    WgpuChainInputs {
        step_views: [(String::new(), original)].into(),
        retained: Vec::new(),
    }
}

/// Creates a binding descriptor. `uniform_byte_size` is the WGSL uniform struct's total size
/// including padding, or zero for a shader without uniforms.
pub fn create_wgpu_custom_shader_effect_bindings(
    uniform_byte_size: u32,
) -> WgpuCustomShaderEffectBindings {
    return WgpuCustomShaderEffectBindings {
        uniform_byte_size,
        ..WgpuCustomShaderEffectBindings::default()
    };
}

fn apply_custom_shader_effect_to_wgpu(
    state: &mut WgpuRenderState,
    source: &WgpuTextureRenderTarget,
    dest: &WgpuTextureRenderTarget,
    effect: &CustomShaderEffect,
) {
    if let Some(registered) = get_custom_shader_source(state, &effect.shader_key)
        && let Some(views) = get_custom_shader_views(state, effect, &registered.bindings)
        && let Ok(pipeline) = get_custom_shader_pipeline(
            state,
            &effect.shader_key,
            registered,
            dest.format,
            effect.blend_preset.as_deref().unwrap_or("replace"),
        )
    {
        draw_custom_shader_effect(state, source, dest, effect, &pipeline, &views);
        return;
    }
    let passthrough = get_wgpu_effect_pipeline(state, "custom.passthrough", BLIT_WGSL, None);
    draw_wgpu_effect_pass(
        state,
        source,
        Some(dest),
        &mut passthrough.write().unwrap(),
        &mut |_, _| {},
    );
}

fn compile_custom_shader_pipeline(
    native: &WgpuNativeDevice,
    uniform_ring: &wgpu::Buffer,
    source: Arc<WgpuCustomShaderEffectSource>,
    format: wgpu::TextureFormat,
    blend: &str,
) -> Result<WgpuCustomShaderEffectPipeline, String> {
    let scope = native
        .device
        .push_error_scope(wgpu::ErrorFilter::Validation);
    let size = NonZeroU64::new(u64::from(source.bindings.uniform_byte_size));
    let uniform_entry = size.map(|size| wgpu::BindGroupLayoutEntry {
        binding: 0,
        visibility: wgpu::ShaderStages::FRAGMENT,
        ty: wgpu::BindingType::Buffer {
            ty: wgpu::BufferBindingType::Uniform,
            has_dynamic_offset: true,
            min_binding_size: Some(size),
        },
        count: None,
    });
    let uniform_layout = native
        .device
        .create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: None,
            entries: uniform_entry.as_slice(),
        });
    let uniform_binding = size.map(|size| wgpu::BindGroupEntry {
        binding: 0,
        resource: wgpu::BindingResource::Buffer(wgpu::BufferBinding {
            buffer: uniform_ring,
            offset: 0,
            size: Some(size),
        }),
    });
    let uniform_bind_group = native.device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: None,
        layout: &uniform_layout,
        entries: uniform_binding.as_slice(),
    });
    let mut texture_entries = Vec::new();
    for index in 0..=source.bindings.bitmap_inputs.len() as u32 {
        texture_entries.push(wgpu::BindGroupLayoutEntry {
            binding: 2 * index,
            visibility: wgpu::ShaderStages::FRAGMENT,
            ty: wgpu::BindingType::Texture {
                sample_type: wgpu::TextureSampleType::Float { filterable: true },
                view_dimension: wgpu::TextureViewDimension::D2,
                multisampled: false,
            },
            count: None,
        });
        texture_entries.push(wgpu::BindGroupLayoutEntry {
            binding: 2 * index + 1,
            visibility: wgpu::ShaderStages::FRAGMENT,
            ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
            count: None,
        });
    }
    let texture_layout = native
        .device
        .create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: None,
            entries: &texture_entries,
        });
    let layout = create_wgpu_effect_pipeline_layout(native, &[&uniform_layout, &texture_layout]);
    let vertex = create_wgpu_effect_shader_module(native, EFFECT_VERTEX_WGSL);
    let fragment = create_wgpu_effect_shader_module(native, &source.fragment_source);
    let pipeline = create_wgpu_effect_render_pipeline_with_fragment(
        native,
        &layout,
        &vertex,
        &fragment,
        None,
        format,
        match blend {
            "premul" => get_wgpu_effect_blend_state(WgpuEffectBlendMode::Premul),
            "erase" => get_wgpu_effect_blend_state(WgpuEffectBlendMode::Erase),
            "add" => {
                let component = wgpu::BlendComponent {
                    src_factor: wgpu::BlendFactor::One,
                    dst_factor: wgpu::BlendFactor::One,
                    operation: wgpu::BlendOperation::Add,
                };
                wgpu::BlendState {
                    color: component,
                    alpha: component,
                }
            }
            _ => get_wgpu_effect_blend_state(WgpuEffectBlendMode::Replace),
        },
    );
    if let Some(error) = pollster::block_on(scope.pop()) {
        return Err(error.to_string());
    }
    return Ok(WgpuCustomShaderEffectPipeline {
        source,
        pipeline,
        texture_layout,
        uniform_bind_group,
    });
}

fn draw_custom_shader_effect(
    state: &mut WgpuRenderState,
    source: &WgpuTextureRenderTarget,
    dest: &WgpuTextureRenderTarget,
    effect: &CustomShaderEffect,
    pipeline: &WgpuCustomShaderEffectPipeline,
    extra_views: &[wgpu::TextureView],
) {
    let native = get_wgpu_render_state_native_device(state);
    let sampler = get_wgpu_effect_pass_state(state).sampler;
    let mut views = vec![source.view.clone()];
    views.extend_from_slice(extra_views);
    let samplers: Vec<_> = std::iter::once("")
        .chain(
            pipeline
                .source
                .bindings
                .bitmap_inputs
                .iter()
                .map(String::as_str),
        )
        .map(|name| {
            let filter = effect
                .input_filters
                .iter()
                .flatten()
                .find(|(key, _)| key == name);
            let address = effect
                .input_address_modes
                .iter()
                .flatten()
                .find(|(key, _)| key == name);
            if filter.is_none() && address.is_none() {
                return sampler.clone();
            }
            let filter = if filter.is_some_and(|(_, v)| v == "nearest") {
                wgpu::FilterMode::Nearest
            } else {
                wgpu::FilterMode::Linear
            };
            let wrap = match address.map(|(_, v)| v.as_str()) {
                Some("repeat") => flight_texture::TextureWrap::Repeat,
                Some("mirror-repeat") => flight_texture::TextureWrap::MirrorRepeat,
                _ => flight_texture::TextureWrap::ClampToEdge,
            };
            flight_render_wgpu::contract::get_wgpu_sampler(
                state, filter, filter, wrap, wrap, None, None,
            )
        })
        .collect();
    let mut texture_entries = Vec::with_capacity(views.len() * 2);
    for (index, view) in views.iter().enumerate() {
        texture_entries.push(wgpu::BindGroupEntry {
            binding: 2 * index as u32,
            resource: wgpu::BindingResource::TextureView(view),
        });
        texture_entries.push(wgpu::BindGroupEntry {
            binding: 2 * index as u32 + 1,
            resource: wgpu::BindingResource::Sampler(&samplers[index]),
        });
    }
    let textures = native.device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: None,
        layout: &pipeline.texture_layout,
        entries: &texture_entries,
    });
    record_wgpu_command(&native, || {
        WgpuCommandRecord::CreateBindGroup(WgpuBindGroupRecord {
            bind_group: textures.clone(),
            views,
        })
    });

    // Each draw takes its own span of the ring: queue writes land before the frame's passes run,
    // so successive draws sharing one span would all read the last draw's values.
    let uniforms = get_custom_shader_uniform_bytes(effect, &pipeline.source.bindings);
    let mut uniform_offsets = Vec::with_capacity(1);
    if !uniforms.is_empty() {
        let offset = acquire_effect_uniform_span(state, uniforms.len() as u32);
        write_effect_uniform_bytes(state, offset, &uniforms);
        uniform_offsets.push(offset);
    }

    let mut pass = begin_effect_pass(state, Some(dest), wgpu::LoadOp::Load);
    set_wgpu_effect_pass_pipeline(&native, &mut pass, &pipeline.pipeline);
    set_wgpu_effect_pass_bind_group(
        &native,
        &mut pass,
        0,
        &pipeline.uniform_bind_group,
        &uniform_offsets,
    );
    set_wgpu_effect_pass_bind_group(&native, &mut pass, 1, &textures, &[]);
    draw_wgpu_effect_fullscreen_quad(&native, pass);
}

fn get_custom_shader_pipeline(
    state: &mut WgpuRenderState,
    shader_key: &str,
    source: Arc<WgpuCustomShaderEffectSource>,
    format: wgpu::TextureFormat,
    blend: &str,
) -> Result<WgpuCustomShaderEffectPipeline, String> {
    let key = (shader_key.to_string(), format, blend.to_string());
    if let Some(cached) = get_wgpu_effect_runtime(state)
        .custom_shader_pipelines
        .get(&key)
        && Arc::ptr_eq(&cached.source, &source)
    {
        return Ok(cached.clone());
    }
    let native = get_wgpu_render_state_native_device(state);
    let uniform_ring = get_effect_pass_state(state).uniform_buffer.clone();
    let pipeline = compile_custom_shader_pipeline(&native, &uniform_ring, source, format, blend)?;
    get_wgpu_effect_runtime(state)
        .custom_shader_pipelines
        .insert(key, pipeline.clone());
    return Ok(pipeline);
}

fn get_custom_shader_source(
    state: &WgpuRenderState,
    shader_key: &str,
) -> Option<Arc<WgpuCustomShaderEffectSource>> {
    return get_wgpu_render_state_runtime(state)
        .registries
        .custom_effect_shaders
        .as_ref()?
        .entries
        .get(shader_key)
        .cloned();
}

fn get_custom_shader_uniform_bytes(
    effect: &CustomShaderEffect,
    bindings: &WgpuCustomShaderEffectBindings,
) -> Vec<u8> {
    let mut bytes = vec![0; bindings.uniform_byte_size as usize];
    if let Some(uniforms) = &effect.uniforms {
        for binding in &bindings.uniforms {
            let values = match uniforms.get(&binding.name) {
                Some(CustomShaderUniformValue::Number(value)) => std::slice::from_ref(value),
                Some(CustomShaderUniformValue::NumberList(values)) => values.as_slice(),
                None => continue,
            };
            for (index, value) in values.iter().take(binding.value_count as usize).enumerate() {
                let offset = binding.byte_offset as usize + index * binding.byte_stride as usize;
                bytes[offset..offset + 4].copy_from_slice(&value.to_le_bytes());
            }
        }
    }
    return bytes;
}

fn get_custom_shader_views(
    state: &mut WgpuRenderState,
    effect: &CustomShaderEffect,
    bindings: &WgpuCustomShaderEffectBindings,
) -> Option<Vec<wgpu::TextureView>> {
    bindings
        .bitmap_inputs
        .iter()
        .map(|name| {
            if let Some((_, step)) = effect
                .chain_inputs
                .iter()
                .flatten()
                .find(|(key, _)| key == name)
            {
                return get_wgpu_effect_runtime(state)
                    .bound_steps
                    .get(step)
                    .cloned();
            }
            let (_, bitmap) = effect
                .bitmap_inputs
                .iter()
                .flatten()
                .find(|(key, _)| key == name)?;
            let texture =
                bind_wgpu_bitmap_texture(state, &bitmap.read().unwrap(), None, None, None);
            Some(texture.read().unwrap().view.clone())
        })
        .collect()
}

fn is_wgpu_custom_shader_effect_resolvable(
    state: &mut WgpuRenderState,
    effect: &dyn Effect,
) -> bool {
    let Some(effect) = effect.as_any().downcast_ref::<CustomShaderEffect>() else {
        return false;
    };
    return get_custom_shader_source(state, &effect.shader_key).is_some_and(|source| {
        source.bindings.bitmap_inputs.iter().all(|name| {
            effect
                .bitmap_inputs
                .iter()
                .flatten()
                .any(|(key, _)| key == name)
                || effect
                    .chain_inputs
                    .iter()
                    .flatten()
                    .any(|(key, _)| key == name)
        })
    });
}

/// Installs the fullscreen runner for `CustomShaderEffect` on this render state.
pub fn register_wgpu_custom_shader_effect(state: &mut WgpuRenderState) {
    register_wgpu_effect(
        state,
        "CustomShaderEffect",
        wgpu_custom_shader_effect_runner,
        Some(is_wgpu_custom_shader_effect_resolvable),
    );
}

/// Registers WGSL for `shader_key`. The source declares one fragment entry point, with color at
/// location 0 and optional top-left UV at location 0. The input texture and its filtering sampler
/// use group 1 bindings 0 and 1. The named bitmaps use successive pairs starting at binding 2.
/// The optional numeric uniform buffer uses group 0 binding 0 and holds at most 128 KiB, the
/// effect uniform ring each draw takes its own span of. Uniforms left unset read as zero.
/// A shader key or required bitmap that cannot resolve copies the input through unchanged.
/// A validation error leaves an earlier registration under the same key intact.
pub fn register_wgpu_custom_shader_source(
    state: &mut WgpuRenderState,
    shader_key: &str,
    fragment_source: &str,
    bindings: &WgpuCustomShaderEffectBindings,
) -> Result<(), String> {
    let native = get_wgpu_render_state_native_device(state);
    validate_custom_shader_bindings(bindings, &native.device.limits())?;
    let source = Arc::new(WgpuCustomShaderEffectSource {
        bindings: bindings.clone(),
        fragment_source: fragment_source.into(),
    });
    let format = state.format;
    let uniform_ring = get_effect_pass_state(state).uniform_buffer.clone();
    let pipeline = compile_custom_shader_pipeline(
        &native,
        &uniform_ring,
        Arc::clone(&source),
        format,
        "replace",
    )?;
    let registries = &mut get_wgpu_render_state_runtime_mut(state).registries;
    let sources = registries.custom_effect_shaders.get_or_insert_with(|| {
        Arc::new(KindMap {
            entries: Default::default(),
            key_order: Vec::new(),
        })
    });
    *sources = Arc::new(with_kind_map_entry(sources, shader_key.to_string(), source));
    let pipelines = &mut get_wgpu_effect_runtime(state).custom_shader_pipelines;
    pipelines.retain(|(key, _, _), _| key != shader_key);
    pipelines.insert((shader_key.to_string(), format, "replace".into()), pipeline);
    return Ok(());
}
pub(crate) fn release_wgpu_chain_inputs(
    chain: WgpuChainInputs,
    pool: &mut flight_render_wgpu::WgpuRenderTargetPool,
) {
    for target in chain.retained {
        flight_render_wgpu::release_wgpu_texture_render_target(pool, target);
    }
}

/// Adds a named bitmap to the next texture and sampler binding pair, starting at 2 and 3.
/// Repeating a name preserves its binding pair.
pub fn set_wgpu_custom_shader_effect_bitmap_binding(
    out: &mut WgpuCustomShaderEffectBindings,
    name: &str,
) {
    if !out.bitmap_inputs.iter().any(|input| input == name) {
        out.bitmap_inputs.push(name.to_string());
    }
}

/// Maps a named `f32` value or list into the uniform buffer. Use a byte stride of 4 for contiguous
/// scalars or vector components. For a WGSL array, use its declared element stride. Lists longer
/// than `value_count` are truncated and missing components stay zero.
pub fn set_wgpu_custom_shader_effect_uniform_binding(
    out: &mut WgpuCustomShaderEffectBindings,
    name: &str,
    byte_offset: u32,
    value_count: u32,
    byte_stride: u32,
) {
    let binding = WgpuCustomShaderEffectUniformBinding {
        byte_offset,
        byte_stride,
        name: name.to_string(),
        value_count,
    };
    if let Some(existing) = out.uniforms.iter_mut().find(|uniform| uniform.name == name) {
        *existing = binding;
    } else {
        out.uniforms.push(binding);
    }
}

fn validate_custom_shader_bindings(
    bindings: &WgpuCustomShaderEffectBindings,
    limits: &wgpu::Limits,
) -> Result<(), String> {
    let texture_count = bindings.bitmap_inputs.len() + 1;
    if texture_count > limits.max_sampled_textures_per_shader_stage as usize
        || texture_count > limits.max_samplers_per_shader_stage as usize
        || texture_count * 2 > limits.max_bindings_per_bind_group as usize
    {
        return Err("custom shader uses too many bitmap bindings".to_string());
    }
    let size = bindings.uniform_byte_size as usize;
    let ring_capacity = (EFFECT_UNIFORM_SLOTS * EFFECT_UNIFORM_STRIDE) as usize;
    if size > limits.max_uniform_buffer_binding_size as usize
        || size > ring_capacity
        || !size.is_multiple_of(4)
    {
        return Err("invalid custom shader uniform buffer size".to_string());
    }
    let mut occupied = vec![false; size / 4];
    for binding in &bindings.uniforms {
        let end = binding
            .value_count
            .checked_sub(1)
            .and_then(|last| last.checked_mul(binding.byte_stride))
            .and_then(|last| last.checked_add(binding.byte_offset))
            .and_then(|last| last.checked_add(4));
        if binding.byte_stride < 4
            || binding.byte_stride % 4 != 0
            || binding.byte_offset % 4 != 0
            || end.is_none_or(|end| end as usize > size)
        {
            return Err(format!(
                "invalid custom shader uniform binding for {}",
                binding.name
            ));
        }
        for index in 0..binding.value_count {
            let word = ((binding.byte_offset + index * binding.byte_stride) / 4) as usize;
            if std::mem::replace(&mut occupied[word], true) {
                return Err(format!(
                    "overlapping custom shader uniform binding for {}",
                    binding.name
                ));
            }
        }
    }
    return Ok(());
}

fn wgpu_custom_shader_effect_runner(ctx: &mut WgpuEffectContext<'_>, effect: &dyn Effect) {
    let Some(effect) = effect.as_any().downcast_ref::<CustomShaderEffect>() else {
        return;
    };
    apply_custom_shader_effect_to_wgpu(
        ctx.state,
        &ctx.source.read().unwrap(),
        &ctx.dest.read().unwrap(),
        effect,
    );
}

impl WgpuChainInputs {
    // flight-lint: allow(f64) target descriptors widen physical dimensions to logical coordinates
    pub(crate) fn run(
        &mut self,
        ctx: &mut WgpuEffectContext<'_>,
        effect: &dyn Effect,
        runner: flight_render_wgpu::WgpuEffectRunner,
    ) {
        if effect.as_any().is::<CustomShaderEffect>() {
            std::mem::swap(
                &mut get_wgpu_effect_runtime(ctx.state).bound_steps,
                &mut self.step_views,
            );
            let result =
                std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| runner(ctx, effect)));
            std::mem::swap(
                &mut get_wgpu_effect_runtime(ctx.state).bound_steps,
                &mut self.step_views,
            );
            result.unwrap_or_else(|error| std::panic::resume_unwind(error));
        } else {
            runner(ctx, effect);
        }
        if let Some(name) = &effect.effect_fields().step_name {
            let dest = ctx.dest.read().unwrap();
            let target = flight_render_wgpu::acquire_wgpu_texture_render_target(
                ctx.state,
                ctx.pool,
                &flight_render_wgpu::WgpuTextureRenderTargetDescriptor {
                    width: f64::from(dest.width),
                    height: f64::from(dest.height),
                    format: Some(dest.format),
                    color_space: Some(dest.color_space),
                    sample_count: None,
                },
            );
            let pass = get_wgpu_effect_pipeline(
                ctx.state,
                "custom.snapshot",
                BLIT_WGSL,
                Some(WgpuEffectBlendMode::Replace),
            );
            draw_wgpu_effect_pass(
                ctx.state,
                &dest,
                Some(&target.read().unwrap()),
                &mut pass.write().unwrap(),
                &mut |_, _| {},
            );
            self.step_views
                .insert(name.clone(), target.read().unwrap().view.clone());
            self.retained.push(target);
        }
    }
}
