import type {
  FlightDocumentFieldSchema,
  FlightDocumentFields as FlightDocumentFieldsRaw,
  FlightDocumentRefusalExplanation,
} from '@flighthq/scene-document/contract';
import { checkFlightDocumentFields } from '@flighthq/scene-document/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';

export class FlightDocumentFields extends Entity {
  declare readonly raw: FlightDocumentFieldsRaw;

  constructor(raw: FlightDocumentFieldsRaw) {
    super(raw);
  }

  static override from(raw: FlightDocumentFieldsRaw): FlightDocumentFields {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new FlightDocumentFields(raw);
    if (wrapper instanceof FlightDocumentFields) return wrapper;
    throw new TypeError('Cannot create FlightDocumentFields: the entity already has a different wrapper');
  }

  check(
    fieldSchemas: readonly Readonly<FlightDocumentFieldSchema>[],
    sceneIndex: number,
    fieldsPath: string,
  ): FlightDocumentRefusalExplanation | null {
    return checkFlightDocumentFields(this.raw, fieldSchemas, sceneIndex, fieldsPath);
  }
}
