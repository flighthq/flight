import type { LogState } from '@flighthq/log/contract';
import { LogLevel, logOnce } from '@flighthq/log/contract';
import { getWgpuRenderStateRuntime } from '@flighthq/render-wgpu/contract';
import type { WgpuRenderState } from '@flighthq/render-wgpu/contract';

/** Whether the custom-shaded batch guard is installed on `state` (enableWgpuCustomShaderBatchGuards). */
export function areWgpuCustomShaderBatchGuardsEnabled(state: WgpuRenderState): boolean {
  return getWgpuRenderStateRuntime(state).registries.customBatchShaderGuard != null;
}

/**
 * Installs the shakeable guard for custom-shaded QuadBatch and TriangleBatch draws on `state`: when a
 * batch's CustomShaderMaterial draws nothing, it warns once per shader key and reason, naming the fix
 * (explainWgpuCustomShaderBatch returns the same reason as data). The draw path reaches it only through a
 * nullable registry slot, so a bundle without the guard carries no message. Idempotent.
 */
export function enableWgpuCustomShaderBatchGuards(state: WgpuRenderState, logState: LogState | null): void {
  getWgpuRenderStateRuntime(state).registries.customBatchShaderGuard = (shaderKey, status): void => {
    if (logState === null) return;
    logOnce(
      logState,
      0,
      `scene2d-wgpu:custom-shader-batch:${shaderKey}:${status}`,
      LogLevel.Warn,
      { message: `CustomShaderMaterial batch with shader key "${shaderKey}" drew nothing: ${describeStatus(status)}` },
      'scene2d-wgpu',
    );
  };
}

function describeStatus(status: string): string {
  switch (status) {
    case 'empty-key':
      return 'the material has no shaderKey.';
    case 'missing-source':
      return 'no batch source is registered for the key on this state; call registerWgpuCustomBatchShader.';
    case 'too-many-attributes':
      return 'the batch carries more than 5 attribute streams.';
    case 'invalid-attribute':
      return 'an attribute stream has a name that is not a WGSL identifier, components outside 1-4, or too few values.';
    case 'invalid-uniform':
      return 'a material uniform has more than four values or a name that is not a WGSL identifier.';
    case 'too-many-textures':
      return 'the material names more than 2 textures.';
    default:
      return 'a material texture name is not a WGSL identifier.';
  }
}
