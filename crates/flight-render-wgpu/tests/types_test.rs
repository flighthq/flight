//! flight-compiler: rust-only
//! Checks native flag bit widths and integer precision.

mod wgpu_flags {
    use flight_render_wgpu::{
        WGPU_BUFFER_USAGE, WGPU_COLOR_WRITE, WGPU_MAP_MODE, WGPU_SHADER_STAGE, WGPU_TEXTURE_USAGE,
    };

    #[test]
    fn exposes_typescript_flag_names_and_bits() {
        assert_eq!(
            WGPU_BUFFER_USAGE,
            &[
                ("COPY_DST", 0x0008),
                ("COPY_SRC", 0x0004),
                ("INDEX", 0x0010),
                ("INDIRECT", 0x0100),
                ("MAP_READ", 0x0001),
                ("MAP_WRITE", 0x0002),
                ("QUERY_RESOLVE", 0x0200),
                ("STORAGE", 0x0080),
                ("UNIFORM", 0x0040),
                ("VERTEX", 0x0020),
            ]
        );
        assert_eq!(
            WGPU_COLOR_WRITE,
            &[
                ("ALL", 15),
                ("ALPHA", 8),
                ("BLUE", 4),
                ("GREEN", 2),
                ("RED", 1)
            ]
        );
        assert_eq!(WGPU_MAP_MODE, &[("READ", 1), ("WRITE", 2)]);
        assert_eq!(
            WGPU_SHADER_STAGE,
            &[("COMPUTE", 4), ("FRAGMENT", 2), ("VERTEX", 1)]
        );
        assert_eq!(
            WGPU_TEXTURE_USAGE,
            &[
                ("COPY_DST", 2),
                ("COPY_SRC", 1),
                ("RENDER_ATTACHMENT", 16),
                ("STORAGE_BINDING", 8),
                ("TEXTURE_BINDING", 4),
            ]
        );
    }
}

mod wgpu_velocity_context {
    use flight_render_wgpu::WgpuVelocityContext;
    use flight_velocity::create_velocity_field;

    use crate::support::*;

    #[test]
    fn carries_a_u32_device_size_beyond_f32_precision_exactly() {
        // 16777217 device pixels has no f32 value: an f32 lane would hold 16777216, and the
        // clip-space mapping of the last pixel column would land on +1 instead of inside it.
        let mut state = create_wgpu_render_state_for_test(None);
        let field = create_velocity_field();
        let device_width = 16_777_217_u32;
        let ctx = WgpuVelocityContext {
            state: &mut state,
            field: &field,
            width: f64::from(device_width),
            height: 1.0,
            pixel_ratio: 1.0,
        };
        assert_eq!(ctx.width, 16_777_217.0);
        assert!((16_777_216.0 / ctx.width) * 2.0 - 1.0 < 1.0);
    }
}
