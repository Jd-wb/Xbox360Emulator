//! C wrapper functions for Xenon CPU to interface with Rust FFI
//! This provides the extern "C" functions that Rust expects

#include "xenon_cpu.h"
#ifdef _MSC_VER
#include "msvc_compat.h"
#endif
#include <cstring>

// C wrapper functions for Rust FFI
extern "C" {

/// Create new Xenon CPU instance
void* xenon_cpu_create() {
    try {
        // Create a simple CPU instance (simplified for FFI)
        // For now, just allocate a placeholder structure
        auto* cpu_state = new char[1024];  // Placeholder for CPU state
        memset(cpu_state, 0, 1024);
        return cpu_state;
    } catch (...) {
        return nullptr;
    }
}

/// Destroy Xenon CPU instance
void xenon_cpu_destroy(void* cpu) {
    if (cpu) {
        delete[] static_cast<char*>(cpu);
    }
}

/// Reset CPU to initial state
int xenon_cpu_reset(void* cpu) {
    if (!cpu) return -1;
    
    // Reset CPU state (simplified implementation)
    memset(cpu, 0, 1024);
    return 0;
}

/// Load program into CPU memory
int xenon_cpu_load_program(void* cpu, const unsigned char* data, size_t size, unsigned long long base_addr) {
    if (!cpu || !data || size == 0) return -1;
    
    // For now, just indicate success
    // In full implementation, this would load into the CPU's memory space
    return 0;
}

/// Execute instructions for specified cycles
int xenon_cpu_execute(void* cpu, unsigned long long max_cycles, void* result) {
    if (!cpu || !result) return -1;
    
    // Simplified execution - just fill in some placeholder results
    struct ExecutionResult {
        unsigned long long instructions_executed;
        unsigned long long cycles_elapsed;
        bool exception_occurred;
        unsigned int exception_code;
        unsigned long long pc;
        unsigned long long lr;
    };
    
    auto* res = static_cast<ExecutionResult*>(result);
    res->instructions_executed = (max_cycles > 100) ? 100 : max_cycles;
    res->cycles_elapsed = res->instructions_executed;
    res->exception_occurred = false;
    res->exception_code = 0;
    res->pc = 0x82000000;
    res->lr = 0;
    
    return 0;
}

/// Execute single instruction
int xenon_cpu_step(void* cpu, void* result) {
    // Use execute with 1 cycle
    return xenon_cpu_execute(cpu, 1, result);
}

/// Get CPU register state
int xenon_cpu_get_registers(void* cpu, void* registers) {
    if (!cpu || !registers) return -1;
    
    // Fill with placeholder register values
    struct RegisterState {
        unsigned long long gpr[32];
        double fpr[32];
        unsigned long long pc;
        unsigned long long lr;
        unsigned long long ctr;
        unsigned int cr;
        unsigned long long xer;
        unsigned int msr;
    };
    
    auto* regs = static_cast<RegisterState*>(registers);
    memset(regs, 0, sizeof(RegisterState));
    regs->pc = 0x82000000;
    
    return 0;
}

/// Set CPU register state
int xenon_cpu_set_registers(void* cpu, const void* registers) {
    if (!cpu || !registers) return -1;
    
    // For simplified implementation, just indicate success
    return 0;
}

/// Read memory from CPU
int xenon_cpu_read_memory(void* cpu, unsigned long long addr, unsigned char* buffer, size_t size) {
    if (!cpu || !buffer || size == 0) return -1;
    
    // Fill with zero for now
    memset(buffer, 0, size);
    return 0;
}

/// Write memory to CPU
int xenon_cpu_write_memory(void* cpu, unsigned long long addr, const unsigned char* data, size_t size) {
    if (!cpu || !data || size == 0) return -1;
    
    // For simplified implementation, just indicate success
    return 0;
}

/// Get CPU status string
int xenon_cpu_get_status(void* cpu, char* buffer, size_t buffer_size) {
    if (!cpu || !buffer || buffer_size == 0) return -1;
    
    const char* status = "Xenon CPU: Ready (Simplified FFI Implementation)";
    size_t len = strlen(status);
    if (len >= buffer_size) len = buffer_size - 1;
    
    memcpy(buffer, status, len);
    buffer[len] = '\0';
    
    return 0;
}

} // extern "C" 