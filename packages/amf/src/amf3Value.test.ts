import {
  decodeAmf3Value,
  decodeAmf3ValueWithReader,
  encodeAmf3Value,
  explainAmf3ValueDecode,
  explainAmf3ValueEncode,
  writeAmf3ValueWithFreshTables,
} from './amf3Value.ts';
import { createAmfByteReader, createAmfByteWriter, getAmfWriterBytes } from './internal.ts';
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

// One AMF3 value of every kind, with nested members, a shared reference and a cycle.
function everyAmf3Kind(): AmfValue[] {
  return [
    { kind: 'Undefined' },
    { kind: 'Null' },
    { kind: 'Boolean', value: false },
    { kind: 'Boolean', value: true },
    { kind: 'Integer', value: -0x1000_0000 },
    { kind: 'Integer', value: 0x0fff_ffff },
    { kind: 'Number', value: -2.5 },
    { kind: 'String', value: 'héllo' },
    { kind: 'Date', value: 1_700_000_000_000 },
    { kind: 'XmlDocument', value: '<a/>' },
    { kind: 'Xml', value: '<b/>' },
    {
      kind: 'Array',
      value: {
        associative: [amfMember('k', { kind: 'String', value: 'v' })],
        dense: [{ kind: 'String', value: 'v' }, { kind: 'Null' }],
      },
    },
    {
      kind: 'Object',
      value: {
        dynamicMembers: [amfMember('extra', sealedPoint())],
        isDynamic: true,
        sealedMembers: [amfMember('id', { kind: 'Integer', value: 7 })],
        typeName: 'com.example.Item',
      },
    },
    { kind: 'ByteArray', value: { bytes: new Uint8Array([0, 1, 254, 255]) } },
    { kind: 'IntVector', value: { isFixed: true, values: [-0x8000_0000, -1, 0, 0x7fff_ffff] } },
    { kind: 'UintVector', value: { isFixed: false, values: [0, 0xffff_ffff] } },
    { kind: 'DoubleVector', value: { isFixed: false, values: [0.5, Infinity] } },
    { kind: 'ObjectVector', value: { isFixed: false, typeName: 'P', values: [sealedPoint(), sealedPoint()] } },
    {
      kind: 'Dictionary',
      value: { entries: [{ key: sealedPoint(), value: { kind: 'Boolean', value: true } }], hasWeakKeys: true },
    },
    amfArray([sealedPoint(), amfReference(1), amfReference(0)]),
  ];
}

function bytesOf(...values: number[]): Uint8Array {
  return new Uint8Array(values);
}

function decode(bytes: Uint8Array): AmfValue {
  const result = decodeAmf3Value(bytes, 0);
  expect(result).not.toBeNull();
  return result!.value;
}

function decodeReason(bytes: Uint8Array): number {
  expect(decodeAmf3Value(bytes, 0)).toBeNull();
  return explainAmf3ValueDecode(bytes, 0).reason;
}

function encode(value: AmfValue): number[] {
  const bytes = encodeAmf3Value(value);
  expect(bytes).not.toBeNull();
  return Array.from(bytes!);
}

function encodeReason(value: AmfValue): number {
  expect(encodeAmf3Value(value)).toBeNull();
  return explainAmf3ValueEncode(value).reason;
}

function f64Bytes(value: number): number[] {
  const view = new DataView(new ArrayBuffer(8));
  view.setFloat64(0, value);
  return Array.from(new Uint8Array(view.buffer));
}

function sealedPoint(): AmfValue {
  return {
    kind: 'Object',
    value: {
      dynamicMembers: [],
      isDynamic: false,
      sealedMembers: [amfMember('x', { kind: 'Integer', value: 1 })],
      typeName: 'P',
    },
  };
}

const u29Cases: [number[], number][] = [
  [[0x00], 0],
  [[0x7f], 127],
  [[0x81, 0x00], 128],
  [[0xff, 0x7f], 0x3fff],
  [[0x81, 0x80, 0x00], 0x4000],
  [[0xff, 0xff, 0x7f], 0x1f_ffff],
  [[0x80, 0xc0, 0x80, 0x00], 0x20_0000],
  [[0xbf, 0xff, 0xff, 0xff], 0x0fff_ffff],
  [[0xff, 0xff, 0xff, 0xff], -1],
  [[0xc0, 0x80, 0x80, 0x00], -0x1000_0000],
];

describe('decodeAmf3Value', () => {
  it('reads scalars and reports the end offset', () => {
    const bytes = bytesOf(0x00, 0x01, 0x02, 0x03, 0x04, 0x05);
    const values: AmfValue[] = [];
    let offset = 0;
    while (offset < bytes.length) {
      const result = decodeAmf3Value(bytes, offset)!;
      offset = result.end;
      values.push(result.value);
    }
    expect(values).toEqual([
      { kind: 'Undefined' },
      { kind: 'Null' },
      { kind: 'Boolean', value: false },
      { kind: 'Boolean', value: true },
      { kind: 'Integer', value: 5 },
    ]);
    expect(decode(bytesOf(0x05, 0xc0, 0x04, 0, 0, 0, 0, 0, 0))).toEqual({ kind: 'Number', value: -2.5 });
  });

  it('reads every u29 width and sign extends integers', () => {
    for (const [bytes, expected] of u29Cases) {
      expect(decode(bytesOf(0x04, ...bytes))).toEqual({ kind: 'Integer', value: expected });
    }
  });

  it('resolves string references and keeps the empty string out of the table', () => {
    const bytes = bytesOf(0x09, 0x09, 0x01, 0x06, 0x05, 0x61, 0x62, 0x06, 0x01, 0x06, 0x00, 0x06, 0x01);
    const strings: AmfValue[] = ['ab', '', 'ab', ''].map((value) => ({ kind: 'String', value }));
    expect(decode(bytes)).toEqual(amfArray(strings));
  });

  it('reads objects with inline and referenced traits', () => {
    const bytes = bytesOf(0x09, 0x05, 0x01, 0x0a, 0x13, 0x03, 0x50, 0x03, 0x78, 0x04, 0x01, 0x0a, 0x01, 0x04, 0x01);
    expect(decode(bytes)).toEqual(amfArray([sealedPoint(), sealedPoint()]));
    expect(decode(bytesOf(0x0a, 0x0b, 0x01, 0x03, 0x61, 0x04, 0x01, 0x01))).toEqual({
      kind: 'Object',
      value: {
        dynamicMembers: [amfMember('a', { kind: 'Integer', value: 1 })],
        isDynamic: true,
        sealedMembers: [],
        typeName: '',
      },
    });
  });

  it('reads shared and cyclic references as reference values', () => {
    const empty: AmfValue = {
      kind: 'Object',
      value: { dynamicMembers: [], isDynamic: true, sealedMembers: [], typeName: '' },
    };
    expect(decode(bytesOf(0x09, 0x05, 0x01, 0x0a, 0x0b, 0x01, 0x01, 0x0a, 0x02))).toEqual(
      amfArray([empty, amfReference(1)]),
    );
    expect(decode(bytesOf(0x09, 0x03, 0x01, 0x09, 0x00))).toEqual(amfArray([amfReference(0)]));
  });

  it('counts dates xml and byte arrays in the object table', () => {
    const bytes = bytesOf(
      0x09,
      0x0d,
      0x01,
      0x08,
      0x01,
      ...f64Bytes(1000),
      0x07,
      0x03,
      0x64,
      0x0b,
      0x03,
      0x78,
      0x0c,
      0x05,
      0x01,
      0x02,
      0x08,
      0x02,
      0x0c,
      0x08,
    );
    expect(decode(bytes)).toEqual(
      amfArray([
        { kind: 'Date', value: 1000 },
        { kind: 'XmlDocument', value: 'd' },
        { kind: 'Xml', value: 'x' },
        { kind: 'ByteArray', value: { bytes: new Uint8Array([1, 2]) } },
        amfReference(1),
        amfReference(4),
      ]),
    );
  });

  it('reads vectors and dictionaries', () => {
    expect(decode(bytesOf(0x0d, 0x05, 0x00, 0xff, 0xff, 0xff, 0xff, 0, 0, 0, 1))).toEqual({
      kind: 'IntVector',
      value: { isFixed: false, values: [-1, 1] },
    });
    expect(decode(bytesOf(0x0e, 0x03, 0x01, 0xff, 0xff, 0xff, 0xff))).toEqual({
      kind: 'UintVector',
      value: { isFixed: true, values: [0xffff_ffff] },
    });
    expect(decode(bytesOf(0x0f, 0x03, 0x00, ...f64Bytes(1)))).toEqual({
      kind: 'DoubleVector',
      value: { isFixed: false, values: [1] },
    });
    expect(decode(bytesOf(0x10, 0x03, 0x01, 0x01, 0x01))).toEqual({
      kind: 'ObjectVector',
      value: { isFixed: true, typeName: '', values: [{ kind: 'Null' }] },
    });
    expect(decode(bytesOf(0x11, 0x03, 0x00, 0x06, 0x03, 0x6b, 0x04, 0x02))).toEqual({
      kind: 'Dictionary',
      value: {
        entries: [{ key: { kind: 'String', value: 'k' }, value: { kind: 'Integer', value: 2 } }],
        hasWeakKeys: false,
      },
    });
  });

  it('refuses malformed input', () => {
    expect(decodeAmf3Value(bytesOf(), 0)).toBeNull();
    expect(decodeAmf3Value(bytesOf(0x12), 0)).toBeNull();
    expect(decodeAmf3Value(bytesOf(0x01), 2)).toBeNull();
  });
});

describe('decodeAmf3ValueWithReader', () => {
  it('reads from the reader position and leaves the reader past the value', () => {
    const reader = createAmfByteReader(bytesOf(0xff, 0x04, 0x05, 0x01), 1);
    expect(decodeAmf3ValueWithReader(reader)).toEqual({ end: 3, value: { kind: 'Integer', value: 5 } });
    expect(reader.position).toBe(3);
  });
});

describe('encodeAmf3Value', () => {
  it('writes every u29 width', () => {
    for (const [bytes, value] of u29Cases) {
      expect(encode({ kind: 'Integer', value })).toEqual([0x04, ...bytes]);
    }
  });

  it('writes an integer outside 29 bits as a double', () => {
    const expected = [0x05, ...f64Bytes(268_435_456)];
    expect(encode({ kind: 'Integer', value: 0x1000_0000 })).toEqual(expected);
    expect(decode(new Uint8Array(expected))).toEqual({ kind: 'Number', value: 268_435_456 });
  });

  it('writes repeated strings and traits as references', () => {
    const strings = amfArray(['ab', '', 'ab'].map((value) => ({ kind: 'String', value })));
    expect(encode(strings)).toEqual([0x09, 0x07, 0x01, 0x06, 0x05, 0x61, 0x62, 0x06, 0x01, 0x06, 0x00]);
    expect(encode(amfArray([sealedPoint(), sealedPoint()]))).toEqual([
      0x09, 0x05, 0x01, 0x0a, 0x13, 0x03, 0x50, 0x03, 0x78, 0x04, 0x01, 0x0a, 0x01, 0x04, 0x01,
    ]);
  });

  it('writes a reference with its target marker', () => {
    expect(encode(amfArray([{ kind: 'Date', value: 1000 }, amfReference(1)]))).toEqual([
      0x09,
      0x05,
      0x01,
      0x08,
      0x01,
      ...f64Bytes(1000),
      0x08,
      0x02,
    ]);
    expect(encode(amfArray([amfReference(0)]))).toEqual([0x09, 0x03, 0x01, 0x09, 0x00]);
  });

  it('round trips every kind', () => {
    for (const value of everyAmf3Kind()) {
      expect(decode(new Uint8Array(encode(value)))).toEqual(value);
    }
  });

  it('returns null for a value it cannot encode', () => {
    expect(encode({ kind: 'Null' })).toEqual([0x01]);
    expect(encodeAmf3Value(amfReference(0))).toBeNull();
  });
});

describe('explainAmf3ValueDecode', () => {
  it('reports none for a value that decodes', () => {
    expect(explainAmf3ValueDecode(bytesOf(0x01), 0).reason).toBe(AmfDecodeFailureReason.None);
  });

  it('names each refusal and its offset', () => {
    expect(decodeReason(bytesOf(0x05, 0x00))).toBe(AmfDecodeFailureReason.Truncated);
    expect(decodeReason(bytesOf(0x12))).toBe(AmfDecodeFailureReason.UnknownMarker);
    expect(decodeReason(bytesOf(0x06, 0x02))).toBe(AmfDecodeFailureReason.ReferenceOutOfRange);
    expect(decodeReason(bytesOf(0x0a, 0x05))).toBe(AmfDecodeFailureReason.ReferenceOutOfRange);
    expect(decodeReason(bytesOf(0x0a, 0x02))).toBe(AmfDecodeFailureReason.ReferenceOutOfRange);
    expect(decodeReason(bytesOf(0x09, 0x00))).toBe(AmfDecodeFailureReason.ReferenceOutOfRange);
    expect(decodeReason(bytesOf(0x06, 0x03, 0xff))).toBe(AmfDecodeFailureReason.InvalidUtf8);
    expect(decodeReason(bytesOf(0x0d, 0x09, 0x00, 0, 0, 0, 1))).toBe(AmfDecodeFailureReason.Truncated);
    expect(explainAmf3ValueDecode(bytesOf(0x01), 2)).toEqual({
      offset: 2,
      reason: AmfDecodeFailureReason.OffsetOutOfRange,
      typeName: '',
    });
    expect(explainAmf3ValueDecode(bytesOf(0x09, 0x05, 0x01, 0x01, 0x12), 0)).toEqual({
      offset: 4,
      reason: AmfDecodeFailureReason.UnknownMarker,
      typeName: '',
    });
  });

  it('names an externalizable class', () => {
    expect(explainAmf3ValueDecode(bytesOf(0x0a, 0x07, 0x07, 0x46, 0x6f, 0x6f), 0)).toEqual({
      offset: 0,
      reason: AmfDecodeFailureReason.Externalizable,
      typeName: 'Foo',
    });
  });

  it('refuses nesting past the limit', () => {
    const bytes: number[] = [];
    for (let i = 0; i < 200; i++) bytes.push(0x09, 0x03, 0x01);
    bytes.push(0x01);
    expect(decodeReason(new Uint8Array(bytes))).toBe(AmfDecodeFailureReason.NestingTooDeep);
  });
});

describe('explainAmf3ValueEncode', () => {
  it('reports none for a value that encodes', () => {
    for (const value of everyAmf3Kind()) {
      expect(explainAmf3ValueEncode(value).reason).toBe(AmfEncodeFailureReason.None);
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
          dynamicMembers: [amfMember('a', { kind: 'Null' })],
          isDynamic: false,
          sealedMembers: [],
          typeName: 'T',
        },
      }),
    ).toBe(AmfEncodeFailureReason.DynamicMembersOnSealedObject);
    expect(encodeReason(amfArray([amfReference(1)]))).toBe(AmfEncodeFailureReason.ReferenceOutOfRange);
    expect(encodeReason({ kind: 'Switch', value: { value: { kind: 'Null' } } })).toBe(
      AmfEncodeFailureReason.SwitchOutsideAmf0,
    );
    let deep: AmfValue = { kind: 'Null' };
    for (let i = 0; i < 200; i++) deep = amfArray([deep]);
    expect(encodeReason(deep)).toBe(AmfEncodeFailureReason.NestingTooDeep);
  });
});

describe('writeAmf3ValueWithFreshTables', () => {
  it('starts empty tables on each call so a second write repeats the string inline', () => {
    const writer = createAmfByteWriter();
    expect(writeAmf3ValueWithFreshTables(writer, { kind: 'String', value: 'a' })).toBe(true);
    expect(writeAmf3ValueWithFreshTables(writer, { kind: 'String', value: 'a' })).toBe(true);
    expect(Array.from(getAmfWriterBytes(writer))).toEqual([0x06, 0x03, 0x61, 0x06, 0x03, 0x61]);
  });
});
