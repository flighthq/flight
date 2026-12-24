// Acyclic build entry selected by contract-only projects through the `.host-types` module suffix: the
// generated host vocabulary. The published @flighthq/host/contract entry remains contract.ts, which adds
// the TypeScript companions.
export * from './backendExplanation.ts';
export * from './backendOperationExplanation.ts';
export * from './hostCapabilities.ts';
export * from './hostExplanation.ts';
export * from './inputIngressSource.ts';
export * from './providerRef.ts';
export type { HostImageSource } from '@flighthq/texture/contract';
