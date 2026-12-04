//! flight-compiler: target-native

// flight-lint: allow-file(contract-vocabulary) D16 open Modifier family uses ModifierRef for heterogeneous stacks

use std::sync::PoisonError;

use crate::contract::{ModifierKind, ModifierRef, ModifierRegistry, resolve_modifier};

// flight-lint: allow(conform-params) D24 caller-owned computed output: out is first, required, cleared and refilled in first-seen order
pub fn get_unregistered_modifier_kinds(
    out: &mut Vec<ModifierKind>,
    registry: &ModifierRegistry,
    stack: &[ModifierRef],
) {
    out.clear();
    for modifier in stack {
        let modifier = modifier.read().unwrap_or_else(PoisonError::into_inner);
        let kind = &modifier.modifier_fields().kind;
        if resolve_modifier(registry, kind).is_some() || out.contains(kind) {
            continue;
        }
        out.push(kind.clone());
    }
}
