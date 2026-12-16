import { allocateEntity, stripEntityRuntime } from '@flighthq/entity/contract';
import type { EntityConstruction } from '@flighthq/entity/contract';
import type { RectangleLike, Vector2Like } from '@flighthq/geometry/contract';
import { clearSignal, createSignal, emitSignal } from '@flighthq/signals/contract';

import type {
  HostScreenChangeCapability,
  HostScreenDetailsCapability,
  HostScreenDisplayModeCapability,
  HostScreenPermissionChangeCapability,
  HostScreenQueryCapability,
  ScreenInfo,
  ScreenMode,
  ScreenPermissionChange,
  ScreenPermissionState,
  ScreenSignals,
} from './contract.screen-types.ts';

export function attachScreenPermissionChange(
  hostScreenPermissionChange: Readonly<HostScreenPermissionChangeCapability>,
  permissionChange: ScreenPermissionChange,
): void {
  detachScreenPermissionChange(permissionChange);
  const unsubscribe = hostScreenPermissionChange.subscribe((state) => emitSignal(permissionChange.onChange, state));
  _permissionSubscriptions.set(permissionChange, unsubscribe);
}

export function attachScreenSignals(
  hostScreenChange: Readonly<HostScreenChangeCapability>,
  signals: ScreenSignals,
): void {
  detachScreenSignals(signals);
  const unsubscribe = hostScreenChange.subscribe((event) => {
    if (event.kind === 'ScreenAdded') emitSignal(signals.onScreenAdded, event.screen);
    else if (event.kind === 'ScreenRemoved') emitSignal(signals.onScreenRemoved, event.screen);
    else emitSignal(signals.onScreenMetricsChanged, event);
  });
  _signalSubscriptions.set(signals, unsubscribe);
}

export function createScreenInfo(): ScreenInfo {
  const out = allocateEntity<ScreenInfo>();
  initializeScreenInfo(out);
  return out;
}

export function createScreenMode(): ScreenMode {
  const out = allocateEntity<ScreenMode>();
  initializeScreenMode(out);
  return out;
}

export function createScreenPermissionChange(): ScreenPermissionChange {
  const out = allocateEntity<ScreenPermissionChange>();
  initializeScreenPermissionChange(out);
  return out;
}

export function createScreenSignals(): ScreenSignals {
  const out = allocateEntity<ScreenSignals>();
  initializeScreenSignals(out);
  return out;
}

export function detachScreenPermissionChange(permissionChange: ScreenPermissionChange): void {
  _permissionSubscriptions.get(permissionChange)?.();
  _permissionSubscriptions.delete(permissionChange);
}

export function detachScreenSignals(signals: ScreenSignals): void {
  _signalSubscriptions.get(signals)?.();
  _signalSubscriptions.delete(signals);
}

export function dipToScreenPoint(
  screen: Readonly<ScreenInfo>,
  point: Readonly<Vector2Like>,
  out: { x: number; y: number },
): void {
  out.x = (point.x - screen.x) * screen.scaleFactor;
  out.y = (point.y - screen.y) * screen.scaleFactor;
  return;
}

export function dipToScreenRect(
  screen: Readonly<ScreenInfo>,
  rect: Readonly<RectangleLike>,
  out: { x: number; y: number; width: number; height: number },
): void {
  out.x = (rect.x - screen.x) * screen.scaleFactor;
  out.y = (rect.y - screen.y) * screen.scaleFactor;
  out.width = rect.width * screen.scaleFactor;
  out.height = rect.height * screen.scaleFactor;
  return;
}

export function disposeScreenPermissionChange(permissionChange: ScreenPermissionChange): void {
  detachScreenPermissionChange(permissionChange);
  clearSignal(permissionChange.onChange);
}

export function disposeScreenSignals(signals: ScreenSignals): void {
  detachScreenSignals(signals);
  clearSignal(signals.onScreenAdded);
  clearSignal(signals.onScreenMetricsChanged);
  clearSignal(signals.onScreenRemoved);
}

export function getPrimaryScreen(hostScreenQuery: Readonly<HostScreenQueryCapability>, out: ScreenInfo): void {
  hostScreenQuery.getPrimaryScreen(out);
  return;
}

export function getScreenBounds(
  screen: Readonly<ScreenInfo>,
  out: { x: number; y: number; width: number; height: number },
): void {
  out.x = screen.x;
  out.y = screen.y;
  out.width = screen.width;
  out.height = screen.height;
  return;
}

export function getScreenById(
  hostScreenQuery: Readonly<HostScreenQueryCapability>,
  id: number,
  out: ScreenInfo,
): ScreenInfo | null {
  const screens = _scratchScreens;
  screens.length = 0;
  getScreens(hostScreenQuery, screens);
  const found = screens.find((screen) => screen.id === id);
  if (found === undefined) return null;
  copyScreenInfo(found, out);
  return out;
}

/** Selects by physical pixel distance then Hz. Nonpositive rates ignore refresh. Ties keep list order. */
export function getScreenClosestDisplayMode(
  modes: readonly ScreenMode[],
  width: number,
  height: number,
  refreshRate: number,
): ScreenMode | null {
  if (
    !Number.isFinite(width) ||
    width <= 0 ||
    !Number.isFinite(height) ||
    height <= 0 ||
    !Number.isFinite(refreshRate)
  ) {
    return null;
  }
  let best: ScreenMode | null = null;
  let distance = Infinity;
  let rate = Infinity;
  for (const mode of modes) {
    if (!Number.isFinite(mode.width) || mode.width <= 0 || !Number.isFinite(mode.height) || mode.height <= 0) continue;
    const delta = Math.hypot(mode.width - width, mode.height - height);
    const hz =
      refreshRate <= 0
        ? 0
        : Number.isFinite(mode.refreshRate) && mode.refreshRate > 0
          ? Math.abs(mode.refreshRate - refreshRate)
          : Infinity;
    if (best === null || delta < distance || (delta === distance && hz < rate)) {
      best = mode;
      distance = delta;
      rate = hz;
    }
  }
  if (best === null) return null;
  const out = createScreenMode();
  out.width = best.width;
  out.height = best.height;
  out.refreshRate = best.refreshRate;
  out.colorDepth = best.colorDepth;
  out.pixelFormat = best.pixelFormat;
  return out;
}

export function getScreenContainingRect(
  hostScreenQuery: Readonly<HostScreenQueryCapability>,
  rect: Readonly<RectangleLike>,
  out: ScreenInfo,
): void {
  const screens = _scratchScreens;
  screens.length = 0;
  getScreens(hostScreenQuery, screens);
  if (screens.length === 0) {
    fillDefaultScreenInfo(out);
    return;
  }
  let best = screens[0];
  let bestOverlap = -1;
  for (const screen of screens) {
    const overlapX = Math.max(0, Math.min(rect.x + rect.width, screen.x + screen.width) - Math.max(rect.x, screen.x));
    const overlapY = Math.max(0, Math.min(rect.y + rect.height, screen.y + screen.height) - Math.max(rect.y, screen.y));
    const overlap = overlapX * overlapY;
    if (overlap > bestOverlap) {
      best = screen;
      bestOverlap = overlap;
    }
  }
  if (bestOverlap <= 0) {
    getScreenNearestPoint(hostScreenQuery, rectCenter(rect), out);
    return;
  }
  copyScreenInfo(best, out);
  return;
}

export function getScreenCurrentMode(screen: Readonly<ScreenInfo>, out: ScreenMode): void {
  out.width = screen.width;
  out.height = screen.height;
  out.refreshRate = screen.refreshRate;
  out.colorDepth = screen.colorDepth;
  out.pixelFormat = '';
  return;
}

export function getScreenCursorPosition(
  hostScreenQuery: Readonly<HostScreenQueryCapability>,
  out: { x: number; y: number },
): void {
  hostScreenQuery.getCursorPosition(out);
  return;
}

export function getScreenCursorScreen(hostScreenQuery: Readonly<HostScreenQueryCapability>, out: ScreenInfo): void {
  getScreenCursorPosition(hostScreenQuery, _scratchPoint);
  getScreenNearestPoint(hostScreenQuery, _scratchPoint, out);
  return;
}

export function getScreenDetailPermission(
  hostScreenDetails: Readonly<HostScreenDetailsCapability>,
): Promise<ScreenPermissionState> {
  return hostScreenDetails.queryPermission();
}

// The display modes screenId can be switched to, largest first: by pixel area, then refresh rate,
// color depth and width, all descending, then pixel format in ascending order, so every host lists the
// same modes in the same order. Returns whether the screen reported any mode.
export function getScreenDisplayModes(
  hostScreenDisplayMode: Readonly<HostScreenDisplayModeCapability>,
  screenId: number,
  out: ScreenMode[],
): boolean {
  out.length = 0;
  hostScreenDisplayMode.getDisplayModes(screenId, out);
  out.sort(
    (a, b) =>
      b.width * b.height - a.width * a.height ||
      b.refreshRate - a.refreshRate ||
      b.colorDepth - a.colorDepth ||
      b.width - a.width ||
      (a.pixelFormat < b.pixelFormat ? -1 : a.pixelFormat > b.pixelFormat ? 1 : 0),
  );
  return out.length > 0;
}

export function getScreenNearestPoint(
  hostScreenQuery: Readonly<HostScreenQueryCapability>,
  point: Readonly<Vector2Like>,
  out: ScreenInfo,
): void {
  const screens = _scratchScreens;
  screens.length = 0;
  getScreens(hostScreenQuery, screens);
  if (screens.length === 0) {
    fillDefaultScreenInfo(out);
    return;
  }
  for (const screen of screens) {
    if (
      point.x >= screen.x &&
      point.x < screen.x + screen.width &&
      point.y >= screen.y &&
      point.y < screen.y + screen.height
    ) {
      copyScreenInfo(screen, out);
      return;
    }
  }
  let best = screens[0];
  let bestDistance = Infinity;
  for (const screen of screens) {
    const dx = point.x - (screen.x + screen.width / 2);
    const dy = point.y - (screen.y + screen.height / 2);
    const distance = dx * dx + dy * dy;
    if (distance < bestDistance) {
      best = screen;
      bestDistance = distance;
    }
  }
  copyScreenInfo(best, out);
  return;
}

export function getScreenNearestRect(
  hostScreenQuery: Readonly<HostScreenQueryCapability>,
  rect: Readonly<RectangleLike>,
  out: ScreenInfo,
): void {
  const screens = _scratchScreens;
  screens.length = 0;
  getScreens(hostScreenQuery, screens);
  const containing = screens.find(
    (screen) =>
      rect.x >= screen.x &&
      rect.y >= screen.y &&
      rect.x + rect.width <= screen.x + screen.width &&
      rect.y + rect.height <= screen.y + screen.height,
  );
  if (containing !== undefined) {
    copyScreenInfo(containing, out);
    return;
  }
  getScreenNearestPoint(hostScreenQuery, rectCenter(rect), out);
  return;
}

export function getScreens(hostScreenQuery: Readonly<HostScreenQueryCapability>, out: ScreenInfo[]): void {
  hostScreenQuery.getScreens(out);
  return;
}

export function getScreenWorkArea(
  screen: Readonly<ScreenInfo>,
  out: { x: number; y: number; width: number; height: number },
): void {
  out.x = screen.x;
  out.y = screen.y;
  out.width = screen.workWidth;
  out.height = screen.workHeight;
  return;
}

export function initializeScreenInfo(out: EntityConstruction<ScreenInfo>): void {
  out.id = 0;
  out.x = 0;
  out.y = 0;
  out.width = 0;
  out.height = 0;
  out.workWidth = 0;
  out.workHeight = 0;
  out.scaleFactor = 1;
  out.isPrimary = false;
  out.rotation = -1;
  out.orientation = 'Landscape';
  out.refreshRate = -1;
  out.colorDepth = -1;
  out.pixelDepth = -1;
  out.physicalWidth = -1;
  out.physicalHeight = -1;
  out.isHdr = false;
  out.colorSpace = 'srgb';
  out.maxLuminance = -1;
  out.depthPerComponent = -1;
  out.dpi = -1;
  out.label = '';
  out.internal = false;
  out.touchSupport = 'unknown';
  out.monochrome = false;
}

export function initializeScreenMode(out: EntityConstruction<ScreenMode>): void {
  out.width = 0;
  out.height = 0;
  out.refreshRate = -1;
  out.colorDepth = -1;
  out.pixelFormat = '';
}

export function initializeScreenPermissionChange(out: EntityConstruction<ScreenPermissionChange>): void {
  out.onChange = createSignal();
}

export function initializeScreenSignals(out: EntityConstruction<ScreenSignals>): void {
  out.onScreenAdded = createSignal();
  out.onScreenMetricsChanged = createSignal();
  out.onScreenRemoved = createSignal();
}

export function requestScreenDetails(hostScreenDetails: Readonly<HostScreenDetailsCapability>): Promise<boolean> {
  return hostScreenDetails.request();
}

export function screenToDipPoint(
  screen: Readonly<ScreenInfo>,
  point: Readonly<Vector2Like>,
  out: { x: number; y: number },
): void {
  out.x = point.x / screen.scaleFactor + screen.x;
  out.y = point.y / screen.scaleFactor + screen.y;
  return;
}

export function screenToDipRect(
  screen: Readonly<ScreenInfo>,
  rect: Readonly<RectangleLike>,
  out: { x: number; y: number; width: number; height: number },
): void {
  out.x = rect.x / screen.scaleFactor + screen.x;
  out.y = rect.y / screen.scaleFactor + screen.y;
  out.width = rect.width / screen.scaleFactor;
  out.height = rect.height / screen.scaleFactor;
  return;
}

const _permissionSubscriptions = new WeakMap<ScreenPermissionChange, () => void>();
const _signalSubscriptions = new WeakMap<ScreenSignals, () => void>();
const _scratchPoint = { x: 0, y: 0 };
const _scratchScreens: ScreenInfo[] = [];

function copyScreenInfo(src: Readonly<ScreenInfo>, dst: ScreenInfo): void {
  Object.assign(dst, stripEntityRuntime(src));
}

function fillDefaultScreenInfo(out: ScreenInfo): void {
  copyScreenInfo(createScreenInfo(), out);
}

function rectCenter(rect: Readonly<RectangleLike>): Vector2Like {
  return { x: rect.x + rect.width / 2, y: rect.y + rect.height / 2 };
}
