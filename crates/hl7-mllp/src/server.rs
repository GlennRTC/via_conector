use std::net::SocketAddr;

use bytes::Bytes;
use futures_util::{SinkExt, StreamExt};
use tokio::io::{AsyncRead, AsyncWrite};
use tokio::net::{TcpListener, TcpStream, ToSocketAddrs};
use tokio_util::codec::Framed;

use crate::{MllpCodec, MllpError};

/// A single accepted MLLP connection.
///
/// Provides async frame reception and transmission over a TCP stream.
/// The underlying stream is generic to allow future TLS support without
/// changing this API — a TLS variant would simply be
/// `MllpConnection<tokio_rustls::server::TlsStream<TcpStream>>`.
///
/// # Examples
///
/// ```no_run
/// use hl7_mllp::server::MllpServer;
///
/// #[tokio::main]
/// async fn main() -> Result<(), Box<dyn std::error::Error>> {
///     let server = MllpServer::bind("0.0.0.0:2575").await?;
///     let mut conn = server.accept().await?;
///
///     while let Some(frame) = conn.recv().await? {
///         println!("received {} bytes from {}", frame.len(), conn.peer_addr());
///         conn.send(frame).await?; // echo back
///     }
///     Ok(())
/// }
/// ```
pub struct MllpConnection<S = TcpStream>
where
    S: AsyncRead + AsyncWrite + Unpin,
{
    framed: Framed<S, MllpCodec>,
    peer: SocketAddr,
}

impl<S> MllpConnection<S>
where
    S: AsyncRead + AsyncWrite + Unpin,
{
    pub(crate) fn new(stream: S, peer: SocketAddr) -> Self {
        Self {
            framed: Framed::new(stream, MllpCodec::default()),
            peer,
        }
    }

    /// Receives the next decoded MLLP frame from the connection.
    ///
    /// Returns:
    /// - `Ok(Some(bytes))` — a complete frame was received; `bytes` is the
    ///   payload with MLLP framing bytes (`VT`, `FS`, `CR`) stripped.
    /// - `Ok(None)` — the remote peer closed the connection cleanly.
    /// - `Err(e)` — a transport or framing error occurred, including a
    ///   connection drop in the middle of an incomplete frame
    ///   ([`MllpError::ConnectionReset`] / [`MllpError::Io`]).
    pub async fn recv(&mut self) -> Result<Option<Bytes>, MllpError> {
        match self.framed.next().await {
            None => Ok(None),
            Some(Ok(bytes)) => Ok(Some(bytes)),
            Some(Err(e)) => Err(e),
        }
    }

    /// Sends a response over the connection.
    ///
    /// The provided `payload` bytes are wrapped in MLLP framing
    /// (`VT` + payload + `FS` + `CR`) before being written to the stream.
    /// The caller is responsible for constructing the content (e.g., an
    /// HL7 ACK message); this method only handles framing.
    pub async fn send(&mut self, payload: Bytes) -> Result<(), MllpError> {
        self.framed.send(payload).await
    }

    /// Returns the remote peer's socket address.
    pub fn peer_addr(&self) -> SocketAddr {
        self.peer
    }
}

/// TCP server that accepts incoming MLLP connections.
///
/// Binds to a local address and yields one [`MllpConnection`] per accepted
/// TCP connection. The server does not spawn tasks — the caller decides how
/// to handle each connection (e.g., `tokio::spawn`).
///
/// # Examples
///
/// ```no_run
/// use hl7_mllp::server::MllpServer;
///
/// #[tokio::main]
/// async fn main() -> Result<(), Box<dyn std::error::Error>> {
///     let server = MllpServer::bind("0.0.0.0:2575").await?;
///     println!("listening on {}", server.local_addr()?);
///
///     loop {
///         let mut conn = server.accept().await?;
///         tokio::spawn(async move {
///             while let Ok(Some(frame)) = conn.recv().await {
///                 let _ = conn.send(frame).await;
///             }
///         });
///     }
/// }
/// ```
pub struct MllpServer {
    listener: TcpListener,
}

impl MllpServer {
    /// Binds the server to the given address.
    ///
    /// Accepts any value that implements [`ToSocketAddrs`], e.g.:
    /// `"0.0.0.0:2575"`, `"127.0.0.1:0"` (ephemeral port for tests).
    pub async fn bind(addr: impl ToSocketAddrs) -> Result<Self, MllpError> {
        let listener = TcpListener::bind(addr).await?;
        Ok(Self { listener })
    }

    /// Accepts the next incoming connection.
    ///
    /// Blocks until a client connects, then returns an [`MllpConnection`]
    /// handle for that connection.
    pub async fn accept(&self) -> Result<MllpConnection, MllpError> {
        let (stream, peer) = self.listener.accept().await?;
        Ok(MllpConnection::new(stream, peer))
    }

    /// Returns the local address the server is bound to.
    ///
    /// Particularly useful when binding to port `0` to get the
    /// OS-assigned ephemeral port (common in tests).
    pub fn local_addr(&self) -> Result<SocketAddr, MllpError> {
        self.listener.local_addr().map_err(MllpError::Io)
    }
}
