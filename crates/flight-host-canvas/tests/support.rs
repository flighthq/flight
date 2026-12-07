use std::future::Future;
use std::io::{Read, Write};
use std::net::TcpListener;
use std::sync::Arc;
use std::task::{Context, Poll, Wake, Waker};
use std::time::{Duration, Instant};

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

/// Serves one `200 OK` response with `body` and `content_type` on a loopback port and returns the
/// URL to fetch.
pub fn serve_once(body: Vec<u8>, content_type: &'static str) -> String {
    let listener = TcpListener::bind(("127.0.0.1", 0)).unwrap();
    let port = listener.local_addr().unwrap().port();
    std::thread::spawn(move || {
        let (mut stream, _) = listener.accept().unwrap();
        let mut request = [0_u8; 4096];
        let _ = stream.read(&mut request);
        let length = body.len();
        let head = format!(
            "HTTP/1.1 200 OK\r\nContent-Length: {length}\r\nContent-Type: {content_type}\r\n\
             Connection: close\r\n\r\n"
        );
        stream.write_all(head.as_bytes()).unwrap();
        stream.write_all(&body).unwrap();
    });
    return format!("http://127.0.0.1:{port}/image.png");
}

/// Whether `run` throws (a Flight type error unwinds).
pub fn throws<R>(run: impl FnOnce() -> R) -> bool {
    return std::panic::catch_unwind(std::panic::AssertUnwindSafe(run)).is_err();
}
