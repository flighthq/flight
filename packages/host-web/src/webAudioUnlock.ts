import { allocateEntity } from '@flighthq/entity/contract';
import type { Entity } from '@flighthq/entity/contract';
import type { AudioDeviceHandle } from '@flighthq/host/contract';
import { getAudioDeviceContext } from '@flighthq/media-web/contract';
import { resumeAudioDevice } from '@flighthq/media/contract';
import type { HostAudioDeviceCapability } from '@flighthq/media/contract';

/**
 * One audio device opened on first use and kept running across the browser's autoplay rule, which
 * starts an AudioContext suspended until a user gesture and may suspend it again (a phone call, a
 * backgrounded tab). Create it with createWebAudioUnlock, get the device with
 * ensureWebAudioUnlockDevice, and attachWebAudioUnlock to a page target to resume it on gestures.
 */
export interface WebAudioUnlock extends Entity {
  readonly audioDevice: Readonly<HostAudioDeviceCapability>;
  // Null until the first ensureWebAudioUnlockDevice or attached gesture creates it.
  device: AudioDeviceHandle | null;
  readonly sampleRate: number;
}

// The gestures a browser accepts as user activation for starting audio.
const WEB_AUDIO_UNLOCK_EVENTS = ['pointerdown', 'pointerup', 'keydown', 'touchend'] as const;

/**
 * Listens on target (a canvas, the document) for user gestures. On each one the device is created
 * if it does not exist yet, and resumed if it is not running; a running device is left alone.
 * Listening continues until the returned function is called, because a device can be suspended
 * again after it first started.
 */
export function attachWebAudioUnlock(unlock: WebAudioUnlock, target: EventTarget): () => void {
  const onGesture = (): void => {
    const device = ensureWebAudioUnlockDevice(unlock);
    const context = getAudioDeviceContext(unlock.audioDevice, device);
    // A host with no AudioContext behind its handle cannot report its state; resuming is harmless.
    if (context === null || context.state !== 'running') resumeAudioDevice(unlock.audioDevice, device);
  };
  for (const type of WEB_AUDIO_UNLOCK_EVENTS) target.addEventListener(type, onGesture, { capture: true });
  return () => {
    for (const type of WEB_AUDIO_UNLOCK_EVENTS) target.removeEventListener(type, onGesture, { capture: true });
  };
}

/**
 * Describes a device to open at sampleRate through audioDevice. Nothing is created here: the device
 * is opened on first use, so a page that never plays sound never creates an AudioContext.
 */
export function createWebAudioUnlock(
  audioDevice: Readonly<HostAudioDeviceCapability>,
  sampleRate: number,
): WebAudioUnlock {
  const out = allocateEntity<WebAudioUnlock>();
  (out as { audioDevice: Readonly<HostAudioDeviceCapability> }).audioDevice = audioDevice;
  out.device = null;
  (out as { sampleRate: number }).sampleRate = sampleRate;
  return out;
}

/**
 * The unlock's device, created on the first call. Call it where sound is first needed; inside a
 * gesture handler the new device starts running, elsewhere it may start suspended until the next
 * gesture reaches an attached target.
 */
export function ensureWebAudioUnlockDevice(unlock: WebAudioUnlock): AudioDeviceHandle {
  if (unlock.device === null) unlock.device = unlock.audioDevice.createDevice(unlock.sampleRate);
  return unlock.device;
}
