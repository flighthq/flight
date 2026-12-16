import type { GeolocationPosition as GeolocationPositionRaw } from '@flighthq/geolocation/contract';
import { createGeolocationPosition } from '@flighthq/geolocation/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';

export class GeolocationPosition extends Entity {
  declare readonly raw: GeolocationPositionRaw;

  constructor(raw: GeolocationPositionRaw = createGeolocationPosition()) {
    super(raw);
  }

  static create(): GeolocationPosition {
    return new GeolocationPosition(createGeolocationPosition());
  }

  static override from(raw: GeolocationPositionRaw): GeolocationPosition {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new GeolocationPosition(raw);
    if (wrapper instanceof GeolocationPosition) return wrapper;
    throw new TypeError('Cannot create GeolocationPosition: the entity already has a different wrapper');
  }

  get accuracy(): number {
    return this.raw.accuracy;
  }

  set accuracy(value: number) {
    this.raw.accuracy = value;
  }

  get altitude(): number {
    return this.raw.altitude;
  }

  set altitude(value: number) {
    this.raw.altitude = value;
  }

  get altitudeAccuracy(): number {
    return this.raw.altitudeAccuracy;
  }

  set altitudeAccuracy(value: number) {
    this.raw.altitudeAccuracy = value;
  }

  get floorLevel(): number {
    return this.raw.floorLevel;
  }

  set floorLevel(value: number) {
    this.raw.floorLevel = value;
  }

  get heading(): number {
    return this.raw.heading;
  }

  set heading(value: number) {
    this.raw.heading = value;
  }

  get latitude(): number {
    return this.raw.latitude;
  }

  set latitude(value: number) {
    this.raw.latitude = value;
  }

  get longitude(): number {
    return this.raw.longitude;
  }

  set longitude(value: number) {
    this.raw.longitude = value;
  }

  get speed(): number {
    return this.raw.speed;
  }

  set speed(value: number) {
    this.raw.speed = value;
  }

  get timestamp(): number {
    return this.raw.timestamp;
  }

  set timestamp(value: number) {
    this.raw.timestamp = value;
  }
}
