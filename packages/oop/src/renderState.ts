import type { Camera3D as Camera3DRaw } from '@flighthq/camera/contract';
import type { HostImageCapability } from '@flighthq/image/contract';
import type { Scene3DLightsLike } from '@flighthq/lighting/contract';
import type { LogState as LogStateRaw } from '@flighthq/log/contract';
import type { BlendMode } from '@flighthq/materials/contract';
import type { NodeAny } from '@flighthq/node/contract';
import type {
  NodeRenderer,
  RenderRegistriesMissExplanation,
  RenderRegistrySignals,
  RenderState as RenderStateRaw,
  Scene2DClipHooks,
  Scene3DGraphSyncPolicy,
  Scene3DRenderList,
} from '@flighthq/render/contract';
import {
  destroyRenderState,
  disposeScene2DRender,
  enableRenderRegistriesGuards,
  enableRenderRegistrySignals,
  explainRenderRegistriesMisses,
  prepareScene2DRender,
  prepareScene3DRender,
  registerRenderCacheNodeRenderer,
} from '@flighthq/render/contract';
import type { Node2D as Node2DRaw } from '@flighthq/scene2d/contract';
import type { Node3D as Node3DRaw } from '@flighthq/scene3d/contract';
import type { HostCanvasCapability } from '@flighthq/surface/contract';

import type { Camera3D } from './camera3D.ts';
import { Entity, getEntityWrapperAs } from './entity.ts';
import type { LogState } from './logState.ts';
import type { Node } from './node.ts';
import type { Node2D } from './node2D.ts';
import type { Node3D } from './node3D.ts';
import type { Scene3DLights } from './scene3DLights.ts';

export class RenderState extends Entity {
  declare readonly raw: RenderStateRaw;

  constructor(raw: RenderStateRaw) {
    super(raw);
  }

  static override from(raw: RenderStateRaw): RenderState {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new RenderState(raw);
    if (wrapper instanceof RenderState) return wrapper;
    throw new TypeError('Cannot create RenderState: the entity already has a different wrapper');
  }

  get allowSmoothing(): boolean {
    return this.raw.allowSmoothing;
  }

  set allowSmoothing(value: boolean) {
    this.raw.allowSmoothing = value;
  }

  get canvasHost(): Readonly<HostCanvasCapability> | null {
    return this.raw.canvasHost;
  }

  set canvasHost(value: Readonly<HostCanvasCapability> | null) {
    this.raw.canvasHost = value;
  }

  get currentClipDepth(): number {
    return this.raw.currentClipDepth;
  }

  set currentClipDepth(value: number) {
    this.raw.currentClipDepth = value;
  }

  get displayObjectClipHooks(): Scene2DClipHooks | null {
    return this.raw.displayObjectClipHooks;
  }

  set displayObjectClipHooks(value: Scene2DClipHooks | null) {
    this.raw.displayObjectClipHooks = value;
  }

  get imageHost(): Readonly<HostImageCapability> | null {
    return this.raw.imageHost;
  }

  set imageHost(value: Readonly<HostImageCapability> | null) {
    this.raw.imageHost = value;
  }

  get pixelRatio(): number {
    return this.raw.pixelRatio;
  }

  set pixelRatio(value: number) {
    this.raw.pixelRatio = value;
  }

  get renderAlpha(): number {
    return this.raw.renderAlpha;
  }

  set renderAlpha(value: number) {
    this.raw.renderAlpha = value;
  }

  get renderBlendMode(): BlendMode | null {
    return this.raw.renderBlendMode;
  }

  set renderBlendMode(value: BlendMode | null) {
    this.raw.renderBlendMode = value;
  }

  get roundPixels(): boolean {
    return this.raw.roundPixels;
  }

  set roundPixels(value: boolean) {
    this.raw.roundPixels = value;
  }

  get sceneGraphSyncPolicy(): Scene3DGraphSyncPolicy {
    return this.raw.sceneGraphSyncPolicy;
  }

  set sceneGraphSyncPolicy(value: Scene3DGraphSyncPolicy) {
    this.raw.sceneGraphSyncPolicy = value;
  }

  destroy(): void {
    destroyRenderState(this.raw);
  }

  disposeScene2D(root: Node | NodeAny): void {
    disposeScene2DRender(this.raw, root instanceof Entity ? root.raw : root);
  }

  enableRegistriesGuards(logState: LogState | LogStateRaw | null): void {
    enableRenderRegistriesGuards(this.raw, logState instanceof Entity ? logState.raw : logState);
  }

  enableRegistrySignals(): RenderRegistrySignals {
    return enableRenderRegistrySignals(this.raw);
  }

  explainRegistriesMisses(): RenderRegistriesMissExplanation {
    return explainRenderRegistriesMisses(this.raw);
  }

  prepareScene2D(source: Node2D | Node2DRaw): boolean {
    return prepareScene2DRender(this.raw, source instanceof Entity ? source.raw : source);
  }

  prepareScene3D(
    scene: Node3D | Readonly<Node3DRaw>,
    camera: Camera3D | Readonly<Camera3DRaw>,
    lights: Scene3DLights | Readonly<Scene3DLightsLike>,
    viewportAspect?: number,
  ): Scene3DRenderList {
    return prepareScene3DRender(
      this.raw,
      scene instanceof Entity ? scene.raw : scene,
      camera instanceof Entity ? camera.raw : camera,
      lights instanceof Entity ? lights.raw : lights,
      viewportAspect,
    );
  }

  registerCacheNodeRenderer(renderer: NodeRenderer): void {
    registerRenderCacheNodeRenderer(this.raw, renderer);
  }
}
