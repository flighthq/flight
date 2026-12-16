import type {
  HostNotificationClickCapability,
  Notification as NotificationRaw,
  NotificationClickSubscription as NotificationClickSubscriptionRaw,
  NotificationSubscriptionAttachOutcome,
  NotificationSubscriptionDetachOutcome,
  NotificationSubscriptionDisposeOutcome,
} from '@flighthq/notification/contract';
import {
  attachNotificationClickSubscription,
  createNotificationClickSubscription,
  detachNotificationClickSubscription,
  disposeNotificationClickSubscription,
} from '@flighthq/notification/contract';
import type { Signal } from '@flighthq/signals/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';

export class NotificationClickSubscription extends Entity {
  declare readonly raw: NotificationClickSubscriptionRaw;

  constructor(raw: NotificationClickSubscriptionRaw = createNotificationClickSubscription()) {
    super(raw);
  }

  static create(): NotificationClickSubscription {
    return new NotificationClickSubscription(createNotificationClickSubscription());
  }

  static override from(raw: NotificationClickSubscriptionRaw): NotificationClickSubscription {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new NotificationClickSubscription(raw);
    if (wrapper instanceof NotificationClickSubscription) return wrapper;
    throw new TypeError('Cannot create NotificationClickSubscription: the entity already has a different wrapper');
  }

  get onNotificationClick(): Signal<Readonly<NotificationRaw>> {
    return this.raw.onNotificationClick;
  }

  attach(
    hostNotificationClick: Readonly<HostNotificationClickCapability>,
  ): Promise<NotificationSubscriptionAttachOutcome> {
    return attachNotificationClickSubscription(hostNotificationClick, this.raw);
  }

  detach(): Promise<NotificationSubscriptionDetachOutcome> {
    return detachNotificationClickSubscription(this.raw);
  }

  dispose(): Promise<NotificationSubscriptionDisposeOutcome> {
    return disposeNotificationClickSubscription(this.raw);
  }
}
