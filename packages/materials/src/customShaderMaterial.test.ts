import type { Material2D, Material3D } from './contract.materials-types.ts';
import { BlendMode, CustomShaderMaterialKind } from './contract.materials-types.ts';
import { createCustomShaderMaterial } from './customShaderMaterial.ts';

describe('createCustomShaderMaterial', () => {
  it('creates a custom shader material with default sentinel values', () => {
    const material = createCustomShaderMaterial();
    expect(material.kind).toBe(CustomShaderMaterialKind);
    expect(material.shaderKey).toBe('');
    expect(material.uniforms).toBeNull();
    expect(material.textures).toBeNull();
  });

  it('carries the shared trailer defaults and widens into 2D and 3D slots', () => {
    const material = createCustomShaderMaterial({
      alphaMode: 'mask',
      alphaCutoff: 0.25,
    });
    expect(material.alphaMode).toBe('mask');
    expect(material.alphaCutoff).toBe(0.25);
    expect(material.blendMode).toBe(BlendMode.Normal);
    expect(material.doubleSided).toBe(false);
    // One type for both dimensions: these assignments are the compile-time proof.
    const flat: Material2D = material;
    const solid: Material3D = material;
    expect(flat).toBe(solid);
  });

  it('applies overrides', () => {
    const uniforms = { u_time: 1.5, u_scale: [2, 3] };
    const material = createCustomShaderMaterial({
      shaderKey: 'myShader',
      uniforms,
    });
    expect(material.shaderKey).toBe('myShader');
    expect(material.uniforms).toBe(uniforms);
  });
});
