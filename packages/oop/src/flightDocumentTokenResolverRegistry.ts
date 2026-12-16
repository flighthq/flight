import type { Kind } from '@flighthq/entity/contract';
import type {
  FlightDocumentTokenResolver,
  FlightDocumentTokenResolverRegistry as FlightDocumentTokenResolverRegistryRaw,
} from '@flighthq/tokens/contract';
import { createFlightDocumentTokenResolverRegistry } from '@flighthq/tokens/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';

export class FlightDocumentTokenResolverRegistry extends Entity {
  declare readonly raw: FlightDocumentTokenResolverRegistryRaw;

  constructor(raw: FlightDocumentTokenResolverRegistryRaw = createFlightDocumentTokenResolverRegistry()) {
    super(raw);
  }

  static create(): FlightDocumentTokenResolverRegistry {
    return new FlightDocumentTokenResolverRegistry(createFlightDocumentTokenResolverRegistry());
  }

  static override from(raw: FlightDocumentTokenResolverRegistryRaw): FlightDocumentTokenResolverRegistry {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new FlightDocumentTokenResolverRegistry(raw);
    if (wrapper instanceof FlightDocumentTokenResolverRegistry) return wrapper;
    throw new TypeError(
      'Cannot create FlightDocumentTokenResolverRegistry: the entity already has a different wrapper',
    );
  }

  get resolvers(): ReadonlyMap<Kind, FlightDocumentTokenResolver> {
    return this.raw.resolvers;
  }

  set resolvers(value: ReadonlyMap<Kind, FlightDocumentTokenResolver>) {
    this.raw.resolvers = value;
  }
}
