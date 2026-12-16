import type { ImportDiagnostic as ImportDiagnosticRaw } from '@flighthq/importdiagnostics/contract';
import type {
  Awd2ParseState as Awd2ParseStateRaw,
  Awd2ParsedCamera,
  Awd2ParsedContainer,
  Awd2ParsedGeometry,
  Awd2ParsedLight,
  Awd2ParsedLightPicker,
  Awd2ParsedMaterial,
  Awd2ParsedMeshInstance,
  Awd2ParsedSkeleton,
  Awd2ParsedSkeletonAnimation,
  Awd2ParsedSkeletonPose,
  Awd2ParsedTexture,
} from '@flighthq/scene3d-formats/contract';
import { createAwd2ParseState } from '@flighthq/scene3d-formats/contract';
import type { Scene3DDocument } from '@flighthq/scene3d/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';

export class Awd2ParseState extends Entity {
  declare readonly raw: Awd2ParseStateRaw;

  constructor(raw: Awd2ParseStateRaw) {
    super(raw);
  }

  static create(
    document: Scene3DDocument,
    source: Uint8Array,
    view: DataView,
    diagnostics: ImportDiagnosticRaw[] | undefined,
  ): Awd2ParseState {
    return new Awd2ParseState(createAwd2ParseState(document, source, view, diagnostics));
  }

  static override from(raw: Awd2ParseStateRaw): Awd2ParseState {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new Awd2ParseState(raw);
    if (wrapper instanceof Awd2ParseState) return wrapper;
    throw new TypeError('Cannot create Awd2ParseState: the entity already has a different wrapper');
  }

  get cameras(): Map<number, Awd2ParsedCamera> {
    return this.raw.cameras;
  }

  get containers(): Map<number, Awd2ParsedContainer> {
    return this.raw.containers;
  }

  get diagnostics(): ImportDiagnosticRaw[] | undefined {
    return this.raw.diagnostics;
  }

  get document(): Scene3DDocument {
    return this.raw.document;
  }

  get geometries(): Map<number, Awd2ParsedGeometry[]> {
    return this.raw.geometries;
  }

  get lightPickers(): Map<number, Awd2ParsedLightPicker> {
    return this.raw.lightPickers;
  }

  get lights(): Map<number, Awd2ParsedLight> {
    return this.raw.lights;
  }

  get materials(): Map<number, Awd2ParsedMaterial> {
    return this.raw.materials;
  }

  get meshInstances(): Map<number, Awd2ParsedMeshInstance> {
    return this.raw.meshInstances;
  }

  get nodeIndexForBlock(): Map<number, number> {
    return this.raw.nodeIndexForBlock;
  }

  get resolveMaterial(): ((materialId: number) => number) | null {
    return this.raw.resolveMaterial;
  }

  set resolveMaterial(value: ((materialId: number) => number) | null) {
    this.raw.resolveMaterial = value;
  }

  get skeletonAnimations(): Map<number, Awd2ParsedSkeletonAnimation> {
    return this.raw.skeletonAnimations;
  }

  get skeletonJointNodeIndices(): number[] {
    return this.raw.skeletonJointNodeIndices;
  }

  set skeletonJointNodeIndices(value: number[]) {
    this.raw.skeletonJointNodeIndices = value;
  }

  get skeletonPoses(): Map<number, Awd2ParsedSkeletonPose> {
    return this.raw.skeletonPoses;
  }

  get skeletons(): Map<number, Awd2ParsedSkeleton> {
    return this.raw.skeletons;
  }

  get skinIndex(): number | undefined {
    return this.raw.skinIndex;
  }

  set skinIndex(value: number | undefined) {
    this.raw.skinIndex = value;
  }

  get source(): Uint8Array {
    return this.raw.source;
  }

  get textures(): Map<number, Awd2ParsedTexture> {
    return this.raw.textures;
  }

  get view(): DataView {
    return this.raw.view;
  }
}
