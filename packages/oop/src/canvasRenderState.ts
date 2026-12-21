import type { Kind } from '@flighthq/entity/contract';
import type { LogState as LogStateRaw } from '@flighthq/log/contract';
import type { BlendMode, Material as MaterialRaw } from '@flighthq/materials/contract';
import type {
  RenderCache as RenderCacheRaw,
  RenderCacheRefreshOptions,
  RenderProxy2D,
  RenderTargetDescriptor,
  RenderTexture,
} from '@flighthq/render/contract';
import type {
  CanvasQuadMaterialRenderer,
  CanvasRenderOptions,
  CanvasRenderPass as CanvasRenderPassRaw,
  CanvasRenderRegistries,
  CanvasRenderState as CanvasRenderStateRaw,
  CanvasRenderStateOptions,
  CanvasRenderTextureExplanation,
  CanvasRenderTexturePool as CanvasRenderTexturePoolRaw,
  CanvasTextureResolvers as CanvasTextureResolversRaw,
} from '@flighthq/scene2d-canvas/contract';
import {
  acquireCanvasRenderTexture,
  applyCanvasBlendMode,
  areCanvasTextureResolverGuardsEnabled,
  createCanvasCacheState,
  createCanvasRenderState,
  destroyCanvasRenderState,
  destroyCanvasRenderTexture,
  enableCanvasBlendMode,
  enableCanvasClip,
  enableCanvasTextureResolverGuards,
  explainCanvasRenderTexture,
  getCanvasActiveRenderPass,
  getCanvasHost,
  getCanvasQuadMaterialRenderer,
  getCanvasRenderStateTextureResolvers,
  hasCanvasScene2DCoverage,
  refreshCanvasRenderCache,
  registerCanvasHost,
  registerCanvasQuadMaterialRenderer,
  registerCanvasRenderPreset,
  registerCanvasScene2DRenderPreset,
  releaseCanvasRenderTexture,
  renderIntoCanvasRenderTexture,
  resolveCanvasQuadMaterialRenderer,
  withCanvasRenderTextures,
} from '@flighthq/scene2d-canvas/contract';
import type { Node2D as Node2DRaw, Scene2DKindUsage } from '@flighthq/scene2d/contract';
import type { HostCanvasCapability } from '@flighthq/surface/contract';

import { CanvasRenderPass } from './canvasRenderPass.ts';
import type { CanvasRenderTexturePool } from './canvasRenderTexturePool.ts';
import { CanvasTextureResolvers } from './canvasTextureResolvers.ts';
import { Entity, getEntityWrapperAs } from './entity.ts';
import type { LogState } from './logState.ts';
import type { Material } from './material.ts';
import type { Node2D } from './node2D.ts';
import type { RenderCache } from './renderCache.ts';
import { RenderState } from './renderState.ts';

export class CanvasRenderState extends RenderState {
  declare readonly raw: CanvasRenderStateRaw;

  constructor(raw: CanvasRenderStateRaw = createCanvasRenderState()) {
    super(raw);
  }

  static create(options?: Readonly<CanvasRenderStateOptions>): CanvasRenderState {
    return new CanvasRenderState(createCanvasRenderState(options));
  }

  static override from(raw: CanvasRenderStateRaw): CanvasRenderState {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new CanvasRenderState(raw);
    if (wrapper instanceof CanvasRenderState) return wrapper;
    throw new TypeError('Cannot create CanvasRenderState: the entity already has a different wrapper');
  }

  get activeRenderPass(): CanvasRenderPass | null {
    const raw = getCanvasActiveRenderPass(this.raw);
    return raw === null || raw === undefined ? raw : CanvasRenderPass.from(raw);
  }

  get applyBlendMode(): ((state: CanvasRenderStateRaw, blendMode: BlendMode | null) => void) | null {
    return this.raw.applyBlendMode;
  }

  set applyBlendMode(value: ((state: CanvasRenderStateRaw, blendMode: BlendMode | null) => void) | null) {
    this.raw.applyBlendMode = value;
  }

  get canvas(): HTMLCanvasElement {
    return this.raw.canvas;
  }

  set canvas(value: HTMLCanvasElement) {
    this.raw.canvas = value;
  }

  get canvasCssFilterResolver(): ((state: CanvasRenderStateRaw, renderProxy: RenderProxy2D) => string | null) | null {
    return this.raw.canvasCssFilterResolver;
  }

  set canvasCssFilterResolver(
    value: ((state: CanvasRenderStateRaw, renderProxy: RenderProxy2D) => string | null) | null,
  ) {
    this.raw.canvasCssFilterResolver = value;
  }

  get context(): CanvasRenderingContext2D {
    return this.raw.context;
  }

  set context(value: CanvasRenderingContext2D) {
    this.raw.context = value;
  }

  get host(): Readonly<HostCanvasCapability> {
    return getCanvasHost(this.raw);
  }

  get registries(): Readonly<CanvasRenderRegistries> {
    return this.raw.registries;
  }

  get textureResolvers(): CanvasTextureResolvers {
    return CanvasTextureResolvers.from(getCanvasRenderStateTextureResolvers(this.raw));
  }

  acquireTexture(
    pool: CanvasRenderTexturePool | CanvasRenderTexturePoolRaw,
    descriptor: Readonly<RenderTargetDescriptor>,
  ): RenderTexture {
    return acquireCanvasRenderTexture(this.raw, pool instanceof Entity ? pool.raw : pool, descriptor);
  }

  applyCanvasBlendMode(blendMode: BlendMode | null): void {
    applyCanvasBlendMode(this.raw, blendMode);
  }

  areTextureResolverGuardsEnabled(): boolean {
    return areCanvasTextureResolverGuardsEnabled(this.raw);
  }

  /**
   * Creates a dedicated offscreen render state for baking render caches consumed by
   * `screenState`. It copies the screen state's renderers and propagates the settings that
   * affect rendering (pixel ratio, sync policy, rounding, smoothing, appearance hooks) so a
   * baked subtree looks the same offscreen as it would on screen — but keeps its own render
   * node map, adapter map, and frame counter, so baking never touches the screen state.
   */
  createCacheState(
    registry: Readonly<CanvasRenderRegistries>,
    canvasTextureResolvers: CanvasTextureResolvers | CanvasTextureResolversRaw,
    options?: Partial<CanvasRenderOptions>,
  ): CanvasRenderState {
    return CanvasRenderState.from(
      createCanvasCacheState(
        this.raw,
        registry,
        canvasTextureResolvers instanceof Entity ? canvasTextureResolvers.raw : canvasTextureResolvers,
        options,
      ),
    );
  }

  override destroy(): void {
    destroyCanvasRenderState(this.raw);
  }

  destroyTexture(renderTexture: Readonly<RenderTexture>): void {
    destroyCanvasRenderTexture(this.raw, renderTexture);
  }

  enableBlendMode(): void {
    enableCanvasBlendMode(this.raw);
  }

  enableClip(): void {
    enableCanvasClip(this.raw);
  }

  enableTextureResolverGuards(logState: LogState | LogStateRaw | null): void {
    enableCanvasTextureResolverGuards(this.raw, logState instanceof Entity ? logState.raw : logState);
  }

  explainTexture(renderTexture: Readonly<RenderTexture>): CanvasRenderTextureExplanation {
    return explainCanvasRenderTexture(this.raw, renderTexture);
  }

  getQuadMaterialRenderer(kind: Kind): CanvasQuadMaterialRenderer | null {
    return getCanvasQuadMaterialRenderer(this.raw, kind);
  }

  hasScene2DCoverage(usage: Readonly<Scene2DKindUsage>): boolean {
    return hasCanvasScene2DCoverage(this.raw, usage);
  }

  /**
   * Bakes `source`'s subtree into its cache target using the offscreen `cacheState`, then
   * records the transform that places the result back in scene space. The bake runs on the
   * offscreen state, so it neither substitutes the cache into itself nor disturbs the screen
   * state's render nodes — no adapter suppression needed.
   *
   * Returns whether a bake actually happened: the offscreen state's own dirtiness decides it
   * (honoring its sceneGraphSyncPolicy), so this is cheap to call every frame — it redraws only
   * when the subtree changed or the target was resized. The target is owned by the screen state
   * (keyed by the handle), never by the handle, so one handle can be composited by several states.
   */
  refreshCache(
    cacheState: CanvasRenderState | CanvasRenderStateRaw,
    cache: RenderCache | RenderCacheRaw,
    source: Node2D | Node2DRaw,
    options?: Readonly<RenderCacheRefreshOptions>,
  ): boolean {
    return refreshCanvasRenderCache(
      this.raw,
      cacheState instanceof Entity ? cacheState.raw : cacheState,
      cache instanceof Entity ? cache.raw : cache,
      source instanceof Entity ? source.raw : source,
      options,
    );
  }

  registerHost(canvasHost: Readonly<HostCanvasCapability>): void {
    registerCanvasHost(this.raw, canvasHost);
  }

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
  registerPreset(preset: Readonly<CanvasRenderRegistries>): void {
    registerCanvasRenderPreset(this.raw, preset);
  }

  registerQuadMaterialRenderer(kind: Kind, renderer: CanvasQuadMaterialRenderer): void {
    registerCanvasQuadMaterialRenderer(this.raw, kind, renderer);
  }

  /** Registers the complete standard 2D Canvas configuration, canvasScene2DRenderPreset, on an existing state. */
  registerScene2DRenderPreset(): void {
    registerCanvasScene2DRenderPreset(this.raw);
  }

  releaseTexture(pool: CanvasRenderTexturePool | CanvasRenderTexturePoolRaw, renderTexture: RenderTexture): void {
    releaseCanvasRenderTexture(this.raw, pool instanceof Entity ? pool.raw : pool, renderTexture);
  }

  /**
   * Clears and populates a render texture's hidden Canvas target. The callback receives the pass bound to
   * that target — the same handle every other draw entry point takes — and the enclosing pass is restored
   * even when the callback throws.
   */
  renderIntoTexture(
    renderState: CanvasRenderState | CanvasRenderStateRaw,
    renderTexture: RenderTexture,
    callback: (pass: CanvasRenderPassRaw) => void,
  ): void {
    renderIntoCanvasRenderTexture(
      this.raw,
      renderState instanceof Entity ? renderState.raw : renderState,
      renderTexture,
      callback,
    );
  }

  resolveQuadMaterialRenderer(material: Material | MaterialRaw | null): CanvasQuadMaterialRenderer | null {
    return resolveCanvasQuadMaterialRenderer(this.raw, material instanceof Entity ? material.raw : material);
  }

  withTextures<T>(
    pool: CanvasRenderTexturePool | CanvasRenderTexturePoolRaw,
    descriptors: ReadonlyArray<Readonly<RenderTargetDescriptor>>,
    callback: (textures: ReadonlyArray<RenderTexture>) => T,
  ): T {
    return withCanvasRenderTextures(this.raw, pool instanceof Entity ? pool.raw : pool, descriptors, callback);
  }
}
