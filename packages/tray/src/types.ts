import type { Entity as EntityBase, EntityRuntime, EntityRuntimeKey } from '@flighthq/entity/contract';
import type { RectangleLike, Vector2Like } from '@flighthq/geometry/contract';
import type { MenuItemTemplate } from '@flighthq/menu/contract';
import type { Signal } from '@flighthq/signals/contract';

type Entity = EntityBase & { [EntityRuntimeKey]: EntityRuntime | undefined };

// Host construction receives this target explicitly. A native host never reads process.platform or
// probes the runtime to decide which Tray slots to claim.
export type DesktopOsProfile = 'linux' | 'macos' | 'windows';

// A path or data URI understood by the native host. Image decoding remains the provider's job; Tray
// deliberately does not acquire an @flighthq/image dependency.
export type TrayIconSource = string;

export interface TrayIconOptions {
  icon?: TrayIconSource;
  iconTemplate?: boolean;
  signal?: AbortSignal;
  title?: string;
  tooltip?: string;
}

export interface TrayBalloonOptions {
  icon?: TrayIconSource;
  iconType?: 'none' | 'info' | 'warning' | 'error';
  largeIcon?: boolean;
  noSound?: boolean;
  respectQuietTime?: boolean;
  text: string;
  title: string;
}

// Stable public identity. Provider-local numeric/string keys stay inside the native adapter's map.
export interface TrayIcon extends EntityBase {
  [EntityRuntimeKey]: EntityRuntime | undefined;
}

export interface TrayInteractionEvent {
  altKey: boolean;
  bounds: Readonly<RectangleLike> | null;
  ctrlKey: boolean;
  metaKey: boolean;
  position: Readonly<Vector2Like> | null;
  shiftKey: boolean;
  type: 'click' | 'doubleClick' | 'rightClick';
}

export interface TrayMenuSelectionEvent {
  id: string;
}

export interface TrayBalloonEvent {
  type: 'click' | 'close' | 'show';
}

export type TrayDropEvent =
  | { readonly files: readonly string[]; readonly type: 'files' }
  | { readonly text: string; readonly type: 'text' };

export type TrayCreateCapabilityResult =
  | { readonly outcome: 'created' }
  | { readonly outcome: 'cancelled' }
  | { readonly error?: unknown; readonly outcome: 'runtime-api-unavailable' }
  | { readonly error?: unknown; readonly outcome: 'invalid-icon' }
  | { readonly error?: unknown; readonly outcome: 'tray-create-failed' };

export type TrayCreateResult<Tray extends TrayIcon = TrayIcon> =
  | (Entity & { readonly outcome: 'created'; readonly tray: Tray })
  | (Entity & Exclude<TrayCreateCapabilityResult, { readonly outcome: 'created' }>);

export interface TrayDestroyFailure {
  readonly error?: unknown;
  readonly step: 'native-resource';
}

export type TrayDestroyCapabilityResult =
  | { readonly outcome: 'destroyed' }
  | { readonly failures: readonly TrayDestroyFailure[]; readonly outcome: 'tray-destroy-failed' };

export type TrayDestroyResult = TrayDestroyCapabilityResult | { readonly outcome: 'already-destroyed' };

export type TrayImageUpdateResult =
  | { readonly outcome: 'updated' }
  | { readonly outcome: 'tray-destroyed' }
  | { readonly error?: unknown; readonly outcome: 'invalid-icon' }
  | { readonly error?: unknown; readonly outcome: 'image-update-failed' };

export type TrayTitleUpdateResult =
  | { readonly outcome: 'updated' }
  | { readonly outcome: 'tray-destroyed' }
  | { readonly error?: unknown; readonly outcome: 'title-update-failed' };

export type TrayTooltipUpdateResult =
  | { readonly outcome: 'updated' }
  | { readonly outcome: 'tray-destroyed' }
  | { readonly error?: unknown; readonly outcome: 'tooltip-update-failed' };

export type TrayTemplateImageUpdateResult =
  | { readonly outcome: 'updated' }
  | { readonly outcome: 'tray-destroyed' }
  | { readonly error?: unknown; readonly outcome: 'template-image-update-failed' };

export type TrayPressedImageUpdateResult =
  | { readonly outcome: 'updated' }
  | { readonly outcome: 'tray-destroyed' }
  | { readonly error?: unknown; readonly outcome: 'invalid-icon' }
  | { readonly error?: unknown; readonly outcome: 'pressed-image-update-failed' };

export type TrayDoubleClickPolicyUpdateResult =
  | { readonly outcome: 'updated' }
  | { readonly outcome: 'tray-destroyed' }
  | { readonly error?: unknown; readonly outcome: 'double-click-policy-update-failed' };

export type TrayMenuUpdateResult =
  | { readonly outcome: 'updated' }
  | { readonly outcome: 'tray-destroyed' }
  | { readonly error?: unknown; readonly outcome: 'menu-build-failed' }
  | { readonly error?: unknown; readonly outcome: 'menu-install-failed' };

export type TrayTitleReadResult =
  | { readonly outcome: 'available'; readonly title: string }
  | { readonly outcome: 'tray-destroyed' }
  | { readonly error?: unknown; readonly outcome: 'title-read-failed' };

export type TrayTooltipReadResult =
  | { readonly outcome: 'available'; readonly tooltip: string }
  | { readonly outcome: 'tray-destroyed' }
  | { readonly error?: unknown; readonly outcome: 'tooltip-read-failed' };

export type TrayBoundsResult =
  | { readonly bounds: Readonly<RectangleLike>; readonly outcome: 'available' }
  | { readonly outcome: 'tray-destroyed' }
  | { readonly error?: unknown; readonly outcome: 'bounds-read-failed' };

export type TrayPopupMenuResult =
  | { readonly outcome: 'shown' }
  | { readonly outcome: 'tray-destroyed' }
  | { readonly outcome: 'menu-not-set' }
  | { readonly error?: unknown; readonly outcome: 'popup-failed' };

export type TrayBalloonDisplayResult =
  | { readonly outcome: 'displayed' }
  | { readonly outcome: 'tray-destroyed' }
  | { readonly error?: unknown; readonly outcome: 'balloon-display-failed' };

export type TrayBalloonRemoveResult =
  | { readonly outcome: 'removed' }
  | { readonly outcome: 'tray-destroyed' }
  | { readonly outcome: 'balloon-not-active' }
  | { readonly error?: unknown; readonly outcome: 'balloon-remove-failed' };

export type TrayReleaseResult =
  | { readonly outcome: 'released' }
  | { readonly outcome: 'already-released' }
  | { readonly error?: unknown; readonly outcome: 'release-failed' };

export interface TrayEventRelease {
  release(): Promise<TrayReleaseResult>;
}

export type TrayEventAttachResult =
  | { readonly outcome: 'attached'; readonly release: TrayEventRelease }
  | { readonly outcome: 'tray-destroyed' }
  | { readonly error?: unknown; readonly outcome: 'subscription-failed' };

export type TrayAnimationStartResult =
  | { readonly outcome: 'started'; readonly release: TrayEventRelease }
  | { readonly outcome: 'empty' }
  | Exclude<TrayImageUpdateResult, { readonly outcome: 'updated' }>;

export type TrayAnimationStopResult = { readonly outcome: 'stopped' } | { readonly outcome: 'already-stopped' };

// Provider contracts. Each shape is independently claimable by Host construction; an unsupported
// operation has no slot and therefore no callable method or runtime `unsupported` outcome.
export interface HostTrayLifecycleCapability {
  create(tray: TrayIcon, options: Readonly<TrayIconOptions>): Promise<TrayCreateCapabilityResult>;
  destroy(tray: TrayIcon): Promise<TrayDestroyCapabilityResult>;
  isDestroyed(tray: TrayIcon): boolean;
  list(): readonly TrayIcon[];
}

export interface HostTrayImageCapability {
  set(tray: TrayIcon, icon: TrayIconSource): Promise<TrayImageUpdateResult>;
}

export interface HostTrayTitleCapability {
  get(tray: TrayIcon): Promise<TrayTitleReadResult>;
  set(tray: TrayIcon, title: string): Promise<TrayTitleUpdateResult>;
}

export interface HostTrayTooltipCapability {
  get(tray: TrayIcon): Promise<TrayTooltipReadResult>;
  set(tray: TrayIcon, tooltip: string): Promise<TrayTooltipUpdateResult>;
}

export interface HostTrayMenuCapability {
  set(tray: TrayIcon, items: readonly MenuItemTemplate[]): Promise<TrayMenuUpdateResult>;
}

export interface HostTrayTemplateImageCapability {
  set(tray: TrayIcon, isTemplate: boolean): Promise<TrayTemplateImageUpdateResult>;
}

export interface HostTrayBoundsCapability {
  get(tray: TrayIcon): Promise<TrayBoundsResult>;
}

export interface HostTrayPopupMenuCapability {
  popup(tray: TrayIcon, position?: Readonly<Vector2Like>): Promise<TrayPopupMenuResult>;
}

export interface HostTrayDoubleClickPolicyCapability {
  setIgnore(tray: TrayIcon, ignore: boolean): Promise<TrayDoubleClickPolicyUpdateResult>;
}

export interface HostTrayPressedImageCapability {
  set(tray: TrayIcon, icon: TrayIconSource): Promise<TrayPressedImageUpdateResult>;
}

export interface HostTrayBalloonCapability {
  display(tray: TrayIcon, options: Readonly<TrayBalloonOptions>): Promise<TrayBalloonDisplayResult>;
  remove(tray: TrayIcon): Promise<TrayBalloonRemoveResult>;
}

export interface HostTrayInteractionEventsCapability {
  getSignal(tray: TrayIcon): Signal<Readonly<TrayInteractionEvent>> | null;
}

export interface HostTrayMenuSelectionEventsCapability {
  getSignal(tray: TrayIcon): Signal<Readonly<TrayMenuSelectionEvent>> | null;
}

export interface HostTrayBalloonEventsCapability {
  getSignal(tray: TrayIcon): Signal<Readonly<TrayBalloonEvent>> | null;
}

export interface HostTrayDropEventsCapability {
  getSignal(tray: TrayIcon): Signal<Readonly<TrayDropEvent>> | null;
}

/** The complete tray capability group. An omitted slot is capability absence. */
export interface HostTrayCapabilities {
  readonly balloon?: HostTrayBalloonCapability;
  readonly balloonEvents?: HostTrayBalloonEventsCapability;
  readonly bounds?: HostTrayBoundsCapability;
  readonly doubleClickPolicy?: HostTrayDoubleClickPolicyCapability;
  readonly dropEvents?: HostTrayDropEventsCapability;
  readonly image?: HostTrayImageCapability;
  readonly interactionEvents?: HostTrayInteractionEventsCapability;
  readonly lifecycle?: HostTrayLifecycleCapability;
  readonly menu?: HostTrayMenuCapability;
  readonly menuSelectionEvents?: HostTrayMenuSelectionEventsCapability;
  readonly popupMenu?: HostTrayPopupMenuCapability;
  readonly pressedImage?: HostTrayPressedImageCapability;
  readonly templateImage?: HostTrayTemplateImageCapability;
  readonly title?: HostTrayTitleCapability;
  readonly tooltip?: HostTrayTooltipCapability;
}
