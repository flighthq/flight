import type {
  AmbientLightReading,
  HostSensorsCapability,
  MotionReading,
  OrientationReading,
  PressureReading,
  ProximityReading,
  QuaternionReading,
  RotationRateReading,
  Sensors as SensorsRaw,
} from '@flighthq/sensors/contract';
import { attachSensors, createSensors, detachSensors, disposeSensors } from '@flighthq/sensors/contract';
import type { Signal } from '@flighthq/signals/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';

export class Sensors extends Entity {
  declare readonly raw: SensorsRaw;

  constructor(raw: SensorsRaw = createSensors()) {
    super(raw);
  }

  /**
   * Allocates an inert sensor event entity. Attach a host to begin delivery.
   */
  static create(): Sensors {
    return new Sensors(createSensors());
  }

  static override from(raw: SensorsRaw): Sensors {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new Sensors(raw);
    if (wrapper instanceof Sensors) return wrapper;
    throw new TypeError('Cannot create Sensors: the entity already has a different wrapper');
  }

  get onAbsoluteOrientation(): Signal<Readonly<OrientationReading>> {
    return this.raw.onAbsoluteOrientation;
  }

  set onAbsoluteOrientation(value: Signal<Readonly<OrientationReading>>) {
    this.raw.onAbsoluteOrientation = value;
  }

  get onAccelerometer(): Signal<Readonly<MotionReading>> {
    return this.raw.onAccelerometer;
  }

  set onAccelerometer(value: Signal<Readonly<MotionReading>>) {
    this.raw.onAccelerometer = value;
  }

  get onAmbientLight(): Signal<Readonly<AmbientLightReading>> {
    return this.raw.onAmbientLight;
  }

  set onAmbientLight(value: Signal<Readonly<AmbientLightReading>>) {
    this.raw.onAmbientLight = value;
  }

  get onBarometer(): Signal<Readonly<PressureReading>> {
    return this.raw.onBarometer;
  }

  set onBarometer(value: Signal<Readonly<PressureReading>>) {
    this.raw.onBarometer = value;
  }

  get onGravity(): Signal<Readonly<MotionReading>> {
    return this.raw.onGravity;
  }

  set onGravity(value: Signal<Readonly<MotionReading>>) {
    this.raw.onGravity = value;
  }

  get onGyroscope(): Signal<Readonly<RotationRateReading>> {
    return this.raw.onGyroscope;
  }

  set onGyroscope(value: Signal<Readonly<RotationRateReading>>) {
    this.raw.onGyroscope = value;
  }

  get onLinearAcceleration(): Signal<Readonly<MotionReading>> {
    return this.raw.onLinearAcceleration;
  }

  set onLinearAcceleration(value: Signal<Readonly<MotionReading>>) {
    this.raw.onLinearAcceleration = value;
  }

  get onMagnetometer(): Signal<Readonly<MotionReading>> {
    return this.raw.onMagnetometer;
  }

  set onMagnetometer(value: Signal<Readonly<MotionReading>>) {
    this.raw.onMagnetometer = value;
  }

  get onOrientation(): Signal<Readonly<OrientationReading>> {
    return this.raw.onOrientation;
  }

  set onOrientation(value: Signal<Readonly<OrientationReading>>) {
    this.raw.onOrientation = value;
  }

  get onProximity(): Signal<Readonly<ProximityReading>> {
    return this.raw.onProximity;
  }

  set onProximity(value: Signal<Readonly<ProximityReading>>) {
    this.raw.onProximity = value;
  }

  get onQuaternion(): Signal<Readonly<QuaternionReading>> {
    return this.raw.onQuaternion;
  }

  set onQuaternion(value: Signal<Readonly<QuaternionReading>>) {
    this.raw.onQuaternion = value;
  }

  /**
   * Subscribes all ten provider streams in source order. Reattaching first consumes the prior exact
   * release bundle. Readings are emitted by reference, so provider scratch identity is preserved.
   */
  attach(hostSensors: Readonly<HostSensorsCapability>): void {
    attachSensors(hostSensors, this.raw);
  }

  /**
   * Invokes the attached releases in the source's exact order, stopping on the first throw. The
   * binding is forgotten only after every release returns, so a thrown release remains retryable.
   */
  detach(): void {
    detachSensors(this.raw);
  }

  /**
   * Releases the provider subscriptions while leaving the signals as ordinary managed memory.
   */
  dispose(): void {
    disposeSensors(this.raw);
  }
}
