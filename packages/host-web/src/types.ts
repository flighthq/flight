import type { HostAppCapabilities, HostFullscreenCapabilities, HostWindowCapabilities } from '@flighthq/app/contract';
import type { HostClipboardCapabilities } from '@flighthq/clipboard/contract';
import type { HostDeviceCapabilities } from '@flighthq/device/contract';
import type { HostHapticsCapabilities } from '@flighthq/haptics/contract';
import type {
  HostAccessibilityCapabilities,
  HostBitmapCapabilities,
  HostConnectivityCapabilities,
  HostDialogCapabilities,
  HostFileSystemCapabilities,
  HostFontCapabilities,
  HostGeolocationCapabilities,
  HostGlyphCapabilities,
  HostImageCapabilities,
  HostNotificationCapabilities,
  HostPermissionsCapabilities,
  HostProtocolCapabilities,
  HostShareCapabilities,
  HostSoftKeyboardCapabilities,
} from '@flighthq/host/contract';
import type { InputIngressSource } from '@flighthq/host/contract';
import type { HostInputCapabilities } from '@flighthq/input/contract';
import type { HostLifecycleCapabilities } from '@flighthq/lifecycle/contract';
import type { HostAudioCapabilities } from '@flighthq/media/contract';
import type { HostMediaSessionCapabilities } from '@flighthq/mediasession/contract';
import type { HostMenuCapabilities } from '@flighthq/menu/contract';
import type { HostNetCapabilities } from '@flighthq/net/contract';
import type { HostPlatformCapabilities } from '@flighthq/platform/contract';
import type { HostPowerCapabilities } from '@flighthq/power/contract';
import type { HostPreferencesCapabilities } from '@flighthq/preferences/contract';
import type { HostGlCapabilities } from '@flighthq/render-gl/contract';
import type { HostScreenCapabilities } from '@flighthq/screen/contract';
import type { HostSensorsCapabilities } from '@flighthq/sensors/contract';
import type { HostShellCapabilities } from '@flighthq/shell/contract';
import type { HostSocketCapabilities } from '@flighthq/socket/contract';
import type { HostStatusBarCapabilities } from '@flighthq/statusbar/contract';
import type { HostCanvasCapabilities, HostSurfaceCapabilities } from '@flighthq/surface/contract';
import type { HostVideoCapabilities } from '@flighthq/video/contract';

import type { WebHostGroups } from './webHostGroups.ts';

export type WebHost = Omit<
  WebHostGroups,
  | 'accessibility'
  | 'app'
  | 'audio'
  | 'bitmap'
  | 'clipboard'
  | 'canvas'
  | 'connectivity'
  | 'device'
  | 'dialog'
  | 'fileSystem'
  | 'font'
  | 'fullscreen'
  | 'geolocation'
  | 'gl'
  | 'glyph'
  | 'haptics'
  | 'image'
  | 'input'
  | 'lifecycle'
  | 'mediaSession'
  | 'menu'
  | 'net'
  | 'notification'
  | 'permissions'
  | 'platform'
  | 'power'
  | 'preferences'
  | 'protocol'
  | 'screen'
  | 'sensors'
  | 'share'
  | 'shell'
  | 'socket'
  | 'softKeyboard'
  | 'statusBar'
  | 'surface'
  | 'video'
  | 'window'
> & {
  readonly accessibility: Required<Pick<HostAccessibilityCapabilities, 'tree'>>;
  readonly app: Required<
    Pick<HostAppCapabilities, 'badge' | 'exit' | 'focus' | 'locale' | 'loop' | 'name' | 'quit' | 'ready' | 'relaunch'>
  >;
  readonly audio: Required<Pick<HostAudioCapabilities, 'codec' | 'device' | 'mixer'>>;
  readonly bitmap: Required<Pick<HostBitmapCapabilities, 'encode' | 'readback'>>;
  readonly canvas: Required<Pick<HostCanvasCapabilities, 'context'>>;
  readonly clipboard: Required<Pick<HostClipboardCapabilities, 'change' | 'formats' | 'image' | 'text'>>;
  readonly connectivity: Required<Pick<HostConnectivityCapabilities, 'change' | 'reachability' | 'status'>>;
  readonly device: Required<Pick<HostDeviceCapabilities, 'info'>>;
  readonly dialog: Required<
    Pick<
      HostDialogCapabilities,
      'directoryOpen' | 'fileOpen' | 'fileSave' | 'imageOpen' | 'message' | 'photoCapture' | 'prompt' | 'videoCapture'
    >
  >;
  readonly fileSystem: Required<Pick<HostFileSystemCapabilities, 'access'>>;
  readonly font: Required<Pick<HostFontCapabilities, 'loader'>>;
  readonly fullscreen: Required<Pick<HostFullscreenCapabilities, 'element'>>;
  readonly geolocation: Required<Pick<HostGeolocationCapabilities, 'position'>>;
  readonly gl: Required<Pick<HostGlCapabilities, 'context'>>;
  readonly glyph: Required<Pick<HostGlyphCapabilities, 'rasterizer'>>;
  readonly haptics: Required<Pick<HostHapticsCapabilities, 'engine'>>;
  readonly image: Required<Pick<HostImageCapabilities, 'loader'>>;
  readonly input: Required<Pick<HostInputCapabilities, 'dropFile' | 'focus' | 'ingress' | 'pointerLock' | 'target'>>;
  readonly lifecycle: Required<Pick<HostLifecycleCapabilities, 'state'>>;
  readonly mediaSession: Required<Pick<HostMediaSessionCapabilities, 'action' | 'control'>>;
  readonly menu: Required<Pick<HostMenuCapabilities, 'highlight' | 'popup'>>;
  readonly net: Required<Pick<HostNetCapabilities, 'http'>>;
  readonly notification: Required<Pick<HostNotificationCapabilities, 'permission'>>;
  readonly permissions: Required<Pick<HostPermissionsCapabilities, 'query'>>;
  readonly platform: Required<Pick<HostPlatformCapabilities, 'info'>>;
  readonly power: Required<Pick<HostPowerCapabilities, 'change' | 'keepAwake' | 'status' | 'suspension'>>;
  readonly preferences: Required<
    Pick<HostPreferencesCapabilities, 'change' | 'local' | 'persistenceQuery' | 'persistenceRequest'>
  >;
  readonly protocol: Required<Pick<HostProtocolCapabilities, 'launch' | 'registration'>>;
  readonly screen: Required<Pick<HostScreenCapabilities, 'change' | 'details' | 'permissionChange' | 'query'>>;
  readonly sensors: Required<Pick<HostSensorsCapabilities, 'query'>>;
  readonly share: Required<Pick<HostShareCapabilities, 'content' | 'files'>>;
  readonly shell: Required<Pick<HostShellCapabilities, 'external'>>;
  readonly socket: Required<Pick<HostSocketCapabilities, 'connection'>>;
  readonly softKeyboard: Required<Pick<HostSoftKeyboardCapabilities, 'change' | 'info' | 'visibility'>>;
  readonly statusBar: Required<Pick<HostStatusBarCapabilities, 'color'>>;
  readonly surface: Required<Pick<HostSurfaceCapabilities, 'display' | 'resize'>>;
  readonly video: Required<Pick<HostVideoCapabilities, 'playback'>>;
  readonly window: Required<
    Pick<HostWindowCapabilities, 'appearance' | 'attach' | 'focus' | 'fullscreen' | 'geometry' | 'lifecycle'>
  >;
};

/**
 * A Web input source: the event target, plus the ratio a canvas target's backing store was sized with
 * (backing pixels per logical unit). Pointer positions delivered for an element target are local to its
 * content box; for a canvas they are in the canvas's logical units, the backing-store pixel under the
 * pointer divided by `pixelRatio`.
 */
export interface WebInputIngressSource extends InputIngressSource {
  readonly pixelRatio: number;
}
