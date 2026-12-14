import {
  createAudioEmitter,
  createAudioListener,
  initializeAudioEmitter,
  initializeAudioListener,
} from './audioSpatial.ts';
import { AudioDistanceModel } from './types.ts';

describe('createAudioEmitter', () => {
  it('is an omnidirectional inverse-distance emitter at the origin', () => {
    const emitter = createAudioEmitter();
    expect(emitter.distanceModel).toBe(AudioDistanceModel.Inverse);
    expect(emitter.referenceDistance).toBe(1);
    expect(emitter.maxDistance).toBe(10_000);
    expect(emitter.rolloff).toBe(1);
    expect([emitter.coneInnerAngle, emitter.coneOuterAngle, emitter.coneOuterGain]).toEqual([360, 360, 0]);
    expect([emitter.directionX, emitter.directionY, emitter.directionZ]).toEqual([0, 0, 0]);
    expect([emitter.x, emitter.y, emitter.z]).toEqual([0, 0, 0]);
  });
});

describe('createAudioListener', () => {
  it('faces -z with +y up at the origin', () => {
    const listener = createAudioListener();
    expect([listener.forwardX, listener.forwardY, listener.forwardZ]).toEqual([0, 0, -1]);
    expect([listener.upX, listener.upY, listener.upZ]).toEqual([0, 1, 0]);
    expect([listener.x, listener.y, listener.z]).toEqual([0, 0, 0]);
  });
});

describe('initializeAudioEmitter', () => {
  it('restores the defaults', () => {
    const emitter = createAudioEmitter();
    emitter.rolloff = 4;
    emitter.distanceModel = AudioDistanceModel.Linear;
    initializeAudioEmitter(emitter);
    expect(emitter.rolloff).toBe(1);
    expect(emitter.distanceModel).toBe(AudioDistanceModel.Inverse);
  });
});

describe('initializeAudioListener', () => {
  it('restores the defaults', () => {
    const listener = createAudioListener();
    listener.forwardZ = 1;
    listener.x = 3;
    initializeAudioListener(listener);
    expect(listener.forwardZ).toBe(-1);
    expect(listener.x).toBe(0);
  });
});
