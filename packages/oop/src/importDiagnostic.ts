import type {
  ImportDiagnostic as ImportDiagnosticRaw,
  ImportDiagnosticSeverity,
} from '@flighthq/importdiagnostics/contract';
import { formatImportDiagnostic } from '@flighthq/importdiagnostics/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';
import { getEntityClass } from './entityClasses.ts';

export class ImportDiagnostic extends Entity {
  declare readonly raw: ImportDiagnosticRaw;

  constructor(raw: ImportDiagnosticRaw) {
    super(raw);
  }

  static override from(raw: ImportDiagnosticRaw): ImportDiagnostic {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) {
      const Class = getEntityClass(raw.kind);
      return Class !== null && Class.prototype instanceof ImportDiagnostic
        ? (new Class(raw) as ImportDiagnostic)
        : new ImportDiagnostic(raw);
    }
    if (wrapper instanceof ImportDiagnostic) return wrapper;
    throw new TypeError('Cannot create ImportDiagnostic: the entity already has a different wrapper');
  }

  get detail(): Readonly<Record<string, boolean | number | string>> | undefined {
    return this.raw.detail;
  }

  set detail(value: Readonly<Record<string, boolean | number | string>> | undefined) {
    this.raw.detail = value;
  }

  get kind(): string {
    return this.raw.kind;
  }

  set kind(value: string) {
    this.raw.kind = value;
  }

  get origin(): string {
    return this.raw.origin;
  }

  set origin(value: string) {
    this.raw.origin = value;
  }

  get severity(): ImportDiagnosticSeverity {
    return this.raw.severity;
  }

  set severity(value: ImportDiagnosticSeverity) {
    this.raw.severity = value;
  }

  format(): string {
    return formatImportDiagnostic(this.raw);
  }
}
