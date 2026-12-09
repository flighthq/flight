import type { Material } from '@flighthq/materials/contract';
import { StandardMaterialKind } from '@flighthq/materials/contract';
import { enableRenderRegistriesGuards, explainRenderRegistriesMisses } from '@flighthq/render/contract';
import { RenderRegistryTable } from '@flighthq/render/contract';

import type { GlMeshMaterialRenderer, GlQuadMaterialRenderer, GlRenderState } from './contract.render-gl-types.ts';
import {
  getGlQuadMaterialRenderer,
  registerGlQuadMaterialRenderer,
  resolveGlQuadMaterialRenderer,
} from './glQuadMaterialRegistry.ts';
import { getGlRenderStateRuntime } from './glRenderState.ts';
import { createGlState } from './glTestHelper.ts';

const TestKind = 'TestMaterial';
const testRenderer: GlQuadMaterialRenderer = { instanceFloatCount: 0, bind() {} };

function addMeshRenderer(state: GlRenderState, kind: string): void {
  const meshRenderer: GlMeshMaterialRenderer = { bind() {}, draw() {} };
  const runtime = getGlRenderStateRuntime(state);
  runtime.registries.materialRenderers = new Map([...runtime.registries.materialRenderers, [kind, meshRenderer]]);
}

function makeMaterial(kind: string): Material {
  return { kind } as Material;
}

describe('getGlQuadMaterialRenderer', () => {
  it('returns null when nothing is registered for the kind', () => {
    const { state } = createGlState();
    expect(getGlQuadMaterialRenderer(state, TestKind)).toBeNull();
  });

  it('returns null for a mesh-material renderer registered under the kind', () => {
    const { state } = createGlState();
    addMeshRenderer(state, TestKind);
    expect(getGlQuadMaterialRenderer(state, TestKind)).toBeNull();
  });
});

describe('registerGlQuadMaterialRenderer', () => {
  it('registers a renderer retrievable by kind', () => {
    const { state } = createGlState();
    const before = getGlRenderStateRuntime(state).registries.materialRenderers;
    registerGlQuadMaterialRenderer(state, TestKind, testRenderer);
    expect(getGlQuadMaterialRenderer(state, TestKind)).toBe(testRenderer);
    expect(getGlRenderStateRuntime(state).registries.materialRenderers).not.toBe(before);
    expect(before.size).toBe(0);
  });

  it('is last-write-wins without mutating the earlier snapshot', () => {
    const { state } = createGlState();
    const replacement: GlQuadMaterialRenderer = { instanceFloatCount: 0, bind() {} };
    registerGlQuadMaterialRenderer(state, TestKind, testRenderer);
    const before = getGlRenderStateRuntime(state).registries.materialRenderers;

    registerGlQuadMaterialRenderer(state, TestKind, replacement);

    expect(getGlQuadMaterialRenderer(state, TestKind)).toBe(replacement);
    expect(before.get(TestKind)).toEqual(testRenderer);
  });
});

describe('resolveGlQuadMaterialRenderer', () => {
  it('returns null when nothing is registered — no built-in fallback', () => {
    const { state } = createGlState();
    expect(resolveGlQuadMaterialRenderer(state, null)).toBeNull();
    expect(resolveGlQuadMaterialRenderer(state, makeMaterial(TestKind))).toBeNull();
  });

  it('returns the registered renderer for a material kind', () => {
    const { state } = createGlState();
    registerGlQuadMaterialRenderer(state, TestKind, testRenderer);
    expect(resolveGlQuadMaterialRenderer(state, makeMaterial(TestKind))).toBe(testRenderer);
  });

  it('falls back to the renderer registered for StandardMaterialKind', () => {
    const { state } = createGlState();
    registerGlQuadMaterialRenderer(state, StandardMaterialKind, testRenderer);
    expect(resolveGlQuadMaterialRenderer(state, makeMaterial('Other'))).toBe(testRenderer);
    expect(resolveGlQuadMaterialRenderer(state, null)).toBe(testRenderer);
  });

  it('reports the missing kind, so an unresolved material is not an invisible node with clean logs', () => {
    const { state } = createGlState();
    enableRenderRegistriesGuards(state, null);

    resolveGlQuadMaterialRenderer(state, makeMaterial(TestKind));
    resolveGlQuadMaterialRenderer(state, null);

    expect(explainRenderRegistriesMisses(state)).toEqual({
      misses: [
        { kind: TestKind, registry: RenderRegistryTable.MaterialRenderer },
        { kind: StandardMaterialKind, registry: RenderRegistryTable.MaterialRenderer },
      ],
      status: 'misses-recorded',
    });
  });

  it('resolves a kind registered only to a mesh renderer to null, reported, with no stand-in', () => {
    const { state } = createGlState();
    enableRenderRegistriesGuards(state, null);
    registerGlQuadMaterialRenderer(state, StandardMaterialKind, testRenderer);
    addMeshRenderer(state, TestKind);

    // The kind is registered for the 3D scene (a CustomShaderMaterial), so the standard 2D shading
    // must not stand in for it, and calling the mesh renderer as a quad renderer would throw.
    expect(resolveGlQuadMaterialRenderer(state, makeMaterial(TestKind))).toBeNull();

    expect(explainRenderRegistriesMisses(state).misses).toEqual([
      { kind: TestKind, registry: RenderRegistryTable.MaterialRenderer },
    ]);
  });

  it('reports a kind that StandardMaterialKind silently stood in for', () => {
    const { state } = createGlState();
    enableRenderRegistriesGuards(state, null);
    registerGlQuadMaterialRenderer(state, StandardMaterialKind, testRenderer);

    // Substituting a different shading family draws something, but not what was asked for, so it is
    // reported even though the node is visible.
    expect(resolveGlQuadMaterialRenderer(state, makeMaterial('Other'))).toBe(testRenderer);

    expect(explainRenderRegistriesMisses(state).misses).toEqual([
      { kind: 'Other', registry: RenderRegistryTable.MaterialRenderer },
    ]);
  });

  it('records nothing once the kind resolves', () => {
    const { state } = createGlState();
    enableRenderRegistriesGuards(state, null);
    registerGlQuadMaterialRenderer(state, TestKind, testRenderer);

    resolveGlQuadMaterialRenderer(state, makeMaterial(TestKind));

    expect(explainRenderRegistriesMisses(state)).toEqual({ misses: [], status: 'complete' });
  });
});
