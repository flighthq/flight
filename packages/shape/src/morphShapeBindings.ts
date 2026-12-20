import { invalidateContent } from '@flighthq/node/contract';
import { samplePathMorph } from '@flighthq/path/contract';
import type { PathMorph } from '@flighthq/path/contract';

import type {
  MorphShape,
  MorphShapeBindingSnapshot,
  MorphShapePaintBinding,
  MorphShapePathBinding,
  ShapeCommandToken,
} from './contract.shape-types.ts';
import { sampleMorphShapePaintBindings } from './morphShapePaint.ts';

// Restore into the same command layout, sampling current progress rather than saved values.
export function restoreMorphShapePaintBindings(
  shape: MorphShape,
  snapshot: MorphShapeBindingSnapshot<MorphShapePaintBinding>,
): boolean {
  if (!matchesSnapshot(shape, snapshot)) return false;
  shape.data.paintBindings.length = 0;
  for (const binding of snapshot.values) shape.data.paintBindings.push(binding);
  refresh(shape);
  return true;
}

export function restoreMorphShapePathBindings(
  shape: MorphShape,
  snapshot: MorphShapeBindingSnapshot<MorphShapePathBinding>,
): boolean {
  if (!matchesSnapshot(shape, snapshot)) return false;
  const { morph, path, pathBindings } = shape.data;
  if (!snapshot.values.some((binding) => binding.path === path && binding.morph === morph)) return false;
  pathBindings.length = 0;
  for (const binding of snapshot.values) pathBindings.push(binding);
  refresh(shape);
  return true;
}

export function saveMorphShapePaintBindings(
  shape: MorphShape,
): MorphShapeBindingSnapshot<MorphShapePaintBinding> | null {
  return saveBindings(shape, shape.data.paintBindings);
}

export function saveMorphShapePathBindings(shape: MorphShape): MorphShapeBindingSnapshot<MorphShapePathBinding> | null {
  return saveBindings(shape, shape.data.pathBindings);
}

// Keep the live path and its arrays so retained drawPath commands continue to observe samples.
export function setMorphShapePrimaryMorph(shape: MorphShape, morph: Readonly<PathMorph>): boolean {
  const { commands, path, pathBindings } = shape.data;
  const primary = pathBindings.findIndex((binding) => binding.path === path);
  if (primary < 0 || commandLayout(commands) === null) return false;
  pathBindings[primary] = { morph, path };
  shape.data.morph = morph;
  refresh(shape);
  return true;
}

function commandLayout(commands: readonly ShapeCommandToken[]): (number | string)[] | null {
  const layout: (number | string)[] = [];
  for (let i = 0; i < commands.length; ) {
    const key = commands[i++];
    const arity = commands[i++];
    if (typeof key !== 'string' || typeof arity !== 'number' || !Number.isInteger(arity)) return null;
    if (arity < minimumArity(key) || arity > commands.length - i) return null;
    layout.push(key, arity);
    i += arity;
  }
  return layout;
}

function matchesSnapshot<T>(shape: MorphShape, snapshot: MorphShapeBindingSnapshot<T>): boolean {
  if (snapshot.owner.deref() !== shape) return false;
  const layout = commandLayout(shape.data.commands);
  return (
    layout !== null && layout.length === snapshot.layout.length && layout.every((v, i) => v === snapshot.layout[i])
  );
}

function minimumArity(key: string): number {
  switch (key) {
    case 'beginFill':
      return 1;
    case 'beginTextureFill':
    case 'lineTextureStyle':
      return 2;
    case 'drawPath':
      return 3;
    case 'lineStyle':
    case 'beginGradientFill':
      return 7;
    case 'lineGradientStyle':
      return 13;
    default:
      return 0;
  }
}

function refresh(shape: MorphShape): void {
  const { commands, pathBindings, progress } = shape.data;
  for (const { path, morph } of pathBindings) samplePathMorph(path, morph, progress);
  // Unlike the live command and coordinate arrays, winding is stored by value.
  for (let i = 0; i < commands.length; i += 2 + (commands[i + 1] as number)) {
    if (commands[i] !== 'drawPath') continue;
    const binding = pathBindings.find(({ path }) => path.commands === commands[i + 2]);
    if (binding) commands[i + 4] = binding.path.winding;
  }
  sampleMorphShapePaintBindings(shape.data, progress);
  invalidateContent(shape);
}

function saveBindings<T>(shape: MorphShape, values: readonly T[]): MorphShapeBindingSnapshot<T> | null {
  const layout = commandLayout(shape.data.commands);
  return layout === null ? null : { layout, owner: new WeakRef(shape), values: values.slice() };
}
