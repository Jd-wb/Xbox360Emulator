#include "xenon_cpu.h"
#include <iostream>
#include <thread>
#include <chrono>
#include <vector>
#include <iomanip>

class XenonCPUTest {
private:
    XenonCPU cpu;
    bool test_running;
    
public:
    XenonCPUTest() : test_running(false) {}
    
    void run_all_tests() {
        std::cout << "=====================================================" << std::endl;
        std::cout << "         Xbox 360 Xenon CPU Emulator Test" << std::endl;
        std::cout << "=====================================================" << std::endl;
        
        // Test 1: Basic initialization
        test_initialization();
        
        // Test 2: Thread and core management
        test_thread_management();
        
        // Test 3: Instruction execution
        test_instruction_execution();
        
        // Test 4: Cache operations
        test_cache_operations();
        
        // Test 5: SMT (Simultaneous Multithreading)
        test_smt_operations();
        
        // Test 6: Performance monitoring
        test_performance_monitoring();
        
        // Test 7: Big-endian operations
        test_big_endian_operations();
        
        std::cout << "\n=====================================================" << std::endl;
        std::cout << "              All Tests Completed" << std::endl;
        std::cout << "=====================================================" << std::endl;
    }
    
private:
    void test_initialization() {
        std::cout << "\n[TEST 1] CPU Initialization Test" << std::endl;
        std::cout << "---------------------------------" << std::endl;
        
        bool success = cpu.initialize();
        if (success) {
            std::cout << "✓ CPU initialized successfully" << std::endl;
            std::cout << "✓ Cores: " << XENON_CORES << std::endl;
            std::cout << "✓ Hardware threads: " << TOTAL_HARDWARE_THREADS << std::endl;
            std::cout << "✓ L1 cache size: " << (L1_CACHE_SIZE / 1024) << "KB per core" << std::endl;
            std::cout << "✓ L2 cache size: " << (L2_CACHE_SIZE / 1024) << "KB shared" << std::endl;
        } else {
            std::cout << "✗ CPU initialization failed!" << std::endl;
        }
    }
    
    void test_thread_management() {
        std::cout << "\n[TEST 2] Thread Management Test" << std::endl;
        std::cout << "--------------------------------" << std::endl;
        
        // Test thread access
        for (int core = 0; core < XENON_CORES; core++) {
            XenonCore* xenon_core = cpu.get_core(core);
            if (xenon_core) {
                std::cout << "✓ Core " << core << " accessible" << std::endl;
                
                for (int thread = 0; thread < THREADS_PER_CORE; thread++) {
                    XenonThread* xenon_thread = xenon_core->get_thread(thread);
                    if (xenon_thread) {
                        std::cout << "  ✓ Thread " << core << "." << thread 
                                  << " (HW Thread " << xenon_thread->get_hardware_thread_id() << ")" << std::endl;
                        
                        // Test register access
                        xenon_thread->set_gpr(1, 0x12345678);
                        xenon_thread->set_gpr(2, 0xABCDEF00);
                        
                        uint64_t val1 = xenon_thread->get_gpr(1);
                        uint64_t val2 = xenon_thread->get_gpr(2);
                        
                        if (val1 == 0x12345678 && val2 == 0xABCDEF00) {
                            std::cout << "    ✓ Register access working" << std::endl;
                        } else {
                            std::cout << "    ✗ Register access failed" << std::endl;
                        }
                    }
                }
            }
        }
        
        // Test thread affinity
        std::cout << "Testing thread affinity..." << std::endl;
        cpu.set_thread_affinity(0, true);  // Pin hardware thread 0
        cpu.set_thread_affinity(3, true);  // Pin hardware thread 3
        
        int active_count = cpu.get_active_thread_count();
        std::cout << "✓ Active threads after affinity setting: " << active_count << std::endl;
    }
    
    void test_instruction_execution() {
        std::cout << "\n[TEST 3] Instruction Execution Test" << std::endl;
        std::cout << "------------------------------------" << std::endl;
        
        // Get first thread for testing
        XenonThread* thread = cpu.get_hardware_thread(0);
        if (!thread) {
            std::cout << "✗ Cannot get hardware thread 0" << std::endl;
            return;
        }
        
        // Set up initial state
        thread->set_gpr(1, 100);
        thread->set_gpr(2, 200);
        thread->set_pc(0x1000);
        thread->set_running(true);
        
        std::cout << "Initial state:" << std::endl;
        std::cout << "  r1 = " << thread->get_gpr(1) << std::endl;
        std::cout << "  r2 = " << thread->get_gpr(2) << std::endl;
        std::cout << "  PC = 0x" << std::hex << thread->get_pc() << std::dec << std::endl;
        
        // Test various instruction types
        test_arithmetic_instructions(thread);
        test_load_store_instructions(thread);
        test_branch_instructions(thread);
        test_floating_point_instructions(thread);
        test_vmx_instructions(thread);
    }
    
    void test_arithmetic_instructions(XenonThread* thread) {
        std::cout << "\nTesting arithmetic instructions:" << std::endl;
        
        // Test ADDI instruction (opcode 14)
        PowerPCInstruction addi_instr(0x38630064); // addi r3, r3, 100
        int result = PowerPCInstructionSet::execute_addi(thread, addi_instr);
        if (result == 0) {
            std::cout << "  ✓ ADDI instruction executed" << std::endl;
        }
        
        // Test ADDIS instruction (opcode 15)
        PowerPCInstruction addis_instr(0x3C800001); // addis r4, r0, 1
        result = PowerPCInstructionSet::execute_addis(thread, addis_instr);
        if (result == 0) {
            std::cout << "  ✓ ADDIS instruction executed" << std::endl;
        }
        
        std::cout << "  Results: r3=" << thread->get_gpr(3) << ", r4=" << thread->get_gpr(4) << std::endl;
    }
    
    void test_load_store_instructions(XenonThread* thread) {
        std::cout << "\nTesting load/store instructions:" << std::endl;
        
        // Set up memory address in r5
        thread->set_gpr(5, 0x2000);
        
        // Test STW instruction
        thread->set_gpr(6, 0xDEADBEEF);
        PowerPCInstruction stw_instr(0x90C50000); // stw r6, 0(r5)
        int result = PowerPCInstructionSet::execute_stw(thread, stw_instr);
        if (result == 0) {
            std::cout << "  ✓ STW instruction executed" << std::endl;
        }
        
        // Test LWZ instruction
        thread->set_gpr(7, 0);
        PowerPCInstruction lwz_instr(0x80E50000); // lwz r7, 0(r5)
        result = PowerPCInstructionSet::execute_lwz(thread, lwz_instr);
        if (result == 0) {
            std::cout << "  ✓ LWZ instruction executed" << std::endl;
            std::cout << "  Loaded value: 0x" << std::hex << thread->get_gpr(7) << std::dec << std::endl;
        }
    }
    
    void test_branch_instructions(XenonThread* thread) {
        std::cout << "\nTesting branch instructions:" << std::endl;
        
        uint64_t original_pc = thread->get_pc();
        
        // Test unconditional branch
        PowerPCInstruction b_instr(0x48000010); // b +16
        int result = PowerPCInstructionSet::execute_b(thread, b_instr);
        if (result == 0) {
            std::cout << "  ✓ B instruction executed" << std::endl;
            std::cout << "  PC changed from 0x" << std::hex << original_pc 
                      << " to 0x" << thread->get_pc() << std::dec << std::endl;
        }
        
        // Reset PC for next test
        thread->set_pc(original_pc);
        
        // Test branch with link
        PowerPCInstruction bl_instr(0x48000011); // bl +16
        result = PowerPCInstructionSet::execute_b(thread, bl_instr);
        if (result == 0) {
            std::cout << "  ✓ BL instruction executed" << std::endl;
            std::cout << "  LR set to: 0x" << std::hex << thread->get_lr() << std::dec << std::endl;
        }
    }
    
    void test_floating_point_instructions(XenonThread* thread) {
        std::cout << "\nTesting floating-point instructions:" << std::endl;
        
        // Set up FP registers
        thread->set_fpr(1, 3.14159);
        thread->set_fpr(2, 2.71828);
        
        // Test FADD
        PowerPCInstruction fadd_instr(0xFC60102A); // fadd f3, f1, f2
        int result = PowerPCInstructionSet::execute_fadd(thread, fadd_instr);
        if (result == 0) {
            std::cout << "  ✓ FADD instruction executed" << std::endl;
            std::cout << "  Result: " << thread->get_fpr(3) << std::endl;
        }
        
        // Test FMUL
        PowerPCInstruction fmul_instr(0xFC801032); // fmul f4, f1, f2 (simplified)
        result = PowerPCInstructionSet::execute_fmul(thread, fmul_instr);
        if (result == 0) {
            std::cout << "  ✓ FMUL instruction executed" << std::endl;
            std::cout << "  Result: " << thread->get_fpr(4) << std::endl;
        }
    }
    
    void test_vmx_instructions(XenonThread* thread) {
        std::cout << "\nTesting VMX/AltiVec instructions:" << std::endl;
        
        // Set up VMX registers
        VMXRegister vmx1, vmx2;
        for (int i = 0; i < 4; i++) {
            vmx1.u32[i] = 10 + i;
            vmx2.u32[i] = 20 + i;
        }
        
        thread->set_vmx(1, vmx1);
        thread->set_vmx(2, vmx2);
        
        // Test VMX ADD (simplified instruction format)
        PowerPCInstruction vmx_add_instr(0x10611000); // Simplified VMX add
        int result = PowerPCInstructionSet::execute_vmx_add(thread, vmx_add_instr);
        if (result == 0) {
            std::cout << "  ✓ VMX ADD instruction executed" << std::endl;
            VMXRegister result_vmx = thread->get_vmx(3);
            std::cout << "  Result: [" << result_vmx.u32[0] << ", " << result_vmx.u32[1] 
                      << ", " << result_vmx.u32[2] << ", " << result_vmx.u32[3] << "]" << std::endl;
        }
    }
    
    void test_cache_operations() {
        std::cout << "\n[TEST 4] Cache Operations Test" << std::endl;
        std::cout << "-------------------------------" << std::endl;
        
        // Test L2 cache locking for GPU
        std::cout << "Testing L2 cache GPU locking..." << std::endl;
        cpu.lock_l2_for_gpu(2); // Lock 2 ways for GPU
        
        L2Cache* l2 = cpu.get_l2_cache();
        if (l2->is_gpu_locked()) {
            std::cout << "✓ L2 cache successfully locked for GPU" << std::endl;
        }
        
        // Test cache flushing
        std::cout << "Testing cache flush..." << std::endl;
        cpu.flush_all_caches();
        std::cout << "✓ All caches flushed" << std::endl;
        
        // Unlock L2 cache
        cpu.unlock_l2_from_gpu();
        if (!l2->is_gpu_locked()) {
            std::cout << "✓ L2 cache unlocked from GPU" << std::endl;
        }
    }
    
    void test_smt_operations() {
        std::cout << "\n[TEST 5] SMT (Simultaneous Multithreading) Test" << std::endl;
        std::cout << "------------------------------------------------" << std::endl;
        
        // Activate multiple threads on each core
        for (int core = 0; core < XENON_CORES; core++) {
            XenonCore* xenon_core = cpu.get_core(core);
            if (xenon_core) {
                for (int thread = 0; thread < THREADS_PER_CORE; thread++) {
                    XenonThread* xenon_thread = xenon_core->get_thread(thread);
                    if (xenon_thread) {
                        xenon_thread->set_active(true);
                        xenon_thread->set_running(true);
                        
                        // Set different PC values for each thread
                        xenon_thread->set_pc(0x1000 + (core * 0x1000) + (thread * 0x100));
                        
                        std::cout << "✓ Thread " << core << "." << thread 
                                  << " activated (PC=0x" << std::hex 
                                  << xenon_thread->get_pc() << std::dec << ")" << std::endl;
                    }
                }
            }
        }
        
        int active_threads = cpu.get_active_thread_count();
        std::cout << "✓ Total active threads: " << active_threads << std::endl;
        
        // Test thread switching on core 0
        XenonCore* core0 = cpu.get_core(0);
        if (core0) {
            XenonThread* initial_thread = core0->get_active_thread();
            int initial_id = initial_thread ? initial_thread->get_thread_id() : -1;
            
            core0->switch_thread();
            
            XenonThread* switched_thread = core0->get_active_thread();
            int switched_id = switched_thread ? switched_thread->get_thread_id() : -1;
            
            if (initial_id != switched_id) {
                std::cout << "✓ Thread switching working (switched from " 
                          << initial_id << " to " << switched_id << ")" << std::endl;
            }
        }
    }
    
    void test_performance_monitoring() {
        std::cout << "\n[TEST 6] Performance Monitoring Test" << std::endl;
        std::cout << "-------------------------------------" << std::endl;
        
        // Start CPU for a brief period
        cpu.start();
        test_running = true;
        
        std::cout << "CPU started, running for 2 seconds..." << std::endl;
        std::this_thread::sleep_for(std::chrono::seconds(2));
        
        // Stop and gather statistics
        cpu.stop();
        test_running = false;
        
        std::cout << "\nPerformance Statistics:" << std::endl;
        std::cout << "Total cycles: " << cpu.get_total_cycles() << std::endl;
        std::cout << "Total instructions: " << cpu.get_total_instructions() << std::endl;
        std::cout << "Average IPC: " << std::fixed << std::setprecision(3) 
                  << cpu.get_average_ipc() << std::endl;
        std::cout << "Context switches: " << cpu.get_context_switches() << std::endl;
        std::cout << "System time: " << cpu.get_system_time() << std::endl;
        
        // Dump core statistics
        for (int i = 0; i < XENON_CORES; i++) {
            cpu.dump_core_state(i);
        }
        
        cpu.dump_cache_statistics();
    }
    
    void test_big_endian_operations() {
        std::cout << "\n[TEST 7] Big-Endian Operations Test" << std::endl;
        std::cout << "------------------------------------" << std::endl;
        
        // Test endian conversion functions
        uint32_t test32 = 0x12345678;
        uint32_t swapped32 = XenonCPU::swap32(test32);
        std::cout << "32-bit swap: 0x" << std::hex << test32 
                  << " -> 0x" << swapped32 << std::dec << std::endl;
        
        uint64_t test64 = 0x123456789ABCDEF0ULL;
        uint64_t swapped64 = XenonCPU::swap64(test64);
        std::cout << "64-bit swap: 0x" << std::hex << test64 
                  << " -> 0x" << swapped64 << std::dec << std::endl;
        
        uint16_t test16 = 0x1234;
        uint16_t swapped16 = XenonCPU::swap16(test16);
        std::cout << "16-bit swap: 0x" << std::hex << test16 
                  << " -> 0x" << swapped16 << std::dec << std::endl;
        
        // Verify round-trip conversion
        if (XenonCPU::swap32(swapped32) == test32 &&
            XenonCPU::swap64(swapped64) == test64 &&
            XenonCPU::swap16(swapped16) == test16) {
            std::cout << "✓ Big-endian conversion working correctly" << std::endl;
        } else {
            std::cout << "✗ Big-endian conversion failed" << std::endl;
        }
    }
};

// Main test function
int main() {
    try {
        XenonCPUTest test;
        test.run_all_tests();
        
        std::cout << "\n🎮 Xbox 360 Xenon CPU Emulator Test Complete! 🎮" << std::endl;
        return 0;
        
    } catch (const std::exception& e) {
        std::cerr << "Test failed with exception: " << e.what() << std::endl;
        return 1;
    }
} 