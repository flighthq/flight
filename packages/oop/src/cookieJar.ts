import type { CookieJar as CookieJarRaw } from '@flighthq/net-cookies/contract';
import { createCookieJar, formatCookieJarHeader, storeCookieJarSetCookie } from '@flighthq/net-cookies/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';

export class CookieJar extends Entity {
  declare readonly raw: CookieJarRaw;

  constructor(raw: CookieJarRaw) {
    super(raw);
  }

  /** Starts an independent store with the caller's Public Suffix List text. */
  static create(publicSuffixList: string): CookieJar {
    return new CookieJar(createCookieJar(publicSuffixList));
  }

  static override from(raw: CookieJarRaw): CookieJar {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new CookieJar(raw);
    if (wrapper instanceof CookieJar) return wrapper;
    throw new TypeError('Cannot create CookieJar: the entity already has a different wrapper');
  }

  /** Selects cookies for an absolute HTTP or HTTPS URL at the supplied Unix second. */
  formatHeader(url: string, nowSeconds: number): string {
    return formatCookieJarHeader(this.raw, url, nowSeconds);
  }

  /** Applies one Set-Cookie field to the absolute response URL at the supplied Unix second. */
  storeSetCookie(url: string, setCookie: string, nowSeconds: number): boolean {
    return storeCookieJarSetCookie(this.raw, url, setCookie, nowSeconds);
  }
}
