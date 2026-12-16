import type { NetResponse as NetResponseRaw, NetResponseBody, NetResponseExplanation } from '@flighthq/net/contract';
import { explainNetResponse } from '@flighthq/net/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';

export class NetResponse extends Entity {
  declare readonly raw: NetResponseRaw;

  constructor(raw: NetResponseRaw) {
    super(raw);
  }

  static override from(raw: NetResponseRaw): NetResponse {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new NetResponse(raw);
    if (wrapper instanceof NetResponse) return wrapper;
    throw new TypeError('Cannot create NetResponse: the entity already has a different wrapper');
  }

  get body(): NetResponseBody {
    return this.raw.body;
  }

  set body(value: NetResponseBody) {
    this.raw.body = value;
  }

  get headers(): Readonly<Record<string, string>> {
    return this.raw.headers;
  }

  set headers(value: Readonly<Record<string, string>>) {
    this.raw.headers = value;
  }

  get ok(): boolean {
    return this.raw.ok;
  }

  set ok(value: boolean) {
    this.raw.ok = value;
  }

  get status(): number {
    return this.raw.status;
  }

  set status(value: number) {
    this.raw.status = value;
  }

  get statusText(): string {
    return this.raw.statusText;
  }

  set statusText(value: string) {
    this.raw.statusText = value;
  }

  get url(): string {
    return this.raw.url;
  }

  set url(value: string) {
    this.raw.url = value;
  }

  explain(): NetResponseExplanation | null {
    return explainNetResponse(this.raw);
  }
}
