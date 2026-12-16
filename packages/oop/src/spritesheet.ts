import type {
  Spritesheet as SpritesheetRaw,
  SpritesheetAnimation as SpritesheetAnimationRaw,
  SpritesheetData as SpritesheetDataRaw,
  SpritesheetFrame as SpritesheetFrameRaw,
  SpritesheetValidationDiagnostic,
} from '@flighthq/spritesheet/contract';
import {
  cloneSpritesheet,
  createSpritesheet,
  createSpritesheetFromData,
  createSpritesheetFromGrid,
  validateSpritesheet,
} from '@flighthq/spritesheet/contract';
import type { GridSliceOptions, TextureAtlas as TextureAtlasRaw } from '@flighthq/textureatlas/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';
import type { SpritesheetData } from './spritesheetData.ts';
import { TextureAtlas } from './textureAtlas.ts';

export class Spritesheet extends Entity {
  declare readonly raw: SpritesheetRaw;

  constructor(raw: SpritesheetRaw = createSpritesheet()) {
    super(raw);
  }

  static create(obj?: Partial<SpritesheetRaw>): Spritesheet {
    return new Spritesheet(createSpritesheet(obj));
  }

  static createFromData(
    data: SpritesheetData | Readonly<SpritesheetDataRaw>,
    atlas: TextureAtlas | Readonly<TextureAtlasRaw>,
  ): Spritesheet {
    return Spritesheet.from(
      createSpritesheetFromData(data instanceof Entity ? data.raw : data, atlas instanceof Entity ? atlas.raw : atlas),
    );
  }

  static createFromGrid(options: Readonly<GridSliceOptions>): Spritesheet {
    return Spritesheet.from(createSpritesheetFromGrid(options));
  }

  static override from(raw: SpritesheetRaw): Spritesheet {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new Spritesheet(raw);
    if (wrapper instanceof Spritesheet) return wrapper;
    throw new TypeError('Cannot create Spritesheet: the entity already has a different wrapper');
  }

  get animations(): Record<string, SpritesheetAnimationRaw> {
    return this.raw.animations;
  }

  set animations(value: Record<string, SpritesheetAnimationRaw>) {
    this.raw.animations = value;
  }

  get atlas(): TextureAtlas | null {
    const raw = this.raw.atlas;
    return raw === null || raw === undefined ? raw : TextureAtlas.from(raw);
  }

  set atlas(value: TextureAtlas | TextureAtlasRaw | null) {
    this.raw.atlas = value instanceof Entity ? value.raw : value;
  }

  get frames(): SpritesheetFrameRaw[] {
    return this.raw.frames;
  }

  set frames(value: SpritesheetFrameRaw[]) {
    this.raw.frames = value;
  }

  clone(): Spritesheet {
    return Spritesheet.from(cloneSpritesheet(this.raw));
  }

  validate(): SpritesheetValidationDiagnostic[] | null {
    return validateSpritesheet(this.raw);
  }
}
