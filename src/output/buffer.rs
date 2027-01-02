use std::io::{self, Write};

/// Batches encoded bytes on the stack. The caller owns the destination and flushes it.
pub(super) struct ByteBuffer<'a, W: ?Sized> {
    output: &'a mut W,
    bytes: [u8; 4096],
    len: usize,
}

impl<'a, W: Write + ?Sized> ByteBuffer<'a, W> {
    pub(super) fn new(output: &'a mut W) -> Self {
        Self {
            output,
            bytes: [0; 4096],
            len: 0,
        }
    }

    pub(super) fn extend(&mut self, bytes: impl IntoIterator<Item = u8>) -> io::Result<()> {
        for byte in bytes {
            self.bytes[self.len] = byte;
            self.len += 1;
            if self.len == self.bytes.len() {
                self.output.write_all(&self.bytes)?;
                self.len = 0;
            }
        }
        Ok(())
    }

    pub(super) fn finish(self) -> io::Result<()> {
        self.output.write_all(&self.bytes[..self.len])
    }
}
