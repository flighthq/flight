import { describe, expect, it } from 'vitest';

import {
  PrintJobStatus,
  addPrintJobPage,
  createPrintJob,
  createPrintPage,
  explainHostPrintCapability,
  getPrintJobPage,
  getPrintJobPageCount,
  getPrintPageHeight,
  getPrintPagePixels,
  getPrintPageWidth,
  submitPrintJob,
} from './printJob.ts';

describe('addPrintJobPage', () => {
  it('appends the rendered pages in order', () => {
    const job = createPrintJob('Pages', 210, 297)!;
    const pixels = new Uint8Array(8);
    const wide = createPrintPage(pixels, 2, 1)!;
    const tall = createPrintPage(pixels, 1, 2)!;
    addPrintJobPage(job, wide);
    addPrintJobPage(job, tall);
    expect(job.pages).toEqual([wide, tall]);
  });
});

describe('createPrintJob', () => {
  it('stores the requested paper sizes and refuses invalid dimensions', () => {
    expect(createPrintJob('Pages', 210, 297)).toEqual({
      pages: [],
      paperHeightMm: 297,
      paperWidthMm: 210,
      title: 'Pages',
    });
    expect(createPrintJob('Invalid', 0, 297)).toBeNull();
  });
});

describe('createPrintPage', () => {
  it('accepts a byte view at an offset and refuses the wrong length', () => {
    const pixels = new Uint8Array(new ArrayBuffer(8), 4, 4);
    expect(createPrintPage(pixels, 1, 1)?.pixels).toBe(pixels);
    expect(createPrintPage(pixels, 1, 2)).toBeNull();
    expect(createPrintPage(pixels, 0, 0)).toBeNull();
  });
});

describe('explainHostPrintCapability', () => {
  it('reports the browser provider and the current capability absence', () => {
    expect(explainHostPrintCapability(null)).toMatchObject({
      backends: [{ entryPoint: 'createWebPrintCapability', packageName: '@flighthq/host-web', platform: 'web' }],
      group: 'print',
      isPresent: false,
      slot: 'job',
    });
  });
});

describe('getPrintJobPage', () => {
  it('returns a page at its position and null past the end', () => {
    const job = createPrintJob('Pages', 210, 297)!;
    const page = createPrintPage(new Uint8Array(4), 1, 1)!;
    addPrintJobPage(job, page);
    expect(getPrintJobPage(job, 0)).toEqual(page);
    expect(getPrintJobPage(job, 1)).toBeNull();
  });
});

describe('getPrintJobPageCount', () => {
  it('counts only explicitly added pages', () => {
    const job = createPrintJob('Pages', 210, 297)!;
    expect(getPrintJobPageCount(job)).toBe(0);
    addPrintJobPage(job, createPrintPage(new Uint8Array(4), 1, 1)!);
    expect(getPrintJobPageCount(job)).toBe(1);
  });
});

describe('getPrintPageHeight', () => {
  it('reads the rendered pixel height', () => {
    expect(getPrintPageHeight(createPrintPage(new Uint8Array(8), 1, 2)!)).toBe(2);
  });
});

describe('getPrintPagePixels', () => {
  it('retains the caller view', () => {
    const pixels = new Uint8ClampedArray(new ArrayBuffer(9), 1, 8);
    expect(getPrintPagePixels(createPrintPage(pixels, 1, 2)!)).toBe(pixels);
  });
});

describe('getPrintPageWidth', () => {
  it('reads the rendered pixel width', () => {
    expect(getPrintPageWidth(createPrintPage(new Uint8Array(8), 2, 1)!)).toBe(2);
  });
});

describe('PrintJobStatus', () => {
  it('distinguishes host absence and an invalid job', () => {
    expect(PrintJobStatus.CapabilityUnavailable).not.toBe(PrintJobStatus.InvalidJob);
  });
});

describe('submitPrintJob', () => {
  it('validates the pages and propagates the selected host status', () => {
    const job = createPrintJob('Pages', 210, 297)!;
    expect(submitPrintJob(null, job)).toBe(PrintJobStatus.InvalidJob);
    addPrintJobPage(job, createPrintPage(new Uint8Array(4), 1, 1)!);
    expect(submitPrintJob(null, job)).toBe(PrintJobStatus.CapabilityUnavailable);
    let submission: unknown;
    expect(
      submitPrintJob(
        {
          submitPrintJob(value) {
            submission = value;
            return PrintJobStatus.Submitted;
          },
        },
        job,
      ),
    ).toBe(PrintJobStatus.Submitted);
    expect(submission).toBe(job);
  });
});
