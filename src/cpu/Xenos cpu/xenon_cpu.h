#ifndef XENON_CPU_H
#define XENON_CPU_H

#include <stdint.h>
#include <stdbool.h>
#include <mutex>
#include <thread>
#include <array>
#include <atomic>
#include <memory>

// Xenon CPU Constants
constexpr int XENON_CORES = 3;
constexpr int THREADS_PER_CORE = 2;
constexpr int TOTAL_HARDWARE_THREADS = XENON_CORES * THREADS_PER_CORE;
constexpr uint32_t CPU_CLOCK_FREQUENCY = 3200000000; // 3.2 GHz
constexpr uint32_t L1_CACHE_SIZE = 32 * 1024; // 32KB per cache
constexpr uint32_t L2_CACHE_SIZE = 1024 * 1024; // 1MB shared

// PowerPC Register Definitions
constexpr int GPR_COUNT = 32;
constexpr int FPR_COUNT = 32;
constexpr int VMX_COUNT = 128; // VMX128 per thread
constexpr int SPR_COUNT = 1024;

// VMX Register (128-bit)
union VMXRegister {
    uint8_t u8[16];
    uint16_t u16[8];
    uint32_t u32[4];
    uint64_t u64[2];
    float f32[4];
    double f64[2];
};

// PowerPC Register Set per Hardware Thread
struct PowerPCRegisters {
    // General Purpose Registers (64-bit)
    uint64_t gpr[GPR_COUNT];
    
    // Floating Point Registers (64-bit)
    double fpr[FPR_COUNT];
    
    // VMX/AltiVec Registers (128-bit per thread)
    VMXRegister vmx[VMX_COUNT];
    
    // Special Purpose Registers
    uint64_t pc;        // Program Counter
    uint64_t lr;        // Link Register
    uint64_t ctr;       // Count Register
    uint32_t cr;        // Condition Register
    uint64_t xer;       // Fixed-Point Exception Register
    uint64_t fpscr;     // Floating-Point Status Control Register
    uint32_t msr;       // Machine State Register
    uint32_t pvr;       // Processor Version Register
    
    // Exception and Interrupt Handling
    uint64_t srr0, srr1; // Save/Restore Registers
    uint64_t dar;       // Data Address Register
    uint32_t dsisr;     // Data Storage Interrupt Status Register
    
    // Memory Management
    uint64_t sdr1;      // Storage Description Register 1
    uint32_t sr[16];    // Segment Registers
    
    // Thread state
    bool exception_pending;
    uint32_t exception_vector;
    std::atomic<bool> running{false};
    std::atomic<bool> halted{false};
};

// Cache Line Structure
struct CacheLine {
    bool valid;
    bool dirty;
    uint32_t tag;
    uint64_t address;
    uint8_t data[64]; // 64-byte cache lines
    uint64_t last_access;
};

// L1 Cache (per core)
class L1Cache {
public:
    static constexpr int CACHE_WAYS = 8;
    static constexpr int CACHE_SETS = L1_CACHE_SIZE / (64 * CACHE_WAYS);
    
private:
    CacheLine instruction_cache[CACHE_SETS][CACHE_WAYS];
    CacheLine data_cache[CACHE_SETS][CACHE_WAYS];
    uint64_t access_counter;
    std::mutex cache_mutex;

public:
    L1Cache();
    bool read_instruction(uint64_t address, uint32_t* instruction);
    bool read_data(uint64_t address, void* data, size_t size);
    bool write_data(uint64_t address, const void* data, size_t size);
    void invalidate_line(uint64_t address);
    void flush();
};

// L2 Cache (shared, lockable by GPU)
class L2Cache {
public:
    static constexpr int CACHE_WAYS = 8;
    static constexpr int CACHE_SETS = L2_CACHE_SIZE / (64 * CACHE_WAYS);
    
private:
    CacheLine cache[CACHE_SETS][CACHE_WAYS];
    uint64_t access_counter;
    std::mutex cache_mutex;
    std::atomic<bool> gpu_locked{false};
    uint32_t locked_ways;

public:
    L2Cache();
    bool read(uint64_t address, void* data, size_t size);
    bool write(uint64_t address, const void* data, size_t size);
    void lock_for_gpu(uint32_t ways);
    void unlock_from_gpu();
    bool is_gpu_locked() const { return gpu_locked.load(); }
    void invalidate_line(uint64_t address);
    void flush();
};

// Hardware Thread Context
class XenonThread {
private:
    PowerPCRegisters registers;
    int thread_id;
    int core_id;
    int hardware_thread_id;
    L1Cache* l1_cache; // Shared per core
    L2Cache* l2_cache;  // Shared across all cores
    std::atomic<bool> active{false};
    
public:
    XenonThread(int tid, int cid, int htid, L1Cache* l1, L2Cache* l2);
    
    // Register access
    uint64_t get_gpr(int reg) const;
    void set_gpr(int reg, uint64_t value);
    double get_fpr(int reg) const;
    void set_fpr(int reg, double value);
    VMXRegister get_vmx(int reg) const;
    void set_vmx(int reg, const VMXRegister& value);
    
    // Special register access
    uint64_t get_pc() const { return registers.pc; }
    void set_pc(uint64_t pc) { registers.pc = pc; }
    uint64_t get_lr() const { return registers.lr; }
    void set_lr(uint64_t lr) { registers.lr = lr; }
    uint64_t get_ctr() const { return registers.ctr; }
    void set_ctr(uint64_t ctr) { registers.ctr = ctr; }
    uint32_t get_cr() const { return registers.cr; }
    void set_cr(uint32_t cr) { registers.cr = cr; }
    uint64_t get_xer() const { return registers.xer; }
    void set_xer(uint64_t xer) { registers.xer = xer; }
    uint32_t get_msr() const { return registers.msr; }
    void set_msr(uint32_t msr) { registers.msr = msr; }
    uint64_t get_fpscr() const { return registers.fpscr; }
    void set_fpscr(uint64_t fpscr) { registers.fpscr = fpscr; }
    
    // Execution control
    bool is_active() const { return active.load(); }
    void set_active(bool state) { active.store(state); }
    bool is_running() const { return registers.running.load(); }
    void set_running(bool state) { registers.running.store(state); }
    bool is_halted() const { return registers.halted.load(); }
    void halt() { registers.halted.store(true); }
    void resume() { registers.halted.store(false); }
    
    // Memory access through cache hierarchy
    bool read_memory(uint64_t address, void* data, size_t size);
    bool write_memory(uint64_t address, const void* data, size_t size);
    bool fetch_instruction(uint64_t address, uint32_t* instruction);
    
    // Exception handling
    void raise_exception(uint32_t vector);
    bool has_pending_exception() const { return registers.exception_pending; }
    uint32_t get_exception_vector() const { return registers.exception_vector; }
    void clear_exception() { registers.exception_pending = false; }
    
    // Thread identification
    int get_thread_id() const { return thread_id; }
    int get_core_id() const { return core_id; }
    int get_hardware_thread_id() const { return hardware_thread_id; }
    
    // State management
    void reset();
    void save_state();
    void restore_state();
};

// PowerPC Instruction Decoder
struct PowerPCInstruction {
    uint32_t raw;
    uint32_t opcode;
    uint32_t extended_opcode;
    uint32_t rD, rA, rB, rS;
    int16_t simm;
    uint16_t uimm;
    uint32_t addr;
    bool rc;  // Record bit
    bool oe;  // Overflow enable
    bool lk;  // Link bit
    bool aa;  // Absolute address
    
    explicit PowerPCInstruction(uint32_t instruction);
    void decode();
};

// Xenon Core (contains 2 hardware threads)
class XenonCore {
private:
    int core_id;
    std::array<std::unique_ptr<XenonThread>, THREADS_PER_CORE> threads;
    L1Cache l1_cache;
    L2Cache* l2_cache; // Shared reference
    std::atomic<int> active_thread{0}; // SMT scheduling
    uint64_t cycle_count;
    
    // Performance counters
    uint64_t instructions_executed;
    uint64_t cache_hits;
    uint64_t cache_misses;
    uint64_t branch_predictions;
    uint64_t branch_mispredictions;
    
public:
    XenonCore(int cid, L2Cache* shared_l2);
    ~XenonCore();
    
    // Thread management
    XenonThread* get_thread(int thread_id);
    XenonThread* get_active_thread();
    void switch_thread();
    void set_thread_affinity(int thread_id, bool pinned);
    
    // Execution
    int execute_cycle();
    int execute_instruction(XenonThread* thread, const PowerPCInstruction& instr);
    
    // Performance monitoring
    uint64_t get_cycle_count() const { return cycle_count; }
    uint64_t get_instructions_executed() const { return instructions_executed; }
    double get_cache_hit_rate() const;
    double get_branch_prediction_rate() const;
    
    // Core identification
    int get_core_id() const { return core_id; }
    
    // State management
    void reset();
    void halt_all_threads();
    void resume_all_threads();
};

// Main Xenon CPU Class
class XenonCPU {
private:
    std::array<std::unique_ptr<XenonCore>, XENON_CORES> cores;
    L2Cache shared_l2_cache;
    std::atomic<bool> cpu_running{false};
    std::atomic<bool> cpu_halted{false};
    uint64_t total_cycles;
    
    // System integration
    void* memory_controller;
    void* hypervisor;
    void* gpu_interface;
    
    // Performance monitoring
    uint64_t total_instructions;
    uint64_t context_switches;
    std::atomic<uint64_t> system_time{0};
    
    // Thread management
    std::array<std::thread, XENON_CORES> core_threads;
    std::mutex cpu_mutex;
    
public:
    XenonCPU();
    ~XenonCPU();
    
    // Initialization and cleanup
    bool initialize();
    void shutdown();
    
    // Execution control
    bool start();
    void stop();
    void reset();
    bool is_running() const { return cpu_running.load(); }
    bool is_halted() const { return cpu_halted.load(); }
    
    // Core and thread access
    XenonCore* get_core(int core_id);
    XenonThread* get_thread(int core_id, int thread_id);
    XenonThread* get_hardware_thread(int hardware_thread_id);
    
    // Thread affinity and scheduling
    void set_thread_affinity(int hardware_thread_id, bool pinned);
    void set_thread_priority(int hardware_thread_id, int priority);
    int get_active_thread_count() const;
    
    // Memory and cache management
    L2Cache* get_l2_cache() { return &shared_l2_cache; }
    void lock_l2_for_gpu(uint32_t ways);
    void unlock_l2_from_gpu();
    void flush_all_caches();
    void invalidate_cache_line(uint64_t address);
    
    // System integration
    void set_memory_controller(void* controller) { memory_controller = controller; }
    void set_hypervisor(void* hv) { hypervisor = hv; }
    void set_gpu_interface(void* gpu) { gpu_interface = gpu; }
    
    // Performance monitoring
    uint64_t get_total_cycles() const { return total_cycles; }
    uint64_t get_total_instructions() const { return total_instructions; }
    double get_average_ipc() const;
    uint64_t get_context_switches() const { return context_switches; }
    uint64_t get_system_time() const { return system_time.load(); }
    
    // Debugging and diagnostics
    void dump_core_state(int core_id) const;
    void dump_thread_state(int core_id, int thread_id) const;
    void dump_cache_statistics() const;
    void enable_performance_counters(bool enable);
    
    // Big-endian support
    static uint32_t swap32(uint32_t value);
    static uint64_t swap64(uint64_t value);
    static uint16_t swap16(uint16_t value);
    
private:
    void core_execution_loop(int core_id);
    void update_performance_counters();
    void handle_system_calls(XenonThread* thread);
    void handle_hypervisor_calls(XenonThread* thread);
};

// PowerPC Instruction Set Implementation
class PowerPCInstructionSet {
public:
    // Arithmetic instructions
    static int execute_add(XenonThread* thread, const PowerPCInstruction& instr);
    static int execute_addi(XenonThread* thread, const PowerPCInstruction& instr);
    static int execute_addis(XenonThread* thread, const PowerPCInstruction& instr);
    static int execute_sub(XenonThread* thread, const PowerPCInstruction& instr);
    static int execute_mul(XenonThread* thread, const PowerPCInstruction& instr);
    static int execute_div(XenonThread* thread, const PowerPCInstruction& instr);
    
    // Load/Store instructions
    static int execute_lwz(XenonThread* thread, const PowerPCInstruction& instr);
    static int execute_lwzu(XenonThread* thread, const PowerPCInstruction& instr);
    static int execute_lbz(XenonThread* thread, const PowerPCInstruction& instr);
    static int execute_lhz(XenonThread* thread, const PowerPCInstruction& instr);
    static int execute_ld(XenonThread* thread, const PowerPCInstruction& instr);
    static int execute_stw(XenonThread* thread, const PowerPCInstruction& instr);
    static int execute_stwu(XenonThread* thread, const PowerPCInstruction& instr);
    static int execute_stb(XenonThread* thread, const PowerPCInstruction& instr);
    static int execute_sth(XenonThread* thread, const PowerPCInstruction& instr);
    static int execute_std(XenonThread* thread, const PowerPCInstruction& instr);
    
    // Branch instructions
    static int execute_b(XenonThread* thread, const PowerPCInstruction& instr);
    static int execute_bc(XenonThread* thread, const PowerPCInstruction& instr);
    static int execute_bclr(XenonThread* thread, const PowerPCInstruction& instr);
    static int execute_bcctr(XenonThread* thread, const PowerPCInstruction& instr);
    
    // Logical instructions
    static int execute_and(XenonThread* thread, const PowerPCInstruction& instr);
    static int execute_or(XenonThread* thread, const PowerPCInstruction& instr);
    static int execute_xor(XenonThread* thread, const PowerPCInstruction& instr);
    static int execute_rlwinm(XenonThread* thread, const PowerPCInstruction& instr);
    static int execute_rlwimi(XenonThread* thread, const PowerPCInstruction& instr);
    
    // Floating-point instructions
    static int execute_fadd(XenonThread* thread, const PowerPCInstruction& instr);
    static int execute_fsub(XenonThread* thread, const PowerPCInstruction& instr);
    static int execute_fmul(XenonThread* thread, const PowerPCInstruction& instr);
    static int execute_fdiv(XenonThread* thread, const PowerPCInstruction& instr);
    static int execute_lfd(XenonThread* thread, const PowerPCInstruction& instr);
    static int execute_stfd(XenonThread* thread, const PowerPCInstruction& instr);
    
    // VMX/AltiVec instructions
    static int execute_vmx_add(XenonThread* thread, const PowerPCInstruction& instr);
    static int execute_vmx_mul(XenonThread* thread, const PowerPCInstruction& instr);
    static int execute_vmx_load(XenonThread* thread, const PowerPCInstruction& instr);
    static int execute_vmx_store(XenonThread* thread, const PowerPCInstruction& instr);
    
    // System instructions
    static int execute_sc(XenonThread* thread, const PowerPCInstruction& instr);
    static int execute_mfspr(XenonThread* thread, const PowerPCInstruction& instr);
    static int execute_mtspr(XenonThread* thread, const PowerPCInstruction& instr);
    static int execute_mfmsr(XenonThread* thread, const PowerPCInstruction& instr);
    static int execute_mtmsr(XenonThread* thread, const PowerPCInstruction& instr);
    
    // Cache management instructions
    static int execute_dcbf(XenonThread* thread, const PowerPCInstruction& instr);
    static int execute_dcbi(XenonThread* thread, const PowerPCInstruction& instr);
    static int execute_dcbst(XenonThread* thread, const PowerPCInstruction& instr);
    static int execute_dcbt(XenonThread* thread, const PowerPCInstruction& instr);
    static int execute_dcbz(XenonThread* thread, const PowerPCInstruction& instr);
    static int execute_icbi(XenonThread* thread, const PowerPCInstruction& instr);
    
    // Comparison instructions
    static int execute_cmp(XenonThread* thread, const PowerPCInstruction& instr);
    static int execute_cmpi(XenonThread* thread, const PowerPCInstruction& instr);
    static int execute_cmpl(XenonThread* thread, const PowerPCInstruction& instr);
    static int execute_cmpli(XenonThread* thread, const PowerPCInstruction& instr);
};

// Hypervisor Interface
class XenonHypervisor {
public:
    static void handle_system_call(XenonThread* thread, uint32_t call_number);
    static void handle_hypervisor_call(XenonThread* thread, uint32_t call_number);
    static bool verify_secure_boot(const void* image, size_t size);
    static void initialize_security_engine();
};

#endif // XENON_CPU_H 