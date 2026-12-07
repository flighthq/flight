use std::future::Future;
use std::io::{Read, Write};
use std::net::TcpListener;
use std::sync::Arc;
use std::task::{Context, Poll, Wake, Waker};
use std::time::{Duration, Instant};

use flight_host_image_codecs::{
    ImageCodecsHost, create_image_codecs_host, encode_image_with_image_codecs_host,
};
use flight_image_codec::DecodedImage;

struct ThreadParker(std::thread::Thread);

impl Wake for ThreadParker {
    fn wake(self: Arc<Self>) {
        self.0.unpark();
    }
}

/// Polls `future` on this thread until it completes, failing after ten seconds.
pub fn block_on<F: Future>(future: F) -> F::Output {
    let mut future = Box::pin(future);
    let waker = Waker::from(Arc::new(ThreadParker(std::thread::current())));
    let mut context = Context::from_waker(&waker);
    let deadline = Duration::from_secs(10);
    let started = Instant::now();
    loop {
        if let Poll::Ready(value) = future.as_mut().poll(&mut context) {
            return value;
        }
        let elapsed = started.elapsed();
        assert!(elapsed < deadline, "the future did not complete");
        std::thread::park_timeout(deadline - elapsed);
    }
}

/// A 2x1 PNG: one red pixel, one half-transparent blue one.
pub fn encode_test_png(codecs: &ImageCodecsHost) -> Vec<u8> {
    let image = DecodedImage {
        data: vec![255, 0, 0, 255, 0, 0, 255, 128].into_boxed_slice(),
        height: 1,
        width: 2,
    };
    return encode_image_with_image_codecs_host(codecs, &image, "image/png", None)
        .unwrap()
        .to_vec();
}

pub fn create_test_codecs() -> ImageCodecsHost {
    return create_image_codecs_host(None);
}

/// Serves one HTTP response with `body` (and `content_type` when given) on a loopback port and
/// returns the URL to fetch.
pub fn serve_once(
    body: Vec<u8>,
    content_type: Option<&'static str>,
    status: &'static str,
) -> String {
    let listener = TcpListener::bind(("127.0.0.1", 0)).unwrap();
    let port = listener.local_addr().unwrap().port();
    std::thread::spawn(move || {
        let (mut stream, _) = listener.accept().unwrap();
        let mut request = [0_u8; 4096];
        let _ = stream.read(&mut request);
        let mut head = format!(
            "HTTP/1.1 {status}\r\nContent-Length: {}\r\nConnection: close\r\n",
            body.len()
        );
        if let Some(content_type) = content_type {
            head.push_str(&format!("Content-Type: {content_type}\r\n"));
        }
        head.push_str("\r\n");
        stream.write_all(head.as_bytes()).unwrap();
        stream.write_all(&body).unwrap();
    });
    return format!("http://127.0.0.1:{port}/image");
}

/// Whether `run` throws (a Flight type error unwinds).
pub fn throws<R>(run: impl FnOnce() -> R) -> bool {
    return std::panic::catch_unwind(std::panic::AssertUnwindSafe(run)).is_err();
}
