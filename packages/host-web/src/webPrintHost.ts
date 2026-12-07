import { PrintJobStatus } from '@flighthq/print/contract';
import type { HostPrintCapability, PrintJob } from '@flighthq/print/contract';

/** Creates a print capability for this document. Each job uses its own isolated print frame. */
export function createWebPrintCapability(document: Document): HostPrintCapability | null {
  if (document.defaultView === null || typeof document.defaultView.print !== 'function') return null;
  let activeFrame: HTMLIFrameElement | null = null;
  return {
    submitPrintJob(job) {
      if (document.body === null) return PrintJobStatus.CapabilityUnavailable;
      activeFrame?.remove();
      const frame = document.createElement('iframe');
      frame.setAttribute('aria-hidden', 'true');
      frame.tabIndex = -1;
      frame.style.cssText = 'position:fixed; inset:0 auto auto 0; width:0; height:0; border:0;';
      document.body.append(frame);
      activeFrame = frame;
      const release = () => {
        if (activeFrame === frame) activeFrame = null;
        frame.remove();
      };
      try {
        const frameDocument = frame.contentDocument;
        const view = frame.contentWindow;
        if (
          frameDocument === null ||
          frameDocument.body === null ||
          view === null ||
          typeof view.print !== 'function'
        ) {
          release();
          return PrintJobStatus.CapabilityUnavailable;
        }
        if (!preparePrintDocument(frameDocument, job)) {
          release();
          return PrintJobStatus.Failed;
        }
        view.addEventListener('afterprint', release, { once: true });
        view.print();
        return PrintJobStatus.Submitted;
      } catch {
        release();
        return PrintJobStatus.Failed;
      }
    },
  };
}

function preparePrintDocument(document: Document, job: Readonly<PrintJob>): boolean {
  document.title = job.title;
  const style = document.createElement('style');
  const width = `${job.paperWidthMm}mm`;
  const height = `${job.paperHeightMm}mm`;
  style.textContent = `
    @page { size: ${width} ${height}; margin: 0; }
    html, body { margin: 0; padding: 0; }
    section { width: ${width}; height: ${height}; break-inside: avoid; }
    section + section { break-before: page; }
    canvas { width: 100%; height: 100%; object-fit: contain; display: block; }
  `;
  document.head.append(style);
  for (const page of job.pages) {
    const canvas = document.createElement('canvas');
    canvas.width = page.width;
    canvas.height = page.height;
    const context = canvas.getContext('2d');
    if (context === null) return false;
    const image = context.createImageData(page.width, page.height);
    image.data.set(new Uint8Array(page.pixels.buffer, page.pixels.byteOffset, page.pixels.byteLength));
    context.putImageData(image, 0, 0);
    const section = document.createElement('section');
    section.append(canvas);
    document.body.append(section);
  }
  return true;
}
