//! flight-compiler: target-native

use std::cell::RefCell;
use std::sync::{Arc, Mutex};

use flight_layout::*;

thread_local! {
    static GUARD_CALLS: RefCell<Vec<LayoutResolutionExplanation>> = RefCell::new(Vec::new());
}

fn test_warn(explanation: &LayoutResolutionExplanation) {
    GUARD_CALLS.with(|c| c.borrow_mut().push(explanation.clone()));
}

mod enable_layout_guards {
    use super::*;

    #[test]
    fn warns_with_the_structured_explanation_for_a_silent_sentinel() {
        GUARD_CALLS.with(|c| c.borrow_mut().clear());
        let mut state = create_layout_state();
        super::enable_layout_guards(&mut state, test_warn);
        let root = LayoutNode {
            container_style: ContainerStyle::None,
            item_style: ItemStyle::None,
            kind: "acme.Root".to_string(),
            parent_index: -1,
        };
        let tree = LayoutTree { nodes: vec![root] };
        let mut out = vec![0.0_f32; 3];
        resolve_layout_tree(&mut out, &mut state, &tree, &[0.0_f64; 2], 100.0, 100.0);
        GUARD_CALLS.with(|c| {
            let calls = c.borrow();
            assert_eq!(calls.len(), 1);
            assert_eq!(calls[0].kind, LayoutResolutionFailureKind::OutputTooSmall);
        });
    }
}

mod enable_layout_guards_with {
    use super::*;

    fn resolve_too_small(state: &mut LayoutState) {
        let root = LayoutNode {
            container_style: ContainerStyle::None,
            item_style: ItemStyle::None,
            kind: "acme.Root".to_string(),
            parent_index: -1,
        };
        let tree = LayoutTree { nodes: vec![root] };
        let mut out = vec![0.0_f32; 3];
        resolve_layout_tree(&mut out, state, &tree, &[0.0_f64; 2], 100.0, 100.0);
    }

    fn counting(count: &Arc<Mutex<i32>>) -> LayoutResolutionCallback {
        let count = count.clone();
        return Arc::new(move |explanation: &LayoutResolutionExplanation| {
            assert_eq!(
                explanation.kind,
                LayoutResolutionFailureKind::OutputTooSmall
            );
            *count.lock().unwrap() += 1;
        });
    }

    #[test]
    fn each_state_warns_only_its_own_callback() {
        let first_count = Arc::new(Mutex::new(0));
        let second_count = Arc::new(Mutex::new(0));
        let mut first = create_layout_state();
        let mut second = create_layout_state();
        super::enable_layout_guards_with(&mut first, counting(&first_count));
        super::enable_layout_guards_with(&mut second, counting(&second_count));

        resolve_too_small(&mut first);
        resolve_too_small(&mut first);
        resolve_too_small(&mut second);
        assert_eq!(*first_count.lock().unwrap(), 2);
        assert_eq!(*second_count.lock().unwrap(), 1);
    }

    #[test]
    fn replaces_the_guard_of_either_form_and_drops_the_prior_callback() {
        GUARD_CALLS.with(|c| c.borrow_mut().clear());
        let count = Arc::new(Mutex::new(0));
        let mut state = create_layout_state();
        enable_layout_guards(&mut state, test_warn);
        let callback = counting(&count);
        super::enable_layout_guards_with(&mut state, callback.clone());
        resolve_too_small(&mut state);
        assert_eq!(*count.lock().unwrap(), 1);
        GUARD_CALLS.with(|c| assert!(c.borrow().is_empty()));

        enable_layout_guards(&mut state, test_warn);
        assert_eq!(Arc::strong_count(&callback), 1);
        resolve_too_small(&mut state);
        assert_eq!(*count.lock().unwrap(), 1);
        GUARD_CALLS.with(|c| assert_eq!(c.borrow().len(), 1));
    }

    #[test]
    fn dropping_the_state_drops_the_callback() {
        let count = Arc::new(Mutex::new(0));
        let callback = counting(&count);
        let mut state = create_layout_state();
        super::enable_layout_guards_with(&mut state, callback.clone());
        assert_eq!(Arc::strong_count(&callback), 2);
        drop(state);
        assert_eq!(Arc::strong_count(&callback), 1);
    }
}
