import type {
  CaptureBaseline as CaptureBaselineRaw,
  CaptureBaselineField,
  CaptureBaselineProvenance,
  CaptureBaselineProvenanceField,
} from '@flighthq/capture/contract';
import {
  createCaptureBaseline,
  formatCaptureBaseline,
  getCaptureBaselineField,
  getCaptureBaselineProvenance,
  parseCaptureBaseline,
  setCaptureBaselineField,
  setCaptureBaselineProvenance,
} from '@flighthq/capture/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';

export class CaptureBaseline extends Entity {
  declare readonly raw: CaptureBaselineRaw;

  constructor(raw: CaptureBaselineRaw = createCaptureBaseline()) {
    super(raw);
  }

  /** Allocates an empty baseline record. Columns are added via setCaptureBaselineField. */
  static create(): CaptureBaseline {
    return new CaptureBaseline(createCaptureBaseline());
  }

  static override from(raw: CaptureBaselineRaw): CaptureBaseline {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new CaptureBaseline(raw);
    if (wrapper instanceof CaptureBaseline) return wrapper;
    throw new TypeError('Cannot create CaptureBaseline: the entity already has a different wrapper');
  }

  /**
   * Parses the text form produced by formatCaptureBaseline. Returns `null` for malformed input — invalid
   * JSON, or a top-level value that is not a plain object — so a corrupt baseline reads as "no baseline"
   * rather than crashing.
   */
  static parse(text: string): CaptureBaseline | null {
    const raw = parseCaptureBaseline(text);
    return raw === null || raw === undefined ? raw : CaptureBaseline.from(raw);
  }

  /**
   * Serializes a baseline to its committed text form: JSON with columns in sorted key order, each
   * column's fields in canonical `fingerprint`, deprecated `sourceHash`, then `sha256` order, 2-space
   * indent, and a trailing newline. Matches the tooling's on-disk baseline store byte-for-byte, so a
   * re-baseline of one column
   * produces a minimal diff and the format gate stays green. Only defined fields are emitted.
   */
  format(): string {
    return formatCaptureBaseline(this.raw);
  }

  /**
   * The value of one column's field, or `null` when the column or field is absent. `field` is
   * `'fingerprint'` or `'sha256'`.
   */
  getField(column: string, field: CaptureBaselineField): string | null {
    return getCaptureBaselineField(this.raw, column, field);
  }

  /** What produced ONE of a column's values — `field` names which. `null` when that value is absent or
   * predates provenance recording, which reads as UNKNOWN provenance and never as agreement. */
  getProvenance(column: string, field: CaptureBaselineProvenanceField): CaptureBaselineProvenance | null {
    return getCaptureBaselineProvenance(this.raw, column, field);
  }

  /** Sets one column's field to `value`, creating the column entry if it does not yet exist. */
  setField(column: string, field: CaptureBaselineField, value: string): void {
    setCaptureBaselineField(this.raw, column, field, value);
  }

  /** Records what produced ONE of a column's values, creating the column entry if it does not yet exist. */
  setProvenance(
    column: string,
    field: CaptureBaselineProvenanceField,
    provenance: Readonly<CaptureBaselineProvenance>,
  ): void {
    setCaptureBaselineProvenance(this.raw, column, field, provenance);
  }
}
