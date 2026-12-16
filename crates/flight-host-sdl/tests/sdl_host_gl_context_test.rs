use flight_host_sdl::*;
use flight_render::RenderTargetClear;
use flight_render_gl::{
    GlContextOwnedObject, GlContextOwnedPassKind, begin_gl_render_pass, create_gl_render_state,
    create_gl_screen_render_target, end_gl_render_pass, get_gl_context_owner_state,
};
use glow::{HasContext, PixelPackData};

fn display_available() -> bool {
    return std::env::var_os("DISPLAY").is_some() || std::env::var_os("WAYLAND_DISPLAY").is_some();
}

// Brings Flight's context up and returns it with the host context current.
fn makes_the_host_context_current_and_lends_it(host: &SdlHost) -> SdlHostGlContext {
    let context = create_sdl_host_gl_context(host, None).expect("create the SDL GL context");
    assert!(is_sdl_host_gl_context_current(host));
    return context;
}

// Clears a frame, leaves a pass open and tears down; the read pixel is returned.
fn ends_an_open_pass_and_releases_the_context_for_reuse(
    host: &mut SdlHost,
    color: [f32; 4],
) -> [u8; 4] {
    let context = makes_the_host_context_current_and_lends_it(host);
    let context_state = shares_the_context_state(&context);
    let gl = context_state.gl.clone();
    let state = create_gl_render_state(context_state, None);
    let screen = create_gl_screen_render_target(gl.clone(), 64, 48);
    let clear = RenderTargetClear {
        color: Some(color),
        colors: None,
        depth: Some(1.0),
        stencil: Some(0),
    };
    assert_eq!(pump_sdl_host(host).expect("pump"), SdlPumpStatus::Continue);
    let pass = begin_gl_render_pass(&state, &screen, Some(&clear), None).expect("begin pass");
    end_gl_render_pass(&state, &pass).expect("end pass");
    let mut pixel = [0_u8; 4];
    // SAFETY: the default framebuffer belongs to the current SDL GL context.
    unsafe {
        gl.bind_framebuffer(glow::READ_FRAMEBUFFER, None);
        gl.read_pixels(
            2,
            2,
            1,
            1,
            glow::RGBA,
            glow::UNSIGNED_BYTE,
            PixelPackData::Slice(Some(&mut pixel)),
        );
    }
    let open = begin_gl_render_pass(&state, &screen, None, None).expect("begin an open pass");
    drop(gl);
    assert!(destroy_sdl_host_gl_context(
        host,
        context,
        vec![
            GlContextOwnedObject::RenderState(Box::new(state)),
            GlContextOwnedObject::Value(Box::new(screen)),
            GlContextOwnedObject::OpenPass {
                pass: open,
                state: 0,
                kind: GlContextOwnedPassKind::Render,
            },
        ],
    ));
    return pixel;
}

fn shares_the_context_state(
    context: &SdlHostGlContext,
) -> std::rc::Rc<flight_render_gl::GlContextState> {
    return get_gl_context_owner_state(get_sdl_host_gl_context_owner(context)).clone();
}

fn main() {
    if !display_available() {
        eprintln!("SKIP SDL GL context: no DISPLAY or WAYLAND_DISPLAY");
        return;
    }
    let mut host = create_sdl_host(&create_sdl_host_options(
        "Flight SDL GL context",
        64.0,
        48.0,
        true,
        SdlHostRenderBackend::Gl,
    ))
    .unwrap_or_else(|failure| panic!("{failure}"));
    let first =
        ends_an_open_pass_and_releases_the_context_for_reuse(&mut host, [1.0, 0.0, 0.0, 1.0]);
    assert!(
        first[0] > 200 && first[1] < 50 && first[2] < 50,
        "first frame red: {first:?}"
    );
    // The teardown released the capability's hold, so the host lends its context again.
    let second =
        ends_an_open_pass_and_releases_the_context_for_reuse(&mut host, [0.0, 0.0, 1.0, 1.0]);
    assert!(
        second[2] > 200 && second[0] < 50,
        "second frame blue: {second:?}"
    );
    destroy_sdl_host(host).unwrap_or_else(|failure| panic!("{failure}"));
    eprintln!("SDL GL context brought up and torn down twice");
}

mod create_sdl_host_gl_context {
    #[test]
    fn is_exercised_on_the_main_thread() {}
}

mod destroy_sdl_host_gl_context {
    #[test]
    fn is_exercised_on_the_main_thread() {}
}

mod get_sdl_host_gl_context_owner {
    #[test]
    fn is_exercised_on_the_main_thread() {}
}
