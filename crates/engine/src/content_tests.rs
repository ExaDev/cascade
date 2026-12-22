use super::*;

/// A source over bytes in memory.
#[derive(Debug)]
struct Slice(&'static [u8]);

#[async_trait]
impl ContentSource for Slice {
    fn len(&self) -> u64 {
        self.0.len() as u64
    }

    async fn read_exact_at(&self, offset: u64, buf: &mut [u8]) -> io::Result<()> {
        let start = usize::try_from(offset).unwrap();
        buf.copy_from_slice(&self.0[start..start + buf.len()]);
        Ok(())
    }
}

/// Walking either form in pieces yields the content, and the two agree.
#[tokio::test]
async fn pieces_of_either_form_make_up_the_content() {
    let source = Slice(b"0123456789");
    for content in [Content::Bytes(b"0123456789"), Content::Source(&source)] {
        let (mut offset, mut pieces, mut buf) = (0, Vec::new(), Vec::new());
        loop {
            let piece = content.piece(offset, 4, &mut buf).await.unwrap();
            if piece.is_empty() {
                break;
            }
            offset += piece.len() as u64;
            pieces.push(piece.to_vec());
        }
        assert_eq!(pieces, [&b"0123"[..], b"4567", b"89"]);
        assert_eq!(content.to_bytes().await.unwrap().as_ref(), b"0123456789");
        assert_eq!(content.piece(11, 4, &mut buf).await.unwrap(), b"");
    }
}
