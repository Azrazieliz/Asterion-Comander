use sha2::{Digest,Sha256};
use std::{path::{Path,PathBuf}, process::Command};

// Checkout and source pins are external Cargo inputs supplied by
// with_control_native_identity.py. Cargo's built-in manifest directory is not
// a reliable invalidation input when target caches move across worktrees. Read
// it at execution time and validate it against the explicitly watched pins.
fn collect_owned_inputs(dir:&Path,paths:&mut Vec<PathBuf>){
    for entry in std::fs::read_dir(dir).expect("read native input directory"){
        let entry=entry.expect("native input entry");
        let kind=entry.file_type().expect("native input type");
        if kind.is_dir(){collect_owned_inputs(&entry.path(),paths);}
        else if kind.is_file(){paths.push(entry.path());}
    }
}
fn main() {
    println!("cargo:rustc-check-cfg=cfg(control_engineering_core)");
    let calling_manifest=PathBuf::from(std::env::var("CARGO_MANIFEST_DIR").expect("Cargo manifest directory"))
        .canonicalize().expect("native manifest directory");
    let root = calling_manifest.join("../..").canonicalize().expect("Control source root");
    let manifest=root.join("native/control-intelligence");
    let voice=root.join("native/control-voice-core");
    let workspace=root.join("native/control-workspace-core");
    assert!(calling_manifest==manifest||calling_manifest==voice||calling_manifest==workspace,"unexpected native source identity package");
    if calling_manifest==manifest{
        let keys=["ASTERION_CONTROL_VOICE_MANIFEST_SHA256","ASTERION_CONTROL_VOICE_EVALUATOR_KEY",
            "ASTERION_CONTROL_VOICE_REVOCATION_KEY","ASTERION_CONTROL_VOICE_POLICY_SHA256","ASTERION_CONTROL_VOICE_POLICY_SCOPE"];
        let supplied=keys.iter().filter(|key|std::env::var_os(**key).is_some()).count();
        assert!(supplied==0||supplied==keys.len(),"complete independently selected native release voice authority is required");
        for key in keys{println!("cargo:rerun-if-env-changed={key}");}
    }
    let read = |args: &[&str]| -> String {
        Command::new("git").args(args).current_dir(&root).output().ok()
            .filter(|o| o.status.success()).and_then(|o| String::from_utf8(o.stdout).ok())
            .map(|s| s.trim().to_owned()).unwrap_or_else(|| "unrecorded-export".into())
    };
    let revision=read(&["rev-parse", "HEAD"]);
    let tree=read(&["rev-parse","HEAD^{tree}"]);
    let dirty=(!read(&["status", "--porcelain", "--untracked-files=normal"]).is_empty()).to_string();
    println!("cargo:rustc-env=CONTROL_BUILD_REVISION={revision}");
    println!("cargo:rustc-env=CONTROL_BUILD_TREE={tree}");
    println!("cargo:rustc-env=CONTROL_BUILD_SHARED_TREE={}",read(&["rev-parse","HEAD:shared/asterion-files"]));
    println!("cargo:rustc-env=CONTROL_BUILD_DIRTY={dirty}");
    let mut paths=Vec::new();
    let language=root.join("native/control-language-structure");
    let compiler=root.join("native/control-source-compiler");
    let perception=root.join("native/control-perception-core");
    let engineering=root.join("native/control-engineering-core");
    let semantic=root.join("native/control-semantic-core");
    let execution=root.join("native/control-cognitive-execution-core");
    collect_owned_inputs(&workspace.join("src"),&mut paths);paths.push(workspace.join("Cargo.toml"));paths.push(workspace.join("build.rs"));
    collect_owned_inputs(&voice.join("src"),&mut paths);paths.push(voice.join("Cargo.toml"));paths.push(voice.join("build.rs"));
    collect_owned_inputs(&semantic.join("src"),&mut paths);paths.push(semantic.join("Cargo.toml"));
    collect_owned_inputs(&execution.join("src"),&mut paths);paths.push(execution.join("Cargo.toml"));
    collect_owned_inputs(&engineering.join("src"),&mut paths);
    paths.push(engineering.join("Cargo.toml"));paths.push(engineering.join("build.rs"));
    let python_syntax=root.join("native/control-python-syntax");
    collect_owned_inputs(&python_syntax.join("src"),&mut paths);
    paths.push(python_syntax.join("Cargo.toml"));
    collect_owned_inputs(&perception.join("src"),&mut paths);
    paths.push(perception.join("Cargo.toml"));
    collect_owned_inputs(&compiler.join("src"),&mut paths);
    paths.push(compiler.join("Cargo.toml"));
    for owned in [&manifest,&language]{
        for directory in ["src","assets"]{collect_owned_inputs(&owned.join(directory),&mut paths);}
    }
    for name in ["Cargo.toml","Cargo.lock"]{paths.push(language.join(name));}
    for name in ["build.rs","Cargo.toml","Cargo.lock","wp09-integration.json"]{paths.push(manifest.join(name));}
    // These are compiled into language/bootstrap.rs. A revision alone must not
    // hide changed working input bytes or omissions from the native digest.
    for name in ["OWNER_REQUIREMENTS.md","DESIGN_CLARIFICATIONS.md"]{paths.push(root.join("docs/control-native-intelligence").join(name));}
    let mut entries:Vec<(String,PathBuf)>=paths.into_iter().map(|p|{
        let relative=p.strip_prefix(&root).expect("Control source path").to_str().expect("UTF-8 source name").replace('\\',"/");(relative,p)
    }).collect();entries.sort_by(|a,b|a.0.cmp(&b.0));
    let mut hasher=Sha256::new();hasher.update(b"asterion.control.native-inputs/2\0");
    for (name,path) in &entries{
        let bytes=std::fs::read(path).expect("read bound native source");
        hasher.update((name.len()as u64).to_le_bytes());hasher.update(name.as_bytes());
        hasher.update((bytes.len()as u64).to_le_bytes());hasher.update(&bytes);
        println!("cargo:rerun-if-changed={}",path.display());
    }
    // The directory watch detects newly added/removed modules as well.
    println!("cargo:rerun-if-changed={}",workspace.join("src").display());
    println!("cargo:rerun-if-changed={}",voice.join("src").display());
    println!("cargo:rerun-if-changed={}",compiler.join("src").display());
    println!("cargo:rerun-if-changed={}",perception.join("src").display());
    println!("cargo:rerun-if-changed={}",execution.join("src").display());
    println!("cargo:rerun-if-changed={}",python_syntax.join("src").display());
    for owned in [&manifest,&language]{for directory in ["src","assets"]{println!("cargo:rerun-if-changed={}",owned.join(directory).display());}}
    let input_hash=format!("{:x}",hasher.finalize());
    let pins=[("ASTERION_CONTROL_SOURCE_ROOT",root.to_string_lossy().to_string()),
        ("ASTERION_CONTROL_SOURCE_REVISION",revision),("ASTERION_CONTROL_SOURCE_TREE",tree),
        ("ASTERION_CONTROL_NATIVE_INPUTS_SHA256",input_hash.clone()),("ASTERION_CONTROL_SOURCE_DIRTY",dirty)];
    let supplied=pins.iter().filter(|(key,_)|std::env::var_os(key).is_some()).count();
    if supplied!=0&&supplied!=pins.len(){panic!("complete Control build identity pins required; use with_control_native_identity.py");}
    for (key,value) in &pins{
        println!("cargo:rerun-if-env-changed={key}");
        if supplied!=0{
            let observed=std::env::var(key).ok();
            let matches=if *key=="ASTERION_CONTROL_SOURCE_ROOT"{
                observed.as_ref().and_then(|p|std::fs::canonicalize(p).ok()).as_ref()==Some(&root)
            }else{observed.as_ref()==Some(value)};
            if !matches{panic!("{key} does not match the actual source; a build environment cannot override provenance");}
        }
    }
    println!("cargo:rustc-env=CONTROL_BUILD_EXPLICIT_PIN={}",supplied==pins.len());
    println!("cargo:rustc-env=CONTROL_BUILD_INPUTS_SHA256={input_hash}");
    println!("cargo:rustc-env=CONTROL_BUILD_INPUTS_COUNT={}",entries.len());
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
    if calling_manifest==manifest&&std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("android") {
        // WP09 ARM64 GPU/NPU calls live in its separately compiled pinned
        // accelerator. Its directory is a trusted build input, never a request.
        if let Ok(path) = std::env::var("ASTERION_CONTROL_ACCEL_LIB_DIR") {
            println!("cargo:rustc-link-search=native={path}");
            println!("cargo:rustc-link-lib=dylib=asterion_accel");
        } else {panic!("Android requires the exact WP09 accelerator build: ASTERION_CONTROL_ACCEL_LIB_DIR");}
    }
}
