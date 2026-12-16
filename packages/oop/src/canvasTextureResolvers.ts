import type { Bitmap as BitmapRaw } from '@flighthq/bitmap/contract';
import type { Kind, NonEntityCreateResult } from '@flighthq/entity/contract';
import type { RenderRegistryTable, RenderState as RenderStateRaw, ShapeRasterizer } from '@flighthq/render/contract';
import type {
  CanvasRenderState as CanvasRenderStateRaw,
  CanvasTextureResolver,
  CanvasTextureResolvers as CanvasTextureResolversRaw,
} from '@flighthq/scene2d-canvas/contract';
import {
  connectCanvasTextureResolverMisses,
  createCanvasShapeRasterizer,
  createCanvasTextureResolvers,
  destroyCanvasTextureResolvers,
  explainCanvasTextureResolution,
  registerCanvasImageTextureResolver,
  registerCanvasRenderTextureResolver,
  registerCanvasTextureResolver,
} from '@flighthq/scene2d-canvas/contract';
import type { CanvasSurface, HostCanvasCapability } from '@flighthq/surface/contract';
import type { Texture, TextureResolutionExplanation, TextureSourceKind } from '@flighthq/texture/contract';

import type { CanvasRenderState } from './canvasRenderState.ts';
import { Entity, getEntityWrapperAs } from './entity.ts';
import type { RenderState } from './renderState.ts';

export class CanvasTextureResolvers extends Entity {
  declare readonly raw: CanvasTextureResolversRaw;

  constructor(raw: CanvasTextureResolversRaw) {
    super(raw);
  }

  static create(canvasHost: Readonly<HostCanvasCapability>): CanvasTextureResolvers {
    return new CanvasTextureResolvers(createCanvasTextureResolvers(canvasHost));
  }

  static override from(raw: CanvasTextureResolversRaw): CanvasTextureResolvers {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new CanvasTextureResolvers(raw);
    if (wrapper instanceof CanvasTextureResolvers) return wrapper;
    throw new TypeError('Cannot create CanvasTextureResolvers: the entity already has a different wrapper');
  }

  get bitmapElementCache(): WeakMap<BitmapRaw, { element: HTMLCanvasElement; version: number }> | undefined {
    return this.raw.bitmapElementCache;
  }

  set bitmapElementCache(value: WeakMap<BitmapRaw, { element: HTMLCanvasElement; version: number }> | undefined) {
    this.raw.bitmapElementCache = value;
  }

  get canvasHost(): Readonly<HostCanvasCapability> {
    return this.raw.canvasHost;
  }

  get registry(): Map<TextureSourceKind, CanvasTextureResolver> | null | undefined {
    return this.raw.registry;
  }

  set registry(value: Map<TextureSourceKind, CanvasTextureResolver> | null | undefined) {
    this.raw.registry = value;
  }

  get registryMiss(): ((registry: RenderRegistryTable, kind: Kind) => void) | null | undefined {
    return this.raw.registryMiss;
  }

  set registryMiss(value: ((registry: RenderRegistryTable, kind: Kind) => void) | null | undefined) {
    this.raw.registryMiss = value;
  }

  get textureWindowElementCache():
    | WeakMap<
        Texture,
        {
          element: HTMLCanvasElement;
          surface: CanvasSurface;
          flipX: boolean;
          flipY: boolean;
          imageVersion: number;
          source: CanvasImageSource;
          textureVersion: number;
          uvOffsetX: number;
          uvOffsetY: number;
          uvRotation: number;
          uvScaleX: number;
          uvScaleY: number;
        }
      >
    | undefined {
    return this.raw.textureWindowElementCache;
  }

  set textureWindowElementCache(
    value:
      | WeakMap<
          Texture,
          {
            element: HTMLCanvasElement;
            surface: CanvasSurface;
            flipX: boolean;
            flipY: boolean;
            imageVersion: number;
            source: CanvasImageSource;
            textureVersion: number;
            uvOffsetX: number;
            uvOffsetY: number;
            uvRotation: number;
            uvScaleX: number;
            uvScaleY: number;
          }
        >
      | undefined,
  ) {
    this.raw.textureWindowElementCache = value;
  }

  connectResolverMisses(state: RenderState | RenderStateRaw): void {
    connectCanvasTextureResolverMisses(this.raw, state instanceof Entity ? state.raw : state);
  }

  createShapeRasterizer(): NonEntityCreateResult<ShapeRasterizer, 'type-only'> {
    return createCanvasShapeRasterizer(this.raw);
  }

  destroy(): void {
    destroyCanvasTextureResolvers(this.raw);
  }

  explainResolution(texture: Readonly<Texture>): TextureResolutionExplanation {
    return explainCanvasTextureResolution(this.raw, texture);
  }

  registerImageTextureResolver(): void {
    registerCanvasImageTextureResolver(this.raw);
  }

  registerRenderTextureResolver(state: CanvasRenderState | CanvasRenderStateRaw): void {
    registerCanvasRenderTextureResolver(this.raw, state instanceof Entity ? state.raw : state);
  }

  registerResolver(sourceKind: TextureSourceKind, resolver: CanvasTextureResolver | null): void {
    registerCanvasTextureResolver(this.raw, sourceKind, resolver);
  }
}
