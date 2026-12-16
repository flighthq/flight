import type { AudioListener as AudioListenerRaw } from '@flighthq/media/contract';
import { createAudioListener } from '@flighthq/media/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';

export class AudioListener extends Entity {
  declare readonly raw: AudioListenerRaw;

  constructor(raw: AudioListenerRaw = createAudioListener()) {
    super(raw);
  }

  static create(): AudioListener {
    return new AudioListener(createAudioListener());
  }

  static override from(raw: AudioListenerRaw): AudioListener {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new AudioListener(raw);
    if (wrapper instanceof AudioListener) return wrapper;
    throw new TypeError('Cannot create AudioListener: the entity already has a different wrapper');
  }

  get forwardX(): number {
    return this.raw.forwardX;
  }

  set forwardX(value: number) {
    this.raw.forwardX = value;
  }

  get forwardY(): number {
    return this.raw.forwardY;
  }

  set forwardY(value: number) {
    this.raw.forwardY = value;
  }

  get forwardZ(): number {
    return this.raw.forwardZ;
  }

  set forwardZ(value: number) {
    this.raw.forwardZ = value;
  }

  get upX(): number {
    return this.raw.upX;
  }

  set upX(value: number) {
    this.raw.upX = value;
  }

  get upY(): number {
    return this.raw.upY;
  }

  set upY(value: number) {
    this.raw.upY = value;
  }

  get upZ(): number {
    return this.raw.upZ;
  }

  set upZ(value: number) {
    this.raw.upZ = value;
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
