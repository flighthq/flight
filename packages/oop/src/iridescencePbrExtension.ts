import type { IridescencePbrExtension as IridescencePbrExtensionRaw, PbrUvSet } from '@flighthq/materials/contract';
import {
  IridescencePbrExtensionKind,
  createIridescencePbrExtension,
  isValidIridescencePbrExtension,
} from '@flighthq/materials/contract';
import type { Texture } from '@flighthq/texture/contract';

import type { Entity } from './entity.ts';
import { getEntityWrapperAs } from './entity.ts';
import { getEntityClass, registerEntityClass } from './entityClasses.ts';
import { PbrExtension } from './pbrExtension.ts';

export class IridescencePbrExtension extends PbrExtension {
  static {
    registerEntityClass(IridescencePbrExtensionKind, IridescencePbrExtension);
  }

  declare readonly raw: IridescencePbrExtensionRaw;

  constructor(raw: IridescencePbrExtensionRaw = createIridescencePbrExtension()) {
    super(raw);
  }

  static create(opts?: Readonly<Partial<IridescencePbrExtensionRaw>>): IridescencePbrExtension {
    return new IridescencePbrExtension(createIridescencePbrExtension(opts));
  }

  static override from(raw: IridescencePbrExtensionRaw): IridescencePbrExtension {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) {
      const Class = getEntityClass(raw.kind);
      return Class !== null && Class.prototype instanceof IridescencePbrExtension
        ? (new Class(raw) as IridescencePbrExtension)
        : new IridescencePbrExtension(raw);
    }
    if (wrapper instanceof IridescencePbrExtension) return wrapper;
    throw new TypeError('Cannot create IridescencePbrExtension: the entity already has a different wrapper');
  }

  get iridescence(): number {
    return this.raw.iridescence;
  }

  set iridescence(value: number) {
    this.raw.iridescence = value;
  }

  get iridescenceIor(): number {
    return this.raw.iridescenceIor;
  }

  set iridescenceIor(value: number) {
    this.raw.iridescenceIor = value;
  }

  get iridescenceMap(): Texture | null {
    return this.raw.iridescenceMap;
  }

  set iridescenceMap(value: Texture | null) {
    this.raw.iridescenceMap = value;
  }

  get iridescenceMapUvSet(): PbrUvSet {
    return this.raw.iridescenceMapUvSet;
  }

  set iridescenceMapUvSet(value: PbrUvSet) {
    this.raw.iridescenceMapUvSet = value;
  }

  get iridescenceThicknessMap(): Texture | null {
    return this.raw.iridescenceThicknessMap;
  }

  set iridescenceThicknessMap(value: Texture | null) {
    this.raw.iridescenceThicknessMap = value;
  }

  get iridescenceThicknessMapUvSet(): PbrUvSet {
    return this.raw.iridescenceThicknessMapUvSet;
  }

  set iridescenceThicknessMapUvSet(value: PbrUvSet) {
    this.raw.iridescenceThicknessMapUvSet = value;
  }

  get iridescenceThicknessMax(): number {
    return this.raw.iridescenceThicknessMax;
  }

  set iridescenceThicknessMax(value: number) {
    this.raw.iridescenceThicknessMax = value;
  }

  get iridescenceThicknessMin(): number {
    return this.raw.iridescenceThicknessMin;
  }

  set iridescenceThicknessMin(value: number) {
    this.raw.iridescenceThicknessMin = value;
  }

  override get kind(): 'IridescencePbrExtension' {
    return this.raw.kind;
  }

  isValid(): boolean {
    return isValidIridescencePbrExtension(this.raw);
  }
}
