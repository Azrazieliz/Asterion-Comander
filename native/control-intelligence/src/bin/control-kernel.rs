//! Host harness for exactly the same dispatch used by Android JNI.
use std::io::{self, BufRead, Write};
fn main() {
    let mut host=false;
    let mut voice_host=false;
    let mut perception_host=false;
    let mut artifact_host=false;
    let mut acoustic_fit_host=false;
    for arg in std::env::args().skip(1){
        if host||voice_host||perception_host||artifact_host||acoustic_fit_host{
            eprintln!("choose only one host boundary");std::process::exit(2);
        }
        match arg.as_str(){
            "--host-continuation"=>host=true,"--voice-host"=>voice_host=true,
            "--perception-host"=>perception_host=true,"--artifact-host"=>artifact_host=true,
            "--acoustic-fit-host"=>acoustic_fit_host=true,
            _=>{eprintln!("usage: control-kernel [--host-continuation | --voice-host | --perception-host | --artifact-host | --acoustic-fit-host]");std::process::exit(2);}
        }
    }
    let invoke=if acoustic_fit_host{control_intelligence::invoke_acoustic_fit_host_json}else if artifact_host{control_intelligence::compatibility::invoke_artifact_host_json}else if perception_host{control_intelligence::invoke_perception_host_json}else if voice_host{control_intelligence::invoke_voice_host_json}else if host{control_intelligence::invoke_host_json}else{control_intelligence::invoke_json};
    let mut out=io::BufWriter::new(io::stdout().lock());
    for line in io::stdin().lock().lines() {
        match line {
            Ok(line) => {if writeln!(out,"{}",invoke(&line)).and_then(|_|out.flush()).is_err(){break;}},
            Err(_) => break,
        }
    }
}
