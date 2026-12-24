import type { HostShellCapabilities, HostShellExternalCapability } from '@flighthq/shell/contract';

import { webHostShellExternal } from './webShell.ts';

export const webHostShell: {
  external: HostShellExternalCapability;
} = {
  external: webHostShellExternal,
} satisfies HostShellCapabilities;
