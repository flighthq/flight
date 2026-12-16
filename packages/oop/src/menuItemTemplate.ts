import type { MenuItemRole, MenuItemTemplate as MenuItemTemplateRaw, MenuItemType } from '@flighthq/menu/contract';
import { cloneMenuTemplate, createMenuItemTemplate, validateMenuItemTemplate } from '@flighthq/menu/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';

export class MenuItemTemplate extends Entity {
  declare readonly raw: MenuItemTemplateRaw;

  constructor(raw: MenuItemTemplateRaw = createMenuItemTemplate()) {
    super(raw);
  }

  static create(template?: Readonly<Partial<MenuItemTemplateRaw>>): MenuItemTemplate {
    return new MenuItemTemplate(createMenuItemTemplate(template));
  }

  static override from(raw: MenuItemTemplateRaw): MenuItemTemplate {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new MenuItemTemplate(raw);
    if (wrapper instanceof MenuItemTemplate) return wrapper;
    throw new TypeError('Cannot create MenuItemTemplate: the entity already has a different wrapper');
  }

  get accelerator(): string | undefined {
    return this.raw.accelerator;
  }

  set accelerator(value: string | undefined) {
    this.raw.accelerator = value;
  }

  get checked(): boolean | undefined {
    return this.raw.checked;
  }

  set checked(value: boolean | undefined) {
    this.raw.checked = value;
  }

  get enabled(): boolean | undefined {
    return this.raw.enabled;
  }

  set enabled(value: boolean | undefined) {
    this.raw.enabled = value;
  }

  get id(): string | undefined {
    return this.raw.id;
  }

  set id(value: string | undefined) {
    this.raw.id = value;
  }

  get label(): string | undefined {
    return this.raw.label;
  }

  set label(value: string | undefined) {
    this.raw.label = value;
  }

  get role(): MenuItemRole | undefined {
    return this.raw.role;
  }

  set role(value: MenuItemRole | undefined) {
    this.raw.role = value;
  }

  get sublabel(): string | undefined {
    return this.raw.sublabel;
  }

  set sublabel(value: string | undefined) {
    this.raw.sublabel = value;
  }

  get submenu(): MenuItemTemplateRaw[] | undefined {
    return this.raw.submenu;
  }

  set submenu(value: MenuItemTemplateRaw[] | undefined) {
    this.raw.submenu = value;
  }

  get toolTip(): string | undefined {
    return this.raw.toolTip;
  }

  set toolTip(value: string | undefined) {
    this.raw.toolTip = value;
  }

  get type(): MenuItemType | undefined {
    return this.raw.type;
  }

  set type(value: MenuItemType | undefined) {
    this.raw.type = value;
  }

  get visible(): boolean | undefined {
    return this.raw.visible;
  }

  set visible(value: boolean | undefined) {
    this.raw.visible = value;
  }

  cloneTemplate(): MenuItemTemplate {
    return MenuItemTemplate.from(cloneMenuTemplate(this.raw));
  }

  validate(): string | null {
    return validateMenuItemTemplate(this.raw);
  }
}
