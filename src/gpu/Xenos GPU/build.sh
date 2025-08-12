#!/bin/bash

# Xenos GPU Build Script
# Usage: ./build.sh [clean|debug|release|run]

set -e

PROJECT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
BUILD_DIR="$PROJECT_DIR/build"

# Colors for output
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
BLUE='\033[0;34m'
NC='\033[0m' # No Color

print_status() {
    echo -e "${BLUE}[INFO]${NC} $1"
}

print_success() {
    echo -e "${GREEN}[SUCCESS]${NC} $1"
}

print_warning() {
    echo -e "${YELLOW}[WARNING]${NC} $1"
}

print_error() {
    echo -e "${RED}[ERROR]${NC} $1"
}

# Function to clean build directory
clean_build() {
    print_status "Cleaning build directory..."
    if [ -d "$BUILD_DIR" ]; then
        rm -rf "$BUILD_DIR"
        print_success "Build directory cleaned"
    else
        print_warning "Build directory doesn't exist"
    fi
}

# Function to configure CMake
configure_cmake() {
    local build_type=$1
    
    print_status "Configuring CMake with build type: $build_type"
    
    mkdir -p "$BUILD_DIR"
    cd "$BUILD_DIR"
    
    cmake .. -DCMAKE_BUILD_TYPE="$build_type"
    
    if [ $? -eq 0 ]; then
        print_success "CMake configuration completed"
    else
        print_error "CMake configuration failed"
        exit 1
    fi
}

# Function to build the project
build_project() {
    print_status "Building Xenos GPU project..."
    
    cd "$BUILD_DIR"
    
    # Detect number of CPU cores
    if command -v nproc &> /dev/null; then
        JOBS=$(nproc)
    elif command -v sysctl &> /dev/null; then
        JOBS=$(sysctl -n hw.ncpu)
    else
        JOBS=4
    fi
    
    make -j"$JOBS"
    
    if [ $? -eq 0 ]; then
        print_success "Build completed successfully"
    else
        print_error "Build failed"
        exit 1
    fi
}

# Function to run the demo
run_demo() {
    print_status "Running Xenos GPU demo..."
    
    if [ -f "$BUILD_DIR/bin/XenosDemo" ]; then
        cd "$BUILD_DIR/bin"
        ./XenosDemo
    else
        print_error "Demo executable not found. Please build the project first."
        exit 1
    fi
}

# Main script logic
case "${1:-release}" in
    clean)
        clean_build
        ;;
    debug)
        configure_cmake "Debug"
        build_project
        print_success "Debug build completed. Executable: $BUILD_DIR/bin/XenosDemo"
        ;;
    release)
        configure_cmake "Release"
        build_project
        print_success "Release build completed. Executable: $BUILD_DIR/bin/XenosDemo"
        ;;
    run)
        if [ ! -d "$BUILD_DIR" ]; then
            print_warning "Build directory not found. Building in release mode first..."
            configure_cmake "Release"
            build_project
        fi
        run_demo
        ;;
    *)
        echo "Usage: $0 [clean|debug|release|run]"
        echo ""
        echo "Commands:"
        echo "  clean   - Remove build directory"
        echo "  debug   - Configure and build in debug mode"
        echo "  release - Configure and build in release mode (default)"
        echo "  run     - Build (if needed) and run the demo"
        echo ""
        exit 1
        ;;
esac

cd "$PROJECT_DIR" 