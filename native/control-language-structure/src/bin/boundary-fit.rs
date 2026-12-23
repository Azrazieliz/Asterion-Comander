use control_language_structure::boundary;
use serde_json::json;use std::{fs,sync::atomic::AtomicBool};
fn main(){if let Err(err)=run(){eprintln!("{err}");std::process::exit(1)}}
fn run()->Result<(),String>{let args=std::env::args().skip(1).collect::<Vec<_>>();if args.len()!=5{return Err("usage: boundary-fit train dev held candidate receipt".into())}
    let fit=fs::read_to_string(&args[0]).map_err(|e|e.to_string())?;let dev=fs::read_to_string(&args[1]).map_err(|e|e.to_string())?;let c=AtomicBool::new(false);
    let model=boundary::fit(&fit,&dev,"6b021622f3ab7902730f313fa5955a8b8cdd52b8",4,&c)?;
    boundary::write_gzip(&model,fs::File::create(&args[3]).map_err(|e|e.to_string())?)?;
    let held=fs::read_to_string(&args[2]).map_err(|e|e.to_string())?;let result=boundary::assess(&model,&fit,&dev,&held,&c)?;
    let demo="Investigate why the wrong status is returned. Develop the correction. Do not publish an incomplete application.";
    let report=json!({"assessment":result,"residentBytes":boundary::resident_bytes(&model),"segments":boundary::segments(&model,demo,&c)?,"modelRevision":model.revision});
    fs::write(&args[4],serde_json::to_vec_pretty(&report).map_err(|e|e.to_string())?).map_err(|e|e.to_string())?;println!("{report}");Ok(())
}
