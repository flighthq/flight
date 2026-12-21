//! flight-compiler: target-native

//! Nine-slice command-stream rewriting (TS `scale9ShapeCommands.ts`).

use flight_geometry::Rectangle;
use std::sync::Arc;

use crate::types::*;

/// Snapshots local grid coordinates and unscaled bounds. The fixed borders shrink
/// proportionally only when the target cannot fit them. Matches the renderer mappers.
// flight-lint: allow(f64) Shape coordinates and axis scales use the f64 geometry lane.
pub fn create_shape_scale9_mapper_from_grid(
    bounds: &Rectangle,
    grid: &Rectangle,
    scale_x: f64,
    scale_y: f64,
) -> Option<ShapeScale9Mapper> {
    let axis = |start: f64, span: f64, extent: f64, scale: f64| -> Option<Scale9Mapper> {
        let size = extent * scale;
        if !size.is_finite()
            || !start.is_finite()
            || !span.is_finite()
            || start < 0.0
            || span <= 0.0
            || start + span > extent
            || size <= 0.0
        {
            return None;
        }
        let fixed = extent - span;
        let border_scale = if size < fixed { size / fixed } else { 1.0 };
        let middle = (size - fixed).max(0.0);
        Some(Arc::new(move |pos| {
            if pos <= start {
                pos * border_scale
            } else if pos >= start + span {
                (pos - span) * border_scale + middle
            } else {
                start * border_scale + middle * (pos - start) / span
            }
        }))
    };
    Some(ShapeScale9Mapper {
        map_x: axis(grid.x, grid.width, bounds.width, scale_x)?,
        map_y: axis(grid.y, grid.height, bounds.height, scale_y)?,
        grid: Some(ShapeScale9Grid {
            x: grid.x,
            y: grid.y,
            width: grid.width,
            height: grid.height,
        }),
    })
}

/// The registered nine-slice paint handlers by paint command key (TS
/// `getScale9ShapePaintCommands`).
// flight-lint: allow(conform-params) D5: the caller-owned registry replaces the TS module table
pub fn get_scale9_shape_paint_commands(
    state: &ShapeBoundsStateRef,
) -> Vec<(String, Scale9ShapePaintRemap)> {
    return state.read().unwrap().scale9_paint_commands.clone();
}

/// Whether the paint split strategy is installed (TS `hasScale9ShapePaintSplit`).
// flight-lint: allow(conform-params) D5: the caller-owned registry replaces the TS module table
pub fn has_scale9_shape_paint_split(state: &ShapeBoundsStateRef) -> bool {
    return state.read().unwrap().scale9_paint_split.is_some();
}

fn map_number(out: &mut [ShapeCommandToken], index: usize, mapper: &Scale9Mapper) {
    if let Some(value) = out.get_mut(index).and_then(|token| token.as_number()) {
        out[index] = ShapeCommandToken::Number((mapper)(value));
    }
}

/// Rewrites a command stream through a nine-slice mapper (TS `mapScale9ShapeCommands`); `out` may
/// alias `source`. A command outside the built-in vocabulary is remapped by the rule registered for
/// it on `state` (the shape's caller-owned registry); with no state or no rule it keeps its arguments.
/// When paint mapping is registered on `state` (`register_scale9_shape_paint_commands`), geometry
/// under a gradient or texture paint is first split at the mapper's grid; otherwise paint passes
/// through and `explain_scale9_shape_paint` says why.
// flight-lint: allow(conform-params) D5: the caller-owned registry replaces the TS module table
pub fn map_scale9_shape_commands(
    out: &mut Vec<ShapeCommandToken>,
    source: &[ShapeCommandToken],
    mapper: &ShapeScale9Mapper,
    state: Option<&ShapeBoundsStateRef>,
) {
    let (remaps, paint, paint_guard) = match state {
        Some(state) => {
            let guard = state.read().unwrap();
            let paint = guard
                .scale9_paint_split
                .clone()
                .map(|split| (split, guard.scale9_paint_commands.clone()));
            (
                Some(guard.scale9_commands.clone()),
                paint,
                guard.scale9_paint_guard.clone(),
            )
        }
        None => (None, None, None),
    };
    if let (Some(paint_guard), Some(state)) = (paint_guard, state) {
        paint_guard(source, mapper, state);
    }
    if !std::ptr::eq(out.as_slice(), source) {
        out.clear();
        out.extend_from_slice(source);
    }
    if let Some((split, handlers)) = paint {
        split(out, mapper, &handlers);
    }
    let mut index = 0;
    while index < out.len() {
        let key = out[index].as_str().unwrap_or("").to_string();
        let argument_count = out[index + 1].as_number().unwrap_or(0.0) as usize;
        match key.as_str() {
            "moveTo" | "lineTo" => {
                map_number(out, index + 2, &mapper.map_x);
                map_number(out, index + 3, &mapper.map_y);
            }
            "quadraticCurveTo" => {
                map_number(out, index + 2, &mapper.map_x);
                map_number(out, index + 3, &mapper.map_y);
                map_number(out, index + 4, &mapper.map_x);
                map_number(out, index + 5, &mapper.map_y);
            }
            "cubicCurveTo" => {
                map_number(out, index + 2, &mapper.map_x);
                map_number(out, index + 3, &mapper.map_y);
                map_number(out, index + 4, &mapper.map_x);
                map_number(out, index + 5, &mapper.map_y);
                map_number(out, index + 6, &mapper.map_x);
                map_number(out, index + 7, &mapper.map_y);
            }
            "drawRectangle" | "drawRoundedRectangle" => {
                let x = number_at(out, index + 2);
                let y = number_at(out, index + 3);
                let width = number_at(out, index + 4);
                let height = number_at(out, index + 5);
                let mapped_x = (mapper.map_x)(x);
                let mapped_y = (mapper.map_y)(y);
                out[index + 2] = ShapeCommandToken::Number(mapped_x);
                out[index + 3] = ShapeCommandToken::Number(mapped_y);
                out[index + 4] = ShapeCommandToken::Number((mapper.map_x)(x + width) - mapped_x);
                out[index + 5] = ShapeCommandToken::Number((mapper.map_y)(y + height) - mapped_y);
            }
            "drawEllipse" => {
                let center_x = number_at(out, index + 2);
                let center_y = number_at(out, index + 3);
                let radius_x = number_at(out, index + 4);
                let radius_y = number_at(out, index + 5);
                let left = (mapper.map_x)(center_x - radius_x);
                let right = (mapper.map_x)(center_x + radius_x);
                let top = (mapper.map_y)(center_y - radius_y);
                let bottom = (mapper.map_y)(center_y + radius_y);
                out[index + 2] = ShapeCommandToken::Number((left + right) / 2.0);
                out[index + 3] = ShapeCommandToken::Number((top + bottom) / 2.0);
                out[index + 4] = ShapeCommandToken::Number((right - left).abs() / 2.0);
                out[index + 5] = ShapeCommandToken::Number((bottom - top).abs() / 2.0);
            }
            "drawCircle" => {
                map_number(out, index + 2, &mapper.map_x);
                map_number(out, index + 3, &mapper.map_y);
            }
            "drawPath" => {
                let verbs = out[index + 2]
                    .as_numbers()
                    .map(|values| values.clone())
                    .unwrap_or_default();
                let data = out[index + 3]
                    .as_numbers()
                    .map(|values| values.clone())
                    .unwrap_or_default();
                let remapped = remap_path_data(&data, &verbs, mapper);
                out[index + 3] =
                    ShapeCommandToken::Numbers(ShapeCommandNumbers { values: remapped });
            }
            other => {
                let remap = remaps
                    .as_ref()
                    .and_then(|remaps| remaps.iter().find(|(entry, _)| entry == other));
                if let Some((_, remap)) = remap {
                    remap(out, index + 2, mapper);
                }
            }
        }
        index += argument_count + 2;
        let _ = &key;
    }
}

fn number_at(commands: &[ShapeCommandToken], index: usize) -> f64 {
    return commands
        .get(index)
        .and_then(|token| token.as_number())
        .unwrap_or(f64::NAN);
}

/// Registers how `map_scale9_shape_commands` remaps a command it has no built-in rule for (TS
/// `registerScale9ShapeCommand`): the nine-slice seam for opt-in command vocabularies such as the
/// triangle read path.
// flight-lint: allow(conform-params) D5: the caller-owned registry is an explicit parameter
pub fn register_scale9_shape_command(
    state: &ShapeBoundsStateRef,
    key: &str,
    remap: Scale9ShapeCommandRemap,
) {
    let mut guard = state.write().unwrap();
    guard.scale9_commands.retain(|(entry, _)| entry != key);
    guard.scale9_commands.push((key.to_string(), remap));
}

fn remap_path_data(source: &[f64], verbs: &[f64], mapper: &ShapeScale9Mapper) -> Vec<f64> {
    let mut out = source.to_vec();
    let mut data_index = 0;
    for verb in verbs {
        match *verb as u8 {
            1 | 2 => {
                out[data_index] = (mapper.map_x)(out[data_index]);
                out[data_index + 1] = (mapper.map_y)(out[data_index + 1]);
                data_index += 2;
            }
            3 => {
                out[data_index] = (mapper.map_x)(out[data_index]);
                out[data_index + 1] = (mapper.map_y)(out[data_index + 1]);
                out[data_index + 2] = (mapper.map_x)(out[data_index + 2]);
                out[data_index + 3] = (mapper.map_y)(out[data_index + 3]);
                data_index += 4;
            }
            4 | 5 => {
                out[data_index + 2] = (mapper.map_x)(out[data_index + 2]);
                out[data_index + 3] = (mapper.map_y)(out[data_index + 3]);
                data_index += 4;
            }
            6 => {
                out[data_index] = (mapper.map_x)(out[data_index]);
                out[data_index + 1] = (mapper.map_y)(out[data_index + 1]);
                out[data_index + 2] = (mapper.map_x)(out[data_index + 2]);
                out[data_index + 3] = (mapper.map_y)(out[data_index + 3]);
                out[data_index + 4] = (mapper.map_x)(out[data_index + 4]);
                out[data_index + 5] = (mapper.map_y)(out[data_index + 5]);
                data_index += 6;
            }
            _ => {}
        }
    }
    return out;
}

/// Sets or clears the nine-slice paint handler for `key` (TS `setScale9ShapePaintCommand`).
/// Applications register paint through `register_scale9_shape_paint_command`, which also installs
/// the split.
// flight-lint: allow(conform-params) D5: the caller-owned registry replaces the TS module table
pub fn set_scale9_shape_paint_command(
    state: &ShapeBoundsStateRef,
    key: &str,
    remap: Option<Scale9ShapePaintRemap>,
) {
    let mut guard = state.write().unwrap();
    guard
        .scale9_paint_commands
        .retain(|(entry, _)| entry != key);
    if let Some(remap) = remap {
        guard.scale9_paint_commands.push((key.to_string(), remap));
    }
}

/// Installs or clears the unmapped-paint guard (TS `setScale9ShapePaintGuard`), reached through
/// `enable_scale9_shape_paint_guards`.
// flight-lint: allow(conform-params) D5: the caller-owned registry replaces the TS module slot
pub fn set_scale9_shape_paint_guard(
    state: &ShapeBoundsStateRef,
    guard: Option<Scale9ShapePaintGuard>,
) {
    state.write().unwrap().scale9_paint_guard = guard;
}

/// Installs or clears the paint split strategy (TS `setScale9ShapePaintSplit`). The mapper tests
/// this one slot; while it is empty no slicing code is reachable.
// flight-lint: allow(conform-params) D5: the caller-owned registry replaces the TS module slot
pub fn set_scale9_shape_paint_split(
    state: &ShapeBoundsStateRef,
    split: Option<Scale9ShapePaintSplit>,
) {
    state.write().unwrap().scale9_paint_split = split;
}

/// Drops the rule registered for `key` (TS `unregisterScale9ShapeCommand`).
// flight-lint: allow(conform-params) D5: the caller-owned registry is an explicit parameter
pub fn unregister_scale9_shape_command(state: &ShapeBoundsStateRef, key: &str) {
    state
        .write()
        .unwrap()
        .scale9_commands
        .retain(|(entry, _)| entry != key);
}
