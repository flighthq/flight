import { decodeAmf0Value } from './amf0Value.ts';
import { decodeAmf3Value } from './amf3Value.ts';
import { getAmf0ReferenceTarget, getAmf3ReferenceTarget } from './amfReference.ts';
import type { AmfValue } from './types.ts';

function amfArray(dense: AmfValue[]): AmfValue {
  return { kind: 'Array', value: { associative: [], dense } };
}

function amfObject(members: [string, AmfValue][]): AmfValue {
  return {
    kind: 'Object',
    value: {
      dynamicMembers: members.map(([name, value]) => ({ name, value })),
      isDynamic: true,
      sealedMembers: [],
      typeName: '',
    },
  };
}

describe('getAmf0ReferenceTarget', () => {
  it('counts objects and arrays in written order', () => {
    const inner = amfArray([{ kind: 'Null' }]);
    const root = amfArray([
      amfObject([
        ['list', inner],
        ['when', { kind: 'Date', value: 0 }],
      ]),
      { kind: 'Reference', value: { index: 2 } },
    ]);
    expect(getAmf0ReferenceTarget(root, 0)).toBe(root);
    expect(getAmf0ReferenceTarget(root, 2)).toBe(inner);
    expect(getAmf0ReferenceTarget(root, 3)).toBeNull();
  });

  it('leaves a switched value to its own scope', () => {
    const after = amfObject([]);
    const root = amfArray([{ kind: 'Switch', value: { value: amfArray([]) } }, after]);
    expect(getAmf0ReferenceTarget(root, 1)).toBe(after);
  });

  it('resolves the references a decode returns', () => {
    const root = decodeAmf0Value(
      new Uint8Array([0x0a, 0, 0, 0, 2, 0x03, 0x00, 0x00, 0x09, 0x07, 0x00, 0x01]),
      0,
    )!.value;
    if (root.kind !== 'Array') throw new Error('array');
    const reference = root.value.dense[1];
    if (reference.kind !== 'Reference') throw new Error('reference');
    expect(getAmf0ReferenceTarget(root, reference.value.index)).toBe(root.value.dense[0]);
  });
});

describe('getAmf3ReferenceTarget', () => {
  it('counts every complex value in written order', () => {
    const xml: AmfValue = { kind: 'Xml', value: '<a/>' };
    const bytes: AmfValue = { kind: 'ByteArray', value: { bytes: new Uint8Array([1]) } };
    const root = amfArray([
      { kind: 'Date', value: 0 },
      { kind: 'String', value: 'not counted' },
      bytes,
      amfObject([['x', xml]]),
    ]);
    expect(getAmf3ReferenceTarget(root, 2)).toBe(bytes);
    expect(getAmf3ReferenceTarget(root, 4)).toBe(xml);
    expect(getAmf3ReferenceTarget(root, 5)).toBeNull();
    expect(getAmf0ReferenceTarget(root, 2)).toBeNull();
  });

  it('resolves the references a decode returns', () => {
    const view = new DataView(new ArrayBuffer(8));
    view.setFloat64(0, 1000);
    const date = Array.from(new Uint8Array(view.buffer));
    const bytes = [0x09, 0x07, 0x01, 0x08, 0x01, ...date, 0x0a, 0x0b, 0x01, 0x03, 0x64, 0x08, 0x02, 0x01, 0x09, 0x00];
    const root = decodeAmf3Value(new Uint8Array(bytes), 0)!.value;
    if (root.kind !== 'Array') throw new Error('array');
    expect(getAmf3ReferenceTarget(root, 1)).toEqual({ kind: 'Date', value: 1000 });
    const cycle = root.value.dense[2];
    if (cycle.kind !== 'Reference') throw new Error('reference');
    expect(getAmf3ReferenceTarget(root, cycle.value.index)).toBe(root);
  });
});
