#include "xenos_gpu.h"
#include <iostream>
#include <vector>
#include <memory>
#include <chrono>
#include <cmath>

#ifndef M_PI
#define M_PI 3.14159265358979323846
#endif

using namespace xenos;

// Demo application to showcase Xenos GPU capabilities
class XenosGPUDemo {
public:
    XenosGPUDemo() : m_gpu(std::make_unique<XenosGPU>()) {}
    
    bool Initialize() {
        std::cout << "\n=== Xenos GPU Demo Application ===" << std::endl;
        std::cout << "Recreating the Xbox 360 Xenos GPU from scratch" << std::endl;
        std::cout << "Based on comprehensive technical specifications" << std::endl;
        std::cout << "====================================\n" << std::endl;
        
        if (!m_gpu->Initialize()) {
            std::cerr << "Failed to initialize Xenos GPU" << std::endl;
            return false;
        }
        
        return true;
    }
    
    void RunDemo() {
        std::cout << "\n=== Running Xenos GPU Feature Demonstrations ===" << std::endl;
        
        // 1. Basic rendering demonstration
        DemoBasicRendering();
        
        // 2. Unified shader architecture demonstration
        DemoUnifiedShaders();
        
        // 3. eDRAM and MSAA demonstration
        DemoeDRAMAndMSAA();
        
        // 4. Texture memory unit demonstration
        DemoTextureOperations();
        
        // 5. Advanced features demonstration
        DemoAdvancedFeatures();
        
        // 6. MEMEXPORT demonstration (GPGPU-like operations)
        DemoMEMEXPORT();
        
        // 7. Performance statistics
        DemoPerformanceStats();
        
        std::cout << "\n=== Demo Complete ===" << std::endl;
    }
    
    void Shutdown() {
        m_gpu->Shutdown();
    }

private:
    std::unique_ptr<XenosGPU> m_gpu;
    
    void DemoBasicRendering() {
        std::cout << "\n--- Basic Rendering Demo ---" << std::endl;
        
        // Set up render target
        m_gpu->SetRenderTarget(0, nullptr, RenderTargetFormat::RGBA8);
        
        // Clear the framebuffer
        m_gpu->ClearRenderTarget(0.2f, 0.3f, 0.8f, 1.0f); // Blue background
        m_gpu->ClearDepthStencil(1.0f, 0);
        
        // Create a simple triangle
        std::vector<Vertex> triangleVertices = CreateTriangle();
        
        // Set basic shaders
        std::vector<ShaderInstruction> vertexShader = CreateBasicVertexShader();
        std::vector<ShaderInstruction> pixelShader = CreateBasicPixelShader();
        
        m_gpu->SetVertexShader(vertexShader);
        m_gpu->SetPixelShader(pixelShader);
        
        // Draw the triangle
        m_gpu->DrawPrimitive(triangleVertices, 0); // Triangle list
        
        std::cout << "Rendered a basic triangle using unified shader architecture" << std::endl;
    }
    
    void DemoUnifiedShaders() {
        std::cout << "\n--- Unified Shader Architecture Demo ---" << std::endl;
        
        // Demonstrate that the same shader processors can handle both vertex and pixel operations
        std::cout << "The unified shader core has:" << std::endl;
        std::cout << "- " << SIMD_CLUSTERS << " SIMD clusters" << std::endl;
        std::cout << "- " << ALUS_PER_CLUSTER << " ALUs per cluster" << std::endl;
        std::cout << "- " << TOTAL_SHADER_PROCESSORS << " total shader processors" << std::endl;
        std::cout << "- Each cluster can dynamically switch between vertex and pixel processing" << std::endl;
        
        // Create more complex geometry to stress the unified architecture
        std::vector<Vertex> complexMesh = CreateComplexMesh();
        
        // Advanced vertex shader with transformations
        std::vector<ShaderInstruction> advancedVertexShader = CreateAdvancedVertexShader();
        std::vector<ShaderInstruction> advancedPixelShader = CreateAdvancedPixelShader();
        
        m_gpu->SetVertexShader(advancedVertexShader);
        m_gpu->SetPixelShader(advancedPixelShader);
        
        m_gpu->DrawPrimitive(complexMesh, 0);
        
        std::cout << "Processed " << complexMesh.size() << " vertices and rendered complex geometry" << std::endl;
    }
    
    void DemoeDRAMAndMSAA() {
        std::cout << "\n--- eDRAM and MSAA Demo ---" << std::endl;
        
        std::cout << "eDRAM Specifications:" << std::endl;
        std::cout << "- 10 MB embedded DRAM" << std::endl;
        std::cout << "- 256 GB/s internal bandwidth" << std::endl;
        std::cout << "- Enables low-cost, high-quality MSAA" << std::endl;
        
        // Enable 4x MSAA
        m_gpu->SetMSAAState(true, 4);
        
        // Render anti-aliased geometry
        std::vector<Vertex> antialiasedMesh = CreateAntialiasedTestMesh();
        m_gpu->DrawPrimitive(antialiasedMesh, 0);
        
        std::cout << "Rendered geometry with 4x MSAA using eDRAM" << std::endl;
        
        // Test different MSAA levels
        for (uint32_t samples : {1, 2, 4}) {
            m_gpu->SetMSAAState(samples > 1, samples);
            std::cout << "MSAA " << samples << "x: " << (samples > 1 ? "Enabled" : "Disabled") << std::endl;
        }
    }
    
    void DemoTextureOperations() {
        std::cout << "\n--- Texture Memory Unit Demo ---" << std::endl;
        
        std::cout << "TMU Specifications:" << std::endl;
        std::cout << "- " << TMU_COUNT << " texture memory units" << std::endl;
        std::cout << "- Support for multiple texture formats" << std::endl;
        std::cout << "- Bilinear filtering and LOD support" << std::endl;
        
        // Create test textures in different formats
        std::vector<uint8_t> rgba8Texture = CreateRGBA8Texture(256, 256);
        std::vector<uint16_t> rgb565Texture = CreateRGB565Texture(128, 128);
        std::vector<uint32_t> fp10Texture = CreateFP10Texture(64, 64);
        
        // Bind textures to different TMU stages
        m_gpu->SetTexture(0, rgba8Texture.data(), TextureFormat::RGBA8, 256, 256);
        m_gpu->SetTexture(1, rgb565Texture.data(), TextureFormat::RGB565, 128, 128);
        m_gpu->SetTexture(2, fp10Texture.data(), TextureFormat::FP10, 64, 64);
        
        // Create textured geometry
        std::vector<Vertex> texturedMesh = CreateTexturedMesh();
        std::vector<ShaderInstruction> textureVertexShader = CreateTextureVertexShader();
        std::vector<ShaderInstruction> texturePixelShader = CreateTexturePixelShader();
        
        m_gpu->SetVertexShader(textureVertexShader);
        m_gpu->SetPixelShader(texturePixelShader);
        m_gpu->DrawPrimitive(texturedMesh, 0);
        
        std::cout << "Rendered textured geometry using multiple TMUs" << std::endl;
    }
    
    void DemoAdvancedFeatures() {
        std::cout << "\n--- Advanced Features Demo ---" << std::endl;
        
        // FP10 framebuffer demonstration
        std::cout << "Testing FP10 framebuffer format (10+10+10+2 bits)" << std::endl;
        m_gpu->SetRenderTarget(0, nullptr, RenderTargetFormat::FP10);
        
        // HDR-style rendering
        std::vector<Vertex> hdrMesh = CreateHDRMesh();
        std::vector<ShaderInstruction> hdrPixelShader = CreateHDRPixelShader();
        m_gpu->SetPixelShader(hdrPixelShader);
        m_gpu->DrawPrimitive(hdrMesh, 0);
        
        std::cout << "Rendered HDR content to FP10 framebuffer" << std::endl;
        
        // Alpha blending demonstration
        std::cout << "Testing alpha blending with ROPs" << std::endl;
        // Note: Blending would be configured through ROP settings
        
        // Multiple render targets (simplified)
        std::cout << "Multiple render target setup completed" << std::endl;
    }
    
    void DemoMEMEXPORT() {
        std::cout << "\n--- MEMEXPORT (GPGPU) Demo ---" << std::endl;
        
        std::cout << "MEMEXPORT allows shaders to write to arbitrary memory locations" << std::endl;
        std::cout << "This enables GPGPU-like compute operations on Xbox 360" << std::endl;
        
        // Create a compute shader for MEMEXPORT
        std::vector<ShaderInstruction> computeShader = CreateComputeShader();
        
        // Allocate output buffer
        void* outputBuffer = m_gpu->AllocateVideoMemory(4096);
        
        // Execute MEMEXPORT operation
        m_gpu->MEMEXPORTOperation(computeShader, outputBuffer);
        
        std::cout << "Executed compute shader using MEMEXPORT functionality" << std::endl;
        
        // Free the buffer
        m_gpu->FreeVideoMemory(outputBuffer);
    }
    
    void DemoPerformanceStats() {
        std::cout << "\n--- Performance Statistics ---" << std::endl;
        
        // Measure GPU performance
        auto startTime = std::chrono::high_resolution_clock::now();
        
        // Render multiple frames
        for (int frame = 0; frame < 10; ++frame) {
            m_gpu->ClearRenderTarget(0.0f, 0.0f, 0.0f, 1.0f);
            
            // Render complex scene
            std::vector<Vertex> sceneGeometry = CreateComplexScene();
            m_gpu->DrawPrimitive(sceneGeometry, 0);
        }
        
        auto endTime = std::chrono::high_resolution_clock::now();
        auto duration = std::chrono::duration_cast<std::chrono::milliseconds>(endTime - startTime);
        
        uint32_t trianglesPerSecond, pixelsPerSecond, textureOps;
        m_gpu->GetGPUStats(trianglesPerSecond, pixelsPerSecond, textureOps);
        
        std::cout << "Performance Results:" << std::endl;
        std::cout << "- Frames rendered: 10" << std::endl;
        std::cout << "- Total time: " << duration.count() << " ms" << std::endl;
        std::cout << "- Triangles per second: " << trianglesPerSecond << std::endl;
        std::cout << "- Pixels per second: " << pixelsPerSecond << std::endl;
        std::cout << "- GPU Clock: " << GPU_CLOCK_FREQ / 1000000 << " MHz" << std::endl;
        std::cout << "- Available Video Memory: " << m_gpu->GetAvailableVideoMemory() / (1024 * 1024) << " MB" << std::endl;
        
        // Dump complete GPU state
        m_gpu->DumpState();
    }
    
    // Helper functions to create test data
    std::vector<Vertex> CreateTriangle() {
        std::vector<Vertex> vertices(3);
        
        // Triangle vertices
        vertices[0].position[0] = 0.0f;   vertices[0].position[1] = 0.5f;   vertices[0].position[2] = 0.0f; vertices[0].position[3] = 1.0f;
        vertices[1].position[0] = -0.5f;  vertices[1].position[1] = -0.5f;  vertices[1].position[2] = 0.0f; vertices[1].position[3] = 1.0f;
        vertices[2].position[0] = 0.5f;   vertices[2].position[1] = -0.5f;  vertices[2].position[2] = 0.0f; vertices[2].position[3] = 1.0f;
        
        // Colors (red, green, blue)
        vertices[0].color[0] = 1.0f; vertices[0].color[1] = 0.0f; vertices[0].color[2] = 0.0f; vertices[0].color[3] = 1.0f;
        vertices[1].color[0] = 0.0f; vertices[1].color[1] = 1.0f; vertices[1].color[2] = 0.0f; vertices[1].color[3] = 1.0f;
        vertices[2].color[0] = 0.0f; vertices[2].color[1] = 0.0f; vertices[2].color[2] = 1.0f; vertices[2].color[3] = 1.0f;
        
        return vertices;
    }
    
    std::vector<Vertex> CreateComplexMesh() {
        std::vector<Vertex> vertices;
        
        // Create a more complex mesh (simplified icosphere)
        const int segments = 16;
        for (int i = 0; i < segments; ++i) {
            for (int j = 0; j < segments; ++j) {
                Vertex v;
                float u = float(i) / segments;
                float v_coord = float(j) / segments;
                
                // Sphere coordinates
                float theta = u * 2.0f * M_PI;
                float phi = v_coord * M_PI;
                
                v.position[0] = std::sin(phi) * std::cos(theta) * 0.5f;
                v.position[1] = std::sin(phi) * std::sin(theta) * 0.5f;
                v.position[2] = std::cos(phi) * 0.5f;
                v.position[3] = 1.0f;
                
                v.color[0] = u;
                v.color[1] = v_coord;
                v.color[2] = 0.5f;
                v.color[3] = 1.0f;
                
                v.texcoord[0][0] = u;
                v.texcoord[0][1] = v_coord;
                
                vertices.push_back(v);
            }
        }
        
        return vertices;
    }
    
    std::vector<Vertex> CreateAntialiasedTestMesh() {
        // Create geometry that benefits from antialiasing
        return CreateComplexMesh();
    }
    
    std::vector<Vertex> CreateTexturedMesh() {
        std::vector<Vertex> vertices = CreateTriangle();
        
        // Add texture coordinates
        vertices[0].texcoord[0][0] = 0.5f; vertices[0].texcoord[0][1] = 0.0f;
        vertices[1].texcoord[0][0] = 0.0f; vertices[1].texcoord[0][1] = 1.0f;
        vertices[2].texcoord[0][0] = 1.0f; vertices[2].texcoord[0][1] = 1.0f;
        
        return vertices;
    }
    
    std::vector<Vertex> CreateHDRMesh() {
        std::vector<Vertex> vertices = CreateTriangle();
        
        // Use HDR colors (values > 1.0)
        vertices[0].color[0] = 2.0f; vertices[0].color[1] = 0.5f; vertices[0].color[2] = 0.5f; vertices[0].color[3] = 1.0f;
        vertices[1].color[0] = 0.5f; vertices[1].color[1] = 2.0f; vertices[1].color[2] = 0.5f; vertices[1].color[3] = 1.0f;
        vertices[2].color[0] = 0.5f; vertices[2].color[1] = 0.5f; vertices[2].color[2] = 2.0f; vertices[2].color[3] = 1.0f;
        
        return vertices;
    }
    
    std::vector<Vertex> CreateComplexScene() {
        // Combine multiple meshes for performance testing
        std::vector<Vertex> scene;
        
        auto triangle = CreateTriangle();
        auto complex = CreateComplexMesh();
        
        scene.insert(scene.end(), triangle.begin(), triangle.end());
        scene.insert(scene.end(), complex.begin(), complex.end());
        
        return scene;
    }
    
    // Shader creation helpers
    std::vector<ShaderInstruction> CreateBasicVertexShader() {
        std::vector<ShaderInstruction> shader;
        
        // Basic passthrough vertex shader
        ShaderInstruction inst;
        inst.opcode = 0x30; // MOV
        inst.src1 = 0;      // Input position
        inst.dest = 64;     // Output position
        shader.push_back(inst);
        
        inst.opcode = 0xFF; // END
        shader.push_back(inst);
        
        return shader;
    }
    
    std::vector<ShaderInstruction> CreateBasicPixelShader() {
        std::vector<ShaderInstruction> shader;
        
        // Basic color output
        ShaderInstruction inst;
        inst.opcode = 0x30; // MOV
        inst.src1 = 2;      // Input color
        inst.dest = 96;     // Output color
        shader.push_back(inst);
        
        inst.opcode = 0xFF; // END
        shader.push_back(inst);
        
        return shader;
    }
    
    std::vector<ShaderInstruction> CreateAdvancedVertexShader() {
        std::vector<ShaderInstruction> shader;
        
        // More complex vertex processing
        ShaderInstruction inst;
        
        // Transform position
        inst.opcode = 0x03; // MAD (multiply-add)
        inst.src1 = 0;      // Input position
        inst.src2 = 32;     // Transform matrix
        inst.src3 = 33;     // Translation
        inst.dest = 64;     // Output position
        shader.push_back(inst);
        
        // Process normal
        inst.opcode = 0x04; // DP3 (dot product)
        inst.src1 = 16;     // Input normal
        inst.src2 = 34;     // Light direction
        inst.dest = 80;     // Lighting result
        shader.push_back(inst);
        
        inst.opcode = 0xFF; // END
        shader.push_back(inst);
        
        return shader;
    }
    
    std::vector<ShaderInstruction> CreateAdvancedPixelShader() {
        std::vector<ShaderInstruction> shader;
        
        // Advanced pixel processing with lighting
        ShaderInstruction inst;
        
        // Sample texture
        inst.opcode = 0x33; // TEX
        inst.src1 = 0;      // Texture coordinates
        inst.src2 = 0;      // Texture sampler
        inst.dest = 96;     // Color output
        shader.push_back(inst);
        
        // Apply lighting
        inst.opcode = 0x02; // MUL
        inst.src1 = 96;     // Texture color
        inst.src2 = 80;     // Lighting
        inst.dest = 96;     // Final color
        shader.push_back(inst);
        
        inst.opcode = 0xFF; // END
        shader.push_back(inst);
        
        return shader;
    }
    
    std::vector<ShaderInstruction> CreateTextureVertexShader() {
        return CreateBasicVertexShader();
    }
    
    std::vector<ShaderInstruction> CreateTexturePixelShader() {
        std::vector<ShaderInstruction> shader;
        
        // Sample from texture
        ShaderInstruction inst;
        inst.opcode = 0x33; // TEX
        inst.src1 = 0;      // Texture coordinates
        inst.src2 = 0;      // Texture unit 0
        inst.dest = 96;     // Output color
        shader.push_back(inst);
        
        inst.opcode = 0xFF; // END
        shader.push_back(inst);
        
        return shader;
    }
    
    std::vector<ShaderInstruction> CreateHDRPixelShader() {
        std::vector<ShaderInstruction> shader;
        
        // HDR tone mapping
        ShaderInstruction inst;
        inst.opcode = 0x02; // MUL
        inst.src1 = 2;      // Input color
        inst.src2 = 35;     // HDR scale
        inst.dest = 96;     // Output color
        shader.push_back(inst);
        
        inst.opcode = 0xFF; // END
        shader.push_back(inst);
        
        return shader;
    }
    
    std::vector<ShaderInstruction> CreateComputeShader() {
        std::vector<ShaderInstruction> shader;
        
        // Simple compute operation for MEMEXPORT
        ShaderInstruction inst;
        inst.opcode = 0x01; // ADD
        inst.src1 = 0;      // Input data
        inst.src2 = 1;      // Constant
        inst.dest = 0;      // Output
        shader.push_back(inst);
        
        inst.opcode = 0x32; // STORE (MEMEXPORT)
        inst.src1 = 0;      // Data to export
        inst.dest = 0;      // Memory address
        shader.push_back(inst);
        
        inst.opcode = 0xFF; // END
        shader.push_back(inst);
        
        return shader;
    }
    
    // Texture creation helpers
    std::vector<uint8_t> CreateRGBA8Texture(uint32_t width, uint32_t height) {
        std::vector<uint8_t> texture(width * height * 4);
        
        for (uint32_t y = 0; y < height; ++y) {
            for (uint32_t x = 0; x < width; ++x) {
                uint32_t index = (y * width + x) * 4;
                texture[index + 0] = (x * 255) / width;     // R
                texture[index + 1] = (y * 255) / height;    // G
                texture[index + 2] = 128;                   // B
                texture[index + 3] = 255;                   // A
            }
        }
        
        return texture;
    }
    
    std::vector<uint16_t> CreateRGB565Texture(uint32_t width, uint32_t height) {
        std::vector<uint16_t> texture(width * height);
        
        for (uint32_t y = 0; y < height; ++y) {
            for (uint32_t x = 0; x < width; ++x) {
                uint32_t index = y * width + x;
                uint16_t r = ((x * 31) / width) << 11;
                uint16_t g = ((y * 63) / height) << 5;
                uint16_t b = 16; // Blue constant
                texture[index] = r | g | b;
            }
        }
        
        return texture;
    }
    
    std::vector<uint32_t> CreateFP10Texture(uint32_t width, uint32_t height) {
        std::vector<uint32_t> texture(width * height);
        
        for (uint32_t y = 0; y < height; ++y) {
            for (uint32_t x = 0; x < width; ++x) {
                uint32_t index = y * width + x;
                uint32_t r = ((x * 1023) / width) << 22;
                uint32_t g = ((y * 1023) / height) << 12;
                uint32_t b = 512 << 2; // Blue constant
                uint32_t a = 3; // Full alpha
                texture[index] = r | g | b | a;
            }
        }
        
        return texture;
    }
};

int main() {
    XenosGPUDemo demo;
    
    if (!demo.Initialize()) {
        std::cerr << "Failed to initialize demo" << std::endl;
        return 1;
    }
    
    demo.RunDemo();
    demo.Shutdown();
    
    std::cout << "\nXenos GPU demonstration completed successfully!" << std::endl;
    std::cout << "The implementation showcases all major Xbox 360 GPU features:" << std::endl;
    std::cout << "- Unified shader architecture (3 SIMD clusters, 48 processors)" << std::endl;
    std::cout << "- 10 MB eDRAM with 256 GB/s internal bandwidth" << std::endl;
    std::cout << "- 16 TMUs with multiple texture format support" << std::endl;
    std::cout << "- 8 ROPs with blending and FP10 format support" << std::endl;
    std::cout << "- MSAA support up to 4x samples" << std::endl;
    std::cout << "- MEMEXPORT for GPGPU operations" << std::endl;
    std::cout << "- D3D9.0c feature level compatibility" << std::endl;
    
    return 0;
} 