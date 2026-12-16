import type {
  HostNotificationActionCapability,
  Notification as NotificationRaw,
  NotificationActionSubscription as NotificationActionSubscriptionRaw,
  NotificationSubscriptionAttachOutcome,
  NotificationSubscriptionDetachOutcome,
  NotificationSubscriptionDisposeOutcome,
} from '@flighthq/notification/contract';
import {
  attachNotificationActionSubscription,
  createNotificationActionSubscription,
  detachNotificationActionSubscription,
  disposeNotificationActionSubscription,
} from '@flighthq/notification/contract';
import type { Signal } from '@flighthq/signals/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';

export class NotificationActionSubscription extends Entity {
  declare readonly raw: NotificationActionSubscriptionRaw;

  constructor(raw: NotificationActionSubscriptionRaw = createNotificationActionSubscription()) {
    super(raw);
  }

  static create(): NotificationActionSubscription {
    return new NotificationActionSubscription(createNotificationActionSubscription());
  }

  static override from(raw: NotificationActionSubscriptionRaw): NotificationActionSubscription {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new NotificationActionSubscription(raw);
    if (wrapper instanceof NotificationActionSubscription) return wrapper;
    throw new TypeError('Cannot create NotificationActionSubscription: the entity already has a different wrapper');
  }

  get onNotificationAction(): Signal<readonly [notification: Readonly<NotificationRaw>, actionId: string]> {
    return this.raw.onNotificationAction;
  }

  attach(
    hostNotificationAction: Readonly<HostNotificationActionCapability>,
  ): Promise<NotificationSubscriptionAttachOutcome> {
    return attachNotificationActionSubscription(hostNotificationAction, this.raw);
  }

  detach(): Promise<NotificationSubscriptionDetachOutcome> {
    return detachNotificationActionSubscription(this.raw);
  }

  dispose(): Promise<NotificationSubscriptionDisposeOutcome> {
    return disposeNotificationActionSubscription(this.raw);
  }
}
