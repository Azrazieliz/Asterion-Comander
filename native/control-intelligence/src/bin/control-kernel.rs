//! Host harness for exactly the same dispatch used by Android JNI.
use std::io::{self, BufRead, Write};
fn main() {
    let mut host=false;
    for arg in std::env::args().skip(1){
        if arg=="--host-continuation"&&!host{host=true;}else{eprintln!("usage: control-kernel [--host-continuation]");std::process::exit(2);}
    }
    let invoke=if host{control_intelligence::invoke_host_json}else{control_intelligence::invoke_json};
    let mut out=io::BufWriter::new(io::stdout().lock());
    for line in io::stdin().lock().lines() {
        match line {
            Ok(line) => {if writeln!(out,"{}",invoke(&line)).and_then(|_|out.flush()).is_err(){break;}},
            Err(_) => break,
        }
    }
}
