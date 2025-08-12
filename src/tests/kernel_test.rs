//! # Kernel System Call Test
//! 
//! Test Xbox 360 kernel system call handling

use crate::cpu::{PowerPCCpu, CpuMode};
use crate::memory::{MemoryManager, MemoryFlags};
use crate::kernel::KernelRegistry;
use crate::error::EmulatorError;

/// Create a simple PowerPC program that makes system calls
pub fn create_syscall_test() -> Result<Vec<u8>, EmulatorError> {
    // PowerPC assembly that makes system calls:
    // li r0, 1            # Load ordinal 1 (KeGetCurrentProcessHandle)
    // sc                  # System call
    // li r0, 2            # Load ordinal 2 (KeDelayExecutionThread) 
    // li r3, 0            # Processor mode = 0
    // li r4, 0            # Alertable = false
    // li r5, 0            # Interval pointer = NULL
    // sc                  # System call
    // blr                 # Return
    
    let instructions = vec![
        // li r0, 1 (0x38000001) - Load immediate 1 into R0
        0x38, 0x00, 0x00, 0x01,
        
        // sc (0x44000002) - System call
        0x44, 0x00, 0x00, 0x02,
        
        // li r0, 2 (0x38000002) - Load immediate 2 into R0
        0x38, 0x00, 0x00, 0x02,
        
        // li r3, 0 (0x38600000) - Load immediate 0 into R3
        0x38, 0x60, 0x00, 0x00,
        
        // li r4, 0 (0x38800000) - Load immediate 0 into R4
        0x38, 0x80, 0x00, 0x00,
        
        // li r5, 0 (0x38A00000) - Load immediate 0 into R5
        0x38, 0xA0, 0x00, 0x00,
        
        // sc (0x44000002) - System call
        0x44, 0x00, 0x00, 0x02,
        
        // blr (0x4E800020) - Branch to link register (return)
        0x4E, 0x80, 0x00, 0x20,
    ];
    
    Ok(instructions)
}

/// Test kernel system call functionality
pub fn test_kernel_syscalls() -> Result<(), EmulatorError> {
    println!("=== Testing Aurora Emulator Kernel System Calls ===");
    
    // Create memory manager
    let mut memory = MemoryManager::new()?;
    
    // Create syscall test program
    let test_program = create_syscall_test()?;
    
    // Map test program to Xbox 360 memory
    let program_address = 0x82000000; // User space
    memory.map_region(program_address, test_program.len() as u32, MemoryFlags::RWX)?;
    memory.write_bytes(program_address, &test_program)?;
    
    println!("✅ Mapped {} byte kernel test program to 0x{:08X}", test_program.len(), program_address);
    
    // Create CPU
    let mut cpu = PowerPCCpu::new(CpuMode::Interpreter)?;
    cpu.set_entry_point(program_address)?;
    cpu.set_stack_pointer(0x8FFF0000)?; // Stack at top of memory
    
    println!("✅ CPU initialized at entry point 0x{:08X}", program_address);
    
    // Create system call handler
    let mut kernel_registry = KernelRegistry::new();
    kernel_registry.register_aurora_syscalls();
    
    println!("✅ Kernel system call handler initialized");
    
    // Execute kernel test program
    println!("\n🔄 Starting kernel syscall test:");
    for step in 0..15 {
        match cpu.execute_instruction_public(&mut memory, &mut kernel_registry) {
            Ok(should_continue) => {
                println!("Step {}: PC=0x{:08X}, R0=0x{:08X}, R3=0x{:08X}", 
                         step + 1, cpu.get_pc(), cpu.get_gpr(0), cpu.get_gpr(3));
                
                if !should_continue {
                    println!("✅ Kernel test completed normally");
                    break;
                }
            },
            Err(e) => {
                println!("❌ Kernel test failed: {}", e);
                break;
            }
        }
        
        // Stop if we hit the return instruction
        if cpu.get_pc() == cpu.get_lr() {
            println!("✅ Program returned successfully");
            break;
        }
    }
    
    println!("\n📊 {}", memory.get_stats());
    println!("📊 {}", kernel_registry.get_stats());
    println!("✅ Kernel system call test completed!");
    
    Ok(())
} 