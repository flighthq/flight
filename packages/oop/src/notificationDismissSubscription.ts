import type {
  HostNotificationDismissCapability,
  Notification as NotificationRaw,
  NotificationDismissSubscription as NotificationDismissSubscriptionRaw,
  NotificationSubscriptionAttachOutcome,
  NotificationSubscriptionDetachOutcome,
  NotificationSubscriptionDisposeOutcome,
} from '@flighthq/notification/contract';
import {
  attachNotificationDismissSubscription,
  createNotificationDismissSubscription,
  detachNotificationDismissSubscription,
  disposeNotificationDismissSubscription,
} from '@flighthq/notification/contract';
import type { Signal } from '@flighthq/signals/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';

export class NotificationDismissSubscription extends Entity {
  declare readonly raw: NotificationDismissSubscriptionRaw;

  constructor(raw: NotificationDismissSubscriptionRaw = createNotificationDismissSubscription()) {
    super(raw);
  }

  static create(): NotificationDismissSubscription {
    return new NotificationDismissSubscription(createNotificationDismissSubscription());
  }

  static override from(raw: NotificationDismissSubscriptionRaw): NotificationDismissSubscription {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new NotificationDismissSubscription(raw);
    if (wrapper instanceof NotificationDismissSubscription) return wrapper;
    throw new TypeError('Cannot create NotificationDismissSubscription: the entity already has a different wrapper');
  }

  get onNotificationDismiss(): Signal<Readonly<NotificationRaw>> {
    return this.raw.onNotificationDismiss;
  }

  attach(
    hostNotificationDismiss: Readonly<HostNotificationDismissCapability>,
  ): Promise<NotificationSubscriptionAttachOutcome> {
    return attachNotificationDismissSubscription(hostNotificationDismiss, this.raw);
  }

  detach(): Promise<NotificationSubscriptionDetachOutcome> {
    return detachNotificationDismissSubscription(this.raw);
  }

  dispose(): Promise<NotificationSubscriptionDisposeOutcome> {
    return disposeNotificationDismissSubscription(this.raw);
  }
}
