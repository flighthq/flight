import type { LogState } from '@flighthq/log/contract';
import { LogLevel, logOnce } from '@flighthq/log/contract';
import { getGlRenderStateRuntime } from '@flighthq/render-gl/contract';
import type { GlRenderState } from '@flighthq/render-gl/contract';

/** Whether the custom-shaded batch guard is installed on `state` (enableGlCustomShaderBatchGuards). */
export function areGlCustomShaderBatchGuardsEnabled(state: GlRenderState): boolean {
  return getGlRenderStateRuntime(state).registries.customBatchShaderGuard != null;
}

/**
 * Installs the shakeable guard for custom-shaded QuadBatch and TriangleBatch draws on `state`: when a
 * batch's CustomShaderMaterial draws nothing, it warns once per shader key and reason, naming the fix
 * (explainGlCustomShaderBatch returns the same reason as data). The draw path reaches it only through a
 * nullable registry slot, so a bundle without the guard carries no message. Idempotent.
 */
export function enableGlCustomShaderBatchGuards(state: GlRenderState, logState: LogState | null): void {
  getGlRenderStateRuntime(state).registries.customBatchShaderGuard = (shaderKey, status): void => {
    if (logState === null) return;
    logOnce(
      logState,
      0,
      `scene2d-gl:custom-shader-batch:${shaderKey}:${status}`,
      LogLevel.Warn,
      {
        message: `CustomShaderMaterial batch with shader key "${shaderKey}" drew nothing: ${describeStatus(status)}`,
      },
      'scene2d-gl',
    );
  };
}

function describeStatus(status: string): string {
  switch (status) {
    case 'empty-key':
      return 'the material has no shaderKey.';
    case 'missing-source':
      return 'no batch source is registered for the key on this state; call registerGlCustomBatchShader.';
    case 'compile-failed':
      return 'the composed batch program did not compile or link; check the hook source.';
    case 'too-many-attributes':
      return 'the batch carries more than 13 attribute streams.';
    case 'invalid-attribute':
      return 'an attribute stream has a name that is not a GLSL identifier, components outside 1-4, or too few values.';
    case 'too-many-textures':
      return 'the material names more than 8 textures.';
    default:
      return 'a material texture name is not a GLSL identifier.';
  }
}
