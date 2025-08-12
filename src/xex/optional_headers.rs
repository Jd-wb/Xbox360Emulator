//! # XEX Optional Headers
//! 
//! Implementation of Xbox 360 XEX optional header format
//! Based on Free60 documentation: https://free60.org/System-Software/Formats/XEX/

use anyhow::{Result, Context};
use byteorder::{BigEndian, ReadBytesExt};
use std::io::{Read, Cursor};

/// XEX Optional Header (8 bytes)
#[derive(Debug, Clone)]
pub struct OptionalHeader {
    /// Header type identifier
    pub header_id: u32,
    
    /// Data value or offset to data
    pub data_or_offset: u32,
    
    /// Parsed header data (if available)
    pub parsed_data: Option<OptionalHeaderData>,
}

/// Parsed optional header data
#[derive(Debug, Clone)]
pub enum OptionalHeaderData {
    /// Entry point address
    EntryPoint(u32),
    
    /// Image base address
    ImageBaseAddress(u32),
    
    /// Original base address
    OriginalBaseAddress(u32),
    
    /// Default stack size
    DefaultStackSize(u32),
    
    /// Default heap size
    DefaultHeapSize(u32),
    
    /// Import libraries
    ImportLibraries(Vec<String>),
    
    /// Original PE name
    OriginalPeName(String),
    
    /// Execution ID (Media ID, Version, Base Version, Title ID)
    ExecutionId {
        media_id: [u32; 4],
        version: [u32; 4], 
        base_version: [u32; 4],
        title_id: [u32; 4],
    },
    
    /// Game ratings
    GameRatings {
        esrb: u8,
        pegi: u8,
        pegi_fi: u8,
        pegi_pt: u8,
        pegi_bbfc: u8,
        cero: u8,
        usk: u8,
        oflc_au: u8,
        oflc_nz: u8,
        kmrb: u8,
        brasil: u8,
        fpb: u8,
    },
    
    /// LAN key (16 bytes)
    LanKey([u8; 16]),
    
    /// System flags
    SystemFlags(u32),
    
    /// TLS information
    TlsInfo {
        slot_count: u32,
        raw_data_address: u32,
        data_size: u32,
        raw_data_size: u32,
    },
    
    /// Raw data (for unknown or complex headers)
    RawData(Vec<u8>),
}

impl OptionalHeader {
    /// Parse optional header from cursor
    pub fn parse(cursor: &mut Cursor<&Vec<u8>>, raw_data: &[u8]) -> Result<Self> {
        let header_id = cursor.read_u32::<BigEndian>()
            .context("Failed to read header ID")?;
        
        let data_or_offset = cursor.read_u32::<BigEndian>()
            .context("Failed to read data/offset")?;
        
        // Parse header data based on size calculation
        let parsed_data = Self::parse_header_data(header_id, data_or_offset, raw_data)?;
        
        Ok(OptionalHeader {
            header_id,
            data_or_offset,
            parsed_data,
        })
    }
    
    /// Parse header data based on header ID and size rules
    fn parse_header_data(header_id: u32, data_or_offset: u32, raw_data: &[u8]) -> Result<Option<OptionalHeaderData>> {
        // Handle special cases where data is directly in data_or_offset field
        match header_id {
            0x10100 => return Ok(Some(OptionalHeaderData::EntryPoint(data_or_offset))),
            0x10201 => return Ok(Some(OptionalHeaderData::ImageBaseAddress(data_or_offset))),
            0x10001 => return Ok(Some(OptionalHeaderData::OriginalBaseAddress(data_or_offset))),
            0x20200 => return Ok(Some(OptionalHeaderData::DefaultStackSize(data_or_offset))),
            0x20401 => return Ok(Some(OptionalHeaderData::DefaultHeapSize(data_or_offset))),
            0x30000 => return Ok(Some(OptionalHeaderData::SystemFlags(data_or_offset))),
            _ => {} // Continue with normal parsing
        }
        
        let size_type = header_id & 0xFF;
        
        // Determine if data is inline or needs to be read from offset
        let data = if size_type == 0x01 {
            // Data is stored inline in data_or_offset field
            vec![(data_or_offset >> 24) as u8, (data_or_offset >> 16) as u8, 
                 (data_or_offset >> 8) as u8, data_or_offset as u8]
        } else if size_type == 0xFF {
            // Variable size - read size from offset, then read data
            if data_or_offset as usize + 4 >= raw_data.len() {
                return Ok(None);
            }
            let size = u32::from_be_bytes([
                raw_data[data_or_offset as usize],
                raw_data[data_or_offset as usize + 1],
                raw_data[data_or_offset as usize + 2],
                raw_data[data_or_offset as usize + 3],
            ]);
            
            let start = data_or_offset as usize + 4;
            let end = start + size as usize;
            if end > raw_data.len() {
                return Ok(None);
            }
            raw_data[start..end].to_vec()
        } else {
            // Fixed size in DWORDs
            let size = size_type as usize * 4;
            let start = data_or_offset as usize;
            let end = start + size;
            if end > raw_data.len() {
                return Ok(None);
            }
            raw_data[start..end].to_vec()
        };
        
        // Parse remaining header types that need data from raw_data
        let parsed = match header_id {
            0x183FF => {
                // Original PE Name
                let name = String::from_utf8_lossy(&data).trim_end_matches('\0').to_string();
                Some(OptionalHeaderData::OriginalPeName(name))
            },
            
            0x103FF => {
                // Import Libraries - parse null-terminated strings
                let libraries = parse_string_list(&data);
                Some(OptionalHeaderData::ImportLibraries(libraries))
            },
            
            0x40006 => {
                // Execution ID
                if data.len() >= 64 {
                    let media_id = [
                        u32::from_be_bytes([data[0], data[1], data[2], data[3]]),
                        u32::from_be_bytes([data[4], data[5], data[6], data[7]]),
                        u32::from_be_bytes([data[8], data[9], data[10], data[11]]),
                        u32::from_be_bytes([data[12], data[13], data[14], data[15]]),
                    ];
                    let version = [
                        u32::from_be_bytes([data[16], data[17], data[18], data[19]]),
                        u32::from_be_bytes([data[20], data[21], data[22], data[23]]),
                        u32::from_be_bytes([data[24], data[25], data[26], data[27]]),
                        u32::from_be_bytes([data[28], data[29], data[30], data[31]]),
                    ];
                    let base_version = [
                        u32::from_be_bytes([data[32], data[33], data[34], data[35]]),
                        u32::from_be_bytes([data[36], data[37], data[38], data[39]]),
                        u32::from_be_bytes([data[40], data[41], data[42], data[43]]),
                        u32::from_be_bytes([data[44], data[45], data[46], data[47]]),
                    ];
                    let title_id = [
                        u32::from_be_bytes([data[48], data[49], data[50], data[51]]),
                        u32::from_be_bytes([data[52], data[53], data[54], data[55]]),
                        u32::from_be_bytes([data[56], data[57], data[58], data[59]]),
                        u32::from_be_bytes([data[60], data[61], data[62], data[63]]),
                    ];
                    
                    Some(OptionalHeaderData::ExecutionId {
                        media_id,
                        version,
                        base_version,
                        title_id,
                    })
                } else {
                    None
                }
            },
            
            0x40310 => {
                // Game Ratings
                if data.len() >= 12 {
                    Some(OptionalHeaderData::GameRatings {
                        esrb: data[0],
                        pegi: data[1],
                        pegi_fi: data[2],
                        pegi_pt: data[3],
                        pegi_bbfc: data[4],
                        cero: data[5],
                        usk: data[6],
                        oflc_au: data[7],
                        oflc_nz: data[8],
                        kmrb: data[9],
                        brasil: data[10],
                        fpb: data[11],
                    })
                } else {
                    None
                }
            },
            
            0x40404 => {
                // LAN Key
                if data.len() >= 16 {
                    let mut lan_key = [0u8; 16];
                    lan_key.copy_from_slice(&data[0..16]);
                    Some(OptionalHeaderData::LanKey(lan_key))
                } else {
                    None
                }
            },
            
            0x20104 => {
                // TLS Info
                if data.len() >= 16 {
                    Some(OptionalHeaderData::TlsInfo {
                        slot_count: u32::from_be_bytes([data[0], data[1], data[2], data[3]]),
                        raw_data_address: u32::from_be_bytes([data[4], data[5], data[6], data[7]]),
                        data_size: u32::from_be_bytes([data[8], data[9], data[10], data[11]]),
                        raw_data_size: u32::from_be_bytes([data[12], data[13], data[14], data[15]]),
                    })
                } else {
                    None
                }
            },
            
            _ => {
                // Unknown header type - store raw data
                Some(OptionalHeaderData::RawData(data))
            }
        };
        
        Ok(parsed)
    }
    
    /// Get human-readable description of header type
    pub fn get_description(&self) -> &'static str {
        match self.header_id {
            0x2FF => "Resource Info",
            0x3FF => "Base File Format",
            0x405 => "Base Reference",
            0x5FF => "Delta Patch Descriptor",
            0x80FF => "Bounding Path",
            0x8105 => "Device ID",
            0x10001 => "Original Base Address",
            0x10100 => "Entry Point",
            0x10201 => "Image Base Address",
            0x103FF => "Import Libraries",
            0x18002 => "Checksum Timestamp",
            0x18102 => "Enabled For Callcap",
            0x18200 => "Enabled For Fastcap",
            0x183FF => "Original PE Name",
            0x200FF => "Static Libraries",
            0x20104 => "TLS Info",
            0x20200 => "Default Stack Size",
            0x20301 => "Default Filesystem Cache Size",
            0x20401 => "Default Heap Size",
            0x28002 => "Page Heap Size and Flags",
            0x30000 => "System Flags",
            0x40006 => "Execution ID",
            0x401FF => "Service ID List",
            0x40201 => "Title Workspace Size",
            0x40310 => "Game Ratings",
            0x40404 => "LAN Key",
            0x405FF => "Xbox 360 Logo",
            0x406FF => "Multidisc Media IDs",
            0x407FF => "Alternate Title IDs",
            0x40801 => "Additional Title Memory",
            0xE10402 => "Exports by Name",
            _ => "Unknown",
        }
    }
    
    /// Print detailed header information
    pub fn print_details(&self) {
        print!("    ");
        match &self.parsed_data {
            Some(OptionalHeaderData::EntryPoint(addr)) => {
                println!("Entry Point: 0x{:08X}", addr);
            },
            Some(OptionalHeaderData::ImageBaseAddress(addr)) => {
                println!("Image Base Address: 0x{:08X}", addr);
            },
            Some(OptionalHeaderData::OriginalBaseAddress(addr)) => {
                println!("Original Base Address: 0x{:08X}", addr);
            },
            Some(OptionalHeaderData::DefaultStackSize(size)) => {
                println!("Default Stack Size: {} bytes ({:.2} KB)", size, *size as f64 / 1024.0);
            },
            Some(OptionalHeaderData::DefaultHeapSize(size)) => {
                println!("Default Heap Size: {} bytes ({:.2} KB)", size, *size as f64 / 1024.0);
            },
            Some(OptionalHeaderData::ImportLibraries(libs)) => {
                println!("Import Libraries ({}):", libs.len());
                for lib in libs {
                    println!("      - {}", lib);
                }
            },
            Some(OptionalHeaderData::OriginalPeName(name)) => {
                println!("Original PE Name: {}", name);
            },
            Some(OptionalHeaderData::SystemFlags(flags)) => {
                println!("System Flags: 0x{:08X}", flags);
            },
            Some(OptionalHeaderData::GameRatings { esrb, pegi, .. }) => {
                println!("Game Ratings - ESRB: {}, PEGI: {}", esrb, pegi);
            },
            Some(OptionalHeaderData::LanKey(key)) => {
                print!("LAN Key: ");
                for byte in key {
                    print!("{:02X}", byte);
                }
                println!();
            },
            Some(OptionalHeaderData::ExecutionId { title_id, .. }) => {
                println!("Title ID: {:08X}-{:08X}-{:08X}-{:08X}", 
                        title_id[0], title_id[1], title_id[2], title_id[3]);
            },
            Some(OptionalHeaderData::TlsInfo { slot_count, raw_data_address, data_size, raw_data_size }) => {
                println!("TLS Info - Slots: {}, Data: 0x{:08X} ({} bytes)", 
                        slot_count, raw_data_address, data_size);
            },
            Some(OptionalHeaderData::RawData(data)) => {
                println!("Raw Data: {} bytes", data.len());
            },
            None => {
                println!("Data: 0x{:08X}", self.data_or_offset);
            },
        }
    }
}

/// Parse null-terminated string list from data
fn parse_string_list(data: &[u8]) -> Vec<String> {
    let mut strings = Vec::new();
    let mut start = 0;
    
    for (i, &byte) in data.iter().enumerate() {
        if byte == 0 {
            if i > start {
                let string = String::from_utf8_lossy(&data[start..i]).to_string();
                if !string.is_empty() {
                    strings.push(string);
                }
            }
            start = i + 1;
        }
    }
    
    // Handle case where last string isn't null-terminated
    if start < data.len() {
        let string = String::from_utf8_lossy(&data[start..]).to_string();
        if !string.is_empty() {
            strings.push(string);
        }
    }
    
    strings
} 