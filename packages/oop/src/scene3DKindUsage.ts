import type { Kind } from '@flighthq/entity/contract';
import type { Scene3D as Scene3DRaw, Scene3DKindUsage as Scene3DKindUsageRaw } from '@flighthq/scene3d/contract';
import { createScene3DKindUsage, getScene3DKindUsage } from '@flighthq/scene3d/contract';
import type { TextureSourceKind } from '@flighthq/texture/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';
import type { Scene3D } from './scene3D.ts';

export class Scene3DKindUsage extends Entity {
  declare readonly raw: Scene3DKindUsageRaw;

  constructor(raw: Scene3DKindUsageRaw = createScene3DKindUsage()) {
    super(raw);
  }

  static create(): Scene3DKindUsage {
    return new Scene3DKindUsage(createScene3DKindUsage());
  }

  static override from(raw: Scene3DKindUsageRaw): Scene3DKindUsage {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new Scene3DKindUsage(raw);
    if (wrapper instanceof Scene3DKindUsage) return wrapper;
    throw new TypeError('Cannot create Scene3DKindUsage: the entity already has a different wrapper');
  }

  get materialKinds(): Kind[] {
    return this.raw.materialKinds;
  }

  set materialKinds(value: Kind[]) {
    this.raw.materialKinds = value;
  }

  get modifierKinds(): Kind[] {
    return this.raw.modifierKinds;
  }

  set modifierKinds(value: Kind[]) {
    this.raw.modifierKinds = value;
  }

  get nodeKinds(): Kind[] {
    return this.raw.nodeKinds;
  }

  set nodeKinds(value: Kind[]) {
    this.raw.nodeKinds = value;
  }

  get resourceMimeTypes(): string[] {
    return this.raw.resourceMimeTypes;
  }

  set resourceMimeTypes(value: string[]) {
    this.raw.resourceMimeTypes = value;
  }

  get textureSourceKinds(): TextureSourceKind[] {
    return this.raw.textureSourceKinds;
  }

  set textureSourceKinds(value: TextureSourceKind[]) {
    this.raw.textureSourceKinds = value;
  }

  get(scene: Scene3D | Readonly<Scene3DRaw>): this {
    getScene3DKindUsage(this.raw, scene instanceof Entity ? scene.raw : scene);
    return this;
  }
}
