import type { Bitmap as BitmapRaw, BitmapFingerprint as BitmapFingerprintRaw } from '@flighthq/bitmap/contract';
import {
  compareBitmapFingerprints,
  createBitmapFingerprint,
  formatBitmapFingerprint,
  parseBitmapFingerprint,
} from '@flighthq/bitmap/contract';

import type { Bitmap } from './bitmap.ts';
import { Entity, getEntityWrapperAs } from './entity.ts';

export class BitmapFingerprint extends Entity {
  declare readonly raw: BitmapFingerprintRaw;

  constructor(raw: BitmapFingerprintRaw) {
    super(raw);
  }

  /**
   * Reduces a bitmap to a gridSize × gridSize grid of averaged RGB cells. Each cell averages the RGB
   * of the source pixels that fall in it (alpha is ignored — visible colour is what regressions show
   * up in). gridSize controls fidelity vs. text size; the default of 16 catches layout/colour shifts
   * while staying ~1 KB as text. An empty bitmap yields an all-zero grid.
   */
  static create(source: Bitmap | Readonly<BitmapRaw>, gridSize?: number): BitmapFingerprint {
    return new BitmapFingerprint(createBitmapFingerprint(source instanceof Entity ? source.raw : source, gridSize));
  }

  static override from(raw: BitmapFingerprintRaw): BitmapFingerprint {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new BitmapFingerprint(raw);
    if (wrapper instanceof BitmapFingerprint) return wrapper;
    throw new TypeError('Cannot create BitmapFingerprint: the entity already has a different wrapper');
  }

  /**
   * Parses the text form produced by formatBitmapFingerprint. Returns `null` for malformed input
   * (wrong shape, odd hex length, or a cell count that is not gridSize × gridSize × 3) so callers can
   * treat a corrupt baseline as "no baseline" rather than crashing.
   */
  static parse(text: string): BitmapFingerprint | null {
    const raw = parseBitmapFingerprint(text);
    return raw === null || raw === undefined ? raw : BitmapFingerprint.from(raw);
  }

  get cells(): number[] {
    return this.raw.cells;
  }

  get gridSize(): number {
    return this.raw.gridSize;
  }

  /**
   * The mean absolute per-channel difference (0..255) between two fingerprints of the same gridSize.
   * Threshold it to gate regressions: ~0 is identical, small single digits are antialiasing/noise,
   * large values mean a real visual change. Throws if the gridSizes differ — they are not comparable.
   */
  compare(b: BitmapFingerprint | Readonly<BitmapFingerprintRaw>): number {
    return compareBitmapFingerprints(this.raw, b instanceof Entity ? b.raw : b);
  }

  /**
   * Serializes a fingerprint to a compact, git-diffable text line: `<gridSize>:<hex cells>`. This is
   * what gets committed as a regression baseline instead of a screenshot.
   */
  format(): string {
    return formatBitmapFingerprint(this.raw);
  }
}
