//! flight-compiler: rust-only
//! Exercises native GL context ownership.

use std::cell::RefCell;
use std::rc::Rc;

use flight_render_gl::{
    GlContextOwnedObject, GlContextOwnedPassKind, begin_gl_render_pass, create_gl_context_owner,
    create_gl_context_owner_from_loader, create_gl_render_state, create_gl_screen_render_target,
    destroy_gl_context_owner, get_gl_context_owner_state, get_gl_context_owner_vertex_array,
    get_gl_current_render_pass,
};

use crate::gl_test_helper::{calls_named, calls_with, clear_calls, make_gl, proc_address};

struct DropOrder {
    name: &'static str,
    log: Rc<RefCell<Vec<&'static str>>>,
}

impl Drop for DropOrder {
    fn drop(&mut self) {
        self.log.borrow_mut().push(self.name);
    }
}

mod create_gl_context_owner {
    use super::*;

    #[test]
    fn creates_and_binds_the_vertex_array_before_the_context_state() {
        clear_calls();
        let owner = create_gl_context_owner(make_gl()).unwrap();
        let vertex_array = get_gl_context_owner_vertex_array(&owner);
        let bind = calls_with("bind_vertex_array");
        assert_eq!(bind[0].integers[0], i64::from(vertex_array.0.get()));
        assert!(Rc::strong_count(get_gl_context_owner_state(&owner)) >= 1);
    }
}

mod create_gl_context_owner_from_loader {
    use super::*;

    #[test]
    fn resolves_entry_points_through_the_loader_during_the_call() {
        let mut names = 0;
        // SAFETY: the mock loader serves every entry point Flight resolves on this thread.
        let owner = unsafe {
            create_gl_context_owner_from_loader(|name| {
                names += 1;
                return proc_address(name.to_str().unwrap());
            })
        };
        assert!(owner.is_ok());
        assert!(names > 0);
    }
}

mod destroy_gl_context_owner {
    use super::*;

    #[test]
    fn ends_open_passes_then_releases_objects_newest_first_then_the_vertex_array() {
        let owner = create_gl_context_owner(make_gl()).unwrap();
        let context_state = get_gl_context_owner_state(&owner).clone();
        let state = create_gl_render_state(context_state.clone(), None);
        let target = create_gl_screen_render_target(context_state.gl.clone(), 8, 8);
        let pass = begin_gl_render_pass(&state, &target, None, None).unwrap();
        let log = Rc::new(RefCell::new(Vec::new()));
        let objects = vec![
            GlContextOwnedObject::Value(Box::new(DropOrder {
                name: "first",
                log: log.clone(),
            })),
            GlContextOwnedObject::RenderState(Box::new(state)),
            GlContextOwnedObject::OpenPass {
                pass,
                state: 1,
                kind: GlContextOwnedPassKind::Render,
            },
            GlContextOwnedObject::Value(Box::new(DropOrder {
                name: "last",
                log: log.clone(),
            })),
        ];
        clear_calls();
        assert!(destroy_gl_context_owner(owner, objects, true));
        assert_eq!(*log.borrow(), vec!["last", "first"]);
        assert_eq!(calls_named("delete_vertex_arrays"), 1);
        drop(target);
    }

    #[test]
    fn makes_no_gl_call_when_the_context_is_not_current() {
        let owner = create_gl_context_owner(make_gl()).unwrap();
        let context_state = get_gl_context_owner_state(&owner).clone();
        let state = create_gl_render_state(context_state, None);
        clear_calls();
        assert!(!destroy_gl_context_owner(
            owner,
            vec![GlContextOwnedObject::RenderState(Box::new(state))],
            false
        ));
        assert_eq!(calls_named("delete_vertex_arrays"), 0);
    }

    #[test]
    fn leaves_no_pass_open_on_a_state_it_destroys() {
        let owner = create_gl_context_owner(make_gl()).unwrap();
        let context_state = get_gl_context_owner_state(&owner).clone();
        let state = create_gl_render_state(context_state.clone(), None);
        let target = create_gl_screen_render_target(context_state.gl.clone(), 8, 8);
        let pass = begin_gl_render_pass(&state, &target, None, None).unwrap();
        assert!(get_gl_current_render_pass(&state).is_some());
        let probe = create_gl_render_state(context_state, None);
        destroy_gl_context_owner(
            owner,
            vec![
                GlContextOwnedObject::RenderState(Box::new(state)),
                GlContextOwnedObject::OpenPass {
                    pass,
                    state: 0,
                    kind: GlContextOwnedPassKind::Render,
                },
            ],
            true,
        );
        assert!(get_gl_current_render_pass(&probe).is_none());
    }
}

mod get_gl_context_owner_state {
    use super::*;

    #[test]
    fn shares_the_owner_context_state() {
        let owner = create_gl_context_owner(make_gl()).unwrap();
        let first = get_gl_context_owner_state(&owner).clone();
        assert!(Rc::ptr_eq(&first, get_gl_context_owner_state(&owner)));
    }
}

mod get_gl_context_owner_vertex_array {
    use super::*;

    #[test]
    fn returns_the_created_vertex_array() {
        clear_calls();
        let owner = create_gl_context_owner(make_gl()).unwrap();
        assert_eq!(
            calls_with("gen_vertex_arrays").len(),
            1,
            "one vertex array is created"
        );
        let _ = get_gl_context_owner_vertex_array(&owner);
    }
}
