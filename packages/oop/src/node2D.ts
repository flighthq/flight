import type { ClipRegion as ClipRegionRaw } from '@flighthq/clip/contract';
import type { Kind } from '@flighthq/entity/contract';
import type { MatrixLike, RectangleLike, Transform2DLike, Vector2Like } from '@flighthq/geometry/contract';
import type { BlendMode, Material2D, MaterialData } from '@flighthq/materials/contract';
import type { Spatial2DNode, Transform2DNode } from '@flighthq/node/contract';
import {
  computeNodeBoundsRectangle,
  computeNodeRootLocalBoundsRectangle,
  convertNodeVector2GlobalToLocal,
  convertNodeVector2LocalToGlobal,
  ensureNodeLocalBoundsRectangle,
  ensureNodeLocalMatrix,
  ensureNodeParentBoundsRectangle,
  ensureNodeWorldBoundsRectangle,
  ensureNodeWorldMatrix,
  getNodeHeight,
  getNodeLocalBoundsRectangle,
  getNodeLocalMatrix,
  getNodeParentBoundsRectangle,
  getNodeTransform2D,
  getNodeWidth,
  getNodeWorldBoundsRectangle,
  getNodeWorldMatrix,
  reparentNode,
  setNodeHeight,
  setNodeLocalMatrix,
  setNodeTransform2D,
  setNodeWidth,
} from '@flighthq/node/contract';
import type {
  Node2D as Node2DRaw,
  Node2DDataFactory,
  Node2DRuntime,
  Node2DRuntimeFactory,
} from '@flighthq/scene2d/contract';
import { createNode2D, setNode2DClip } from '@flighthq/scene2d/contract';

import { ClipRegion } from './clipRegion.ts';
import { Entity, getEntityWrapperAs } from './entity.ts';
import { getEntityClass } from './entityClasses.ts';
import { Matrix } from './matrix.ts';
import { Node } from './node.ts';
import { Rectangle } from './rectangle.ts';
import type { Transform2D } from './transform2D.ts';
import type { Vector2 } from './vector2.ts';

export class Node2D extends Node {
  declare readonly raw: Node2DRaw;

  constructor(raw: Node2DRaw) {
    super(raw);
  }

  static create<R extends Node2DRuntime>(
    kind: Kind,
    createData?: Node2DDataFactory,
    createNode2DRuntimeFactory?: Node2DRuntimeFactory<R>,
  ): Node2D {
    return new Node2D(createNode2D(kind, createData, createNode2DRuntimeFactory));
  }

  static override from(raw: Node2DRaw): Node2D {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) {
      const Class = getEntityClass(raw.kind);
      return Class !== null && Class.prototype instanceof Node2D ? (new Class(raw) as Node2D) : new Node2D(raw);
    }
    if (wrapper instanceof Node2D) return wrapper;
    throw new TypeError('Cannot create Node2D: the entity already has a different wrapper');
  }

  get alpha(): number {
    return this.raw.alpha;
  }

  set alpha(value: number) {
    this.raw.alpha = value;
  }

  get blendMode(): BlendMode | null {
    return this.raw.blendMode;
  }

  set blendMode(value: BlendMode | null) {
    this.raw.blendMode = value;
  }

  get clip(): ClipRegion | null {
    const raw = this.raw.clip;
    return raw === null || raw === undefined ? raw : ClipRegion.from(raw);
  }

  set clip(value: ClipRegion | ClipRegionRaw | null) {
    setNode2DClip(this.raw, value instanceof Entity ? value.raw : value);
  }

  get height(): number {
    return getNodeHeight(this.raw);
  }

  set height(value: number) {
    setNodeHeight(this.raw, value);
  }

  /**
   * Object's own bounds (not including children)
   */
  get localBoundsRectangle(): Readonly<Rectangle> {
    return Rectangle.from(getNodeLocalBoundsRectangle(this.raw));
  }

  get localMatrix(): Readonly<Matrix> {
    return Matrix.from(getNodeLocalMatrix(this.raw));
  }

  set localMatrix(source: Matrix | Readonly<MatrixLike>) {
    setNodeLocalMatrix(this.raw, source instanceof Entity ? source.raw : source);
  }

  get material(): Material2D | null {
    return this.raw.material;
  }

  set material(value: Material2D | null) {
    this.raw.material = value;
  }

  get materialData(): MaterialData | null {
    return this.raw.materialData;
  }

  set materialData(value: MaterialData | null) {
    this.raw.materialData = value;
  }

  /**
   * localBoundsRectangle * localTransform
   */
  get parentBoundsRectangle(): Readonly<Rectangle> {
    return Rectangle.from(getNodeParentBoundsRectangle(this.raw));
  }

  get pivotX(): number {
    return this.raw.pivotX;
  }

  set pivotX(value: number) {
    this.raw.pivotX = value;
  }

  get pivotY(): number {
    return this.raw.pivotY;
  }

  set pivotY(value: number) {
    this.raw.pivotY = value;
  }

  get rotation(): number {
    return this.raw.rotation;
  }

  set rotation(value: number) {
    this.raw.rotation = value;
  }

  get scaleX(): number {
    return this.raw.scaleX;
  }

  set scaleX(value: number) {
    this.raw.scaleX = value;
  }

  get scaleY(): number {
    return this.raw.scaleY;
  }

  set scaleY(value: number) {
    this.raw.scaleY = value;
  }

  get skewX(): number {
    return this.raw.skewX;
  }

  set skewX(value: number) {
    this.raw.skewX = value;
  }

  get skewY(): number {
    return this.raw.skewY;
  }

  set skewY(value: number) {
    this.raw.skewY = value;
  }

  get visible(): boolean {
    return this.raw.visible;
  }

  set visible(value: boolean) {
    this.raw.visible = value;
  }

  get width(): number {
    return getNodeWidth(this.raw);
  }

  set width(value: number) {
    setNodeWidth(this.raw, value);
  }

  /**
   * Object's bounds in world space (including children)
   */
  get worldBoundsRectangle(): Readonly<Rectangle> {
    return Rectangle.from(getNodeWorldBoundsRectangle(this.raw));
  }

  get worldMatrix(): Readonly<Matrix> {
    return Matrix.from(getNodeWorldMatrix(this.raw));
  }

  get x(): number {
    return this.raw.x;
  }

  set x(value: number) {
    this.raw.x = value;
  }

  get y(): number {
    return this.raw.y;
  }

  set y(value: number) {
    this.raw.y = value;
  }

  /**
   * Writes a rectangle which defines the area of the scene node
   * relative to the coordinate system of the `targetCoordinateSpace` object.
   **/
  computeBoundsRectangle(
    targetCoordinateSpace: Spatial2DNode<any> | null | undefined,
    out: Rectangle | RectangleLike,
  ): void {
    computeNodeBoundsRectangle(out instanceof Entity ? out.raw : out, this.raw, targetCoordinateSpace);
  }

  /**
   * Writes the tight bounds of `root` and its enabled descendants in a coordinate system where the
   * root's own local transform is identity. A child's transform is still relative to the root and
   * nested transforms compose normally.
   *
   * This differs intentionally from computeNodeBoundsRectangle(out, root, root): that helper transforms
   * an axis-aligned world box back into root space, which cannot recover tight bounds after a root
   * rotation. Offscreen subtree capture uses this contract together with
   * computeScene2DRenderTargetTransform so the root transform cancels exactly.
   */
  computeRootLocalBoundsRectangle(out: Rectangle | RectangleLike): void {
    computeNodeRootLocalBoundsRectangle(out instanceof Entity ? out.raw : out, this.raw);
  }

  /**
   * Converts the `vector` object from the Scene2D (global) coordinates
   * to the display object's (local) coordinates.
   **/
  convertVector2GlobalToLocal(vector: Vector2 | Readonly<Vector2Like>, out: Vector2 | Vector2Like): void {
    convertNodeVector2GlobalToLocal(
      out instanceof Entity ? out.raw : out,
      this.raw,
      vector instanceof Entity ? vector.raw : vector,
    );
  }

  /**
   * Converts the `vector` object from the display object's (local)
   * coordinates to world coordinates.
   **/
  convertVector2LocalToGlobal(vector: Vector2 | Readonly<Vector2Like>, out: Vector2 | Vector2Like): void {
    convertNodeVector2LocalToGlobal(
      out instanceof Entity ? out.raw : out,
      this.raw,
      vector instanceof Entity ? vector.raw : vector,
    );
  }

  ensureLocalBoundsRectangle(): void {
    ensureNodeLocalBoundsRectangle(this.raw);
  }

  ensureLocalMatrix(): void {
    ensureNodeLocalMatrix(this.raw);
  }

  ensureParentBoundsRectangle(): void {
    ensureNodeParentBoundsRectangle(this.raw);
  }

  ensureWorldBoundsRectangle(): void {
    ensureNodeWorldBoundsRectangle(this.raw);
  }

  ensureWorldMatrix(): void {
    ensureNodeWorldMatrix(this.raw);
  }

  getTransform2D(out: Transform2D | Transform2DLike): void {
    getNodeTransform2D(out instanceof Entity ? out.raw : out, this.raw);
  }

  /**
   * Moves a child to a new parent while preserving its world-space position, and reports whether it
   * did. The child's local transform fields are recomputed so its effective world transform remains
   * unchanged. Its pivot is preserved; rotation and skew may be reparameterized because a general
   * affine matrix has multiple equivalent decompositions.
   *
   * Returns `false`, having changed NOTHING — neither the attachment nor the transform — when
   * `newParent`'s world matrix has no inverse (a zero scale anywhere in its ancestry). This is not a
   * computation that went wrong: under a singular parent there EXISTS no local transform that would
   * preserve the child's world transform, so there is no right answer to write and inventing one is
   * the defect. Declining whole is what keeps the caller out of a half-applied state it would have to
   * untangle without being told which half happened.
   *
   * To reparent without preserving world position (keeping local TRS unchanged), use addNodeChild
   * instead — that is also the composition to reach for when a caller wants the attachment regardless.
   */
  reparent(newParent: Transform2DNode<any>): boolean {
    return reparentNode(this.raw, newParent);
  }

  setTransform2D(source: Transform2D | Readonly<Transform2DLike>): void {
    setNodeTransform2D(this.raw, source instanceof Entity ? source.raw : source);
  }
}
