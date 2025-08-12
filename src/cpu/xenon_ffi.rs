//! FFI bindings for the Xenon CPU implementation
//! 
//! This module provides a safe Rust interface to the high-performance
//! C++ Xenon CPU emulator with full PowerPC and SMT support.

use std::os::raw::{c_void, c_char, c_int, c_uint};
use crate::error::{EmulatorError, Result as EmulatorResult};

#[derive(Debug)]
/// Opaque pointer to C++ XenonCPU instance
pub struct XenonCpuHandle(*mut c_void);

/// CPU execution results from C++
#[repr(C)]
pub struct XenonExecutionResult {
    pub instructions_executed: u64,
    pub cycles_elapsed: u64,
    pub exception_occurred: bool,
    pub exception_code: u32,
    pub pc: u64,
    pub lr: u64,
}

/// CPU register state for interfacing
#[repr(C)]
pub struct XenonRegisterState {
    pub gpr: [u64; 32],
    pub fpr: [f64; 32],
    pub pc: u64,
    pub lr: u64,
    pub ctr: u64,
    pub cr: u32,
    pub xer: u64,
    pub msr: u32,
}

extern "C" {
    /// Create new Xenon CPU instance
    fn xenon_cpu_create() -> *mut c_void;
    
    /// Destroy Xenon CPU instance
    fn xenon_cpu_destroy(cpu: *mut c_void);
    
    /// Reset CPU to initial state
    fn xenon_cpu_reset(cpu: *mut c_void) -> c_int;
    
    /// Load program into CPU memory
    fn xenon_cpu_load_program(cpu: *mut c_void, data: *const u8, size: usize, base_addr: u64) -> c_int;
    
    /// Execute instructions for specified cycles
    fn xenon_cpu_execute(cpu: *mut c_void, max_cycles: u64, result: *mut XenonExecutionResult) -> c_int;
    
    /// Execute single instruction
    fn xenon_cpu_step(cpu: *mut c_void, result: *mut XenonExecutionResult) -> c_int;
    
    /// Get CPU register state
    fn xenon_cpu_get_registers(cpu: *mut c_void, registers: *mut XenonRegisterState) -> c_int;
    
    /// Set CPU register state
    fn xenon_cpu_set_registers(cpu: *mut c_void, registers: *const XenonRegisterState) -> c_int;
    
    /// Read memory from CPU
    fn xenon_cpu_read_memory(cpu: *mut c_void, addr: u64, buffer: *mut u8, size: usize) -> c_int;
    
    /// Write memory to CPU
    fn xenon_cpu_write_memory(cpu: *mut c_void, addr: u64, data: *const u8, size: usize) -> c_int;
    
    /// Get CPU status string
    fn xenon_cpu_get_status(cpu: *mut c_void, buffer: *mut c_char, buffer_size: usize) -> c_int;
}

impl XenonCpuHandle {
    /// Create new Xenon CPU instance
    pub fn new() -> EmulatorResult<Self> {
        let handle = unsafe { xenon_cpu_create() };
        if handle.is_null() {
            return Err(EmulatorError::CpuError("Failed to create Xenon CPU".to_string()));
        }
        Ok(XenonCpuHandle(handle))
    }
    
    /// Reset CPU to initial state
    pub fn reset(&mut self) -> EmulatorResult<()> {
        let result = unsafe { xenon_cpu_reset(self.0) };
        if result != 0 {
            return Err(EmulatorError::CpuError("Failed to reset Xenon CPU".to_string()));
        }
        Ok(())
    }
    
    /// Load program into CPU memory
    pub fn load_program(&mut self, data: &[u8], base_addr: u64) -> EmulatorResult<()> {
        let result = unsafe { 
            xenon_cpu_load_program(self.0, data.as_ptr(), data.len(), base_addr) 
        };
        if result != 0 {
            return Err(EmulatorError::CpuError("Failed to load program into Xenon CPU".to_string()));
        }
        Ok(())
    }
    
    /// Execute instructions for specified cycles
    pub fn execute(&mut self, max_cycles: u64) -> EmulatorResult<XenonExecutionResult> {
        let mut result = XenonExecutionResult {
            instructions_executed: 0,
            cycles_elapsed: 0,
            exception_occurred: false,
            exception_code: 0,
            pc: 0,
            lr: 0,
        };
        
        let status = unsafe { xenon_cpu_execute(self.0, max_cycles, &mut result) };
        if status != 0 {
            return Err(EmulatorError::CpuError("Xenon CPU execution failed".to_string()));
        }
        
        Ok(result)
    }
    
    /// Execute single instruction
    pub fn step(&mut self) -> EmulatorResult<XenonExecutionResult> {
        let mut result = XenonExecutionResult {
            instructions_executed: 0,
            cycles_elapsed: 0,
            exception_occurred: false,
            exception_code: 0,
            pc: 0,
            lr: 0,
        };
        
        let status = unsafe { xenon_cpu_step(self.0, &mut result) };
        if status != 0 {
            return Err(EmulatorError::CpuError("Xenon CPU step failed".to_string()));
        }
        
        Ok(result)
    }
    
    /// Get CPU register state
    pub fn get_registers(&self) -> EmulatorResult<XenonRegisterState> {
        let mut registers = XenonRegisterState {
            gpr: [0; 32],
            fpr: [0.0; 32],
            pc: 0,
            lr: 0,
            ctr: 0,
            cr: 0,
            xer: 0,
            msr: 0,
        };
        
        let result = unsafe { xenon_cpu_get_registers(self.0, &mut registers) };
        if result != 0 {
            return Err(EmulatorError::CpuError("Failed to get Xenon CPU registers".to_string()));
        }
        
        Ok(registers)
    }
    
    /// Set CPU register state
    pub fn set_registers(&mut self, registers: &XenonRegisterState) -> EmulatorResult<()> {
        let result = unsafe { xenon_cpu_set_registers(self.0, registers) };
        if result != 0 {
            return Err(EmulatorError::CpuError("Failed to set Xenon CPU registers".to_string()));
        }
        Ok(())
    }
    
    /// Read memory from CPU
    pub fn read_memory(&self, addr: u64, size: usize) -> EmulatorResult<Vec<u8>> {
        let mut buffer = vec![0u8; size];
        let result = unsafe { 
            xenon_cpu_read_memory(self.0, addr, buffer.as_mut_ptr(), size) 
        };
        if result != 0 {
            return Err(EmulatorError::CpuError("Failed to read Xenon CPU memory".to_string()));
        }
        Ok(buffer)
    }
    
    /// Write memory to CPU
    pub fn write_memory(&mut self, addr: u64, data: &[u8]) -> EmulatorResult<()> {
        let result = unsafe { 
            xenon_cpu_write_memory(self.0, addr, data.as_ptr(), data.len()) 
        };
        if result != 0 {
            return Err(EmulatorError::CpuError("Failed to write Xenon CPU memory".to_string()));
        }
        Ok(())
    }
    
    /// Get CPU status information
    pub fn get_status(&self) -> EmulatorResult<String> {
        let mut buffer = vec![0u8; 1024];
        let result = unsafe { 
            xenon_cpu_get_status(self.0, buffer.as_mut_ptr() as *mut c_char, buffer.len()) 
        };
        if result != 0 {
            return Err(EmulatorError::CpuError("Failed to get Xenon CPU status".to_string()));
        }
        
        // Convert C string to Rust string
        let cstr = unsafe { std::ffi::CStr::from_ptr(buffer.as_ptr() as *const c_char) };
        Ok(cstr.to_string_lossy().to_string())
    }
}

impl Drop for XenonCpuHandle {
    fn drop(&mut self) {
        if !self.0.is_null() {
            unsafe { xenon_cpu_destroy(self.0) };
        }
    }
}

unsafe impl Send for XenonCpuHandle {}
unsafe impl Sync for XenonCpuHandle {} 