//! Host harness for exactly the same dispatch used by Android JNI.
use std::io::{self, BufRead, Write};
fn main() {
    let mut out=io::BufWriter::new(io::stdout().lock());
    for line in io::stdin().lock().lines() {
        match line {
            Ok(line) => {if writeln!(out,"{}",control_intelligence::invoke_json(&line)).and_then(|_|out.flush()).is_err(){break;}},
            Err(_) => break,
        }
    }
}
