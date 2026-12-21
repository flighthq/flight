//! flight-compiler: target-native

use std::collections::HashMap;
use std::sync::Arc;

use flight_log::{LogData, LogLevel, LogStateRef, LogValue, log_once};
use flight_node::NodeRef;

use crate::node_interaction_state::{is_node_focusable, is_node_hit_test_enabled};
use crate::types::{InteractionConnectGuard, InteractionHitEligibility, InteractionSignalName};

// flight-lint: allow(hidden-state) L13 interaction connect guard is module-level state matching TS pattern
static GUARD: std::sync::RwLock<Option<InteractionConnectGuard>> = std::sync::RwLock::new(None);

pub fn disable_interaction_guards() {
    set_interaction_connect_guard(None);
}

// flight-lint: allow(f64) D0: the injected flight-log clock returns millisecond timestamps
pub fn enable_interaction_guards(
    log_state: &LogStateRef,
    clock: Arc<dyn Fn() -> f64 + Send + Sync>,
) {
    let log_state = log_state.clone();
    set_interaction_connect_guard(Some(Arc::new(move |target, name| {
        warn_on_inert_interaction_target(&log_state, clock.as_ref(), target, name);
    })));
}

pub fn explain_interaction_hit_eligibility(node: &NodeRef) -> InteractionHitEligibility {
    return InteractionHitEligibility {
        eligible: is_node_hit_test_enabled(node),
        has_eligible_in_subtree: has_eligible_node_in_subtree(node),
    };
}

pub(crate) fn get_interaction_connect_guard() -> Option<InteractionConnectGuard> {
    return GUARD.read().unwrap().clone();
}

fn has_eligible_node_in_subtree(node: &NodeRef) -> bool {
    if is_node_hit_test_enabled(node) {
        return true;
    }
    let children: Option<Vec<NodeRef>> = {
        let n = node.read().unwrap();
        n.node_runtime().children.clone()
    };
    if let Some(children) = children {
        for child in &children {
            if has_eligible_node_in_subtree(child) {
                return true;
            }
        }
    }
    return false;
}

fn has_focusable_node_in_subtree(node: &NodeRef) -> bool {
    if is_node_focusable(node) {
        return true;
    }
    let children: Option<Vec<NodeRef>> = {
        let n = node.read().unwrap();
        n.node_runtime().children.clone()
    };
    if let Some(children) = children {
        for child in &children {
            if has_focusable_node_in_subtree(child) {
                return true;
            }
        }
    }
    return false;
}

// The TypeScript signal name (`onFocusIn`) a variant stands for.
fn interaction_signal_name_string(name: InteractionSignalName) -> String {
    let variant = format!("{name:?}");
    let mut chars = variant.chars();
    return match chars.next() {
        Some(first) => first.to_ascii_lowercase().to_string() + chars.as_str(),
        None => variant,
    };
}

pub fn set_interaction_connect_guard(guard: Option<InteractionConnectGuard>) {
    *GUARD.write().unwrap() = guard;
}

// flight-lint: allow(f64) D0: the injected flight-log clock returns millisecond timestamps
fn warn_interaction_once(log_state: &LogStateRef, now_ms: f64, key: &str, message: String) {
    let mut record = HashMap::new();
    record.insert("message".to_string(), LogValue::Str(message));
    log_once(
        log_state,
        now_ms,
        key,
        LogLevel::Warn,
        LogData::Record(record).into(),
        Some("interaction".to_string()),
    );
}
// flight-lint: allow(f64) D0: the injected flight-log clock returns millisecond timestamps
fn warn_on_inert_interaction_target(
    log_state: &LogStateRef,
    clock: &(dyn Fn() -> f64 + Send + Sync),
    target: &NodeRef,
    name: InteractionSignalName,
) {
    // Keyboard signals dispatch to the manager root regardless of eligibility, so they are exempt.
    if name == InteractionSignalName::OnKeyDown || name == InteractionSignalName::OnKeyUp {
        return;
    }
    // Focus signals dispatch from the focus manager based on `focusable`, not hit eligibility, so
    // they get the symmetric check: warn when nothing in the subtree is a focus stop.
    if name == InteractionSignalName::OnFocusIn || name == InteractionSignalName::OnFocusOut {
        if has_focusable_node_in_subtree(target) {
            return;
        }
        warn_interaction_once(
            log_state,
            clock(),
            "interaction:focus-listener-on-non-focusable",
            format!(
                "connectInteractionSignal('{}'): target has no focusable node in its subtree — call setNodeFocusable(node, true) so it can receive focus events",
                interaction_signal_name_string(name)
            ),
        );
        return;
    }
    if has_eligible_node_in_subtree(target) {
        return;
    }
    warn_interaction_once(
        log_state,
        clock(),
        "interaction:listener-on-inert-node",
        format!(
            "connectInteractionSignal('{}'): target has no hit-testable node in its subtree — call setNodeHitTestEnabled(node, true) so it can receive pointer events",
            interaction_signal_name_string(name)
        ),
    );
}
