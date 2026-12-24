import type { HostNotificationCapabilities } from '@flighthq/host/contract';
import type { HostNotificationPermissionCapability } from '@flighthq/notification/contract';

import { webHostNotificationPermission } from './webPermissions.ts';

export const webHostNotification: {
  permission: HostNotificationPermissionCapability;
} = {
  permission: webHostNotificationPermission,
} satisfies HostNotificationCapabilities;
