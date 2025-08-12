#pragma once

#include <cstdint>
#include <vector>
#include <memory>
#include <atomic>
#include <thread>
#include <mutex>
#include <condition_variable>
#include <queue>

namespace xenos {

// Forward declarations
class UnifiedShaderCore;
class eDRAMModule;
class TextureMemoryUnit;
class RenderOutputPipeline;

// Xenos GPU specifications
constexpr uint32_t GPU_CLOCK_FREQ = 500000000;  // 500 MHz
constexpr uint32_t EDRAM_SIZE = 10 * 1024 * 1024;  // 10 MB
constexpr uint32_t SYSTEM_MEMORY_SIZE = 512 * 1024 * 1024;  // 512 MB
constexpr uint32_t SIMD_CLUSTERS = 3;
constexpr uint32_t ALUS_PER_CLUSTER = 16;
constexpr uint32_t TOTAL_SHADER_PROCESSORS = SIMD_CLUSTERS * ALUS_PER_CLUSTER;  // 48
constexpr uint32_t TMU_COUNT = 16;
constexpr uint32_t ROP_COUNT = 8;
constexpr uint32_t MEMORY_BUS_WIDTH = 128;  // bits
constexpr uint32_t GDDR3_FREQ = 700000000;  // 700 MHz effective

// GPU feature capabilities
enum class ShaderType {
    VERTEX_SHADER,
    PIXEL_SHADER,
    UNIFIED  // Can execute both vertex and pixel operations
};

enum class TextureFormat {
    RGBA8,
    RGB565,
    FP16,
    FP10,
    DXT1,
    DXT3,
    DXT5
};

enum class RenderTargetFormat {
    RGBA8,
    FP10,
    FP16,
    RGBA16F
};

// Shader instruction structure
struct ShaderInstruction {
    uint32_t opcode;
    uint32_t src1, src2, src3;
    uint32_t dest;
    uint32_t modifier;
};

// GPU command structure
struct GPUCommand {
    enum Type {
        DRAW_PRIMITIVE,
        SET_RENDER_TARGET,
        SET_TEXTURE,
        SET_SHADER,
        CLEAR_BUFFER,
        MEMEXPORT
    } type;
    
    uint32_t data[16];  // Command-specific data
};

// Vertex data structure
struct Vertex {
    float position[4];      // x, y, z, w
    float texcoord[4][2];   // up to 4 texture coordinate sets
    float color[4];         // r, g, b, a
    float normal[3];        // nx, ny, nz
};

// Render state
struct RenderState {
    RenderTargetFormat rtFormat;
    bool msaaEnabled;
    uint32_t msaaSamples;
    bool depthTestEnabled;
    bool alphaBlendEnabled;
    uint32_t viewportX, viewportY, viewportWidth, viewportHeight;
};

/**
 * Main Xenos GPU class - implements the complete Xbox 360 GPU architecture
 * Features:
 * - Unified shader architecture (3 SIMD clusters, 48 shader processors)
 * - 10 MB eDRAM with 256 GB/s internal bandwidth
 * - 16 TMUs for texture operations
 * - 8 ROPs for render output
 * - D3D9.0c feature set with extensions
 * - MEMEXPORT for GPGPU operations
 * - FP10 framebuffer support
 */
class XenosGPU {
public:
    XenosGPU();
    ~XenosGPU();

    // Core GPU lifecycle
    bool Initialize();
    void Shutdown();
    void Reset();

    // Command processing
    void SubmitCommand(const GPUCommand& cmd);
    void ProcessCommands();
    bool IsIdle() const;

    // Rendering operations
    void DrawPrimitive(const std::vector<Vertex>& vertices, uint32_t primitiveType);
    void SetRenderTarget(uint32_t rtIndex, void* rtData, RenderTargetFormat format);
    void SetTexture(uint32_t stage, void* textureData, TextureFormat format, uint32_t width, uint32_t height);
    void SetVertexShader(const std::vector<ShaderInstruction>& shader);
    void SetPixelShader(const std::vector<ShaderInstruction>& shader);
    void ClearRenderTarget(float r, float g, float b, float a);
    void ClearDepthStencil(float depth, uint32_t stencil);

    // Advanced features
    void MEMEXPORTOperation(const std::vector<ShaderInstruction>& computeShader, void* outputBuffer);
    void SetMSAAState(bool enabled, uint32_t samples);

    // Memory operations
    void* AllocateVideoMemory(uint32_t size);
    void FreeVideoMemory(void* ptr);
    uint32_t GetAvailableVideoMemory() const;

    // Debug and statistics
    void GetGPUStats(uint32_t& trianglesPerSecond, uint32_t& pixelsPerSecond, uint32_t& textureOps);
    void DumpState() const;

private:
    // Core components
    std::unique_ptr<UnifiedShaderCore> m_shaderCore;
    std::unique_ptr<eDRAMModule> m_edram;
    std::vector<std::unique_ptr<TextureMemoryUnit>> m_tmus;
    std::unique_ptr<RenderOutputPipeline> m_rop;

    // GPU state
    RenderState m_renderState;
    std::vector<ShaderInstruction> m_vertexShader;
    std::vector<ShaderInstruction> m_pixelShader;

    // Threading and synchronization
    std::thread m_processingThread;
    std::atomic<bool> m_running;
    std::mutex m_commandMutex;
    std::condition_variable m_commandCV;
    std::queue<GPUCommand> m_commandQueue;

    // Statistics
    std::atomic<uint32_t> m_frameCount;
    std::atomic<uint32_t> m_triangleCount;
    std::atomic<uint32_t> m_pixelCount;

    // Internal methods
    void ProcessingThreadMain();
    void ExecuteCommand(const GPUCommand& cmd);
    void UpdateStatistics();
};

/**
 * Unified Shader Core - implements the 3 SIMD cluster architecture
 * Each cluster contains 16 ALUs capable of vertex or pixel operations
 */
class UnifiedShaderCore {
public:
    struct SIMDCluster {
        uint32_t clusterId;
        uint32_t activeThreads;
        bool isExecutingVertexShader;
        std::vector<float> registerFile;  // 16 sets of registers for 16 ALUs
        std::vector<ShaderInstruction> currentProgram;
        uint32_t programCounter;
    };

    UnifiedShaderCore();
    ~UnifiedShaderCore();

    bool Initialize();
    void Reset();

    // Shader execution
    void ExecuteVertexShader(const std::vector<ShaderInstruction>& shader, 
                           const std::vector<Vertex>& vertices,
                           std::vector<Vertex>& outputVertices);
    void ExecutePixelShader(const std::vector<ShaderInstruction>& shader,
                          const std::vector<Vertex>& fragments,
                          std::vector<float>& pixelColors);

    // MEMEXPORT operations
    void ExecuteComputeShader(const std::vector<ShaderInstruction>& shader,
                            void* inputData, uint32_t inputSize,
                            void* outputData, uint32_t outputSize);

    // Cluster management
    void ScheduleWork(uint32_t clusterId, ShaderType type, uint32_t threadCount);
    bool IsClusterIdle(uint32_t clusterId) const;
    uint32_t GetAvailableCluster() const;

private:
    std::vector<SIMDCluster> m_clusters;
    std::mutex m_clusterMutex;

    // Shader instruction execution
    void ExecuteInstruction(SIMDCluster& cluster, const ShaderInstruction& instruction);
    float ExecuteALUOperation(uint32_t opcode, float src1, float src2, float src3);
};

/**
 * eDRAM Module - 10 MB embedded DRAM with 256 GB/s internal bandwidth
 * Provides high-speed framebuffer operations and MSAA support
 */
class eDRAMModule {
public:
    eDRAMModule();
    ~eDRAMModule();

    bool Initialize();
    void Reset();

    // Memory operations
    void Write(uint32_t address, const void* data, uint32_t size);
    void Read(uint32_t address, void* data, uint32_t size);
    
    // Framebuffer operations
    void SetFramebuffer(uint32_t address, uint32_t width, uint32_t height, RenderTargetFormat format);
    void WritePixel(uint32_t x, uint32_t y, const float* color);
    void ReadPixel(uint32_t x, uint32_t y, float* color);
    
    // MSAA operations
    void EnableMSAA(uint32_t samples);
    void ResolveMSAA(uint32_t srcAddress, uint32_t dstAddress);
    
    // Z-buffer operations
    void SetDepthBuffer(uint32_t address, uint32_t width, uint32_t height);
    bool DepthTest(uint32_t x, uint32_t y, float depth);
    
    // Performance metrics
    uint64_t GetBandwidthUsage() const;

private:
    std::vector<uint8_t> m_memory;  // 10 MB eDRAM
    uint32_t m_framebufferAddress;
    uint32_t m_depthBufferAddress;
    uint32_t m_fbWidth, m_fbHeight;
    RenderTargetFormat m_fbFormat;
    bool m_msaaEnabled;
    uint32_t m_msaaSamples;
    
    std::atomic<uint64_t> m_bandwidthCounter;
    std::mutex m_memoryMutex;

    // Internal helper methods
    uint32_t GetPixelSize(RenderTargetFormat format) const;
    void ConvertPixelFormat(const float* input, void* output, RenderTargetFormat format);
};

/**
 * Texture Memory Unit - handles texture sampling and filtering
 * 16 TMUs provide texture operations for shaders
 */
class TextureMemoryUnit {
public:
    struct TextureDescriptor {
        void* data;
        uint32_t width, height;
        TextureFormat format;
        uint32_t mipLevels;
        bool filterEnabled;
    };

    TextureMemoryUnit(uint32_t unitId);
    ~TextureMemoryUnit();

    bool Initialize();
    void SetTexture(const TextureDescriptor& desc);
    
    // Texture sampling
    void SampleTexture(float u, float v, float* output);
    void SampleTextureLOD(float u, float v, float lod, float* output);
    
    // Texture cache management
    void FlushCache();
    bool IsTextureLoaded() const;

private:
    uint32_t m_unitId;
    TextureDescriptor m_texture;
    bool m_textureLoaded;
    
    // Texture cache (simplified)
    std::vector<uint32_t> m_cache;
    
    // Sampling methods
    void BilinearFilter(float u, float v, float* output);
    uint32_t GetTexelColor(uint32_t x, uint32_t y);
    void ConvertTexelToFloat(uint32_t texel, float* output);
};

/**
 * Render Output Pipeline - 8 ROPs handle final pixel output
 * Supports blending, depth testing, and format conversion
 */
class RenderOutputPipeline {
public:
    RenderOutputPipeline();
    ~RenderOutputPipeline();

    bool Initialize();
    
    // Pixel operations
    void ProcessPixel(uint32_t x, uint32_t y, const float* color, float depth);
    void SetBlendState(bool enabled, uint32_t srcBlend, uint32_t dstBlend);
    void SetDepthState(bool testEnabled, bool writeEnabled);
    
    // Format conversion
    void ConvertToFP10(const float* input, uint32_t* output);
    void ConvertFromFP10(uint32_t input, float* output);

private:
    bool m_blendEnabled;
    bool m_depthTestEnabled;
    bool m_depthWriteEnabled;
    uint32_t m_srcBlendFactor;
    uint32_t m_dstBlendFactor;
    
    // ROP operations
    void PerformBlend(const float* src, const float* dst, float* result);
    bool PerformDepthTest(float fragDepth, float bufferDepth);
};

} // namespace xenos 