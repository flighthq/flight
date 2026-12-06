import type { HostFontLoadingCapability, HostFontUrlFetchCapability } from './contract.ts';
import { createFontResource } from './fontResource.ts';
import { loadFontResourceFromUrlsWithFetch, loadFontResourceFromUrlWithFetch } from './fontResourceFromFetch.ts';

interface FontFaceConstruction {
  family: string;
  source: string | ArrayBuffer;
  instance: MockFontFace;
}

let constructions: FontFaceConstruction[];
let addMock = vi.fn<(face: FontFace) => void>();
let fetched: string[];
let hostFontLoading: HostFontLoadingCapability;
let hostFontUrlFetch: HostFontUrlFetchCapability;

// A face whose bytes start with 0xff fails to load, standing in for a malformed font.
class MockFontFace {
  load = vi.fn(() => {
    const malformed = this.source instanceof ArrayBuffer && new Uint8Array(this.source)[0] === 0xff;
    return malformed ? Promise.reject(new Error('malformed')) : Promise.resolve(undefined);
  });
  constructor(
    family: string,
    private readonly source: string | ArrayBuffer,
  ) {
    constructions.push({ family, source, instance: this });
  }
}

// Serves the URL's own UTF-8 bytes for URLs containing "good" (prefixed with 0xff when the URL also
// contains "broken") and rejects every other URL with its own message.
function fetchFontUrl(url: string): Promise<Uint8Array> {
  fetched.push(url);
  if (!url.includes('good')) return Promise.reject(new Error(url));
  const bytes = new TextEncoder().encode(url);
  return Promise.resolve(url.includes('broken') ? new Uint8Array([0xff, ...bytes]) : bytes);
}

function sourceText(source: string | ArrayBuffer): string {
  return new TextDecoder().decode(source as ArrayBuffer);
}

beforeEach(() => {
  constructions = [];
  fetched = [];
  addMock = vi.fn<(face: FontFace) => void>();
  vi.stubGlobal('FontFace', MockFontFace);
  hostFontLoading = {
    addFontFace: addMock,
    checkFontFace: vi.fn<(shorthand: string) => boolean>().mockReturnValue(false),
    loadFontFaces: vi.fn<(shorthand: string) => Promise<FontFace[]>>().mockResolvedValue([]),
    whenReady: vi.fn<() => Promise<void>>().mockResolvedValue(undefined),
  };
  hostFontUrlFetch = { fetchFontUrl };
});

afterEach(() => {
  vi.unstubAllGlobals();
  vi.restoreAllMocks();
});

describe('loadFontResourceFromUrlsWithFetch', () => {
  it('falls back past a rejected fetch in source order', async () => {
    const resource = createFontResource('Fetched');
    await loadFontResourceFromUrlsWithFetch(hostFontLoading, hostFontUrlFetch, resource, [
      { url: 'https://example.test/missing.woff2' },
      { url: 'https://example.test/good.ttf' },
      { url: 'https://example.test/good-unused.ttf' },
    ]);
    expect(fetched).toEqual(['https://example.test/missing.woff2', 'https://example.test/good.ttf']);
    expect(constructions).toHaveLength(1);
    expect(sourceText(constructions[0].source)).toBe('https://example.test/good.ttf');
    expect(addMock).toHaveBeenCalledOnce();
    expect(resource.face).toBe(constructions[0].instance);
  });

  it('falls back past a face that fails to load', async () => {
    const resource = createFontResource('Fetched');
    await loadFontResourceFromUrlsWithFetch(hostFontLoading, hostFontUrlFetch, resource, [
      { url: 'https://example.test/good-broken.ttf' },
      { url: 'https://example.test/good.ttf' },
    ]);
    expect(constructions).toHaveLength(2);
    expect(addMock).toHaveBeenCalledOnce();
    expect(addMock).toHaveBeenCalledWith(constructions[1].instance);
    expect(resource.face).toBe(constructions[1].instance);
  });

  it('throws the last rejection when every source rejects', async () => {
    const resource = createFontResource('Fetched');
    await expect(
      loadFontResourceFromUrlsWithFetch(hostFontLoading, hostFontUrlFetch, resource, [
        { url: 'https://example.test/first.woff2' },
        { url: 'https://example.test/second.ttf' },
      ]),
    ).rejects.toThrow('https://example.test/second.ttf');
    expect(fetched).toHaveLength(2);
    expect(resource.face).toBeNull();
    expect(addMock).not.toHaveBeenCalled();
  });

  it('rejects an empty source list as a SyntaxError', async () => {
    const resource = createFontResource('Fetched');
    await expect(loadFontResourceFromUrlsWithFetch(hostFontLoading, hostFontUrlFetch, resource, [])).rejects.toThrow(
      SyntaxError,
    );
    expect(fetched).toHaveLength(0);
    expect(constructions).toHaveLength(0);
    expect(resource.face).toBeNull();
  });

  it('keeps the composed loader source list without a fetch', async () => {
    const resource = createFontResource('Fetched');
    await loadFontResourceFromUrlsWithFetch(hostFontLoading, null, resource, [{ url: 'a.woff2' }, { url: 'b.ttf' }]);
    expect(constructions[0].source).toBe("url(a.woff2) format('woff2'), url(b.ttf) format('truetype')");
    expect(resource.face).toBe(constructions[0].instance);
  });
});

describe('loadFontResourceFromUrlWithFetch', () => {
  it('fetches the URL and attaches the registered byte face', async () => {
    const resource = createFontResource('Fetched');
    const result = await loadFontResourceFromUrlWithFetch(
      hostFontLoading,
      hostFontUrlFetch,
      resource,
      'https://example.test/good.ttf',
    );
    expect(result).toBe(resource);
    expect(fetched).toEqual(['https://example.test/good.ttf']);
    expect(constructions).toHaveLength(1);
    expect(constructions[0].family).toBe('Fetched');
    expect(sourceText(constructions[0].source)).toBe('https://example.test/good.ttf');
    expect(addMock).toHaveBeenCalledWith(constructions[0].instance);
    expect(resource.face).toBe(constructions[0].instance);
  });

  it('keeps the loader URL source without a fetch', async () => {
    const resource = createFontResource('Fetched');
    await loadFontResourceFromUrlWithFetch(hostFontLoading, null, resource, 'font.woff2');
    expect(constructions[0].source).toBe('url(font.woff2)');
    expect(resource.face).toBe(constructions[0].instance);
  });

  it('leaves the resource unchanged when the fetch rejects', async () => {
    const resource = createFontResource('Fetched');
    await expect(
      loadFontResourceFromUrlWithFetch(hostFontLoading, hostFontUrlFetch, resource, 'https://example.test/missing.ttf'),
    ).rejects.toThrow('https://example.test/missing.ttf');
    expect(resource.face).toBeNull();
    expect(constructions).toHaveLength(0);
    expect(addMock).not.toHaveBeenCalled();
  });
});
