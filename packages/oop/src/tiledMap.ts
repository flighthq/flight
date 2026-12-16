import type {
  TiledLayer,
  TiledMap as TiledMapRaw,
  TiledOrientation,
  TiledProperty,
  TiledRenderOrder,
  TiledStaggerAxis,
  TiledStaggerIndex,
  TiledTilesetRef as TiledTilesetRefRaw,
} from '@flighthq/tilemap-formats/contract';
import {
  formatTiledTmj,
  formatTiledTmx,
  getTiledMapHeight,
  getTiledMapInfinite,
  getTiledMapOptionalBackgroundColor,
  getTiledMapOptionalHexSideLength,
  getTiledMapOptionalStaggerAxis,
  getTiledMapOptionalStaggerIndex,
  getTiledMapOptionalTiledVersion,
  getTiledMapOrientation,
  getTiledMapRenderOrder,
  getTiledMapTileHeight,
  getTiledMapTileWidth,
  getTiledMapVersion,
  getTiledMapWidth,
} from '@flighthq/tilemap-formats/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';

export class TiledMap extends Entity {
  declare readonly raw: TiledMapRaw;

  constructor(raw: TiledMapRaw) {
    super(raw);
  }

  static override from(raw: TiledMapRaw): TiledMap {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new TiledMap(raw);
    if (wrapper instanceof TiledMap) return wrapper;
    throw new TypeError('Cannot create TiledMap: the entity already has a different wrapper');
  }

  get backgroundColor(): number | null {
    return this.raw.backgroundColor;
  }

  set backgroundColor(value: number | null) {
    this.raw.backgroundColor = value;
  }

  get height(): number {
    return this.raw.height;
  }

  set height(value: number) {
    this.raw.height = value;
  }

  get hexSideLength(): number | null {
    return this.raw.hexSideLength;
  }

  set hexSideLength(value: number | null) {
    this.raw.hexSideLength = value;
  }

  get infinite(): boolean {
    return this.raw.infinite;
  }

  set infinite(value: boolean) {
    this.raw.infinite = value;
  }

  get layers(): readonly TiledLayer[] {
    return this.raw.layers;
  }

  set layers(value: readonly TiledLayer[]) {
    this.raw.layers = value;
  }

  /** Return the packed RGBA background color when it is recorded in a parsed Tiled map. */
  get optionalBackgroundColor(): number | null {
    return getTiledMapOptionalBackgroundColor(this.raw);
  }

  /** Return the hex side length in pixels when it is recorded in a parsed Tiled map. */
  get optionalHexSideLength(): number | null {
    return getTiledMapOptionalHexSideLength(this.raw);
  }

  /** Return the stagger axis when it is recorded in a parsed Tiled map. */
  get optionalStaggerAxis(): TiledStaggerAxis | null {
    return getTiledMapOptionalStaggerAxis(this.raw);
  }

  /** Return the stagger index when it is recorded in a parsed Tiled map. */
  get optionalStaggerIndex(): TiledStaggerIndex | null {
    return getTiledMapOptionalStaggerIndex(this.raw);
  }

  /** Return the Tiled editor version when it is recorded in a parsed Tiled map. */
  get optionalTiledVersion(): string | null {
    return getTiledMapOptionalTiledVersion(this.raw);
  }

  get orientation(): TiledOrientation {
    return this.raw.orientation;
  }

  set orientation(value: TiledOrientation) {
    this.raw.orientation = value;
  }

  get properties(): readonly TiledProperty[] {
    return this.raw.properties;
  }

  set properties(value: readonly TiledProperty[]) {
    this.raw.properties = value;
  }

  get renderOrder(): TiledRenderOrder {
    return this.raw.renderOrder;
  }

  set renderOrder(value: TiledRenderOrder) {
    this.raw.renderOrder = value;
  }

  get staggerAxis(): TiledStaggerAxis | null {
    return this.raw.staggerAxis;
  }

  set staggerAxis(value: TiledStaggerAxis | null) {
    this.raw.staggerAxis = value;
  }

  get staggerIndex(): TiledStaggerIndex | null {
    return this.raw.staggerIndex;
  }

  set staggerIndex(value: TiledStaggerIndex | null) {
    this.raw.staggerIndex = value;
  }

  get tiledVersion(): string | null {
    return this.raw.tiledVersion;
  }

  set tiledVersion(value: string | null) {
    this.raw.tiledVersion = value;
  }

  get tileHeight(): number {
    return this.raw.tileHeight;
  }

  set tileHeight(value: number) {
    this.raw.tileHeight = value;
  }

  get tilesets(): readonly TiledTilesetRefRaw[] {
    return this.raw.tilesets;
  }

  set tilesets(value: readonly TiledTilesetRefRaw[]) {
    this.raw.tilesets = value;
  }

  get tileWidth(): number {
    return this.raw.tileWidth;
  }

  set tileWidth(value: number) {
    this.raw.tileWidth = value;
  }

  get version(): string {
    return this.raw.version;
  }

  set version(value: string) {
    this.raw.version = value;
  }

  get width(): number {
    return this.raw.width;
  }

  set width(value: number) {
    this.raw.width = value;
  }

  formatTmj(): string {
    return formatTiledTmj(this.raw);
  }

  formatTmx(): string {
    return formatTiledTmx(this.raw);
  }

  /** Return the height in tiles recorded in a parsed Tiled map. */
  getHeight(): number {
    return getTiledMapHeight(this.raw);
  }

  /** Return whether a parsed Tiled map is infinite. */
  getInfinite(): boolean {
    return getTiledMapInfinite(this.raw);
  }

  /** Return the orientation recorded in a parsed Tiled map. */
  getOrientation(): TiledOrientation {
    return getTiledMapOrientation(this.raw);
  }

  /** Return the render order recorded in a parsed Tiled map. */
  getRenderOrder(): TiledRenderOrder {
    return getTiledMapRenderOrder(this.raw);
  }

  /** Return the height in pixels of a tile in a parsed Tiled map. */
  getTileHeight(): number {
    return getTiledMapTileHeight(this.raw);
  }

  /** Return the width in pixels of a tile in a parsed Tiled map. */
  getTileWidth(): number {
    return getTiledMapTileWidth(this.raw);
  }

  /** Return the format version recorded in a parsed Tiled map. */
  getVersion(): string {
    return getTiledMapVersion(this.raw);
  }

  /** Return the width in tiles recorded in a parsed Tiled map. */
  getWidth(): number {
    return getTiledMapWidth(this.raw);
  }
}
