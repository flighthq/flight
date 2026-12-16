import type {
  Node as NodeRaw,
  NodeOrderList as NodeOrderListRaw,
  NodeOrderListEntryVisitor,
} from '@flighthq/node/contract';
import {
  addNodeOrderListEntry,
  applyNodeOrderList,
  clearNodeOrderList,
  createNodeOrderList,
  disposeNodeOrderList,
  forEachNodeOrderListEntry,
  getNodeOrderListEntrySortKey,
  hasNodeOrderListEntry,
  removeNodeOrderListEntry,
  setNodeOrderListEntry,
  setNodeOrderListEntryAbove,
  setNodeOrderListEntryBelow,
  setNodeOrderListFromNodeChildren,
  swapNodeOrderListEntries,
} from '@flighthq/node/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';
import type { Node } from './node.ts';

export class NodeOrderList extends Entity {
  declare readonly raw: NodeOrderListRaw<any>;

  constructor(raw: NodeOrderListRaw<any> = createNodeOrderList()) {
    super(raw);
  }

  static create(): NodeOrderList {
    return new NodeOrderList(createNodeOrderList());
  }

  static override from(raw: NodeOrderListRaw<any>): NodeOrderList {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new NodeOrderList(raw);
    if (wrapper instanceof NodeOrderList) return wrapper;
    throw new TypeError('Cannot create NodeOrderList: the entity already has a different wrapper');
  }

  get entryCount(): number {
    return this.raw.entryCount;
  }

  set entryCount(value: number) {
    this.raw.entryCount = value;
  }

  get nodes(): NodeOrderListRaw<any>['nodes'] {
    return this.raw.nodes;
  }

  set nodes(value: NodeOrderListRaw<any>['nodes']) {
    this.raw.nodes = value;
  }

  get sortKeys(): number[] {
    return this.raw.sortKeys;
  }

  set sortKeys(value: number[]) {
    this.raw.sortKeys = value;
  }

  /**
   * Appends one entry to the list's valid window. Capacity past `entryCount` is reused, so a list
   * refilled every frame allocates only while it is growing. This does not check whether `node` is
   * already entered — it is the O(1) bulk-fill verb. Use setNodeOrderListEntry to re-key a node that may
   * already be present; a node entered twice resolves to its last entry.
   */
  addEntry(node: Node | NodeRaw<any>, sortKey: number): void {
    addNodeOrderListEntry(this.raw, node instanceof Entity ? node.raw : node, sortKey);
  }

  /**
   * Reorders `target`'s children so the list's members sit in ascending sort-key order, and does nothing
   * else. This owns order, never membership: members are permuted among the slots they already occupy, so
   * a child the list does not name never moves, not by one index. Entries that are not currently children
   * of `target` — including ones attached to a different parent — are ignored rather than attached, which
   * makes the call a no-op once the caller has detached every member.
   *
   * Because slots are preserved rather than compacted, a foreign child sitting between two members stays
   * between them; no sort key moves a member past it. Contiguity comes from parenting, relative order
   * from the list.
   *
   * Children are written in place rather than routed through setNodeChildIndex: every member is already a
   * child of `target`, so no parent pointer or parentReferenceId changes, and the whole permutation stamps
   * `childrenId` once instead of once per moved node.
   */
  apply(target: Node | NodeRaw<any>): void {
    applyNodeOrderList(target instanceof Entity ? target.raw : target, this.raw);
  }

  /**
   * Empties the valid window without releasing capacity, so the next fill reuses the arrays. Entries past
   * `entryCount` keep their node references; use disposeNodeOrderList to drop them.
   */
  clear(): void {
    clearNodeOrderList(this.raw);
  }

  /**
   * Empties the list and releases its node references, so a long-lived list stops holding nodes reachable.
   * The list stays usable; this is the teardown counterpart to clearNodeOrderList, which deliberately
   * retains both capacity and the references past the window for reuse.
   */
  dispose(): void {
    disposeNodeOrderList(this.raw);
  }

  /**
   * Calls `callback` for each entry in the order the entries were added, which is not the order they
   * resolve to. Stops early if `callback` returns `false`.
   */
  forEachEntry(callback: NodeOrderListEntryVisitor<any>): void {
    forEachNodeOrderListEntry(this.raw, callback);
  }

  /**
   * Returns the sort key `node` is entered with, or `null` when it has no entry. Null rather than -1
   * because every finite number, negative included, is a legal sort key.
   */
  getEntrySortKey(node: Node | Readonly<NodeRaw<any>>): number | null {
    return getNodeOrderListEntrySortKey(this.raw, node instanceof Entity ? node.raw : node);
  }

  hasEntry(node: Node | Readonly<NodeRaw<any>>): boolean {
    return hasNodeOrderListEntry(this.raw, node instanceof Entity ? node.raw : node);
  }

  /**
   * Removes `node`'s entry, returning whether one was found. Entries after it shift down rather than
   * being back-filled from the end: entry position breaks ties between equal sort keys, so preserving it
   * is part of the contract, not an implementation detail.
   */
  removeEntry(node: Node | Readonly<NodeRaw<any>>): boolean {
    return removeNodeOrderListEntry(this.raw, node instanceof Entity ? node.raw : node);
  }

  /**
   * Enters `node` at `sortKey`, replacing its existing entry in place if it has one. This is the verb for
   * incremental re-keying: unlike addNodeOrderListEntry it never grows the list with a second entry for
   * the same node, at the cost of a scan.
   */
  setEntry(node: Node | NodeRaw<any>, sortKey: number): void {
    setNodeOrderListEntry(this.raw, node instanceof Entity ? node.raw : node, sortKey);
  }

  /**
   * Enters `node` so it resolves immediately above `target` — drawn after it, in front of it. Does
   * nothing when `target` has no entry, since there is nothing to be above.
   *
   * Placement is exact rather than a midpoint between neighbouring keys: `node` takes `target`'s own sort
   * key and its entry is positioned just after `target`'s, so the equal-key tie-break separates the two.
   * That holds however tightly packed the surrounding keys are, and repeated placement never exhausts
   * float precision the way bisection does.
   */
  setEntryAbove(node: Node | NodeRaw<any>, target: Node | Readonly<NodeRaw<any>>): void {
    setNodeOrderListEntryAbove(
      this.raw,
      node instanceof Entity ? node.raw : node,
      target instanceof Entity ? target.raw : target,
    );
  }

  /**
   * Enters `node` so it resolves immediately below `target` — drawn before it, behind it. Does nothing
   * when `target` has no entry. The mirror of setNodeOrderListEntryAbove, placing `node`'s entry just
   * before `target`'s at the same sort key.
   */
  setEntryBelow(node: Node | NodeRaw<any>, target: Node | Readonly<NodeRaw<any>>): void {
    setNodeOrderListEntryBelow(
      this.raw,
      node instanceof Entity ? node.raw : node,
      target instanceof Entity ? target.raw : target,
    );
  }

  /**
   * Refills the list from `source`'s current children, each entered at its own child index. This is the
   * inverse of applyNodeOrderList: capture what is there, edit it with the *Above/*Below/swap verbs, then
   * apply it back. Any previous contents are discarded.
   */
  setFromNodeChildren(source: Node | Readonly<NodeRaw<any>>): void {
    setNodeOrderListFromNodeChildren(this.raw, source instanceof Entity ? source.raw : source);
  }

  /**
   * Exchanges the sort keys of two entered nodes, the way a display list swaps two depths. Does nothing
   * unless both nodes have entries. Entry positions are left alone, so a tie between the two resolves the
   * same way afterwards as before.
   */
  swapEntries(nodeA: Node | Readonly<NodeRaw<any>>, nodeB: Node | Readonly<NodeRaw<any>>): void {
    swapNodeOrderListEntries(
      this.raw,
      nodeA instanceof Entity ? nodeA.raw : nodeA,
      nodeB instanceof Entity ? nodeB.raw : nodeB,
    );
  }
}
