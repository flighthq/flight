import type {
  HostPowerChangeCapability,
  HostPowerIdleCapability,
  HostPowerSessionLockCapability,
  HostPowerStatusCapability,
  HostPowerSuspensionCapability,
  HostPowerThermalCapability,
  Power as PowerRaw,
  PowerStatus,
  PowerThermalState,
} from '@flighthq/power/contract';
import { attachPower, createPower, detachPower, disposePower, enablePowerSignals } from '@flighthq/power/contract';
import type { Signal } from '@flighthq/signals/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';

export class Power extends Entity {
  declare readonly raw: PowerRaw;

  constructor(raw: PowerRaw = createPower()) {
    super(raw);
  }

  static create(): Power {
    return new Power(createPower());
  }

  static override from(raw: PowerRaw): Power {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new Power(raw);
    if (wrapper instanceof Power) return wrapper;
    throw new TypeError('Cannot create Power: the entity already has a different wrapper');
  }

  get onChange(): Signal<Readonly<PowerStatus>> | null {
    return this.raw.onChange;
  }

  set onChange(value: Signal<Readonly<PowerStatus>> | null) {
    this.raw.onChange = value;
  }

  get onCharging(): Signal<void> | null {
    return this.raw.onCharging;
  }

  set onCharging(value: Signal<void> | null) {
    this.raw.onCharging = value;
  }

  get onDischarging(): Signal<void> | null {
    return this.raw.onDischarging;
  }

  set onDischarging(value: Signal<void> | null) {
    this.raw.onDischarging = value;
  }

  get onIdleStateChange(): Signal<void> | null {
    return this.raw.onIdleStateChange;
  }

  set onIdleStateChange(value: Signal<void> | null) {
    this.raw.onIdleStateChange = value;
  }

  get onLockScreen(): Signal<void> | null {
    return this.raw.onLockScreen;
  }

  set onLockScreen(value: Signal<void> | null) {
    this.raw.onLockScreen = value;
  }

  get onResume(): Signal<void> | null {
    return this.raw.onResume;
  }

  set onResume(value: Signal<void> | null) {
    this.raw.onResume = value;
  }

  get onSuspend(): Signal<void> | null {
    return this.raw.onSuspend;
  }

  set onSuspend(value: Signal<void> | null) {
    this.raw.onSuspend = value;
  }

  get onThermalStateChange(): Signal<PowerThermalState> | null {
    return this.raw.onThermalStateChange;
  }

  set onThermalStateChange(value: Signal<PowerThermalState> | null) {
    this.raw.onThermalStateChange = value;
  }

  get onUnlockScreen(): Signal<void> | null {
    return this.raw.onUnlockScreen;
  }

  set onUnlockScreen(value: Signal<void> | null) {
    this.raw.onUnlockScreen = value;
  }

  attach(
    hostPowerStatus: Readonly<HostPowerStatusCapability> | undefined,
    hostPowerChange: Readonly<HostPowerChangeCapability> | undefined,
    hostPowerSessionLock: Readonly<HostPowerSessionLockCapability> | undefined,
    hostPowerSuspension: Readonly<HostPowerSuspensionCapability> | undefined,
    hostPowerThermal: Readonly<HostPowerThermalCapability> | undefined,
    hostPowerIdle: Readonly<HostPowerIdleCapability> | undefined,
    idleThresholdSeconds?: number,
  ): void {
    attachPower(
      hostPowerStatus,
      hostPowerChange,
      hostPowerSessionLock,
      hostPowerSuspension,
      hostPowerThermal,
      hostPowerIdle,
      this.raw,
      idleThresholdSeconds,
    );
  }

  detach(): void {
    detachPower(this.raw);
  }

  dispose(): void {
    disposePower(this.raw);
  }

  enableSignals(): void {
    enablePowerSignals(this.raw);
  }
}
