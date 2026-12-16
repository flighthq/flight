import type {
  MediaSessionAction,
  MediaSessionActionDetails,
  MediaSessionActionSignal as MediaSessionActionSignalRaw,
} from '@flighthq/mediasession/contract';
import {
  createMediaSessionActionSignal,
  detachMediaSessionAction,
  disposeMediaSessionActionSignal,
} from '@flighthq/mediasession/contract';
import type { Signal } from '@flighthq/signals/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';

export class MediaSessionActionSignal extends Entity {
  declare readonly raw: MediaSessionActionSignalRaw;

  constructor(raw: MediaSessionActionSignalRaw) {
    super(raw);
  }

  static create(action: MediaSessionAction): MediaSessionActionSignal {
    return new MediaSessionActionSignal(createMediaSessionActionSignal(action));
  }

  static override from(raw: MediaSessionActionSignalRaw): MediaSessionActionSignal {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new MediaSessionActionSignal(raw);
    if (wrapper instanceof MediaSessionActionSignal) return wrapper;
    throw new TypeError('Cannot create MediaSessionActionSignal: the entity already has a different wrapper');
  }

  get action(): MediaSessionAction {
    return this.raw.action;
  }

  get onAction(): Signal<Readonly<MediaSessionActionDetails>> {
    return this.raw.onAction;
  }

  detach(): void {
    detachMediaSessionAction(this.raw);
  }

  dispose(): void {
    disposeMediaSessionActionSignal(this.raw);
  }
}
