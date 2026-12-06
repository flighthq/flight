//! flight-compiler: rust-only

use std::sync::{Arc, Mutex};

use flight_buffer::{
    ArrayBufferViewKind, create_array_buffer_from_bytes, create_array_buffer_view,
    get_array_buffer_storage,
};
use flight_entity::{FlightError, FlightErrorKind, Unknown};
use flight_font::contract::*;

use crate::support::*;

// A fetch that serves `bytes` for "good" URLs, rejects every other URL with its own message, and
// records each requested URL in order.
fn fetch() -> (HostFontUrlFetchCapability, Arc<Mutex<Vec<String>>>) {
    let requested = Arc::new(Mutex::new(Vec::new()));
    let record = requested.clone();
    let capability = HostFontUrlFetchCapability {
        fetch_font_url: Arc::new(move |url| {
            record.lock().unwrap().push(url.to_string());
            let url = url.to_string();
            return Box::pin(async move {
                if !url.contains("good") {
                    return Err(rejection(&url));
                }
                let bytes: Box<[u8]> = url.as_bytes().into();
                let length = bytes.len();
                let buffer = create_array_buffer_from_bytes(bytes);
                return Ok(create_array_buffer_view(
                    &buffer,
                    0,
                    length,
                    ArrayBufferViewKind::Uint8Array,
                )
                .unwrap());
            });
        }),
        provider: Arc::new(()) as flight_host::ProviderRef,
    };
    return (capability, requested);
}

fn rejection(message: &str) -> Unknown {
    return Some(Arc::new(FlightError {
        kind: FlightErrorKind::NotReadableError,
        message: message.to_string(),
    }));
}

fn rejection_message(error: &Unknown) -> String {
    return error
        .as_ref()
        .and_then(|value| value.downcast_ref::<FlightError>())
        .map(|error| error.message.clone())
        .unwrap();
}

fn source(url: &str) -> FontUrl {
    return FontUrl {
        format: None,
        url: url.to_string(),
    };
}

fn source_bytes(source: &FontFaceSource) -> Vec<u8> {
    let FontFaceSource::Data(data) = source else {
        panic!("expected a byte source");
    };
    let view = &data.value;
    let storage = get_array_buffer_storage(&view.buffer);
    let bytes = storage.read().unwrap();
    return bytes[view.byte_offset..view.byte_offset + view.byte_length].to_vec();
}

fn resource() -> FontResource {
    let mut resource = create_font_resource();
    resource.family = "Fetched".to_string();
    return resource;
}

mod load_font_resource_from_url_with_fetch {
    use super::*;

    #[test]
    fn fetches_the_url_and_attaches_the_registered_byte_face() {
        let (backend, record) = backend();
        let (fetch, requested) = fetch();
        let mut out = resource();
        block_on(load_font_resource_from_url_with_fetch(
            &backend,
            Some(&fetch),
            &mut out,
            "https://example.test/good.ttf",
        ))
        .unwrap();
        assert_eq!(
            *requested.lock().unwrap(),
            vec!["https://example.test/good.ttf"]
        );
        let constructions = record.constructions.lock().unwrap();
        assert_eq!(constructions.len(), 1);
        assert_eq!(constructions[0].0, "Fetched");
        assert_eq!(
            source_bytes(&constructions[0].1),
            b"https://example.test/good.ttf"
        );
        let attached = out.face.as_ref().unwrap();
        assert!(Arc::ptr_eq(attached, &constructions[0].2));
        assert!(Arc::ptr_eq(attached, &record.added.lock().unwrap()[0]));
    }

    #[test]
    fn keeps_the_loader_url_source_without_a_fetch() {
        let (backend, record) = backend();
        let mut out = resource();
        block_on(load_font_resource_from_url_with_fetch(
            &backend,
            None,
            &mut out,
            "font.woff2",
        ))
        .unwrap();
        let constructions = record.constructions.lock().unwrap();
        assert_eq!(
            constructions[0].1,
            FontFaceSource::Url(FontFaceSourceUrl {
                value: "url(font.woff2)".to_string()
            })
        );
        assert!(Arc::ptr_eq(out.face.as_ref().unwrap(), &constructions[0].2));
    }

    #[test]
    fn leaves_the_resource_unchanged_when_the_fetch_rejects() {
        let (backend, record) = backend();
        let (fetch, _) = fetch();
        let mut out = resource();
        let error = block_on(load_font_resource_from_url_with_fetch(
            &backend,
            Some(&fetch),
            &mut out,
            "https://example.test/missing.ttf",
        ))
        .unwrap_err();
        assert_eq!(
            rejection_message(&error),
            "https://example.test/missing.ttf"
        );
        assert!(out.face.is_none());
        assert!(record.constructions.lock().unwrap().is_empty());
        assert!(record.added.lock().unwrap().is_empty());
    }
}

mod load_font_resource_from_urls_with_fetch {
    use super::*;

    #[test]
    fn falls_back_past_a_rejected_fetch_in_source_order() {
        let (backend, record) = backend();
        let (fetch, requested) = fetch();
        let mut out = resource();
        let sources = [
            source("https://example.test/missing.woff2"),
            source("https://example.test/good.ttf"),
            source("https://example.test/good-unused.ttf"),
        ];
        block_on(load_font_resource_from_urls_with_fetch(
            &backend,
            Some(&fetch),
            &mut out,
            &sources,
        ))
        .unwrap();
        assert_eq!(
            *requested.lock().unwrap(),
            vec![
                "https://example.test/missing.woff2",
                "https://example.test/good.ttf"
            ]
        );
        let constructions = record.constructions.lock().unwrap();
        assert_eq!(constructions.len(), 1);
        assert_eq!(
            source_bytes(&constructions[0].1),
            b"https://example.test/good.ttf"
        );
        assert!(Arc::ptr_eq(out.face.as_ref().unwrap(), &constructions[0].2));
        assert!(Arc::ptr_eq(
            out.face.as_ref().unwrap(),
            &record.added.lock().unwrap()[0]
        ));
    }

    #[test]
    fn falls_back_past_a_face_that_fails_to_load() {
        let (backend, record) = backend();
        *record.load_error.lock().unwrap() = Some(rejection("malformed"));
        let (fetch, _) = fetch();
        let mut out = resource();
        let sources = [
            source("https://example.test/good-broken.ttf"),
            source("https://example.test/good.ttf"),
        ];
        block_on(load_font_resource_from_urls_with_fetch(
            &backend,
            Some(&fetch),
            &mut out,
            &sources,
        ))
        .unwrap();
        let constructions = record.constructions.lock().unwrap();
        assert_eq!(constructions.len(), 2);
        let added = record.added.lock().unwrap();
        assert_eq!(added.len(), 1);
        assert!(Arc::ptr_eq(&added[0], &constructions[1].2));
        assert!(Arc::ptr_eq(out.face.as_ref().unwrap(), &constructions[1].2));
    }

    #[test]
    fn returns_the_last_rejection_when_every_source_rejects() {
        let (backend, record) = backend();
        let (fetch, requested) = fetch();
        let mut out = resource();
        let sources = [
            source("https://example.test/first.woff2"),
            source("https://example.test/second.ttf"),
        ];
        let error = block_on(load_font_resource_from_urls_with_fetch(
            &backend,
            Some(&fetch),
            &mut out,
            &sources,
        ))
        .unwrap_err();
        assert_eq!(requested.lock().unwrap().len(), 2);
        assert_eq!(rejection_message(&error), "https://example.test/second.ttf");
        assert!(out.face.is_none());
        assert!(record.added.lock().unwrap().is_empty());
    }

    #[test]
    fn rejects_an_empty_source_list_as_a_syntax_error() {
        let (backend, record) = backend();
        let (fetch, requested) = fetch();
        let mut out = resource();
        let error = block_on(load_font_resource_from_urls_with_fetch(
            &backend,
            Some(&fetch),
            &mut out,
            &[],
        ))
        .unwrap_err();
        let kind = error
            .as_ref()
            .and_then(|value| value.downcast_ref::<FlightError>())
            .map(|error| error.kind);
        assert_eq!(kind, Some(FlightErrorKind::SyntaxError));
        assert!(requested.lock().unwrap().is_empty());
        assert!(record.constructions.lock().unwrap().is_empty());
        assert!(out.face.is_none());
    }

    #[test]
    fn keeps_the_composed_loader_source_list_without_a_fetch() {
        let (backend, record) = backend();
        let mut out = resource();
        let sources = [source("a.woff2"), source("b.ttf")];
        block_on(load_font_resource_from_urls_with_fetch(
            &backend, None, &mut out, &sources,
        ))
        .unwrap();
        let constructions = record.constructions.lock().unwrap();
        assert_eq!(
            constructions[0].1,
            FontFaceSource::Url(FontFaceSourceUrl {
                value: "url(a.woff2) format('woff2'), url(b.ttf) format('truetype')".to_string()
            })
        );
        assert!(Arc::ptr_eq(out.face.as_ref().unwrap(), &constructions[0].2));
    }
}
