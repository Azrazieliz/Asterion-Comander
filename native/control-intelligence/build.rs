use sha2::{Digest,Sha256};
use std::{path::{Path,PathBuf}, process::Command};

// env! makes the checkout directory a tracked input when compiling this build
// script. Reading CARGO_MANIFEST_DIR only at runtime leaves a cached build-script
// result vulnerable to reuse across isolated checkouts sharing one target cache.
const MANIFEST_DIR:&str=env!("CARGO_MANIFEST_DIR");
fn collect_rs(dir:&Path,paths:&mut Vec<PathBuf>){
    for entry in std::fs::read_dir(dir).expect("read native source directory"){
        let path=entry.expect("source entry").path();
        if path.is_dir(){collect_rs(&path,paths);}
        else if path.extension().is_some_and(|s|s=="rs"){paths.push(path);}
    }
}
fn main() {
    let manifest=PathBuf::from(MANIFEST_DIR).canonicalize().expect("native manifest directory");
    let root = manifest.join("../..").canonicalize().expect("Control source root");
    let read = |args: &[&str]| -> String {
        Command::new("git").args(args).current_dir(&root).output().ok()
            .filter(|o| o.status.success()).and_then(|o| String::from_utf8(o.stdout).ok())
            .map(|s| s.trim().to_owned()).unwrap_or_else(|| "unrecorded-export".into())
    };
    let revision=read(&["rev-parse", "HEAD"]);
    if let Ok(expected)=std::env::var("ASTERION_CONTROL_SOURCE_REVISION"){
        if !expected.is_empty()&&expected!=revision{panic!("requested Control source revision differs from this checkout; the environment cannot override provenance");}
    }
    println!("cargo:rustc-env=CONTROL_BUILD_REVISION={revision}");
    println!("cargo:rustc-env=CONTROL_BUILD_TREE={}",read(&["rev-parse","HEAD^{tree}"]));
    println!("cargo:rustc-env=CONTROL_BUILD_SHARED_TREE={}",read(&["rev-parse","HEAD:shared/asterion-files"]));
    println!("cargo:rustc-env=CONTROL_BUILD_DIRTY={}", !read(&["status", "--porcelain", "--untracked-files=normal"]).is_empty());
    let mut paths=Vec::new();collect_rs(&manifest.join("src"),&mut paths);
    for name in ["build.rs","Cargo.toml","Cargo.lock","wp09-integration.json"]{paths.push(manifest.join(name));}
    // These are compiled into language/bootstrap.rs. A revision alone must not
    // hide changed working input bytes or omissions from the native digest.
    for name in ["OWNER_REQUIREMENTS.md","DESIGN_CLARIFICATIONS.md"]{paths.push(root.join("docs/control-native-intelligence").join(name));}
    let mut entries:Vec<(String,PathBuf)>=paths.into_iter().map(|p|{
        let relative=p.strip_prefix(&root).expect("Control source path").to_str().expect("UTF-8 source name").replace('\\',"/");(relative,p)
    }).collect();entries.sort_by(|a,b|a.0.cmp(&b.0));
    let mut hasher=Sha256::new();hasher.update(b"asterion.control.native-inputs/1\0");
    for (name,path) in &entries{
        let bytes=std::fs::read(path).expect("read bound native source");
        hasher.update((name.len()as u64).to_le_bytes());hasher.update(name.as_bytes());
        hasher.update((bytes.len()as u64).to_le_bytes());hasher.update(&bytes);
        println!("cargo:rerun-if-changed={}",path.display());
    }
    // The directory watch detects newly added/removed modules as well.
    println!("cargo:rerun-if-changed={}",manifest.join("src").display());
    println!("cargo:rustc-env=CONTROL_BUILD_INPUTS_SHA256={:x}",hasher.finalize());
    println!("cargo:rustc-env=CONTROL_BUILD_INPUTS_COUNT={}",entries.len());
    println!("cargo:rerun-if-env-changed=ASTERION_CONTROL_SOURCE_REVISION");
    println!("cargo:rerun-if-env-changed=ASTERION_CONTROL_ACCEL_LIB_DIR");
    for path in ["HEAD".to_owned(), "index".to_owned(), "packed-refs".to_owned(), read(&["symbolic-ref", "-q", "HEAD"])] {
        if path=="unrecorded-export" {continue;}
        let observed=read(&["rev-parse", "--git-path", &path]);
        if observed!="unrecorded-export"{
            let observed=PathBuf::from(observed);
            let observed=if observed.is_absolute(){observed}else{root.join(observed)};
            if path!="packed-refs"||observed.exists(){println!("cargo:rerun-if-changed={}",observed.display());}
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
