import type {
  ClipGuards as ClipGuardsRaw,
  ClipRegion as ClipRegionRaw,
  ClipRegionExplanation,
} from '@flighthq/clip/contract';
import {
  acquireClipRegion,
  clipRegionContainsClipRegion,
  clipRegionContainsPoint,
  clipRegionContainsRectangle,
  clipRegionIntersectsClipRegion,
  clipRegionIntersectsRectangle,
  cloneClipRegion,
  copyClipRegion,
  createClipRegionFromCircle,
  createClipRegionFromEllipse,
  createClipRegionFromPath,
  createClipRegionFromRectangle,
  createClipRegionFromRoundedRectangle,
  equalsClipRegion,
  explainClipRegion,
  getClipRegionBounds,
  intersectClipRegions,
  invalidateClipRegion,
  isClipRegionEmpty,
  isClipRegionRectangular,
  normalizeClipRegion,
  releaseClipRegion,
  releaseGuardedClipRegion,
  setClipRegionToRectangle,
  transformClipRegion,
  unionClipRegions,
} from '@flighthq/clip/contract';
import type { MatrixLike, Rectangle as RectangleRaw, RectangleLike } from '@flighthq/geometry/contract';
import type { Path as PathRaw } from '@flighthq/path/contract';

import type { ClipGuards } from './clipGuards.ts';
import { Entity, getEntityWrapperAs } from './entity.ts';
import type { Matrix } from './matrix.ts';
import type { Path } from './path.ts';
import { Rectangle } from './rectangle.ts';

export class ClipRegion extends Entity {
  declare readonly raw: ClipRegionRaw;

  constructor(raw: ClipRegionRaw) {
    super(raw);
  }

  static acquire(): ClipRegion {
    return ClipRegion.from(acquireClipRegion());
  }

  static createFromCircle(x: number, y: number, radius: number, tolerance?: number): ClipRegion {
    return ClipRegion.from(createClipRegionFromCircle(x, y, radius, tolerance));
  }

  static createFromEllipse(rectangle: Rectangle | Readonly<RectangleLike>, tolerance?: number): ClipRegion {
    return ClipRegion.from(
      createClipRegionFromEllipse(rectangle instanceof Entity ? rectangle.raw : rectangle, tolerance),
    );
  }

  static createFromPath(path: Path | Readonly<PathRaw>, tolerance?: number): ClipRegion {
    return ClipRegion.from(createClipRegionFromPath(path instanceof Entity ? path.raw : path, tolerance));
  }

  static createFromRectangle(rectangle: Rectangle | Readonly<RectangleLike>): ClipRegion {
    return ClipRegion.from(createClipRegionFromRectangle(rectangle instanceof Entity ? rectangle.raw : rectangle));
  }

  static createFromRoundedRectangle(
    rectangle: Rectangle | Readonly<RectangleLike>,
    radius: number,
    tolerance?: number,
  ): ClipRegion {
    return ClipRegion.from(
      createClipRegionFromRoundedRectangle(rectangle instanceof Entity ? rectangle.raw : rectangle, radius, tolerance),
    );
  }

  static override from(raw: ClipRegionRaw): ClipRegion {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new ClipRegion(raw);
    if (wrapper instanceof ClipRegion) return wrapper;
    throw new TypeError('Cannot create ClipRegion: the entity already has a different wrapper');
  }

  get contours(): number[][] | null {
    return this.raw.contours;
  }

  set contours(value: number[][] | null) {
    this.raw.contours = value;
  }

  get rect(): Rectangle {
    const raw = this.raw.rect;
    return Rectangle.from(raw);
  }

  set rect(value: Rectangle | RectangleRaw) {
    this.raw.rect = value instanceof Entity ? value.raw : value;
  }

  get version(): number {
    return this.raw.version;
  }

  set version(value: number) {
    this.raw.version = value;
  }

  get winding(): ClipRegionRaw['winding'] {
    return this.raw.winding;
  }

  set winding(value: ClipRegionRaw['winding']) {
    this.raw.winding = value;
  }

  clone(): ClipRegion {
    return ClipRegion.from(cloneClipRegion(this.raw));
  }

  containsClipRegion(b: ClipRegion | ClipRegionRaw): boolean {
    return clipRegionContainsClipRegion(this.raw, b instanceof Entity ? b.raw : b);
  }

  containsPoint(x: number, y: number): boolean {
    return clipRegionContainsPoint(this.raw, x, y);
  }

  containsRectangle(rectangle: Rectangle | Readonly<RectangleLike>): boolean {
    return clipRegionContainsRectangle(this.raw, rectangle instanceof Entity ? rectangle.raw : rectangle);
  }

  copy(out: ClipRegion = this): ClipRegion {
    copyClipRegion(out.raw, this.raw);
    return out;
  }

  equals(b: ClipRegion | ClipRegionRaw): boolean {
    return equalsClipRegion(this.raw, b instanceof Entity ? b.raw : b);
  }

  explain(): ClipRegionExplanation {
    return explainClipRegion(this.raw);
  }

  getBounds(out: Rectangle | RectangleLike): void {
    getClipRegionBounds(out instanceof Entity ? out.raw : out, this.raw);
  }

  intersect(b: ClipRegion | ClipRegionRaw, out: ClipRegion = this): ClipRegion {
    intersectClipRegions(out.raw, this.raw, b instanceof Entity ? b.raw : b);
    return out;
  }

  intersectsClipRegion(b: ClipRegion | ClipRegionRaw): boolean {
    return clipRegionIntersectsClipRegion(this.raw, b instanceof Entity ? b.raw : b);
  }

  intersectsRectangle(rectangle: Rectangle | Readonly<RectangleLike>): boolean {
    return clipRegionIntersectsRectangle(this.raw, rectangle instanceof Entity ? rectangle.raw : rectangle);
  }

  invalidate(): void {
    invalidateClipRegion(this.raw);
  }

  isEmpty(): boolean {
    return isClipRegionEmpty(this.raw);
  }

  isRectangular(): boolean {
    return isClipRegionRectangular(this.raw);
  }

  normalize(out: ClipRegion = this): ClipRegion {
    normalizeClipRegion(out.raw, this.raw);
    return out;
  }

  release(): void {
    releaseClipRegion(this.raw);
  }

  /**
   * Releases `clip` to the pool like `releaseClipRegion`, with two checks the plain release does
   * not make. A region already in the pool is reported once through `guards` and left untouched:
   * it is neither modified nor enqueued again. A first, valid release empties the region (empty
   * rectangle, no contours, version bumped) before pooling it, so a caller still holding it reads
   * empty results rather than stale geometry, and `explainClipRegion` reports it released until
   * it is acquired again. Once the pool hands the object out again, an old holder is an alias of the
   * new owner and nothing can tell them apart; there is no per-operation use-after-release warning.
   */
  releaseGuarded(guards: ClipGuards | Readonly<ClipGuardsRaw>): void {
    releaseGuardedClipRegion(guards instanceof Entity ? guards.raw : guards, this.raw);
  }

  setToRectangle(rectangle: Rectangle | Readonly<RectangleLike>): this {
    setClipRegionToRectangle(this.raw, rectangle instanceof Entity ? rectangle.raw : rectangle);
    return this;
  }

  transform(matrix: Matrix | Readonly<MatrixLike>, out: ClipRegion = this): ClipRegion {
    transformClipRegion(out.raw, this.raw, matrix instanceof Entity ? matrix.raw : matrix);
    return out;
  }

  union(b: ClipRegion | ClipRegionRaw, out: ClipRegion = this): ClipRegion {
    unionClipRegions(out.raw, this.raw, b instanceof Entity ? b.raw : b);
    return out;
  }
}
