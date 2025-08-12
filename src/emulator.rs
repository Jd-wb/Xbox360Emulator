//! # Aurora Emulator Core
//! 
//! Main emulator orchestration and coordination

use anyhow::Result;
use log::{info, warn, error, debug};

use crate::cpu::{PowerPCCpu, CpuMode};
use crate::gpu::XenosGpu;
use crate::kernel::KernelRegistry;
use crate::memory::MemoryManager;
use crate::xex::{XexFile, imports::ImportResolver, execution::XexExecutionContext};
use crate::xbox360;

/// Main emulator state
pub struct Emulator {
    /// CPU emulation
    cpu: PowerPCCpu,
    
    /// GPU emulation
    gpu: XenosGpu,
    
    /// Memory management
    memory: MemoryManager,
    
    /// System call handler
    syscall_handler: KernelRegistry,
    
    /// Import resolver for system libraries
    import_resolver: ImportResolver,
    
    /// Currently loaded XEX
    loaded_xex: Option<XexFile>,
    
    /// XEX execution context for game running
    execution_context: Option<XexExecutionContext>,
    
    /// Emulator configuration
    debug_mode: bool,
    interpreter_mode: bool,
    
    /// Execution state
    running: bool,
    
    /// Game-specific optimizations
    game_optimizations: bool,
}

impl Emulator {
    /// Create new emulator instance
    pub fn new(debug_mode: bool, interpreter_mode: bool) -> Result<Self> {
        info!("Creating Aurora Emulator instance");
        info!("  Debug mode: {}", debug_mode);
        info!("  Interpreter mode: {}", interpreter_mode);
        
        // Initialize CPU
        let cpu_mode = if interpreter_mode {
            CpuMode::Interpreter
        } else {
            #[cfg(feature = "xenon-cpu")]
            { CpuMode::Xenon }
            #[cfg(not(feature = "xenon-cpu"))]
            { CpuMode::Interpreter }
        };
        
        let cpu = PowerPCCpu::new(cpu_mode)?;
        
        // Initialize GPU
        let gpu = XenosGpu::new();
        
        // Initialize memory manager
        let memory = MemoryManager::new()?;
        
        // Initialize system call handler
        let syscall_handler = KernelRegistry::new();
        
        Ok(Emulator {
            cpu,
            gpu,
            memory,
            syscall_handler,
            import_resolver: ImportResolver::new(),
            loaded_xex: None,
            execution_context: None,
            debug_mode,
            interpreter_mode,
            running: false,
            game_optimizations: false,
        })
    }
    
    /// Run High-Level Emulation (HLE) Aurora dashboard without executing XEX code
    pub fn run_hle_dashboard(&mut self) -> Result<()> {
        info!("Starting HLE Aurora dashboard (no XEX execution)");
        
        // Initialize imports and stubs so any jumps we simulate have targets
        self.import_resolver.initialize_system_libraries()?;
        self.import_resolver.install_stubs(&mut self.memory)?;

        // Set up typical Aurora environment (heap, GPU)
        self.setup_aurora_environment()?;
        
        // Setup GPU for Aurora HLE mode
        self.gpu.setup_for_game("aurora")?;

        info!("🎮 HLE Aurora dashboard ready");
        info!("📊 {}", self.gpu.get_stats_string());
        
        Ok(())
    }
    
    /// Load XEX file into emulator
    pub fn load_xex(&mut self, xex_file: XexFile) -> Result<()> {
        info!("Loading XEX: {}", xex_file.get_name());
        
        // Store XEX for later use
        self.loaded_xex = Some(xex_file.clone());
        
        // Create execution context for this XEX
        let mut context = XexExecutionContext::new(
            xex_file.clone(),
            self.debug_mode,
            self.interpreter_mode,
        )?;
        
        // Prepare the execution context
        context.prepare_execution()?;
        
        // Store the execution context
        self.execution_context = Some(context);
        
        // Set up Aurora-specific environment
        self.setup_aurora_environment()?;
        
        // Enable game optimizations if this looks like a game
        if self.is_game_xex(&xex_file) {
            self.enable_game_optimizations()?;
        }
        
        info!("✅ XEX loaded successfully");
        info!("📊 {}", self.gpu.get_stats_string());
        
        Ok(())
    }
    
    /// Execute loaded XEX file using the execution engine
    pub fn execute_xex(&mut self) -> Result<()> {
        info!("Executing XEX using execution engine...");
        
        if self.execution_context.is_none() {
            return Err(anyhow::anyhow!("No XEX execution context available"));
        }
        
        let context = self.execution_context.as_mut().unwrap();
        
        // Start execution
        self.running = true;
        let result = context.execute(1000); // Execute up to 1000 instructions
        self.running = false;
        
        match result {
            Ok(instruction_count) => {
                info!("Execution completed: {} instructions", instruction_count);
                info!("📊 {}", self.gpu.get_stats_string());
                Ok(())
            }
            Err(e) => {
                error!("Execution failed: {}", e);
                Err(anyhow::anyhow!("XEX execution failed: {}", e))
            }
        }
    }
    
    /// Check if XEX is a game (vs system app)
    fn is_game_xex(&self, xex: &XexFile) -> bool {
        let name = xex.get_name().to_lowercase();
        
        // Common game indicators
        name.contains("game") || 
        name.contains("demo") || 
        name.contains("test") ||
        name.contains("xbox") ||
        name.contains("360") ||
        // Check for common game file patterns
        xex.get_image_size() > 1024 * 1024 // Games are usually >1MB
    }
    
    /// Enable game-specific optimizations
    fn enable_game_optimizations(&mut self) -> Result<()> {
        info!("🎮 Enabling game-specific optimizations");
        
        self.game_optimizations = true;
        
        // Enable GPU optimizations for games
        self.gpu.enable_cod_optimizations();
        
        // Set up game-specific memory regions
        self.setup_game_memory()?;
        
        // Configure CPU for game execution
        self.cpu.set_optimization_level(2); // High optimization for games
        
        info!("✅ Game optimizations enabled");
        Ok(())
    }
    
    /// Set up game-specific memory layout
    fn setup_game_memory(&mut self) -> Result<()> {
        info!("🔧 Setting up game memory layout");
        
        // Check if memory regions are already allocated to avoid conflicts
        let game_heap_base = 0x8C100000; // Add 1MB gap to avoid overlap with Aurora heap
        let game_heap_size = 128 * 1024 * 1024; // 128MB for games
        
        // Only allocate if not already allocated
        if !self.memory.is_region_allocated(game_heap_base, game_heap_size) {
            self.memory.allocate_virtual_memory(game_heap_base, game_heap_size as usize)?;
            self.memory.set_memory_protection(
                game_heap_base, 
                game_heap_size as usize, 
                crate::memory::MemoryProtection::ReadWrite
            )?;
        }
        
        // Game stack (larger than Aurora)
        let game_stack_base = 0x94000000; // Move to higher address to avoid overlap
        let game_stack_size = 32 * 1024 * 1024; // 32MB for games
        
        if !self.memory.is_region_allocated(game_stack_base, game_stack_size) {
            self.memory.allocate_virtual_memory(game_stack_base, game_stack_size as usize)?;
            self.memory.set_memory_protection(
                game_stack_base, 
                game_stack_size as usize, 
                crate::memory::MemoryProtection::ReadWrite
            )?;
        }
        
        // Game texture memory
        let texture_base = 0x82000000;
        let texture_size = 64 * 1024 * 1024; // 64MB for textures
        
        if !self.memory.is_region_allocated(texture_base, texture_size) {
            self.memory.allocate_virtual_memory(texture_base, texture_size as usize)?;
            self.memory.set_memory_protection(
                texture_base, 
                texture_size as usize, 
                crate::memory::MemoryProtection::ReadWrite
            )?;
        }
        
        info!("✅ Game memory layout configured");
        Ok(())
    }
    
    /// Set up Xbox 360 Aurora environment
    fn setup_aurora_environment(&mut self) -> Result<()> {
        info!("🔧 Setting up Xbox 360 Aurora environment");
        
        // Allocate heap space (avoiding XEX region) - only if not already allocated
        let heap_base = 0x88000000; // Move heap further to avoid overlap with game memory
        let heap_size = 64 * 1024 * 1024; // Reduce to 64MB instead of 512MB
        if !self.memory.is_region_allocated(heap_base, heap_size) {
            self.memory.map_region(
                heap_base,
                heap_size,
                crate::memory::MemoryFlags::READ | crate::memory::MemoryFlags::WRITE
            )?;
        }
        
        // Allocate stack space - only if not already allocated
        let stack_base = xbox360::AURORA_STACK_BASE - xbox360::AURORA_STACK_SIZE;
        if !self.memory.is_region_allocated(stack_base, xbox360::AURORA_STACK_SIZE) {
            self.memory.map_region(
                stack_base,
                xbox360::AURORA_STACK_SIZE,
                crate::memory::MemoryFlags::READ | crate::memory::MemoryFlags::WRITE
            )?;
        }
        
        // Set up GPU framebuffer (avoiding XEX region) - only if not already allocated
        let framebuffer_base = 0x81000000; // Framebuffer address (moved to avoid XEX overlap)
        let framebuffer_size = 16 * 1024 * 1024; // 16MB
        if !self.memory.is_region_allocated(framebuffer_base, framebuffer_size) {
            self.memory.map_region(
                framebuffer_base,
                framebuffer_size,
                crate::memory::MemoryFlags::READ | crate::memory::MemoryFlags::WRITE
            )?;
        }
        
        info!("✅ Xbox 360 environment setup complete");
        Ok(())
    }
    
    /// Start emulation with enhanced game support
    pub fn run(&mut self) -> Result<()> {
        if self.execution_context.is_none() {
            return Err(anyhow::anyhow!("No XEX execution context available"));
        }
        
        info!("Starting Aurora emulation with game support");
        self.running = true;
        
        // Use the execution context for running
        let context = self.execution_context.as_mut().unwrap();
        
        // Run the game
        let result = context.run();
        self.running = false;
        
        match result {
            Ok(instruction_count) => {
                info!("Game execution completed: {} instructions", instruction_count);
                Ok(())
            }
            Err(e) => {
                error!("Game execution failed: {}", e);
                Err(anyhow::anyhow!("Game execution failed: {}", e))
            }
        }
    }
    
    /// Print current CPU state for debugging
    fn print_cpu_state(&self) -> Result<()> {
        if self.debug_mode {
            info!("CPU State:");
            info!("  PC: 0x{:08X}", self.cpu.get_pc());
            info!("  LR: 0x{:08X}", self.cpu.get_lr());
            info!("  SP: 0x{:08X}", self.cpu.get_sp());
            info!("  R2: 0x{:08X}", self.cpu.get_gpr(2));
            info!("  R3: 0x{:08X}", self.cpu.get_gpr(3));
        }
        Ok(())
    }
    
    /// Stop emulation
    pub fn stop(&mut self) {
        info!("Stopping Aurora emulator");
        self.running = false;
    }
    
    /// Check if emulator is running
    pub fn is_running(&self) -> bool {
        self.running
    }
    
    /// Run boot-to-frame test (for debugging)
    pub fn run_boot_to_frame(&mut self) -> Result<()> {
        info!("Running boot-to-frame test");
        
        // Set up basic environment
        self.setup_aurora_environment()?;
        
        // Initialize GPU
        self.gpu.setup_for_game("boot_test")?;
        
        // Create a simple test pattern
        self.gpu.create_test_pattern()?;
        
        // Present the frame
        self.gpu.present()?;
        
        info!("✅ Boot-to-frame test completed");
        Ok(())
    }
    
    /// Get emulator statistics
    pub fn get_stats(&self) -> String {
        let mut stats = String::new();
        
        stats.push_str(&format!("CPU: {} instructions\n", self.cpu.get_instruction_count()));
        stats.push_str(&format!("GPU: {}\n", self.gpu.get_stats_string()));
        stats.push_str(&format!("Memory: {}\n", self.memory.get_stats()));
        stats.push_str(&format!("Running: {}\n", self.running));
        stats.push_str(&format!("Game optimizations: {}", self.game_optimizations));
        
        stats
    }
} 

/// Find a byte signature in a buffer starting from offset
fn find_signature(haystack: &[u8], needle: &[u8], start: usize) -> Option<usize> {
    if needle.is_empty() || haystack.len() < needle.len() || start >= haystack.len() { return None; }
    haystack[start..]
        .windows(needle.len())
        .position(|w| w == needle)
        .map(|i| start + i)
} 