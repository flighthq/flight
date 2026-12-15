import type { InputIngressSource, ProviderRef } from '@flighthq/host/contract';
import { connectSignal } from '@flighthq/signals/contract';
import type { Signal } from '@flighthq/signals/contract';
import { describe, expect, it } from 'vitest';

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
  dispatchInputGamepadAxisMove,
  dispatchInputGamepadButtonDown,
  dispatchInputGamepadButtonUp,
  dispatchInputGamepadConnect,
  dispatchInputGamepadDisconnect,
  dispatchInputKeyDown,
  dispatchInputKeyUp,
  dispatchInputPointerCancel,
  dispatchInputPointerDown,
  dispatchInputPointerEnter,
  dispatchInputPointerLeave,
  dispatchInputPointerMove,
  dispatchInputPointerMoveRelative,
  dispatchInputPointerUp,
  dispatchInputTextEdit,
  dispatchInputTextInput,
  dispatchInputWheel,
  playInputGamepadRumble,
  resetInputGamepadRumble,
  setInputCursorPosition,
  setInputTextCandidateRectangle,
} from './contract.ts';
import type {
  AttachInputOptions,
  GamepadRumbleOptions,
  HostInputGamepadRumbleCapability,
  HostInputCursorPositionCapability,
  HostInputIngressCapability,
  HostInputTextInputCapability,
  InputIngressAttach,
  InputIngressRelease,
  InputIngressSink,
  InputGamepadAxisData,
  InputGamepadButtonData,
  InputGamepadConnectData,
  InputKeyboardData,
  InputManagerRaw,
  InputPointerData,
  InputTextCandidateRectangle,
  InputTextData,
} from './contract.ts';

interface Recorder {
  attachments: { value: Array<readonly [string, InputIngressSource]> };
  releases: { value: string[] };
  sinks: { value: InputIngressSink[] };
}

function createSource(): InputIngressSource {
  return { provider: identity(), handle: identity() };
}

function createRecorder(): Recorder {
  return { attachments: { value: [] as never[] }, releases: { value: [] as never[] }, sinks: { value: [] as never[] } };
}

function recordingHost(recorder: Recorder): HostInputIngressCapability {
  const attach = (kind: string): InputIngressAttach => {
    const recorded = recorder;
    return (
      source: Readonly<InputIngressSource>,
      sink: InputIngressSink,
      _options: Readonly<AttachInputOptions> | undefined,
    ) => {
      recorded.attachments.value.push([String(kind), source]);
      recorded.sinks.value.push(sink);
      const releases = recorded.releases;
      const release: InputIngressRelease = () => {
        releases.value.push(String(kind));
      };
      return release;
    };
  };
  return {
    provider: identity(),
    attachGamepad: attach('gamepad'),
    attachKeyboard: attach('keyboard'),
    attachPointer: attach('pointer'),
    attachRelativePointer: attach('relativePointer'),
    attachText: attach('text'),
    attachWheel: attach('wheel'),
  };
}

function keyboardData(keyCode: number): InputKeyboardData {
  return {
    altKey: false,
    capsLock: false,
    code: '',
    ctrlKey: false,
    key: '',
    keyCode: keyCode,
    location: 0,
    metaKey: false,
    modifier: 0,
    numLock: false,
    repeat: false,
    shiftKey: false,
    timeStamp: 0.0,
  };
}

function identity(): Readonly<number[]> {
  return [] as never[];
}

function pointerData(pointerId: number): InputPointerData {
  return {
    altKey: false,
    button: 0,
    buttons: 1,
    ctrlKey: false,
    deltaX: 0,
    deltaY: 0,
    deviceId: 1,
    height: 1,
    isPrimary: true,
    metaKey: false,
    pointerId,
    pointerType: 'mouse',
    pressure: 0.5,
    shiftKey: false,
    tiltX: 0,
    tiltY: 0,
    timeStamp: 1,
    twist: 0,
    wheelMode: 'pixels',
    width: 1,
    x: 10,
    y: 20,
  };
}

function expectPortableDispatch<T>(signal: Signal<T>, dispatch: (data: Readonly<T>) => void, data: T): void {
  let received: T | undefined;
  connectSignal(signal, (value) => {
    received = value;
  });
  dispatch(data);
  expect(received).toBe(data);
}

describe('attachGamepadInput', () => {
  it('binds the exact source through the ingress provider', () => {
    const recorder = createRecorder();
    const host = recordingHost(recorder);
    const manager = createInputManager();
    const source: InputIngressSource = createSource();
    attachGamepadInput(host, manager, source, undefined);
    const attachments = recorder.attachments.value;
    expect(attachments.length).toEqual(1);
    expect(attachments[0][0]).toEqual('gamepad');
    const attached: InputIngressSource = attachments[0][1];
    expect(attached.handle === source.handle).toBe(true);
  });
});

describe('attachKeyboardInput', () => {
  it('forwards normalized events and respects the enabled flag', () => {
    const recorder = createRecorder();
    const host = recordingHost(recorder);
    const manager = createInputManager();
    const events: { value: string[] } = { value: [] as never[] };
    const captured = events;
    connectSignal(manager!.onKeyDown, (_data: Readonly<InputKeyboardData>) => captured.value.push('key'), undefined);
    attachKeyboardInput(host, manager, createSource(), undefined);
    const sink = recorder.sinks.value[0];
    sink.keyDown(keyboardData(65));
    dispatchInputKeyDown(manager, keyboardData(66));
    expect(events.value.length).toEqual(2);
    manager!.enabled = false;
    sink.keyDown(keyboardData(65));
    dispatchInputKeyDown(manager, keyboardData(66));
    expect(events.value.length).toEqual(2);
  });
});

describe('attachPointerInput', () => {
  it('forwards a pointer enter with its device while enabled', () => {
    const recorder = createRecorder();
    const host = recordingHost(recorder);
    const manager = createInputManager();
    const seen: Array<[number, number]> = [];
    connectSignal(manager!.onPointerEnter, (data: Readonly<InputPointerData>) => seen.push([data.x, data.deviceId]));
    attachPointerInput(host, manager, createSource(), undefined);
    const sink = recorder.sinks.value[0];
    const data: InputPointerData = {
      altKey: false,
      button: 0,
      buttons: 0,
      ctrlKey: false,
      deltaX: 0,
      deltaY: 0,
      deviceId: 3,
      height: 1,
      isPrimary: true,
      metaKey: false,
      pointerId: 0,
      pointerType: 'touch',
      pressure: 0,
      shiftKey: false,
      tiltX: 0,
      tiltY: 0,
      timeStamp: 0,
      twist: 0,
      wheelMode: 'unknown',
      width: 1,
      x: 12,
      y: 4,
    };
    sink.pointerEnter(data);
    dispatchInputPointerEnter(manager, data);
    manager!.enabled = false;
    sink.pointerEnter(data);
    dispatchInputPointerEnter(manager, data);
    expect(seen).toEqual([
      [12, 3],
      [12, 3],
    ]);
  });

  it('forwards a pointer leave with its device while enabled', () => {
    const recorder = createRecorder();
    const host = recordingHost(recorder);
    const manager = createInputManager();
    const seen: Array<[number, number]> = [];
    connectSignal(manager!.onPointerLeave, (data: Readonly<InputPointerData>) => seen.push([data.x, data.deviceId]));
    attachPointerInput(host, manager, createSource(), undefined);
    const sink = recorder.sinks.value[0];
    const data: InputPointerData = {
      altKey: false,
      button: 0,
      buttons: 0,
      ctrlKey: false,
      deltaX: 0,
      deltaY: 0,
      deviceId: 3,
      height: 1,
      isPrimary: true,
      metaKey: false,
      pointerId: 0,
      pointerType: 'touch',
      pressure: 0,
      shiftKey: false,
      tiltX: 0,
      tiltY: 0,
      timeStamp: 0,
      twist: 0,
      wheelMode: 'unknown',
      width: 1,
      x: 12,
      y: 4,
    };
    sink.pointerLeave(data);
    dispatchInputPointerLeave(manager, data);
    manager!.enabled = false;
    sink.pointerLeave(data);
    dispatchInputPointerLeave(manager, data);
    expect(seen).toEqual([
      [12, 3],
      [12, 3],
    ]);
  });

  it('reattaching the same source releases the old origin once', () => {
    const recorder = createRecorder();
    const host = recordingHost(recorder);
    const manager = createInputManager();
    const source = createSource();
    attachPointerInput(host, manager, source, undefined);
    attachPointerInput(host, manager, source, undefined);
    expect(recorder.releases.value).toEqual(['pointer']);
    detachPointerInput(manager, source);
    detachPointerInput(manager, source);
    expect(recorder.releases.value.length).toEqual(2);
  });
});

describe('attachRelativePointerInput', () => {
  it('binds relative pointer ingress', () => {
    const recorder = createRecorder();
    const host = recordingHost(recorder);
    attachRelativePointerInput(host, createInputManager(), createSource(), undefined);
    expect(recorder.attachments.value[0][0]).toEqual('relativePointer');
  });
});

describe('attachTextInput', () => {
  it('binds text ingress', () => {
    const recorder = createRecorder();
    const host = recordingHost(recorder);
    attachTextInput(host, createInputManager(), createSource(), undefined);
    expect(recorder.attachments.value[0][0]).toEqual('text');
  });
});

describe('attachWheelInput', () => {
  it('binds wheel ingress', () => {
    const recorder = createRecorder();
    const host = recordingHost(recorder);
    attachWheelInput(host, createInputManager(), createSource(), undefined);
    expect(recorder.attachments.value[0][0]).toEqual('wheel');
  });
});

describe('detachGamepadInput', () => {
  it('releases the attachment', () => {
    const recorder = createRecorder();
    const host = recordingHost(recorder);
    const manager = createInputManager();
    const source = createSource();
    attachGamepadInput(host, manager, source, undefined);
    detachGamepadInput(manager, source);
    detachGamepadInput(manager, source);
    expect(recorder.releases.value).toEqual(['gamepad']);
  });
});

describe('detachKeyboardInput', () => {
  it('ends only its own binding', () => {
    const recorder = createRecorder();
    const host = recordingHost(recorder);
    const manager = createInputManager();
    const kept = createSource();
    const dropped = createSource();
    attachKeyboardInput(host, manager, kept, undefined);
    attachKeyboardInput(host, manager, dropped, undefined);
    detachKeyboardInput(manager, dropped);
    expect(recorder.releases.value.length).toEqual(1);
    detachKeyboardInput(manager, kept);
    expect(recorder.releases.value.length).toEqual(2);
  });
});

describe('detachPointerInput', () => {
  it('is idempotent when never attached', () => {
    const manager = createInputManager();
    detachPointerInput(manager, createSource());
    detachPointerInput(manager, createSource());
  });
});

describe('detachRelativePointerInput', () => {
  it('releases relative pointer ingress', () => {
    const recorder = createRecorder();
    const host = recordingHost(recorder);
    const manager = createInputManager();
    const source = createSource();
    attachRelativePointerInput(host, manager, source, undefined);
    detachRelativePointerInput(manager, source);
    expect(recorder.releases.value.length).toEqual(1);
  });
});

describe('detachTextInput', () => {
  it('releases text ingress', () => {
    const recorder = createRecorder();
    const host = recordingHost(recorder);
    const manager = createInputManager();
    const source = createSource();
    attachTextInput(host, manager, source, undefined);
    detachTextInput(manager, source);
    expect(recorder.releases.value.length).toEqual(1);
  });
});

describe('detachWheelInput', () => {
  it('releases wheel ingress', () => {
    const recorder = createRecorder();
    const host = recordingHost(recorder);
    const manager = createInputManager();
    const source = createSource();
    attachWheelInput(host, manager, source, undefined);
    detachWheelInput(manager, source);
    expect(recorder.releases.value.length).toEqual(1);
  });
});

describe('dispatchInputGamepadAxisMove', () => {
  it('emits the normalized event through the manager signal', () => {
    const manager: InputManagerRaw = createInputManager();
    const data: InputGamepadAxisData = { axis: 1, gamepad: 2, timeStamp: 3, value: 0.5 };
    expectPortableDispatch(manager.onGamepadAxisMove, (event) => dispatchInputGamepadAxisMove(manager, event), data);
  });
});

describe('dispatchInputGamepadButtonDown', () => {
  it('emits the normalized event through the manager signal', () => {
    const manager: InputManagerRaw = createInputManager();
    const data: InputGamepadButtonData = { button: 1, gamepad: 2, timeStamp: 3, value: 1 };
    expectPortableDispatch(
      manager.onGamepadButtonDown,
      (event) => dispatchInputGamepadButtonDown(manager, event),
      data,
    );
  });
});

describe('dispatchInputGamepadButtonUp', () => {
  it('emits the normalized event through the manager signal', () => {
    const manager: InputManagerRaw = createInputManager();
    const data: InputGamepadButtonData = { button: 1, gamepad: 2, timeStamp: 3, value: 0 };
    expectPortableDispatch(manager.onGamepadButtonUp, (event) => dispatchInputGamepadButtonUp(manager, event), data);
  });
});

describe('dispatchInputGamepadConnect', () => {
  it('emits the normalized event through the manager signal', () => {
    const manager: InputManagerRaw = createInputManager();
    const data: InputGamepadConnectData = { gamepad: 2, id: 'pad', mapping: 'standard' };
    expectPortableDispatch(manager.onGamepadConnect, (event) => dispatchInputGamepadConnect(manager, event), data);
  });
});

describe('dispatchInputGamepadDisconnect', () => {
  it('emits the normalized event through the manager signal', () => {
    const manager: InputManagerRaw = createInputManager();
    const data: InputGamepadConnectData = { gamepad: 2, id: 'pad', mapping: 'standard' };
    expectPortableDispatch(
      manager.onGamepadDisconnect,
      (event) => dispatchInputGamepadDisconnect(manager, event),
      data,
    );
  });
});

describe('dispatchInputKeyDown', () => {
  it('emits the normalized event through the manager signal', () => {
    const manager: InputManagerRaw = createInputManager();
    const data = keyboardData(65);
    expectPortableDispatch(manager.onKeyDown, (event) => dispatchInputKeyDown(manager, event), data);
  });
});

describe('dispatchInputKeyUp', () => {
  it('emits the normalized event through the manager signal', () => {
    const manager: InputManagerRaw = createInputManager();
    const data = keyboardData(65);
    expectPortableDispatch(manager.onKeyUp, (event) => dispatchInputKeyUp(manager, event), data);
  });
});

describe('dispatchInputPointerCancel', () => {
  it('emits the normalized event through the manager signal', () => {
    const manager: InputManagerRaw = createInputManager();
    const data = pointerData(1);
    expectPortableDispatch(manager.onPointerCancel, (event) => dispatchInputPointerCancel(manager, event), data);
  });
});

describe('dispatchInputPointerDown', () => {
  it('emits the normalized event through the manager signal', () => {
    const manager: InputManagerRaw = createInputManager();
    const data = pointerData(1);
    expectPortableDispatch(manager.onPointerDown, (event) => dispatchInputPointerDown(manager, event), data);
  });
});

describe('dispatchInputPointerEnter', () => {
  it('emits the normalized event through the manager signal', () => {
    const manager: InputManagerRaw = createInputManager();
    const data = pointerData(1);
    expectPortableDispatch(manager.onPointerEnter, (event) => dispatchInputPointerEnter(manager, event), data);
  });
});

describe('dispatchInputPointerLeave', () => {
  it('emits the normalized event through the manager signal', () => {
    const manager: InputManagerRaw = createInputManager();
    const data = pointerData(1);
    expectPortableDispatch(manager.onPointerLeave, (event) => dispatchInputPointerLeave(manager, event), data);
  });
});

describe('dispatchInputPointerMove', () => {
  it('emits the normalized event through the manager signal', () => {
    const manager: InputManagerRaw = createInputManager();
    const data = pointerData(1);
    expectPortableDispatch(manager.onPointerMove, (event) => dispatchInputPointerMove(manager, event), data);
  });
});

describe('dispatchInputPointerMoveRelative', () => {
  it('emits the normalized event through the manager signal', () => {
    const manager: InputManagerRaw = createInputManager();
    const data = pointerData(1);
    expectPortableDispatch(
      manager.onPointerMoveRelative,
      (event) => dispatchInputPointerMoveRelative(manager, event),
      data,
    );
  });
});

describe('dispatchInputPointerUp', () => {
  it('emits the normalized event through the manager signal', () => {
    const manager: InputManagerRaw = createInputManager();
    const data = pointerData(1);
    expectPortableDispatch(manager.onPointerUp, (event) => dispatchInputPointerUp(manager, event), data);
  });
});

describe('dispatchInputTextEdit', () => {
  it('emits the normalized event through the manager signal', () => {
    const manager: InputManagerRaw = createInputManager();
    const data: InputTextData = { isComposing: true, selectionBeginIndex: 0, selectionEndIndex: 2, text: 'ab' };
    expectPortableDispatch(manager.onTextEdit, (event) => dispatchInputTextEdit(manager, event), data);
  });
});

describe('dispatchInputTextInput', () => {
  it('emits the normalized event through the manager signal', () => {
    const manager: InputManagerRaw = createInputManager();
    const data: InputTextData = { isComposing: false, selectionBeginIndex: -1, selectionEndIndex: -1, text: 'ab' };
    expectPortableDispatch(manager.onTextInput, (event) => dispatchInputTextInput(manager, event), data);
  });
});

describe('dispatchInputWheel', () => {
  it('emits the normalized event through the manager signal', () => {
    const manager: InputManagerRaw = createInputManager();
    const data = pointerData(1);
    expectPortableDispatch(manager.onWheel, (event) => dispatchInputWheel(manager, event), data);
  });
});

describe('explicitInputIngressParameter', () => {
  it('passes each exact source identity through all six families and releases each once', () => {
    const recorder = createRecorder();
    const host = recordingHost(recorder);
    const manager = createInputManager();
    const sources = [createSource(), createSource(), createSource(), createSource(), createSource(), createSource()];
    attachGamepadInput(host, manager, sources[0], undefined);
    attachKeyboardInput(host, manager, sources[1], undefined);
    attachPointerInput(host, manager, sources[2], undefined);
    attachRelativePointerInput(host, manager, sources[3], undefined);
    attachTextInput(host, manager, sources[4], undefined);
    attachWheelInput(host, manager, sources[5], undefined);
    const attachments = recorder.attachments.value;
    expect(attachments.length).toEqual(6);
    for (let index = 0; index < attachments.length; index += 1) {
      const attached: InputIngressSource = attachments[index][1];
      const expected: InputIngressSource = sources[index];
      expect(attached.handle === expected.handle).toBe(true);
    }
    detachGamepadInput(manager, sources[0]);
    detachKeyboardInput(manager, sources[1]);
    detachPointerInput(manager, sources[2]);
    detachRelativePointerInput(manager, sources[3]);
    detachTextInput(manager, sources[4]);
    detachWheelInput(manager, sources[5]);
    detachGamepadInput(manager, sources[0]);
    detachKeyboardInput(manager, sources[1]);
    detachPointerInput(manager, sources[2]);
    detachRelativePointerInput(manager, sources[3]);
    detachTextInput(manager, sources[4]);
    detachWheelInput(manager, sources[5]);
    expect(recorder.releases.value.length).toEqual(6);
  });
});

describe('playInputGamepadRumble', () => {
  it('delegates the gamepad and options to the capability', () => {
    const capability: HostInputGamepadRumbleCapability = {
      play: (gamepad, options) =>
        gamepad === 2 &&
        options.durationMs === 120 &&
        options.strongMagnitude === 0.75 &&
        options.weakMagnitude === 0.25,
      provider: identity(),
      reset: () => false,
    };
    const options: GamepadRumbleOptions = { durationMs: 120, strongMagnitude: 0.75, weakMagnitude: 0.25 };
    expect(playInputGamepadRumble(capability, 2, options)).toBe(true);
    expect(playInputGamepadRumble(capability, 3, options)).toBe(false);
  });
});

describe('providerIdentity', () => {
  function hostWith(provider: ProviderRef, attach: InputIngressAttach): HostInputIngressCapability {
    return {
      provider: provider,
      attachGamepad: attach,
      attachKeyboard: attach,
      attachPointer: attach,
      attachRelativePointer: attach,
      attachText: attach,
      attachWheel: attach,
    };
  }
  it('facets from one provider share identity and distinct providers stay distinct', () => {
    const provider: ProviderRef = identity();
    const callback: InputIngressRelease = () => {};
    const attach: InputIngressAttach = (
      _source: Readonly<InputIngressSource>,
      _sink: InputIngressSink,
      _options: Readonly<AttachInputOptions> | undefined,
    ) => {
      return callback;
    };
    const first = hostWith(provider, attach);
    const second = hostWith(provider, attach);
    expect(first.provider === second.provider).toBe(true);
    expect(first.attachGamepad === second.attachGamepad).toBe(true);
    const other = hostWith(identity(), attach);
    expect(!(first.provider === other.provider)).toBe(true);
  });
});

describe('resetInputGamepadRumble', () => {
  it('delegates the gamepad to the capability', () => {
    const capability: HostInputGamepadRumbleCapability = {
      play: () => false,
      provider: identity(),
      reset: (gamepad) => gamepad === 1,
    };
    expect(resetInputGamepadRumble(capability, 1)).toBe(true);
    expect(resetInputGamepadRumble(capability, 0)).toBe(false);
  });
});

describe('setInputCursorPosition', () => {
  it('delegates the source and logical position to the capability', () => {
    const source = createSource();
    let recordedSource: Readonly<InputIngressSource> | undefined;
    const capability: HostInputCursorPositionCapability = {
      provider: identity(),
      setPosition: (nextSource, x, y) => {
        recordedSource = nextSource;
        return x === 12.5 && y === 34;
      },
    };
    expect(setInputCursorPosition(capability, source, 12.5, 34)).toBe(true);
    expect(recordedSource).toBe(source);
    expect(setInputCursorPosition(capability, source, 0, 0)).toBe(false);
  });
});

describe('setInputTextCandidateRectangle', () => {
  it('delegates the source and rectangle to the capability', () => {
    const source = createSource();
    const rectangle: InputTextCandidateRectangle = { height: 78, width: 56, x: 12, y: 34 };
    let recordedSource: Readonly<InputIngressSource> | undefined;
    let recordedRectangle: Readonly<InputTextCandidateRectangle> | undefined;
    const capability: HostInputTextInputCapability = {
      provider: identity(),
      setCandidateRectangle: (nextSource, nextRectangle) => {
        recordedSource = nextSource;
        recordedRectangle = nextRectangle;
        return true;
      },
    };
    expect(setInputTextCandidateRectangle(capability, source, rectangle)).toBe(true);
    expect(recordedSource).toBe(source);
    expect(recordedRectangle).toBe(rectangle);
  });
});
