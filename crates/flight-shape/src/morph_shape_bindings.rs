//! flight-compiler: target-native
//! Retained binding snapshots belong to one live shape and one command layout.

use std::sync::{Arc, RwLock, Weak};

use flight_entity::Ref;
use flight_node::contract::Node;
use flight_path::PathMorph;

use crate::morph_shape::resample_morph_shape_data;
use crate::types::{MorphShape, MorphShapePaintBinding, MorphShapePathBinding, ShapeCommandToken};

/// A reusable snapshot. Saving does not keep its owner alive.
pub struct MorphShapeBindingSnapshot<T> {
    owner: Weak<RwLock<MorphShape>>,
    layout: Vec<(String, usize)>,
    values: Vec<T>,
}

// flight-lint: allow(f64) The command stream encodes arities as JS numbers.
fn command_layout(commands: &[ShapeCommandToken]) -> Option<Vec<(String, usize)>> {
    let mut cursor = 0_usize;
    let mut layout = Vec::new();
    while cursor < commands.len() {
        let key = commands[cursor].as_str()?;
        let arity = commands.get(cursor + 1)?.as_number()?;
        if !arity.is_finite()
            || arity < 0.0
            || arity.fract() != 0.0
            || arity > commands.len() as f64
        {
            return None;
        }
        let arity = arity as usize;
        let minimum_arity = match key {
            "beginFill" => 1,
            "beginTextureFill" | "lineTextureStyle" => 2,
            "drawPath" => 3,
            "beginGradientFill" | "lineStyle" => 7,
            "lineGradientStyle" => 13,
            _ => 0,
        };
        if arity < minimum_arity {
            return None;
        }
        cursor = cursor.checked_add(2)?.checked_add(arity)?;
        if cursor > commands.len() {
            return None;
        }
        layout.push((key.to_string(), arity));
    }
    Some(layout)
}

/// Counts bindings without exposing the mutable storage.
// flight-lint: allow(conform-extra) Rust snapshots hide storage that TypeScript exposes as readonly values.
pub fn get_morph_shape_binding_count<T>(snapshot: &MorphShapeBindingSnapshot<T>) -> usize {
    snapshot.values.len()
}

fn matches_snapshot<T>(
    shape: &Ref<MorphShape>,
    commands: &[ShapeCommandToken],
    snapshot: &MorphShapeBindingSnapshot<T>,
) -> bool {
    snapshot.owner.ptr_eq(&Arc::downgrade(shape))
        && command_layout(commands).as_ref() == Some(&snapshot.layout)
}

fn refresh(shape: &mut MorphShape) {
    resample_morph_shape_data(&mut shape.data);
    // Publish the same two revisions as invalidate_content while holding the write lock.
    let runtime = shape.node_runtime_mut();
    runtime.local_content_id = runtime.local_content_id.wrapping_add(1);
    runtime.local_bounds_id = runtime.local_bounds_id.wrapping_add(1);
}

/// Restores compatible paint bindings and samples them at the current progress.
pub fn restore_morph_shape_paint_bindings(
    shape: &Ref<MorphShape>,
    snapshot: &MorphShapeBindingSnapshot<MorphShapePaintBinding>,
) -> bool {
    let mut guard = shape
        .write()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    if !matches_snapshot(shape, &guard.data.commands, snapshot) {
        return false;
    }
    guard.data.paint_bindings.clone_from(&snapshot.values);
    refresh(&mut guard);
    true
}

/// Restores compatible path bindings and samples them at the current progress.
pub fn restore_morph_shape_path_bindings(
    shape: &Ref<MorphShape>,
    snapshot: &MorphShapeBindingSnapshot<MorphShapePathBinding>,
) -> bool {
    let mut guard = shape
        .write()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    if !matches_snapshot(shape, &guard.data.commands, snapshot) {
        return false;
    }
    if !snapshot.values.iter().any(|binding| {
        Arc::ptr_eq(&binding.path, &guard.data.path)
            && Arc::ptr_eq(&binding.morph, &guard.data.morph)
    }) {
        return false;
    }
    guard.data.path_bindings.clone_from(&snapshot.values);
    refresh(&mut guard);
    true
}

/// Saves the paint bindings if the command layout is valid.
pub fn save_morph_shape_paint_bindings(
    shape: &Ref<MorphShape>,
) -> Option<MorphShapeBindingSnapshot<MorphShapePaintBinding>> {
    let guard = shape
        .read()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    Some(MorphShapeBindingSnapshot {
        owner: Arc::downgrade(shape),
        layout: command_layout(&guard.data.commands)?,
        values: guard.data.paint_bindings.clone(),
    })
}

/// Saves the path bindings if the command layout is valid.
pub fn save_morph_shape_path_bindings(
    shape: &Ref<MorphShape>,
) -> Option<MorphShapeBindingSnapshot<MorphShapePathBinding>> {
    let guard = shape
        .read()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    Some(MorphShapeBindingSnapshot {
        owner: Arc::downgrade(shape),
        layout: command_layout(&guard.data.commands)?,
        values: guard.data.path_bindings.clone(),
    })
}

/// Replaces the primary binding without replacing its live path or changing progress.
pub fn set_morph_shape_primary_morph(shape: &Ref<MorphShape>, morph: &Ref<PathMorph>) -> bool {
    let mut shape = shape
        .write()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    if command_layout(&shape.data.commands).is_none() {
        return false;
    }
    let path = shape.data.path.clone();
    let Some(primary) = shape
        .data
        .path_bindings
        .iter_mut()
        .find(|binding| Arc::ptr_eq(&binding.path, &path))
    else {
        return false;
    };
    primary.morph = morph.clone();
    shape.data.morph = morph.clone();
    refresh(&mut shape);
    true
}
