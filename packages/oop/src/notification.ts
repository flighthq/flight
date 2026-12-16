import type { Notification as NotificationRaw, NotificationCloseOutcome } from '@flighthq/notification/contract';
import { closeNotification } from '@flighthq/notification/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';

export class Notification extends Entity {
  declare readonly raw: NotificationRaw;

  constructor(raw: NotificationRaw) {
    super(raw);
  }

  static override from(raw: NotificationRaw): Notification {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new Notification(raw);
    if (wrapper instanceof Notification) return wrapper;
    throw new TypeError('Cannot create Notification: the entity already has a different wrapper');
  }

  get id(): string {
    return this.raw.id;
  }

  get tag(): string {
    return this.raw.tag;
  }

  get title(): string {
    return this.raw.title;
  }

  close(): Promise<NotificationCloseOutcome> {
    return closeNotification(this.raw);
  }
}
