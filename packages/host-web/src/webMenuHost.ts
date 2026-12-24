import type {
  HostMenuCapabilities,
  HostMenuHighlightCapability,
  HostMenuPopupCapability,
} from '@flighthq/menu/contract';

import { webHostMenuHighlight, webHostMenuPopup } from './webMenu.ts';

export const webHostMenu: {
  highlight: HostMenuHighlightCapability;
  popup: HostMenuPopupCapability;
} = {
  highlight: webHostMenuHighlight,
  popup: webHostMenuPopup,
} satisfies HostMenuCapabilities;
