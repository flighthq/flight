import type {
  NotificationCancelOutcome,
  NotificationRequest,
  NotificationSchedule,
  ScheduledNotification as ScheduledNotificationRaw,
} from '@flighthq/notification/contract';
import { cancelScheduledNotification } from '@flighthq/notification/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';

export class ScheduledNotification extends Entity {
  declare readonly raw: ScheduledNotificationRaw;

  constructor(raw: ScheduledNotificationRaw) {
    super(raw);
  }

  static override from(raw: ScheduledNotificationRaw): ScheduledNotification {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new ScheduledNotification(raw);
    if (wrapper instanceof ScheduledNotification) return wrapper;
    throw new TypeError('Cannot create ScheduledNotification: the entity already has a different wrapper');
  }

  get id(): string {
    return this.raw.id;
  }

  get request(): Readonly<NotificationRequest> {
    return this.raw.request;
  }

  get schedule(): Readonly<NotificationSchedule> {
    return this.raw.schedule;
  }

  cancel(): Promise<NotificationCancelOutcome> {
    return cancelScheduledNotification(this.raw);
  }
}
