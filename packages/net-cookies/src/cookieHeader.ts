export interface CookiePair {
  readonly name: string;
  readonly value: string;
}

export interface SetCookie {
  readonly name: string;
  readonly value: string;
  readonly domain?: string;
  /** Expiry as Unix seconds. */
  readonly expires?: number;
  readonly httpOnly: boolean;
  readonly maxAge?: number;
  readonly path?: string;
  readonly sameSite?: string;
  readonly secure: boolean;
}

export function createCookiePair(name: string, value: string): CookiePair | null {
  const pair = { name, value };
  return isCookiePair(pair) ? pair : null;
}

export function formatCookieHeader(pairs: readonly Readonly<CookiePair>[]): string | null {
  return pairs.every(isCookiePair) ? pairs.map(formatCookiePair).join('; ') : null;
}

export function formatSetCookieHeader(cookie: Readonly<SetCookie>): string | null {
  if (!isCookiePair(cookie)) return null;
  const fields = [formatCookiePair(cookie)];
  if (cookie.domain !== undefined) {
    if (!isAttributeValue(cookie.domain)) return null;
    fields.push(`Domain=${cookie.domain}`);
  }
  if (cookie.expires !== undefined) {
    const date = new Date(cookie.expires * 1000);
    if (
      !Number.isFinite(date.getTime()) ||
      !Number.isInteger(cookie.expires) ||
      date.getUTCFullYear() < 1601 ||
      date.getUTCFullYear() > 9999
    )
      return null;
    fields.push(`Expires=${date.toUTCString()}`);
  }
  if (cookie.httpOnly) fields.push('HttpOnly');
  if (cookie.maxAge !== undefined) {
    if (!Number.isSafeInteger(cookie.maxAge)) return null;
    fields.push(`Max-Age=${cookie.maxAge}`);
  }
  if (cookie.path !== undefined) {
    if (!isAttributeValue(cookie.path)) return null;
    fields.push(`Path=${cookie.path}`);
  }
  if (cookie.sameSite !== undefined) {
    if (!isAttributeValue(cookie.sameSite)) return null;
    fields.push(`SameSite=${cookie.sameSite}`);
  }
  if (cookie.secure) fields.push('Secure');
  return fields.join('; ');
}

/** Keeps the original order, including duplicate names. */
export function parseCookieHeader(header: string): CookiePair[] | null {
  if (trimHeaderSpace(header) === '') return [];
  const pairs: CookiePair[] = [];
  for (const field of header.split(';')) {
    const pair = parseCookiePair(field);
    if (pair === null) return null;
    pairs.push(pair);
  }
  return pairs;
}

/** Parses one Set-Cookie field, ignoring unknown attributes and malformed attribute values. */
export function parseSetCookieHeader(header: string): SetCookie | null {
  if (!isAttributeValue(header.replace(semicolonPattern, ''))) return null;
  const [first, ...attributes] = header.split(';');
  const pair = parseCookiePair(first ?? '');
  if (pair === null) return null;
  let domain: string | undefined;
  let expires: number | undefined;
  let httpOnly = false;
  let maxAge: number | undefined;
  let path: string | undefined;
  let sameSite: string | undefined;
  let secure = false;
  for (const field of attributes) {
    const equals = field.indexOf('=');
    const name = trimHeaderSpace(equals < 0 ? field : field.slice(0, equals)).toLowerCase();
    const value = equals < 0 ? '' : trimHeaderSpace(field.slice(equals + 1));
    if (!isAttributeValue(value)) continue;
    switch (name) {
      case 'domain':
        if (value !== '') domain = value;
        break;
      case 'expires':
        expires = parseHttpDate(value) ?? expires;
        break;
      case 'httponly':
        httpOnly = true;
        break;
      case 'max-age':
        if (maxAgePattern.test(value)) {
          maxAge = Math.max(-Number.MAX_SAFE_INTEGER, Math.min(Number.MAX_SAFE_INTEGER, Number(value)));
        }
        break;
      case 'path':
        path = value;
        break;
      case 'samesite':
        if (value !== '') sameSite = value;
        break;
      case 'secure':
        secure = true;
        break;
    }
  }
  return {
    ...(domain === undefined ? {} : { domain }),
    ...(expires === undefined ? {} : { expires }),
    httpOnly,
    ...(maxAge === undefined ? {} : { maxAge }),
    name: pair.name,
    ...(path === undefined ? {} : { path }),
    ...(sameSite === undefined ? {} : { sameSite }),
    secure,
    value: pair.value,
  };
}

function formatCookiePair(pair: Readonly<CookiePair>): string {
  return `${pair.name}=${pair.value}`;
}

function isAttributeValue(value: string): boolean {
  for (const character of value) {
    const code = character.charCodeAt(0);
    if ((code < 32 && code !== 9) || code === 127 || character === ';') return false;
  }
  return true;
}

function isCookiePair(pair: Readonly<CookiePair>): boolean {
  const value =
    pair.value.length >= 2 && pair.value.startsWith('"') && pair.value.endsWith('"')
      ? pair.value.slice(1, -1)
      : pair.value;
  return pair.name.length !== 0 && !invalidCookieNamePattern.test(pair.name) && !invalidCookieValuePattern.test(value);
}

function parseCookiePair(field: string): CookiePair | null {
  const equals = field.indexOf('=');
  if (equals < 0) return null;
  return createCookiePair(trimHeaderSpace(field.slice(0, equals)), trimHeaderSpace(field.slice(equals + 1)));
}

function parseHttpDate(value: string): number | undefined {
  let time: RegExpExecArray | null = null;
  let day: number | undefined;
  let month = -1;
  let year: number | undefined;
  let token = '';
  const tokens: string[] = [];
  for (const character of value) {
    const code = character.charCodeAt(0);
    if (
      code === 9 ||
      (code >= 32 && code <= 47) ||
      (code >= 59 && code <= 64) ||
      (code >= 91 && code <= 96) ||
      (code >= 123 && code <= 126)
    ) {
      if (token !== '') tokens.push(token);
      token = '';
    } else {
      token += character;
    }
  }
  if (token !== '') tokens.push(token);
  for (const field of tokens) {
    if (time === null) {
      time = timePattern.exec(field);
      if (time !== null) continue;
    }
    const digits = digitsPattern.exec(field)?.[0];
    if (day === undefined && digits !== undefined && digits.length <= 2) {
      day = Number(digits);
      continue;
    }
    if (month < 0) {
      month = months.indexOf(field.slice(0, 3).toLowerCase());
      if (month >= 0) continue;
    }
    if (year === undefined && digits !== undefined && digits.length >= 2 && digits.length <= 4) year = Number(digits);
  }
  if (time === null || day === undefined || month < 0 || year === undefined) return undefined;
  if (year >= 70 && year <= 99) year += 1900;
  else if (year <= 69) year += 2000;
  const hour = Number(time[1]);
  const minute = Number(time[2]);
  const second = Number(time[3]);
  if (year < 1601 || day === 0 || hour > 23 || minute > 59 || second > 59) return undefined;
  const instant = Date.UTC(year, month, day, hour, minute, second);
  return new Date(instant).getUTCDate() === day ? instant / 1000 : undefined;
}

function trimHeaderSpace(value: string): string {
  return value.replace(headerSpacePattern, '');
}

const invalidCookieNamePattern = /[^!#$%&'*+\-.^_`|~0-9A-Za-z]/u;
const invalidCookieValuePattern = /[^!#-+\x2d-:<-\x5b\x5d-~]/u;
const maxAgePattern = /^-?[0-9]+$/u;
const digitsPattern = /^[0-9]+/u;
const timePattern = /^([0-9]{1,2}):([0-9]{1,2}):([0-9]{1,2})(?![0-9])/u;
const headerSpacePattern = /^[ \t]+|[ \t]+$/gu;
const semicolonPattern = /;/gu;
const months = ['jan', 'feb', 'mar', 'apr', 'may', 'jun', 'jul', 'aug', 'sep', 'oct', 'nov', 'dec'];
