use bytes::Bytes;
use hl7_mllp::{MllpServer, CR, FS, VT};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpStream;

/// Helper: build a raw MLLP-framed byte vector from a payload slice.
fn mllp_frame(payload: &[u8]) -> Vec<u8> {
    let mut frame = Vec::with_capacity(payload.len() + 3);
    frame.push(VT);
    frame.extend_from_slice(payload);
    frame.push(FS);
    frame.push(CR);
    frame
}

// ── 4.3 ─────────────────────────────────────────────────────────────────────

#[tokio::test]
async fn recv_valid_frame() {
    let server = MllpServer::bind("127.0.0.1:0").await.unwrap();
    let addr = server.local_addr().unwrap();
    let payload = b"MSH|^~\\&|LIS|LAB|EHR|HOSP|20260510||ORU^R01|1|P|2.5";

    let client = tokio::spawn(async move {
        let mut stream = TcpStream::connect(addr).await.unwrap();
        stream.write_all(&mllp_frame(payload)).await.unwrap();
        stream.flush().await.unwrap();
        stream // keep alive until test completes
    });

    let mut conn = server.accept().await.unwrap();
    let received = conn.recv().await.unwrap().unwrap();

    assert_eq!(
        &received[..],
        payload,
        "payload must arrive without MLLP framing bytes"
    );

    let _ = client.await;
}

// ── 4.4 ─────────────────────────────────────────────────────────────────────

#[tokio::test]
async fn send_ack_roundtrip() {
    let server = MllpServer::bind("127.0.0.1:0").await.unwrap();
    let addr = server.local_addr().unwrap();
    let ack_payload = b"MSH|ACK";

    let client = tokio::spawn(async move {
        let mut stream = TcpStream::connect(addr).await.unwrap();
        stream.write_all(&mllp_frame(b"MSH|PING")).await.unwrap();
        stream.flush().await.unwrap();

        // Read back the exact number of bytes we expect: VT + payload + FS + CR
        let expected_len = 1 + ack_payload.len() + 2;
        let mut buf = vec![0u8; expected_len];
        stream.read_exact(&mut buf).await.unwrap();
        buf
    });

    let mut conn = server.accept().await.unwrap();
    conn.recv().await.unwrap(); // consume the incoming frame
    conn.send(Bytes::from_static(ack_payload)).await.unwrap();

    let response = client.await.unwrap();
    assert_eq!(response[0], VT, "response must start with VT");
    assert_eq!(
        &response[1..response.len() - 2],
        ack_payload,
        "middle bytes must be the ACK payload"
    );
    assert_eq!(
        response[response.len() - 2],
        FS,
        "second-to-last byte must be FS"
    );
    assert_eq!(response[response.len() - 1], CR, "last byte must be CR");
}

// ── 4.5 ─────────────────────────────────────────────────────────────────────

#[tokio::test]
async fn clean_close_returns_none() {
    let server = MllpServer::bind("127.0.0.1:0").await.unwrap();
    let addr = server.local_addr().unwrap();

    let client = tokio::spawn(async move {
        let stream = TcpStream::connect(addr).await.unwrap();
        drop(stream); // clean TCP close, no data sent
    });

    let mut conn = server.accept().await.unwrap();
    let result = conn.recv().await.unwrap();

    assert!(
        result.is_none(),
        "clean close must return Ok(None), got Some(_)"
    );

    client.await.unwrap();
}

// ── 4.6 ─────────────────────────────────────────────────────────────────────

#[tokio::test]
async fn mid_frame_drop_returns_error() {
    let server = MllpServer::bind("127.0.0.1:0").await.unwrap();
    let addr = server.local_addr().unwrap();

    let client = tokio::spawn(async move {
        let mut stream = TcpStream::connect(addr).await.unwrap();
        // Send VT + partial payload — deliberately omit FS + CR.
        let mut partial = vec![VT];
        partial.extend_from_slice(b"MSH|incomplete");
        stream.write_all(&partial).await.unwrap();
        stream.flush().await.unwrap();
        drop(stream); // connection drop in the middle of a frame
    });

    client.await.unwrap(); // ensure client has dropped before server reads

    // accept() after the client dropped — the OS still has the connection queued
    // with the partial frame bytes in its receive buffer.
    let mut conn = server.accept().await.unwrap();
    let result = conn.recv().await;

    assert!(
        result.is_err(),
        "mid-frame connection drop must return Err, got {:?}",
        result
    );
}

// ── 4.7 ─────────────────────────────────────────────────────────────────────

#[tokio::test]
async fn two_concurrent_connections_have_distinct_peer_addrs() {
    let server = MllpServer::bind("127.0.0.1:0").await.unwrap();
    let addr = server.local_addr().unwrap();

    // Both clients connect concurrently; the OS accepts them at the kernel level.
    let (r1, r2) = tokio::join!(TcpStream::connect(addr), TcpStream::connect(addr),);
    let _c1 = r1.unwrap();
    let _c2 = r2.unwrap();

    let conn1 = server.accept().await.unwrap();
    let conn2 = server.accept().await.unwrap();

    assert_ne!(
        conn1.peer_addr(),
        conn2.peer_addr(),
        "each connection must have a distinct peer address"
    );
}
