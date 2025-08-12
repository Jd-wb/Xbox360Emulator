//! # XEX Encryption Module
//! 
//! AES-CBC decryption for Xbox 360 XEX files

use anyhow::{Result, Context, bail};
use aes::{Aes128, Aes256};
use cbc::cipher::{BlockDecryptMut, KeyIvInit};
use cbc::Decryptor as CbcDecryptor;
use cbc::cipher::block_padding::ZeroPadding;

/// Decrypt AES-CBC encrypted data with the provided key and IV.
/// Supports AES-128 (16-byte key) and AES-256 (32-byte key).
pub fn decrypt_aes_cbc(encrypted_data: &[u8], key: &[u8], iv: &[u8]) -> Result<Vec<u8>> {
    if iv.len() != 16 { bail!("IV must be 16 bytes"); }
    let mut buffer = encrypted_data.to_vec();

    match key.len() {
        16 => {
            type Aes128CbcDec = CbcDecryptor<Aes128>;
            // ZeroPadding: XEX blocks are block-aligned already; this preserves length
            let dec = Aes128CbcDec::new_from_slices(key, iv)
                .context("AES-128 init failed")?;
            let plaintext = dec
                .decrypt_padded_mut::<ZeroPadding>(&mut buffer)
                .map_err(|_| anyhow::anyhow!("AES-128 decryption failed"))?;
            Ok(plaintext.to_vec())
        }
        32 => {
            type Aes256CbcDec = CbcDecryptor<Aes256>;
            let dec = Aes256CbcDec::new_from_slices(key, iv)
                .context("AES-256 init failed")?;
            let plaintext = dec
                .decrypt_padded_mut::<ZeroPadding>(&mut buffer)
                .map_err(|_| anyhow::anyhow!("AES-256 decryption failed"))?;
            Ok(plaintext.to_vec())
        }
        _ => bail!("Unsupported AES key length: {} (must be 16 or 32)", key.len()),
    }
}

/// Parse hex string into bytes (ignores spaces and colons)
pub fn parse_hex_bytes(s: &str) -> Result<Vec<u8>> {
    let filtered: String = s.chars().filter(|c| c.is_ascii_hexdigit()).collect();
    if filtered.len() % 2 != 0 { bail!("Hex string length must be even"); }
    let bytes = (0..filtered.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&filtered[i..i+2], 16))
        .collect::<std::result::Result<Vec<u8>, _>>()
        .context("Invalid hex string")?;
    Ok(bytes)
} 