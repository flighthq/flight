//! flight-compiler: target-native

//! The standard 2D canvas presets: backend infrastructure alone, or with every node renderer.

// flight-lint: allow-file(contract-vocabulary) D17 render presets hold backend-typed renderer tables over the canvas state

use std::collections::HashMap;

use flight_bitmaptext::BITMAP_TEXT_KIND;
use flight_particleemitter::PARTICLE_EMITTER_2D_KIND;
use flight_quadbatch::QUAD_BATCH_KIND;
use flight_registry::{KindMap, with_kind_map_entry};
use flight_render::{NodeRenderer, RENDER_CACHE_KIND};
use flight_scene2d::{DISPLAY_OBJECT_KIND, SCALE9_SPRITE_KIND, SPRITE_KIND};
use flight_shape::contract::{MORPH_SHAPE_KIND, SCALE9_SHAPE_KIND, SHAPE_KIND};
use flight_text::contract::{RICH_TEXT_KIND, TEXT_LABEL_KIND};
use flight_tilemap::TILEMAP_KIND;

use crate::canvas_bitmap_text::CANVAS_BITMAP_TEXT_RENDERER;
use crate::canvas_cache::CANVAS_RENDER_CACHE_RENDERER;
use crate::canvas_materials::apply_canvas_blend_mode;
use crate::canvas_node2d::CANVAS_SCENE2D_RENDERER;
use crate::canvas_particle_emitter2d::CANVAS_PARTICLE_EMITTER2D_RENDERER;
use crate::canvas_quad_batch::CANVAS_QUAD_BATCH_RENDERER;
use crate::canvas_rich_text::CANVAS_RICH_TEXT_RENDERER;
use crate::canvas_scale9_shape::CANVAS_SCALE9_SHAPE_RENDERER;
use crate::canvas_scale9_sprite::CANVAS_SCALE9_SPRITE_RENDERER;
use crate::canvas_shape::{CANVAS_MORPH_SHAPE_RENDERER, CANVAS_SHAPE_RENDERER};
use crate::canvas_shape_command_table::create_canvas_shape_command_table;
use crate::canvas_sprite::CANVAS_SPRITE_RENDERER;
use crate::canvas_text_label::CANVAS_TEXT_LABEL_RENDERER;
use crate::canvas_tilemap::CANVAS_TILEMAP_RENDERER;
use crate::types::{CanvasRenderState, CanvasRenderStateOptions};

fn build_scene2d_canvas_renderers() -> KindMap<&'static NodeRenderer<CanvasRenderState>> {
    let entries: [(&str, &'static NodeRenderer<CanvasRenderState>); 13] = [
        (BITMAP_TEXT_KIND, &CANVAS_BITMAP_TEXT_RENDERER),
        (DISPLAY_OBJECT_KIND, &CANVAS_SCENE2D_RENDERER),
        (MORPH_SHAPE_KIND, CANVAS_MORPH_SHAPE_RENDERER),
        (
            PARTICLE_EMITTER_2D_KIND,
            &CANVAS_PARTICLE_EMITTER2D_RENDERER,
        ),
        (QUAD_BATCH_KIND, &CANVAS_QUAD_BATCH_RENDERER),
        (RENDER_CACHE_KIND, &CANVAS_RENDER_CACHE_RENDERER),
        (RICH_TEXT_KIND, &CANVAS_RICH_TEXT_RENDERER),
        (SCALE9_SHAPE_KIND, &CANVAS_SCALE9_SHAPE_RENDERER),
        (SCALE9_SPRITE_KIND, &CANVAS_SCALE9_SPRITE_RENDERER),
        (SHAPE_KIND, &CANVAS_SHAPE_RENDERER),
        (SPRITE_KIND, &CANVAS_SPRITE_RENDERER),
        (TEXT_LABEL_KIND, &CANVAS_TEXT_LABEL_RENDERER),
        (TILEMAP_KIND, &CANVAS_TILEMAP_RENDERER),
    ];
    let mut table = KindMap {
        entries: HashMap::new(),
        key_order: Vec::new(),
    };
    for (kind, renderer) in entries {
        table = with_kind_map_entry(&table, kind.to_string(), renderer);
    }
    return table;
}

/// Everything the canvas backend needs that the content does not choose: the shape command table
/// and blend-mode application, with no node renderers (TS `canvasRenderInfrastructure`). A
/// per-document manifest supplies only node renderers; composing it with this gives a complete
/// configuration without the renderers the content never asked for, where a manifest alone would
/// draw shapes with no commands. The caller adds a canvas host or a shared resolver set.
// flight-lint: allow(conform-extra) TS exports a frozen const; the native options carry owned tables, so the preset is built on demand
pub fn canvas_render_infrastructure() -> CanvasRenderStateOptions {
    let mut out = CanvasRenderStateOptions {
        blend_mode_application: Some(apply_canvas_blend_mode),
        ..CanvasRenderStateOptions::default()
    };
    out.render_registries.canvas_shape_commands = Some(create_canvas_shape_command_table());
    return out;
}

/// The complete standard 2D canvas configuration: the infrastructure plus every standard node
/// renderer bound (TS `canvasScene2DRenderPreset`).
// flight-lint: allow(conform-extra) TS exports a frozen const; the native options carry owned tables, so the preset is built on demand
pub fn canvas_scene2d_render_preset() -> CanvasRenderStateOptions {
    let mut out = canvas_render_infrastructure();
    out.render_registries.node_renderers = Some(build_scene2d_canvas_renderers());
    return out;
}
