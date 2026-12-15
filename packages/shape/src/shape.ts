import { allocateEntity } from '@flighthq/entity/contract';
import type { EntityConstruction } from '@flighthq/entity/contract';
import type { Rectangle } from '@flighthq/geometry/contract';
import { invalidateContent } from '@flighthq/node/contract';
import type { BoundsNode, MethodsOf } from '@flighthq/node/contract';
import { createNode2D, createNode2DRuntime, getNode2DRuntime } from '@flighthq/scene2d/contract';
import type { Node2DFields } from '@flighthq/scene2d/contract';

import type { MorphShape, Shape, ShapeBoundsMode, ShapeData, ShapeRuntime } from './contract.shape-types.ts';
import { MorphShapeKind, ShapeKind } from './contract.shape-types.ts';
import { computeShapeBoundsRectangle } from './shapeBounds.ts';
import { getShapeBoundsCommandRegistryRevision } from './shapeBoundsRegistry.ts';

export function clearShapeCommands(shape: Shape): void {
  shape.data.commands.length = 0;
  if (shape.kind === MorphShapeKind) (shape as MorphShape).data.paintBindings.length = 0;
  invalidateContent(shape);
}

export function computeShapeLocalBoundsRectangle(out: Rectangle, source: Readonly<BoundsNode<Node2DFields>>): void {
  getShapeBounds(out, source as Readonly<Shape>, 'ink');
}

export function copyShapeCommands(out: Shape, source: Readonly<Shape>): void {
  const commands = out.data.commands;
  const sourceCommands = source.data.commands;
  // Copied element by element rather than by spreading into push: a spread passes one argument per
  // command, and a command stream is as long as its authored artwork, so imported vector art overflows
  // the engine's argument limit. Aliased `out` is a no-op copy, not a self-clear followed by a read of
  // what was just cleared.
  if (commands !== sourceCommands) {
    commands.length = sourceCommands.length;
    for (let i = 0; i < sourceCommands.length; i++) commands[i] = sourceCommands[i];
  }
  if (out.kind === MorphShapeKind) (out as MorphShape).data.paintBindings.length = 0;
  invalidateContent(out);
}

export function createShape(): Shape {
  return createNode2D(ShapeKind, createShapeData, createShapeRuntime) as Shape;
}

export function createShapeData(): ShapeData {
  const out = allocateEntity<ShapeData>();
  initializeShapeData(out);
  return out;
}

export function createShapeRuntime(): ShapeRuntime {
  const runtime = createNode2DRuntime(defaultMethods) as ShapeRuntime;
  runtime.shapeBoundsCommandRegistryRevision = -1;
  return runtime;
}

export function getShapeBounds(out: Rectangle, source: Readonly<Shape>, mode: ShapeBoundsMode = 'ink'): boolean {
  const complete = computeShapeBoundsRectangle(out, source, mode);
  const runtime = getNode2DRuntime(source) as ShapeRuntime;
  runtime.shapeBoundsCommandRegistryRevision = getShapeBoundsCommandRegistryRevision();
  // The lower-level traversal deliberately preserves known contributions for diagnostics. Public and
  // scene-graph callers ask for a complete box, so never let them mistake that partial output for truth.
  if (!complete) {
    out.x = 0;
    out.y = 0;
    out.width = 0;
    out.height = 0;
  }
  return complete;
}

// Returns the number of drawing commands in the shape's command stream.
export function getShapeCommandCount(source: Readonly<Shape>): number {
  const commands = source.data.commands;
  let count = 0;
  let i = 0;
  while (i < commands.length) {
    const argCount = commands[i + 1] as number;
    count++;
    i += argCount + 2;
  }
  return count;
}

export function getShapeRuntime(source: Readonly<Shape>): Readonly<ShapeRuntime> {
  return getNode2DRuntime(source) as ShapeRuntime;
}

export function initializeShapeData(out: EntityConstruction<ShapeData>): void {
  out.commands = [];
  out.rasterScale = 1;
  out.rasterScaleMode = 'display';
}

// True when the shape has no drawing commands in its command stream.
export function isShapeEmpty(source: Readonly<Shape>): boolean {
  return source.data.commands.length === 0;
}

function isShapeLocalBoundsRectangleValid(source: Readonly<BoundsNode<Node2DFields>>): boolean {
  const runtime = getNode2DRuntime(source as Readonly<Shape>) as ShapeRuntime;
  return runtime.shapeBoundsCommandRegistryRevision === getShapeBoundsCommandRegistryRevision();
}

const defaultMethods: Partial<MethodsOf<ShapeRuntime> & Pick<ShapeRuntime, 'isLocalBoundsRectangleValid'>> = {
  computeLocalBoundsRectangle: computeShapeLocalBoundsRectangle,
  isLocalBoundsRectangleValid: isShapeLocalBoundsRectangleValid,
};
