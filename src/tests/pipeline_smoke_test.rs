//! # Pipeline Smoke Test
//! 
//! Build a minimal XEX buffer and ensure parsing + PE extraction works.

use crate::xex::XexFile;
use crate::xex::XEX2_MAGIC;
use crate::error::EmulatorError;
use tempfile::NamedTempFile;
use std::io::Write;

#[test]
fn test_minimal_xex_parsing_and_pe_extraction() -> Result<(), EmulatorError> {
    // Construct minimal XEX
    // Header: 24 bytes, big-endian fields
    let mut buf: Vec<u8> = Vec::new();

    // magic
    buf.extend_from_slice(&XEX2_MAGIC.to_be_bytes());
    // module_flags
    buf.extend_from_slice(&0u32.to_be_bytes());
    // pe_data_offset (0x80)
    buf.extend_from_slice(&0x80u32.to_be_bytes());
    // reserved
    buf.extend_from_slice(&0u32.to_be_bytes());
    // security_info_offset
    buf.extend_from_slice(&0u32.to_be_bytes());
    // optional_header_count (2 entries)
    buf.extend_from_slice(&2u32.to_be_bytes());

    // Optional header 0: EntryPoint (ID 0x10100), value 0x82000010
    buf.extend_from_slice(&0x0001_0100u32.to_be_bytes());
    buf.extend_from_slice(&0x8200_0010u32.to_be_bytes());

    // Optional header 1: ImageBaseAddress (ID 0x10201), value 0x82000000
    buf.extend_from_slice(&0x0001_0201u32.to_be_bytes());
    buf.extend_from_slice(&0x8200_0000u32.to_be_bytes());

    // Pad up to 0x80
    if buf.len() < 0x80 {
        buf.resize(0x80, 0u8);
    }

    // Place unencrypted PE marker at offset 0x80
    buf.push(0x4D); // 'M'
    buf.push(0x5A); // 'Z'
    buf.extend_from_slice(&[0u8; 14]);

    // Write to temp file
    let mut tmp = NamedTempFile::new().map_err(|e| EmulatorError::AnyhowError(e.into()))?;
    tmp.write_all(&buf).map_err(|e| EmulatorError::AnyhowError(e.into()))?;
    let path = tmp.path().to_path_buf();

    // Load and verify
    let xex = XexFile::load(&path)?;
    assert_eq!(xex.get_entry_point(), Some(0x8200_0010));
    assert_eq!(xex.get_image_base(), Some(0x8200_0000));

    let exe = xex.get_executable_data()?;
    assert!(exe.len() >= 2 && exe[0] == 0x4D && exe[1] == 0x5A, "PE header MZ missing");

    Ok(())
} 