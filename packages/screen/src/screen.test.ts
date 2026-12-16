import { allocateEntity, attachEntityBinding, getEntityBinding } from '@flighthq/entity/contract';
import { EntityRuntimeKey } from '@flighthq/entity/contract';
import { connectSignal } from '@flighthq/signals/contract';
import { describe, expect, it, vi } from 'vitest';

import type {
  HostScreenDisplayModeCapability,
  HostScreenQueryCapability,
  ScreenChangeEvent,
  ScreenInfo,
  ScreenMode,
  ScreenPermissionState,
} from './contract.screen-types.ts';
import {
  attachScreenPermissionChange,
  attachScreenSignals,
  createScreenInfo,
  createScreenMode,
  createScreenPermissionChange,
  createScreenSignals,
  detachScreenPermissionChange,
  detachScreenSignals,
  dipToScreenPoint,
  dipToScreenRect,
  disposeScreenPermissionChange,
  disposeScreenSignals,
  getPrimaryScreen,
  getScreenBounds,
  getScreenById,
  getScreenClosestDisplayMode,
  getScreenContainingRect,
  getScreenCurrentMode,
  getScreenCursorPosition,
  getScreenCursorScreen,
  getScreenDetailPermission,
  getScreenDisplayModes,
  getScreenNearestPoint,
  getScreenNearestRect,
  getScreenWorkArea,
  getScreens,
  initializeScreenInfo,
  initializeScreenMode,
  initializeScreenPermissionChange,
  initializeScreenSignals,
  requestScreenDetails,
  screenToDipPoint,
  screenToDipRect,
} from './screen.ts';

function queryScreen(write: (out: ScreenInfo) => void): ScreenInfo {
  const out = createScreenInfo();
  write(out);
  return out;
}

describe('attachScreenPermissionChange', () => {
  it('forwards permission states from the supplied host', () => {
    const harness = createPermissionChangeHarness();
    const permissionChange = createScreenPermissionChange();
    const listener = vi.fn();
    connectSignal(permissionChange.onChange, listener);

    attachScreenPermissionChange(harness.host.screen.permissionChange, permissionChange);
    harness.emit('granted');

    expect(listener).toHaveBeenCalledWith('granted');
  });
});

describe('attachScreenSignals', () => {
  it('routes added, removed, and metrics events to their matching signals', () => {
    const harness = createScreenChangeHarness();
    const signals = createScreenSignals();
    const added = vi.fn();
    const metricsChanged = vi.fn();
    const removed = vi.fn();
    connectSignal(signals.onScreenAdded, added);
    connectSignal(signals.onScreenMetricsChanged, metricsChanged);
    connectSignal(signals.onScreenRemoved, removed);
    const screen = createTestScreen(7, 100, 200, 800, 600);
    const metricsEvent: ScreenChangeEvent = {
      kind: 'ScreenMetricsChanged',
      screen,
      changedMetrics: { bounds: true, orientation: false, scaleFactor: true, workArea: false },
    };

    attachScreenSignals(harness.host.screen.change, signals);
    harness.emit({ kind: 'ScreenAdded', screen, changedMetrics: null });
    harness.emit({ kind: 'ScreenRemoved', screen, changedMetrics: null });
    harness.emit(metricsEvent);

    expect(added).toHaveBeenCalledWith(screen);
    expect(removed).toHaveBeenCalledWith(screen);
    expect(metricsChanged).toHaveBeenCalledWith(metricsEvent);
  });
});

describe('createScreenInfo', () => {
  it('creates an entity with documented defaults and sentinels', () => {
    const screen = createScreenInfo();

    expect(EntityRuntimeKey in screen).toBe(true);
    expect(screen).toMatchObject({
      id: 0,
      x: 0,
      y: 0,
      width: 0,
      height: 0,
      workWidth: 0,
      workHeight: 0,
      scaleFactor: 1,
      isPrimary: false,
      rotation: -1,
      orientation: 'Landscape',
      refreshRate: -1,
      colorDepth: -1,
      pixelDepth: -1,
      physicalWidth: -1,
      physicalHeight: -1,
      isHdr: false,
      colorSpace: 'srgb',
      maxLuminance: -1,
      depthPerComponent: -1,
      dpi: -1,
      label: '',
      internal: false,
      touchSupport: 'unknown',
      monochrome: false,
    });
  });
});

describe('createScreenMode', () => {
  it('creates an entity with unknown mode sentinels', () => {
    const mode = createScreenMode();

    expect(EntityRuntimeKey in mode).toBe(true);
    expect(mode).toMatchObject({ width: 0, height: 0, refreshRate: -1, colorDepth: -1, pixelFormat: '' });
  });
});

describe('createScreenPermissionChange', () => {
  it('creates an entity with an empty permission signal', () => {
    const permissionChange = createScreenPermissionChange();

    expect(EntityRuntimeKey in permissionChange).toBe(true);
    expect(permissionChange.onChange.data).toBeUndefined();
  });
});

describe('createScreenSignals', () => {
  it('creates an entity with three independent empty signals', () => {
    const signals = createScreenSignals();

    expect(EntityRuntimeKey in signals).toBe(true);
    expect(signals.onScreenAdded).not.toBe(signals.onScreenRemoved);
    expect(signals.onScreenAdded.data).toBeUndefined();
    expect(signals.onScreenMetricsChanged.data).toBeUndefined();
    expect(signals.onScreenRemoved.data).toBeUndefined();
  });
});

describe('detachScreenPermissionChange', () => {
  it('unsubscribes an attachment once and remains repeatable', () => {
    const harness = createPermissionChangeHarness();
    const permissionChange = createScreenPermissionChange();
    attachScreenPermissionChange(harness.host.screen.permissionChange, permissionChange);

    detachScreenPermissionChange(permissionChange);
    detachScreenPermissionChange(permissionChange);

    expect(harness.unsubscribe).toHaveBeenCalledOnce();
  });
});

describe('detachScreenSignals', () => {
  it('unsubscribes an attachment once and remains repeatable', () => {
    const harness = createScreenChangeHarness();
    const signals = createScreenSignals();
    attachScreenSignals(harness.host.screen.change, signals);

    detachScreenSignals(signals);
    detachScreenSignals(signals);

    expect(harness.unsubscribe).toHaveBeenCalledOnce();
  });
});

describe('dipToScreenPoint', () => {
  it('converts from desktop DIPs to screen-local pixels', () => {
    const screen = createTestScreen(1, 100, 50, 800, 600, { scaleFactor: 2 });
    const out = { x: -1, y: -1 };

    dipToScreenPoint(screen, { x: 112, y: 73 }, out);
    expect(out).toEqual({ x: 24, y: 46 });
  });

  it('is safe when out aliases the input point', () => {
    const screen = createTestScreen(1, 100, 50, 800, 600, { scaleFactor: 2 });
    const point = { x: 112, y: 73 };

    dipToScreenPoint(screen, point, point);

    expect(point).toEqual({ x: 24, y: 46 });
  });
});

describe('dipToScreenRect', () => {
  it('converts position and extent to screen-local pixels', () => {
    const screen = createTestScreen(1, 100, 50, 800, 600, { scaleFactor: 2 });
    const out = { x: -1, y: -1, width: -1, height: -1 };

    dipToScreenRect(screen, { x: 112, y: 73, width: 30, height: 40 }, out);
    expect(out).toEqual({ x: 24, y: 46, width: 60, height: 80 });
  });

  it('is safe when out aliases the input rectangle', () => {
    const screen = createTestScreen(1, 100, 50, 800, 600, { scaleFactor: 2 });
    const rect = { x: 112, y: 73, width: 30, height: 40 };

    dipToScreenRect(screen, rect, rect);

    expect(rect).toEqual({ x: 24, y: 46, width: 60, height: 80 });
  });
});

describe('disposeScreenPermissionChange', () => {
  it('detaches the host and clears the signal', () => {
    const harness = createPermissionChangeHarness();
    const permissionChange = createScreenPermissionChange();
    connectSignal(permissionChange.onChange, vi.fn());
    attachScreenPermissionChange(harness.host.screen.permissionChange, permissionChange);

    disposeScreenPermissionChange(permissionChange);

    expect(harness.unsubscribe).toHaveBeenCalledOnce();
    expect(permissionChange.onChange.data).toBeUndefined();
  });
});

describe('disposeScreenSignals', () => {
  it('detaches the host and clears every signal', () => {
    const harness = createScreenChangeHarness();
    const signals = createScreenSignals();
    connectSignal(signals.onScreenAdded, vi.fn());
    connectSignal(signals.onScreenMetricsChanged, vi.fn());
    connectSignal(signals.onScreenRemoved, vi.fn());
    attachScreenSignals(harness.host.screen.change, signals);

    disposeScreenSignals(signals);

    expect(harness.unsubscribe).toHaveBeenCalledOnce();
    expect(signals.onScreenAdded.data).toBeUndefined();
    expect(signals.onScreenMetricsChanged.data).toBeUndefined();
    expect(signals.onScreenRemoved.data).toBeUndefined();
  });
});

describe('getPrimaryScreen', () => {
  it('delegates to the host with the caller-owned output', () => {
    const primary = createTestScreen(3, 10, 20, 1920, 1080, { isPrimary: true });
    const host = createScreenQueryHost([primary]);
    const out = createScreenInfo();

    getPrimaryScreen(host.screen.query, out);
    expect(host.screen.query.getPrimaryScreen).toHaveBeenCalledWith(out);
    expect(out).toMatchObject({ id: 3, x: 10, y: 20, width: 1920, height: 1080, isPrimary: true });
  });
});

describe('getScreenBounds', () => {
  it('extracts desktop bounds into the supplied output', () => {
    const screen = createTestScreen(1, -1280, 120, 1280, 720);
    const out = { x: 0, y: 0, width: 0, height: 0 };

    getScreenBounds(screen, out);
    expect(out).toEqual({ x: -1280, y: 120, width: 1280, height: 720 });
  });
});

describe('getScreenById', () => {
  it('reuses one scratch array across derived screen queries', () => {
    const host = createScreenQueryHost(createSeparatedScreens());
    const out = createScreenInfo();

    getScreenById(host.screen.query, 1, out);
    getScreenContainingRect(host.screen.query, { x: 10, y: 10, width: 20, height: 20 }, out);
    getScreenNearestPoint(host.screen.query, { x: 10, y: 10 }, out);
    getScreenNearestRect(host.screen.query, { x: 10, y: 10, width: 20, height: 20 }, out);

    const calls = vi.mocked(host.screen.query.getScreens).mock.calls;
    expect(calls).toHaveLength(4);
    expect(calls.every(([screens]) => screens === calls[0][0])).toBe(true);
  });

  it('copies a matching screen into out and returns null without a match', () => {
    const first = createTestScreen(10, 0, 0, 100, 100);
    const second = createTestScreen(20, 300, 0, 200, 150, { label: 'external', scaleFactor: 2 });
    const host = createScreenQueryHost([first, second]);
    const out = createScreenInfo();

    expect(getScreenById(host.screen.query, 20, out)).toBe(out);
    expect(Object.entries(out)).toEqual(Object.entries(second));
    expect(getScreenById(host.screen.query, 99, out)).toBeNull();
  });

  it('preserves the destination runtime while copying public screen data', () => {
    const source = createTestScreen(20, 300, 40, 200, 150, { label: 'source' });
    const out = createTestScreen(99, 0, 0, 1, 1, { label: 'out' });
    const sourceBinding = { owner: 'source' };
    const outBinding = { owner: 'out' };
    attachEntityBinding(source, sourceBinding);
    attachEntityBinding(out, outBinding);

    expect(getScreenById(createScreenQueryHost([source]).screen.query, source.id, out)).toBe(out);

    expect(Object.entries(out)).toEqual(Object.entries(source));
    expect(out[EntityRuntimeKey]).toBeDefined();
    expect(source[EntityRuntimeKey]).toBeDefined();
    expect(out[EntityRuntimeKey]).not.toBe(source[EntityRuntimeKey]);
    expect(getEntityBinding(out)).toBe(outBinding);
    expect(getEntityBinding(source)).toBe(sourceBinding);
  });
});

describe('getScreenClosestDisplayMode', () => {
  it('chooses resolution then rate, retaining the first tie and returning an independent copy', () => {
    const high = Object.assign(createScreenMode(), { width: 1920, height: 1080, refreshRate: 144 });
    const low = Object.assign(createScreenMode(), { width: 1920, height: 1080, refreshRate: 60 });
    const smaller = Object.assign(createScreenMode(), { width: 1280, height: 720, refreshRate: 60 });
    const modes = [high, low, smaller];
    expect(getScreenClosestDisplayMode(modes, 1919, 1080, 59.94)).toEqual(low);
    expect(getScreenClosestDisplayMode(modes, 1919, 1080, 59.94)).not.toBe(low);
    expect(getScreenClosestDisplayMode(modes, 1920, 1080, 102)).toEqual(high);
    expect(getScreenClosestDisplayMode(modes, 1920, 1080, -1)).toEqual(high);
    expect(getScreenClosestDisplayMode([], 1920, 1080, 60)).toBeNull();
    expect(getScreenClosestDisplayMode(modes, NaN, 1080, 60)).toBeNull();
  });
});

describe('getScreenContainingRect', () => {
  it('selects the screen with the largest overlap area', () => {
    const left = createTestScreen(1, 0, 0, 100, 100);
    const lowerRight = createTestScreen(2, 100, 80, 100, 100);
    const host = createScreenQueryHost([left, lowerRight]);

    const result = queryScreen((out) =>
      getScreenContainingRect(host.screen.query, { x: 50, y: 50, width: 100, height: 60 }, out),
    );

    expect(result.id).toBe(1);
  });

  it('falls back to the screen nearest the rectangle center when none overlap', () => {
    const host = createScreenQueryHost(createSeparatedScreens());

    const result = queryScreen((out) =>
      getScreenContainingRect(host.screen.query, { x: 230, y: 20, width: 20, height: 20 }, out),
    );

    expect(result.id).toBe(2);
  });

  it('fills the documented default when no screens exist', () => {
    const out = createTestScreen(99, 10, 20, 30, 40);

    getScreenContainingRect(createScreenQueryHost([]).screen.query, { x: 0, y: 0, width: 10, height: 10 }, out);
    expect(Object.entries(out)).toEqual(Object.entries(createScreenInfo()));
  });
});

describe('getScreenCurrentMode', () => {
  it('derives current dimensions and display metrics while clearing unknown format', () => {
    const screen = createTestScreen(1, 0, 0, 1920, 1080, { refreshRate: 144, colorDepth: 30 });
    const out = createScreenMode();
    out.pixelFormat = 'stale';

    getScreenCurrentMode(screen, out);
    expect(out).toMatchObject({ width: 1920, height: 1080, refreshRate: 144, colorDepth: 30, pixelFormat: '' });
  });
});

describe('getScreenCursorPosition', () => {
  it('delegates to the host with the caller-owned output', () => {
    const host = createScreenQueryHost([], { x: -20, y: 45 });
    const out = { x: 0, y: 0 };

    getScreenCursorPosition(host.screen.query, out);
    expect(out).toEqual({ x: -20, y: 45 });
    expect(host.screen.query.getCursorPosition).toHaveBeenCalledWith(out);
  });
});

describe('getScreenCursorScreen', () => {
  it('resolves the host cursor position to its nearest screen', () => {
    const host = createScreenQueryHost(createSeparatedScreens(), { x: 340, y: 25 });
    const out = createScreenInfo();

    getScreenCursorScreen(host.screen.query, out);
    expect(out.id).toBe(2);
  });
});

describe('getScreenDetailPermission', () => {
  it('returns the permission state supplied by the host', async () => {
    const host = createScreenDetailsHost('granted', true);

    await expect(getScreenDetailPermission(host.screen.details)).resolves.toBe('granted');
    expect(host.screen.details.queryPermission).toHaveBeenCalledOnce();
  });
});

describe('getScreenDisplayModes', () => {
  function mode(width: number, height: number, refreshRate: number, pixelFormat: string): ScreenMode {
    const out = createScreenMode();
    out.width = width;
    out.height = height;
    out.refreshRate = refreshRate;
    out.colorDepth = 32;
    out.pixelFormat = pixelFormat;
    return out;
  }

  const host: HostScreenDisplayModeCapability = {
    getDisplayModes(screenId, out) {
      if (screenId !== 7) return;
      out.push(mode(1280, 720, 60, 'rgb'));
      out.push(mode(1920, 1080, 60, 'rgb'));
      out.push(mode(1920, 1080, 144, 'rgb'));
      out.push(mode(1920, 1080, 144, 'bgr'));
      out.push(mode(1080, 1920, 144, 'rgb'));
    },
  };

  it('lists largest first with a deterministic order for equal areas', () => {
    const out = [createScreenMode()];

    expect(getScreenDisplayModes(host, 7, out)).toBe(true);
    expect(out.map((m) => [m.width, m.height, m.refreshRate, m.pixelFormat])).toEqual([
      [1920, 1080, 144, 'bgr'],
      [1920, 1080, 144, 'rgb'],
      [1080, 1920, 144, 'rgb'],
      [1920, 1080, 60, 'rgb'],
      [1280, 720, 60, 'rgb'],
    ]);
  });

  it('clears out and reports false for an unknown screen', () => {
    const out = [createScreenMode()];

    expect(getScreenDisplayModes(host, 3, out)).toBe(false);
    expect(out).toEqual([]);
  });
});

describe('getScreenNearestPoint', () => {
  it('uses half-open containment before distance', () => {
    const horizontalHost = createScreenQueryHost([
      createTestScreen(1, 0, 0, 100, 100),
      createTestScreen(2, 100, 0, 200, 100),
    ]);
    const verticalHost = createScreenQueryHost([
      createTestScreen(1, 0, 0, 100, 100),
      createTestScreen(2, 0, 100, 100, 200),
    ]);

    expect(queryScreen((out) => getScreenNearestPoint(horizontalHost.screen.query, { x: 20, y: 30 }, out)).id).toBe(1);
    expect(queryScreen((out) => getScreenNearestPoint(horizontalHost.screen.query, { x: 100, y: 30 }, out)).id).toBe(2);
    expect(queryScreen((out) => getScreenNearestPoint(verticalHost.screen.query, { x: 30, y: 100 }, out)).id).toBe(2);
  });

  it('selects the nearest screen center when the point is outside every screen', () => {
    const host = createScreenQueryHost(createSeparatedScreens());
    const diagonalHost = createScreenQueryHost([
      createTestScreen(1, 0, 0, 100, 100),
      createTestScreen(2, 300, 200, 100, 100),
    ]);

    expect(queryScreen((out) => getScreenNearestPoint(host.screen.query, { x: 180, y: 50 }, out)).id).toBe(1);
    expect(queryScreen((out) => getScreenNearestPoint(host.screen.query, { x: 240, y: 50 }, out)).id).toBe(2);
    expect(queryScreen((out) => getScreenNearestPoint(diagonalHost.screen.query, { x: 200, y: 100 }, out)).id).toBe(1);
    expect(queryScreen((out) => getScreenNearestPoint(diagonalHost.screen.query, { x: 200, y: 180 }, out)).id).toBe(2);
  });

  it('keeps the first screen when center distances tie', () => {
    const host = createScreenQueryHost(createSeparatedScreens());

    expect(queryScreen((out) => getScreenNearestPoint(host.screen.query, { x: 200, y: 50 }, out)).id).toBe(1);
  });

  it('fills the documented default when no screens exist', () => {
    const out = createTestScreen(99, 10, 20, 30, 40);

    getScreenNearestPoint(createScreenQueryHost([]).screen.query, { x: 5, y: 5 }, out);
    expect(Object.entries(out)).toEqual(Object.entries(createScreenInfo()));
  });
});

describe('getScreenNearestRect', () => {
  it('prefers a screen that fully contains the rectangle', () => {
    const host = createScreenQueryHost(createSeparatedScreens());

    const result = queryScreen((out) =>
      getScreenNearestRect(host.screen.query, { x: 320, y: 20, width: 40, height: 50 }, out),
    );

    expect(result.id).toBe(2);
  });

  it('falls back to the screen nearest the rectangle center', () => {
    const host = createScreenQueryHost(createSeparatedScreens());

    const result = queryScreen((out) =>
      getScreenNearestRect(host.screen.query, { x: 170, y: 20, width: 20, height: 20 }, out),
    );

    expect(result.id).toBe(1);
  });

  it('uses center selection rather than largest overlap when no screen fully contains the rectangle', () => {
    const left = createTestScreen(1, 0, 0, 100, 100);
    const right = createTestScreen(2, 100, 0, 200, 100);
    const host = createScreenQueryHost([left, right]);
    const rect = { x: 50, y: 10, width: 100, height: 50 };

    expect(queryScreen((out) => getScreenContainingRect(host.screen.query, rect, out)).id).toBe(1);
    expect(queryScreen((out) => getScreenNearestRect(host.screen.query, rect, out)).id).toBe(2);
  });

  it('honors inclusive rectangle boundaries and full extents when testing containment', () => {
    const boundsHost = createScreenQueryHost([
      createTestScreen(1, 0, 0, 100, 100),
      createTestScreen(2, -10, -10, 200, 200),
    ]);
    const horizontalExtentHost = createScreenQueryHost([
      createTestScreen(1, 0, 0, 80, 100),
      createTestScreen(2, 30, 0, 100, 100),
    ]);
    const verticalExtentHost = createScreenQueryHost([
      createTestScreen(1, 0, 0, 100, 80),
      createTestScreen(2, 0, 30, 100, 100),
    ]);

    expect(
      queryScreen((out) => getScreenNearestRect(boundsHost.screen.query, { x: 0, y: 0, width: 100, height: 100 }, out))
        .id,
    ).toBe(1);
    expect(
      queryScreen((out) =>
        getScreenNearestRect(horizontalExtentHost.screen.query, { x: 40, y: 0, width: 60, height: 100 }, out),
      ).id,
    ).toBe(2);
    expect(
      queryScreen((out) =>
        getScreenNearestRect(verticalExtentHost.screen.query, { x: 0, y: 40, width: 100, height: 60 }, out),
      ).id,
    ).toBe(2);
  });

  it('fills the documented default when no screens exist', () => {
    const out = createTestScreen(99, 10, 20, 30, 40);

    getScreenNearestRect(createScreenQueryHost([]).screen.query, { x: 0, y: 0, width: 10, height: 10 }, out);
    expect(Object.entries(out)).toEqual(Object.entries(createScreenInfo()));
  });
});

describe('getScreens', () => {
  it('delegates enumeration into the caller-owned array', () => {
    const screen = createTestScreen(5, 0, 0, 1920, 1080);
    const host = createScreenQueryHost([screen]);
    const out: ScreenInfo[] = [];

    getScreens(host.screen.query, out);
    expect(out).toEqual([screen]);
    expect(host.screen.query.getScreens).toHaveBeenCalledWith(out);
  });
});

describe('getScreenWorkArea', () => {
  it('extracts work dimensions at the screen desktop origin', () => {
    const screen = createTestScreen(1, 100, -50, 1920, 1080, { workWidth: 1900, workHeight: 1040 });
    const out = { x: 0, y: 0, width: 0, height: 0 };

    getScreenWorkArea(screen, out);
    expect(out).toEqual({ x: 100, y: -50, width: 1900, height: 1040 });
  });
});

describe('initializeScreenInfo', () => {
  it('is the construction initializer of createScreenInfo', () => {
    expect(typeof initializeScreenInfo).toBe('function');
  });
});

describe('initializeScreenMode', () => {
  it('is the construction initializer of createScreenMode', () => {
    expect(typeof initializeScreenMode).toBe('function');
  });
});

describe('initializeScreenPermissionChange', () => {
  it('is the construction initializer of createScreenPermissionChange', () => {
    expect(typeof initializeScreenPermissionChange).toBe('function');
  });
});

function createPermissionChangeHarness() {
  let listener: ((state: ScreenPermissionState) => void) | undefined;
  const unsubscribe = vi.fn();
  const host = {
    screen: {
      permissionChange: (() => {
        const out = allocateEntity<any>() as any;
        out.subscribe = (next: (state: ScreenPermissionState) => void): (() => void) => {
          listener = next;
          return unsubscribe;
        };
        return out;
      })(),
    },
  };
  return { host, emit: (state: ScreenPermissionState) => listener?.(state), unsubscribe };
}

function createScreenChangeHarness() {
  let listener: ((event: Readonly<ScreenChangeEvent>) => void) | undefined;
  const unsubscribe = vi.fn();
  const host = {
    screen: {
      change: (() => {
        const out = allocateEntity<any>() as any;
        out.subscribe = (next: (event: Readonly<ScreenChangeEvent>) => void): (() => void) => {
          listener = next;
          return unsubscribe;
        };
        return out;
      })(),
    },
  };
  return { host, emit: (event: Readonly<ScreenChangeEvent>) => listener?.(event), unsubscribe };
}

function createScreenDetailsHost(permission: ScreenPermissionState, requestResult: boolean) {
  return {
    screen: {
      details: (() => {
        const out = allocateEntity<any>() as any;
        out.queryPermission = vi.fn(async () => permission);
        out.request = vi.fn(async () => requestResult);
        return out;
      })(),
    },
  };
}

function createScreenQueryHost(
  screens: readonly ScreenInfo[],
  cursor: Readonly<{ x: number; y: number }> = { x: 0, y: 0 },
): { readonly screen: { readonly query: HostScreenQueryCapability } } {
  return {
    screen: {
      query: (() => {
        const out = allocateEntity<any>() as any;
        out.getCursorPosition = vi.fn((out: { x: number; y: number }) => {
          out.x = cursor.x;
          out.y = cursor.y;
          return out;
        });
        out.getPrimaryScreen = vi.fn((out: ScreenInfo) => {
          const primary = screens.find((screen) => screen.isPrimary) ?? screens[0];
          if (primary !== undefined) Object.assign(out, primary);
          return out;
        });
        out.getScreens = vi.fn((out: ScreenInfo[]) => {
          out.length = 0;
          out.push(...screens);
          return out;
        });
        return out;
      })(),
    },
  };
}

function createSeparatedScreens(): ScreenInfo[] {
  return [createTestScreen(1, 0, 0, 100, 100), createTestScreen(2, 300, 0, 100, 100)];
}

function createTestScreen(
  id: number,
  x: number,
  y: number,
  width: number,
  height: number,
  overrides: Partial<ScreenInfo> = {},
): ScreenInfo {
  return Object.assign(
    createScreenInfo(),
    { id, x, y, width, height, workWidth: width, workHeight: height },
    overrides,
  );
}
describe('initializeScreenSignals', () => {
  it('is the construction initializer of createScreenSignals', () => {
    expect(typeof initializeScreenSignals).toBe('function');
  });
});

describe('requestScreenDetails', () => {
  it('returns whether the host granted detailed screen access', async () => {
    const host = createScreenDetailsHost('prompt', true);

    await expect(requestScreenDetails(host.screen.details)).resolves.toBe(true);
    expect(host.screen.details.request).toHaveBeenCalledOnce();
  });
});

describe('screenToDipPoint', () => {
  it('converts screen-local pixels to desktop DIPs', () => {
    const screen = createTestScreen(1, 100, 50, 800, 600, { scaleFactor: 2 });
    const out = { x: -1, y: -1 };

    screenToDipPoint(screen, { x: 24, y: 46 }, out);
    expect(out).toEqual({ x: 112, y: 73 });
  });

  it('is safe when out aliases the input point', () => {
    const screen = createTestScreen(1, 100, 50, 800, 600, { scaleFactor: 2 });
    const point = { x: 24, y: 46 };

    screenToDipPoint(screen, point, point);

    expect(point).toEqual({ x: 112, y: 73 });
  });
});

describe('screenToDipRect', () => {
  it('converts screen-local position and extent to desktop DIPs', () => {
    const screen = createTestScreen(1, 100, 50, 800, 600, { scaleFactor: 2 });
    const out = { x: -1, y: -1, width: -1, height: -1 };

    screenToDipRect(screen, { x: 24, y: 46, width: 60, height: 80 }, out);
    expect(out).toEqual({ x: 112, y: 73, width: 30, height: 40 });
  });

  it('is safe when out aliases the input rectangle', () => {
    const screen = createTestScreen(1, 100, 50, 800, 600, { scaleFactor: 2 });
    const rect = { x: 24, y: 46, width: 60, height: 80 };

    screenToDipRect(screen, rect, rect);

    expect(rect).toEqual({ x: 112, y: 73, width: 30, height: 40 });
  });
});
