import type {
  LayoutResolutionExplanation,
  LayoutResolutionFailureKind,
  LayoutResolutionGuard,
  LayoutResolver,
  LayoutState as LayoutStateRaw,
  LayoutTree,
} from '@flighthq/layout/contract';
import {
  createLayoutState,
  enableLayoutGuards,
  explainLayoutResolution,
  registerAnchorLayoutResolver,
  registerFlexLayoutResolver,
  registerGridLayoutResolver,
  registerLayoutResolver,
} from '@flighthq/layout/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';

export class LayoutState extends Entity {
  declare readonly raw: LayoutStateRaw;

  constructor(raw: LayoutStateRaw = createLayoutState()) {
    super(raw);
  }

  static create(): LayoutState {
    return new LayoutState(createLayoutState());
  }

  static override from(raw: LayoutStateRaw): LayoutState {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new LayoutState(raw);
    if (wrapper instanceof LayoutState) return wrapper;
    throw new TypeError('Cannot create LayoutState: the entity already has a different wrapper');
  }

  get guard(): LayoutResolutionGuard | null {
    return this.raw.guard;
  }

  set guard(value: LayoutResolutionGuard | null) {
    this.raw.guard = value;
  }

  get lastFailureActualLength(): number {
    return this.raw.lastFailureActualLength;
  }

  set lastFailureActualLength(value: number) {
    this.raw.lastFailureActualLength = value;
  }

  get lastFailureKind(): LayoutResolutionFailureKind | null {
    return this.raw.lastFailureKind;
  }

  set lastFailureKind(value: LayoutResolutionFailureKind | null) {
    this.raw.lastFailureKind = value;
  }

  get lastFailureNodeIndex(): number {
    return this.raw.lastFailureNodeIndex;
  }

  set lastFailureNodeIndex(value: number) {
    this.raw.lastFailureNodeIndex = value;
  }

  get lastFailureParentIndex(): number {
    return this.raw.lastFailureParentIndex;
  }

  set lastFailureParentIndex(value: number) {
    this.raw.lastFailureParentIndex = value;
  }

  get lastFailureRequiredLength(): number {
    return this.raw.lastFailureRequiredLength;
  }

  set lastFailureRequiredLength(value: number) {
    this.raw.lastFailureRequiredLength = value;
  }

  get lastFailureResolverKind(): string | null {
    return this.raw.lastFailureResolverKind;
  }

  set lastFailureResolverKind(value: string | null) {
    this.raw.lastFailureResolverKind = value;
  }

  get resolvers(): Map<string, LayoutResolver> {
    return this.raw.resolvers;
  }

  set resolvers(value: Map<string, LayoutResolver>) {
    this.raw.resolvers = value;
  }

  enableGuards(warningSink: LayoutResolutionGuard): void {
    enableLayoutGuards(this.raw, warningSink);
  }

  explainResolution(tree: Readonly<LayoutTree>, nodeIndex: number): LayoutResolutionExplanation | null {
    return explainLayoutResolution(this.raw, tree, nodeIndex);
  }

  registerAnchorResolver(): void {
    registerAnchorLayoutResolver(this.raw);
  }

  registerFlexResolver(): void {
    registerFlexLayoutResolver(this.raw);
  }

  registerGridResolver(): void {
    registerGridLayoutResolver(this.raw);
  }

  registerResolver(kind: string, resolver: LayoutResolver | null): void {
    registerLayoutResolver(this.raw, kind, resolver);
  }
}
