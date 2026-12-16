import type {
  LottieLayerHandler,
  LottieLayerHandlerEntry,
  LottieLayerKind,
  LottieMaskHandler,
  LottieMaskHandlerEntry,
  LottieMaskKind,
  LottieRegistry as LottieRegistryRaw,
  LottieShapeItemHandler,
  LottieShapeItemHandlerEntry,
  LottieShapeItemKind,
} from '@flighthq/scene2d-formats/contract';
import {
  createLottieRegistry,
  getLottieLayerHandler,
  getLottieMaskHandler,
  getLottieShapeItemHandler,
  registerAllLottieHandlers,
  registerLottieLayerHandler,
  registerLottieLayerHandlers,
  registerLottieMaskHandler,
  registerLottieMaskHandlers,
  registerLottieShapeItemHandler,
  registerLottieShapeItemHandlers,
  unregisterLottieLayerHandler,
  unregisterLottieMaskHandler,
  unregisterLottieShapeItemHandler,
} from '@flighthq/scene2d-formats/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';

export class LottieRegistry extends Entity {
  declare readonly raw: LottieRegistryRaw;

  constructor(raw: LottieRegistryRaw = createLottieRegistry()) {
    super(raw);
  }

  static create(): LottieRegistry {
    return new LottieRegistry(createLottieRegistry());
  }

  static override from(raw: LottieRegistryRaw): LottieRegistry {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new LottieRegistry(raw);
    if (wrapper instanceof LottieRegistry) return wrapper;
    throw new TypeError('Cannot create LottieRegistry: the entity already has a different wrapper');
  }

  get layerHandlers(): LottieLayerHandlerEntry[] {
    return this.raw.layerHandlers;
  }

  set layerHandlers(value: LottieLayerHandlerEntry[]) {
    this.raw.layerHandlers = value;
  }

  get maskHandlers(): LottieMaskHandlerEntry[] {
    return this.raw.maskHandlers;
  }

  set maskHandlers(value: LottieMaskHandlerEntry[]) {
    this.raw.maskHandlers = value;
  }

  get shapeItemHandlers(): LottieShapeItemHandlerEntry[] {
    return this.raw.shapeItemHandlers;
  }

  set shapeItemHandlers(value: LottieShapeItemHandlerEntry[]) {
    this.raw.shapeItemHandlers = value;
  }

  getLayerHandler(kind: LottieLayerKind): LottieLayerHandler | null {
    return getLottieLayerHandler(this.raw, kind);
  }

  getMaskHandler(kind: LottieMaskKind): LottieMaskHandler | null {
    return getLottieMaskHandler(this.raw, kind);
  }

  getShapeItemHandler(kind: LottieShapeItemKind): LottieShapeItemHandler | null {
    return getLottieShapeItemHandler(this.raw, kind);
  }

  registerAllHandlers(): void {
    registerAllLottieHandlers(this.raw);
  }

  registerLayerHandler(kind: LottieLayerKind, handle: LottieLayerHandler): void {
    registerLottieLayerHandler(this.raw, kind, handle);
  }

  /**
   * The layer family: every handler Flight reads a Lottie layer with, and the registrar that installs them all.
   *
   * ★ THIS FILE IS THE PRESET AND NOTHING ELSE. Each handler now lives in the module that owns its interpretation, so
   * naming one handler links one layer kind while importing THIS module links all six — the sprite and texture code for
   * images, the text label for text, and the whole shape render stack. It used to hold six one-line shims into readers
   * retained in the document core, which meant a caller who wanted null layers alone still linked every one of them.
   *
   * Nothing here registers itself. `registerLottieLayerHandlers` is the explicit step a zero-config caller takes.
   */
  registerLayerHandlers(): void {
    registerLottieLayerHandlers(this.raw);
  }

  registerMaskHandler(kind: LottieMaskKind, handle: LottieMaskHandler): void {
    registerLottieMaskHandler(this.raw, kind, handle);
  }

  /**
   * The mask family: every handler Flight lowers a Lottie mask with, and the registrar that installs them all.
   *
   * ★ ONE MEMBER TODAY, AND THE FAMILY IS STILL THE POINT. Masks used to be a step in the document core's layer walk,
   * which meant `@flighthq/clip` and the bezier path reader were in every bundle — a null-layer-only import paid for
   * clipping it could never use. Naming the family is what lets a caller leave it out, and what gives the composed
   * modes somewhere to land if they are ever carried.
   */
  registerMaskHandlers(): void {
    registerLottieMaskHandlers(this.raw);
  }

  registerShapeItemHandler(kind: LottieShapeItemKind, handle: LottieShapeItemHandler): void {
    registerLottieShapeItemHandler(this.raw, kind, handle);
  }

  /**
   * The shape-item family: every handler Flight reads a Lottie shape with, and the registrar that installs them all.
   *
   * ★ THIS FILE IS THE PRESET AND NOTHING ELSE. Each handler now lives in the module that owns its interpretation, and
   * this one only names them — so a caller who imports one handler links one handler, while importing THIS module
   * links all nine. That split is the whole reason the handlers moved out: this file used to hold nine one-line shims
   * into readers retained in the 1,800-line document core, which meant naming any handler linked every one of them
   * plus the core's private path, gradient and stroke code.
   *
   * Nothing here registers itself. A handler is a plain function; importing one starts nothing, and
   * `registerLottieShapeItemHandlers` is the explicit step a zero-config caller takes.
   */
  registerShapeItemHandlers(): void {
    registerLottieShapeItemHandlers(this.raw);
  }

  unregisterLayerHandler(kind: LottieLayerKind): boolean {
    return unregisterLottieLayerHandler(this.raw, kind);
  }

  unregisterMaskHandler(kind: LottieMaskKind): boolean {
    return unregisterLottieMaskHandler(this.raw, kind);
  }

  unregisterShapeItemHandler(kind: LottieShapeItemKind): boolean {
    return unregisterLottieShapeItemHandler(this.raw, kind);
  }
}
