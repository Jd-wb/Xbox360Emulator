//! # Endian Conversion Utilities
//! 
//! Xbox 360 uses big-endian format, while most PCs use little-endian

/// Convert u32 from big-endian to native endian
pub fn be_to_native_u32(value: u32) -> u32 {
    u32::from_be(value)
}

/// Convert u16 from big-endian to native endian  
pub fn be_to_native_u16(value: u16) -> u16 {
    u16::from_be(value)
}

/// Convert u32 from native endian to big-endian
pub fn native_to_be_u32(value: u32) -> u32 {
    value.to_be()
}

/// Convert u16 from native endian to big-endian
pub fn native_to_be_u16(value: u16) -> u16 {
    value.to_be()
}

/// Swap bytes in a u32 value
pub fn swap_u32(value: u32) -> u32 {
    value.swap_bytes()
}

/// Swap bytes in a u16 value
pub fn swap_u16(value: u16) -> u16 {
    value.swap_bytes()
} 