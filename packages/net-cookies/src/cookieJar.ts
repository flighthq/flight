import { formatCookieHeader, parseSetCookieHeader } from './cookieHeader.ts';
import type { CookiePair } from './cookieHeader.ts';

export interface CookieJar {
  readonly [cookieJarState]: CookieJarState;
}

interface CookieJarState {
  readonly entries: StoredCookie[];
  readonly exact: ReadonlySet<string>;
  readonly exceptions: ReadonlySet<string>;
  readonly wildcards: ReadonlySet<string>;
}

interface StoredCookie {
  readonly domain: string;
  readonly expires: number | undefined;
  readonly hostOnly: boolean;
  readonly pair: Readonly<CookiePair>;
  readonly path: string;
  readonly secure: boolean;
}

/** Starts an independent store with the caller's Public Suffix List text. */
export function createCookieJar(publicSuffixList: string): CookieJar {
  const exact = new Set<string>();
  const exceptions = new Set<string>();
  const wildcards = new Set<string>();
  for (const line of publicSuffixList.split('\n')) {
    const rule = line.trimStart().split(whitespacePattern, 1)[0] ?? '';
    if (rule === '' || rule.startsWith('//')) continue;
    const wildcard = rule.startsWith('*.');
    const exception = rule.startsWith('!');
    const domain = canonicalCookieDomain(rule.slice(wildcard ? 2 : exception ? 1 : 0));
    if (domain !== null) (wildcard ? wildcards : exception ? exceptions : exact).add(domain);
  }
  return { [cookieJarState]: { entries: [], exact, exceptions, wildcards } };
}

/** Selects cookies for an absolute HTTP or HTTPS URL at the supplied Unix second. */
export function formatCookieJarHeader(jar: Readonly<CookieJar>, url: string, nowSeconds: number): string {
  const origin = parseCookieUrl(url);
  if (origin === null || !Number.isSafeInteger(nowSeconds)) return '';
  const cookies = jar[cookieJarState].entries.filter((cookie) => {
    return (
      (cookie.expires === undefined || cookie.expires > nowSeconds) &&
      (!cookie.secure || origin.protocol === 'https:') &&
      matchesCookieDomain(origin.hostname, cookie.domain, cookie.hostOnly || isIpHost(origin.hostname)) &&
      matchesCookiePath(origin.pathname, cookie.path)
    );
  });
  // ECMAScript stable sort preserves creation order at each path length.
  cookies.sort((left, right) => right.path.length - left.path.length);
  return formatCookieHeader(cookies.map((cookie) => cookie.pair)) ?? '';
}

/** Applies one Set-Cookie field to the absolute response URL at the supplied Unix second. */
export function storeCookieJarSetCookie(
  jar: Readonly<CookieJar>,
  url: string,
  setCookie: string,
  nowSeconds: number,
): boolean {
  const origin = parseCookieUrl(url);
  const cookie = parseSetCookieHeader(setCookie);
  if (origin === null || cookie === null || !Number.isSafeInteger(nowSeconds)) return false;
  const state = jar[cookieJarState];
  const host = origin.hostname;
  const ip = isIpHost(host);
  let hostOnly = cookie.domain === undefined;
  let domain = host;
  if (cookie.domain !== undefined) {
    const canonical = canonicalCookieDomain(cookie.domain.replace(leadingDotPattern, ''));
    if (canonical === null || !matchesCookieDomain(host, canonical, ip)) return false;
    if (!ip && canonical.split('.').length <= publicSuffixLabelCount(state, host)) {
      if (canonical !== host) return false;
      hostOnly = true;
    }
    domain = canonical;
  }
  const https = origin.protocol === 'https:';
  const name = cookie.name.toLowerCase();
  if (
    (cookie.secure && !https) ||
    (name.startsWith('__secure-') && !cookie.secure) ||
    (name.startsWith('__host-') && (!cookie.secure || cookie.domain !== undefined || cookie.path !== '/'))
  ) {
    return false;
  }
  const path = cookie.path?.startsWith('/') === true ? cookie.path : defaultCookiePath(origin.pathname);
  const expires =
    cookie.maxAge === undefined
      ? cookie.expires
      : Math.min(Number.MAX_SAFE_INTEGER, nowSeconds + Math.max(cookie.maxAge, 0));
  const entries = state.entries;
  for (let index = entries.length - 1; index >= 0; index -= 1) {
    const expiry = entries[index]?.expires;
    if (expiry !== undefined && expiry <= nowSeconds) entries.splice(index, 1);
  }
  if (
    !https &&
    entries.some((entry) => {
      return (
        entry.secure &&
        entry.pair.name === cookie.name &&
        (matchesCookieDomain(domain, entry.domain, ip) || matchesCookieDomain(entry.domain, domain, ip)) &&
        matchesCookiePath(path, entry.path)
      );
    })
  ) {
    return false;
  }
  const index = entries.findIndex((entry) => {
    return entry.pair.name === cookie.name && entry.domain === domain && entry.path === path;
  });
  if (expires !== undefined && expires <= nowSeconds) {
    if (index >= 0) entries.splice(index, 1);
    return true;
  }
  const entry: StoredCookie = {
    domain,
    expires,
    hostOnly,
    pair: { name: cookie.name, value: cookie.value },
    path,
    secure: cookie.secure,
  };
  if (index >= 0) entries[index] = entry;
  else entries.push(entry);
  return true;
}

function canonicalCookieDomain(domain: string): string | null {
  if (invalidDomainPattern.test(domain) || domain.endsWith('.')) return null;
  const normalized = parseCookieUrl(`http://${domain}/`);
  if (normalized === null || normalized.port !== '' || (domain.includes(':') && !domain.endsWith(']'))) return null;
  const host = normalized.hostname;
  if (isIpHost(host)) return host;
  return host.split('.').every((label) => label.length <= 63 && dnsLabelPattern.test(label)) ? host : null;
}

function defaultCookiePath(path: string): string {
  const index = path.lastIndexOf('/');
  return index > 0 ? path.slice(0, index) : '/';
}

function isIpHost(host: string): boolean {
  return host.startsWith('[') || ipv4Pattern.test(host);
}

function publicSuffixLabelCount(rules: CookieJarState, host: string): number {
  const hostLabels = host.split('.').length;
  if (rules.exact.size === 0 && rules.wildcards.size === 0 && rules.exceptions.size === 0) return hostLabels;
  let matched = 1;
  let tail = host;
  for (let labels = hostLabels; labels > 0; labels -= 1) {
    if (rules.exceptions.has(tail) && labels > 1) return labels - 1;
    if (rules.exact.has(tail)) matched = Math.max(matched, labels);
    if (labels < hostLabels && rules.wildcards.has(tail)) matched = Math.max(matched, labels + 1);
    tail = tail.slice(tail.indexOf('.') + 1);
  }
  return matched;
}

function matchesCookieDomain(host: string, domain: string, exact: boolean): boolean {
  return host === domain || (!exact && host.endsWith(`.${domain}`));
}

function matchesCookiePath(requestPath: string, cookiePath: string): boolean {
  return (
    requestPath === cookiePath ||
    (requestPath.startsWith(cookiePath) && (cookiePath.endsWith('/') || requestPath[cookiePath.length] === '/'))
  );
}

function parseCookieUrl(value: string): URL | null {
  try {
    const url = new URL(value);
    return url.protocol === 'https:' || url.protocol === 'http:' ? url : null;
  } catch {
    return null;
  }
}

const cookieJarState = Symbol();
const dnsLabelPattern = /^[0-9a-z-]+$/u;
const invalidDomainPattern = /[*/@?#\\%\s]/u;
const ipv4Pattern = /^[0-9]+\.[0-9]+\.[0-9]+\.[0-9]+$/u;
const leadingDotPattern = /^\./u;
const whitespacePattern = /\s/u;
