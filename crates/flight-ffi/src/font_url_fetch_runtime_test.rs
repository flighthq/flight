use std::io::{BufRead, BufReader, Write};
use std::net::TcpListener;
use std::sync::mpsc::{Receiver, Sender, channel};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use super::*;
use crate::host_loan_test_support::HostLoanForTest;

// A loopback server for the fetch: /font.ttf serves the synthetic font, /bytes serves a body that
// is not a font, and every other path is a 404. Each requested path is recorded in order.
struct Loopback {
    base: String,
    paths: Arc<Mutex<Vec<String>>>,
}

type Settled = (usize, Option<String>);

extern "C" fn settle(
    ctx: *mut std::ffi::c_void,
    value: *mut flight_sdk::FontResource,
    error: *mut std::ffi::c_char,
) {
    let sender = unsafe { &*(ctx as *const Mutex<Sender<Settled>>) };
    let error = (!error.is_null()).then(|| {
        let text = unsafe { std::ffi::CStr::from_ptr(error) }
            .to_string_lossy()
            .into_owned();
        unsafe { flight_free_string(error) };
        text
    });
    sender.lock().unwrap().send((value.addr(), error)).unwrap();
}

fn create_resource(family: &std::ffi::CStr) -> *mut flight_sdk::FontResource {
    let resource = unsafe { flight_create_font_resource() };
    assert!(unsafe { flight_set_font_resource_family(resource, family.as_ptr()) });
    return resource;
}

fn create_source_list(base: &str, paths: &[&str]) -> *mut Vec<flight_sdk::FontUrl> {
    let list = unsafe { flight_create_font_url_list() };
    for path in paths {
        let url = std::ffi::CString::new(format!("{base}{path}")).unwrap();
        let source = unsafe { flight_create_font_url() };
        assert!(unsafe { flight_set_font_url_url(source, url.as_ptr()) });
        assert!(unsafe { flight_push_font_url_list(list, source) });
        unsafe { flight_free_font_url(source) };
    }
    return list;
}

fn load_sources(
    loader: &flight_sdk::HostFontLoadingCapability,
    fetch: *const flight_sdk::HostFontUrlFetchCapability,
    resource: *mut flight_sdk::FontResource,
    list: *mut Vec<flight_sdk::FontUrl>,
) -> Settled {
    let (sender, receiver): (Sender<Settled>, Receiver<Settled>) = channel();
    let ctx = Mutex::new(sender);
    unsafe {
        flight_load_font_resource_from_urls_with_fetch(
            loader.lend_for_test(),
            fetch,
            resource,
            flight_get_font_url_list_data(list),
            flight_get_font_url_list_length(list),
            Some(settle),
            std::ptr::from_ref(&ctx).cast_mut().cast(),
        );
    }
    return receiver.recv_timeout(Duration::from_secs(30)).unwrap();
}

fn registered_faces(
    loader: &flight_sdk::HostFontLoadingCapability,
    family: &str,
) -> Vec<Arc<flight_sdk::FontFace>> {
    let shorthand = flight_sdk::get_font_shorthand(family, None);
    return futures::executor::block_on((loader.load_font_faces)(&shorthand)).unwrap();
}

fn shaped_glyph_count(host: &flight_host_text::TextHost, family: &str) -> usize {
    let shaper = flight_host_text::get_text_host_shaper_capabilities(host)
        .shaper
        .clone()
        .unwrap();
    let format = flight_sdk::TextFormat {
        font: Some(family.to_string()),
        size: Some(20.0),
        ..flight_sdk::TextFormat::default()
    };
    let run = flight_sdk::shape_text_run(&shaper, "AAA", &format, None).unwrap();
    return run.read().unwrap().glyph_count;
}

fn start_loopback() -> Loopback {
    let font = flight_sdk::create_synthetic_font(Some(&flight_sdk::SyntheticFontOptions {
        advances: Some(vec![500.0, 600.0]),
        codepoints: Some(vec![(65.0, 1.0)]),
        glyphs: Some(vec![
            flight_sdk::empty_synthetic_glyph(),
            flight_sdk::square_synthetic_glyph(700.0),
        ]),
        units_per_em: Some(1_000.0),
        ..flight_sdk::SyntheticFontOptions::default()
    }));
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let base = format!("http://{}", listener.local_addr().unwrap());
    let paths = Arc::new(Mutex::new(Vec::new()));
    let recorded = paths.clone();
    std::thread::spawn(move || {
        for stream in listener.incoming().flatten() {
            let mut reader = BufReader::new(stream);
            let mut request_line = String::new();
            if reader.read_line(&mut request_line).is_err() {
                continue;
            }
            loop {
                let mut line = String::new();
                match reader.read_line(&mut line) {
                    Ok(0) | Err(_) => break,
                    Ok(_) if line == "\r\n" => break,
                    Ok(_) => {}
                }
            }
            let path = request_line
                .split_whitespace()
                .nth(1)
                .unwrap_or_default()
                .to_string();
            recorded.lock().unwrap().push(path.clone());
            let (status, body) = match path.as_str() {
                "/font.ttf" => ("200 OK", font.to_vec()),
                "/bytes" => ("200 OK", b"not a font at all".to_vec()),
                _ => ("404 Not Found", b"missing".to_vec()),
            };
            let mut stream = reader.into_inner();
            let head = format!(
                "HTTP/1.1 {status}\r\ncontent-length: {}\r\nconnection: close\r\n\r\n",
                body.len()
            );
            let _ = stream.write_all(head.as_bytes());
            let _ = stream.write_all(&body);
            let _ = stream.flush();
        }
    });
    return Loopback { base, paths };
}

#[test]
fn a_fetched_source_list_falls_back_and_attaches_the_registered_face_that_shapes() {
    let server = start_loopback();
    let text_host = flight_host_text::create_text_host(None);
    let loader = flight_host_text::get_text_host_font_capabilities(&text_host)
        .loader
        .clone()
        .unwrap();
    let net_host = unsafe { flight_create_net_host(std::ptr::null()) };
    let fetch = unsafe { flight_create_net_host_font_url_fetch_capability(net_host) };
    assert!(!fetch.is_null());
    let resource = create_resource(c"Fetched");
    let list = create_source_list(
        &server.base,
        &["/missing.woff2", "/bytes", "/font.ttf", "/unused.ttf"],
    );

    let (value, error) = load_sources(&loader, fetch, resource, list);
    assert_eq!(value, resource.addr());
    assert_eq!(error, None);
    // The 404 fails its fetch and the non-font body fails its load; the font after them wins and
    // the source after it is never fetched.
    assert_eq!(
        *server.paths.lock().unwrap(),
        vec!["/missing.woff2", "/bytes", "/font.ttf"]
    );
    let face = unsafe { &*resource }.face.clone().unwrap();
    let registered = registered_faces(&loader, "Fetched");
    assert_eq!(registered.len(), 1);
    assert!(Arc::ptr_eq(&registered[0], &face));
    assert_eq!(shaped_glyph_count(&text_host, "Fetched"), 3);

    unsafe {
        flight_free_font_url_list(list);
        flight_free_font_resource(resource);
        flight_free_net_host_font_url_fetch_capability(fetch);
        flight_destroy_net_host(net_host);
    }
}

#[test]
fn a_source_list_that_never_loads_rejects_without_registering() {
    let server = start_loopback();
    let text_host = flight_host_text::create_text_host(None);
    let loader = flight_host_text::get_text_host_font_capabilities(&text_host)
        .loader
        .clone()
        .unwrap();
    let net_host = unsafe { flight_create_net_host(std::ptr::null()) };
    let fetch = unsafe { flight_create_net_host_font_url_fetch_capability(net_host) };
    let resource = create_resource(c"Rejected");
    let list = create_source_list(&server.base, &["/missing.woff2", "/bytes"]);

    let (value, error) = load_sources(&loader, fetch, resource, list);
    assert_eq!(value, resource.addr());
    assert!(error.is_some());
    assert!(unsafe { &*resource }.face.is_none());
    assert!(registered_faces(&loader, "Rejected").is_empty());

    // After the net host is destroyed the same capability rejects without a request.
    unsafe { flight_destroy_net_host(net_host) };
    let requests = server.paths.lock().unwrap().len();
    let font_list = create_source_list(&server.base, &["/font.ttf"]);
    let (value, error) = load_sources(&loader, fetch, resource, font_list);
    assert_eq!(value, resource.addr());
    assert!(error.is_some());
    assert_eq!(server.paths.lock().unwrap().len(), requests);
    assert!(unsafe { &*resource }.face.is_none());

    unsafe {
        flight_free_font_url_list(font_list);
        flight_free_font_url_list(list);
        flight_free_font_resource(resource);
        flight_free_net_host_font_url_fetch_capability(fetch);
    }
}

#[test]
fn without_a_fetch_the_byte_only_loader_keeps_its_own_url_rejection() {
    let server = start_loopback();
    let text_host = flight_host_text::create_text_host(None);
    let loader = flight_host_text::get_text_host_font_capabilities(&text_host)
        .loader
        .clone()
        .unwrap();
    let resource = create_resource(c"Native");
    let list = create_source_list(&server.base, &["/font.ttf"]);

    let (value, error) = load_sources(&loader, std::ptr::null(), resource, list);
    assert_eq!(value, resource.addr());
    assert!(error.is_some());
    assert!(server.paths.lock().unwrap().is_empty());
    assert!(unsafe { &*resource }.face.is_none());

    unsafe {
        flight_free_font_url_list(list);
        flight_free_font_resource(resource);
    }
}
