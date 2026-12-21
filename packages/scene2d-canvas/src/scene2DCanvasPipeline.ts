import type { Kind } from '@flighthq/entity/contract';
import { ParticleEmitter2DKind } from '@flighthq/particleemitter/contract';
import { QuadBatchKind } from '@flighthq/quadbatch/contract';
import { concatKindMap, withKindMapEntry } from '@flighthq/registry/contract';
import type { NodeRenderer } from '@flighthq/render/contract';
import { RenderCacheKind, registerNodeRenderer } from '@flighthq/render/contract';
import { DisplayObjectKind, Scale9SpriteKind, SpriteKind } from '@flighthq/scene2d/contract';
import { MorphShapeKind, Scale9ShapeKind, ShapeKind } from '@flighthq/shape/contract';
import { RichTextKind, TextLabelKind } from '@flighthq/text/contract';
import { TilemapKind } from '@flighthq/tilemap/contract';

import { canvasBitmapTextRenderer } from './canvasBitmapText.ts';
import { canvasRenderCacheRenderer } from './canvasCache.ts';
import { applyCanvasBlendMode } from './canvasMaterials.ts';
import { canvasScene2DRenderer } from './canvasNode2D.ts';
import { canvasParticleEmitter2DRenderer } from './canvasParticleEmitter2D.ts';
import { allocateEmptyCanvasRenderRegistries } from './canvasPipeline.ts';
import { canvasQuadBatchRenderer } from './canvasQuadBatch.ts';
import { getCanvasRenderStateRuntime } from './canvasRenderState.ts';
import { canvasRichTextRenderer } from './canvasRichText.ts';
import { canvasScale9ShapeRenderer } from './canvasScale9Shape.ts';
import { canvasScale9SpriteRenderer } from './canvasScale9Sprite.ts';
import { canvasShapeRenderer, canvasMorphShapeRenderer } from './canvasShape.ts';
import { canvasShapeCommandTable } from './canvasShapeCommandTable.ts';
import { registerCanvasShapeCommand } from './canvasShapeRegistry.ts';
import { canvasSpriteRenderer } from './canvasSprite.ts';
import { canvasTextLabelRenderer } from './canvasTextLabel.ts';
import { canvasTilemapRenderer } from './canvasTilemap.ts';
import type { CanvasRenderRegistries, CanvasRenderState } from './types/CanvasRenderState.ts';
import type { CanvasShapeCommand } from './types/CanvasShape.ts';

function buildScene2dCanvasRenderers(): ReadonlyMap<Kind, NodeRenderer> {
  let table: ReadonlyMap<Kind, NodeRenderer> = new Map();
  table = withKindMapEntry(table, BitmapTextKind, canvasBitmapTextRenderer);
  table = withKindMapEntry(table, DisplayObjectKind, canvasScene2DRenderer);
  table = withKindMapEntry(table, MorphShapeKind, canvasMorphShapeRenderer);
  table = withKindMapEntry(table, ParticleEmitter2DKind, canvasParticleEmitter2DRenderer);
  table = withKindMapEntry(table, QuadBatchKind, canvasQuadBatchRenderer);
  table = withKindMapEntry(table, RenderCacheKind, canvasRenderCacheRenderer);
  table = withKindMapEntry(table, RichTextKind, canvasRichTextRenderer);
  table = withKindMapEntry(table, Scale9ShapeKind, canvasScale9ShapeRenderer);
  table = withKindMapEntry(table, Scale9SpriteKind, canvasScale9SpriteRenderer);
  table = withKindMapEntry(table, ShapeKind, canvasShapeRenderer);
  table = withKindMapEntry(table, SpriteKind, canvasSpriteRenderer);
  table = withKindMapEntry(table, TextLabelKind, canvasTextLabelRenderer);
  table = withKindMapEntry(table, TilemapKind, canvasTilemapRenderer);
  return table;
}

/**
 * Everything this backend needs that the CONTENT does not choose — the preset with no node renderers.
 *
 * ★ WHY THIS IS SEPARATE. A per-file manifest replaces exactly one part of a render configuration: the
 * node renderers, because those are what a document implies. The rest — the shape-drawing command
 * table, the blend-mode application — is backend machinery that every canvas build needs whatever the
 * content is, and no catalog row can express `blendModeApplication` at all because it is a plain
 * function with no kind to key on. Before this split there was nowhere to get one without the other,
 * so a generated fragment spread in place of the preset typechecked, built, and rendered a BLACK FRAME:
 * shapes had renderers but no commands to draw with. Composing this with a manifest fragment is the
 * supported way to get a complete configuration without pulling in the twelve renderers the content
 * never asked for.
 */
export const canvasRenderInfrastructure: Readonly<Omit<CanvasRenderRegistries, 'nodeRenderers'>> = Object.freeze({
  ...allocateEmptyCanvasRenderRegistries(),
  blendModeApplication: applyCanvasBlendMode,
  canvasShapeCommands: canvasShapeCommandTable(),
});

export const canvasScene2DRenderPreset: Readonly<CanvasRenderRegistries> = Object.freeze({
  ...canvasRenderInfrastructure,
  nodeRenderers: buildScene2dCanvasRenderers(),
});
import { BitmapTextKind } from '@flighthq/bitmaptext/contract';

/**
 * Registers `preset`'s node renderers and Canvas registry tables on an existing state, the same step
 * as `registerWgpuRenderPreset` on WebGPU. Use it when the state already exists (a shared harness, a
 * state created with other options); `createCanvasRenderState({ ...preset, canvasHost })` is the
 * construction-time form.
 *
 * - Node renderers: each entry goes through registerNodeRenderer, in the preset's key order.
 * - Shape commands: each entry goes through registerCanvasShapeCommand, which also registers the
 *   command's bounds handler, so a shape drawn with a preset command can be hit tested.
 * - Kind maps (effects, effectPaddingResolvers, materialRenderers): the preset's map is overlaid on
 *   the state's, so a kind the preset names takes the preset value and every other kind is kept.
 * - Option slots (blendModeApplication, colorAdjustments and its guard, renderRootGuard,
 *   strokeTessellator): a set value replaces the state's; an unset (null or undefined) value leaves it
 *   untouched. blendModeApplication also becomes the state's applyBlendMode.
 *
 * Render-state fields outside these tables (canvas host, pixel ratio, smoothing) are not touched.
 */
export function registerCanvasRenderPreset(state: CanvasRenderState, preset: Readonly<CanvasRenderRegistries>): void {
  for (const [kind, renderer] of preset.nodeRenderers) registerNodeRenderer(state, kind, renderer);
  if (preset.canvasShapeCommands !== undefined) {
    // Render keeps this table untyped (it cannot name a canvas contract); every canvas preset entry is
    // a CanvasShapeCommand, the only kind registerCanvasShapeCommand writes.
    for (const command of preset.canvasShapeCommands.values()) {
      registerCanvasShapeCommand(state, command as CanvasShapeCommand);
    }
  }
  const registries = getCanvasRenderStateRuntime(state).registries;
  if (preset.blendModeApplication != null) {
    registries.blendModeApplication = preset.blendModeApplication;
    state.applyBlendMode = preset.blendModeApplication;
  }
  if (preset.colorAdjustments != null) registries.colorAdjustments = preset.colorAdjustments;
  if (preset.colorAdjustmentUnsupportedGuard != null) {
    registries.colorAdjustmentUnsupportedGuard = preset.colorAdjustmentUnsupportedGuard;
  }
  registries.effects = concatKindMap(registries.effects, preset.effects);
  if (preset.effectPaddingResolvers !== undefined) {
    registries.effectPaddingResolvers = concatKindMap(
      registries.effectPaddingResolvers ?? new Map(),
      preset.effectPaddingResolvers,
    );
  }
  if (preset.materialRenderers !== undefined) {
    registries.materialRenderers = concatKindMap(registries.materialRenderers ?? new Map(), preset.materialRenderers);
  }
  if (preset.renderRootGuard != null) registries.renderRootGuard = preset.renderRootGuard;
  if (preset.strokeTessellator != null) registries.strokeTessellator = preset.strokeTessellator;
}

/** Registers the complete standard 2D Canvas configuration, canvasScene2DRenderPreset, on an existing state. */
export function registerCanvasScene2DRenderPreset(state: CanvasRenderState): void {
  registerCanvasRenderPreset(state, canvasScene2DRenderPreset);
}
