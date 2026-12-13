//! Host harness for exactly the same dispatch used by Android JNI.
use std::io::{self, BufRead, Write};
fn main() {
    let mut host=false;
    let mut voice_host=false;
    let mut perception_host=false;
    for arg in std::env::args().skip(1){
        if arg=="--host-continuation"&&!host&&!voice_host&&!perception_host{host=true;}
        else if arg=="--voice-host"&&!voice_host&&!host&&!perception_host{voice_host=true;}
        else if arg=="--perception-host"&&!perception_host&&!host&&!voice_host{perception_host=true;}
        else{eprintln!("usage: control-kernel [--host-continuation | --voice-host | --perception-host]");std::process::exit(2);}
    }
    let invoke=if perception_host{control_intelligence::invoke_perception_host_json}else if voice_host{control_intelligence::invoke_voice_host_json}else if host{control_intelligence::invoke_host_json}else{control_intelligence::invoke_json};
    let mut out=io::BufWriter::new(io::stdout().lock());
    for line in io::stdin().lock().lines() {
        match line {
            Ok(line) => {if writeln!(out,"{}",invoke(&line)).and_then(|_|out.flush()).is_err(){break;}},
            Err(_) => break,
        }
    }
}
