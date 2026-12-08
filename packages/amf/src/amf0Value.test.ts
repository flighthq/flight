import { decodeAmf0Value, encodeAmf0Value, explainAmf0ValueDecode, explainAmf0ValueEncode } from './amf0Value.ts';
import { AmfDecodeFailureReason, AmfEncodeFailureReason } from './types.ts';
import type { AmfMember, AmfValue } from './types.ts';

function amfArray(dense: AmfValue[]): AmfValue {
  return { kind: 'Array', value: { associative: [], dense } };
}

function amfMember(name: string, value: AmfValue): AmfMember {
  return { name, value };
}

function amfReference(index: number): AmfValue {
  return { kind: 'Reference', value: { index } };
}

function amfSwitch(value: AmfValue): AmfValue {
  return { kind: 'Switch', value: { value } };
}

function anonymous(): AmfValue {
  return {
    kind: 'Object',
    value: {
      dynamicMembers: [amfMember('a', { kind: 'Number', value: 2 })],
      isDynamic: true,
      sealedMembers: [],
      typeName: '',
    },
  };
}

function bytesOf(...values: number[]): Uint8Array {
  return new Uint8Array(values);
}

function decode(bytes: Uint8Array): AmfValue {
  const result = decodeAmf0Value(bytes, 0);
  expect(result).not.toBeNull();
  return result!.value;
}

function decodeReason(bytes: Uint8Array): number {
  expect(decodeAmf0Value(bytes, 0)).toBeNull();
  return explainAmf0ValueDecode(bytes, 0).reason;
}

function encode(value: AmfValue): number[] {
  const bytes = encodeAmf0Value(value);
  expect(bytes).not.toBeNull();
  return Array.from(bytes!);
}

function encodeReason(value: AmfValue): number {
  expect(encodeAmf0Value(value)).toBeNull();
  return explainAmf0ValueEncode(value).reason;
}

// One AMF0 value of every form AMF0 writes, with a shared reference and a cycle.
function everyAmf0Kind(): AmfValue[] {
  return [
    { kind: 'Undefined' },
    { kind: 'Null' },
    { kind: 'Boolean', value: true },
    { kind: 'Number', value: -2.5 },
    { kind: 'String', value: 'héllo' },
    { kind: 'String', value: 'x'.repeat(0x1_0000) },
    { kind: 'Date', value: 1_700_000_000_000 },
    { kind: 'XmlDocument', value: '<a/>' },
    { kind: 'Array', value: { associative: [amfMember('k', { kind: 'Null' })], dense: [] } },
    amfArray([typedPoint(), anonymous(), amfReference(1)]),
    amfArray([amfReference(0)]),
  ];
}

// AMF3-only values that round trip behind the switch marker.
function everySwitchedKind(): AmfValue[] {
  return [
    { kind: 'Integer', value: 5 },
    { kind: 'Xml', value: '<b/>' },
    { kind: 'ByteArray', value: { bytes: new Uint8Array([1, 2]) } },
    { kind: 'IntVector', value: { isFixed: false, values: [-1] } },
    {
      kind: 'Dictionary',
      value: { entries: [{ key: { kind: 'Null' }, value: { kind: 'Null' } }], hasWeakKeys: false },
    },
    { kind: 'Array', value: { associative: [amfMember('k', { kind: 'Null' })], dense: [{ kind: 'Null' }] } },
    amfArray([amfReference(0)]),
  ];
}

function f64Bytes(value: number): number[] {
  const view = new DataView(new ArrayBuffer(8));
  view.setFloat64(0, value);
  return Array.from(new Uint8Array(view.buffer));
}

function typedPoint(): AmfValue {
  return {
    kind: 'Object',
    value: { dynamicMembers: [], isDynamic: false, sealedMembers: [amfMember('x', { kind: 'Null' })], typeName: 'Foo' },
  };
}

describe('decodeAmf0Value', () => {
  it('reads scalars and reports the end offset', () => {
    const bytes = bytesOf(...[0x00, ...f64Bytes(1.5)], 0x01, 0x01, 0x02, 0x00, 0x02, 0x68, 0x69, 0x05, 0x06);
    const values: AmfValue[] = [];
    let offset = 0;
    while (offset < bytes.length) {
      const result = decodeAmf0Value(bytes, offset)!;
      offset = result.end;
      values.push(result.value);
    }
    expect(values).toEqual([
      { kind: 'Number', value: 1.5 },
      { kind: 'Boolean', value: true },
      { kind: 'String', value: 'hi' },
      { kind: 'Null' },
      { kind: 'Undefined' },
    ]);
  });

  it('reads anonymous and typed objects', () => {
    expect(decode(bytesOf(0x03, 0x00, 0x01, 0x61, 0x00, ...f64Bytes(2), 0x00, 0x00, 0x09))).toEqual(anonymous());
    expect(decode(bytesOf(0x10, 0x00, 0x03, 0x46, 0x6f, 0x6f, 0x00, 0x01, 0x78, 0x05, 0x00, 0x00, 0x09))).toEqual(
      typedPoint(),
    );
  });

  it('reads ecma and strict arrays', () => {
    expect(decode(bytesOf(0x08, 0, 0, 0, 1, 0x00, 0x01, 0x6b, 0x06, 0x00, 0x00, 0x09))).toEqual({
      kind: 'Array',
      value: { associative: [amfMember('k', { kind: 'Undefined' })], dense: [] },
    });
    expect(decode(bytesOf(0x0a, 0, 0, 0, 2, 0x05, 0x06))).toEqual(amfArray([{ kind: 'Null' }, { kind: 'Undefined' }]));
  });

  it('reads shared and cyclic references as reference values', () => {
    const empty: AmfValue = {
      kind: 'Object',
      value: { dynamicMembers: [], isDynamic: true, sealedMembers: [], typeName: '' },
    };
    expect(decode(bytesOf(0x0a, 0, 0, 0, 2, 0x03, 0x00, 0x00, 0x09, 0x07, 0x00, 0x01))).toEqual(
      amfArray([empty, amfReference(1)]),
    );
    expect(decode(bytesOf(0x0a, 0, 0, 0, 1, 0x07, 0x00, 0x00))).toEqual(amfArray([amfReference(0)]));
  });

  it('reads dates long strings and xml documents', () => {
    expect(decode(bytesOf(0x0b, ...f64Bytes(1000), 0x01, 0x2c))).toEqual({ kind: 'Date', value: 1000 });
    expect(decode(bytesOf(0x0c, 0, 0, 0, 2, 0x68, 0x69))).toEqual({ kind: 'String', value: 'hi' });
    expect(decode(bytesOf(0x0f, 0, 0, 0, 4, 0x3c, 0x61, 0x2f, 0x3e))).toEqual({ kind: 'XmlDocument', value: '<a/>' });
  });

  it('reads each switched value in its own amf3 scope', () => {
    expect(decode(bytesOf(0x11, 0x04, 0x05))).toEqual(amfSwitch({ kind: 'Integer', value: 5 }));
    const switched = amfSwitch({ kind: 'String', value: 'a' });
    expect(decode(bytesOf(0x0a, 0, 0, 0, 2, 0x11, 0x06, 0x03, 0x61, 0x11, 0x06, 0x03, 0x61))).toEqual(
      amfArray([switched, switched]),
    );
    expect(decode(bytesOf(0x0a, 0, 0, 0, 1, 0x11, 0x09, 0x03, 0x01, 0x09, 0x00))).toEqual(
      amfArray([amfSwitch(amfArray([amfReference(0)]))]),
    );
  });

  it('refuses malformed input', () => {
    expect(decodeAmf0Value(bytesOf(), 0)).toBeNull();
    expect(decodeAmf0Value(bytesOf(0x0d), 0)).toBeNull();
    expect(decodeAmf0Value(bytesOf(0x05), 3)).toBeNull();
  });
});

describe('encodeAmf0Value', () => {
  it('writes each amf0 form', () => {
    expect(encode({ kind: 'Number', value: 1.5 })).toEqual([0x00, ...f64Bytes(1.5)]);
    expect(encode({ kind: 'Boolean', value: true })).toEqual([0x01, 0x01]);
    expect(encode({ kind: 'String', value: 'hi' })).toEqual([0x02, 0x00, 0x02, 0x68, 0x69]);
    expect(encode({ kind: 'Date', value: 1000 })).toEqual([0x0b, ...f64Bytes(1000), 0x00, 0x00]);
    expect(encode(typedPoint())).toEqual([
      0x10, 0x00, 0x03, 0x46, 0x6f, 0x6f, 0x00, 0x01, 0x78, 0x05, 0x00, 0x00, 0x09,
    ]);
    expect(encode(amfArray([{ kind: 'Null' }]))).toEqual([0x0a, 0, 0, 0, 1, 0x05]);
    expect(
      encode({ kind: 'Array', value: { associative: [amfMember('k', { kind: 'Undefined' })], dense: [] } }),
    ).toEqual([0x08, 0, 0, 0, 1, 0x00, 0x01, 0x6b, 0x06, 0x00, 0x00, 0x09]);
  });

  it('writes a long string past the short length', () => {
    expect(encode({ kind: 'String', value: 'x'.repeat(0x1_0000) }).slice(0, 5)).toEqual([0x0c, 0x00, 0x01, 0x00, 0x00]);
  });

  it('writes references and switched values', () => {
    expect(encode(amfArray([amfReference(0)]))).toEqual([0x0a, 0, 0, 0, 1, 0x07, 0x00, 0x00]);
    expect(encode(amfSwitch({ kind: 'Integer', value: 5 }))).toEqual([0x11, 0x04, 0x05]);
    const switched = amfSwitch({ kind: 'String', value: 'a' });
    expect(encode(amfArray([switched, switched]))).toEqual([
      0x0a, 0, 0, 0, 2, 0x11, 0x06, 0x03, 0x61, 0x11, 0x06, 0x03, 0x61,
    ]);
  });

  it('round trips every amf0 form and every switched amf3 kind', () => {
    for (const value of everyAmf0Kind()) {
      expect(decode(new Uint8Array(encode(value)))).toEqual(value);
    }
    for (const value of everySwitchedKind()) {
      const switched = amfSwitch(value);
      expect(decode(new Uint8Array(encode(switched)))).toEqual(switched);
    }
  });

  it('returns null for a value it cannot encode', () => {
    expect(encodeAmf0Value({ kind: 'Integer', value: 5 })).toBeNull();
  });
});

describe('explainAmf0ValueDecode', () => {
  it('reports none for a value that decodes', () => {
    expect(explainAmf0ValueDecode(bytesOf(0x05), 0).reason).toBe(AmfDecodeFailureReason.None);
  });

  it('names each refusal and its offset', () => {
    expect(decodeReason(bytesOf(0x00, 0x00))).toBe(AmfDecodeFailureReason.Truncated);
    expect(decodeReason(bytesOf(0x12))).toBe(AmfDecodeFailureReason.UnknownMarker);
    expect(decodeReason(bytesOf(0x09))).toBe(AmfDecodeFailureReason.UnknownMarker);
    expect(decodeReason(bytesOf(0x04))).toBe(AmfDecodeFailureReason.UnsupportedMarker);
    expect(decodeReason(bytesOf(0x0d))).toBe(AmfDecodeFailureReason.UnsupportedMarker);
    expect(decodeReason(bytesOf(0x0e))).toBe(AmfDecodeFailureReason.UnsupportedMarker);
    expect(decodeReason(bytesOf(0x07, 0x00, 0x00))).toBe(AmfDecodeFailureReason.ReferenceOutOfRange);
    expect(decodeReason(bytesOf(0x02, 0x00, 0x01, 0xff))).toBe(AmfDecodeFailureReason.InvalidUtf8);
    expect(decodeReason(bytesOf(0x03, 0x00, 0x00, 0x05))).toBe(AmfDecodeFailureReason.UnknownMarker);
    expect(decodeReason(bytesOf(0x11, 0x0a, 0x07, 0x07, 0x46, 0x6f, 0x6f))).toBe(AmfDecodeFailureReason.Externalizable);
    expect(explainAmf0ValueDecode(bytesOf(0x05), 3)).toEqual({
      offset: 3,
      reason: AmfDecodeFailureReason.OffsetOutOfRange,
      typeName: '',
    });
    expect(explainAmf0ValueDecode(bytesOf(0x0a, 0, 0, 0, 2, 0x05, 0x12), 0)).toEqual({
      offset: 6,
      reason: AmfDecodeFailureReason.UnknownMarker,
      typeName: '',
    });
  });

  it('refuses nesting past the limit', () => {
    const bytes: number[] = [];
    for (let i = 0; i < 200; i++) bytes.push(0x0a, 0, 0, 0, 1);
    bytes.push(0x05);
    expect(decodeReason(new Uint8Array(bytes))).toBe(AmfDecodeFailureReason.NestingTooDeep);
  });
});

describe('explainAmf0ValueEncode', () => {
  it('reports none for a value that encodes', () => {
    for (const value of everyAmf0Kind()) {
      expect(explainAmf0ValueEncode(value).reason).toBe(AmfEncodeFailureReason.None);
    }
  });

  it('names each refusal', () => {
    expect(encodeReason({ kind: 'Array', value: { associative: [amfMember('', { kind: 'Null' })], dense: [] } })).toBe(
      AmfEncodeFailureReason.EmptyMemberName,
    );
    expect(
      encodeReason({
        kind: 'Object',
        value: {
          dynamicMembers: [amfMember('n'.repeat(0x1_0000), { kind: 'Null' })],
          isDynamic: true,
          sealedMembers: [],
          typeName: '',
        },
      }),
    ).toBe(AmfEncodeFailureReason.LengthOverflow);
    expect(
      encodeReason({
        kind: 'Object',
        value: {
          dynamicMembers: [amfMember('a', { kind: 'Null' })],
          isDynamic: false,
          sealedMembers: [],
          typeName: 'T',
        },
      }),
    ).toBe(AmfEncodeFailureReason.DynamicMembersOnSealedObject);
    const amf3Only: AmfValue[] = [
      { kind: 'Integer', value: 5 },
      { kind: 'Xml', value: '' },
      { kind: 'Array', value: { associative: [amfMember('k', { kind: 'Null' })], dense: [{ kind: 'Null' }] } },
    ];
    for (const value of amf3Only) expect(encodeReason(value)).toBe(AmfEncodeFailureReason.Amf3OnlyValue);
    expect(encodeReason(amfReference(0))).toBe(AmfEncodeFailureReason.ReferenceOutOfRange);
    expect(encodeReason(amfSwitch(amfSwitch({ kind: 'Null' })))).toBe(AmfEncodeFailureReason.SwitchOutsideAmf0);
  });
});
