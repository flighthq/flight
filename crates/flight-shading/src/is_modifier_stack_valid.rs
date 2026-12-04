//! flight-compiler: target-native

// flight-lint: allow-file(contract-vocabulary) D16 open Modifier family uses ModifierRef for heterogeneous stacks

use crate::contract::{ModifierRef, ModifierRegistry, get_unregistered_modifier_kinds};

pub fn is_modifier_stack_valid(registry: &ModifierRegistry, stack: &[ModifierRef]) -> bool {
    let mut unregistered = Vec::new();
    get_unregistered_modifier_kinds(&mut unregistered, registry, stack);
    return unregistered.is_empty();
}
