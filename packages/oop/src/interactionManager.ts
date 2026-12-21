import type {
  CursorBackend,
  InteractionDispatchLayer,
  InteractionDispatchLayerOptions,
  InteractionManager as InteractionManagerRaw,
  InteractionManagerOptions,
  InteractionPointerOptions,
  InteractionSignalName,
  KeyboardEventData,
} from '@flighthq/interaction/contract';
import {
  captureInteractionPointer,
  connectInteractionDispatchLayer,
  createInteractionManager,
  dispatchInteractionContextMenu,
  dispatchInteractionKeyDown,
  dispatchInteractionKeyUp,
  dispatchInteractionPointerCancel,
  dispatchInteractionPointerDown,
  dispatchInteractionPointerLeave,
  dispatchInteractionPointerMove,
  dispatchInteractionPointerUp,
  dispatchInteractionWheel,
  findSpatialInteractionTarget,
  invalidateInteractionCursor,
  refreshInteractionSpatialIndex,
  releaseInteractionPointer,
} from '@flighthq/interaction/contract';
import type { NodeAny } from '@flighthq/node/contract';
import type { SpatialIndex2D as SpatialIndex2DRaw } from '@flighthq/spatial/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';
import { SpatialIndex2D } from './spatialIndex2D.ts';

export class InteractionManager extends Entity {
  declare readonly raw: InteractionManagerRaw<any>;

  constructor(raw: InteractionManagerRaw<any>) {
    super(raw);
  }

  static create<N extends NodeAny>(root: N, options?: Readonly<InteractionManagerOptions>): InteractionManager {
    return new InteractionManager(createInteractionManager(root, options));
  }

  static override from(raw: InteractionManagerRaw<any>): InteractionManager {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new InteractionManager(raw);
    if (wrapper instanceof InteractionManager) return wrapper;
    throw new TypeError('Cannot create InteractionManager: the entity already has a different wrapper');
  }

  get cursorBackend(): CursorBackend | null {
    return this.raw.cursorBackend;
  }

  set cursorBackend(value: CursorBackend | null) {
    this.raw.cursorBackend = value;
  }

  get cursorTarget(): InteractionManagerRaw<any>['cursorTarget'] {
    return this.raw.cursorTarget;
  }

  set cursorTarget(value: InteractionManagerRaw<any>['cursorTarget']) {
    this.raw.cursorTarget = value;
  }

  get dispatchLayers(): InteractionManagerRaw<any>['dispatchLayers'] {
    return this.raw.dispatchLayers;
  }

  set dispatchLayers(value: InteractionManagerRaw<any>['dispatchLayers']) {
    this.raw.dispatchLayers = value;
  }

  get doubleClickDelay(): number {
    return this.raw.doubleClickDelay;
  }

  set doubleClickDelay(value: number) {
    this.raw.doubleClickDelay = value;
  }

  get doubleClickDistance(): number {
    return this.raw.doubleClickDistance;
  }

  set doubleClickDistance(value: number) {
    this.raw.doubleClickDistance = value;
  }

  get enabled(): boolean {
    return this.raw.enabled;
  }

  set enabled(value: boolean) {
    this.raw.enabled = value;
  }

  get hitSlop(): number {
    return this.raw.hitSlop;
  }

  set hitSlop(value: number) {
    this.raw.hitSlop = value;
  }

  get pointerCaptures(): InteractionManagerRaw<any>['pointerCaptures'] {
    return this.raw.pointerCaptures;
  }

  set pointerCaptures(value: InteractionManagerRaw<any>['pointerCaptures']) {
    this.raw.pointerCaptures = value;
  }

  get pointerStates(): InteractionManagerRaw<any>['pointerStates'] {
    return this.raw.pointerStates;
  }

  set pointerStates(value: InteractionManagerRaw<any>['pointerStates']) {
    this.raw.pointerStates = value;
  }

  get precise(): boolean {
    return this.raw.precise;
  }

  set precise(value: boolean) {
    this.raw.precise = value;
  }

  get root(): InteractionManagerRaw<any>['root'] {
    return this.raw.root;
  }

  set root(value: InteractionManagerRaw<any>['root']) {
    this.raw.root = value;
  }

  get signalSubscriberCounts(): Map<InteractionSignalName, number> {
    return this.raw.signalSubscriberCounts;
  }

  set signalSubscriberCounts(value: Map<InteractionSignalName, number>) {
    this.raw.signalSubscriberCounts = value;
  }

  get spatialIndex(): SpatialIndex2D | null {
    const raw = this.raw.spatialIndex;
    return raw === null || raw === undefined ? raw : SpatialIndex2D.from(raw);
  }

  set spatialIndex(value: SpatialIndex2D | SpatialIndex2DRaw | null) {
    this.raw.spatialIndex = value instanceof Entity ? value.raw : value;
  }

  get suppressTouchHover(): boolean {
    return this.raw.suppressTouchHover;
  }

  set suppressTouchHover(value: boolean) {
    this.raw.suppressTouchHover = value;
  }

  get trackedSignalSlots(): InteractionManagerRaw<any>['trackedSignalSlots'] {
    return this.raw.trackedSignalSlots;
  }

  set trackedSignalSlots(value: InteractionManagerRaw<any>['trackedSignalSlots']) {
    this.raw.trackedSignalSlots = value;
  }

  get trackedSubscribersOnly(): boolean {
    return this.raw.trackedSubscribersOnly;
  }

  set trackedSubscribersOnly(value: boolean) {
    this.raw.trackedSubscribersOnly = value;
  }

  capturePointer(pointerId: number, target: any): void {
    captureInteractionPointer(this.raw, pointerId, target);
  }

  /**
   * Adds a priority-ordered layer before Flight signal dispatch and returns an idempotent disconnect.
   * Equal priorities retain connection order. Each dispatch snapshots the current list: additions wait
   * for the next dispatch, while a layer removed during the walk still receives the current one.
   */
  connectDispatchLayer(
    layer: InteractionDispatchLayer<any>,
    options?: Readonly<InteractionDispatchLayerOptions>,
  ): () => void {
    return connectInteractionDispatchLayer(this.raw, layer, options);
  }

  dispatchContextMenu(x: number, y: number, button?: number, options?: Readonly<InteractionPointerOptions>): void {
    dispatchInteractionContextMenu(this.raw, x, y, button, options);
  }

  dispatchKeyDown(key: string, keyCode?: number, modifiers?: Readonly<Partial<KeyboardEventData>>): void {
    dispatchInteractionKeyDown(this.raw, key, keyCode, modifiers);
  }

  dispatchKeyUp(key: string, keyCode?: number, modifiers?: Readonly<Partial<KeyboardEventData>>): void {
    dispatchInteractionKeyUp(this.raw, key, keyCode, modifiers);
  }

  dispatchPointerCancel(x: number, y: number, options?: Readonly<InteractionPointerOptions>): void {
    dispatchInteractionPointerCancel(this.raw, x, y, options);
  }

  dispatchPointerDown(x: number, y: number, button?: number, options?: Readonly<InteractionPointerOptions>): void {
    dispatchInteractionPointerDown(this.raw, x, y, button, options);
  }

  /**
   * The pointer left the surface: its hovered node and that node's ancestors receive pointer-out and
   * roll-out, and the pointer hovers nothing until it moves again. A press in progress, its capture and
   * its click state are kept, so a drag that leaves and returns still ends where it is released.
   */
  dispatchPointerLeave(options?: Readonly<InteractionPointerOptions>): void {
    dispatchInteractionPointerLeave(this.raw, options);
  }

  dispatchPointerMove(x: number, y: number, button?: number, options?: Readonly<InteractionPointerOptions>): void {
    dispatchInteractionPointerMove(this.raw, x, y, button, options);
  }

  dispatchPointerUp(
    x: number,
    y: number,
    button?: number,
    time?: number,
    options?: Readonly<InteractionPointerOptions>,
  ): void {
    dispatchInteractionPointerUp(this.raw, x, y, button, time, options);
  }

  dispatchWheel(
    x: number,
    y: number,
    deltaX?: number,
    deltaY?: number,
    options?: Readonly<InteractionPointerOptions>,
  ): void {
    dispatchInteractionWheel(this.raw, x, y, deltaX, deltaY, options);
  }

  /**
   * Picks the topmost hit among the broadphase candidates at world-space (x, y), matching the tree walk's
   * front-to-back priority (smallest candidate rank wins). Requires `manager.spatialIndex` populated by
   * `refreshInteractionSpatialIndex`; returns null when no candidate's precise region contains the point.
   * The manager's dispatch uses this automatically when a `spatialIndex` is set — callers rarely invoke it.
   */
  findSpatialTarget(x: number, y: number, precise?: boolean): any | null {
    return findSpatialInteractionTarget(this.raw, x, y, precise);
  }

  /** Re-resolves and immediately applies the cursor for the manager's current rollover target. */
  invalidateCursor(): void {
    invalidateInteractionCursor(this.raw);
  }

  /**
   * Rebuilds `manager.spatialIndex` from the current scene. Walks the eligible, atomic candidates in
   * front-to-back order — mirroring `findGraphHitTarget` (reverse child order; an atomic `hitArea` unit is
   * indexed and not descended) — and inserts each by its world-bounds AABB. The world bounds are a
   * conservative superset; `hitTestNodeRegion` confirms each candidate precisely on query. Call after the
   * scene graph or transforms change; a no-op without a `spatialIndex`.
   */
  refreshSpatialIndex(): void {
    refreshInteractionSpatialIndex(this.raw);
  }

  releasePointer(pointerId: number): void {
    releaseInteractionPointer(this.raw, pointerId);
  }
}
