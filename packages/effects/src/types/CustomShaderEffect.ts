import type { Bitmap } from '@flighthq/bitmap/contract';

import type { Effect } from './Effect.ts';
export interface CustomShaderEffect extends Effect {
  bitmapInputOrientations?: Readonly<Record<string, 'flip-y'>>;
  bitmapInputs?: Readonly<Record<string, Bitmap>>;
  blendPreset?:
    | 'replace'
    | 'premul'
    | 'add'
    | 'erase'
    | 'normal'
    | 'premultiplied-alpha'
    | 'straight-alpha'
    | 'multiply'
    | 'screen'
    | 'darken'
    | 'lighten'
    | 'subtract';
  inputFilters?: Readonly<Record<string, 'linear' | 'nearest'>>;
  inputAddressModes?: Readonly<Record<string, 'clamp-to-edge' | 'repeat' | 'mirror-repeat'>>;
  chainInputs?: Readonly<Record<string, string>>;
  kind: 'CustomShaderEffect';
  shaderKey: string;
  uniforms?: Readonly<Record<string, number | number[]>>;
}
