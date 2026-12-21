import { decodeUTF8, encodeUTF8 } from './contract.ts';

describe('assertUtf8Window', () => {
  it('rejects negative, non-integral and non-finite byte windows', () => {
    const bytes = new Uint8Array([65]);
    for (const invalid of [-1, 0.5, NaN, Infinity]) {
      expect(() => decodeUTF8(bytes, invalid)).toThrow(RangeError);
      expect(() => decodeUTF8(bytes, 0, invalid)).toThrow(RangeError);
    }
  });
});

describe('utf8ScalarValue', () => {
  it('replaces each unpaired surrogate while preserving paired surrogates', () => {
    expect(Array.from(encodeUTF8('\ud800A\udc00'))).toEqual([0xef, 0xbf, 0xbd, 65, 0xef, 0xbf, 0xbd]);
    expect(Array.from(encodeUTF8('\ud83d\ude00'))).toEqual([0xf0, 0x9f, 0x98, 0x80]);
  });
});
