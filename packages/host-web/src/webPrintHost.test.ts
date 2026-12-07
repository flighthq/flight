import {
  PrintJobStatus,
  addPrintJobPage,
  createPrintJob,
  createPrintPage,
  submitPrintJob,
} from '@flighthq/print/contract';
import { afterEach, describe, expect, it, vi } from 'vitest';

import { createWebPrintCapability } from './webPrintHost.ts';

afterEach(() => {
  vi.restoreAllMocks();
  document.querySelectorAll('iframe').forEach((frame) => frame.remove());
});

describe('createWebPrintCapability', () => {
  it('reports absence without a document window', () => {
    expect(createWebPrintCapability(document.implementation.createHTMLDocument())).toBeNull();
  });

  it('copies the page views in order into an isolated print document and releases it', () => {
    const append = document.body.append.bind(document.body);
    const rendered: number[][] = [];
    const print = vi.fn();
    vi.spyOn(document.body, 'append').mockImplementation((...nodes) => {
      append(...nodes);
      const node = nodes[0];
      if (!(node instanceof HTMLIFrameElement)) return;
      const view = node.contentWindow;
      expect(view).not.toBeNull();
      if (view === null) return;
      Object.defineProperty(view, 'print', { value: print });
      const canvasType = node.contentDocument?.createElement('canvas').constructor;
      expect(canvasType).toBeDefined();
      if (canvasType === undefined) return;
      Object.defineProperty(canvasType.prototype, 'getContext', {
        configurable: true,
        value: () => ({
          createImageData(width: number, height: number) {
            return { data: new Uint8ClampedArray(width * height * 4) };
          },
          putImageData(image: ImageData) {
            rendered.push(Array.from(image.data));
          },
        }),
      });
    });

    const capability = createWebPrintCapability(document);
    const job = createPrintJob('Selected pages', 210, 297)!;
    const backing = new Uint8Array([9, 255, 0, 0, 255, 0, 255, 0, 255]);
    addPrintJobPage(job, createPrintPage(backing.subarray(1, 5), 1, 1)!);
    addPrintJobPage(job, createPrintPage(backing.subarray(5), 1, 1)!);
    expect(submitPrintJob(capability, job)).toBe(PrintJobStatus.Submitted);
    expect(print).toHaveBeenCalledTimes(1);
    expect(rendered).toEqual([
      [255, 0, 0, 255],
      [0, 255, 0, 255],
    ]);
    const frame = document.querySelector('iframe');
    expect(frame?.contentDocument?.title).toBe('Selected pages');
    expect(frame?.contentDocument?.body.querySelectorAll('section canvas')).toHaveLength(2);
    expect(frame?.contentDocument?.head.textContent).toContain('size: 210mm 297mm');
    frame?.contentWindow?.dispatchEvent(new Event('afterprint'));
    expect(frame?.isConnected).toBe(false);
  });
});
