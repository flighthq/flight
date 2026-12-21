import { ParticleEmitter2DKind } from '@flighthq/particleemitter/contract';
import { QuadBatchKind } from '@flighthq/quadbatch/contract';
import { getRenderStateRuntime, RenderCacheKind, registerNodeRenderer } from '@flighthq/render/contract';
import { DisplayObjectKind, Scale9SpriteKind, SpriteKind } from '@flighthq/scene2d/contract';
import {
  clearShapeBoundsCommands,
  getShapeBoundsCommand,
  MorphShapeKind,
  Scale9ShapeKind,
  ShapeKind,
} from '@flighthq/shape/contract';
import { RichTextKind, TextLabelKind } from '@flighthq/text/contract';
import { TilemapKind } from '@flighthq/tilemap/contract';

import { applyCanvasBlendMode } from './canvasMaterials.ts';
import {} from './canvasPipeline.ts';
import { createCanvasRenderState, getCanvasRenderStateRuntime } from './canvasRenderState.ts';
import { canvasShapeRenderer } from './canvasShape.ts';
import { canvasShapeCommandTable } from './canvasShapeCommandTable.ts';
import { canvasSpriteRenderer } from './canvasSprite.ts';
import { canvasTestHost } from './canvasTestSupport.ts';
import {
  canvasScene2DRenderPreset,
  registerCanvasRenderPreset,
  registerCanvasScene2DRenderPreset,
} from './scene2DCanvasPipeline.ts';
import type { CanvasRenderRegistries } from './types/CanvasRenderState.ts';

describe('canvasScene2DRenderPreset', () => {
  let registries: Readonly<CanvasRenderRegistries>;

  beforeAll(() => {
    registries = canvasScene2DRenderPreset;
  });

  it('is a distinct object on every access (const identity, not a getter)', () => {
    expect(canvasScene2DRenderPreset).toBe(canvasScene2DRenderPreset);
  });

  it('carries every standard 2D Canvas renderer bound', () => {
    const expectedKinds = [
      BitmapTextKind,
      DisplayObjectKind,
      MorphShapeKind,
      ParticleEmitter2DKind,
      QuadBatchKind,
      RenderCacheKind,
      RichTextKind,
      Scale9ShapeKind,
      Scale9SpriteKind,
      ShapeKind,
      SpriteKind,
      TextLabelKind,
      TilemapKind,
    ];
    for (const kind of expectedKinds) {
      const entry = registries.nodeRenderers.get(kind);
      expect(entry).toBeDefined();
      expect(entry).not.toBeNull();
    }
  });

  it('carries the native blend mode application policy', () => {
    expect(registries.blendModeApplication).toBe(applyCanvasBlendMode);
  });

  it('carries a shape command table', () => {
    expect(registries.canvasShapeCommands).toBeDefined();
  });

  it('shape commands match the standalone table builder', () => {
    const standalone = canvasShapeCommandTable();
    expect(registries.canvasShapeCommands!.size).toBe(standalone.size);
    for (const [key] of standalone) {
      expect(registries.canvasShapeCommands!.has(key)).toBe(true);
    }
  });

  it('starts with an empty render effects table', () => {
    expect(registries.effects.size).toBe(0);
  });

  it('does not carry material renderers when none are registered', () => {
    expect(registries.materialRenderers).toBeUndefined();
  });
});
import { BitmapTextKind } from '@flighthq/bitmaptext/contract';

describe('registerCanvasRenderPreset', () => {
  it('replaces preset node-renderer kinds and keeps other kinds', () => {
    const state = createCanvasRenderState({ canvasHost: canvasTestHost });
    registerNodeRenderer(state, 'Custom', canvasSpriteRenderer);
    registerNodeRenderer(state, ShapeKind, canvasSpriteRenderer);
    registerCanvasRenderPreset(state, {
      effects: new Map(),
      nodeRenderers: new Map([[ShapeKind, canvasShapeRenderer]]),
      strokeTessellator: null,
    });
    const nodeRenderers = getRenderStateRuntime(state).registries.nodeRenderers;
    expect(nodeRenderers.get(ShapeKind)).toBe(canvasShapeRenderer);
    expect(nodeRenderers.get('Custom')).toBe(canvasSpriteRenderer);
  });

  it('overlays kind maps, keeping unrelated keys and taking the preset value for shared keys', () => {
    const state = createCanvasRenderState({ canvasHost: canvasTestHost });
    const registries = getCanvasRenderStateRuntime(state).registries;
    const keep = (): void => {};
    const old = (): void => {};
    const updated = (): void => {};
    registries.effects = new Map([
      ['Keep', keep],
      ['Shared', old],
    ]) as unknown as typeof registries.effects;
    registerCanvasRenderPreset(state, {
      effects: new Map([['Shared', updated]]) as unknown as typeof registries.effects,
      nodeRenderers: new Map(),
      strokeTessellator: null,
    });
    expect(registries.effects.get('Keep')).toBe(keep);
    expect(registries.effects.get('Shared')).toBe(updated);
    expect(registries.effects.size).toBe(2);
  });

  it('leaves option slots the preset does not set untouched', () => {
    const tessellator = (): null => null;
    const state = createCanvasRenderState({ canvasHost: canvasTestHost, strokeTessellator: tessellator });
    registerCanvasRenderPreset(state, { effects: new Map(), nodeRenderers: new Map(), strokeTessellator: null });
    expect(getCanvasRenderStateRuntime(state).registries.strokeTessellator).toBe(tessellator);
    expect(state.applyBlendMode).toBeNull();
  });
});

describe('registerCanvasScene2DRenderPreset', () => {
  it('registers every preset node renderer, the shape commands and blend support on an empty state', () => {
    const state = createCanvasRenderState({ canvasHost: canvasTestHost });
    registerCanvasScene2DRenderPreset(state);
    const registries = getCanvasRenderStateRuntime(state).registries;
    for (const [kind, renderer] of canvasScene2DRenderPreset.nodeRenderers) {
      expect([kind, registries.nodeRenderers.get(kind)]).toEqual([kind, renderer]);
    }
    expect(registries.canvasShapeCommands!.size).toBe(canvasScene2DRenderPreset.canvasShapeCommands!.size);
    expect(state.applyBlendMode).toBe(applyCanvasBlendMode);
  });

  it('registers each shape command bounds handler so preset-drawn shapes can be hit tested', () => {
    clearShapeBoundsCommands();
    const state = createCanvasRenderState({ canvasHost: canvasTestHost });
    registerCanvasScene2DRenderPreset(state);
    for (const key of canvasScene2DRenderPreset.canvasShapeCommands!.keys()) {
      expect([key, getShapeBoundsCommand(key as string) !== null]).toEqual([key, true]);
    }
  });

  it('matches a state constructed from the preset', () => {
    const registered = createCanvasRenderState({ canvasHost: canvasTestHost });
    registerCanvasScene2DRenderPreset(registered);
    const constructed = createCanvasRenderState({ ...canvasScene2DRenderPreset, canvasHost: canvasTestHost });
    const a = getCanvasRenderStateRuntime(registered).registries;
    const b = getCanvasRenderStateRuntime(constructed).registries;
    expect([...a.nodeRenderers.keys()].sort()).toEqual([...b.nodeRenderers.keys()].sort());
    expect([...a.canvasShapeCommands!.keys()].sort()).toEqual([...b.canvasShapeCommands!.keys()].sort());
    expect(registered.applyBlendMode).toBe(constructed.applyBlendMode);
  });
});
