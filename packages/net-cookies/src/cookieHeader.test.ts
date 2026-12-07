import { describe, expect, it } from 'vitest';

import {
  createCookiePair,
  formatCookieHeader,
  formatSetCookieHeader,
  parseCookieHeader,
  parseSetCookieHeader,
} from './cookieHeader.ts';

describe('createCookiePair', () => {
  it('validates field names and preserves a quoted value', () => {
    expect(createCookiePair('quoted', '"x"')).toEqual({ name: 'quoted', value: '"x"' });
    expect(createCookiePair('bad name', 'x')).toBeNull();
    expect(createCookiePair('name', 'x,y')).toBeNull();
  });
});

describe('formatCookieHeader', () => {
  it('retains duplicate names in transmission order', () => {
    expect(
      formatCookieHeader([
        { name: 'id', value: '"one"' },
        { name: 'id', value: 'two' },
      ]),
    ).toBe('id="one"; id=two');
    expect(formatCookieHeader([{ name: 'id', value: 'one; other=two' }])).toBeNull();
  });
});

describe('formatSetCookieHeader', () => {
  it('serializes expiry and the optional flags', () => {
    const cookie = parseSetCookieHeader('id=x; Expires=Thu, 01-Jan-70 00:00:01 GMT; Path=/a; Secure; HttpOnly');
    expect(cookie && formatSetCookieHeader(cookie)).toBe(
      'id=x; Expires=Thu, 01 Jan 1970 00:00:01 GMT; HttpOnly; Path=/a; Secure',
    );
  });
});

describe('parseCookieHeader', () => {
  it('preserves an empty value and equals signs in the value', () => {
    expect(parseCookieHeader('id=a=b; id=')).toEqual([
      { name: 'id', value: 'a=b' },
      { name: 'id', value: '' },
    ]);
    expect(parseCookieHeader('id=1\r\nNext=x')).toBeNull();
    expect(parseCookieHeader('id\n=1')).toBeNull();
  });
});

describe('parseSetCookieHeader', () => {
  it('accepts obsolete date syntax and ignores an invalid duplicate attribute', () => {
    expect(
      parseSetCookieHeader('id=a; Max-Age=42; max-age=bad; Expires=Thu, 01-Jan-70 00:00:01 GMT; SameSite=Lax'),
    ).toEqual({
      expires: 1,
      httpOnly: false,
      maxAge: 42,
      name: 'id',
      sameSite: 'Lax',
      secure: false,
      value: 'a',
    });
    expect(parseSetCookieHeader('id=1; Expires=Fri, 29 Feb 2100 00:00:00 GMT')?.expires).toBeUndefined();
  });
});
