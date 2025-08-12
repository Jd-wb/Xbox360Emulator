#include "xenon_cpu.h"
#include <iostream>
#include <iomanip>

int main() {
    std::cout << "PowerPC Instruction Debug" << std::endl;
    std::cout << "=========================" << std::endl;
    
    // Test the ADD instruction encoding
    uint32_t add_encoding = 0x7C632214; // add r5, r3, r4 (corrected)
    PowerPCInstruction add_instr(add_encoding);
    
    std::cout << "ADD instruction: 0x" << std::hex << add_encoding << std::dec << std::endl;
    std::cout << "Opcode: " << add_instr.opcode << std::endl;
    std::cout << "Extended opcode: " << add_instr.extended_opcode << std::endl;
    std::cout << "rD: " << add_instr.rD << std::endl;
    std::cout << "rA: " << add_instr.rA << std::endl;
    std::cout << "rB: " << add_instr.rB << std::endl;
    std::cout << "rc: " << (add_instr.rc ? "true" : "false") << std::endl;
    
    // Manual calculation of what it should be:
    std::cout << "\nManual decode:" << std::endl;
    std::cout << "Raw: 0x" << std::hex << add_encoding << std::dec << std::endl;
    std::cout << "Opcode (bits 26-31): " << ((add_encoding >> 26) & 0x3F) << std::endl;
    std::cout << "rD (bits 21-25): " << ((add_encoding >> 21) & 0x1F) << std::endl;
    std::cout << "rA (bits 16-20): " << ((add_encoding >> 16) & 0x1F) << std::endl;
    std::cout << "rB (bits 11-15): " << ((add_encoding >> 11) & 0x1F) << std::endl;
    std::cout << "Extended opcode (bits 1-10): " << ((add_encoding >> 1) & 0x3FF) << std::endl;
    std::cout << "RC bit (bit 0): " << (add_encoding & 1) << std::endl;
    
    return 0;
} 