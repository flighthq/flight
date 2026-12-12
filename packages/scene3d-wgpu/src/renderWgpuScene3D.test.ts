import {
  createCamera3D,
  createOrthographicProjection,
  createPerspectiveProjection,
  setCamera3DViewMatrix4FromLookAt,
} from '@flighthq/camera/contract';
import type { Camera3D } from '@flighthq/camera/contract';
import { createMatrix4, createVector3 } from '@flighthq/geometry/contract';
import { createAmbientLight, createDirectionalLight } from '@flighthq/lighting/contract';
import type { Scene3DLightsLike } from '@flighthq/lighting/contract';
import { createStandardPbrMaterial } from '@flighthq/materials/contract';
import { BlendMode } from '@flighthq/materials/contract';
import {
  CANONICAL_SKINNED_MESH_GEOMETRY_LAYOUT,
  createBoxMeshGeometry,
  createMeshGeometry,
} from '@flighthq/meshgeometry/contract';
import { addNodeChild, invalidateNodeLocalTransform } from '@flighthq/node/contract';
import { createParticleEmitter3D, reserveParticleEmitter3D } from '@flighthq/particleemitter/contract';
import type { ParticleEmitter3D } from '@flighthq/particleemitter/contract';
import {
  WgpuBufferUsage,
  createWgpuOffscreenRenderState,
  getWgpuRenderStateRuntime,
} from '@flighthq/render-wgpu/contract';
import type { WgpuBufferDescriptor } from '@flighthq/render-wgpu/contract';
import {
  createInstancedMesh,
  createMesh,
  createNode3D,
  Node3DKind,
  setInstancedMeshInstanceColor,
  setInstancedMeshInstanceCount,
  setInstancedMeshInstanceMatrix,
} from '@flighthq/scene3d/contract';
import type { Skeleton3D } from '@flighthq/scene3d/contract';

import { registerWgpuStandardPbrMaterial } from './registerWgpuStandardPbrMaterial.ts';
import { renderWgpuScene3D, isWgpuMeshGpuSkinned } from './renderWgpuScene3D.ts';
import { registerWgpuParticleEmitter3DPass } from './wgpuParticleEmitter3D.ts';
import { getWgpuScene3DRuntime } from './wgpuScene3DRuntime.ts';
import { blendPipelineSuffix, makeWgpuScene3DState } from './wgpuScene3DTestHelper.ts';
import { registerWgpuGpuSkinning } from './wgpuSkinPalette.ts';

function makeCamera(): Camera3D {
  const camera = createCamera3D({
    far: 100,
    near: 0.1,
    projection: createPerspectiveProjection({ aspect: 1, fovY: Math.PI / 3 }),
  });
  setCamera3DViewMatrix4FromLookAt(camera, { x: 0, y: 0, z: 5 }, { x: 0, y: 0, z: 0 }, { x: 0, y: 1, z: 0 });
  return camera;
}

function instanceTranslation(x: number) {
  const matrix = createMatrix4();
  matrix.m[12] = x;
  return matrix;
}

const LIGHTS: Scene3DLightsLike = {
  ambient: createAmbientLight({ color: 0xffffffff, intensity: 0.2 }),
  directional: createDirectionalLight({ color: 0xffffffff, direction: createVector3(0, -1, -1), intensity: 1 }),
};

describe('isWgpuMeshGpuSkinned', () => {
  it('selects GPU skinning only for a skin plus joints0 and weights0 geometry', () => {
    const { pass, state } = makeWgpuScene3DState();
    registerWgpuGpuSkinning(state);
    const rigid = createMesh(createBoxMeshGeometry(), [createStandardPbrMaterial()]);
    expect(isWgpuMeshGpuSkinned(state, rigid)).toBe(false);

    const skinned = createMesh(
      createMeshGeometry({
        indices: new Uint16Array([0, 0, 0]),
        layout: CANONICAL_SKINNED_MESH_GEOMETRY_LAYOUT,
        vertices: new Float32Array(20),
      }),
      [createStandardPbrMaterial()],
    );
    skinned.skin = { skeleton: { jointMatrices: new Float32Array(16) } as Skeleton3D };
    expect(isWgpuMeshGpuSkinned(state, skinned)).toBe(true);
  });
});

describe('renderWgpuScene3D', () => {
  it('uploads one shared geometry once across a primary and derived state on the same device', () => {
    const { fake, pass, state } = makeWgpuScene3DState();
    registerWgpuStandardPbrMaterial(state);
    const derived = createWgpuOffscreenRenderState(state.deviceState, {
      ...getWgpuRenderStateRuntime(state).registries,
      format: state.format,
    });
    const stateRuntime = getWgpuRenderStateRuntime(state);
    const derivedRuntime = getWgpuRenderStateRuntime(derived);
    derivedRuntime.commandEncoder = stateRuntime.commandEncoder;
    derivedRuntime.renderPass = stateRuntime.renderPass;
    derivedRuntime.renderTargetViewport = stateRuntime.renderTargetViewport;
    const derivedPass = { ...pass, state: derived } as typeof pass;

    const geometry = createBoxMeshGeometry();
    const scene = createNode3D(Node3DKind);
    addNodeChild(scene, createMesh(geometry, [createStandardPbrMaterial()]));
    const meshBuffersBefore = countMeshBuffers(fake.calls);

    renderWgpuScene3D(pass, scene, makeCamera(), LIGHTS);
    renderWgpuScene3D(derivedPass, scene, makeCamera(), LIGHTS);

    // 2 geometry buffers (vertex + index, shared across states) + 2 per-state instance buffers.
    expect(countMeshBuffers(fake.calls)).toBe(meshBuffersBefore + 4);
  });

  it('draws each visible mesh subset with its registered material renderer', () => {
    const { fake, pass, state } = makeWgpuScene3DState();
    registerWgpuStandardPbrMaterial(state);

    const scene = createNode3D(Node3DKind);
    const mesh = createMesh(createBoxMeshGeometry(), [createStandardPbrMaterial()]);
    addNodeChild(scene, mesh);

    renderWgpuScene3D(pass, scene, makeCamera(), LIGHTS);

    expect(fake.calls.some((c) => c.name === 'setPipeline')).toBe(true);
    expect(fake.calls.some((c) => c.name === 'drawIndexed')).toBe(true);
  });

  it('skips a subset whose material has no registered renderer (no fallback)', () => {
    const { fake, pass, state } = makeWgpuScene3DState();
    // No registerWgpuStandardPbrMaterial: nothing resolves.
    const scene = createNode3D(Node3DKind);
    const mesh = createMesh(createBoxMeshGeometry(), [createStandardPbrMaterial()]);
    addNodeChild(scene, mesh);

    renderWgpuScene3D(pass, scene, makeCamera(), LIGHTS);
    expect(fake.calls.some((c) => c.name === 'drawIndexed')).toBe(false);
  });

  it('binds once for a run of subsets sharing a material', () => {
    const { fake, pass, state } = makeWgpuScene3DState();
    registerWgpuStandardPbrMaterial(state);

    const scene = createNode3D(Node3DKind);
    const material = createStandardPbrMaterial();
    const meshA = createMesh(createBoxMeshGeometry(), [material]);
    const meshB = createMesh(createBoxMeshGeometry(), [material]);
    addNodeChild(scene, meshA);
    addNodeChild(scene, meshB);

    renderWgpuScene3D(pass, scene, makeCamera(), LIGHTS);

    // Same material across both meshes: pipeline bound once, drawn twice.
    expect(fake.calls.filter((c) => c.name === 'setPipeline').length).toBe(1);
    expect(fake.calls.filter((c) => c.name === 'drawIndexed').length).toBe(2);
  });

  it('does not draw a disabled mesh', () => {
    const { fake, pass, state } = makeWgpuScene3DState();
    registerWgpuStandardPbrMaterial(state);

    const scene = createNode3D(Node3DKind);
    const mesh = createMesh(createBoxMeshGeometry(), [createStandardPbrMaterial()]);
    mesh.enabled = false;
    addNodeChild(scene, mesh);

    renderWgpuScene3D(pass, scene, makeCamera(), LIGHTS);
    expect(fake.calls.some((c) => c.name === 'drawIndexed')).toBe(false);
  });

  it('partitions opaque and blended subsets into distinct pipeline runs', () => {
    const { pass, state } = makeWgpuScene3DState();
    registerWgpuStandardPbrMaterial(state);
    const scene = createNode3D(Node3DKind);
    const blendedMaterial = createStandardPbrMaterial();
    blendedMaterial.alphaMode = 'blend';
    const blended = createMesh(createBoxMeshGeometry(), [blendedMaterial]);
    const opaque = createMesh(createBoxMeshGeometry(), [createStandardPbrMaterial()]);
    addNodeChild(scene, blended);
    addNodeChild(scene, opaque);

    renderWgpuScene3D(pass, scene, makeCamera(), LIGHTS);

    const runtime = getWgpuScene3DRuntime(state);
    expect(runtime.opaqueDrawList.map((entry) => entry.mesh)).toEqual([opaque]);
    expect(runtime.blendedDrawList.map((entry) => entry.mesh)).toEqual([blended]);
    expect(Array.from(runtime.pipelineCache.keys()).some((key) => key.endsWith('|opaque|rigid|direct'))).toBe(true);
    expect(Array.from(runtime.pipelineCache.keys()).some((key) => key.endsWith(blendPipelineSuffix('Normal')))).toBe(
      true,
    );
  });

  it('selects a pipeline variant keyed by the surface material blendMode', () => {
    const { pass, state } = makeWgpuScene3DState();
    registerWgpuStandardPbrMaterial(state);
    const scene = createNode3D(Node3DKind);
    const material = createStandardPbrMaterial({ alphaMode: 'blend', blendMode: BlendMode.Add });
    addNodeChild(scene, createMesh(createBoxMeshGeometry(), [material]));

    renderWgpuScene3D(pass, scene, makeCamera(), LIGHTS);

    expect(
      Array.from(getWgpuScene3DRuntime(state).pipelineCache.keys()).some((key) =>
        key.endsWith(blendPipelineSuffix('Add')),
      ),
    ).toBe(true);
  });

  // Pipeline identity is the blend mode alone. It used to carry an alpha-convention segment too, which
  // is gone with the fork: one premultiplied blend state per mode, so the same mode is the same pipeline.
  it('keys a blended pipeline variant by blend mode alone', () => {
    const { pass, state } = makeWgpuScene3DState();
    registerWgpuStandardPbrMaterial(state);
    const scene = createNode3D(Node3DKind);
    const material = createStandardPbrMaterial({ alphaMode: 'blend' });
    addNodeChild(scene, createMesh(createBoxMeshGeometry(), [material]));

    renderWgpuScene3D(pass, scene, makeCamera(), LIGHTS);

    const keys = Array.from(getWgpuScene3DRuntime(state).pipelineCache.keys());
    expect(keys.some((key) => key.endsWith(blendPipelineSuffix('Normal')))).toBe(true);
    expect(keys.some((key) => key.includes('straight') || key.includes('premultiplied'))).toBe(false);
  });

  it('routes resolved node alpha through the blended pass and draw proxy', () => {
    const { pass, state } = makeWgpuScene3DState();
    registerWgpuStandardPbrMaterial(state);
    const scene = createNode3D(Node3DKind);
    const mesh = createMesh(createBoxMeshGeometry(), [createStandardPbrMaterial()]);
    mesh.alpha = 0.5;
    addNodeChild(scene, mesh);

    renderWgpuScene3D(pass, scene, makeCamera(), LIGHTS);

    const runtime = getWgpuScene3DRuntime(state);
    expect(runtime.opaqueDrawList).toHaveLength(0);
    expect(runtime.blendedDrawList[0]!.alpha).toBeCloseTo(0.5);
    expect(Array.from(runtime.pipelineCache.keys()).some((key) => key.endsWith(blendPipelineSuffix('Normal')))).toBe(
      true,
    );
  });

  it('sorts blended subsets back-to-front by projected depth', () => {
    const { pass, state } = makeWgpuScene3DState();
    registerWgpuStandardPbrMaterial(state);
    const scene = createNode3D(Node3DKind);
    const material = createStandardPbrMaterial();
    material.alphaMode = 'blend';
    const far = createMesh(createBoxMeshGeometry(), [material]);
    const near = createMesh(createBoxMeshGeometry(), [material]);
    far.position.z = -3;
    near.position.z = -1;
    invalidateNodeLocalTransform(far);
    invalidateNodeLocalTransform(near);
    addNodeChild(scene, near);
    addNodeChild(scene, far);

    renderWgpuScene3D(pass, scene, makeCamera(), LIGHTS);

    expect(getWgpuScene3DRuntime(state).blendedDrawList.map((entry) => entry.mesh)).toEqual([far, near]);
  });

  it('sorts blended subsets back-to-front with an orthographic camera', () => {
    const { pass, state } = makeWgpuScene3DState();
    registerWgpuStandardPbrMaterial(state);
    const scene = createNode3D(Node3DKind);
    const material = createStandardPbrMaterial();
    material.alphaMode = 'blend';
    const far = createMesh(createBoxMeshGeometry(), [material]);
    const near = createMesh(createBoxMeshGeometry(), [material]);
    far.position.z = -3;
    near.position.z = -1;
    invalidateNodeLocalTransform(far);
    invalidateNodeLocalTransform(near);
    addNodeChild(scene, near);
    addNodeChild(scene, far);
    const camera = createCamera3D({
      far: 100,
      near: 0.1,
      projection: createOrthographicProjection({ halfHeight: 1, halfWidth: 1 }),
    });
    setCamera3DViewMatrix4FromLookAt(camera, { x: 0, y: 0, z: 5 }, { x: 0, y: 0, z: 0 }, { x: 0, y: 1, z: 0 });
    renderWgpuScene3D(pass, scene, camera, LIGHTS);
    expect(getWgpuScene3DRuntime(state).blendedDrawList.map((entry) => entry.mesh)).toEqual([far, near]);
  });

  it('reuses opaque and blended draw records across frames', () => {
    const { pass, state } = makeWgpuScene3DState();
    registerWgpuStandardPbrMaterial(state);
    const scene = createNode3D(Node3DKind);
    const opaque = createMesh(createBoxMeshGeometry(), [createStandardPbrMaterial()]);
    const material = createStandardPbrMaterial();
    material.alphaMode = 'blend';
    const blended = createMesh(createBoxMeshGeometry(), [material]);
    addNodeChild(scene, opaque);
    addNodeChild(scene, blended);
    const camera = makeCamera();

    renderWgpuScene3D(pass, scene, camera, LIGHTS);
    const runtime = getWgpuScene3DRuntime(state);
    const opaqueEntry = runtime.opaqueDrawList[0];
    const blendedEntry = runtime.blendedDrawList[0];
    renderWgpuScene3D(pass, scene, camera, LIGHTS);

    expect(runtime.opaqueDrawList[0]).toBe(opaqueEntry);
    expect(runtime.blendedDrawList[0]).toBe(blendedEntry);
    expect(runtime.opaquePool).toHaveLength(0);
    expect(runtime.blendedPool).toHaveLength(0);
  });

  it('draws a ParticleEmitter3D node in the scene via the single renderWgpuScene3D call', () => {
    const { fake, pass, state } = makeWgpuScene3DState();
    registerWgpuParticleEmitter3DPass(state);
    const scene = createNode3D(Node3DKind);
    addNodeChild(scene, makeParticleEmitter2D(3));
    renderWgpuScene3D(pass, scene, makeCamera(), LIGHTS);
    const draw = fake.calls.find((c) => c.name === 'drawIndexed');
    expect(draw).toBeDefined();
    expect(draw!.args[0]).toBe(6);
    expect(draw!.args[1]).toBe(3);
  });

  // Every instanced draw records into the one render pass that is submitted at end of frame, so all of
  // their writeBuffer uploads land before any draw reads. Sharing one instance buffer across them leaves
  // every batch rendering the last batch's matrices — each collapsing onto another's placement.
  // The instance record is matrix-then-linear-RGBA. A batch with per-instance colours must upload them
  // in the tail of each record, and one WITHOUT must upload opaque white there — the shader multiplies
  // unconditionally, so a zeroed tail would render every uncoloured batch black.
  it('packs each instance colour into the tail of its instance record', () => {
    const { fake, pass, state } = makeWgpuScene3DState();
    registerWgpuStandardPbrMaterial(state);
    const scene = createNode3D(Node3DKind);
    const mesh = createInstancedMesh(createBoxMeshGeometry(), [createStandardPbrMaterial()], 8);
    setInstancedMeshInstanceCount(mesh, 2);
    setInstancedMeshInstanceMatrix(mesh, 0, instanceTranslation(0));
    setInstancedMeshInstanceMatrix(mesh, 1, instanceTranslation(1));
    setInstancedMeshInstanceColor(mesh, 0, 0xff0000ff);
    addNodeChild(scene, mesh);

    renderWgpuScene3D(pass, scene, makeCamera(), LIGHTS);

    // Select the instance upload by its exact byte size: two 80-byte records. Picking "the largest
    // write" would just as happily return the frame uniform buffer.
    const instanceWrite = fake.calls.find((call) => call.name === 'writeBuffer' && call.args[4] === 2 * 80);
    expect(instanceWrite).toBeDefined();
    const record = new Float32Array(instanceWrite!.args[2] as ArrayBuffer);
    // Instance 0 is red: linear red is (1, 0, 0, 1) since 0xff and 0x00 are colour-space fixed points.
    expect([...record!.slice(16, 20)]).toEqual([1, 0, 0, 1]);
    // Instance 1 carries no colour of its own, so it defaults to opaque white.
    expect([...record!.slice(36, 40)]).toEqual([1, 1, 1, 1]);
  });

  it('gives each instanced mesh in a frame its own instance buffer', () => {
    const { fake, pass, state } = makeWgpuScene3DState();
    registerWgpuStandardPbrMaterial(state);
    const scene = createNode3D(Node3DKind);
    for (const x of [0, 0.5]) {
      const mesh = createInstancedMesh(createBoxMeshGeometry(), [createStandardPbrMaterial()], 8);
      setInstancedMeshInstanceCount(mesh, 1);
      setInstancedMeshInstanceMatrix(mesh, 0, instanceTranslation(x));
      addNodeChild(scene, mesh);
    }

    renderWgpuScene3D(pass, scene, makeCamera(), LIGHTS);

    const bound = fake.calls
      .filter((call) => call.name === 'setVertexBuffer' && call.args[0] === 1)
      .map((call) => call.args[1]);
    expect(bound).toHaveLength(2);
    expect(new Set(bound).size).toBe(2);
  });
});

function makeParticleEmitter2D(count: number): ParticleEmitter3D {
  const emitter = createParticleEmitter3D();
  reserveParticleEmitter3D(emitter, count);
  const data = emitter.data;
  data.particleCount = count;
  for (let i = 0; i < count; i++) {
    const tt = i * 4;
    data.transforms[tt] = i;
    data.transforms[tt + 1] = i;
    data.transforms[tt + 2] = 0;
    data.transforms[tt + 3] = 1;
    data.positionsZ[i] = 0;
    data.alphas[i] = 1;
    const ct = i * 3;
    data.colors[ct] = 1;
    data.colors[ct + 1] = 1;
    data.colors[ct + 2] = 1;
    data.ids[i] = 0;
  }
  return emitter;
}

function countMeshBuffers(calls: readonly { name: string; args: readonly unknown[] }[]): number {
  return calls.filter((call) => {
    if (call.name !== 'createBuffer') return false;
    const usage = (call.args[0] as WgpuBufferDescriptor).usage;
    return (usage & (WgpuBufferUsage.VERTEX | WgpuBufferUsage.INDEX)) !== 0;
  }).length;
}
