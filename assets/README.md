# Aurora XEX Assets

This folder is where you place Aurora XEX files for testing with the emulator.

## Supported Files

- `Aurora.xex` - The main Aurora dashboard executable
- `dash.xex` - Alternative name for Aurora dashboard 
- `default.xex` - Another common Aurora name

## How to Get Aurora XEX

Aurora is a homebrew dashboard for modded Xbox 360 consoles. You can download it from:

- **Official Aurora Website**: [Phoenix Rising Team](https://phoenix-network.net/)
- **GitHub**: [AuroraRepo](https://github.com/AuroraRepo/AuroraRepo) (for development versions)

## Testing Your XEX

Once you place an Aurora XEX file in this folder, you can test it with:

```bash
# Auto-detect Aurora XEX file
cargo run -- test-aurora

# Specify a specific XEX file
cargo run -- test-aurora --xex path/to/your/Aurora.xex
```

## What the Test Does

The Aurora test will:

1. ✅ **Load** the XEX file and parse its headers
2. ✅ **Map** it to Xbox 360 virtual memory
3. ✅ **Execute** PowerPC instructions with our CPU interpreter  
4. ✅ **Handle** system calls with our kernel module
5. 📊 **Report** how many instructions ran before stopping

This is the **ultimate validation** that our emulator can run real Xbox 360 code!

## Expected Results

- **🎉 100+ instructions**: Excellent! Aurora is booting properly
- **⚠️ 10-100 instructions**: Good progress, may need more syscalls implemented
- **❌ <10 instructions**: Basic CPU/memory issue, needs debugging

## Legal Note

Make sure you own the Xbox 360 console and have the legal right to use Aurora on your system. This emulator is for educational and preservation purposes. 