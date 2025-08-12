use std::env;
use std::path::PathBuf;

fn main() {
    let out_dir = PathBuf::from(env::var("OUT_DIR").unwrap());
    
    println!("cargo:rerun-if-changed=src/cpu/Xenos cpu/");
    println!("cargo:rerun-if-changed=src/gpu/Xenos GPU/");
    
    // Build Xenon CPU if feature is enabled
    #[cfg(feature = "xenon-cpu")]
    build_xenon_cpu();
    
    // Build Xenos GPU if feature is enabled  
    #[cfg(feature = "xenos-gpu")]
    build_xenos_gpu(&out_dir);
    
    // Link libraries conditionally based on features
    #[cfg(feature = "xenon-cpu")]
    println!("cargo:rustc-link-lib=static=xenon_cpu");
    
    #[cfg(feature = "xenos-gpu")]
    println!("cargo:rustc-link-lib=static=xenos_gpu");
    
    // Platform-specific linking
    if cfg!(target_os = "windows") {
        println!("cargo:rustc-link-lib=user32");
        println!("cargo:rustc-link-lib=kernel32");
    } else {
        println!("cargo:rustc-link-lib=stdc++");
        println!("cargo:rustc-link-lib=pthread");
        println!("cargo:rustc-link-lib=m");
    }
    
    println!("cargo:rustc-link-search=native={}", out_dir.display());
}

#[cfg(feature = "xenon-cpu")]
fn build_xenon_cpu() {
    println!("🔧 Building Xenon CPU implementation...");
    
    let xenon_dir = PathBuf::from("src/cpu/Xenos cpu");
    
    let mut builder = cc::Build::new();
    builder
        .cpp(true)
        .opt_level(2)
        .define("RUST_INTEGRATION", None)
        .include(&xenon_dir)
        .file(xenon_dir.join("xenon_cpu.cpp"))
        .file(xenon_dir.join("powerpc_instructions.cpp"))
        .file(xenon_dir.join("xenon_c_wrapper.cpp"));  // Add C wrapper for FFI
    
    // Platform-specific flags
    if cfg!(target_os = "windows") {
        // MSVC flags and compatibility
        builder
            .flag("/std:c++17")
            .flag("/W3")  // Warning level 3 instead of -Wall
            .flag("/permissive-")  // Conformance mode
            .define("_MSVC_COMPAT", None);  // Signal that we need compatibility layer
    } else {
        // GCC/Clang flags
        builder
            .std("c++17")
            .flag("-pthread")
            .flag("-Wall")
            .flag("-Wextra");
    }
    
    builder.compile("xenon_cpu");
    
    println!("✅ Xenon CPU built successfully!");
}

#[cfg(feature = "xenos-gpu")]
fn build_xenos_gpu(out_dir: &PathBuf) {
    println!("🔧 Building Xenos GPU implementation...");
    
    let xenos_dir = PathBuf::from("src/gpu/Xenos GPU");
    
    // Use cmake for the GPU implementation since it has CMakeLists.txt
    let dst = cmake::Config::new(&xenos_dir)
        .define("CMAKE_BUILD_TYPE", "Release")
        .define("BUILD_SHARED_LIBS", "OFF")
        .define("RUST_INTEGRATION", "ON")
        .out_dir(out_dir)
        .build();
    
    println!("cargo:rustc-link-search=native={}/lib", dst.display());
    println!("✅ Xenos GPU built successfully!");
} 