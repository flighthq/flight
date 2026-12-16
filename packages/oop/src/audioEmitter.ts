import type { AudioDistanceModel, AudioEmitter as AudioEmitterRaw } from '@flighthq/media/contract';
import { createAudioEmitter } from '@flighthq/media/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';

export class AudioEmitter extends Entity {
  declare readonly raw: AudioEmitterRaw;

  constructor(raw: AudioEmitterRaw = createAudioEmitter()) {
    super(raw);
  }

  static create(): AudioEmitter {
    return new AudioEmitter(createAudioEmitter());
  }

  static override from(raw: AudioEmitterRaw): AudioEmitter {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new AudioEmitter(raw);
    if (wrapper instanceof AudioEmitter) return wrapper;
    throw new TypeError('Cannot create AudioEmitter: the entity already has a different wrapper');
  }

  get coneInnerAngle(): number {
    return this.raw.coneInnerAngle;
  }

  set coneInnerAngle(value: number) {
    this.raw.coneInnerAngle = value;
  }

  get coneOuterAngle(): number {
    return this.raw.coneOuterAngle;
  }

  set coneOuterAngle(value: number) {
    this.raw.coneOuterAngle = value;
  }

  get coneOuterGain(): number {
    return this.raw.coneOuterGain;
  }

  set coneOuterGain(value: number) {
    this.raw.coneOuterGain = value;
  }

  get directionX(): number {
    return this.raw.directionX;
  }

  set directionX(value: number) {
    this.raw.directionX = value;
  }

  get directionY(): number {
    return this.raw.directionY;
  }

  set directionY(value: number) {
    this.raw.directionY = value;
  }

  get directionZ(): number {
    return this.raw.directionZ;
  }

  set directionZ(value: number) {
    this.raw.directionZ = value;
  }

  get distanceModel(): AudioDistanceModel {
    return this.raw.distanceModel;
  }

  set distanceModel(value: AudioDistanceModel) {
    this.raw.distanceModel = value;
  }

  get maxDistance(): number {
    return this.raw.maxDistance;
  }

  set maxDistance(value: number) {
    this.raw.maxDistance = value;
  }

  get referenceDistance(): number {
    return this.raw.referenceDistance;
  }

  set referenceDistance(value: number) {
    this.raw.referenceDistance = value;
  }

  get rolloff(): number {
    return this.raw.rolloff;
  }

  set rolloff(value: number) {
    this.raw.rolloff = value;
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

  get z(): number {
    return this.raw.z;
  }

  set z(value: number) {
    this.raw.z = value;
  }
}
