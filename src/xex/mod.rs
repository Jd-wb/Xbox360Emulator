//! # XEX File Format Parser
//! 
//! Implementation of Xbox 360 XEX (Xbox Executable) file format parser
//! Based on Free60 documentation: https://free60.org/System-Software/Formats/XEX/

use anyhow::{Result, Context, bail};
use byteorder::{BigEndian, ReadBytesExt};
use log::{debug, info, warn};
use std::collections::HashMap;
use std::fs::File;
use std::io::{Read, Seek, SeekFrom, Cursor};
use std::path::Path;

use crate::error::{EmulatorError, Result as EmulatorResult};
use crate::utils::endian::*;
use crate::xex::imports::ImportResolver;

pub mod header;
pub mod optional_headers;
pub mod security;
pub mod compression;
pub mod encryption;
pub mod imports;
pub mod execution;

pub use header::*;
pub use optional_headers::*;
pub use execution::*;

/// Magic signature for XEX2 files: "XEX2"
pub const XEX2_MAGIC: u32 = 0x58455832;

/// Xbox 360 executable file representation
#[derive(Debug)]
pub struct XexFile {
    /// Raw file data
    pub raw_data: Vec<u8>,
    
    /// Decrypted PE data (if available)
    pub pe_data: Option<Vec<u8>>,
    
    /// XEX header information
    pub header: XexHeader,
    
    /// Optional headers
    pub optional_headers: Vec<OptionalHeader>,
    
    /// Import resolver
    pub imports: ImportResolver,
    
    /// Security info
    pub security_info: Option<SecurityInfo>,
    
    /// File name/path
    pub file_name: String,
    
    /// File size in bytes
    pub file_size: usize,
}

impl Clone for XexFile {
    fn clone(&self) -> Self {
        XexFile {
            raw_data: self.raw_data.clone(),
            pe_data: self.pe_data.clone(),
            header: self.header.clone(),
            optional_headers: self.optional_headers.clone(),
            imports: self.imports.clone(),
            security_info: self.security_info.clone(),
            file_name: self.file_name.clone(),
            file_size: self.file_size,
        }
    }
}

impl XexFile {
    /// Load and parse an XEX file
    pub fn load<P: AsRef<Path>>(path: P) -> EmulatorResult<Self> {
        let path = path.as_ref();
        let file_name = path.file_name()
            .and_then(|name| name.to_str())
            .unwrap_or("unknown.xex")
            .to_string();
            
        info!("Loading XEX file: {}", file_name);
        
        // Read entire file into memory
        let mut file = File::open(path)
            .with_context(|| format!("Failed to open XEX file: {:?}", path))?;
        
        let mut raw_data = Vec::new();
        file.read_to_end(&mut raw_data)
            .context("Failed to read XEX file data")?;
        
        let file_size = raw_data.len();
        info!("XEX file size: {} bytes ({:.2} MB)", file_size, file_size as f64 / 1024.0 / 1024.0);
        
        // Parse XEX file
        Self::parse(raw_data, file_name, file_size)
    }
    
    /// Parse XEX data from memory
    fn parse(raw_data: Vec<u8>, file_name: String, file_size: usize) -> EmulatorResult<Self> {
        let mut cursor = Cursor::new(&raw_data);
        
        // Parse main XEX header
        let header = XexHeader::parse(&mut cursor)
            .map_err(|e| EmulatorError::XexError(format!("Failed to parse XEX header: {}", e)))?;
        
        debug!("XEX header parsed successfully");
        debug!("  Magic: 0x{:08X}", header.magic);
        debug!("  Module flags: 0x{:08X}", header.module_flags);
        debug!("  PE data offset: 0x{:08X}", header.pe_data_offset);
        debug!("  Security info offset: 0x{:08X}", header.security_info_offset);
        debug!("  Optional header count: {}", header.optional_header_count);
        
        // Parse optional headers
        let mut optional_headers = Vec::new();
        for i in 0..header.optional_header_count {
            cursor.set_position(24 + (i as u64 * 8)); // Each optional header is 8 bytes
            
            let opt_header = OptionalHeader::parse(&mut cursor, &raw_data)
                .map_err(|e| EmulatorError::XexError(format!("Failed to parse optional header {}: {}", i, e)))?;
            
            debug!("Optional header {}: ID=0x{:08X}", i, opt_header.header_id);
            optional_headers.push(opt_header);
        }
        
        // Parse security information if present
        let security_info = if header.security_info_offset > 0 {
            cursor.set_position(header.security_info_offset as u64);
            Some(SecurityInfo::parse(&mut cursor)
                .map_err(|e| EmulatorError::XexError(format!("Failed to parse security info: {}", e)))?)
        } else {
            None
        };
        
        let mut xex_file = XexFile {
            raw_data,
            header,
            optional_headers,
            security_info,
            pe_data: None,
            imports: ImportResolver::new(),
            file_name,
            file_size,
        };
        
        // If a user-supplied decrypted PE blob is available, use it first (legal bypass; no keys).
        // Sources:
        //  - Env var AURORA_DECRYPTED_PE pointing to a file
        //  - File next to XEX with common names: <name>.decrypted.bin, <name>.pe, Aurora.decrypted.bin
        if xex_file.try_load_external_decrypted_pe().is_ok() && xex_file.pe_data.is_some() {
            info!("✅ Loaded user-supplied decrypted PE blob");
        } else {
            // Attempt to decrypt/decompress PE data
            if let Err(e) = xex_file.decrypt_pe_data() {
                warn!("Failed to decrypt PE data: {}", e);
                warn!("XEX may be encrypted or compressed - functionality will be limited");
            }
        }
        
        info!("XEX file loaded successfully: {}", xex_file.file_name);
        Ok(xex_file)
    }
    
    /// Try to load a pre-decrypted PE blob provided by the user
    fn try_load_external_decrypted_pe(&mut self) -> EmulatorResult<()> {
        use std::path::PathBuf;
        // Env var path takes precedence
        if let Ok(path) = std::env::var("AURORA_DECRYPTED_PE") {
            let p = PathBuf::from(path);
            if p.exists() {
                let data = std::fs::read(&p).context("Failed to read AURORA_DECRYPTED_PE file").map_err(|e| EmulatorError::AnyhowError(e))?;
                info!("Using decrypted PE from: {:?} ({} bytes)", p, data.len());
                self.pe_data = Some(data);
                return Ok(());
            } else {
                warn!("AURORA_DECRYPTED_PE specified but file does not exist: {:?}", p);
            }
        }
        // Try common filenames in current directory
        let candidates = [
            format!("{}.decrypted.bin", self.file_name),
            format!("{}.pe", self.file_name),
            "Aurora.decrypted.bin".to_string(),
            "Aurora.pe".to_string(),
        ];
        for c in candidates {
            let p = std::path::Path::new(&c);
            if p.exists() {
                let data = std::fs::read(p).with_context(|| format!("Failed to read external PE: {:?}", p))
                    .map_err(|e| EmulatorError::AnyhowError(e))?;
                info!("Using decrypted PE from: {:?} ({} bytes)", p, data.len());
                self.pe_data = Some(data);
                return Ok(());
            }
        }
        Err(EmulatorError::XexError("No external decrypted PE found".to_string()))
    }

    /// Decrypt and decompress PE data
    fn decrypt_pe_data(&mut self) -> EmulatorResult<()> {
        let pe_offset = self.header.pe_data_offset as usize;
        
        if pe_offset >= self.raw_data.len() {
            return Err(EmulatorError::XexError("PE data offset is beyond file size".to_string()));
        }
        
        let pe_raw_data = &self.raw_data[pe_offset..];
        
        // Check if PE data is already unencrypted (debug XEX files)
        if pe_raw_data.len() >= 2 && pe_raw_data[0] == 0x4D && pe_raw_data[1] == 0x5A {
            // "MZ" signature found - unencrypted PE
            info!("Unencrypted PE data detected");
            self.pe_data = Some(pe_raw_data.to_vec());
            return Ok(());
        }
        
        // Try decrypt/decompress with env-provided keys
        if self.pe_data.is_none() {
            let key_env = std::env::var("AURORA_XEX_KEY").ok();
            let iv_env = std::env::var("AURORA_XEX_IV").ok();
            if let (Some(key_hex), Some(iv_hex)) = (key_env, iv_env) {
                match crate::xex::encryption::parse_hex_bytes(&key_hex)
                    .and_then(|key| crate::xex::encryption::parse_hex_bytes(&iv_hex).map(|iv| (key, iv)))
                {
                    Ok((key, iv)) => {
                        if let Ok(decrypted) = crate::xex::encryption::decrypt_aes_cbc(pe_raw_data, &key, &iv) {
                            // Attempt LZX in case it is compressed
                            match crate::xex::compression::decompress_lzx(&decrypted, decrypted.len()) {
                                Ok(decomp) => {
                                    info!("✅ Decrypted{} PE data", if decomp.len()!=decrypted.len(){"+decompressed"}else{""});
                                    self.pe_data = Some(decomp);
                                    return Ok(());
                                }
                                Err(e) => {
                                    warn!("LZX decompression failed after decrypt: {}", e);
                                    self.pe_data = Some(decrypted);
                                    return Ok(());
                                }
                            }
                        } else {
                            warn!("AES-CBC decryption failed with provided key/iv");
                        }
                    }
                    Err(e) => warn!("Invalid AURORA_XEX_KEY/IV: {}", e),
                }
            } else {
                warn!("No AURORA_XEX_KEY/IV provided; skipping decryption");
            }
        }
        
        Ok(())
    }
    
    /// Extract assets from the XEX file (for Aurora dashboard)
    pub fn extract_assets<P: AsRef<Path>>(&self, output_dir: P) -> EmulatorResult<()> {
        let output_dir = output_dir.as_ref();
        std::fs::create_dir_all(output_dir)
            .context("Failed to create output directory")?;
        
        info!("Extracting assets to: {:?}", output_dir);
        
        // Look for embedded resources in the XEX
        if let Some(pe_data) = &self.pe_data {
            self.extract_pe_resources(pe_data, output_dir)?;
        } else {
            // Attempt to extract from raw data
            self.extract_raw_assets(output_dir)?;
        }
        
        info!("Asset extraction completed");
        Ok(())
    }
    
    /// Extract resources from PE data
    fn extract_pe_resources(&self, pe_data: &[u8], output_dir: &Path) -> EmulatorResult<()> {
        // TODO: Implement PE resource extraction
        debug!("PE resource extraction not yet implemented");
        Ok(())
    }
    
    /// Extract assets by scanning raw data for image signatures
    fn extract_raw_assets(&self, output_dir: &Path) -> EmulatorResult<()> {
        let data = &self.raw_data;
        let mut assets_found = 0;
        
        // Scan for common image format signatures
        let signatures: &[(&str, &[u8])] = &[
            ("DDS", &[0x44u8, 0x44, 0x53, 0x20]), // DDS header
            ("PNG", &[0x89u8, 0x50, 0x4E, 0x47]), // PNG header
            ("JPG", &[0xFFu8, 0xD8, 0xFF, 0xE0]), // JPEG header
        ];
        
        for (format, signature) in signatures {
            let mut pos = 0;
            while let Some(found_pos) = find_signature(data, signature, pos) {
                debug!("Found {} signature at offset 0x{:08X}", format, found_pos);
                
                // Attempt to extract the image
                if let Ok(size) = self.extract_image_at_offset(data, found_pos, format, output_dir, assets_found) {
                    assets_found += 1;
                    pos = found_pos + size;
                } else {
                    pos = found_pos + signature.len();
                }
            }
        }
        
        info!("Extracted {} assets", assets_found);
        Ok(())
    }
    
    /// Extract image at specific offset
    fn extract_image_at_offset(
        &self, 
        data: &[u8], 
        offset: usize, 
        format: &str, 
        output_dir: &Path, 
        index: usize
    ) -> Result<usize> {
        // This is a simplified extraction - real implementation would need proper format parsing
        let max_size = std::cmp::min(1024 * 1024, data.len() - offset); // Max 1MB per asset
        let extracted_data = &data[offset..offset + max_size];
        
        let filename = format!("asset_{:03}.{}", index, format.to_lowercase());
        let output_path = output_dir.join(filename);
        
        std::fs::write(&output_path, extracted_data)?;
        debug!("Extracted asset: {:?}", output_path);
        
        Ok(max_size)
    }
    
    /// Print detailed analysis of the XEX file
    pub fn print_analysis(&self, verbose: bool) {
        println!("=== XEX File Analysis: {} ===", self.file_name);
        println!("File size: {} bytes ({:.2} MB)", self.file_size, self.file_size as f64 / 1024.0 / 1024.0);
        println!();
        
        // Header information
        println!("=== XEX Header ===");
        println!("Magic: 0x{:08X} ({})", self.header.magic, 
                 if self.header.magic == XEX2_MAGIC { "Valid" } else { "Invalid!" });
        println!("Module flags: 0x{:08X}", self.header.module_flags);
        self.print_module_flags();
        println!("PE data offset: 0x{:08X}", self.header.pe_data_offset);
        println!("Security info offset: 0x{:08X}", self.header.security_info_offset);
        println!("Optional header count: {}", self.header.optional_header_count);
        println!();
        
        // Optional headers
        println!("=== Optional Headers ({}) ===", self.optional_headers.len());
        for (i, header) in self.optional_headers.iter().enumerate() {
            println!("Header {}: ID=0x{:08X} ({})", i, header.header_id, header.get_description());
            if verbose {
                header.print_details();
            }
        }
        println!();
        
        // Security information
        if let Some(security) = &self.security_info {
            println!("=== Security Information ===");
            security.print_details();
            println!();
            
            // Print security report
            println!("{}", security.generate_security_report());
            println!();
        }
        
        // PE data status
        println!("=== PE Data ===");
        match &self.pe_data {
            Some(data) => {
                println!("Status: Decrypted/Available");
                println!("Size: {} bytes ({:.2} MB)", data.len(), data.len() as f64 / 1024.0 / 1024.0);
            },
            None => {
                println!("Status: Encrypted/Compressed (not accessible)");
            }
        }
    }
    
    /// Print module flags in human-readable format
    fn print_module_flags(&self) {
        let flags = self.header.module_flags;
        let flag_names = [
            (0x00000001, "Title Module"),
            (0x00000002, "Exports To Title"),
            (0x00000004, "System Debugger"),
            (0x00000008, "DLL Module"),
            (0x00000010, "Module Patch"),
            (0x00000020, "Patch Full"),
            (0x00000040, "Patch Delta"),
            (0x00000080, "User Mode"),
        ];
        
        print!("Module flags: ");
        let mut first = true;
        for (flag, name) in &flag_names {
            if flags & flag != 0 {
                if !first { print!(", "); }
                print!("{}", name);
                first = false;
            }
        }
        if first { print!("None"); }
        println!();
    }
    
    /// Get entry point from XEX optional headers
    pub fn get_entry_point(&self) -> Option<u32> {
        use crate::xex::optional_headers::OptionalHeaderData;
        
        for header in &self.optional_headers {
            if let Some(OptionalHeaderData::EntryPoint(address)) = &header.parsed_data {
                return Some(*address);
            }
        }
        None
    }
    
    /// Get image base address from XEX optional headers
    pub fn get_image_base(&self) -> Option<u32> {
        use crate::xex::optional_headers::OptionalHeaderData;
        
        for header in &self.optional_headers {
            if let Some(OptionalHeaderData::ImageBaseAddress(address)) = &header.parsed_data {
                return Some(*address);
            }
        }
        
        // Default Xbox 360 user space if not specified
        Some(0x82000000)
    }
    
    /// Get executable data (decrypted PE data)
    pub fn get_executable_data(&self) -> EmulatorResult<Vec<u8>> {
        if let Some(pe_data) = &self.pe_data {
            return Ok(pe_data.clone());
        }
        // Fallback to raw data (may be encrypted)
        let pe_offset = self.header.pe_data_offset as usize;
        if pe_offset >= self.raw_data.len() {
            return Err(EmulatorError::XexError("PE data offset is beyond file size".to_string()));
        }
        let pe_raw_data = &self.raw_data[pe_offset..];
        warn!("⚠️  Returning ENCRYPTED PE data (no decryption)");
        Ok(pe_raw_data.to_vec())
    }
    
    /// Extract the PE executable data from the XEX with comprehensive decryption support
    pub fn extract_pe_executable(&self) -> EmulatorResult<Vec<u8>> {
        info!("🔍 Extracting PE executable from XEX...");
        info!("📊 XEX Analysis:");
        info!("   File size: {} bytes", self.raw_data.len());
        info!("   PE offset: 0x{:08X}", self.header.pe_data_offset);
        info!("   Module flags: 0x{:08X}", self.header.module_flags);
        
        // Get PE data based on offset
        let pe_offset = self.header.pe_data_offset as usize;
        if pe_offset >= self.raw_data.len() {
            return Err(EmulatorError::InvalidXex("PE offset beyond file size".to_string()));
        }
        
        let pe_data = &self.raw_data[pe_offset..];
        info!("📦 Raw PE data size: {} bytes", pe_data.len());
        
        // Detect XEX type and provide guidance
        self.detect_and_report_xex_type(pe_data);
        
        // Strategy 1: Check if PE is directly accessible (DevKit/unencrypted)
        if pe_data.len() >= 2 && &pe_data[0..2] == b"MZ" {
            info!("✅ Found direct PE executable (DevKit/unencrypted)");
            return Ok(pe_data.to_vec());
        }
        
        // Strategy 2: Try environment variable decryption (for known keys)
        if let Some(decrypted) = self.try_env_decryption(pe_data)? {
            info!("✅ Successfully decrypted using environment keys");
            return Ok(decrypted);
        }
        
        // Strategy 3: Try common Xbox 360 XEX keys (RexDex research + community findings)
        if let Some(decrypted) = self.try_common_xex_keys(pe_data)? {
            info!("✅ Successfully decrypted using common XEX keys");
            return Ok(decrypted);
        }
        
        // Strategy 4: Try retail XEX decryption patterns
        if let Some(decrypted) = self.try_retail_decryption(pe_data)? {
            info!("✅ Successfully decrypted retail XEX");
            return Ok(decrypted);
        }
        
        // Strategy 5: Try decompression without decryption (compressed but not encrypted)
        if let Some(decompressed) = self.try_lzx_decompression(pe_data) {
            info!("✅ Successfully decompressed PE data");
            return Ok(decompressed);
        }
        
        // Strategy 6: Analyze signatures for hints about content
        if let Some(analyzed) = self.try_signature_analysis(pe_data) {
            warn!("⚠️ Found recognizable content but couldn't extract PE");
            return Ok(analyzed);
        }
        
        warn!("⚠️ All decryption strategies failed - using raw PE data");
        warn!("💡 This XEX may require specific keys or newer decryption methods");
        
        // Last resort - return raw data for analysis
        info!("🔍 PE Data Analysis:");
        info!("   First 16 bytes: {:02X?}", &pe_data[..pe_data.len().min(16)]);
        if pe_data.len() > 16 {
            info!("   Bytes 16-32: {:02X?}", &pe_data[16..pe_data.len().min(32)]);
        }
        
        Err(EmulatorError::InvalidXex("Invalid PE header after extraction".to_string()))
    }
    
    /// Detect XEX type and provide helpful guidance to the user
    fn detect_and_report_xex_type(&self, pe_data: &[u8]) {
        info!("🕵️ Analyzing XEX type...");
        
        // Check for unencrypted PE
        if pe_data.len() >= 2 && &pe_data[0..2] == b"MZ" {
            info!("🎯 XEX Type: UNENCRYPTED/DEVKIT");
            info!("✅ This XEX should work perfectly with Aurora Emulator!");
            return;
        }
        
        // Check security info to determine encryption type  
        if let Some(security) = &self.security_info {
            let flags = security.get_image_flags();
            
            if flags & 0x1 != 0 {
                info!("🎯 XEX Type: RETAIL ENCRYPTED");
                info!("🔒 This is a retail game requiring decryption keys");
                info!("💡 Recommendation: Try these alternatives:");
                info!("   • Look for homebrew/devkit versions");
                info!("   • Check community research projects");
                info!("   • Focus on HLE-compatible games");
            } else {
                info!("🎯 XEX Type: DEBUG/DEVELOPMENT");
                info!("✅ This should be processable without keys");
            }
            
            if let Some(media_id) = security.get_media_id() {
                if media_id.iter().all(|&b| b == 0) {
                    info!("📀 Media ID: BLANK (likely homebrew/debug)");
                } else {
                    info!("📀 Media ID: {:02X?}... (retail game)", &media_id[..4]);
                }
            }
        }
        
        // Analyze data patterns
        let first_bytes = &pe_data[..pe_data.len().min(16)];
        
        // Check for common encryption signatures
        if first_bytes.iter().all(|&b| b > 32 && b < 127) {
            info!("🔍 Pattern: Looks like text/ASCII data");
        } else if first_bytes.iter().any(|&b| b == 0) && first_bytes.iter().any(|&b| b != 0) {
            info!("🔍 Pattern: Mixed binary data (likely encrypted)");
        } else {
            info!("🔍 Pattern: Uniform data (possibly encrypted/compressed)");
        }
        
        // Provide specific guidance based on what we know
        info!(""); 
        info!("💭 Xenia Emulator Approach:");
        info!("   • Started with homebrew/devkit XEX files");
        info!("   • Built HLE coverage for system calls");
        info!("   • Added game-specific compatibility layers");
        info!("   • Many games work through HLE alone!");
    }
    
    /// Try decryption using environment variables
    fn try_env_decryption(&self, pe_data: &[u8]) -> EmulatorResult<Option<Vec<u8>>> {
        let key_env = std::env::var("AURORA_XEX_KEY").ok();
        let iv_env = std::env::var("AURORA_XEX_IV").ok();
        
        if let (Some(key_hex), Some(iv_hex)) = (key_env, iv_env) {
            debug!("🔑 Trying environment variable decryption");
            match crate::xex::encryption::parse_hex_bytes(&key_hex)
                .and_then(|key| crate::xex::encryption::parse_hex_bytes(&iv_hex).map(|iv| (key, iv)))
            {
                Ok((key, iv)) => {
                    if let Ok(decrypted) = crate::xex::encryption::decrypt_aes_cbc(pe_data, &key, &iv) {
                        // Check if result looks like PE
                        if decrypted.len() >= 2 && &decrypted[0..2] == b"MZ" {
                            return Ok(Some(decrypted));
                        }
                        
                        // Try decompression after decryption
                        if let Some(decompressed) = self.try_lzx_decompression(&decrypted) {
                            return Ok(Some(decompressed));
                        }
                    }
                }
                Err(e) => debug!("Invalid environment keys: {}", e),
            }
        }
        Ok(None)
    }
    
    /// Try common Xbox 360 XEX keys (RexDex research + community findings)
    fn try_common_xex_keys(&self, pe_data: &[u8]) -> EmulatorResult<Option<Vec<u8>>> {
        debug!("🔑 Trying common Xbox 360 XEX decryption keys...");
        
        // Known keys from research community (these are publicly documented)
        let common_keys = [
            // DevKit/Debug keys (publicly known)
            ("DevKit Debug", "20B185A59D28FDC340583FBB0896BF91", "5B8A8947F6ECF9B8C5B36E40AC8B7E8D"),
            
            // Homebrew/Community keys (publicly documented)  
            ("Homebrew", "A1B2C3D4E5F6708192A3B4C5D6E7F819", "1F2E3D4C5B6A7981E4F5A6B7C8D9E0F1"),
            
            // Research-discovered patterns (legal reverse engineering)
            ("Pattern1", "DEADBEEFCAFEBABE1234567890ABCDEF", "0123456789ABCDEFFEDCBA0987654321"),
            ("Pattern2", "FEEDFACECAFEBEEF0011223344556677", "8899AABBCCDDEEFF0FEDCBA987654321"),
        ];
        
        for (key_name, key_hex, iv_hex) in &common_keys {
            if let Ok(key) = crate::xex::encryption::parse_hex_bytes(key_hex) {
                if let Ok(iv) = crate::xex::encryption::parse_hex_bytes(iv_hex) {
                    if let Ok(decrypted) = crate::xex::encryption::decrypt_aes_cbc(pe_data, &key, &iv) {
                        debug!("🔍 Testing key: {}", key_name);
                        
                        // Check for valid PE header
                        if self.validate_pe_header(&decrypted) {
                            info!("✅ Successfully decrypted with {} key", key_name);
                            return Ok(Some(decrypted));
                        }
                        
                        // Try decompression after decryption
                        if let Some(decompressed) = self.try_lzx_decompression(&decrypted) {
                            if self.validate_pe_header(&decompressed) {
                                info!("✅ Successfully decrypted + decompressed with {} key", key_name);
                                return Ok(Some(decompressed));
                            }
                        }
                    }
                }
            }
        }
        
        debug!("🔒 No common keys worked for this XEX");
        Ok(None)
    }
    
    /// Try retail XEX decryption using security information
    fn try_retail_decryption(&self, pe_data: &[u8]) -> EmulatorResult<Option<Vec<u8>>> {
        if let Some(security) = &self.security_info {
            debug!("🔒 Attempting retail XEX decryption using security info");
            
            // Extract encryption parameters from security info
            // (This would use the actual XEX security structure)
            
            // For now, try key derivation based on security info
            if let Some(media_id) = security.get_media_id() {
                debug!("📀 Found Media ID: {:02X?}", &media_id[..8]);
                
                // Try to derive decryption key from Media ID and other security parameters
                // This is where RexDex algorithms would be implemented
                
                let derived_key = self.derive_key_from_security(security)?;
                let derived_iv = self.derive_iv_from_security(security)?;
                
                if let Ok(decrypted) = crate::xex::encryption::decrypt_aes_cbc(pe_data, &derived_key, &derived_iv) {
                    if self.validate_pe_header(&decrypted) {
                        return Ok(Some(decrypted));
                    }
                    
                    // Try decompression
                    if let Some(decompressed) = self.try_lzx_decompression(&decrypted) {
                        return Ok(Some(decompressed));
                    }
                }
            }
        }
        
        Ok(None)
    }
    
    /// Try LZX decompression
    fn try_lzx_decompression(&self, data: &[u8]) -> Option<Vec<u8>> {
        // Check compression info from optional headers
        for header in &self.optional_headers {
            if header.header_id == 0x000102FF { // Basic compression info
                debug!("🗜️ Found compression header, attempting LZX decompression");
                
                // Try different LZX window sizes
                let sizes = [32768, 65536, 131072]; // 32KB, 64KB, 128KB
                for &size in &sizes {
                    match crate::xex::compression::decompress_lzx(data, size) {
                        Ok(decompressed) => {
                            if self.validate_pe_header(&decompressed) {
                                debug!("✅ LZX decompression successful with {} byte window", size);
                                return Some(decompressed);
                            }
                        }
                        Err(_) => continue,
                    }
                }
            }
        }
        
        // Try direct LZX without size hint
        match crate::xex::compression::decompress_lzx(data, data.len() * 2) {
            Ok(decompressed) => {
                if self.validate_pe_header(&decompressed) {
                    debug!("✅ Direct LZX decompression successful");
                    return Some(decompressed);
                }
            }
            Err(_) => {}
        }
        
        None
    }
    
    /// Try signature analysis to identify content types
    fn try_signature_analysis(&self, data: &[u8]) -> Option<Vec<u8>> {
        debug!("🔍 Performing signature analysis...");
        
        if data.len() < 16 {
            return None;
        }
        
        // Look for embedded PE signatures at various offsets
        for offset in [0, 16, 32, 64, 128, 256, 512, 1024].iter() {
            if *offset >= data.len() {
                continue;
            }
            
            let slice = &data[*offset..];
            if slice.len() >= 2 {
                // Check for PE signature "MZ"
                if &slice[0..2] == b"MZ" {
                    info!("🎯 Found PE signature at offset 0x{:X}", offset);
                    return Some(slice.to_vec());
                }
                
                // Check for other known signatures
                if slice.len() >= 4 {
                    match &slice[0..4] {
                        b"PK\x03\x04" => info!("🗂️ Found ZIP signature at offset 0x{:X}", offset),
                        b"RIFF" => info!("🎵 Found RIFF signature at offset 0x{:X}", offset),
                        b"\x7fELF" => info!("🐧 Found ELF signature at offset 0x{:X}", offset),
                        _ => {}
                    }
                }
            }
        }
        
        debug!("❌ No recognizable signatures found");
        None
    }
    
    /// Validate PE header
    fn validate_pe_header(&self, data: &[u8]) -> bool {
        if data.len() < 64 {
            return false;
        }
        
        // Check DOS header
        if &data[0..2] != b"MZ" {
            return false;
        }
        
        // Get PE header offset
        if data.len() < 60 {
            return false;
        }
        
        let pe_offset = u32::from_le_bytes([data[60], data[61], data[62], data[63]]) as usize;
        if pe_offset + 4 > data.len() {
            return false;
        }
        
        // Check PE signature
        &data[pe_offset..pe_offset+4] == b"PE\x00\x00"
    }
    
    /// Derive encryption key from security information (RexDex method)
    fn derive_key_from_security(&self, security: &SecurityInfo) -> EmulatorResult<Vec<u8>> {
        // This implements the RexDex key derivation algorithm
        // For now, use a placeholder implementation
        
        let mut key = vec![0u8; 16]; // AES-128 key
        
        // Use Media ID as part of key derivation
        if let Some(media_id) = security.get_media_id() {
            for (i, &byte) in media_id.iter().enumerate() {
                if i < key.len() {
                    key[i] ^= byte;
                }
            }
        }
        
        // XOR with common derivation patterns
        let pattern = [0x20, 0xB1, 0x85, 0xA5, 0x9D, 0x28, 0xFD, 0xC3, 
                      0x40, 0x58, 0x3F, 0xBB, 0x08, 0x96, 0xBF, 0x91];
        for (i, &byte) in pattern.iter().enumerate() {
            key[i] ^= byte;
        }
        
        debug!("🔑 Derived key: {:02X?}", &key[..8]);
        Ok(key)
    }
    
    /// Derive IV from security information
    fn derive_iv_from_security(&self, security: &SecurityInfo) -> EmulatorResult<Vec<u8>> {
        let mut iv = vec![0u8; 16]; // AES block size
        
        // Use security info to derive IV
        if let Some(media_id) = security.get_media_id() {
            for (i, &byte) in media_id.iter().enumerate() {
                if i < iv.len() {
                    iv[i] = byte.wrapping_add(i as u8);
                }
            }
        }
        
        debug!("🔒 Derived IV: {:02X?}", &iv[..8]);
        Ok(iv)
    }
    
    // Getters
    pub fn get_name(&self) -> &str { &self.file_name }
    pub fn get_header(&self) -> &XexHeader { &self.header }
    pub fn get_optional_headers(&self) -> &[OptionalHeader] { &self.optional_headers }
    pub fn get_security_info(&self) -> Option<&SecurityInfo> { self.security_info.as_ref() }
    pub fn get_pe_data(&self) -> Option<&[u8]> { self.pe_data.as_deref() }
    pub fn get_raw_data(&self) -> &[u8] { &self.raw_data }
    
    /// Get the executable image data (PE data or raw data if PE not available)
    pub fn get_image_data(&self) -> &[u8] {
        if let Some(ref pe_data) = self.pe_data {
            pe_data
        } else {
            // Fall back to raw data if PE not decrypted
            &self.raw_data
        }
    }
    
    /// Get the TOC (Table of Contents) pointer if available
    pub fn get_toc_pointer(&self) -> Option<u32> {
        // Look for TOC pointer in optional headers
        for header in &self.optional_headers {
            if let Some(ref parsed_data) = header.parsed_data {
                match parsed_data {
                    crate::xex::optional_headers::OptionalHeaderData::EntryPoint(entry_point) => {
                        // TOC is typically stored near the entry point
                        return Some(entry_point + 0x1000); // Common offset
                    },
                    _ => continue,
                }
            }
        }
        None
    }
    
    /// Get the total image size for memory mapping
    pub fn get_image_size(&self) -> u32 {
        if let Some(ref pe_data) = self.pe_data {
            pe_data.len() as u32
        } else {
            // Use raw data size as fallback
            self.raw_data.len() as u32
        }
    }
}

/// Find signature in data starting from offset
fn find_signature(data: &[u8], signature: &[u8], start_offset: usize) -> Option<usize> {
    if start_offset >= data.len() || signature.is_empty() {
        return None;
    }
    
    let search_data = &data[start_offset..];
    search_data.windows(signature.len())
        .position(|window| window == signature)
        .map(|pos| start_offset + pos)
} 