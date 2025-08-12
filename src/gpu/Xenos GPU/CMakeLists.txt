cmake_minimum_required(VERSION 3.16)

project(XenosGPU 
    VERSION 1.0
    DESCRIPTION "Xbox 360 Xenos GPU Recreation"
    LANGUAGES CXX)

# Set C++ standard
set(CMAKE_CXX_STANDARD 17)
set(CMAKE_CXX_STANDARD_REQUIRED ON)
set(CMAKE_CXX_EXTENSIONS OFF)

# Compiler-specific options
if(MSVC)
    add_compile_options(/W4)
else()
    add_compile_options(-Wall -Wextra -Wpedantic)
endif()

# Build configuration
if(NOT CMAKE_BUILD_TYPE)
    set(CMAKE_BUILD_TYPE Release)
endif()

# Source files
set(XENOS_SOURCES
    xenos_gpu.cpp
    unified_shader_core.cpp
    edram_module.cpp
    texture_memory_unit.cpp
    render_output_pipeline.cpp
)

set(XENOS_HEADERS
    xenos_gpu.h
)

# Create the Xenos GPU library
add_library(XenosGPULib STATIC ${XENOS_SOURCES} ${XENOS_HEADERS})

# Set target properties
target_include_directories(XenosGPULib PUBLIC .)

# Find required packages
find_package(Threads REQUIRED)

# Link libraries
target_link_libraries(XenosGPULib PRIVATE Threads::Threads)

# Create the demo executable
add_executable(XenosDemo xenos_demo.cpp)

# Create the test executable
add_executable(XenosTest xenos_test.cpp)

# Create the debug test executable
add_executable(XenosDebugTest debug_test.cpp)

# Create the memory test executable
add_executable(XenosMemoryTest memory_test.cpp)

# Link the executables with the library
target_link_libraries(XenosDemo PRIVATE XenosGPULib)
target_link_libraries(XenosTest PRIVATE XenosGPULib)
target_link_libraries(XenosDebugTest PRIVATE XenosGPULib)
target_link_libraries(XenosMemoryTest PRIVATE XenosGPULib)

# Set output directories
set_target_properties(XenosGPULib XenosDemo XenosTest XenosDebugTest XenosMemoryTest PROPERTIES
    RUNTIME_OUTPUT_DIRECTORY ${CMAKE_BINARY_DIR}/bin
    LIBRARY_OUTPUT_DIRECTORY ${CMAKE_BINARY_DIR}/lib
    ARCHIVE_OUTPUT_DIRECTORY ${CMAKE_BINARY_DIR}/lib
)

# Installation
install(TARGETS XenosGPULib XenosDemo XenosTest
    RUNTIME DESTINATION bin
    LIBRARY DESTINATION lib
    ARCHIVE DESTINATION lib
    PUBLIC_HEADER DESTINATION include
)

install(FILES ${XENOS_HEADERS} DESTINATION include)

# Print build information
message(STATUS "Xenos GPU Build Configuration:")
message(STATUS "  Build Type: ${CMAKE_BUILD_TYPE}")
message(STATUS "  C++ Standard: ${CMAKE_CXX_STANDARD}")
message(STATUS "  Compiler: ${CMAKE_CXX_COMPILER_ID}")
message(STATUS "  Architecture: ${CMAKE_SYSTEM_PROCESSOR}")

# Add custom targets for running applications
add_custom_target(run_demo
    COMMAND XenosDemo
    DEPENDS XenosDemo
    WORKING_DIRECTORY ${CMAKE_BINARY_DIR}/bin
    COMMENT "Running Xenos GPU Demo"
)

add_custom_target(run_tests
    COMMAND XenosTest
    DEPENDS XenosTest
    WORKING_DIRECTORY ${CMAKE_BINARY_DIR}/bin
    COMMENT "Running Xenos GPU Tests"
) 