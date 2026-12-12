// Acyclic build entry selected by contract-only projects through the `.textlayout-types` module suffix.
// The published @flighthq/textlayout/contract entry remains contract.ts, which adds the runtime barrel.
export * from './types.ts';
export type { TextDirection, TextFontMetricsFunction, TextMeasureFunction } from '@flighthq/textshaper/contract';
