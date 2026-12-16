import type { Path as PathRaw, PathMeshTyped as PathMeshTypedRaw } from '@flighthq/path/contract';
import { acquirePathMeshTyped, releasePathMeshTyped } from '@flighthq/path/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';
import type { Path } from './path.ts';

export class PathMeshTyped extends Entity {
  declare readonly raw: PathMeshTypedRaw;

  constructor(raw: PathMeshTypedRaw) {
    super(raw);
  }

  static acquire(path: Path | Readonly<PathRaw>, tolerance?: number): PathMeshTyped {
    return PathMeshTyped.from(acquirePathMeshTyped(path instanceof Entity ? path.raw : path, tolerance));
  }

  static override from(raw: PathMeshTypedRaw): PathMeshTyped {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new PathMeshTyped(raw);
    if (wrapper instanceof PathMeshTyped) return wrapper;
    throw new TypeError('Cannot create PathMeshTyped: the entity already has a different wrapper');
  }

  get indices(): Uint32Array {
    return this.raw.indices;
  }

  set indices(value: Uint32Array) {
    this.raw.indices = value;
  }

  get vertices(): Float32Array {
    return this.raw.vertices;
  }

  set vertices(value: Float32Array) {
    this.raw.vertices = value;
  }

  release(): void {
    releasePathMeshTyped(this.raw);
  }
}
