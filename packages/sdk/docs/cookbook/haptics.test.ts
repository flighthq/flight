// @vitest-environment jsdom
import { webHostHaptics } from '@flighthq/host-web';

import { buzzOnHit, buzzOnLifeLost } from './haptics.ts';

afterEach(() => {
  delete (navigator as { vibrate?: unknown }).vibrate;
});

describe('buzzOnHit', () => {
  it('vibrates briefly where the device can', () => {
    const vibrate = installVibrate();

    expect(buzzOnHit(webHostHaptics)).toBe(true);
    expect(vibrate).toHaveBeenCalledWith(20);
  });

  it('returns false rather than throwing where the device cannot', () => {
    expect(buzzOnHit(webHostHaptics)).toBe(false);
  });
});

describe('buzzOnLifeLost', () => {
  it('plays an on-off-on pattern', () => {
    const vibrate = installVibrate();

    expect(buzzOnLifeLost(webHostHaptics)).toBe(true);
    expect(vibrate).toHaveBeenCalledWith([60, 80, 120]);
  });
});

// jsdom, like a desktop browser, has no vibration motor; a phone browser provides navigator.vibrate.
function installVibrate(): ReturnType<typeof vi.fn> {
  const vibrate = vi.fn(() => true);
  Object.defineProperty(navigator, 'vibrate', { configurable: true, value: vibrate, writable: true });
  return vibrate;
}
