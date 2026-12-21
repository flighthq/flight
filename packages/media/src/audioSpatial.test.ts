// Generated from crates/flight-media/tests/audio_spatial_test.rs by flight-compiler.
// Rust is authoritative; run `npm run generate` after changing it.

import { describe, expect, it } from 'vitest';

import {
  AudioDistanceModel,
  createAudioEmitter,
  createAudioListener,
  initializeAudioEmitter,
  initializeAudioListener,
} from './contract.ts';

describe('createAudioEmitter', () => {
  it('is an omnidirectional inverse distance emitter at the origin', () => {
    let emitter = createAudioEmitter();
    expect(emitter.distanceModel).toEqual(AudioDistanceModel.Inverse);
    expect(emitter.referenceDistance).toEqual(1);
    expect(emitter.maxDistance).toEqual(10_000);
    expect(emitter.rolloff).toEqual(1);
    expect(emitter.coneInnerAngle).toEqual(360);
    expect(emitter.coneOuterAngle).toEqual(360);
    expect(emitter.coneOuterGain).toEqual(0);
    expect([emitter.directionX, emitter.directionY, emitter.directionZ]).toEqual([0, 0, 0]);
    expect([emitter.x, emitter.y, emitter.z]).toEqual([0, 0, 0]);
  });
});

describe('createAudioListener', () => {
  it('faces negative z with positive y up at the origin', () => {
    let listener = createAudioListener();
    expect([listener.forwardX, listener.forwardY, listener.forwardZ]).toEqual([0, 0, -1]);
    expect([listener.upX, listener.upY, listener.upZ]).toEqual([0, 1, 0]);
    expect([listener.x, listener.y, listener.z]).toEqual([0, 0, 0]);
  });
});

describe('initializeAudioEmitter', () => {
  it('restores the defaults', () => {
    let emitter = createAudioEmitter();
    emitter.rolloff = 4;
    emitter.distanceModel = AudioDistanceModel.Linear;
    initializeAudioEmitter(emitter);
    expect(emitter.rolloff).toEqual(1);
    expect(emitter.distanceModel).toEqual(AudioDistanceModel.Inverse);
  });
});

describe('initializeAudioListener', () => {
  it('restores the defaults', () => {
    let listener = createAudioListener();
    listener.forwardZ = 1;
    listener.x = 3;
    initializeAudioListener(listener);
    expect(listener.forwardZ).toEqual(-1);
    expect(listener.x).toEqual(0);
  });
});
