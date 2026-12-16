import type { SetCookie as SetCookieRaw } from '@flighthq/net-cookies/contract';
import { formatSetCookieHeader, parseSetCookieHeader } from '@flighthq/net-cookies/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';

export class SetCookie extends Entity {
  declare readonly raw: SetCookieRaw;

  constructor(raw: SetCookieRaw) {
    super(raw);
  }

  static override from(raw: SetCookieRaw): SetCookie {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new SetCookie(raw);
    if (wrapper instanceof SetCookie) return wrapper;
    throw new TypeError('Cannot create SetCookie: the entity already has a different wrapper');
  }

  /** Parses one Set-Cookie field, ignoring unknown attributes and malformed attribute values. */
  static parseHeader(header: string): SetCookie | null {
    const raw = parseSetCookieHeader(header);
    return raw === null || raw === undefined ? raw : SetCookie.from(raw);
  }

  get domain(): string | undefined {
    return this.raw.domain;
  }

  get expires(): number | undefined {
    return this.raw.expires;
  }

  get httpOnly(): boolean {
    return this.raw.httpOnly;
  }

  get maxAge(): number | undefined {
    return this.raw.maxAge;
  }

  get name(): string {
    return this.raw.name;
  }

  get path(): string | undefined {
    return this.raw.path;
  }

  get sameSite(): string | undefined {
    return this.raw.sameSite;
  }

  get secure(): boolean {
    return this.raw.secure;
  }

  get value(): string {
    return this.raw.value;
  }

  formatHeader(): string | null {
    return formatSetCookieHeader(this.raw);
  }
}
