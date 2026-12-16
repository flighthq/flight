import type {
  GuiDialog as GuiDialogRaw,
  GuiDialogCloseResult,
  GuiDialogEntry,
  GuiDialogOptions,
  GuiDialogSignals,
} from '@flighthq/gui/contract';
import {
  closeGuiDialog,
  createGuiDialog,
  disposeGuiDialog,
  enqueueGuiDialog,
  getActiveGuiDialogEntry,
  getGuiDialogEntries,
  getGuiDialogSignals,
  removeGuiDialogEntry,
} from '@flighthq/gui/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';

export class GuiDialog extends Entity {
  declare readonly raw: GuiDialogRaw;

  constructor(raw: GuiDialogRaw = createGuiDialog()) {
    super(raw);
  }

  static create(options?: Readonly<GuiDialogOptions>): GuiDialog {
    return new GuiDialog(createGuiDialog(options));
  }

  static override from(raw: GuiDialogRaw): GuiDialog {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new GuiDialog(raw);
    if (wrapper instanceof GuiDialog) return wrapper;
    throw new TypeError('Cannot create GuiDialog: the entity already has a different wrapper');
  }

  get activeEntry(): Readonly<GuiDialogEntry> | null {
    return getActiveGuiDialogEntry(this.raw);
  }

  get signals(): Readonly<GuiDialogSignals> {
    return getGuiDialogSignals(this.raw);
  }

  close(result: Readonly<GuiDialogCloseResult>): boolean {
    return closeGuiDialog(this.raw, result);
  }

  dispose(): void {
    disposeGuiDialog(this.raw);
  }

  enqueue(entry: Readonly<GuiDialogEntry>): boolean {
    return enqueueGuiDialog(this.raw, entry);
  }

  getEntries(out?: Array<Readonly<GuiDialogEntry>>): Array<Readonly<GuiDialogEntry>> {
    return getGuiDialogEntries(this.raw, out);
  }

  removeEntry(id: string): boolean {
    return removeGuiDialogEntry(this.raw, id);
  }
}
