import type { RectangleLike, Vector2Like } from '@flighthq/geometry/contract';
import type {
  ScreenColorSpace,
  ScreenInfo as ScreenInfoRaw,
  ScreenMode as ScreenModeRaw,
  ScreenOrientation,
} from '@flighthq/screen/contract';
import {
  createScreenInfo,
  dipToScreenPoint,
  dipToScreenRect,
  getScreenBounds,
  getScreenCurrentMode,
  getScreenWorkArea,
  screenToDipPoint,
  screenToDipRect,
} from '@flighthq/screen/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';
import type { Rectangle } from './rectangle.ts';
import type { ScreenMode } from './screenMode.ts';
import type { Vector2 } from './vector2.ts';

export class ScreenInfo extends Entity {
  declare readonly raw: ScreenInfoRaw;

  constructor(raw: ScreenInfoRaw = createScreenInfo()) {
    super(raw);
  }

  static create(): ScreenInfo {
    return new ScreenInfo(createScreenInfo());
  }

  static override from(raw: ScreenInfoRaw): ScreenInfo {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new ScreenInfo(raw);
    if (wrapper instanceof ScreenInfo) return wrapper;
    throw new TypeError('Cannot create ScreenInfo: the entity already has a different wrapper');
  }

  get colorDepth(): number {
    return this.raw.colorDepth;
  }

  set colorDepth(value: number) {
    this.raw.colorDepth = value;
  }

  get colorSpace(): ScreenColorSpace {
    return this.raw.colorSpace;
  }

  set colorSpace(value: ScreenColorSpace) {
    this.raw.colorSpace = value;
  }

  get depthPerComponent(): number {
    return this.raw.depthPerComponent;
  }

  set depthPerComponent(value: number) {
    this.raw.depthPerComponent = value;
  }

  get dpi(): number {
    return this.raw.dpi;
  }

  set dpi(value: number) {
    this.raw.dpi = value;
  }

  get height(): number {
    return this.raw.height;
  }

  set height(value: number) {
    this.raw.height = value;
  }

  get id(): number {
    return this.raw.id;
  }

  set id(value: number) {
    this.raw.id = value;
  }

  get internal(): boolean {
    return this.raw.internal;
  }

  set internal(value: boolean) {
    this.raw.internal = value;
  }

  get isHdr(): boolean {
    return this.raw.isHdr;
  }

  set isHdr(value: boolean) {
    this.raw.isHdr = value;
  }

  get isPrimary(): boolean {
    return this.raw.isPrimary;
  }

  set isPrimary(value: boolean) {
    this.raw.isPrimary = value;
  }

  get label(): string {
    return this.raw.label;
  }

  set label(value: string) {
    this.raw.label = value;
  }

  get maxLuminance(): number {
    return this.raw.maxLuminance;
  }

  set maxLuminance(value: number) {
    this.raw.maxLuminance = value;
  }

  get monochrome(): boolean {
    return this.raw.monochrome;
  }

  set monochrome(value: boolean) {
    this.raw.monochrome = value;
  }

  get orientation(): ScreenOrientation {
    return this.raw.orientation;
  }

  set orientation(value: ScreenOrientation) {
    this.raw.orientation = value;
  }

  get physicalHeight(): number {
    return this.raw.physicalHeight;
  }

  set physicalHeight(value: number) {
    this.raw.physicalHeight = value;
  }

  get physicalWidth(): number {
    return this.raw.physicalWidth;
  }

  set physicalWidth(value: number) {
    this.raw.physicalWidth = value;
  }

  get pixelDepth(): number {
    return this.raw.pixelDepth;
  }

  set pixelDepth(value: number) {
    this.raw.pixelDepth = value;
  }

  get refreshRate(): number {
    return this.raw.refreshRate;
  }

  set refreshRate(value: number) {
    this.raw.refreshRate = value;
  }

  get rotation(): number {
    return this.raw.rotation;
  }

  set rotation(value: number) {
    this.raw.rotation = value;
  }

  get scaleFactor(): number {
    return this.raw.scaleFactor;
  }

  set scaleFactor(value: number) {
    this.raw.scaleFactor = value;
  }

  get touchSupport(): string {
    return this.raw.touchSupport;
  }

  set touchSupport(value: string) {
    this.raw.touchSupport = value;
  }

  get width(): number {
    return this.raw.width;
  }

  set width(value: number) {
    this.raw.width = value;
  }

  get workHeight(): number {
    return this.raw.workHeight;
  }

  set workHeight(value: number) {
    this.raw.workHeight = value;
  }

  get workWidth(): number {
    return this.raw.workWidth;
  }

  set workWidth(value: number) {
    this.raw.workWidth = value;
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

  dipToPoint(point: Vector2 | Readonly<Vector2Like>, out: { x: number; y: number }): void {
    dipToScreenPoint(this.raw, point instanceof Entity ? point.raw : point, out);
  }

  dipToRect(
    rect: Rectangle | Readonly<RectangleLike>,
    out: { x: number; y: number; width: number; height: number },
  ): void {
    dipToScreenRect(this.raw, rect instanceof Entity ? rect.raw : rect, out);
  }

  getBounds(out: { x: number; y: number; width: number; height: number }): void {
    getScreenBounds(this.raw, out);
  }

  getCurrentMode(out: ScreenMode | ScreenModeRaw): void {
    getScreenCurrentMode(this.raw, out instanceof Entity ? out.raw : out);
  }

  getWorkArea(out: { x: number; y: number; width: number; height: number }): void {
    getScreenWorkArea(this.raw, out);
  }

  toDipPoint(point: Vector2 | Readonly<Vector2Like>, out: { x: number; y: number }): void {
    screenToDipPoint(this.raw, point instanceof Entity ? point.raw : point, out);
  }

  toDipRect(
    rect: Rectangle | Readonly<RectangleLike>,
    out: { x: number; y: number; width: number; height: number },
  ): void {
    screenToDipRect(this.raw, rect instanceof Entity ? rect.raw : rect, out);
  }
}
