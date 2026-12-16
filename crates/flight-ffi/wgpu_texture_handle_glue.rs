
// Descriptor-built native WGPU textures: layered, cube and volume textures with explicit mip chains,
// region uploads into one level, and mip-chain generation. Every texture is a registry token of the
// FfiWgpuTextureHandle family, so the simple constructor and every existing consumer accept it.

/// The caller-owned description of one native WGPU texture. Plain data: nothing is allocated on a
/// device until flight_create_wgpu_texture_handle_from_descriptor.
pub struct FfiWgpuTextureDescriptor {
    width: u32,
    height: u32,
    depth_or_array_layers: u32,
    // Zero requests the full chain down to 1x1.
    mip_level_count: u32,
    dimension: FfiWgpuTextureDescriptorDimension,
    // None uses the render state's own color format.
    format: Option<wgpu::TextureFormat>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum FfiWgpuTextureDescriptorDimension {
    D2,
    D2Array,
    Cube,
    CubeArray,
    D3,
}

#[doc = "flight-ffi contract|Creates an owned 2D texture descriptor of width by height texels with one layer, one mip level and the render state's format. Zero width or height returns NULL. Release it with flight_free_wgpu_texture_descriptor; creating a texture from it does not consume it."]
#[doc = "flight-ffi ownership|owned-return|flight_free_wgpu_texture_descriptor|FfiWgpuTextureDescriptor"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_create_wgpu_texture_descriptor(width: u32, height: u32) -> *mut FfiWgpuTextureDescriptor {
    if width == 0 || height == 0 {
        return std::ptr::null_mut();
    }
    return Box::into_raw(Box::new(FfiWgpuTextureDescriptor {
        width,
        height,
        depth_or_array_layers: 1,
        mip_level_count: 1,
        dimension: FfiWgpuTextureDescriptorDimension::D2,
        format: None,
    }));
}

#[doc = "flight-ffi contract|Creates an owned native WGPU texture on state's device from descriptor and returns a non-dereferenced registry token of the same family as flight_create_wgpu_texture_handle. descriptor is borrowed. 2D, 2D-array and cube textures support sampling, render attachment and copies; a 3D texture supports sampling and copies. A cube needs exactly 6 square layers, a cube array a positive multiple of 6 square layers and a 2D texture exactly 1 layer. The mip level count may not exceed the full chain, and every extent must fit the device's limits. A refused state, NULL descriptor, an inconsistent descriptor, a device validation error, allocation failure or a contained panic returns NULL."]
#[doc = "flight-ffi ownership|owned-return|flight_free_wgpu_texture_handle|FfiWgpuTextureHandle"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_create_wgpu_texture_handle_from_descriptor(state: *const flight_sdk::WgpuRenderState, descriptor: *const FfiWgpuTextureDescriptor) -> *mut FfiWgpuTextureHandle {
    let Some(descriptor) = (unsafe { descriptor.as_ref() }) else {
        return std::ptr::null_mut();
    };
    return unsafe { ffi_create_wgpu_texture_handle_from_descriptor(state, descriptor) };
}

#[doc = "flight-ffi contract|Releases an owned texture descriptor. Textures created from it are unaffected. NULL is a no-op."]
#[doc = "flight-ffi nullable|descriptor"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_free_wgpu_texture_descriptor(descriptor: *mut FfiWgpuTextureDescriptor) {
    if !descriptor.is_null() {
        drop(unsafe { Box::from_raw(descriptor) });
    }
}

#[doc = "flight-ffi contract|Renders mip levels 1 and up of every layer of texture by downsampling each level from the one above, then submits that work on state's queue, and returns true. texture must belong to state's exact device, be a 2D, 2D-array or cube texture created with its full mip chain, and use a filterable, renderable format (Rgba32Float is neither). A single-level texture returns true without work. A NULL, stale, forged, cross-device texture, a claimed state, a state with an open render pass, a partial chain, a 3D texture, an unfilterable format, a device validation error or a contained panic returns false."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_generate_wgpu_texture_handle_mipmaps(state: *mut flight_sdk::WgpuRenderState, texture: *const FfiWgpuTextureHandle) -> bool {
    let Some(_state_claim) = ffi_claim_wgpu_render_state(state, true) else {
        return false;
    };
    let (Some(state), Some(entry)) = (unsafe { state.as_mut() }, ffi_resolve_wgpu_texture_handle(texture)) else {
        return false;
    };
    let native = flight_sdk::get_wgpu_render_state_native_device(state);
    let texture = &entry.texture;
    if !ffi_is_wgpu_texture_on_state(&entry, state) || texture.dimension() != wgpu::TextureDimension::D2 {
        return false;
    }
    let (width, height) = (texture.width(), texture.height());
    if texture.mip_level_count() != flight_sdk::get_wgpu_mip_level_count(width, height) {
        return false;
    }
    let format = texture.format();
    if format == wgpu::TextureFormat::Rgba32Float || !texture.usage().contains(wgpu::TextureUsages::RENDER_ATTACHMENT) {
        return false;
    }
    if texture.mip_level_count() == 1 {
        return true;
    }
    return std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let validation = native.device.push_error_scope(wgpu::ErrorFilter::Validation);
        flight_sdk::generate_wgpu_mipmaps(state, texture, width, height, format);
        return futures::executor::block_on(validation.pop()).is_none();
    }))
    .unwrap_or(false);
}

#[doc = "flight-ffi contract|Sets descriptor's texture dimension and returns true: 0 2D, 1 2D array, 2 cube, 3 cube array, 4 3D. The layer count is checked against the dimension when a texture is created. NULL descriptor or an unknown code returns false without changing descriptor."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_set_wgpu_texture_descriptor_dimension(descriptor: *mut FfiWgpuTextureDescriptor, dimension: i32) -> bool {
    let Some(descriptor) = (unsafe { descriptor.as_mut() }) else {
        return false;
    };
    descriptor.dimension = match dimension {
        0 => FfiWgpuTextureDescriptorDimension::D2,
        1 => FfiWgpuTextureDescriptorDimension::D2Array,
        2 => FfiWgpuTextureDescriptorDimension::Cube,
        3 => FfiWgpuTextureDescriptorDimension::CubeArray,
        4 => FfiWgpuTextureDescriptorDimension::D3,
        _ => return false,
    };
    return true;
}

#[doc = "flight-ffi contract|Sets descriptor's array layer count (2D array, cube and cube array) or depth (3D) and returns true. NULL descriptor or zero returns false without changing descriptor."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_set_wgpu_texture_descriptor_depth_or_array_layers(descriptor: *mut FfiWgpuTextureDescriptor, depth_or_array_layers: u32) -> bool {
    let Some(descriptor) = (unsafe { descriptor.as_mut() }) else {
        return false;
    };
    if depth_or_array_layers == 0 {
        return false;
    }
    descriptor.depth_or_array_layers = depth_or_array_layers;
    return true;
}

#[doc = "flight-ffi contract|Sets descriptor's texel format and returns true. -1 uses the render state's format; 0 Rgba8Unorm, 1 Rgba8UnormSrgb, 2 Bgra8Unorm, 3 Bgra8UnormSrgb, 4 Rgba16Float, 5 Rgba32Float, 6 R8Unorm and 7 Rg8Unorm. NULL descriptor or an unknown code returns false without changing descriptor."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_set_wgpu_texture_descriptor_format(descriptor: *mut FfiWgpuTextureDescriptor, format: i32) -> bool {
    let (Some(descriptor), Some(format)) = (unsafe { descriptor.as_mut() }, ffi_wgpu_texture_descriptor_format(format)) else {
        return false;
    };
    descriptor.format = format;
    return true;
}

#[doc = "flight-ffi contract|Sets descriptor's mip level count and returns true; 0 requests the full chain down to 1x1 (1x1x1 for a 3D texture). A count longer than the full chain is refused when a texture is created. NULL descriptor returns false."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_set_wgpu_texture_descriptor_mip_level_count(descriptor: *mut FfiWgpuTextureDescriptor, mip_level_count: u32) -> bool {
    let Some(descriptor) = (unsafe { descriptor.as_mut() }) else {
        return false;
    };
    descriptor.mip_level_count = mip_level_count;
    return true;
}

#[doc = "flight-ffi contract|Copies tightly described texel rows from bytes into one region of one mip level of texture through state's queue and returns true. The region starts at x, y and layer or depth slice z, and spans width by height texels over depth_or_layers slices; bytes_per_row and rows_per_image give the source layout, and byte_length must cover the last texel. The upload is ordered before any later submission on state. bytes is borrowed for this call only. A NULL, stale, forged or cross-device texture, a claimed state, a state with an open render pass, NULL bytes, an empty or out-of-bounds region, a missing mip level, a short layout or byte_length, a device validation error or a contained panic returns false and writes nothing."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_write_wgpu_texture_handle(state: *const flight_sdk::WgpuRenderState, texture: *const FfiWgpuTextureHandle, mip_level: u32, x: u32, y: u32, z: u32, width: u32, height: u32, depth_or_layers: u32, bytes: *const u8, byte_length: usize, bytes_per_row: u32, rows_per_image: u32) -> bool {
    let Some(_state_claim) = ffi_claim_wgpu_render_state(state, true) else {
        return false;
    };
    let (Some(state), Some(entry)) = (unsafe { state.as_ref() }, ffi_resolve_wgpu_texture_handle(texture)) else {
        return false;
    };
    let native = flight_sdk::get_wgpu_render_state_native_device(state);
    let texture = &entry.texture;
    if !ffi_is_wgpu_texture_on_state(&entry, state) || bytes.is_null() || mip_level >= texture.mip_level_count() || width == 0 || height == 0 || depth_or_layers == 0 {
        return false;
    }
    let Some(texel_size) = texture.format().block_copy_size(None) else {
        return false;
    };
    let level_width = (texture.width() >> mip_level).max(1);
    let level_height = (texture.height() >> mip_level).max(1);
    let level_depth = if texture.dimension() == wgpu::TextureDimension::D3 {
        (texture.depth_or_array_layers() >> mip_level).max(1)
    } else {
        texture.depth_or_array_layers()
    };
    let fits = |origin: u32, extent: u32, limit: u32| origin.checked_add(extent).is_some_and(|end| end <= limit);
    if !fits(x, width, level_width) || !fits(y, height, level_height) || !fits(z, depth_or_layers, level_depth) {
        return false;
    }
    let row_length = u64::from(width) * u64::from(texel_size);
    if u64::from(bytes_per_row) < row_length || rows_per_image < height {
        return false;
    }
    let required = u64::from(bytes_per_row) * (u64::from(rows_per_image) * u64::from(depth_or_layers - 1) + u64::from(height - 1)) + row_length;
    if (byte_length as u64) < required {
        return false;
    }
    let data = unsafe { std::slice::from_raw_parts(bytes, byte_length) };
    return std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let validation = native.device.push_error_scope(wgpu::ErrorFilter::Validation);
        native.queue.write_texture(
            wgpu::TexelCopyTextureInfo {
                texture,
                mip_level,
                origin: wgpu::Origin3d { x, y, z },
                aspect: wgpu::TextureAspect::All,
            },
            data,
            wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(bytes_per_row),
                rows_per_image: Some(rows_per_image),
            },
            wgpu::Extent3d { width, height, depth_or_array_layers: depth_or_layers },
        );
        return futures::executor::block_on(validation.pop()).is_none();
    }))
    .unwrap_or(false);
}

unsafe fn ffi_create_wgpu_texture_handle_from_descriptor(state: *const flight_sdk::WgpuRenderState, descriptor: &FfiWgpuTextureDescriptor) -> *mut FfiWgpuTextureHandle {
    let Some(_state_claim) = ffi_claim_wgpu_render_state(state, true) else {
        return std::ptr::null_mut();
    };
    let Some(state) = (unsafe { state.as_ref() }) else {
        return std::ptr::null_mut();
    };
    let FfiWgpuTextureDescriptor { width, height, depth_or_array_layers: layers, mip_level_count, dimension, format } = *descriptor;
    let square = width == height;
    let consistent = match dimension {
        FfiWgpuTextureDescriptorDimension::D2 => layers == 1,
        FfiWgpuTextureDescriptorDimension::D2Array | FfiWgpuTextureDescriptorDimension::D3 => true,
        FfiWgpuTextureDescriptorDimension::Cube => square && layers == 6,
        FfiWgpuTextureDescriptorDimension::CubeArray => square && layers % 6 == 0,
    };
    let volume = dimension == FfiWgpuTextureDescriptorDimension::D3;
    let full_chain = if volume {
        32 - width.max(height).max(layers).leading_zeros()
    } else {
        flight_sdk::get_wgpu_mip_level_count(width, height)
    };
    let mip_level_count = if mip_level_count == 0 { full_chain } else { mip_level_count };
    if width == 0 || height == 0 || !consistent || mip_level_count > full_chain {
        return std::ptr::null_mut();
    }
    let native = flight_sdk::get_wgpu_render_state_native_device(state);
    let limits = native.device.limits();
    let within_limits = if volume {
        width.max(height).max(layers) <= limits.max_texture_dimension_3d
    } else {
        width.max(height) <= limits.max_texture_dimension_2d && layers <= limits.max_texture_array_layers
    };
    if !within_limits {
        return std::ptr::null_mut();
    }
    let mut usage = wgpu::TextureUsages::COPY_SRC | wgpu::TextureUsages::COPY_DST | wgpu::TextureUsages::TEXTURE_BINDING;
    if !volume {
        usage |= wgpu::TextureUsages::RENDER_ATTACHMENT;
    }
    let Ok(Some(texture)) = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let validation = native.device.push_error_scope(wgpu::ErrorFilter::Validation);
        let texture = native.device.create_texture(&wgpu::TextureDescriptor {
            label: None,
            size: wgpu::Extent3d { width, height, depth_or_array_layers: layers },
            mip_level_count,
            sample_count: 1,
            dimension: if volume { wgpu::TextureDimension::D3 } else { wgpu::TextureDimension::D2 },
            format: format.unwrap_or(state.format),
            usage,
            view_formats: &[],
        });
        return futures::executor::block_on(validation.pop()).is_none().then_some(texture);
    })) else {
        return std::ptr::null_mut();
    };
    let view_dimension = match dimension {
        FfiWgpuTextureDescriptorDimension::D2 => wgpu::TextureViewDimension::D2,
        FfiWgpuTextureDescriptorDimension::D2Array => wgpu::TextureViewDimension::D2Array,
        FfiWgpuTextureDescriptorDimension::Cube => wgpu::TextureViewDimension::Cube,
        FfiWgpuTextureDescriptorDimension::CubeArray => wgpu::TextureViewDimension::CubeArray,
        FfiWgpuTextureDescriptorDimension::D3 => wgpu::TextureViewDimension::D3,
    };
    let Some(token) = ffi_mint_registry_token(FFI_WGPU_NATIVE_TEXTURE_TOKEN_TAG) else {
        return std::ptr::null_mut();
    };
    ffi_wgpu_native_textures().insert(token, FfiWgpuTextureEntry { device: state.device.handle.clone(), texture, view_dimension });
    return std::ptr::without_provenance_mut(token);
}

fn ffi_wgpu_texture_descriptor_format(value: i32) -> Option<Option<wgpu::TextureFormat>> {
    return match value {
        6 => Some(Some(wgpu::TextureFormat::R8Unorm)),
        7 => Some(Some(wgpu::TextureFormat::Rg8Unorm)),
        _ => ffi_wgpu_texture_format(value),
    };
}
