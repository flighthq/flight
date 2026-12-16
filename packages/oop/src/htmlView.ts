import type { Rectangle as RectangleRaw } from '@flighthq/geometry/contract';
import type { HtmlView as HtmlViewRaw, HtmlViewData } from '@flighthq/scene2d/contract';
import {
  HtmlViewKind,
  computeHtmlViewLocalBoundsRectangle,
  createHtmlView,
  setHtmlViewSize,
} from '@flighthq/scene2d/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';
import { getEntityClass, registerEntityClass } from './entityClasses.ts';
import { Node2D } from './node2D.ts';
import type { Rectangle } from './rectangle.ts';

export class HtmlView extends Node2D {
  static {
    registerEntityClass(HtmlViewKind, HtmlView);
  }

  declare readonly raw: HtmlViewRaw;

  constructor(raw: HtmlViewRaw = createHtmlView()) {
    super(raw);
  }

  static override create(): HtmlView {
    return new HtmlView(createHtmlView());
  }

  static override from(raw: HtmlViewRaw): HtmlView {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) {
      const Class = getEntityClass(raw.kind);
      return Class !== null && Class.prototype instanceof HtmlView ? (new Class(raw) as HtmlView) : new HtmlView(raw);
    }
    if (wrapper instanceof HtmlView) return wrapper;
    throw new TypeError('Cannot create HtmlView: the entity already has a different wrapper');
  }

  override get data(): HtmlViewData {
    return this.raw.data;
  }

  override set data(value: HtmlViewData) {
    this.raw.data = value;
  }

  get element(): HTMLElement | null {
    return this.raw.data.element;
  }

  set element(value: HTMLElement | null) {
    this.raw.data.element = value;
  }

  computeLocalBoundsRectangle(out: Rectangle | RectangleRaw): void {
    computeHtmlViewLocalBoundsRectangle(out instanceof Entity ? out.raw : out, this.raw);
  }

  setSize(width: number, height: number): void {
    setHtmlViewSize(this.raw, width, height);
  }
}
