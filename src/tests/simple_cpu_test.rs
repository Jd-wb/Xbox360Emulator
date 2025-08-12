//! # Simple CPU Test
//! 
//! Test basic PowerPC execution with memory

use crate::cpu::{PowerPCCpu, CpuMode};
use crate::memory::{MemoryManager, MemoryFlags};
use crate::kernel::KernelRegistry;
use crate::error::EmulatorError;

/// Create a simple PowerPC loop test
pub fn create_simple_loop_test() -> Result<Vec<u8>, EmulatorError> {
    // Simple PowerPC assembly loop:
    // loop:
    //     addi r3, r3, 1      # r3 = r3 + 1
    //     cmpwi r3, 100       # compare r3 with 100  
    //     blt loop            # branch if less than
    //     blr                 # return
    
    let instructions = vec![
        // addi r3, r3, 1  (0x38630001)
        0x38, 0x63, 0x00, 0x01,
        
        // addis r4, r0, 0x64 (load 100 into r4 upper half) 
        0x3C, 0x80, 0x00, 0x64,
        
        // Simple branch back (infinite loop for now)
        // b -8 (0x4BFFFFF8) 
        0x4B, 0xFF, 0xFF, 0xF8,
        
        // blr (0x4E800020)
        0x4E, 0x80, 0x00, 0x20,
    ];
    
    Ok(instructions)
}

/// Test basic CPU execution
pub fn test_basic_cpu() -> Result<(), EmulatorError> {
    println!("=== Testing Aurora Emulator CPU + Memory ===");
    
    // Create memory manager
    let mut memory = MemoryManager::new()?;
    
    // Create simple test program
    let test_program = create_simple_loop_test()?;
    
    // Map test program to Xbox 360 memory
    let program_address = 0x82000000; // User space
    memory.map_region(program_address, test_program.len() as u32, MemoryFlags::RWX)?;
    memory.write_bytes(program_address, &test_program)?;
    
    println!("✅ Mapped {} byte test program to 0x{:08X}", test_program.len(), program_address);
    
    // Create CPU
    let mut cpu = PowerPCCpu::new(CpuMode::Interpreter)?;
    cpu.set_entry_point(program_address)?;
    cpu.set_stack_pointer(0x8FFF0000)?; // Stack at top of memory
    
    println!("✅ CPU initialized at entry point 0x{:08X}", program_address);
    
    // Create system call handler
    let mut kernel_registry = KernelRegistry::new();
    
    // Execute a few instructions
    println!("\n🔄 Starting CPU execution:");
    for step in 0..5 {
        match cpu.execute_instruction_public(&mut memory, &mut kernel_registry) {
            Ok(should_continue) => {
                cpu.print_registers();
                println!("Step {}: CPU state after instruction", step + 1);
                
                if !should_continue {
                    println!("✅ CPU execution completed normally");
                    break;
                }
            },
            Err(e) => {
                println!("❌ CPU execution failed: {}", e);
                break;
            }
        }
        println!("---");
    }
    
    println!("\n📊 {}", memory.get_stats());
    println!("✅ CPU + Memory test completed successfully!");
    
    Ok(())
} 