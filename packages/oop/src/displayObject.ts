import type { DisplayObject as DisplayObjectRaw } from '@flighthq/scene2d/contract';
import { DisplayObjectKind, createDisplayObject } from '@flighthq/scene2d/contract';

import type { Entity } from './entity.ts';
import { getEntityWrapperAs } from './entity.ts';
import { getEntityClass, registerEntityClass } from './entityClasses.ts';
import { Node2D } from './node2D.ts';

export class DisplayObject extends Node2D {
  static {
    registerEntityClass(DisplayObjectKind, DisplayObject);
  }

  declare readonly raw: DisplayObjectRaw;

  constructor(raw: DisplayObjectRaw = createDisplayObject()) {
    super(raw);
  }

  static override create(): DisplayObject {
    return new DisplayObject(createDisplayObject());
  }

  static override from(raw: DisplayObjectRaw): DisplayObject {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) {
      const Class = getEntityClass(raw.kind);
      return Class !== null && Class.prototype instanceof DisplayObject
        ? (new Class(raw) as DisplayObject)
        : new DisplayObject(raw);
    }
    if (wrapper instanceof DisplayObject) return wrapper;
    throw new TypeError('Cannot create DisplayObject: the entity already has a different wrapper');
  }
}
