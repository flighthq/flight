import type { AnimationClip as AnimationClipRaw } from '@flighthq/animation/contract';
import type { MatrixLike, Vector2Like } from '@flighthq/geometry/contract';
import type { Path as PathRaw } from '@flighthq/path/contract';
import type {
  AttachmentSkin2D,
  Bone2D,
  BoundingBoxAttachment2D,
  ClippingAttachment2D,
  MeshAttachment2D,
  PathAttachment2D,
  PointAttachment2D,
  RegionAttachment2D,
  Skeleton2D as Skeleton2DRaw,
  Skeleton2DConstraint,
  Skin2D as Skin2DRaw,
  Slot2D,
} from '@flighthq/skeleton2d/contract';
import {
  applyAnimationClipToSkeleton2D,
  cloneSkeleton2D,
  computeSkeleton2DBoneMatrices,
  computeSkeleton2DBoneWorldTransform,
  computeSkeleton2DBoundingBoxAttachmentVertices,
  computeSkeleton2DClippingAttachmentVertices,
  computeSkeleton2DPointAttachmentPosition,
  computeSkeleton2DPointAttachmentRotation,
  computeSkeleton2DRegionAttachmentVertices,
  computeSkeleton2DWorldTransforms,
  createSkeleton2D,
  deformSkeleton2DMeshAttachment,
  deformSkeleton2DPathAttachment,
  disposeSkeleton2D,
  equalsSkeleton2D,
  getSkeleton2DBoneIndexByName,
  getSkeleton2DBoneWorldMatrix,
  getSkeleton2DSkin,
  resetSkeleton2DToSetup,
  setSkeleton2DBindPose,
  setSkeleton2DSkin,
  skinSkeleton2DAttachmentPoints,
  solveSkeleton2DConstraints,
  solveSkeleton2DIkConstraint,
  solveSkeleton2DPathConstraint,
  solveSkeleton2DTransformConstraint,
  validateSkeleton2D,
} from '@flighthq/skeleton2d/contract';

import type { AnimationClip } from './animationClip.ts';
import { Entity, getEntityWrapperAs } from './entity.ts';
import type { Matrix } from './matrix.ts';
import type { Path } from './path.ts';
import type { Skin2D } from './skin2D.ts';
import type { Vector2 } from './vector2.ts';

export class Skeleton2D extends Entity {
  declare readonly raw: Skeleton2DRaw;

  constructor(raw: Skeleton2DRaw) {
    super(raw);
  }

  static create(bones: Bone2D[], slots?: Skeleton2DRaw['slots']): Skeleton2D {
    return new Skeleton2D(createSkeleton2D(bones, slots));
  }

  static override from(raw: Skeleton2DRaw): Skeleton2D {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new Skeleton2D(raw);
    if (wrapper instanceof Skeleton2D) return wrapper;
    throw new TypeError('Cannot create Skeleton2D: the entity already has a different wrapper');
  }

  get boneMatrices(): Float32Array {
    return this.raw.boneMatrices;
  }

  set boneMatrices(value: Float32Array) {
    this.raw.boneMatrices = value;
  }

  get bones(): Bone2D[] {
    return this.raw.bones;
  }

  set bones(value: Bone2D[]) {
    this.raw.bones = value;
  }

  get inverseBindMatrices(): Float32Array {
    return this.raw.inverseBindMatrices;
  }

  set inverseBindMatrices(value: Float32Array) {
    this.raw.inverseBindMatrices = value;
  }

  get skins(): AttachmentSkin2D[] | null | undefined {
    return this.raw.skins;
  }

  set skins(value: AttachmentSkin2D[] | null | undefined) {
    this.raw.skins = value;
  }

  get slots(): Slot2D[] | null | undefined {
    return this.raw.slots;
  }

  set slots(value: Slot2D[] | null | undefined) {
    this.raw.slots = value;
  }

  get worldMatrices(): Float32Array {
    return this.raw.worldMatrices;
  }

  set worldMatrices(value: Float32Array) {
    this.raw.worldMatrices = value;
  }

  applyAnimationClipTo(
    clip: AnimationClip | Readonly<AnimationClipRaw>,
    pose: Skeleton2D | Skeleton2DRaw,
    time: number,
  ): void {
    applyAnimationClipToSkeleton2D(
      clip instanceof Entity ? clip.raw : clip,
      this.raw,
      pose instanceof Entity ? pose.raw : pose,
      time,
    );
  }

  clone(): Skeleton2D {
    return Skeleton2D.from(cloneSkeleton2D(this.raw));
  }

  computeBoneMatrices(): void {
    computeSkeleton2DBoneMatrices(this.raw);
  }

  computeBoneWorldTransform(boneIndex: number): void {
    computeSkeleton2DBoneWorldTransform(this.raw, boneIndex);
  }

  computeBoundingBoxAttachmentVertices(
    attachment: Readonly<BoundingBoxAttachment2D>,
    boneIndex: number,
    out: Float32Array,
    deform?: Readonly<Float32Array> | null,
  ): void {
    computeSkeleton2DBoundingBoxAttachmentVertices(out, attachment, this.raw, boneIndex, deform);
  }

  computeClippingAttachmentVertices(
    attachment: Readonly<ClippingAttachment2D>,
    boneIndex: number,
    out: Float32Array,
    deform?: Readonly<Float32Array> | null,
  ): void {
    computeSkeleton2DClippingAttachmentVertices(out, attachment, this.raw, boneIndex, deform);
  }

  computePointAttachmentPosition(
    attachment: Readonly<PointAttachment2D>,
    boneIndex: number,
    out: Vector2 | Vector2Like,
  ): void {
    computeSkeleton2DPointAttachmentPosition(out instanceof Entity ? out.raw : out, attachment, this.raw, boneIndex);
  }

  computePointAttachmentRotation(attachment: Readonly<PointAttachment2D>, boneIndex: number): number {
    return computeSkeleton2DPointAttachmentRotation(attachment, this.raw, boneIndex);
  }

  computeRegionAttachmentVertices(
    attachment: Readonly<RegionAttachment2D>,
    boneIndex: number,
    out: Float32Array,
  ): void {
    computeSkeleton2DRegionAttachmentVertices(out, attachment, this.raw, boneIndex);
  }

  computeWorldTransforms(): void {
    computeSkeleton2DWorldTransforms(this.raw);
  }

  deformMeshAttachment(
    attachment: Readonly<MeshAttachment2D>,
    boneIndex: number,
    out: Float32Array,
    deform?: Readonly<Float32Array> | null,
  ): void {
    deformSkeleton2DMeshAttachment(out, attachment, this.raw, boneIndex, deform);
  }

  deformPathAttachment(
    attachment: Readonly<PathAttachment2D>,
    boneIndex: number,
    out: Path | PathRaw,
    deform?: Readonly<Float32Array> | null,
  ): void {
    deformSkeleton2DPathAttachment(out instanceof Entity ? out.raw : out, attachment, this.raw, boneIndex, deform);
  }

  dispose(): void {
    disposeSkeleton2D(this.raw);
  }

  equals(b: Skeleton2D | Readonly<Skeleton2DRaw>): boolean {
    return equalsSkeleton2D(this.raw, b instanceof Entity ? b.raw : b);
  }

  getBoneIndexByName(name: string): number {
    return getSkeleton2DBoneIndexByName(this.raw, name);
  }

  getBoneWorldMatrix(boneIndex: number, out: Matrix | MatrixLike): boolean {
    return getSkeleton2DBoneWorldMatrix(out instanceof Entity ? out.raw : out, this.raw, boneIndex);
  }

  getSkin(name: string): AttachmentSkin2D | null {
    return getSkeleton2DSkin(this.raw, name);
  }

  resetToSetup(pose: Skeleton2D | Skeleton2DRaw): void {
    resetSkeleton2DToSetup(this.raw, pose instanceof Entity ? pose.raw : pose);
  }

  setBindPose(): void {
    setSkeleton2DBindPose(this.raw);
  }

  setSkin(skin: Readonly<AttachmentSkin2D>): void {
    setSkeleton2DSkin(this.raw, skin);
  }

  skinAttachmentPoints(
    skin: Skin2D | Readonly<Skin2DRaw> | null | undefined,
    vertices: Readonly<Float32Array> | null | undefined,
    boneIndex: number,
    deform: Readonly<Float32Array> | null,
    subject: string,
    out: Float32Array | number[],
  ): void {
    skinSkeleton2DAttachmentPoints(
      out,
      skin instanceof Entity ? skin.raw : skin,
      vertices,
      this.raw,
      boneIndex,
      deform,
      subject,
    );
  }

  solveConstraints(constraints: readonly Readonly<Skeleton2DConstraint>[]): void {
    solveSkeleton2DConstraints(this.raw, constraints);
  }

  solveIkConstraint(constraint: Readonly<Skeleton2DConstraint>): void {
    solveSkeleton2DIkConstraint(this.raw, constraint);
  }

  solvePathConstraint(constraint: Readonly<Skeleton2DConstraint>): void {
    solveSkeleton2DPathConstraint(this.raw, constraint);
  }

  solveTransformConstraint(constraint: Readonly<Skeleton2DConstraint>): void {
    solveSkeleton2DTransformConstraint(this.raw, constraint);
  }

  validate(): string | null {
    return validateSkeleton2D(this.raw);
  }
}
