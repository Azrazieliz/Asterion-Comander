use std::{path::PathBuf, process::Command};
fn main() {
    let root = PathBuf::from(std::env::var("CARGO_MANIFEST_DIR").unwrap()).join("../..");
    let read = |args: &[&str]| -> String {
        Command::new("git").args(args).current_dir(&root).output().ok()
            .filter(|o| o.status.success()).and_then(|o| String::from_utf8(o.stdout).ok())
            .map(|s| s.trim().to_owned()).unwrap_or_else(|| "unrecorded-export".into())
    };
    println!("cargo:rustc-env=CONTROL_BUILD_REVISION={}", read(&["rev-parse", "HEAD"]));
    println!("cargo:rustc-env=CONTROL_BUILD_DIRTY={}", !read(&["status", "--porcelain", "--untracked-files=no"]).is_empty());
    println!("cargo:rerun-if-env-changed=ASTERION_CONTROL_SOURCE_REVISION");
    for path in ["HEAD".to_owned(), "index".to_owned(), read(&["symbolic-ref", "-q", "HEAD"])] {
        if path=="unrecorded-export" {continue;}
        let observed=read(&["rev-parse", "--git-path", &path]);
        if observed!="unrecorded-export"{
            let observed=PathBuf::from(observed);
            println!("cargo:rerun-if-changed={}", if observed.is_absolute(){observed}else{root.join(observed)}.display());
        }
    }
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("android") {
        // WP09 ARM64 GPU/NPU calls live in its separately compiled pinned
        // accelerator. Its directory is a trusted build input, never a request.
        if let Ok(path) = std::env::var("ASTERION_CONTROL_ACCEL_LIB_DIR") {
            println!("cargo:rustc-link-search=native={path}");
            println!("cargo:rustc-link-lib=dylib=asterion_accel");
        } else {panic!("Android requires the exact WP09 accelerator build: ASTERION_CONTROL_ACCEL_LIB_DIR");}
    }
}
