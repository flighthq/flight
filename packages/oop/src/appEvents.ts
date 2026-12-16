import type {
  AppEvents as AppEventsRaw,
  HostAppActivateCapability,
  HostAppAllWindowsClosedCapability,
  HostAppOpenFileCapability,
  HostAppQuitRequestCapability,
  HostAppReadyCapability,
  HostAppSecondInstanceCapability,
} from '@flighthq/app/contract';
import { attachAppEvents, createAppEvents, detachAppEvents, disposeAppEvents } from '@flighthq/app/contract';
import type { Signal } from '@flighthq/signals/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';

export class AppEvents extends Entity {
  declare readonly raw: AppEventsRaw;

  constructor(raw: AppEventsRaw = createAppEvents()) {
    super(raw);
  }

  static create(): AppEvents {
    return new AppEvents(createAppEvents());
  }

  static override from(raw: AppEventsRaw): AppEvents {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new AppEvents(raw);
    if (wrapper instanceof AppEvents) return wrapper;
    throw new TypeError('Cannot create AppEvents: the entity already has a different wrapper');
  }

  get onActivate(): Signal<void> {
    return this.raw.onActivate;
  }

  set onActivate(value: Signal<void>) {
    this.raw.onActivate = value;
  }

  get onAllWindowsClosed(): Signal<void> {
    return this.raw.onAllWindowsClosed;
  }

  set onAllWindowsClosed(value: Signal<void>) {
    this.raw.onAllWindowsClosed = value;
  }

  get onOpenFile(): Signal<string> {
    return this.raw.onOpenFile;
  }

  set onOpenFile(value: Signal<string>) {
    this.raw.onOpenFile = value;
  }

  get onQuitRequest(): Signal<void> {
    return this.raw.onQuitRequest;
  }

  set onQuitRequest(value: Signal<void>) {
    this.raw.onQuitRequest = value;
  }

  get onReady(): Signal<void> {
    return this.raw.onReady;
  }

  set onReady(value: Signal<void>) {
    this.raw.onReady = value;
  }

  get onSecondInstance(): Signal<readonly string[]> {
    return this.raw.onSecondInstance;
  }

  set onSecondInstance(value: Signal<readonly string[]>) {
    this.raw.onSecondInstance = value;
  }

  attach(
    hostAppActivate: Readonly<HostAppActivateCapability>,
    hostAppAllWindowsClosed: Readonly<HostAppAllWindowsClosedCapability>,
    hostAppOpenFile: Readonly<HostAppOpenFileCapability>,
    hostAppQuitRequest: Readonly<HostAppQuitRequestCapability>,
    hostAppReady: Readonly<HostAppReadyCapability>,
    hostAppSecondInstance: Readonly<HostAppSecondInstanceCapability>,
  ): void {
    attachAppEvents(
      hostAppActivate,
      hostAppAllWindowsClosed,
      hostAppOpenFile,
      hostAppQuitRequest,
      hostAppReady,
      hostAppSecondInstance,
      this.raw,
    );
  }

  detach(): void {
    detachAppEvents(this.raw);
  }

  dispose(): void {
    disposeAppEvents(this.raw);
  }
}
