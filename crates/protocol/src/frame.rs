use std::io::{self, ErrorKind, Read, Write};

/// Chrome accepts at most 1 MiB per message from a native host.
pub const MAX_FRAME_BYTES: u32 = 1024 * 1024;

/// Reads one frame of the native messaging format: the length as `u32` in
/// native byte order, then the content. `None` at the end of the stream.
pub fn read_frame(reader: &mut impl Read) -> io::Result<Option<Vec<u8>>> {
    let mut length = [0; 4];
    match reader.read(&mut length[..1])? {
        0 => return Ok(None),
        _ => reader.read_exact(&mut length[1..])?,
    }
    let length = u32::from_ne_bytes(length);
    if length > MAX_FRAME_BYTES {
        return Err(too_large());
    }
    let mut content = vec![0; length as usize];
    reader.read_exact(&mut content)?;
    Ok(Some(content))
}

pub fn write_frame(writer: &mut impl Write, content: &[u8]) -> io::Result<()> {
    let length = u32::try_from(content.len())
        .ok()
        .filter(|&length| length <= MAX_FRAME_BYTES)
        .ok_or_else(too_large)?;
    let mut frame = Vec::with_capacity(content.len() + 4);
    frame.extend_from_slice(&length.to_ne_bytes());
    frame.extend_from_slice(content);
    writer.write_all(&frame)?;
    writer.flush()
}

fn too_large() -> io::Error {
    io::Error::new(ErrorKind::InvalidData, "message exceeds 1 MiB")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn frames_follow_each_other() {
        let mut stream = Vec::new();
        write_frame(&mut stream, b"one").unwrap();
        write_frame(&mut stream, b"").unwrap();
        let mut reader = stream.as_slice();
        assert_eq!(read_frame(&mut reader).unwrap(), Some(b"one".to_vec()));
        assert_eq!(read_frame(&mut reader).unwrap(), Some(vec![]));
        assert_eq!(read_frame(&mut reader).unwrap(), None);
    }

    #[test]
    fn rejects_oversized_and_truncated_frames() {
        let oversized = u32::MAX.to_ne_bytes();
        let error = read_frame(&mut oversized.as_slice()).unwrap_err();
        assert_eq!(error.kind(), ErrorKind::InvalidData);

        let mut truncated = 10_u32.to_ne_bytes().to_vec();
        truncated.push(b'x');
        let error = read_frame(&mut truncated.as_slice()).unwrap_err();
        assert_eq!(error.kind(), ErrorKind::UnexpectedEof);

        let content = vec![0; MAX_FRAME_BYTES as usize + 1];
        assert!(write_frame(&mut Vec::new(), &content).is_err());
    }
}
