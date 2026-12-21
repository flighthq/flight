//! flight-compiler: rust-only
//! Native GL ownership and teardown use glow.

// flight-lint: allow-file(contract-vocabulary) D17 a context owner holds the native glow context, its vertex array and type-erased objects lent through it

//! Flight's ownership of one current native GL context. A context owner holds the context state,
//! the vertex array core-profile GL needs bound before Flight draws, and tears down everything
//! Flight lent through the context in one fixed order. It never presents or destroys the native
//! context itself; whoever made the context current keeps that.

use std::any::Any;
use std::ffi::{CString, c_void};
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::rc::Rc;

use glow::{HasContext, NativeVertexArray};

use flight_render::RenderProxies2D;

use crate::{
    GlContextState, GlRenderPass, GlRenderState, create_gl_context_state, destroy_gl_render_state,
    end_gl_cube_render_face, end_gl_render_pass,
};

/// The state Flight creates over one current native GL context.
pub struct GlContextOwner {
    context_state: Rc<GlContextState>,
    vertex_array: NativeVertexArray,
}

/// How an open pass ends at teardown.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GlContextOwnedPassKind {
    /// A render or effect pass, ended with `end_gl_render_pass`.
    Render,
    /// A cube face pass, ended with `end_gl_cube_render_face`.
    CubeFace,
}

/// One object lent through a context owner, listed in creation order for
/// [`destroy_gl_context_owner`].
pub enum GlContextOwnedObject {
    /// A render state; it is destroyed before it is dropped.
    RenderState(Box<GlRenderState>),
    /// A pass still open on the render state at `state`, an index into the same list.
    OpenPass {
        pass: GlRenderPass,
        state: usize,
        kind: GlContextOwnedPassKind,
    },
    /// Any other Flight GL object; it is only dropped.
    Value(Box<dyn Any>),
}

/// Creates the owner over `gl`, which must be current on this thread: creates and binds the
/// vertex array core-profile GL needs, then the context state.
// flight-lint: allow(conform-extra) D17: native hosts own the glow context Flight draws through; the browser owns a TS WebGL context
pub fn create_gl_context_owner(gl: Rc<glow::Context>) -> Result<GlContextOwner, String> {
    // SAFETY: the caller guarantees `gl` is current on this thread.
    let vertex_array = unsafe { gl.create_vertex_array() }?;
    // SAFETY: the vertex array was just created on this current context.
    unsafe { gl.bind_vertex_array(Some(vertex_array)) };
    let context_state = match create_gl_context_state(gl.clone()) {
        Ok(context_state) => context_state,
        Err(error) => {
            // SAFETY: the vertex array belongs to this call alone.
            unsafe { gl.delete_vertex_array(vertex_array) };
            return Err(error);
        }
    };
    return Ok(GlContextOwner {
        context_state,
        vertex_array,
    });
}

/// Creates the owner over the native context the caller has made current on this thread,
/// resolving GL entry points through `get_proc_address`, which is called only during this call.
///
/// # Safety
///
/// A native GL context must be current on this thread, and `get_proc_address` must return
/// ABI-correct entry points for it that stay valid for the context's lifetime.
// flight-lint: allow(conform-extra) D17: native hosts load their own GL entry points; the browser supplies a TS WebGL context
pub unsafe fn create_gl_context_owner_from_loader(
    mut get_proc_address: impl FnMut(&std::ffi::CStr) -> *const c_void,
) -> Result<GlContextOwner, String> {
    let gl = catch_unwind(AssertUnwindSafe(|| {
        // SAFETY: the caller guarantees a current context and a correct loader.
        return unsafe {
            glow::Context::from_loader_function(|name| {
                let name = CString::new(name).expect("a GL entry-point name has no NUL");
                return get_proc_address(&name);
            })
        };
    }))
    .map_err(|_| return "the GL entry-point loader panicked".to_string())?;
    return create_gl_context_owner(Rc::new(gl));
}

/// Tears down an owner and the objects lent through it, listed in creation order. With the
/// context `current`, each open pass ends through its render state first; then, newest first,
/// render states are destroyed and every object dropped; then the vertex array is deleted and the
/// context state dropped. Without the context current no GL call is made and objects are only
/// dropped. A panic in one step is contained and the rest of the teardown still runs. Returns
/// `current`.
// flight-lint: allow(conform-extra) D17: native hosts own the glow context Flight draws through; the browser owns a TS WebGL context
pub fn destroy_gl_context_owner(
    owner: GlContextOwner,
    mut objects: Vec<GlContextOwnedObject>,
    current: bool,
) -> bool {
    let GlContextOwner {
        context_state,
        vertex_array,
    } = owner;
    if current {
        end_gl_context_owned_passes(&objects);
    }
    while let Some(object) = objects.pop() {
        if current && let GlContextOwnedObject::RenderState(mut state) = object {
            let _ = catch_unwind(AssertUnwindSafe(|| {
                let mut proxies = RenderProxies2D::<GlRenderState>::default();
                destroy_gl_render_state(&mut state, &mut proxies);
            }));
            let _ = catch_unwind(AssertUnwindSafe(move || drop(state)));
            continue;
        }
        let _ = catch_unwind(AssertUnwindSafe(move || drop(object)));
    }
    if current {
        let gl = context_state.gl.clone();
        // SAFETY: the context is current and nothing Flight lent still binds the vertex array.
        let _ = catch_unwind(AssertUnwindSafe(move || unsafe {
            gl.delete_vertex_array(vertex_array)
        }));
    }
    drop(context_state);
    return current;
}

fn end_gl_context_owned_passes(objects: &[GlContextOwnedObject]) {
    for object in objects {
        let GlContextOwnedObject::OpenPass { pass, state, kind } = object else {
            continue;
        };
        let Some(GlContextOwnedObject::RenderState(state)) = objects.get(*state) else {
            continue;
        };
        let _ = catch_unwind(AssertUnwindSafe(|| match kind {
            GlContextOwnedPassKind::CubeFace => end_gl_cube_render_face(state, pass),
            GlContextOwnedPassKind::Render => end_gl_render_pass(state, pass),
        }));
    }
}

/// The context state of an owner.
// flight-lint: allow(conform-extra) D17: native hosts own the glow context Flight draws through; the browser owns a TS WebGL context
pub fn get_gl_context_owner_state(owner: &GlContextOwner) -> &Rc<GlContextState> {
    return &owner.context_state;
}

/// The vertex array an owner created and bound for Flight's draws.
// flight-lint: allow(conform-extra) D17: native hosts own the glow context Flight draws through; the browser owns a TS WebGL context
pub fn get_gl_context_owner_vertex_array(owner: &GlContextOwner) -> NativeVertexArray {
    return owner.vertex_array;
}
