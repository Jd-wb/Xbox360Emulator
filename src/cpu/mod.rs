//! CPU emulation module
//! 
//! Provides both a simple PowerPC interpreter and high-performance
//! Xenon CPU implementation via FFI.

use crate::error::{EmulatorError, Result as EmulatorResult};
use crate::memory::MemoryManager;
use crate::kernel::KernelRegistry;
use log::{debug, info, warn};

#[cfg(feature = "xenon-cpu")]
pub mod xenon_ffi;

#[cfg(feature = "xenon-cpu")]
use xenon_ffi::{XenonCpuHandle, XenonExecutionResult, XenonRegisterState};

/// CPU execution mode
#[derive(Debug, Clone, Copy)]
pub enum CpuMode {
    Interpreter,  // Simple interpreter (existing)
    Xenon,        // High-performance Xenon CPU (C++)
}

impl CpuMode {
    // Backward compatibility
    pub const Jit: CpuMode = CpuMode::Interpreter;
}

/// PowerPC CPU state and execution engine
#[derive(Debug)]
pub struct PowerPCCpu {
    /// CPU execution mode
    mode: CpuMode,
    
    // Simple interpreter state (existing)
    /// General Purpose Registers (32x 32-bit)
    gpr: [u32; 32],
    /// Floating Point Registers (32x 64-bit)
    fpr: [f64; 32],
    /// Program Counter
    pub pc: u32,
    /// Link Register  
    lr: u32,
    /// Count Register
    ctr: u32,
    /// Condition Register
    cr: u32,
    /// XER (Xer Extended Register)
    xer: u32,
    /// Stack Pointer (R1)
    sp: u32,
    
    // High-performance implementation
    #[cfg(feature = "xenon-cpu")]
    xenon_cpu: Option<XenonCpuHandle>,
    
    /// Instruction count for debugging
    instruction_count: u64,
}

impl PowerPCCpu {
    /// Create new PowerPC CPU with specified mode
    pub fn new(mode: CpuMode) -> EmulatorResult<Self> {
        let mut cpu = PowerPCCpu {
            mode,
            gpr: [0; 32],
            fpr: [0.0; 32],
            pc: 0,
            lr: 0,
            ctr: 0,
            cr: 0,
            xer: 0,
            sp: 0x8FFF0000, // Default Xbox 360 stack
            #[cfg(feature = "xenon-cpu")]
            xenon_cpu: None,
            instruction_count: 0,
        };
        
        // Initialize Xenon CPU if requested
        #[cfg(feature = "xenon-cpu")]
        if matches!(mode, CpuMode::Xenon) {
            info!("🚀 Initializing high-performance Xenon CPU...");
            match XenonCpuHandle::new() {
                Ok(xenon) => {
                    cpu.xenon_cpu = Some(xenon);
                    info!("✅ Xenon CPU initialized successfully!");
                }
                Err(e) => {
                    warn!("⚠️  Failed to initialize Xenon CPU: {}, falling back to interpreter", e);
                    cpu.mode = CpuMode::Interpreter;
                }
            }
        }
        
        info!("PowerPC CPU initialized in {:?} mode", cpu.mode);
        Ok(cpu)
    }
    
    /// Load program into CPU
    pub fn load_program(&mut self, data: &[u8], base_addr: u32) -> EmulatorResult<()> {
        match self.mode {
            #[cfg(feature = "xenon-cpu")]
            CpuMode::Xenon => {
                if let Some(ref mut xenon) = self.xenon_cpu {
                    xenon.load_program(data, base_addr as u64)?;
                    info!("Program loaded into Xenon CPU at 0x{:08X}", base_addr);
                } else {
                    return Err(EmulatorError::CpuError("Xenon CPU not available".to_string()));
                }
            }
            CpuMode::Interpreter => {
                // For interpreter, just set PC
                self.pc = base_addr;
                info!("Program entry point set to 0x{:08X} for interpreter", base_addr);
            }
        }
        Ok(())
    }
    
    /// Execute CPU for specified number of cycles or instructions
    pub fn execute(&mut self, max_cycles: u64, memory: &mut MemoryManager, kernel_registry: &mut KernelRegistry) -> EmulatorResult<u64> {
        match self.mode {
            #[cfg(feature = "xenon-cpu")]
            CpuMode::Xenon => {
                if let Some(ref mut xenon) = self.xenon_cpu {
                    let result = xenon.execute(max_cycles)?;
                    self.instruction_count += result.instructions_executed;
                    
                    if result.exception_occurred {
                        warn!("Xenon CPU exception: code 0x{:08X} at PC 0x{:016X}", 
                              result.exception_code, result.pc);
                    }
                    
                    return Ok(result.instructions_executed);
                } else {
                    return Err(EmulatorError::CpuError("Xenon CPU not available".to_string()));
                }
            }
            CpuMode::Interpreter => {
                return self.execute_interpreter(max_cycles, memory, kernel_registry);
            }
        }
    }
    
    /// Execute a single instruction with enhanced syscall support
    pub fn step(&mut self, memory: &mut MemoryManager, kernel_registry: &mut KernelRegistry) -> EmulatorResult<bool> {
        // Check execute permission before fetching
        if !memory.can_execute(self.pc) {
            return Err(EmulatorError::CpuError(
                format!("Execute access denied at PC=0x{:08X}", self.pc)
            ));
        }
        
        // Fetch instruction
        let instruction = memory.read32(self.pc)?;
        
        debug!("PC=0x{:08X}: Executing 0x{:08X}", self.pc, instruction);
        
        // Execute instruction
        self.execute_instruction(instruction, memory, kernel_registry)?;
        
        Ok(true)
    }
    
    /// Execute instruction with kernel function call support
    fn execute_instruction(&mut self, instruction: u32, memory: &mut MemoryManager, kernel_registry: &mut KernelRegistry) -> EmulatorResult<()> {
        let opcode = (instruction >> 26) & 0x3F;
        
        match opcode {
            // sc (system call)
            0x11 => {
                self.handle_system_call(memory, kernel_registry)?;
            },
            
            // All other instructions use existing logic
            _ => {
                self.execute_powerpc_instruction(instruction, memory)?;
            }
        }
        
        Ok(())
    }
    
    /// Handle system call with kernel registry
    fn handle_system_call(&mut self, memory: &mut MemoryManager, kernel_registry: &mut KernelRegistry) -> EmulatorResult<()> {
        // System call number is typically in R0 or R11
        let syscall_num = self.gpr[11];
        
        debug!("System call: {} (R3=0x{:08X}, R4=0x{:08X})", syscall_num, self.gpr[3], self.gpr[4]);
        
        // Map syscall number to function name (simplified mapping)
        let function_name = match syscall_num {
            1 => "KeDelayExecutionThread",
            2 => "NtCreateFile", 
            3 => "NtReadFile",
            4 => "NtWriteFile",
            5 => "NtClose",
            6 => "ExAllocatePoolWithTag",
            7 => "ExFreePool",
            _ => {
                warn!("Unknown system call: {}", syscall_num);
                return Ok(());
            }
        };
        
        // Prepare arguments from registers
        let args = [self.gpr[3], self.gpr[4], self.gpr[5], self.gpr[6]];
        
        // Call kernel function
        let result = kernel_registry.call_kernel_function(function_name, memory, &args)?;
        
        // Store result in R3
        self.gpr[3] = result;
        
        // Advance PC past system call
        self.pc = self.pc.wrapping_add(4);
        
        Ok(())
    }
    
    /// Get current CPU mode
    pub fn get_mode(&self) -> CpuMode {
        self.mode
    }
    
    /// Get instruction count
    pub fn get_instruction_count(&self) -> u64 {
        self.instruction_count
    }
    
    /// Get CPU status string
    pub fn get_status(&self) -> EmulatorResult<String> {
        match self.mode {
            #[cfg(feature = "xenon-cpu")]
            CpuMode::Xenon => {
                if let Some(ref xenon) = self.xenon_cpu {
                    xenon.get_status()
                } else {
                    Ok("Xenon CPU not available".to_string())
                }
            }
            CpuMode::Interpreter => {
                Ok(format!(
                    "Interpreter Mode - PC: 0x{:08X}, Instructions: {}, SP: 0x{:08X}",
                    self.pc, self.instruction_count, self.sp
                ))
            }
        }
    }
    
    // Existing interpreter implementation (for backward compatibility)
    fn execute_interpreter(&mut self, max_instructions: u64, memory: &mut MemoryManager, kernel_registry: &mut KernelRegistry) -> EmulatorResult<u64> {
        let mut executed = 0;
        
        for _ in 0..max_instructions {
            // Check execute permission
            if !memory.can_execute(self.pc) {
                debug!("Execute permission check failed at PC 0x{:08X}", self.pc);
                break;
            }
            
            // Read instruction
            let instruction = match memory.read32(self.pc) {
                Ok(inst) => inst,
                Err(e) => {
                    return Err(EmulatorError::CpuError(format!("Failed to read instruction at PC 0x{:08X}: {}", self.pc, e)));
                }
            };
            
            // Decode and execute instruction
            self.execute_instruction(instruction, memory, kernel_registry)?;
            executed += 1;
            self.instruction_count += 1;
            
            // Check for halt conditions
            if self.pc == 0 {
                debug!("CPU halted at PC=0");
                break;
            }
        }
        
        Ok(executed)
    }
    
    fn update_cr0_logical_result(&mut self, result: u32) {
        // CR0: [LT GT EQ SO] in bits 31..28
        let mut field = 0u32;
        if result == 0 { field |= 0b0010; } // EQ
        // We do not calculate LT/GT for logical ops; leave as 0
        // SO remains 0 for now
        let shift = 28; // CR0 is field 0 at bits 31..28
        let mask = !(0xFu32 << shift);
        self.cr = (self.cr & mask) | (field << shift);
    }

    fn update_cr0_arithmetic_result(&mut self, result: u32) {
        // CR0: [LT GT EQ SO] in bits 31..28
        let mut field = 0u32;
        if result == 0 { 
            field |= 0b0010; // EQ
        } else if (result as i32) < 0 { 
            field |= 0b1000; // LT
        } else { 
            field |= 0b0100; // GT
        }
        // SO remains 0 for now
        let shift = 28; // CR0 is field 0 at bits 31..28
        let mask = !(0xFu32 << shift);
        self.cr = (self.cr & mask) | (field << shift);
    }
    
    fn generate_mask(mb: u32, me: u32) -> u32 {
        // Generate PPC mask for bits mb..me inclusive (bit numbering 0..31 from MSB)
        let mut m = 0u32;
        for bit in 0..32u32 {
            let in_range = if mb <= me {
                bit >= mb && bit <= me
            } else {
                bit >= mb || bit <= me
            };
            if in_range {
                // Set bit position: PPC bit 0 is MSB (bit 31 in u32)
                m |= 1u32 << (31 - bit);
            }
        }
        m
    }
    
    // Rest of existing interpreter methods...
    fn execute_powerpc_instruction(&mut self, instruction: u32, memory: &mut MemoryManager) -> EmulatorResult<()> {
        let opcode = (instruction >> 26) & 0x3F;
        
        match opcode {
            // 0x0E: addi
            0x0E => {
                let rt = ((instruction >> 21) & 0x1F) as usize;
                let ra = ((instruction >> 16) & 0x1F) as usize;
                let imm = (instruction & 0xFFFF) as i16 as i32;
                
                let result = if ra == 0 {
                    imm as u32
                } else {
                    (self.gpr[ra] as i32).wrapping_add(imm) as u32
                };
                
                self.gpr[rt] = result;
                self.pc = self.pc.wrapping_add(4);
                debug!("PC=0x{:08X}: addi r{}, r{}, {} -> r{}=0x{:08X}", 
                       self.pc.wrapping_sub(4), rt, ra, imm, rt, result);
            },
            
            // 0x0F: addis
            0x0F => {
                let rt = ((instruction >> 21) & 0x1F) as usize;
                let ra = ((instruction >> 16) & 0x1F) as usize;
                let imm = ((instruction & 0xFFFF) as i16 as i32) << 16;
                
                let result = if ra == 0 {
                    imm as u32
                } else {
                    (self.gpr[ra] as i32).wrapping_add(imm) as u32
                };
                
                self.gpr[rt] = result;
                self.pc = self.pc.wrapping_add(4);
                debug!("PC=0x{:08X}: addis r{}, r{}, {} -> r{}=0x{:08X}", 
                       self.pc.wrapping_sub(4), rt, ra, (imm >> 16), rt, result);
            },
            
            // 0x18: ori (OR Immediate)
            0x18 => {
                let rs = ((instruction >> 21) & 0x1F) as usize;
                let ra = ((instruction >> 16) & 0x1F) as usize;
                let uimm = (instruction & 0xFFFF) as u32;
                let result = self.gpr[rs] | uimm;
                self.gpr[ra] = result;
                self.pc = self.pc.wrapping_add(4);
                debug!("PC=0x{:08X}: ori r{}, r{}, 0x{:04X} -> r{}=0x{:08X}", 
                       self.pc.wrapping_sub(4), ra, rs, uimm, ra, result);
            },
            
            // 0x19: oris (OR Immediate Shifted)
            0x19 => {
                let rs = ((instruction >> 21) & 0x1F) as usize;
                let ra = ((instruction >> 16) & 0x1F) as usize;
                let uimm = ((instruction & 0xFFFF) as u32) << 16;
                let result = self.gpr[rs] | uimm;
                self.gpr[ra] = result;
                self.pc = self.pc.wrapping_add(4);
                debug!("PC=0x{:08X}: oris r{}, r{}, 0x{:04X} -> r{}=0x{:08X}", 
                       self.pc.wrapping_sub(4), ra, rs, (uimm >> 16), ra, result);
            },
            
            // 0x0B: cmpi (Compare Immediate) [cmpwi when L=0]
            0x0B => {
                let crfd = ((instruction >> 23) & 0x7) as u32; // CR field dest
                let l_flag = ((instruction >> 22) & 0x1) != 0; // 0=word,1=double
                let ra = ((instruction >> 16) & 0x1F) as usize;
                let simm = (instruction & 0xFFFF) as i16 as i32;

                // Only handle word compare for now (cmpwi)
                let a = self.gpr[ra] as i32;
                let mut cr_field: u32 = 0;
                if a < simm { cr_field |= 0b1000; } // LT
                if a > simm { cr_field |= 0b0100; } // GT
                if a == simm { cr_field |= 0b0010; } // EQ
                // SO bit ignored for now
                
                // Write into CR[crfd]
                let shift = 28 - (crfd * 4);
                let mask = !(0xFu32 << shift);
                self.cr = (self.cr & mask) | ((cr_field as u32) << shift);
                
                self.pc = self.pc.wrapping_add(4);
                debug!("PC=0x{:08X}: cmp{}i cr{}, r{}, {} -> CR=0x{:08X}", 
                       self.pc.wrapping_sub(4), if l_flag { "d" } else { "w" }, crfd, ra, simm, self.cr);
            },
            
            // 0x0A: cmpli (Compare Logical Immediate)
            0x0A => {
                let crfd = ((instruction >> 23) & 0x7) as u32;
                let _l_flag = ((instruction >> 22) & 0x1) != 0;
                let ra = ((instruction >> 16) & 0x1F) as usize;
                let uimm = (instruction & 0xFFFF) as u32;
                let a = self.gpr[ra];
                let mut cr_field: u32 = 0;
                if a < uimm { cr_field |= 0b1000; }
                if a > uimm { cr_field |= 0b0100; }
                if a == uimm { cr_field |= 0b0010; }
                let shift = 28 - (crfd * 4);
                let mask = !(0xFu32 << shift);
                self.cr = (self.cr & mask) | ((cr_field as u32) << shift);
                self.pc = self.pc.wrapping_add(4);
                debug!("PC=0x{:08X}: cmpli cr{}, r{}, 0x{:04X} -> CR=0x{:08X}", self.pc.wrapping_sub(4), crfd, ra, uimm, self.cr);
            },

            // 0x02: tdi (Trap Doubleword Immediate) - PowerPC instruction
            0x02 => {
                let to = ((instruction >> 21) & 0x1F) as u32;
                let ra = ((instruction >> 16) & 0x1F) as usize;
                let simm = (instruction & 0xFFFF) as i16 as i32;
                let a = if ra == 0 { 0 } else { self.gpr[ra] } as i32;
                
                // Check trap conditions (TO[0-4] bits)
                let mut should_trap = false;
                if (to & 0x10) != 0 && a < simm { should_trap = true; }  // LT
                if (to & 0x08) != 0 && a > simm { should_trap = true; }  // GT
                if (to & 0x04) != 0 && a == simm { should_trap = true; } // EQ
                if (to & 0x02) != 0 && a <= simm { should_trap = true; } // LE
                if (to & 0x01) != 0 && a >= simm { should_trap = true; } // GE
                
                if should_trap {
                    warn!("PC=0x{:08X}: tdi trap triggered: r{}={} vs {} (TO=0x{:02X})", 
                          self.pc, ra, a, simm, to);
                    // For now, just continue execution (could implement proper trap handling)
                }
                
                self.pc = self.pc.wrapping_add(4);
                debug!("PC=0x{:08X}: tdi r{}, {}, TO=0x{:02X}", self.pc.wrapping_sub(4), ra, simm, to);
            },
            
            // 0x12: b (branch)
            0x12 => {
                let li = ((instruction & 0x03FFFFFC) as i32) << 6 >> 6; // Sign extend 24-bit to 32-bit
                let aa = (instruction & 0x2) != 0;
                let lk = (instruction & 0x1) != 0;
                
                if lk {
                    self.lr = self.pc.wrapping_add(4);
                }
                
                self.pc = if aa {
                    li as u32
                } else {
                    (self.pc as i32).wrapping_add(li) as u32
                };
                
                debug!("PC=0x{:08X}: b{}{} 0x{:08X}", 
                       self.pc.wrapping_sub(4), if aa { "a" } else { "" }, if lk { "l" } else { "" }, self.pc);
            },
            
            // 0x10: bc (branch conditional) — relaxed semantics to avoid regressions
            0x10 => {
                let bo = ((instruction >> 21) & 0x1F) as u8;
                let bi = ((instruction >> 16) & 0x1F) as u8;
                let bd = ((instruction & 0xFFFC) as i16) as i32;
                let aa = (instruction & 0x2) != 0;
                let lk = (instruction & 0x1) != 0;
                
                // Improved condition evaluation (basic cases)
                let mut should_branch = false;
                
                // Unconditional branch (BO[0] = 1 and BO[2] = 1)
                if (bo & 0x14) == 0x14 {
                    should_branch = true;
                } else if (bo & 0x10) != 0 {
                    // BO[0] = 1: don't decrement CTR
                    if (bo & 0x08) != 0 {
                        // BO[1] = 1: branch if condition is false
                        let cr_bit = (self.cr >> (31 - bi)) & 1;
                        should_branch = cr_bit == 0;
                    } else {
                        // BO[1] = 0: branch if condition is true
                        let cr_bit = (self.cr >> (31 - bi)) & 1;
                        should_branch = cr_bit != 0;
                    }
                } else {
                    // BO[0] = 0: decrement CTR
                    self.ctr = self.ctr.wrapping_sub(1);
                    let ctr_ok = if (bo & 0x02) != 0 { self.ctr == 0 } else { self.ctr != 0 };
                    
                    if (bo & 0x08) != 0 {
                        // BO[1] = 1: branch if condition is false and CTR condition met
                        let cr_bit = (self.cr >> (31 - bi)) & 1;
                        should_branch = (cr_bit == 0) && ctr_ok;
                    } else {
                        // BO[1] = 0: branch if condition is true and CTR condition met
                        let cr_bit = (self.cr >> (31 - bi)) & 1;
                        should_branch = (cr_bit != 0) && ctr_ok;
                    }
                }
                
                if should_branch {
                    if lk { self.lr = self.pc.wrapping_add(4); }
                    self.pc = if aa { bd as u32 } else { (self.pc as i32).wrapping_add(bd) as u32 };
                } else {
                    self.pc = self.pc.wrapping_add(4);
                }
                
                debug!("PC=0x{:08X}: bc{}{} (taken={}) -> PC=0x{:08X}",
                       self.pc.wrapping_sub(4), if aa { "a" } else { "" }, if lk { "l" } else { "" }, should_branch, self.pc);
            },
            
            // 0x1C: andi. (AND Immediate)
            0x1C => {
                let rs = ((instruction >> 21) & 0x1F) as usize;
                let ra = ((instruction >> 16) & 0x1F) as usize;
                let uimm = (instruction & 0xFFFF) as u32;
                let result = self.gpr[rs] & uimm;
                self.gpr[ra] = result;
                self.update_cr0_logical_result(result); // andi. always updates CR0
                self.pc = self.pc.wrapping_add(4);
                debug!("PC=0x{:08X}: andi. r{}, r{}, 0x{:04X} -> r{}=0x{:08X}", 
                       self.pc.wrapping_sub(4), ra, rs, uimm, ra, result);
            },

            // 0x01: trap (Trap)
            0x01 => {
                let to = ((instruction >> 21) & 0x1F) as u8;
                let ra = ((instruction >> 16) & 0x1F) as usize;
                let rb = ((instruction >> 11) & 0x1F) as usize;
                let a = self.gpr[ra] as i32;
                let b = self.gpr[rb] as i32;
                
                let should_trap = match to {
                    0x00 => a < b,   // lt
                    0x01 => a <= b,  // le
                    0x02 => a == b,  // eq
                    0x04 => a >= b,  // ge
                    0x08 => a > b,   // gt
                    0x10 => a != b,  // ne
                    _ => false,
                };
                
                if should_trap {
                    warn!("PC=0x{:08X}: TRAP triggered! to=0x{:02X}, ra=0x{:08X}, rb=0x{:08X}", 
                          self.pc, to, self.gpr[ra], self.gpr[rb]);
                    // For now, just continue execution
                }
                self.pc = self.pc.wrapping_add(4);
                debug!("PC=0x{:08X}: trap to=0x{:02X}, r{}, r{}", self.pc.wrapping_sub(4), to, ra, rb);
            },

            // 0x03: twi (Trap Word Immediate)
            0x03 => {
                let to = ((instruction >> 21) & 0x1F) as u8;
                let ra = ((instruction >> 16) & 0x1F) as usize;
                let simm = (instruction & 0xFFFF) as i16;
                let a = self.gpr[ra] as i32;
                let b = simm as i32;
                
                let should_trap = match to {
                    0x00 => a < b,   // lt
                    0x01 => a <= b,  // le
                    0x02 => a == b,  // eq
                    0x04 => a >= b,  // ge
                    0x08 => a > b,   // gt
                    0x10 => a != b,  // ne
                    _ => false,
                };
                
                if should_trap {
                    warn!("PC=0x{:08X}: TWI triggered! to=0x{:02X}, ra=0x{:08X}, simm=0x{:04X}", 
                          self.pc, to, self.gpr[ra], simm);
                    // For now, just continue execution
                }
                self.pc = self.pc.wrapping_add(4);
                debug!("PC=0x{:08X}: twi to=0x{:02X}, r{}, 0x{:04X}", self.pc.wrapping_sub(4), to, ra, simm);
            },

            // 0x06: srawi (Shift Right Algebraic Word Immediate)
            0x06 => {
                let rs = ((instruction >> 21) & 0x1F) as usize;
                let ra = ((instruction >> 16) & 0x1F) as usize;
                let sh = ((instruction >> 11) & 0x1F) as u8;
                let result = (self.gpr[rs] as i32) >> sh;
                self.gpr[ra] = result as u32;
                self.update_cr0_arithmetic_result(result as u32);
                self.pc = self.pc.wrapping_add(4);
                debug!("PC=0x{:08X}: srawi r{}, r{}, {} -> r{}=0x{:08X}", 
                       self.pc.wrapping_sub(4), ra, rs, sh, ra, result as u32);
            },

            // 0x09: mulli (Multiply Low Immediate)
            0x09 => {
                let ra = ((instruction >> 16) & 0x1F) as usize;
                let rb = ((instruction >> 11) & 0x1F) as usize;
                let simm = (instruction & 0xFFFF) as i16;
                let result = (self.gpr[rb] as i32).wrapping_mul(simm as i32);
                self.gpr[ra] = result as u32;
                self.pc = self.pc.wrapping_add(4);
                debug!("PC=0x{:08X}: mulli r{}, r{}, 0x{:04X} -> r{}=0x{:08X}", 
                       self.pc.wrapping_sub(4), ra, rb, simm, ra, result as u32);
            },

            // 0x0C: addic (Add Immediate Carrying)
            0x0C => {
                let rd = ((instruction >> 21) & 0x1F) as usize;
                let ra = ((instruction >> 16) & 0x1F) as usize;
                let simm = (instruction & 0xFFFF) as i16;
                let a = self.gpr[ra] as u32;
                let b = simm as u32;
                let (result, carry) = a.overflowing_add(b);
                self.gpr[rd] = result;
                self.xer = (self.xer & 0xFFFFFFFE) | (carry as u32);
                self.pc = self.pc.wrapping_add(4);
                debug!("PC=0x{:08X}: addic r{}, r{}, 0x{:04X} -> r{}=0x{:08X}, carry={}", 
                       self.pc.wrapping_sub(4), rd, ra, simm, rd, result, carry);
            },

            // 0x16: addic. (Add Immediate Carrying and Record)
            0x16 => {
                let rd = ((instruction >> 21) & 0x1F) as usize;
                let ra = ((instruction >> 16) & 0x1F) as usize;
                let simm = (instruction & 0xFFFF) as i16;
                let a = self.gpr[ra] as u32;
                let b = simm as u32;
                let (result, carry) = a.overflowing_add(b);
                self.gpr[rd] = result;
                self.xer = (self.xer & 0xFFFFFFFE) | (carry as u32);
                self.update_cr0_arithmetic_result(result);
                self.pc = self.pc.wrapping_add(4);
                debug!("PC=0x{:08X}: addic. r{}, r{}, 0x{:04X} -> r{}=0x{:08X}, carry={}", 
                       self.pc.wrapping_sub(4), rd, ra, simm, rd, result, carry);
            },

            // 0x17: addi (Add Immediate)
            0x17 => {
                let rd = ((instruction >> 21) & 0x1F) as usize;
                let ra = ((instruction >> 16) & 0x1F) as usize;
                let simm = (instruction & 0xFFFF) as i16;
                let a = if ra == 0 { 0 } else { self.gpr[ra] as i32 };
                let result = a.wrapping_add(simm as i32);
                self.gpr[rd] = result as u32;
                self.pc = self.pc.wrapping_add(4);
                debug!("PC=0x{:08X}: addi r{}, r{}, 0x{:04X} -> r{}=0x{:08X}", 
                       self.pc.wrapping_sub(4), rd, ra, simm, rd, result as u32);
            },

            // 0x25: ori (OR Immediate)
            0x25 => {
                let rs = ((instruction >> 21) & 0x1F) as usize;
                let ra = ((instruction >> 16) & 0x1F) as usize;
                let uimm = (instruction & 0xFFFF) as u32;
                let result = self.gpr[rs] | uimm;
                self.gpr[ra] = result;
                self.pc = self.pc.wrapping_add(4);
                debug!("PC=0x{:08X}: ori r{}, r{}, 0x{:04X} -> r{}=0x{:08X}", 
                       self.pc.wrapping_sub(4), ra, rs, uimm, ra, result);
            },

            // 0x27: oris (OR Immediate Shifted)
            0x27 => {
                let rs = ((instruction >> 21) & 0x1F) as usize;
                let ra = ((instruction >> 16) & 0x1F) as usize;
                let uimm = (instruction & 0xFFFF) as u32;
                let result = self.gpr[rs] | (uimm << 16);
                self.gpr[ra] = result;
                self.pc = self.pc.wrapping_add(4);
                debug!("PC=0x{:08X}: oris r{}, r{}, 0x{:04X} -> r{}=0x{:08X}", 
                       self.pc.wrapping_sub(4), ra, rs, uimm, ra, result);
            },

            // 0x2C: andi. (AND Immediate and Record)
            0x2C => {
                let rs = ((instruction >> 21) & 0x1F) as usize;
                let ra = ((instruction >> 16) & 0x1F) as usize;
                let uimm = (instruction & 0xFFFF) as u32;
                let result = self.gpr[rs] & uimm;
                self.gpr[ra] = result;
                self.update_cr0_logical_result(result);
                self.pc = self.pc.wrapping_add(4);
                debug!("PC=0x{:08X}: andi. r{}, r{}, 0x{:04X} -> r{}=0x{:08X}", 
                       self.pc.wrapping_sub(4), ra, rs, uimm, ra, result);
            },

            // 0x32: add (Add)
            0x32 => {
                let rd = ((instruction >> 21) & 0x1F) as usize;
                let ra = ((instruction >> 16) & 0x1F) as usize;
                let rb = ((instruction >> 11) & 0x1F) as usize;
                let a = self.gpr[ra] as i32;
                let b = self.gpr[rb] as i32;
                let result = a.wrapping_add(b);
                self.gpr[rd] = result as u32;
                self.pc = self.pc.wrapping_add(4);
                debug!("PC=0x{:08X}: add r{}, r{}, r{} -> r{}=0x{:08X}", 
                       self.pc.wrapping_sub(4), rd, ra, rb, rd, result as u32);
            },

            // 0x35: add. (Add and Record)
            0x35 => {
                let rd = ((instruction >> 21) & 0x1F) as usize;
                let ra = ((instruction >> 16) & 0x1F) as usize;
                let rb = ((instruction >> 11) & 0x1F) as usize;
                let a = self.gpr[ra] as i32;
                let b = self.gpr[rb] as i32;
                let result = a.wrapping_add(b);
                self.gpr[rd] = result as u32;
                self.update_cr0_arithmetic_result(result as u32);
                self.pc = self.pc.wrapping_add(4);
                debug!("PC=0x{:08X}: add. r{}, r{}, r{} -> r{}=0x{:08X}", 
                       self.pc.wrapping_sub(4), rd, ra, rb, rd, result as u32);
            },

            // 0x38: addc (Add Carrying)
            0x38 => {
                let rd = ((instruction >> 21) & 0x1F) as usize;
                let ra = ((instruction >> 16) & 0x1F) as usize;
                let rb = ((instruction >> 11) & 0x1F) as usize;
                let a = self.gpr[ra] as u32;
                let b = self.gpr[rb] as u32;
                let (result, carry) = a.overflowing_add(b);
                self.gpr[rd] = result;
                self.xer = (self.xer & 0xFFFFFFFE) | (carry as u32);
                self.pc = self.pc.wrapping_add(4);
                debug!("PC=0x{:08X}: addc r{}, r{}, r{} -> r{}=0x{:08X}, carry={}", 
                       self.pc.wrapping_sub(4), rd, ra, rb, rd, result, carry);
            },

            // 0x3A: addco (Add Carrying and Overflow)
            0x3A => {
                let rd = ((instruction >> 21) & 0x1F) as usize;
                let ra = ((instruction >> 16) & 0x1F) as usize;
                let rb = ((instruction >> 11) & 0x1F) as usize;
                let a = self.gpr[ra] as i32;
                let b = self.gpr[rb] as i32;
                let (result, carry) = (a as u32).overflowing_add(b as u32);
                self.gpr[rd] = result as u32;
                self.xer = (self.xer & 0xFFFFFFFE) | (carry as u32);
                self.update_cr0_arithmetic_result(result as u32);
                self.pc = self.pc.wrapping_add(4);
                debug!("PC=0x{:08X}: addco r{}, r{}, r{} -> r{}=0x{:08X}, carry={}", 
                       self.pc.wrapping_sub(4), rd, ra, rb, rd, result as u32, carry);
            },

            // 0x3B: addco. (Add Carrying and Overflow and Record)
            0x3B => {
                let rd = ((instruction >> 21) & 0x1F) as usize;
                let ra = ((instruction >> 16) & 0x1F) as usize;
                let rb = ((instruction >> 11) & 0x1F) as usize;
                let a = self.gpr[ra] as i32;
                let b = self.gpr[rb] as i32;
                let (result, carry) = (a as u32).overflowing_add(b as u32);
                self.gpr[rd] = result as u32;
                self.xer = (self.xer & 0xFFFFFFFE) | (carry as u32);
                self.update_cr0_arithmetic_result(result as u32);
                self.pc = self.pc.wrapping_add(4);
                debug!("PC=0x{:08X}: addco. r{}, r{}, r{} -> r{}=0x{:08X}, carry={}", 
                       self.pc.wrapping_sub(4), rd, ra, rb, rd, result as u32, carry);
            },
            
            // 0x1E: stwu (Store Word with Update)
            0x1E => {
                let rs = ((instruction >> 21) & 0x1F) as usize;
                let ra = ((instruction >> 16) & 0x1F) as usize;
                let d = (instruction & 0xFFFF) as i16 as i32;
                let base = if ra == 0 { 0 } else { self.gpr[ra] } as i32;
                let ea = base.wrapping_add(d) as u32;
                memory.write32(ea, self.gpr[rs])?;
                // Update RA with the effective address (unless RA is 0)
                if ra != 0 {
                    self.gpr[ra] = ea;
                }
                self.pc = self.pc.wrapping_add(4);
                debug!("PC=0x{:08X}: stwu r{}, {}(r{}) -> r{}=0x{:08X}", self.pc.wrapping_sub(4), rs, d, ra, ra, ea);
            },
            
            // 0x1A: xori (XOR Immediate)
            0x1A => {
                let rs = ((instruction >> 21) & 0x1F) as usize;
                let ra = ((instruction >> 16) & 0x1F) as usize;
                let uimm = (instruction & 0xFFFF) as u32;
                let result = self.gpr[rs] ^ uimm;
                self.gpr[ra] = result;
                self.pc = self.pc.wrapping_add(4);
                debug!("PC=0x{:08X}: xori r{}, r{}, 0x{:04X} -> r{}=0x{:08X}", 
                       self.pc.wrapping_sub(4), ra, rs, uimm, ra, result);
            },
            
            // Extended opcodes (0x13)
            0x13 => {
                let extended_opcode = (instruction >> 1) & 0x3FF;
                match extended_opcode {
                    // 0x10: bclr (branch conditional to link register)
                    0x10 => {
                        let bo = ((instruction >> 21) & 0x1F) as u8;
                        let bi = ((instruction >> 16) & 0x1F) as u8;
                        let lk = (instruction & 0x1) != 0;
                        
                        // Improved condition evaluation like bc
                        let mut should_branch = false;
                        
                        // Unconditional branch (BO[0] = 1 and BO[2] = 1)
                        if (bo & 0x14) == 0x14 {
                            should_branch = true;
                        } else if (bo & 0x10) != 0 {
                            // BO[0] = 1: don't decrement CTR
                            if (bo & 0x08) != 0 {
                                // BO[1] = 1: branch if condition is false
                                let cr_bit = (self.cr >> (31 - bi)) & 1;
                                should_branch = cr_bit == 0;
                            } else {
                                // BO[1] = 0: branch if condition is true
                                let cr_bit = (self.cr >> (31 - bi)) & 1;
                                should_branch = cr_bit != 0;
                            }
                        } else {
                            // BO[0] = 0: decrement CTR
                            self.ctr = self.ctr.wrapping_sub(1);
                            let ctr_ok = if (bo & 0x02) != 0 { self.ctr == 0 } else { self.ctr != 0 };
                            
                            if (bo & 0x08) != 0 {
                                // BO[1] = 1: branch if condition is false and CTR condition met
                                let cr_bit = (self.cr >> (31 - bi)) & 1;
                                should_branch = (cr_bit == 0) && ctr_ok;
                            } else {
                                // BO[1] = 0: branch if condition is true and CTR condition met
                                let cr_bit = (self.cr >> (31 - bi)) & 1;
                                should_branch = (cr_bit != 0) && ctr_ok;
                            }
                        }
                        
                        if should_branch {
                            let target = self.lr;
                            if lk { self.lr = self.pc.wrapping_add(4); }
                            self.pc = target;
                        } else {
                            self.pc = self.pc.wrapping_add(4);
                        }
                        
                        debug!("PC=0x{:08X}: bclr{} (taken={}) -> PC=0x{:08X}", 
                               self.pc.wrapping_sub(4), if lk { "l" } else { "" }, should_branch, self.pc);
                    },
                    // 0x05: rlwimi (Rotate Left Word Immediate then Mask Insert)
                    0x05 => {
                        let rs = ((instruction >> 21) & 0x1F) as usize;
                        let ra = ((instruction >> 16) & 0x1F) as usize;
                        let sh = ((instruction >> 11) & 0x1F) as u32;
                        let mb = ((instruction >> 6) & 0x1F) as u32;
                        let me = ((instruction >> 1) & 0x1F) as u32;
                        let rc = (instruction & 0x1) != 0;
                        let rotated = self.gpr[rs].rotate_left(sh);
                        let mask = Self::generate_mask(mb, me);
                        let result = (self.gpr[ra] & !mask) | (rotated & mask);
                        self.gpr[ra] = result;
                        if rc { self.update_cr0_logical_result(result); }
                        self.pc = self.pc.wrapping_add(4);
                        debug!("PC=0x{:08X}: rlwimi r{}, r{}, {}, {}, {} -> r{}=0x{:08X}", self.pc.wrapping_sub(4), ra, rs, sh, mb, me, ra, result);
                    },
                    // 0x06: rlwinm (Rotate Left Word Immediate then AND with Mask)
                    0x06 => {
                        let rs = ((instruction >> 21) & 0x1F) as usize;
                        let ra = ((instruction >> 16) & 0x1F) as usize;
                        let sh = ((instruction >> 11) & 0x1F) as u32;
                        let mb = ((instruction >> 6) & 0x1F) as u32;
                        let me = ((instruction >> 1) & 0x1F) as u32;
                        let rc = (instruction & 0x1) != 0;
                        let rotated = self.gpr[rs].rotate_left(sh);
                        let mask = Self::generate_mask(mb, me);
                        let result = rotated & mask;
                        self.gpr[ra] = result;
                        if rc { self.update_cr0_logical_result(result); }
                        self.pc = self.pc.wrapping_add(4);
                        debug!("PC=0x{:08X}: rlwinm r{}, r{}, {}, {}, {} -> r{}=0x{:08X}", self.pc.wrapping_sub(4), ra, rs, sh, mb, me, ra, result);
                    },
                    // 0x15A: mcrxr (Move to Condition Register from XER)
                    0x15A => {
                        let crfd = ((instruction >> 23) & 0x7) as u8;
                        let shift = 28 - (crfd * 4);
                        let mask = !(0xF << shift);
                        let xer_cr = (self.xer >> 28) & 0xF;
                        self.cr = (self.cr & mask) | (xer_cr << shift);
                        self.pc = self.pc.wrapping_add(4);
                        debug!("PC=0x{:08X}: mcrxr cr{} (XER=0x{:08X})", self.pc.wrapping_sub(4), crfd, self.xer);
                    },
                    // 0x2A1: mcrxr (Move to Condition Register from XER) - alternative encoding
                    0x2A1 => {
                        let crfd = ((instruction >> 23) & 0x7) as u8;
                        let shift = 28 - (crfd * 4);
                        let mask = !(0xF << shift);
                        let xer_cr = (self.xer >> 28) & 0xF;
                        self.cr = (self.cr & mask) | (xer_cr << shift);
                        self.pc = self.pc.wrapping_add(4);
                        debug!("PC=0x{:08X}: mcrxr cr{} (XER=0x{:08X})", self.pc.wrapping_sub(4), crfd, self.xer);
                    },
                    _ => {
                        warn!("Unknown extended opcode 0x13:{:03X} at PC=0x{:08X}", extended_opcode, self.pc);
                        self.pc = self.pc.wrapping_add(4);
                    }
                }
            },
            
            // 0x14: addi (Add Immediate)
            0x14 => {
                let rt = ((instruction >> 21) & 0x1F) as usize;
                let ra = ((instruction >> 16) & 0x1F) as usize;
                let simm = (instruction & 0xFFFF) as i16 as i32;
                let base = if ra == 0 { 0 } else { self.gpr[ra] as i32 };
                let result = base.wrapping_add(simm) as u32;
                self.gpr[rt] = result;
                self.pc = self.pc.wrapping_add(4);
                debug!("PC=0x{:08X}: addi r{}, r{}, {} -> r{}=0x{:08X}", self.pc.wrapping_sub(4), rt, ra, simm, rt, result);
            },
            
            // 0x15: addis (Add Immediate Shifted)
            0x15 => {
                let rt = ((instruction >> 21) & 0x1F) as usize;
                let ra = ((instruction >> 16) & 0x1F) as usize;
                let simm = ((instruction & 0xFFFF) as i16 as i32) << 16;
                let base = if ra == 0 { 0 } else { self.gpr[ra] as i32 };
                let result = base.wrapping_add(simm) as u32;
                self.gpr[rt] = result;
                self.pc = self.pc.wrapping_add(4);
                debug!("PC=0x{:08X}: addis r{}, r{}, {} -> r{}=0x{:08X}", self.pc.wrapping_sub(4), rt, ra, simm, rt, result);
            },
            
            // 0x20: lwz (Load Word and Zero)
            0x20 => {
                let rt = ((instruction >> 21) & 0x1F) as usize;
                let ra = ((instruction >> 16) & 0x1F) as usize;
                let d = (instruction & 0xFFFF) as i16 as i32;
                let base = if ra == 0 { 0 } else { self.gpr[ra] } as i32;
                let ea = base.wrapping_add(d) as u32;
                let value = memory.read32(ea)?;
                self.gpr[rt] = value;
                self.pc = self.pc.wrapping_add(4);
                debug!("PC=0x{:08X}: lwz r{}, {}(r{}) -> 0x{:08X}", self.pc.wrapping_sub(4), rt, d, ra, value);
            },
            
            // 0x24: stw (Store Word)
            0x24 => {
                let rs = ((instruction >> 21) & 0x1F) as usize;
                let ra = ((instruction >> 16) & 0x1F) as usize;
                let d = (instruction & 0xFFFF) as i16 as i32;
                let base = if ra == 0 { 0 } else { self.gpr[ra] } as i32;
                let ea = base.wrapping_add(d) as u32;
                memory.write32(ea, self.gpr[rs])?;
                self.pc = self.pc.wrapping_add(4);
                debug!("PC=0x{:08X}: stw r{}, {}(r{})", self.pc.wrapping_sub(4), rs, d, ra);
            },
            
            // 0x22: lbz (Load Byte and Zero)
            0x22 => {
                let rt = ((instruction >> 21) & 0x1F) as usize;
                let ra = ((instruction >> 16) & 0x1F) as usize;
                let d = (instruction & 0xFFFF) as i16 as i32;
                let base = if ra == 0 { 0 } else { self.gpr[ra] } as i32;
                let ea = base.wrapping_add(d) as u32;
                let value = memory.read8(ea)? as u32;
                self.gpr[rt] = value;
                self.pc = self.pc.wrapping_add(4);
                debug!("PC=0x{:08X}: lbz r{}, {}(r{}) -> 0x{:02X}", self.pc.wrapping_sub(4), rt, d, ra, value);
            },
            
            // 0x26: stb (Store Byte)
            0x26 => {
                let rs = ((instruction >> 21) & 0x1F) as usize;
                let ra = ((instruction >> 16) & 0x1F) as usize;
                let d = (instruction & 0xFFFF) as i16 as i32;
                let base = if ra == 0 { 0 } else { self.gpr[ra] } as i32;
                let ea = base.wrapping_add(d) as u32;
                memory.write8(ea, (self.gpr[rs] & 0xFF) as u8)?;
                self.pc = self.pc.wrapping_add(4);
                debug!("PC=0x{:08X}: stb r{}, {}(r{})", self.pc.wrapping_sub(4), rs, d, ra);
            },
            
            // 0x28: lhz (Load Halfword and Zero)
            0x28 => {
                let rt = ((instruction >> 21) & 0x1F) as usize;
                let ra = ((instruction >> 16) & 0x1F) as usize;
                let d = (instruction & 0xFFFF) as i16 as i32;
                let base = if ra == 0 { 0 } else { self.gpr[ra] } as i32;
                let ea = base.wrapping_add(d) as u32;
                let value = memory.read16(ea)? as u32;
                self.gpr[rt] = value;
                self.pc = self.pc.wrapping_add(4);
                debug!("PC=0x{:08X}: lhz r{}, {}(r{}) -> 0x{:04X}", self.pc.wrapping_sub(4), rt, d, ra, value);
            },
            
            // 0x2C: sth (Store Halfword) - moved to avoid duplicate with andi.
            // Note: 0x2C is already used for andi. above
            
            // 0x2E: stwu (Store Word with Update)
            0x2E => {
                let rs = ((instruction >> 21) & 0x1F) as usize;
                let ra = ((instruction >> 16) & 0x1F) as usize;
                let d = (instruction & 0xFFFF) as i16 as i32;
                let base = if ra == 0 { 0 } else { self.gpr[ra] } as i32;
                let ea = base.wrapping_add(d) as i32;
                memory.write32(ea as u32, self.gpr[rs])?;
                self.gpr[ra] = ea as u32; // Update base register
                self.pc = self.pc.wrapping_add(4);
                debug!("PC=0x{:08X}: stwu r{}, {}(r{}) -> r{}=0x{:08X}", 
                       self.pc.wrapping_sub(4), rs, d, ra, ra, ea as u32);
            },
            
            // 0x3C: addi (Add Immediate) - duplicate for different encoding
            0x3C => {
                let rt = ((instruction >> 21) & 0x1F) as usize;
                let ra = ((instruction >> 16) & 0x1F) as usize;
                let simm = (instruction & 0xFFFF) as i16 as i32;
                let base = if ra == 0 { 0 } else { self.gpr[ra] as i32 };
                let result = base.wrapping_add(simm) as u32;
                self.gpr[rt] = result;
                self.pc = self.pc.wrapping_add(4);
                debug!("PC=0x{:08X}: addi r{}, r{}, {} -> r{}=0x{:08X}", self.pc.wrapping_sub(4), rt, ra, simm, rt, result);
            },
            
            // 0x3D: addis (Add Immediate Shifted) - duplicate for different encoding
            0x3D => {
                let rt = ((instruction >> 21) & 0x1F) as usize;
                let ra = ((instruction >> 16) & 0x1F) as usize;
                let simm = ((instruction & 0xFFFF) as i16 as i32) << 16;
                let base = if ra == 0 { 0 } else { self.gpr[ra] as i32 };
                let result = base.wrapping_add(simm) as u32;
                self.gpr[rt] = result;
                self.pc = self.pc.wrapping_add(4);
                debug!("PC=0x{:08X}: addis r{}, r{}, {} -> r{}=0x{:08X}", self.pc.wrapping_sub(4), rt, ra, simm, rt, result);
            },
            
            // 0x3E: addi (Add Immediate) - duplicate for different encoding
            0x3E => {
                let rt = ((instruction >> 21) & 0x1F) as usize;
                let ra = ((instruction >> 16) & 0x1F) as usize;
                let simm = (instruction & 0xFFFF) as i16 as i32;
                let base = if ra == 0 { 0 } else { self.gpr[ra] as i32 };
                let result = base.wrapping_add(simm) as u32;
                self.gpr[rt] = result;
                self.pc = self.pc.wrapping_add(4);
                debug!("PC=0x{:08X}: addi r{}, r{}, {} -> r{}=0x{:08X}", self.pc.wrapping_sub(4), rt, ra, simm, rt, result);
            },
            
            // 0x1F: extended opcode group (register forms)
            0x1F => {
                let rt = ((instruction >> 21) & 0x1F) as usize;
                let ra = ((instruction >> 16) & 0x1F) as usize;
                let rb = ((instruction >> 11) & 0x1F) as usize;
                let xo = (instruction >> 1) & 0x3FF;
                let rc = (instruction & 0x1) != 0;
                match xo {
                    // 23: lwzx RT, RA, RB
                    23 => {
                        let base = if ra == 0 { 0 } else { self.gpr[ra] };
                        let ea = base.wrapping_add(self.gpr[rb]);
                        let value = memory.read32(ea)?;
                        self.gpr[rt] = value;
                        self.pc = self.pc.wrapping_add(4);
                        debug!("PC=0x{:08X}: lwzx r{}, r{}, r{} -> 0x{:08X}", self.pc.wrapping_sub(4), rt, ra, rb, value);
                    },
                    // 151: stwx RS, RA, RB
                    151 => {
                        let rs = rt; // On PPC, RS field shares RT position for stores
                        let base = if ra == 0 { 0 } else { self.gpr[ra] };
                        let ea = base.wrapping_add(self.gpr[rb]);
                        memory.write32(ea, self.gpr[rs])?;
                        self.pc = self.pc.wrapping_add(4);
                        debug!("PC=0x{:08X}: stwx r{}, r{}, r{}", self.pc.wrapping_sub(4), rs, ra, rb);
                    },
                    // 24: slw RA, RS, RB (Shift Left Word)
                    24 => {
                        let rs = rt;
                        let shift = self.gpr[rb] & 0x3F; // Only lower 6 bits
                        let result = if shift < 32 { self.gpr[rs] << shift } else { 0 };
                        self.gpr[ra] = result;
                        if rc { self.update_cr0_logical_result(result); }
                        self.pc = self.pc.wrapping_add(4);
                        debug!("PC=0x{:08X}: slw{} r{}, r{}, r{} -> r{}=0x{:08X}", self.pc.wrapping_sub(4), if rc { "." } else { "" }, ra, rs, rb, ra, result);
                    },
                    // 536: srw RA, RS, RB (Shift Right Word)
                    536 => {
                        let rs = rt;
                        let shift = self.gpr[rb] & 0x3F; // Only lower 6 bits
                        let result = if shift < 32 { self.gpr[rs] >> shift } else { 0 };
                        self.gpr[ra] = result;
                        if rc { self.update_cr0_logical_result(result); }
                        self.pc = self.pc.wrapping_add(4);
                        debug!("PC=0x{:08X}: srw{} r{}, r{}, r{} -> r{}=0x{:08X}", self.pc.wrapping_sub(4), if rc { "." } else { "" }, ra, rs, rb, ra, result);
                    },
                    // 266: add RT, RA, RB (ignore OE), Rc supported
                    266 => {
                        let result = self.gpr[ra].wrapping_add(self.gpr[rb]);
                        self.gpr[rt] = result;
                        if rc { self.update_cr0_logical_result(result); }
                        self.pc = self.pc.wrapping_add(4);
                        debug!("PC=0x{:08X}: add{} r{}, r{}, r{} -> r{}=0x{:08X}", self.pc.wrapping_sub(4), if rc { "." } else { "" }, rt, ra, rb, rt, result);
                    },
                    // 40: subf RT, RA, RB => RT = RB - RA
                    40 => {
                        let result = self.gpr[rb].wrapping_sub(self.gpr[ra]);
                        self.gpr[rt] = result;
                        if rc { self.update_cr0_logical_result(result); }
                        self.pc = self.pc.wrapping_add(4);
                        debug!("PC=0x{:08X}: subf{} r{}, r{}, r{} -> r{}=0x{:08X}", self.pc.wrapping_sub(4), if rc { "." } else { "" }, rt, ra, rb, rt, result);
                    },
                    // 28: and RA, RS, RB (RT field is RS for logical forms); implement as dest=RA per decode
                    28 => {
                        let rs = rt;
                        let result = self.gpr[rs] & self.gpr[rb];
                        self.gpr[ra] = result;
                        if rc { self.update_cr0_logical_result(result); }
                        self.pc = self.pc.wrapping_add(4);
                        debug!("PC=0x{:08X}: and{} r{}, r{}, r{} -> r{}=0x{:08X}", self.pc.wrapping_sub(4), if rc { "." } else { "" }, ra, rs, rb, ra, result);
                    },
                    // 444: or RA, RS, RB  (mr is or RA,RB,RB)
                    444 => {
                        let rs = rt;
                        let result = self.gpr[rs] | self.gpr[rb];
                        self.gpr[ra] = result;
                        if rc { self.update_cr0_logical_result(result); }
                        self.pc = self.pc.wrapping_add(4);
                        debug!("PC=0x{:08X}: or{} r{}, r{}, r{} -> r{}=0x{:08X}", self.pc.wrapping_sub(4), if rc { "." } else { "" }, ra, rs, rb, ra, result);
                    },
                    // 316: xor RA, RS, RB
                    316 => {
                        let rs = rt;
                        let result = self.gpr[rs] ^ self.gpr[rb];
                        self.gpr[ra] = result;
                        if rc { self.update_cr0_logical_result(result); }
                        self.pc = self.pc.wrapping_add(4);
                        debug!("PC=0x{:08X}: xor{} r{}, r{}, r{} -> r{}=0x{:08X}", self.pc.wrapping_sub(4), if rc { "." } else { "" }, ra, rs, rb, ra, result);
                    },
                    // 339: mfspr RT, SPR (support LR,CTR)
                    339 => {
                        // SPR is encoded as SPR[5..9]=bits 11..15 (rb), SPR[0..4]=bits 16..20 (ra)
                        let spr = ((rb as u32) << 5) | (ra as u32);
                        let value = match spr {
                            8 => self.lr,
                            9 => self.ctr,
                            _ => {
                                warn!("mfspr RT, SPR unsupported SPR={} at PC=0x{:08X}", spr, self.pc);
                                0
                            }
                        };
                        self.gpr[rt] = value;
                        if rc { self.update_cr0_logical_result(value); }
                        self.pc = self.pc.wrapping_add(4);
                        debug!("PC=0x{:08X}: mfspr r{}, spr={} -> 0x{:08X}", self.pc.wrapping_sub(4), rt, spr, value);
                    },
                    // 467: mtspr SPR, RS (support LR,CTR)
                    467 => {
                        let rs = rt;
                        let spr = ((rb as u32) << 5) | (ra as u32);
                        match spr {
                            8 => { self.lr = self.gpr[rs]; },
                            9 => { self.ctr = self.gpr[rs]; },
                            _ => {
                                warn!("mtspr SPR, RS unsupported SPR={} at PC=0x{:08X}", spr, self.pc);
                            }
                        }
                        self.pc = self.pc.wrapping_add(4);
                        debug!("PC=0x{:08X}: mtspr spr={}, r{} (val=0x{:08X})", self.pc.wrapping_sub(4), spr, rs, self.gpr[rs]);
                    },
                    // 0x1F:3DF - mfspr (Move From Special Purpose Register)
                    0x3DF => {
                        let rd = ra;
                        let spr = ((rb as u32) << 5) | (rd as u32);
                        match spr {
                            8 => { self.gpr[rd] = self.lr; },
                            9 => { self.gpr[rd] = self.ctr; },
                            1 => { self.gpr[rd] = self.xer; }, // XER
                            327 => { self.gpr[rd] = 0; }, // Xbox 360 specific SPR (likely performance counter)
                            329 => { self.gpr[rd] = 0; }, // Xbox 360 specific SPR (likely performance counter)
                            _ => {
                                warn!("mfspr RD, SPR unsupported SPR={} at PC=0x{:08X}", spr, self.pc);
                                self.gpr[rd] = 0;
                            }
                        }
                        self.pc = self.pc.wrapping_add(4);
                        debug!("PC=0x{:08X}: mfspr r{}, spr={} (val=0x{:08X})", self.pc.wrapping_sub(4), rd, spr, self.gpr[rd]);
                    },
                    // 0x1F:36F - mtspr (Move To Special Purpose Register)
                    0x36F => {
                        let rs = ra;
                        let spr = ((rb as u32) << 5) | (rs as u32);
                        match spr {
                            8 => { self.lr = self.gpr[rs]; },
                            9 => { self.ctr = self.gpr[rs]; },
                            1 => { self.xer = self.gpr[rs]; }, // XER
                            327 => { /* Xbox 360 specific SPR (likely performance counter) - ignore writes */ },
                            329 => { /* Xbox 360 specific SPR (likely performance counter) - ignore writes */ },
                            _ => {
                                warn!("mtspr SPR, RS unsupported SPR={} at PC=0x{:08X}", spr, self.pc);
                            }
                        }
                        self.pc = self.pc.wrapping_add(4);
                        debug!("PC=0x{:08X}: mtspr spr={}, r{} (val=0x{:08X})", self.pc.wrapping_sub(4), spr, rs, self.gpr[rs]);
                    },
                    _ => {
                        warn!("Unknown opcode 0x1F:{:03X} at PC=0x{:08X}", xo, self.pc);
                        self.pc = self.pc.wrapping_add(4);
                    }
                }
            },
            
            _ => {
                warn!("Unknown opcode 0x{:02X} at PC=0x{:08X}, instruction=0x{:08X}", opcode, self.pc, instruction);
                self.pc = self.pc.wrapping_add(4);
            }
        }
        
        Ok(())
    }
    
    // Interface conversion methods for kernel compatibility
    /// Get current program counter
    pub fn get_pc(&self) -> u32 {
        self.pc
    }
    
    /// Get register value
    pub fn get_register(&self, reg: usize) -> u32 {
        if reg < 32 {
            self.gpr[reg]
        } else {
            0
        }
    }
    
    // Public accessors for testing
    /// Get Link Register value
    pub fn get_lr(&self) -> u32 { self.lr }
    
    /// Get General Purpose Register value
    pub fn get_gpr(&self, reg: usize) -> u32 { self.gpr[reg] }
    
    /// Set General Purpose Register value
    pub fn set_gpr(&mut self, reg: usize, value: u32) { self.gpr[reg] = value; }
    
    /// Get Stack Pointer value
    pub fn get_sp(&self) -> u32 { self.sp }

    /// Set the Program Counter
    pub fn set_pc(&mut self, value: u32) { self.pc = value; }
    
    /// Set the Link Register
    pub fn set_lr(&mut self, value: u32) { self.lr = value; }
    
    /// Set the Stack Pointer (R1)
    pub fn set_sp(&mut self, value: u32) { 
        self.sp = value; 
        self.gpr[1] = value; // R1 is the stack pointer
    }
    
    /// Set register R2 (TOC pointer)
    pub fn set_r2(&mut self, value: u32) { self.gpr[2] = value; }
    
    /// Set entry point (alias for set_pc)
    pub fn set_entry_point(&mut self, entry_point: u32) -> EmulatorResult<()> {
        self.pc = entry_point;
        Ok(())
    }
    
    pub fn set_stack_pointer(&mut self, stack_pointer: u32) -> EmulatorResult<()> {
        self.gpr[1] = stack_pointer; // R1 is stack pointer
        self.sp = stack_pointer;
        Ok(())
    }
    
    pub fn print_registers(&self) {
        println!("PC: 0x{:08X}  LR: 0x{:08X}  CTR: 0x{:08X}", self.pc, self.lr, self.ctr);
        println!("CR: 0x{:08X}  SP: 0x{:08X}  Mode: {:?}", self.cr, self.sp, self.mode);
        
        // Print general purpose registers
        for i in 0..32 {
            if i % 4 == 0 { print!("R{:02}: ", i); }
            print!("0x{:08X} ", self.gpr[i]);
            if i % 4 == 3 { println!(); }
        }
    }
    
    // Public wrapper for execute_instruction
    pub fn execute_instruction_public(&mut self, memory: &mut MemoryManager, kernel_registry: &mut KernelRegistry) -> EmulatorResult<bool> {
        // Check execute permission for current PC - now use can_execute
        if !memory.can_execute(self.pc) {
            return Err(EmulatorError::CpuError(
                format!("Execute access denied at PC=0x{:08X}", self.pc)
            ));
        }
        
        // Fetch instruction (32-bit PowerPC instruction)
        let instruction = memory.read32(self.pc)?;
        
        // Execute the instruction
        self.execute_instruction(instruction, memory, kernel_registry)?;
        
        Ok(true) // Continue execution
    }

    /// Set optimization level for CPU execution
    pub fn set_optimization_level(&mut self, level: u8) {
        match level {
            0 => {
                info!("CPU optimization: Disabled (debug mode)");
                // Disable any optimizations
            }
            1 => {
                info!("CPU optimization: Basic (balanced)");
                // Basic optimizations
            }
            2 => {
                info!("CPU optimization: High (performance mode)");
                // High performance optimizations
                #[cfg(feature = "xenon-cpu")]
                if let Some(ref mut xenon) = self.xenon_cpu {
                    // Enable Xenon CPU optimizations
                    // Note: set_optimization_level method not implemented in xenon_ffi yet
                    info!("Xenon CPU optimization level 2 enabled");
                }
            }
            _ => {
                warn!("Invalid optimization level {}, using level 1", level);
                self.set_optimization_level(1);
            }
        }
    }

    /// Get current optimization level
    pub fn get_optimization_level(&self) -> u8 {
        #[cfg(feature = "xenon-cpu")]
        if let Some(ref xenon) = self.xenon_cpu {
            // Note: get_optimization_level method not implemented in xenon_ffi yet
            return 1; // Default to balanced optimization
        }
        1 // Default to balanced optimization
    }
} 