import {
  attachGamepadInput,
  attachKeyboardInput,
  attachPointerInput,
  attachRelativePointerInput,
  attachTextInput,
  attachWheelInput,
  createInputManager,
  detachGamepadInput,
  detachKeyboardInput,
  detachPointerInput,
  detachRelativePointerInput,
  detachTextInput,
  detachWheelInput,
} from '@flighthq/input/contract';
import * as inputContract from '@flighthq/input/contract';
import type { InputGamepadConnectData, InputIngressSink, InputPointerData } from '@flighthq/input/contract';
import { KeyCode } from '@flighthq/input/contract';
import { KeyModifier } from '@flighthq/input/contract';
import { connectSignal } from '@flighthq/signals/contract';

import * as hostWebPublic from './index.ts';
import { webHostInput } from './webInputHost.ts';
import {
  createWebInputIngressSource,
  getWebCoalescedPointerEvents,
  getWebKeyCodeFromKeyboardEvent,
  getWebKeyModifierFromKeyboardEvent,
  getWebMouseWheelModeFromWheelEvent,
  releaseWebInputPointerCapture,
  setWebInputPointerCapture,
  webHostInputGamepadRumble,
  webHostInputIngress,
} from './webInputIngress.ts';

afterEach(() => {
  vi.restoreAllMocks();
  vi.unstubAllGlobals();
});

describe('createWebInputIngressSource', () => {
  it('wraps the target as the handle and shares the Web ingress provider token', () => {
    const target = new EventTarget();
    const source = createWebInputIngressSource(target);
    expect(source.handle).toBe(target);
    expect(source.provider).toBe(webHostInputIngress.provider);
    expect(source.pixelRatio).toBe(1);
    expect(createWebInputIngressSource(target)).not.toBe(source);
  });

  it('records the pixel ratio the canvas was sized with', () => {
    expect(createWebInputIngressSource(new EventTarget(), 2).pixelRatio).toBe(2);
  });
});

describe('getWebCoalescedPointerEvents', () => {
  it('falls back to a single event when getCoalescedEvents is unavailable', () => {
    const event = createPointerEvent('pointermove', { clientX: 10, clientY: 20 });
    const received: number[] = [];
    getWebCoalescedPointerEvents(event, (data) => received.push(data.x));
    expect(received).toEqual([10]);
  });

  it('iterates coalesced events when available', () => {
    const coalesced = [
      createPointerEvent('pointermove', { clientX: 1, clientY: 0 }),
      createPointerEvent('pointermove', { clientX: 2, clientY: 0 }),
    ];
    const event = createPointerEvent('pointermove', { clientX: 3, clientY: 0 });
    Object.defineProperty(event, 'getCoalescedEvents', { value: () => coalesced });
    const received: number[] = [];
    getWebCoalescedPointerEvents(event, (data) => received.push(data.x));
    expect(received).toEqual([1, 2]);
  });

  it('delivers positions local to the source target when given one', () => {
    const canvas = createLetterboxedCanvas();
    const source = createWebInputIngressSource(canvas, 2);
    const coalesced = [createPointerEvent('pointermove', { clientX: 306, clientY: 191 })];
    const event = createPointerEvent('pointermove', { clientX: 306, clientY: 191 });
    Object.defineProperty(event, 'getCoalescedEvents', { value: () => coalesced });
    const received: number[][] = [];
    getWebCoalescedPointerEvents(event, (data) => received.push([data.x, data.y]), source);
    expect(received).toEqual([[275, 200]]);
  });
});

describe('getWebKeyCodeFromKeyboardEvent', () => {
  it('maps printable keys to SDL-compatible lower-case codes', () => {
    expect(getWebKeyCodeFromKeyboardEvent(createKeyboardEvent('keydown', { key: 'A' }))).toBe(KeyCode.A);
  });

  it('maps named keys', () => {
    expect(
      getWebKeyCodeFromKeyboardEvent(createKeyboardEvent('keydown', { code: 'ArrowLeft', key: 'ArrowLeft' })),
    ).toBe(KeyCode.LEFT);
  });

  it('maps numpad keys by location', () => {
    expect(
      getWebKeyCodeFromKeyboardEvent(
        createKeyboardEvent('keydown', {
          code: 'Numpad1',
          key: '1',
          location: KeyboardEvent.DOM_KEY_LOCATION_NUMPAD,
        }),
      ),
    ).toBe(KeyCode.NUMPAD_1);
  });

  it.each([
    ['Again', KeyCode.AGAIN],
    ['Copy', KeyCode.COPY],
    ['Cut', KeyCode.CUT],
    ['Undo', KeyCode.UNDO],
  ])('maps editing code %s', (code, expected) => {
    expect(getWebKeyCodeFromKeyboardEvent(createKeyboardEvent('keydown', { code, key: '' }))).toBe(expected);
  });

  it.each([
    ['NumpadBackspace', KeyCode.NUMPAD_BACKSPACE],
    ['NumpadClear', KeyCode.NUMPAD_CLEAR],
    ['NumpadClearEntry', KeyCode.NUMPAD_CLEAR_ENTRY],
    ['NumpadComma', KeyCode.NUMPAD_COMMA],
    ['NumpadHash', KeyCode.NUMPAD_HASH],
    ['NumpadMemoryAdd', KeyCode.NUMPAD_MEM_ADD],
    ['NumpadMemoryClear', KeyCode.NUMPAD_MEM_CLEAR],
    ['NumpadMemoryRecall', KeyCode.NUMPAD_MEM_RECALL],
    ['NumpadMemoryStore', KeyCode.NUMPAD_MEM_STORE],
    ['NumpadMemorySubtract', KeyCode.NUMPAD_MEM_SUBTRACT],
    ['NumpadParenLeft', KeyCode.NUMPAD_LEFT_PARENTHESIS],
    ['NumpadParenRight', KeyCode.NUMPAD_RIGHT_PARENTHESIS],
  ])('maps numpad code %s by location', (code, expected) => {
    expect(
      getWebKeyCodeFromKeyboardEvent(
        createKeyboardEvent('keydown', { code, key: '', location: KeyboardEvent.DOM_KEY_LOCATION_NUMPAD }),
      ),
    ).toBe(expected);
  });
});

describe('getWebKeyModifierFromKeyboardEvent', () => {
  it('maps DOM modifier flags to Lime-compatible bit flags', () => {
    const modifier = getWebKeyModifierFromKeyboardEvent(
      createKeyboardEvent('keydown', { ctrlKey: true, shiftKey: true }),
    );
    expect((modifier & KeyModifier.CTRL) !== 0).toBe(true);
    expect((modifier & KeyModifier.SHIFT) !== 0).toBe(true);
  });
});

describe('getWebMouseWheelModeFromWheelEvent', () => {
  it('maps every DOM wheel delta mode without leaking that mapping into portable input', () => {
    expect(getWebMouseWheelModeFromWheelEvent(createWheelEvent({ deltaMode: WheelEvent.DOM_DELTA_PIXEL }))).toBe(
      'pixels',
    );
    expect(getWebMouseWheelModeFromWheelEvent(createWheelEvent({ deltaMode: WheelEvent.DOM_DELTA_LINE }))).toBe(
      'lines',
    );
    expect(getWebMouseWheelModeFromWheelEvent(createWheelEvent({ deltaMode: WheelEvent.DOM_DELTA_PAGE }))).toBe(
      'pages',
    );
    expect(getWebMouseWheelModeFromWheelEvent(createWheelEvent({ deltaMode: 99 }))).toBe('unknown');
  });
});

describe('releaseWebInputPointerCapture', () => {
  it('releases pointer capture from the Web element', () => {
    const element = document.createElement('div');
    element.releasePointerCapture = vi.fn();

    releaseWebInputPointerCapture(element, 5);

    expect(element.releasePointerCapture).toHaveBeenCalledWith(5);
  });

  it('does not throw when the pointer was already released', () => {
    const element = document.createElement('div');
    element.releasePointerCapture = () => {
      throw new DOMException('No pointer');
    };
    expect(() => releaseWebInputPointerCapture(element, 0)).not.toThrow();
  });
});

describe('setWebInputPointerCapture', () => {
  it('captures pointer events to the Web element', () => {
    const element = document.createElement('div');
    element.setPointerCapture = vi.fn();

    setWebInputPointerCapture(element, 7);

    expect(element.setPointerCapture).toHaveBeenCalledWith(7);
  });
});

describe('web input ingress listeners', () => {
  it('normalizes keyboard input and detaches its listeners', () => {
    const manager = createInputManager();
    const target = document.createElement('input');
    const received: number[] = [];
    connectSignal(manager.onKeyDown, (data) => received.push(data.keyCode));
    attachKeyboardInput(webHostInputIngress, manager, createWebInputIngressSource(target));

    target.dispatchEvent(createKeyboardEvent('keydown', { code: 'KeyA', key: 'a' }));
    detachKeyboardInput(manager, createWebInputIngressSource(target));
    target.dispatchEvent(createKeyboardEvent('keydown', { code: 'KeyB', key: 'b' }));
    expect(received).toEqual([KeyCode.A]);
  });

  it('normalizes pointer input and detaches one source independently', () => {
    const manager = createInputManager();
    const first = document.createElement('div');
    const second = document.createElement('div');
    const received: InputPointerData[] = [];
    connectSignal(manager.onPointerDown, (data) => received.push({ ...data }));
    attachPointerInput(webHostInputIngress, manager, createWebInputIngressSource(first));
    attachPointerInput(webHostInputIngress, manager, createWebInputIngressSource(second));

    first.dispatchEvent(createPointerEvent('pointerdown', { clientX: 20, clientY: 30, pointerId: 4 }));
    detachPointerInput(manager, createWebInputIngressSource(first));
    first.dispatchEvent(createPointerEvent('pointerdown'));
    second.dispatchEvent(createPointerEvent('pointerdown', { pressure: 0.5, tiltX: 10 }));
    expect(received).toHaveLength(2);
    expect(received[0]).toMatchObject({ pointerId: 4, x: 20, y: 30 });
    expect(received[1]).toMatchObject({ pressure: 0.5, tiltX: 10 });
    detachPointerInput(manager, createWebInputIngressSource(second));
  });

  it('delivers canvas pointer positions in logical units on an offset, CSS-scaled, letterboxed ratio-2 canvas', () => {
    const manager = createInputManager();
    const canvas = createLetterboxedCanvas();
    const received: number[][] = [];
    connectSignal(manager.onPointerDown, (data) => received.push([data.x, data.y]));
    connectSignal(manager.onWheel, (data) => received.push([data.x, data.y]));
    attachPointerInput(webHostInputIngress, manager, createWebInputIngressSource(canvas, 2));
    attachWheelInput(webHostInputIngress, manager, createWebInputIngressSource(canvas, 2));

    // The centre of the logical 550x400 surface, then its top-left corner, then a point in the left bar.
    canvas.dispatchEvent(createPointerEvent('pointerdown', { clientX: 306, clientY: 191 }));
    canvas.dispatchEvent(createPointerEvent('pointerdown', { clientX: 99.75, clientY: 41 }));
    canvas.dispatchEvent(createWheelEvent({ clientX: 31, clientY: 191 }));
    detachPointerInput(manager, createWebInputIngressSource(canvas));
    detachWheelInput(manager, createWebInputIngressSource(canvas));
    expect(received[0][0]).toBeCloseTo(275);
    expect(received[0][1]).toBeCloseTo(200);
    expect(received[1][0]).toBeCloseTo(0);
    expect(received[1][1]).toBeCloseTo(0);
    expect(received[2][0]).toBeLessThan(0);
    expect(received[2][1]).toBeCloseTo(200);
  });

  it('delivers whole positions on an unscaled canvas as whole logical units at any pixel ratio', () => {
    for (const ratio of [1, 1.25, 1.5, 2]) {
      const manager = createInputManager();
      const canvas = document.createElement('canvas');
      canvas.width = 800 * ratio;
      canvas.height = 600 * ratio;
      setWebElementLayout(canvas, { borderLeft: 0, borderTop: 0, height: 600, left: 0, top: 0, width: 800 });
      const received: number[][] = [];
      connectSignal(manager.onPointerMove, (data) => received.push([data.x, data.y]));
      attachPointerInput(webHostInputIngress, manager, createWebInputIngressSource(canvas, ratio));
      const expected: number[][] = [];
      for (let x = 0; x < 800; x += 11) {
        const y = (x * 7) % 600;
        expected.push([x, y]);
        canvas.dispatchEvent(createPointerEvent('pointermove', { clientX: x, clientY: y }));
      }
      detachPointerInput(manager, createWebInputIngressSource(canvas));
      expect(received).toEqual(expected);
    }
  });

  it('delivers element pointer positions in CSS pixels of its content box', () => {
    const manager = createInputManager();
    const element = document.createElement('div');
    element.style.paddingLeft = '6px';
    element.style.paddingTop = '8px';
    setWebElementLayout(element, { left: 100, top: 50, width: 216, height: 118, borderLeft: 2, borderTop: 2 });
    const received: number[][] = [];
    connectSignal(manager.onPointerMove, (data) => received.push([data.x, data.y]));
    attachPointerInput(webHostInputIngress, manager, createWebInputIngressSource(element, 2));

    element.dispatchEvent(createPointerEvent('pointermove', { clientX: 118, clientY: 70 }));
    detachPointerInput(manager, createWebInputIngressSource(element));
    expect(received).toEqual([[10, 10]]);
  });

  it('reports the pointer entering its target with an unreported device', () => {
    const manager = createInputManager();
    const element = document.createElement('div');
    const received: InputPointerData[] = [];
    connectSignal(manager.onPointerEnter, (data) => received.push({ ...data }));
    attachPointerInput(webHostInputIngress, manager, createWebInputIngressSource(element));

    element.dispatchEvent(createPointerEvent('pointerenter', { clientX: 3, clientY: 5, pointerId: 6 }));
    detachPointerInput(manager, createWebInputIngressSource(element));
    element.dispatchEvent(createPointerEvent('pointerenter'));
    expect(received).toHaveLength(1);
    expect(received[0]).toMatchObject({ deviceId: -1, pointerId: 6, x: 3, y: 5 });
  });

  it('reports the pointer leaving its target with an unreported device', () => {
    const manager = createInputManager();
    const element = document.createElement('div');
    const received: InputPointerData[] = [];
    connectSignal(manager.onPointerLeave, (data) => received.push({ ...data }));
    attachPointerInput(webHostInputIngress, manager, createWebInputIngressSource(element));

    element.dispatchEvent(createPointerEvent('pointerleave', { clientX: 7, clientY: 9, pointerId: 2 }));
    detachPointerInput(manager, createWebInputIngressSource(element));
    element.dispatchEvent(createPointerEvent('pointerleave'));
    expect(received).toHaveLength(1);
    expect(received[0]).toMatchObject({ deviceId: -1, pointerId: 2, x: 7, y: 9 });
  });

  it('normalizes relative pointer input from the owner document', () => {
    const manager = createInputManager();
    const element = document.createElement('div');
    let received: Readonly<InputPointerData> | null = null;
    connectSignal(manager.onPointerMoveRelative, (data) => {
      received = { ...data };
    });
    attachRelativePointerInput(webHostInputIngress, manager, createWebInputIngressSource(element), {
      preventDefault: true,
    });

    const event = new MouseEvent('mousemove', {
      cancelable: true,
      clientX: 7,
      clientY: 9,
      ctrlKey: true,
      movementX: 2,
      movementY: 4,
    });
    element.ownerDocument.dispatchEvent(event);
    expect(received).toMatchObject({
      ctrlKey: true,
      deltaX: 2,
      deltaY: 4,
      pointerType: 'mouse',
      x: 7,
      y: 9,
    });
    expect(event.defaultPrevented).toBe(true);
    detachRelativePointerInput(manager, createWebInputIngressSource(element));
  });

  it('normalizes text and composition input', () => {
    const manager = createInputManager();
    const element = document.createElement('div');
    const received: Array<Readonly<{ composing: boolean; text: string }>> = [];
    connectSignal(manager.onTextInput, (data) => received.push({ composing: data.isComposing, text: data.text }));
    connectSignal(manager.onTextEdit, (data) => received.push({ composing: data.isComposing, text: data.text }));
    attachTextInput(webHostInputIngress, manager, createWebInputIngressSource(element));

    element.dispatchEvent(new InputEvent('beforeinput', { data: 'x' }));
    element.dispatchEvent(new CompositionEvent('compositionupdate', { data: 'hi' }));
    detachTextInput(manager, createWebInputIngressSource(element));
    element.dispatchEvent(new InputEvent('beforeinput', { data: 'ignored' }));
    expect(received).toEqual([
      { composing: false, text: 'x' },
      { composing: true, text: 'hi' },
    ]);
  });

  it('normalizes wheel deltas and mode', () => {
    const manager = createInputManager();
    const element = document.createElement('div');
    let received: Readonly<InputPointerData> | null = null;
    connectSignal(manager.onWheel, (data) => {
      received = { ...data };
    });
    attachWheelInput(webHostInputIngress, manager, createWebInputIngressSource(element));

    element.dispatchEvent(createWheelEvent({ deltaMode: WheelEvent.DOM_DELTA_LINE, deltaY: -3 }));
    expect(received).toMatchObject({ deltaY: -3, wheelMode: 'lines' });
    detachWheelInput(manager, createWebInputIngressSource(element));
  });

  it('does not deliver any family while its sink is disabled', () => {
    const manager = createInputManager();
    const keyboard = document.createElement('input');
    const pointer = document.createElement('div');
    let fired = 0;
    connectSignal(manager.onKeyDown, () => fired++);
    connectSignal(manager.onPointerDown, () => fired++);
    attachKeyboardInput(webHostInputIngress, manager, createWebInputIngressSource(keyboard));
    attachPointerInput(webHostInputIngress, manager, createWebInputIngressSource(pointer));
    manager.enabled = false;

    keyboard.dispatchEvent(createKeyboardEvent('keydown', { code: 'KeyA', key: 'a' }));
    pointer.dispatchEvent(createPointerEvent('pointerdown'));
    expect(fired).toBe(0);
    detachKeyboardInput(manager, createWebInputIngressSource(keyboard));
    detachPointerInput(manager, createWebInputIngressSource(pointer));
  });
});

describe('webHostInputGamepadRumble', () => {
  it('plays and resets dual rumble through the connected pad actuator', () => {
    const playEffect = vi.fn(() => Promise.resolve('complete'));
    const reset = vi.fn(() => Promise.resolve('complete'));
    const gamepad = {
      ...createGamepad(7, 'Pad'),
      vibrationActuator: { playEffect, reset },
    } as unknown as Gamepad;
    Object.defineProperty(navigator, 'getGamepads', {
      configurable: true,
      value: () => [gamepad],
    });

    expect(
      webHostInputGamepadRumble.play(7, {
        durationMs: -2,
        strongMagnitude: 2,
        weakMagnitude: 0.25,
      }),
    ).toBe(true);
    expect(playEffect).toHaveBeenCalledWith('dual-rumble', {
      duration: 0,
      strongMagnitude: 1,
      weakMagnitude: 0.25,
    });
    expect(webHostInputGamepadRumble.reset(7)).toBe(true);
    expect(reset).toHaveBeenCalledOnce();
    expect(webHostInputGamepadRumble.play(8, { durationMs: 1, strongMagnitude: 1, weakMagnitude: 1 })).toBe(false);
  });
});

describe('webHostInputIngress', () => {
  it('implements all six input attachment families', () => {
    const backend = webHostInputIngress;
    expect(backend.attachGamepad).toBeTypeOf('function');
    expect(backend.attachKeyboard).toBeTypeOf('function');
    expect(backend.attachPointer).toBeTypeOf('function');
    expect(backend.attachRelativePointer).toBeTypeOf('function');
    expect(backend.attachText).toBeTypeOf('function');
    expect(backend.attachWheel).toBeTypeOf('function');
  });

  it('owns gamepad polling and emits only changed Web state', () => {
    const frames = installManualAnimationFrames();
    const getGamepads = vi.fn<() => Gamepad[]>();
    Object.defineProperty(navigator, 'getGamepads', { configurable: true, value: getGamepads });
    const manager = createInputManager();
    const axes: number[] = [];
    const buttons: number[] = [];
    connectSignal(manager.onGamepadAxisMove, (data) => axes.push(data.value));
    connectSignal(manager.onGamepadButtonUp, (data) => buttons.push(data.value));
    attachGamepadInput(webHostInputIngress, manager, createWebInputIngressSource(window));

    const initial = createGamepad(0, 'Pad', [0.25], [{ pressed: true, touched: true, value: 1 }]);
    getGamepads.mockReturnValue([initial]);
    window.dispatchEvent(createGamepadEvent('gamepadconnected', initial));
    frames.runAllCurrent();
    expect(axes).toEqual([]);
    expect(buttons).toEqual([]);

    getGamepads.mockReturnValue([createGamepad(0, 'Pad', [0.75], [{ pressed: false, touched: false, value: 0 }])]);
    frames.runAllCurrent();
    expect(axes).toEqual([0.75]);
    expect(buttons).toEqual([0]);
    frames.runAllCurrent();
    expect(axes).toEqual([0.75]);
    expect(buttons).toEqual([0]);
    detachGamepadInput(manager, createWebInputIngressSource(window));
  });

  it('reports browser USB vendor and product IDs when the gamepad ID carries them', () => {
    installManualAnimationFrames();
    const manager = createInputManager();
    const connected: InputGamepadConnectData[] = [];
    connectSignal(manager.onGamepadConnect, (data) => connected.push({ ...data }));
    attachGamepadInput(webHostInputIngress, manager, createWebInputIngressSource(window));

    const gamepad = createGamepad(3, 'Vendor: 045e Product: 028e Xbox Controller');
    window.dispatchEvent(createGamepadEvent('gamepadconnected', gamepad));
    expect(connected).toEqual([
      {
        gamepad: 3,
        id: gamepad.id,
        mapping: 'standard',
        productId: 0x028e,
        vendorId: 0x045e,
      },
    ]);
    detachGamepadInput(manager, createWebInputIngressSource(window));
  });

  it('keeps Web polling state and releases independent per source', () => {
    const frames = installManualAnimationFrames();
    const getGamepads = vi.fn<() => Gamepad[]>().mockReturnValue([createGamepad(0, 'Pad', [0.5], [])]);
    Object.defineProperty(navigator, 'getGamepads', { configurable: true, value: getGamepads });
    const firstSource = new EventTarget();
    const secondSource = new EventTarget();
    const firstManager = createInputManager();
    const secondManager = createInputManager();
    let firstMoves = 0;
    let secondMoves = 0;
    connectSignal(firstManager.onGamepadAxisMove, () => firstMoves++);
    connectSignal(secondManager.onGamepadAxisMove, () => secondMoves++);
    attachGamepadInput(webHostInputIngress, firstManager, createWebInputIngressSource(firstSource));
    attachGamepadInput(webHostInputIngress, secondManager, createWebInputIngressSource(secondSource));

    frames.runAllCurrent();
    expect([firstMoves, secondMoves]).toEqual([1, 1]);
    detachGamepadInput(firstManager, createWebInputIngressSource(firstSource));
    getGamepads.mockReturnValue([createGamepad(0, 'Pad', [0.75], [])]);
    frames.runAllCurrent();
    expect([firstMoves, secondMoves]).toEqual([1, 2]);
    detachGamepadInput(secondManager, createWebInputIngressSource(secondSource));
    expect(frames.pending.size).toBe(0);
  });

  it('cannot resurrect Web polling when detached from a sink callback', () => {
    const frames = installManualAnimationFrames();
    Object.defineProperty(navigator, 'getGamepads', {
      configurable: true,
      value: () => [createGamepad(0, 'Pad', [0.5], [])],
    });
    const manager = createInputManager();
    connectSignal(manager.onGamepadAxisMove, () => detachGamepadInput(manager, createWebInputIngressSource(window)));
    attachGamepadInput(webHostInputIngress, manager, createWebInputIngressSource(window));

    frames.runAllCurrent();
    expect(frames.pending.size).toBe(0);
    expect(frames.cancel).toHaveBeenCalledOnce();
  });

  it('routes two window identities only to their corresponding managers', () => {
    installManualAnimationFrames();
    const firstFrame = document.createElement('iframe');
    const secondFrame = document.createElement('iframe');
    document.body.append(firstFrame, secondFrame);
    const firstWindow = firstFrame.contentWindow!;
    const secondWindow = secondFrame.contentWindow!;
    const firstManager = createInputManager();
    const secondManager = createInputManager();
    const firstEvents: number[] = [];
    const secondEvents: number[] = [];
    connectSignal(firstManager.onKeyDown, (data) => firstEvents.push(data.keyCode));
    connectSignal(secondManager.onKeyDown, (data) => secondEvents.push(data.keyCode));
    attachKeyboardInput(webHostInputIngress, firstManager, createWebInputIngressSource(firstWindow));
    attachKeyboardInput(webHostInputIngress, secondManager, createWebInputIngressSource(secondWindow));

    firstWindow.dispatchEvent(createKeyboardEvent('keydown', { code: 'KeyA', key: 'a' }));
    expect(firstEvents).toEqual([KeyCode.A]);
    expect(secondEvents).toEqual([]);

    secondWindow.dispatchEvent(createKeyboardEvent('keydown', { code: 'KeyB', key: 'b' }));
    expect(firstEvents).toEqual([KeyCode.A]);
    expect(secondEvents).toEqual([KeyCode.B]);

    detachKeyboardInput(firstManager, createWebInputIngressSource(firstWindow));
    detachKeyboardInput(secondManager, createWebInputIngressSource(secondWindow));
    firstFrame.remove();
    secondFrame.remove();
  });

  it('returns inert releases for native source identities the Web adapter cannot interpret', () => {
    const frames = installManualAnimationFrames();
    const backend = webHostInputIngress;
    const source = { provider: backend.provider, handle: {} };
    const sink = {} as InputIngressSink;
    expect(() => backend.attachKeyboard(source, sink)()).not.toThrow();
    expect(() => backend.attachGamepad(source, sink)()).not.toThrow();
    expect(frames.request).not.toHaveBeenCalled();
  });
});

function createGamepad(
  index: number,
  id: string,
  axes: readonly number[] = [],
  buttons: readonly GamepadButton[] = [],
): Gamepad {
  return {
    axes,
    buttons,
    connected: true,
    id,
    index,
    mapping: 'standard',
    timestamp: 0,
  } as unknown as Gamepad;
}

function createGamepadEvent(type: string, gamepad: Gamepad): Event {
  const event = new Event(type, { bubbles: false }) as GamepadEvent;
  Object.defineProperty(event, 'gamepad', { value: gamepad });
  return event;
}

// A ratio-2 canvas for a logical 550x400 surface (backing 1100x800), laid out as a 1100x600 CSS box with a
// 2px border, shown with object-fit: contain, then halved by a CSS transform and placed at (30, 40). The
// backing store is drawn 825x600 inside the box, centred with 137.5px bars at left and right.
function createLetterboxedCanvas(): HTMLCanvasElement {
  const canvas = document.createElement('canvas');
  canvas.width = 1100;
  canvas.height = 800;
  canvas.style.objectFit = 'contain';
  setWebElementLayout(canvas, {
    borderLeft: 2,
    borderTop: 2,
    height: 604,
    left: 30,
    scale: 0.5,
    top: 40,
    width: 1104,
  });
  return canvas;
}

function createKeyboardEvent(type: string, options: KeyboardEventInit = {}): KeyboardEvent {
  return new KeyboardEvent(type, {
    bubbles: true,
    cancelable: true,
    ...options,
  });
}

function createPointerEvent(
  type: string,
  options: Partial<PointerEvent> & { pressure?: number; tiltX?: number; tiltY?: number } = {},
): PointerEvent {
  const event = new Event(type, { bubbles: true, cancelable: true }) as PointerEvent;
  Object.defineProperties(event, {
    altKey: { value: options.altKey ?? false },
    button: { value: options.button ?? 0 },
    buttons: { value: options.buttons ?? 1 },
    clientX: { value: options.clientX ?? 0 },
    clientY: { value: options.clientY ?? 0 },
    ctrlKey: { value: options.ctrlKey ?? false },
    height: { value: 1 },
    isPrimary: { value: options.isPrimary ?? true },
    metaKey: { value: options.metaKey ?? false },
    pointerId: { value: options.pointerId ?? 0 },
    pointerType: { value: options.pointerType ?? 'mouse' },
    pressure: { value: options.pressure ?? 0 },
    shiftKey: { value: options.shiftKey ?? false },
    tiltX: { value: options.tiltX ?? 0 },
    tiltY: { value: options.tiltY ?? 0 },
    twist: { value: 0 },
    width: { value: 1 },
  });
  return event;
}

function createWheelEvent(options: WheelEventInit = {}): WheelEvent {
  return new WheelEvent('wheel', {
    bubbles: true,
    cancelable: true,
    clientX: 0,
    clientY: 0,
    deltaX: 0,
    deltaY: 0,
    ...options,
  });
}

// Gives a jsdom element the layout a browser would: `width` / `height` are its border-box layout size, the
// borders are equal on both sides, and `scale` is a CSS transform applied to the bounding rect.
function setWebElementLayout(
  element: HTMLElement,
  layout: Readonly<{
    borderLeft: number;
    borderTop: number;
    height: number;
    left: number;
    scale?: number;
    top: number;
    width: number;
  }>,
): void {
  const scale = layout.scale ?? 1;
  Object.defineProperties(element, {
    clientHeight: { value: layout.height - 2 * layout.borderTop },
    clientLeft: { value: layout.borderLeft },
    clientTop: { value: layout.borderTop },
    clientWidth: { value: layout.width - 2 * layout.borderLeft },
    offsetHeight: { value: layout.height },
    offsetWidth: { value: layout.width },
  });
  element.getBoundingClientRect = () =>
    new DOMRect(layout.left, layout.top, layout.width * scale, layout.height * scale);
}

function installManualAnimationFrames(): Readonly<{
  cancel: ReturnType<typeof vi.fn>;
  pending: Map<number, FrameRequestCallback>;
  request: ReturnType<typeof vi.fn>;
  runAllCurrent(): void;
}> {
  let nextHandle = 1;
  const pending = new Map<number, FrameRequestCallback>();
  const request = vi.fn((callback: FrameRequestCallback): number => {
    const handle = nextHandle++;
    pending.set(handle, callback);
    return handle;
  });
  const cancel = vi.fn((handle: number): void => {
    pending.delete(handle);
  });
  vi.stubGlobal('requestAnimationFrame', request);
  vi.stubGlobal('cancelAnimationFrame', cancel);
  return {
    cancel,
    pending,
    request,
    runAllCurrent(): void {
      const current = [...pending.entries()];
      for (const [handle, callback] of current) {
        if (!pending.delete(handle)) continue;
        callback(performance.now());
      }
    },
  };
}
