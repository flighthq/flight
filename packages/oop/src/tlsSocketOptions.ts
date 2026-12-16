import type { TlsSocketOptions as TlsSocketOptionsRaw } from '@flighthq/socket/contract';
import { createTlsSocketOptions } from '@flighthq/socket/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';

export class TlsSocketOptions extends Entity {
  declare readonly raw: TlsSocketOptionsRaw;

  constructor(raw: TlsSocketOptionsRaw) {
    super(raw);
  }

  /** Supplies the verified server name and an optional additional DER trust anchor. */
  static create(host: string, port: number, serverName: string, rootCertificate?: Uint8Array): TlsSocketOptions {
    return new TlsSocketOptions(createTlsSocketOptions(host, port, serverName, rootCertificate));
  }

  static override from(raw: TlsSocketOptionsRaw): TlsSocketOptions {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new TlsSocketOptions(raw);
    if (wrapper instanceof TlsSocketOptions) return wrapper;
    throw new TypeError('Cannot create TlsSocketOptions: the entity already has a different wrapper');
  }

  get host(): string {
    return this.raw.host;
  }

  set host(value: string) {
    this.raw.host = value;
  }

  get port(): number {
    return this.raw.port;
  }

  set port(value: number) {
    this.raw.port = value;
  }

  get rootCertificate(): Uint8Array | undefined {
    return this.raw.rootCertificate;
  }

  set rootCertificate(value: Uint8Array | undefined) {
    this.raw.rootCertificate = value;
  }

  get serverName(): string {
    return this.raw.serverName;
  }

  set serverName(value: string) {
    this.raw.serverName = value;
  }
}
