// Recipe: haptic feedback on a hit.
//
// Haptics run over an explicit host capability. Phones with a vibration motor support them; most
// desktops do not. Every call returns false instead of throwing when the device cannot do it, so a game
// can call them unconditionally. Ask isHapticsSupported first only to decide whether to show a setting.
//
// In a browser:
//
//   import { webHostHaptics } from '@flighthq/host-web';
//
//   onNodePressed(pointer, target, () => buzzOnHit(webHostHaptics));
import type { HostHapticsCapability } from '@flighthq/sdk';
import { triggerHapticImpact, vibrateDevicePattern } from '@flighthq/sdk';

/** A short buzz for a hit. Returns true when the device gave feedback. */
export function buzzOnHit(hostHaptics: Readonly<HostHapticsCapability>): boolean {
  // A native host plays a tuned impact; the web host turns it into a 20 ms vibration.
  return triggerHapticImpact(hostHaptics, 'medium');
}

/** A longer double buzz for losing a life. Returns true when the device gave feedback. */
export function buzzOnLifeLost(hostHaptics: Readonly<HostHapticsCapability>): boolean {
  // Milliseconds alternating on and off: buzz, pause, buzz.
  return vibrateDevicePattern(hostHaptics, LIFE_LOST_PATTERN_MS);
}

const LIFE_LOST_PATTERN_MS = [60, 80, 120];
