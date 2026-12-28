// Owned engineering source compiles under its own actual input dependency
// graph. The exact full Control revision is supplied by the owning runtime,
// never by a user request, so unrelated root edits need not recompile it.
fn main(){
 println!("cargo:rustc-check-cfg=cfg(control_engineering_core)");
 println!("cargo:rustc-cfg=control_engineering_core");
 println!("cargo:rerun-if-changed=build.rs");
}
