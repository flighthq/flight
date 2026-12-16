import type { ImportDiagnostic as ImportDiagnosticRaw } from '@flighthq/importdiagnostics/contract';
import type {
  TiledObjectAlignment,
  TiledParseOptions,
  TiledProperty,
  TiledTileset as TiledTilesetRaw,
  TiledTilesetTile,
} from '@flighthq/tilemap-formats/contract';
import {
  formatTiledTileset,
  formatTiledTilesetJson,
  getTiledTilesetColumns,
  getTiledTilesetImageHeight,
  getTiledTilesetImageWidth,
  getTiledTilesetMargin,
  getTiledTilesetName,
  getTiledTilesetObjectAlignment,
  getTiledTilesetOptionalImage,
  getTiledTilesetSpacing,
  getTiledTilesetTileCount,
  getTiledTilesetTileHeight,
  getTiledTilesetTileOffsetX,
  getTiledTilesetTileOffsetY,
  getTiledTilesetTileWidth,
  parseTiledTileset,
  parseTiledTilesetJson,
} from '@flighthq/tilemap-formats/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';

export class TiledTileset extends Entity {
  declare readonly raw: TiledTilesetRaw;

  constructor(raw: TiledTilesetRaw) {
    super(raw);
  }

  static override from(raw: TiledTilesetRaw): TiledTileset {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new TiledTileset(raw);
    if (wrapper instanceof TiledTileset) return wrapper;
    throw new TypeError('Cannot create TiledTileset: the entity already has a different wrapper');
  }

  static parse(
    text: string,
    _options?: Readonly<TiledParseOptions>,
    diagnostics?: ImportDiagnosticRaw[],
  ): TiledTileset | null {
    const raw = parseTiledTileset(text, _options, diagnostics);
    return raw === null || raw === undefined ? raw : TiledTileset.from(raw);
  }

  static parseJson(
    text: string,
    _options?: Readonly<TiledParseOptions>,
    diagnostics?: ImportDiagnosticRaw[],
  ): TiledTileset | null {
    const raw = parseTiledTilesetJson(text, _options, diagnostics);
    return raw === null || raw === undefined ? raw : TiledTileset.from(raw);
  }

  get columns(): number {
    return this.raw.columns;
  }

  set columns(value: number) {
    this.raw.columns = value;
  }

  get image(): string | null {
    return this.raw.image;
  }

  set image(value: string | null) {
    this.raw.image = value;
  }

  get imageHeight(): number {
    return this.raw.imageHeight;
  }

  set imageHeight(value: number) {
    this.raw.imageHeight = value;
  }

  get imageWidth(): number {
    return this.raw.imageWidth;
  }

  set imageWidth(value: number) {
    this.raw.imageWidth = value;
  }

  get margin(): number {
    return this.raw.margin;
  }

  set margin(value: number) {
    this.raw.margin = value;
  }

  get name(): string {
    return this.raw.name;
  }

  set name(value: string) {
    this.raw.name = value;
  }

  get objectAlignment(): TiledObjectAlignment {
    return this.raw.objectAlignment;
  }

  set objectAlignment(value: TiledObjectAlignment) {
    this.raw.objectAlignment = value;
  }

  /** Return the image path when it is recorded in a parsed Tiled tileset. */
  get optionalImage(): string | null {
    return getTiledTilesetOptionalImage(this.raw);
  }

  get properties(): readonly TiledProperty[] {
    return this.raw.properties;
  }

  set properties(value: readonly TiledProperty[]) {
    this.raw.properties = value;
  }

  get spacing(): number {
    return this.raw.spacing;
  }

  set spacing(value: number) {
    this.raw.spacing = value;
  }

  get tileCount(): number {
    return this.raw.tileCount;
  }

  set tileCount(value: number) {
    this.raw.tileCount = value;
  }

  get tileHeight(): number {
    return this.raw.tileHeight;
  }

  set tileHeight(value: number) {
    this.raw.tileHeight = value;
  }

  get tileOffsetX(): number {
    return this.raw.tileOffsetX;
  }

  set tileOffsetX(value: number) {
    this.raw.tileOffsetX = value;
  }

  get tileOffsetY(): number {
    return this.raw.tileOffsetY;
  }

  set tileOffsetY(value: number) {
    this.raw.tileOffsetY = value;
  }

  get tiles(): readonly TiledTilesetTile[] {
    return this.raw.tiles;
  }

  set tiles(value: readonly TiledTilesetTile[]) {
    this.raw.tiles = value;
  }

  get tileWidth(): number {
    return this.raw.tileWidth;
  }

  set tileWidth(value: number) {
    this.raw.tileWidth = value;
  }

  format(): string {
    return formatTiledTileset(this.raw);
  }

  formatJson(): string {
    return formatTiledTilesetJson(this.raw);
  }

  /** Return the number of columns recorded in a parsed Tiled tileset. */
  getColumns(): number {
    return getTiledTilesetColumns(this.raw);
  }

  /** Return the image height in pixels recorded in a parsed Tiled tileset. */
  getImageHeight(): number {
    return getTiledTilesetImageHeight(this.raw);
  }

  /** Return the image width in pixels recorded in a parsed Tiled tileset. */
  getImageWidth(): number {
    return getTiledTilesetImageWidth(this.raw);
  }

  /** Return the margin in pixels recorded in a parsed Tiled tileset. */
  getMargin(): number {
    return getTiledTilesetMargin(this.raw);
  }

  /** Return the name recorded in a parsed Tiled tileset. */
  getName(): string {
    return getTiledTilesetName(this.raw);
  }

  /** Return the object alignment recorded in a parsed Tiled tileset. */
  getObjectAlignment(): TiledObjectAlignment {
    return getTiledTilesetObjectAlignment(this.raw);
  }

  /** Return the spacing in pixels recorded in a parsed Tiled tileset. */
  getSpacing(): number {
    return getTiledTilesetSpacing(this.raw);
  }

  /** Return the tile count recorded in a parsed Tiled tileset. */
  getTileCount(): number {
    return getTiledTilesetTileCount(this.raw);
  }

  /** Return the tile height in pixels recorded in a parsed Tiled tileset. */
  getTileHeight(): number {
    return getTiledTilesetTileHeight(this.raw);
  }

  /** Return the signed horizontal tile offset in pixels recorded in a parsed Tiled tileset. */
  getTileOffsetX(): number {
    return getTiledTilesetTileOffsetX(this.raw);
  }

  /** Return the signed vertical tile offset in pixels recorded in a parsed Tiled tileset. */
  getTileOffsetY(): number {
    return getTiledTilesetTileOffsetY(this.raw);
  }

  /** Return the tile width in pixels recorded in a parsed Tiled tileset. */
  getTileWidth(): number {
    return getTiledTilesetTileWidth(this.raw);
  }
}
