import type { Adjustment as AdjustmentRaw } from '@flighthq/adjustments/contract';
import type { Kind } from '@flighthq/entity/contract';
import type { Node as NodeRaw, NodeData, NodeDescendantVisitor, NodeOf } from '@flighthq/node/contract';
import {
  NodeKind,
  addNodeChild,
  addNodeChildAt,
  addNodeChildren,
  addNodeColorAdjustment,
  containsNodeChild,
  defaultNodeRuntimeCanAddChild,
  disposeNode,
  findNodeByName,
  forEachNodeAncestor,
  forEachNodeChild,
  forEachNodeDescendant,
  getNodeAncestors,
  getNodeAppearanceRevision,
  getNodeChildAt,
  getNodeChildByName,
  getNodeChildCount,
  getNodeChildIndex,
  getNodeChildren,
  getNodeChildrenRevision,
  getNodeColorAdjustments,
  getNodeCommonAncestor,
  getNodeDepth,
  getNodeLocalBoundsRevision,
  getNodeLocalContentRevision,
  getNodeLocalTransformRevision,
  getNodeNextSibling,
  getNodeParent,
  getNodeParentReferenceRevision,
  getNodePreviousSibling,
  getNodeRoot,
  getNodeWorldTransformRevision,
  invalidateNode,
  invalidateNodeAppearance,
  invalidateNodeLocalBounds,
  invalidateNodeLocalContent,
  invalidateNodeLocalTransform,
  invalidateNodeParentReference,
  invalidateNodeRender,
  invalidateNodeWorldBounds,
  isNodeAncestorOf,
  removeNodeChild,
  removeNodeChildAt,
  removeNodeChildren,
  replaceNodeChild,
  setNodeChildIndex,
  setNodeColorAdjustments,
  setNodeColorAdjustmentsTint,
  setNodeEnabled,
  swapNodeChildren,
  swapNodeChildrenAt,
  walkNodeDescendants,
} from '@flighthq/node/contract';

import type { Adjustment } from './adjustment.ts';
import { Entity, getEntityWrapperAs } from './entity.ts';
import { getEntityClass, registerEntityClass } from './entityClasses.ts';

export class Node extends Entity {
  static {
    registerEntityClass(NodeKind, Node);
  }

  declare readonly raw: NodeRaw<any>;

  constructor(raw: NodeRaw<any>) {
    super(raw);
  }

  static override from(raw: NodeRaw<any>): Node {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) {
      const Class = getEntityClass(raw.kind);
      return Class !== null && Class.prototype instanceof Node ? (new Class(raw) as Node) : new Node(raw);
    }
    if (wrapper instanceof Node) return wrapper;
    throw new TypeError('Cannot create Node: the entity already has a different wrapper');
  }

  /**
   * Returns a read-only snapshot of all ancestors of `source`, from immediate parent toward the
   * root. The source node itself is not included.
   */
  get ancestors(): readonly NodeOf<any>[] {
    return getNodeAncestors(this.raw);
  }

  get appearanceRevision(): number {
    return getNodeAppearanceRevision(this.raw);
  }

  get childCount(): number {
    return getNodeChildCount(this.raw);
  }

  /**
   * Returns a read-only snapshot of the direct children of `source`. Returns an empty array if the
   * node has no children. The returned array is a copy and safe to iterate while the graph mutates.
   */
  get children(): readonly NodeOf<any>[] {
    return getNodeChildren(this.raw);
  }

  get childrenRevision(): number {
    return getNodeChildrenRevision(this.raw);
  }

  /** Returns the complete authored adjustment stack, or null for the untinted default. */
  get colorAdjustments(): readonly AdjustmentRaw[] | null {
    return getNodeColorAdjustments(this.raw);
  }

  /**
   * Replaces the complete pointwise adjustment stack; null clears it.
   *
   * Tint's golden path is `setNodeColorAdjustmentsTint`. Use `createColorScaleBiasAdjustment` for
   * explicit per-channel `out = in * scale + bias` values with normalized-linear bias.
   */
  set colorAdjustments(value: readonly AdjustmentRaw[] | null) {
    setNodeColorAdjustments(this.raw, value);
  }

  get data(): NodeData | null {
    return this.raw.data;
  }

  /**
   * Returns the depth of `source` in the tree: 0 for a root node (no parent), 1 for a direct child
   * of the root, and so on.
   */
  get depth(): number {
    return getNodeDepth(this.raw);
  }

  get enabled(): boolean {
    return this.raw.enabled;
  }

  set enabled(value: boolean) {
    setNodeEnabled(this.raw, value);
  }

  get kind(): Kind {
    return this.raw.kind;
  }

  set kind(value: Kind) {
    this.raw.kind = value;
  }

  get localBoundsRevision(): number {
    return getNodeLocalBoundsRevision(this.raw);
  }

  get localContentRevision(): number {
    return getNodeLocalContentRevision(this.raw);
  }

  get localTransformRevision(): number {
    return getNodeLocalTransformRevision(this.raw);
  }

  get name(): string | null {
    return this.raw.name;
  }

  set name(value: string | null) {
    this.raw.name = value;
  }

  /**
   * Returns the next sibling of `source` (the child immediately after it in its parent's children
   * array), or `null` if `source` is the last child or has no parent.
   */
  get nextSibling(): Node | null {
    const raw = getNodeNextSibling(this.raw);
    return raw === null || raw === undefined ? raw : Node.from(raw);
  }

  get parent(): Node | null {
    const raw = getNodeParent(this.raw);
    return raw === null || raw === undefined ? raw : Node.from(raw);
  }

  get parentReferenceRevision(): number {
    return getNodeParentReferenceRevision(this.raw);
  }

  /**
   * Returns the previous sibling of `source` (the child immediately before it in its parent's
   * children array), or `null` if `source` is the first child or has no parent.
   */
  get previousSibling(): Node | null {
    const raw = getNodePreviousSibling(this.raw);
    return raw === null || raw === undefined ? raw : Node.from(raw);
  }

  /**
   * Returns the topmost ancestor of the node, or the node itself if it has no
   * parent.
   **/
  get root(): Node {
    return Node.from(getNodeRoot(this.raw));
  }

  get worldTransformRevision(): number {
    return getNodeWorldTransformRevision(this.raw);
  }

  /**
   * Adds a child Node instance to this Node
   * instance. The child is added to the front (top) of all other children in
   * this Node instance.
   **/
  addChild(child: Node | NodeRaw<any>): void {
    addNodeChild(this.raw, child instanceof Entity ? child.raw : child);
  }

  /**
   * Adds a child Node instance to this Node
   * instance. The child is added at the index position specified. An index of
   * 0 represents the back (bottom) of the display list for this
   * Node object.
   **/
  addChildAt(child: Node | NodeRaw<any>, index: number): void {
    addNodeChildAt(this.raw, child instanceof Entity ? child.raw : child, index);
  }

  /**
   * Adds multiple children to `target` in order, appending each after the last. Equivalent to
   * calling `addNodeChild` for each child but signals are still emitted per child.
   */
  addChildren(...children: NodeRaw<any>[]): void {
    addNodeChildren(this.raw, ...children);
  }

  /**
   * Appends one pointwise adjustment without replacing the existing stack.
   *
   * For explicit per-channel scale/bias authoring, use
   * `createColorScaleBiasAdjustment` from `@flighthq/adjustments`.
   */
  addColorAdjustment(adjustment: Adjustment | AdjustmentRaw): void {
    addNodeColorAdjustment(this.raw, adjustment instanceof Entity ? adjustment.raw : adjustment);
  }

  /**
   * Determines whether the specified scene node is a child of the
   * NodeContainer instance or the instance itself.
   **/
  containsChild(child: Node | Readonly<NodeRaw<any>>): boolean {
    return containsNodeChild(this.raw, child instanceof Entity ? child.raw : child);
  }

  defaultRuntimeCanAddChild(_child: Node | NodeRaw<any>): boolean {
    return defaultNodeRuntimeCanAddChild(this.raw, _child instanceof Entity ? _child.raw : _child);
  }

  /**
   * Detaches `target` from its parent, recursively removes all descendants, and clears the
   * `nodeSignals` and `interactionSignals` registries so the node becomes eligible for garbage
   * collection. After disposal, `target` must not be added to a graph.
   *
   * Nodes in this package own no non-GC resources (GPU textures, native handles); therefore no
   * `destroyNode` counterpart exists at this tier. Higher-level packages that attach non-GC
   * resources (render proxies, GPU textures) should call `disposeNode` first and then release those
   * resources themselves.
   */
  dispose(): void {
    disposeNode(this.raw);
  }

  /**
   * Finds the first descendant of `source` (depth-first pre-order) with the given `name`. Searches
   * the full subtree recursively, unlike `getNodeChildByName` which only checks direct children.
   * Returns `null` if no descendant matches.
   */
  findByName(name: string): Node | null {
    const raw = findNodeByName(this.raw, name);
    return raw === null || raw === undefined ? raw : Node.from(raw);
  }

  /**
   * Walks upward from `source` toward the root, calling `callback` for each ancestor. If `callback`
   * returns `false`, the walk stops early. The source node itself is not visited.
   */
  forEachAncestor(callback: (node: NodeRaw<any>) => boolean | void): void {
    forEachNodeAncestor(this.raw, callback);
  }

  /**
   * Calls `callback` for each direct child of `source` in index order (back to front).
   * Stops early if `callback` returns `false`.
   */
  forEachChild(callback: (child: NodeRaw<any>, index: number) => boolean | void): void {
    forEachNodeChild(this.raw, callback);
  }

  /**
   * Calls `callback` for every descendant of `source` in depth-first pre-order. Unlike
   * `walkNodeDescendants`, this variant never stops early — every descendant is visited regardless
   * of the callback's return value.
   */
  forEachDescendant(callback: (node: NodeRaw<any>) => void): void {
    forEachNodeDescendant(this.raw, callback);
  }

  /**
   * Returns the child scene node instance that exists at the specified
   * index.
   **/
  getChildAt(index: number): Node | null {
    const raw = getNodeChildAt(this.raw, index);
    return raw === null || raw === undefined ? raw : Node.from(raw);
  }

  /**
   * Returns the child scene node that exists with the specified name. If
   * more that one child scene node has the specified name, the method
   * returns the first object found.
   **/
  getChildByName(name: string): Node | null {
    const raw = getNodeChildByName(this.raw, name);
    return raw === null || raw === undefined ? raw : Node.from(raw);
  }

  /**
   * Returns the index position of a `child` Node instance.
   **/
  getChildIndex(child: Node | Readonly<NodeRaw<any>>): number {
    return getNodeChildIndex(this.raw, child instanceof Entity ? child.raw : child);
  }

  /**
   * Returns the lowest common ancestor of `a` and `b`, or `null` if they share no common ancestor.
   * If one node is an ancestor of the other, that ancestor is returned.
   */
  getCommonAncestor(b: Node | Readonly<NodeRaw<any>>): Node | null {
    const raw = getNodeCommonAncestor(this.raw, b instanceof Entity ? b.raw : b);
    return raw === null || raw === undefined ? raw : Node.from(raw);
  }

  invalidate(): void {
    invalidateNode(this.raw);
  }

  /**
   * Target object's appearance changed (excluding transforms).
   */
  invalidateAppearance(): void {
    invalidateNodeAppearance(this.raw);
  }

  /**
   * Target object's own dimensions (not including children) changed.
   */
  invalidateLocalBounds(): void {
    invalidateNodeLocalBounds(this.raw);
  }

  /**
   * Target object's own drawable surface changed (the rasterizable payload — shape commands, text,
   * pixels — not its children and not how it is composited). Renderers re-rasterize on this; the walk
   * and render caches re-examine the node. Distinct from appearance (compositing) and bounds (extent).
   */
  invalidateLocalContent(): void {
    invalidateNodeLocalContent(this.raw);
  }

  /**
   * Target object's own transform (x, y, rotation, scaleX, scaleY, skewX, skewY, or pivot) changed.
   */
  invalidateLocalTransform(): void {
    invalidateNodeLocalTransform(this.raw);
  }

  /**
   * Target object's parent changed.
   */
  invalidateParentReference(): void {
    invalidateNodeParentReference(this.raw);
  }

  /**
   * Target object's visual output changed (appearance or local transform).
   * Use this when animating properties like alpha, x, y, scaleX, scaleY, rotation.
   */
  invalidateRender(): void {
    invalidateNodeRender(this.raw);
  }

  /**
   * Target object's child bounds have changed. Invalidates the target and every ancestor whose
   * aggregate world bounds include it.
   */
  invalidateWorldBounds(): void {
    invalidateNodeWorldBounds(this.raw);
  }

  /**
   * Returns `true` if `ancestor` is the same node as `descendant` or is located above
   * `descendant` in the hierarchy.
   */
  isAncestorOf(descendant: Node | Readonly<NodeRaw<any>>): boolean {
    return isNodeAncestorOf(this.raw, descendant instanceof Entity ? descendant.raw : descendant);
  }

  /**
   * Removes the specified `child` Node instance from the
   * child list of the Node instance. The `parent`
   * property of the removed child is set to `null` , and the object
   * is garbage collected if no other references to the child exist. The index
   * positions of any scene nodes above the child in the
   * Node are decreased by 1.
   **/
  removeChild(child: Node | NodeRaw<any>): void {
    removeNodeChild(this.raw, child instanceof Entity ? child.raw : child);
  }

  /**
   * Removes a child Node from the specified `index`
   * position in the child list of the Node. The
   * `parent` property of the removed child is set to
   * `null`, and the object is garbage collected if no other
   * references to the child exist. The index positions of any scene nodes
   * above the child in the Node are decreased by 1.
   **/
  removeChildAt(index: number): Node | null {
    const raw = removeNodeChildAt(this.raw, index);
    return raw === null || raw === undefined ? raw : Node.from(raw);
  }

  /**
   * Removes all `child` Node instances from the child list of the Node
   * instance. The `parent` property of the removed children is set to `null`, and the objects are
   * garbage collected if no other references to the children exist.
   **/
  removeChildren(beginIndex?: number, endIndex?: number): void {
    removeNodeChildren(this.raw, beginIndex, endIndex);
  }

  /**
   * Replaces `oldChild` with `newChild` at the same index position in `target`'s children. If
   * `oldChild` is not a child of `target`, this is a no-op. If `newChild` is already a child of
   * `target`, it is moved to `oldChild`'s index.
   */
  replaceChild(oldChild: Node | NodeRaw<any>, newChild: Node | NodeRaw<any>): void {
    replaceNodeChild(
      this.raw,
      oldChild instanceof Entity ? oldChild.raw : oldChild,
      newChild instanceof Entity ? newChild.raw : newChild,
    );
  }

  /**
   * Changes the position of an existing child in the scene node container.
   * This affects the layering of child objects.
   **/
  setChildIndex(child: Node | NodeRaw<any>, index: number): void {
    setNodeChildIndex(this.raw, child instanceof Entity ? child.raw : child, index);
  }

  /**
   * Replaces the complete stack with one tint adjustment by `tint`, a packed 0xRRGGBBAA color
   * (build one with `packColor` or `packOpaqueColor` from `@flighthq/color`).
   */
  setColorAdjustmentsTint(tint: number): void {
    setNodeColorAdjustmentsTint(this.raw, tint);
  }

  /**
   * Swaps the z-order (front-to-back order) of the two specified child
   * objects. All other child objects in the scene node container remain in
   * the same index positions.
   **/
  swapChildren(child1: Node | NodeRaw<any>, child2: Node | NodeRaw<any>): void {
    swapNodeChildren(
      this.raw,
      child1 instanceof Entity ? child1.raw : child1,
      child2 instanceof Entity ? child2.raw : child2,
    );
  }

  /**
   * Swaps the z-order (front-to-back order) of the child objects at the two
   * specified index positions in the child list. All other child objects in
   * the scene node container remain in the same index positions.
   **/
  swapChildrenAt(index1: number, index2: number): void {
    swapNodeChildrenAt(this.raw, index1, index2);
  }

  /**
   * Walks the descendants of `source` in depth-first pre-order, calling `visit` for each node.
   * If `visit` returns `false`, the walk stops early (neither the current node's subtree nor any
   * remaining siblings are visited). Returns `true` if the walk completed without early termination,
   * `false` if it was cut short.
   */
  walkDescendants(visit: NodeDescendantVisitor<any>): boolean {
    return walkNodeDescendants(this.raw, visit);
  }
}
