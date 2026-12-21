import type { WebInputIngressSource as WebInputIngressSourceRaw } from '@flighthq/host-web/contract';
import { createWebInputIngressSource } from '@flighthq/host-web/contract';
import type { ProviderRef } from '@flighthq/host/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';

export class WebInputIngressSource extends Entity {
  declare readonly raw: WebInputIngressSourceRaw;

  constructor(raw: WebInputIngressSourceRaw) {
    super(raw);
  }

  /**
   * Wraps a Web event target as a host-neutral input source. The source carries the provider token of
   * `webHostInputIngress`, and Input keys every attachment by the `handle` identity, so two sources wrapping the
   * same target attach as one. The source is a plain `{ provider, handle, pixelRatio }` host-capability
   * descriptor: it owns no state and no identity of its own, so it stays outside the Entity population.
   *
   * Pointer and wheel positions are delivered local to the target, measured where each event is produced:
   * the element's position on the page, CSS transforms, border and padding are removed, and for a canvas the
   * `object-fit` / `object-position` placement (letterboxing) is undone and the position converted to the
   * canvas's logical units, its backing-store pixel divided by `pixelRatio`. Pass the ratio the canvas was
   * sized with (the `pixelRatio` given to `createCanvasElement`); it does not apply to other elements, whose
   * positions are CSS pixels of their content box. A document or window target delivers viewport positions.
   */
  static create(target: EventTarget, pixelRatio?: number): WebInputIngressSource {
    return new WebInputIngressSource(createWebInputIngressSource(target, pixelRatio));
  }

  static override from(raw: WebInputIngressSourceRaw): WebInputIngressSource {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new WebInputIngressSource(raw);
    if (wrapper instanceof WebInputIngressSource) return wrapper;
    throw new TypeError('Cannot create WebInputIngressSource: the entity already has a different wrapper');
  }

  get handle(): object {
    return this.raw.handle;
  }

  set handle(value: object) {
    this.raw.handle = value;
  }

  get pixelRatio(): number {
    return this.raw.pixelRatio;
  }

  get provider(): ProviderRef {
    return this.raw.provider;
  }

  set provider(value: ProviderRef) {
    this.raw.provider = value;
  }
}
