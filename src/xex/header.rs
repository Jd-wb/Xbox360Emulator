//! # XEX Header Structures
//! 
//! Implementation of Xbox 360 XEX header format
//! Based on Free60 documentation: https://free60.org/System-Software/Formats/XEX/

use anyhow::{Result, Context};
use byteorder::{BigEndian, ReadBytesExt};
use std::io::{Read, Cursor};

use super::XEX2_MAGIC;

/// XEX2 main header (24 bytes)
/// 
/// Xbox 360 uses Big Endian byte ordering
#[derive(Debug, Clone)]
pub struct XexHeader {
    /// Magic signature: "XEX2" (0x58455832)
    pub magic: u32,
    
    /// Module behavior flags
    pub module_flags: u32,
    
    /// Offset to PE data (usually 0x2000)
    pub pe_data_offset: u32,
    
    /// Reserved field (must be 0)
    pub reserved: u32,
    
    /// Offset to security information
    pub security_info_offset: u32,
    
    /// Number of optional headers
    pub optional_header_count: u32,
}

impl XexHeader {
    /// Parse XEX header from cursor
    pub fn parse(cursor: &mut Cursor<&Vec<u8>>) -> Result<Self> {
        let magic = cursor.read_u32::<BigEndian>()
            .context("Failed to read magic")?;
        
        if magic != XEX2_MAGIC {
            return Err(anyhow::anyhow!("Invalid XEX magic: 0x{:08X}, expected 0x{:08X}", magic, XEX2_MAGIC));
        }
        
        let module_flags = cursor.read_u32::<BigEndian>()
            .context("Failed to read module flags")?;
        
        let pe_data_offset = cursor.read_u32::<BigEndian>()
            .context("Failed to read PE data offset")?;
        
        let reserved = cursor.read_u32::<BigEndian>()
            .context("Failed to read reserved field")?;
        
        let security_info_offset = cursor.read_u32::<BigEndian>()
            .context("Failed to read security info offset")?;
        
        let optional_header_count = cursor.read_u32::<BigEndian>()
            .context("Failed to read optional header count")?;
        
        Ok(XexHeader {
            magic,
            module_flags,
            pe_data_offset,
            reserved,
            security_info_offset,
            optional_header_count,
        })
    }
    
    /// Check if this is a valid XEX2 header
    pub fn is_valid(&self) -> bool {
        self.magic == XEX2_MAGIC
    }
    
    /// Get human-readable module flags
    pub fn get_module_flags_description(&self) -> Vec<&'static str> {
        let mut flags = Vec::new();
        
        if self.module_flags & 0x00000001 != 0 { flags.push("Title Module"); }
        if self.module_flags & 0x00000002 != 0 { flags.push("Exports To Title"); }
        if self.module_flags & 0x00000004 != 0 { flags.push("System Debugger"); }
        if self.module_flags & 0x00000008 != 0 { flags.push("DLL Module"); }
        if self.module_flags & 0x00000010 != 0 { flags.push("Module Patch"); }
        if self.module_flags & 0x00000020 != 0 { flags.push("Patch Full"); }
        if self.module_flags & 0x00000040 != 0 { flags.push("Patch Delta"); }
        if self.module_flags & 0x00000080 != 0 { flags.push("User Mode"); }
        
        flags
    }
}

/// Security information structure
#[derive(Debug, Clone)]
pub struct SecurityInfo {
    /// Size of security header
    pub header_size: u32,
    
    /// Total image size
    pub image_size: u32,
    
    /// RSA-2048 signature (256 bytes)
    pub rsa_signature: Vec<u8>,
    
    /// Unknown field
    pub unknown_field: u32,
    
    /// Image behavior flags
    pub image_flags: u32,
    
    /// Preferred load address
    pub load_address: u32,
    
    /// SHA-1 hash of sections (20 bytes)
    pub section_digest: Vec<u8>,
    
    /// Number of import tables
    pub import_table_count: u32,
    
    /// SHA-1 hash of import tables (20 bytes)
    pub import_digest: Vec<u8>,
    
    /// XGMI hash (20 bytes)
    pub xgmi_digest: Vec<u8>,
    
    /// Media identifier (16 bytes)
    pub media_id: Vec<u8>,
    
    /// File format information (16 bytes)
    pub file_format_info: Vec<u8>,
}

impl SecurityInfo {
    /// Parse security information from cursor
    pub fn parse(cursor: &mut Cursor<&Vec<u8>>) -> Result<Self> {
        let header_size = cursor.read_u32::<BigEndian>()
            .context("Failed to read security header size")?;
        
        let image_size = cursor.read_u32::<BigEndian>()
            .context("Failed to read image size")?;
        
        // Read RSA signature (256 bytes)
        let mut rsa_signature = vec![0u8; 256];
        cursor.read_exact(&mut rsa_signature)
            .context("Failed to read RSA signature")?;
        
        let unknown_field = cursor.read_u32::<BigEndian>()
            .context("Failed to read unknown field")?;
        
        let image_flags = cursor.read_u32::<BigEndian>()
            .context("Failed to read image flags")?;
        
        let load_address = cursor.read_u32::<BigEndian>()
            .context("Failed to read load address")?;
        
        // Read section digest (20 bytes)
        let mut section_digest = vec![0u8; 20];
        cursor.read_exact(&mut section_digest)
            .context("Failed to read section digest")?;
        
        let import_table_count = cursor.read_u32::<BigEndian>()
            .context("Failed to read import table count")?;
        
        // Read import digest (20 bytes)
        let mut import_digest = vec![0u8; 20];
        cursor.read_exact(&mut import_digest)
            .context("Failed to read import digest")?;
        
        // Read XGMI digest (20 bytes)
        let mut xgmi_digest = vec![0u8; 20];
        cursor.read_exact(&mut xgmi_digest)
            .context("Failed to read XGMI digest")?;
        
        // Read media ID (16 bytes)
        let mut media_id = vec![0u8; 16];
        cursor.read_exact(&mut media_id)
            .context("Failed to read media ID")?;
        
        // Read file format info (16 bytes)
        let mut file_format_info = vec![0u8; 16];
        cursor.read_exact(&mut file_format_info)
            .context("Failed to read file format info")?;
        
        Ok(SecurityInfo {
            header_size,
            image_size,
            rsa_signature,
            unknown_field,
            image_flags,
            load_address,
            section_digest,
            import_table_count,
            import_digest,
            xgmi_digest,
            media_id,
            file_format_info,
        })
    }
    
    /// Print detailed security information
    pub fn print_details(&self) {
        println!("Header size: {} bytes", self.header_size);
        println!("Image size: {} bytes ({:.2} MB)", self.image_size, self.image_size as f64 / 1024.0 / 1024.0);
        println!("Image flags: 0x{:08X}", self.image_flags);
        println!("Load address: 0x{:08X}", self.load_address);
        println!("Import table count: {}", self.import_table_count);
        
        // Print hashes
        print!("Section digest: ");
        for byte in &self.section_digest {
            print!("{:02X}", byte);
        }
        println!();
        
        print!("Media ID: ");
        for byte in &self.media_id {
            print!("{:02X}", byte);
        }
        println!();
    }
} 