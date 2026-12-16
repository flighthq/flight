import type { Kind } from '@flighthq/entity/contract';
import type {
  RequirementBackend,
  RequirementCatalog as RequirementCatalogRaw,
  RequirementCatalogEntry,
  RequirementDisposition,
  RequirementTranslation,
} from '@flighthq/requirement-catalog/contract';
import {
  createRequirementCatalog,
  findRequirementCatalogEntries,
  getRequirementCatalogEntries,
  registerRequirementCatalogEntry,
  unregisterRequirementCatalogEntry,
} from '@flighthq/requirement-catalog/contract';
import type { RequirementFacet } from '@flighthq/requirement/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';

export class RequirementCatalog extends Entity {
  declare readonly raw: RequirementCatalogRaw;

  constructor(raw: RequirementCatalogRaw = createRequirementCatalog()) {
    super(raw);
  }

  /**
   * Builds a catalog from ownership rows and the format-to-render implications that go with them.
   *
   * ★ TRANSLATIONS ARE A PARAMETER, NOT AN AFTERTHOUGHT. They used to be omitted here, so a caller doing
   * the obvious `createRequirementCatalog(BUILT_IN_REQUIREMENT_CATALOG_ENTRIES)` got a catalog that
   * resolved parser handlers and returned an EMPTY fragment for every render backend — no error, no
   * warning, just nothing drawn. Anything that decides what a build omits has to fail loudly or not at
   * all, and dropping a field the caller never mentioned fails the other way.
   */
  static create(
    entries?: readonly Readonly<RequirementCatalogEntry>[],
    translations?: readonly Readonly<RequirementTranslation>[],
    dispositions?: readonly Readonly<RequirementDisposition>[],
  ): RequirementCatalog {
    return new RequirementCatalog(createRequirementCatalog(entries, translations, dispositions));
  }

  static override from(raw: RequirementCatalogRaw): RequirementCatalog {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new RequirementCatalog(raw);
    if (wrapper instanceof RequirementCatalog) return wrapper;
    throw new TypeError('Cannot create RequirementCatalog: the entity already has a different wrapper');
  }

  get backends(): readonly RequirementBackend[] | undefined {
    return this.raw.backends;
  }

  get dispositions(): readonly RequirementDisposition[] | undefined {
    return this.raw.dispositions;
  }

  get entries(): RequirementCatalogEntry[] {
    return this.raw.entries;
  }

  get translations(): readonly RequirementTranslation[] | undefined {
    return this.raw.translations;
  }

  findEntries(backend: string, facet: RequirementFacet, kind: Kind): readonly RequirementCatalogEntry[] {
    return findRequirementCatalogEntries(this.raw, backend, facet, kind);
  }

  getEntries(): readonly RequirementCatalogEntry[] {
    return getRequirementCatalogEntries(this.raw);
  }

  registerEntry(entry: Readonly<RequirementCatalogEntry>): void {
    registerRequirementCatalogEntry(this.raw, entry);
  }

  unregisterEntry(entry: Readonly<RequirementCatalogEntry>): boolean {
    return unregisterRequirementCatalogEntry(this.raw, entry);
  }
}
