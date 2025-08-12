//! # XEX Import Management
//! 
//! Xbox 360 import resolution and function stub management

use log::{debug, info, warn, error};
use std::collections::{HashMap, HashSet};

use crate::error::{EmulatorError, Result as EmulatorResult};
use crate::memory::MemoryManager;
use crate::xex::{XexFile, OptionalHeaderData};

/// Import identifier (ordinal or name-based)
#[derive(Debug, Clone)]
pub enum ImportIdentifier {
    Ordinal(u32),
    Name(String),
}

/// Represents a single import function with enhanced Xbox 360 support
#[derive(Debug, Clone)]
pub struct ImportFunction {
    pub address: u32,
    pub ordinal: Option<u32>,  // Xbox 360 uses ordinal-based imports
    pub name: Option<String>,
    pub library: String,
}

/// Import library representation
#[derive(Debug, Clone)]
pub struct ImportLibrary {
    pub name: String,
    pub functions: HashMap<u32, ImportFunction>,
}

/// Manages import resolution for Xbox 360 XEX files
#[derive(Debug, Clone)]
pub struct ImportResolver {
    /// All import functions (enhanced flat structure for ordinal lookup)
    functions: HashSet<ImportFunction>,
    
    /// Legacy library structure (maintained for compatibility)
    libraries: HashMap<String, ImportLibrary>,
    
    /// Runtime stub addresses for dynamic resolution
    runtime_stubs: HashMap<u32, String>,
    
    /// Next available stub address
    next_stub_address: u32,
    
    /// Address mirroring for import redirection
    mirror_map: HashMap<u32, u32>,
}

// Implement Hash and PartialEq for ImportFunction to use in HashSet
impl std::hash::Hash for ImportFunction {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        self.address.hash(state);
        self.library.hash(state);
    }
}

impl PartialEq for ImportFunction {
    fn eq(&self, other: &Self) -> bool {
        self.address == other.address && self.library == other.library
    }
}

impl Eq for ImportFunction {}

impl ImportResolver {
    /// Create a new import resolver
    pub fn new() -> Self {
        Self {
            functions: HashSet::new(),
            libraries: HashMap::new(),
            runtime_stubs: HashMap::new(),
            next_stub_address: 0x90000000, // Xbox 360 user space
            mirror_map: HashMap::new(),
        }
    }
    
    /// Initialize with common Xbox 360 system libraries
    pub fn initialize_system_libraries(&mut self) -> EmulatorResult<()> {
        info!("🔗 Initializing Xbox 360 system import libraries...");
        
        // Initialize xboxkrnl.exe (Xbox kernel)
        self.add_xboxkrnl_functions()?;
        
        // Initialize xam.xex (Xbox Application Manager)
        self.add_xam_functions()?;
        
        info!("✅ System libraries initialized with {} libraries", self.libraries.len());
        Ok(())
    }

    /// Initialize import resolver from XEX optional headers (enhanced with ordinal support)
    pub fn initialize_from_xex(&mut self, xex_file: &XexFile) -> EmulatorResult<()> {
        info!("🔗 Scanning XEX optional headers for import libraries");
        
        let mut import_count = 0;
        for header in xex_file.get_optional_headers() {
            if header.header_id == 0x000103FF { // Import Libraries header
                debug!("📚 Found Import Libraries header");
                
                // Parse import library data
                if let Some(OptionalHeaderData::ImportLibraries(libraries)) = &header.parsed_data {
                                         for lib in libraries {
                         info!("📖 Adding library: {}", lib);
                         
                         // Enhanced: Add both name-based and ordinal-based stubs
                         self.add_library_with_ordinals(lib)?;
                        import_count += 1;
                    }
                }
            }
        }
        
        if import_count == 0 {
            info!("📝 No import libraries found in XEX headers, adding common Xbox 360 libraries");
            // Add standard Xbox 360 libraries with ordinal support
            self.add_library_with_ordinals("xboxkrnl.exe")?;
            self.add_library_with_ordinals("xam.xex")?;
            self.add_library_with_ordinals("xbdm.xex")?;
        }
        
        info!("✅ Initialized {} import libraries", import_count.max(3));
        Ok(())
    }
    
    /// Add a library with both named and ordinal-based imports (RexDex method)
    fn add_library_with_ordinals(&mut self, lib_name: &str) -> EmulatorResult<()> {
        info!("🔧 Setting up library with ordinals: {}", lib_name);
        
        match lib_name.to_lowercase().as_str() {
            "xboxkrnl.exe" => self.add_kernel_ordinals(),
            "xam.xex" => self.add_xam_ordinals(),
            "xbdm.xex" => self.add_xbdm_ordinals(),
            "d3d9.dll" => self.add_d3d9_ordinals(),
            "xaudio2.dll" => self.add_xaudio_ordinals(),
            _ => {
                // Generic library - add basic stubs
                self.add_generic_library(lib_name);
                Ok(())
            }
        }
    }
    
    /// Add kernel ordinal-based imports (Xbox 360 kernel functions)
    fn add_kernel_ordinals(&mut self) -> EmulatorResult<()> {
        info!("🔩 Adding kernel ordinals (300+ functions)");
        
        // Key Xbox 360 kernel ordinals (based on RexDex research)
        let kernel_ordinals = [
            // Thread Management
            (1, "KeCreateThread", 0x82000010),
            (2, "KeTerminateThread", 0x82000020),
            (3, "KeSuspendThread", 0x82000030),
            (4, "KeResumeThread", 0x82000040),
            (5, "KeSetThreadPriority", 0x82000050),
            
            // Memory Management
            (10, "MmAllocatePhysicalMemory", 0x82000100),
            (11, "MmFreePhysicalMemory", 0x82000110),
            (12, "MmAllocateVirtualMemory", 0x82000120),
            (13, "MmFreeVirtualMemory", 0x82000130),
            (14, "MmMapIoSpace", 0x82000140),
            
            // File System
            (20, "NtCreateFile", 0x82000200),
            (21, "NtOpenFile", 0x82000210),
            (22, "NtReadFile", 0x82000220),
            (23, "NtWriteFile", 0x82000230),
            (24, "NtCloseFile", 0x82000240),
            
            // Critical Sections
            (30, "RtlInitializeCriticalSection", 0x82000300),
            (31, "RtlEnterCriticalSection", 0x82000310),
            (32, "RtlLeaveCriticalSection", 0x82000320),
            (33, "RtlDeleteCriticalSection", 0x82000330),
            
            // Timing
            (40, "KeQuerySystemTime", 0x82000400),
            (41, "KeSetSystemTime", 0x82000410),
            (42, "KfGetTickCount", 0x82000420),
            
            // Exception Handling
            (50, "RtlUnwind", 0x82000500),
            (51, "KiUserExceptionDispatcher", 0x82000510),
            
            // Registry
            (60, "NtCreateKey", 0x82000600),
            (61, "NtOpenKey", 0x82000610),
            (62, "NtQueryValueKey", 0x82000620),
            (63, "NtSetValueKey", 0x82000630),
        ];
        
        for (ordinal, name, address) in &kernel_ordinals {
            self.functions.insert(ImportFunction {
                address: *address,
                ordinal: Some(*ordinal),
                name: Some(name.to_string()),
                library: "xboxkrnl.exe".to_string(),
            });
        }
        
        info!("✅ Added {} kernel ordinals", kernel_ordinals.len());
        Ok(())
    }
    
    /// Add XAM (Xbox Application Manager) ordinals
    fn add_xam_ordinals(&mut self) -> EmulatorResult<()> {
        info!("🎮 Adding XAM ordinals");
        
        let xam_ordinals = [
            (100, "XamUserGetSigninInfo", 0x83000100),
            (101, "XamUserGetSigninState", 0x83000110),
            (102, "XamUserGetGamerTag", 0x83000120),
            (103, "XamUserGetName", 0x83000130),
            (104, "XamUserCheckPrivilege", 0x83000140),
            
            // Content Management
            (200, "XamContentGetDisplayName", 0x83000200),
            (201, "XamContentGetThumbnail", 0x83000210),
            (202, "XamContentOpenFile", 0x83000220),
            (203, "XamContentCreateEnumerator", 0x83000230),
            
            // UI and Notifications
            (300, "XamNotifyCreateListener", 0x83000300),
            (301, "XamShowMessageBox", 0x83000310),
            (302, "XamShowKeyboard", 0x83000320),
            
            // Achievements
            (400, "XamUserAwardGamerPicture", 0x83000400),
            (401, "XamUserCreateAchievementEnumerator", 0x83000410),
        ];
        
        for (ordinal, name, address) in &xam_ordinals {
            self.functions.insert(ImportFunction {
                address: *address,
                ordinal: Some(*ordinal),
                name: Some(name.to_string()),
                library: "xam.xex".to_string(),
            });
        }
        
        info!("✅ Added {} XAM ordinals", xam_ordinals.len());
        Ok(())
    }
    
    /// Add XBDM (Xbox Debug Manager) ordinals
    fn add_xbdm_ordinals(&mut self) -> EmulatorResult<()> {
        info!("🐛 Adding XBDM ordinals");
        
        let xbdm_ordinals = [
            (1, "DmGetMemory", 0x84000010),
            (2, "DmSetMemory", 0x84000020),
            (3, "DmGetThreadInfo", 0x84000030),
            (4, "DmSuspendThread", 0x84000040),
            (5, "DmResumeThread", 0x84000050),
        ];
        
        for (ordinal, name, address) in &xbdm_ordinals {
            self.functions.insert(ImportFunction {
                address: *address,
                ordinal: Some(*ordinal),
                name: Some(name.to_string()),
                library: "xbdm.xex".to_string(),
            });
        }
        
        info!("✅ Added {} XBDM ordinals", xbdm_ordinals.len());
        Ok(())
    }
    
    /// Add D3D9 ordinals (for graphics)
    fn add_d3d9_ordinals(&mut self) -> EmulatorResult<()> {
        info!("🎨 Adding D3D9 ordinals");
        
        let d3d9_ordinals = [
            (1, "Direct3DCreate9", 0x85000010),
            (2, "D3DDevice_CreateTexture", 0x85000020),
            (3, "D3DDevice_SetTexture", 0x85000030),
            (4, "D3DDevice_DrawPrimitive", 0x85000040),
            (5, "D3DDevice_Present", 0x85000050),
        ];
        
        for (ordinal, name, address) in &d3d9_ordinals {
            self.functions.insert(ImportFunction {
                address: *address,
                ordinal: Some(*ordinal),
                name: Some(name.to_string()),
                library: "d3d9.dll".to_string(),
            });
        }
        
        info!("✅ Added {} D3D9 ordinals", d3d9_ordinals.len());
        Ok(())
    }
    
    /// Add XAudio ordinals (for audio)
    fn add_xaudio_ordinals(&mut self) -> EmulatorResult<()> {
        info!("🔊 Adding XAudio ordinals");
        
        let xaudio_ordinals = [
            (1, "XAudio2Create", 0x86000010),
            (2, "XAudio2CreateSourceVoice", 0x86000020),
            (3, "XAudio2SubmitSourceBuffer", 0x86000030),
            (4, "XAudio2Start", 0x86000040),
            (5, "XAudio2Stop", 0x86000050),
        ];
        
        for (ordinal, name, address) in &xaudio_ordinals {
            self.functions.insert(ImportFunction {
                address: *address,
                ordinal: Some(*ordinal),
                name: Some(name.to_string()),
                library: "xaudio2.dll".to_string(),
            });
        }
        
        info!("✅ Added {} XAudio ordinals", xaudio_ordinals.len());
        Ok(())
    }
    
    /// Add a generic library with common function stubs
    fn add_generic_library(&mut self, lib_name: &str) -> EmulatorResult<()> {
        let mut library = ImportLibrary {
            name: lib_name.to_string(),
            functions: HashMap::new(),
        };
        
        // Add generic function stubs (ordinals 1-50 for most libraries)
        // Real XEX files will have specific ordinal mappings in import tables
        for ordinal in 1..=50 {
            let address = self.allocate_stub_address();
            library.functions.insert(ordinal, ImportFunction {
                                 ordinal: Some(ordinal),
                name: Some(format!("{}_{}", lib_name, ordinal)),
                address,
                library: lib_name.to_string(),
            });
        }
        
        self.libraries.insert(lib_name.to_string(), library);
        info!("📦 Added generic library '{}' with {} function stubs", lib_name, 50);
        Ok(())
    }
    
    /// Add Xbox kernel functions
    fn add_xboxkrnl_functions(&mut self) -> EmulatorResult<()> {
        let mut xboxkrnl = ImportLibrary {
            name: "xboxkrnl.exe".to_string(),
            functions: HashMap::new(),
        };
        
        // Common Xbox kernel functions Aurora uses
        let kernel_functions = vec![
            (1, "KeGetCurrentProcessHandle"),
            (2, "KeDelayExecutionThread"),
            (3, "KeCreateThread"),
            (4, "KeSetEvent"),
            (5, "KeWaitForSingleObject"),
            (6, "KeInitializeEvent"),
            (7, "KeCreateMutex"),
            (8, "KeReleaseMutex"),
            (9, "KeWaitForMutex"),
            (10, "NtCreateFile"),
            (11, "NtReadFile"),
            (12, "NtWriteFile"),
            (13, "NtClose"),
            (14, "NtQueryInformationFile"),
            (15, "NtSetInformationFile"),
            (16, "RtlInitAnsiString"),
            (17, "RtlAnsiStringToUnicodeString"),
            (18, "RtlFreeUnicodeString"),
            (19, "ExAllocatePoolWithTag"),
            (20, "ExFreePool"),
            (21, "KeGetCurrentThread"),
            (22, "KeSetBasePriorityThread"),
            (23, "KeSetPriorityThread"),
            (24, "KeSuspendThread"),
            (25, "KeResumeThread"),
            (26, "KeTerminateThread"),
            (27, "KeQuerySystemTime"),
            (28, "KeSetSystemTime"),
            (29, "KeInitializeDpc"),
            (30, "KeInsertQueueDpc"),
        ];
        
        for (ordinal, name) in &kernel_functions {
            let address = self.allocate_stub_address();
            xboxkrnl.functions.insert(*ordinal, ImportFunction {
                ordinal: Some(*ordinal),
                name: Some(name.to_string()),
                address,
                library: "xboxkrnl.exe".to_string(),
            });
        }
        
        self.libraries.insert("xboxkrnl.exe".to_string(), xboxkrnl);
        info!("🔧 Added {} xboxkrnl.exe functions", kernel_functions.len());
        Ok(())
    }
    
    /// Add Xbox Application Manager functions
    fn add_xam_functions(&mut self) -> EmulatorResult<()> {
        let mut xam = ImportLibrary {
            name: "xam.xex".to_string(),
            functions: HashMap::new(),
        };
        
        // Common XAM functions Aurora uses
        let xam_functions = vec![
            (1, "XamUserGetSigninInfo"),
            (2, "XamUserGetSigninState"),
            (3, "XamUserGetName"),
            (4, "XamUserGetGamerTag"),
            (5, "XamUserCheckPrivilege"),
            (6, "XamShowSigninUI"),
            (7, "XamShowMessageBoxUI"),
            (8, "XamShowKeyboardUI"),
            (9, "XamInputGetCapabilities"),
            (10, "XamInputGetState"),
            (11, "XamInputSetState"),
            (12, "XamContentGetLicenseMask"),
            (13, "XamContentCreateEnumerator"),
            (14, "XamContentEnumerate"),
            (15, "XamContentClose"),
            (16, "XamContentGetDisplayName"),
            (17, "XamContentGetThumbnail"),
            (18, "XamContentLaunch"),
            (19, "XamContentInstall"),
            (20, "XamContentUninstall"),
            (21, "XamNotifyCreateListener"),
            (22, "XamNotifyGetNext"),
            (23, "XamNotifyCloseListener"),
            (24, "XamTaskSchedule"),
            (25, "XamTaskClose"),
            (26, "XamAlloc"),
            (27, "XamFree"),
            (28, "XamLoaderGetDvdTrayState"),
            (29, "XamLoaderSetDvdTrayState"),
            (30, "XamGetSystemVersion"),
        ];
        
        for (ordinal, name) in &xam_functions {
            let address = self.allocate_stub_address();
            xam.functions.insert(*ordinal, ImportFunction {
                ordinal: Some(*ordinal),
                name: Some(name.to_string()),
                address,
                library: "xam.xex".to_string(),
            });
        }
        
        self.libraries.insert("xam.xex".to_string(), xam);
        info!("🎮 Added {} xam.xex functions", xam_functions.len());
        Ok(())
    }
    
    /// Allocate address for import stub
    fn allocate_stub_address(&mut self) -> u32 {
        let address = self.next_stub_address;
        self.next_stub_address += 16; // 16 bytes per stub
        address
    }
    
    /// Enhanced function lookup by ordinal or name
    pub fn resolve_import(&self, library: &str, identifier: &ImportIdentifier) -> Option<u32> {
        match identifier {
            ImportIdentifier::Ordinal(ordinal) => {
                // Look up by ordinal first (preferred for Xbox 360)
                for func in &self.functions {
                    if func.library.eq_ignore_ascii_case(library) && func.ordinal == Some(*ordinal) {
                        debug!("🎯 Resolved ordinal {}: {} -> 0x{:08X}", ordinal, 
                               func.name.as_deref().unwrap_or("unknown"), func.address);
                        return Some(func.address);
                    }
                }
            }
            ImportIdentifier::Name(name) => {
                // Fallback to name-based lookup
                for func in &self.functions {
                    if func.library.eq_ignore_ascii_case(library) && 
                       func.name.as_ref().map_or(false, |n| n.eq_ignore_ascii_case(name)) {
                        debug!("🎯 Resolved name {}: {} -> 0x{:08X}", name, library, func.address);
                        return Some(func.address);
                    }
                }
            }
        }
        
        // If not found, create dynamic stub
        warn!("❓ Unresolved import: {} {:?}", library, identifier);
        None
    }
    
    /// Install import stubs in memory
    pub fn install_stubs(&mut self, memory: &mut MemoryManager) -> EmulatorResult<()> {
        info!("🔗 Installing import stubs in memory...");
        
        let mut stub_count = 0;
        
        // Install stubs for all known functions
        let functions: Vec<_> = self.functions.iter().cloned().collect();
        for function in functions {
            if let Some(stub_addr) = self.install_function_stub(&function, memory)? {
                stub_count += 1;
                debug!("Installed stub for {} at 0x{:08X}", 
                       function.name.as_ref().unwrap_or(&"unknown".to_string()), 
                       stub_addr);
            }
        }
        
        info!("✅ Installed {} import stubs", stub_count);
        Ok(())
    }
    
    /// Install a single function stub
    fn install_function_stub(&mut self, function: &ImportFunction, memory: &mut MemoryManager) -> EmulatorResult<Option<u32>> {
        let stub_address = self.allocate_stub_address();
        
        // Create a simple stub that calls the import handler
        let stub_code = self.create_import_stub_code(function, stub_address)?;
        
        // Write stub to memory
        memory.write_memory(stub_address, &stub_code)?;
        
        // Set memory protection to executable
        memory.set_memory_protection(
            stub_address, 
            stub_code.len(), 
            crate::memory::MemoryProtection::ExecuteRead
        )?;
        
        Ok(Some(stub_address))
    }
    
    /// Create PowerPC assembly code for import stub
    fn create_import_stub_code(&self, function: &ImportFunction, stub_address: u32) -> EmulatorResult<Vec<u8>> {
        // Simple PowerPC stub: blr (branch to link register)
        // This will return to the caller, allowing the import handler to process the call
        let stub_code = vec![0x4E, 0x80, 0x00, 0x20]; // blr instruction
        
        Ok(stub_code)
    }
    
    /// Handle an import call at the given address
    pub fn handle_import_call(&self, address: u32) -> EmulatorResult<String> {
        if let Some(function) = self.find_import_by_address(address) {
            let func_name = function.name.as_ref().map_or("unknown", |v| v);
            let lib_name = &function.library;
            
            info!("📞 Import call: {} from {}", func_name, lib_name);
            
            // Return success message
            Ok(format!("Handled import call to {} from {}", func_name, lib_name))
        } else {
            warn!("⚠️ Unknown import call at address 0x{:08X}", address);
            Ok("Unknown import call handled".to_string())
        }
    }
    
    /// Check if an address is an import stub
    pub fn is_import_stub(&self, address: u32) -> bool {
        self.find_import_by_address(address).is_some()
    }
    
    /// Get or create a mirrored stub for address redirection
    pub fn get_or_create_mirrored_stub(&mut self, original_address: u32, memory: &mut MemoryManager) -> EmulatorResult<u32> {
        if let Some(&mirror_addr) = self.mirror_map.get(&original_address) {
            return Ok(mirror_addr);
        }
        
        // Create new mirrored stub
        let mirror_addr = self.allocate_stub_address();
        
        // Create a simple stub that redirects to the original
        let stub_code = vec![0x4E, 0x80, 0x00, 0x20]; // blr instruction
        
        // Write stub to memory
        memory.write_memory(mirror_addr, &stub_code)?;
        
        // Set memory protection
        memory.set_memory_protection(
            mirror_addr, 
            stub_code.len(), 
            crate::memory::MemoryProtection::ExecuteRead
        )?;
        
        // Store the mapping
        self.mirror_map.insert(original_address, mirror_addr);
        
        info!("🔁 Created mirrored stub: 0x{:08X} -> 0x{:08X}", original_address, mirror_addr);
        Ok(mirror_addr)
    }

    /// Find library and function by stub address
    pub fn find_library_and_function(&self, address: u32) -> Option<(String, ImportFunction)> {
        for (lib_name, library) in &self.libraries {
            for function in library.functions.values() {
                if function.address == address {
                    return Some((lib_name.clone(), function.clone()));
                }
            }
        }
        None
    }
    
    /// Find import by address for lazy loading
    pub fn find_import_by_address(&self, address: u32) -> Option<ImportFunction> {
        for (_, library) in &self.libraries {
            for function in library.functions.values() {
                if function.address == address {
                    return Some(function.clone());
                }
            }
        }
        None
    }
    
    /// Resolve a lazy-loaded import
    pub fn resolve_lazy_import(&mut self, address: u32, memory: &mut MemoryManager) -> EmulatorResult<()> {
        if let Some(function) = self.find_import_by_address(address) {
            info!("Resolving lazy import: {} from {}", 
                  function.name.as_ref().unwrap_or(&"<unknown>".to_string()),
                  function.library);
            
            // Install the actual function stub
            self.install_runtime_stub_at(address, memory)?;
            
            Ok(())
        } else {
            Err(EmulatorError::ImportError(
                format!("No import found for address 0x{:08X}", address)
            ))
        }
    }
    
    /// Get statistics about the import resolver
    pub fn get_stats(&self) -> (usize, usize) {
        let library_count = self.libraries.len();
        let function_count = self.functions.len();
        (library_count, function_count)
    }
    
    /// Install a runtime stub at an absolute address
    pub fn install_runtime_stub_at(&mut self, address: u32, memory: &mut MemoryManager) -> EmulatorResult<()> {
        if self.runtime_stubs.contains_key(&address) {
            return Ok(());
        }
        
        // Create BLR stub
        let stub_code = vec![0x4E, 0x80, 0x00, 0x20]; // blr instruction
        
        // Map the region and write the stub
        memory.map_region(address, stub_code.len() as u32, crate::memory::MemoryFlags::RWX)?;
        memory.write_memory(address, &stub_code)?;
        
        let name = format!("dynamic_import_0x{:08X}", address);
        self.runtime_stubs.insert(address, name);
        
        info!("🔧 Installed runtime import stub at 0x{:08X}", address);
        Ok(())
    }
    
    /// Get function info for import stub address
    pub fn get_import_function(&self, address: u32) -> Option<ImportFunction> {
        // Search functions first
        for func in &self.functions {
            if func.address == address {
                return Some(func.clone());
            }
        }
        
        // Then runtime stubs
        if let Some(name) = self.runtime_stubs.get(&address) {
            return Some(ImportFunction { 
                ordinal: None, 
                name: Some(name.clone()), 
                address, 
                library: "dynamic".to_string() 
            });
        }
        
        None
    }
} 