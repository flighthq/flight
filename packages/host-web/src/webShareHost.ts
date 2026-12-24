import type { HostShareCapabilities } from '@flighthq/host/contract';
import type { HostShareContentCapability, HostShareFilesCapability } from '@flighthq/share/contract';

import { webHostShareContent, webHostShareFiles } from './webShare.ts';

export const webHostShare: {
  content: HostShareContentCapability;
  files: HostShareFilesCapability;
} = {
  content: webHostShareContent,
  files: webHostShareFiles,
} satisfies HostShareCapabilities;
