#!/usr/bin/env python3
"""
Create a test XEX file for testing the Aurora Emulator GUI
This creates a minimal but valid XEX file structure
"""

import struct
import os

def create_test_xex(filename="test.xex"):
    """Create a minimal test XEX file"""
    
    # XEX file structure (simplified)
    # Magic: XEX\x00
    # Module flags: 0x00000000
    # Entry point: 0x00000000
    # Certificate offset: 0x00000000
    # Number of sections: 0x00000001
    # Section header offset: 0x00000020
    # Section header size: 0x00000018
    
    # Create XEX header
    header = bytearray()
    
    # Magic number (XEX2 = 0x58455832)
    header.extend(b'XEX2')
    
    # Module flags (32-bit)
    header.extend(struct.pack('>I', 0x00000000))
    
    # Entry point (32-bit)
    header.extend(struct.pack('>I', 0x00000000))
    
    # Certificate offset (32-bit)
    header.extend(struct.pack('>I', 0x00000000))
    
    # Number of sections (32-bit)
    header.extend(struct.pack('>I', 0x00000001))
    
    # Section header offset (32-bit)
    header.extend(struct.pack('>I', 0x00000020))
    
    # Section header size (32-bit)
    header.extend(struct.pack('>I', 0x00000018))
    
    # Reserved (32-bit)
    header.extend(struct.pack('>I', 0x00000000))
    
    # Section header
    section_header = bytearray()
    
    # Section flags (32-bit)
    section_header.extend(struct.pack('>I', 0x00000000))
    
    # Virtual address (32-bit)
    section_header.extend(struct.pack('>I', 0x00000000))
    
    # Virtual size (32-bit)
    section_header.extend(struct.pack('>I', 0x00001000))
    
    # File offset (32-bit)
    section_header.extend(struct.pack('>I', 0x00000038))
    
    # File size (32-bit)
    section_header.extend(struct.pack('>I', 0x00001000))
    
    # Section name (32 bytes, null-padded)
    section_name = b'CODE\x00' + b'\x00' * 27
    section_header.extend(section_name)
    
    # Section data (dummy code)
    section_data = bytearray()
    for i in range(0x1000):
        section_data.append(i & 0xFF)
    
    # Combine all parts
    xex_data = header + section_header + section_data
    
    # Write to file
    with open(filename, 'wb') as f:
        f.write(xex_data)
    
    print(f"Created test XEX file: {filename}")
    print(f"File size: {len(xex_data)} bytes")
    print(f"Header size: {len(header)} bytes")
    print(f"Section header size: {len(section_header)} bytes")
    print(f"Section data size: {len(section_data)} bytes")
    
    return filename

if __name__ == "__main__":
    create_test_xex() 