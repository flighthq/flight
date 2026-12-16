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

// The value a caller-resource token names, unless it was issued on another device's state.
fn ffi_resolve_wgpu_caller_value_on<T: std::any::Any + Send + Clone>(token: usize, device: &std::sync::Arc<dyn std::any::Any + Send + Sync>) -> Option<T> {
    let (owner, value) = ffi_resolve_wgpu_caller_owned::<T>(token)?;
    return owner.is_none_or(|owner| std::sync::Arc::ptr_eq(&owner, device)).then_some(value);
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

#[doc = "flight-ffi contract|Creates a view of texture on state's device and returns an owned registry token. dimension -1 uses the dimension the texture was created with; otherwise 0 2D, 1 2D array, 2 cube, 3 cube array or 4 3D, which must be compatible with the texture and its layer range. The view covers mip_level_count levels from base_mip_level and array_layer_count layers from base_array_layer; a count of 0 covers the rest. A refused state, a NULL, freed or foreign texture, an out-of-range level or layer, an incompatible dimension, a device validation error or a contained panic returns NULL."]
#[doc = "flight-ffi ownership|owned-return|flight_free_wgpu_texture_view|FfiWgpuTextureView"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_create_wgpu_texture_view(state: *const flight_sdk::WgpuRenderState, texture: *const FfiWgpuTextureHandle, dimension: i32, base_mip_level: u32, mip_level_count: u32, base_array_layer: u32, array_layer_count: u32) -> *mut FfiWgpuTextureView {
    let Some(_state_claim) = ffi_claim_wgpu_render_state(state, false) else {
        return std::ptr::null_mut();
    };
    let (Some(state), Some(entry)) = (unsafe { state.as_ref() }, ffi_resolve_wgpu_texture_handle(texture)) else {
        return std::ptr::null_mut();
    };
    if !ffi_is_wgpu_texture_on_state(&entry, state) {
        return std::ptr::null_mut();
    }
    let Some(dimension) = (if dimension == -1 { Some(entry.view_dimension) } else { ffi_wgpu_texture_view_dimension(dimension) }) else {
        return std::ptr::null_mut();
    };
    let view = flight_sdk::create_wgpu_texture_view(state, &entry.texture, dimension, base_mip_level, mip_level_count, base_array_layer, array_layer_count);
    return view.map_or(std::ptr::null_mut(), |view| ffi_issue_wgpu_caller_value_on(view, state.device.handle.clone()).cast());
}

#[doc = "flight-ffi contract|Records a non-indexed draw of vertex_count vertices from first_vertex and instance_count instances from first_instance into a custom draw token and returns true. A pipeline must be set, a bind group of the matching layout set at every index the pipeline's layout uses, and a vertex buffer bound at every slot it reads, large enough for the vertices or instances it steps through. A NULL, forged, expired, wrong-thread or ended token, or a draw those checks refuse, returns false and records nothing."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_draw_wgpu_custom(draw: *mut WgpuCustomDrawToken, vertex_count: u32, instance_count: u32, first_vertex: u32, first_instance: u32) -> bool {
    return ffi_with_wgpu_custom_draw_recorder(draw.addr(), |recorder, _| flight_sdk::draw_wgpu_custom_draw_recorder(recorder, vertex_count, instance_count, first_vertex, first_instance)).unwrap_or(false);
}

#[doc = "flight-ffi contract|Records an indexed draw of index_count indices from first_index, offset by base_vertex, and instance_count instances from first_instance into a custom draw token and returns true. Besides the pipeline, bind group and vertex buffer checks of flight_draw_wgpu_custom, an index buffer must be bound that holds every index read. A NULL, forged, expired, wrong-thread or ended token, or a draw those checks refuse, returns false and records nothing."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_draw_wgpu_custom_indexed(draw: *mut WgpuCustomDrawToken, index_count: u32, instance_count: u32, first_index: u32, base_vertex: i32, first_instance: u32) -> bool {
    return ffi_with_wgpu_custom_draw_recorder(draw.addr(), |recorder, _| flight_sdk::draw_wgpu_custom_draw_recorder_indexed(recorder, index_count, instance_count, first_index, base_vertex, first_instance)).unwrap_or(false);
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

#[doc = "flight-ffi contract|Records a scissor rectangle in physical pixels for later draws of a custom draw token and returns true. It must lie inside the draw's target extent and replaces the scissor of the clip the draw sits inside; the clip's stencil test still applies. Flight restores its own scissor when the draw ends. A NULL, forged, expired, wrong-thread or ended token or a rectangle outside the extent returns false and records nothing."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_set_wgpu_custom_draw_scissor_rect(draw: *mut WgpuCustomDrawToken, x: u32, y: u32, width: u32, height: u32) -> bool {
    return ffi_with_wgpu_custom_draw_recorder(draw.addr(), |recorder, _| flight_sdk::set_wgpu_custom_draw_recorder_scissor_rect(recorder, x, y, width, height)).unwrap_or(false);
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
