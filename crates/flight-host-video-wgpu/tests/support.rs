use std::future::Future;
use std::sync::Arc;
use std::task::{Context, Poll, Waker};

use base64::Engine;
use flight_host::HostImageSource;
use flight_render_wgpu::WgpuExternalImageSource;

pub fn block_on<F: Future>(future: F) -> F::Output {
    let mut future = Box::pin(future);
    let mut context = Context::from_waker(Waker::noop());
    loop {
        match future.as_mut().poll(&mut context) {
            Poll::Ready(value) => return value,
            Poll::Pending => std::thread::yield_now(),
        }
    }
}

pub fn external_source(source: &HostImageSource) -> Arc<dyn WgpuExternalImageSource> {
    return source
        .handle
        .downcast_ref::<Arc<dyn WgpuExternalImageSource>>()
        .expect("a WGPU external video source")
        .clone();
}

pub fn y4m_bytes() -> Vec<u8> {
    let mut bytes = b"YUV4MPEG2 W2 H1 F2:1 Ip C444\n".to_vec();
    bytes.extend_from_slice(b"FRAME\n");
    bytes.extend_from_slice(&[81, 145]);
    bytes.extend_from_slice(&[90, 54]);
    bytes.extend_from_slice(&[240, 34]);
    bytes.extend_from_slice(b"FRAME\n");
    bytes.extend_from_slice(&[41, 235]);
    bytes.extend_from_slice(&[240, 128]);
    bytes.extend_from_slice(&[110, 128]);
    return bytes;
}

pub fn y4m_data_url() -> String {
    let encoded = base64::engine::general_purpose::STANDARD.encode(y4m_bytes());
    return format!("data:video/x-yuv4mpeg;base64,{encoded}");
}
