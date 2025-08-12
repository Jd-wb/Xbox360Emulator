//! # Real Aurora XEX Execution Test
//! 
//! Attempt to load and boot a real Aurora dashboard XEX file

use crate::cpu::{PowerPCCpu, CpuMode};
use crate::memory::{MemoryManager, MemoryFlags};
use crate::kernel::KernelRegistry;
use crate::xex::{XexFile, imports::ImportResolver};
use crate::xbox360;
use crate::error::EmulatorError;
use std::path::Path;
use log::{debug, info, warn, error};

/// Test loading and executing a real Aurora XEX file
pub fn test_real_aurora_xex<P: AsRef<Path>>(xex_path: P) -> Result<(), EmulatorError> {
    let xex_path = xex_path.as_ref();
    
    if !xex_path.exists() {
        return Err(EmulatorError::XexError(format!(
            "Aurora XEX file not found: {}. Please place Aurora.xex or dash.xex in the assets/ folder", 
            xex_path.display()
        )));
    }
    
    println!("🚀 === ATTEMPTING REAL AURORA XEX EXECUTION ===");
    println!("📁 Loading XEX: {}", xex_path.display());
    
    // Load the real Aurora XEX file
    let xex_file = XexFile::load(xex_path)?;
    info!("✅ Successfully loaded Aurora XEX file");
    
    // Print XEX analysis for debugging
    println!("\n📊 === XEX ANALYSIS ===");
    xex_file.print_analysis(true); // verbose = true
    
    // Get entry point and image base from XEX headers
    let entry_point = xex_file.get_entry_point()
        .ok_or_else(|| EmulatorError::XexError("No entry point found in XEX".to_string()))?;
    
    let image_base = xex_file.get_image_base()
        .ok_or_else(|| EmulatorError::XexError("No image base found in XEX".to_string()))?;
    
    println!("\n🎯 === EXECUTION SETUP ===");
    println!("📍 Image Base: 0x{:08X}", image_base);
    println!("🏁 Entry Point: 0x{:08X}", entry_point);
    
    // Initialize system components
    let mut memory = MemoryManager::new()?;
    let mut kernel_registry = KernelRegistry::new();
    let mut cpu = PowerPCCpu::new(CpuMode::Interpreter)?;
    let mut import_resolver = ImportResolver::new();
    
    // Setup import resolution
    info!("🔗 Setting up import resolution...");
    import_resolver.initialize_system_libraries()?;
    import_resolver.install_stubs(&mut memory)?;
    let (lib_count, func_count) = import_resolver.get_stats();
    info!("✅ Import resolution ready: {} libraries, {} functions", lib_count, func_count);
    
    // Get XEX executable data
    let exe_data = xex_file.get_executable_data()?;
    println!("💾 Executable size: {} bytes", exe_data.len());
    
    // Map XEX to memory at image base
    memory.map_region(image_base, exe_data.len() as u32, MemoryFlags::RWX)?;
    memory.write_bytes(image_base, &exe_data)?;
    info!("✅ Mapped XEX to memory at 0x{:08X}", image_base);
    
    // Setup Aurora-specific memory regions
    setup_aurora_memory_layout(&mut memory)?;
    
    // Create CPU and set entry point
    cpu.set_entry_point(entry_point)?;
    cpu.set_stack_pointer(0x8FFF0000)?; // Xbox 360 stack
    
    // Setup Aurora-specific CPU state
    setup_aurora_cpu_state(&mut cpu)?;
    
    info!("✅ CPU initialized for Aurora execution");
    
    // Create enhanced system call handler for Aurora
    kernel_registry.register_aurora_syscalls();
    
    // Install real import stubs for Aurora
    install_aurora_import_stubs(&mut memory, &mut kernel_registry)?;
    
    println!("\n🔄 === STARTING AURORA EXECUTION ===");
    println!("⚠️  This will attempt to run REAL Aurora dashboard code!");
    println!("📝 All instructions and syscalls will be logged...\n");
    
    // Execute Aurora with extensive logging
    let max_instructions = 10000; // Increased for better debugging
    let mut instruction_count = 0;
    let mut syscall_count = 0;
    let mut memory_access_count = 0;
    let mut kernel_call_count = 0;
    
    // Enhanced logging setup
    println!("🔍 === DEBUGGING MODE ENABLED ===");
    println!("📊 Will log: CPU state, memory access, kernel calls, errors");
    println!("📝 Max instructions: {}", max_instructions);
    println!("🚨 All errors and warnings will be displayed\n");
    
    for step in 0..max_instructions {
        // Enhanced logging every 5 instructions for better debugging
        if step % 5 == 0 {
            println!("🔄 === STEP {} ===", step + 1);
            println!("📍 PC: 0x{:08X}, LR: 0x{:08X}, SP: 0x{:08X}", 
                     cpu.get_pc(), cpu.get_lr(), cpu.get_gpr(1));
            println!("R3: 0x{:08X}, R4: 0x{:08X}, R5: 0x{:08X}", 
                     cpu.get_gpr(3), cpu.get_gpr(4), cpu.get_gpr(5));
        }
        
        // Check if this is a jump to system library
        let pc = cpu.get_pc();
        if pc < 0x80000000 || pc >= 0xE0000000 {
            info!("🔍 Checking if this is a jump to system library...");
            
            // Check if it's an import stub
            if import_resolver.is_import_stub(pc) {
                match import_resolver.handle_import_call(pc) {
                    Ok(msg) => {
                        info!("📞 {}", msg);
                        info!("🔄 Import call handled, continuing execution...");
                        continue; // Continue with next instruction
                    },
                    Err(e) => {
                        error!("❌ Import call failed: {}", e);
                        break;
                    }
                }
            } else {
                // **Dynamic import resolution for unresolved calls**
                info!("🎯 Attempting dynamic import resolution for 0x{:08X}", pc);
                
                // Common import patterns for Aurora
                if pc >= 0x01900000 && pc < 0x02000000 {
                    info!("📞 Dynamic import call detected at 0x{:08X}", pc);
                    info!("🔄 Treating as successful import call (stubbed)");
                    
                    // Simulate successful import call return
                    // Set a success return value and return to caller
                    cpu.set_gpr(3, 0); // R3 = 0 (success for most Xbox functions)
                    
                    // If LR is set, return to it (simulate blr)
                    if cpu.get_lr() != 0 {
                        cpu.set_entry_point(cpu.get_lr())?;
                        info!("🔄 Returning to caller at 0x{:08X}", cpu.get_lr());
                        continue;
                    } else {
                        // No LR set, just continue to next instruction
                        info!("🔄 No return address, continuing execution");
                        cpu.set_entry_point(cpu.get_pc() + 4)?;
                        continue;
                    }
                }
                
                error!("❌ Aurora execution failed at step {}: Memory error: Invalid virtual address: 0x{:08X} (outside Xbox 360 0x80000000-0xDFFFFFFF range)", 
                       instruction_count + 1, pc);
                break;
            }
        }
        
        // Enhanced kernel call tracking
        if let Err(e) = track_kernel_calls(&cpu, &memory, step) {
            warn!("⚠️  Kernel call tracking failed: {}", e);
        }
        
        // Resource request tracking
        if let Err(e) = track_resource_requests(&cpu, &memory, step) {
            warn!("⚠️  Resource tracking failed: {}", e);
        }
        
        // Execute instruction with detailed logging
        match cpu.execute_instruction_public(&mut memory, &mut kernel_registry) {
            Ok(should_continue) => {
                instruction_count += 1;
                
                // Check if this was a system call
                if cpu.get_gpr(0) != 0 && step > 0 {
                    syscall_count += 1;
                }
                
                if !should_continue {
                    println!("✅ Aurora execution completed normally after {} instructions", instruction_count);
                    break;
                }
                
                // Check for infinite loops
                if step > 50 && cpu.get_pc() == entry_point {
                    warn!("⚠️  Possible infinite loop detected - PC back at entry point");
                }
                
                // Enhanced progress tracking
                if step % 100 == 0 {
                    println!("📊 Progress: {}/{} instructions ({:.1}%)", 
                            instruction_count, max_instructions, 
                            (instruction_count as f64 / max_instructions as f64) * 100.0);
                    println!("   📞 System calls: {}, 🎯 Kernel calls: {}", syscall_count, kernel_call_count);
                }
            },
            Err(e) => {
                // Comprehensive error analysis
                error!("❌ AURORA EXECUTION FAILED at step {}: {}", step + 1, e);
                println!("\n🚨 === CRITICAL EXECUTION ERROR ===");
                println!("📍 Step: {}", step + 1);
                println!("📍 PC: 0x{:08X}", cpu.get_pc());
                println!("📍 LR: 0x{:08X}", cpu.get_lr());
                println!("📍 SP: 0x{:08X}", cpu.get_gpr(1));
                println!("🔍 Error: {}", e);
                
                // Enhanced CPU state logging
                println!("\n🔍 === CPU STATE AT ERROR ===");
                println!("R0: 0x{:08X}, R1: 0x{:08X}, R2: 0x{:08X}, R3: 0x{:08X}", 
                        cpu.get_gpr(0), cpu.get_gpr(1), cpu.get_gpr(2), cpu.get_gpr(3));
                println!("R4: 0x{:08X}, R5: 0x{:08X}, R6: 0x{:08X}, R7: 0x{:08X}", 
                        cpu.get_gpr(4), cpu.get_gpr(5), cpu.get_gpr(6), cpu.get_gpr(7));
                println!("R8: 0x{:08X}, R9: 0x{:08X}, R10: 0x{:08X}, R11: 0x{:08X}", 
                        cpu.get_gpr(8), cpu.get_gpr(9), cpu.get_gpr(10), cpu.get_gpr(11));
                
                // Check if this is a kernel function call
                let pc = cpu.get_pc();
                if pc >= 0x01900000 && pc <= 0x02000000 {
                    println!("\n🎯 KERNEL FUNCTION CALL ANALYSIS:");
                    println!("   This appears to be a kernel function call at 0x{:08X}", pc);
                    println!("   💡 Aurora is trying to call a system function that may not be implemented");
                    println!("   🔧 Need to implement this kernel function in src/kernel/mod.rs");
                    
                    // Suggest specific functions based on address
                    match pc {
                        0x0193CD34..=0x0193CD40 => println!("   📋 Suggested: Implement memory management functions (ExAllocatePool, RtlZeroMemory)"),
                        0x0193CD44..=0x0193CD50 => println!("   📋 Suggested: Implement content management functions (XamContentCreateEnumerator)"),
                        0x0193CD54..=0x0193CD60 => println!("   📋 Suggested: Implement display functions (XamShowMessageBoxUI)"),
                        0x0193CD64..=0x0193CD70 => println!("   📋 Suggested: Implement file system functions (XamFileOpen)"),
                        _ => println!("   📋 Suggested: Check RexDex documentation for function at 0x{:08X}", pc),
                    }
                }
                
                // Memory access analysis
                println!("\n💾 === MEMORY ACCESS ANALYSIS ===");
                println!("Memory accesses: {}", memory_access_count);
                println!("Kernel calls: {}", kernel_call_count);
                println!("System calls: {}", syscall_count);
                
                // Try to read the failing instruction for analysis
                match memory.read32(cpu.get_pc()) {
                    Ok(instruction) => {
                        println!("\n🔍 === INSTRUCTION ANALYSIS ===");
                        println!("Failing instruction: 0x{:08X}", instruction);
                        let opcode = (instruction >> 26) & 0x3F;
                        println!("Opcode: 0x{:02X}", opcode);
                        
                        // Decode common PowerPC instructions
                        match opcode {
                            0x20 => println!("Instruction: lwz (Load Word and Zero)"),
                            0x24 => println!("Instruction: stw (Store Word)"),
                            0x14 => println!("Instruction: addi (Add Immediate)"),
                            0x15 => println!("Instruction: addis (Add Immediate Shifted)"),
                            0x1F => {
                                let extended_opcode = (instruction >> 1) & 0x3FF;
                                match extended_opcode {
                                    0x339 => println!("Instruction: mfspr (Move From Special Purpose Register)"),
                                    0x467 => println!("Instruction: mtspr (Move To Special Purpose Register)"),
                                    _ => println!("Extended opcode: 0x{:03X}", extended_opcode),
                                }
                            },
                            _ => println!("Unknown opcode: 0x{:02X}", opcode),
                        }
                    },
                    Err(_) => {
                        println!("\n🚨 Cannot read instruction at PC (memory access failure)");
                        println!("   This suggests a memory mapping issue");
                    }
                }
                
                break;
            }
        }
        
        // Emergency break for runaway execution
        if instruction_count > 10000 {
            warn!("⚠️  Emergency stop - too many instructions executed");
            break;
        }
    }
    
    println!("\n📊 === AURORA EXECUTION SUMMARY ===");
    println!("📝 Instructions executed: {}", instruction_count);
    println!("📞 System calls made: {}", syscall_count);
    println!("🎯 Kernel calls tracked: {}", kernel_call_count);
    println!("💾 Memory accesses: {}", memory_access_count);
    println!("📊 {}", memory.get_stats());
    
    // Enhanced debugging summary
    println!("\n🔍 === DEBUGGING INSIGHTS ===");
    if instruction_count < 100 {
        println!("⚠️  Aurora stopped very early - likely missing critical kernel functions");
        println!("💡 Focus on implementing basic memory and initialization functions");
    } else if instruction_count < 1000 {
        println!("🔄 Aurora made some progress but needs more kernel functions");
        println!("💡 Implement content management and display functions next");
    } else {
        println!("✅ Aurora executed well - focus on specific missing functions");
    }
    
    // Suggest next debugging steps
    println!("\n🎯 === NEXT DEBUGGING STEPS ===");
    println!("1. 🔍 Check the detailed error logs above for specific failures");
    println!("2. 🔧 Implement missing kernel functions based on call addresses");
    println!("3. 💾 Verify memory mapping for all required regions");
    println!("4. 📚 Consult RexDex documentation for Xbox 360 function details");
    println!("5. 🧪 Test individual kernel functions in isolation");
    println!("📊 {}", kernel_registry.get_stats());
    
    if instruction_count > 100 {
        println!("🎉 SUCCESS: Aurora executed {} instructions - this is promising!", instruction_count);
        println!("💡 Next step: Implement missing syscalls and instructions as needed");
    } else if instruction_count > 10 {
        println!("⚠️  PARTIAL: Aurora executed {} instructions before stopping", instruction_count);
        println!("💡 Check XEX import table and implement missing kernel functions");
    } else {
        println!("❌ FAILURE: Aurora only executed {} instructions", instruction_count);
        println!("💡 Check memory mapping, entry point, and basic CPU instructions");
    }
    
    Ok(())
}

/// Install real import stubs for Aurora at the addresses it expects
fn install_aurora_import_stubs(memory: &mut MemoryManager, kernel_registry: &mut KernelRegistry) -> Result<(), EmulatorError> {
    info!("🔧 Installing Aurora import stubs...");
    
    // Aurora expects import stubs in the 0x01900000-0x02000000 range
    // We'll install PowerPC branch instructions that jump to our kernel functions
    
    // Common Aurora import addresses (based on execution pattern)
    let import_addresses = vec![
        0x0193CD34, 0x0193CD38, 0x0193CD3C, 0x0193CD40,
        0x0193CD44, 0x0193CD48, 0x0193CD4C, 0x0193CD50,
        0x0193CD54, 0x0193CD58, 0x0193CD5C, 0x0193CD60,
        0x0193CD64, 0x0193CD68, 0x0193CD6C, 0x0193CD70,
        0x0193CD74, 0x0193CD78, 0x0193CD7C, 0x0193CD80,
        0x0193CD84, 0x0193CD88, 0x0193CD8C, 0x0193CD90,
        0x0193CD94, 0x0193CD98, 0x0193CD9C, 0x0193CDA0,
        0x0193CDA4, 0x0193CDA8, 0x0193CDAC, 0x0193CDB0,
        0x0193CDB4, 0x0193CDB8, 0x0193CDBC, 0x0193CDC0,
        0x0193CDC4, 0x0193CDC8, 0x0193CDCC, 0x0193CDD0,
        0x0193CDD4, 0x0193CDD8, 0x0193CDDC, 0x0193CDE0,
        0x0193CDE4, 0x0193CDE8, 0x0193CDEC, 0x0193CDF0,
        0x0193CDF4, 0x0193CDF8, 0x0193CDFC, 0x0193CE00,
        0x0193CE04, 0x0193CE08, 0x0193CE0C, 0x0193CE10,
        0x0193CE14, 0x0193CE18, 0x0193CE1C, 0x0193CE20,
        0x0193CE24, 0x0193CE28, 0x0193CE2C, 0x0193CE30,
        0x0193CE34, 0x0193CE38, 0x0193CE3C, 0x0193CE40,
        0x0193CE44, 0x0193CE48, 0x0193CE4C, 0x0193CE50,
        0x0193CE54, 0x0193CE58, 0x0193CE5C, 0x0193CE60,
        0x0193CE64, 0x0193CE68, 0x0193CE6C, 0x0193CE70,
        0x0193CE74, 0x0193CE78, 0x0193CE7C, 0x0193CE80,
        0x0193CE84, 0x0193CE88, 0x0193CE8C, 0x0193CE90,
        0x0193CE94, 0x0193CE98, 0x0193CE9C, 0x0193CEA0,
        0x0193CEA4, 0x0193CEA8, 0x0193CEAC, 0x0193CEB0,
        0x0193CEB4, 0x0193CEB8
    ];
    
    // For each import address, install a PowerPC branch instruction
    for (i, &addr) in import_addresses.iter().enumerate() {
        // Create a PowerPC 'b' (branch) instruction that jumps to a kernel function
        // We'll use a simple branch to a common handler
        let target_address = 0x80000000 + (i * 4); // Simple mapping to kernel space
        
        // PowerPC 'b' instruction: 0x48000000 | (offset >> 2)
        // Handle the case where addr > target_address by using absolute addressing
        let branch_instruction = if addr > target_address {
            // Use absolute branch (ba) instruction: 0x48000002 | (target_address >> 2)
            let offset = (target_address >> 2) & 0x03FFFFFF;
            0x48000002 | offset
        } else {
            // Use relative branch (b) instruction: 0x48000000 | (offset >> 2)
            let offset = ((target_address - addr) >> 2) & 0x03FFFFFF;
            0x48000000 | offset
        };
        
        // Write the branch instruction to memory
        memory.write32(addr as u32, branch_instruction as u32)?;
        
        debug!("Installed import stub at 0x{:08X}: branch to 0x{:08X} (0x{:08X})", 
               addr, target_address, branch_instruction);
    }
    
    info!("✅ Installed {} Aurora import stubs", import_addresses.len());
    Ok(())
}

/// Enhanced kernel function call tracker for debugging Aurora
fn track_kernel_calls(cpu: &PowerPCCpu, memory: &MemoryManager, step: usize) -> Result<(), EmulatorError> {
    let pc = cpu.get_pc();
    
    // Track kernel function calls
    if pc >= 0x01900000 && pc < 0x02000000 {
        println!("🎯 KERNEL CALL at step {}: 0x{:08X}", step + 1, pc);
        
        // Log function parameters
        println!("   📥 Parameters:");
        println!("     R3: 0x{:08X} (first param)", cpu.get_gpr(3));
        println!("     R4: 0x{:08X} (second param)", cpu.get_gpr(4));
        println!("     R5: 0x{:08X} (third param)", cpu.get_gpr(5));
        println!("     R6: 0x{:08X} (fourth param)", cpu.get_gpr(6));
        
        // Try to identify what type of call this might be
        let r3 = cpu.get_gpr(3);
        let r4 = cpu.get_gpr(4);
        
        // Common Aurora patterns
        if r3 == 0 {
            println!("   💡 Likely: Memory allocation or initialization call");
        } else if r3 >= 0x80000000 && r3 < 0xE0000000 {
            println!("   💡 Likely: Memory operation on address 0x{:08X}", r3);
        } else if r3 < 0x1000 {
            println!("   💡 Likely: System call with small parameter");
        }
        
        // Check if this looks like a texture or resource request
        if r4 > 0 && r4 < 0x1000000 {
            println!("   🎨 Possible: Resource request (size: {})", r4);
        }
        
        // Check for common Aurora function patterns
        match pc {
            0x0193CD34..=0x0193CD40 => println!("   🔧 Likely: Memory management function"),
            0x0193CD44..=0x0193CD50 => println!("   🎮 Likely: Game/Content function"),
            0x0193CD54..=0x0193CD60 => println!("   🖥️  Likely: Display/Graphics function"),
            0x0193CD64..=0x0193CD70 => println!("   📁 Likely: File system function"),
            _ => println!("   ❓ Unknown function type"),
        }
    }
    
    // Track memory access patterns
    if pc >= 0x80000000 && pc < 0xE0000000 {
        // This is in Xbox 360 memory range
        match memory.read32(pc) {
            Ok(instruction) => {
                let opcode = (instruction >> 26) & 0x3F;
                if opcode == 0x20 || opcode == 0x24 { // lwz or stw
                    println!("   💾 Memory access at 0x{:08X}: opcode 0x{:02X}", pc, opcode);
                }
            },
            Err(_) => {
                // Memory access failed - this is important for debugging
                println!("   🚨 MEMORY ACCESS FAILED at 0x{:08X}", pc);
            }
        }
    }
    
    Ok(())
}

/// Track texture and resource requests from Aurora
fn track_resource_requests(cpu: &PowerPCCpu, memory: &MemoryManager, step: usize) -> Result<(), EmulatorError> {
    let pc = cpu.get_pc();
    
    // Look for common resource request patterns
    let r3 = cpu.get_gpr(3);
    let r4 = cpu.get_gpr(4);
    let r5 = cpu.get_gpr(5);
    
    // Check for texture loading patterns
    if r4 > 0 && r4 < 0x1000000 && r4 % 4 == 0 {
        // Size parameter that's a multiple of 4 (common for textures)
        println!("🎨 RESOURCE REQUEST at step {}: size={} bytes", step + 1, r4);
        
        if r4 >= 0x1000 && r4 <= 0x100000 {
            println!("   💡 Likely: Small texture or icon ({} bytes)", r4);
        } else if r4 > 0x100000 && r4 <= 0x1000000 {
            println!("   💡 Likely: Large texture or background ({} bytes)", r4);
        }
        
        // Check if this looks like a file path or resource ID
        if r3 >= 0x80000000 && r3 < 0xE0000000 {
            // Try to read a potential string from memory
            match memory.read_memory(r3, 64) {
                Ok(bytes) => {
                    if let Ok(s) = std::str::from_utf8(&bytes) {
                        let clean_str = s.trim_matches('\0');
                        if !clean_str.is_empty() && clean_str.len() > 3 {
                            println!("   📁 Resource path: {}", clean_str);
                        }
                    }
                },
                Err(_) => {}
            }
        }
    }
    
    // Check for display-related calls
    if pc >= 0x0193CD54 && pc <= 0x0193CD60 {
        println!("🖥️  DISPLAY CALL at step {}: 0x{:08X}", step + 1, pc);
        println!("   📐 Display params: R3=0x{:08X}, R4=0x{:08X}, R5=0x{:08X}", r3, r4, r5);
        
        // Common display dimensions
        if r4 == 1280 && r5 == 720 {
            println!("   💡 Likely: HD resolution request (1280x720)");
        } else if r4 == 1920 && r5 == 1080 {
            println!("   💡 Likely: Full HD resolution request (1920x1080)");
        }
    }
    
    // Check for file system calls
    if pc >= 0x0193CD64 && pc <= 0x0193CD70 {
        println!("📁 FILE SYSTEM CALL at step {}: 0x{:08X}", step + 1, pc);
        
        if r3 >= 0x80000000 && r3 < 0xE0000000 {
            // Try to read file path
            match memory.read_memory(r3, 64) {
                Ok(bytes) => {
                    if let Ok(s) = std::str::from_utf8(&bytes) {
                        let clean_str = s.trim_matches('\0');
                        if !clean_str.is_empty() && clean_str.len() > 3 {
                            println!("   📁 File path: {}", clean_str);
                            
                            // Check for common Aurora file types
                            if clean_str.contains(".png") || clean_str.contains(".jpg") {
                                println!("   🖼️  Image file request");
                            } else if clean_str.contains(".xex") {
                                println!("   🎮 Executable file request");
                            } else if clean_str.contains(".iso") {
                                println!("   💿 Game ISO request");
                            }
                        }
                    }
                },
                Err(_) => {}
            }
        }
    }
    
    Ok(())
}

/// Setup Aurora-specific memory layout
fn setup_aurora_memory_layout(memory: &mut MemoryManager) -> Result<(), EmulatorError> {
    info!("Setting up Aurora memory layout...");
    
    // Xbox 360 system memory regions that Aurora expects
    
    // Kernel/System region (0x80000000 - 0x8FFFFFFF)
    let kernel_stub = vec![0u8; 4096]; // Minimal kernel stub
    memory.map_region(0x80000000, kernel_stub.len() as u32, MemoryFlags::RWX)?;
    memory.write_bytes(0x80000000, &kernel_stub)?;
    
    // Import stub region (0x00000000 - 0x01FFFFFF) - Aurora import stubs
    // This is where Aurora expects to find system function stubs
    let import_stub_region = vec![0u8; 32 * 1024 * 1024]; // 32MB for import stubs
    memory.map_region(0x00000000, import_stub_region.len() as u32, MemoryFlags::RWX)?;
    memory.write_bytes(0x00000000, &import_stub_region)?;
    
    // Stack region (0x8FF00000 - 0x8FFFFFFF) - Aurora stack operations
    let stack_region = vec![0u8; 1024 * 1024]; // 1MB stack
    memory.map_region(0x8FF00000, stack_region.len() as u32, MemoryFlags::RWX)?;
    memory.write_bytes(0x8FF00000, &stack_region)?;
    
    // User heap region (0x90100000 - 0x9FFFFFFF) - moved to avoid import stub conflict
    let heap_region = vec![0u8; 1024 * 1024]; // 1MB heap
    memory.map_region(0x90100000, heap_region.len() as u32, MemoryFlags::RWX)?;
    memory.write_bytes(0x90100000, &heap_region)?;
    
    // Video memory region (0xC0000000 - 0xCFFFFFFF)
    let video_memory = vec![0u8; 512 * 1024]; // 512KB video memory stub
    memory.map_region(0xC0000000, video_memory.len() as u32, MemoryFlags::RWX)?;
    memory.write_bytes(0xC0000000, &video_memory)?;
    
    info!("✅ Aurora memory layout configured");
    Ok(())
}

/// Setup Aurora-specific CPU state
fn setup_aurora_cpu_state(cpu: &mut PowerPCCpu) -> Result<(), EmulatorError> {
    info!("Setting up Aurora CPU state...");
    
    // Aurora expects certain registers to be initialized
    // These values are based on real Xbox 360 boot process
    
    // R1 = Stack pointer (already set)
    // R2 = TOC (Table of Contents) pointer for PowerPC
    // R13 = Small data area pointer
    
    // Set TOC pointer (R2) - Aurora uses this for global data access
    cpu.set_gpr(2, 0x82800000); // TOC typically near image base
    
    // Set small data pointer (R13)
    cpu.set_gpr(13, 0x82900000); // Small data area
    
    // Initialize other registers that Aurora might use
    // Set R3-R31 to safe values to prevent crashes from uninitialized registers
    for reg in 3..32 {
        if reg != 13 { // Skip R13 as it's already set
            // Use safe addresses in mapped memory regions
            let safe_addr = match reg {
                3..=12 => 0x82800000 + (reg as u32 * 0x1000), // Near TOC
                14..=27 => 0x82900000 + ((reg - 14) as u32 * 0x1000), // Small data area
                28..=31 => 0x8FFF0000 + ((reg - 28) as u32 * 0x1000), // Stack area
                _ => 0x82800000, // Default to TOC area
            };
            cpu.set_gpr(reg, safe_addr);
        }
    }
    
    info!("✅ Aurora CPU state configured");
    Ok(())
}

/// Helper function to test with common Aurora XEX file locations
pub fn test_aurora_auto_detect() -> Result<(), EmulatorError> {
    let possible_paths = [
        "assets/Aurora.xex",
        "assets/dash.xex", 
        "assets/default.xex",
        "Aurora.xex",
        "dash.xex",
        "../Aurora.xex",
        "../dash.xex",
    ];
    
    for path in &possible_paths {
        if Path::new(path).exists() {
            println!("🔍 Found Aurora XEX at: {}", path);
            return test_real_aurora_xex(path);
        }
    }
    
    Err(EmulatorError::XexError(format!(
        "No Aurora XEX file found. Please place Aurora.xex or dash.xex in one of these locations:\n{}",
        possible_paths.join("\n")
    )))
} 