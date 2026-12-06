import { _loadFontFaceFromBytes } from './_fontFaceLoad.ts';
import { loadFontResourceFromUrl, loadFontResourceFromUrls } from './fontResourceFrom.ts';
import type { FontResource, FontUrl, HostFontLoadingCapability, HostFontUrlFetchCapability } from './types.ts';

// With a fetch capability each source is fetched to bytes in list order; a source whose fetch or
// load rejects falls back to the next, and when every source rejects the last rejection is thrown.
// An empty list throws a SyntaxError, as an empty CSS src does. Without one the loader receives the
// composed source list, exactly as loadFontResourceFromUrls.
export async function loadFontResourceFromUrlsWithFetch(
  hostFontLoading: Readonly<HostFontLoadingCapability>,
  hostFontUrlFetch: Readonly<HostFontUrlFetchCapability> | null,
  out: FontResource,
  sources: FontUrl[],
): Promise<FontResource> {
  if (hostFontUrlFetch === null) return loadFontResourceFromUrls(hostFontLoading, out, sources);
  if (sources.length === 0) throw new SyntaxError('a font URL source list needs at least one source');
  let rejection: unknown = null;
  for (const source of sources) {
    try {
      const face = await loadFetchedFontFace(hostFontLoading, hostFontUrlFetch, out.family, source.url);
      out.face = face;
      return out;
    } catch (error) {
      rejection = error;
    }
  }
  throw rejection;
}

// With a fetch capability the URL is fetched to bytes and loaded as a byte source; without one the
// loader's own URL handling is used, exactly as loadFontResourceFromUrl.
export async function loadFontResourceFromUrlWithFetch(
  hostFontLoading: Readonly<HostFontLoadingCapability>,
  hostFontUrlFetch: Readonly<HostFontUrlFetchCapability> | null,
  out: FontResource,
  url: string,
): Promise<FontResource> {
  if (hostFontUrlFetch === null) return loadFontResourceFromUrl(hostFontLoading, out, url);
  const face = await loadFetchedFontFace(hostFontLoading, hostFontUrlFetch, out.family, url);
  out.face = face;
  return out;
}

async function loadFetchedFontFace(
  hostFontLoading: Readonly<HostFontLoadingCapability>,
  hostFontUrlFetch: Readonly<HostFontUrlFetchCapability>,
  family: string,
  url: string,
): Promise<FontFace> {
  const bytes = await hostFontUrlFetch.fetchFontUrl(url);
  return _loadFontFaceFromBytes(hostFontLoading, family, bytes);
}
