import type {
  AppLifecycle as AppLifecycleRaw,
  AppLifecycleState,
  AppMemoryPressure,
  HostLifecycleCapability,
} from '@flighthq/lifecycle/contract';
import {
  attachAppLifecycle,
  createAppLifecycle,
  detachAppLifecycle,
  disposeAppLifecycle,
} from '@flighthq/lifecycle/contract';
import type { Signal } from '@flighthq/signals/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';

export class AppLifecycle extends Entity {
  declare readonly raw: AppLifecycleRaw;

  constructor(raw: AppLifecycleRaw = createAppLifecycle()) {
    super(raw);
  }

  static create(): AppLifecycle {
    return new AppLifecycle(createAppLifecycle());
  }

  static override from(raw: AppLifecycleRaw): AppLifecycle {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new AppLifecycle(raw);
    if (wrapper instanceof AppLifecycle) return wrapper;
    throw new TypeError('Cannot create AppLifecycle: the entity already has a different wrapper');
  }

  get onBackButton(): Signal<void> {
    return this.raw.onBackButton;
  }

  set onBackButton(value: Signal<void>) {
    this.raw.onBackButton = value;
  }

  get onMemoryWarning(): Signal<AppMemoryPressure> {
    return this.raw.onMemoryWarning;
  }

  set onMemoryWarning(value: Signal<AppMemoryPressure>) {
    this.raw.onMemoryWarning = value;
  }

  get onPause(): Signal<void> {
    return this.raw.onPause;
  }

  set onPause(value: Signal<void>) {
    this.raw.onPause = value;
  }

  get onRestoreState(): Signal<Readonly<Record<string, unknown>>> {
    return this.raw.onRestoreState;
  }

  set onRestoreState(value: Signal<Readonly<Record<string, unknown>>>) {
    this.raw.onRestoreState = value;
  }

  get onResume(): Signal<void> {
    return this.raw.onResume;
  }

  set onResume(value: Signal<void>) {
    this.raw.onResume = value;
  }

  get onSaveState(): Signal<Record<string, unknown>> {
    return this.raw.onSaveState;
  }

  set onSaveState(value: Signal<Record<string, unknown>>) {
    this.raw.onSaveState = value;
  }

  get onStateChange(): Signal<AppLifecycleState> {
    return this.raw.onStateChange;
  }

  set onStateChange(value: Signal<AppLifecycleState>) {
    this.raw.onStateChange = value;
  }

  attach(hostLifecycle: Readonly<HostLifecycleCapability>): void {
    attachAppLifecycle(hostLifecycle, this.raw);
  }

  detach(): void {
    detachAppLifecycle(this.raw);
  }

  dispose(): void {
    disposeAppLifecycle(this.raw);
  }
}
