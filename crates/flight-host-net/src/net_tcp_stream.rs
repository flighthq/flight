//! Adapts a native TCP connection to the executor-neutral Flight stream pair.

use std::collections::VecDeque;
use std::future::Future;
use std::io::{self, ErrorKind, Read, Write};
use std::net::{Shutdown, TcpStream};
use std::pin::Pin;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, RwLock, Weak, mpsc};
use std::task::{Context, Poll, ready};
use std::time::Duration;

use flight_signals::{Signal, clear_signal, create_signal, emit_signal, retain_signal};
use flight_socket::TcpSocketConnection;
use flight_stream::{create_readable_stream, create_writable_stream};
use futures::io::{AsyncRead, AsyncWrite};
use futures_channel::oneshot;

use crate::net_transport::NetTransport;

const MAX_TCP_CHUNK_BYTES: usize = 64 * 1024;
const TCP_READ_WAIT: Duration = Duration::from_millis(25);
const TCP_WRITE_WAIT: Duration = Duration::from_secs(2);

pub(crate) trait NetTcpWire: Read + Write + Send + 'static {
    fn close_write(&mut self) -> io::Result<()>;
}

impl NetTcpWire for TcpStream {
    fn close_write(&mut self) -> io::Result<()> {
        return self.shutdown(Shutdown::Write);
    }
}

enum TcpCommand {
    Read(usize, oneshot::Sender<io::Result<Vec<u8>>>),
    Write(
        Box<[u8]>,
        TcpWriteOperation,
        oneshot::Sender<io::Result<()>>,
    ),
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum TcpWriteOperation {
    Data,
    Flush,
    Close,
}

struct NetTcpControl {
    commands: mpsc::Sender<TcpCommand>,
    socket: TcpStream,
    closed: AtomicBool,
    on_close: Signal<()>,
}

struct NetTcpReader {
    control: Arc<NetTcpControl>,
    buffered: VecDeque<u8>,
    pending: Option<oneshot::Receiver<io::Result<Vec<u8>>>>,
}

struct NetTcpWriter {
    control: Arc<NetTcpControl>,
    pending: Option<TcpPendingWrite>,
    closed: bool,
}

struct TcpPendingWrite {
    operation: TcpWriteOperation,
    reply: oneshot::Receiver<io::Result<()>>,
}

pub(crate) fn create_net_tcp_connection(
    transport: Arc<RwLock<Option<NetTransport>>>,
    socket: TcpStream,
    mut wire: impl NetTcpWire,
) -> io::Result<TcpSocketConnection> {
    socket.set_read_timeout(Some(TCP_READ_WAIT))?;
    socket.set_write_timeout(Some(TCP_WRITE_WAIT))?;
    let (commands, incoming) = mpsc::channel();
    let control = Arc::new(NetTcpControl {
        commands,
        socket,
        closed: AtomicBool::new(false),
        on_close: create_signal(),
    });
    let worker_control = Arc::downgrade(&control);
    std::thread::Builder::new()
        .name("flight-tcp-stream".into())
        .spawn(move || drive_tcp_wire(&mut wire, incoming, &worker_control, &transport))?;

    let reader = NetTcpReader {
        control: control.clone(),
        buffered: VecDeque::new(),
        pending: None,
    };
    let writer = NetTcpWriter {
        control: control.clone(),
        pending: None,
        closed: false,
    };
    return Ok(TcpSocketConnection {
        readable: create_readable_stream(Box::new(reader)),
        writable: create_writable_stream(Box::new(writer)),
        on_tcp_socket_connection_close: Some(retain_signal(&control.on_close)),
        close_tcp_socket_connection: Arc::new(move || close_control(&control)),
    });
}

fn closed_error() -> io::Error {
    return io::Error::new(ErrorKind::BrokenPipe, "TCP connection is closed");
}

fn close_control(control: &NetTcpControl) {
    if !control.closed.swap(true, Ordering::AcqRel) {
        let _ = control.socket.shutdown(Shutdown::Both);
        emit_signal(&control.on_close, &());
        clear_signal(&control.on_close);
    }
}

fn drive_tcp_wire(
    wire: &mut dyn NetTcpWire,
    incoming: mpsc::Receiver<TcpCommand>,
    control: &Weak<NetTcpControl>,
    transport: &RwLock<Option<NetTransport>>,
) {
    let mut pending_read = None;
    let mut read_buffer = Vec::new();
    loop {
        let Some(owner) = control.upgrade() else {
            return;
        };
        if owner.closed.load(Ordering::Acquire) || transport.read().unwrap().is_none() {
            close_control(&owner);
            return;
        }
        drop(owner);

        let next = if pending_read.is_some() {
            incoming.try_recv().ok()
        } else {
            incoming.recv_timeout(TCP_READ_WAIT).ok()
        };
        match next {
            Some(TcpCommand::Read(length, reply)) => {
                read_buffer.resize(length, 0);
                pending_read = Some(reply);
            }
            Some(TcpCommand::Write(bytes, operation, reply)) => {
                let result = match operation {
                    TcpWriteOperation::Data => wire.write_all(&bytes),
                    TcpWriteOperation::Flush => wire.flush(),
                    TcpWriteOperation::Close => wire.close_write(),
                };
                let _ = reply.send(result);
            }
            None => {}
        }

        if let Some(reply) = pending_read.take() {
            if reply.is_canceled() {
                continue;
            }
            match wire.read(&mut read_buffer) {
                Ok(count) => {
                    let _ = reply.send(Ok(read_buffer[..count].to_vec()));
                }
                Err(error)
                    if matches!(
                        error.kind(),
                        ErrorKind::WouldBlock | ErrorKind::TimedOut | ErrorKind::Interrupted
                    ) =>
                {
                    pending_read = Some(reply);
                }
                Err(error) => {
                    let _ = reply.send(Err(error));
                    if let Some(owner) = control.upgrade() {
                        close_control(&owner);
                    }
                    return;
                }
            }
        }
    }
}

impl AsyncRead for NetTcpReader {
    fn poll_read(
        mut self: Pin<&mut Self>,
        cx: &mut Context<'_>,
        out: &mut [u8],
    ) -> Poll<io::Result<usize>> {
        if out.is_empty() {
            return Poll::Ready(Ok(0));
        }
        if self.control.closed.load(Ordering::Acquire) {
            return Poll::Ready(Err(closed_error()));
        }
        if self.buffered.is_empty() {
            if self.pending.is_none() {
                let (reply, receive) = oneshot::channel();
                self.control
                    .commands
                    .send(TcpCommand::Read(out.len().min(MAX_TCP_CHUNK_BYTES), reply))
                    .map_err(|_| closed_error())?;
                self.pending = Some(receive);
            }
            let read = ready!(Pin::new(self.pending.as_mut().unwrap()).poll(cx));
            self.pending = None;
            self.buffered = read.map_err(|_| closed_error())??.into();
        }
        let count = out.len().min(self.buffered.len());
        for (out, byte) in out.iter_mut().zip(self.buffered.drain(..count)) {
            *out = byte;
        }
        return Poll::Ready(Ok(count));
    }
}

impl NetTcpWriter {
    fn queue(&mut self, operation: TcpWriteOperation, bytes: Box<[u8]>) -> io::Result<()> {
        let (reply, receive) = oneshot::channel();
        self.control
            .commands
            .send(TcpCommand::Write(bytes, operation, reply))
            .map_err(|_| closed_error())?;
        self.pending = Some(TcpPendingWrite {
            operation,
            reply: receive,
        });
        return Ok(());
    }

    fn poll_pending(
        &mut self,
        cx: &mut Context<'_>,
    ) -> Poll<io::Result<Option<TcpWriteOperation>>> {
        let Some(pending) = self.pending.as_mut() else {
            return Poll::Ready(Ok(None));
        };
        let result = ready!(Pin::new(&mut pending.reply).poll(cx));
        let operation = pending.operation;
        self.pending = None;
        result.map_err(|_| closed_error())??;
        self.closed |= operation == TcpWriteOperation::Close;
        return Poll::Ready(Ok(Some(operation)));
    }

    fn poll_control(
        &mut self,
        cx: &mut Context<'_>,
        operation: TcpWriteOperation,
    ) -> Poll<io::Result<()>> {
        if self.control.closed.load(Ordering::Acquire) {
            return Poll::Ready(Err(closed_error()));
        }
        let completed = ready!(self.poll_pending(cx))?;
        if self.closed || completed == Some(operation) {
            return Poll::Ready(Ok(()));
        }
        self.queue(operation, Box::default())?;
        return self.poll_pending(cx).map_ok(|_| ());
    }
}

impl AsyncWrite for NetTcpWriter {
    fn poll_write(
        mut self: Pin<&mut Self>,
        cx: &mut Context<'_>,
        data: &[u8],
    ) -> Poll<io::Result<usize>> {
        if self.control.closed.load(Ordering::Acquire) {
            return Poll::Ready(Err(closed_error()));
        }
        ready!(self.poll_pending(cx))?;
        if self.closed {
            return Poll::Ready(Err(closed_error()));
        }
        if data.is_empty() {
            return Poll::Ready(Ok(0));
        }
        // A pending poll only waits for the previous write. The current bytes enter the queue
        // exactly when this call reports acceptance, so abandoning a pending poll sends nothing.
        let chunk = &data[..data.len().min(MAX_TCP_CHUNK_BYTES)];
        self.queue(TcpWriteOperation::Data, chunk.into())?;
        return Poll::Ready(Ok(chunk.len()));
    }

    fn poll_flush(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<io::Result<()>> {
        return self.poll_control(cx, TcpWriteOperation::Flush);
    }

    fn poll_close(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<io::Result<()>> {
        return self.poll_control(cx, TcpWriteOperation::Close);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::net::TcpListener;
    use std::task::Waker;

    #[test]
    fn a_pending_write_sends_no_bytes_even_when_the_next_write_reuses_the_first_bytes() {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let socket = TcpStream::connect(listener.local_addr().unwrap()).unwrap();
        let (commands, incoming) = mpsc::channel();
        let mut writer = NetTcpWriter {
            control: Arc::new(NetTcpControl {
                commands,
                socket,
                closed: AtomicBool::new(false),
                on_close: create_signal(),
            }),
            pending: None,
            closed: false,
        };
        let mut cx = Context::from_waker(Waker::noop());
        let mut writer = Pin::new(&mut writer);
        assert!(matches!(
            writer.as_mut().poll_write(&mut cx, b"abc"),
            Poll::Ready(Ok(3))
        ));
        let TcpCommand::Write(bytes, TcpWriteOperation::Data, first) = incoming.try_recv().unwrap()
        else {
            panic!("the first write enqueues exactly one data command");
        };
        assert_eq!(bytes.as_ref(), b"abc");

        assert!(
            writer
                .as_mut()
                .poll_write(&mut cx, b"discarded")
                .is_pending()
        );
        assert!(matches!(
            incoming.try_recv(),
            Err(mpsc::TryRecvError::Empty)
        ));
        first.send(Ok(())).unwrap();

        assert!(matches!(
            writer.as_mut().poll_write(&mut cx, b"abc"),
            Poll::Ready(Ok(3))
        ));
        let TcpCommand::Write(bytes, TcpWriteOperation::Data, second) =
            incoming.try_recv().unwrap()
        else {
            panic!("the later write enqueues its bytes independently");
        };
        assert_eq!(bytes.as_ref(), b"abc");
        assert!(writer.as_mut().poll_flush(&mut cx).is_pending());
        second.send(Ok(())).unwrap();
        assert!(writer.as_mut().poll_flush(&mut cx).is_pending());
        let TcpCommand::Write(_, TcpWriteOperation::Flush, flushed) = incoming.try_recv().unwrap()
        else {
            panic!("flush waits for the transport");
        };
        flushed.send(Ok(())).unwrap();
        assert!(matches!(writer.poll_flush(&mut cx), Poll::Ready(Ok(()))));
    }
}
