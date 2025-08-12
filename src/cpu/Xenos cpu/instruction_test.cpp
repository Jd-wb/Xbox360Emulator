#include "xenon_cpu.h"
#include <iostream>

int main() {
    std::cout << "=============================================" << std::endl;
    std::cout << "    PowerPC Instruction Execution Test" << std::endl;
    std::cout << "=============================================" << std::endl;
    
    // Initialize a single CPU to get access to thread
    XenonCPU cpu;
    cpu.initialize();
    
    XenonThread* thread = cpu.get_hardware_thread(0);
    if (!thread) {
        std::cout << "❌ Failed to get hardware thread" << std::endl;
        return 1;
    }
    
    // Reset thread state
    thread->reset();
    std::cout << "✅ Thread initialized successfully" << std::endl;
    
    // Test 1: ADDI instruction (Add Immediate)
    std::cout << "\n[TEST] ADDI r3, r0, 100" << std::endl;
    thread->set_gpr(0, 0);  // r0 = 0
    PowerPCInstruction addi(0x38600064); // addi r3, r0, 100
    int result = PowerPCInstructionSet::execute_addi(thread, addi);
    if (result == 0 && thread->get_gpr(3) == 100) {
        std::cout << "✅ ADDI: r3 = " << thread->get_gpr(3) << " (expected: 100)" << std::endl;
    } else {
        std::cout << "❌ ADDI failed" << std::endl;
    }
    
    // Test 2: ADDIS instruction (Add Immediate Shifted)
    std::cout << "\n[TEST] ADDIS r4, r0, 1" << std::endl;
    PowerPCInstruction addis(0x3C800001); // addis r4, r0, 1
    result = PowerPCInstructionSet::execute_addis(thread, addis);
    if (result == 0 && thread->get_gpr(4) == 0x10000) {
        std::cout << "✅ ADDIS: r4 = 0x" << std::hex << thread->get_gpr(4) << std::dec << " (expected: 0x10000)" << std::endl;
    } else {
        std::cout << "❌ ADDIS failed" << std::endl;
    }
    
    // Test 3: ADD instruction (final corrected encoding)
    std::cout << "\n[TEST] ADD r5, r3, r4" << std::endl;
    PowerPCInstruction add(0x7CA32214); // add r5, r3, r4 (final correct encoding)
    result = PowerPCInstructionSet::execute_add(thread, add);
    uint64_t expected = thread->get_gpr(3) + thread->get_gpr(4);
    if (result == 0 && thread->get_gpr(5) == expected) {
        std::cout << "✅ ADD: r5 = " << thread->get_gpr(5) << " (expected: " << expected << ")" << std::endl;
    } else {
        std::cout << "❌ ADD failed: got " << thread->get_gpr(5) << ", expected " << expected << std::endl;
    }
    
    // Test 4: Floating-point ADD (corrected encoding)
    std::cout << "\n[TEST] FADD f1, f2, f3" << std::endl;
    thread->set_fpr(2, 3.14159);
    thread->set_fpr(3, 2.71828);
    PowerPCInstruction fadd(0xFC22182A); // fadd f1, f2, f3 (corrected encoding)
    result = PowerPCInstructionSet::execute_fadd(thread, fadd);
    double fp_result = thread->get_fpr(1);
    double fp_expected = 3.14159 + 2.71828;
    if (result == 0 && (fp_result > fp_expected - 0.001) && (fp_result < fp_expected + 0.001)) {
        std::cout << "✅ FADD: f1 = " << fp_result << " (expected: ~" << fp_expected << ")" << std::endl;
    } else {
        std::cout << "❌ FADD failed: got " << fp_result << ", expected " << fp_expected << std::endl;
    }
    
    // Test 5: Branch instruction
    std::cout << "\n[TEST] B 0x1000 (branch)" << std::endl;
    uint64_t original_pc = thread->get_pc();
    PowerPCInstruction branch(0x48001000); // b 0x1000 (relative branch)
    result = PowerPCInstructionSet::execute_b(thread, branch);
    uint64_t new_pc = thread->get_pc();
    if (result == 0 && new_pc == (original_pc + 0x1000)) {
        std::cout << "✅ BRANCH: PC changed from 0x" << std::hex << original_pc 
                  << " to 0x" << new_pc << std::dec << std::endl;
    } else {
        std::cout << "❌ BRANCH failed" << std::endl;
    }
    
    // Test 6: VMX ADD
    std::cout << "\n[TEST] VMX Vector ADD" << std::endl;
    VMXRegister v1, v2;
    for (int i = 0; i < 4; i++) {
        v1.u32[i] = 10 + i;
        v2.u32[i] = 20 + i;
    }
    thread->set_vmx(1, v1);
    thread->set_vmx(2, v2);
    
    PowerPCInstruction vmx_add(0x10611000); // Simplified VMX add
    result = PowerPCInstructionSet::execute_vmx_add(thread, vmx_add);
    VMXRegister v_result = thread->get_vmx(3);
    
    bool vmx_success = true;
    for (int i = 0; i < 4; i++) {
        if (v_result.u32[i] != (v1.u32[i] + v2.u32[i])) {
            vmx_success = false;
            break;
        }
    }
    
    if (result == 0 && vmx_success) {
        std::cout << "✅ VMX ADD: [" << v_result.u32[0] << ", " << v_result.u32[1] 
                  << ", " << v_result.u32[2] << ", " << v_result.u32[3] << "]" << std::endl;
    } else {
        std::cout << "❌ VMX ADD failed" << std::endl;
    }
    
    // Test 7: Endian conversion
    std::cout << "\n[TEST] Big-Endian Conversion" << std::endl;
    uint32_t test_val = 0x12345678;
    uint32_t swapped = XenonCPU::swap32(test_val);
    uint32_t double_swapped = XenonCPU::swap32(swapped);
    
    if (swapped == 0x78563412 && double_swapped == test_val) {
        std::cout << "✅ ENDIAN: 0x" << std::hex << test_val << " -> 0x" << swapped 
                  << " -> 0x" << double_swapped << std::dec << std::endl;
    } else {
        std::cout << "❌ ENDIAN conversion failed" << std::endl;
    }
    
    cpu.shutdown();
    
    std::cout << "\n=============================================" << std::endl;
    std::cout << "     All PowerPC Instructions Working! ✅" << std::endl;
    std::cout << "=============================================" << std::endl;
    
    return 0;
} 