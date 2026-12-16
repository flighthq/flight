import type {
  MarkupClassResolver,
  MarkupColorResolver,
  MarkupTagHandler,
  MarkupTagRegistry as MarkupTagRegistryRaw,
} from '@flighthq/text-markup/contract';
import {
  createMarkupTagRegistry,
  registerMarkupClassStyles,
  registerMarkupNamedColors,
  registerMarkupTag,
  registerStandardMarkupTags,
} from '@flighthq/text-markup/contract';
import type { TextFormat as TextFormatRaw } from '@flighthq/textformat/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';

export class MarkupTagRegistry extends Entity {
  declare readonly raw: MarkupTagRegistryRaw;

  constructor(raw: MarkupTagRegistryRaw = createMarkupTagRegistry()) {
    super(raw);
  }

  /**
   * Creates an empty markup tag registry — the meaning layer `parseTextMarkup` composes over the parse
   * layer. Register handlers with `registerMarkupTag`, or populate the standard `htmlText` dialect with
   * `registerStandardMarkupTags`. The registered set of tag names is the supported dialect; a custom
   * registry that omits the standard tags lets them tree-shake out.
   */
  static create(): MarkupTagRegistry {
    return new MarkupTagRegistry(createMarkupTagRegistry());
  }

  static override from(raw: MarkupTagRegistryRaw): MarkupTagRegistry {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new MarkupTagRegistry(raw);
    if (wrapper instanceof MarkupTagRegistry) return wrapper;
    throw new TypeError('Cannot create MarkupTagRegistry: the entity already has a different wrapper');
  }

  get classResolver(): MarkupClassResolver | undefined {
    return this.raw.classResolver;
  }

  set classResolver(value: MarkupClassResolver | undefined) {
    this.raw.classResolver = value;
  }

  get colorResolver(): MarkupColorResolver | undefined {
    return this.raw.colorResolver;
  }

  set colorResolver(value: MarkupColorResolver | undefined) {
    this.raw.colorResolver = value;
  }

  get handlers(): Map<string, MarkupTagHandler> {
    return this.raw.handlers;
  }

  set handlers(value: Map<string, MarkupTagHandler>) {
    this.raw.handlers = value;
  }

  /**
   * Binds a tag name to its handler. The registry is open and last-write-wins: a user registers their
   * own (vendor-prefixed) tags or overrides a standard one. The name is matched case-insensitively, so
   * it is stored lowercased. Handlers are pure — they map this tag's attributes to its contribution and
   * never see spans, ranges, or surrounding text; the parser owns composition and the format stack.
   */
  register(name: string, handler: MarkupTagHandler): void {
    registerMarkupTag(this.raw, name, handler);
  }

  /**
   * Opts a registry's `<span class>` styling into a caller-provided class → format map — the Tier-1
   * class-styling path over the standard dialect. `registerStandardMarkupTags` leaves the `classResolver`
   * seam unset, so a bare `<span class="warn">…</span>` contributes nothing; calling this installs a
   * resolver that looks each class name up in `styles` (returning null for unknown names), so the span
   * then contributes `styles.warn`. A `class` naming several space-separated classes merges their formats
   * left to right. Class names match exactly — CSS classes are case-sensitive.
   *
   * The map is the caller's own, so this carries no built-in style table: its weight is only ever what the
   * caller registers, and a bundle that never calls this keeps `<span>` a no-op grouping element. It is a
   * distinct export rather than a flag on `registerStandardMarkupTags` for the same reason as
   * `registerMarkupNamedColors` — the opt-in boundary is what keeps the feature off a bundle that does not
   * use it. Last-write-wins over any previously installed class resolver.
   */
  registerClassStyles(styles: Readonly<Record<string, Readonly<Partial<TextFormatRaw>>>>): void {
    registerMarkupClassStyles(this.raw, styles);
  }

  /**
   * Opts a registry's `<font color>` into the CSS named-color keywords — the separately-importable half
   * of the standard dialect. `registerStandardMarkupTags` installs a hex-only color seam; calling this
   * afterward swaps in a resolver that first tries hex (`#rgb`/`#rrggbb`/`0x`) then the ~148-entry CSS
   * named-color table, so `<font color="red">` resolves to `#ff0000`. It augments the seam in place and
   * leaves the `<font>` handler registration untouched, so a custom `<font>` handler that also consults
   * `registry.colorResolver` keeps its behavior.
   *
   * This function is the ONLY importer of the named-color table, which is why the table is tree-shakable:
   * a bundle that registers the standard tags but never calls `registerMarkupNamedColors` never pulls the
   * ~148-entry table into its import graph. It is a distinct export rather than a flag on
   * `registerStandardMarkupTags` on purpose — a flag would import the table unconditionally and defeat
   * the tree-shaking.
   */
  registerNamedColors(): void {
    registerMarkupNamedColors(this.raw);
  }

  /**
   * Registers the standard `htmlText` dialect into `registry` — the default bundle `parseTextMarkup`
   * uses when no registry is passed. Covers `<b>`/`<strong>`, `<i>`/`<em>`, `<u>`, `<s>`/`<strike>`,
   * `<font color size face>` (color is `#rgb`/`#rrggbb`/`0x` only by default), `<a href target>`,
   * `<p align>` (implicit line break), `<li type>` (break + bullet), `<br>` (a `\n`), `<span class>`
   * (a transparent grouping element, styled only once class styles are registered), and `<textformat
   * leftmargin blockindent indent rightmargin leading tabstops>`. Each handler returns a fresh result,
   * so registrations share no mutable state.
   *
   * The `<font>` handler resolves color through the registry's `colorResolver` seam, which this installs
   * as the hex-only `resolveMarkupHexColor`. A named color like `red` therefore resolves to no color by
   * default (graceful, not an error). Call `registerMarkupNamedColors` afterward to opt the ~148-entry
   * CSS named-color table in; a bundle that never does keeps the table tree-shaken out. The `<span>`
   * handler consults the registry's `classResolver` seam, left unset here so a bare `<span class>` is
   * inert; call `registerMarkupClassStyles` to bind a class → format map — the same tree-shakable opt-in
   * shape as named colors.
   */
  registerStandards(): void {
    registerStandardMarkupTags(this.raw);
  }
}
