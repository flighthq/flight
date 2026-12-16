import type { Path as PathRaw, PathMesh as PathMeshRaw } from '@flighthq/path/contract';
import { acquirePathMesh, releasePathMesh } from '@flighthq/path/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';
import type { Path } from './path.ts';

export class PathMesh extends Entity {
  declare readonly raw: PathMeshRaw;

  constructor(raw: PathMeshRaw) {
    super(raw);
  }

  static acquire(path: Path | Readonly<PathRaw>, tolerance?: number): PathMesh {
    return PathMesh.from(acquirePathMesh(path instanceof Entity ? path.raw : path, tolerance));
  }

  static override from(raw: PathMeshRaw): PathMesh {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new PathMesh(raw);
    if (wrapper instanceof PathMesh) return wrapper;
    throw new TypeError('Cannot create PathMesh: the entity already has a different wrapper');
  }

  get indices(): number[] {
    return this.raw.indices;
  }

  set indices(value: number[]) {
    this.raw.indices = value;
  }

  get vertices(): number[] {
    return this.raw.vertices;
  }

  set vertices(value: number[]) {
    this.raw.vertices = value;
  }

  release(): void {
    releasePathMesh(this.raw);
  }
}
