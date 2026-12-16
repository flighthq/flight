import type {
  HostPrintCapability,
  PrintJob as PrintJobRaw,
  PrintJobStatus,
  PrintPage as PrintPageRaw,
} from '@flighthq/print/contract';
import {
  addPrintJobPage,
  createPrintJob,
  getPrintJobPage,
  getPrintJobPageCount,
  submitPrintJob,
} from '@flighthq/print/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';
import { PrintPage } from './printPage.ts';

export class PrintJob extends Entity {
  declare readonly raw: PrintJobRaw;

  constructor(raw: PrintJobRaw) {
    super(raw);
  }

  static createPrintJob(title: string, paperWidthMm: number, paperHeightMm: number): PrintJob | null {
    const raw = createPrintJob(title, paperWidthMm, paperHeightMm);
    return raw === null || raw === undefined ? raw : PrintJob.from(raw);
  }

  static override from(raw: PrintJobRaw): PrintJob {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new PrintJob(raw);
    if (wrapper instanceof PrintJob) return wrapper;
    throw new TypeError('Cannot create PrintJob: the entity already has a different wrapper');
  }

  get pageCount(): number {
    return getPrintJobPageCount(this.raw);
  }

  get pages(): PrintPageRaw[] {
    return this.raw.pages;
  }

  get paperHeightMm(): number {
    return this.raw.paperHeightMm;
  }

  set paperHeightMm(value: number) {
    this.raw.paperHeightMm = value;
  }

  get paperWidthMm(): number {
    return this.raw.paperWidthMm;
  }

  set paperWidthMm(value: number) {
    this.raw.paperWidthMm = value;
  }

  get title(): string {
    return this.raw.title;
  }

  set title(value: string) {
    this.raw.title = value;
  }

  /** Appends a retained page in print order. It shares the caller's rendered pixels. */
  addPage(page: PrintPage | Readonly<PrintPageRaw>): void {
    addPrintJobPage(this.raw, page instanceof Entity ? page.raw : page);
  }

  getPage(index: number): PrintPage | null {
    const raw = getPrintJobPage(this.raw, index);
    return raw === null || raw === undefined ? raw : PrintPage.from(raw);
  }

  submit(host: Readonly<HostPrintCapability> | null | undefined): PrintJobStatus {
    return submitPrintJob(host, this.raw);
  }
}
