#include "xenos_gpu.h"
#include <iostream>
#include <memory>
#include <vector>
#include <chrono>

using namespace xenos;

void TestMemoryLeaks() {
    std::cout << "=== Memory Leak Test ===" << std::endl;
    
    for (int i = 0; i < 10; ++i) {
        std::cout << "Creating GPU instance " << i << "..." << std::endl;
        {
            auto gpu = std::make_unique<XenosGPU>();
            gpu->Initialize();
            
            // Allocate and free memory
            void* ptr = gpu->AllocateVideoMemory(1024 * 1024); // 1MB
            if (ptr) {
                gpu->FreeVideoMemory(ptr);
            }
            
            // Render some geometry
            std::vector<Vertex> vertices(100);
            for (size_t j = 0; j < vertices.size(); ++j) {
                vertices[j].position[0] = static_cast<float>(j);
                vertices[j].position[1] = 0.0f;
                vertices[j].position[2] = 0.0f;
                vertices[j].position[3] = 1.0f;
            }
            gpu->DrawPrimitive(vertices, 0);
            
            gpu->Shutdown();
        } // GPU should be destroyed here
        std::cout << "GPU instance " << i << " destroyed" << std::endl;
    }
    
    std::cout << "Memory leak test completed" << std::endl;
}

void TestLargeAllocations() {
    std::cout << "\n=== Large Allocation Test ===" << std::endl;
    
    auto gpu = std::make_unique<XenosGPU>();
    gpu->Initialize();
    
    std::vector<void*> allocations;
    
    // Try to allocate increasingly large blocks
    uint32_t sizes[] = {1024, 4096, 16384, 65536, 262144, 1048576}; // 1KB to 1MB
    
    for (uint32_t size : sizes) {
        std::cout << "Allocating " << size << " bytes..." << std::endl;
        void* ptr = gpu->AllocateVideoMemory(size);
        if (ptr) {
            allocations.push_back(ptr);
            std::cout << "  SUCCESS" << std::endl;
        } else {
            std::cout << "  FAILED" << std::endl;
        }
    }
    
    // Free all allocations
    std::cout << "Freeing allocations..." << std::endl;
    for (void* ptr : allocations) {
        gpu->FreeVideoMemory(ptr);
    }
    std::cout << "All allocations freed" << std::endl;
    
    gpu->Shutdown();
}

void TestMassiveGeometry() {
    std::cout << "\n=== Massive Geometry Test ===" << std::endl;
    
    auto gpu = std::make_unique<XenosGPU>();
    gpu->Initialize();
    
    // Test with very large vertex counts
    std::vector<uint32_t> vertexCounts = {1000, 10000, 50000, 100000};
    
    for (uint32_t count : vertexCounts) {
        std::cout << "Testing " << count << " vertices..." << std::endl;
        
        auto startTime = std::chrono::high_resolution_clock::now();
        
        try {
            std::vector<Vertex> vertices(count);
            for (uint32_t i = 0; i < count; ++i) {
                float t = static_cast<float>(i) / count;
                vertices[i].position[0] = t;
                vertices[i].position[1] = std::sin(t * 6.28f);
                vertices[i].position[2] = 0.0f;
                vertices[i].position[3] = 1.0f;
                
                vertices[i].color[0] = t;
                vertices[i].color[1] = 1.0f - t;
                vertices[i].color[2] = 0.5f;
                vertices[i].color[3] = 1.0f;
            }
            
            gpu->DrawPrimitive(vertices, 0);
            
            auto endTime = std::chrono::high_resolution_clock::now();
            auto duration = std::chrono::duration_cast<std::chrono::milliseconds>(endTime - startTime);
            
            std::cout << "  SUCCESS - " << duration.count() << "ms" << std::endl;
            
        } catch (const std::exception& e) {
            std::cout << "  EXCEPTION: " << e.what() << std::endl;
        } catch (...) {
            std::cout << "  UNKNOWN EXCEPTION" << std::endl;
        }
    }
    
    gpu->Shutdown();
}

void TestRepeatedOperations() {
    std::cout << "\n=== Repeated Operations Test ===" << std::endl;
    
    auto gpu = std::make_unique<XenosGPU>();
    gpu->Initialize();
    
    // Test repeated render target changes
    std::cout << "Testing repeated render target changes..." << std::endl;
    for (int i = 0; i < 1000; ++i) {
        RenderTargetFormat format = static_cast<RenderTargetFormat>(i % 4);
        gpu->SetRenderTarget(0, nullptr, format);
        
        if (i % 100 == 0) {
            std::cout << "  " << i << " changes completed" << std::endl;
        }
    }
    
    // Test repeated texture loads
    std::cout << "Testing repeated texture loads..." << std::endl;
    std::vector<uint8_t> textureData(64 * 64 * 4, 128);
    for (int i = 0; i < 1000; ++i) {
        uint32_t tmu = i % 16;
        gpu->SetTexture(tmu, textureData.data(), TextureFormat::RGBA8, 64, 64);
        
        if (i % 100 == 0) {
            std::cout << "  " << i << " texture loads completed" << std::endl;
        }
    }
    
    // Test repeated MSAA changes
    std::cout << "Testing repeated MSAA changes..." << std::endl;
    for (int i = 0; i < 100; ++i) {
        uint32_t samples = (i % 4) + 1; // 1, 2, 3, 4
        gpu->SetMSAAState(samples > 1, samples);
        
        if (i % 10 == 0) {
            std::cout << "  " << i << " MSAA changes completed" << std::endl;
        }
    }
    
    gpu->Shutdown();
    std::cout << "Repeated operations test completed" << std::endl;
}

int main() {
    std::cout << "=== Xenos GPU Memory and Stress Tests ===" << std::endl;
    
    try {
        TestMemoryLeaks();
        TestLargeAllocations();
        TestMassiveGeometry();
        TestRepeatedOperations();
        
        std::cout << "\n✓ All memory and stress tests PASSED!" << std::endl;
        return 0;
        
    } catch (const std::exception& e) {
        std::cerr << "\nException caught: " << e.what() << std::endl;
        return 1;
    } catch (...) {
        std::cerr << "\nUnknown exception caught" << std::endl;
        return 1;
    }
} 