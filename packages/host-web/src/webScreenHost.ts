import type {
  HostScreenCapabilities,
  HostScreenChangeCapability,
  HostScreenDetailsCapability,
  HostScreenPermissionChangeCapability,
  HostScreenQueryCapability,
} from '@flighthq/screen/contract';

import {
  webHostScreenChange,
  webHostScreenDetails,
  webHostScreenPermissionChange,
  webHostScreenQuery,
} from './webScreen.ts';

export const webHostScreen: {
  change: HostScreenChangeCapability;
  details: HostScreenDetailsCapability;
  permissionChange: HostScreenPermissionChangeCapability;
  query: HostScreenQueryCapability;
} = {
  change: webHostScreenChange,
  details: webHostScreenDetails,
  permissionChange: webHostScreenPermissionChange,
  query: webHostScreenQuery,
} satisfies HostScreenCapabilities;
