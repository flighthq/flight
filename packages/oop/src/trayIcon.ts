import type { MenuItemTemplate as MenuItemTemplateRaw } from '@flighthq/menu/contract';
import type {
  HostTrayBoundsCapability,
  HostTrayImageCapability,
  HostTrayMenuCapability,
  HostTrayTemplateImageCapability,
  HostTrayTitleCapability,
  HostTrayTooltipCapability,
  TrayAnimationStartResult,
  TrayAnimationStopResult,
  TrayBoundsResult,
  TrayDestroyResult,
  TrayIcon as TrayIconRaw,
  TrayIconSource,
  TrayImageUpdateResult,
  TrayMenuUpdateResult,
  TrayTemplateImageUpdateResult,
  TrayTitleReadResult,
  TrayTitleUpdateResult,
  TrayTooltipReadResult,
  TrayTooltipUpdateResult,
} from '@flighthq/tray/contract';
import {
  destroyTrayIcon,
  getTrayIconBounds,
  getTrayIconTitle,
  getTrayIconTooltip,
  isTrayDestroyed,
  isTrayIconAnimating,
  setTrayIcon,
  setTrayIconContextMenu,
  setTrayIconTemplate,
  setTrayIconTitle,
  setTrayIconTooltip,
  startTrayIconAnimation,
  stopTrayIconAnimation,
} from '@flighthq/tray/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';

export class TrayIcon extends Entity {
  declare readonly raw: TrayIconRaw;

  constructor(raw: TrayIconRaw) {
    super(raw);
  }

  static override from(raw: TrayIconRaw): TrayIcon {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new TrayIcon(raw);
    if (wrapper instanceof TrayIcon) return wrapper;
    throw new TypeError('Cannot create TrayIcon: the entity already has a different wrapper');
  }

  destroy(): Promise<TrayDestroyResult> {
    return destroyTrayIcon(this.raw);
  }

  getBounds(hostTrayBounds: Readonly<HostTrayBoundsCapability>): Promise<TrayBoundsResult> {
    return getTrayIconBounds(hostTrayBounds, this.raw);
  }

  getTitle(hostTrayTitle: Readonly<HostTrayTitleCapability>): Promise<TrayTitleReadResult> {
    return getTrayIconTitle(hostTrayTitle, this.raw);
  }

  getTooltip(hostTrayTooltip: Readonly<HostTrayTooltipCapability>): Promise<TrayTooltipReadResult> {
    return getTrayIconTooltip(hostTrayTooltip, this.raw);
  }

  isAnimating(): boolean {
    return isTrayIconAnimating(this.raw);
  }

  isDestroyed(): boolean {
    return isTrayDestroyed(this.raw);
  }

  set(hostTrayImage: Readonly<HostTrayImageCapability>, icon: TrayIconSource): Promise<TrayImageUpdateResult> {
    return setTrayIcon(hostTrayImage, this.raw, icon);
  }

  setContextMenu(
    hostTrayMenu: Readonly<HostTrayMenuCapability>,
    items: readonly MenuItemTemplateRaw[],
  ): Promise<TrayMenuUpdateResult> {
    return setTrayIconContextMenu(hostTrayMenu, this.raw, items);
  }

  setTemplate(
    hostTrayTemplateImage: Readonly<HostTrayTemplateImageCapability>,
    isTemplate: boolean,
  ): Promise<TrayTemplateImageUpdateResult> {
    return setTrayIconTemplate(hostTrayTemplateImage, this.raw, isTemplate);
  }

  setTitle(hostTrayTitle: Readonly<HostTrayTitleCapability>, title: string): Promise<TrayTitleUpdateResult> {
    return setTrayIconTitle(hostTrayTitle, this.raw, title);
  }

  setTooltip(hostTrayTooltip: Readonly<HostTrayTooltipCapability>, tooltip: string): Promise<TrayTooltipUpdateResult> {
    return setTrayIconTooltip(hostTrayTooltip, this.raw, tooltip);
  }

  startAnimation(
    hostTrayImage: Readonly<HostTrayImageCapability>,
    frames: readonly TrayIconSource[],
    intervalMs: number,
  ): Promise<TrayAnimationStartResult> {
    return startTrayIconAnimation(hostTrayImage, this.raw, frames, intervalMs);
  }

  stopAnimation(): TrayAnimationStopResult {
    return stopTrayIconAnimation(this.raw);
  }
}
