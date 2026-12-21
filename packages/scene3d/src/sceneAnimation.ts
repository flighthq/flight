import { sampleAnimationTrack } from '@flighthq/animation/contract';
import type { AnimationClip } from '@flighthq/animation/contract';
import { setQuaternion, setVector3 } from '@flighthq/geometry/contract';
import type { Mesh } from '@flighthq/meshgeometry/contract';
import { invalidateNodeLocalTransform } from '@flighthq/node/contract';

import type { Scene3DAnimationTarget } from './types/Scene3DAnimationTarget.ts';

// Samples every channel of `clip` at `time` and applies it to its target's sink — the 3D binding layer
// over the target-free @flighthq/animation core (the core samples values; this maps a channel's opaque
// `targetRef`, a Scene3DAnimationTarget `{ node, path }`, onto the sink). TRS paths drive the node's
// transform: Translation/Scale consume a Vector3 (3 components), Rotation a unit quaternion (4). The
// Weights path drives the target Mesh's morph-target weight array (Mesh.morph.weights): the channel is
// sampled straight into that array (its width = the mesh's target count), and updateMeshMorph then
// blends the geometry from it. A Weights channel whose target node carries no morph is skipped.
// Channels whose targetRef is not a Scene3DAnimationTarget are skipped. This is the deformer split — one
// clip/animator/clock, only the sink differs (transform for TRS, weight array for morph).
export function applyAnimationClipToScene3D(clip: Readonly<AnimationClip>, time: number): void {
  const channels = clip.channels;
  for (let i = 0; i < channels.length; i++) {
    const channel = channels[i];
    const target = channel.targetRef as Scene3DAnimationTarget | null;
    if (target === null || typeof target !== 'object' || target.node === undefined) continue;
    if (target.path === 'Weights') {
      const morph = (target.node as Mesh).morph;
      if (morph == null) continue;
      // Samples are f64; the live weight array keeps its values outside the track's components and
      // narrows each sampled weight once on the way back.
      const weights = morph.weights;
      if (_weightScratch.length < weights.length) _weightScratch = new Float64Array(weights.length);
      const sampled = _weightScratch.subarray(0, weights.length);
      sampled.set(weights);
      sampleAnimationTrack(sampled, channel.track, time);
      weights.set(sampled);
      continue;
    }
    sampleAnimationTrack(_scratch, channel.track, time);
    const node = target.node;
    if (target.path === 'Translation') {
      setVector3(node.position, _scratch[0], _scratch[1], _scratch[2]);
    } else if (target.path === 'Scale') {
      setVector3(node.scale, _scratch[0], _scratch[1], _scratch[2]);
    } else {
      setQuaternion(node.rotation, _scratch[0], _scratch[1], _scratch[2], _scratch[3]);
    }
    invalidateNodeLocalTransform(node);
  }
}

const _scratch = new Float64Array(4);
let _weightScratch = new Float64Array(0);
