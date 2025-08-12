# Xbox 360 Xenon CPU Emulator Makefile
# Comprehensive PowerPC-based CPU emulation with SMT support

CXX = g++
CXXFLAGS = -std=c++17 -Wall -Wextra -O2 -g -pthread
INCLUDES = -I.
LIBS = -pthread -lm

# Source files
SOURCES = \
    xenon_cpu.cpp \
    powerpc_instructions.cpp \
    xenon_test.cpp

INSTRUCTION_TEST_SOURCES = \
    xenon_cpu.cpp \
    powerpc_instructions.cpp \
    instruction_test.cpp

# Object files
OBJECTS = $(SOURCES:.cpp=.o)
INSTRUCTION_TEST_OBJECTS = $(INSTRUCTION_TEST_SOURCES:.cpp=.o)

# Target executables
TARGET = xenon_cpu_emulator
INSTRUCTION_TEST_TARGET = instruction_test

# Build targets
.PHONY: all clean test install debug release

all: $(TARGET)

$(TARGET): $(OBJECTS)
	@echo "Linking Xenon CPU Emulator..."
	$(CXX) $(CXXFLAGS) $(OBJECTS) $(LIBS) -o $(TARGET)
	@echo "✓ Build complete: $(TARGET)"

$(INSTRUCTION_TEST_TARGET): xenon_cpu.o powerpc_instructions.o instruction_test.o
	@echo "Linking Instruction Test..."
	$(CXX) $(CXXFLAGS) xenon_cpu.o powerpc_instructions.o instruction_test.o $(LIBS) -o $(INSTRUCTION_TEST_TARGET)
	@echo "✓ Build complete: $(INSTRUCTION_TEST_TARGET)"

%.o: %.cpp
	@echo "Compiling $<..."
	$(CXX) $(CXXFLAGS) $(INCLUDES) -c $< -o $@

# Debug build with additional debugging information
debug: CXXFLAGS += -DDEBUG -g3 -O0 -fsanitize=address -fsanitize=undefined
debug: $(TARGET)
	@echo "✓ Debug build complete with sanitizers enabled"

# Release build with optimizations
release: CXXFLAGS += -DNDEBUG -O3 -march=native -flto
release: $(TARGET)
	@echo "✓ Release build complete with optimizations"

# Test target
test: $(TARGET)
	@echo "Running Xenon CPU tests..."
	./$(TARGET)
	@echo "✓ Tests completed"

# Instruction test target
test-instructions: $(INSTRUCTION_TEST_TARGET)
	@echo "Running PowerPC instruction tests..."
	./$(INSTRUCTION_TEST_TARGET)
	@echo "✓ Instruction tests completed"

# Debug instruction target
debug-instruction: xenon_cpu.o powerpc_instructions.o debug_instruction.o
	@echo "Linking Debug Instruction..."
	$(CXX) $(CXXFLAGS) xenon_cpu.o powerpc_instructions.o debug_instruction.o $(LIBS) -o debug_instruction
	@echo "Running instruction debug..."
	./debug_instruction

# Clean build artifacts
clean:
	@echo "Cleaning build artifacts..."
	rm -f $(OBJECTS) $(TARGET)
	@echo "✓ Clean complete"

# Install (placeholder for system installation)
install: $(TARGET)
	@echo "Installing Xenon CPU Emulator..."
	@echo "Note: Installation not implemented yet"

# Performance profiling build
profile: CXXFLAGS += -pg -O2
profile: $(TARGET)
	@echo "✓ Profile build complete (use gprof for analysis)"

# Static analysis
static-analysis:
	@echo "Running static analysis..."
	cppcheck --enable=all --std=c++17 $(SOURCES)
	@echo "✓ Static analysis complete"

# Memory check
memcheck: debug
	@echo "Running memory check with Valgrind..."
	valgrind --leak-check=full --show-leak-kinds=all ./$(TARGET)

# Code formatting
format:
	@echo "Formatting code..."
	clang-format -i $(SOURCES) xenon_cpu.h
	@echo "✓ Code formatted"

# Documentation generation (requires Doxygen)
docs:
	@echo "Generating documentation..."
	doxygen Doxyfile 2>/dev/null || echo "Doxygen not configured"

# Show build information
info:
	@echo "======================================================"
	@echo "      Xbox 360 Xenon CPU Emulator Build Info"
	@echo "======================================================"
	@echo "Compiler: $(CXX)"
	@echo "Flags: $(CXXFLAGS)"
	@echo "Sources: $(SOURCES)"
	@echo "Target: $(TARGET)"
	@echo "======================================================"

# Help target
help:
	@echo "Xbox 360 Xenon CPU Emulator Makefile"
	@echo ""
	@echo "Available targets:"
	@echo "  all         - Build the emulator (default)"
	@echo "  debug       - Build with debug info and sanitizers"
	@echo "  release     - Build optimized release version"
	@echo "  test        - Build and run tests"
	@echo "  clean       - Remove build artifacts"
	@echo "  install     - Install the emulator (placeholder)"
	@echo "  profile     - Build with profiling support"
	@echo "  static-analysis - Run static code analysis"
	@echo "  memcheck    - Run memory leak detection"
	@echo "  format      - Format source code"
	@echo "  docs        - Generate documentation"
	@echo "  info        - Show build information"
	@echo "  help        - Show this help message"
	@echo ""
	@echo "Examples:"
	@echo "  make              # Build normally"
	@echo "  make debug        # Debug build"
	@echo "  make test         # Build and test"
	@echo "  make clean all    # Clean rebuild"

# Dependency tracking (for automatic rebuilds)
-include $(OBJECTS:.o=.d)

%.d: %.cpp
	@$(CXX) $(CXXFLAGS) $(INCLUDES) -MM -MT $(@:.d=.o) $< > $@ 