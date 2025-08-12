#include "xenos_gpu.h"
#include <iostream>
#include <cstring>
#include <algorithm>
#include <chrono>

namespace xenos {

// ============================================================================
// eDRAMModule Implementation
// ============================================================================

eDRAMModule::eDRAMModule()
    : m_framebufferAddress(0)
    , m_depthBufferAddress(0x800000) // 8 MB offset for depth buffer
    , m_fbWidth(1280)
    , m_fbHeight(720)
    , m_fbFormat(RenderTargetFormat::RGBA8)
    , m_msaaEnabled(false)
    , m_msaaSamples(1)
    , m_bandwidthCounter(0) {
    
    // Allocate 10 MB of eDRAM
    m_memory.resize(EDRAM_SIZE);
    std::fill(m_memory.begin(), m_memory.end(), static_cast<uint8_t>(0));
}

eDRAMModule::~eDRAMModule() {
    // Memory automatically freed by vector destructor
}

bool eDRAMModule::Initialize() {
    std::cout << "Initializing eDRAM module..." << std::endl;
    
    // Clear all memory
    std::fill(m_memory.begin(), m_memory.end(), static_cast<uint8_t>(0));
    
    // Set default framebuffer configuration
    SetFramebuffer(0, 1280, 720, RenderTargetFormat::RGBA8);
    SetDepthBuffer(m_depthBufferAddress, 1280, 720);
    
    // Reset bandwidth counter
    m_bandwidthCounter = 0;
    
    std::cout << "eDRAM module initialized: " << EDRAM_SIZE / (1024 * 1024) 
              << " MB with 256 GB/s internal bandwidth" << std::endl;
    
    return true;
}

void eDRAMModule::Reset() {
    std::lock_guard<std::mutex> lock(m_memoryMutex);
    
    // Clear all memory
    std::fill(m_memory.begin(), m_memory.end(), static_cast<uint8_t>(0));
    
    // Reset configuration
    m_framebufferAddress = 0;
    m_depthBufferAddress = 0x800000;
    m_fbWidth = 1280;
    m_fbHeight = 720;
    m_fbFormat = RenderTargetFormat::RGBA8;
    m_msaaEnabled = false;
    m_msaaSamples = 1;
    m_bandwidthCounter = 0;
}

void eDRAMModule::Write(uint32_t address, const void* data, uint32_t size) {
    if (address + size > EDRAM_SIZE) {
        std::cerr << "eDRAM write out of bounds: 0x" << std::hex << address 
                  << " + " << std::dec << size << " bytes" << std::endl;
        return;
    }
    
    std::lock_guard<std::mutex> lock(m_memoryMutex);
    
    std::memcpy(m_memory.data() + address, data, size);
    
    // Update bandwidth counter (simulate 256 GB/s internal bandwidth)
    m_bandwidthCounter += size;
}

void eDRAMModule::Read(uint32_t address, void* data, uint32_t size) {
    if (address + size > EDRAM_SIZE) {
        std::cerr << "eDRAM read out of bounds: 0x" << std::hex << address 
                  << " + " << std::dec << size << " bytes" << std::endl;
        return;
    }
    
    std::lock_guard<std::mutex> lock(m_memoryMutex);
    
    std::memcpy(data, m_memory.data() + address, size);
    
    // Update bandwidth counter
    m_bandwidthCounter += size;
}

void eDRAMModule::SetFramebuffer(uint32_t address, uint32_t width, uint32_t height, RenderTargetFormat format) {
    std::lock_guard<std::mutex> lock(m_memoryMutex);
    
    m_framebufferAddress = address;
    m_fbWidth = width;
    m_fbHeight = height;
    m_fbFormat = format;
    
    // Calculate required size
    uint32_t pixelSize = GetPixelSize(format);
    uint32_t requiredSize = width * height * pixelSize;
    
    if (m_msaaEnabled) {
        requiredSize *= m_msaaSamples; // MSAA requires additional sample storage
    }
    
    if (address + requiredSize > EDRAM_SIZE) {
        std::cerr << "Framebuffer too large for eDRAM: " << requiredSize 
                  << " bytes required, " << EDRAM_SIZE << " available" << std::endl;
        return;
    }
    
    std::cout << "Framebuffer set: " << width << "x" << height 
              << " at 0x" << std::hex << address << std::dec;
    if (m_msaaEnabled) {
        std::cout << " with " << m_msaaSamples << "x MSAA";
    }
    std::cout << std::endl;
}

void eDRAMModule::WritePixel(uint32_t x, uint32_t y, const float* color) {
    if (x >= m_fbWidth || y >= m_fbHeight) return;
    
    uint32_t pixelSize = GetPixelSize(m_fbFormat);
    uint32_t pixelOffset = (y * m_fbWidth + x) * pixelSize;
    
    if (m_msaaEnabled) {
        // For MSAA, we store multiple samples per pixel
        for (uint32_t sample = 0; sample < m_msaaSamples; ++sample) {
            uint32_t sampleOffset = pixelOffset + sample * (m_fbWidth * m_fbHeight * pixelSize);
            uint32_t address = m_framebufferAddress + sampleOffset;
            
            // Convert float color to pixel format and write
            uint8_t pixelData[16]; // Maximum pixel size
            ConvertPixelFormat(color, pixelData, m_fbFormat);
            Write(address, pixelData, pixelSize);
        }
    } else {
        uint32_t address = m_framebufferAddress + pixelOffset;
        
        // Convert float color to pixel format and write
        uint8_t pixelData[16]; // Maximum pixel size
        ConvertPixelFormat(color, pixelData, m_fbFormat);
        Write(address, pixelData, pixelSize);
    }
}

void eDRAMModule::ReadPixel(uint32_t x, uint32_t y, float* color) {
    if (x >= m_fbWidth || y >= m_fbHeight) {
        color[0] = color[1] = color[2] = color[3] = 0.0f;
        return;
    }
    
    uint32_t pixelSize = GetPixelSize(m_fbFormat);
    uint32_t pixelOffset = (y * m_fbWidth + x) * pixelSize;
    uint32_t address = m_framebufferAddress + pixelOffset;
    
    if (m_msaaEnabled) {
        // For MSAA, resolve multiple samples
        float resolvedColor[4] = {0.0f, 0.0f, 0.0f, 0.0f};
        
        for (uint32_t sample = 0; sample < m_msaaSamples; ++sample) {
            uint32_t sampleOffset = pixelOffset + sample * (m_fbWidth * m_fbHeight * pixelSize);
            uint32_t sampleAddress = m_framebufferAddress + sampleOffset;
            
            uint8_t pixelData[16];
            Read(sampleAddress, pixelData, pixelSize);
            
            float sampleColor[4];
            // Convert pixel format back to float (simplified)
            switch (m_fbFormat) {
                case RenderTargetFormat::RGBA8:
                    sampleColor[0] = pixelData[0] / 255.0f;
                    sampleColor[1] = pixelData[1] / 255.0f;
                    sampleColor[2] = pixelData[2] / 255.0f;
                    sampleColor[3] = pixelData[3] / 255.0f;
                    break;
                    
                case RenderTargetFormat::FP10: {
                    uint32_t packedColor = *reinterpret_cast<uint32_t*>(pixelData);
                    // FP10: 10 bits RGB + 2 bits A
                    uint32_t r = (packedColor >> 22) & 0x3FF;
                    uint32_t g = (packedColor >> 12) & 0x3FF;
                    uint32_t b = (packedColor >> 2) & 0x3FF;
                    uint32_t a = packedColor & 0x3;
                    
                    sampleColor[0] = r / 1023.0f;
                    sampleColor[1] = g / 1023.0f;
                    sampleColor[2] = b / 1023.0f;
                    sampleColor[3] = a / 3.0f;
                    break;
                }
                
                default:
                    sampleColor[0] = sampleColor[1] = sampleColor[2] = sampleColor[3] = 0.0f;
                    break;
            }
            
            // Accumulate samples
            for (int i = 0; i < 4; ++i) {
                resolvedColor[i] += sampleColor[i];
            }
        }
        
        // Average the samples
        for (int i = 0; i < 4; ++i) {
            color[i] = resolvedColor[i] / m_msaaSamples;
        }
    } else {
        uint8_t pixelData[16];
        Read(address, pixelData, pixelSize);
        
        // Convert pixel format back to float (simplified)
        switch (m_fbFormat) {
            case RenderTargetFormat::RGBA8:
                color[0] = pixelData[0] / 255.0f;
                color[1] = pixelData[1] / 255.0f;
                color[2] = pixelData[2] / 255.0f;
                color[3] = pixelData[3] / 255.0f;
                break;
                
            case RenderTargetFormat::FP10: {
                uint32_t packedColor = *reinterpret_cast<uint32_t*>(pixelData);
                uint32_t r = (packedColor >> 22) & 0x3FF;
                uint32_t g = (packedColor >> 12) & 0x3FF;
                uint32_t b = (packedColor >> 2) & 0x3FF;
                uint32_t a = packedColor & 0x3;
                
                color[0] = r / 1023.0f;
                color[1] = g / 1023.0f;
                color[2] = b / 1023.0f;
                color[3] = a / 3.0f;
                break;
            }
            
            default:
                color[0] = color[1] = color[2] = color[3] = 0.0f;
                break;
        }
    }
}

void eDRAMModule::EnableMSAA(uint32_t samples) {
    std::lock_guard<std::mutex> lock(m_memoryMutex);
    
    if (samples <= 1) {
        m_msaaEnabled = false;
        m_msaaSamples = 1;
        std::cout << "MSAA disabled" << std::endl;
        return;
    }
    
    // Xbox 360 supports up to 4x MSAA efficiently in eDRAM
    m_msaaSamples = std::min(samples, 4u);
    m_msaaEnabled = true;
    
    // Verify we have enough eDRAM for MSAA framebuffer
    uint32_t pixelSize = GetPixelSize(m_fbFormat);
    uint32_t requiredSize = m_fbWidth * m_fbHeight * pixelSize * m_msaaSamples;
    
    if (m_framebufferAddress + requiredSize > EDRAM_SIZE) {
        std::cerr << "Not enough eDRAM for " << m_msaaSamples << "x MSAA framebuffer" << std::endl;
        m_msaaEnabled = false;
        m_msaaSamples = 1;
        return;
    }
    
    std::cout << "MSAA enabled: " << m_msaaSamples << "x samples" << std::endl;
}

void eDRAMModule::ResolveMSAA(uint32_t srcAddress, uint32_t dstAddress) {
    if (!m_msaaEnabled || m_msaaSamples <= 1) return;
    
    std::lock_guard<std::mutex> lock(m_memoryMutex);
    
    uint32_t pixelSize = GetPixelSize(m_fbFormat);
    
    // Resolve MSAA samples to single framebuffer
    for (uint32_t y = 0; y < m_fbHeight; ++y) {
        for (uint32_t x = 0; x < m_fbWidth; ++x) {
            float resolvedColor[4] = {0.0f, 0.0f, 0.0f, 0.0f};
            
            // Average all samples for this pixel
            for (uint32_t sample = 0; sample < m_msaaSamples; ++sample) {
                uint32_t sampleOffset = (y * m_fbWidth + x) * pixelSize + 
                                       sample * (m_fbWidth * m_fbHeight * pixelSize);
                uint32_t sampleAddress = srcAddress + sampleOffset;
                
                uint8_t sampleData[16];
                Read(sampleAddress, sampleData, pixelSize);
                
                float sampleColor[4];
                // Convert to float (simplified)
                if (m_fbFormat == RenderTargetFormat::RGBA8) {
                    sampleColor[0] = sampleData[0] / 255.0f;
                    sampleColor[1] = sampleData[1] / 255.0f;
                    sampleColor[2] = sampleData[2] / 255.0f;
                    sampleColor[3] = sampleData[3] / 255.0f;
                }
                
                for (int i = 0; i < 4; ++i) {
                    resolvedColor[i] += sampleColor[i];
                }
            }
            
            // Average and write resolved pixel
            for (int i = 0; i < 4; ++i) {
                resolvedColor[i] /= m_msaaSamples;
            }
            
            uint32_t dstOffset = (y * m_fbWidth + x) * pixelSize;
            uint8_t resolvedData[16];
            ConvertPixelFormat(resolvedColor, resolvedData, m_fbFormat);
            Write(dstAddress + dstOffset, resolvedData, pixelSize);
        }
    }
    
    std::cout << "MSAA resolve completed: " << m_msaaSamples << "x -> 1x" << std::endl;
}

void eDRAMModule::SetDepthBuffer(uint32_t address, uint32_t width, uint32_t height) {
    m_depthBufferAddress = address;
    
    // Clear depth buffer (depth = 1.0, stencil = 0)
    uint32_t depthSize = width * height * 4; // 24-bit depth + 8-bit stencil
    uint32_t clearValue = 0x00FFFFFF; // Max depth, zero stencil
    
    // Don't use Write() here to avoid potential deadlock - write directly
    {
        std::lock_guard<std::mutex> lock(m_memoryMutex);
        for (uint32_t i = 0; i < depthSize && address + i + 4 <= EDRAM_SIZE; i += 4) {
            std::memcpy(m_memory.data() + address + i, &clearValue, 4);
        }
        m_bandwidthCounter += depthSize;
    }
    
    std::cout << "Depth buffer set at 0x" << std::hex << address << std::dec 
              << " (" << width << "x" << height << ")" << std::endl;
}

bool eDRAMModule::DepthTest(uint32_t x, uint32_t y, float depth) {
    if (x >= m_fbWidth || y >= m_fbHeight) return false;
    
    uint32_t depthOffset = (y * m_fbWidth + x) * 4;
    uint32_t depthAddress = m_depthBufferAddress + depthOffset;
    
    uint32_t depthData;
    Read(depthAddress, &depthData, 4);
    
    // Extract 24-bit depth value
    uint32_t bufferDepth = depthData & 0xFFFFFF;
    float bufferDepthFloat = bufferDepth / 16777215.0f; // Normalize to [0, 1]
    
    // Perform depth test (less-than)
    if (depth < bufferDepthFloat) {
        // Update depth buffer
        uint32_t newDepth = static_cast<uint32_t>(depth * 16777215.0f);
        depthData = (depthData & 0xFF000000) | (newDepth & 0xFFFFFF);
        Write(depthAddress, &depthData, 4);
        return true;
    }
    
    return false;
}

uint64_t eDRAMModule::GetBandwidthUsage() const {
    static auto lastTime = std::chrono::high_resolution_clock::now();
    static uint64_t lastCounter = 0;
    
    auto currentTime = std::chrono::high_resolution_clock::now();
    auto deltaTime = std::chrono::duration_cast<std::chrono::milliseconds>(currentTime - lastTime).count();
    
    if (deltaTime > 0) {
        uint64_t currentCounter = m_bandwidthCounter;
        uint64_t bytesTransferred = currentCounter - lastCounter;
        uint64_t bandwidthMBps = (bytesTransferred * 1000) / (deltaTime * 1024 * 1024);
        
        lastTime = currentTime;
        lastCounter = currentCounter;
        
        return bandwidthMBps;
    }
    
    return 0;
}

// Private helper methods

uint32_t eDRAMModule::GetPixelSize(RenderTargetFormat format) const {
    switch (format) {
        case RenderTargetFormat::RGBA8:
            return 4; // 8 bits per channel
        case RenderTargetFormat::FP10:
            return 4; // 10+10+10+2 bits packed in 32 bits
        case RenderTargetFormat::FP16:
            return 8; // 16 bits per channel
        case RenderTargetFormat::RGBA16F:
            return 8; // 16 bits per channel
        default:
            return 4;
    }
}

void eDRAMModule::ConvertPixelFormat(const float* input, void* output, RenderTargetFormat format) {
    uint8_t* byteOutput = static_cast<uint8_t*>(output);
    
    switch (format) {
        case RenderTargetFormat::RGBA8: {
            byteOutput[0] = static_cast<uint8_t>(std::clamp(input[0], 0.0f, 1.0f) * 255.0f);
            byteOutput[1] = static_cast<uint8_t>(std::clamp(input[1], 0.0f, 1.0f) * 255.0f);
            byteOutput[2] = static_cast<uint8_t>(std::clamp(input[2], 0.0f, 1.0f) * 255.0f);
            byteOutput[3] = static_cast<uint8_t>(std::clamp(input[3], 0.0f, 1.0f) * 255.0f);
            break;
        }
        
        case RenderTargetFormat::FP10: {
            // Pack 10+10+10+2 format
            uint32_t r = static_cast<uint32_t>(std::clamp(input[0], 0.0f, 1.0f) * 1023.0f);
            uint32_t g = static_cast<uint32_t>(std::clamp(input[1], 0.0f, 1.0f) * 1023.0f);
            uint32_t b = static_cast<uint32_t>(std::clamp(input[2], 0.0f, 1.0f) * 1023.0f);
            uint32_t a = static_cast<uint32_t>(std::clamp(input[3], 0.0f, 1.0f) * 3.0f);
            
            uint32_t packed = (r << 22) | (g << 12) | (b << 2) | a;
            *reinterpret_cast<uint32_t*>(byteOutput) = packed;
            break;
        }
        
        case RenderTargetFormat::FP16: {
            // Convert to 16-bit float (simplified)
            uint16_t* halfOutput = reinterpret_cast<uint16_t*>(byteOutput);
            for (int i = 0; i < 4; ++i) {
                // Simplified float to half conversion
                float value = std::clamp(input[i], 0.0f, 1.0f);
                halfOutput[i] = static_cast<uint16_t>(value * 65535.0f);
            }
            break;
        }
        
        case RenderTargetFormat::RGBA16F: {
            // Same as FP16 for now
            uint16_t* halfOutput = reinterpret_cast<uint16_t*>(byteOutput);
            for (int i = 0; i < 4; ++i) {
                float value = std::clamp(input[i], 0.0f, 1.0f);
                halfOutput[i] = static_cast<uint16_t>(value * 65535.0f);
            }
            break;
        }
    }
}

} // namespace xenos 