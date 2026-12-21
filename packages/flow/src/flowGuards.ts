// Generated from crates/flight-flow/src/flow_guards.rs by flight-compiler.
// Rust is authoritative; run `npm run generate` after changing it.

import { logOnce } from '@flighthq/log/contract';
import type { LogDataOrProvider, LogState } from '@flighthq/log/contract';

import type { FlowGuardStateRef } from './flow.ts';
import type { FlowGuardKind } from './types.ts';

type FlowGuardLogLevel = 2;

type FlowGuardLogData = FlowGuardLogRecord;

interface FlowGuardLogRecord {
  kind: string;
}

/**
 * Creates the caller-owned state that replaces the source module's flow-guard slots.
 */
export function createFlowGuardState(): FlowGuardStateRef {
  return { enabled: false, transitionDepth: 0, context: null };
}

export function disableFlowGuards(state: FlowGuardStateRef): void {
  let guardState = state;
  guardState.enabled = false;
  guardState.context = null;
}

/**
 * Install the opt-in guards with the approved enable-time context: a caller-owned log state and a
 * live clock invoked at operation time.
 */
export function enableFlowGuards(state: FlowGuardStateRef, logState: LogState, clock: () => number): void {
  let guardState = state;
  guardState.enabled = true;
  guardState.context = { logState, clock };
}

/**
 * The canonical TS string for a guard kind (D9e).
 */
export function getFlowGuardKindString(value: FlowGuardKind): string {
  switch (value) {
    case 'duplicate-state-push':
      return 'duplicate-state-push';
    case 'transition-during-transition':
      return 'transition-during-transition';
  }
}

function getFlowGuardLogKind(value: Readonly<FlowGuardLogData>): string {
  return value.kind;
}

function normalizeFlowGuardLogLevel(value: FlowGuardLogLevel): FlowGuardLogLevel {
  return value;
}

/**
 * Parses a guard kind string back to the enum (D9e); None for unknown names.
 */
export function parseFlowGuardKind(value: string): FlowGuardKind | null {
  switch (value) {
    case 'duplicate-state-push':
      return 'duplicate-state-push';
    case 'transition-during-transition':
      return 'transition-during-transition';
    default:
      return null;
  }
}

/**
 * Reports a flow guard violation when enabled, with the exact TS key/channel/payload. The clock is
 * invoked at call time; no hidden state or frozen timestamp is involved.
 */
export function reportFlowGuard(state: Readonly<FlowGuardStateRef>, kind: FlowGuardKind): void {
  let maybeContext;
  let enabled;
  {
    const guardState = state;
    [maybeContext, enabled] = [guardState.context, guardState.enabled];
  }
  if (!enabled) {
    return;
  }
  if (maybeContext === null) {
    return;
  }
  const activeContext = maybeContext!;
  const kindString = getFlowGuardKindString(kind);
  const data = { kind: kindString };
  const dataKind = getFlowGuardLogKind(data);
  const key = `flow:${dataKind}`;
  const logData: LogDataOrProvider = data;
  const level = normalizeFlowGuardLogLevel(2);
  logOnce(activeContext.logState, activeContext.clock(), key, level, logData, 'flow');
}
