//! # Aurora Emulator
//! 
//! Xbox 360 Aurora Dashboard Emulator
//! 
//! This emulator provides:
//! - XEX file parsing and execution
//! - PowerPC CPU interpretation/JIT compilation  
//! - Xbox 360 system call emulation
//! - Graphics rendering via SDL2
//! - Aurora dashboard asset extraction and display

pub mod cpu;
pub mod gpu;
pub mod xex;
pub mod memory;
pub mod kernel;
pub mod io;
pub mod utils;
pub mod emulator;
pub mod tests;

// Re-export main modules
pub use emulator::Emulator;
pub use cpu::PowerPCCpu;
pub use gpu::XenosGpu;
pub use memory::MemoryManager;
pub use kernel::KernelRegistry;
pub use xex::XexFile;
pub use error::EmulatorError;

/// Xbox 360 specific constants
pub mod xbox360 {
    /// System memory region base
    pub const SYSTEM_BASE: u32 = 0x8000_0000;
    
    /// Aurora stack pointer
    pub const AURORA_STACK_BASE: u32 = 0x8FFF_F000;
    
    /// Aurora stack size (16MB)
    pub const AURORA_STACK_SIZE: u32 = 16 * 1024 * 1024;
    
    /// Aurora heap base 
    pub const AURORA_HEAP_BASE: u32 = SYSTEM_BASE;
    
    /// Aurora heap size (512MB)
    pub const AURORA_HEAP_SIZE: u32 = 512 * 1024 * 1024;
    
    /// CPU specifications
    pub const CPU_CORES: u8 = 3;
    pub const CPU_FREQUENCY: u32 = 3_200_000_000; // 3.2 GHz
    pub const L2_CACHE_SIZE: u32 = 1024 * 1024;   // 1MB shared L2
    
    /// Graphics specifications  
    pub const GPU_FREQUENCY: u32 = 500_000_000;   // 500 MHz
    pub const EDRAM_SIZE: u32 = 10 * 1024 * 1024; // 10MB eDRAM
    pub const SHADER_CORES: u8 = 48;              // 48 unified shaders
}

/// Error types used throughout the emulator
pub mod error {
    use thiserror::Error;
    
    #[derive(Error, Debug)]
    pub enum EmulatorError {
        #[error("XEX parsing error: {0}")]
        XexError(String),
        
        #[error("Invalid XEX file: {0}")]
        InvalidXex(String),
        
        #[error("CPU execution error: {0}")]
        CpuError(String),
        
        #[error("Memory error: {0}")]
        MemoryError(String),
        
        #[error("GPU error: {0}")]
        GpuError(String),
        
        #[error("System call error: {0}")]
        SyscallError(String),
        
        #[error("IO error: {0}")]
        IoError(#[from] std::io::Error),
        
        #[error("Import resolution error: {0}")]
        ImportError(String),
        
        #[error("Asset extraction error: {0}")]
        AssetError(String),
        
        #[error("Other error: {0}")]
        Other(String),
        
        #[error("Anyhow error: {0}")]
        AnyhowError(#[from] anyhow::Error),
    }
    
    pub type Result<T> = std::result::Result<T, EmulatorError>;
} 