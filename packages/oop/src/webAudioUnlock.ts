import type { WebAudioUnlock as WebAudioUnlockRaw } from '@flighthq/host-web/contract';
import { attachWebAudioUnlock, createWebAudioUnlock, ensureWebAudioUnlockDevice } from '@flighthq/host-web/contract';
import type { AudioDeviceHandle } from '@flighthq/host/contract';
import type { HostAudioDeviceCapability } from '@flighthq/media/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';

export class WebAudioUnlock extends Entity {
  declare readonly raw: WebAudioUnlockRaw;

  constructor(raw: WebAudioUnlockRaw) {
    super(raw);
  }

  /**
   * Describes a device to open at sampleRate through audioDevice. Nothing is created here: the device
   * is opened on first use, so a page that never plays sound never creates an AudioContext.
   */
  static create(audioDevice: Readonly<HostAudioDeviceCapability>, sampleRate: number): WebAudioUnlock {
    return new WebAudioUnlock(createWebAudioUnlock(audioDevice, sampleRate));
  }

  static override from(raw: WebAudioUnlockRaw): WebAudioUnlock {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new WebAudioUnlock(raw);
    if (wrapper instanceof WebAudioUnlock) return wrapper;
    throw new TypeError('Cannot create WebAudioUnlock: the entity already has a different wrapper');
  }

  get audioDevice(): Readonly<HostAudioDeviceCapability> {
    return this.raw.audioDevice;
  }

  get device(): AudioDeviceHandle | null {
    return this.raw.device;
  }

  set device(value: AudioDeviceHandle | null) {
    this.raw.device = value;
  }

  get sampleRate(): number {
    return this.raw.sampleRate;
  }

  /**
   * Listens on target (a canvas, the document) for user gestures. On each one the device is created
   * if it does not exist yet, and resumed if it is not running; a running device is left alone.
   * Listening continues until the returned function is called, because a device can be suspended
   * again after it first started.
   */
  attach(target: EventTarget): () => void {
    return attachWebAudioUnlock(this.raw, target);
  }

  /**
   * The unlock's device, created on the first call. Call it where sound is first needed; inside a
   * gesture handler the new device starts running, elsewhere it may start suspended until the next
   * gesture reaches an attached target.
   */
  ensureDevice(): AudioDeviceHandle {
    return ensureWebAudioUnlockDevice(this.raw);
  }
}
