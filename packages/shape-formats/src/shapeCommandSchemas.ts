import type { Kind } from '@flighthq/entity/contract';
import { withKindMapEntry } from '@flighthq/registry/contract';
import type { ShapeCommandKey } from '@flighthq/shape/contract';

import type { ShapeCommandSchema, ShapeCommandSchemaArgument } from './types.ts';

function createDefaultShapeCommandSchemas(): ReadonlyMap<Kind, ShapeCommandSchema> {
  let table: ReadonlyMap<Kind, ShapeCommandSchema> = new Map();
  for (const key of Object.keys(SHAPE_COMMAND_SCHEMA_ARGUMENTS) as ShapeCommandKey[]) {
    const schema = SHAPE_COMMAND_SCHEMA_ARGUMENTS[key];
    table = withKindMapEntry(table, key, {
      arguments: schema.arguments,
      key,
      requiredArgumentCount: schema.requiredArgumentCount,
    });
  }
  return table;
}

interface ShapeCommandSchemaDefinition {
  readonly arguments: readonly ShapeCommandSchemaArgument[];
  readonly requiredArgumentCount: number;
}

const gradientArguments: readonly ShapeCommandSchemaArgument[] = [
  argument('gradientType', 'string'),
  argument('colors', 'numbers'),
  argument('ratios', 'numbers'),
  argument('matrix', 'matrixOrNull'),
  argument('spreadMethod', 'string'),
  argument('interpolationMethod', 'string'),
  argument('focalPointRatio', 'number'),
];

const textureArguments: readonly ShapeCommandSchemaArgument[] = [
  argument('texture', 'texture'),
  argument('matrix', 'matrixOrNull'),
];

const SHAPE_COMMAND_SCHEMA_ARGUMENTS = {
  beginTextureFill: definition(1, textureArguments),
  beginFill: definition(1, [argument('color', 'number')]),
  beginGradientFill: definition(3, gradientArguments),
  cubicCurveTo: definition(6, [
    argument('controlX1', 'number'),
    argument('controlY1', 'number'),
    argument('controlX2', 'number'),
    argument('controlY2', 'number'),
    argument('x', 'number'),
    argument('y', 'number'),
  ]),
  quadraticCurveTo: definition(4, [
    argument('controlX', 'number'),
    argument('controlY', 'number'),
    argument('x', 'number'),
    argument('y', 'number'),
  ]),
  drawCircle: definition(3, [
    argument('centerX', 'number'),
    argument('centerY', 'number'),
    argument('radius', 'number'),
  ]),
  drawEllipse: definition(4, [
    argument('centerX', 'number'),
    argument('centerY', 'number'),
    argument('radiusX', 'number'),
    argument('radiusY', 'number'),
  ]),
  drawPath: definition(2, [
    argument('commands', 'numbers'),
    argument('data', 'numbers'),
    argument('winding', 'string'),
  ]),
  drawRectangle: definition(4, [
    argument('x', 'number'),
    argument('y', 'number'),
    argument('width', 'number'),
    argument('height', 'number'),
  ]),
  drawRoundedRectangle: definition(5, [
    argument('x', 'number'),
    argument('y', 'number'),
    argument('width', 'number'),
    argument('height', 'number'),
    argument('radius', 'number'),
  ]),
  drawTriangles: definition(1, [
    argument('vertices', 'numbers'),
    argument('indices', 'numbersOrNull'),
    argument('uvtData', 'numbersOrNull'),
    argument('culling', 'string'),
  ]),
  endFill: definition(0, []),
  lineTextureStyle: definition(1, textureArguments),
  endStroke: definition(0, []),
  lineGradientStyle: definition(4, [
    argument('thickness', 'number'),
    ...gradientArguments,
    argument('pixelHinting', 'boolean'),
    argument('scaleMode', 'string'),
    argument('caps', 'string'),
    argument('joints', 'string'),
    argument('miterLimit', 'number'),
  ]),
  lineStyle: definition(2, [
    argument('thickness', 'number'),
    argument('color', 'number'),
    argument('pixelHinting', 'boolean'),
    argument('scaleMode', 'string'),
    argument('caps', 'string'),
    argument('joints', 'string'),
    argument('miterLimit', 'number'),
  ]),
  lineTo: definition(2, [argument('x', 'number'), argument('y', 'number')]),
  moveTo: definition(2, [argument('x', 'number'), argument('y', 'number')]),
} satisfies Readonly<Record<ShapeCommandKey, ShapeCommandSchemaDefinition>>;

// The one runtime schema table for the built-in retained-shape vocabulary. Native shape JSON uses
// its positional types and arity; scene-document text uses the same entries' argument names. Custom
// commands belong in a caller-owned ReadonlyMap<Kind, ShapeCommandSchema>.
export const defaultShapeCommandSchemas: ReadonlyMap<Kind, ShapeCommandSchema> = createDefaultShapeCommandSchemas();

function argument(name: string, type: ShapeCommandSchemaArgument['type']): ShapeCommandSchemaArgument {
  return { name, type };
}

function definition(
  requiredArgumentCount: number,
  arguments_: readonly ShapeCommandSchemaArgument[],
): ShapeCommandSchemaDefinition {
  return { arguments: arguments_, requiredArgumentCount };
}
