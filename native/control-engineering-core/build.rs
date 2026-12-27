// The owned evaluator uses the same source revision as Control's root.
fn main(){
 let root=std::path::PathBuf::from(std::env::var("CARGO_MANIFEST_DIR").expect("manifest")).join("../..");
 println!("cargo:rerun-if-env-changed=ASTERION_CONTROL_SOURCE_REVISION");
 println!("cargo:rustc-check-cfg=cfg(control_engineering_core)");
 println!("cargo:rustc-cfg=control_engineering_core");
 for name in ["HEAD","packed-refs","index"]{
  if let Ok(out)=std::process::Command::new("git").args(["rev-parse","--git-path",name]).current_dir(&root).output(){if out.status.success(){if let Ok(raw)=String::from_utf8(out.stdout){let p=std::path::PathBuf::from(raw.trim());let path=if p.is_absolute(){p}else{root.join(p)};if path.exists(){println!("cargo:rerun-if-changed={}",path.display());}}}}
 }
 if let Ok(out)=std::process::Command::new("git").args(["symbolic-ref","-q","HEAD"]).current_dir(&root).output(){if out.status.success(){if let Ok(name)=String::from_utf8(out.stdout){if let Ok(path)=std::process::Command::new("git").args(["rev-parse","--git-path",name.trim()]).current_dir(&root).output(){if path.status.success(){if let Ok(raw)=String::from_utf8(path.stdout){let p=std::path::PathBuf::from(raw.trim());let path=if p.is_absolute(){p}else{root.join(p)};if path.exists(){println!("cargo:rerun-if-changed={}",path.display());}}}}}}}
 let observed=std::process::Command::new("git").args(["rev-parse","HEAD"]).current_dir(&root).output().ok().filter(|v|v.status.success()).and_then(|v|String::from_utf8(v.stdout).ok()).map(|v|v.trim().to_owned());
 let supplied=std::env::var("ASTERION_CONTROL_SOURCE_REVISION").ok().filter(|v|!v.is_empty());
 if let (Some(a),Some(b))=(&observed,&supplied){assert_eq!(a,b,"engineering core source revision differs from Control root");}
 println!("cargo:rustc-env=CONTROL_BUILD_REVISION={}",observed.or(supplied).unwrap_or_else(||"unrecorded-export".into()));
}
