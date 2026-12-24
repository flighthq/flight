import type { HostPermissionsCapabilities } from '@flighthq/host/contract';
import type { HostPermissionsCapability } from '@flighthq/permissions/contract';

import { webHostPermissions } from './webPermissions.ts';

export const webHostPermissionsGroup: {
  query: HostPermissionsCapability;
} = {
  query: webHostPermissions,
} satisfies HostPermissionsCapabilities;
