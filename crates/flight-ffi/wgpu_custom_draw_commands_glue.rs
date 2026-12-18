// The C bridge for the custom draw commands. A C caller cannot hold a custom draw's borrow between
// calls, so each draw token keeps a detached flight-render-wgpu recorder: every command is checked
// and recorded by the Rust recorder functions, and the recording is encoded into the pass when the
// draw ends or its callback returns. A command takes the recorder out of the registry for its
// call (the token is busy meanwhile), so no device work runs under the registry lock. Resource
// handles are the caller-resource registry tokens; a resource from another device is refused.

// Runs  on the recorder of an open draw the calling thread may record into, then puts the
// recorder back. NULL, forged, expired, wrong-thread, ended or busy tokens return None.
fn ffi_with_wgpu_custom_draw_recorder<R>(token: usize, command: impl FnOnce(&mut flight_sdk::WgpuCustomDrawRecorder, &std::sync::Arc<dyn std::any::Any + Send + Sync>) -> R) -> Option<R> {
    if !ffi_is_registry_token(token, FFI_WGPU_CUSTOM_DRAW_TOKEN_TAG) {
        return None;
    }
    let (mut recorder, device) = {
        let mut draws = ffi_wgpu_custom_draws();
        let entry = draws.get_mut(&token).filter(|entry| ffi_can_record_wgpu_custom_draw(entry))?;
        entry.phase = FfiWgpuCustomDrawPhase::Busy;
        (entry.recorder.take()?, entry.device.clone())
    };
    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| command(&mut recorder, &device)));
    if let Some(entry) = ffi_wgpu_custom_draws().get_mut(&token) {
        entry.recorder = Some(recorder);
        entry.phase = FfiWgpuCustomDrawPhase::Open;
    }
    return result.ok();
}

// Borrows `len` u32 values from C, or an empty slice for a NULL pointer with length 0; a NULL pointer
// with a non-zero length is refused.
unsafe fn ffi_wgpu_custom_u32_slice<'a>(values: *const u32, len: usize) -> Option<&'a [u32]> {
    if len == 0 {
        return Some(&[]);
    }
    if values.is_null() || len > isize::MAX as usize / 4 {
        return None;
    }
    // SAFETY: C passes `len` readable, aligned u32 values that outlive this call.
    return Some(unsafe { std::slice::from_raw_parts(values, len) });
}

// The value a caller-resource token names, unless it was issued on another device's state.
fn ffi_resolve_wgpu_caller_value_on<T: std::any::Any + Send + Clone>(token: usize, device: &std::sync::Arc<dyn std::any::Any + Send + Sync>) -> Option<T> {
    let (owner, value) = ffi_resolve_wgpu_caller_owned::<T>(token)?;
    return owner.is_none_or(|owner| std::sync::Arc::ptr_eq(&owner, device)).then_some(value);
}

#[doc = "flight-ffi contract|Opens a custom draw into a caller-owned target and returns an owned draw token; release it with flight_free_wgpu_custom_draw. The token records commands from any thread through the custom draw command functions, checked against target's formats, extent and sample count; flight_end_wgpu_custom_render_target_draw opens the target's own pass with clear's values, encodes them and submits them. The draw holds no Flight pass and no state claim between calls. NULL state or target, a target made for another state's device, another call holding state, an open render pass on state, a call from inside a custom draw callback, and a contained Rust panic return NULL. clear may be NULL to load every aspect."]
#[doc = "flight-ffi nullable|clear"]
#[doc = "flight-ffi ownership|owned-return|flight_free_wgpu_custom_draw|WgpuCustomDrawToken"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_begin_wgpu_custom_render_target_draw(state: *mut flight_sdk::WgpuRenderState, target: *const FfiWgpuCustomRenderTarget, clear: *const flight_sdk::RenderTargetClear) -> *mut WgpuCustomDrawToken {
    let Some(_claim) = ffi_claim_wgpu_render_state(state, true) else {
        return std::ptr::null_mut();
    };
    let Some(target) = ffi_resolve_wgpu_caller_value::<flight_sdk::WgpuCustomRenderTarget>(target.addr()) else {
        return std::ptr::null_mut();
    };
    let clear = if clear.is_null() { None } else { Some(unsafe { &*clear }.clone()) };
    let opened = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let state = unsafe { &*state };
        let recorder = flight_sdk::create_wgpu_custom_render_target_recorder(state, &target)?;
        return Some((state.device.handle.clone(), recorder));
    }));
    let Ok(Some((device, recorder))) = opened else {
        return std::ptr::null_mut();
    };
    let Some(token) = ffi_mint_registry_token(FFI_WGPU_CUSTOM_DRAW_TOKEN_TAG) else {
        return std::ptr::null_mut();
    };
    ffi_wgpu_custom_draws().insert(token, FfiWgpuCustomDrawEntry {
        scope: FfiWgpuCustomDrawScope::Target(state.addr()),
        phase: FfiWgpuCustomDrawPhase::Open,
        device,
        recorder: Some(recorder),
        caller: Some((target, clear)),
    });
    return std::ptr::without_provenance_mut(token);
}

#[doc = "flight-ffi contract|Opens a caller-owned target draw's pass on state with its clear values, encodes the recorded commands, submits them on state's queue ahead of Flight's open frame, and returns true. The token becomes an ended tombstone that still needs exactly one flight_free_wgpu_custom_draw. Returns false and keeps the token open, its commands kept, when state is NULL, is not the state the draw was opened on, another call holds it, or a render pass is open on it, so the end can be retried. Returns false and makes the token stale when the device reports a validation error for the submission or a Rust panic is contained. NULL, a token opened on a render pass or lent to a callback, and an unknown, freed, ended or stale token return false."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_end_wgpu_custom_render_target_draw(state: *mut flight_sdk::WgpuRenderState, draw: *mut WgpuCustomDrawToken) -> bool {
    let token = draw.addr();
    if !ffi_is_registry_token(token, FFI_WGPU_CUSTOM_DRAW_TOKEN_TAG) {
        return false;
    }
    let Some(_claim) = ffi_claim_wgpu_render_state(state, true) else {
        return false;
    };
    let (mut recorder, target, clear) = {
        let mut draws = ffi_wgpu_custom_draws();
        let Some(entry) = draws.get_mut(&token) else {
            return false;
        };
        if entry.scope != FfiWgpuCustomDrawScope::Target(state.addr()) || entry.phase != FfiWgpuCustomDrawPhase::Open {
            return false;
        }
        let (Some(recorder), Some((target, clear))) = (entry.recorder.take(), entry.caller.clone()) else {
            return false;
        };
        entry.phase = FfiWgpuCustomDrawPhase::Busy;
        (recorder, target, clear)
    };
    let submitted = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let mut draw = flight_sdk::begin_wgpu_custom_render_target_draw(unsafe { &mut *state }, &target, clear.as_ref())?;
        if !flight_sdk::encode_wgpu_custom_draw_recorder(&mut draw, &mut recorder) {
            return None;
        }
        return flight_sdk::end_wgpu_custom_render_target_draw(draw).then_some(());
    }));
    let ended = matches!(submitted, Ok(Some(())));
    if let Some(entry) = ffi_wgpu_custom_draws().get_mut(&token) {
        entry.phase = if ended { FfiWgpuCustomDrawPhase::Ended } else { FfiWgpuCustomDrawPhase::Stale };
        entry.caller = None;
    }
    return ended;
}

#[doc = "flight-ffi contract|Creates a render pipeline from descriptor for draw's target and returns an owned registry token. The pipeline matches draw's color and depth-stencil formats and sample count, and tests the stencil against the clip draw sits inside when it is clipped; it can be set on any custom draw whose target and clip state match. The module, layouts and draw must share one device; entry points must exist. draw may be a callback token on its thread or an open explicit token. NULL, forged, expired, wrong-thread or ended draw, NULL descriptor, a freed or foreign module or layout, invalid entry points or vertex layout, a device validation error or a contained panic returns NULL."]
#[doc = "flight-ffi ownership|owned-return|flight_free_wgpu_render_pipeline|FfiWgpuRenderPipeline"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_create_wgpu_custom_draw_render_pipeline(draw: *mut WgpuCustomDrawToken, descriptor: *const FfiWgpuRenderPipelineDescriptor) -> *mut FfiWgpuRenderPipeline {
    let Some(descriptor) = ffi_resolve_wgpu_caller_value::<flight_sdk::WgpuCustomRenderPipelineDescriptor>(descriptor.addr()) else {
        return std::ptr::null_mut();
    };
    let pipeline = ffi_with_wgpu_custom_draw_recorder(draw.addr(), |recorder, _| flight_sdk::create_wgpu_custom_draw_recorder_render_pipeline(recorder, &descriptor)).flatten();
    return pipeline.map_or(std::ptr::null_mut(), |pipeline| ffi_issue_wgpu_caller_value(pipeline).cast());
}

#[doc = "flight-ffi contract|Records a non-indexed draw of vertex_count vertices from first_vertex and instance_count instances from first_instance into a custom draw token and returns true. A pipeline must be set, a bind group of the matching layout set at every index the pipeline's layout uses, and a vertex buffer bound at every slot it reads, large enough for the vertices or instances it steps through. A NULL, forged, expired, wrong-thread or ended token, or a draw those checks refuse, returns false and records nothing."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_draw_wgpu_custom(draw: *mut WgpuCustomDrawToken, vertex_count: u32, instance_count: u32, first_vertex: u32, first_instance: u32) -> bool {
    return ffi_with_wgpu_custom_draw_recorder(draw.addr(), |recorder, _| flight_sdk::draw_wgpu_custom_draw_recorder(recorder, vertex_count, instance_count, first_vertex, first_instance)).unwrap_or(false);
}

#[doc = "flight-ffi contract|Records a batch of range_count non-indexed draws into a custom draw token and returns true. ranges holds four uint32 values per draw: vertex_count, instance_count, first_vertex, first_instance. The bound state is checked once and every draw as flight_draw_wgpu_custom checks it; one refused draw refuses the whole batch. dynamic_offsets is NULL with offset_count 0, or holds for every draw one offset per dynamic binding of the bound bind groups, in group then binding order: before each draw those groups are rebound at its offsets, each aligned and keeping its binding inside its buffer, and they stay at the last draw's offsets. An empty batch returns true. A NULL, forged, expired, wrong-thread or ended token, a NULL array with a non-zero count, or a batch those checks refuse, returns false and records nothing."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_draw_wgpu_custom_batch(draw: *mut WgpuCustomDrawToken, ranges: *const u32, range_count: usize, dynamic_offsets: *const u32, offset_count: usize) -> bool {
    let Some(values) = range_count.checked_mul(4).and_then(|len| unsafe { ffi_wgpu_custom_u32_slice(ranges, len) }) else {
        return false;
    };
    let Some(offsets) = (unsafe { ffi_wgpu_custom_u32_slice(dynamic_offsets, offset_count) }) else {
        return false;
    };
    let draws: Vec<flight_sdk::WgpuCustomDrawRange> = values
        .chunks_exact(4)
        .map(|value| flight_sdk::WgpuCustomDrawRange { vertex_count: value[0], instance_count: value[1], first_vertex: value[2], first_instance: value[3] })
        .collect();
    return ffi_with_wgpu_custom_draw_recorder(draw.addr(), |recorder, _| flight_sdk::draw_wgpu_custom_draw_recorder_batch(recorder, &draws, offsets)).unwrap_or(false);
}

#[doc = "flight-ffi contract|Records an indexed draw of index_count indices from first_index, offset by base_vertex, and instance_count instances from first_instance into a custom draw token and returns true. Besides the pipeline, bind group and vertex buffer checks of flight_draw_wgpu_custom, an index buffer must be bound that holds every index read. A NULL, forged, expired, wrong-thread or ended token, or a draw those checks refuse, returns false and records nothing."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_draw_wgpu_custom_indexed(draw: *mut WgpuCustomDrawToken, index_count: u32, instance_count: u32, first_index: u32, base_vertex: i32, first_instance: u32) -> bool {
    return ffi_with_wgpu_custom_draw_recorder(draw.addr(), |recorder, _| flight_sdk::draw_wgpu_custom_draw_recorder_indexed(recorder, index_count, instance_count, first_index, base_vertex, first_instance)).unwrap_or(false);
}

#[doc = "flight-ffi contract|Records a batch of range_count indexed draws into a custom draw token and returns true. ranges holds five uint32 values per draw: index_count, instance_count, first_index, base_vertex (the bits of an int32), first_instance. The bound state is checked once and every draw as flight_draw_wgpu_custom_indexed checks it: the index range against the bound index buffer's size, since its contents are not known, so base_vertex passes through. One refused draw refuses the whole batch. dynamic_offsets follows flight_draw_wgpu_custom_batch. An empty batch returns true. A NULL, forged, expired, wrong-thread or ended token, a NULL array with a non-zero count, or a batch those checks refuse, returns false and records nothing."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_draw_wgpu_custom_indexed_batch(draw: *mut WgpuCustomDrawToken, ranges: *const u32, range_count: usize, dynamic_offsets: *const u32, offset_count: usize) -> bool {
    let Some(values) = range_count.checked_mul(5).and_then(|len| unsafe { ffi_wgpu_custom_u32_slice(ranges, len) }) else {
        return false;
    };
    let Some(offsets) = (unsafe { ffi_wgpu_custom_u32_slice(dynamic_offsets, offset_count) }) else {
        return false;
    };
    let draws: Vec<flight_sdk::WgpuCustomIndexedDrawRange> = values
        .chunks_exact(5)
        .map(|value| flight_sdk::WgpuCustomIndexedDrawRange { index_count: value[0], instance_count: value[1], first_index: value[2], base_vertex: value[3] as i32, first_instance: value[4] })
        .collect();
    return ffi_with_wgpu_custom_draw_recorder(draw.addr(), |recorder, _| flight_sdk::draw_wgpu_custom_draw_recorder_indexed_batch(recorder, &draws, offsets)).unwrap_or(false);
}

#[doc = "flight-ffi contract|Records group at index with its dynamic offsets into a custom draw token and returns true. group must come from the draw's device; offsets holds one aligned offset per dynamic binding, in binding order, that keeps each binding inside its buffer. Its layout is matched against the pipeline at draw time. A NULL, forged, expired, wrong-thread or ended token, a NULL, freed or foreign group, a wrong offset count, an unaligned or out-of-range offset, or an index past the device's bind group limit returns false and records nothing."]
#[doc = "flight-ffi nullable|offsets"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_set_wgpu_custom_draw_bind_group(draw: *mut WgpuCustomDrawToken, index: u32, group: *const FfiWgpuBindGroup, offsets: *const u32, offset_count: usize) -> bool {
    if offsets.is_null() && offset_count != 0 {
        return false;
    }
    let offsets = unsafe { ffi_slice_from_raw_parts(offsets, offset_count) }.to_vec();
    return ffi_with_wgpu_custom_draw_recorder(draw.addr(), |recorder, device| {
        let Some(group) = ffi_resolve_wgpu_caller_value_on::<flight_sdk::WgpuCustomBindGroup>(group.addr(), device) else {
            return false;
        };
        return flight_sdk::set_wgpu_custom_draw_recorder_bind_group(recorder, index, &group, &offsets);
    })
    .unwrap_or(false);
}

#[doc = "flight-ffi contract|Copies byte_count bytes from data into the current pipeline immediate range at offset for subsequent draws. Setting a pipeline zeroes its range. Invalid tokens, NULL data, empty, unaligned or out-of-range writes and missing pipelines return false without recording."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_set_wgpu_custom_draw_immediates(draw: *mut WgpuCustomDrawToken, offset: u32, data: *const u8, byte_count: usize) -> bool {
    if data.is_null() || byte_count == 0 || byte_count > isize::MAX as usize || u32::try_from(byte_count).is_err() {
        return false;
    }
    return ffi_with_wgpu_custom_draw_recorder(draw.addr(), |recorder, _| {
        return flight_sdk::set_wgpu_custom_draw_recorder_immediates(recorder, offset, unsafe { ffi_slice_from_raw_parts(data, byte_count) });
    }).unwrap_or(false);
}

#[doc = "flight-ffi contract|Records buffer from offset as the index buffer of a custom draw token and returns true. format is 0 Uint16 or 1 Uint32. buffer must come from the draw's device with index usage, and offset must be aligned to the index size and inside the buffer. A NULL, forged, expired, wrong-thread or ended token, a NULL, freed, foreign or non-index buffer, an unknown format or a bad offset returns false and records nothing."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_set_wgpu_custom_draw_index_buffer(draw: *mut WgpuCustomDrawToken, buffer: *const FfiWgpuBuffer, format: i32, offset: u64) -> bool {
    let Some(format) = ffi_wgpu_index_format(format) else {
        return false;
    };
    return ffi_with_wgpu_custom_draw_recorder(draw.addr(), |recorder, device| {
        let Some(buffer) = ffi_resolve_wgpu_caller_value_on::<wgpu::Buffer>(buffer.addr(), device) else {
            return false;
        };
        return flight_sdk::set_wgpu_custom_draw_recorder_index_buffer(recorder, &buffer, format, offset);
    })
    .unwrap_or(false);
}

#[doc = "flight-ffi contract|Records pipeline as the pipeline of a custom draw token and returns true. pipeline must come from the draw's device and have been created for a target with the draw's formats, sample count and clip state. A NULL, forged, expired, wrong-thread or ended token or a NULL, freed, foreign or mismatched pipeline returns false and records nothing."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_set_wgpu_custom_draw_pipeline(draw: *mut WgpuCustomDrawToken, pipeline: *const FfiWgpuRenderPipeline) -> bool {
    return ffi_with_wgpu_custom_draw_recorder(draw.addr(), |recorder, _| {
        let Some(pipeline) = ffi_resolve_wgpu_caller_value::<flight_sdk::WgpuCustomRenderPipeline>(pipeline.addr()) else {
            return false;
        };
        return flight_sdk::set_wgpu_custom_draw_recorder_pipeline(recorder, &pipeline);
    })
    .unwrap_or(false);
}

#[doc = "flight-ffi contract|Records the blend constant that blend factors 11 (constant) and 12 (one minus constant) read for later draws of a custom draw token and returns true. Flight restores its own blend constant when the draw ends. A NULL, forged, expired, wrong-thread or ended token or a non-finite channel returns false and records nothing."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_set_wgpu_custom_draw_blend_constant(draw: *mut WgpuCustomDrawToken, red: f64, green: f64, blue: f64, alpha: f64) -> bool {
    return ffi_with_wgpu_custom_draw_recorder(draw.addr(), |recorder, _| flight_sdk::set_wgpu_custom_draw_recorder_blend_constant(recorder, red, green, blue, alpha)).unwrap_or(false);
}

#[doc = "flight-ffi contract|Records a scissor rectangle in physical pixels for later draws of a custom draw token and returns true. It must lie inside the draw's target extent and replaces the scissor of the clip the draw sits inside; the clip's stencil test still applies. Flight restores its own scissor when the draw ends. A NULL, forged, expired, wrong-thread or ended token or a rectangle outside the extent returns false and records nothing."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_set_wgpu_custom_draw_scissor_rect(draw: *mut WgpuCustomDrawToken, x: u32, y: u32, width: u32, height: u32) -> bool {
    return ffi_with_wgpu_custom_draw_recorder(draw.addr(), |recorder, _| flight_sdk::set_wgpu_custom_draw_recorder_scissor_rect(recorder, x, y, width, height)).unwrap_or(false);
}

#[doc = "flight-ffi contract|Records the stencil reference a caller stencil test compares and replaces with for the draw's later draws and returns true. Only a caller-owned target owns its stencil reference; inside Flight's pass the reference is the clip's. A NULL, forged, expired, wrong-thread or ended token, or a draw inside Flight's pass, returns false and records nothing."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_set_wgpu_custom_draw_stencil_reference(draw: *mut WgpuCustomDrawToken, reference: u32) -> bool {
    return ffi_with_wgpu_custom_draw_recorder(draw.addr(), |recorder, _| flight_sdk::set_wgpu_custom_draw_recorder_stencil_reference(recorder, reference)).unwrap_or(false);
}

#[doc = "flight-ffi contract|Records buffer from offset at vertex buffer slot into a custom draw token and returns true. buffer must come from the draw's device with vertex usage, offset must be a multiple of 4 inside the buffer, and slot must be under the device's vertex buffer limit. A NULL, forged, expired, wrong-thread or ended token or a NULL, freed, foreign or non-vertex buffer, a bad offset or slot returns false and records nothing."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_set_wgpu_custom_draw_vertex_buffer(draw: *mut WgpuCustomDrawToken, slot: u32, buffer: *const FfiWgpuBuffer, offset: u64) -> bool {
    return ffi_with_wgpu_custom_draw_recorder(draw.addr(), |recorder, device| {
        let Some(buffer) = ffi_resolve_wgpu_caller_value_on::<wgpu::Buffer>(buffer.addr(), device) else {
            return false;
        };
        return flight_sdk::set_wgpu_custom_draw_recorder_vertex_buffer(recorder, slot, &buffer, offset);
    })
    .unwrap_or(false);
}

#[doc = "flight-ffi contract|Records a viewport in physical pixels with a depth range for later draws of a custom draw token and returns true. The rectangle must have a positive size inside the draw's target extent, and 0 <= min_depth <= max_depth <= 1. Flight restores its own viewport when the draw ends. A NULL, forged, expired, wrong-thread or ended token or an out-of-range viewport returns false and records nothing."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_set_wgpu_custom_draw_viewport(draw: *mut WgpuCustomDrawToken, x: f32, y: f32, width: f32, height: f32, min_depth: f32, max_depth: f32) -> bool {
    return ffi_with_wgpu_custom_draw_recorder(draw.addr(), |recorder, _| flight_sdk::set_wgpu_custom_draw_recorder_viewport(recorder, x, y, width, height, min_depth, max_depth)).unwrap_or(false);
}
