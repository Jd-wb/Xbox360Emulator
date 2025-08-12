use std::fs::File;
use std::io::Write;
use std::path::Path;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("🔧 Creating test XEX file...");
    
    // Create a minimal XEX header structure
    let mut xex_data = Vec::new();
    
    // XEX2 magic number
    xex_data.extend_from_slice(b"XEX2");
    
    // Module flags (0x00000000 = no special flags)
    xex_data.extend_from_slice(&[0x00, 0x00, 0x00, 0x00]);
    
    // Offset to optional header (0x00000010 = 16 bytes)
    xex_data.extend_from_slice(&[0x10, 0x00, 0x00, 0x00]);
    
    // Size of optional header (0x00000000 = no optional header)
    xex_data.extend_from_slice(&[0x00, 0x00, 0x00, 0x00]);
    
    // Reserved (0x00000000)
    xex_data.extend_from_slice(&[0x00, 0x00, 0x00, 0x00]);
    
    // Entry point (0x00000000 = no entry point for test)
    xex_data.extend_from_slice(&[0x00, 0x00, 0x00, 0x00]);
    
    // Default base address (0x00000000)
    xex_data.extend_from_slice(&[0x00, 0x00, 0x00, 0x00]);
    
    // Size of image (0x00000000 = no image data)
    xex_data.extend_from_slice(&[0x00, 0x00, 0x00, 0x00]);
    
    // Size of heap (0x00000000 = no heap)
    xex_data.extend_from_slice(&[0x00, 0x00, 0x00, 0x00]);
    
    // Size of stack (0x00000000 = no stack)
    xex_data.extend_from_slice(&[0x00, 0x00, 0x00, 0x00]);
    
    // Reserved (0x00000000)
    xex_data.extend_from_slice(&[0x00, 0x00, 0x00, 0x00]);
    
    // Write the test XEX file
    let output_path = "test.xex";
    let mut file = File::create(output_path)?;
    file.write_all(&xex_data)?;
    
    println!("✅ Test XEX file created: {}", output_path);
    println!("📏 File size: {} bytes", xex_data.len());
    
    Ok(())
} 