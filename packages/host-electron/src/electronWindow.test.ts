import { createAppWindow } from '@flighthq/app';
import { connectSignal } from '@flighthq/signals/contract';

import {
  electronHostWindow,
  electronHostWindowAppearance,
  electronHostWindowAttach,
  electronHostWindowAttention,
  electronHostWindowContentProtection,
  electronHostWindowFocus,
  electronHostWindowFullscreen,
  electronHostWindowGeometry,
  electronHostWindowHierarchy,
  electronHostWindowLifecycle,
  electronHostWindowProgress,
  electronHostWindowShadow,
  electronHostWindowShell,
  electronHostWindowSizeConstraints,
  electronHostWindowState,
  electronHostWindowVisibility,
  electronHostWindowZOrder,
  getAppWindowForElectronId,
  getElectronBrowserWindow,
  getElectronWindowId,
  resetElectronHostWindowForTest,
} from './electronWindow.ts';
import type { ElectronApi, ElectronBrowserWindowOptions, ElectronRectangle } from './types/index.ts';

interface FakeBrowserWindow {
  id: number;
  options: ElectronBrowserWindowOptions;
  calls: { method: string; args: unknown[] }[];
  bounds: ElectronRectangle;
  minimized: boolean;
  fire(event: string): void;
  listenerCount(event: string): number;
}

function fakeElectron(): { electron: ElectronApi; created: FakeBrowserWindow[] } {
  const created: FakeBrowserWindow[] = [];
  let nextId = 1;
  class FakeWindow {
    id = nextId++;
    options: ElectronBrowserWindowOptions;
    calls: { method: string; args: unknown[] }[] = [];
    bounds: ElectronRectangle = { x: 0, y: 0, width: 0, height: 0 };
    minimized = false;
    listeners = new Map<string, (() => void)[]>();
    constructor(options?: ElectronBrowserWindowOptions) {
      this.options = options ?? {};
      created.push(this as unknown as FakeBrowserWindow);
    }
    record(method: string, ...args: unknown[]) {
      this.calls.push({ method, args });
    }
    setTitle(title: string) {
      this.record('setTitle', title);
    }
    setPosition(x: number, y: number) {
      this.record('setPosition', x, y);
    }
    setSize(width: number, height: number) {
      this.record('setSize', width, height);
    }
    getBounds() {
      return this.bounds;
    }
    minimize() {
      this.record('minimize');
    }
    maximize() {
      this.record('maximize');
    }
    unmaximize() {
      this.record('unmaximize');
    }
    restore() {
      this.record('restore');
    }
    isFocused() {
      return true;
    }
    isFullScreen() {
      return false;
    }
    isMinimized() {
      return this.minimized;
    }
    isMaximized() {
      return false;
    }
    focus() {
      this.record('focus');
    }
    show() {
      this.record('show');
    }
    hide() {
      this.record('hide');
    }
    center() {
      this.record('center');
    }
    setResizable(flag: boolean) {
      this.record('setResizable', flag);
    }
    setAlwaysOnTop(flag: boolean) {
      this.record('setAlwaysOnTop', flag);
    }
    setMinimumSize(width: number, height: number) {
      this.record('setMinimumSize', width, height);
    }
    setMaximumSize(width: number, height: number) {
      this.record('setMaximumSize', width, height);
    }
    setFullScreen(flag: boolean) {
      this.record('setFullScreen', flag);
    }
    setIcon(icon: unknown) {
      this.record('setIcon', icon);
    }
    setOpacity(opacity: number) {
      this.record('setOpacity', opacity);
    }
    setProgressBar(progress: number) {
      this.record('setProgressBar', progress);
    }
    flashFrame(flag: boolean) {
      this.record('flashFrame', flag);
    }
    setSkipTaskbar(skip: boolean) {
      this.record('setSkipTaskbar', skip);
    }
    setMenuBarVisibility(visible: boolean) {
      this.record('setMenuBarVisibility', visible);
    }
    setParentWindow(parent: unknown) {
      this.record('setParentWindow', parent);
    }
    close() {
      this.record('close');
    }
    on(event: string, cb: () => void) {
      const list = this.listeners.get(event) ?? [];
      list.push(cb);
      this.listeners.set(event, list);
    }
    off(event: string, cb: () => void) {
      const list = this.listeners.get(event) ?? [];
      this.listeners.set(
        event,
        list.filter((listener) => listener !== cb),
      );
    }
    fire(event: string) {
      for (const cb of this.listeners.get(event) ?? []) cb();
    }
    listenerCount(event: string) {
      return this.listeners.get(event)?.length ?? 0;
    }
  }
  const electron = {
    BrowserWindow: FakeWindow,
    screen: { getDisplayMatching: (bounds: { x: number }) => ({ id: bounds.x === 500 ? 42 : 7 }) },
  } as unknown as ElectronApi;
  return { electron, created };
}

beforeEach(() => resetElectronHostWindowForTest());

describe('electronHostWindow', () => {
  it('adapter-roster axis: publishes every window capability and P1 operation without false omissions', () => {
    const { electron } = fakeElectron();
    const backend = electronHostWindow(electron);

    expect(Object.keys(backend).sort()).toEqual([
      'appearance',
      'attach',
      'attention',
      'contentProtection',
      'focus',
      'fullscreen',
      'geometry',
      'hierarchy',
      'lifecycle',
      'progress',
      'shadow',
      'shell',
      'sizeConstraints',
      'state',
      'visibility',
      'zOrder',
    ]);
    const operations = Object.values(backend).flatMap((capability) => Object.keys(capability ?? {}));
    expect(operations).toEqual(
      expect.arrayContaining([
        'center',
        'close',
        'flashWindowFrame',
        'focus',
        'getBounds',
        'hide',
        'maximize',
        'minimize',
        'open',
        'requestAttention',
        'restore',
        'setAlwaysOnTop',
        'setContentProtection',
        'setFullscreen',
        'setHasShadow',
        'setIcon',
        'setMaximumSize',
        'setMenuBarVisible',
        'setMinimumSize',
        'setOpacity',
        'setParent',
        'setPosition',
        'setProgress',
        'setResizable',
        'setSize',
        'setSkipTaskbar',
        'setTitle',
        'show',
      ]),
    );
  });

  it('open creates a BrowserWindow and forwards commands to it', () => {
    const { electron, created } = fakeElectron();
    const backend = electronHostWindow(electron);
    const win = createAppWindow();
    expect(backend.lifecycle!.open(win, { title: 'Flight', width: 640, height: 480 })).toBe(true);
    expect(created).toHaveLength(1);
    expect(created[0].options.title).toBe('Flight');
    backend.appearance!.setTitle(win, 'Renamed');
    expect(created[0].calls).toContainEqual({ method: 'setTitle', args: ['Renamed'] });
  });

  it('reads native state before the first window event', () => {
    const { electron, created } = fakeElectron();
    const backend = electronHostWindow(electron);
    const win = createAppWindow();
    expect(backend.focus.isFocused?.(win)).toBeNull();
    backend.lifecycle.open(win, {});
    created[0].bounds = { x: 500, y: 0, width: 200, height: 100 };
    expect(backend.geometry.getScreenId?.(win)).toBe(42);
    expect(backend.focus.isFocused?.(win)).toBe(true);
    expect(backend.fullscreen.isFullscreen?.(win)).toBe(false);
    expect(backend.state.isMaximized?.(win)).toBe(false);
    expect(backend.state.isMinimized?.(win)).toBe(false);
  });

  it('getBounds reads from the BrowserWindow into out', () => {
    const { electron, created } = fakeElectron();
    const backend = electronHostWindow(electron);
    const win = createAppWindow();
    backend.lifecycle!.open(win, {});
    created[0].bounds = { x: 10, y: 20, width: 300, height: 400 };
    const out = { x: 0, y: 0, width: 0, height: 0 };
    const result = backend.geometry!.getBounds(win, out);
    expect(result).toBe(out);
    expect(out).toEqual({ x: 10, y: 20, width: 300, height: 400 });
  });

  it('getBounds falls back to the entity when no window is mapped', () => {
    const { electron } = fakeElectron();
    const backend = electronHostWindow(electron);
    const win = createAppWindow();
    win.x = 5;
    win.y = 6;
    win.width = 70;
    win.height = 80;
    const out = { x: 0, y: 0, width: 0, height: 0 };
    backend.geometry!.getBounds(win, out);
    expect(out).toEqual({ x: 5, y: 6, width: 70, height: 80 });
  });

  it('forwards an OS minimize event to the entity and emits onMinimize', () => {
    const { electron, created } = fakeElectron();
    const backend = electronHostWindow(electron);
    const win = createAppWindow();
    backend.lifecycle!.open(win, {});
    let emitted = false;
    connectSignal(win.onMinimize, () => {
      emitted = true;
    });
    created[0].fire('minimize');
    expect(win.minimized).toBe(true);
    expect(emitted).toBe(true);
  });

  it('attaches an existing BrowserWindow with stable identity and no duplicate listeners', () => {
    const { electron, created } = fakeElectron();
    const native = new electron.BrowserWindow({ title: 'Existing' }) as unknown as FakeBrowserWindow;
    const backend = electronHostWindow(electron);
    const win = createAppWindow();

    expect(backend.attach!.attach(win, native, 'host')).toBe(true);
    expect(backend.attach!.attach(win, native, 'host')).toBe(true);
    expect(backend.attach!.attach(createAppWindow(), native, 'host')).toBe(false);
    expect(created).toHaveLength(1);
    expect(getElectronBrowserWindow(win)).toBe(native);
    expect(native.listenerCount('move')).toBe(1);
  });

  it('detaches host-owned windows without closing them and does so idempotently', () => {
    const { electron } = fakeElectron();
    const native = new electron.BrowserWindow({}) as unknown as FakeBrowserWindow;
    const backend = electronHostWindow(electron);
    const win = createAppWindow();
    expect(backend.attach!.attach(win, native, 'host')).toBe(true);

    backend.lifecycle!.close(win);
    backend.lifecycle!.close(win);

    expect(native.calls.filter((call) => call.method === 'close')).toHaveLength(0);
    expect(native.listenerCount('move')).toBe(0);
    expect(getElectronBrowserWindow(win)).toBeNull();
  });

  it('closes a Flight-owned native window exactly once', () => {
    const { electron } = fakeElectron();
    const native = new electron.BrowserWindow({}) as unknown as FakeBrowserWindow;
    const backend = electronHostWindow(electron);
    const win = createAppWindow();
    expect(backend.attach!.attach(win, native, 'flight')).toBe(true);

    backend.lifecycle!.close(win);
    backend.lifecycle!.close(win);

    expect(native.calls.filter((call) => call.method === 'close')).toHaveLength(1);
  });

  it('routes a native close through the application choke point once and drops identity maps', () => {
    const { electron } = fakeElectron();
    const native = new electron.BrowserWindow({}) as unknown as FakeBrowserWindow;
    const backend = electronHostWindow(electron);
    const win = createAppWindow();
    let closes = 0;
    connectSignal(win.onClose, () => closes++);
    expect(backend.attach!.attach(win, native, 'host')).toBe(true);

    native.fire('closed');
    native.fire('closed');

    expect(closes).toBe(1);
    expect(getAppWindowForElectronId(native.id)).toBeNull();
    expect(getElectronBrowserWindow(win)).toBeNull();
  });
});

describe('electronHostWindowAppearance', () => {
  it('publishes title, icon and opacity hooks', () => {
    expect(Object.keys(electronHostWindowAppearance()).sort()).toEqual(['setIcon', 'setOpacity', 'setTitle']);
  });
});

describe('electronHostWindowAttach', () => {
  it('publishes the attach hook', () => {
    expect(Object.keys(electronHostWindowAttach()).sort()).toEqual(['attach']);
  });
});

describe('electronHostWindowAttention', () => {
  it('publishes both attention hooks', () => {
    expect(Object.keys(electronHostWindowAttention()).sort()).toEqual(['flashWindowFrame', 'requestAttention']);
  });
});

describe('electronHostWindowContentProtection', () => {
  it('publishes the content-protection hook', () => {
    expect(Object.keys(electronHostWindowContentProtection()).sort()).toEqual(['setContentProtection']);
  });
});

describe('electronHostWindowFocus', () => {
  it('publishes the focus hook', () => {
    expect(Object.keys(electronHostWindowFocus()).sort()).toEqual(['focus', 'isFocused']);
  });
});

describe('electronHostWindowFullscreen', () => {
  it('publishes the window-fullscreen hook', () => {
    expect(Object.keys(electronHostWindowFullscreen()).sort()).toEqual(['isFullscreen', 'setFullscreen']);
  });
});

describe('electronHostWindowGeometry', () => {
  it('publishes the geometry hooks', () => {
    expect(Object.keys(electronHostWindowGeometry()).sort()).toEqual([
      'center',
      'getBounds',
      'getScreenId',
      'setPosition',
      'setSize',
    ]);
  });
});

describe('electronHostWindowHierarchy', () => {
  it('publishes the parent hook', () => {
    expect(Object.keys(electronHostWindowHierarchy()).sort()).toEqual(['setParent']);
  });
});

describe('electronHostWindowLifecycle', () => {
  it('publishes the open and close hooks', () => {
    const { electron } = fakeElectron();
    expect(Object.keys(electronHostWindowLifecycle(electron)).sort()).toEqual(['close', 'open']);
  });
});

describe('electronHostWindowProgress', () => {
  it('publishes the progress hook', () => {
    expect(Object.keys(electronHostWindowProgress()).sort()).toEqual(['setProgress']);
  });
});

describe('electronHostWindowShadow', () => {
  it('publishes the shadow hook', () => {
    expect(Object.keys(electronHostWindowShadow()).sort()).toEqual(['setHasShadow']);
  });
});

describe('electronHostWindowShell', () => {
  it('publishes both shell hooks', () => {
    expect(Object.keys(electronHostWindowShell()).sort()).toEqual(['setMenuBarVisible', 'setSkipTaskbar']);
  });
});

describe('electronHostWindowSizeConstraints', () => {
  it('publishes the sizing hooks', () => {
    expect(Object.keys(electronHostWindowSizeConstraints()).sort()).toEqual([
      'setMaximumSize',
      'setMinimumSize',
      'setResizable',
    ]);
  });
});

describe('electronHostWindowState', () => {
  it('publishes all three state hooks', () => {
    expect(Object.keys(electronHostWindowState()).sort()).toEqual([
      'isMaximized',
      'isMinimized',
      'maximize',
      'minimize',
      'restore',
    ]);
  });
});

describe('electronHostWindowVisibility', () => {
  it('publishes the show and hide hooks', () => {
    expect(Object.keys(electronHostWindowVisibility()).sort()).toEqual(['hide', 'show']);
  });
});

describe('electronHostWindowZOrder', () => {
  it('publishes the always-on-top hook', () => {
    expect(Object.keys(electronHostWindowZOrder()).sort()).toEqual(['setAlwaysOnTop']);
  });
});

describe('getAppWindowForElectronId', () => {
  it('returns the AppWindow for a known Electron id and null for an unknown one', () => {
    const { electron, created } = fakeElectron();
    const backend = electronHostWindow(electron);
    const win = createAppWindow();
    backend.lifecycle!.open(win, {});
    const id = created[0].id;
    expect(getAppWindowForElectronId(id)).toBe(win);
    expect(getAppWindowForElectronId(9999)).toBeNull();
  });
});

describe('getElectronBrowserWindow', () => {
  it('returns the backing BrowserWindow after open and null before', () => {
    const { electron, created } = fakeElectron();
    const backend = electronHostWindow(electron);
    const win = createAppWindow();
    expect(getElectronBrowserWindow(win)).toBeNull();
    backend.lifecycle!.open(win, {});
    expect(getElectronBrowserWindow(win)).toBe(created[0]);
  });
});

describe('getElectronWindowId', () => {
  it('returns the numeric Electron window id after open and -1 before', () => {
    const { electron, created } = fakeElectron();
    const backend = electronHostWindow(electron);
    const win = createAppWindow();
    expect(getElectronWindowId(win)).toBe(-1);
    backend.lifecycle!.open(win, {});
    const expectedId = created[0].id;
    expect(getElectronWindowId(win)).toBe(expectedId);
  });
});

describe('resetElectronHostWindowForTest', () => {
  it('clears the window identity maps', () => {
    const { electron, created } = fakeElectron();
    const backend = electronHostWindow(electron);
    const win = createAppWindow();
    expect(backend.lifecycle!.open(win, {})).toBe(true);
    expect(getElectronBrowserWindow(win)).toBe(created[0]);

    resetElectronHostWindowForTest();

    expect(getElectronBrowserWindow(win)).toBeNull();
    expect(getAppWindowForElectronId(created[0].id)).toBeNull();
  });
});
