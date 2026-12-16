import type {
  AppLoop as AppLoopRaw,
  AppLoopOptions,
  AppStepOptions,
  AppWindow as AppWindowRaw,
  HostAppExitCapability,
  HostAppLoopCapability,
} from '@flighthq/app/contract';
import {
  attachAppLoopExit,
  attachAppLoopLifecycle,
  createAppLoop,
  detachAppLoopExit,
  disposeAppLoop,
  enableAppLoopLifecycleSignals,
  forEachAppLoopWindow,
  getAppLoopFrameRate,
  getAppLoopMainWindow,
  getAppLoopWindows,
  isAppLoopRunning,
  pauseAppLoop,
  registerAppLoopWindow,
  resumeAppLoop,
  setAppLoopMainWindow,
  startAppLoop,
  stepAppLoop,
  stopAppLoop,
  unregisterAppLoopWindow,
} from '@flighthq/app/contract';
import type { HostLifecycleCapability } from '@flighthq/lifecycle/contract';
import type { Signal } from '@flighthq/signals/contract';

import { AppWindow } from './appWindow.ts';
import { Entity, getEntityWrapperAs } from './entity.ts';

export class AppLoop extends Entity {
  declare readonly raw: AppLoopRaw;

  constructor(raw: AppLoopRaw = createAppLoop()) {
    super(raw);
  }

  static create(): AppLoop {
    return new AppLoop(createAppLoop());
  }

  static override from(raw: AppLoopRaw): AppLoop {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new AppLoop(raw);
    if (wrapper instanceof AppLoop) return wrapper;
    throw new TypeError('Cannot create AppLoop: the entity already has a different wrapper');
  }

  get deltaTime(): number {
    return this.raw.deltaTime;
  }

  set deltaTime(value: number) {
    this.raw.deltaTime = value;
  }

  get elapsedTime(): number {
    return this.raw.elapsedTime;
  }

  set elapsedTime(value: number) {
    this.raw.elapsedTime = value;
  }

  get frameCount(): number {
    return this.raw.frameCount;
  }

  set frameCount(value: number) {
    this.raw.frameCount = value;
  }

  get frameRate(): number {
    return getAppLoopFrameRate(this.raw);
  }

  get interpolationAlpha(): number {
    return this.raw.interpolationAlpha;
  }

  set interpolationAlpha(value: number) {
    this.raw.interpolationAlpha = value;
  }

  get isRunning(): boolean {
    return this.raw.isRunning;
  }

  set isRunning(value: boolean) {
    this.raw.isRunning = value;
  }

  get mainWindow(): AppWindow | null {
    const raw = getAppLoopMainWindow(this.raw);
    return raw === null || raw === undefined ? raw : AppWindow.from(raw);
  }

  set mainWindow(win: AppWindow | AppWindowRaw) {
    setAppLoopMainWindow(this.raw, win instanceof Entity ? win.raw : win);
  }

  get onActivate(): Signal<void> | null {
    return this.raw.onActivate;
  }

  set onActivate(value: Signal<void> | null) {
    this.raw.onActivate = value;
  }

  get onDeactivate(): Signal<void> | null {
    return this.raw.onDeactivate;
  }

  set onDeactivate(value: Signal<void> | null) {
    this.raw.onDeactivate = value;
  }

  get onError(): Signal<unknown> | null {
    return this.raw.onError;
  }

  set onError(value: Signal<unknown> | null) {
    this.raw.onError = value;
  }

  get onExit(): Signal<void> {
    return this.raw.onExit;
  }

  set onExit(value: Signal<void>) {
    this.raw.onExit = value;
  }

  get onFixedUpdate(): Signal<number> | null {
    return this.raw.onFixedUpdate;
  }

  set onFixedUpdate(value: Signal<number> | null) {
    this.raw.onFixedUpdate = value;
  }

  get onRender(): Signal<void> {
    return this.raw.onRender;
  }

  set onRender(value: Signal<void>) {
    this.raw.onRender = value;
  }

  get onUpdate(): Signal<number> {
    return this.raw.onUpdate;
  }

  set onUpdate(value: Signal<number>) {
    this.raw.onUpdate = value;
  }

  get windows(): AppWindowRaw[] {
    return this.raw.windows;
  }

  set windows(value: AppWindowRaw[]) {
    this.raw.windows = value;
  }

  attachExit(hostAppExit: Readonly<HostAppExitCapability>): void {
    attachAppLoopExit(hostAppExit, this.raw);
  }

  attachLifecycle(win: AppWindow | AppWindowRaw): void {
    attachAppLoopLifecycle(this.raw, win instanceof Entity ? win.raw : win);
  }

  detachExit(): void {
    detachAppLoopExit(this.raw);
  }

  dispose(): void {
    disposeAppLoop(this.raw);
  }

  enableLifecycleSignals(): void {
    enableAppLoopLifecycleSignals(this.raw);
  }

  forEachWindow(fn: (win: AppWindowRaw) => void): void {
    forEachAppLoopWindow(this.raw, fn);
  }

  getWindows(): readonly AppWindowRaw[] {
    return getAppLoopWindows(this.raw);
  }

  isAppLoopRunning(): boolean {
    return isAppLoopRunning(this.raw);
  }

  pause(): void {
    pauseAppLoop(this.raw);
  }

  registerWindow(win: AppWindow | AppWindowRaw): void {
    registerAppLoopWindow(this.raw, win instanceof Entity ? win.raw : win);
  }

  resume(): void {
    resumeAppLoop(this.raw);
  }

  start(
    hostAppLoop: Readonly<HostAppLoopCapability>,
    hostLifecycle: Readonly<HostLifecycleCapability>,
    options?: Readonly<AppLoopOptions>,
  ): void {
    startAppLoop(hostAppLoop, hostLifecycle, this.raw, options);
  }

  step(deltaTime: number, options?: Readonly<AppStepOptions>): void {
    stepAppLoop(this.raw, deltaTime, options);
  }

  stop(): void {
    stopAppLoop(this.raw);
  }

  unregisterWindow(win: AppWindow | AppWindowRaw): void {
    unregisterAppLoopWindow(this.raw, win instanceof Entity ? win.raw : win);
  }
}
