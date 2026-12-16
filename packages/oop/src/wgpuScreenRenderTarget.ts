import type { Bitmap as BitmapRaw } from '@flighthq/bitmap/contract';
import type {
  HostWgpuCapability,
  WgpuBindGroup,
  WgpuBuffer,
  WgpuCanvasContext,
  WgpuCommandEncoder,
  WgpuDevice as WgpuDeviceRaw,
  WgpuRenderState as WgpuRenderStateRaw,
  WgpuScreenRenderTarget as WgpuScreenRenderTargetRaw,
  WgpuScreenRenderTargetOptions,
  WgpuTexture,
  WgpuTextureFormat,
  WgpuTextureView,
} from '@flighthq/render-wgpu/contract';
import {
  createBitmapFromWgpuScreenRenderTarget,
  createWgpuScreenRenderTarget,
  destroyWgpuScreenRenderTarget,
  enableWgpuScreenRenderTargetAntialias,
  enableWgpuScreenRenderTargetCapture,
  endWgpuScreenRenderTargetFrame,
  syncWgpuScreenRenderTargetExtent,
} from '@flighthq/render-wgpu/contract';
import type { RenderTargetColorSpace } from '@flighthq/render/contract';
import type { Surface, WgpuPresentationSurface } from '@flighthq/surface/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';
import { WgpuDevice } from './wgpuDevice.ts';

export class WgpuScreenRenderTarget extends Entity {
  declare readonly raw: WgpuScreenRenderTargetRaw;

  constructor(raw: WgpuScreenRenderTargetRaw) {
    super(raw);
  }

  static create(
    wgpuHost: Readonly<HostWgpuCapability>,
    device: WgpuDevice | WgpuDeviceRaw,
    drawable: Readonly<Surface>,
    options?: Readonly<WgpuScreenRenderTargetOptions>,
  ): WgpuScreenRenderTarget {
    return new WgpuScreenRenderTarget(
      createWgpuScreenRenderTarget(wgpuHost, device instanceof Entity ? device.raw : device, drawable, options),
    );
  }

  static override from(raw: WgpuScreenRenderTargetRaw): WgpuScreenRenderTarget {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new WgpuScreenRenderTarget(raw);
    if (wrapper instanceof WgpuScreenRenderTarget) return wrapper;
    throw new TypeError('Cannot create WgpuScreenRenderTarget: the entity already has a different wrapper');
  }

  get acquireAntialiasView():
    | ((state: WgpuRenderStateRaw, target: WgpuScreenRenderTargetRaw) => WgpuTextureView)
    | null {
    return this.raw.acquireAntialiasView;
  }

  set acquireAntialiasView(
    value: ((state: WgpuRenderStateRaw, target: WgpuScreenRenderTargetRaw) => WgpuTextureView) | null,
  ) {
    this.raw.acquireAntialiasView = value;
  }

  get acquireCaptureTexture(): ((target: WgpuScreenRenderTargetRaw) => WgpuTexture) | null {
    return this.raw.acquireCaptureTexture;
  }

  set acquireCaptureTexture(value: ((target: WgpuScreenRenderTargetRaw) => WgpuTexture) | null) {
    this.raw.acquireCaptureTexture = value;
  }

  get antialias(): boolean {
    return this.raw.antialias;
  }

  set antialias(value: boolean) {
    this.raw.antialias = value;
  }

  get antialiasResolveBindGroup(): WgpuBindGroup | null {
    return this.raw.antialiasResolveBindGroup;
  }

  set antialiasResolveBindGroup(value: WgpuBindGroup | null) {
    this.raw.antialiasResolveBindGroup = value;
  }

  get antialiasTexture(): WgpuTexture | null {
    return this.raw.antialiasTexture;
  }

  set antialiasTexture(value: WgpuTexture | null) {
    this.raw.antialiasTexture = value;
  }

  get antialiasView(): WgpuTextureView | null {
    return this.raw.antialiasView;
  }

  set antialiasView(value: WgpuTextureView | null) {
    this.raw.antialiasView = value;
  }

  get captureBuffer(): WgpuBuffer | null {
    return this.raw.captureBuffer;
  }

  set captureBuffer(value: WgpuBuffer | null) {
    this.raw.captureBuffer = value;
  }

  get captureBytesPerRow(): number {
    return this.raw.captureBytesPerRow;
  }

  set captureBytesPerRow(value: number) {
    this.raw.captureBytesPerRow = value;
  }

  get captureEnabled(): boolean {
    return this.raw.captureEnabled;
  }

  set captureEnabled(value: boolean) {
    this.raw.captureEnabled = value;
  }

  get captureHeight(): number {
    return this.raw.captureHeight;
  }

  set captureHeight(value: number) {
    this.raw.captureHeight = value;
  }

  get captureTexture(): WgpuTexture | null {
    return this.raw.captureTexture;
  }

  set captureTexture(value: WgpuTexture | null) {
    this.raw.captureTexture = value;
  }

  get captureWidth(): number {
    return this.raw.captureWidth;
  }

  set captureWidth(value: number) {
    this.raw.captureWidth = value;
  }

  get colorAttachments(): number {
    return this.raw.colorAttachments;
  }

  set colorAttachments(value: number) {
    this.raw.colorAttachments = value;
  }

  get colorSpace(): RenderTargetColorSpace {
    return this.raw.colorSpace;
  }

  set colorSpace(value: RenderTargetColorSpace) {
    this.raw.colorSpace = value;
  }

  get context(): WgpuCanvasContext {
    return this.raw.context;
  }

  set context(value: WgpuCanvasContext) {
    this.raw.context = value;
  }

  get depthStencilTexture(): WgpuTexture {
    return this.raw.depthStencilTexture;
  }

  set depthStencilTexture(value: WgpuTexture) {
    this.raw.depthStencilTexture = value;
  }

  get depthStencilView(): WgpuTextureView {
    return this.raw.depthStencilView;
  }

  set depthStencilView(value: WgpuTextureView) {
    this.raw.depthStencilView = value;
  }

  get device(): WgpuDevice {
    const raw = this.raw.device;
    return WgpuDevice.from(raw);
  }

  set device(value: WgpuDevice | WgpuDeviceRaw) {
    this.raw.device = value instanceof Entity ? value.raw : value;
  }

  get encodeAntialiasResolve():
    | ((state: WgpuRenderStateRaw, target: Readonly<WgpuScreenRenderTargetRaw>, encoder: WgpuCommandEncoder) => void)
    | null {
    return this.raw.encodeAntialiasResolve;
  }

  set encodeAntialiasResolve(
    value:
      | ((state: WgpuRenderStateRaw, target: Readonly<WgpuScreenRenderTargetRaw>, encoder: WgpuCommandEncoder) => void)
      | null,
  ) {
    this.raw.encodeAntialiasResolve = value;
  }

  get encodeCapture(): ((target: WgpuScreenRenderTargetRaw, encoder: WgpuCommandEncoder) => void) | null {
    return this.raw.encodeCapture;
  }

  set encodeCapture(value: ((target: WgpuScreenRenderTargetRaw, encoder: WgpuCommandEncoder) => void) | null) {
    this.raw.encodeCapture = value;
  }

  get format(): WgpuTextureFormat {
    return this.raw.format;
  }

  set format(value: WgpuTextureFormat) {
    this.raw.format = value;
  }

  get height(): number {
    return this.raw.height;
  }

  set height(value: number) {
    this.raw.height = value;
  }

  get presentationView(): WgpuTextureView | null {
    return this.raw.presentationView;
  }

  set presentationView(value: WgpuTextureView | null) {
    this.raw.presentationView = value;
  }

  get sampleCount(): number {
    return this.raw.sampleCount;
  }

  set sampleCount(value: number) {
    this.raw.sampleCount = value;
  }

  get surface(): WgpuPresentationSurface {
    return this.raw.surface;
  }

  set surface(value: WgpuPresentationSurface) {
    this.raw.surface = value;
  }

  get width(): number {
    return this.raw.width;
  }

  set width(value: number) {
    this.raw.width = value;
  }

  createBitmapFrom(timeoutMs?: number): Promise<BitmapRaw> {
    return createBitmapFromWgpuScreenRenderTarget(this.raw, timeoutMs);
  }

  destroy(): void {
    destroyWgpuScreenRenderTarget(this.raw);
  }

  enableAntialias(): void {
    enableWgpuScreenRenderTargetAntialias(this.raw);
  }

  enableCapture(): void {
    enableWgpuScreenRenderTargetCapture(this.raw);
  }

  endFrame(): void {
    endWgpuScreenRenderTargetFrame(this.raw);
  }

  syncExtent(): void {
    syncWgpuScreenRenderTargetExtent(this.raw);
  }
}
