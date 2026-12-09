import { EntityRuntimeKey } from '@flighthq/entity/contract';
import {
  addLogSink,
  createLogState,
  createMemoryLogSink,
  getMemoryLogSinkEntries,
  removeLogSink,
} from '@flighthq/log/contract';
import type { LogState } from '@flighthq/log/contract';
import type { LogEntry, MemoryLogSink } from '@flighthq/log/contract';
import type { Material } from '@flighthq/materials/contract';
import { StandardMaterialKind } from '@flighthq/materials/contract';
import { enableRenderRegistriesGuards, explainRenderRegistriesMisses } from '@flighthq/render/contract';
import { RenderRegistryTable } from '@flighthq/render/contract';

import type {
  WgpuDevice,
  WgpuMeshMaterialRenderer,
  WgpuQuadMaterialRenderer,
  WgpuRenderState,
  WgpuShaderModule,
} from './contract.render-wgpu-types.ts';
import {
  getWgpuQuadMaterialRenderer,
  registerWgpuQuadMaterialRenderer,
  resolveWgpuQuadMaterialRenderer,
} from './wgpuQuadMaterialRegistry.ts';
import { createWgpuDeviceState, createWgpuRenderStateRuntime, getWgpuRenderStateRuntime } from './wgpuRenderState.ts';

// Each test logs into a fresh caller-owned state, so logOnce keys never leak between tests.
let logState: LogState;

beforeEach(() => {
  logState = createLogState();
});

const TestKind = 'TestMaterial';
const testRenderer: WgpuQuadMaterialRenderer = {
  instanceFloatCount: 0,
  getShaderModule: () => ({}) as WgpuShaderModule,
};

function makeState(): WgpuRenderState {
  const device = {} as WgpuDevice;
  const state = { device } as WgpuRenderState;
  state[EntityRuntimeKey] = createWgpuRenderStateRuntime(createWgpuDeviceState(device));
  return state;
}

function addMeshRenderer(state: WgpuRenderState, kind: string): void {
  const meshRenderer: WgpuMeshMaterialRenderer = { bind() {}, draw() {} };
  const runtime = getWgpuRenderStateRuntime(state);
  runtime.registries.materialRenderers = new Map([...runtime.registries.materialRenderers, [kind, meshRenderer]]);
}

function makeMaterial(kind: string): Material {
  return { kind } as Material;
}

describe('getWgpuQuadMaterialRenderer', () => {
  it('returns null when nothing is registered for the kind', () => {
    expect(getWgpuQuadMaterialRenderer(makeState(), TestKind)).toBeNull();
  });

  it('returns null for a mesh-material renderer registered under the kind', () => {
    const state = makeState();
    addMeshRenderer(state, TestKind);
    expect(getWgpuQuadMaterialRenderer(state, TestKind)).toBeNull();
  });
});

describe('registerWgpuQuadMaterialRenderer', () => {
  it('registers a renderer retrievable by kind', () => {
    const state = makeState();
    const before = getWgpuRenderStateRuntime(state).registries.materialRenderers;
    registerWgpuQuadMaterialRenderer(state, TestKind, testRenderer);
    expect(getWgpuQuadMaterialRenderer(state, TestKind)).toBe(testRenderer);
    expect(getWgpuRenderStateRuntime(state).registries.materialRenderers).not.toBe(before);
    expect(before.size).toBe(0);
  });

  it('is last-write-wins without mutating the earlier snapshot', () => {
    const state = makeState();
    const replacement: WgpuQuadMaterialRenderer = {
      instanceFloatCount: 0,
      getShaderModule: () => ({}) as WgpuShaderModule,
    };
    registerWgpuQuadMaterialRenderer(state, TestKind, testRenderer);
    const before = getWgpuRenderStateRuntime(state).registries.materialRenderers;

    registerWgpuQuadMaterialRenderer(state, TestKind, replacement);

    expect(getWgpuQuadMaterialRenderer(state, TestKind)).toBe(replacement);
    expect(before.get(TestKind)).toEqual(testRenderer);
  });
});

describe('resolveWgpuQuadMaterialRenderer', () => {
  it('returns null when nothing is registered — no built-in fallback', () => {
    expect(resolveWgpuQuadMaterialRenderer(makeState(), null)).toBeNull();
    expect(resolveWgpuQuadMaterialRenderer(makeState(), makeMaterial(TestKind))).toBeNull();
  });

  it('returns the registered renderer for a material kind', () => {
    const state = makeState();
    registerWgpuQuadMaterialRenderer(state, TestKind, testRenderer);
    expect(resolveWgpuQuadMaterialRenderer(state, makeMaterial(TestKind))).toBe(testRenderer);
  });

  it('falls back to the renderer registered for StandardMaterialKind', () => {
    const state = makeState();
    registerWgpuQuadMaterialRenderer(state, StandardMaterialKind, testRenderer);
    expect(resolveWgpuQuadMaterialRenderer(state, makeMaterial('Other'))).toBe(testRenderer);
    expect(resolveWgpuQuadMaterialRenderer(state, null)).toBe(testRenderer);
  });

  it('resolves a kind registered only to a mesh renderer to null, reported, with no stand-in', () => {
    const state = makeState();
    enableRenderRegistriesGuards(state, null);
    registerWgpuQuadMaterialRenderer(state, StandardMaterialKind, testRenderer);
    addMeshRenderer(state, TestKind);

    // The kind is registered for the 3D scene (a CustomShaderMaterial), so the standard 2D shading
    // must not stand in for it, and calling the mesh renderer's absent getShaderModule would throw.
    expect(resolveWgpuQuadMaterialRenderer(state, makeMaterial(TestKind))).toBeNull();

    expect(explainRenderRegistriesMisses(state).misses).toEqual([
      { kind: TestKind, registry: RenderRegistryTable.MaterialRenderer },
    ]);
  });

  it('reports the missing kind against the wgpu registrar, not the gl one', () => {
    const state = makeState();
    enableRenderRegistriesGuards(state, logState);
    const sink = createMemoryLogSink(4);
    addLogSink(logState, sink.sink);

    try {
      resolveWgpuQuadMaterialRenderer(state, makeMaterial(TestKind));

      expect(explainRenderRegistriesMisses(state).misses).toEqual([
        { kind: TestKind, registry: RenderRegistryTable.MaterialRenderer },
      ]);
      expect(readMemoryLogEntries(sink)[0]?.data).toMatchObject({
        kind: TestKind,
        message:
          'resolveWgpuQuadMaterialRenderer: material kind has no registered renderer, so nodes using it do not draw — call registerWgpuQuadMaterialRenderer(state, kind, renderer), or for a CustomShaderMaterial register wgpuCustomShaderQuadBatchRenderer / wgpuCustomShaderTriangleBatchRenderer for the batch node kind',
        registry: RenderRegistryTable.MaterialRenderer,
      });
    } finally {
      removeLogSink(logState, sink.sink);
    }
  });
});

function readMemoryLogEntries(handle: Readonly<MemoryLogSink>): LogEntry[] {
  const entries: LogEntry[] = [];
  getMemoryLogSinkEntries(entries, handle);
  return entries;
}
