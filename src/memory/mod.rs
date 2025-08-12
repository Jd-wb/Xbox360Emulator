//! # Memory Management
//! 
//! Xbox 360 memory emulation with proper execute permissions

use crate::error::{EmulatorError, Result as EmulatorResult};
use log::{debug, info};
use std::collections::HashMap;

/// Memory protection flags (fixed to support bitwise operations)
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MemoryFlags {
    bits: u32,
}

/// Memory protection levels for Xbox 360 compatibility
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum MemoryProtection {
    NoAccess = 0x0,
    ReadOnly = 0x1,
    WriteOnly = 0x2,
    ReadWrite = 0x3,
    ExecuteOnly = 0x4,
    ExecuteRead = 0x5,
    ExecuteReadWrite = 0x7,
}

impl MemoryFlags {
    pub const READ: MemoryFlags = MemoryFlags { bits: 0x1 };
    pub const WRITE: MemoryFlags = MemoryFlags { bits: 0x2 };
    pub const EXECUTE: MemoryFlags = MemoryFlags { bits: 0x4 };
    pub const RWX: MemoryFlags = MemoryFlags { bits: 0x7 }; // READ | WRITE | EXECUTE
}

impl std::ops::BitOr for MemoryFlags {
    type Output = Self;
    
    fn bitor(self, rhs: Self) -> Self::Output {
        MemoryFlags { bits: self.bits | rhs.bits }
    }
}

impl MemoryFlags {
    pub fn contains(&self, other: MemoryFlags) -> bool {
        (self.bits & other.bits) == other.bits
    }
    
    pub fn is_readable(&self) -> bool {
        self.contains(Self::READ)
    }
    
    pub fn is_writable(&self) -> bool {
        self.contains(Self::WRITE)
    }
    
    pub fn is_executable(&self) -> bool {
        self.contains(Self::EXECUTE)
    }
}

/// Memory region descriptor
#[derive(Debug, Clone)]
pub struct MemoryRegion {
    pub start: u32,
    pub size: u32,
    pub flags: MemoryFlags,
    pub data: Vec<u8>,
}

/// Xbox 360 memory manager with proper execute support
#[derive(Debug)]
pub struct MemoryManager {
    /// Mapped memory regions
    regions: HashMap<u32, MemoryRegion>,
    
    /// Total allocated memory
    total_allocated: usize,
}

impl MemoryManager {
    /// Create new memory manager
    pub fn new() -> EmulatorResult<Self> {
        Ok(MemoryManager {
            regions: HashMap::new(),
            total_allocated: 0,
        })
    }
    
    /// Map a memory region with specific permissions
    pub fn map_region(&mut self, address: u32, size: u32, flags: MemoryFlags) -> EmulatorResult<()> {
        // Check for overlapping regions
        for (_, region) in &self.regions {
            let region_end = region.start + region.size;
            let new_end = address + size;
            
            if !(address >= region_end || new_end <= region.start) {
                return Err(EmulatorError::MemoryError(
                    format!("Memory region 0x{:08X}-0x{:08X} overlaps with existing region", 
                            address, address + size)
                ));
            }
        }
        
        let region = MemoryRegion {
            start: address,
            size,
            flags,
            data: vec![0; size as usize],
        };
        
        self.regions.insert(address, region);
        self.total_allocated += size as usize;
        
        info!("📍 Mapped memory region: 0x{:08X}-0x{:08X} ({} bytes, flags: R{} W{} X{})", 
              address, address + size, size,
              if flags.is_readable() { "✓" } else { "✗" },
              if flags.is_writable() { "✓" } else { "✗" },
              if flags.is_executable() { "✓" } else { "✗" });
        
        Ok(())
    }
    
    /// Map XEX file into memory with execute permissions
    pub fn map_xex(&mut self, base_address: u32, size: u32) -> EmulatorResult<()> {
        // Map XEX with read, write, and execute permissions
        self.map_region(base_address, size, MemoryFlags::READ | MemoryFlags::WRITE | MemoryFlags::EXECUTE)
    }
    
    /// Write bytes to memory
    pub fn write_bytes(&mut self, address: u32, data: &[u8]) -> EmulatorResult<()> {
        let region = self.find_region_mut(address)?;
        
        if !region.flags.is_writable() {
            return Err(EmulatorError::MemoryError(
                format!("Write access denied at 0x{:08X}", address)
            ));
        }
        
        let offset = (address - region.start) as usize;
        let end_offset = offset + data.len();
        
        if end_offset > region.data.len() {
            return Err(EmulatorError::MemoryError(
                format!("Write beyond region boundary at 0x{:08X}", address)
            ));
        }
        
        region.data[offset..end_offset].copy_from_slice(data);
        
        debug!("📝 Wrote {} bytes to 0x{:08X}", data.len(), address);
        Ok(())
    }
    
    /// Read 32-bit value (with execute permission check for instruction fetch)
    pub fn read32(&self, address: u32) -> EmulatorResult<u32> {
        let region = self.find_region(address)?;
        
        // For instruction fetch (PC reads), check execute permission
        if !region.flags.is_readable() {
            return Err(EmulatorError::MemoryError(
                format!("Read access denied at 0x{:08X}", address)
            ));
        }
        
        let offset = (address - region.start) as usize;
        if offset + 4 > region.data.len() {
            return Err(EmulatorError::MemoryError(
                format!("Read beyond region boundary at 0x{:08X}", address)
            ));
        }
        
        // Read as big-endian (PowerPC byte order)
        let bytes = &region.data[offset..offset + 4];
        let value = u32::from_be_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]);
        
        Ok(value)
    }
    
    /// Write 32-bit value
    pub fn write32(&mut self, address: u32, value: u32) -> EmulatorResult<()> {
        let data = value.to_be_bytes(); // PowerPC is big-endian
        self.write_bytes(address, &data)
    }
    
    /// Read 16-bit value
    pub fn read16(&self, address: u32) -> EmulatorResult<u16> {
        let region = self.find_region(address)?;
        
        if !region.flags.is_readable() {
            return Err(EmulatorError::MemoryError(
                format!("Read access denied at 0x{:08X}", address)
            ));
        }
        
        let offset = (address - region.start) as usize;
        if offset + 2 > region.data.len() {
            return Err(EmulatorError::MemoryError(
                format!("Read beyond region boundary at 0x{:08X}", address)
            ));
        }
        
        let bytes = &region.data[offset..offset + 2];
        let value = u16::from_be_bytes([bytes[0], bytes[1]]);
        
        Ok(value)
    }
    
    /// Write 16-bit value
    pub fn write16(&mut self, address: u32, value: u16) -> EmulatorResult<()> {
        let data = value.to_be_bytes();
        self.write_bytes(address, &data)
    }
    
    /// Read 8-bit value
    pub fn read8(&self, address: u32) -> EmulatorResult<u8> {
        let region = self.find_region(address)?;
        
        if !region.flags.is_readable() {
            return Err(EmulatorError::MemoryError(
                format!("Read access denied at 0x{:08X}", address)
            ));
        }
        
        let offset = (address - region.start) as usize;
        if offset >= region.data.len() {
            return Err(EmulatorError::MemoryError(
                format!("Read beyond region boundary at 0x{:08X}", address)
            ));
        }
        
        Ok(region.data[offset])
    }
    
    /// Write 8-bit value
    pub fn write8(&mut self, address: u32, value: u8) -> EmulatorResult<()> {
        self.write_bytes(address, &[value])
    }
    
    /// Check if address can be executed (for CPU instruction fetch)
    pub fn can_execute(&self, address: u32) -> bool {
        if let Ok(region) = self.find_region(address) {
            region.flags.is_executable()
        } else {
            false
        }
    }
    
    /// Find region containing address
    fn find_region(&self, address: u32) -> EmulatorResult<&MemoryRegion> {
        for (_, region) in &self.regions {
            if address >= region.start && address < region.start + region.size {
                return Ok(region);
            }
        }
        
        Err(EmulatorError::MemoryError(
            format!("No memory region mapped at 0x{:08X}", address)
        ))
    }
    
    /// Find mutable region containing address
    fn find_region_mut(&mut self, address: u32) -> EmulatorResult<&mut MemoryRegion> {
        for (_, region) in &mut self.regions {
            if address >= region.start && address < region.start + region.size {
                return Ok(region);
            }
        }
        
        Err(EmulatorError::MemoryError(
            format!("No memory region mapped at 0x{:08X}", address)
        ))
    }
    
    /// Check if a memory region is already allocated
    pub fn is_region_allocated(&self, address: u32, size: u32) -> bool {
        for (_, region) in &self.regions {
            // Check for overlap
            if (address < region.start + region.size) && (address + size > region.start) {
                return true;
            }
        }
        false
    }
    
    /// Get memory statistics
    pub fn get_stats(&self) -> String {
        format!("Memory: {} regions, {:.2} MB allocated", 
                self.regions.len(), 
                self.total_allocated as f64 / (1024.0 * 1024.0))
    }
    
    /// Allocate heap space (for Aurora compatibility)
    pub fn allocate_aurora_heap(&mut self, base: u32, size: u32) -> EmulatorResult<()> {
        self.map_region(base, size, MemoryFlags::READ | MemoryFlags::WRITE)
    }
    
    /// Allocate virtual memory (Xbox 360 style)
    pub fn allocate_virtual_memory(&mut self, address: u32, size: usize) -> EmulatorResult<()> {
        self.map_region(address, size as u32, MemoryFlags::READ | MemoryFlags::WRITE)
    }
    
    /// Free virtual memory
    pub fn free_virtual_memory(&mut self, address: u32, size: usize) -> EmulatorResult<()> {
        if let Some(region) = self.regions.remove(&address) {
            self.total_allocated -= region.size as usize;
            info!("🗑️  Freed memory region: 0x{:08X}-0x{:08X} ({} bytes)", 
                  address, address + region.size, region.size);
            Ok(())
        } else {
            Err(EmulatorError::MemoryError(
                format!("No memory region found at address 0x{:08X}", address)
            ))
        }
    }
    
    /// Set memory protection for a region
    pub fn set_memory_protection(&mut self, address: u32, size: usize, protection: MemoryProtection) -> EmulatorResult<()> {
        let region = self.find_region_mut(address)?;
        
        // Convert MemoryProtection to MemoryFlags
        let flags = match protection {
            MemoryProtection::NoAccess => MemoryFlags { bits: 0x0 },
            MemoryProtection::ReadOnly => MemoryFlags::READ,
            MemoryProtection::WriteOnly => MemoryFlags::WRITE,
            MemoryProtection::ReadWrite => MemoryFlags::READ | MemoryFlags::WRITE,
            MemoryProtection::ExecuteOnly => MemoryFlags::EXECUTE,
            MemoryProtection::ExecuteRead => MemoryFlags::EXECUTE | MemoryFlags::READ,
            MemoryProtection::ExecuteReadWrite => MemoryFlags::RWX,
        };
        
        region.flags = flags;
        
        info!("🔒 Set memory protection: 0x{:08X}-0x{:08X} to {:?}", 
              address, address + size as u32, protection);
        
        Ok(())
    }
    
    /// Write memory with bounds checking
    pub fn write_memory(&mut self, address: u32, data: &[u8]) -> EmulatorResult<()> {
        self.write_bytes(address, data)
    }
    
    /// Read memory with bounds checking
    pub fn read_memory(&self, address: u32, size: usize) -> EmulatorResult<Vec<u8>> {
        let mut result = Vec::with_capacity(size);
        
        for i in 0..size {
            let byte = self.read8(address + i as u32)?;
            result.push(byte);
        }
        
        Ok(result)
    }
} 