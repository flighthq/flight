//! flight-compiler: target-native

// flight-lint: allow-file(contract-vocabulary) D17 bring-up reports the host or GL refusal as text, like create_gl_context

//! Flight drawing over an SDL host's GL context: the context made current, the host surface, the
//! context the host's GL capability lends, and Flight's context owner over it, brought up and torn
//! down in one fixed order.

use flight_host::GlContext;
use flight_render_gl::{
    GlContextOwnedObject, GlContextOwner, create_gl_context, create_gl_context_owner,
    destroy_gl_context_owner,
};
use flight_surface::{GlContextOptions, SurfaceRef};

use crate::{
    SdlHost, create_sdl_host_surface, explain_sdl_host_failure, get_sdl_host_gl_capability,
    make_sdl_host_gl_context_current,
};

/// Flight's drawing state over one SDL host's GL context.
pub struct SdlHostGlContext {
    owner: GlContextOwner,
    context: GlContext,
    surface: SurfaceRef,
}

/// Makes the host's GL context current, acquires it through the host's GL capability with
/// `options`, and creates Flight's context owner over it. Fails for a host without the GL backend
/// or a context the host refuses to lend; nothing stays acquired on failure.
pub fn create_sdl_host_gl_context(
    host: &SdlHost,
    options: Option<&GlContextOptions>,
) -> Result<SdlHostGlContext, String> {
    make_sdl_host_gl_context_current(host).map_err(|failure| explain_sdl_host_failure(&failure))?;
    let capability = get_sdl_host_gl_capability(host)
        .ok_or_else(|| "the SDL host exposes no GL capability".to_string())?;
    let surface = create_sdl_host_surface(host);
    let Some(context) = (capability.acquire)(&surface, options) else {
        return Err("the SDL host refused to lend its GL context".to_string());
    };
    // SAFETY: the host made this exact context current on its creator thread above.
    let created = unsafe { create_gl_context(&context) }.and_then(create_gl_context_owner);
    let owner = match created {
        Ok(owner) => owner,
        Err(error) => {
            drop(context);
            (capability.release)(&surface);
            return Err(error);
        }
    };
    return Ok(SdlHostGlContext {
        owner,
        context,
        surface,
    });
}

/// Tears down `context` and the objects lent through it, listed in creation order: with the host's
/// GL context made current, open passes end, render states are destroyed and objects dropped
/// newest first, then Flight's vertex array and context state go, the lent context is dropped and
/// the capability's hold on the surface released. The SDL host itself stays open. Returns whether
/// the context could be made current; without it no GL call is made.
pub fn destroy_sdl_host_gl_context(
    host: &SdlHost,
    context: SdlHostGlContext,
    objects: Vec<GlContextOwnedObject>,
) -> bool {
    let SdlHostGlContext {
        owner,
        context,
        surface,
    } = context;
    let current = make_sdl_host_gl_context_current(host).is_ok();
    destroy_gl_context_owner(owner, objects, current);
    drop(context);
    if let Some(capability) = get_sdl_host_gl_capability(host) {
        let release = capability.release.clone();
        let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| release(&surface)));
    }
    drop(surface);
    return current;
}

/// Flight's context owner over the host's GL context.
pub fn get_sdl_host_gl_context_owner(context: &SdlHostGlContext) -> &GlContextOwner {
    return &context.owner;
}
