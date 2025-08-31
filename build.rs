use std::env;
use std::path::Path;

fn main() {
    // Only run this on macOS
    if env::var("CARGO_CFG_TARGET_OS").unwrap() != "macos" {
        return;
    }

    // Get the output directory from cargo
    let out_dir = env::var("OUT_DIR").unwrap();
    let manifest_dir = env::var("CARGO_MANIFEST_DIR").unwrap();
    
    // Path to the entitlements file
    let entitlements_path = Path::new(&manifest_dir).join("entitlements.plist");
    
    // Check if entitlements file exists
    if !entitlements_path.exists() {
        panic!("Entitlements file not found at: {:?}", entitlements_path);
    }

    // Set environment variables that can be used by the main build
    println!("cargo:rustc-env=ENTITLEMENTS_PATH={}", entitlements_path.display());
    println!("cargo:rustc-env=OUT_DIR={}", out_dir);
    
    // Re-run if entitlements file changes
    println!("cargo:rerun-if-changed={}", entitlements_path.display());
    
    println!("cargo:warning=Entitlements configured for macOS endpoint-security client");
}
