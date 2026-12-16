import type {
  Command as CommandRaw,
  CommandBinding,
  CommandBindingTable as CommandBindingTableRaw,
  CommandHistory as CommandHistoryRaw,
} from '@flighthq/command/contract';
import {
  abortCommandTransaction,
  beginCommandTransaction,
  canRedoCommand,
  canUndoCommand,
  clearCommandHistory,
  createCommandHistory,
  enableCommandHistorySignals,
  endCommandTransaction,
  getCommandBinding,
  getCommandHistoryEntries,
  getCommandHistoryIndex,
  getCommandHistoryRedoLabel,
  getCommandHistorySignals,
  getCommandHistoryUndoLabel,
  hasCommandBinding,
  isCommandTransactionOpen,
  notifyCommandHistoryChanged,
  redoCommand,
  registerCommandBinding,
  registerDefaultCommandBindings,
  undoCommand,
} from '@flighthq/command/contract';
import type { Kind } from '@flighthq/entity/contract';
import type { Signal } from '@flighthq/signals/contract';

import { CommandBindingTable } from './commandBindingTable.ts';
import { Entity, getEntityWrapperAs } from './entity.ts';

export class CommandHistory extends Entity {
  declare readonly raw: CommandHistoryRaw;

  constructor(raw: CommandHistoryRaw = createCommandHistory()) {
    super(raw);
  }

  static create(maxSize?: number): CommandHistory {
    return new CommandHistory(createCommandHistory(maxSize));
  }

  static override from(raw: CommandHistoryRaw): CommandHistory {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new CommandHistory(raw);
    if (wrapper instanceof CommandHistory) return wrapper;
    throw new TypeError('Cannot create CommandHistory: the entity already has a different wrapper');
  }

  get bindings(): CommandBindingTable {
    const raw = this.raw.bindings;
    return CommandBindingTable.from(raw);
  }

  set bindings(value: CommandBindingTable | CommandBindingTableRaw) {
    this.raw.bindings = value instanceof Entity ? value.raw : value;
  }

  get entries(): CommandRaw[] {
    return this.raw.entries;
  }

  set entries(value: CommandRaw[]) {
    this.raw.entries = value;
  }

  get index(): number {
    return this.raw.index;
  }

  set index(value: number) {
    this.raw.index = value;
  }

  get maxSize(): number {
    return this.raw.maxSize;
  }

  set maxSize(value: number) {
    this.raw.maxSize = value;
  }

  get onChange(): Signal<void> | null {
    return this.raw.onChange;
  }

  set onChange(value: Signal<void> | null) {
    this.raw.onChange = value;
  }

  /** The label of the entry redo would re-apply, or null. */
  get redoLabel(): string | null {
    return getCommandHistoryRedoLabel(this.raw);
  }

  /** The change signal if one was enabled, else null. Never allocates. */
  get signals(): Signal<void> | null {
    return getCommandHistorySignals(this.raw);
  }

  get transactionDepth(): number {
    return this.raw.transactionDepth;
  }

  set transactionDepth(value: number) {
    this.raw.transactionDepth = value;
  }

  get transactionIndex(): number {
    return this.raw.transactionIndex;
  }

  set transactionIndex(value: number) {
    this.raw.transactionIndex = value;
  }

  get transactionLabel(): string | null {
    return this.raw.transactionLabel;
  }

  set transactionLabel(value: string | null) {
    this.raw.transactionLabel = value;
  }

  /** The label of the entry undo would reverse, or null. */
  get undoLabel(): string | null {
    return getCommandHistoryUndoLabel(this.raw);
  }

  abortTransaction(): boolean {
    return abortCommandTransaction(this.raw);
  }

  beginTransaction(label: string): void {
    beginCommandTransaction(this.raw, label);
  }

  /** Whether there is an applied entry to reverse. */
  canRedo(): boolean {
    return canRedoCommand(this.raw);
  }

  /** Whether there is a reversed entry ahead of the cursor to re-apply. */
  canUndo(): boolean {
    return canUndoCommand(this.raw);
  }

  clear(): void {
    clearCommandHistory(this.raw);
  }

  enableSignals(): Signal<void> {
    return enableCommandHistorySignals(this.raw);
  }

  endTransaction(): boolean {
    return endCommandTransaction(this.raw);
  }

  /** The binding registered for `kind`, or `null` when nothing is. */
  getBinding(kind: Kind): CommandBinding | null {
    return getCommandBinding(this.raw, kind);
  }

  /** Every entry, oldest first, including the reversed ones ahead of the cursor. */
  getEntries(): readonly CommandRaw[] {
    return getCommandHistoryEntries(this.raw);
  }

  /** The count of applied entries — entries before it are applied, entries from it on are redoable. */
  getIndex(): number {
    return getCommandHistoryIndex(this.raw);
  }

  hasBinding(kind: Kind): boolean {
    return hasCommandBinding(this.raw, kind);
  }

  /** Whether a bracket is currently open. */
  isTransactionOpen(): boolean {
    return isCommandTransactionOpen(this.raw);
  }

  notifyChanged(): void {
    notifyCommandHistoryChanged(this.raw);
  }

  redo(): boolean {
    return redoCommand(this.raw);
  }

  registerBinding(kind: Kind, binding: CommandBinding): void {
    registerCommandBinding(this.raw, kind, binding);
  }

  registerDefaultBindings(): void {
    registerDefaultCommandBindings(this.raw);
  }

  /** Reverses the most recently applied entry. */
  undo(): boolean {
    return undoCommand(this.raw);
  }
}
