import type { AppWindow as AppWindowRaw } from '@flighthq/app/contract';
import { createAppWindow, disposeAppWindow } from '@flighthq/app/contract';
import type { Signal } from '@flighthq/signals/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';

export class AppWindow extends Entity {
  declare readonly raw: AppWindowRaw;

  constructor(raw: AppWindowRaw = createAppWindow()) {
    super(raw);
  }

  static create(): AppWindow {
    return new AppWindow(createAppWindow());
  }

  static override from(raw: AppWindowRaw): AppWindow {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new AppWindow(raw);
    if (wrapper instanceof AppWindow) return wrapper;
    throw new TypeError('Cannot create AppWindow: the entity already has a different wrapper');
  }

  get alwaysOnTop(): boolean {
    return this.raw.alwaysOnTop;
  }

  set alwaysOnTop(value: boolean) {
    this.raw.alwaysOnTop = value;
  }

  get devicePixelRatio(): number {
    return this.raw.devicePixelRatio;
  }

  set devicePixelRatio(value: number) {
    this.raw.devicePixelRatio = value;
  }

  get focused(): boolean {
    return this.raw.focused;
  }

  set focused(value: boolean) {
    this.raw.focused = value;
  }

  get frame(): boolean {
    return this.raw.frame;
  }

  set frame(value: boolean) {
    this.raw.frame = value;
  }

  get fullscreen(): boolean {
    return this.raw.fullscreen;
  }

  set fullscreen(value: boolean) {
    this.raw.fullscreen = value;
  }

  get height(): number {
    return this.raw.height;
  }

  set height(value: number) {
    this.raw.height = value;
  }

  get icon(): string {
    return this.raw.icon;
  }

  set icon(value: string) {
    this.raw.icon = value;
  }

  get maxHeight(): number {
    return this.raw.maxHeight;
  }

  set maxHeight(value: number) {
    this.raw.maxHeight = value;
  }

  get maximized(): boolean {
    return this.raw.maximized;
  }

  set maximized(value: boolean) {
    this.raw.maximized = value;
  }

  get maxWidth(): number {
    return this.raw.maxWidth;
  }

  set maxWidth(value: number) {
    this.raw.maxWidth = value;
  }

  get minHeight(): number {
    return this.raw.minHeight;
  }

  set minHeight(value: number) {
    this.raw.minHeight = value;
  }

  get minimized(): boolean {
    return this.raw.minimized;
  }

  set minimized(value: boolean) {
    this.raw.minimized = value;
  }

  get minWidth(): number {
    return this.raw.minWidth;
  }

  set minWidth(value: number) {
    this.raw.minWidth = value;
  }

  get onActivate(): Signal<void> {
    return this.raw.onActivate;
  }

  set onActivate(value: Signal<void>) {
    this.raw.onActivate = value;
  }

  get onClose(): Signal<void> {
    return this.raw.onClose;
  }

  set onClose(value: Signal<void>) {
    this.raw.onClose = value;
  }

  get onCloseRequest(): Signal<void> {
    return this.raw.onCloseRequest;
  }

  set onCloseRequest(value: Signal<void>) {
    this.raw.onCloseRequest = value;
  }

  get onDeactivate(): Signal<void> {
    return this.raw.onDeactivate;
  }

  set onDeactivate(value: Signal<void>) {
    this.raw.onDeactivate = value;
  }

  get onDropFile(): Signal<string> {
    return this.raw.onDropFile;
  }

  set onDropFile(value: Signal<string>) {
    this.raw.onDropFile = value;
  }

  get onExpose(): Signal<void> {
    return this.raw.onExpose;
  }

  set onExpose(value: Signal<void>) {
    this.raw.onExpose = value;
  }

  get onFocusIn(): Signal<void> {
    return this.raw.onFocusIn;
  }

  set onFocusIn(value: Signal<void>) {
    this.raw.onFocusIn = value;
  }

  get onFocusOut(): Signal<void> {
    return this.raw.onFocusOut;
  }

  set onFocusOut(value: Signal<void>) {
    this.raw.onFocusOut = value;
  }

  get onFullscreenChanged(): Signal<void> {
    return this.raw.onFullscreenChanged;
  }

  set onFullscreenChanged(value: Signal<void>) {
    this.raw.onFullscreenChanged = value;
  }

  get onMaximize(): Signal<void> {
    return this.raw.onMaximize;
  }

  set onMaximize(value: Signal<void>) {
    this.raw.onMaximize = value;
  }

  get onMinimize(): Signal<void> {
    return this.raw.onMinimize;
  }

  set onMinimize(value: Signal<void>) {
    this.raw.onMinimize = value;
  }

  get onMove(): Signal<void> {
    return this.raw.onMove;
  }

  set onMove(value: Signal<void>) {
    this.raw.onMove = value;
  }

  get onOrientationChanged(): Signal<void> {
    return this.raw.onOrientationChanged;
  }

  set onOrientationChanged(value: Signal<void>) {
    this.raw.onOrientationChanged = value;
  }

  get onRenderContextLost(): Signal<void> {
    return this.raw.onRenderContextLost;
  }

  set onRenderContextLost(value: Signal<void>) {
    this.raw.onRenderContextLost = value;
  }

  get onRenderContextRestored(): Signal<void> {
    return this.raw.onRenderContextRestored;
  }

  set onRenderContextRestored(value: Signal<void>) {
    this.raw.onRenderContextRestored = value;
  }

  get onResize(): Signal<void> {
    return this.raw.onResize;
  }

  set onResize(value: Signal<void>) {
    this.raw.onResize = value;
  }

  get onRestore(): Signal<void> {
    return this.raw.onRestore;
  }

  set onRestore(value: Signal<void>) {
    this.raw.onRestore = value;
  }

  get opacity(): number {
    return this.raw.opacity;
  }

  set opacity(value: number) {
    this.raw.opacity = value;
  }

  get resizable(): boolean {
    return this.raw.resizable;
  }

  set resizable(value: boolean) {
    this.raw.resizable = value;
  }

  get skipTaskbar(): boolean {
    return this.raw.skipTaskbar;
  }

  set skipTaskbar(value: boolean) {
    this.raw.skipTaskbar = value;
  }

  get title(): string {
    return this.raw.title;
  }

  set title(value: string) {
    this.raw.title = value;
  }

  get visible(): boolean {
    return this.raw.visible;
  }

  set visible(value: boolean) {
    this.raw.visible = value;
  }

  get width(): number {
    return this.raw.width;
  }

  set width(value: number) {
    this.raw.width = value;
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

  dispose(): void {
    disposeAppWindow(this.raw);
  }
}
