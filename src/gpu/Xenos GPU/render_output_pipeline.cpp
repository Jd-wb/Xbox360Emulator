#include "xenos_gpu.h"
#include <iostream>
#include <algorithm>
#include <cmath>

namespace xenos {

// ============================================================================
// RenderOutputPipeline Implementation
// ============================================================================

// Blend factor constants
enum BlendFactor {
    BLEND_ZERO = 0,
    BLEND_ONE,
    BLEND_SRC_COLOR,
    BLEND_INV_SRC_COLOR,
    BLEND_SRC_ALPHA,
    BLEND_INV_SRC_ALPHA,
    BLEND_DST_COLOR,
    BLEND_INV_DST_COLOR,
    BLEND_DST_ALPHA,
    BLEND_INV_DST_ALPHA
};

RenderOutputPipeline::RenderOutputPipeline()
    : m_blendEnabled(false)
    , m_depthTestEnabled(true)
    , m_depthWriteEnabled(true)
    , m_srcBlendFactor(BLEND_SRC_ALPHA)
    , m_dstBlendFactor(BLEND_INV_SRC_ALPHA) {
}

RenderOutputPipeline::~RenderOutputPipeline() {
    // Cleanup handled by destructors
}

bool RenderOutputPipeline::Initialize() {
    std::cout << "Initializing Render Output Pipeline with " << ROP_COUNT << " ROPs" << std::endl;
    
    // Reset to default state
    m_blendEnabled = false;
    m_depthTestEnabled = true;
    m_depthWriteEnabled = true;
    m_srcBlendFactor = BLEND_SRC_ALPHA;
    m_dstBlendFactor = BLEND_INV_SRC_ALPHA;
    
    return true;
}

void RenderOutputPipeline::ProcessPixel(uint32_t x, uint32_t y, const float* color, float depth) {
    // This method would be called by the GPU for each pixel that passes rasterization
    // In a real implementation, this would interface with the eDRAM module
    (void)x; // Suppress unused parameter warning
    (void)y; // Suppress unused parameter warning
    
    float finalColor[4];
    
    if (m_blendEnabled) {
        // Read destination color from framebuffer (simplified - would come from eDRAM)
        float dstColor[4] = {0.0f, 0.0f, 0.0f, 1.0f}; // Default background
        
        // Perform blending
        PerformBlend(color, dstColor, finalColor);
    } else {
        // No blending - use source color directly
        finalColor[0] = color[0];
        finalColor[1] = color[1];
        finalColor[2] = color[2];
        finalColor[3] = color[3];
    }
    
    // Clamp final color values
    for (int i = 0; i < 4; ++i) {
        finalColor[i] = std::clamp(finalColor[i], 0.0f, 1.0f);
    }
    
    // Depth test (simplified - would interface with eDRAM depth buffer)
    if (m_depthTestEnabled) {
        float bufferDepth = 1.0f; // Default far depth
        
        if (!PerformDepthTest(depth, bufferDepth)) {
            // Pixel failed depth test - discard
            return;
        }
    }
    
    // Write final color to framebuffer (would be handled by eDRAM module)
    // This is where the ROP would convert the color format and write to eDRAM
}

void RenderOutputPipeline::SetBlendState(bool enabled, uint32_t srcBlend, uint32_t dstBlend) {
    m_blendEnabled = enabled;
    m_srcBlendFactor = srcBlend;
    m_dstBlendFactor = dstBlend;
    
    std::cout << "Blend state: " << (enabled ? "Enabled" : "Disabled");
    if (enabled) {
        std::cout << " (src=" << srcBlend << ", dst=" << dstBlend << ")";
    }
    std::cout << std::endl;
}

void RenderOutputPipeline::SetDepthState(bool testEnabled, bool writeEnabled) {
    m_depthTestEnabled = testEnabled;
    m_depthWriteEnabled = writeEnabled;
    
    std::cout << "Depth state: test=" << (testEnabled ? "Enabled" : "Disabled")
              << ", write=" << (writeEnabled ? "Enabled" : "Disabled") << std::endl;
}

void RenderOutputPipeline::ConvertToFP10(const float* input, uint32_t* output) {
    // Convert RGBA float to FP10 format (10+10+10+2 bits)
    // FP10 format: 10 bits each for RGB, 2 bits for Alpha
    
    // Clamp input values to [0, 1] range
    float r = std::clamp(input[0], 0.0f, 1.0f);
    float g = std::clamp(input[1], 0.0f, 1.0f);
    float b = std::clamp(input[2], 0.0f, 1.0f);
    float a = std::clamp(input[3], 0.0f, 1.0f);
    
    // Convert to fixed-point values
    uint32_t rFixed = static_cast<uint32_t>(r * 1023.0f); // 10 bits: 0-1023
    uint32_t gFixed = static_cast<uint32_t>(g * 1023.0f); // 10 bits: 0-1023
    uint32_t bFixed = static_cast<uint32_t>(b * 1023.0f); // 10 bits: 0-1023
    uint32_t aFixed = static_cast<uint32_t>(a * 3.0f);    // 2 bits: 0-3
    
    // Pack into 32-bit value: [R10][G10][B10][A2]
    *output = (rFixed << 22) | (gFixed << 12) | (bFixed << 2) | aFixed;
}

void RenderOutputPipeline::ConvertFromFP10(uint32_t input, float* output) {
    // Convert FP10 format back to RGBA float
    
    // Extract components
    uint32_t r = (input >> 22) & 0x3FF;  // 10 bits
    uint32_t g = (input >> 12) & 0x3FF;  // 10 bits
    uint32_t b = (input >> 2) & 0x3FF;   // 10 bits
    uint32_t a = input & 0x3;            // 2 bits
    
    // Convert to float
    output[0] = r / 1023.0f;
    output[1] = g / 1023.0f;
    output[2] = b / 1023.0f;
    output[3] = a / 3.0f;
}

// Private methods

void RenderOutputPipeline::PerformBlend(const float* src, const float* dst, float* result) {
    // Calculate blend factors
    float srcFactor[4], dstFactor[4];
    
    // Calculate source blend factor
    switch (m_srcBlendFactor) {
        case BLEND_ZERO:
            srcFactor[0] = srcFactor[1] = srcFactor[2] = srcFactor[3] = 0.0f;
            break;
        case BLEND_ONE:
            srcFactor[0] = srcFactor[1] = srcFactor[2] = srcFactor[3] = 1.0f;
            break;
        case BLEND_SRC_COLOR:
            srcFactor[0] = src[0];
            srcFactor[1] = src[1];
            srcFactor[2] = src[2];
            srcFactor[3] = src[3];
            break;
        case BLEND_INV_SRC_COLOR:
            srcFactor[0] = 1.0f - src[0];
            srcFactor[1] = 1.0f - src[1];
            srcFactor[2] = 1.0f - src[2];
            srcFactor[3] = 1.0f - src[3];
            break;
        case BLEND_SRC_ALPHA:
            srcFactor[0] = srcFactor[1] = srcFactor[2] = srcFactor[3] = src[3];
            break;
        case BLEND_INV_SRC_ALPHA:
            srcFactor[0] = srcFactor[1] = srcFactor[2] = srcFactor[3] = 1.0f - src[3];
            break;
        case BLEND_DST_COLOR:
            srcFactor[0] = dst[0];
            srcFactor[1] = dst[1];
            srcFactor[2] = dst[2];
            srcFactor[3] = dst[3];
            break;
        case BLEND_INV_DST_COLOR:
            srcFactor[0] = 1.0f - dst[0];
            srcFactor[1] = 1.0f - dst[1];
            srcFactor[2] = 1.0f - dst[2];
            srcFactor[3] = 1.0f - dst[3];
            break;
        case BLEND_DST_ALPHA:
            srcFactor[0] = srcFactor[1] = srcFactor[2] = srcFactor[3] = dst[3];
            break;
        case BLEND_INV_DST_ALPHA:
            srcFactor[0] = srcFactor[1] = srcFactor[2] = srcFactor[3] = 1.0f - dst[3];
            break;
        default:
            srcFactor[0] = srcFactor[1] = srcFactor[2] = srcFactor[3] = 1.0f;
            break;
    }
    
    // Calculate destination blend factor
    switch (m_dstBlendFactor) {
        case BLEND_ZERO:
            dstFactor[0] = dstFactor[1] = dstFactor[2] = dstFactor[3] = 0.0f;
            break;
        case BLEND_ONE:
            dstFactor[0] = dstFactor[1] = dstFactor[2] = dstFactor[3] = 1.0f;
            break;
        case BLEND_SRC_COLOR:
            dstFactor[0] = src[0];
            dstFactor[1] = src[1];
            dstFactor[2] = src[2];
            dstFactor[3] = src[3];
            break;
        case BLEND_INV_SRC_COLOR:
            dstFactor[0] = 1.0f - src[0];
            dstFactor[1] = 1.0f - src[1];
            dstFactor[2] = 1.0f - src[2];
            dstFactor[3] = 1.0f - src[3];
            break;
        case BLEND_SRC_ALPHA:
            dstFactor[0] = dstFactor[1] = dstFactor[2] = dstFactor[3] = src[3];
            break;
        case BLEND_INV_SRC_ALPHA:
            dstFactor[0] = dstFactor[1] = dstFactor[2] = dstFactor[3] = 1.0f - src[3];
            break;
        case BLEND_DST_COLOR:
            dstFactor[0] = dst[0];
            dstFactor[1] = dst[1];
            dstFactor[2] = dst[2];
            dstFactor[3] = dst[3];
            break;
        case BLEND_INV_DST_COLOR:
            dstFactor[0] = 1.0f - dst[0];
            dstFactor[1] = 1.0f - dst[1];
            dstFactor[2] = 1.0f - dst[2];
            dstFactor[3] = 1.0f - dst[3];
            break;
        case BLEND_DST_ALPHA:
            dstFactor[0] = dstFactor[1] = dstFactor[2] = dstFactor[3] = dst[3];
            break;
        case BLEND_INV_DST_ALPHA:
            dstFactor[0] = dstFactor[1] = dstFactor[2] = dstFactor[3] = 1.0f - dst[3];
            break;
        default:
            dstFactor[0] = dstFactor[1] = dstFactor[2] = dstFactor[3] = 0.0f;
            break;
    }
    
    // Perform blending: result = src * srcFactor + dst * dstFactor
    for (int i = 0; i < 4; ++i) {
        result[i] = src[i] * srcFactor[i] + dst[i] * dstFactor[i];
        result[i] = std::clamp(result[i], 0.0f, 1.0f);
    }
}

bool RenderOutputPipeline::PerformDepthTest(float fragDepth, float bufferDepth) {
    // Perform depth test (less-than comparison)
    // Xbox 360 typically uses reverse-Z, but this is a simplified implementation
    
    if (fragDepth < bufferDepth) {
        return true; // Fragment passes depth test
    }
    
    return false; // Fragment fails depth test
}

} // namespace xenos 