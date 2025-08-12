use aurora_emulator::Emulator;
use aurora_emulator::xex::XexFile;
use std::path::Path;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Initialize logging
    env_logger::init();
    
    println!("🚀 Aurora Xbox 360 Emulator - XEX Test");
    println!("=======================================");
    
    // Create emulator instance
    let mut emulator = Emulator::new(true, true)?; // debug_mode=true, interpreter_mode=true
    
    println!("✅ Emulator created successfully");
    
    // Test basic functionality first
    println!("\n🧪 Testing basic functionality...");
    
    match emulator.run_boot_to_frame() {
        Ok(_) => println!("✅ Boot-to-frame test passed"),
        Err(e) => println!("❌ Boot-to-frame test failed: {}", e),
    }
    
    // Create a test XEX file if it doesn't exist
    let test_xex_path = "test.xex";
    if !Path::new(test_xex_path).exists() {
        println!("\n🔧 Creating test XEX file...");
        create_test_xex(test_xex_path)?;
    }
    
    // Try to load the test XEX
    println!("\n📁 Loading test XEX file...");
    match std::fs::read(test_xex_path) {
        Ok(xex_data) => {
            println!("✅ Test XEX file read successfully ({} bytes)", xex_data.len());
            
            // Try to parse the XEX (this might fail with our minimal test file)
            match XexFile::from_bytes(&xex_data) {
                Ok(xex_file) => {
                    println!("✅ XEX file parsed successfully");
                    println!("   - Entry point: 0x{:08X}", xex_file.header.entry_point);
                    println!("   - Base address: 0x{:08X}", xex_file.header.default_base_address);
                    println!("   - Image size: {} bytes", xex_file.header.size_of_image);
                    
                    // Try to load it into the emulator
                    match emulator.load_xex(xex_file) {
                        Ok(_) => {
                            println!("✅ XEX loaded into emulator successfully");
                            
                            // Try to execute it
                            match emulator.execute_xex() {
                                Ok(_) => println!("✅ XEX execution completed"),
                                Err(e) => println!("❌ XEX execution failed: {}", e),
                            }
                        },
                        Err(e) => println!("❌ Failed to load XEX into emulator: {}", e),
                    }
                },
                Err(e) => {
                    println!("❌ Failed to parse XEX file: {}", e);
                    println!("   (This is expected with our minimal test file)");
                }
            }
        },
        Err(e) => println!("❌ Failed to read test XEX file: {}", e),
    }
    
    // Print final emulator stats
    println!("\n📊 Final Emulator Statistics:");
    println!("{}", emulator.get_stats());
    
    println!("\n🎯 XEX test completed!");
    Ok(())
}

fn create_test_xex(path: &str) -> Result<(), Box<dyn std::error::Error>> {
    use std::fs::File;
    use std::io::Write;
    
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
    let mut file = File::create(path)?;
    file.write_all(&xex_data)?;
    
    println!("✅ Test XEX file created: {}", path);
    println!("📏 File size: {} bytes", xex_data.len());
    
    Ok(())
} 