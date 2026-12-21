// Rust receives unsigned integer windows and Unicode scalar values. Check the
// JavaScript inputs at that boundary before measuring or writing any bytes.
export function assertUtf8Window(byteLength: number, offset: number, length: number): void {
  const end = offset + length;
  if (
    !Number.isInteger(offset) ||
    !Number.isInteger(length) ||
    offset < 0 ||
    length < 0 ||
    end > 0x7fffffff ||
    end > byteLength
  ) {
    throw new RangeError('decodeUTF8 window is outside the byte array');
  }
}

export function utf8ScalarValue(c: string): number {
  const value = c.codePointAt(0)!;
  return value >= 0xd800 && value <= 0xdfff ? 0xfffd : value;
}
