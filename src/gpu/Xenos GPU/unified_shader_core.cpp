#include "xenos_gpu.h"
#include <iostream>
#include <cmath>
#include <algorithm>

namespace xenos {

// ============================================================================
// UnifiedShaderCore Implementation
// ============================================================================

// Shader instruction opcodes (simplified set based on Xbox 360 shader ISA)
enum ShaderOpcode {
    // Arithmetic operations
    OP_ADD = 0x01,      // Add
    OP_MUL = 0x02,      // Multiply
    OP_MAD = 0x03,      // Multiply-add
    OP_DP3 = 0x04,      // 3-component dot product
    OP_DP4 = 0x05,      // 4-component dot product
    OP_RSQ = 0x06,      // Reciprocal square root
    OP_RCP = 0x07,      // Reciprocal
    OP_LOG = 0x08,      // Logarithm
    OP_EXP = 0x09,      // Exponential
    OP_POW = 0x0A,      // Power
    OP_SIN = 0x0B,      // Sine
    OP_COS = 0x0C,      // Cosine
    OP_MIN = 0x0D,      // Minimum
    OP_MAX = 0x0E,      // Maximum
    OP_FRC = 0x0F,      // Fractional part
    OP_FLR = 0x10,      // Floor
    OP_CMP = 0x11,      // Compare
    
    // Logic operations
    OP_AND = 0x20,      // Bitwise AND
    OP_OR  = 0x21,      // Bitwise OR
    OP_XOR = 0x22,      // Bitwise XOR
    OP_NOT = 0x23,      // Bitwise NOT
    
    // Memory operations
    OP_MOV = 0x30,      // Move
    OP_LOAD = 0x31,     // Load from memory
    OP_STORE = 0x32,    // Store to memory
    OP_TEX = 0x33,      // Texture sample
    
    // Control flow
    OP_IF = 0x40,       // Conditional branch
    OP_ELSE = 0x41,     // Else clause
    OP_ENDIF = 0x42,    // End if
    OP_LOOP = 0x43,     // Loop start
    OP_ENDLOOP = 0x44,  // Loop end
    OP_BREAK = 0x45,    // Break from loop
    
    // Special operations
    OP_NOP = 0x00,      // No operation
    OP_END = 0xFF       // End of program
};

UnifiedShaderCore::UnifiedShaderCore() {
    // Initialize 3 SIMD clusters
    m_clusters.resize(SIMD_CLUSTERS);
    for (uint32_t i = 0; i < SIMD_CLUSTERS; ++i) {
        m_clusters[i].clusterId = i;
        m_clusters[i].activeThreads = 0;
        m_clusters[i].isExecutingVertexShader = false;
        m_clusters[i].registerFile.resize(ALUS_PER_CLUSTER * 128); // 128 registers per ALU
        m_clusters[i].programCounter = 0;
    }
}

UnifiedShaderCore::~UnifiedShaderCore() {
    // Cleanup handled by destructors
}

bool UnifiedShaderCore::Initialize() {
    std::cout << "Initializing Unified Shader Core..." << std::endl;
    
    // Reset all clusters
    for (auto& cluster : m_clusters) {
        cluster.activeThreads = 0;
        cluster.isExecutingVertexShader = false;
        std::fill(cluster.registerFile.begin(), cluster.registerFile.end(), 0.0f);
        cluster.currentProgram.clear();
        cluster.programCounter = 0;
    }
    
    std::cout << "Unified Shader Core initialized with " << SIMD_CLUSTERS 
              << " SIMD clusters, " << ALUS_PER_CLUSTER << " ALUs each" << std::endl;
    
    return true;
}

void UnifiedShaderCore::Reset() {
    std::lock_guard<std::mutex> lock(m_clusterMutex);
    
    for (auto& cluster : m_clusters) {
        cluster.activeThreads = 0;
        cluster.isExecutingVertexShader = false;
        std::fill(cluster.registerFile.begin(), cluster.registerFile.end(), 0.0f);
        cluster.currentProgram.clear();
        cluster.programCounter = 0;
    }
}

void UnifiedShaderCore::ExecuteVertexShader(const std::vector<ShaderInstruction>& shader,
                                           const std::vector<Vertex>& vertices,
                                           std::vector<Vertex>& outputVertices) {
    if (shader.empty() || vertices.empty()) return;
    
    outputVertices.resize(vertices.size());
    
    // Find available cluster
    uint32_t clusterId = GetAvailableCluster();
    if (clusterId >= SIMD_CLUSTERS) {
        std::cerr << "No available shader cluster for vertex shader execution" << std::endl;
        return;
    }
    
    std::lock_guard<std::mutex> lock(m_clusterMutex);
    SIMDCluster& cluster = m_clusters[clusterId];
    
    // Setup cluster for vertex shader execution
    cluster.currentProgram = shader;
    cluster.isExecutingVertexShader = true;
    cluster.programCounter = 0;
    
    // Process vertices in batches of 16 (one per ALU)
    for (size_t vertexBatch = 0; vertexBatch < vertices.size(); vertexBatch += ALUS_PER_CLUSTER) {
        uint32_t batchSize = std::min(static_cast<uint32_t>(vertices.size() - vertexBatch), 
                                     ALUS_PER_CLUSTER);
        cluster.activeThreads = batchSize;
        
        // Load vertex data into registers
        for (uint32_t i = 0; i < batchSize; ++i) {
            const Vertex& vertex = vertices[vertexBatch + i];
            uint32_t regBase = i * 128; // 128 registers per ALU
            
            // Load position (v0)
            cluster.registerFile[regBase + 0] = vertex.position[0];
            cluster.registerFile[regBase + 1] = vertex.position[1];
            cluster.registerFile[regBase + 2] = vertex.position[2];
            cluster.registerFile[regBase + 3] = vertex.position[3];
            
            // Load texture coordinates (v1-v4)
            for (int j = 0; j < 4; ++j) {
                cluster.registerFile[regBase + 4 + j * 2] = vertex.texcoord[j][0];
                cluster.registerFile[regBase + 5 + j * 2] = vertex.texcoord[j][1];
            }
            
            // Load color (v12)
            cluster.registerFile[regBase + 12] = vertex.color[0];
            cluster.registerFile[regBase + 13] = vertex.color[1];
            cluster.registerFile[regBase + 14] = vertex.color[2];
            cluster.registerFile[regBase + 15] = vertex.color[3];
            
            // Load normal (v16)
            cluster.registerFile[regBase + 16] = vertex.normal[0];
            cluster.registerFile[regBase + 17] = vertex.normal[1];
            cluster.registerFile[regBase + 18] = vertex.normal[2];
        }
        
        // Execute shader program
        cluster.programCounter = 0;
        while (cluster.programCounter < shader.size()) {
            const ShaderInstruction& instruction = shader[cluster.programCounter];
            
            if (instruction.opcode == OP_END) break;
            
            ExecuteInstruction(cluster, instruction);
            cluster.programCounter++;
        }
        
        // Extract output vertices
        for (uint32_t i = 0; i < batchSize; ++i) {
            Vertex& outputVertex = outputVertices[vertexBatch + i];
            uint32_t regBase = i * 128;
            
            // Extract position (typically in o0)
            outputVertex.position[0] = cluster.registerFile[regBase + 64]; // o0.x
            outputVertex.position[1] = cluster.registerFile[regBase + 65]; // o0.y
            outputVertex.position[2] = cluster.registerFile[regBase + 66]; // o0.z
            outputVertex.position[3] = cluster.registerFile[regBase + 67]; // o0.w
            
            // Extract texture coordinates (o1-o4)
            for (int j = 0; j < 4; ++j) {
                outputVertex.texcoord[j][0] = cluster.registerFile[regBase + 68 + j * 2];
                outputVertex.texcoord[j][1] = cluster.registerFile[regBase + 69 + j * 2];
            }
            
            // Extract color (o12)
            outputVertex.color[0] = cluster.registerFile[regBase + 76];
            outputVertex.color[1] = cluster.registerFile[regBase + 77];
            outputVertex.color[2] = cluster.registerFile[regBase + 78];
            outputVertex.color[3] = cluster.registerFile[regBase + 79];
            
            // Copy normal
            outputVertex.normal[0] = vertices[vertexBatch + i].normal[0];
            outputVertex.normal[1] = vertices[vertexBatch + i].normal[1];
            outputVertex.normal[2] = vertices[vertexBatch + i].normal[2];
        }
    }
    
    cluster.activeThreads = 0;
    cluster.isExecutingVertexShader = false;
}

void UnifiedShaderCore::ExecutePixelShader(const std::vector<ShaderInstruction>& shader,
                                         const std::vector<Vertex>& fragments,
                                         std::vector<float>& pixelColors) {
    if (shader.empty() || fragments.empty()) return;
    
    pixelColors.resize(fragments.size() * 4); // RGBA per fragment
    
    // Find available cluster
    uint32_t clusterId = GetAvailableCluster();
    if (clusterId >= SIMD_CLUSTERS) {
        std::cerr << "No available shader cluster for pixel shader execution" << std::endl;
        return;
    }
    
    std::lock_guard<std::mutex> lock(m_clusterMutex);
    SIMDCluster& cluster = m_clusters[clusterId];
    
    // Setup cluster for pixel shader execution
    cluster.currentProgram = shader;
    cluster.isExecutingVertexShader = false;
    cluster.programCounter = 0;
    
    // Process fragments in batches of 16
    for (size_t fragBatch = 0; fragBatch < fragments.size(); fragBatch += ALUS_PER_CLUSTER) {
        uint32_t batchSize = std::min(static_cast<uint32_t>(fragments.size() - fragBatch), 
                                     static_cast<uint32_t>(ALUS_PER_CLUSTER));
        cluster.activeThreads = batchSize;
        
        // Load fragment data into registers
        for (uint32_t i = 0; i < batchSize; ++i) {
            const Vertex& fragment = fragments[fragBatch + i];
            uint32_t regBase = i * 128;
            
            // Load interpolated attributes
            cluster.registerFile[regBase + 0] = fragment.texcoord[0][0]; // v0.x (tex coord)
            cluster.registerFile[regBase + 1] = fragment.texcoord[0][1]; // v0.y
            cluster.registerFile[regBase + 2] = fragment.color[0];       // v1.x (color)
            cluster.registerFile[regBase + 3] = fragment.color[1];       // v1.y
            cluster.registerFile[regBase + 4] = fragment.color[2];       // v1.z
            cluster.registerFile[regBase + 5] = fragment.color[3];       // v1.w
        }
        
        // Execute shader program
        cluster.programCounter = 0;
        while (cluster.programCounter < shader.size()) {
            const ShaderInstruction& instruction = shader[cluster.programCounter];
            
            if (instruction.opcode == OP_END) break;
            
            ExecuteInstruction(cluster, instruction);
            cluster.programCounter++;
        }
        
        // Extract output colors
        for (uint32_t i = 0; i < batchSize; ++i) {
            uint32_t regBase = i * 128;
            uint32_t colorBase = (fragBatch + i) * 4;
            
            // Extract final color (typically in c0)
            pixelColors[colorBase + 0] = cluster.registerFile[regBase + 96]; // c0.r
            pixelColors[colorBase + 1] = cluster.registerFile[regBase + 97]; // c0.g
            pixelColors[colorBase + 2] = cluster.registerFile[regBase + 98]; // c0.b
            pixelColors[colorBase + 3] = cluster.registerFile[regBase + 99]; // c0.a
            
            // Clamp values to [0, 1] range
            for (int j = 0; j < 4; ++j) {
                pixelColors[colorBase + j] = std::clamp(pixelColors[colorBase + j], 0.0f, 1.0f);
            }
        }
    }
    
    cluster.activeThreads = 0;
}

void UnifiedShaderCore::ExecuteComputeShader(const std::vector<ShaderInstruction>& shader,
                                            void* inputData, uint32_t inputSize,
                                            void* outputData, uint32_t outputSize) {
    if (shader.empty()) return;
    
    // MEMEXPORT functionality - allows shaders to write to arbitrary memory
    uint32_t clusterId = GetAvailableCluster();
    if (clusterId >= SIMD_CLUSTERS) {
        std::cerr << "No available shader cluster for compute shader execution" << std::endl;
        return;
    }
    
    std::lock_guard<std::mutex> lock(m_clusterMutex);
    SIMDCluster& cluster = m_clusters[clusterId];
    
    cluster.currentProgram = shader;
    cluster.activeThreads = ALUS_PER_CLUSTER; // Use all ALUs for compute
    cluster.programCounter = 0;
    
    // Load input data into registers (simplified)
    if (inputData && inputSize > 0) {
        float* floatData = static_cast<float*>(inputData);
        uint32_t floatCount = inputSize / sizeof(float);
        
        for (uint32_t i = 0; i < std::min(floatCount, static_cast<uint32_t>(cluster.registerFile.size())); ++i) {
            cluster.registerFile[i] = floatData[i];
        }
    }
    
    // Execute shader program
    while (cluster.programCounter < shader.size()) {
        const ShaderInstruction& instruction = shader[cluster.programCounter];
        
        if (instruction.opcode == OP_END) break;
        
        ExecuteInstruction(cluster, instruction);
        cluster.programCounter++;
    }
    
    // Export results to output buffer (MEMEXPORT)
    if (outputData && outputSize > 0) {
        float* floatOutput = static_cast<float*>(outputData);
        uint32_t floatCount = outputSize / sizeof(float);
        
        for (uint32_t i = 0; i < std::min(floatCount, static_cast<uint32_t>(cluster.registerFile.size())); ++i) {
            floatOutput[i] = cluster.registerFile[i];
        }
    }
    
    cluster.activeThreads = 0;
}

void UnifiedShaderCore::ScheduleWork(uint32_t clusterId, ShaderType type, uint32_t threadCount) {
    if (clusterId >= SIMD_CLUSTERS) return;
    
    std::lock_guard<std::mutex> lock(m_clusterMutex);
    SIMDCluster& cluster = m_clusters[clusterId];
    
    cluster.activeThreads = std::min(threadCount, static_cast<uint32_t>(ALUS_PER_CLUSTER));
    cluster.isExecutingVertexShader = (type == ShaderType::VERTEX_SHADER);
}

bool UnifiedShaderCore::IsClusterIdle(uint32_t clusterId) const {
    if (clusterId >= SIMD_CLUSTERS) return true;
    
    std::lock_guard<std::mutex> lock(const_cast<std::mutex&>(m_clusterMutex));
    return m_clusters[clusterId].activeThreads == 0;
}

uint32_t UnifiedShaderCore::GetAvailableCluster() const {
    std::lock_guard<std::mutex> lock(const_cast<std::mutex&>(m_clusterMutex));
    
    for (uint32_t i = 0; i < SIMD_CLUSTERS; ++i) {
        if (m_clusters[i].activeThreads == 0) {
            return i;
        }
    }
    
    return SIMD_CLUSTERS; // No available cluster
}

// Private methods

void UnifiedShaderCore::ExecuteInstruction(SIMDCluster& cluster, const ShaderInstruction& instruction) {
    // Execute instruction on all active ALUs in the cluster
    for (uint32_t alu = 0; alu < cluster.activeThreads; ++alu) {
        uint32_t regBase = alu * 128;
        
        // Get source operands
        float src1 = cluster.registerFile[regBase + (instruction.src1 & 0x7F)];
        float src2 = cluster.registerFile[regBase + (instruction.src2 & 0x7F)];
        float src3 = cluster.registerFile[regBase + (instruction.src3 & 0x7F)];
        
        // Execute ALU operation
        float result = ExecuteALUOperation(instruction.opcode, src1, src2, src3);
        
        // Store result
        uint32_t destReg = instruction.dest & 0x7F;
        cluster.registerFile[regBase + destReg] = result;
    }
}

float UnifiedShaderCore::ExecuteALUOperation(uint32_t opcode, float src1, float src2, float src3) {
    switch (opcode) {
        case OP_ADD:
            return src1 + src2;
            
        case OP_MUL:
            return src1 * src2;
            
        case OP_MAD:
            return src1 * src2 + src3;
            
        case OP_DP3:
            // 3-component dot product (simplified - would need vector inputs)
            return src1 * src2;
            
        case OP_DP4:
            // 4-component dot product (simplified)
            return src1 * src2;
            
        case OP_RSQ:
            return (src1 > 0.0f) ? 1.0f / std::sqrt(src1) : 0.0f;
            
        case OP_RCP:
            return (src1 != 0.0f) ? 1.0f / src1 : 0.0f;
            
        case OP_LOG:
            return (src1 > 0.0f) ? std::log2(src1) : -INFINITY;
            
        case OP_EXP:
            return std::pow(2.0f, src1);
            
        case OP_POW:
            return std::pow(src1, src2);
            
        case OP_SIN:
            return std::sin(src1);
            
        case OP_COS:
            return std::cos(src1);
            
        case OP_MIN:
            return std::min(src1, src2);
            
        case OP_MAX:
            return std::max(src1, src2);
            
        case OP_FRC:
            return src1 - std::floor(src1);
            
        case OP_FLR:
            return std::floor(src1);
            
        case OP_CMP:
            return (src1 >= 0.0f) ? src2 : src3;
            
        case OP_MOV:
            return src1;
            
        case OP_AND:
            return static_cast<float>(static_cast<uint32_t>(src1) & static_cast<uint32_t>(src2));
            
        case OP_OR:
            return static_cast<float>(static_cast<uint32_t>(src1) | static_cast<uint32_t>(src2));
            
        case OP_XOR:
            return static_cast<float>(static_cast<uint32_t>(src1) ^ static_cast<uint32_t>(src2));
            
        case OP_NOT:
            return static_cast<float>(~static_cast<uint32_t>(src1));
            
        case OP_NOP:
        default:
            return src1; // No operation or unknown opcode
    }
}

} // namespace xenos 