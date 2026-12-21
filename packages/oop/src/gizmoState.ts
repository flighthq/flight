import type {
  GizmoCreateOptions,
  GizmoMode,
  GizmoPivot,
  GizmoSignals,
  GizmoSpace,
  GizmoState as GizmoStateRaw,
} from '@flighthq/gizmo/contract';
import {
  createGizmoState,
  disposeGizmoState,
  getGizmoMode,
  getGizmoSignals,
  getGizmoSpace,
  setGizmoCustomPivot,
  setGizmoMode,
  setGizmoPivot,
  setGizmoSelectionOutlineColor,
  setGizmoSelectionOutlineEnabled,
  setGizmoSnapRotation,
  setGizmoSnapScale,
  setGizmoSnapTranslate,
  setGizmoSpace,
  updateGizmo,
} from '@flighthq/gizmo/contract';
import type { NodeAny } from '@flighthq/node/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';

export class GizmoState extends Entity {
  declare readonly raw: GizmoStateRaw<any>;

  constructor(raw: GizmoStateRaw<any>) {
    super(raw);
  }

  static create<NodeType extends NodeAny>(options: Readonly<GizmoCreateOptions<NodeType>>): GizmoState {
    return new GizmoState(createGizmoState(options));
  }

  static override from(raw: GizmoStateRaw<any>): GizmoState {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new GizmoState(raw);
    if (wrapper instanceof GizmoState) return wrapper;
    throw new TypeError('Cannot create GizmoState: the entity already has a different wrapper');
  }

  get mode(): GizmoMode {
    return getGizmoMode(this.raw);
  }

  set mode(mode: GizmoMode) {
    setGizmoMode(this.raw, mode);
  }

  get signals(): Readonly<GizmoSignals> {
    return getGizmoSignals(this.raw);
  }

  get space(): GizmoSpace {
    return getGizmoSpace(this.raw);
  }

  set space(space: GizmoSpace) {
    setGizmoSpace(this.raw, space);
  }

  dispose(): void {
    disposeGizmoState(this.raw);
  }

  setCustomPivot(x: number, y: number): void {
    setGizmoCustomPivot(this.raw, x, y);
  }

  setPivot(pivot: GizmoPivot): void {
    setGizmoPivot(this.raw, pivot);
  }

  /** Sets the selection outline's `color`, a packed 0xRRGGBBAA color (build one with `packColor` or `packOpaqueColor` from `@flighthq/color`). */
  setSelectionOutlineColor(color: number): void {
    setGizmoSelectionOutlineColor(this.raw, color);
  }

  setSelectionOutlineEnabled(enabled: boolean): void {
    setGizmoSelectionOutlineEnabled(this.raw, enabled);
  }

  setSnapRotation(degrees: number): void {
    setGizmoSnapRotation(this.raw, degrees);
  }

  setSnapScale(step: number): void {
    setGizmoSnapScale(this.raw, step);
  }

  setSnapTranslate(worldUnits: number): void {
    setGizmoSnapTranslate(this.raw, worldUnits);
  }

  update(): void {
    updateGizmo(this.raw);
  }
}
