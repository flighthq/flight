import { allocateEntity } from '@flighthq/entity/contract';

import type { AudioEmitter, AudioListener } from './types.ts';
import { AudioDistanceModel } from './types.ts';

export function createAudioEmitter(): AudioEmitter {
  const out = allocateEntity<AudioEmitter>();
  initializeAudioEmitter(out);
  return out;
}

export function createAudioListener(): AudioListener {
  const out = allocateEntity<AudioListener>();
  initializeAudioListener(out);
  return out;
}

/** An omnidirectional emitter at the origin under the inverse law with a reference distance of 1. */
export function initializeAudioEmitter(out: AudioEmitter): void {
  out.coneInnerAngle = 360;
  out.coneOuterAngle = 360;
  out.coneOuterGain = 0;
  out.directionX = 0;
  out.directionY = 0;
  out.directionZ = 0;
  out.distanceModel = AudioDistanceModel.Inverse;
  out.maxDistance = 10_000;
  out.referenceDistance = 1;
  out.rolloff = 1;
  out.x = 0;
  out.y = 0;
  out.z = 0;
}

/** A listener at the origin facing -z with +y up. */
export function initializeAudioListener(out: AudioListener): void {
  out.forwardX = 0;
  out.forwardY = 0;
  out.forwardZ = -1;
  out.upX = 0;
  out.upY = 1;
  out.upZ = 0;
  out.x = 0;
  out.y = 0;
  out.z = 0;
}
