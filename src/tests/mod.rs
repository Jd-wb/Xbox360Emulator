//! # Aurora Emulator Tests
//! 
//! Test modules for emulator components

pub mod simple_cpu_test;
pub mod kernel_test;
pub mod aurora_real_test;
#[cfg(test)]
pub mod pipeline_smoke_test;

pub use simple_cpu_test::test_basic_cpu;
pub use kernel_test::test_kernel_syscalls;
pub use aurora_real_test::{test_real_aurora_xex, test_aurora_auto_detect}; 