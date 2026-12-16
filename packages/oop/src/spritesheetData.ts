import type {
  SpritesheetAnimationData as SpritesheetAnimationDataRaw,
  SpritesheetData as SpritesheetDataRaw,
  SpritesheetFrameData as SpritesheetFrameDataRaw,
  SpritesheetValidationDiagnostic,
} from '@flighthq/spritesheet/contract';
import {
  createSpritesheetData,
  getSpritesheetDataImageFile,
  getSpritesheetDataImageHeight,
  getSpritesheetDataImageWidth,
  getSpritesheetDataScale,
  validateSpritesheetData,
} from '@flighthq/spritesheet/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';

export class SpritesheetData extends Entity {
  declare readonly raw: SpritesheetDataRaw;

  constructor(raw: SpritesheetDataRaw = createSpritesheetData()) {
    super(raw);
  }

  static create(obj?: Partial<SpritesheetDataRaw>): SpritesheetData {
    return new SpritesheetData(createSpritesheetData(obj));
  }

  static override from(raw: SpritesheetDataRaw): SpritesheetData {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new SpritesheetData(raw);
    if (wrapper instanceof SpritesheetData) return wrapper;
    throw new TypeError('Cannot create SpritesheetData: the entity already has a different wrapper');
  }

  get animations(): SpritesheetAnimationDataRaw[] {
    return this.raw.animations;
  }

  set animations(value: SpritesheetAnimationDataRaw[]) {
    this.raw.animations = value;
  }

  get frames(): SpritesheetFrameDataRaw[] {
    return this.raw.frames;
  }

  set frames(value: SpritesheetFrameDataRaw[]) {
    this.raw.frames = value;
  }

  get imageFile(): string {
    return this.raw.imageFile;
  }

  set imageFile(value: string) {
    this.raw.imageFile = value;
  }

  get imageHeight(): number {
    return this.raw.imageHeight;
  }

  set imageHeight(value: number) {
    this.raw.imageHeight = value;
  }

  get imageWidth(): number {
    return this.raw.imageWidth;
  }

  set imageWidth(value: number) {
    this.raw.imageWidth = value;
  }

  get scale(): number {
    return this.raw.scale;
  }

  set scale(value: number) {
    this.raw.scale = value;
  }

  /** Return the image file path recorded in the spritesheet data. */
  getImageFile(): string {
    return getSpritesheetDataImageFile(this.raw);
  }

  /** Return the image height recorded in the spritesheet data. */
  getImageHeight(): number {
    return getSpritesheetDataImageHeight(this.raw);
  }

  /** Return the image width recorded in the spritesheet data. */
  getImageWidth(): number {
    return getSpritesheetDataImageWidth(this.raw);
  }

  /** Return the image scale recorded in the spritesheet data. */
  getScale(): number {
    return getSpritesheetDataScale(this.raw);
  }

  validate(): SpritesheetValidationDiagnostic[] | null {
    return validateSpritesheetData(this.raw);
  }
}
