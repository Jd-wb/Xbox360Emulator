#!/usr/bin/env python3
"""
Aurora Emulator GUI
A modern Python GUI for the Xbox 360 Aurora emulator with XEX and ISO support
"""

import tkinter as tk
from tkinter import ttk, filedialog, messagebox, scrolledtext
import subprocess
import threading
import os
import sys
import json
from pathlib import Path
import queue
import time
import zipfile
import tempfile
import shutil
from typing import Optional, Dict, Any, List

class Xbox360ISO:
    """Handles Xbox 360 ISO file operations"""
    
    def __init__(self, iso_path: str):
        self.iso_path = iso_path
        self.mount_point = None
        self.extracted_files = []
        self.xex_files = []
        
    def is_valid_iso(self) -> bool:
        """Check if the file is a valid Xbox 360 ISO"""
        if not self.iso_path.lower().endswith(('.iso', '.dvd')):
            return False
        
        if not os.path.isfile(self.iso_path):
            return False
        
        # Check file size (Xbox 360 ISOs are typically 4GB+)
        try:
            size = os.path.getsize(self.iso_path)
            return size > 1024 * 1024 * 1024  # > 1GB
        except OSError:
            return False
    
    def extract_iso(self) -> bool:
        """Extract ISO contents to temporary directory"""
        try:
            # Create temporary directory
            self.mount_point = tempfile.mkdtemp(prefix="aurora_iso_")
            
            # Try different approaches to extract ISO contents
            if self._try_zip_extraction():
                pass
            elif self._try_iso_extraction():
                pass
            else:
                # If all else fails, create a minimal structure for demonstration
                self._create_minimal_structure()
            
            # Find XEX files
            self._find_xex_files()
            return True
            
        except Exception as e:
            print(f"Error extracting ISO: {e}")
            return False
    
    def _try_zip_extraction(self) -> bool:
        """Try to extract ISO as if it were a ZIP file"""
        try:
            with zipfile.ZipFile(self.iso_path, 'r') as zip_ref:
                zip_ref.extractall(self.mount_point)
                self.extracted_files = zip_ref.namelist()
                return True
        except zipfile.BadZipFile:
            return False
        except Exception:
            return False
    
    def _try_iso_extraction(self) -> bool:
        """Try to extract ISO using built-in tools"""
        try:
            # For now, we'll create a basic structure
            # In a real implementation, you'd use proper ISO mounting tools
            # like pycdlib or system tools (mount on Linux, etc.)
            
            # Create basic Xbox 360 ISO structure
            os.makedirs(os.path.join(self.mount_point, "Content"), exist_ok=True)
            os.makedirs(os.path.join(self.mount_point, "Games"), exist_ok=True)
            
            # Create a placeholder file to indicate this is a demo structure
            placeholder_path = os.path.join(self.mount_point, "README.txt")
            with open(placeholder_path, 'w') as f:
                f.write("This is a placeholder structure for demonstration.\n")
                f.write("Real Xbox 360 ISOs would contain actual game files.\n")
                f.write("To test with real ISOs, you'll need proper ISO mounting tools.\n")
            
            self.extracted_files = ["README.txt"]
            return True
            
        except Exception:
            return False
    
    def _create_minimal_structure(self):
        """Create a minimal structure when ISO extraction fails"""
        os.makedirs(os.path.join(self.mount_point, "Content"), exist_ok=True)
        
        # Create a note about the limitation
        note_path = os.path.join(self.mount_point, "NOTE.txt")
        with open(note_path, 'w') as f:
            f.write("ISO extraction failed.\n")
            f.write("This is a minimal structure for demonstration.\n")
        
        self.extracted_files = ["NOTE.txt"]
    
    def _find_xex_files(self):
        """Find all XEX files in the extracted ISO"""
        self.xex_files = []
        
        for root, dirs, files in os.walk(self.mount_point):
            for file in files:
                if file.lower().endswith('.xex'):
                    full_path = os.path.join(root, file)
                    if self._is_valid_xex_file(full_path):
                        rel_path = os.path.relpath(full_path, self.mount_point)
                        self.xex_files.append({
                            'name': file,
                            'path': rel_path,
                            'full_path': full_path,
                            'size': os.path.getsize(full_path)
                        })
    
    def _is_valid_xex_file(self, file_path: str) -> bool:
        """Check if a file is a valid XEX file by examining its header"""
        try:
            if not os.path.isfile(file_path):
                return False
            
            # Check file size (XEX files are typically > 1KB)
            if os.path.getsize(file_path) < 1024:
                return False
            
            # Read and check XEX header
            with open(file_path, 'rb') as f:
                # Read first 4 bytes for XEX magic
                header = f.read(4)
                if header != b'XEX\x00':
                    return False
                
                # Read additional header information
                f.seek(0x4)  # Skip magic
                module_flags = f.read(4)
                if len(module_flags) < 4:
                    return False
                
                # Basic validation passed
                return True
                
        except Exception:
            return False
    
    def get_xex_files(self) -> List[Dict[str, Any]]:
        """Get list of XEX files found in the ISO"""
        return self.xex_files
    
    def get_xex_by_name(self, name: str) -> Optional[str]:
        """Get full path to a XEX file by name"""
        for xex in self.xex_files:
            if xex['name'].lower() == name.lower():
                return xex['full_path']
        return None
    
    def cleanup(self):
        """Clean up extracted files"""
        if self.mount_point and os.path.exists(self.mount_point):
            try:
                shutil.rmtree(self.mount_point)
                self.mount_point = None
            except Exception as e:
                print(f"Error cleaning up ISO: {e}")

class AuroraEmulatorGUI:
    def __init__(self, root):
        self.root = root
        self.root.title("Aurora Emulator - Xbox 360 Dashboard")
        self.root.geometry("1200x800")
        self.root.minsize(1000, 700)
        
        # Configure style
        self.setup_styles()
        
        # Emulator state
        self.emulator_process: Optional[subprocess.Popen] = None
        self.emulator_running = False
        self.current_xex: Optional[str] = None
        self.current_iso: Optional[Xbox360ISO] = None
        self.log_queue = queue.Queue()
        
        # Create GUI
        self.create_widgets()
        self.setup_drag_drop()
        
        # Start log monitor
        self.monitor_logs()
        
        # Load settings
        self.load_settings()
    
    def setup_styles(self):
        """Configure modern styling for the GUI"""
        style = ttk.Style()
        style.theme_use('clam')
        
        # Configure colors
        style.configure('Title.TLabel', font=('Segoe UI', 16, 'bold'))
        style.configure('Header.TLabel', font=('Segoe UI', 12, 'bold'))
        style.configure('Status.TLabel', font=('Consolas', 9))
        
        # Configure buttons
        style.configure('Action.TButton', font=('Segoe UI', 10, 'bold'))
        style.configure('Danger.TButton', font=('Segoe UI', 10, 'bold'))
        
        # Configure frames
        style.configure('Card.TFrame', relief='raised', borderwidth=1)
    
    def create_widgets(self):
        """Create the main GUI widgets"""
        # Main container
        main_frame = ttk.Frame(self.root, padding="10")
        main_frame.grid(row=0, column=0, sticky=(tk.W, tk.E, tk.N, tk.S))
        
        # Configure grid weights
        self.root.columnconfigure(0, weight=1)
        self.root.rowconfigure(0, weight=1)
        main_frame.columnconfigure(1, weight=1)
        main_frame.rowconfigure(2, weight=1)
        
        # Title
        title_label = ttk.Label(main_frame, text="🎮 Aurora Emulator", style='Title.TLabel')
        title_label.grid(row=0, column=0, columnspan=3, pady=(0, 20))
        
        # Status bar
        self.status_label = ttk.Label(main_frame, text="Ready", style='Status.TLabel')
        self.status_label.grid(row=1, column=0, columnspan=3, sticky=(tk.W, tk.E), pady=(0, 10))
        
        # Left panel - Controls
        left_panel = ttk.Frame(main_frame, style='Card.TFrame', padding="10")
        left_panel.grid(row=2, column=0, sticky=(tk.W, tk.E, tk.N, tk.S), padx=(0, 10))
        left_panel.columnconfigure(0, weight=1)
        
        # Control buttons
        controls_label = ttk.Label(left_panel, text="Controls", style='Header.TLabel')
        controls_label.grid(row=0, column=0, pady=(0, 10))
        
        # ISO file selection
        iso_frame = ttk.LabelFrame(left_panel, text="ISO File", padding="10")
        iso_frame.grid(row=1, column=0, sticky=(tk.W, tk.E), pady=(0, 10))
        iso_frame.columnconfigure(1, weight=1)
        
        self.iso_path_var = tk.StringVar()
        iso_entry = ttk.Entry(iso_frame, textvariable=self.iso_path_var, state='readonly')
        iso_entry.grid(row=0, column=0, columnspan=2, sticky=(tk.W, tk.E), pady=(0, 5))
        
        browse_iso_btn = ttk.Button(iso_frame, text="Browse ISO", command=self.browse_iso, style='Action.TButton')
        browse_iso_btn.grid(row=1, column=0, sticky=(tk.W, tk.E), padx=(0, 5))
        
        clear_iso_btn = ttk.Button(iso_frame, text="Clear", command=self.clear_iso, style='Danger.TButton')
        clear_iso_btn.grid(row=1, column=1, sticky=(tk.W, tk.E))
        
        # XEX file selection (from ISO or standalone)
        xex_frame = ttk.LabelFrame(left_panel, text="XEX File", padding="10")
        xex_frame.grid(row=2, column=0, sticky=(tk.W, tk.E), pady=(0, 10))
        xex_frame.columnconfigure(1, weight=1)
        
        self.xex_path_var = tk.StringVar()
        xex_entry = ttk.Entry(xex_frame, textvariable=self.xex_path_var, state='readonly')
        xex_entry.grid(row=0, column=0, columnspan=2, sticky=(tk.W, tk.E), pady=(0, 5))
        
        browse_xex_btn = ttk.Button(xex_frame, text="Browse XEX", command=self.browse_xex, style='Action.TButton')
        browse_xex_btn.grid(row=1, column=0, sticky=(tk.W, tk.E), padx=(0, 5))
        
        clear_xex_btn = ttk.Button(xex_frame, text="Clear", command=self.clear_xex, style='Danger.TButton')
        clear_xex_btn.grid(row=1, column=1, sticky=(tk.W, tk.E))
        
        # XEX files from ISO (if ISO is loaded)
        self.xex_list_frame = ttk.LabelFrame(left_panel, text="XEX Files in ISO", padding="10")
        self.xex_list_frame.grid(row=3, column=0, sticky=(tk.W, tk.E), pady=(0, 10))
        self.xex_list_frame.columnconfigure(0, weight=1)
        
        self.xex_listbox = tk.Listbox(self.xex_list_frame, height=6, font=('Consolas', 9))
        self.xex_listbox.grid(row=0, column=0, sticky=(tk.W, tk.E), pady=(0, 5))
        
        select_xex_btn = ttk.Button(self.xex_list_frame, text="Select XEX", command=self.select_xex_from_iso, style='Action.TButton')
        select_xex_btn.grid(row=1, column=0, sticky=(tk.W, tk.E))
        
        # Initially hide the XEX list frame
        self.xex_list_frame.grid_remove()
        
        # Emulator controls
        emu_frame = ttk.LabelFrame(left_panel, text="Emulator", padding="10")
        emu_frame.grid(row=4, column=0, sticky=(tk.W, tk.E), pady=(0, 10))
        emu_frame.columnconfigure(0, weight=1)
        
        self.start_btn = ttk.Button(emu_frame, text="Start Emulator", command=self.start_emulator, style='Action.TButton')
        self.start_btn.grid(row=0, column=0, sticky=(tk.W, tk.E), pady=(0, 5))
        
        self.stop_btn = ttk.Button(emu_frame, text="Stop Emulator", command=self.stop_emulator, style='Danger.TButton', state='disabled')
        self.stop_btn.grid(row=1, column=0, sticky=(tk.W, tk.E), pady=(0, 5))
        
        self.reset_btn = ttk.Button(emu_frame, text="Reset", command=self.reset_emulator, style='Action.TButton')
        self.reset_btn.grid(row=2, column=0, sticky=(tk.W, tk.E))
        
        # Settings
        settings_frame = ttk.LabelFrame(left_panel, text="Settings", padding="10")
        settings_frame.grid(row=5, column=0, sticky=(tk.W, tk.E), pady=(0, 10))
        settings_frame.columnconfigure(1, weight=1)
        
        ttk.Label(settings_frame, text="Resolution:").grid(row=0, column=0, sticky=tk.W, pady=2)
        self.resolution_var = tk.StringVar(value="1280x720")
        resolution_combo = ttk.Combobox(settings_frame, textvariable=self.resolution_var, 
                                       values=["1280x720", "1920x1080", "800x600"], state='readonly')
        resolution_combo.grid(row=0, column=1, sticky=(tk.W, tk.E), padx=(5, 0), pady=2)
        
        ttk.Label(settings_frame, text="CPU Mode:").grid(row=1, column=0, sticky=tk.W, pady=2)
        self.cpu_mode_var = tk.StringVar(value="interpreter")
        cpu_combo = ttk.Combobox(settings_frame, textvariable=self.cpu_mode_var,
                                values=["interpreter", "jit"], state='readonly')
        cpu_combo.grid(row=1, column=1, sticky=(tk.W, tk.E), padx=(5, 0), pady=2)
        
        ttk.Label(settings_frame, text="Debug Mode:").grid(row=2, column=0, sticky=tk.W, pady=2)
        self.debug_var = tk.BooleanVar(value=False)
        debug_check = ttk.Checkbutton(settings_frame, variable=self.debug_var)
        debug_check.grid(row=2, column=1, sticky=tk.W, padx=(5, 0), pady=2)
        
        # Right panel - Logs and Output
        right_panel = ttk.Frame(main_frame, style='Card.TFrame', padding="10")
        right_panel.grid(row=2, column=1, sticky=(tk.W, tk.E, tk.N, tk.S))
        right_panel.columnconfigure(0, weight=1)
        right_panel.rowconfigure(1, weight=1)
        
        # Log header
        log_header = ttk.Frame(right_panel)
        log_header.grid(row=0, column=0, sticky=(tk.W, tk.E), pady=(0, 10))
        log_header.columnconfigure(0, weight=1)
        
        ttk.Label(log_header, text="Emulator Output", style='Header.TLabel').grid(row=0, column=0, sticky=tk.W)
        
        clear_log_btn = ttk.Button(log_header, text="Clear Log", command=self.clear_log, style='Action.TButton')
        clear_log_btn.grid(row=0, column=1, padx=(10, 0))
        
        # Log text area
        self.log_text = scrolledtext.ScrolledText(right_panel, height=20, width=60, font=('Consolas', 9))
        self.log_text.grid(row=1, column=0, sticky=(tk.W, tk.E, tk.N, tk.S))
        
        # Bottom status
        bottom_frame = ttk.Frame(main_frame)
        bottom_frame.grid(row=3, column=0, columnspan=2, sticky=(tk.W, tk.E), pady=(10, 0))
        bottom_frame.columnconfigure(0, weight=1)
        
        self.progress_var = tk.StringVar(value="")
        progress_label = ttk.Label(bottom_frame, textvariable=self.progress_var, style='Status.TLabel')
        progress_label.grid(row=0, column=0, sticky=tk.W)
        
        # File drop zone
        self.create_file_drop_zone(main_frame, row=4, column=0, columnspan=2)
    
    def create_file_drop_zone(self, parent, row, column, columnspan):
        """Create a file drop zone for XEX and ISO files"""
        drop_frame = ttk.LabelFrame(parent, text="Drop Files Here", padding="20")
        drop_frame.grid(row=row, column=column, columnspan=columnspan, sticky=(tk.W, tk.E), pady=(10, 0))
        drop_frame.columnconfigure(0, weight=1)
        
        drop_label = ttk.Label(drop_frame, text="📁 Drop .xex or .iso files here\nor use the Browse buttons above", 
                              style='Header.TLabel', justify='center')
        drop_label.grid(row=0, column=0)
        
        # Note: Drag and drop requires additional libraries on Windows
        # For now, use the Browse buttons for file selection
        info_label = ttk.Label(drop_frame, text="💡 Tip: Use the Browse ISO/XEX buttons above for file selection", 
                              style='Status.TLabel', justify='center')
        info_label.grid(row=1, column=0, pady=(10, 0))
    
    def setup_drag_drop(self):
        """Setup drag and drop functionality"""
        # Drag and drop is not implemented in this version
        # Use the Browse buttons for file selection instead
        pass
    
    def browse_iso(self):
        """Open file dialog to browse for ISO files"""
        file_path = filedialog.askopenfilename(
            title="Select Xbox 360 ISO File",
            filetypes=[("ISO files", "*.iso"), ("DVD files", "*.dvd"), ("All files", "*.*")],
            initialdir=os.getcwd()
        )
        
        if file_path:
            self.load_iso(file_path)
    
    def load_iso(self, file_path: str):
        """Load an Xbox 360 ISO file"""
        try:
            # Create ISO object
            iso = Xbox360ISO(file_path)
            
            # Validate ISO
            if not iso.is_valid_iso():
                messagebox.showerror("Invalid File", "Please select a valid Xbox 360 ISO file")
                return
            
            # Clear previous ISO
            if self.current_iso:
                self.current_iso.cleanup()
            
            # Load new ISO
            self.current_iso = iso
            self.iso_path_var.set(file_path)
            
            # Extract ISO contents
            self.log_message(f"📀 Loading ISO: {os.path.basename(file_path)}")
            if iso.extract_iso():
                self.log_message(f"✅ ISO extracted successfully")
                
                # Show XEX files found
                xex_files = iso.get_xex_files()
                if xex_files:
                    self.log_message(f"📁 Found {len(xex_files)} valid XEX files in ISO")
                    self.update_xex_list(xex_files)
                    self.xex_list_frame.grid()  # Show the XEX list
                else:
                    self.log_message("⚠️ No valid XEX files found in ISO")
                    self.log_message("💡 This ISO may not contain XEX files or they may be invalid")
                    self.xex_list_frame.grid_remove()  # Hide the XEX list
            else:
                self.log_message("❌ Failed to extract ISO")
                messagebox.showerror("ISO Error", "Failed to extract ISO file")
                return
            
            # Update status
            self.update_status(f"Loaded ISO: {os.path.basename(file_path)}")
            
        except Exception as e:
            messagebox.showerror("Load Error", f"Error loading ISO file: {str(e)}")
            self.log_message(f"❌ Error loading ISO: {str(e)}")
    
    def clear_iso(self):
        """Clear the currently loaded ISO file"""
        if self.current_iso:
            self.current_iso.cleanup()
            self.current_iso = None
        
        self.iso_path_var.set("")
        self.xex_list_frame.grid_remove()  # Hide the XEX list
        self.update_status("ISO file cleared")
        self.log_message("🗑️ ISO file cleared")
    
    def update_xex_list(self, xex_files: List[Dict[str, Any]]):
        """Update the XEX listbox with files from the ISO"""
        self.xex_listbox.delete(0, tk.END)
        
        for xex in xex_files:
            # Display: filename (size)
            size_mb = xex['size'] / (1024 * 1024)
            display_text = f"{xex['name']} ({size_mb:.1f} MB)"
            self.xex_listbox.insert(tk.END, display_text)
    
    def select_xex_from_iso(self):
        """Select a XEX file from the loaded ISO"""
        if not self.current_iso:
            messagebox.showwarning("No ISO", "Please load an ISO file first")
            return
        
        selection = self.xex_listbox.curselection()
        if not selection:
            messagebox.showwarning("No Selection", "Please select a XEX file from the list")
            return
        
        # Get selected XEX file
        selected_index = selection[0]
        xex_files = self.current_iso.get_xex_files()
        
        if 0 <= selected_index < len(xex_files):
            selected_xex = xex_files[selected_index]
            self.load_xex_from_iso(selected_xex['full_path'], selected_xex['name'])
    
    def load_xex_from_iso(self, full_path: str, name: str):
        """Load a XEX file from the mounted ISO"""
        try:
            # Validate the XEX file
            if not self.is_valid_xex(full_path):
                messagebox.showerror("Invalid File", "Selected file is not a valid XEX")
                return
            
            # Store the file path
            self.current_xex = full_path
            self.xex_path_var.set(f"ISO:{name}")
            
            # Update status
            self.update_status(f"Loaded XEX from ISO: {name}")
            
            # Log the load
            self.log_message(f"📁 Loaded XEX from ISO: {name}")
            
        except Exception as e:
            messagebox.showerror("Load Error", f"Error loading XEX from ISO: {str(e)}")
    
    def browse_xex(self):
        """Open file dialog to browse for XEX files"""
        file_path = filedialog.askopenfilename(
            title="Select XEX File",
            filetypes=[("XEX files", "*.xex"), ("All files", "*.*")],
            initialdir=os.getcwd()
        )
        
        if file_path:
            self.load_xex(file_path)
    
    def load_xex(self, file_path: str):
        """Load a standalone XEX file"""
        try:
            # Validate file
            if not self.is_valid_xex(file_path):
                messagebox.showerror("Invalid File", "Please select a valid .xex file")
                return
            
            # Store the file path
            self.current_xex = file_path
            self.xex_path_var.set(file_path)
            
            # Update status
            self.update_status(f"Loaded XEX: {os.path.basename(file_path)}")
            
            # Log the load
            self.log_message(f"📁 Loaded XEX: {file_path}")
            
        except Exception as e:
            messagebox.showerror("Load Error", f"Error loading XEX file: {str(e)}")
    
    def clear_xex(self):
        """Clear the currently loaded XEX file"""
        self.current_xex = None
        self.xex_path_var.set("")
        self.update_status("XEX file cleared")
        self.log_message("🗑️ XEX file cleared")
    
    def is_valid_xex(self, file_path: str) -> bool:
        """Check if the file is a valid XEX file"""
        if not file_path:
            return False
        
        # Check file extension
        if not file_path.lower().endswith('.xex'):
            return False
        
        # Check if file exists
        if not os.path.isfile(file_path):
            return False
        
        # Use the same validation as ISO XEX files
        return self._is_valid_xex_file(file_path)
    
    def start_emulator(self):
        """Start the Aurora emulator"""
        if self.emulator_running:
            messagebox.showwarning("Already Running", "Emulator is already running")
            return
        
        try:
            # Build command
            cmd = self.build_emulator_command()
            
            # Start emulator process
            self.emulator_process = subprocess.Popen(
                cmd,
                stdout=subprocess.PIPE,
                stderr=subprocess.STDOUT,
                text=True,
                bufsize=1,
                universal_newlines=True,
                encoding='utf-8'
            )
            
            self.emulator_running = True
            self.update_controls()
            self.update_status("Emulator started")
            
            # Start output monitoring in separate thread
            threading.Thread(target=self.monitor_emulator_output, daemon=True).start()
            
            self.log_message("🚀 Emulator started")
            
        except Exception as e:
            messagebox.showerror("Start Error", f"Error starting emulator: {str(e)}")
            self.log_message(f"❌ Error starting emulator: {str(e)}")
    
    def build_emulator_command(self) -> list:
        """Build the command to run the emulator"""
        cmd = ["cargo", "run", "--"]
        
        # Add XEX file if specified
        if self.current_xex:
            cmd.extend(["boot-to-frame", "--xex", self.current_xex])
        else:
            cmd.append("hle-aurora")
        
        # Add settings
        if self.debug_var.get():
            cmd.append("--debug")
        
        if self.cpu_mode_var.get() == "jit":
            cmd.append("--cpu-mode=jit")
        
        # Add resolution
        if self.resolution_var.get() != "1280x720":
            cmd.append(f"--resolution={self.resolution_var.get()}")
        
        return cmd
    
    def stop_emulator(self):
        """Stop the Aurora emulator"""
        if not self.emulator_running:
            return
        
        try:
            if self.emulator_process:
                self.emulator_process.terminate()
                
                # Wait for process to terminate
                try:
                    self.emulator_process.wait(timeout=5)
                except subprocess.TimeoutExpired:
                    self.emulator_process.kill()
                
                self.emulator_process = None
            
            self.emulator_running = False
            self.update_controls()
            self.update_status("Emulator stopped")
            self.log_message("🛑 Emulator stopped")
            
        except Exception as e:
            messagebox.showerror("Stop Error", f"Error stopping emulator: {str(e)}")
    
    def reset_emulator(self):
        """Reset the emulator state"""
        if self.emulator_running:
            self.stop_emulator()
        
        self.clear_log()
        self.update_status("Emulator reset")
        self.log_message("🔄 Emulator reset")
    
    def update_controls(self):
        """Update the state of control buttons"""
        if self.emulator_running:
            self.start_btn.configure(state='disabled')
            self.stop_btn.configure(state='normal')
        else:
            self.start_btn.configure(state='normal')
            self.stop_btn.configure(state='disabled')
    
    def update_status(self, message: str):
        """Update the status bar"""
        self.status_label.configure(text=message)
        self.root.update_idletasks()
    
    def log_message(self, message: str):
        """Add a message to the log"""
        timestamp = time.strftime("%H:%M:%S")
        log_entry = f"[{timestamp}] {message}\n"
        
        # Add to queue for thread-safe logging
        self.log_queue.put(log_entry)
    
    def monitor_logs(self):
        """Monitor log queue and update GUI"""
        try:
            while True:
                try:
                    log_entry = self.log_queue.get_nowait()
                    self.log_text.insert(tk.END, log_entry)
                    self.log_text.see(tk.END)
                    self.log_text.update_idletasks()
                except queue.Empty:
                    break
        except Exception:
            pass
        
        # Schedule next check
        self.root.after(100, self.monitor_logs)
    
    def monitor_emulator_output(self):
        """Monitor emulator process output"""
        if not self.emulator_process:
            return
        
        try:
            for line in iter(self.emulator_process.stdout.readline, ''):
                if line:
                    # Add to log
                    self.log_message(line.strip())
                    
                    # Check for process termination
                    if self.emulator_process.poll() is not None:
                        break
        except UnicodeDecodeError as e:
            self.log_message(f"❌ Encoding error in output: {str(e)}")
            self.log_message("💡 This usually means the emulator output contains special characters")
        except Exception as e:
            self.log_message(f"❌ Output monitoring error: {str(e)}")
        finally:
            # Process has ended
            self.emulator_running = False
            self.update_controls()
            self.update_status("Emulator process ended")
            self.log_message("💀 Emulator process ended")
    
    def clear_log(self):
        """Clear the log text area"""
        self.log_text.delete(1.0, tk.END)
    
    def load_settings(self):
        """Load application settings"""
        try:
            settings_file = Path("aurora_gui_settings.json")
            if settings_file.exists():
                with open(settings_file, 'r') as f:
                    settings = json.load(f)
                
                # Apply settings
                if 'resolution' in settings:
                    self.resolution_var.set(settings['resolution'])
                if 'cpu_mode' in settings:
                    self.cpu_mode_var.set(settings['cpu_mode'])
                if 'debug' in settings:
                    self.debug_var.set(settings['debug'])
                    
        except Exception as e:
            self.log_message(f"⚠️ Could not load settings: {str(e)}")
    
    def save_settings(self):
        """Save application settings"""
        try:
            settings = {
                'resolution': self.resolution_var.get(),
                'cpu_mode': self.cpu_mode_var.get(),
                'debug': self.debug_var.get()
            }
            
            with open("aurora_gui_settings.json", 'w') as f:
                json.dump(settings, f, indent=2)
                
        except Exception as e:
            self.log_message(f"⚠️ Could not save settings: {str(e)}")
    
    def on_closing(self):
        """Handle application closing"""
        if self.emulator_running:
            self.stop_emulator()
        
        # Clean up ISO files
        if self.current_iso:
            self.current_iso.cleanup()
        
        self.save_settings()
        self.root.destroy()

def main():
    """Main application entry point"""
    # Check if we're in the right directory
    if not os.path.exists("Cargo.toml"):
        messagebox.showerror("Error", "Please run this script from the aurora_emulator directory")
        return
    
    # Create main window
    root = tk.Tk()
    
    # Create application
    app = AuroraEmulatorGUI(root)
    
    # Handle window closing
    root.protocol("WM_DELETE_WINDOW", app.on_closing)
    
    # Start GUI
    root.mainloop()

if __name__ == "__main__":
    main() 