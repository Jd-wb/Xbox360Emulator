//! # XEX Execution Engine
//! 
//! Handles execution of Xbox 360 XEX files with proper memory management
//! and system call handling, similar to Xenia's approach

use anyhow::{Result, Context, bail};
use log::{debug, info, warn, error};
use std::collections::HashMap;

use crate::error::{EmulatorError, Result as EmulatorResult};
use crate::memory::MemoryManager;
use crate::cpu::PowerPCCpu;
use crate::kernel::KernelRegistry;
use crate::xex::{XexFile, imports::ImportResolver};
use crate::xex::header::XexHeader;

/// XEX execution context and state
#[derive(Debug)]
pub struct XexExecutionContext {
    /// The XEX file being executed
    pub xex_file: XexFile,
    
    /// Memory manager for the execution
    pub memory: MemoryManager,
    
    /// CPU state during execution
    pub cpu: PowerPCCpu,
    
    /// Kernel registry for system calls
    pub kernel: KernelRegistry,
    
    /// Import resolver for dynamic linking
    pub imports: ImportResolver,
    
    /// Execution state
    pub entry_point: u32,
    pub image_base: u32,
    pub image_size: u32,
    
    /// Memory regions mapped for this XEX
    pub mapped_regions: HashMap<u32, u32>, // virtual_addr -> size
    
    /// Execution statistics
    pub instructions_executed: u64,
    pub system_calls_made: u64,
    pub memory_allocations: u64,
}

impl XexExecutionContext {
    /// Create new execution context for a XEX file
    pub fn new(xex_file: XexFile, debug_mode: bool, interpreter_mode: bool) -> EmulatorResult<Self> {
        info!("Creating XEX execution context for: {}", xex_file.get_name());
        
        // Initialize memory manager
        let memory = MemoryManager::new()?;
        
        // Initialize CPU
        let cpu = PowerPCCpu::new(if interpreter_mode { 
            crate::cpu::CpuMode::Interpreter 
        } else { 
            crate::cpu::CpuMode::Xenon 
        })?;
        
        // Initialize kernel registry
        let kernel = KernelRegistry::new();
        
        // Initialize import resolver
        let imports = ImportResolver::new();
        
        // Get XEX metadata
        let entry_point = xex_file.get_entry_point()
            .ok_or_else(|| EmulatorError::InvalidXex("No entry point found".to_string()))?;
        let image_base = xex_file.get_image_base()
            .ok_or_else(|| EmulatorError::InvalidXex("No image base found".to_string()))?;
        let image_size = xex_file.get_image_size();
        
        info!("XEX Execution Context:");
        info!("  Entry Point: 0x{:08X}", entry_point);
        info!("  Image Base: 0x{:08X}", image_base);
        info!("  Image Size: {} bytes", image_size);
        
        Ok(XexExecutionContext {
            xex_file,
            memory,
            cpu,
            kernel,
            imports,
            entry_point,
            image_base,
            image_size,
            mapped_regions: HashMap::new(),
            instructions_executed: 0,
            system_calls_made: 0,
            memory_allocations: 0,
        })
    }
    
    /// Prepare the execution environment
    pub fn prepare_execution(&mut self) -> EmulatorResult<()> {
        info!("Preparing XEX execution environment...");
        
        // Map the XEX image into memory
        self.map_xex_image()?;
        
        // Set up import stubs
        self.setup_import_stubs()?;
        
        // Initialize CPU state
        self.initialize_cpu_state()?;
        
        // Set up initial stack
        self.setup_stack()?;
        
        info!("Execution environment prepared successfully");
        Ok(())
    }
    
    /// Map the XEX image into virtual memory
    fn map_xex_image(&mut self) -> EmulatorResult<()> {
        info!("Mapping XEX image into memory...");
        
        let pe_data = self.xex_file.get_executable_data()?;
        let image_base = self.image_base;
        let image_size = self.image_size as usize;
        
        // Allocate virtual memory for the image
        self.memory.allocate_virtual_memory(image_base, image_size)?;
        
        // Write the PE data to memory
        self.memory.write_memory(image_base, &pe_data)?;
        
        // Mark as executable
        self.memory.set_memory_protection(image_base, image_size, crate::memory::MemoryProtection::ExecuteRead)?;
        
        // Record the mapped region
        self.mapped_regions.insert(image_base, image_size as u32);
        
        info!("Mapped XEX image: 0x{:08X} - 0x{:08X} ({} bytes)", 
              image_base, image_base + image_size as u32, image_size);
        
        Ok(())
    }
    
    /// Set up import stubs for system libraries
    fn setup_import_stubs(&mut self) -> EmulatorResult<()> {
        info!("Setting up import stubs...");
        
        // Initialize system libraries
        self.imports.initialize_system_libraries()?;
        
        // Install stubs in memory
        self.imports.install_stubs(&mut self.memory)?;
        
        info!("Import stubs installed successfully");
        Ok(())
    }
    
    /// Initialize CPU state for execution
    fn initialize_cpu_state(&mut self) -> EmulatorResult<()> {
        info!("Initializing CPU state...");
        
        // Set entry point
        self.cpu.set_entry_point(self.entry_point)?;
        
        // Set up initial registers
        self.cpu.set_stack_pointer(0x8FFF0000)?; // Xbox 360 default stack
        
        // Set R2 (TOC pointer) if available
        if let Some(toc) = self.xex_file.get_toc_pointer() {
            self.cpu.set_r2(toc);
        }
        
        // Set R13 (small data pointer) to a reasonable value
        self.cpu.set_gpr(13, 0x8FFF1000);
        
        info!("CPU state initialized: PC=0x{:08X}, SP=0x{:08X}", 
              self.cpu.get_pc(), self.cpu.get_gpr(1));
        
        Ok(())
    }
    
    /// Set up initial stack
    fn setup_stack(&mut self) -> EmulatorResult<()> {
        let stack_base = 0x8FFF0000;
        let stack_size = 1024 * 1024; // 1MB stack
        
        // Allocate stack memory
        self.memory.allocate_virtual_memory(stack_base, stack_size)?;
        
        // Set memory protection to read/write
        self.memory.set_memory_protection(stack_base, stack_size, crate::memory::MemoryProtection::ReadWrite)?;
        
        info!("Stack initialized: 0x{:08X} - 0x{:08X} ({} bytes)", 
              stack_base, stack_base + stack_size as u32, stack_size);
        
        Ok(())
    }
    
    /// Execute the XEX file
    pub fn execute(&mut self, max_instructions: u64) -> EmulatorResult<u64> {
        info!("Starting XEX execution...");
        
        // Execute until completion or limit reached
        let instructions_executed = self.cpu.execute(max_instructions, &mut self.memory, &mut self.kernel)?;
        
        self.instructions_executed = instructions_executed;
        
        info!("XEX execution completed: {} instructions executed", instructions_executed);
        
        Ok(instructions_executed)
    }

    /// Run the XEX with default settings
    pub fn run(&mut self) -> EmulatorResult<u64> {
        self.prepare_execution()?;
        self.execute(1000) // Default to 1000 instructions
    }
    
    /// Step through execution (single instruction)
    pub fn step(&mut self) -> EmulatorResult<bool> {
        let should_continue = self.cpu.step(&mut self.memory, &mut self.kernel)?;
        
        if should_continue {
            self.instructions_executed += 1;
        }
        
        Ok(should_continue)
    }
    
    /// Get execution statistics
    pub fn get_stats(&self) -> String {
        format!(
            "XEX Execution Stats:\n\
             Instructions Executed: {}\n\
             System Calls Made: {}\n\
             Memory Allocations: {}\n\
             Mapped Regions: {}\n\
             CPU Mode: {:?}\n\
             Current PC: 0x{:08X}",
            self.instructions_executed,
            self.system_calls_made,
            self.memory_allocations,
            self.mapped_regions.len(),
            self.cpu.get_mode(),
            self.cpu.get_pc()
        )
    }
    
    /// Handle memory access violations
    pub fn handle_memory_violation(&mut self, address: u32, access_type: &str) -> EmulatorResult<()> {
        warn!("Memory access violation: {} at address 0x{:08X}", access_type, address);
        
        // Check if this is a lazy-loaded import
        if let Some(import_info) = self.imports.find_import_by_address(address) {
            if let Some(name) = &import_info.name {
                info!("Lazy loading import: {}", name);
            } else {
                info!("Lazy loading import: unknown");
            }
            self.imports.resolve_lazy_import(address, &mut self.memory)?;
            return Ok(());
        }
        
        // Check if this is a new memory region that needs allocation
        if self.should_allocate_memory_region(address) {
            info!("Auto-allocating memory region at 0x{:08X}", address);
            self.auto_allocate_memory_region(address)?;
            return Ok(());
        }
        
        // If we can't handle it, return an error
        return Err(EmulatorError::Other(format!("Unhandled memory access violation: {} at 0x{:08X}", access_type, address)));
    }
    
    /// Determine if a memory region should be auto-allocated
    fn should_allocate_memory_region(&self, address: u32) -> bool {
        // Common Xbox 360 memory regions that games expect to exist
        let common_regions = [
            (0x80000000, 0x10000000), // User space
            (0x90000000, 0x10000000), // Extended user space
            (0xC0000000, 0x20000),    // GPU registers
            (0xD0000000, 0x10000000), // GPU memory
        ];
        
        for (start, size) in &common_regions {
            if address >= *start && address < *start + *size {
                return true;
            }
        }
        
        false
    }
    
    /// Auto-allocate a memory region
    fn auto_allocate_memory_region(&mut self, address: u32) -> EmulatorResult<()> {
        // Round down to page boundary
        let page_size = 4096;
        let aligned_address = address & !(page_size - 1);
        let size = page_size;
        
        // Allocate the memory
        self.memory.allocate_virtual_memory(aligned_address, size as usize)?;
        
        // Set to read/write initially
        self.memory.set_memory_protection(aligned_address, size as usize, crate::memory::MemoryProtection::ReadWrite)?;
        
        // Record the region
        self.mapped_regions.insert(aligned_address, size as u32);
        
        info!("Auto-allocated memory region: 0x{:08X} - 0x{:08X} ({} bytes)", 
              aligned_address, aligned_address + size, size);
        
        Ok(())
    }
    
    /// Clean up execution context
    pub fn cleanup(&mut self) -> EmulatorResult<()> {
        info!("Cleaning up XEX execution context...");
        
        // Clean up mapped regions
        for (address, size) in &self.mapped_regions {
            if let Err(e) = self.memory.free_virtual_memory(*address, *size as usize) {
                warn!("Failed to free memory region 0x{:08X}: {}", address, e);
            }
        }
        
        self.mapped_regions.clear();
        
        info!("XEX execution context cleaned up");
        Ok(())
    }
} 