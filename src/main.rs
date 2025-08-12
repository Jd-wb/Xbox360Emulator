use anyhow::Result;
use clap::{Parser, Subcommand};
use log::{info, error};
use std::path::PathBuf;

use aurora_emulator::emulator::Emulator;
use aurora_emulator::xex::XexFile;
use aurora_emulator::utils::logging;

#[derive(Parser)]
#[command(name = "aurora_emulator")]
#[command(about = "Xbox 360 Aurora Dashboard Emulator")]
#[command(version = "0.1.0")]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Load and run an XEX file
    Run {
        /// Path to the XEX file to execute
        #[arg(short, long)]
        xex: PathBuf,
        
        /// Enable debug mode
        #[arg(short, long)]
        debug: bool,
        
        /// Use interpreter instead of JIT
        #[arg(short, long)]
        interpreter: bool,
    },
    
    /// Parse and analyze an XEX file
    Analyze {
        /// Path to the XEX file to analyze
        #[arg(short, long)]
        xex: PathBuf,
        
        /// Output detailed information
        #[arg(short, long)]
        verbose: bool,
    },
    
    /// Extract assets from Aurora.xex
    Extract {
        /// Path to Aurora.xex
        #[arg(short, long)]
        xex: PathBuf,
        
        /// Output directory for extracted assets
        #[arg(short, long, default_value = "extracted_assets")]
        output: PathBuf,
    },
    
    /// Test basic CPU and memory functionality
    Test,
    
    /// Test kernel system call functionality
    TestKernel,
    
    /// Test loading and executing a real Aurora XEX file
    TestAurora {
        /// Path to Aurora XEX file (optional - will auto-detect if not provided)
        #[arg(long)]
        xex: Option<String>,
    },
    /// Run HLE Aurora dashboard without executing XEX
    HleAurora {
        /// Enable debug mode
        #[arg(short, long)]
        debug: bool,
    },
    
    /// Boot to Frame: Load XEX and get visible output (minimal emulation)
    BootToFrame {
        /// Path to XEX file (defaults to Aurora.xex)
        #[arg(short, long)]
        xex: Option<PathBuf>,
        
        /// Enable debug mode
        #[arg(short, long)]
        debug: bool,
    },
}

fn main() -> Result<()> {
    let cli = Cli::parse();
    
    // Initialize logging first (before any other logging calls)
    let debug_mode = match &cli.command {
        Commands::Run { debug, .. } => *debug,
        Commands::HleAurora { debug } => *debug,
        _ => false,
    };
    
    if debug_mode {
        logging::init_debug_logging();
    } else {
        logging::init_emulator_logging();
    }
    
    match cli.command {
        Commands::Run { xex, debug, interpreter } => {
            info!("Starting Aurora Emulator");
            info!("Loading XEX: {:?}", xex);
            
            // Create emulator instance
            let mut emulator = Emulator::new(debug, interpreter)?;
            
            // Load XEX file
            let xex_file = XexFile::load(&xex)?;
            info!("XEX loaded successfully: {}", xex_file.get_name());
            
            // Run emulation
            emulator.load_xex(xex_file)?;
            emulator.run()?;
        },
        Commands::HleAurora { debug } => {
            info!("Starting HLE Aurora");
            let mut emulator = Emulator::new(debug, true)?;
            emulator.run_hle_dashboard()?;
        },
        
        Commands::Analyze { xex, verbose } => {
            info!("Analyzing XEX file: {:?}", xex);
            
            let xex_file = XexFile::load(&xex)?;
            xex_file.print_analysis(verbose);
        },
        
        Commands::Extract { xex, output } => {
            info!("Extracting assets from: {:?}", xex);
            info!("Output directory: {:?}", output);
            
            let xex_file = XexFile::load(&xex)?;
            xex_file.extract_assets(&output)?;
            
            info!("Asset extraction completed successfully");
        },
        
        Commands::Test => {
            info!("Running basic CPU and memory test");
            
            match aurora_emulator::tests::test_basic_cpu() {
                Ok(()) => {
                    info!("✅ All tests passed!");
                },
                Err(e) => {
                    error!("❌ Test failed: {}", e);
                    return Err(e.into());
                }
            }
        },
        
        Commands::TestKernel => {
            info!("Running kernel system call test");
            
            match aurora_emulator::tests::test_kernel_syscalls() {
                Ok(()) => {
                    info!("✅ All kernel tests passed!");
                },
                Err(e) => {
                    error!("❌ Kernel test failed: {}", e);
                    return Err(e.into());
                }
            }
        },
        
        Commands::TestAurora { xex } => {
            info!("Testing real Aurora XEX execution");
            
            let result = if let Some(xex_path) = xex {
                aurora_emulator::tests::test_real_aurora_xex(&xex_path)
            } else {
                aurora_emulator::tests::test_aurora_auto_detect()
            };
            
            match result {
                Ok(()) => {
                    info!("✅ Aurora test completed!");
                },
                Err(e) => {
                    error!("❌ Aurora test failed: {}", e);
                    return Err(e.into());
                }
            }
        },
        
        Commands::BootToFrame { xex, debug } => {
            info!("🎯 BOOT TO FRAME TEST MODE");
            info!("🎮 Target: Load XEX and get visible output");
            info!("📊 Strategy: Minimal emulation, focus on display");
            
            // Determine XEX path
            let xex_path = if let Some(path) = xex {
                path
            } else {
                // Default to Aurora.xex
                let default_path = PathBuf::from("Aurora.xex");
                if !default_path.exists() {
                    error!("❌ Aurora.xex not found! Place it in the current directory.");
                    return Err(anyhow::anyhow!("Aurora.xex not found"));
                }
                default_path
            };
            
            info!("✅ Found XEX: {:?}", xex_path);
            info!("🎯 Starting minimal emulation...");
            
            // Create minimal emulator instance
            let mut emulator = Emulator::new(debug, true)?; // Use interpreter for stability
            
            // Load XEX with minimal error handling
            let xex_file = XexFile::load(&xex_path)?;
            info!("✅ XEX loaded successfully: {}", xex_file.get_name());
            
            info!("🎯 Attempting to boot to first frame...");
            
            // Try to execute just enough to get output
            match emulator.load_xex(xex_file) {
                Ok(_) => {
                    info!("✅ XEX loaded into emulator!");
                    info!("🎮 Starting minimal execution loop...");
                    
                    // Run minimal execution (just a few frames)
                    emulator.run_boot_to_frame()?;
                    info!("🎉 SUCCESS: Boot to frame completed!");
                }
                Err(e) => {
                    error!("❌ Failed to load XEX into emulator: {}", e);
                    return Err(e.into());
                }
            }
        },
    }
    
    Ok(())
} 