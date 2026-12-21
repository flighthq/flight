import type { Kind } from '@flighthq/entity/contract';
import type { LogState as LogStateRaw } from '@flighthq/log/contract';
import type { BlendMode, Material as MaterialRaw } from '@flighthq/materials/contract';
import type {
  WgpuBlendRealization as WgpuBlendRealizationRaw,
  WgpuBuffer,
  WgpuCompressedTextureDecoder,
  WgpuCustomBindGroup,
  WgpuCustomBindGroupDescriptor,
  WgpuCustomBindGroupLayout,
  WgpuCustomBindGroupLayoutDescriptor,
  WgpuCustomRenderTarget,
  WgpuCustomSamplerDescriptor,
  WgpuCustomTextureDescriptor,
  WgpuCustomTextureExplanation,
  WgpuDevice as WgpuDeviceRaw,
  WgpuDeviceLostInfo,
  WgpuDeviceSignals,
  WgpuDeviceState as WgpuDeviceStateRaw,
  WgpuQuadMaterialRenderer,
  WgpuRenderPass as WgpuRenderPassRaw,
  WgpuRenderRegistries,
  WgpuRenderState as WgpuRenderStateRaw,
  WgpuRenderStateOptions,
  WgpuRenderTextureExplanation,
  WgpuRenderTexturePool as WgpuRenderTexturePoolRaw,
  WgpuSampler,
  WgpuTexture,
  WgpuTextureEntry,
  WgpuTextureFormat,
  WgpuTextureResolver,
  WgpuTextureView,
  WgpuTextureViewDimension,
} from '@flighthq/render-wgpu/contract';
import {
  acquireWgpuRenderTexture,
  beginWgpuFrame,
  copyWgpuTextureToTexture,
  createExternalWgpuTexture,
  createWgpuAttachmentTexture,
  createWgpuBindGroup,
  createWgpuBindGroupLayout,
  createWgpuBuffer,
  createWgpuCustomRenderTarget,
  createWgpuRenderState,
  createWgpuSampler,
  createWgpuTexture,
  createWgpuTextureView,
  destroyWgpuRenderState,
  destroyWgpuRenderTexture,
  disposeExternalWgpuTexture,
  disposeWgpuDeviceSignals,
  enableWgpuBlendModeSupport,
  enableWgpuDeviceSignals,
  enableWgpuTextureResolverGuards,
  explainWgpuBlendMode,
  explainWgpuImmediateData,
  explainWgpuRenderTexture,
  explainWgpuTexture,
  explainWgpuTextureResolution,
  generateWgpuTextureMipmaps,
  getWgpuDeviceLoss,
  getWgpuQuadMaterialRenderer,
  isWgpuBlendModeSupported,
  isWgpuDeviceLost,
  isWgpuRenderTextureReady,
  readWgpuTexture,
  registerDefaultWgpuBlendModes,
  registerStandardWgpuTextureResolvers,
  registerWgpuBitmapTextureResolver,
  registerWgpuBlendMode,
  registerWgpuCompressedImageTextureResolver,
  registerWgpuCompressedTextureDecoder,
  registerWgpuCompressedTextureUpload,
  registerWgpuImageTextureResolver,
  registerWgpuMipmapGeneration,
  registerWgpuQuadMaterialRenderer,
  registerWgpuRenderTextureResolver,
  registerWgpuTextureResolver,
  releaseWgpuRenderTexture,
  renderIntoWgpuRenderTexture,
  resolveWgpuQuadMaterialRenderer,
  resolveWgpuTexture,
  submitWgpuFrame,
  withWgpuFrameBorrow,
  withWgpuRenderTextures,
  writeWgpuBuffer,
  writeWgpuTexture,
} from '@flighthq/render-wgpu/contract';
import type {
  CreateExternalTextureOptions,
  RenderTargetClear,
  RenderTargetColorSpace,
  RenderTargetDescriptor,
  RenderTexture,
} from '@flighthq/render/contract';
import type { Texture, TextureLike, TextureResolutionExplanation, TextureSourceKind } from '@flighthq/texture/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';
import type { LogState } from './logState.ts';
import type { Material } from './material.ts';
import { RenderState } from './renderState.ts';
import type { WgpuBlendRealization } from './wgpuBlendRealization.ts';
import { WgpuDevice } from './wgpuDevice.ts';
import { WgpuDeviceState } from './wgpuDeviceState.ts';
import type { WgpuRenderTexturePool } from './wgpuRenderTexturePool.ts';

export class WgpuRenderState extends RenderState {
  declare readonly raw: WgpuRenderStateRaw;

  constructor(raw: WgpuRenderStateRaw) {
    super(raw);
  }

  static create(device: WgpuDevice | WgpuDeviceRaw, options?: Readonly<WgpuRenderStateOptions>): WgpuRenderState {
    return new WgpuRenderState(createWgpuRenderState(device instanceof Entity ? device.raw : device, options));
  }

  static override from(raw: WgpuRenderStateRaw): WgpuRenderState {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new WgpuRenderState(raw);
    if (wrapper instanceof WgpuRenderState) return wrapper;
    throw new TypeError('Cannot create WgpuRenderState: the entity already has a different wrapper');
  }

  get applyBlendMode(): ((state: WgpuRenderStateRaw, blendMode: BlendMode | null) => void) | null {
    return this.raw.applyBlendMode;
  }

  set applyBlendMode(value: ((state: WgpuRenderStateRaw, blendMode: BlendMode | null) => void) | null) {
    this.raw.applyBlendMode = value;
  }

  get device(): WgpuDevice {
    const raw = this.raw.device;
    return WgpuDevice.from(raw);
  }

  set device(value: WgpuDevice | WgpuDeviceRaw) {
    this.raw.device = value instanceof Entity ? value.raw : value;
  }

  get deviceLoss(): WgpuDeviceLostInfo | null {
    return getWgpuDeviceLoss(this.raw);
  }

  get deviceState(): WgpuDeviceState {
    const raw = this.raw.deviceState;
    return WgpuDeviceState.from(raw);
  }

  set deviceState(value: WgpuDeviceState | WgpuDeviceStateRaw) {
    this.raw.deviceState = value instanceof Entity ? value.raw : value;
  }

  get format(): WgpuTextureFormat {
    return this.raw.format;
  }

  set format(value: WgpuTextureFormat) {
    this.raw.format = value;
  }

  get registries(): Readonly<WgpuRenderRegistries> {
    return this.raw.registries;
  }

  set registries(value: Readonly<WgpuRenderRegistries>) {
    this.raw.registries = value;
  }

  acquireTexture(
    pool: WgpuRenderTexturePool | WgpuRenderTexturePoolRaw,
    descriptor: Readonly<RenderTargetDescriptor>,
  ): RenderTexture {
    return acquireWgpuRenderTexture(this.raw, pool instanceof Entity ? pool.raw : pool, descriptor);
  }

  /**
   * Opens the command encoder a frame records into, without opening any render pass.
   *
   * beginWgpuRenderPass calls this itself, and the pass that opened the frame submits it at end — so an
   * ordinary render loop never names either function. Call it explicitly when several passes must land in
   * ONE submit (a shadow depth pass before the screen pass): the frame is then yours, and you finish it
   * with submitWgpuFrame.
   */
  beginFrame(): void {
    beginWgpuFrame(this.raw);
  }

  copyTextureToTexture(
    source: WgpuTexture,
    sourceMip: number,
    sourceX: number,
    sourceY: number,
    sourceZ: number,
    destination: WgpuTexture,
    destinationMip: number,
    destinationX: number,
    destinationY: number,
    destinationZ: number,
    width: number,
    height: number,
    depthOrLayers: number,
  ): boolean {
    return copyWgpuTextureToTexture(
      this.raw,
      source,
      sourceMip,
      sourceX,
      sourceY,
      sourceZ,
      destination,
      destinationMip,
      destinationX,
      destinationY,
      destinationZ,
      width,
      height,
      depthOrLayers,
    );
  }

  createAttachmentTexture(
    width: number,
    height: number,
    format: WgpuTextureFormat,
    sampleCount: number,
  ): WgpuTexture | null {
    return createWgpuAttachmentTexture(this.raw, width, height, format, sampleCount);
  }

  createBindGroup(descriptor: Readonly<WgpuCustomBindGroupDescriptor>): WgpuCustomBindGroup | null {
    return createWgpuBindGroup(this.raw, descriptor);
  }

  createBindGroupLayout(descriptor: Readonly<WgpuCustomBindGroupLayoutDescriptor>): WgpuCustomBindGroupLayout | null {
    return createWgpuBindGroupLayout(this.raw, descriptor);
  }

  createBuffer(size: number, usage: number): WgpuBuffer | null {
    return createWgpuBuffer(this.raw, size, usage);
  }

  createCustomRenderTarget(
    color: Readonly<WgpuTexture>,
    depthStencil: Readonly<WgpuTexture>,
    resolve: Readonly<WgpuTexture> | null,
  ): WgpuCustomRenderTarget | null {
    return createWgpuCustomRenderTarget(this.raw, color, depthStencil, resolve);
  }

  createExternalTexture(handle: WgpuTexture, options: Readonly<CreateExternalTextureOptions>): Texture {
    return createExternalWgpuTexture(this.raw, handle, options);
  }

  createSampler(descriptor: Readonly<WgpuCustomSamplerDescriptor>): WgpuSampler | null {
    return createWgpuSampler(this.raw, descriptor);
  }

  createTexture(descriptor: Readonly<WgpuCustomTextureDescriptor>): WgpuTexture | null {
    return createWgpuTexture(this.raw, descriptor);
  }

  createTextureView(
    texture: WgpuTexture,
    dimension: WgpuTextureViewDimension,
    baseMipLevel: number,
    mipLevelCount: number,
    baseArrayLayer: number,
    arrayLayerCount: number,
  ): WgpuTextureView | null {
    return createWgpuTextureView(
      this.raw,
      texture,
      dimension,
      baseMipLevel,
      mipLevelCount,
      baseArrayLayer,
      arrayLayerCount,
    );
  }

  override destroy(): void {
    destroyWgpuRenderState(this.raw);
  }

  destroyTexture(renderTexture: Readonly<RenderTexture>): void {
    destroyWgpuRenderTexture(this.raw, renderTexture);
  }

  disposeDeviceSignals(): void {
    disposeWgpuDeviceSignals(this.raw);
  }

  disposeExternalTexture(texture: Readonly<Texture>): boolean {
    return disposeExternalWgpuTexture(this.raw, texture);
  }

  enableBlendModeSupport(): void {
    enableWgpuBlendModeSupport(this.raw);
  }

  enableDeviceSignals(): WgpuDeviceSignals {
    return enableWgpuDeviceSignals(this.raw);
  }

  enableTextureResolverGuards(logState: LogState | LogStateRaw | null): void {
    enableWgpuTextureResolverGuards(this.raw, logState instanceof Entity ? logState.raw : logState);
  }

  /** Reports why an unregistered mode draws with normal blending. */
  explainBlendMode(mode: BlendMode): string | null {
    return explainWgpuBlendMode(this.raw, mode);
  }

  explainImmediateData(size: number): string {
    return explainWgpuImmediateData(this.raw, size);
  }

  explainTexture(renderTexture: Readonly<RenderTexture>): WgpuRenderTextureExplanation {
    return explainWgpuRenderTexture(this.raw, renderTexture);
  }

  explainTextureResolution(texture: Readonly<TextureLike>): TextureResolutionExplanation {
    return explainWgpuTextureResolution(this.raw, texture);
  }

  explainWgpuTexture(descriptor: Readonly<WgpuCustomTextureDescriptor>): WgpuCustomTextureExplanation {
    return explainWgpuTexture(this.raw, descriptor);
  }

  generateTextureMipmaps(texture: WgpuTexture): boolean {
    return generateWgpuTextureMipmaps(this.raw, texture);
  }

  getQuadMaterialRenderer(kind: Kind): WgpuQuadMaterialRenderer | null {
    return getWgpuQuadMaterialRenderer(this.raw, kind);
  }

  isBlendModeSupported(mode: BlendMode): boolean {
    return isWgpuBlendModeSupported(this.raw, mode);
  }

  isDeviceLost(): boolean {
    return isWgpuDeviceLost(this.raw);
  }

  isTextureReady(renderTexture: Readonly<RenderTexture>): boolean {
    return isWgpuRenderTextureReady(this.raw, renderTexture);
  }

  readTexture(
    texture: WgpuTexture,
    mipLevel: number,
    x: number,
    y: number,
    z: number,
    width: number,
    height: number,
    depthOrLayers: number,
    out: Uint8Array,
  ): Promise<boolean> {
    return readWgpuTexture(this.raw, texture, mipLevel, x, y, z, width, height, depthOrLayers, out);
  }

  registerBitmapTextureResolver(): void {
    registerWgpuBitmapTextureResolver(this.raw);
  }

  /** Replaces the fixed-function realization for a built-in or vendor mode on this state. */
  registerBlendMode(mode: BlendMode, realization: WgpuBlendRealization | Readonly<WgpuBlendRealizationRaw>): void {
    registerWgpuBlendMode(this.raw, mode, realization instanceof Entity ? realization.raw : realization);
  }

  registerCompressedImageTextureResolver(): void {
    registerWgpuCompressedImageTextureResolver(this.raw);
  }

  registerCompressedTextureDecoder(decode: WgpuCompressedTextureDecoder | null): void {
    registerWgpuCompressedTextureDecoder(this.raw, decode);
  }

  registerCompressedTextureUpload(enabled: boolean): void {
    registerWgpuCompressedTextureUpload(this.raw, enabled);
  }

  /** Installs the standard fixed-function blend modes on this render state. */
  registerDefaultBlendModes(): void {
    registerDefaultWgpuBlendModes(this.raw);
  }

  registerImageTextureResolver(): void {
    registerWgpuImageTextureResolver(this.raw);
  }

  registerMipmapGeneration(): void {
    registerWgpuMipmapGeneration(this.raw);
  }

  registerQuadMaterialRenderer(kind: Kind, renderer: WgpuQuadMaterialRenderer): void {
    registerWgpuQuadMaterialRenderer(this.raw, kind, renderer);
  }

  registerStandardTextureResolvers(): void {
    registerStandardWgpuTextureResolvers(this.raw);
  }

  registerTextureResolver(): void {
    registerWgpuRenderTextureResolver(this.raw);
  }

  registerWgpuTextureResolver(sourceKind: TextureSourceKind, resolver: WgpuTextureResolver | null): void {
    registerWgpuTextureResolver(this.raw, sourceKind, resolver);
  }

  releaseTexture(pool: WgpuRenderTexturePool | WgpuRenderTexturePoolRaw, renderTexture: RenderTexture): void {
    releaseWgpuRenderTexture(this.raw, pool instanceof Entity ? pool.raw : pool, renderTexture);
  }

  /**
   * Clears and populates a render texture's hidden WebGPU target. The callback receives the pass bound to
   * that target — the same handle every other draw entry point takes — and the enclosing pass is restored
   * even when the callback throws. `clear` is what the target starts from.
   */
  renderIntoTexture(
    renderTexture: RenderTexture,
    callback: (pass: WgpuRenderPassRaw) => void,
    clear: Readonly<RenderTargetClear>,
  ): void {
    renderIntoWgpuRenderTexture(this.raw, renderTexture, callback, clear);
  }

  resolveQuadMaterialRenderer(material: Material | MaterialRaw | null): WgpuQuadMaterialRenderer | null {
    return resolveWgpuQuadMaterialRenderer(this.raw, material instanceof Entity ? material.raw : material);
  }

  resolveTexture(
    texture: Readonly<TextureLike>,
    premultiply?: boolean,
    workingColorSpace?: RenderTargetColorSpace,
  ): WgpuTextureEntry | null {
    return resolveWgpuTexture(this.raw, texture, premultiply, workingColorSpace);
  }

  submitFrame(): void {
    submitWgpuFrame(this.raw);
  }

  /**
   * Temporarily records an offscreen state's work into another state's live command encoder.
   * The borrower keeps its own uniform ring, batch buffers, traversal counters, and GPU resources; only
   * the frame encoder/pass boundary is borrowed, and this callback bracket always returns it.
   *
   * The open pass stack is borrowed by reference, so a pass the borrower opens suspends and resumes the
   * owner's innermost pass exactly as one opened on the owner would.
   */
  withFrameBorrow<T>(borrowerState: WgpuRenderState | WgpuRenderStateRaw, callback: () => T): T {
    return withWgpuFrameBorrow(this.raw, borrowerState instanceof Entity ? borrowerState.raw : borrowerState, callback);
  }

  withTextures<T>(
    pool: WgpuRenderTexturePool | WgpuRenderTexturePoolRaw,
    descriptors: ReadonlyArray<Readonly<RenderTargetDescriptor>>,
    callback: (textures: ReadonlyArray<RenderTexture>) => T,
  ): T {
    return withWgpuRenderTextures(this.raw, pool instanceof Entity ? pool.raw : pool, descriptors, callback);
  }

  writeBuffer(buffer: WgpuBuffer, offset: number, bytes: Readonly<Uint8Array>): boolean {
    return writeWgpuBuffer(this.raw, buffer, offset, bytes);
  }

  writeTexture(
    texture: WgpuTexture,
    mipLevel: number,
    x: number,
    y: number,
    z: number,
    width: number,
    height: number,
    depthOrLayers: number,
    bytes: Readonly<Uint8Array>,
    bytesPerRow: number,
    rowsPerImage: number,
  ): boolean {
    return writeWgpuTexture(
      this.raw,
      texture,
      mipLevel,
      x,
      y,
      z,
      width,
      height,
      depthOrLayers,
      bytes,
      bytesPerRow,
      rowsPerImage,
    );
  }
}
