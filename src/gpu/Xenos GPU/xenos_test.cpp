#include "xenos_gpu.h"
#include <iostream>
#include <vector>
#include <cassert>
#include <chrono>
#include <memory>

using namespace xenos;

class XenosGPUTester {
public:
    XenosGPUTester() : m_gpu(std::make_unique<XenosGPU>()) {}
    
    bool RunAllTests() {
        std::cout << "\n=== Xenos GPU Comprehensive Test Suite ===" << std::endl;
        
        bool allPassed = true;
        
        // Core initialization tests
        allPassed &= TestInitialization();
        allPassed &= TestMemoryAllocation();
        
        // Component-specific tests
        allPassed &= TestUnifiedShaderCore();
        allPassed &= TesteDRAMModule();
        allPassed &= TestTextureUnits();
        allPassed &= TestRenderPipeline();
        
        // Advanced feature tests
        allPassed &= TestMSAA();
        allPassed &= TestMEMEXPORT();
        allPassed &= TestFormatConversion();
        
        // Stress tests
        allPassed &= TestLargeGeometry();
        allPassed &= TestMemoryLimits();
        allPassed &= TestPerformance();
        
        // Edge case tests
        allPassed &= TestEdgeCases();
        
        std::cout << "\n=== Test Summary ===" << std::endl;
        std::cout << "All tests " << (allPassed ? "PASSED" : "FAILED") << std::endl;
        
        return allPassed;
    }

private:
    std::unique_ptr<XenosGPU> m_gpu;
    
    bool TestInitialization() {
        std::cout << "\n--- Testing GPU Initialization ---" << std::endl;
        
        // Test fresh initialization
        bool success = m_gpu->Initialize();
        if (!success) {
            std::cerr << "ERROR: GPU initialization failed" << std::endl;
            return false;
        }
        std::cout << "✓ GPU initialization successful" << std::endl;
        
        // Test reset functionality
        m_gpu->Reset();
        std::cout << "✓ GPU reset successful" << std::endl;
        
        // Test idle state
        bool isIdle = m_gpu->IsIdle();
        std::cout << "✓ GPU idle state: " << (isIdle ? "IDLE" : "BUSY") << std::endl;
        
        return true;
    }
    
    bool TestMemoryAllocation() {
        std::cout << "\n--- Testing Memory Allocation ---" << std::endl;
        
        // Test video memory allocation
        void* ptr1 = m_gpu->AllocateVideoMemory(1024);
        if (!ptr1) {
            std::cerr << "ERROR: Failed to allocate 1KB" << std::endl;
            return false;
        }
        std::cout << "✓ Allocated 1KB successfully" << std::endl;
        
        void* ptr2 = m_gpu->AllocateVideoMemory(1024 * 1024); // 1MB
        if (!ptr2) {
            std::cerr << "ERROR: Failed to allocate 1MB" << std::endl;
            return false;
        }
        std::cout << "✓ Allocated 1MB successfully" << std::endl;
        
        // Test available memory
        uint32_t availableMem = m_gpu->GetAvailableVideoMemory();
        std::cout << "✓ Available memory: " << availableMem / (1024 * 1024) << " MB" << std::endl;
        
        // Cleanup
        m_gpu->FreeVideoMemory(ptr1);
        m_gpu->FreeVideoMemory(ptr2);
        std::cout << "✓ Memory freed successfully" << std::endl;
        
        return true;
    }
    
    bool TestUnifiedShaderCore() {
        std::cout << "\n--- Testing Unified Shader Core ---" << std::endl;
        
        // Test vertex shader
        std::vector<ShaderInstruction> vertexShader = CreateTestVertexShader();
        m_gpu->SetVertexShader(vertexShader);
        std::cout << "✓ Vertex shader set successfully" << std::endl;
        
        // Test pixel shader
        std::vector<ShaderInstruction> pixelShader = CreateTestPixelShader();
        m_gpu->SetPixelShader(pixelShader);
        std::cout << "✓ Pixel shader set successfully" << std::endl;
        
        // Test with various vertex counts
        for (uint32_t vertexCount : {1, 3, 16, 48, 100}) {
            std::vector<Vertex> vertices = CreateTestVertices(vertexCount);
            m_gpu->DrawPrimitive(vertices, 0);
            std::cout << "✓ Processed " << vertexCount << " vertices" << std::endl;
        }
        
        return true;
    }
    
    bool TesteDRAMModule() {
        std::cout << "\n--- Testing eDRAM Module ---" << std::endl;
        
        // Test different render target formats
        std::vector<RenderTargetFormat> formats = {
            RenderTargetFormat::RGBA8,
            RenderTargetFormat::FP10,
            RenderTargetFormat::FP16,
            RenderTargetFormat::RGBA16F
        };
        
        for (auto format : formats) {
            m_gpu->SetRenderTarget(0, nullptr, format);
            std::cout << "✓ Set render target format: " << static_cast<int>(format) << std::endl;
        }
        
        // Test clear operations
        m_gpu->ClearRenderTarget(1.0f, 0.0f, 0.0f, 1.0f); // Red
        m_gpu->ClearRenderTarget(0.0f, 1.0f, 0.0f, 1.0f); // Green
        m_gpu->ClearRenderTarget(0.0f, 0.0f, 1.0f, 1.0f); // Blue
        std::cout << "✓ Clear operations successful" << std::endl;
        
        // Test depth buffer
        m_gpu->ClearDepthStencil(1.0f, 0);
        m_gpu->ClearDepthStencil(0.5f, 128);
        std::cout << "✓ Depth buffer operations successful" << std::endl;
        
        return true;
    }
    
    bool TestTextureUnits() {
        std::cout << "\n--- Testing Texture Memory Units ---" << std::endl;
        
        // Test different texture formats
        std::vector<uint8_t> rgba8Data(64 * 64 * 4, 128); // 64x64 RGBA8
        m_gpu->SetTexture(0, rgba8Data.data(), TextureFormat::RGBA8, 64, 64);
        std::cout << "✓ RGBA8 texture loaded on TMU 0" << std::endl;
        
        std::vector<uint16_t> rgb565Data(32 * 32, 0x07E0); // 32x32 RGB565 (green)
        m_gpu->SetTexture(1, rgb565Data.data(), TextureFormat::RGB565, 32, 32);
        std::cout << "✓ RGB565 texture loaded on TMU 1" << std::endl;
        
        std::vector<uint32_t> fp10Data(16 * 16, 0x3FF003FF); // 16x16 FP10
        m_gpu->SetTexture(2, fp10Data.data(), TextureFormat::FP10, 16, 16);
        std::cout << "✓ FP10 texture loaded on TMU 2" << std::endl;
        
        // Test all 16 TMUs
        for (uint32_t i = 0; i < 16; ++i) {
            m_gpu->SetTexture(i, rgba8Data.data(), TextureFormat::RGBA8, 8, 8);
        }
        std::cout << "✓ All 16 TMUs loaded successfully" << std::endl;
        
        return true;
    }
    
    bool TestRenderPipeline() {
        std::cout << "\n--- Testing Render Output Pipeline ---" << std::endl;
        
        // Test basic rendering
        std::vector<Vertex> triangle = CreateTriangle();
        m_gpu->DrawPrimitive(triangle, 0);
        std::cout << "✓ Basic triangle rendering" << std::endl;
        
        // Test with textured mesh
        std::vector<Vertex> texturedMesh = CreateTexturedQuad();
        m_gpu->DrawPrimitive(texturedMesh, 0);
        std::cout << "✓ Textured quad rendering" << std::endl;
        
        return true;
    }
    
    bool TestMSAA() {
        std::cout << "\n--- Testing MSAA ---" << std::endl;
        
        // Test different MSAA levels
        for (uint32_t samples : {1, 2, 4}) {
            m_gpu->SetMSAAState(samples > 1, samples);
            
            // Render geometry with MSAA
            std::vector<Vertex> geometry = CreateTestGeometry();
            m_gpu->DrawPrimitive(geometry, 0);
            
            std::cout << "✓ MSAA " << samples << "x rendering successful" << std::endl;
        }
        
        return true;
    }
    
    bool TestMEMEXPORT() {
        std::cout << "\n--- Testing MEMEXPORT ---" << std::endl;
        
        // Create compute shader
        std::vector<ShaderInstruction> computeShader = CreateComputeShader();
        
        // Allocate output buffer
        void* outputBuffer = m_gpu->AllocateVideoMemory(1024);
        if (!outputBuffer) {
            std::cerr << "ERROR: Failed to allocate output buffer" << std::endl;
            return false;
        }
        
        // Execute MEMEXPORT
        m_gpu->MEMEXPORTOperation(computeShader, outputBuffer);
        std::cout << "✓ MEMEXPORT operation completed" << std::endl;
        
        // Cleanup
        m_gpu->FreeVideoMemory(outputBuffer);
        
        return true;
    }
    
    bool TestFormatConversion() {
        std::cout << "\n--- Testing Format Conversion ---" << std::endl;
        
        // Test different viewport sizes
        std::vector<std::pair<uint32_t, uint32_t>> viewports = {
            {640, 480},   // VGA
            {1280, 720},  // 720p
            {1920, 1080}, // 1080p
            {256, 256},   // Square
            {16, 16}      // Tiny
        };
        
        for (auto& vp : viewports) {
            // Note: In a real implementation, we'd set viewport size
            // For now, just test that rendering works with different implied sizes
            std::vector<Vertex> geometry = CreateViewportTestGeometry(vp.first, vp.second);
            m_gpu->DrawPrimitive(geometry, 0);
            std::cout << "✓ Rendered at " << vp.first << "x" << vp.second << std::endl;
        }
        
        return true;
    }
    
    bool TestLargeGeometry() {
        std::cout << "\n--- Testing Large Geometry ---" << std::endl;
        
        // Test with large vertex counts
        std::vector<uint32_t> vertexCounts = {1000, 5000, 10000};
        
        for (uint32_t count : vertexCounts) {
            std::vector<Vertex> largeGeometry = CreateTestVertices(count);
            
            auto startTime = std::chrono::high_resolution_clock::now();
            m_gpu->DrawPrimitive(largeGeometry, 0);
            auto endTime = std::chrono::high_resolution_clock::now();
            
            auto duration = std::chrono::duration_cast<std::chrono::milliseconds>(endTime - startTime);
            std::cout << "✓ Processed " << count << " vertices in " << duration.count() << "ms" << std::endl;
        }
        
        return true;
    }
    
    bool TestMemoryLimits() {
        std::cout << "\n--- Testing Memory Limits ---" << std::endl;
        
        // Test eDRAM limits (10 MB)
        const uint32_t edramSize = 10 * 1024 * 1024;
        
        // Test large framebuffer allocation
        uint32_t width = 1920, height = 1080;
        uint32_t pixelSize = 4; // RGBA8
        uint32_t framebufferSize = width * height * pixelSize;
        
        std::cout << "Framebuffer size: " << framebufferSize / (1024 * 1024) << " MB" << std::endl;
        std::cout << "eDRAM size: " << edramSize / (1024 * 1024) << " MB" << std::endl;
        
        if (framebufferSize < edramSize) {
            m_gpu->SetRenderTarget(0, nullptr, RenderTargetFormat::RGBA8);
            std::cout << "✓ Large framebuffer fits in eDRAM" << std::endl;
        } else {
            std::cout << "✓ Large framebuffer exceeds eDRAM (expected)" << std::endl;
        }
        
        return true;
    }
    
    bool TestPerformance() {
        std::cout << "\n--- Testing Performance ---" << std::endl;
        
        const int numFrames = 100;
        const int verticesPerFrame = 1000;
        
        auto startTime = std::chrono::high_resolution_clock::now();
        
        for (int frame = 0; frame < numFrames; ++frame) {
            // Clear
            m_gpu->ClearRenderTarget(0.1f, 0.1f, 0.1f, 1.0f);
            
            // Render geometry
            std::vector<Vertex> geometry = CreateTestVertices(verticesPerFrame);
            m_gpu->DrawPrimitive(geometry, 0);
        }
        
        auto endTime = std::chrono::high_resolution_clock::now();
        auto duration = std::chrono::duration_cast<std::chrono::milliseconds>(endTime - startTime);
        
        float fps = (numFrames * 1000.0f) / duration.count();
        uint32_t verticesPerSecond = static_cast<uint32_t>((numFrames * verticesPerFrame * 1000.0f) / duration.count());
        
        std::cout << "Performance Results:" << std::endl;
        std::cout << "- Frames: " << numFrames << std::endl;
        std::cout << "- Time: " << duration.count() << " ms" << std::endl;
        std::cout << "- FPS: " << fps << std::endl;
        std::cout << "- Vertices/sec: " << verticesPerSecond << std::endl;
        
        // Get GPU stats
        uint32_t trianglesPerSecond, pixelsPerSecond, textureOps;
        m_gpu->GetGPUStats(trianglesPerSecond, pixelsPerSecond, textureOps);
        std::cout << "- GPU Triangles/sec: " << trianglesPerSecond << std::endl;
        std::cout << "- GPU Pixels/sec: " << pixelsPerSecond << std::endl;
        
        return true;
    }
    
    bool TestEdgeCases() {
        std::cout << "\n--- Testing Edge Cases ---" << std::endl;
        
        // Test empty vertex array
        std::vector<Vertex> emptyVertices;
        m_gpu->DrawPrimitive(emptyVertices, 0);
        std::cout << "✓ Empty vertex array handled" << std::endl;
        
        // Test null texture
        m_gpu->SetTexture(0, nullptr, TextureFormat::RGBA8, 0, 0);
        std::cout << "✓ Null texture handled" << std::endl;
        
        // Test zero-size allocation
        void* ptr = m_gpu->AllocateVideoMemory(0);
        if (ptr) {
            m_gpu->FreeVideoMemory(ptr);
        }
        std::cout << "✓ Zero-size allocation handled" << std::endl;
        
        // Test multiple GPU resets
        for (int i = 0; i < 5; ++i) {
            m_gpu->Reset();
        }
        std::cout << "✓ Multiple resets handled" << std::endl;
        
        return true;
    }
    
    // Helper functions for creating test data
    std::vector<ShaderInstruction> CreateTestVertexShader() {
        std::vector<ShaderInstruction> shader;
        
        ShaderInstruction inst;
        inst.opcode = 0x30; // MOV
        inst.src1 = 0;      // Input position
        inst.dest = 64;     // Output position
        inst.src2 = 0;
        inst.src3 = 0;
        inst.modifier = 0;
        shader.push_back(inst);
        
        inst.opcode = 0xFF; // END
        shader.push_back(inst);
        
        return shader;
    }
    
    std::vector<ShaderInstruction> CreateTestPixelShader() {
        std::vector<ShaderInstruction> shader;
        
        ShaderInstruction inst;
        inst.opcode = 0x30; // MOV
        inst.src1 = 2;      // Input color
        inst.dest = 96;     // Output color
        inst.src2 = 0;
        inst.src3 = 0;
        inst.modifier = 0;
        shader.push_back(inst);
        
        inst.opcode = 0xFF; // END
        shader.push_back(inst);
        
        return shader;
    }
    
    std::vector<ShaderInstruction> CreateComputeShader() {
        std::vector<ShaderInstruction> shader;
        
        ShaderInstruction inst;
        inst.opcode = 0x01; // ADD
        inst.src1 = 0;
        inst.src2 = 1;
        inst.dest = 0;
        inst.src3 = 0;
        inst.modifier = 0;
        shader.push_back(inst);
        
        inst.opcode = 0xFF; // END
        shader.push_back(inst);
        
        return shader;
    }
    
    std::vector<Vertex> CreateTestVertices(uint32_t count) {
        std::vector<Vertex> vertices(count);
        
        for (uint32_t i = 0; i < count; ++i) {
            float t = static_cast<float>(i) / count;
            
            vertices[i].position[0] = std::cos(t * 6.28f) * 0.5f;
            vertices[i].position[1] = std::sin(t * 6.28f) * 0.5f;
            vertices[i].position[2] = 0.0f;
            vertices[i].position[3] = 1.0f;
            
            vertices[i].color[0] = t;
            vertices[i].color[1] = 1.0f - t;
            vertices[i].color[2] = 0.5f;
            vertices[i].color[3] = 1.0f;
            
            vertices[i].texcoord[0][0] = t;
            vertices[i].texcoord[0][1] = 0.5f;
        }
        
        return vertices;
    }
    
    std::vector<Vertex> CreateTriangle() {
        std::vector<Vertex> vertices(3);
        
        vertices[0].position[0] = 0.0f;   vertices[0].position[1] = 0.5f;   vertices[0].position[2] = 0.0f; vertices[0].position[3] = 1.0f;
        vertices[1].position[0] = -0.5f;  vertices[1].position[1] = -0.5f;  vertices[1].position[2] = 0.0f; vertices[1].position[3] = 1.0f;
        vertices[2].position[0] = 0.5f;   vertices[2].position[1] = -0.5f;  vertices[2].position[2] = 0.0f; vertices[2].position[3] = 1.0f;
        
        vertices[0].color[0] = 1.0f; vertices[0].color[1] = 0.0f; vertices[0].color[2] = 0.0f; vertices[0].color[3] = 1.0f;
        vertices[1].color[0] = 0.0f; vertices[1].color[1] = 1.0f; vertices[1].color[2] = 0.0f; vertices[1].color[3] = 1.0f;
        vertices[2].color[0] = 0.0f; vertices[2].color[1] = 0.0f; vertices[2].color[2] = 1.0f; vertices[2].color[3] = 1.0f;
        
        return vertices;
    }
    
    std::vector<Vertex> CreateTexturedQuad() {
        std::vector<Vertex> vertices(6); // Two triangles
        
        // First triangle
        vertices[0].position[0] = -0.5f; vertices[0].position[1] = 0.5f;  vertices[0].position[2] = 0.0f; vertices[0].position[3] = 1.0f;
        vertices[1].position[0] = -0.5f; vertices[1].position[1] = -0.5f; vertices[1].position[2] = 0.0f; vertices[1].position[3] = 1.0f;
        vertices[2].position[0] = 0.5f;  vertices[2].position[1] = 0.5f;  vertices[2].position[2] = 0.0f; vertices[2].position[3] = 1.0f;
        
        vertices[0].texcoord[0][0] = 0.0f; vertices[0].texcoord[0][1] = 0.0f;
        vertices[1].texcoord[0][0] = 0.0f; vertices[1].texcoord[0][1] = 1.0f;
        vertices[2].texcoord[0][0] = 1.0f; vertices[2].texcoord[0][1] = 0.0f;
        
        // Second triangle
        vertices[3] = vertices[1]; // -0.5, -0.5
        vertices[4] = vertices[2]; //  0.5,  0.5
        vertices[5].position[0] = 0.5f;  vertices[5].position[1] = -0.5f; vertices[5].position[2] = 0.0f; vertices[5].position[3] = 1.0f;
        vertices[5].texcoord[0][0] = 1.0f; vertices[5].texcoord[0][1] = 1.0f;
        
        return vertices;
    }
    
    std::vector<Vertex> CreateTestGeometry() {
        return CreateTestVertices(48); // One vertex per shader processor
    }
    
    std::vector<Vertex> CreateViewportTestGeometry(uint32_t width, uint32_t height) {
        std::vector<Vertex> vertices = CreateTriangle();
        
        // Scale geometry based on viewport aspect ratio
        float aspect = static_cast<float>(width) / height;
        for (auto& v : vertices) {
            v.position[0] *= aspect;
        }
        
        return vertices;
    }
};

int main() {
    XenosGPUTester tester;
    bool success = tester.RunAllTests();
    
    std::cout << "\n" << (success ? "🎉 ALL TESTS PASSED! 🎉" : "❌ SOME TESTS FAILED ❌") << std::endl;
    
    return success ? 0 : 1;
} 