import { allocateEntity } from '@flighthq/entity/contract';
import type { EntityConstruction } from '@flighthq/entity/contract';
import type { Matrix } from '@flighthq/geometry/contract';
import type {
  HostInputDropFileCapability,
  HostInputFocusCapability,
  HostInputPointerLockCapability,
  HostInputTargetCapability,
  InputPointerLockExitOutcome,
  InputPointerLockRequestOutcome,
  InputTargetHandleRaw as InputTargetHandle,
} from '@flighthq/input/contract';
import type { HostScreenChangeCapability, ScreenMode } from '@flighthq/screen/contract';
import { createSignal, emitSignal } from '@flighthq/signals/contract';

import type {
  AppWindow,
  FullscreenTargetHandle,
  HostElementFullscreenCapability,
  HostWindowAppearanceCapability,
  HostWindowAttachCapability,
  HostWindowAttentionCapability,
  HostWindowContentProtectionCapability,
  HostWindowFocusCapability,
  HostWindowFullscreenCapability,
  HostWindowGeometryCapability,
  HostWindowHierarchyCapability,
  HostWindowLifecycleCapability,
  HostWindowProgressCapability,
  HostWindowShadowCapability,
  HostWindowShellCapability,
  HostWindowSizeConstraintsCapability,
  HostWindowStateCapability,
  HostWindowVisibilityCapability,
  HostWindowZOrderCapability,
  NativeWindowHandle,
  WindowAttachmentOwnership,
  WindowBounds,
  WindowFocusData,
  WindowOptions,
  WindowResizeData,
  WindowResizeTargetHandle,
  WindowScaleData,
} from './types/contract.ts';

const kClose = Symbol();
const kDropFile = Symbol();
const kExpose = Symbol();
const kFocus = Symbol();
const kFullscreen = Symbol();
const kMove = Symbol();
const kOrientation = Symbol();
const kRenderContext = Symbol();
const kRenderState = Symbol();
const kResize = Symbol();
const kState = Symbol();
const kVisibility = Symbol();

// Attaches an existing native window without requiring an AppLoop. A false result leaves the
// window's current lifecycle unchanged; success pins its eventual close to this exact lifecycle
// capability, so a later closeWindow reaches the host that adopted the handle.
// Window observer slots for the owners that bind host capabilities to a window from outside this package:
// render-gl's render-context ingress and surface's render-state sizing. Attaching releases the slot's
// previous observer first, so a window holds at most one of each; the release callback runs on detach.
export function attachAppWindowRenderContextObserver(win: AppWindow, release: () => void): void {
  const observers = getAppWindowObservers(win);
  observers.get(kRenderContext)?.();
  observers.set(kRenderContext, release);
}

export function attachAppWindowRenderStateObserver(win: AppWindow, release: () => void): void {
  const observers = getAppWindowObservers(win);
  observers.get(kRenderState)?.();
  observers.set(kRenderState, release);
}

export function attachWindow(
  hostWindowAttach: Readonly<HostWindowAttachCapability>,
  hostWindowLifecycle: Readonly<HostWindowLifecycleCapability>,
  win: AppWindow,
  handle: NativeWindowHandle,
  ownership: WindowAttachmentOwnership,
): boolean {
  const attached = hostWindowAttach.attach(win, handle, ownership);
  if (attached) {
    _windowBackends.set(win, hostWindowLifecycle);
    _terminalWindows.delete(win);
  }
  return attached;
}

// Wires the host's close-request and terminal-close sources to the window's signals. A vetoed
// request is reported back to the host so it can keep the native window alive. Idempotent.
export function attachWindowClose(
  hostWindowLifecycle: Readonly<
    HostWindowLifecycleCapability & Required<Pick<HostWindowLifecycleCapability, 'subscribeClose'>>
  >,
  win: AppWindow,
): void {
  const observers = getAppWindowObservers(win);
  observers.get(kClose)?.();
  observers.set(
    kClose,
    hostWindowLifecycle.subscribeClose(
      () => {
        emitSignal(win.onCloseRequest, undefined);
        return win.onCloseRequest.data?.cancelled === true;
      },
      () => notifyWindowClosed(win),
    ),
  );
}

export function attachWindowDropFile(
  hostInputDropFile: Readonly<HostInputDropFileCapability>,
  win: AppWindow,
  target: InputTargetHandle,
): void {
  const observers = getAppWindowObservers(win);
  observers.get(kDropFile)?.();
  observers.set(
    kDropFile,
    hostInputDropFile.subscribe(target, (path) => emitSignal(win.onDropFile, path)),
  );
}

export function attachWindowExpose(
  hostWindowVisibility: Readonly<
    HostWindowVisibilityCapability & Required<Pick<HostWindowVisibilityCapability, 'subscribeExpose'>>
  >,
  win: AppWindow,
): void {
  const observers = getAppWindowObservers(win);
  observers.get(kExpose)?.();
  observers.set(
    kExpose,
    hostWindowVisibility.subscribeExpose(() => emitSignal(win.onExpose, undefined)),
  );
}

export function attachWindowFocus(
  hostInputFocus: Readonly<HostInputFocusCapability>,
  win: AppWindow,
  target: InputTargetHandle,
): void {
  const observers = getAppWindowObservers(win);
  observers.get(kFocus)?.();
  observers.set(
    kFocus,
    hostInputFocus.subscribe(
      target,
      () => dispatchWindowFocus(win, { focused: true }),
      () => dispatchWindowFocus(win, { focused: false }),
    ),
  );
}

export function attachWindowFullscreen(
  hostFullscreen: Readonly<Required<Pick<HostElementFullscreenCapability, 'subscribe'>>>,
  win: AppWindow,
): void {
  const observers = getAppWindowObservers(win);
  observers.get(kFullscreen)?.();
  const handler = (fullscreen: boolean): void => {
    win.fullscreen = fullscreen;
    emitSignal(win.onFullscreenChanged, undefined);
  };
  observers.set(kFullscreen, hostFullscreen.subscribe(handler));
}

// Wires host-originated window movement to the entity and its onMove signal.
export function attachWindowMove(
  hostWindowGeometry: Readonly<
    HostWindowGeometryCapability & Required<Pick<HostWindowGeometryCapability, 'subscribeMove'>>
  >,
  win: AppWindow,
): void {
  const observers = getAppWindowObservers(win);
  observers.get(kMove)?.();
  observers.set(
    kMove,
    hostWindowGeometry.subscribeMove((x, y) => {
      if (win.x !== x || win.y !== y) {
        win.x = x;
        win.y = y;
        emitSignal(win.onMove, undefined);
      }
    }),
  );
}

// Orientation is a property of the display, not the window, so this consumes the screen change
// capability and forwards only the orientation metric of a change event
// (see host-composition-model.md §6).
export function attachWindowOrientation(hostScreenChange: Readonly<HostScreenChangeCapability>, win: AppWindow): void {
  const observers = getAppWindowObservers(win);
  observers.get(kOrientation)?.();
  observers.set(
    kOrientation,
    hostScreenChange.subscribe((event) => {
      if (event.changedMetrics?.orientation === true) emitSignal(win.onOrientationChanged, undefined);
    }),
  );
}

export function attachWindowResize(
  hostWindowGeometry: Readonly<
    HostWindowGeometryCapability & Required<Pick<HostWindowGeometryCapability, 'subscribeResize'>>
  >,
  win: AppWindow,
  target: WindowResizeTargetHandle,
): void {
  const observers = getAppWindowObservers(win);
  observers.get(kResize)?.();
  observers.set(
    kResize,
    hostWindowGeometry.subscribeResize(target, (width, height, devicePixelRatio) => {
      dispatchWindowMetrics(win, { width, height }, { devicePixelRatio });
    }),
  );
}

// Mirrors host minimize/maximize state onto win.minimized / win.maximized, emitting onMinimize when the
// window becomes minimized, onMaximize when it becomes maximized and onRestore when it returns to
// neither. A report that changes nothing emits nothing, so an app command and its host echo emit once.
export function attachWindowState(
  hostWindowState: Readonly<HostWindowStateCapability & Required<Pick<HostWindowStateCapability, 'subscribeState'>>>,
  win: AppWindow,
): void {
  const observers = getAppWindowObservers(win);
  observers.get(kState)?.();
  observers.set(
    kState,
    hostWindowState.subscribeState((minimized, maximized) => {
      const wasMinimized = win.minimized;
      const wasMaximized = win.maximized;
      win.minimized = minimized;
      win.maximized = maximized;
      if (minimized && !wasMinimized) emitSignal(win.onMinimize, undefined);
      if (maximized && !wasMaximized) emitSignal(win.onMaximize, undefined);
      if (!minimized && !maximized && (wasMinimized || wasMaximized)) emitSignal(win.onRestore, undefined);
    }),
  );
}

export function attachWindowVisibility(
  hostWindowVisibility: Readonly<
    HostWindowVisibilityCapability & Required<Pick<HostWindowVisibilityCapability, 'subscribeVisibility'>>
  >,
  win: AppWindow,
): void {
  const observers = getAppWindowObservers(win);
  observers.get(kVisibility)?.();
  observers.set(
    kVisibility,
    hostWindowVisibility.subscribeVisibility((visible) => {
      emitSignal(visible ? win.onActivate : win.onDeactivate, undefined);
    }),
  );
}

// Centers the window on its current display through the supplied geometry capability.
export function centerWindow(
  hostWindowGeometry: Readonly<HostWindowGeometryCapability & Required<Pick<HostWindowGeometryCapability, 'center'>>>,
  win: AppWindow,
): void {
  hostWindowGeometry.center(win);
}

function dispatchWindowMetrics(
  win: AppWindow,
  resize: Readonly<WindowResizeData> | undefined,
  scale: Readonly<WindowScaleData> | undefined,
): void {
  if (resize !== undefined) {
    win.width = resize.width;
    win.height = resize.height;
  }
  if (scale !== undefined) win.devicePixelRatio = scale.devicePixelRatio;
  emitSignal(win.onResize, undefined);
}

// Closes the window. First emits onCloseRequest; if a listener vetoes (cancelSignal), the close is
// aborted and this returns false. Otherwise the pinned lifecycle capability closes the window, onClose
// fires, and it returns true.
export function closeWindow(hostWindowLifecycle: Readonly<HostWindowLifecycleCapability>, win: AppWindow): boolean {
  if (_terminalWindows.has(win)) return true;
  if (!requestWindowClose(win)) return false;
  (_windowBackends.get(win) ?? hostWindowLifecycle).close(win);
  notifyWindowClosed(win);
  return true;
}

// Writes the window's device transform — a uniform scale by devicePixelRatio — into out. DPI is a
// device concern, passed to render*Scene2D at draw time to leave the scene authored in
// logical units. Reads win before writing out, so out may alias an input.
export function computeWindowDeviceTransform(win: Readonly<AppWindow>, out: Matrix): void {
  const scale = win.devicePixelRatio;
  out.a = scale;
  out.b = 0;
  out.c = 0;
  out.d = scale;
  out.tx = 0;
  out.ty = 0;
  return;
}

export function createAppWindow(): AppWindow {
  const out = allocateEntity<AppWindow>();
  initializeAppWindow(out);
  return out;
}

export function detachAppWindowRenderContextObserver(win: AppWindow): void {
  const observers = getAppWindowObservers(win);
  observers.get(kRenderContext)?.();
  observers.delete(kRenderContext);
}

export function detachAppWindowRenderStateObserver(win: AppWindow): void {
  const observers = getAppWindowObservers(win);
  observers.get(kRenderState)?.();
  observers.delete(kRenderState);
}

export function detachWindowClose(win: AppWindow): void {
  const observers = getAppWindowObservers(win);
  observers.get(kClose)?.();
  observers.delete(kClose);
}

export function detachWindowDropFile(win: AppWindow): void {
  const observers = getAppWindowObservers(win);
  observers.get(kDropFile)?.();
  observers.delete(kDropFile);
}

export function detachWindowExpose(win: AppWindow): void {
  const observers = getAppWindowObservers(win);
  observers.get(kExpose)?.();
  observers.delete(kExpose);
}

export function detachWindowFocus(win: AppWindow): void {
  const observers = getAppWindowObservers(win);
  observers.get(kFocus)?.();
  observers.delete(kFocus);
}

export function detachWindowFullscreen(win: AppWindow): void {
  const observers = getAppWindowObservers(win);
  observers.get(kFullscreen)?.();
  observers.delete(kFullscreen);
}

export function detachWindowMove(win: AppWindow): void {
  const observers = getAppWindowObservers(win);
  observers.get(kMove)?.();
  observers.delete(kMove);
}

export function detachWindowOrientation(win: AppWindow): void {
  const observers = getAppWindowObservers(win);
  observers.get(kOrientation)?.();
  observers.delete(kOrientation);
}

export function detachWindowResize(win: AppWindow): void {
  const observers = getAppWindowObservers(win);
  observers.get(kResize)?.();
  observers.delete(kResize);
}

export function detachWindowState(win: AppWindow): void {
  const observers = getAppWindowObservers(win);
  observers.get(kState)?.();
  observers.delete(kState);
}

export function detachWindowVisibility(win: AppWindow): void {
  const observers = getAppWindowObservers(win);
  observers.get(kVisibility)?.();
  observers.delete(kVisibility);
}

/**
 * Dispatches a portable focus observation to `win`, updating its mirror and emitting the matching
 * focus signal. Native hosts and embedding callers use this same normalized path.
 */
export function dispatchWindowFocus(win: AppWindow, data: Readonly<WindowFocusData>): void {
  win.focused = data.focused;
  emitSignal(data.focused ? win.onFocusIn : win.onFocusOut, undefined);
}

/** Dispatches a portable logical content-size observation to `win`. */
export function dispatchWindowResize(win: AppWindow, data: Readonly<WindowResizeData>): void {
  dispatchWindowMetrics(win, data, undefined);
}

/**
 * Dispatches a portable device-scale observation to `win`. Scale affects layout in the same way
 * as a resize, so it emits `onResize` after updating the window mirror.
 */
export function dispatchWindowScale(win: AppWindow, data: Readonly<WindowScaleData>): void {
  dispatchWindowMetrics(win, undefined, data);
}

export function disposeAppWindow(win: AppWindow): void {
  const observers = getAppWindowObservers(win);
  for (const cleanup of observers.values()) cleanup();
  observers.clear();
}

// Releases the host's active Pointer Lock, restoring cursor movement.
export async function exitAppInputPointerLock(
  hostInputPointerLock: Readonly<HostInputPointerLockCapability>,
): Promise<InputPointerLockExitOutcome> {
  const backend = _pointerLockBackend ?? hostInputPointerLock;
  const outcome = await backend.exit();
  if (outcome.reason === 'ok' && _pointerLockBackend === backend) _pointerLockBackend = null;
  return outcome;
}

export function exitAppWindowFullscreen(hostFullscreen: Readonly<HostElementFullscreenCapability>): Promise<boolean> {
  return hostFullscreen.exit();
}

// Briefly flashes the window frame to attract attention. Native hosts may implement it through
// HostWindowAttentionCapability (for example Electron window.flashFrame(true)).
export function flashWindowFrame(
  hostWindowAttention: Readonly<
    HostWindowAttentionCapability & Required<Pick<HostWindowAttentionCapability, 'flashWindowFrame'>>
  >,
  win: AppWindow,
): void {
  hostWindowAttention.flashWindowFrame(win);
}

// Brings the window to the foreground and marks it focused.
export function focusWindow(hostWindowFocus: Readonly<HostWindowFocusCapability>, win: AppWindow): void {
  win.focused = true;
  hostWindowFocus.focus(win);
}

// Fills `out` with the host window's current screen bounds.
export function getWindowBounds(
  hostWindowGeometry: Readonly<HostWindowGeometryCapability>,
  win: Readonly<AppWindow>,
  out: WindowBounds,
): void {
  hostWindowGeometry.getBounds(win as AppWindow, out);
  return;
}

// Reads whether the native window is focused. Returns null when unavailable.
export function getWindowFocusState(
  hostWindowFocus: Readonly<HostWindowFocusCapability>,
  win: Readonly<AppWindow>,
): boolean | null {
  return hostWindowFocus.isFocused?.(win) ?? null;
}

// Reads whether the native window is fullscreen. Returns null when unavailable.
export function getWindowFullscreenState(
  hostWindowFullscreen: Readonly<HostWindowFullscreenCapability>,
  win: Readonly<AppWindow>,
): boolean | null {
  return hostWindowFullscreen.isFullscreen?.(win) ?? null;
}

// Reads whether the native window is maximized. Returns null when unavailable.
export function getWindowMaximizedState(
  hostWindowState: Readonly<HostWindowStateCapability>,
  win: Readonly<AppWindow>,
): boolean | null {
  return hostWindowState.isMaximized?.(win) ?? null;
}

// Reads whether the native window is minimized. Returns null when unavailable.
export function getWindowMinimizedState(
  hostWindowState: Readonly<HostWindowStateCapability>,
  win: Readonly<AppWindow>,
): boolean | null {
  return hostWindowState.isMinimized?.(win) ?? null;
}

// Reads the host screen id in the same namespace as ScreenInfo.id. Returns null when unavailable.
export function getWindowScreenId(
  hostWindowGeometry: Readonly<HostWindowGeometryCapability>,
  win: Readonly<AppWindow>,
): number | null {
  return hostWindowGeometry.getScreenId?.(win) ?? null;
}

// Hides the window without closing it.
export function hideWindow(hostWindowVisibility: Readonly<HostWindowVisibilityCapability>, win: AppWindow): void {
  if (!win.visible) return;
  win.visible = false;
  hostWindowVisibility.hide(win);
}

export function initializeAppWindow(out: EntityConstruction<AppWindow>): void {
  out.alwaysOnTop = false;
  out.devicePixelRatio = 1;
  out.focused = false;
  out.frame = true;
  out.fullscreen = false;
  out.height = 0;
  out.icon = '';
  out.maxHeight = -1;
  out.maximized = false;
  out.maxWidth = -1;
  out.minHeight = 0;
  out.minimized = false;
  out.minWidth = 0;
  out.opacity = 1;
  out.resizable = true;
  out.skipTaskbar = false;
  out.title = '';
  out.visible = true;
  out.width = 0;
  out.x = 0;
  out.y = 0;
  out.onActivate = createSignal();
  out.onClose = createSignal();
  out.onCloseRequest = createSignal();
  out.onDeactivate = createSignal();
  out.onDropFile = createSignal();
  out.onExpose = createSignal();
  out.onFocusIn = createSignal();
  out.onFocusOut = createSignal();
  out.onFullscreenChanged = createSignal();
  out.onMaximize = createSignal();
  out.onMinimize = createSignal();
  out.onMove = createSignal();
  out.onOrientationChanged = createSignal();
  out.onRenderContextLost = createSignal();
  out.onRenderContextRestored = createSignal();
  out.onResize = createSignal();
  out.onRestore = createSignal();
}

// Requests Pointer Lock on an opaque target, hiding and confining the cursor so raw mouse deltas are
// delivered via pointermove events. Expected target, availability, denial, and operation failures are
// returned as method-tight outcomes. Only successful acquisition pins its eventual exit to this exact
// provider even if the caller later supplies a different provider.
export async function lockAppInputPointer(
  hostInputPointerLock: Readonly<HostInputPointerLockCapability>,
  target: InputTargetHandle,
): Promise<InputPointerLockRequestOutcome> {
  const backend = hostInputPointerLock;
  const outcome = await backend.request(target);
  if (outcome.reason === 'ok') _pointerLockBackend = backend;
  return outcome;
}

// Maximizes the window. Updates state and emits onMaximize when the state changes.
export function maximizeWindow(hostWindowState: Readonly<HostWindowStateCapability>, win: AppWindow): void {
  if (win.maximized) return;
  win.maximized = true;
  hostWindowState.maximize(win);
  emitSignal(win.onMaximize, undefined);
}

// Minimizes the window. Updates state and emits onMinimize when the state changes.
export function minimizeWindow(hostWindowState: Readonly<HostWindowStateCapability>, win: AppWindow): void {
  if (win.minimized) return;
  win.minimized = true;
  hostWindowState.minimize(win);
  emitSignal(win.onMinimize, undefined);
}

// The single terminal-close choke point for both app-driven and host-driven closes. Native callbacks may
// fire synchronously inside provider.close; whichever path arrives first emits and every later path no-ops.
// After the terminal signal is delivered, application-side observers are drained even when a listener
// throws. This state belongs to the AppWindow entity, never to an AppLoop or per-app registry.
export function notifyWindowClosed(win: AppWindow): void {
  if (_terminalWindows.has(win)) return;
  _terminalWindows.add(win);
  _windowBackends.delete(win);
  try {
    emitSignal(win.onClose, undefined);
  } finally {
    disposeAppWindow(win);
  }
}

// Opens (or configures) the window from options, applying each provided field to the entity and
// delegating to the supplied lifecycle capability. Returns whether the host opened a window. On web
// this configures the existing page-window; native hosts create a real OS window.
export function openWindow(
  hostWindowLifecycle: Readonly<HostWindowLifecycleCapability>,
  hostWindowGeometry: Readonly<HostWindowGeometryCapability>,
  win: AppWindow,
  options: Readonly<WindowOptions> = {},
): boolean {
  if (options.title !== undefined) win.title = options.title;
  if (options.x !== undefined) win.x = options.x;
  if (options.y !== undefined) win.y = options.y;
  if (options.width !== undefined) win.width = options.width;
  if (options.height !== undefined) win.height = options.height;
  if (options.resizable !== undefined) win.resizable = options.resizable;
  if (options.alwaysOnTop !== undefined) win.alwaysOnTop = options.alwaysOnTop;
  if (options.frame !== undefined) win.frame = options.frame;
  if (options.fullscreen !== undefined) win.fullscreen = options.fullscreen;
  if (options.minimized !== undefined) win.minimized = options.minimized;
  if (options.maximized !== undefined) win.maximized = options.maximized;
  if (options.visible !== undefined) win.visible = options.visible;
  if (options.minWidth !== undefined) win.minWidth = options.minWidth;
  if (options.minHeight !== undefined) win.minHeight = options.minHeight;
  if (options.maxWidth !== undefined) win.maxWidth = options.maxWidth;
  if (options.maxHeight !== undefined) win.maxHeight = options.maxHeight;
  const result = hostWindowLifecycle.open(win, options);
  if (result) {
    _windowBackends.set(win, hostWindowLifecycle);
    _terminalWindows.delete(win);
  }
  // Apply center after open so the host has registered the OS window before moving it.
  if (result && options.center === true) hostWindowGeometry.center?.(win);
  return result;
}

// Prepares a provider-bound target for direct input. The provider owns platform details such as
// browser CSS and canvas compositing; the application contract only carries opaque identity.
export function prepareElementForInput(
  hostInputTarget: Readonly<HostInputTargetCapability>,
  target: InputTargetHandle,
): void {
  hostInputTarget.prepare(target);
}

export function requestAppWindowFullscreen(
  hostFullscreen: Readonly<HostElementFullscreenCapability>,
  target: FullscreenTargetHandle,
): Promise<boolean> {
  return hostFullscreen.request(target);
}

// Requests user attention on the window (taskbar flash / dock bounce); pass false to stop.
export function requestWindowAttention(
  hostWindowAttention: Readonly<HostWindowAttentionCapability>,
  win: AppWindow,
  attention: boolean,
): void {
  hostWindowAttention.requestAttention(win, attention);
}

// Emits onCloseRequest and returns whether the close may proceed (false when a listener vetoed by
// calling cancelSignal(win.onCloseRequest)). Use to gate an app-driven close without closing.
export function requestWindowClose(win: AppWindow): boolean {
  emitSignal(win.onCloseRequest, undefined);
  return win.onCloseRequest.data?.cancelled !== true;
}

// Restores the window from a minimized/maximized state. Emits onRestore when state changed.
export function restoreWindow(hostWindowState: Readonly<HostWindowStateCapability>, win: AppWindow): void {
  if (!win.minimized && !win.maximized) return;
  win.minimized = false;
  win.maximized = false;
  hostWindowState.restore(win);
  emitSignal(win.onRestore, undefined);
}

// Sets whether the window floats above others.
export function setWindowAlwaysOnTop(
  hostWindowZOrder: Readonly<HostWindowZOrderCapability>,
  win: AppWindow,
  alwaysOnTop: boolean,
): void {
  win.alwaysOnTop = alwaysOnTop;
  hostWindowZOrder.setAlwaysOnTop(win, alwaysOnTop);
}

// Prevents (or allows) the window contents from being captured in screenshots or screen sharing.
// Native hosts may implement it through HostWindowContentProtectionCapability
// (for example Electron setContentProtection).
export function setWindowContentProtection(
  hostWindowContentProtection: Readonly<HostWindowContentProtectionCapability>,
  win: AppWindow,
  enabled: boolean,
): void {
  hostWindowContentProtection.setContentProtection(win, enabled);
}

// Takes the window to exclusive fullscreen on screenId in mode, one of the modes getScreenDisplayModes
// lists for that screen. Returns false, changing nothing, when the host has no exclusive fullscreen or
// refuses the mode; on success win.fullscreen is set and onFullscreenChanged emitted if it changed.
export function setWindowExclusiveFullscreen(
  hostWindowFullscreen: Readonly<HostWindowFullscreenCapability>,
  win: AppWindow,
  screenId: number,
  mode: Readonly<ScreenMode>,
): boolean {
  if (hostWindowFullscreen.setExclusiveFullscreen === undefined) return false;
  if (!hostWindowFullscreen.setExclusiveFullscreen(win, screenId, mode)) return false;
  if (!win.fullscreen) {
    win.fullscreen = true;
    emitSignal(win.onFullscreenChanged, undefined);
  }
  return true;
}

// Shows or hides native chrome (title bar and border) on a live window. Native hosts only.
export function setWindowFrame(
  hostWindowAppearance: Readonly<
    HostWindowAppearanceCapability & Required<Pick<HostWindowAppearanceCapability, 'setFrame'>>
  >,
  win: AppWindow,
  frame: boolean,
): void {
  win.frame = frame;
  hostWindowAppearance.setFrame(win, frame);
}

// Sets fullscreen state. Updates state and emits onFullscreenChanged when the state changes.
export function setWindowFullscreen(
  hostWindowFullscreen: Readonly<HostWindowFullscreenCapability>,
  win: AppWindow,
  fullscreen: boolean,
): void {
  if (win.fullscreen === fullscreen) return;
  win.fullscreen = fullscreen;
  hostWindowFullscreen.setFullscreen(win, fullscreen);
  emitSignal(win.onFullscreenChanged, undefined);
}

// Shows or hides the native drop shadow around the window when the host supports it.
export function setWindowHasShadow(
  hostWindowShadow: Readonly<HostWindowShadowCapability>,
  win: AppWindow,
  hasShadow: boolean,
): void {
  hostWindowShadow.setHasShadow(win, hasShadow);
}

// Sets the window icon (path/URL). On web this updates the page favicon.
export function setWindowIcon(
  hostWindowAppearance: Readonly<
    HostWindowAppearanceCapability & Required<Pick<HostWindowAppearanceCapability, 'setIcon'>>
  >,
  win: AppWindow,
  icon: string,
): void {
  win.icon = icon;
  hostWindowAppearance.setIcon(win, icon);
}

// Sets the window icon from straight-alpha RGBA8 pixels, row-major from the top row. Returns false,
// changing nothing, when the host cannot set an icon from pixels, when either dimension is not a
// positive integer, or when pixels is not exactly width * height * 4 bytes.
export function setWindowIconPixels(
  hostWindowAppearance: Readonly<HostWindowAppearanceCapability>,
  win: AppWindow,
  width: number,
  height: number,
  pixels: Readonly<Uint8Array>,
): boolean {
  if (hostWindowAppearance.setIconPixels === undefined) return false;
  if (!Number.isInteger(width) || !Number.isInteger(height) || width <= 0 || height <= 0) return false;
  if (pixels.length !== width * height * 4) return false;
  hostWindowAppearance.setIconPixels(win, width, height, pixels);
  return true;
}

// Sets the maximum window size in logical pixels (-1 for unbounded).
export function setWindowMaximumSize(
  hostWindowSizeConstraints: Readonly<HostWindowSizeConstraintsCapability>,
  win: AppWindow,
  width: number,
  height: number,
): void {
  win.maxWidth = width;
  win.maxHeight = height;
  hostWindowSizeConstraints.setMaximumSize(win, width, height);
}

// Shows or hides the window's menu bar when the host supports it.
export function setWindowMenuBarVisible(
  hostWindowShell: Readonly<HostWindowShellCapability & Required<Pick<HostWindowShellCapability, 'setMenuBarVisible'>>>,
  win: AppWindow,
  visible: boolean,
): void {
  hostWindowShell.setMenuBarVisible(win, visible);
}

// Sets the minimum window size in logical pixels.
export function setWindowMinimumSize(
  hostWindowSizeConstraints: Readonly<HostWindowSizeConstraintsCapability>,
  win: AppWindow,
  width: number,
  height: number,
): void {
  win.minWidth = width;
  win.minHeight = height;
  hostWindowSizeConstraints.setMinimumSize(win, width, height);
}

// Sets the window opacity in [0, 1].
export function setWindowOpacity(
  hostWindowAppearance: Readonly<
    HostWindowAppearanceCapability & Required<Pick<HostWindowAppearanceCapability, 'setOpacity'>>
  >,
  win: AppWindow,
  opacity: number,
): void {
  win.opacity = opacity;
  hostWindowAppearance.setOpacity(win, opacity);
}

// Sets the window's parent (for modal/child relationships); pass null to detach. Native hosts only.
export function setWindowParent(
  hostWindowHierarchy: Readonly<HostWindowHierarchyCapability>,
  win: AppWindow,
  parent: AppWindow | null,
): void {
  hostWindowHierarchy.setParent(win, parent);
}

// Moves the window's top-left to (x, y) in screen coordinates. Updates state and emits onMove.
export function setWindowPosition(
  hostWindowGeometry: Readonly<HostWindowGeometryCapability>,
  win: AppWindow,
  x: number,
  y: number,
): void {
  win.x = x;
  win.y = y;
  hostWindowGeometry.setPosition(win, x, y);
  emitSignal(win.onMove, undefined);
}

// Sets the taskbar/dock progress indicator in [0, 1]; a negative value clears it.
export function setWindowProgress(
  hostWindowProgress: Readonly<HostWindowProgressCapability>,
  win: AppWindow,
  progress: number,
): void {
  hostWindowProgress.setProgress(win, progress);
}

// Sets whether the user can resize the window.
export function setWindowResizable(
  hostWindowSizeConstraints: Readonly<
    HostWindowSizeConstraintsCapability & Required<Pick<HostWindowSizeConstraintsCapability, 'setResizable'>>
  >,
  win: AppWindow,
  resizable: boolean,
): void {
  win.resizable = resizable;
  hostWindowSizeConstraints.setResizable(win, resizable);
}

// Resizes the window to width x height (logical pixels). Updates state and emits onResize.
export function setWindowSize(
  hostWindowGeometry: Readonly<HostWindowGeometryCapability>,
  win: AppWindow,
  width: number,
  height: number,
): void {
  win.width = width;
  win.height = height;
  hostWindowGeometry.setSize(win, width, height);
  emitSignal(win.onResize, undefined);
}

// Sets whether the window is hidden from the taskbar/dock switcher.
export function setWindowSkipTaskbar(
  hostWindowShell: Readonly<HostWindowShellCapability & Required<Pick<HostWindowShellCapability, 'setSkipTaskbar'>>>,
  win: AppWindow,
  skip: boolean,
): void {
  win.skipTaskbar = skip;
  hostWindowShell.setSkipTaskbar(win, skip);
}

// Sets the window title text.
export function setWindowTitle(
  hostWindowAppearance: Readonly<HostWindowAppearanceCapability>,
  win: AppWindow,
  title: string,
): void {
  win.title = title;
  hostWindowAppearance.setTitle(win, title);
}

// Shows a hidden window.
export function showWindow(hostWindowVisibility: Readonly<HostWindowVisibilityCapability>, win: AppWindow): void {
  if (win.visible) return;
  win.visible = true;
  hostWindowVisibility.show(win);
}

// Internal teardown registry, kept off the public AppWindow entity (a side table like
// input's binding map). attach/detach/dispose track cleanup closures internally so callers hold
// nothing.
const _applicationWindowObservers = new WeakMap<AppWindow, Map<symbol, () => void>>();

const _terminalWindows = new WeakSet<AppWindow>();
const _windowBackends = new WeakMap<AppWindow, HostWindowLifecycleCapability>();
let _pointerLockBackend: HostInputPointerLockCapability | null = null;

function getAppWindowObservers(win: AppWindow): Map<symbol, () => void> {
  let observers = _applicationWindowObservers.get(win);
  if (observers === undefined) {
    observers = new Map();
    _applicationWindowObservers.set(win, observers);
  }
  return observers;
}
