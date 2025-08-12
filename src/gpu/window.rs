//! # Graphics Window System
//! 
//! Implements a graphical window for the Aurora emulator using minifb
//! Similar to Xenia Canary's graphics output system

use minifb::{Key, Window, WindowOptions};
use std::time::{Duration, Instant};
use log::{info, warn, debug};

/// Graphics window configuration
#[derive(Debug, Clone)]
pub struct WindowConfig {
    pub title: String,
    pub width: usize,
    pub height: usize,
    pub vsync: bool,
    pub fullscreen: bool,
    pub scale_factor: f32,
}

impl Default for WindowConfig {
    fn default() -> Self {
        Self {
            title: "Aurora Emulator - Xbox 360".to_string(),
            width: 1280,
            height: 720,
            vsync: true,
            fullscreen: false,
            scale_factor: 1.0,
        }
    }
}

/// Graphics window for displaying emulator output
pub struct GraphicsWindow {
    window: Option<Window>,
    config: WindowConfig,
    framebuffer: Vec<u32>,
    last_frame_time: Instant,
    frame_count: u64,
    fps: f64,
}

impl GraphicsWindow {
    /// Create a new graphics window
    pub fn new(config: WindowConfig) -> Result<Self, Box<dyn std::error::Error>> {
        let mut window_options = WindowOptions::default();
        window_options.resize = true;
        // Note: vsync is not available in minifb WindowOptions
        window_options.scale = minifb::Scale::X1;
        
        if config.fullscreen {
            window_options.borderless = true;
        }

        let window = Window::new(
            &config.title,
            config.width,
            config.height,
            window_options,
        )?;

        let framebuffer_size = config.width * config.height;
        let framebuffer = vec![0xFF000000; framebuffer_size]; // Black background

        info!("🎮 Graphics window created: {}x{}", config.width, config.height);
        
        Ok(Self {
            window: Some(window),
            config,
            framebuffer,
            last_frame_time: Instant::now(),
            frame_count: 0,
            fps: 0.0,
        })
    }

    /// Update the window and handle events
    pub fn update(&mut self) -> bool {
        if let Some(window) = &mut self.window {
            // Handle window events
            if !window.is_open() || window.is_key_down(Key::Escape) {
                return false;
            }

            // Update framebuffer
            window.update_with_buffer(&self.framebuffer, 
                                   self.config.width, 
                                   self.config.height)
                .unwrap_or_else(|e| warn!("Window update error: {}", e));

            // Calculate FPS
            self.frame_count += 1;
            let now = Instant::now();
            let elapsed = now.duration_since(self.last_frame_time);
            
            if elapsed >= Duration::from_secs(1) {
                self.fps = self.frame_count as f64 / elapsed.as_secs_f64();
                self.frame_count = 0;
                self.last_frame_time = now;
                
                // Update window title with FPS
                let title = format!("{} - FPS: {:.1}", self.config.title, self.fps);
                window.set_title(&title);
            }

            true
        } else {
            false
        }
    }

    /// Clear the framebuffer with a specific color
    pub fn clear(&mut self, color: u32) {
        for pixel in &mut self.framebuffer {
            *pixel = color;
        }
    }

    /// Set a pixel in the framebuffer
    pub fn set_pixel(&mut self, x: usize, y: usize, color: u32) {
        if x < self.config.width && y < self.config.height {
            let index = y * self.config.width + x;
            self.framebuffer[index] = color;
        }
    }

    /// Draw a rectangle in the framebuffer
    pub fn draw_rect(&mut self, x: usize, y: usize, width: usize, height: usize, color: u32) {
        for dy in 0..height {
            for dx in 0..width {
                let px = x + dx;
                let py = y + dy;
                self.set_pixel(px, py, color);
            }
        }
    }

    /// Copy data from GPU memory to framebuffer
    pub fn copy_from_gpu_memory(&mut self, gpu_data: &[u8], format: TextureFormat) {
        match format {
            TextureFormat::ARGB8888 => self.copy_argb8888(gpu_data),
            TextureFormat::DXT1 => self.copy_dxt1(gpu_data),
            _ => warn!("Unsupported texture format for window display"),
        }
    }

    /// Copy ARGB8888 data to framebuffer
    fn copy_argb8888(&mut self, gpu_data: &[u8]) {
        let pixels_needed = self.config.width * self.config.height * 4;
        if gpu_data.len() >= pixels_needed {
            for i in 0..self.config.width * self.config.height {
                let offset = i * 4;
                let r = gpu_data[offset] as u32;
                let g = gpu_data[offset + 1] as u32;
                let b = gpu_data[offset + 2] as u32;
                let a = gpu_data[offset + 3] as u32;
                
                let color = (a << 24) | (r << 16) | (g << 8) | b;
                self.framebuffer[i] = color;
            }
        }
    }

    /// Copy DXT1 compressed data to framebuffer (simplified)
    fn copy_dxt1(&mut self, _gpu_data: &[u8]) {
        // TODO: Implement DXT1 decompression
        warn!("DXT1 decompression not yet implemented");
    }

    /// Get window configuration
    pub fn get_config(&self) -> &WindowConfig {
        &self.config
    }

    /// Update window configuration
    pub fn update_config(&mut self, new_config: WindowConfig) -> Result<(), Box<dyn std::error::Error>> {
        // Recreate window if size or fullscreen changed
        if new_config.width != self.config.width || 
           new_config.height != self.config.height ||
           new_config.fullscreen != self.config.fullscreen {
            
            self.window = None;
            *self = Self::new(new_config)?;
        } else {
            self.config = new_config;
        }
        
        Ok(())
    }

    /// Check if window is open
    pub fn is_open(&self) -> bool {
        self.window.as_ref().map(|w| w.is_open()).unwrap_or(false)
    }

    /// Get current FPS
    pub fn get_fps(&self) -> f64 {
        self.fps
    }

    /// Get window dimensions
    pub fn get_dimensions(&self) -> (usize, usize) {
        (self.config.width, self.config.height)
    }
    
    /// Get window size as u32 tuple (for compatibility)
    pub fn get_size(&self) -> (u32, u32) {
        (self.config.width as u32, self.config.height as u32)
    }
}

/// Texture format enum (moved from mod.rs for window usage)
#[derive(Debug, Clone, Copy)]
pub enum TextureFormat {
    ARGB8888 = 0x86,
    DXT1 = 0x52,
    DXT3 = 0x53,
    DXT5 = 0x54,
    R16G16B16A16Float = 0x88,
}

impl Drop for GraphicsWindow {
    fn drop(&mut self) {
        info!("🎮 Graphics window closed");
    }
} 