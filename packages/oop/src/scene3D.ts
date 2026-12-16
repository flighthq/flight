import type { AnimationClip as AnimationClipRaw } from '@flighthq/animation/contract';
import type { ImageResourceReference } from '@flighthq/image/contract';
import type {
  Node3D as Node3DRaw,
  Scene3D as Scene3DRaw,
  Scene3DDocument,
  Scene3DMetadata,
} from '@flighthq/scene3d/contract';
import { createScene3D, createScene3DFromDocument } from '@flighthq/scene3d/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';
import { Node3D } from './node3D.ts';

export class Scene3D extends Entity {
  declare readonly raw: Scene3DRaw;

  constructor(raw: Scene3DRaw = createScene3D()) {
    super(raw);
  }

  static create(): Scene3D {
    return new Scene3D(createScene3D());
  }

  static createFromDocument(document: Readonly<Scene3DDocument>, sceneIndex?: number): Scene3D {
    return Scene3D.from(createScene3DFromDocument(document, sceneIndex));
  }

  static override from(raw: Scene3DRaw): Scene3D {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new Scene3D(raw);
    if (wrapper instanceof Scene3D) return wrapper;
    throw new TypeError('Cannot create Scene3D: the entity already has a different wrapper');
  }

  get animations(): Record<string, AnimationClipRaw> {
    return this.raw.animations;
  }

  set animations(value: Record<string, AnimationClipRaw>) {
    this.raw.animations = value;
  }

  get metadata(): Scene3DMetadata | null {
    return this.raw.metadata;
  }

  set metadata(value: Scene3DMetadata | null) {
    this.raw.metadata = value;
  }

  get resources(): ImageResourceReference[] {
    return this.raw.resources;
  }

  set resources(value: ImageResourceReference[]) {
    this.raw.resources = value;
  }

  get root(): Node3D {
    const raw = this.raw.root;
    return Node3D.from(raw);
  }

  set root(value: Node3D | Node3DRaw) {
    this.raw.root = value instanceof Entity ? value.raw : value;
  }
}
