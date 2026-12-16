import type {
  PbrUvSet,
  TransmissionVolumePbrExtension as TransmissionVolumePbrExtensionRaw,
} from '@flighthq/materials/contract';
import {
  TransmissionVolumePbrExtensionKind,
  createTransmissionVolumePbrExtension,
  isValidTransmissionVolumePbrExtension,
} from '@flighthq/materials/contract';
import type { Texture } from '@flighthq/texture/contract';

import type { Entity } from './entity.ts';
import { getEntityWrapperAs } from './entity.ts';
import { getEntityClass, registerEntityClass } from './entityClasses.ts';
import { PbrExtension } from './pbrExtension.ts';

export class TransmissionVolumePbrExtension extends PbrExtension {
  static {
    registerEntityClass(TransmissionVolumePbrExtensionKind, TransmissionVolumePbrExtension);
  }

  declare readonly raw: TransmissionVolumePbrExtensionRaw;

  constructor(raw: TransmissionVolumePbrExtensionRaw = createTransmissionVolumePbrExtension()) {
    super(raw);
  }

  static create(opts?: Readonly<Partial<TransmissionVolumePbrExtensionRaw>>): TransmissionVolumePbrExtension {
    return new TransmissionVolumePbrExtension(createTransmissionVolumePbrExtension(opts));
  }

  static override from(raw: TransmissionVolumePbrExtensionRaw): TransmissionVolumePbrExtension {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) {
      const Class = getEntityClass(raw.kind);
      return Class !== null && Class.prototype instanceof TransmissionVolumePbrExtension
        ? (new Class(raw) as TransmissionVolumePbrExtension)
        : new TransmissionVolumePbrExtension(raw);
    }
    if (wrapper instanceof TransmissionVolumePbrExtension) return wrapper;
    throw new TypeError('Cannot create TransmissionVolumePbrExtension: the entity already has a different wrapper');
  }

  get attenuationColor(): number {
    return this.raw.attenuationColor;
  }

  set attenuationColor(value: number) {
    this.raw.attenuationColor = value;
  }

  get attenuationDistance(): number {
    return this.raw.attenuationDistance;
  }

  set attenuationDistance(value: number) {
    this.raw.attenuationDistance = value;
  }

  get ior(): number {
    return this.raw.ior;
  }

  set ior(value: number) {
    this.raw.ior = value;
  }

  override get kind(): 'TransmissionVolumePbrExtension' {
    return this.raw.kind;
  }

  get thickness(): number {
    return this.raw.thickness;
  }

  set thickness(value: number) {
    this.raw.thickness = value;
  }

  get thicknessMap(): Texture | null {
    return this.raw.thicknessMap;
  }

  set thicknessMap(value: Texture | null) {
    this.raw.thicknessMap = value;
  }

  get thicknessMapUvSet(): PbrUvSet {
    return this.raw.thicknessMapUvSet;
  }

  set thicknessMapUvSet(value: PbrUvSet) {
    this.raw.thicknessMapUvSet = value;
  }

  get transmission(): number {
    return this.raw.transmission;
  }

  set transmission(value: number) {
    this.raw.transmission = value;
  }

  get transmissionMap(): Texture | null {
    return this.raw.transmissionMap;
  }

  set transmissionMap(value: Texture | null) {
    this.raw.transmissionMap = value;
  }

  get transmissionMapUvSet(): PbrUvSet {
    return this.raw.transmissionMapUvSet;
  }

  set transmissionMapUvSet(value: PbrUvSet) {
    this.raw.transmissionMapUvSet = value;
  }

  isValid(): boolean {
    return isValidTransmissionVolumePbrExtension(this.raw);
  }
}
