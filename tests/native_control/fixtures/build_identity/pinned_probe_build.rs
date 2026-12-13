//! Disposable tiny-crate fixture, not Control's production build script.
//! It isolates Cargo's external environment pin invalidation mechanism.
use std::{path::PathBuf,process::Command};
fn main(){
    let root=PathBuf::from(std::env::var("CARGO_MANIFEST_DIR").unwrap()).join("../..").canonicalize().unwrap();
    let git=|args:&[&str]|{
        let out=Command::new("git").args(args).current_dir(&root).output().unwrap();
        assert!(out.status.success());String::from_utf8(out.stdout).unwrap().trim().to_owned()
    };
    let revision=git(&["rev-parse","HEAD"]);
    let dirty=(!git(&["status","--porcelain","--untracked-files=normal"]).is_empty()).to_string();
    let output=Command::new("sha256sum").arg(root.join("native/control-intelligence/src/main.rs")).output().unwrap();
    assert!(output.status.success());
    let digest=String::from_utf8(output.stdout).unwrap().split_whitespace().next().unwrap().to_owned();
    let fields=[("ASTERION_PROBE_ROOT",root.to_str().unwrap()),("ASTERION_PROBE_REVISION",revision.as_str()),
        ("ASTERION_PROBE_INPUT_SHA256",digest.as_str()),("ASTERION_PROBE_DIRTY",dirty.as_str())];
    let any=fields.iter().any(|(key,_)|std::env::var(key).is_ok());
    for (key,actual) in fields{
        println!("cargo:rerun-if-env-changed={key}");
        if any{assert_eq!(std::env::var(key).ok().as_deref(),Some(actual),"E_PROBE_PIN: expected source differs from actual input");}
    }
    println!("cargo:rustc-env=CONTROL_BUILD_REVISION={revision}");
    println!("cargo:rustc-env=CONTROL_BUILD_DIRTY={dirty}");
    println!("cargo:rustc-env=CONTROL_PROBE_INPUT_SHA256={digest}");
    println!("cargo:rustc-env=CONTROL_PROBE_PINNED={any}");
    println!("cargo:rerun-if-changed=src");
    println!("cargo:rerun-if-changed=build.rs");
}
