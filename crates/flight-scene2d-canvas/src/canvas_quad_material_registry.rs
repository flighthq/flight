//! flight-compiler: target-native

//! Material draw-state deltas a quad batch or tilemap draw applies around its canvas draw.

// flight-lint: allow-file(contract-vocabulary) D17 material renderers are backend-typed dispatch over the canvas state and the host Canvas 2D API trait object

use flight_entity::Kind;
use flight_materials::{Material2D, STANDARD_MATERIAL_KIND};
use flight_registry::{KindMap, with_kind_map_entry};

use crate::types::{CanvasQuadMaterialRenderer, CanvasRenderState};

/// Applies a material's draw-state delta before a canvas draw, bracketed with a context save (TS
/// `applyCanvasMaterial`). Returns `true` when it saved and the caller restores after drawing;
/// `false`, saving nothing, when there is no material, no renderer for it or no context.
pub fn apply_canvas_material(state: &CanvasRenderState, material: Option<&dyn Material2D>) -> bool {
    let Some(material) = material else {
        return false;
    };
    let Some(renderer) = resolve_canvas_quad_material_renderer(state, Some(material)) else {
        return false;
    };
    let Some(context) = &state.context else {
        return false;
    };
    let draw_state = (renderer.get_state)(material);
    context.handle.save();
    if let Some(composite) = &draw_state.composite {
        context.handle.set_global_composite_operation(composite);
    }
    if let Some(filter) = &draw_state.filter {
        context.handle.set_filter(filter);
    }
    return true;
}

/// The material renderer registered for `kind` (TS `getCanvasQuadMaterialRenderer`).
pub fn get_canvas_quad_material_renderer(
    state: &CanvasRenderState,
    kind: &str,
) -> Option<CanvasQuadMaterialRenderer> {
    let table = state.canvas_runtime.material_renderers.as_ref()?;
    return table.entries.get(kind).copied();
}

/// Registers `renderer` for materials of `kind` (TS `registerCanvasQuadMaterialRenderer`).
pub fn register_canvas_quad_material_renderer(
    state: &mut CanvasRenderState,
    kind: Kind,
    renderer: CanvasQuadMaterialRenderer,
) {
    let table = state
        .canvas_runtime
        .material_renderers
        .take()
        .unwrap_or_else(|| KindMap {
            entries: Default::default(),
            key_order: Vec::new(),
        });
    state.canvas_runtime.material_renderers = Some(with_kind_map_entry(&table, kind, renderer));
}

/// A material's canvas renderer, else the one registered for the standard material, else `None`
/// (TS `resolveCanvasQuadMaterialRenderer`). Unlike GL there is no built-in fallback: `None` means
/// draw normally, since a material only adds draw state to a draw the renderer already performs.
pub fn resolve_canvas_quad_material_renderer(
    state: &CanvasRenderState,
    material: Option<&dyn Material2D>,
) -> Option<CanvasQuadMaterialRenderer> {
    let table = state.canvas_runtime.material_renderers.as_ref()?;
    if let Some(material) = material
        && let Some(entry) = table.entries.get(&material.material_fields().kind)
    {
        return Some(*entry);
    }
    return table.entries.get(STANDARD_MATERIAL_KIND).copied();
}
