import { describe, expect, it } from 'vitest';

import { createCookieJar, formatCookieJarHeader, storeCookieJarSetCookie } from './cookieJar.ts';

describe('createCookieJar', () => {
  it('creates independent stores from the same caller data', () => {
    const first = createCookieJar('test');
    const second = createCookieJar('test');
    expect(storeCookieJarSetCookie(first, 'https://site.test/', 'id=a', 10)).toBe(true);
    expect(formatCookieJarHeader(second, 'https://site.test/', 10)).toBe('');
  });
});

describe('formatCookieJarHeader', () => {
  it('matches domain labels, path boundaries and the secure flag, then checks expiry', () => {
    const jar = createCookieJar('test');
    const url = 'https://api.example.test/cart/add';
    expect(storeCookieJarSetCookie(jar, url, 'id=all; Domain=.example.test; Path=/', 20)).toBe(true);
    expect(
      storeCookieJarSetCookie(jar, url, 'id=cart; Secure; Max-Age=2; Expires=Thu, 01 Jan 1970 00:00:00 GMT', 20),
    ).toBe(true);
    expect(formatCookieJarHeader(jar, url, 21)).toBe('id=cart; id=all');
    expect(formatCookieJarHeader(jar, url, 22)).toBe('id=all');
    expect(formatCookieJarHeader(jar, 'http://api.example.test/cart/add', 21)).toBe('id=all');
    expect(formatCookieJarHeader(jar, 'https://api.example.test/cartoon', 21)).toBe('id=all');
    expect(formatCookieJarHeader(jar, 'https://next.example.test/cart/', 21)).toBe('id=all');
    expect(formatCookieJarHeader(jar, 'https://notexample.test/cart/', 21)).toBe('');
  });
});

describe('storeCookieJarSetCookie', () => {
  it('enforces caller-supplied wildcard and exception rules and normalizes IDNs', () => {
    const jar = createCookieJar('test\n*.branch.test\n!public.branch.test\nbücher.test');
    expect(storeCookieJarSetCookie(jar, 'https://a.b.branch.test', 'bad=1; Domain=b.branch.test', 20)).toBe(false);
    expect(storeCookieJarSetCookie(jar, 'https://a.public.branch.test', 'ok=1; Domain=public.branch.test', 20)).toBe(
      true,
    );
    expect(storeCookieJarSetCookie(jar, 'https://shop.xn--bcher-kva.test', 'bad=1; Domain=bücher.test', 20)).toBe(
      false,
    );
  });

  it('matches the response host suffix and defaults to host-only with empty suffix data', () => {
    const jar = createCookieJar('test\n*.branch.test\n!public.branch.test');
    const url = 'https://shop.public.branch.test';
    expect(storeCookieJarSetCookie(jar, url, 'bad=1; Domain=branch.test', 0)).toBe(false);
    expect(storeCookieJarSetCookie(jar, url, 'ok=1; Domain=public.branch.test', 0)).toBe(true);
    const missingData = createCookieJar('');
    expect(storeCookieJarSetCookie(missingData, url, 'bad=1; Domain=public.branch.test', 0)).toBe(false);
    expect(storeCookieJarSetCookie(missingData, url, 'local=1', 0)).toBe(true);
    expect(formatCookieJarHeader(missingData, url, 0)).toBe('local=1');
    expect(formatCookieJarHeader(missingData, 'https://elsewhere.public.branch.test', 0)).toBe('');
  });

  it('preserves creation order on replacement and refuses an insecure overwrite', () => {
    const jar = createCookieJar('test');
    const url = 'https://site.test/';
    expect(storeCookieJarSetCookie(jar, url, 'id=a; Path=/; Secure', 40)).toBe(true);
    expect(storeCookieJarSetCookie(jar, url, 'second=b', 40)).toBe(true);
    expect(storeCookieJarSetCookie(jar, 'http://site.test/', 'id=c; Path=/', 41)).toBe(false);
    expect(storeCookieJarSetCookie(jar, url, 'id=c; Secure; Path=/', 41)).toBe(true);
    expect(formatCookieJarHeader(jar, url, 41)).toBe('id=c; second=b');
    expect(storeCookieJarSetCookie(jar, url, 'id=; Secure; Path=/; Max-Age=0', 42)).toBe(true);
    expect(formatCookieJarHeader(jar, url, 42)).toBe('second=b');
  });
});
