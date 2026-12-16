// Acyclic build entry selected by contract-only projects through the `.statechart-types` module suffix.
// The published @flighthq/statechart/contract entry remains contract.ts, which adds the runtime barrel.
export * from './types.ts';
export type { StatechartInstance, Statechart } from './types.ts';
