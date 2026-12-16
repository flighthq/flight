import type { XmlContent, XmlElement as XmlElementRaw } from '@flighthq/xml/contract';
import {
  getXmlElementAttribute,
  getXmlElementAttributeNumber,
  getXmlElementChildByName,
  getXmlElementChildrenByName,
} from '@flighthq/xml/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';

export class XmlElement extends Entity {
  declare readonly raw: XmlElementRaw;

  constructor(raw: XmlElementRaw) {
    super(raw);
  }

  static override from(raw: XmlElementRaw): XmlElement {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new XmlElement(raw);
    if (wrapper instanceof XmlElement) return wrapper;
    throw new TypeError('Cannot create XmlElement: the entity already has a different wrapper');
  }

  get attributes(): XmlElementRaw['attributes'] {
    return this.raw.attributes;
  }

  set attributes(value: XmlElementRaw['attributes']) {
    this.raw.attributes = value;
  }

  get children(): XmlElementRaw[] {
    return this.raw.children;
  }

  set children(value: XmlElementRaw[]) {
    this.raw.children = value;
  }

  get content(): XmlContent[] {
    return this.raw.content;
  }

  set content(value: XmlContent[]) {
    this.raw.content = value;
  }

  get name(): string {
    return this.raw.name;
  }

  set name(value: string) {
    this.raw.name = value;
  }

  get text(): string {
    return this.raw.text;
  }

  set text(value: string) {
    this.raw.text = value;
  }

  /**
   * The attribute value for `name`, or None when the element has no such attribute.
   */
  getAttribute(name: string): string | null {
    return getXmlElementAttribute(this.raw, name);
  }

  /**
   * The attribute value for `name` parsed as a number, or None when the
   * attribute is absent or does not parse to a finite number.
   */
  getAttributeNumber(name: string): number | null {
    return getXmlElementAttributeNumber(this.raw, name);
  }

  /**
   * The first direct child element with tag name `name`, or None when none matches.
   * Returns a cloned shared handle, so the caller keeps the node alive independently.
   */
  getChildByName(name: string): XmlElement | null {
    const raw = getXmlElementChildByName(this.raw, name);
    return raw === null || raw === undefined ? raw : XmlElement.from(raw);
  }

  /**
   * All direct child elements with tag name `name`, in document order (empty when none match).
   * Returns cloned shared handles, so the caller keeps the nodes alive independently.
   */
  getChildrenByName(name: string): XmlElementRaw[] {
    return getXmlElementChildrenByName(this.raw, name);
  }
}
