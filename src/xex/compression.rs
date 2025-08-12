//! # XEX Compression Module
//! 
//! LZX decompression for Xbox 360 XEX files

use anyhow::{Context, Result};

/// Decompress LZX-compressed data
/// The XEX PE payloads are typically LZX/LZXD-compressed. We attempt common window sizes.
pub fn decompress_lzx(compressed_data: &[u8], _uncompressed_size: usize) -> Result<Vec<u8>> {
    use lzxd::{Lzxd, WindowSize};

    // Try common window sizes used by Xbox 360 content
    let candidates = [WindowSize::KB32, WindowSize::KB64];

    for win in candidates.iter().copied() {
        let mut decoder = Lzxd::new(win);
        match decoder.decompress_next(compressed_data) {
            Ok(slice) => return Ok(slice.to_vec()),
            Err(_e) => continue,
        }
    }

    Err(anyhow::anyhow!("LZXD decompression failed for known window sizes"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lzx_invalid_stream_errors() {
        let input = b"not actually lzx";
        let result = decompress_lzx(input, 0);
        assert!(result.is_err());
    }
} 