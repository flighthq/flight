import { notifyWindowClosed } from '@flighthq/app/contract';
import type {
  AppWindow,
  HostWindowAppearanceCapability,
  HostWindowAttachCapability,
  HostWindowAttentionCapability,
  HostWindowCapabilities,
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
} from '@flighthq/app/contract';
import { emitSignal } from '@flighthq/signals/contract';

import type { ElectronApi, ElectronBrowserWindow } from './types/index.ts';

// Maps Flight's window capability slots onto Electron's BrowserWindow, one BrowserWindow per
// AppWindow. open() constructs the real OS window from WindowOptions and wires BrowserWindow OS
// events back to the entity: each native event mutates the matching AppWindow field and emits
// its signal, so user-driven state changes (minimize, move, focus, …) flow through the same signals the
// command functions emit. Other methods look up the BrowserWindow and no-op when it is absent (already
// closed or never opened). Risky native calls are wrapped so a destroyed window cannot throw across the
// seam.
//
// Electron covers every window capability slot. It omits the subscribe hooks inside geometry, lifecycle
// and visibility (subscribeMove, subscribeResize, subscribeClose, subscribeVisibility): an attached
// BrowserWindow's OS events are wired straight to the window's own signals in attachElectronWindow, so a
// second host-side subscription would report every change twice.
export function electronHostWindow(electron: ElectronApi): Required<HostWindowCapabilities> {
  return {
    appearance: electronHostWindowAppearance(),
    attach: electronHostWindowAttach(),
    attention: electronHostWindowAttention(),
    contentProtection: electronHostWindowContentProtection(),
    focus: electronHostWindowFocus(),
    fullscreen: electronHostWindowFullscreen(),
    geometry: electronHostWindowGeometry(electron),
    hierarchy: electronHostWindowHierarchy(),
    lifecycle: electronHostWindowLifecycle(electron),
    progress: electronHostWindowProgress(),
    shadow: electronHostWindowShadow(),
    shell: electronHostWindowShell(),
    sizeConstraints: electronHostWindowSizeConstraints(),
    state: electronHostWindowState(),
    visibility: electronHostWindowVisibility(),
    zOrder: electronHostWindowZOrder(),
  };
}

export function electronHostWindowAppearance(): HostWindowAppearanceCapability {
  const out = {} as HostWindowAppearanceCapability;
  out.setTitle = (win, title) => {
    const bw = _windows.get(win);
    if (bw === undefined) return;
    try {
      bw.setTitle(title);
    } catch {
      /* window already destroyed */
    }
  };
  out.setIcon = (win, icon) => {
    const bw = _windows.get(win);
    if (bw === undefined) return;
    try {
      bw.setIcon(icon);
    } catch {
      /* window already destroyed */
    }
  };
  out.setOpacity = (win, opacity) => {
    const bw = _windows.get(win);
    if (bw === undefined) return;
    try {
      bw.setOpacity(opacity);
    } catch {
      /* window already destroyed */
    }
  };
  return out;
}

export function electronHostWindowAttach(): HostWindowAttachCapability {
  const out = {} as HostWindowAttachCapability;
  out.attach = (win, handle, ownership) => {
    if (!isElectronBrowserWindow(handle)) return false;
    return attachElectronWindow(win, handle, ownership);
  };
  return out;
}

export function electronHostWindowAttention(): HostWindowAttentionCapability {
  const out = {} as HostWindowAttentionCapability;
  out.requestAttention = (win, attention) => {
    const bw = _windows.get(win);
    if (bw === undefined) return;
    try {
      bw.flashFrame(attention);
    } catch {
      /* window already destroyed */
    }
  };
  out.flashWindowFrame = (win) => {
    const bw = _windows.get(win);
    if (bw === undefined) return;
    try {
      bw.flashFrame(true);
    } catch {
      /* window already destroyed */
    }
  };
  return out;
}

export function electronHostWindowContentProtection(): HostWindowContentProtectionCapability {
  const out = {} as HostWindowContentProtectionCapability;
  out.setContentProtection = (win, enabled) => {
    const bw = _windows.get(win);
    if (bw === undefined) return;
    try {
      bw.setContentProtection(enabled);
    } catch {
      /* window already destroyed */
    }
  };
  return out;
}

export function electronHostWindowFocus(): HostWindowFocusCapability {
  const out = {} as HostWindowFocusCapability;
  out.isFocused = (win) => readWindow(win, (bw) => bw.isFocused?.());
  out.focus = (win) => {
    const bw = _windows.get(win);
    if (bw === undefined) return;
    try {
      bw.focus();
    } catch {
      /* window already destroyed */
    }
  };
  return out;
}

export function electronHostWindowFullscreen(): HostWindowFullscreenCapability {
  const out = {} as HostWindowFullscreenCapability;
  out.isFullscreen = (win) => readWindow(win, (bw) => bw.isFullScreen?.());
  out.setFullscreen = (win, fullscreen) => {
    const bw = _windows.get(win);
    if (bw === undefined) return;
    try {
      bw.setFullScreen(fullscreen);
    } catch {
      /* window already destroyed */
    }
  };
  return out;
}

export function electronHostWindowGeometry(electron?: ElectronApi): HostWindowGeometryCapability {
  const out = {} as HostWindowGeometryCapability;
  out.getScreenId = (win) => readWindow(win, (bw) => electron?.screen?.getDisplayMatching?.(bw.getBounds()).id);
  out.setPosition = (win, x, y) => {
    const bw = _windows.get(win);
    if (bw === undefined) return;
    try {
      bw.setPosition(x, y);
    } catch {
      /* window already destroyed */
    }
  };
  out.setSize = (win, width, height) => {
    const bw = _windows.get(win);
    if (bw === undefined) return;
    try {
      bw.setSize(width, height);
    } catch {
      /* window already destroyed */
    }
  };
  out.getBounds = (win, out: WindowBounds) => {
    const bw = _windows.get(win);
    if (bw === undefined) {
      out.x = win.x;
      out.y = win.y;
      out.width = win.width;
      out.height = win.height;
      return out;
    }
    try {
      const bounds = bw.getBounds();
      out.x = bounds.x;
      out.y = bounds.y;
      out.width = bounds.width;
      out.height = bounds.height;
    } catch {
      out.x = win.x;
      out.y = win.y;
      out.width = win.width;
      out.height = win.height;
    }
    return out;
  };
  out.center = (win) => {
    const bw = _windows.get(win);
    if (bw === undefined) return;
    try {
      bw.center();
    } catch {
      /* window already destroyed */
    }
  };
  return out;
}

export function electronHostWindowHierarchy(): HostWindowHierarchyCapability {
  const out = {} as HostWindowHierarchyCapability;
  out.setParent = (win, parent) => {
    const bw = _windows.get(win);
    if (bw === undefined) return;
    const parentBw = parent === null ? null : (_windows.get(parent) ?? null);
    try {
      bw.setParentWindow(parentBw);
    } catch {
      /* window already destroyed */
    }
  };
  return out;
}

export function electronHostWindowLifecycle(electron: ElectronApi): HostWindowLifecycleCapability {
  const out = {} as HostWindowLifecycleCapability;
  out.open = (win, options) => {
    if (_windowRecords.has(win)) return true;
    const bw = new electron.BrowserWindow({
      title: options.title,
      x: options.x,
      y: options.y,
      width: options.width,
      height: options.height,
      resizable: options.resizable,
      alwaysOnTop: options.alwaysOnTop,
      fullscreen: options.fullscreen,
      show: options.visible,
      minWidth: options.minWidth,
      minHeight: options.minHeight,
      maxWidth: options.maxWidth,
      maxHeight: options.maxHeight,
      frame: options.frame,
      transparent: options.transparent,
    });
    if (attachElectronWindow(win, bw, 'flight')) return true;
    try {
      bw.close();
    } catch {
      /* construction succeeded but attachment failed */
    }
    return false;
  };
  out.close = (win) => {
    detachElectronWindow(win, true);
  };
  return out;
}

export function electronHostWindowProgress(): HostWindowProgressCapability {
  const out = {} as HostWindowProgressCapability;
  out.setProgress = (win, progress) => {
    const bw = _windows.get(win);
    if (bw === undefined) return;
    try {
      bw.setProgressBar(progress);
    } catch {
      /* window already destroyed */
    }
  };
  return out;
}

export function electronHostWindowShadow(): HostWindowShadowCapability {
  const out = {} as HostWindowShadowCapability;
  out.setHasShadow = (win, hasShadow) => {
    const bw = _windows.get(win);
    if (bw === undefined) return;
    try {
      bw.setHasShadow(hasShadow);
    } catch {
      /* window already destroyed */
    }
  };
  return out;
}

export function electronHostWindowShell(): HostWindowShellCapability {
  const out = {} as HostWindowShellCapability;
  out.setSkipTaskbar = (win, skip) => {
    const bw = _windows.get(win);
    if (bw === undefined) return;
    try {
      bw.setSkipTaskbar(skip);
    } catch {
      /* window already destroyed */
    }
  };
  out.setMenuBarVisible = (win, visible) => {
    const bw = _windows.get(win);
    if (bw === undefined) return;
    try {
      bw.setMenuBarVisibility(visible);
    } catch {
      /* window already destroyed */
    }
  };
  return out;
}

export function electronHostWindowSizeConstraints(): HostWindowSizeConstraintsCapability {
  const out = {} as HostWindowSizeConstraintsCapability;
  out.setMinimumSize = (win, width, height) => {
    const bw = _windows.get(win);
    if (bw === undefined) return;
    try {
      bw.setMinimumSize(width, height);
    } catch {
      /* window already destroyed */
    }
  };
  out.setMaximumSize = (win, width, height) => {
    const bw = _windows.get(win);
    if (bw === undefined) return;
    try {
      bw.setMaximumSize(width, height);
    } catch {
      /* window already destroyed */
    }
  };
  out.setResizable = (win, resizable) => {
    const bw = _windows.get(win);
    if (bw === undefined) return;
    try {
      bw.setResizable(resizable);
    } catch {
      /* window already destroyed */
    }
  };
  return out;
}

export function electronHostWindowState(): HostWindowStateCapability {
  const out = {} as HostWindowStateCapability;
  out.isMinimized = (win) => readWindow(win, (bw) => bw.isMinimized());
  out.isMaximized = (win) => readWindow(win, (bw) => bw.isMaximized());
  out.minimize = (win) => {
    const bw = _windows.get(win);
    if (bw === undefined) return;
    try {
      bw.minimize();
    } catch {
      /* window already destroyed */
    }
  };
  out.maximize = (win) => {
    const bw = _windows.get(win);
    if (bw === undefined) return;
    try {
      bw.maximize();
    } catch {
      /* window already destroyed */
    }
  };
  out.restore = (win) => {
    const bw = _windows.get(win);
    if (bw === undefined) return;
    try {
      if (bw.isMinimized()) bw.restore();
      else bw.unmaximize();
    } catch {
      /* window already destroyed */
    }
  };
  return out;
}

export function electronHostWindowVisibility(): HostWindowVisibilityCapability {
  const out = {} as HostWindowVisibilityCapability;
  out.show = (win) => {
    const bw = _windows.get(win);
    if (bw === undefined) return;
    try {
      bw.show();
    } catch {
      /* window already destroyed */
    }
  };
  out.hide = (win) => {
    const bw = _windows.get(win);
    if (bw === undefined) return;
    try {
      bw.hide();
    } catch {
      /* window already destroyed */
    }
  };
  return out;
}

export function electronHostWindowZOrder(): HostWindowZOrderCapability {
  const out = {} as HostWindowZOrderCapability;
  out.setAlwaysOnTop = (win, alwaysOnTop) => {
    const bw = _windows.get(win);
    if (bw === undefined) return;
    try {
      bw.setAlwaysOnTop(alwaysOnTop);
    } catch {
      /* window already destroyed */
    }
  };
  return out;
}

// Returns the AppWindow mapped to the given Electron BrowserWindow id, or null when unknown.
// Allows tray/menu/protocol handlers to resolve a native window id back into a Flight window entity.
export function getAppWindowForElectronId(id: number): AppWindow | null {
  return _windowsById.get(id) ?? null;
}

// The Electron BrowserWindow backing a Flight window opened via openWindow, or null if not (yet)
// opened. The escape hatch a host app needs to do Electron-specific things the seam doesn't cover —
// most importantly loadFile/loadURL to put content in the window. Host-adapter-only by design.
export function getElectronBrowserWindow(win: Readonly<AppWindow>): ElectronBrowserWindow | null {
  return _windows.get(win as AppWindow) ?? null;
}

// Returns the Electron BrowserWindow id for a Flight window, or -1 when the window is not mapped.
// Useful for tray/menu click handlers that receive a native window id and need to resolve back to an
// AppWindow; pair with getAppWindowForElectronId.
export function getElectronWindowId(win: Readonly<AppWindow>): number {
  return _windows.get(win as AppWindow)?.id ?? -1;
}

export function resetElectronHostWindowForTest(): void {
  _windows = new WeakMap();
  _windowRecords = new WeakMap();
  _windowsById.clear();
}

// Side table mapping each Flight AppWindow to its Electron BrowserWindow, kept off the public
// entity. Entries are removed on close so a stale BrowserWindow is never reused.
let _windows = new WeakMap<AppWindow, ElectronBrowserWindow>();

interface ElectronWindowRecord {
  readonly cleanup: (() => void)[];
  readonly handle: ElectronBrowserWindow;
  readonly ownership: WindowAttachmentOwnership;
}

let _windowRecords = new WeakMap<AppWindow, ElectronWindowRecord>();

// Reverse lookup by Electron BrowserWindow id for getAppWindowForElectronId. Maintained in
// lockstep with _windows; entries are removed on close as well.
const _windowsById = new Map<number, AppWindow>();

function readWindow<T>(win: Readonly<AppWindow>, read: (bw: ElectronBrowserWindow) => T | undefined): T | null {
  const bw = _windows.get(win);
  if (bw === undefined) return null;
  try {
    return read(bw) ?? null;
  } catch {
    return null;
  }
}

function attachElectronWindow(
  win: AppWindow,
  handle: ElectronBrowserWindow,
  ownership: WindowAttachmentOwnership,
): boolean {
  const existing = _windowRecords.get(win);
  if (existing !== undefined) return existing.handle === handle && existing.ownership === ownership;
  const mapped = _windowsById.get(handle.id);
  if (mapped !== undefined && mapped !== win) return false;

  const record: ElectronWindowRecord = { cleanup: [], handle, ownership };
  _windowRecords.set(win, record);
  _windows.set(win, handle);
  _windowsById.set(handle.id, win);

  addElectronWindowListener(record, 'move', () => {
    const bounds = handle.getBounds();
    win.x = bounds.x;
    win.y = bounds.y;
    emitSignal(win.onMove, undefined);
  });
  addElectronWindowListener(record, 'resize', () => {
    const bounds = handle.getBounds();
    win.width = bounds.width;
    win.height = bounds.height;
    emitSignal(win.onResize, undefined);
  });
  addElectronWindowListener(record, 'minimize', () => {
    win.minimized = true;
    emitSignal(win.onMinimize, undefined);
  });
  addElectronWindowListener(record, 'maximize', () => {
    win.maximized = true;
    emitSignal(win.onMaximize, undefined);
  });
  const onUnmaximize = () => {
    win.minimized = false;
    win.maximized = false;
    emitSignal(win.onRestore, undefined);
  };
  addElectronWindowListener(record, 'unmaximize', onUnmaximize);
  addElectronWindowListener(record, 'restore', onUnmaximize);
  addElectronWindowListener(record, 'enter-full-screen', () => {
    win.fullscreen = true;
    emitSignal(win.onFullscreenChanged, undefined);
  });
  addElectronWindowListener(record, 'leave-full-screen', () => {
    win.fullscreen = false;
    emitSignal(win.onFullscreenChanged, undefined);
  });
  addElectronWindowListener(record, 'focus', () => {
    win.focused = true;
    emitSignal(win.onFocusIn, undefined);
  });
  addElectronWindowListener(record, 'blur', () => {
    win.focused = false;
    emitSignal(win.onFocusOut, undefined);
  });
  addElectronWindowListener(record, 'closed', () => {
    detachElectronWindow(win, false);
    notifyWindowClosed(win);
  });
  return true;
}

function addElectronWindowListener(
  record: ElectronWindowRecord,
  event: string,
  listener: (...args: unknown[]) => void,
): void {
  record.handle.on(event, listener);
  record.cleanup.push(() => record.handle.off(event, listener));
}

function detachElectronWindow(win: AppWindow, closeOwned: boolean): void {
  const record = _windowRecords.get(win);
  if (record === undefined) return;
  _windowRecords.delete(win);
  _windows.delete(win);
  _windowsById.delete(record.handle.id);
  for (const cleanup of record.cleanup) cleanup();
  record.cleanup.length = 0;
  if (!closeOwned || record.ownership !== 'flight') return;
  try {
    record.handle.close();
  } catch {
    /* window already destroyed */
  }
}

function isElectronBrowserWindow(handle: NativeWindowHandle): handle is ElectronBrowserWindow {
  if (typeof handle !== 'object' || handle === null) return false;
  const candidate = handle as Partial<ElectronBrowserWindow>;
  return (
    typeof candidate.id === 'number' &&
    typeof candidate.on === 'function' &&
    typeof candidate.off === 'function' &&
    typeof candidate.close === 'function'
  );
}
