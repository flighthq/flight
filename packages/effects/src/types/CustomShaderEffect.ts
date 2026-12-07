import type { Bitmap } from '@flighthq/bitmap/contract';

import type { Effect } from './Effect.ts';
export interface CustomShaderEffect extends Effect {
  bitmapInputs?: Readonly<Record<string, Bitmap>>;
  kind: 'CustomShaderEffect';
  shaderKey: string;
  uniforms?: Readonly<Record<string, number | number[]>>;
}
