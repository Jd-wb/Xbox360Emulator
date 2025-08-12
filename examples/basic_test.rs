use aurora_emulator::Emulator;
use aurora_emulator::xex::XexFile;
use std::path::Path;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Initialize logging
    env_logger::init();
    
    println!("🚀 Aurora Xbox 360 Emulator - Basic Test");
    println!("==========================================");
    
    // Create emulator instance
    let mut emulator = Emulator::new(false, true)?; // debug_mode=false, interpreter_mode=true
    
    println!("✅ Emulator created successfully");
    
    // Test basic functionality
    println!("\n🧪 Testing basic functionality...");
    
    // Test boot-to-frame
    match emulator.run_boot_to_frame() {
        Ok(_) => println!("✅ Boot-to-frame test passed"),
        Err(e) => println!("❌ Boot-to-frame test failed: {}", e),
    }
    
    // Test HLE dashboard
    match emulator.run_hle_dashboard() {
        Ok(_) => println!("✅ HLE dashboard test passed"),
        Err(e) => println!("❌ HLE dashboard test failed: {}", e),
    }
    
    // Print emulator stats
    println!("\n📊 Emulator Statistics:");
    println!("{}", emulator.get_stats());
    
    println!("\n🎯 Basic test completed successfully!");
    Ok(())
} 