import { describe, expect, it } from 'vitest';

import {
  getArgumentLiteral,
  getCppType,
  getNativeFacades,
  getRecordProperties,
  getSectionGuards,
  renderCaller,
} from './haxe-cpp-link-caller.mjs';

const FACADE = `package flight;

#if (js && flight_esm)
extern inline function applyAudioGain(samples:Dynamic, gain:Float):Void {
	flight._js._fn.Audio.applyAudioGain(samples, gain);
}
#else
extern inline function applyAudioGain(samples:#if cpp cpp.RawConstPointer<cpp.Float32> #else Dynamic #end, samplesLen:Int, gain:Float):Void {
#if hl
	flight._hl._fn.Audio.applyAudioGain(samples, samplesLen, gain);
#elseif cpp
	flight._cpp._fn.Audio.applyAudioGain(samples, samplesLen, gain);
#end
}
#end
extern inline function getAudioCurveSlope(curveFn:#if cpp cpp.Function<cpp.RawPointer<cpp.Void>->cpp.Float32->cpp.Float32, cpp.abi.Abi> #else Dynamic #end, curveCtx:Dynamic, t:Float):Float {
#elseif cpp
	return flight._cpp._fn.Audio.getAudioCurveSlope(curveFn, curveCtx, t);
}
`;

describe('getArgumentLiteral', () => {
  it('gives each hxcpp type a literal the C++ compiler accepts', () => {
    expect(getArgumentLiteral('Int')).toBe('0');
    expect(getArgumentLiteral('haxe.Int64')).toBe('0');
    expect(getArgumentLiteral('Single')).toBe('0.0');
    expect(getArgumentLiteral('Bool')).toBe('false');
    expect(getArgumentLiteral('Null<Int>')).toBe('null');
    expect(getArgumentLiteral('#if cpp cpp.RawConstPointer<cpp.Float32> #else Dynamic #end')).toBe('null');
    expect(getArgumentLiteral('flight.Physics2DBodyType')).toBe('cast null');
  });
});

describe('getCppType', () => {
  it('takes the hxcpp branch of a per-target type', () => {
    expect(getCppType('#if cpp cpp.RawConstPointer<cpp.UInt8> #else Dynamic #end')).toBe(
      'cpp.RawConstPointer<cpp.UInt8>',
    );
    expect(getCppType('Float')).toBe('Float');
  });
});

describe('getNativeFacades', () => {
  it('reads only facades that call an hxcpp extern, keeping per-target and callback types whole', () => {
    expect(getNativeFacades(FACADE)).toEqual([
      {
        name: 'applyAudioGain',
        params: ['#if cpp cpp.RawConstPointer<cpp.Float32> #else Dynamic #end', 'Int', 'Float'],
      },
      {
        name: 'getAudioCurveSlope',
        params: [
          '#if cpp cpp.Function<cpp.RawPointer<cpp.Void>->cpp.Float32->cpp.Float32, cpp.abi.Abi> #else Dynamic #end',
          'Dynamic',
          'Float',
        ],
      },
    ]);
  });
});

describe('getRecordProperties', () => {
  it('reads the field properties of a record whose accessors cross the C surface', () => {
    const source = `package flight._cpp;

private extern class NodeInteractionState_Ffi {
}

abstract NodeInteractionState(cpp.Star<cpp.Void>) {
	public var focusable(get, set):Bool;
	public var tabIndex(get, null):Int;
}`;
    expect(getRecordProperties(source)).toEqual({
      name: 'NodeInteractionState',
      properties: [
        { get: true, name: 'focusable', set: true },
        { get: true, name: 'tabIndex', set: false },
      ],
    });
    expect(getRecordProperties('abstract Opaque(cpp.Star<cpp.Void>) {}')).toBeNull();
  });
});

describe('getSectionGuards', () => {
  it('defines the header section guards the generated bindings name, and no others', () => {
    const header = '#ifndef FLIGHT_FFI_H\n#ifdef FLIGHT_HOST_CANVAS\n#endif\n#ifdef FLIGHT_HOST_SDL\n#endif\n';
    expect(getSectionGuards(header, ['// FLIGHT_HOST_CANVAS section'])).toEqual(['FLIGHT_HOST_CANVAS']);
    expect(getSectionGuards(header, ['package flight;'])).toEqual([]);
  });
});

describe('renderCaller', () => {
  it('links against the library and calls everything only in a branch it never takes', () => {
    const source = renderCaller(['flight.Audio.applyAudioGain(null, 0, 0.0);'], '/ffi/include', '/ffi/lib');
    expect(source).toContain("<compilerflag value='/ffi/include/flight_ffi.h'/>");
    expect(source).toContain("<lib name='-lflight_ffi'/>");
    expect(source).toContain('if (Sys.args().length == 7919) {');
    expect(source).toContain('\t\tflight.Audio.applyAudioGain(null, 0, 0.0);');
    expect(source).toContain('HXCPP_LINK_OK calls=1');
    expect(renderCaller([], '/i', '/l', ['FLIGHT_HOST_CANVAS'])).toContain(
      "<compilerflag value='-DFLIGHT_HOST_CANVAS'/>",
    );
  });
});
