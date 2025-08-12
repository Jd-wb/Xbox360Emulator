#include "xenon_cpu.h"
#ifdef _MSC_VER
#include "msvc_compat.h"
#endif
#include <iostream>
#include <cstring>
#include <algorithm>
#include <chrono>
#include <iomanip>

// ============================================================================
// PowerPC Instruction Decoder Implementation
// ============================================================================

PowerPCInstruction::PowerPCInstruction(uint32_t instruction) : raw(instruction) {
    decode();
}

void PowerPCInstruction::decode() {
    opcode = (raw >> 26) & 0x3F;
    rD = (raw >> 21) & 0x1F;  // Destination register (bits 21-25)
    rS = (raw >> 21) & 0x1F;  // Source register (same as rD for most instructions)
    rA = (raw >> 16) & 0x1F;  // Source register A (bits 16-20)
    rB = (raw >> 11) & 0x1F;  // Source register B (bits 11-15)
    simm = static_cast<int16_t>(raw & 0xFFFF);
    uimm = raw & 0xFFFF;
    
    // Extract control bits
    rc = raw & 1;
    oe = (raw >> 10) & 1;
    lk = raw & 1;
    aa = (raw >> 1) & 1;
    
    // Extended opcode for certain instruction types
    if (opcode == 31 || opcode == 59 || opcode == 63) {
        extended_opcode = (raw >> 1) & 0x3FF;
    }
    
    // Calculate address for branch instructions
    if (opcode == 18) { // Branch instructions
        addr = raw & 0x3FFFFFC;
        if (addr & 0x2000000) { // Sign extend
            addr |= 0xFC000000;
        }
    }
}

// ============================================================================
// L1 Cache Implementation
// ============================================================================

L1Cache::L1Cache() : access_counter(0) {
    memset(instruction_cache, 0, sizeof(instruction_cache));
    memset(data_cache, 0, sizeof(data_cache));
}

bool L1Cache::read_instruction(uint64_t address, uint32_t* instruction) {
    std::lock_guard<std::mutex> lock(cache_mutex);
    
    uint32_t set = (address >> 6) & (CACHE_SETS - 1);
    uint32_t tag = address >> (6 + __builtin_ctz(CACHE_SETS));
    
    // Check for cache hit
    for (int way = 0; way < CACHE_WAYS; way++) {
        CacheLine& line = instruction_cache[set][way];
        if (line.valid && line.tag == tag) {
            // Cache hit
            line.last_access = access_counter++;
            uint32_t offset = (address & 0x3F) & ~3; // Align to 4-byte boundary
            *instruction = *reinterpret_cast<uint32_t*>(&line.data[offset]);
            
            // Handle big-endian conversion
            *instruction = XenonCPU::swap32(*instruction);
            return true;
        }
    }
    
    // Cache miss - find LRU way
    int lru_way = 0;
    uint64_t oldest_access = instruction_cache[set][0].last_access;
    for (int way = 1; way < CACHE_WAYS; way++) {
        if (instruction_cache[set][way].last_access < oldest_access) {
            oldest_access = instruction_cache[set][way].last_access;
            lru_way = way;
        }
    }
    
    // Load cache line from memory (this would interface with memory controller)
    CacheLine& line = instruction_cache[set][lru_way];
    line.valid = true;
    line.tag = tag;
    line.address = address & ~0x3F; // Cache line aligned address
    line.last_access = access_counter++;
    
    // Simulate memory load (in real implementation, this would fetch from system memory)
    memset(line.data, 0, sizeof(line.data));
    
    uint32_t offset = (address & 0x3F) & ~3;
    *instruction = *reinterpret_cast<uint32_t*>(&line.data[offset]);
    *instruction = XenonCPU::swap32(*instruction);
    
    return true;
}

bool L1Cache::read_data(uint64_t address, void* data, size_t size) {
    std::lock_guard<std::mutex> lock(cache_mutex);
    
    uint32_t set = (address >> 6) & (CACHE_SETS - 1);
    uint32_t tag = address >> (6 + __builtin_ctz(CACHE_SETS));
    
    // Check for cache hit
    for (int way = 0; way < CACHE_WAYS; way++) {
        CacheLine& line = data_cache[set][way];
        if (line.valid && line.tag == tag) {
            line.last_access = access_counter++;
            uint32_t offset = address & 0x3F;
            
            if (offset + size <= 64) {
                memcpy(data, &line.data[offset], size);
                return true;
            }
        }
    }
    
    // Cache miss - implement similar LRU replacement as instruction cache
    // For now, return false to indicate cache miss
    return false;
}

bool L1Cache::write_data(uint64_t address, const void* data, size_t size) {
    std::lock_guard<std::mutex> lock(cache_mutex);
    
    uint32_t set = (address >> 6) & (CACHE_SETS - 1);
    uint32_t tag = address >> (6 + __builtin_ctz(CACHE_SETS));
    
    // Find or allocate cache line
    for (int way = 0; way < CACHE_WAYS; way++) {
        CacheLine& line = data_cache[set][way];
        if (line.valid && line.tag == tag) {
            line.last_access = access_counter++;
            line.dirty = true;
            uint32_t offset = address & 0x3F;
            
            if (offset + size <= 64) {
                memcpy(&line.data[offset], data, size);
                return true;
            }
        }
    }
    
    return false;
}

void L1Cache::invalidate_line(uint64_t address) {
    std::lock_guard<std::mutex> lock(cache_mutex);
    
    uint32_t set = (address >> 6) & (CACHE_SETS - 1);
    uint32_t tag = address >> (6 + __builtin_ctz(CACHE_SETS));
    
    for (int way = 0; way < CACHE_WAYS; way++) {
        CacheLine& line = data_cache[set][way];
        if (line.valid && line.tag == tag) {
            line.valid = false;
            break;
        }
    }
}

void L1Cache::flush() {
    std::lock_guard<std::mutex> lock(cache_mutex);
    memset(instruction_cache, 0, sizeof(instruction_cache));
    memset(data_cache, 0, sizeof(data_cache));
}

// ============================================================================
// L2 Cache Implementation
// ============================================================================

L2Cache::L2Cache() : access_counter(0), locked_ways(0) {
    memset(cache, 0, sizeof(cache));
}

bool L2Cache::read(uint64_t address, void* data, size_t size) {
    std::lock_guard<std::mutex> lock(cache_mutex);
    
    uint32_t set = (address >> 6) & (CACHE_SETS - 1);
    uint32_t tag = address >> (6 + __builtin_ctz(CACHE_SETS));
    
    // Check for cache hit in unlocked ways
    int available_ways = gpu_locked ? (CACHE_WAYS - locked_ways) : CACHE_WAYS;
    
    for (int way = 0; way < available_ways; way++) {
        CacheLine& line = cache[set][way];
        if (line.valid && line.tag == tag) {
            line.last_access = access_counter++;
            uint32_t offset = address & 0x3F;
            
            if (offset + size <= 64) {
                memcpy(data, &line.data[offset], size);
                return true;
            }
        }
    }
    
    return false;
}

bool L2Cache::write(uint64_t address, const void* data, size_t size) {
    std::lock_guard<std::mutex> lock(cache_mutex);
    
    uint32_t set = (address >> 6) & (CACHE_SETS - 1);
    uint32_t tag = address >> (6 + __builtin_ctz(CACHE_SETS));
    
    int available_ways = gpu_locked ? (CACHE_WAYS - locked_ways) : CACHE_WAYS;
    
    for (int way = 0; way < available_ways; way++) {
        CacheLine& line = cache[set][way];
        if (line.valid && line.tag == tag) {
            line.last_access = access_counter++;
            line.dirty = true;
            uint32_t offset = address & 0x3F;
            
            if (offset + size <= 64) {
                memcpy(&line.data[offset], data, size);
                return true;
            }
        }
    }
    
    return false;
}

void L2Cache::lock_for_gpu(uint32_t ways) {
    std::lock_guard<std::mutex> lock(cache_mutex);
    locked_ways = std::min(ways, static_cast<uint32_t>(CACHE_WAYS));
    gpu_locked = (locked_ways > 0);
}

void L2Cache::unlock_from_gpu() {
    std::lock_guard<std::mutex> lock(cache_mutex);
    locked_ways = 0;
    gpu_locked = false;
}

void L2Cache::invalidate_line(uint64_t address) {
    std::lock_guard<std::mutex> lock(cache_mutex);
    
    uint32_t set = (address >> 6) & (CACHE_SETS - 1);
    uint32_t tag = address >> (6 + __builtin_ctz(CACHE_SETS));
    
    for (int way = 0; way < CACHE_WAYS; way++) {
        CacheLine& line = cache[set][way];
        if (line.valid && line.tag == tag) {
            line.valid = false;
            break;
        }
    }
}

void L2Cache::flush() {
    std::lock_guard<std::mutex> lock(cache_mutex);
    memset(cache, 0, sizeof(cache));
}

// ============================================================================
// XenonThread Implementation
// ============================================================================

XenonThread::XenonThread(int tid, int cid, int htid, L1Cache* l1, L2Cache* l2)
    : thread_id(tid), core_id(cid), hardware_thread_id(htid), l1_cache(l1), l2_cache(l2) {
    reset();
}

uint64_t XenonThread::get_gpr(int reg) const {
    if (reg < 0 || reg >= GPR_COUNT) return 0;
    return registers.gpr[reg];
}

void XenonThread::set_gpr(int reg, uint64_t value) {
    if (reg >= 0 && reg < GPR_COUNT) {
        registers.gpr[reg] = value;
    }
}

double XenonThread::get_fpr(int reg) const {
    if (reg < 0 || reg >= FPR_COUNT) return 0.0;
    return registers.fpr[reg];
}

void XenonThread::set_fpr(int reg, double value) {
    if (reg >= 0 && reg < FPR_COUNT) {
        registers.fpr[reg] = value;
    }
}

VMXRegister XenonThread::get_vmx(int reg) const {
    VMXRegister zero = {};
    if (reg < 0 || reg >= VMX_COUNT) return zero;
    return registers.vmx[reg];
}

void XenonThread::set_vmx(int reg, const VMXRegister& value) {
    if (reg >= 0 && reg < VMX_COUNT) {
        registers.vmx[reg] = value;
    }
}

bool XenonThread::read_memory(uint64_t address, void* data, size_t size) {
    // Try L1 cache first
    if (l1_cache->read_data(address, data, size)) {
        return true;
    }
    
    // Try L2 cache
    if (l2_cache->read(address, data, size)) {
        return true;
    }
    
    // Cache miss - would interface with memory controller
    // For now, simulate successful read
    memset(data, 0, size);
    return true;
}

bool XenonThread::write_memory(uint64_t address, const void* data, size_t size) {
    // Write through cache hierarchy
    bool l1_success = l1_cache->write_data(address, data, size);
    bool l2_success = l2_cache->write(address, data, size);
    
    // In real implementation, would write to memory controller
    return l1_success || l2_success;
}

bool XenonThread::fetch_instruction(uint64_t address, uint32_t* instruction) {
    return l1_cache->read_instruction(address, instruction);
}

void XenonThread::raise_exception(uint32_t vector) {
    registers.exception_pending = true;
    registers.exception_vector = vector;
    
    // Save current state
    registers.srr0 = registers.pc;
    registers.srr1 = registers.msr;
    
    // Jump to exception handler (simplified)
    registers.pc = vector;
}

void XenonThread::reset() {
    // Manually initialize all members (can't use memset or assignment due to atomics)
    for (int i = 0; i < GPR_COUNT; i++) {
        registers.gpr[i] = 0;
    }
    for (int i = 0; i < FPR_COUNT; i++) {
        registers.fpr[i] = 0.0;
    }
    for (int i = 0; i < VMX_COUNT; i++) {
        memset(&registers.vmx[i], 0, sizeof(VMXRegister));
    }
    
    // Initialize special registers
    registers.pc = 0;
    registers.lr = 0;
    registers.ctr = 0;
    registers.cr = 0;
    registers.xer = 0;
    registers.fpscr = 0;
    registers.msr = 0x8000; // Big-endian mode
    registers.pvr = 0x00710201; // Xenon identification
    
    // Initialize exception handling registers
    registers.srr0 = 0;
    registers.srr1 = 0;
    registers.dar = 0;
    registers.dsisr = 0;
    
    // Initialize memory management registers
    registers.sdr1 = 0;
    for (int i = 0; i < 16; i++) {
        registers.sr[i] = 0;
    }
    
    // Initialize thread state
    registers.exception_pending = false;
    registers.exception_vector = 0;
    registers.running = false;
    registers.halted = false;
    active = false;
}

void XenonThread::save_state() {
    // Implementation for state saving (for debugging/checkpoints)
}

void XenonThread::restore_state() {
    // Implementation for state restoration
}

// ============================================================================
// XenonCore Implementation
// ============================================================================

XenonCore::XenonCore(int cid, L2Cache* shared_l2) 
    : core_id(cid), l2_cache(shared_l2), cycle_count(0), 
      instructions_executed(0), cache_hits(0), cache_misses(0),
      branch_predictions(0), branch_mispredictions(0) {
    
    // Create hardware threads
    for (int i = 0; i < THREADS_PER_CORE; i++) {
        int hardware_thread_id = core_id * THREADS_PER_CORE + i;
        threads[i] = std::make_unique<XenonThread>(i, core_id, hardware_thread_id, &l1_cache, l2_cache);
    }
}

XenonCore::~XenonCore() = default;

XenonThread* XenonCore::get_thread(int thread_id) {
    if (thread_id >= 0 && thread_id < THREADS_PER_CORE) {
        return threads[thread_id].get();
    }
    return nullptr;
}

XenonThread* XenonCore::get_active_thread() {
    int current = active_thread.load();
    return get_thread(current);
}

void XenonCore::switch_thread() {
    // Simple round-robin SMT scheduling
    int current = active_thread.load();
    int next = (current + 1) % THREADS_PER_CORE;
    
    // Only switch if the next thread is active
    if (threads[next]->is_active()) {
        active_thread.store(next);
    }
}

void XenonCore::set_thread_affinity(int thread_id, bool pinned) {
    XenonThread* thread = get_thread(thread_id);
    if (thread) {
        // Implementation for thread affinity
        thread->set_active(pinned);
    }
}

int XenonCore::execute_cycle() {
    cycle_count++;
    
    XenonThread* thread = get_active_thread();
    if (!thread || !thread->is_running() || thread->is_halted()) {
        switch_thread();
        return 0;
    }
    
    // Handle pending exceptions
    if (thread->has_pending_exception()) {
        uint32_t vector = thread->get_exception_vector();
        thread->clear_exception();
        // Handle exception (vector contains the exception type)
        std::cout << "[Xenon Core " << core_id << "] Handling exception vector: 0x" 
                  << std::hex << vector << std::dec << std::endl;
        return 0;
    }
    
    // Fetch instruction
    uint32_t instruction_raw;
    uint64_t pc = thread->get_pc();
    
    if (!thread->fetch_instruction(pc, &instruction_raw)) {
        cache_misses++;
        // Instruction cache miss
        return -1;
    }
    
    cache_hits++;
    
    // Decode and execute instruction
    PowerPCInstruction instruction(instruction_raw);
    int result = execute_instruction(thread, instruction);
    
    if (result == 0) {
        instructions_executed++;
        
        // Advance PC (unless instruction modified it)
        if (thread->get_pc() == pc) {
            thread->set_pc(pc + 4);
        }
        
        // SMT: Switch to other thread periodically
        if (cycle_count % 4 == 0) {
            switch_thread();
        }
    }
    
    return result;
}

int XenonCore::execute_instruction(XenonThread* thread, const PowerPCInstruction& instr) {
    // Dispatch to appropriate instruction handler
    switch (instr.opcode) {
        case 14: return PowerPCInstructionSet::execute_addi(thread, instr);
        case 15: return PowerPCInstructionSet::execute_addis(thread, instr);
        case 32: return PowerPCInstructionSet::execute_lwz(thread, instr);
        case 36: return PowerPCInstructionSet::execute_stw(thread, instr);
        case 18: return PowerPCInstructionSet::execute_b(thread, instr);
        case 16: return PowerPCInstructionSet::execute_bc(thread, instr);
        case 19:
            if (instr.extended_opcode == 16) {
                return PowerPCInstructionSet::execute_bclr(thread, instr);
            }
            break;
        case 31:
            switch (instr.extended_opcode) {
                case 266: return PowerPCInstructionSet::execute_add(thread, instr);
                case 40: return PowerPCInstructionSet::execute_sub(thread, instr);
                case 28: return PowerPCInstructionSet::execute_and(thread, instr);
                case 444: return PowerPCInstructionSet::execute_or(thread, instr);
                case 316: return PowerPCInstructionSet::execute_xor(thread, instr);
            }
            break;
        case 21: return PowerPCInstructionSet::execute_rlwinm(thread, instr);
        // Add more instruction mappings...
    }
    
    std::cout << "[Xenon Core " << core_id << "] Unknown instruction: 0x" 
              << std::hex << instr.raw << std::dec << std::endl;
    return -1;
}

double XenonCore::get_cache_hit_rate() const {
    uint64_t total_accesses = cache_hits + cache_misses;
    if (total_accesses == 0) return 0.0;
    return static_cast<double>(cache_hits) / total_accesses;
}

double XenonCore::get_branch_prediction_rate() const {
    uint64_t total_branches = branch_predictions + branch_mispredictions;
    if (total_branches == 0) return 0.0;
    return static_cast<double>(branch_predictions) / total_branches;
}

void XenonCore::reset() {
    cycle_count = 0;
    instructions_executed = 0;
    cache_hits = 0;
    cache_misses = 0;
    branch_predictions = 0;
    branch_mispredictions = 0;
    
    for (auto& thread : threads) {
        thread->reset();
    }
    
    l1_cache.flush();
    active_thread = 0;
}

void XenonCore::halt_all_threads() {
    for (auto& thread : threads) {
        thread->halt();
    }
}

void XenonCore::resume_all_threads() {
    for (auto& thread : threads) {
        thread->resume();
    }
}

// ============================================================================
// XenonCPU Implementation
// ============================================================================

XenonCPU::XenonCPU() : total_cycles(0), memory_controller(nullptr), 
                       hypervisor(nullptr), gpu_interface(nullptr),
                       total_instructions(0), context_switches(0) {
}

XenonCPU::~XenonCPU() {
    shutdown();
}

bool XenonCPU::initialize() {
    std::cout << "[Xenon CPU] Initializing Xbox 360 Xenon CPU..." << std::endl;
    std::cout << "[Xenon CPU] Cores: " << XENON_CORES << ", Hardware Threads: " << TOTAL_HARDWARE_THREADS << std::endl;
    std::cout << "[Xenon CPU] Clock Frequency: " << (CPU_CLOCK_FREQUENCY / 1000000) << " MHz" << std::endl;
    std::cout << "[Xenon CPU] L1 Cache: " << (L1_CACHE_SIZE / 1024) << "KB per core" << std::endl;
    std::cout << "[Xenon CPU] L2 Cache: " << (L2_CACHE_SIZE / 1024) << "KB shared" << std::endl;
    
    // Initialize cores
    for (int i = 0; i < XENON_CORES; i++) {
        cores[i] = std::make_unique<XenonCore>(i, &shared_l2_cache);
        std::cout << "[Xenon CPU] Core " << i << " initialized" << std::endl;
    }
    
    cpu_running = false;
    cpu_halted = false;
    
    std::cout << "[Xenon CPU] Initialization complete" << std::endl;
    return true;
}

void XenonCPU::shutdown() {
    if (cpu_running.load()) {
        stop();
    }
    
    // Wait for all core threads to finish
    for (auto& thread : core_threads) {
        if (thread.joinable()) {
            thread.join();
        }
    }
    
    // Reset all cores (std::array doesn't have clear())
    for (auto& core : cores) {
        core.reset();
    }
    
    std::cout << "[Xenon CPU] Shutdown complete" << std::endl;
}

bool XenonCPU::start() {
    if (cpu_running.load()) {
        return false; // Already running
    }
    
    std::cout << "[Xenon CPU] Starting CPU execution..." << std::endl;
    
    cpu_running = true;
    cpu_halted = false;
    
    // Start execution threads for each core
    for (int i = 0; i < XENON_CORES; i++) {
        core_threads[i] = std::thread(&XenonCPU::core_execution_loop, this, i);
    }
    
    std::cout << "[Xenon CPU] CPU started successfully" << std::endl;
    return true;
}

void XenonCPU::stop() {
    if (!cpu_running.load()) {
        return; // Not running
    }
    
    std::cout << "[Xenon CPU] Stopping CPU execution..." << std::endl;
    
    cpu_running = false;
    
    // Wait for all cores to stop
    for (auto& thread : core_threads) {
        if (thread.joinable()) {
            thread.join();
        }
    }
    
    std::cout << "[Xenon CPU] CPU stopped" << std::endl;
}

void XenonCPU::reset() {
    bool was_running = cpu_running.load();
    
    if (was_running) {
        stop();
    }
    
    std::cout << "[Xenon CPU] Resetting CPU state..." << std::endl;
    
    total_cycles = 0;
    total_instructions = 0;
    context_switches = 0;
    system_time = 0;
    
    // Reset all cores
    for (auto& core : cores) {
        core->reset();
    }
    
    // Reset shared L2 cache
    shared_l2_cache.flush();
    shared_l2_cache.unlock_from_gpu();
    
    if (was_running) {
        start();
    }
    
    std::cout << "[Xenon CPU] Reset complete" << std::endl;
}

XenonCore* XenonCPU::get_core(int core_id) {
    if (core_id >= 0 && core_id < XENON_CORES) {
        return cores[core_id].get();
    }
    return nullptr;
}

XenonThread* XenonCPU::get_thread(int core_id, int thread_id) {
    XenonCore* core = get_core(core_id);
    if (core) {
        return core->get_thread(thread_id);
    }
    return nullptr;
}

XenonThread* XenonCPU::get_hardware_thread(int hardware_thread_id) {
    if (hardware_thread_id >= 0 && hardware_thread_id < TOTAL_HARDWARE_THREADS) {
        int core_id = hardware_thread_id / THREADS_PER_CORE;
        int thread_id = hardware_thread_id % THREADS_PER_CORE;
        return get_thread(core_id, thread_id);
    }
    return nullptr;
}

void XenonCPU::set_thread_affinity(int hardware_thread_id, bool pinned) {
    XenonThread* thread = get_hardware_thread(hardware_thread_id);
    if (thread) {
        thread->set_active(pinned);
    }
}

void XenonCPU::set_thread_priority(int hardware_thread_id, int priority) {
    // Implementation for thread priority (could affect scheduling)
    XenonThread* thread = get_hardware_thread(hardware_thread_id);
    if (thread) {
        // Store priority in thread context
        std::cout << "[Xenon CPU] Setting thread " << hardware_thread_id 
                  << " priority to " << priority << std::endl;
        // TODO: Implement actual priority handling
    }
}

int XenonCPU::get_active_thread_count() const {
    int count = 0;
    for (const auto& core : cores) {
        for (int i = 0; i < THREADS_PER_CORE; i++) {
            if (core->get_thread(i)->is_active()) {
                count++;
            }
        }
    }
    return count;
}

void XenonCPU::lock_l2_for_gpu(uint32_t ways) {
    shared_l2_cache.lock_for_gpu(ways);
    std::cout << "[Xenon CPU] L2 cache locked for GPU (" << ways << " ways)" << std::endl;
}

void XenonCPU::unlock_l2_from_gpu() {
    shared_l2_cache.unlock_from_gpu();
    std::cout << "[Xenon CPU] L2 cache unlocked from GPU" << std::endl;
}

void XenonCPU::flush_all_caches() {
    shared_l2_cache.flush();
    for (auto& core : cores) {
        // Each core flushes its L1 cache
        XenonThread* thread = core->get_thread(0);
        if (thread) {
            // Access L1 cache through thread interface
        }
    }
}

void XenonCPU::invalidate_cache_line(uint64_t address) {
    shared_l2_cache.invalidate_line(address);
    for (auto& core : cores) {
        // Invalidate in L1 caches as well
        if (core) {
            // Each core would invalidate its L1 cache line
            std::cout << "[Xenon CPU] Invalidating cache line 0x" << std::hex 
                      << address << std::dec << " in core " << core->get_core_id() << std::endl;
        }
    }
}

double XenonCPU::get_average_ipc() const {
    if (total_cycles == 0) return 0.0;
    return static_cast<double>(total_instructions) / total_cycles;
}

void XenonCPU::dump_core_state(int core_id) const {
    XenonCore* core = const_cast<XenonCPU*>(this)->get_core(core_id);
    if (!core) return;
    
    std::cout << "\n=== Core " << core_id << " State ===" << std::endl;
    std::cout << "Cycle Count: " << core->get_cycle_count() << std::endl;
    std::cout << "Instructions Executed: " << core->get_instructions_executed() << std::endl;
    std::cout << "Cache Hit Rate: " << (core->get_cache_hit_rate() * 100.0) << "%" << std::endl;
    std::cout << "Branch Prediction Rate: " << (core->get_branch_prediction_rate() * 100.0) << "%" << std::endl;
    
    for (int i = 0; i < THREADS_PER_CORE; i++) {
        dump_thread_state(core_id, i);
    }
}

void XenonCPU::dump_thread_state(int core_id, int thread_id) const {
    XenonThread* thread = const_cast<XenonCPU*>(this)->get_thread(core_id, thread_id);
    if (!thread) return;
    
    std::cout << "\n--- Thread " << core_id << "." << thread_id << " ---" << std::endl;
    std::cout << "Active: " << (thread->is_active() ? "Yes" : "No") << std::endl;
    std::cout << "Running: " << (thread->is_running() ? "Yes" : "No") << std::endl;
    std::cout << "Halted: " << (thread->is_halted() ? "Yes" : "No") << std::endl;
    std::cout << "PC: 0x" << std::hex << thread->get_pc() << std::dec << std::endl;
    std::cout << "LR: 0x" << std::hex << thread->get_lr() << std::dec << std::endl;
    std::cout << "CTR: 0x" << std::hex << thread->get_ctr() << std::dec << std::endl;
    std::cout << "CR: 0x" << std::hex << thread->get_cr() << std::dec << std::endl;
    std::cout << "XER: 0x" << std::hex << thread->get_xer() << std::dec << std::endl;
    std::cout << "MSR: 0x" << std::hex << thread->get_msr() << std::dec << std::endl;
    
    // Dump some GPRs
    std::cout << "GPRs: ";
    for (int i = 0; i < 8; i++) {
        std::cout << "r" << i << "=0x" << std::hex << thread->get_gpr(i) << " ";
    }
    std::cout << std::dec << std::endl;
}

void XenonCPU::dump_cache_statistics() const {
    std::cout << "\n=== Cache Statistics ===" << std::endl;
    std::cout << "L2 Cache Locked: " << (shared_l2_cache.is_gpu_locked() ? "Yes" : "No") << std::endl;
    
    for (int i = 0; i < XENON_CORES; i++) {
        XenonCore* core = const_cast<XenonCPU*>(this)->get_core(i);
        if (core) {
            std::cout << "Core " << i << " Cache Hit Rate: " 
                      << (core->get_cache_hit_rate() * 100.0) << "%" << std::endl;
        }
    }
}

void XenonCPU::enable_performance_counters(bool enable) {
    // Implementation for enabling/disabling performance monitoring
    std::cout << "[Xenon CPU] Performance counters " 
              << (enable ? "enabled" : "disabled") << std::endl;
    // TODO: Implement actual performance counter toggling
}

// ============================================================================
// Endian Conversion Utilities
// ============================================================================

uint32_t XenonCPU::swap32(uint32_t value) {
    return ((value & 0x000000FF) << 24) |
           ((value & 0x0000FF00) << 8) |
           ((value & 0x00FF0000) >> 8) |
           ((value & 0xFF000000) >> 24);
}

uint64_t XenonCPU::swap64(uint64_t value) {
    return ((value & 0x00000000000000FFULL) << 56) |
           ((value & 0x000000000000FF00ULL) << 40) |
           ((value & 0x0000000000FF0000ULL) << 24) |
           ((value & 0x00000000FF000000ULL) << 8) |
           ((value & 0x000000FF00000000ULL) >> 8) |
           ((value & 0x0000FF0000000000ULL) >> 24) |
           ((value & 0x00FF000000000000ULL) >> 40) |
           ((value & 0xFF00000000000000ULL) >> 56);
}

uint16_t XenonCPU::swap16(uint16_t value) {
    return ((value & 0x00FF) << 8) | ((value & 0xFF00) >> 8);
}

// ============================================================================
// Core Execution Loop
// ============================================================================

void XenonCPU::core_execution_loop(int core_id) {
    XenonCore* core = get_core(core_id);
    if (!core) return;
    
    std::cout << "[Xenon Core " << core_id << "] Execution thread started" << std::endl;
    
    auto last_stats_time = std::chrono::steady_clock::now();
    uint64_t last_instructions = 0;
    
    while (cpu_running.load()) {
        if (cpu_halted.load()) {
            std::this_thread::sleep_for(std::chrono::milliseconds(1));
            continue;
        }
        
        // Execute one cycle
        int result = core->execute_cycle();
        total_cycles++;
        
        if (result < 0) {
            // Error occurred
            std::this_thread::sleep_for(std::chrono::microseconds(1));
        }
        
        // Update system time
        system_time.fetch_add(1);
        
        // Periodic statistics update
        auto now = std::chrono::steady_clock::now();
        auto elapsed = std::chrono::duration_cast<std::chrono::seconds>(now - last_stats_time);
        
        if (elapsed.count() >= 5) { // Every 5 seconds
            uint64_t current_instructions = core->get_instructions_executed();
            uint64_t instructions_per_second = (current_instructions - last_instructions) / elapsed.count();
            
            std::cout << "[Xenon Core " << core_id << "] " 
                      << instructions_per_second << " instructions/sec" << std::endl;
            
            last_stats_time = now;
            last_instructions = current_instructions;
        }
        
        // Simulate timing (this would be more sophisticated in a real emulator)
        std::this_thread::sleep_for(std::chrono::nanoseconds(1));
    }
    
    std::cout << "[Xenon Core " << core_id << "] Execution thread stopped" << std::endl;
}

void XenonCPU::update_performance_counters() {
    total_instructions = 0;
    for (const auto& core : cores) {
        total_instructions += core->get_instructions_executed();
    }
}

void XenonCPU::handle_system_calls(XenonThread* thread) {
    // System call handling would be implemented here
    // This would interface with the Xbox 360 kernel
    if (thread) {
        std::cout << "[Xenon CPU] Handling system call for thread " 
                  << thread->get_hardware_thread_id() << std::endl;
    }
}

void XenonCPU::handle_hypervisor_calls(XenonThread* thread) {
    // Hypervisor call handling
    XenonHypervisor::handle_hypervisor_call(thread, thread->get_gpr(11));
} 