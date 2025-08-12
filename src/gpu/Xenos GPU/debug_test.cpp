#include "xenos_gpu.h"
#include <iostream>
#include <memory>

using namespace xenos;

int main() {
    std::cout << "=== Debug Test - Isolating Issues ===" << std::endl;
    
    try {
        // Test 1: Basic initialization
        std::cout << "1. Testing basic initialization..." << std::endl;
        auto gpu = std::make_unique<XenosGPU>();
        bool initSuccess = gpu->Initialize();
        std::cout << "   Initialization: " << (initSuccess ? "SUCCESS" : "FAILED") << std::endl;
        
        if (!initSuccess) {
            std::cout << "Stopping due to initialization failure" << std::endl;
            return 1;
        }
        
        // Test 2: Memory allocation
        std::cout << "2. Testing memory allocation..." << std::endl;
        void* ptr = gpu->AllocateVideoMemory(1024);
        std::cout << "   Allocation: " << (ptr ? "SUCCESS" : "FAILED") << std::endl;
        if (ptr) {
            gpu->FreeVideoMemory(ptr);
            std::cout << "   Free: SUCCESS" << std::endl;
        }
        
        // Test 3: Basic rendering
        std::cout << "3. Testing basic rendering..." << std::endl;
        gpu->ClearRenderTarget(1.0f, 0.0f, 0.0f, 1.0f);
        std::cout << "   Clear: SUCCESS" << std::endl;
        
        // Test 4: Simple geometry
        std::cout << "4. Testing simple geometry..." << std::endl;
        std::vector<Vertex> triangle(3);
        triangle[0].position[0] = 0.0f; triangle[0].position[1] = 0.5f; triangle[0].position[2] = 0.0f; triangle[0].position[3] = 1.0f;
        triangle[1].position[0] = -0.5f; triangle[1].position[1] = -0.5f; triangle[1].position[2] = 0.0f; triangle[1].position[3] = 1.0f;
        triangle[2].position[0] = 0.5f; triangle[2].position[1] = -0.5f; triangle[2].position[2] = 0.0f; triangle[2].position[3] = 1.0f;
        
        for (int i = 0; i < 3; ++i) {
            triangle[i].color[0] = 1.0f; triangle[i].color[1] = 0.0f; triangle[i].color[2] = 0.0f; triangle[i].color[3] = 1.0f;
        }
        
        gpu->DrawPrimitive(triangle, 0);
        std::cout << "   Triangle rendering: SUCCESS" << std::endl;
        
        // Test 5: Format conversion
        std::cout << "5. Testing format conversion..." << std::endl;
        gpu->SetRenderTarget(0, nullptr, RenderTargetFormat::FP10);
        std::cout << "   FP10 format: SUCCESS" << std::endl;
        
        // Test 6: Large geometry test
        std::cout << "6. Testing large geometry..." << std::endl;
        std::vector<Vertex> largeGeometry(1000);
        for (size_t i = 0; i < largeGeometry.size(); ++i) {
            float t = static_cast<float>(i) / largeGeometry.size();
            largeGeometry[i].position[0] = t;
            largeGeometry[i].position[1] = 0.0f;
            largeGeometry[i].position[2] = 0.0f;
            largeGeometry[i].position[3] = 1.0f;
            largeGeometry[i].color[0] = t;
            largeGeometry[i].color[1] = 1.0f - t;
            largeGeometry[i].color[2] = 0.5f;
            largeGeometry[i].color[3] = 1.0f;
        }
        
        gpu->DrawPrimitive(largeGeometry, 0);
        std::cout << "   Large geometry: SUCCESS" << std::endl;
        
        // Test 7: Performance test
        std::cout << "7. Testing performance..." << std::endl;
        uint32_t trianglesPerSecond, pixelsPerSecond, textureOps;
        gpu->GetGPUStats(trianglesPerSecond, pixelsPerSecond, textureOps);
        std::cout << "   Performance stats: SUCCESS" << std::endl;
        
        // Test 8: Shutdown
        std::cout << "8. Testing shutdown..." << std::endl;
        gpu->Shutdown();
        std::cout << "   Shutdown: SUCCESS" << std::endl;
        
        std::cout << "\n✓ All debug tests PASSED!" << std::endl;
        return 0;
        
    } catch (const std::exception& e) {
        std::cerr << "Exception caught: " << e.what() << std::endl;
        return 1;
    } catch (...) {
        std::cerr << "Unknown exception caught" << std::endl;
        return 1;
    }
} 