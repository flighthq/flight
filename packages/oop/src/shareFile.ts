import type { ShareFile as ShareFileRaw } from '@flighthq/share/contract';
import { isShareFileValid } from '@flighthq/share/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';

export class ShareFile extends Entity {
  declare readonly raw: ShareFileRaw;

  constructor(raw: ShareFileRaw) {
    super(raw);
  }

  static override from(raw: ShareFileRaw): ShareFile {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new ShareFile(raw);
    if (wrapper instanceof ShareFile) return wrapper;
    throw new TypeError('Cannot create ShareFile: the entity already has a different wrapper');
  }

  get dataUrl(): string {
    return this.raw.dataUrl;
  }

  set dataUrl(value: string) {
    this.raw.dataUrl = value;
  }

  get mimeType(): string {
    return this.raw.mimeType;
  }

  set mimeType(value: string) {
    this.raw.mimeType = value;
  }

  get name(): string {
    return this.raw.name;
  }

  set name(value: string) {
    this.raw.name = value;
  }

  isValid(): boolean {
    return isShareFileValid(this.raw);
  }
}
