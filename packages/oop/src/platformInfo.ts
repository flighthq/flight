import type {
  HostPlatformCapability,
  PlatformEndianness,
  PlatformEngine,
  PlatformInfo as PlatformInfoRaw,
  PlatformKind,
  PlatformName,
  PlatformRuntime,
} from '@flighthq/platform/contract';
import { createPlatformInfo, getPlatformInfo } from '@flighthq/platform/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';
import { getEntityClass } from './entityClasses.ts';

export class PlatformInfo extends Entity {
  declare readonly raw: PlatformInfoRaw;

  constructor(raw: PlatformInfoRaw = createPlatformInfo()) {
    super(raw);
  }

  static create(): PlatformInfo {
    return new PlatformInfo(createPlatformInfo());
  }

  static override from(raw: PlatformInfoRaw): PlatformInfo {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) {
      const Class = getEntityClass(raw.kind);
      return Class !== null && Class.prototype instanceof PlatformInfo
        ? (new Class(raw) as PlatformInfo)
        : new PlatformInfo(raw);
    }
    if (wrapper instanceof PlatformInfo) return wrapper;
    throw new TypeError('Cannot create PlatformInfo: the entity already has a different wrapper');
  }

  get arch(): string {
    return this.raw.arch;
  }

  set arch(value: string) {
    this.raw.arch = value;
  }

  get distro(): string {
    return this.raw.distro;
  }

  set distro(value: string) {
    this.raw.distro = value;
  }

  get distroVersion(): string {
    return this.raw.distroVersion;
  }

  set distroVersion(value: string) {
    this.raw.distroVersion = value;
  }

  get endianness(): PlatformEndianness {
    return this.raw.endianness;
  }

  set endianness(value: PlatformEndianness) {
    this.raw.endianness = value;
  }

  get engine(): PlatformEngine {
    return this.raw.engine;
  }

  set engine(value: PlatformEngine) {
    this.raw.engine = value;
  }

  get engineVersion(): string {
    return this.raw.engineVersion;
  }

  set engineVersion(value: string) {
    this.raw.engineVersion = value;
  }

  get isTouch(): boolean {
    return this.raw.isTouch;
  }

  set isTouch(value: boolean) {
    this.raw.isTouch = value;
  }

  get kind(): PlatformKind {
    return this.raw.kind;
  }

  set kind(value: PlatformKind) {
    this.raw.kind = value;
  }

  get locale(): string {
    return this.raw.locale;
  }

  set locale(value: string) {
    this.raw.locale = value;
  }

  get name(): PlatformName {
    return this.raw.name;
  }

  set name(value: PlatformName) {
    this.raw.name = value;
  }

  get osBuild(): string {
    return this.raw.osBuild;
  }

  set osBuild(value: string) {
    this.raw.osBuild = value;
  }

  get pointerWidth(): 32 | 64 | -1 {
    return this.raw.pointerWidth;
  }

  set pointerWidth(value: 32 | 64 | -1) {
    this.raw.pointerWidth = value;
  }

  get runtime(): PlatformRuntime {
    return this.raw.runtime;
  }

  set runtime(value: PlatformRuntime) {
    this.raw.runtime = value;
  }

  get version(): string {
    return this.raw.version;
  }

  set version(value: string) {
    this.raw.version = value;
  }

  /**
   * Fills `out` with the running platform's identity through the supplied provider.
   */
  get(hostPlatform: Readonly<HostPlatformCapability>): this {
    getPlatformInfo(this.raw, hostPlatform);
    return this;
  }
}
