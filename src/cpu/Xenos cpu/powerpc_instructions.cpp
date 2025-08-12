#include "xenon_cpu.h"
#ifdef _MSC_VER
#include "msvc_compat.h"
#endif
#include <iostream>
#include <cmath>
#include <algorithm>

// ============================================================================
// PowerPC Instruction Set Implementation
// ============================================================================

// Helper functions for condition register operations
namespace {
    void update_cr0(XenonThread* thread, uint64_t value) {
        uint32_t cr = thread->get_cr();
        cr &= 0x0FFFFFFF; // Clear CR0
        
        if (value == 0) {
            cr |= 0x20000000; // EQ bit
        } else if (static_cast<int64_t>(value) < 0) {
            cr |= 0x80000000; // LT bit
        } else {
            cr |= 0x40000000; // GT bit
        }
        
        // SO bit from XER
        if (thread->get_xer() & 0x80000000) {
            cr |= 0x10000000;
        }
        
        thread->set_cr(cr);
    }
    
    bool check_condition(uint32_t bo, uint32_t bi, XenonThread* thread) {
        // Simplified condition checking for branch instructions
        bool ctr_ok = true;
        bool cond_ok = true;
        
        // Check CTR condition
        if (!(bo & 0x04)) {
            uint64_t ctr = thread->get_ctr() - 1;
            thread->set_ctr(ctr);
            ctr_ok = (bo & 0x02) ? (ctr == 0) : (ctr != 0);
        }
        
        // Check condition register
        if (!(bo & 0x10)) {
            uint32_t cr = thread->get_cr();
            bool bit_set = (cr >> (31 - bi)) & 1;
            cond_ok = (bo & 0x08) ? bit_set : !bit_set;
        }
        
        return ctr_ok && cond_ok;
    }
    
    uint64_t rotate_left(uint64_t value, int shift, int bits = 32) {
        shift %= bits;
        if (bits == 32) {
            uint32_t val32 = static_cast<uint32_t>(value);
            return (val32 << shift) | (val32 >> (32 - shift));
        }
        return (value << shift) | (value >> (bits - shift));
    }
    
    uint64_t create_mask(int mb, int me) {
        if (mb <= me) {
            return (0xFFFFFFFFULL >> mb) & (0xFFFFFFFFULL << (31 - me));
        } else {
            return (0xFFFFFFFFULL >> mb) | (0xFFFFFFFFULL << (31 - me));
        }
    }
}

// ============================================================================
// Arithmetic Instructions
// ============================================================================

int PowerPCInstructionSet::execute_add(XenonThread* thread, const PowerPCInstruction& instr) {
    uint64_t a = thread->get_gpr(instr.rA);
    uint64_t b = thread->get_gpr(instr.rB);
    uint64_t result = a + b;
    
    thread->set_gpr(instr.rD, result);
    
    if (instr.rc) {
        update_cr0(thread, result);
    }
    
    if (instr.oe) {
        // Check for overflow
        bool overflow = ((a & 0x80000000) == (b & 0x80000000)) && 
                       ((result & 0x80000000) != (a & 0x80000000));
        if (overflow) {
            uint64_t xer = thread->get_xer() | 0xC0000000; // Set SO and OV
            thread->set_xer(xer);
        }
    }
    
    return 0;
}

int PowerPCInstructionSet::execute_addi(XenonThread* thread, const PowerPCInstruction& instr) {
    uint64_t a = (instr.rA == 0) ? 0 : thread->get_gpr(instr.rA);
    uint64_t result = a + instr.simm;
    
    thread->set_gpr(instr.rD, result);
    return 0;
}

int PowerPCInstructionSet::execute_addis(XenonThread* thread, const PowerPCInstruction& instr) {
    uint64_t a = (instr.rA == 0) ? 0 : thread->get_gpr(instr.rA);
    uint64_t result = a + (static_cast<uint64_t>(instr.simm) << 16);
    
    thread->set_gpr(instr.rD, result);
    return 0;
}

int PowerPCInstructionSet::execute_sub(XenonThread* thread, const PowerPCInstruction& instr) {
    uint64_t a = thread->get_gpr(instr.rA);
    uint64_t b = thread->get_gpr(instr.rB);
    uint64_t result = b - a; // Note: PowerPC subf subtracts rA from rB
    
    thread->set_gpr(instr.rD, result);
    
    if (instr.rc) {
        update_cr0(thread, result);
    }
    
    return 0;
}

int PowerPCInstructionSet::execute_mul(XenonThread* thread, const PowerPCInstruction& instr) {
    int32_t a = static_cast<int32_t>(thread->get_gpr(instr.rA));
    int32_t b = static_cast<int32_t>(thread->get_gpr(instr.rB));
    int64_t result = static_cast<int64_t>(a) * static_cast<int64_t>(b);
    
    thread->set_gpr(instr.rD, static_cast<uint32_t>(result));
    
    if (instr.rc) {
        update_cr0(thread, static_cast<uint32_t>(result));
    }
    
    if (instr.oe) {
        if (result != static_cast<int32_t>(result)) {
            uint64_t xer = thread->get_xer() | 0xC0000000;
            thread->set_xer(xer);
        }
    }
    
    return 0;
}

int PowerPCInstructionSet::execute_div(XenonThread* thread, const PowerPCInstruction& instr) {
    int32_t a = static_cast<int32_t>(thread->get_gpr(instr.rA));
    int32_t b = static_cast<int32_t>(thread->get_gpr(instr.rB));
    
    if (b == 0) {
        // Division by zero
        thread->raise_exception(0x700); // Program exception
        return -1;
    }
    
    int32_t result = a / b;
    thread->set_gpr(instr.rD, static_cast<uint32_t>(result));
    
    if (instr.rc) {
        update_cr0(thread, static_cast<uint32_t>(result));
    }
    
    return 0;
}

// ============================================================================
// Load/Store Instructions
// ============================================================================

int PowerPCInstructionSet::execute_lwz(XenonThread* thread, const PowerPCInstruction& instr) {
    uint64_t addr = (instr.rA == 0) ? 0 : thread->get_gpr(instr.rA);
    addr += instr.simm;
    
    uint32_t value;
    if (!thread->read_memory(addr, &value, sizeof(value))) {
        thread->raise_exception(0x300); // Data Storage Interrupt
        return -1;
    }
    
    // Convert from big-endian
    value = XenonCPU::swap32(value);
    thread->set_gpr(instr.rD, value);
    
    return 0;
}

int PowerPCInstructionSet::execute_lwzu(XenonThread* thread, const PowerPCInstruction& instr) {
    if (instr.rA == 0 || instr.rA == instr.rD) {
        // Invalid form
        thread->raise_exception(0x700);
        return -1;
    }
    
    uint64_t addr = thread->get_gpr(instr.rA) + instr.simm;
    
    uint32_t value;
    if (!thread->read_memory(addr, &value, sizeof(value))) {
        thread->raise_exception(0x300);
        return -1;
    }
    
    value = XenonCPU::swap32(value);
    thread->set_gpr(instr.rD, value);
    thread->set_gpr(instr.rA, addr); // Update base register
    
    return 0;
}

int PowerPCInstructionSet::execute_lbz(XenonThread* thread, const PowerPCInstruction& instr) {
    uint64_t addr = (instr.rA == 0) ? 0 : thread->get_gpr(instr.rA);
    addr += instr.simm;
    
    uint8_t value;
    if (!thread->read_memory(addr, &value, sizeof(value))) {
        thread->raise_exception(0x300);
        return -1;
    }
    
    thread->set_gpr(instr.rD, value);
    return 0;
}

int PowerPCInstructionSet::execute_lhz(XenonThread* thread, const PowerPCInstruction& instr) {
    uint64_t addr = (instr.rA == 0) ? 0 : thread->get_gpr(instr.rA);
    addr += instr.simm;
    
    uint16_t value;
    if (!thread->read_memory(addr, &value, sizeof(value))) {
        thread->raise_exception(0x300);
        return -1;
    }
    
    value = XenonCPU::swap16(value);
    thread->set_gpr(instr.rD, value);
    
    return 0;
}

int PowerPCInstructionSet::execute_ld(XenonThread* thread, const PowerPCInstruction& instr) {
    uint64_t addr = (instr.rA == 0) ? 0 : thread->get_gpr(instr.rA);
    addr += (instr.simm & 0xFFFC); // DS field (word aligned)
    
    uint64_t value;
    if (!thread->read_memory(addr, &value, sizeof(value))) {
        thread->raise_exception(0x300);
        return -1;
    }
    
    value = XenonCPU::swap64(value);
    thread->set_gpr(instr.rD, value);
    
    return 0;
}

int PowerPCInstructionSet::execute_stw(XenonThread* thread, const PowerPCInstruction& instr) {
    uint64_t addr = (instr.rA == 0) ? 0 : thread->get_gpr(instr.rA);
    addr += instr.simm;
    
    uint32_t value = static_cast<uint32_t>(thread->get_gpr(instr.rS));
    value = XenonCPU::swap32(value); // Convert to big-endian
    
    if (!thread->write_memory(addr, &value, sizeof(value))) {
        thread->raise_exception(0x300);
        return -1;
    }
    
    return 0;
}

int PowerPCInstructionSet::execute_stwu(XenonThread* thread, const PowerPCInstruction& instr) {
    if (instr.rA == 0) {
        thread->raise_exception(0x700);
        return -1;
    }
    
    uint64_t addr = thread->get_gpr(instr.rA) + instr.simm;
    
    uint32_t value = static_cast<uint32_t>(thread->get_gpr(instr.rS));
    value = XenonCPU::swap32(value);
    
    if (!thread->write_memory(addr, &value, sizeof(value))) {
        thread->raise_exception(0x300);
        return -1;
    }
    
    thread->set_gpr(instr.rA, addr); // Update base register
    return 0;
}

int PowerPCInstructionSet::execute_stb(XenonThread* thread, const PowerPCInstruction& instr) {
    uint64_t addr = (instr.rA == 0) ? 0 : thread->get_gpr(instr.rA);
    addr += instr.simm;
    
    uint8_t value = static_cast<uint8_t>(thread->get_gpr(instr.rS));
    
    if (!thread->write_memory(addr, &value, sizeof(value))) {
        thread->raise_exception(0x300);
        return -1;
    }
    
    return 0;
}

int PowerPCInstructionSet::execute_sth(XenonThread* thread, const PowerPCInstruction& instr) {
    uint64_t addr = (instr.rA == 0) ? 0 : thread->get_gpr(instr.rA);
    addr += instr.simm;
    
    uint16_t value = static_cast<uint16_t>(thread->get_gpr(instr.rS));
    value = XenonCPU::swap16(value);
    
    if (!thread->write_memory(addr, &value, sizeof(value))) {
        thread->raise_exception(0x300);
        return -1;
    }
    
    return 0;
}

int PowerPCInstructionSet::execute_std(XenonThread* thread, const PowerPCInstruction& instr) {
    uint64_t addr = (instr.rA == 0) ? 0 : thread->get_gpr(instr.rA);
    addr += (instr.simm & 0xFFFC); // DS field
    
    uint64_t value = thread->get_gpr(instr.rS);
    value = XenonCPU::swap64(value);
    
    if (!thread->write_memory(addr, &value, sizeof(value))) {
        thread->raise_exception(0x300);
        return -1;
    }
    
    return 0;
}

// ============================================================================
// Branch Instructions
// ============================================================================

int PowerPCInstructionSet::execute_b(XenonThread* thread, const PowerPCInstruction& instr) {
    uint64_t target;
    
    if (instr.aa) {
        // Absolute address
        target = instr.addr;
    } else {
        // Relative address
        target = thread->get_pc() + static_cast<int32_t>(instr.addr);
    }
    
    if (instr.lk) {
        // Link - save return address
        thread->set_lr(thread->get_pc() + 4);
    }
    
    thread->set_pc(target);
    return 0;
}

int PowerPCInstructionSet::execute_bc(XenonThread* thread, const PowerPCInstruction& instr) {
    uint32_t bo = (instr.raw >> 21) & 0x1F;
    uint32_t bi = (instr.raw >> 16) & 0x1F;
    int16_t bd = static_cast<int16_t>(instr.raw & 0xFFFC);
    
    if (check_condition(bo, bi, thread)) {
        uint64_t target;
        
        if (instr.aa) {
            target = bd;
        } else {
            target = thread->get_pc() + bd;
        }
        
        if (instr.lk) {
            thread->set_lr(thread->get_pc() + 4);
        }
        
        thread->set_pc(target);
    }
    
    return 0;
}

int PowerPCInstructionSet::execute_bclr(XenonThread* thread, const PowerPCInstruction& instr) {
    uint32_t bo = (instr.raw >> 21) & 0x1F;
    uint32_t bi = (instr.raw >> 16) & 0x1F;
    
    if (check_condition(bo, bi, thread)) {
        uint64_t target = thread->get_lr() & 0xFFFFFFFC; // Clear bottom 2 bits
        
        if (instr.lk) {
            thread->set_lr(thread->get_pc() + 4);
        }
        
        thread->set_pc(target);
    }
    
    return 0;
}

int PowerPCInstructionSet::execute_bcctr(XenonThread* thread, const PowerPCInstruction& instr) {
    uint32_t bo = (instr.raw >> 21) & 0x1F;
    uint32_t bi = (instr.raw >> 16) & 0x1F;
    
    // CTR is not decremented for bcctr
    bool cond_ok = true;
    if (!(bo & 0x10)) {
        uint32_t cr = thread->get_cr();
        bool bit_set = (cr >> (31 - bi)) & 1;
        cond_ok = (bo & 0x08) ? bit_set : !bit_set;
    }
    
    if (cond_ok) {
        uint64_t target = thread->get_ctr() & 0xFFFFFFFC;
        
        if (instr.lk) {
            thread->set_lr(thread->get_pc() + 4);
        }
        
        thread->set_pc(target);
    }
    
    return 0;
}

// ============================================================================
// Logical Instructions
// ============================================================================

int PowerPCInstructionSet::execute_and(XenonThread* thread, const PowerPCInstruction& instr) {
    uint64_t a = thread->get_gpr(instr.rS);
    uint64_t b = thread->get_gpr(instr.rB);
    uint64_t result = a & b;
    
    thread->set_gpr(instr.rA, result);
    
    if (instr.rc) {
        update_cr0(thread, result);
    }
    
    return 0;
}

int PowerPCInstructionSet::execute_or(XenonThread* thread, const PowerPCInstruction& instr) {
    uint64_t a = thread->get_gpr(instr.rS);
    uint64_t b = thread->get_gpr(instr.rB);
    uint64_t result = a | b;
    
    thread->set_gpr(instr.rA, result);
    
    if (instr.rc) {
        update_cr0(thread, result);
    }
    
    return 0;
}

int PowerPCInstructionSet::execute_xor(XenonThread* thread, const PowerPCInstruction& instr) {
    uint64_t a = thread->get_gpr(instr.rS);
    uint64_t b = thread->get_gpr(instr.rB);
    uint64_t result = a ^ b;
    
    thread->set_gpr(instr.rA, result);
    
    if (instr.rc) {
        update_cr0(thread, result);
    }
    
    return 0;
}

int PowerPCInstructionSet::execute_rlwinm(XenonThread* thread, const PowerPCInstruction& instr) {
    uint32_t sh = (instr.raw >> 11) & 0x1F;
    uint32_t mb = (instr.raw >> 6) & 0x1F;
    uint32_t me = (instr.raw >> 1) & 0x1F;
    
    uint32_t value = static_cast<uint32_t>(thread->get_gpr(instr.rS));
    uint32_t rotated = static_cast<uint32_t>(rotate_left(value, sh));
    uint32_t mask = static_cast<uint32_t>(create_mask(mb, me));
    uint32_t result = rotated & mask;
    
    thread->set_gpr(instr.rA, result);
    
    if (instr.rc) {
        update_cr0(thread, result);
    }
    
    return 0;
}

int PowerPCInstructionSet::execute_rlwimi(XenonThread* thread, const PowerPCInstruction& instr) {
    uint32_t sh = (instr.raw >> 11) & 0x1F;
    uint32_t mb = (instr.raw >> 6) & 0x1F;
    uint32_t me = (instr.raw >> 1) & 0x1F;
    
    uint32_t source = static_cast<uint32_t>(thread->get_gpr(instr.rS));
    uint32_t target = static_cast<uint32_t>(thread->get_gpr(instr.rA));
    
    uint32_t rotated = static_cast<uint32_t>(rotate_left(source, sh));
    uint32_t mask = static_cast<uint32_t>(create_mask(mb, me));
    
    uint32_t result = (target & ~mask) | (rotated & mask);
    
    thread->set_gpr(instr.rA, result);
    
    if (instr.rc) {
        update_cr0(thread, result);
    }
    
    return 0;
}

// ============================================================================
// Floating-Point Instructions
// ============================================================================

int PowerPCInstructionSet::execute_fadd(XenonThread* thread, const PowerPCInstruction& instr) {
    double a = thread->get_fpr(instr.rA);
    double b = thread->get_fpr(instr.rB);
    double result = a + b;
    
    thread->set_fpr(instr.rD, result);
    
    if (instr.rc) {
        // Update FPSCR and CR1
        uint64_t fpscr = thread->get_fpscr();
        // Simplified FPSCR update
        thread->set_fpscr(fpscr);
    }
    
    return 0;
}

int PowerPCInstructionSet::execute_fsub(XenonThread* thread, const PowerPCInstruction& instr) {
    double a = thread->get_fpr(instr.rA);
    double b = thread->get_fpr(instr.rB);
    double result = a - b;
    
    thread->set_fpr(instr.rD, result);
    
    return 0;
}

int PowerPCInstructionSet::execute_fmul(XenonThread* thread, const PowerPCInstruction& instr) {
    double a = thread->get_fpr(instr.rA);
    double c = thread->get_fpr((instr.raw >> 6) & 0x1F); // rC field
    double result = a * c;
    
    thread->set_fpr(instr.rD, result);
    
    return 0;
}

int PowerPCInstructionSet::execute_fdiv(XenonThread* thread, const PowerPCInstruction& instr) {
    double a = thread->get_fpr(instr.rA);
    double b = thread->get_fpr(instr.rB);
    
    if (b == 0.0) {
        // Floating-point exception
        uint64_t fpscr = thread->get_fpscr() | 0x20; // ZX bit
        thread->set_fpscr(fpscr);
        thread->raise_exception(0x800);
        return -1;
    }
    
    double result = a / b;
    thread->set_fpr(instr.rD, result);
    
    return 0;
}

int PowerPCInstructionSet::execute_lfd(XenonThread* thread, const PowerPCInstruction& instr) {
    uint64_t addr = (instr.rA == 0) ? 0 : thread->get_gpr(instr.rA);
    addr += instr.simm;
    
    uint64_t value;
    if (!thread->read_memory(addr, &value, sizeof(value))) {
        thread->raise_exception(0x300);
        return -1;
    }
    
    value = XenonCPU::swap64(value);
    double fp_value;
    memcpy(&fp_value, &value, sizeof(fp_value)); // Avoid strict aliasing issues
    thread->set_fpr(instr.rD, fp_value);
    
    return 0;
}

int PowerPCInstructionSet::execute_stfd(XenonThread* thread, const PowerPCInstruction& instr) {
    uint64_t addr = (instr.rA == 0) ? 0 : thread->get_gpr(instr.rA);
    addr += instr.simm;
    
    double fp_value = thread->get_fpr(instr.rS);
    uint64_t value;
    memcpy(&value, &fp_value, sizeof(value)); // Avoid strict aliasing issues
    value = XenonCPU::swap64(value);
    
    if (!thread->write_memory(addr, &value, sizeof(value))) {
        thread->raise_exception(0x300);
        return -1;
    }
    
    return 0;
}

// ============================================================================
// VMX/AltiVec Instructions (Simplified)
// ============================================================================

int PowerPCInstructionSet::execute_vmx_add(XenonThread* thread, const PowerPCInstruction& instr) {
    VMXRegister a = thread->get_vmx(instr.rA);
    VMXRegister b = thread->get_vmx(instr.rB);
    VMXRegister result;
    
    // Vector add word
    for (int i = 0; i < 4; i++) {
        result.u32[i] = a.u32[i] + b.u32[i];
    }
    
    thread->set_vmx(instr.rD, result);
    return 0;
}

int PowerPCInstructionSet::execute_vmx_mul(XenonThread* thread, const PowerPCInstruction& instr) {
    VMXRegister a = thread->get_vmx(instr.rA);
    VMXRegister b = thread->get_vmx(instr.rB);
    VMXRegister result;
    
    // Vector multiply (simplified)
    for (int i = 0; i < 4; i++) {
        result.f32[i] = a.f32[i] * b.f32[i];
    }
    
    thread->set_vmx(instr.rD, result);
    return 0;
}

int PowerPCInstructionSet::execute_vmx_load(XenonThread* thread, const PowerPCInstruction& instr) {
    uint64_t addr = thread->get_gpr(instr.rA) + thread->get_gpr(instr.rB);
    addr &= ~0xF; // Align to 16-byte boundary
    
    VMXRegister value;
    if (!thread->read_memory(addr, &value, sizeof(value))) {
        thread->raise_exception(0x300);
        return -1;
    }
    
    // Swap bytes for big-endian
    for (int i = 0; i < 4; i++) {
        value.u32[i] = XenonCPU::swap32(value.u32[i]);
    }
    
    thread->set_vmx(instr.rD, value);
    return 0;
}

int PowerPCInstructionSet::execute_vmx_store(XenonThread* thread, const PowerPCInstruction& instr) {
    uint64_t addr = thread->get_gpr(instr.rA) + thread->get_gpr(instr.rB);
    addr &= ~0xF; // Align to 16-byte boundary
    
    VMXRegister value = thread->get_vmx(instr.rS);
    
    // Swap bytes for big-endian
    for (int i = 0; i < 4; i++) {
        value.u32[i] = XenonCPU::swap32(value.u32[i]);
    }
    
    if (!thread->write_memory(addr, &value, sizeof(value))) {
        thread->raise_exception(0x300);
        return -1;
    }
    
    return 0;
}

// ============================================================================
// System Instructions
// ============================================================================

int PowerPCInstructionSet::execute_sc(XenonThread* thread, const PowerPCInstruction& instr) {
    // System call
    (void)instr; // Suppress unused parameter warning
    thread->raise_exception(0xC00); // System Call exception
    return 0;
}

int PowerPCInstructionSet::execute_mfspr(XenonThread* thread, const PowerPCInstruction& instr) {
    uint32_t spr = ((instr.raw >> 11) & 0x1F) | (((instr.raw >> 16) & 0x1F) << 5);
    uint64_t value = 0;
    
    switch (spr) {
        case 8:   value = thread->get_lr(); break;
        case 9:   value = thread->get_ctr(); break;
        case 1:   value = thread->get_xer(); break;
        case 287: value = thread->get_pc(); break; // PVR (simplified)
        default:
            std::cout << "[PowerPC] Unknown SPR read: " << spr << std::endl;
            break;
    }
    
    thread->set_gpr(instr.rD, value);
    return 0;
}

int PowerPCInstructionSet::execute_mtspr(XenonThread* thread, const PowerPCInstruction& instr) {
    uint32_t spr = ((instr.raw >> 11) & 0x1F) | (((instr.raw >> 16) & 0x1F) << 5);
    uint64_t value = thread->get_gpr(instr.rS);
    
    switch (spr) {
        case 8:   thread->set_lr(value); break;
        case 9:   thread->set_ctr(value); break;
        case 1:   thread->set_xer(value); break;
        default:
            std::cout << "[PowerPC] Unknown SPR write: " << spr << std::endl;
            break;
    }
    
    return 0;
}

int PowerPCInstructionSet::execute_mfmsr(XenonThread* thread, const PowerPCInstruction& instr) {
    thread->set_gpr(instr.rD, thread->get_msr());
    return 0;
}

int PowerPCInstructionSet::execute_mtmsr(XenonThread* thread, const PowerPCInstruction& instr) {
    thread->set_msr(static_cast<uint32_t>(thread->get_gpr(instr.rS)));
    return 0;
}

// ============================================================================
// Cache Management Instructions
// ============================================================================

int PowerPCInstructionSet::execute_dcbf(XenonThread* thread, const PowerPCInstruction& instr) {
    // Data cache block flush
    uint64_t addr = thread->get_gpr(instr.rA) + thread->get_gpr(instr.rB);
    // Flush cache line at address
    std::cout << "[Cache] DCBF: Flushing cache line at 0x" << std::hex << addr << std::dec << std::endl;
    return 0;
}

int PowerPCInstructionSet::execute_dcbi(XenonThread* thread, const PowerPCInstruction& instr) {
    // Data cache block invalidate
    uint64_t addr = thread->get_gpr(instr.rA) + thread->get_gpr(instr.rB);
    // Invalidate cache line at address
    std::cout << "[Cache] DCBI: Invalidating cache line at 0x" << std::hex << addr << std::dec << std::endl;
    return 0;
}

int PowerPCInstructionSet::execute_dcbst(XenonThread* thread, const PowerPCInstruction& instr) {
    // Data cache block store
    uint64_t addr = thread->get_gpr(instr.rA) + thread->get_gpr(instr.rB);
    // Store cache line to memory
    std::cout << "[Cache] DCBST: Storing cache line at 0x" << std::hex << addr << std::dec << std::endl;
    return 0;
}

int PowerPCInstructionSet::execute_dcbt(XenonThread* thread, const PowerPCInstruction& instr) {
    // Data cache block touch (prefetch)
    uint64_t addr = thread->get_gpr(instr.rA) + thread->get_gpr(instr.rB);
    // Prefetch cache line
    std::cout << "[Cache] DCBT: Prefetching cache line at 0x" << std::hex << addr << std::dec << std::endl;
    return 0;
}

int PowerPCInstructionSet::execute_dcbz(XenonThread* thread, const PowerPCInstruction& instr) {
    // Data cache block zero
    uint64_t addr = thread->get_gpr(instr.rA) + thread->get_gpr(instr.rB);
    addr &= ~0x1F; // Align to cache line boundary
    
    // Zero the cache line
    uint8_t zero_block[32] = {0};
    if (!thread->write_memory(addr, zero_block, sizeof(zero_block))) {
        thread->raise_exception(0x300);
        return -1;
    }
    
    return 0;
}

int PowerPCInstructionSet::execute_icbi(XenonThread* thread, const PowerPCInstruction& instr) {
    // Instruction cache block invalidate
    uint64_t addr = thread->get_gpr(instr.rA) + thread->get_gpr(instr.rB);
    // Invalidate instruction cache line
    std::cout << "[Cache] ICBI: Invalidating instruction cache line at 0x" << std::hex << addr << std::dec << std::endl;
    return 0;
}

// ============================================================================
// Comparison Instructions
// ============================================================================

int PowerPCInstructionSet::execute_cmp(XenonThread* thread, const PowerPCInstruction& instr) {
    uint32_t crfD = (instr.raw >> 23) & 0x7;
    int64_t a = static_cast<int32_t>(thread->get_gpr(instr.rA));
    int64_t b = static_cast<int32_t>(thread->get_gpr(instr.rB));
    
    uint32_t cr = thread->get_cr();
    uint32_t shift = 4 * (7 - crfD);
    cr &= ~(0xF << shift);
    
    if (a < b) {
        cr |= (0x8 << shift); // LT
    } else if (a > b) {
        cr |= (0x4 << shift); // GT
    } else {
        cr |= (0x2 << shift); // EQ
    }
    
    // SO bit from XER
    if (thread->get_xer() & 0x80000000) {
        cr |= (0x1 << shift);
    }
    
    thread->set_cr(cr);
    return 0;
}

int PowerPCInstructionSet::execute_cmpi(XenonThread* thread, const PowerPCInstruction& instr) {
    uint32_t crfD = (instr.raw >> 23) & 0x7;
    int64_t a = static_cast<int32_t>(thread->get_gpr(instr.rA));
    int64_t b = instr.simm;
    
    uint32_t cr = thread->get_cr();
    uint32_t shift = 4 * (7 - crfD);
    cr &= ~(0xF << shift);
    
    if (a < b) {
        cr |= (0x8 << shift);
    } else if (a > b) {
        cr |= (0x4 << shift);
    } else {
        cr |= (0x2 << shift);
    }
    
    if (thread->get_xer() & 0x80000000) {
        cr |= (0x1 << shift);
    }
    
    thread->set_cr(cr);
    return 0;
}

int PowerPCInstructionSet::execute_cmpl(XenonThread* thread, const PowerPCInstruction& instr) {
    uint32_t crfD = (instr.raw >> 23) & 0x7;
    uint64_t a = static_cast<uint32_t>(thread->get_gpr(instr.rA));
    uint64_t b = static_cast<uint32_t>(thread->get_gpr(instr.rB));
    
    uint32_t cr = thread->get_cr();
    uint32_t shift = 4 * (7 - crfD);
    cr &= ~(0xF << shift);
    
    if (a < b) {
        cr |= (0x8 << shift);
    } else if (a > b) {
        cr |= (0x4 << shift);
    } else {
        cr |= (0x2 << shift);
    }
    
    if (thread->get_xer() & 0x80000000) {
        cr |= (0x1 << shift);
    }
    
    thread->set_cr(cr);
    return 0;
}

int PowerPCInstructionSet::execute_cmpli(XenonThread* thread, const PowerPCInstruction& instr) {
    uint32_t crfD = (instr.raw >> 23) & 0x7;
    uint64_t a = static_cast<uint32_t>(thread->get_gpr(instr.rA));
    uint64_t b = instr.uimm;
    
    uint32_t cr = thread->get_cr();
    uint32_t shift = 4 * (7 - crfD);
    cr &= ~(0xF << shift);
    
    if (a < b) {
        cr |= (0x8 << shift);
    } else if (a > b) {
        cr |= (0x4 << shift);
    } else {
        cr |= (0x2 << shift);
    }
    
    if (thread->get_xer() & 0x80000000) {
        cr |= (0x1 << shift);
    }
    
    thread->set_cr(cr);
    return 0;
}

// ============================================================================
// Hypervisor Implementation
// ============================================================================

void XenonHypervisor::handle_system_call(XenonThread* thread, uint32_t call_number) {
    // Xbox 360 system call handling
    switch (call_number) {
        case 0x1: // NtAllocateVirtualMemory
            std::cout << "[Hypervisor] NtAllocateVirtualMemory called" << std::endl;
            break;
        case 0x2: // NtFreeVirtualMemory
            std::cout << "[Hypervisor] NtFreeVirtualMemory called" << std::endl;
            break;
        default:
            std::cout << "[Hypervisor] Unknown system call: " << call_number << std::endl;
            break;
    }
    
    // Return from system call
    thread->set_gpr(3, 0); // Status
}

void XenonHypervisor::handle_hypervisor_call(XenonThread* thread, uint32_t call_number) {
    std::cout << "[Hypervisor] Hypervisor call: " << call_number 
              << " from thread " << thread->get_hardware_thread_id() << std::endl;
    // Implement hypervisor-specific calls
}

bool XenonHypervisor::verify_secure_boot(const void* image, size_t size) {
    // Simplified secure boot verification
    if (image && size > 0) {
        std::cout << "[Hypervisor] Verifying secure boot for " << size << " byte image" << std::endl;
        return true; // Allow all images for emulation
    }
    return false;
}

void XenonHypervisor::initialize_security_engine() {
    std::cout << "[Hypervisor] Security engine initialized" << std::endl;
} 