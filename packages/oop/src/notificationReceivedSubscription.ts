import type {
  HostNotificationReceivedCapability,
  Notification as NotificationRaw,
  NotificationReceivedSubscription as NotificationReceivedSubscriptionRaw,
  NotificationSubscriptionAttachOutcome,
  NotificationSubscriptionDetachOutcome,
  NotificationSubscriptionDisposeOutcome,
} from '@flighthq/notification/contract';
import {
  attachNotificationReceivedSubscription,
  createNotificationReceivedSubscription,
  detachNotificationReceivedSubscription,
  disposeNotificationReceivedSubscription,
} from '@flighthq/notification/contract';
import type { Signal } from '@flighthq/signals/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';

export class NotificationReceivedSubscription extends Entity {
  declare readonly raw: NotificationReceivedSubscriptionRaw;

  constructor(raw: NotificationReceivedSubscriptionRaw = createNotificationReceivedSubscription()) {
    super(raw);
  }

  static create(): NotificationReceivedSubscription {
    return new NotificationReceivedSubscription(createNotificationReceivedSubscription());
  }

  static override from(raw: NotificationReceivedSubscriptionRaw): NotificationReceivedSubscription {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new NotificationReceivedSubscription(raw);
    if (wrapper instanceof NotificationReceivedSubscription) return wrapper;
    throw new TypeError('Cannot create NotificationReceivedSubscription: the entity already has a different wrapper');
  }

  get onNotificationReceived(): Signal<Readonly<NotificationRaw>> {
    return this.raw.onNotificationReceived;
  }

  attach(
    hostNotificationReceived: Readonly<HostNotificationReceivedCapability>,
  ): Promise<NotificationSubscriptionAttachOutcome> {
    return attachNotificationReceivedSubscription(hostNotificationReceived, this.raw);
  }

  detach(): Promise<NotificationSubscriptionDetachOutcome> {
    return detachNotificationReceivedSubscription(this.raw);
  }

  dispose(): Promise<NotificationSubscriptionDisposeOutcome> {
    return disposeNotificationReceivedSubscription(this.raw);
  }
}
