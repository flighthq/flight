import type { HostFileSystemCapability } from '@flighthq/filesystem/contract';
import type { HostFileSystemCapabilities } from '@flighthq/host/contract';

import { webHostFileSystem } from './webFilesystem.ts';

export const webHostFileSystemGroup: {
  access: HostFileSystemCapability;
} = {
  access: webHostFileSystem,
} satisfies HostFileSystemCapabilities;
