//! flight-compiler: rust-only

use std::sync::Arc;

use flight_entity::{FlightError, FlightErrorKind, Unknown};

use crate::_font_face_load::*;
use crate::font_resource_from::*;
use crate::types::*;

async fn load_fetched_font_face(
    host_font_loading: &HostFontLoadingCapability,
    host_font_url_fetch: &HostFontUrlFetchCapability,
    family: &str,
    url: &str,
) -> Result<Arc<FontFace>, Unknown> {
    let bytes = (host_font_url_fetch.fetch_font_url)(url).await?;
    return _load_font_face_from_bytes(host_font_loading, family, &bytes).await;
}

/// Loads one URL source and attaches its face only after loading and registration finish. With a
/// fetch capability the URL is fetched to bytes and loaded as a byte source; without one the
/// loader's own URL handling is used, exactly as `load_font_resource_from_url`.
pub async fn load_font_resource_from_url_with_fetch(
    host_font_loading: &HostFontLoadingCapability,
    host_font_url_fetch: Option<&HostFontUrlFetchCapability>,
    out: &mut FontResource,
    url: &str,
) -> Result<(), Unknown> {
    let Some(host_font_url_fetch) = host_font_url_fetch else {
        return load_font_resource_from_url(host_font_loading, out, url).await;
    };
    let face =
        load_fetched_font_face(host_font_loading, host_font_url_fetch, &out.family, url).await?;
    out.face = Some(face);
    return Ok(());
}

/// Loads the first source of an ordered list that fetches and loads, and attaches its face only
/// after loading and registration finish. With a fetch capability each source is fetched to bytes
/// in list order; a source whose fetch or load rejects falls back to the next, and when every
/// source rejects the last rejection is returned. Without one the loader receives the composed
/// source list, exactly as `load_font_resource_from_urls`. An empty list rejects with a
/// `SyntaxError`, as an empty CSS `src` does.
pub async fn load_font_resource_from_urls_with_fetch(
    host_font_loading: &HostFontLoadingCapability,
    host_font_url_fetch: Option<&HostFontUrlFetchCapability>,
    out: &mut FontResource,
    sources: &[FontUrl],
) -> Result<(), Unknown> {
    let Some(host_font_url_fetch) = host_font_url_fetch else {
        return load_font_resource_from_urls(host_font_loading, out, sources).await;
    };
    let mut rejection: Option<Unknown> = None;
    for source in sources {
        match load_fetched_font_face(
            host_font_loading,
            host_font_url_fetch,
            &out.family,
            &source.url,
        )
        .await
        {
            Ok(face) => {
                out.face = Some(face);
                return Ok(());
            }
            Err(error) => rejection = Some(error),
        }
    }
    return Err(rejection.unwrap_or_else(|| {
        return Some(Arc::new(FlightError {
            kind: FlightErrorKind::SyntaxError,
            message: "a font URL source list needs at least one source".to_string(),
        }));
    }));
}
