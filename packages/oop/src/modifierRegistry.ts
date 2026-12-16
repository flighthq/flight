import type {
  Modifier as ModifierRaw,
  ModifierDefinition,
  ModifierKind,
  ModifierRegistry as ModifierRegistryRaw,
} from '@flighthq/shading/contract';
import {
  createModifierRegistry,
  getModifierDefineKey,
  getUnregisteredModifierKinds,
  isModifierStackValid,
  registerBuiltInModifiers,
  registerModifier,
  resolveModifier,
} from '@flighthq/shading/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';

export class ModifierRegistry extends Entity {
  declare readonly raw: ModifierRegistryRaw;

  constructor(raw: ModifierRegistryRaw = createModifierRegistry()) {
    super(raw);
  }

  static create(): ModifierRegistry {
    return new ModifierRegistry(createModifierRegistry());
  }

  static override from(raw: ModifierRegistryRaw): ModifierRegistry {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new ModifierRegistry(raw);
    if (wrapper instanceof ModifierRegistry) return wrapper;
    throw new TypeError('Cannot create ModifierRegistry: the entity already has a different wrapper');
  }

  get definitions(): Map<ModifierKind, ModifierDefinition> {
    return this.raw.definitions;
  }

  set definitions(value: Map<ModifierKind, ModifierDefinition>) {
    this.raw.definitions = value;
  }

  getDefineKey(stack: readonly ModifierRaw[]): string {
    return getModifierDefineKey(stack, this.raw);
  }

  getUnregisteredKinds(stack: readonly ModifierRaw[]): readonly ModifierKind[] {
    return getUnregisteredModifierKinds(this.raw, stack);
  }

  isStackValid(stack: readonly ModifierRaw[]): boolean {
    return isModifierStackValid(this.raw, stack);
  }

  register(definition: Readonly<ModifierDefinition>): void {
    registerModifier(this.raw, definition);
  }

  registerBuiltIn(): void {
    registerBuiltInModifiers(this.raw);
  }

  resolve(kind: ModifierKind): ModifierDefinition | null {
    return resolveModifier(this.raw, kind);
  }
}
