use std::future::Future;
use std::task::{Context, Poll, Waker};

pub(crate) fn block_on<F: Future>(future: F) -> F::Output {
    let mut future = Box::pin(future);
    let mut context = Context::from_waker(Waker::noop());
    loop {
        match future.as_mut().poll(&mut context) {
            Poll::Ready(value) => return value,
            Poll::Pending => std::thread::yield_now(),
        }
    }
}

pub(crate) fn encode_y4m_444(
    width: usize,
    height: usize,
    frame_rate_num: u32,
    frame_rate_den: u32,
    frames: &[(&[u8], &[u8], &[u8])],
) -> Vec<u8> {
    let mut bytes = format!(
        "YUV4MPEG2 W{width} H{height} F{frame_rate_num}:{frame_rate_den} Ip C444\n"
    )
    .into_bytes();
    for (y, u, v) in frames {
        bytes.extend_from_slice(b"FRAME\n");
        bytes.extend_from_slice(y);
        bytes.extend_from_slice(u);
        bytes.extend_from_slice(v);
    }
    return bytes;
}

pub(crate) fn encode_y4m_420(
    width: usize,
    height: usize,
    y: &[u8],
    u: &[u8],
    v: &[u8],
) -> Vec<u8> {
    let mut bytes = format!("YUV4MPEG2 W{width} H{height} F24:1 Ip C420jpeg\nFRAME\n")
        .into_bytes();
    bytes.extend_from_slice(y);
    bytes.extend_from_slice(u);
    bytes.extend_from_slice(v);
    return bytes;
}
