use control_language_structure::{read_gzip,meaning};
use serde_json::{json,Value};use std::{fs,sync::atomic::AtomicBool};
fn main(){if let Err(err)=run(){eprintln!("{err}");std::process::exit(1)}}
fn run()->Result<(),String>{let args=std::env::args().skip(1).collect::<Vec<_>>();if args.len()!=4{return Err("usage: confirmed-fit structural-model original-bootstrap bank observations".into())}
    let structure=read_gzip(fs::File::open(&args[0]).map_err(|e|e.to_string())?,512<<20)?;
    let source:Value=serde_json::from_slice(&fs::read(&args[1]).map_err(|e|e.to_string())?).map_err(|e|e.to_string())?;
    let bank:meaning::Bank=serde_json::from_slice(&fs::read(&args[2]).map_err(|e|e.to_string())?).map_err(|e|e.to_string())?;
    let samples:Value=serde_json::from_slice(&fs::read(&args[3]).map_err(|e|e.to_string())?).map_err(|e|e.to_string())?;
    let language=&source["result"]["model"];let c=AtomicBool::new(false);let mut rows=vec![];let mut interpretations=vec![];
    for (i,sample)in samples.as_array().ok_or("source rows")?.iter().enumerate(){let original=sample["text"].as_str().ok_or("original")?;
        let interpreted=meaning::interpret(&structure,&bank,language,original,128<<20,&c)?;
        let target=&sample["meaning"];let matches=interpreted["jointHypotheses"].as_array().ok_or("joint hypotheses")?;
        interpretations.push(json!({"text":original,"hypotheses":matches}));
        if let Some(proof)=matches.iter().find(|row|row["meaningHypothesis"]==*target&&row["ownerReviewablePartial"]==true){
            rows.push(json!({"schema":"asterion.control.confirmed-source-semantic-observation/1","originalSource":format!("independent-fixture-source-{i}"),"confirmationSource":format!("independent-fixture-confirmation-{i}"),
                "originalText":original,"originalSha256":interpreted["structure"]["originalSha256"],"meaning":target,"hypothesis":proof,"structureRevision":structure.revision,
                "ownerMeaningConfirmed":true,"independentOriginalSurfaceReplay":false,"canonicalModelActivationAuthorized":false}));
        }
    }
    if rows.len()<5{return Err(format!("Only {} real original fixture readings were supported",rows.len()));}
    let first=meaning::fit_confirmed(&structure,&bank,language,&rows[..3],128<<20,&c)?;
    if first["assessment"]["independentTransferPassed"]!=true{return Err(format!("Initial independent transfer failed: {}",first["assessment"]));}
    let incumbent:meaning::Bank=serde_json::from_value(first["candidate"].clone()).map_err(|e|e.to_string())?;
    let repeated=meaning::fit_confirmed_continual(&structure,&bank,Some(&incumbent),language,&rows[..3],128<<20,&c)?;
    let one=meaning::fit_confirmed_continual(&structure,&bank,Some(&incumbent),language,&rows[..4],128<<20,&c)?;
    let next=meaning::fit_confirmed_continual(&structure,&bank,Some(&incumbent),language,&rows[..5],128<<20,&c)?;
    let protected=&first["assessment"]["heldSource"];
    if repeated["state"]!="awaiting-independent-evidence"||one["state"]!="awaiting-independent-evidence"{return Err("Previously fitted or held observations were reused as new evidence".into());}
    if next["assessment"]["fitSources"].as_array().is_some_and(|roots|roots.contains(protected))||next["assessment"]["priorIndependentAssessment"].as_array().is_none_or(|rows|!rows.iter().any(|r|r["source"]==*protected&&r["predecessorExact"]==true)){return Err(format!("Old held source was not independently retained: {next}"));}
    println!("{}",json!({"actualOriginalConfirmedFixtureRows":rows.len(),"initial":first["assessment"],"repeated":repeated,"oneNew":one,"continual":next["assessment"],"fixtureOnly":true}));Ok(())
}
