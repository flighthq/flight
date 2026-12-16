import type { NonEntityCreateResult } from '@flighthq/entity/contract';
import type { PathBooleanKernel } from '@flighthq/path-boolean/contract';
import type {
  RiveImportOptions as RiveImportOptionsRaw,
  RiveImportRegistry as RiveImportRegistryRaw,
  RivePathBooleanRegistrar,
  RiveRegistrar,
} from '@flighthq/scene2d-formats/contract';
import { applyRiveImportOptions, createRiveImportRegistryFromOptions } from '@flighthq/scene2d-formats/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';
import type { RiveImportRegistry } from './riveImportRegistry.ts';

export class RiveImportOptions extends Entity {
  declare readonly raw: RiveImportOptionsRaw;

  constructor(raw: RiveImportOptionsRaw) {
    super(raw);
  }

  static override from(raw: RiveImportOptionsRaw): RiveImportOptions {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new RiveImportOptions(raw);
    if (wrapper instanceof RiveImportOptions) return wrapper;
    throw new TypeError('Cannot create RiveImportOptions: the entity already has a different wrapper');
  }

  get pathBooleanRegistrars(): readonly RivePathBooleanRegistrar[] | undefined {
    return this.raw.pathBooleanRegistrars;
  }

  get registrars(): readonly RiveRegistrar[] | undefined {
    return this.raw.registrars;
  }

  /**
   * Applies one set of import options to a registry.
   *
   * ★ THE SEAM IS EXPLICIT AND NOTHING REGISTERS ON IMPORT. Rive's options are a list of function references, so
   * SOMETHING has to call them; doing that at module scope would make importing a manifest mutate a registry,
   * which is the pattern this repository bans outright (`sideEffects: false`). So the options stay inert data and
   * this function is the one place they are applied — a caller can see, in their own code, the moment their
   * registry gains handlers.
   *
   * The kernel is a separate argument rather than a field of the options, mirroring
   * `registerRiveClippingHandlers` itself: it is a dependency the host supplies, not a choice about which
   * families to install, and keeping it out of the options is what lets the options be a static literal a
   * generated module can state.
   *
   * ★ KERNEL-DEPENDENT REGISTRARS ARE APPLIED FIRST, and that order is not arbitrary. Insertion order IS pass
   * order, and in `registerAllRiveHandlers` the clipping family's artboard pass runs FIRST of all the artboard
   * passes — before draw order, solo, shape, skeleton, layout and the state machine. Applying the registry-only
   * list first would move clipping to last, so every other pass would see an unclipped artboard and clipping
   * would then run after draw order had already resolved. That is a silent behaviour change, and I only found it
   * by comparing the two insertion orders rather than assuming a subset was a reordering of the same parse.
   *
   * The invariant the test locks is PASS order, not raw insertion order — the two differ here and only the
   * first is observable. Kernel-first puts ClippingShape's key ahead of the others in the map, where
   * `registerAllRiveHandlers` inserts it fifth; but the families registered before it there contribute no
   * artboard pass, so both registries run the same artboard sequence and the same document sequence. I checked
   * insertion order first, saw it differ, and had to look at what the registry contract actually governs.
   *
   * Today the rule works because clipping is the earliest pass. A future kernel-dependent family belonging
   * elsewhere in the sequence will fail that equivalence test rather than quietly land in the wrong place.
   */
  apply(pathBooleanKernel: Readonly<PathBooleanKernel>, registry: RiveImportRegistry | RiveImportRegistryRaw): void {
    applyRiveImportOptions(this.raw, pathBooleanKernel, registry instanceof Entity ? registry.raw : registry);
  }

  /**
   * Builds a registry from one set of import options.
   *
   * The convenience half of the seam, for the common case where a caller wants a registry carrying exactly the
   * families their content needs and nothing else.
   *
   * Returns a `descriptor` rather than an Entity, matching `createRiveImportRegistry`: a registry is dispatch
   * infrastructure — a plain table of handlers — and this repository keeps that outside the Entity boundary.
   */
  createRegistryFromOptions(
    pathBooleanKernel: Readonly<PathBooleanKernel>,
  ): NonEntityCreateResult<RiveImportRegistryRaw, 'descriptor'> {
    return createRiveImportRegistryFromOptions(this.raw, pathBooleanKernel);
  }
}
