# Aurora Emulator GUI 🎮

A modern Python GUI for the Xbox 360 Aurora emulator with drag & drop XEX file support.

## Features ✨

- **Modern Interface**: Clean, intuitive GUI built with tkinter
- **ISO Support**: Load and extract Xbox 360 ISO files (.iso, .dvd)
- **XEX Discovery**: Automatically find XEX files within ISO images
- **File Browser**: Easy file selection via Browse buttons
- **File Validation**: Automatic XEX and ISO file type and size checking
- **Real-time Logging**: See emulator output in real-time
- **Settings Management**: Configure resolution, CPU mode, and debug options
- **Process Control**: Start, stop, and reset the emulator
- **Status Monitoring**: Real-time status updates and progress tracking

## Requirements 📋

- Python 3.7 or higher
- Rust and Cargo (for the emulator)
- Windows 10/11 (tested on Windows)

## Installation 🚀

1. **Ensure you're in the aurora_emulator directory**
   ```bash
   cd aurora_emulator
   ```

2. **Install Python dependencies** (optional)
   ```bash
   pip install -r requirements.txt
   ```

3. **Build the emulator** (if not already built)
   ```bash
   cargo build --features xenon-cpu
   ```

## Usage 🎯

### Starting the GUI
```bash
python aurora_gui.py
```

### Loading Files
1. **ISO Files**: Click "Browse ISO" to select an Xbox 360 ISO file
2. **XEX Files**: Click "Browse XEX" to select a standalone XEX file
3. **From ISO**: After loading an ISO, select XEX files from the list
4. **Clear**: Use "Clear" buttons to remove loaded files

### Running the Emulator
1. **Load a XEX file** (optional - will run Aurora dashboard if none loaded)
2. **Configure settings** (resolution, CPU mode, debug)
3. **Click "Start Emulator"**
4. **Monitor output** in the log panel
5. **Stop** when finished

### Settings ⚙️

- **Resolution**: Choose from 800x600, 1280x720, or 1920x1080
- **CPU Mode**: Interpreter (default) or JIT (if available)
- **Debug Mode**: Enable additional logging and debugging

## Controls 🎮

| Button | Action |
|--------|--------|
| **Browse ISO** | Select Xbox 360 ISO file via file dialog |
| **Browse XEX** | Select standalone XEX file via file dialog |
| **Clear ISO** | Remove loaded ISO file |
| **Clear XEX** | Remove loaded XEX file |
| **Select XEX** | Choose XEX file from loaded ISO |
| **Start Emulator** | Launch the emulator |
| **Stop Emulator** | Terminate running emulator |
| **Reset** | Clear logs and reset state |
| **Clear Log** | Clear the output log |

## File Support 📁

- **ISO Files**: Xbox 360 disc images (.iso, .dvd)
- **XEX Files**: Xbox 360 executable files (.xex)
- **Auto-Extraction**: Automatically extract ISO contents
- **XEX Discovery**: Find and list XEX files within ISOs
- **Validation**: Automatic file type and size checking
- **Error Handling**: User-friendly error messages

## Troubleshooting 🔧

### Common Issues

1. **"Please run this script from the aurora_emulator directory"**
   - Make sure you're in the correct directory with Cargo.toml

2. **Emulator won't start**
   - Check that `cargo build` completed successfully
   - Verify the XEX file is valid

3. **File selection issues**
   - Ensure the XEX file is valid and accessible
   - Check file permissions

4. **GUI looks basic**
   - This is normal - tkinter provides a clean, functional interface
   - The focus is on functionality, not fancy graphics

### Getting Help

- Check the emulator output in the log panel
- Ensure all dependencies are installed
- Verify the XEX file is valid and accessible

## Advanced Usage 🚀

### Working with ISO Files
1. **Load ISO**: Use "Browse ISO" to select an Xbox 360 ISO file
2. **Extract**: The GUI automatically extracts ISO contents
3. **Browse XEX**: View XEX files found within the ISO
4. **Select XEX**: Choose which XEX file to run
5. **Run**: Start the emulator with the selected XEX

### Running Without XEX
- Start the emulator without loading a file
- Will run the Aurora dashboard in HLE mode

### Custom Commands
The GUI automatically builds the correct cargo command:
```bash
cargo run -- run-xex your_game.xex --resolution=1920x1080 --debug
```

### Log Analysis
- All emulator output is captured and displayed
- Use the log to debug issues or monitor performance
- Logs are timestamped for easy tracking

## Development 🛠️

The GUI is built with:
- **tkinter**: Core GUI framework
- **threading**: Non-blocking emulator monitoring
- **subprocess**: Emulator process management
- **JSON**: Settings persistence

### Extending the GUI
- Add new settings in the `create_widgets` method
- Implement new commands in `build_emulator_command`
- Add new log filters or display options

## Testing 🧪

### Test Files
The project includes test files for development and testing:

- **`test.xex`**: A valid test XEX file (4.1 KB)
- **`test_iso.zip`**: A test ISO structure with embedded XEX files
- **`test_iso_structure/`**: Extracted test ISO directory

### Creating Test Files
```bash
# Create a test XEX file
python create_test_xex.py

# Create a test ISO structure
python create_test_iso.py
```

### Testing the GUI
1. Run `python aurora_gui.py`
2. Test XEX loading: Use "Browse XEX" to select `test.xex`
3. Test ISO loading: Use "Browse ISO" to select `test_iso.zip`
4. Check the log output for status messages
5. Verify XEX validation works correctly

## License 📄

Same as the Aurora emulator project (MIT OR Apache-2.0)

---

**Happy Gaming! 🎮✨** 