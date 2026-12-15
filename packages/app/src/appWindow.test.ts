import { allocateEntity } from '@flighthq/entity/contract';
import { EntityRuntimeKey } from '@flighthq/entity/contract';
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
import type { HostScreenChangeCapability, ScreenChangeEvent, ScreenInfo, ScreenMode } from '@flighthq/screen/contract';
import { cancelSignal, connectSignal, emitSignal } from '@flighthq/signals/contract';
import type { Signal } from '@flighthq/signals/contract';

import {
  attachAppWindowRenderContextObserver,
  attachAppWindowRenderStateObserver,
  attachWindow,
  attachWindowClose,
  attachWindowDropFile,
  attachWindowFocus,
  attachWindowFullscreen,
  attachWindowMove,
  attachWindowOrientation,
  attachWindowResize,
  attachWindowState,
  attachWindowExpose,
  attachWindowVisibility,
  centerWindow,
  closeWindow,
  computeWindowDeviceTransform,
  createAppWindow,
  detachAppWindowRenderContextObserver,
  detachAppWindowRenderStateObserver,
  detachWindowClose,
  detachWindowDropFile,
  detachWindowFocus,
  detachWindowFullscreen,
  detachWindowMove,
  detachWindowOrientation,
  detachWindowResize,
  detachWindowState,
  detachWindowExpose,
  detachWindowVisibility,
  dispatchWindowFocus,
  dispatchWindowResize,
  dispatchWindowScale,
  disposeAppWindow,
  exitAppWindowFullscreen,
  exitAppInputPointerLock,
  flashWindowFrame,
  focusWindow,
  getWindowBounds,
  getWindowFocusState,
  getWindowFullscreenState,
  getWindowMaximizedState,
  getWindowMinimizedState,
  getWindowScreenId,
  hideWindow,
  initializeAppWindow,
  lockAppInputPointer,
  maximizeWindow,
  minimizeWindow,
  notifyWindowClosed,
  openWindow,
  prepareElementForInput,
  requestAppWindowFullscreen,
  requestWindowAttention,
  requestWindowClose,
  restoreWindow,
  setWindowAlwaysOnTop,
  setWindowContentProtection,
  setWindowExclusiveFullscreen,
  setWindowFullscreen,
  setWindowHasShadow,
  setWindowIcon,
  setWindowIconPixels,
  setWindowMaximumSize,
  setWindowMenuBarVisible,
  setWindowMinimumSize,
  setWindowFrame,
  setWindowOpacity,
  setWindowParent,
  setWindowPosition,
  setWindowProgress,
  setWindowResizable,
  setWindowSize,
  setWindowSkipTaskbar,
  setWindowTitle,
  showWindow,
} from './appWindow.ts';
import type {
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
  WindowResizeTargetHandle,
} from './types/contract.ts';

// The double implements every window capability, so one object stands in for the whole window
// group at each call site: the command functions each select the single capability they need, and
// the two that need a pair (attachWindow, openWindow) are handed the same double twice.
type RecordingWindowBackend = Required<
  HostWindowAppearanceCapability &
    HostWindowAttachCapability &
    HostWindowAttentionCapability &
    HostWindowContentProtectionCapability &
    HostWindowFocusCapability &
    HostWindowFullscreenCapability &
    HostWindowGeometryCapability &
    HostWindowHierarchyCapability &
    HostWindowLifecycleCapability &
    HostWindowProgressCapability &
    HostWindowShadowCapability &
    HostWindowShellCapability &
    HostWindowSizeConstraintsCapability &
    HostWindowStateCapability &
    HostWindowVisibilityCapability &
    HostWindowZOrderCapability
> & {
  calls: string[];
  emitCloseRequest(): boolean;
  emitClosed(): void;
  emitMove(x: number, y: number): void;
  emitResize(width: number, height: number, devicePixelRatio: number): void;
  emitExpose(): void;
  emitState(minimized: boolean, maximized: boolean): void;
  emitVisibility(visible: boolean): void;
};

// Orientation is reported per display, so its recorder is the screen change capability rather
// than a window one (host-composition-model.md §6).
type RecordingScreenChangeBackend = HostScreenChangeCapability & {
  calls: string[];
  emitOrientation(): void;
};

type RecordingFullscreenBackend = Required<HostElementFullscreenCapability> & {
  calls: string[];
  emit(fullscreen: boolean): void;
};

type RecordingInputDropFileBackend = HostInputDropFileCapability & {
  calls: string[];
  emit(path: string): void;
};

type RecordingInputFocusBackend = HostInputFocusCapability & {
  calls: string[];
  emitBlur(): void;
  emitFocus(): void;
};

type RecordingInputPointerLockBackend = HostInputPointerLockCapability & { calls: string[] };

type TestHost = {
  readonly input: {
    readonly dropFile: RecordingInputDropFileBackend;
    readonly focus: RecordingInputFocusBackend;
    readonly pointerLock: RecordingInputPointerLockBackend;
  };
  readonly screen: { readonly change: RecordingScreenChangeBackend };
  readonly ui: { readonly fullscreen: RecordingFullscreenBackend };
  readonly window: RecordingWindowBackend;
};

type WindowTargetHost = { readonly input: { readonly dropFile: HostInputDropFileCapability } } & {
  readonly input: { readonly focus: HostInputFocusCapability };
} & { readonly input: { readonly pointerLock: HostInputPointerLockCapability } };

function recordingWindowBackend(): RecordingWindowBackend {
  const closeSubscriptions = new Set<{
    readonly onClose: () => void;
    readonly onCloseRequest: () => boolean;
  }>();
  const moveListeners = new Set<(x: number, y: number) => void>();
  const resizeListeners = new Set<(width: number, height: number, devicePixelRatio: number) => void>();
  const stateListeners = new Set<(minimized: boolean, maximized: boolean) => void>();
  const exposeListeners = new Set<() => void>();
  const visibilityListeners = new Set<(visible: boolean) => void>();
  const calls: string[] = [];
  const out = {} as RecordingWindowBackend;
  out.calls = calls;
  out.emitCloseRequest = () => {
    let cancelled = false;
    for (const subscription of closeSubscriptions) {
      if (subscription.onCloseRequest()) cancelled = true;
    }
    return cancelled;
  };
  out.emitClosed = () => {
    for (const subscription of closeSubscriptions) subscription.onClose();
  };
  out.emitMove = (x, y) => {
    for (const listener of moveListeners) listener(x, y);
  };
  out.emitResize = (width, height, devicePixelRatio) => {
    for (const listener of resizeListeners) listener(width, height, devicePixelRatio);
  };
  out.emitExpose = () => {
    for (const listener of exposeListeners) listener();
  };
  out.emitState = (minimized, maximized) => {
    for (const listener of stateListeners) listener(minimized, maximized);
  };
  out.emitVisibility = (visible) => {
    for (const listener of visibilityListeners) listener(visible);
  };
  out.attach = (_win, _handle, ownership) => {
    calls.push(`attach:${ownership}`);
    return true;
  };
  out.open = (_win, options) => {
    calls.push(`open:${options.title ?? ''}`);
    return true;
  };
  out.close = () => {
    calls.push('close');
  };
  out.setTitle = (_win, title) => {
    calls.push(`setTitle:${title}`);
  };
  out.setPosition = (_win, x, y) => {
    calls.push(`setPosition:${x},${y}`);
  };
  out.setSize = (_win, width, height) => {
    calls.push(`setSize:${width},${height}`);
  };
  out.getBounds = (_win, out) => {
    calls.push('getBounds');
    out.x = 1;
    out.y = 2;
    out.width = 3;
    out.height = 4;
    return out;
  };
  out.minimize = () => {
    calls.push('minimize');
  };
  out.maximize = () => {
    calls.push('maximize');
  };
  out.restore = () => {
    calls.push('restore');
  };
  out.focus = () => {
    calls.push('focus');
  };
  out.show = () => {
    calls.push('show');
  };
  out.hide = () => {
    calls.push('hide');
  };
  out.center = () => {
    calls.push('center');
  };
  out.setResizable = (_win, resizable) => {
    calls.push(`setResizable:${resizable}`);
  };
  out.setAlwaysOnTop = (_win, alwaysOnTop) => {
    calls.push(`setAlwaysOnTop:${alwaysOnTop}`);
  };
  out.setMinimumSize = (_win, width, height) => {
    calls.push(`setMinimumSize:${width},${height}`);
  };
  out.setMaximumSize = (_win, width, height) => {
    calls.push(`setMaximumSize:${width},${height}`);
  };
  out.setFullscreen = (_win, fullscreen) => {
    calls.push(`setFullscreen:${fullscreen}`);
  };
  out.setIcon = (_win, icon) => {
    calls.push(`setIcon:${icon}`);
  };
  out.setIconPixels = (_win, width, height, pixels) => {
    calls.push(`setIconPixels:${width}x${height}:${pixels.length}`);
  };
  // A negative screen id stands for a mode the host refuses.
  out.setExclusiveFullscreen = (_win, screenId, mode) => {
    calls.push(`setExclusiveFullscreen:${screenId}:${mode.width}x${mode.height}`);
    return screenId >= 0;
  };
  out.setFrame = (_win, frame) => {
    calls.push(`setFrame:${frame}`);
  };
  out.setOpacity = (_win, opacity) => {
    calls.push(`setOpacity:${opacity}`);
  };
  out.setSkipTaskbar = (_win, skip) => {
    calls.push(`setSkipTaskbar:${skip}`);
  };
  out.setMenuBarVisible = (_win, visible) => {
    calls.push(`setMenuBarVisible:${visible}`);
  };
  out.setParent = (_win, parent) => {
    calls.push(`setParent:${parent === null ? 'null' : 'win'}`);
  };
  out.setProgress = (_win, progress) => {
    calls.push(`setProgress:${progress}`);
  };
  out.requestAttention = (_win, attention) => {
    calls.push(`requestAttention:${attention}`);
  };
  out.setContentProtection = (_win, enabled) => {
    calls.push(`setContentProtection:${enabled}`);
  };
  out.flashWindowFrame = () => {
    calls.push('flashWindowFrame');
  };
  out.setHasShadow = (_win, hasShadow) => {
    calls.push(`setHasShadow:${hasShadow}`);
  };
  out.subscribeClose = (onCloseRequest, onClose) => {
    const subscription = { onClose, onCloseRequest };
    closeSubscriptions.add(subscription);
    return () => closeSubscriptions.delete(subscription);
  };
  out.subscribeMove = (listener) => {
    moveListeners.add(listener);
    return () => moveListeners.delete(listener);
  };
  out.subscribeResize = (_target, listener) => {
    resizeListeners.add(listener);
    return () => resizeListeners.delete(listener);
  };
  out.subscribeState = (listener) => {
    stateListeners.add(listener);
    return () => stateListeners.delete(listener);
  };
  out.subscribeExpose = (listener) => {
    exposeListeners.add(listener);
    return () => exposeListeners.delete(listener);
  };
  out.subscribeVisibility = (listener) => {
    visibilityListeners.add(listener);
    return () => visibilityListeners.delete(listener);
  };
  return out;
}

function createTestScreenMode(width: number, height: number): ScreenMode {
  const out = allocateEntity<ScreenMode>();
  out.width = width;
  out.height = height;
  out.refreshRate = -1;
  out.colorDepth = -1;
  out.pixelFormat = '';
  return out;
}

function createHostTarget(): InputTargetHandle {
  return allocateEntity<InputTargetHandle>();
}

function createWindowResizeTarget(): WindowResizeTargetHandle {
  const out = allocateEntity<WindowResizeTargetHandle>();
  out.__brand = 'WindowResizeTargetHandle' as const;
  return out;
}

function recordingFullscreenBackend(): RecordingFullscreenBackend {
  const callbacks = new Set<(fullscreen: boolean) => void>();
  const calls: string[] = [];
  const out = {} as RecordingFullscreenBackend;
  out.calls = calls;
  out.emit = (fullscreen) => {
    for (const callback of callbacks) callback(fullscreen);
  };
  out.exit = async () => {
    calls.push('exit');
    return true;
  };
  out.request = async () => {
    calls.push('request');
    return true;
  };
  out.subscribe = (callback) => {
    calls.push('subscribe');
    callbacks.add(callback);
    let active = true;
    return () => {
      if (!active) return;
      active = false;
      calls.push('release');
      callbacks.delete(callback);
    };
  };
  return out;
}

function recordingInputDropFileBackend(): RecordingInputDropFileBackend {
  let listener: ((path: string) => void) | null = null;
  const calls: string[] = [];
  const out = {} as RecordingInputDropFileBackend;
  out.calls = calls;
  out.emit = (path: string) => {
    listener?.(path);
  };
  out.subscribe = (_target: InputTargetHandle, next: (path: string) => void) => {
    calls.push('subscribe');
    listener = next;
    return () => {
      calls.push('release');
      if (listener === next) listener = null;
    };
  };
  return out;
}

function recordingInputFocusBackend(): RecordingInputFocusBackend {
  let onBlur: (() => void) | null = null;
  let onFocus: (() => void) | null = null;
  const calls: string[] = [];
  const out = {} as RecordingInputFocusBackend;
  out.calls = calls;
  out.emitBlur = () => {
    onBlur?.();
  };
  out.emitFocus = () => {
    onFocus?.();
  };
  out.subscribe = (_target: InputTargetHandle, nextFocus: () => void, nextBlur: () => void) => {
    calls.push('subscribe');
    onFocus = nextFocus;
    onBlur = nextBlur;
    return () => {
      calls.push('release');
      if (onFocus === nextFocus) onFocus = null;
      if (onBlur === nextBlur) onBlur = null;
    };
  };
  return out;
}

function recordingInputPointerLockBackend(): RecordingInputPointerLockBackend {
  const calls: string[] = [];
  const out = {} as RecordingInputPointerLockBackend;
  out.calls = calls;
  out.exit = async () => {
    calls.push('exit');
    return { reason: 'ok' };
  };
  out.request = async (_target: InputTargetHandle) => {
    calls.push('request');
    return { reason: 'ok' };
  };
  return out;
}

function recordingScreenChangeBackend(): RecordingScreenChangeBackend {
  const listeners = new Set<(event: ScreenChangeEvent) => void>();
  const calls: string[] = [];
  const out = {} as RecordingScreenChangeBackend;
  out.calls = calls;
  out.emitOrientation = () => {
    for (const listener of listeners) listener(orientationChangeEvent());
  };
  out.subscribe = (listener) => {
    calls.push('subscribe');
    listeners.add(listener);
    return () => listeners.delete(listener);
  };
  return out;
}

// The command under test reads only changedMetrics.orientation, so the event carries that one
// metric group; the affected display is allocated but otherwise unread.
function orientationChangeEvent(): ScreenChangeEvent {
  return {
    changedMetrics: { bounds: false, orientation: true, scaleFactor: false, workArea: false },
    kind: 'ScreenMetricsChanged',
    screen: allocateEntity<ScreenInfo>(),
  };
}

function createTestHost(windowBackend: RecordingWindowBackend = recordingWindowBackend()): TestHost {
  return {
    input: {
      dropFile: recordingInputDropFileBackend(),
      focus: recordingInputFocusBackend(),
      pointerLock: recordingInputPointerLockBackend(),
    },
    screen: { change: recordingScreenChangeBackend() },
    ui: { fullscreen: recordingFullscreenBackend() },
    window: windowBackend,
  };
}

let host: TestHost;

beforeEach(() => {
  host = createTestHost();
});

describe('attachAppWindowRenderContextObserver', () => {
  it('releases the previous render-context observer before holding the next', () => {
    const win = createAppWindow();
    const calls: string[] = [];
    attachAppWindowRenderContextObserver(win, () => calls.push('first'));
    attachAppWindowRenderContextObserver(win, () => calls.push('second'));
    expect(calls).toEqual(['first']);
    detachAppWindowRenderContextObserver(win);
    expect(calls).toEqual(['first', 'second']);
  });
});

describe('attachAppWindowRenderStateObserver', () => {
  it('releases the previous render-state observer before holding the next', () => {
    const win = createAppWindow();
    const calls: string[] = [];
    attachAppWindowRenderStateObserver(win, () => calls.push('first'));
    attachAppWindowRenderStateObserver(win, () => calls.push('second'));
    expect(calls).toEqual(['first']);
    detachAppWindowRenderStateObserver(win);
    expect(calls).toEqual(['first', 'second']);
  });
});

describe('attachWindow', () => {
  it('attaches an existing handle without creating an AppLoop and preserves identity', () => {
    const backend = recordingWindowBackend();
    const seen: { handle: unknown; win: unknown }[] = [];
    backend.attach = (win, handle) => {
      seen.push({ handle, win });
      return true;
    };
    host = createTestHost(backend);
    const win = createAppWindow();
    const handle = { id: 41 };

    expect(attachWindow(host.window, host.window, win, handle, 'host')).toBe(true);
    expect(seen).toEqual([{ handle, win }]);
  });

  it('uses one explicit host for two independently attached windows', () => {
    const backend = recordingWindowBackend();
    const attached: unknown[] = [];
    const closed: unknown[] = [];
    backend.attach = (win) => {
      attached.push(win);
      return true;
    };
    backend.close = (win) => closed.push(win);
    host = createTestHost(backend);
    const first = createAppWindow();
    const second = createAppWindow();

    expect(attachWindow(host.window, host.window, first, { id: 1 }, 'host')).toBe(true);
    expect(attachWindow(host.window, host.window, second, { id: 2 }, 'flight')).toBe(true);
    expect(attached).toEqual([first, second]);
    expect(closeWindow(host.window, first)).toBe(true);
    expect(closeWindow(host.window, first)).toBe(true);
    expect(closed).toEqual([first]);
  });

  it('emits one terminal close when a synchronous native callback and closeWindow converge', () => {
    const backend = recordingWindowBackend();
    backend.close = (win) => notifyWindowClosed(win);
    host = createTestHost(backend);
    const win = createAppWindow();
    let closed = 0;
    let forwarded = 0;
    connectSignal(win.onClose, () => closed++);
    connectSignal(win.onFullscreenChanged, () => forwarded++);
    expect(attachWindow(host.window, host.window, win, { id: 1 }, 'flight')).toBe(true);
    attachWindowFullscreen(host.ui.fullscreen, win);

    expect(closeWindow(host.window, win)).toBe(true);
    notifyWindowClosed(win);
    host.ui.fullscreen.emit(true);
    expect(closed).toBe(1);
    expect(forwarded).toBe(0);
  });

  it('clears terminal state after the same window successfully reattaches', () => {
    const backend = recordingWindowBackend();
    host = createTestHost(backend);
    const win = createAppWindow();
    let closed = 0;
    connectSignal(win.onClose, () => closed++);

    expect(attachWindow(host.window, host.window, win, { id: 1 }, 'host')).toBe(true);
    expect(closeWindow(host.window, win)).toBe(true);
    expect(attachWindow(host.window, host.window, win, { id: 1 }, 'host')).toBe(true);
    expect(closeWindow(host.window, win)).toBe(true);
    expect(closed).toBe(2);
  });

  it('pins close to the host that attached the window', () => {
    const origin = createTestHost();
    const active = createTestHost();
    const win = createAppWindow();

    expect(attachWindow(origin.window, origin.window, win, { id: 1 }, 'host')).toBe(true);
    expect(closeWindow(active.window, win)).toBe(true);

    expect(origin.window.calls).toEqual(['attach:host', 'close']);
    expect(active.window.calls).toEqual([]);
  });
});

describe('attachWindowClose', () => {
  it('emits onClose when the host reports a terminal close', () => {
    const win = createAppWindow();
    let closed = false;
    connectSignal(win.onClose, () => {
      closed = true;
    });
    attachWindowClose(host.window, win);
    host.window.emitClosed();
    expect(closed).toBe(true);
  });

  it('emits onCloseRequest and reports whether it was cancelled to the host', () => {
    const win = createAppWindow();
    let requested = false;
    connectSignal(win.onCloseRequest, () => {
      requested = true;
      cancelSignal(win.onCloseRequest);
    });
    attachWindowClose(host.window, win);

    expect(host.window.emitCloseRequest()).toBe(true);
    expect(requested).toBe(true);
  });
});

describe('attachWindowDropFile', () => {
  it('forwards host-emitted paths to onDropFile', () => {
    const win = createAppWindow();
    let received: string | null = null;
    connectSignal(win.onDropFile, (path) => {
      received = path;
    });
    attachWindowDropFile(host.input.dropFile, win, createHostTarget());
    host.input.dropFile.emit('test.png');

    expect(received).toBe('test.png');
  });

  it('releases the origin provider before attaching a replacement provider', () => {
    const origin = createTestHost();
    const replacement = createTestHost();
    const win = createAppWindow();
    const target = createHostTarget();

    attachWindowDropFile(origin.input.dropFile, win, target);
    attachWindowDropFile(replacement.input.dropFile, win, target);
    detachWindowDropFile(win);

    expect(origin.input.dropFile.calls).toEqual(['subscribe', 'release']);
    expect(replacement.input.dropFile.calls).toEqual(['subscribe', 'release']);
  });

  it('composes the three retained input seams as explicit trait intersections', async () => {
    const targetHost = createTestHost();
    const composedHost: WindowTargetHost = targetHost;
    const target = createHostTarget();
    const win = createAppWindow();

    attachWindowDropFile(composedHost.input.dropFile, win, target);
    attachWindowFocus(composedHost.input.focus, win, target);
    await lockAppInputPointer(composedHost.input.pointerLock, target);

    expect(targetHost.input.dropFile.calls).toEqual(['subscribe']);
    expect(targetHost.input.focus.calls).toEqual(['subscribe']);
    expect(targetHost.input.pointerLock.calls).toEqual(['request']);
    await exitAppInputPointerLock(targetHost.input.pointerLock);
  });
});

describe('attachWindowExpose', () => {
  it('emits onExpose for each host exposure', () => {
    const win = createAppWindow();
    let exposed = 0;
    connectSignal(win.onExpose, () => {
      exposed++;
    });

    attachWindowExpose(host.window, win);
    host.window.emitExpose();
    host.window.emitExpose();

    expect(exposed).toBe(2);
  });

  it('reattaching replaces the previous subscription', () => {
    const win = createAppWindow();
    let exposed = 0;
    connectSignal(win.onExpose, () => {
      exposed++;
    });

    attachWindowExpose(host.window, win);
    attachWindowExpose(host.window, win);
    host.window.emitExpose();

    expect(exposed).toBe(1);
  });
});

describe('attachWindowFocus', () => {
  it('emits onFocusIn from host focus ingress', () => {
    const win = createAppWindow();
    let called = 0;
    connectSignal(win.onFocusIn, () => {
      called++;
    });
    attachWindowFocus(host.input.focus, win, createHostTarget());
    host.input.focus.emitFocus();
    expect(win.focused).toBe(true);
    dispatchWindowFocus(win, { focused: false });
    dispatchWindowFocus(win, { focused: true });
    expect(win.focused).toBe(true);
    expect(called).toBe(2);
  });

  it('emits onFocusOut from host blur ingress', () => {
    const win = createAppWindow();
    let called = false;
    connectSignal(win.onFocusOut, () => {
      called = true;
    });
    attachWindowFocus(host.input.focus, win, createHostTarget());
    host.input.focus.emitBlur();
    expect(called).toBe(true);
  });

  it('releases the origin provider before attaching a replacement provider', () => {
    const origin = createTestHost();
    const replacement = createTestHost();
    const win = createAppWindow();
    const target = createHostTarget();

    attachWindowFocus(origin.input.focus, win, target);
    attachWindowFocus(replacement.input.focus, win, target);
    detachWindowFocus(win);

    expect(origin.input.focus.calls).toEqual(['subscribe', 'release']);
    expect(replacement.input.focus.calls).toEqual(['subscribe', 'release']);
  });
});

describe('attachWindowFullscreen', () => {
  it('mirrors subscribed fullscreen state and emits onFullscreenChanged', () => {
    const win = createAppWindow();
    let called = false;
    connectSignal(win.onFullscreenChanged, () => {
      called = true;
    });
    attachWindowFullscreen(host.ui.fullscreen, win);
    host.ui.fullscreen.emit(true);
    expect(win.fullscreen).toBe(true);
    expect(called).toBe(true);
    expect(host.ui.fullscreen.calls).toEqual(['subscribe']);
  });
});

describe('attachWindowMove', () => {
  it('emits onMove and updates position when the host position changes', () => {
    const win = createAppWindow();
    win.x = 0;
    win.y = 0;
    let moved = false;
    connectSignal(win.onMove, () => {
      moved = true;
    });

    attachWindowMove(host.window, win);
    host.window.emitMove(100, 200);

    expect(moved).toBe(true);
    expect(win.x).toBe(100);
    expect(win.y).toBe(200);
  });

  it('does not emit onMove when position has not changed', () => {
    const win = createAppWindow();
    win.x = 50;
    win.y = 50;
    let moved = false;
    connectSignal(win.onMove, () => {
      moved = true;
    });

    attachWindowMove(host.window, win);
    host.window.emitMove(50, 50);

    expect(moved).toBe(false);
  });
});

describe('attachWindowOrientation', () => {
  it('emits onOrientationChanged on change', () => {
    const win = createAppWindow();
    let called = false;
    connectSignal(win.onOrientationChanged, () => {
      called = true;
    });

    attachWindowOrientation(host.screen.change, win);
    host.screen.change.emitOrientation();
    expect(called).toBe(true);
  });
});

describe('attachWindowResize', () => {
  it('emits onResize and updates dimensions', () => {
    const win = createAppWindow();
    let called = 0;
    connectSignal(win.onResize, () => {
      called++;
    });

    attachWindowResize(host.window, win, createWindowResizeTarget());
    host.window.emitResize(1280, 720, 2);
    dispatchWindowResize(win, { width: 800, height: 600 });
    dispatchWindowScale(win, { devicePixelRatio: 1.5 });

    expect(called).toBe(3);
    expect(win.width).toBe(800);
    expect(win.height).toBe(600);
    expect(win.devicePixelRatio).toBe(1.5);
  });

  it('replaces a previous observer when called again', () => {
    const win = createAppWindow();
    let resized = 0;
    connectSignal(win.onResize, () => resized++);
    attachWindowResize(host.window, win, createWindowResizeTarget());
    attachWindowResize(host.window, win, createWindowResizeTarget());

    host.window.emitResize(320, 240, 1);
    expect(resized).toBe(1);
    expect(win.width).toBe(320);
    expect(win.height).toBe(240);
  });
});

describe('attachWindowState', () => {
  it('mirrors host state and emits each transition once', () => {
    const win = createAppWindow();
    const events: string[] = [];
    connectSignal(win.onMinimize, () => events.push('minimize'));
    connectSignal(win.onMaximize, () => events.push('maximize'));
    connectSignal(win.onRestore, () => events.push('restore'));

    attachWindowState(host.window, win);
    host.window.emitState(true, false);
    host.window.emitState(true, false);
    expect(win.minimized).toBe(true);
    host.window.emitState(false, true);
    expect([win.minimized, win.maximized]).toEqual([false, true]);
    host.window.emitState(false, false);
    expect(events).toEqual(['minimize', 'maximize', 'restore']);
  });

  it('does not repeat a change the app already made', () => {
    const win = createAppWindow();
    let minimized = 0;
    connectSignal(win.onMinimize, () => minimized++);

    attachWindowState(host.window, win);
    minimizeWindow(host.window, win);
    host.window.emitState(true, false);
    expect(minimized).toBe(1);
  });
});

describe('attachWindowVisibility', () => {
  it('emits onDeactivate when page is hidden', () => {
    const win = createAppWindow();
    let called = false;
    connectSignal(win.onDeactivate, () => {
      called = true;
    });

    attachWindowVisibility(host.window, win);
    host.window.emitVisibility(false);

    expect(called).toBe(true);
  });

  it('emits onActivate when page becomes visible', () => {
    const win = createAppWindow();
    let called = false;
    connectSignal(win.onActivate, () => {
      called = true;
    });

    attachWindowVisibility(host.window, win);
    host.window.emitVisibility(true);

    expect(called).toBe(true);
  });
});

describe('centerWindow', () => {
  it('delegates to the backend', () => {
    const backend = recordingWindowBackend();
    host = createTestHost(backend);
    centerWindow(host.window, createAppWindow());
    expect(backend.calls).toContain('center');
  });
});

describe('closeWindow', () => {
  it('closes and emits onClose when not vetoed', () => {
    const backend = recordingWindowBackend();
    host = createTestHost(backend);
    const win = createAppWindow();
    let closed = false;
    connectSignal(win.onClose, () => {
      closed = true;
    });
    expect(closeWindow(host.window, win)).toBe(true);
    expect(backend.calls).toContain('close');
    expect(closed).toBe(true);
  });

  it('aborts and returns false when a listener vetoes', () => {
    const backend = recordingWindowBackend();
    host = createTestHost(backend);
    const win = createAppWindow();
    connectSignal(win.onCloseRequest, () => cancelSignal(win.onCloseRequest));
    expect(closeWindow(host.window, win)).toBe(false);
    expect(backend.calls).not.toContain('close');
  });

  it('closes terminal state once when called repeatedly', () => {
    const win = createAppWindow();
    let closed = 0;
    connectSignal(win.onClose, () => closed++);

    expect(closeWindow(host.window, win)).toBe(true);
    expect(closeWindow(host.window, win)).toBe(true);

    expect(closed).toBe(1);
    expect(host.window.calls).toEqual(['close']);
  });
});

describe('computeWindowDeviceTransform', () => {
  it('writes a uniform devicePixelRatio scale into out', () => {
    const win = createAppWindow();
    win.devicePixelRatio = 3;
    const out = { a: 0, b: 0, c: 0, d: 0, tx: 9, ty: 9 } as unknown as Matrix;
    computeWindowDeviceTransform(win, out);
    expect(out.a).toBe(3);
    expect(out.d).toBe(3);
    expect(out.b).toBe(0);
    expect(out.c).toBe(0);
    expect(out.tx).toBe(0);
    expect(out.ty).toBe(0);
  });

  it('overwrites every field when out already carries stale values (read-before-write)', () => {
    const win = createAppWindow();
    win.devicePixelRatio = 2;
    // out's only input is win (a different object), so out cannot alias an input here; this asserts
    // the read-before-write guarantee by handing the function a fully-populated out it must clobber.
    const out = { a: 99, b: 99, c: 99, d: 99, tx: 99, ty: 99 } as unknown as Matrix;
    computeWindowDeviceTransform(win, out);
    expect(out.a).toBe(2);
    expect(out.b).toBe(0);
    expect(out.c).toBe(0);
    expect(out.d).toBe(2);
    expect(out.tx).toBe(0);
    expect(out.ty).toBe(0);
  });
});

describe('createAppWindow', () => {
  it('types the window signals by their payload, void where there is none', () => {
    const win = createAppWindow();
    expectTypeOf(win.onDropFile).toEqualTypeOf<Signal<string>>();
    expectTypeOf(win.onResize).toEqualTypeOf<Signal<void>>();
    expectTypeOf(win.onCloseRequest).toEqualTypeOf<Signal<void>>();
  });

  it('returns all signals with no side effects', () => {
    const win = createAppWindow();
    expect(EntityRuntimeKey in win).toBe(true);
    expect(win.onActivate).toBeDefined();
    expect(win.onClose).toBeDefined();
    expect(win.onDeactivate).toBeDefined();
    expect(win.onDropFile).toBeDefined();
    expect(win.onFocusIn).toBeDefined();
    expect(win.onFocusOut).toBeDefined();
    expect(win.onFullscreenChanged).toBeDefined();
    expect(win.onMaximize).toBeDefined();
    expect(win.onMinimize).toBeDefined();
    expect(win.onMove).toBeDefined();
    expect(win.onOrientationChanged).toBeDefined();
    expect(win.onRenderContextLost).toBeDefined();
    expect(win.onRenderContextRestored).toBeDefined();
    expect(win.onResize).toBeDefined();
    expect(win.onRestore).toBeDefined();

    let called = false;
    connectSignal(win.onFullscreenChanged, () => {
      called = true;
    });
    host.ui.fullscreen.emit(true);
    expect(called).toBe(false);
  });

  it('initializes dimensions and devicePixelRatio to defaults', () => {
    const win = createAppWindow();
    expect(win.width).toBe(0);
    expect(win.height).toBe(0);
    expect(win.devicePixelRatio).toBe(1);
  });
});

describe('detachAppWindowRenderContextObserver', () => {
  it('runs the held release once and clears the slot', () => {
    const win = createAppWindow();
    let released = 0;
    attachAppWindowRenderContextObserver(win, () => released++);
    detachAppWindowRenderContextObserver(win);
    detachAppWindowRenderContextObserver(win);
    expect(released).toBe(1);
  });
});

describe('detachAppWindowRenderStateObserver', () => {
  it('runs the held release once and clears the slot', () => {
    const win = createAppWindow();
    let released = 0;
    attachAppWindowRenderStateObserver(win, () => released++);
    detachAppWindowRenderStateObserver(win);
    detachAppWindowRenderStateObserver(win);
    expect(released).toBe(1);
  });
});

describe('detachWindowClose', () => {
  it('stops emitting onClose after detach', () => {
    const win = createAppWindow();
    let closed = false;
    connectSignal(win.onClose, () => {
      closed = true;
    });
    attachWindowClose(host.window, win);
    detachWindowClose(win);
    host.window.emitClosed();
    expect(closed).toBe(false);
  });
});

describe('detachWindowDropFile', () => {
  it('releases the host subscription', () => {
    const win = createAppWindow();
    let called = false;
    connectSignal(win.onDropFile, () => {
      called = true;
    });
    attachWindowDropFile(host.input.dropFile, win, createHostTarget());
    detachWindowDropFile(win);
    host.input.dropFile.emit('ignored.txt');

    expect(called).toBe(false);
    expect(host.input.dropFile.calls).toEqual(['subscribe', 'release']);
  });
});

describe('detachWindowExpose', () => {
  it('removes the listener', () => {
    const win = createAppWindow();
    let exposed = 0;
    connectSignal(win.onExpose, () => {
      exposed++;
    });

    attachWindowExpose(host.window, win);
    detachWindowExpose(win);
    host.window.emitExpose();

    expect(exposed).toBe(0);
  });
});

describe('detachWindowFocus', () => {
  it('releases both host event paths', () => {
    const win = createAppWindow();
    let called = false;
    connectSignal(win.onFocusIn, () => {
      called = true;
    });
    attachWindowFocus(host.input.focus, win, createHostTarget());
    detachWindowFocus(win);
    host.input.focus.emitFocus();
    expect(called).toBe(false);
    expect(host.input.focus.calls).toEqual(['subscribe', 'release']);
  });
});

describe('detachWindowFullscreen', () => {
  it('removes the listener', () => {
    const win = createAppWindow();
    let called = false;
    connectSignal(win.onFullscreenChanged, () => {
      called = true;
    });
    attachWindowFullscreen(host.ui.fullscreen, win);
    detachWindowFullscreen(win);
    host.ui.fullscreen.emit(true);
    expect(called).toBe(false);
    expect(host.ui.fullscreen.calls).toEqual(['subscribe', 'release']);
  });
});

describe('detachWindowMove', () => {
  it('removes the listener so onMove no longer fires', () => {
    const win = createAppWindow();
    win.x = 0;
    let moved = false;
    connectSignal(win.onMove, () => {
      moved = true;
    });

    attachWindowMove(host.window, win);
    detachWindowMove(win);
    host.window.emitMove(100, 100);

    expect(moved).toBe(false);
  });
});

describe('detachWindowOrientation', () => {
  it('removes the listener', () => {
    const win = createAppWindow();
    let called = false;
    connectSignal(win.onOrientationChanged, () => {
      called = true;
    });
    attachWindowOrientation(host.screen.change, win);
    detachWindowOrientation(win);
    host.screen.change.emitOrientation();

    expect(called).toBe(false);
  });
});

describe('detachWindowResize', () => {
  it('disconnects the observer', () => {
    const win = createAppWindow();
    attachWindowResize(host.window, win, createWindowResizeTarget());
    detachWindowResize(win);
    host.window.emitResize(640, 480, 2);

    expect(win.width).toBe(0);
    expect(win.height).toBe(0);
  });
});

describe('detachWindowState', () => {
  it('removes the listener', () => {
    const win = createAppWindow();
    let minimized = 0;
    connectSignal(win.onMinimize, () => minimized++);

    attachWindowState(host.window, win);
    detachWindowState(win);
    host.window.emitState(true, false);
    expect(minimized).toBe(0);
    expect(win.minimized).toBe(false);
  });
});

describe('detachWindowVisibility', () => {
  it('removes the listener', () => {
    const win = createAppWindow();
    let called = false;
    connectSignal(win.onDeactivate, () => {
      called = true;
    });

    attachWindowVisibility(host.window, win);
    detachWindowVisibility(win);
    host.window.emitVisibility(false);

    expect(called).toBe(false);
  });
});

describe('dispatchWindowFocus', () => {
  it('updates the focus mirror and emits the matching portable signal', () => {
    const win = createAppWindow();
    const events: string[] = [];
    connectSignal(win.onFocusIn, () => events.push('in'));
    connectSignal(win.onFocusOut, () => events.push('out'));
    dispatchWindowFocus(win, { focused: true });
    dispatchWindowFocus(win, { focused: false });
    expect(win.focused).toBe(false);
    expect(events).toEqual(['in', 'out']);
  });
});

describe('dispatchWindowResize', () => {
  it('updates logical content size and emits resize once', () => {
    const win = createAppWindow();
    let resized = 0;
    connectSignal(win.onResize, () => resized++);
    dispatchWindowResize(win, { height: 360, width: 640 });
    expect([win.width, win.height, resized]).toEqual([640, 360, 1]);
  });
});

describe('dispatchWindowScale', () => {
  it('updates device scale and emits resize once', () => {
    const win = createAppWindow();
    let resized = 0;
    connectSignal(win.onResize, () => resized++);
    dispatchWindowScale(win, { devicePixelRatio: 2 });
    expect([win.devicePixelRatio, resized]).toEqual([2, 1]);
  });
});

describe('disposeAppWindow', () => {
  it('runs all teardown so attached observers stop firing', () => {
    const win = createAppWindow();
    attachWindowResize(host.window, win, createWindowResizeTarget());
    attachWindowFullscreen(host.ui.fullscreen, win);

    disposeAppWindow(win);

    host.window.emitResize(640, 480, 2);
    expect(win.width).toBe(0);
    let called = false;
    connectSignal(win.onFullscreenChanged, () => {
      called = true;
    });
    host.ui.fullscreen.emit(true);
    expect(called).toBe(false);
    expect(host.ui.fullscreen.calls).toEqual(['subscribe', 'release']);
  });
});

describe('exitAppInputPointerLock', () => {
  it('delegates to the input pointer-lock command capability', async () => {
    await expect(exitAppInputPointerLock(host.input.pointerLock)).resolves.toEqual({ reason: 'ok' });
    expect(host.input.pointerLock.calls).toEqual(['exit']);
  });

  it.each(['api-unavailable', 'operation-failed'] satisfies InputPointerLockExitOutcome['reason'][])(
    'retains the request origin after %s so exit can be retried',
    async (reason) => {
      const origin = createTestHost();
      const active = createTestHost();
      let attempts = 0;
      origin.input.pointerLock.exit = async () => {
        attempts++;
        origin.input.pointerLock.calls.push(`exit:${attempts}`);
        return attempts === 1 ? { reason } : { reason: 'ok' };
      };

      await lockAppInputPointer(origin.input.pointerLock, createHostTarget());
      await expect(exitAppInputPointerLock(active.input.pointerLock)).resolves.toEqual({ reason });
      await expect(exitAppInputPointerLock(active.input.pointerLock)).resolves.toEqual({ reason: 'ok' });

      expect(origin.input.pointerLock.calls).toEqual(['request', 'exit:1', 'exit:2']);
      expect(active.input.pointerLock.calls).toEqual([]);
    },
  );

  it('keeps backend defects visible and retains the origin for retry', async () => {
    const origin = createTestHost();
    const active = createTestHost();
    let attempts = 0;
    origin.input.pointerLock.exit = async () => {
      attempts++;
      origin.input.pointerLock.calls.push(`exit:${attempts}`);
      if (attempts === 1) throw new Error('busy');
      return { reason: 'ok' };
    };

    await lockAppInputPointer(origin.input.pointerLock, createHostTarget());
    await expect(exitAppInputPointerLock(active.input.pointerLock)).rejects.toThrow('busy');
    await expect(exitAppInputPointerLock(active.input.pointerLock)).resolves.toEqual({ reason: 'ok' });

    expect(origin.input.pointerLock.calls).toEqual(['request', 'exit:1', 'exit:2']);
    expect(active.input.pointerLock.calls).toEqual([]);
  });
});

describe('exitAppWindowFullscreen', () => {
  it('delegates to the fullscreen capability', async () => {
    await expect(exitAppWindowFullscreen(host.ui.fullscreen)).resolves.toBe(true);
    expect(host.ui.fullscreen.calls).toEqual(['exit']);
  });
});

describe('flashWindowFrame', () => {
  it('delegates to the backend', () => {
    const backend = recordingWindowBackend();
    host = createTestHost(backend);
    const win = createAppWindow();
    flashWindowFrame(host.window, win);
    expect(backend.calls).toContain('flashWindowFrame');
  });
});

describe('focusWindow', () => {
  it('marks focused and delegates to the backend', () => {
    const backend = recordingWindowBackend();
    host = createTestHost(backend);
    const win = createAppWindow();
    focusWindow(host.window, win);
    expect(win.focused).toBe(true);
    expect(backend.calls).toContain('focus');
  });
});

describe('getWindowBounds', () => {
  it('fills the out bounds from the backend', () => {
    host = createTestHost();
    const out = { x: 0, y: 0, width: 0, height: 0 };
    getWindowBounds(host.window, createAppWindow(), out);
    expect(out.width).toBe(3);
    expect(host.window.calls).toEqual(['getBounds']);
  });
});

describe('getWindowFocusState', () => {
  it('reads the provider before any event and preserves absence', () => {
    const win = createAppWindow();
    const backend = recordingWindowBackend();
    expect(getWindowFocusState(backend, win)).toBeNull();
    expect(getWindowFocusState({ ...backend, isFocused: () => true }, win)).toBe(true);
    expect(getWindowFocusState({ ...backend, isFocused: () => null }, win)).toBeNull();
  });
});

describe('getWindowFullscreenState', () => {
  it('reads the provider before any event and preserves absence', () => {
    const win = createAppWindow();
    const backend = recordingWindowBackend();
    expect(getWindowFullscreenState(backend, win)).toBeNull();
    expect(getWindowFullscreenState({ ...backend, isFullscreen: () => true }, win)).toBe(true);
    expect(getWindowFullscreenState({ ...backend, isFullscreen: () => null }, win)).toBeNull();
  });
});

describe('getWindowMaximizedState', () => {
  it('reads the provider before any event and preserves absence', () => {
    const win = createAppWindow();
    const backend = recordingWindowBackend();
    expect(getWindowMaximizedState(backend, win)).toBeNull();
    expect(getWindowMaximizedState({ ...backend, isMaximized: () => true }, win)).toBe(true);
    expect(getWindowMaximizedState({ ...backend, isMaximized: () => null }, win)).toBeNull();
  });
});

describe('getWindowMinimizedState', () => {
  it('reads the provider before any event and preserves absence', () => {
    const win = createAppWindow();
    const backend = recordingWindowBackend();
    expect(getWindowMinimizedState(backend, win)).toBeNull();
    expect(getWindowMinimizedState({ ...backend, isMinimized: () => true }, win)).toBe(true);
    expect(getWindowMinimizedState({ ...backend, isMinimized: () => null }, win)).toBeNull();
  });
});

describe('getWindowScreenId', () => {
  it('reads the provider before any event and preserves absence', () => {
    const win = createAppWindow();
    const backend = recordingWindowBackend();
    expect(getWindowScreenId(backend, win)).toBeNull();
    expect(getWindowScreenId({ ...backend, getScreenId: () => 0 }, win)).toBe(0);
    expect(getWindowScreenId({ ...backend, getScreenId: () => null }, win)).toBeNull();
  });
});

describe('hideWindow', () => {
  it('marks not visible and delegates to the backend', () => {
    const backend = recordingWindowBackend();
    host = createTestHost(backend);
    const win = createAppWindow();
    hideWindow(host.window, win);
    expect(win.visible).toBe(false);
    expect(backend.calls).toContain('hide');
  });
});

describe('initializeAppWindow', () => {
  it('is the construction initializer of createAppWindow', () => {
    expect(typeof initializeAppWindow).toBe('function');
  });
});

describe('lockAppInputPointer', () => {
  it('passes the opaque target to the pointer-lock command capability', async () => {
    const target = createHostTarget();
    await expect(lockAppInputPointer(host.input.pointerLock, target)).resolves.toEqual({ reason: 'ok' });
    expect(host.input.pointerLock.calls).toEqual(['request']);
    await exitAppInputPointerLock(host.input.pointerLock);
  });

  it('exits through the successful request origin after a different host becomes active', async () => {
    const origin = createTestHost();
    const active = createTestHost();

    await lockAppInputPointer(origin.input.pointerLock, createHostTarget());
    await exitAppInputPointerLock(active.input.pointerLock);

    expect(origin.input.pointerLock.calls).toEqual(['request', 'exit']);
    expect(active.input.pointerLock.calls).toEqual([]);
  });

  it.each([
    'api-unavailable',
    'denied',
    'operation-failed',
    'target-not-found',
  ] satisfies InputPointerLockRequestOutcome['reason'][])(
    'does not replace a successful origin after %s',
    async (reason) => {
      const origin = createTestHost();
      const declined = createTestHost();
      const active = createTestHost();
      declined.input.pointerLock.request = async () => {
        declined.input.pointerLock.calls.push(`request:${reason}`);
        return { reason };
      };

      await lockAppInputPointer(origin.input.pointerLock, createHostTarget());
      await expect(lockAppInputPointer(declined.input.pointerLock, createHostTarget())).resolves.toEqual({
        reason,
      });
      await exitAppInputPointerLock(active.input.pointerLock);

      expect(origin.input.pointerLock.calls).toEqual(['request', 'exit']);
      expect(declined.input.pointerLock.calls).toEqual([`request:${reason}`]);
      expect(active.input.pointerLock.calls).toEqual([]);
    },
  );

  it('keeps backend defects visible without replacing a successful origin', async () => {
    const origin = createTestHost();
    const rejected = createTestHost();
    const active = createTestHost();
    rejected.input.pointerLock.request = async () => {
      rejected.input.pointerLock.calls.push('request:rejected');
      throw new Error('defect');
    };

    await lockAppInputPointer(origin.input.pointerLock, createHostTarget());
    await expect(lockAppInputPointer(rejected.input.pointerLock, createHostTarget())).rejects.toThrow('defect');
    await exitAppInputPointerLock(active.input.pointerLock);

    expect(origin.input.pointerLock.calls).toEqual(['request', 'exit']);
    expect(rejected.input.pointerLock.calls).toEqual(['request:rejected']);
    expect(active.input.pointerLock.calls).toEqual([]);
  });

  it('replaces the request origin only after a later success', async () => {
    const origin = createTestHost();
    const replacement = createTestHost();
    const active = createTestHost();

    await lockAppInputPointer(origin.input.pointerLock, createHostTarget());
    await lockAppInputPointer(replacement.input.pointerLock, createHostTarget());
    await exitAppInputPointerLock(active.input.pointerLock);

    expect(origin.input.pointerLock.calls).toEqual(['request']);
    expect(replacement.input.pointerLock.calls).toEqual(['request', 'exit']);
    expect(active.input.pointerLock.calls).toEqual([]);
  });
});

describe('maximizeWindow', () => {
  it('sets maximized and emits onMaximize once', () => {
    const backend = recordingWindowBackend();
    host = createTestHost(backend);
    const win = createAppWindow();
    let count = 0;
    connectSignal(win.onMaximize, () => count++);
    maximizeWindow(host.window, win);
    maximizeWindow(host.window, win);
    expect(win.maximized).toBe(true);
    expect(count).toBe(1);
    expect(backend.calls).toContain('maximize');
  });
});

describe('minimizeWindow', () => {
  it('sets minimized and emits onMinimize', () => {
    const backend = recordingWindowBackend();
    host = createTestHost(backend);
    const win = createAppWindow();
    let called = false;
    connectSignal(win.onMinimize, () => {
      called = true;
    });
    minimizeWindow(host.window, win);
    expect(win.minimized).toBe(true);
    expect(called).toBe(true);
  });
});

describe('notifyWindowClosed', () => {
  it('emits once before draining application observers, then remains idempotent', () => {
    const win = createAppWindow();
    const order: string[] = [];
    let forwarded = 0;
    connectSignal(win.onFullscreenChanged, () => forwarded++);
    attachWindowFullscreen(host.ui.fullscreen, win);
    connectSignal(win.onClose, () => {
      order.push('close');
      host.ui.fullscreen.emit(true);
      order.push(`observer:${forwarded}`);
    });

    notifyWindowClosed(win);
    host.ui.fullscreen.emit(true);
    notifyWindowClosed(win);

    expect(order).toEqual(['close', 'observer:1']);
    expect(forwarded).toBe(1);
  });

  it('still drains application observers when a terminal listener throws', () => {
    const win = createAppWindow();
    let forwarded = 0;
    connectSignal(win.onFullscreenChanged, () => forwarded++);
    attachWindowFullscreen(host.ui.fullscreen, win);
    connectSignal(win.onClose, () => {
      throw new Error('close listener failed');
    });

    expect(() => notifyWindowClosed(win)).toThrow('close listener failed');
    host.ui.fullscreen.emit(true);
    expect(() => notifyWindowClosed(win)).not.toThrow();

    expect(forwarded).toBe(0);
  });
});

describe('openWindow', () => {
  it('applies options to the entity and delegates to the backend', () => {
    const backend = recordingWindowBackend();
    host = createTestHost(backend);
    const win = createAppWindow();
    expect(
      openWindow(host.window, host.window, win, {
        title: 'Game',
        width: 640,
        height: 480,
        alwaysOnTop: true,
        frame: false,
      }),
    ).toBe(true);
    expect(win.title).toBe('Game');
    expect(win.width).toBe(640);
    expect(win.alwaysOnTop).toBe(true);
    expect(win.frame).toBe(false);
    expect(backend.calls).toContain('open:Game');
  });

  it('centers the window after open when center option is true', () => {
    const backend = recordingWindowBackend();
    host = createTestHost(backend);
    const win = createAppWindow();
    openWindow(host.window, host.window, win, { title: 'Centered', center: true });
    expect(backend.calls.filter((call) => call === 'center')).toHaveLength(1);
  });

  it('does not center when center option is not set', () => {
    const backend = recordingWindowBackend();
    host = createTestHost(backend);
    const win = createAppWindow();
    openWindow(host.window, host.window, win, { title: 'Normal' });
    expect(backend.calls).not.toContain('center');
  });

  it('re-arms terminal close and observer disposal after a successful reopen', () => {
    const backend = recordingWindowBackend();
    host = createTestHost(backend);
    const win = createAppWindow();
    let closed = 0;
    let forwarded = 0;
    connectSignal(win.onClose, () => closed++);
    connectSignal(win.onFullscreenChanged, () => forwarded++);

    expect(openWindow(host.window, host.window, win)).toBe(true);
    attachWindowFullscreen(host.ui.fullscreen, win);
    expect(closeWindow(host.window, win)).toBe(true);
    host.ui.fullscreen.emit(true);
    expect(forwarded).toBe(0);

    expect(openWindow(host.window, host.window, win)).toBe(true);
    attachWindowFullscreen(host.ui.fullscreen, win);
    host.ui.fullscreen.emit(true);
    expect(forwarded).toBe(1);
    expect(closeWindow(host.window, win)).toBe(true);
    host.ui.fullscreen.emit(true);

    expect(closed).toBe(2);
    expect(forwarded).toBe(1);
  });

  it('releases through the origin host after a different host becomes active', () => {
    const calls: string[] = [];
    const origin = createTestHost();
    origin.window.close = () => {
      calls.push('origin:close');
    };
    origin.window.open = () => {
      calls.push('origin:open');
      return true;
    };
    const active = createTestHost();
    active.window.close = () => {
      calls.push('active:close');
    };
    const win = createAppWindow();
    let closed = 0;
    connectSignal(win.onClose, () => closed++);

    expect(openWindow(origin.window, origin.window, win)).toBe(true);
    expect(closeWindow(active.window, win)).toBe(true);

    expect(calls).toEqual(['origin:open', 'origin:close']);
    expect(closed).toBe(1);
  });
});

describe('prepareElementForInput', () => {
  it('passes the opaque target to the explicit input preparation capability', () => {
    const prepare = vi.fn();
    const backend = {} as HostInputTargetCapability;
    backend.prepare = prepare;
    const target = (() => {
      return allocateEntity<InputTargetHandle>();
    })();

    prepareElementForInput({ input: { target: backend } }.input.target, target);

    expect(prepare).toHaveBeenCalledOnce();
    expect(prepare).toHaveBeenCalledWith(target);
  });
});

describe('requestAppWindowFullscreen', () => {
  it('passes the opaque target to the fullscreen capability', async () => {
    const target = allocateEntity<FullscreenTargetHandle>();
    target.__brand = 'FullscreenTargetHandle' as const;
    await expect(requestAppWindowFullscreen(host.ui.fullscreen, target)).resolves.toBe(true);
    expect(host.ui.fullscreen.calls).toEqual(['request']);
  });
});

describe('requestWindowAttention', () => {
  it('delegates to the backend', () => {
    const backend = recordingWindowBackend();
    host = createTestHost(backend);
    requestWindowAttention(host.window, createAppWindow(), true);
    expect(backend.calls).toContain('requestAttention:true');
  });
});

describe('requestWindowClose', () => {
  it('returns true when not vetoed', () => {
    host = createTestHost();
    expect(requestWindowClose(createAppWindow())).toBe(true);
  });

  it('returns false when a listener vetoes', () => {
    const win = createAppWindow();
    connectSignal(win.onCloseRequest, () => cancelSignal(win.onCloseRequest));
    expect(requestWindowClose(win)).toBe(false);
  });
});

describe('restoreWindow', () => {
  it('clears minimized/maximized and emits onRestore', () => {
    const backend = recordingWindowBackend();
    host = createTestHost(backend);
    const win = createAppWindow();
    maximizeWindow(host.window, win);
    let restored = false;
    connectSignal(win.onRestore, () => {
      restored = true;
    });
    restoreWindow(host.window, win);
    expect(win.maximized).toBe(false);
    expect(restored).toBe(true);
    expect(backend.calls).toContain('restore');
  });
});

describe('setWindowAlwaysOnTop', () => {
  it('sets state and delegates', () => {
    const backend = recordingWindowBackend();
    host = createTestHost(backend);
    const win = createAppWindow();
    setWindowAlwaysOnTop(host.window, win, true);
    expect(win.alwaysOnTop).toBe(true);
    expect(backend.calls).toContain('setAlwaysOnTop:true');
  });
});

describe('setWindowContentProtection', () => {
  it('delegates to the backend', () => {
    const backend = recordingWindowBackend();
    host = createTestHost(backend);
    const win = createAppWindow();
    setWindowContentProtection(host.window, win, true);
    expect(backend.calls).toContain('setContentProtection:true');
  });
});

describe('setWindowExclusiveFullscreen', () => {
  it('enters fullscreen once when the host applies the mode', () => {
    const win = createAppWindow();
    let changed = 0;
    connectSignal(win.onFullscreenChanged, () => changed++);
    const mode = createTestScreenMode(1920, 1080);

    expect(setWindowExclusiveFullscreen(host.window, win, 2, mode)).toBe(true);
    expect(setWindowExclusiveFullscreen(host.window, win, 2, mode)).toBe(true);
    expect(win.fullscreen).toBe(true);
    expect(changed).toBe(1);
    expect(host.window.calls).toContain('setExclusiveFullscreen:2:1920x1080');
  });

  it('changes nothing when refused or unsupported', () => {
    const win = createAppWindow();
    const mode = createTestScreenMode(0, 0);

    expect(setWindowExclusiveFullscreen(host.window, win, -1, mode)).toBe(false);
    expect(setWindowExclusiveFullscreen({ setFullscreen: () => {} }, win, 2, mode)).toBe(false);
    expect(win.fullscreen).toBe(false);
  });
});

describe('setWindowFrame', () => {
  it('records the frame and delegates', () => {
    const backend = recordingWindowBackend();
    host = createTestHost(backend);
    const win = createAppWindow();
    expect(win.frame).toBe(true);
    setWindowFrame(host.window, win, false);
    expect(win.frame).toBe(false);
    expect(backend.calls).toEqual(['setFrame:false']);
  });
});

describe('setWindowFullscreen', () => {
  it('sets state and emits onFullscreenChanged once', () => {
    const backend = recordingWindowBackend();
    host = createTestHost(backend);
    const win = createAppWindow();
    let count = 0;
    connectSignal(win.onFullscreenChanged, () => count++);
    setWindowFullscreen(host.window, win, true);
    setWindowFullscreen(host.window, win, true);
    expect(win.fullscreen).toBe(true);
    expect(count).toBe(1);
  });
});

describe('setWindowHasShadow', () => {
  it('delegates to the backend', () => {
    const backend = recordingWindowBackend();
    host = createTestHost(backend);
    const win = createAppWindow();
    setWindowHasShadow(host.window, win, false);
    expect(backend.calls).toContain('setHasShadow:false');
  });
});

describe('setWindowIcon', () => {
  it('sets the icon and delegates', () => {
    const backend = recordingWindowBackend();
    host = createTestHost(backend);
    const win = createAppWindow();
    setWindowIcon(host.window, win, 'icon.png');
    expect(win.icon).toBe('icon.png');
    expect(backend.calls).toContain('setIcon:icon.png');
  });
});

describe('setWindowIconPixels', () => {
  it('delegates exactly sized pixels', () => {
    const win = createAppWindow();

    expect(setWindowIconPixels(host.window, win, 2, 3, new Uint8Array(24))).toBe(true);
    expect(host.window.calls).toContain('setIconPixels:2x3:24');
  });

  it('refuses a wrong length, a non-positive or fractional size and an absent host', () => {
    const win = createAppWindow();

    expect(setWindowIconPixels(host.window, win, 2, 3, new Uint8Array(23))).toBe(false);
    expect(setWindowIconPixels(host.window, win, 0, 3, new Uint8Array(0))).toBe(false);
    expect(setWindowIconPixels(host.window, win, 1.5, 2, new Uint8Array(12))).toBe(false);
    expect(setWindowIconPixels({ setTitle: () => {} }, win, 1, 1, new Uint8Array(4))).toBe(false);
    expect(host.window.calls.some((call) => call.startsWith('setIconPixels'))).toBe(false);
  });
});

describe('setWindowMaximumSize', () => {
  it('sets constraints and delegates', () => {
    const backend = recordingWindowBackend();
    host = createTestHost(backend);
    const win = createAppWindow();
    setWindowMaximumSize(host.window, win, 1920, 1080);
    expect(win.maxWidth).toBe(1920);
    expect(win.maxHeight).toBe(1080);
    expect(backend.calls).toContain('setMaximumSize:1920,1080');
  });
});

describe('setWindowMenuBarVisible', () => {
  it('delegates to the backend', () => {
    const backend = recordingWindowBackend();
    host = createTestHost(backend);
    setWindowMenuBarVisible(host.window, createAppWindow(), false);
    expect(backend.calls).toContain('setMenuBarVisible:false');
  });
});

describe('setWindowMinimumSize', () => {
  it('sets constraints and delegates', () => {
    const backend = recordingWindowBackend();
    host = createTestHost(backend);
    const win = createAppWindow();
    setWindowMinimumSize(host.window, win, 320, 240);
    expect(win.minWidth).toBe(320);
    expect(win.minHeight).toBe(240);
  });
});

describe('setWindowOpacity', () => {
  it('sets opacity and delegates', () => {
    const backend = recordingWindowBackend();
    host = createTestHost(backend);
    const win = createAppWindow();
    setWindowOpacity(host.window, win, 0.5);
    expect(win.opacity).toBe(0.5);
    expect(backend.calls).toContain('setOpacity:0.5');
  });
});

describe('setWindowParent', () => {
  it('delegates to the backend with null', () => {
    const backend = recordingWindowBackend();
    host = createTestHost(backend);
    setWindowParent(host.window, createAppWindow(), null);
    expect(backend.calls).toContain('setParent:null');
  });
});

describe('setWindowPosition', () => {
  it('sets position and emits onMove', () => {
    const backend = recordingWindowBackend();
    host = createTestHost(backend);
    const win = createAppWindow();
    let moved = false;
    connectSignal(win.onMove, () => {
      moved = true;
    });
    setWindowPosition(host.window, win, 100, 50);
    expect(win.x).toBe(100);
    expect(win.y).toBe(50);
    expect(moved).toBe(true);
  });
});

describe('setWindowProgress', () => {
  it('delegates to the backend', () => {
    const backend = recordingWindowBackend();
    host = createTestHost(backend);
    setWindowProgress(host.window, createAppWindow(), 0.25);
    expect(backend.calls).toContain('setProgress:0.25');
  });
});

describe('setWindowResizable', () => {
  it('sets state and delegates', () => {
    const backend = recordingWindowBackend();
    host = createTestHost(backend);
    const win = createAppWindow();
    setWindowResizable(host.window, win, false);
    expect(win.resizable).toBe(false);
    expect(backend.calls).toContain('setResizable:false');
  });
});

describe('setWindowSize', () => {
  it('sets size and emits onResize', () => {
    const backend = recordingWindowBackend();
    host = createTestHost(backend);
    const win = createAppWindow();
    let resized = false;
    connectSignal(win.onResize, () => {
      resized = true;
    });
    setWindowSize(host.window, win, 800, 600);
    expect(win.width).toBe(800);
    expect(win.height).toBe(600);
    expect(resized).toBe(true);
  });
});

describe('setWindowSkipTaskbar', () => {
  it('sets state and delegates', () => {
    const backend = recordingWindowBackend();
    host = createTestHost(backend);
    const win = createAppWindow();
    setWindowSkipTaskbar(host.window, win, true);
    expect(win.skipTaskbar).toBe(true);
    expect(backend.calls).toContain('setSkipTaskbar:true');
  });
});

describe('setWindowTitle', () => {
  it('sets the title and delegates', () => {
    const backend = recordingWindowBackend();
    host = createTestHost(backend);
    const win = createAppWindow();
    setWindowTitle(host.window, win, 'My App');
    expect(win.title).toBe('My App');
    expect(backend.calls).toContain('setTitle:My App');
  });
});
describe('showWindow', () => {
  it('marks visible and delegates to the backend', () => {
    const backend = recordingWindowBackend();
    host = createTestHost(backend);
    const win = createAppWindow();
    hideWindow(host.window, win);
    showWindow(host.window, win);
    expect(win.visible).toBe(true);
    expect(backend.calls).toContain('show');
  });
});
