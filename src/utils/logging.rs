//! # Logging Utilities
//! 
//! Enhanced logging for emulator debugging

use log::{debug, info};

/// Initialize emulator logging with proper formatting
pub fn init_emulator_logging() {
    env_logger::Builder::from_default_env()
        .filter_level(log::LevelFilter::Info)
        .format_timestamp_secs()
        .init();
    
    info!("Aurora Emulator logging initialized");
}

/// Initialize debug logging with verbose output
pub fn init_debug_logging() {
    env_logger::Builder::from_default_env()
        .filter_level(log::LevelFilter::Debug)
        .format_timestamp_secs()
        .init();
    
    info!("Aurora Emulator debug logging initialized");
}

/// Log XEX parsing progress
pub fn log_xex_parsing(stage: &str, details: &str) {
    debug!("[XEX Parser] {}: {}", stage, details);
}

/// Log CPU execution
pub fn log_cpu_execution(pc: u32, instruction: &str) {
    debug!("[CPU] PC=0x{:08X}: {}", pc, instruction);
}

/// Log system call
pub fn log_syscall(id: u32, name: &str) {
    debug!("[SYSCALL] {} ({})", name, id);
} 