//! Unsigned LEB128 encoding and decoding.

use std::fmt;
use std::io::{self, Read};

/// Largest number of bytes a single `u64` varint can occupy.
pub const MAX_VARINT_LEN: usize = 10;

/// Failure modes for the decode helpers.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DecodeError {
    /// The input ended before the final byte of a varint.
    Truncated { needed: usize, got: usize },
    /// The encoded value is larger than `u64::MAX`.
    Overflow,
    /// The reader returned an error.
    Io(String),
}

impl fmt::Display for DecodeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            DecodeError::Truncated { needed, got } => {
                write!(f, "truncated varint: need {} bytes, got {}", needed, got)
            }
            DecodeError::Overflow => write!(f, "varint does not fit in u64"),
            DecodeError::Io(message) => write!(f, "read failed: {}", message),
        }
    }
}

impl std::error::Error for DecodeError {}

impl From<io::Error> for DecodeError {
    fn from(error: io::Error) -> Self {
        DecodeError::Io(error.to_string())
    }
}

/// Bytes `encode` would produce for `value`.
pub fn encoded_len(value: u64) -> usize {
    let mut remaining = value;
    let mut len = 1;
    while remaining >= 0x80 {
        remaining >>= 7;
        len += 1;
    }
    len
}

/// Append the varint for `value` to `out`, returning the bytes written.
pub fn encode_into(value: u64, out: &mut Vec<u8>) -> usize {
    let start = out.len();
    let mut remaining = value;
    loop {
        let low = (remaining & 0x7f) as u8;
        remaining >>= 7;
        if remaining == 0 {
            out.push(low);
            break;
        }
        out.push(low | 0x80);
    }
    out.len() - start
}

/// Encode a single value into a new buffer.
pub fn encode(value: u64) -> Vec<u8> {
    let mut out = Vec::with_capacity(encoded_len(value));
    encode_into(value, &mut out);
    out
}

/// Decode one varint, returning the value and the number of bytes read.
pub fn decode(bytes: &[u8]) -> Result<(u64, usize), DecodeError> {
    let mut value = 0u64;
    let mut shift = 0u32;
    for (index, byte) in bytes.iter().copied().enumerate() {
        if shift > 63 || (shift == 63 && byte > 1) {
            return Err(DecodeError::Overflow);
        }
        value |= u64::from(byte & 0x7f) << shift;
        if byte & 0x80 == 0 {
            return Ok((value, index + 1));
        }
        shift += 7;
    }
    Err(DecodeError::Truncated {
        needed: shift as usize / 7 + 1,
        got: bytes.len(),
    })
}

/// Decode every varint in the slice.
pub fn decode_all(bytes: &[u8]) -> Result<Vec<u64>, DecodeError> {
    let mut values = Vec::new();
    let mut offset = 0;
    while offset < bytes.len() {
        let (value, used) = decode(&bytes[offset..])?;
        values.push(value);
        offset += used;
    }
    Ok(values)
}

/// Read one varint from a reader; `None` means a clean end of stream.
pub fn decode_from<R: Read>(reader: &mut R) -> Result<Option<u64>, DecodeError> {
    let mut buffer: Vec<u8> = Vec::with_capacity(MAX_VARINT_LEN);
    let mut byte = [0u8; 1];
    loop {
        match reader.read(&mut byte) {
            Ok(0) => {
                if buffer.is_empty() {
                    return Ok(None);
                }
                return Err(DecodeError::Truncated {
                    needed: buffer.len() + 1,
                    got: buffer.len(),
                });
            }
            Ok(_) => {
                buffer.push(byte[0]);
                if byte[0] & 0x80 == 0 {
                    let (value, _) = decode(&buffer)?;
                    return Ok(Some(value));
                }
                if buffer.len() >= MAX_VARINT_LEN {
                    return Err(DecodeError::Overflow);
                }
            }
            Err(error) => return Err(error.into()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Cursor;

    #[test]
    fn encodes_known_vectors() {
        assert_eq!(encode(0), vec![0x00]);
        assert_eq!(encode(1), vec![0x01]);
        assert_eq!(encode(127), vec![0x7f]);
        assert_eq!(encode(128), vec![0x80, 0x01]);
        assert_eq!(encode(300), vec![0xac, 0x02]);
        let mut widest = vec![0xff; 9];
        widest.push(0x01);
        assert_eq!(encode(u64::MAX), widest);
    }

    #[test]
    fn round_trips_u64_boundaries() {
        let values = [0, 1, 127, 128, 255, 256, 16383, 16384, 1 << 32, u64::MAX];
        for value in values {
            let bytes = encode(value);
            assert_eq!(bytes.len(), encoded_len(value));
            let (decoded, used) = decode(&bytes).unwrap();
            assert_eq!(decoded, value);
            assert_eq!(used, bytes.len());
        }
    }

    #[test]
    fn decodes_concatenated_stream() {
        let mut buffer = Vec::new();
        for value in [1u64, 300, 0, 70000] {
            encode_into(value, &mut buffer);
        }
        assert_eq!(decode_all(&buffer).unwrap(), vec![1, 300, 0, 70000]);
    }

    #[test]
    fn reports_truncated_input() {
        let error = decode(&[0x80, 0x80]).unwrap_err();
        assert!(matches!(error, DecodeError::Truncated { .. }));
    }

    #[test]
    fn rejects_values_wider_than_u64() {
        let error = decode(&[0xff; MAX_VARINT_LEN]).unwrap_err();
        assert_eq!(error, DecodeError::Overflow);
    }

    #[test]
    fn reads_from_reader_until_eof() {
        let mut cursor = Cursor::new([0xac, 0x02, 0x7f]);
        assert_eq!(decode_from(&mut cursor).unwrap(), Some(300));
        assert_eq!(decode_from(&mut cursor).unwrap(), Some(127));
        assert_eq!(decode_from(&mut cursor).unwrap(), None);
    }
}
