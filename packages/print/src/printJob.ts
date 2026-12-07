import { explainHostCapabilitySlot } from '@flighthq/host/contract';
import type { HostCapabilityExplanation } from '@flighthq/host/contract';

export interface PrintPage {
  readonly height: number;
  readonly pixels: ArrayBufferView;
  readonly width: number;
}

export interface PrintJob {
  readonly pages: PrintPage[];
  paperHeightMm: number;
  paperWidthMm: number;
  title: string;
}

export interface HostPrintCapability {
  submitPrintJob(job: Readonly<PrintJob>): PrintJobStatus;
}

/** Submitted indicates the host accepted the job for presentation to the user. */
export const PrintJobStatus = {
  InvalidJob: 0,
  Submitted: 1,
  CapabilityUnavailable: 2,
  Failed: 3,
} as const;

export type PrintJobStatus = (typeof PrintJobStatus)[keyof typeof PrintJobStatus];

/** Appends a retained page in print order. It shares the caller's rendered pixels. */
export function addPrintJobPage(job: PrintJob, page: Readonly<PrintPage>): void {
  job.pages.push(page);
}

export function createPrintJob(title: string, paperWidthMm: number, paperHeightMm: number): PrintJob | null {
  if (!isPaperSizeValid(paperWidthMm, paperHeightMm)) return null;
  return { pages: [], paperHeightMm, paperWidthMm, title };
}

/** Creates a page from tightly packed, unpremultiplied RGBA8 pixels. */
export function createPrintPage(pixels: ArrayBufferView, width: number, height: number): PrintPage | null {
  const page = { height, pixels, width };
  return isPrintPageValid(page) ? page : null;
}

export function explainHostPrintCapability(
  host: Readonly<HostPrintCapability> | null | undefined,
): HostCapabilityExplanation {
  return explainHostCapabilitySlot(
    'HostPrintCapability',
    'print',
    'job',
    host != null,
    'print jobs cannot be submitted',
    'supply a print capability from the host',
    [{ entryPoint: 'createWebPrintCapability', packageName: '@flighthq/host-web', platform: 'web' }],
  );
}

export function getPrintJobPage(job: Readonly<PrintJob>, index: number): PrintPage | null {
  return job.pages[index] ?? null;
}

export function getPrintJobPageCount(job: Readonly<PrintJob>): number {
  return job.pages.length;
}

export function getPrintPageHeight(page: Readonly<PrintPage>): number {
  return page.height;
}

export function getPrintPagePixels(page: Readonly<PrintPage>): ArrayBufferView {
  return page.pixels;
}

export function getPrintPageWidth(page: Readonly<PrintPage>): number {
  return page.width;
}

export function submitPrintJob(
  host: Readonly<HostPrintCapability> | null | undefined,
  job: Readonly<PrintJob>,
): PrintJobStatus {
  if (
    job.pages.length === 0 ||
    !isPaperSizeValid(job.paperWidthMm, job.paperHeightMm) ||
    !job.pages.every(isPrintPageValid)
  ) {
    return PrintJobStatus.InvalidJob;
  }
  return host?.submitPrintJob(job) ?? PrintJobStatus.CapabilityUnavailable;
}

function isPaperSizeValid(width: number, height: number): boolean {
  return Number.isFinite(width) && Number.isFinite(height) && width > 0 && height > 0;
}

function isPrintPageValid(page: Readonly<PrintPage>): boolean {
  const { height, pixels, width } = page;
  return (
    Number.isInteger(width) &&
    width > 0 &&
    width <= 0xffff_ffff &&
    Number.isInteger(height) &&
    height > 0 &&
    height <= 0xffff_ffff &&
    Number.isSafeInteger(width * height * 4) &&
    pixels.byteLength === width * height * 4
  );
}
