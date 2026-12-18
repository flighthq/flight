//! flight-compiler: target-native

// flight-lint: allow-file(contract-vocabulary) D17 a recorder holds caller GL objects by reference between the calls of a caller that cannot hold a custom draw's borrow

//! A detached recording of custom draw commands for callers that cannot hold a custom draw's
//! borrow between calls, such as C. A recorder is created from an open custom draw, which fixes
//! the pass, limits and target extent its commands are checked against; each command is checked
//! as it is recorded, exactly as the immediate command checks it, and the recording is replayed
//! into a later custom draw on the same pass. Replay runs every command through the immediate
//! command again, so buffer contents written after recording are checked as they are at replay.

use std::rc::Rc;

use crate::gl_custom_draw_resources::{
    find_refused_gl_custom_draw, find_refused_gl_custom_indexed_draw,
    record_gl_custom_uniform_buffer,
};
use crate::{
    GlCustomBuffer, GlCustomDraw, GlCustomDrawBindings, GlCustomDrawLimits, GlCustomDrawRange,
    GlCustomIndexFormat, GlCustomIndexedDrawRange, GlCustomRenderPipeline, GlCustomSampler,
    GlCustomTextureView, GlRenderPass, can_bind_gl_custom_index_buffer, can_bind_gl_custom_texture,
    can_bind_gl_custom_uniform_buffer, can_bind_gl_custom_vertex_buffer, can_draw_gl_custom,
    can_draw_gl_custom_indexed, can_set_gl_custom_blend_constant, can_set_gl_custom_pipeline,
    can_set_gl_custom_scissor_rect, can_set_gl_custom_stencil_reference,
    can_set_gl_custom_viewport, draw_gl_custom, draw_gl_custom_batch, draw_gl_custom_indexed,
    draw_gl_custom_indexed_batch, get_gl_current_render_pass, get_gl_custom_draw_limits,
    get_gl_custom_draw_render_state, set_gl_custom_draw_blend_constant,
    set_gl_custom_draw_index_buffer, set_gl_custom_draw_pipeline, set_gl_custom_draw_scissor_rect,
    set_gl_custom_draw_stencil_reference, set_gl_custom_draw_texture,
    set_gl_custom_draw_uniform_buffer, set_gl_custom_draw_vertex_buffer,
    set_gl_custom_draw_viewport,
};

/// Custom draw commands recorded for one pass, checked as they were recorded.
pub struct GlCustomDrawRecorder {
    bindings: GlCustomDrawBindings,
    commands: Vec<GlCustomDrawCommand>,
    limits: GlCustomDrawLimits,
    pass: Option<(GlRenderPass, u64)>,
}

enum GlCustomDrawCommand {
    BlendConstant(f32, f32, f32, f32),
    Draw(u32, u32, u32, u32),
    DrawBatch(Vec<GlCustomDrawRange>, Vec<u32>),
    DrawIndexed(u32, u32, u32, i32, u32),
    DrawIndexedBatch(Vec<GlCustomIndexedDrawRange>, Vec<u32>),
    IndexBuffer(GlCustomBuffer, GlCustomIndexFormat, u64),
    Pipeline(GlCustomRenderPipeline),
    ScissorRect(u32, u32, u32, u32),
    StencilReference(u32),
    Texture(u32, GlCustomTextureView, GlCustomSampler),
    UniformBuffer(u32, GlCustomBuffer, u64, u64),
    VertexBuffer(u32, GlCustomBuffer, u64),
    Viewport(f32, f32, f32, f32, f32, f32),
}

/// Creates an empty recorder for the pass `draw` is open on, checking later commands against its
/// context's limits and its target's extent.
// flight-lint: allow(conform-extra) the C bridge keeps a detached recorder because C cannot hold the draw's borrow between calls
pub fn create_gl_custom_draw_recorder(draw: &GlCustomDraw<'_>) -> GlCustomDrawRecorder {
    return GlCustomDrawRecorder {
        bindings: GlCustomDrawBindings::default(),
        commands: Vec::new(),
        limits: get_gl_custom_draw_limits(draw),
        pass: get_gl_current_render_pass(get_gl_custom_draw_render_state(draw)).map(|pass| {
            let serial = pass.0.borrow().serial;
            (pass, serial)
        }),
    };
}

/// Records a non-indexed draw and returns true when [`crate::draw_gl_custom`] would accept it
/// against the commands recorded so far; otherwise records nothing and returns false.
// flight-lint: allow(conform-extra) the detached form of draw_gl_custom the C bridge records through
pub fn draw_gl_custom_draw_recorder(
    recorder: &mut GlCustomDrawRecorder,
    vertex_count: u32,
    instance_count: u32,
    first_vertex: u32,
    first_instance: u32,
) -> bool {
    if !can_draw_gl_custom(
        &recorder.bindings,
        vertex_count,
        instance_count,
        first_vertex,
        first_instance,
    ) {
        return false;
    }
    recorder.commands.push(GlCustomDrawCommand::Draw(
        vertex_count,
        instance_count,
        first_vertex,
        first_instance,
    ));
    return true;
}

/// Records a batch of non-indexed draws and returns true when [`crate::draw_gl_custom_batch`]
/// would accept it against the commands recorded so far; otherwise records nothing and returns
/// false. Replay checks the batch again.
// flight-lint: allow(conform-extra) the detached form of draw_gl_custom_batch the C bridge records through
// flight-lint: allow(conform-array) D17 borrowed slices are the native zero-copy analogue of the C range and offset arrays
pub fn draw_gl_custom_draw_recorder_batch(
    recorder: &mut GlCustomDrawRecorder,
    ranges: &[GlCustomDrawRange],
    dynamic_offsets: &[u32],
) -> bool {
    if find_refused_gl_custom_draw(
        &recorder.bindings,
        &recorder.limits,
        ranges,
        dynamic_offsets,
    )
    .is_some()
    {
        return false;
    }
    recorder.commands.push(GlCustomDrawCommand::DrawBatch(
        ranges.to_vec(),
        dynamic_offsets.to_vec(),
    ));
    return true;
}

/// Records an indexed draw and returns true when [`crate::draw_gl_custom_indexed`] would accept
/// it against the commands recorded so far and the index buffer's current contents; otherwise
/// records nothing and returns false.
// flight-lint: allow(conform-extra) the detached form of draw_gl_custom_indexed the C bridge records through
pub fn draw_gl_custom_draw_recorder_indexed(
    recorder: &mut GlCustomDrawRecorder,
    index_count: u32,
    instance_count: u32,
    first_index: u32,
    base_vertex: i32,
    first_instance: u32,
) -> bool {
    if !can_draw_gl_custom_indexed(
        &recorder.bindings,
        index_count,
        instance_count,
        first_index,
        base_vertex,
        first_instance,
    ) {
        return false;
    }
    recorder.commands.push(GlCustomDrawCommand::DrawIndexed(
        index_count,
        instance_count,
        first_index,
        base_vertex,
        first_instance,
    ));
    return true;
}

/// Records a batch of indexed draws and returns true when
/// [`crate::draw_gl_custom_indexed_batch`] would accept it against the commands recorded so far and
/// the index buffer's current contents; otherwise records nothing and returns false. Replay checks
/// the batch again.
// flight-lint: allow(conform-extra) the detached form of draw_gl_custom_indexed_batch the C bridge records through
// flight-lint: allow(conform-array) D17 borrowed slices are the native zero-copy analogue of the C range and offset arrays
pub fn draw_gl_custom_draw_recorder_indexed_batch(
    recorder: &mut GlCustomDrawRecorder,
    ranges: &[GlCustomIndexedDrawRange],
    dynamic_offsets: &[u32],
) -> bool {
    if find_refused_gl_custom_indexed_draw(
        &recorder.bindings,
        &recorder.limits,
        ranges,
        dynamic_offsets,
    )
    .is_some()
    {
        return false;
    }
    recorder
        .commands
        .push(GlCustomDrawCommand::DrawIndexedBatch(
            ranges.to_vec(),
            dynamic_offsets.to_vec(),
        ));
    return true;
}

/// Replays the recording into `draw` in order and empties it. `draw` must be open on the pass
/// the recorder was created for; otherwise nothing is replayed. Returns whether every command was
/// replayed; one the immediate command now refuses, such as an indexed draw whose index buffer
/// was rewritten out of range, is skipped and the rest still run.
// flight-lint: allow(conform-extra) the C bridge replays its detached recording into the custom draw it opens at the end
pub fn encode_gl_custom_draw_recorder(
    draw: &mut GlCustomDraw<'_>,
    recorder: &mut GlCustomDrawRecorder,
) -> bool {
    let current = get_gl_current_render_pass(get_gl_custom_draw_render_state(draw));
    let same_pass = match (&recorder.pass, &current) {
        (Some((recorded, serial)), Some(current)) => {
            Rc::ptr_eq(&recorded.0, &current.0) && current.0.borrow().serial == *serial
        }
        _ => false,
    };
    if !same_pass {
        return false;
    }
    let mut replayed = true;
    for command in recorder.commands.drain(..) {
        replayed &= match command {
            GlCustomDrawCommand::BlendConstant(red, green, blue, alpha) => {
                set_gl_custom_draw_blend_constant(draw, red, green, blue, alpha)
            }
            GlCustomDrawCommand::Draw(vertices, instances, first_vertex, first_instance) => {
                draw_gl_custom(draw, vertices, instances, first_vertex, first_instance)
            }
            GlCustomDrawCommand::DrawBatch(ranges, offsets) => {
                draw_gl_custom_batch(draw, &ranges, &offsets)
            }
            GlCustomDrawCommand::DrawIndexedBatch(ranges, offsets) => {
                draw_gl_custom_indexed_batch(draw, &ranges, &offsets)
            }
            GlCustomDrawCommand::DrawIndexed(indices, instances, first, base, first_instance) => {
                draw_gl_custom_indexed(draw, indices, instances, first, base, first_instance)
            }
            GlCustomDrawCommand::IndexBuffer(buffer, format, offset) => {
                set_gl_custom_draw_index_buffer(draw, &buffer, format, offset)
            }
            GlCustomDrawCommand::Pipeline(pipeline) => set_gl_custom_draw_pipeline(draw, &pipeline),
            GlCustomDrawCommand::ScissorRect(x, y, width, height) => {
                set_gl_custom_draw_scissor_rect(draw, x, y, width, height)
            }
            GlCustomDrawCommand::StencilReference(reference) => {
                set_gl_custom_draw_stencil_reference(draw, reference)
            }
            GlCustomDrawCommand::Texture(unit, view, sampler) => {
                set_gl_custom_draw_texture(draw, unit, &view, &sampler)
            }
            GlCustomDrawCommand::UniformBuffer(binding, buffer, offset, size) => {
                set_gl_custom_draw_uniform_buffer(draw, binding, &buffer, offset, size)
            }
            GlCustomDrawCommand::VertexBuffer(slot, buffer, offset) => {
                set_gl_custom_draw_vertex_buffer(draw, slot, &buffer, offset)
            }
            GlCustomDrawCommand::Viewport(x, y, width, height, min_depth, max_depth) => {
                set_gl_custom_draw_viewport(draw, x, y, width, height, min_depth, max_depth)
            }
        };
    }
    recorder.bindings = GlCustomDrawBindings::default();
    return replayed;
}

/// Records the colour the constant blend factors read for later draws; see
/// [`crate::set_gl_custom_draw_blend_constant`].
// flight-lint: allow(conform-extra) the detached form of set_gl_custom_draw_blend_constant the C bridge records through
pub fn set_gl_custom_draw_recorder_blend_constant(
    recorder: &mut GlCustomDrawRecorder,
    red: f32,
    green: f32,
    blue: f32,
    alpha: f32,
) -> bool {
    if !can_set_gl_custom_blend_constant(red, green, blue, alpha) {
        return false;
    }
    recorder
        .commands
        .push(GlCustomDrawCommand::BlendConstant(red, green, blue, alpha));
    return true;
}

/// Records `buffer` from `offset` as the index buffer of later indexed draws; see
/// [`crate::set_gl_custom_draw_index_buffer`].
// flight-lint: allow(conform-extra) the detached form of set_gl_custom_draw_index_buffer the C bridge records through
pub fn set_gl_custom_draw_recorder_index_buffer(
    recorder: &mut GlCustomDrawRecorder,
    buffer: &GlCustomBuffer,
    format: GlCustomIndexFormat,
    offset: u64,
) -> bool {
    if !can_bind_gl_custom_index_buffer(buffer, format, offset) {
        return false;
    }
    recorder.bindings.index_buffer = Some((buffer.clone(), format, offset));
    recorder.commands.push(GlCustomDrawCommand::IndexBuffer(
        buffer.clone(),
        format,
        offset,
    ));
    return true;
}

/// Records `pipeline` for later draws; see [`crate::set_gl_custom_draw_pipeline`].
// flight-lint: allow(conform-extra) the detached form of set_gl_custom_draw_pipeline the C bridge records through
pub fn set_gl_custom_draw_recorder_pipeline(
    recorder: &mut GlCustomDrawRecorder,
    pipeline: &GlCustomRenderPipeline,
) -> bool {
    if !can_set_gl_custom_pipeline(&recorder.limits, pipeline) {
        return false;
    }
    recorder.bindings.pipeline = Some(pipeline.clone());
    recorder
        .commands
        .push(GlCustomDrawCommand::Pipeline(pipeline.clone()));
    return true;
}

/// Records a scissor rectangle from the target's top-left corner; see
/// [`crate::set_gl_custom_draw_scissor_rect`].
// flight-lint: allow(conform-extra) the detached form of set_gl_custom_draw_scissor_rect the C bridge records through
pub fn set_gl_custom_draw_recorder_scissor_rect(
    recorder: &mut GlCustomDrawRecorder,
    x: u32,
    y: u32,
    width: u32,
    height: u32,
) -> bool {
    if !can_set_gl_custom_scissor_rect(&recorder.limits, x, y, width, height) {
        return false;
    }
    recorder
        .commands
        .push(GlCustomDrawCommand::ScissorRect(x, y, width, height));
    return true;
}

/// Records the stencil reference of later draws; see
/// [`crate::set_gl_custom_draw_stencil_reference`].
// flight-lint: allow(conform-extra) the detached form of set_gl_custom_draw_stencil_reference the C bridge records through
pub fn set_gl_custom_draw_recorder_stencil_reference(
    recorder: &mut GlCustomDrawRecorder,
    reference: u32,
) -> bool {
    if !can_set_gl_custom_stencil_reference(&recorder.limits, reference) {
        return false;
    }
    recorder
        .commands
        .push(GlCustomDrawCommand::StencilReference(reference));
    return true;
}

/// Records `view` sampled through `sampler` at texture unit `unit`; see
/// [`crate::set_gl_custom_draw_texture`].
// flight-lint: allow(conform-extra) the detached form of set_gl_custom_draw_texture the C bridge records through
pub fn set_gl_custom_draw_recorder_texture(
    recorder: &mut GlCustomDrawRecorder,
    unit: u32,
    view: &GlCustomTextureView,
    sampler: &GlCustomSampler,
) -> bool {
    if !can_bind_gl_custom_texture(&recorder.limits, unit) {
        return false;
    }
    recorder.commands.push(GlCustomDrawCommand::Texture(
        unit,
        view.clone(),
        sampler.clone(),
    ));
    return true;
}

/// Records `size` bytes of `buffer` from `offset` at uniform block binding `binding`; see
/// [`crate::set_gl_custom_draw_uniform_buffer`].
// flight-lint: allow(conform-extra) the detached form of set_gl_custom_draw_uniform_buffer the C bridge records through
pub fn set_gl_custom_draw_recorder_uniform_buffer(
    recorder: &mut GlCustomDrawRecorder,
    binding: u32,
    buffer: &GlCustomBuffer,
    offset: u64,
    size: u64,
) -> bool {
    if !can_bind_gl_custom_uniform_buffer(&recorder.limits, binding, buffer, offset, size) {
        return false;
    }
    record_gl_custom_uniform_buffer(&mut recorder.bindings, binding, buffer, offset, size);
    recorder.commands.push(GlCustomDrawCommand::UniformBuffer(
        binding,
        buffer.clone(),
        offset,
        size,
    ));
    return true;
}

/// Records `buffer` from `offset` at vertex buffer `slot`; see
/// [`crate::set_gl_custom_draw_vertex_buffer`].
// flight-lint: allow(conform-extra) the detached form of set_gl_custom_draw_vertex_buffer the C bridge records through
pub fn set_gl_custom_draw_recorder_vertex_buffer(
    recorder: &mut GlCustomDrawRecorder,
    slot: u32,
    buffer: &GlCustomBuffer,
    offset: u64,
) -> bool {
    if !can_bind_gl_custom_vertex_buffer(&recorder.limits, slot, buffer, offset) {
        return false;
    }
    let slots = &mut recorder.bindings.vertex_buffers;
    if slots.len() <= slot as usize {
        slots.resize(slot as usize + 1, None);
    }
    slots[slot as usize] = Some((buffer.clone(), offset));
    recorder.commands.push(GlCustomDrawCommand::VertexBuffer(
        slot,
        buffer.clone(),
        offset,
    ));
    return true;
}

/// Records a viewport from the target's top-left corner with its depth range; see
/// [`crate::set_gl_custom_draw_viewport`].
// flight-lint: allow(conform-extra) the detached form of set_gl_custom_draw_viewport the C bridge records through
pub fn set_gl_custom_draw_recorder_viewport(
    recorder: &mut GlCustomDrawRecorder,
    x: f32,
    y: f32,
    width: f32,
    height: f32,
    min_depth: f32,
    max_depth: f32,
) -> bool {
    if !can_set_gl_custom_viewport(&recorder.limits, x, y, width, height, min_depth, max_depth) {
        return false;
    }
    recorder.commands.push(GlCustomDrawCommand::Viewport(
        x, y, width, height, min_depth, max_depth,
    ));
    return true;
}
