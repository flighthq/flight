import type {
  RiveCoreObjectHandler,
  RiveImportRegistry as RiveImportRegistryRaw,
} from '@flighthq/scene2d-formats/contract';
import {
  createRiveImportRegistry,
  registerRiveAnimationHandlers,
  registerRiveAssetHandlers,
  registerRiveCoreObjectHandler,
  registerRiveDrawOrderHandlers,
  registerRiveLayoutHandlers,
  registerRivePaintHandlers,
  registerRivePathHandlers,
  registerRiveShapeHandlers,
  registerRiveSkeletonHandlers,
  registerRiveSoloHandlers,
  registerRiveStateMachineHandlers,
  registerRiveTextHandlers,
} from '@flighthq/scene2d-formats/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';

export class RiveImportRegistry extends Entity {
  declare readonly raw: RiveImportRegistryRaw;

  constructor(raw: RiveImportRegistryRaw = createRiveImportRegistry()) {
    super(raw);
  }

  static create(): RiveImportRegistry {
    return new RiveImportRegistry(createRiveImportRegistry());
  }

  static override from(raw: RiveImportRegistryRaw): RiveImportRegistry {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new RiveImportRegistry(raw);
    if (wrapper instanceof RiveImportRegistry) return wrapper;
    throw new TypeError('Cannot create RiveImportRegistry: the entity already has a different wrapper');
  }

  get handlers(): Map<number, RiveCoreObjectHandler> {
    return this.raw.handlers;
  }

  set handlers(value: Map<number, RiveCoreObjectHandler>) {
    this.raw.handlers = value;
  }

  /**
   * Registers the artboard's animation clips.
   *
   * ★ A FAMILY SINCE THE AUDIT, AND THE LARGEST THING THAT WAS NOT ONE. The clip reader used to be called unconditionally
   * by the artboard import, so every Rive build carried the whole keyframe, interpolation and binding reader whatever it
   * registered — measured at 24,926 unminified bytes, 30% of an import that registered no family at all. A clip is not a
   * component: it shares the artboard's stream span but sits outside its numbering, which is why this is a pass over that
   * span rather than a component handler, the same shape the state machine family already had.
   *
   * ★ REGISTERED LAST IN THE BUILT-IN PRESET, AND THAT ORDER IS LOAD-BEARING. A Rive keyframe states an absolute value and
   * the binder composes a delta from the skeleton's setup pose, so the skeleton has to exist first; the clip reader also
   * reads `context.rebuilds`, which the shape pass fills. Running last preserves exactly the position the unconditional
   * call had — after every other artboard pass.
   */
  registerAnimationHandlers(): void {
    registerRiveAnimationHandlers(this.raw);
  }

  /**
   * Registers the file's assets and the drawables that reference content declared elsewhere in it: the
   * asset list itself, image drawables, and nested-artboard sites.
   *
   * The asset list is a document pass rather than a component importer because an asset is not a
   * component: it sits outside every artboard's numbering and is addressed by its position in the file.
   */
  registerAssetHandlers(): void {
    registerRiveAssetHandlers(this.raw);
  }

  /**
   * Installs one importer for a core type and every type derived from it.
   *
   * Last registration for a key wins, and a key registered again keeps its original position in the
   * pass order, so replacing one family's handler does not reshuffle the sequence around it. A caller
   * adding support for a type Flight does not read registers it here rather than editing this package.
   */
  registerCoreObjectHandler(typeKey: number, importer: RiveCoreObjectHandler): void {
    registerRiveCoreObjectHandler(this.raw, typeKey, importer);
  }

  /**
   * Registers draw rules: a `DrawRules` on a node, and the `DrawTarget` it names.
   *
   * Both are data hanging off the nodes they reorder, and the reordering itself is a pass — a rule can
   * name a drawable that has not been read yet, and reordering siblings means the siblings must all
   * exist. Without this a file's authored paint order is silently replaced by hierarchy order.
   */
  registerDrawOrderHandlers(): void {
    registerRiveDrawOrderHandlers(this.raw);
  }

  /**
   * Registers authored layout: the `LayoutComponent` container, the sizing styles that describe it, and
   * the grid tracks and placements a grid layout is built from.
   *
   * The descriptors are produced rather than applied — the caller measures each target's natural size
   * and owns the resolved rectangles — so this pass only builds the trees and the node lists paired
   * with them. Without it a layout component still imports as a container holding its children, at the
   * size and position they were authored at.
   */
  registerLayoutHandlers(): void {
    registerRiveLayoutHandlers(this.raw);
  }

  /**
   * Registers shape paint: fills and strokes, the gradients and solid colours they are painted with,
   * the stops of those gradients, and the trim and dash effects a stroke carries.
   *
   * Every one of these is data belonging to the shape above it rather than a node, so they share one
   * handler; what they buy is the shape's paint list, which `appendRiveShapePaint` reads directly from
   * the object stream.
   */
  registerPaintHandlers(): void {
    registerRivePaintHandlers(this.raw);
  }

  /**
   * Registers path geometry: `Path` and every kind derived from it — parametric rectangles, ellipses,
   * stars, and point-authored paths alike — together with the vertices they are built from.
   *
   * Without this a shape imports with its paint and no geometry, so nothing draws.
   */
  registerPathHandlers(): void {
    registerRivePathHandlers(this.raw);
  }

  /**
   * Registers the drawable nodes that carry their own geometry: `Shape`, and the nine-sliced node that
   * substitutes for one.
   *
   * The shape family also owns the pass that fills those shapes in, so registering it without the path
   * family produces shapes with no geometry, and without the paint family produces geometry with no
   * paint. Parametric shapes — rectangles, ellipses, stars — are not registered here: in Rive's object
   * model they are paths, and they belong to the path family.
   */
  registerShapeHandlers(): void {
    registerRiveShapeHandlers(this.raw);
  }

  /**
   * Registers the bone rig: `SkeletalComponent` and everything derived from it, together with the skin,
   * tendons and weights that bind a path's vertices to it.
   *
   * None of these is a display object — a bone is a transform, not a node — so they contribute no
   * display nodes and the rig is flattened as a pass. Registering the family is what makes an artboard
   * carry a skeleton at all, and animation channels bind against its setup pose.
   */
  registerSkeletonHandlers(): void {
    registerRiveSkeletonHandlers(this.raw);
  }

  /**
   * Registers `Solo`, the node that shows one of its children at a time.
   *
   * Hiding runs as a pass because the active child is named by component index and may be read after
   * the Solo itself. Without this the node still imports, and every variant draws at once.
   */
  registerSoloHandlers(): void {
    registerRiveSoloHandlers(this.raw);
  }

  /**
   * Registers the artboard's state machines, read as plain data.
   *
   * A state machine is not a component: it shares the file stream with the artboard but sits outside
   * its numbering, which is why this is a pass over the artboard's stream span rather than a component
   * handler. Nothing here is interpreted or driven — the machine's runtime is a separate cell — so
   * leaving the family unregistered costs the descriptors and nothing else.
   */
  registerStateMachineHandlers(): void {
    registerRiveStateMachineHandlers(this.raw);
  }

  /**
   * Registers text: the `Text` drawable, the value runs that carry its words, and the styles and
   * variable-font axes those runs name.
   *
   * A run and a style are data belonging to the drawable above them, so only the drawable becomes a
   * node. Without this family a text drawable imports as an empty container that still holds its name,
   * transform and children — the shape survives and only the words are missing.
   */
  registerTextHandlers(): void {
    registerRiveTextHandlers(this.raw);
  }
}
