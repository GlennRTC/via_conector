use bytes::{Buf, BufMut, Bytes, BytesMut};
use tokio_util::codec::{Decoder, Encoder};

use crate::MllpError;

/// MLLP start-of-block byte (Vertical Tab).
pub const VT: u8 = 0x0B;
/// MLLP end-of-block byte (File Separator).
pub const FS: u8 = 0x1C;
/// MLLP end-of-block trailer byte (Carriage Return).
pub const CR: u8 = 0x0D;

/// Configuration for [`MllpCodec`].
///
/// # Examples
///
/// ```
/// use hl7_mllp::codec::MllpCodecConfig;
///
/// let config = MllpCodecConfig { max_frame_size: 512 * 1024 }; // 512 KB
/// ```
pub struct MllpCodecConfig {
    /// Maximum allowed payload size in bytes. Frames exceeding this limit
    /// produce [`MllpError::FrameTooLarge`]. Defaults to 1 MiB.
    pub max_frame_size: usize,
}

impl Default for MllpCodecConfig {
    fn default() -> Self {
        Self {
            max_frame_size: 1_048_576, // 1 MiB
        }
    }
}

/// [`tokio_util`] codec that frames a TCP byte stream into MLLP messages.
///
/// Each MLLP frame has the structure:
/// ```text
/// VT (0x0B) | payload bytes | FS (0x1C) | CR (0x0D)
/// ```
///
/// # Examples
///
/// ```
/// use bytes::{Bytes, BytesMut};
/// use tokio_util::codec::{Decoder, Encoder};
/// use hl7_mllp::codec::{MllpCodec, MllpCodecConfig, VT, FS, CR};
///
/// let mut codec = MllpCodec::default();
/// let mut buf = BytesMut::from(&[VT, b'A', b'B', FS, CR][..]);
/// let payload = codec.decode(&mut buf).unwrap();
/// assert_eq!(payload, Some(Bytes::from_static(b"AB")));
/// ```
pub struct MllpCodec {
    config: MllpCodecConfig,
}

impl MllpCodec {
    /// Creates a new codec with the given configuration.
    pub fn new(config: MllpCodecConfig) -> Self {
        Self { config }
    }
}

impl Default for MllpCodec {
    fn default() -> Self {
        Self::new(MllpCodecConfig::default())
    }
}

impl Decoder for MllpCodec {
    type Item = Bytes;
    type Error = MllpError;

    fn decode(&mut self, src: &mut BytesMut) -> Result<Option<Self::Item>, Self::Error> {
        if src.is_empty() {
            return Ok(None);
        }

        if src[0] != VT {
            return Err(MllpError::InvalidFrame);
        }

        // Search for FS immediately followed by CR, starting after the VT byte.
        let frame_end = src[1..].windows(2).position(|w| w[0] == FS && w[1] == CR);

        match frame_end {
            None => {
                // No complete frame yet — reject early if the buffer already exceeds the limit.
                let current_len = src.len().saturating_sub(1);
                if current_len > self.config.max_frame_size {
                    return Err(MllpError::FrameTooLarge {
                        size: current_len,
                        max: self.config.max_frame_size,
                    });
                }
                src.reserve(1);
                Ok(None)
            }
            Some(pos) => {
                // pos is the offset of FS within src[1..], so payload length == pos.
                let payload_len = pos;

                if payload_len > self.config.max_frame_size {
                    return Err(MllpError::FrameTooLarge {
                        size: payload_len,
                        max: self.config.max_frame_size,
                    });
                }

                src.advance(1); // skip VT
                let payload = src.split_to(payload_len).freeze();
                src.advance(2); // skip FS + CR

                Ok(Some(payload))
            }
        }
    }
}

impl Encoder<Bytes> for MllpCodec {
    type Error = MllpError;

    fn encode(&mut self, item: Bytes, dst: &mut BytesMut) -> Result<(), Self::Error> {
        dst.reserve(item.len() + 3);
        dst.put_u8(VT);
        dst.put_slice(&item);
        dst.put_u8(FS);
        dst.put_u8(CR);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tokio_util::codec::{Decoder, Encoder};

    fn make_frame(payload: &[u8]) -> BytesMut {
        let mut buf = BytesMut::new();
        buf.put_u8(VT);
        buf.extend_from_slice(payload);
        buf.put_u8(FS);
        buf.put_u8(CR);
        buf
    }

    #[test]
    fn decode_valid_frame() {
        let mut codec = MllpCodec::default();
        let mut buf = make_frame(b"AB");
        let result = codec.decode(&mut buf).unwrap();
        assert_eq!(result, Some(Bytes::from_static(b"AB")));
        assert!(buf.is_empty(), "buffer should be fully consumed");
    }

    #[test]
    fn decode_partial_frame_returns_none() {
        let mut codec = MllpCodec::default();
        let mut buf = BytesMut::from(&[VT, b'A', b'B'][..]);
        let result = codec.decode(&mut buf).unwrap();
        assert_eq!(result, None);
        // Buffer must not have been consumed.
        assert_eq!(&buf[..], &[VT, b'A', b'B']);
    }

    #[test]
    fn decode_invalid_first_byte() {
        let mut codec = MllpCodec::default();
        let mut buf = BytesMut::from(&[b'X', b'A', FS, CR][..]);
        assert!(matches!(
            codec.decode(&mut buf),
            Err(MllpError::InvalidFrame)
        ));
    }

    #[test]
    fn decode_frame_too_large() {
        let mut codec = MllpCodec::new(MllpCodecConfig { max_frame_size: 3 });
        let mut buf = make_frame(b"HELLO"); // 5 bytes > 3
        assert!(matches!(
            codec.decode(&mut buf),
            Err(MllpError::FrameTooLarge { size: 5, max: 3 })
        ));
    }

    #[test]
    fn encode_wraps_payload() {
        let mut codec = MllpCodec::default();
        let payload = b"MSH|...";
        let mut dst = BytesMut::new();
        codec.encode(Bytes::from_static(payload), &mut dst).unwrap();
        assert_eq!(dst[0], VT);
        assert_eq!(&dst[1..payload.len() + 1], payload);
        assert_eq!(dst[payload.len() + 1], FS);
        assert_eq!(dst[payload.len() + 2], CR);
    }

    #[test]
    fn encode_decode_roundtrip() {
        let original = Bytes::from_static(b"MSH|^~\\&|LIS|LAB|EHR|HOSP|20260510||ORU^R01|1|P|2.5");
        let mut codec = MllpCodec::default();

        let mut encoded = BytesMut::new();
        codec.encode(original.clone(), &mut encoded).unwrap();

        let decoded = codec.decode(&mut encoded).unwrap();
        assert_eq!(decoded, Some(original));
        assert!(encoded.is_empty(), "buffer should be empty after decode");
    }
}
