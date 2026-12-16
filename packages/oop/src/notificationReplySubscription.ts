import type {
  HostNotificationReplyCapability,
  Notification as NotificationRaw,
  NotificationReplySubscription as NotificationReplySubscriptionRaw,
  NotificationSubscriptionAttachOutcome,
  NotificationSubscriptionDetachOutcome,
  NotificationSubscriptionDisposeOutcome,
} from '@flighthq/notification/contract';
import {
  attachNotificationReplySubscription,
  createNotificationReplySubscription,
  detachNotificationReplySubscription,
  disposeNotificationReplySubscription,
} from '@flighthq/notification/contract';
import type { Signal } from '@flighthq/signals/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';

export class NotificationReplySubscription extends Entity {
  declare readonly raw: NotificationReplySubscriptionRaw;

  constructor(raw: NotificationReplySubscriptionRaw = createNotificationReplySubscription()) {
    super(raw);
  }

  static create(): NotificationReplySubscription {
    return new NotificationReplySubscription(createNotificationReplySubscription());
  }

  static override from(raw: NotificationReplySubscriptionRaw): NotificationReplySubscription {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new NotificationReplySubscription(raw);
    if (wrapper instanceof NotificationReplySubscription) return wrapper;
    throw new TypeError('Cannot create NotificationReplySubscription: the entity already has a different wrapper');
  }

  get onNotificationReply(): Signal<
    readonly [notification: Readonly<NotificationRaw>, actionId: string, text: string]
  > {
    return this.raw.onNotificationReply;
  }

  attach(
    hostNotificationReply: Readonly<HostNotificationReplyCapability>,
  ): Promise<NotificationSubscriptionAttachOutcome> {
    return attachNotificationReplySubscription(hostNotificationReply, this.raw);
  }

  detach(): Promise<NotificationSubscriptionDetachOutcome> {
    return detachNotificationReplySubscription(this.raw);
  }

  dispose(): Promise<NotificationSubscriptionDisposeOutcome> {
    return disposeNotificationReplySubscription(this.raw);
  }
}
