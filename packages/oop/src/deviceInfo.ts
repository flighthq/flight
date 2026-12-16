import type { DeviceInfo as DeviceInfoRaw, HostDeviceCapability } from '@flighthq/device/contract';
import { createDeviceInfo, getDeviceInfo } from '@flighthq/device/contract';
import type { DeviceFormFactor } from '@flighthq/useragent/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';

export class DeviceInfo extends Entity {
  declare readonly raw: DeviceInfoRaw;

  constructor(raw: DeviceInfoRaw = createDeviceInfo()) {
    super(raw);
  }

  static create(): DeviceInfo {
    return new DeviceInfo(createDeviceInfo());
  }

  static override from(raw: DeviceInfoRaw): DeviceInfo {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new DeviceInfo(raw);
    if (wrapper instanceof DeviceInfo) return wrapper;
    throw new TypeError('Cannot create DeviceInfo: the entity already has a different wrapper');
  }

  get arch(): string {
    return this.raw.arch;
  }

  set arch(value: string) {
    this.raw.arch = value;
  }

  get availableMemory(): number {
    return this.raw.availableMemory;
  }

  set availableMemory(value: number) {
    this.raw.availableMemory = value;
  }

  get boardName(): string {
    return this.raw.boardName;
  }

  set boardName(value: string) {
    this.raw.boardName = value;
  }

  get colorGamut(): string {
    return this.raw.colorGamut;
  }

  set colorGamut(value: string) {
    this.raw.colorGamut = value;
  }

  get cpuCores(): number {
    return this.raw.cpuCores;
  }

  set cpuCores(value: number) {
    this.raw.cpuCores = value;
  }

  get fontScale(): number {
    return this.raw.fontScale;
  }

  set fontScale(value: number) {
    this.raw.fontScale = value;
  }

  get formFactor(): DeviceFormFactor {
    return this.raw.formFactor;
  }

  set formFactor(value: DeviceFormFactor) {
    this.raw.formFactor = value;
  }

  get gpuRenderer(): string {
    return this.raw.gpuRenderer;
  }

  set gpuRenderer(value: string) {
    this.raw.gpuRenderer = value;
  }

  get gpuVendor(): string {
    return this.raw.gpuVendor;
  }

  set gpuVendor(value: string) {
    this.raw.gpuVendor = value;
  }

  get isHdr(): boolean {
    return this.raw.isHdr;
  }

  set isHdr(value: boolean) {
    this.raw.isHdr = value;
  }

  get isJailbroken(): boolean {
    return this.raw.isJailbroken;
  }

  set isJailbroken(value: boolean) {
    this.raw.isJailbroken = value;
  }

  get isLowEndDevice(): boolean {
    return this.raw.isLowEndDevice;
  }

  set isLowEndDevice(value: boolean) {
    this.raw.isLowEndDevice = value;
  }

  get isRooted(): boolean {
    return this.raw.isRooted;
  }

  set isRooted(value: boolean) {
    this.raw.isRooted = value;
  }

  get isVirtual(): boolean {
    return this.raw.isVirtual;
  }

  set isVirtual(value: boolean) {
    this.raw.isVirtual = value;
  }

  get manufacturer(): string {
    return this.raw.manufacturer;
  }

  set manufacturer(value: string) {
    this.raw.manufacturer = value;
  }

  get marketingName(): string {
    return this.raw.marketingName;
  }

  set marketingName(value: string) {
    this.raw.marketingName = value;
  }

  get model(): string {
    return this.raw.model;
  }

  set model(value: string) {
    this.raw.model = value;
  }

  get osBuild(): string {
    return this.raw.osBuild;
  }

  set osBuild(value: string) {
    this.raw.osBuild = value;
  }

  get osName(): string {
    return this.raw.osName;
  }

  set osName(value: string) {
    this.raw.osName = value;
  }

  get osVersion(): string {
    return this.raw.osVersion;
  }

  set osVersion(value: string) {
    this.raw.osVersion = value;
  }

  get platformString(): string {
    return this.raw.platformString;
  }

  set platformString(value: string) {
    this.raw.platformString = value;
  }

  get productName(): string {
    return this.raw.productName;
  }

  set productName(value: string) {
    this.raw.productName = value;
  }

  get supportedAbis(): readonly string[] {
    return this.raw.supportedAbis;
  }

  set supportedAbis(value: readonly string[]) {
    this.raw.supportedAbis = value;
  }

  get totalMemory(): number {
    return this.raw.totalMemory;
  }

  set totalMemory(value: number) {
    this.raw.totalMemory = value;
  }

  get webViewVersion(): string {
    return this.raw.webViewVersion;
  }

  set webViewVersion(value: string) {
    this.raw.webViewVersion = value;
  }

  get(hostDevice: Readonly<HostDeviceCapability>): void {
    getDeviceInfo(hostDevice, this.raw);
  }
}
