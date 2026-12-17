//! flight-compiler: target-native

// flight-lint: allow-file(contract-vocabulary, enum-payload-named) D17 readback exposes borrowed native typed-array analogs whose enum payload preserves buffer identity

use glow::{HasContext, PixelPackData};

use crate::{GlRenderState, GlTextureRenderTarget};

pub enum GlReadbackBuffer<'a> {
    F32(&'a mut [f32]),
    U8(&'a mut [u8]),
}

/// Reads tightly packed, bottom-up RGBA8 pixels before presentation. The caller must
/// keep the context current. The previous read framebuffer and pack settings are restored.
// flight-lint: allow(conform-extra) Native window readback writes the current default framebuffer into a caller-owned byte slice
pub fn read_gl_default_framebuffer_pixels(
    gl: &glow::Context,
    x: i32,
    y: i32,
    width: i32,
    height: i32,
    output: &mut [u8],
) -> bool {
    let (Ok(rows), Ok(columns)) = (usize::try_from(height), usize::try_from(width)) else {
        return false;
    };
    let Some(needed) = rows.checked_mul(columns).and_then(|n| n.checked_mul(4)) else {
        return false;
    };
    let Some(pixels) = output.get_mut(..needed) else {
        return false;
    };
    // SAFETY: the context is current. Disable pack-buffer offsets and row padding so
    // the checked slice describes the full write, even after a custom draw.
    unsafe {
        let framebuffer = gl.get_parameter_framebuffer(glow::READ_FRAMEBUFFER_BINDING);
        let buffer = gl.get_parameter_buffer(glow::PIXEL_PACK_BUFFER_BINDING);
        let fields = [
            glow::PACK_ALIGNMENT,
            glow::PACK_ROW_LENGTH,
            glow::PACK_SKIP_ROWS,
            glow::PACK_SKIP_PIXELS,
        ];
        let saved = fields.map(|field| gl.get_parameter_i32(field));
        gl.bind_framebuffer(glow::READ_FRAMEBUFFER, None);
        gl.bind_buffer(glow::PIXEL_PACK_BUFFER, None);
        for (field, value) in fields.into_iter().zip([1, 0, 0, 0]) {
            gl.pixel_store_i32(field, value);
        }
        gl.read_pixels(
            x,
            y,
            width,
            height,
            glow::RGBA,
            glow::UNSIGNED_BYTE,
            PixelPackData::Slice(Some(pixels)),
        );
        for (field, value) in fields.into_iter().zip(saved) {
            gl.pixel_store_i32(field, value);
        }
        gl.bind_buffer(glow::PIXEL_PACK_BUFFER, buffer);
        gl.bind_framebuffer(glow::READ_FRAMEBUFFER, framebuffer);
        return gl.get_error() == glow::NO_ERROR;
    }
}

// flight-lint: allow(conform-params) The native output name is descriptive; its position and source semantics are unchanged
pub fn read_gl_render_target_pixels(
    state: &GlRenderState,
    target: &GlTextureRenderTarget,
    x: i32,
    y: i32,
    width: i32,
    height: i32,
    output: GlReadbackBuffer<'_>,
) -> bool {
    if target.axes.width == 0 || target.axes.height == 0 {
        return false;
    }
    let read_framebuffer = target.resolve_framebuffer.unwrap_or(target.framebuffer);
    let previous_framebuffer = state.gl_runtime.borrow().current_framebuffer;
    // SAFETY: the read framebuffer and restore binding belong to this context.
    unsafe {
        state
            .gl
            .bind_framebuffer(glow::READ_FRAMEBUFFER, Some(read_framebuffer));
        if state.gl.check_framebuffer_status(glow::READ_FRAMEBUFFER) != glow::FRAMEBUFFER_COMPLETE {
            state
                .gl
                .bind_framebuffer(glow::READ_FRAMEBUFFER, previous_framebuffer);
            return false;
        }
        match output {
            GlReadbackBuffer::U8(output) => state.gl.read_pixels(
                x,
                y,
                width,
                height,
                glow::RGBA,
                glow::UNSIGNED_BYTE,
                PixelPackData::Slice(Some(output)),
            ),
            GlReadbackBuffer::F32(output) => {
                let mut bytes = vec![0_u8; output.len() * std::mem::size_of::<f32>()];
                state.gl.read_pixels(
                    x,
                    y,
                    width,
                    height,
                    glow::RGBA,
                    glow::FLOAT,
                    PixelPackData::Slice(Some(&mut bytes)),
                );
                for (value, chunk) in output.iter_mut().zip(bytes.chunks_exact(4)) {
                    *value = f32::from_ne_bytes([chunk[0], chunk[1], chunk[2], chunk[3]]);
                }
            }
        }
        state
            .gl
            .bind_framebuffer(glow::READ_FRAMEBUFFER, previous_framebuffer);
    }
    return true;
}
