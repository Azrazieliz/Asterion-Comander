//! Infer native control flow for variable-bearing records and arrays. Complete
//! comparisons concern symbolic output recipes, not just pointwise values:
//! two unconstrained input fields can have identical representatives while
//! representing different unbounded values.
use super::{changed,recipes,source_types,synthesis,work,ratio,reduced};
use super::super::{discover_kind,Site};use super::super::super::{analysis,digest,nonempty,resident_bytes,rust_linker,source_symbolic_partition as symbolic,transfer_learning::Budget};
use serde_json::{json,Value};use std::sync::atomic::{AtomicBool,Ordering};
#[path="source_interface_transducer.rs"] mod inter;
fn load(snapshot:&Value,site:&Site,memory:u64,cancel:&AtomicBool)->Result<Value,String>{let v=rust_linker::import(snapshot,&site.path,&site.symbol,memory/3,cancel)?;
 if v["state"]!="linked"||v["binding"]["returnProjection"]!="json"||v["binding"]["parameters"]!=json!(site.parameters)||!v["program"]["functions"].as_object().is_some_and(|fs|fs.is_empty()){return Err("E_UNSUPPORTED: source transduction requires one original immutable JSON-returning source function with no hidden calls".into());}analysis::pure_closed(&v["program"])?;Ok(v)}
fn body(original:&Value,expr:&Value)->Value{let mut p=original["program"].clone();p["body"]=expr.clone();p}
fn guards(m:&recipes::Recipes,original:&Value,names:&[String],types:&[Value],cancel:&AtomicBool)->Result<(Vec<symbolic::Evidence>,Value),String>{
 let mut ev=vec![];for p in &m.predicates{ev.push(symbolic::admit(&body(original,p),names,types,cancel)?);}
 if ev.is_empty(){ev.push(symbolic::admit(&body(original,&json!({"op":"const","value":true})),names,types,cancel)?);}
 Ok((ev,body(original,&json!({"op":"array","items":m.predicates}))))}
fn selected(m:&recipes::Recipes,guard_program:&Value,input:&Value,budget:&mut Budget,cancel:&AtomicBool)->Result<usize,String>{
 let r=budget.run(guard_program,input,cancel)?;let flags=r["output"].as_array().ok_or("E_EVIDENCE: original source guard vector did not execute")?.iter().map(|v|v.as_bool().ok_or("E_TYPE: source guard did not return Boolean")).collect::<Result<Vec<_>,_>>()?;m.select(&flags)
}
struct Prepared{source:Value,m:recipes::Recipes,ev:Vec<symbolic::Evidence>,guard:Value,types:Vec<Value>}
fn prepare(snapshot:&Value,site:&Site,q:&Value,budget:&mut Budget,cancel:&AtomicBool)->Result<Prepared,String>{let source=load(snapshot,site,q["grant"]["memoryBytes"].as_u64().unwrap_or(128<<20),cancel)?;let types=source_types(&source,&site.parameters)?;let m=recipes::extract(&source["program"],&site.parameters,&q["grant"],cancel)?;budget.spend(1,m.discovery_work)?;let(ev,guard)=guards(&m,&source,&site.parameters,&types,cancel)?;Ok(Prepared{source,m,ev,guard,types})}
fn domain(ev:&[symbolic::Evidence],q:&Value,cancel:&AtomicBool)->Result<Value,String>{symbolic::domain(ev,q["grant"]["maxSymbolicCells"].as_u64().unwrap_or(512).min(4096)as usize,q["grant"]["memoryBytes"].as_u64().unwrap_or(128<<20),cancel)}
fn witnesses(d:&Value)->Result<&Vec<Value>,String>{d["actualPositionalCellWitnesses"].as_array().ok_or_else(||"E_SCOPE: source result guard domain witnesses".to_owned())}
fn input(site:&Site,w:&Value)->Result<(Value,Vec<Value>),String>{let args=w["representatives"].as_array().filter(|v|v.len()==site.parameters.len()).ok_or("E_EVIDENCE: source return witness formal extent")?;Ok((Value::Object(site.parameters.iter().cloned().zip(args.iter().cloned()).collect()),args.clone()))}
fn evidence(old:&Prepared,gen:&Prepared,site:&Site,q:&Value,budget:&mut Budget,cancel:&AtomicBool)->Result<Value,String>{
 if old.types!=gen.types||old.source["binding"]["originalDeclaredValueSignature"]!=gen.source["binding"]["originalDeclaredValueSignature"]{return Err("E_EVIDENCE: source symbolic transduction changed its original interface".into());}
 let mut union=old.ev.clone();union.extend(gen.ev.iter().cloned());let d=domain(&union,q,cancel)?;let cells=witnesses(&d)?;let(mut before,mut after)=((0u64,0u64),(0u64,0u64));let mut witness_records=vec![];
 for (i,w) in cells.iter().enumerate(){let(inp,args)=input(site,w)?;let oc=selected(&old.m,&old.guard,&inp,budget,cancel)?;let nc=selected(&gen.m,&gen.guard,&inp,budget,cancel)?;let orig=&old.m.recipes[oc];let revised=&gen.m.recipes[nc];
    let actual=budget.run(&old.source["program"],&inp,cancel)?;let generated=budget.run(&gen.source["program"],&inp,cancel)?;let oa=recipes::actual(orig,&args)?;let na=recipes::actual(revised,&args)?;
    if actual["output"]!=oa||generated["output"]!=na{return Err("E_EVIDENCE: symbolic projection reconstruction disagreed with real executed source output".into());}
    if orig!=revised{return Ok(json!({"state":"source-transducer-projected-output-not-equivalent","cellIndex":i,"originalRecipe":orig,"candidateRecipe":revised,"sameConcreteWitnessValue":oa==na,"witnessInputs":inp,"differentPayloadProvenanceNotHiddenByEqualWitness":oa==na,"noEquivalenceClaim":true,"publicationAuthorized":false}));}
    let o=work(&actual)?;let n=work(&generated)?;before.0+=o.0;before.1+=o.1;after.0+=n.0;after.1+=n.1;
    witness_records.push(json!({"cellIndex":i,"originalRecipeId":oc,"revisedRecipeId":nc,"actualOutput":oa}));
 }
 Ok(json!({"state":"source-transducer-symbolic-output-equivalence-qualified","completeTypedGuardDomain":d,"completeSourceGuardCells":cells.len(),"actualMatchedOutputRecipesAndWitnesses":witness_records,"originalSymbolicOutputRecipes":old.m.recipes,"revisedSymbolicOutputRecipes":gen.m.recipes,"actualNativeStepsBefore":before.0,"actualNativeStepsAfter":after.0,"actualNativePrimitiveWorkBefore":before.1,"actualNativePrimitiveWorkAfter":after.1,"actualNoRegressionInEitherNativeMetricAndStrictImprovement":reduced(before,after),"dynamicOutputProvenancePreservedEverywhereWithinEachGuardCell":true,"outputNeedNotBeConstantWithinARegion":true,"activationAuthorized":false,"publicationAuthorized":false}))
}
fn options(snapshot:&Value,q:&Value,cancel:&AtomicBool)->Result<Vec<Site>,String>{let memory=q["grant"]["memoryBytes"].as_u64().unwrap_or(128<<20);if resident_bytes(q)?.saturating_mul(4)>memory{return Err("E_RESOURCE: native symbolic output source workspace".into());}Ok(discover_kind(snapshot,memory,true,24,true,cancel)?.into_iter().flatten().collect())}
pub(in super::super::super) fn learn(q:&Value,cancel:&AtomicBool)->Result<Value,String>{
 let baseline=&q["snapshot"];let sites=options(baseline,q,cancel)?;let count=sites.len();let mut budget=Budget::new(q)?;let mut observations=vec![];let mut best=None::<((u64,u64),Value)>;
 for site in sites.into_iter().take(q["grant"]["maxOriginalRoots"].as_u64().unwrap_or(24).min(256)as usize){if cancel.load(Ordering::Acquire){return Err("E_CANCELLED: native source symbolic output invention".into());}
  let trial=(||->Result<(),String>{let linked=rust_linker::import(baseline,&site.path,&site.symbol,q["grant"]["memoryBytes"].as_u64().unwrap_or(128<<20)/4,cancel)?;
   if linked["program"]["functions"].as_object().is_some_and(|fs|!fs.is_empty()){let(wins,report)=inter::infer(baseline,&site,q,&mut budget,cancel)?;for(sc,result)in wins{if best.as_ref().is_none_or(|(s,_)|sc>*s){best=Some((sc,result));}}observations.push(report);return Ok(());}
   let old=prepare(baseline,&site,q,&mut budget,cancel)?;if old.m.recipes.len()<2{return Err("E_UNSUPPORTED: original source has no distinct symbolic output recipes to infer".into());}
   let d=domain(&old.ev,q,cancel)?;let ws=witnesses(&d)?;let mut labels=vec![];let mut used=std::collections::BTreeSet::new();
   for w in ws{let(i,args)=input(&site,w)?;let id=selected(&old.m,&old.guard,&i,&mut budget,cancel)?;let result=budget.run(&old.source["program"],&i,cancel)?;if result["output"]!=recipes::actual(&old.m.recipes[id],&args)?{return Err("E_EVIDENCE: original source does not realize its inferred symbolic output recipe".into());}labels.push(id);used.insert(id);}
   if used.len()<2{return Err("E_EVIDENCE: only one executable output recipe over the complete source guard domain".into());}
   let terminals=old.m.recipes.iter().map(|r|recipes::render_json(r,&site.parameters)).collect::<Result<Vec<_>,_>>()?;
   let remaining=q["grant"]["primitiveWork"].as_u64().unwrap_or(10000000).saturating_sub(budget.receipt()["nativePrimitiveWork"].as_u64().unwrap_or(0));let mut grant=q["grant"].clone();grant["maxDecisionSearchWork"]=json!(remaining.min(grant["maxDecisionSearchWork"].as_u64().unwrap_or(1500000)));
   let(models,cost)=synthesis::transducers(&d,&labels,&site.parameters,&terminals,&json!({"grant":grant}),cancel)?;budget.spend(1,cost)?;
   let entry=json!({"language":"rust","path":site.path,"symbol":site.symbol});let mut alternatives=vec![];
   for model in models{let inferred=nonempty(&model,"nativeSynthesizedRustBody")?;let(next,candidate)=changed(baseline,&site,&inferred)?;let revised_site=Site{end:site.start+inferred.len(),..site.clone()};let gen=prepare(&next,&revised_site,q,&mut budget,cancel)?;let proof=evidence(&old,&gen,&site,q,&mut budget,cancel)?;
    alternatives.push(json!({"candidateDigest":digest("control.engineering.symbolic-output-source-candidate",&candidate)?,"verification":proof["state"],"nativeWorkImprovement":proof["actualNoRegressionInEitherNativeMetricAndStrictImprovement"]}));
    if proof["state"]!="source-transducer-symbolic-output-equivalence-qualified"||proof["actualNoRegressionInEitherNativeMetricAndStrictImprovement"]!=true{continue;}
    let score=(ratio(proof["actualNativePrimitiveWorkBefore"].as_u64().unwrap(),proof["actualNativePrimitiveWorkAfter"].as_u64().unwrap()),ratio(proof["actualNativeStepsBefore"].as_u64().unwrap(),proof["actualNativeStepsAfter"].as_u64().unwrap()));
    if best.as_ref().is_none_or(|(s,_)|score>*s){let winner=json!({"sourceEntry":entry,"originalParameters":site.parameters,"originalFormalTypes":old.types,"candidate":candidate,"actualBehaviorInferredDecisionProgram":model,"completeSymbolicOutputVerification":proof,"algorithmDerivedFromOriginalGuardedBehaviorNotSourceTransplantation":true});budget.memory(&winner)?;best=Some((score,winner));}
   }observations.push(json!({"entry":entry,"originalReachableOutputRecipes":used.len(),"originalCells":ws.len(),"actualComparedAlgorithms":alternatives}));Ok(())})();
  if let Err(e)=trial{if e.starts_with("E_CANCELLED")||e.contains("exhausted grant")||e.contains("exceeded grant"){return Err(e);}observations.push(json!({"path":site.path,"symbol":site.symbol,"unqualified":e}));}
 }
 let winner=best.map(|(_,v)|v);Ok(json!({"schema":"asterion.control.independently-derived-source-output-transducer/1","state":if winner.is_some(){"native-independently-derived-symbolic-output-source-transducer-qualified"}else{"native-no-independently-derived-symbolic-output-improvement-qualified"},"qualifiedSourceTransducer":winner,"actualOriginalSourceCandidatesDiscovered":count,"actualSourceInvestigations":observations,"ownerProvidedEntryOrOutputExamples":false,"improvementScope":"actual native work/steps over all equally weighted guard cells; not a wall-clock or distributional speedup","publicationAuthorized":false,"activationAuthorized":false,"receipt":budget.receipt()}))
}
pub(in super::super::super) fn verify(q:&Value,cancel:&AtomicBool)->Result<Value,String>{let base=&q["snapshot"];let entry=&q["sourceEntry"];let path=nonempty(entry,"path")?;let symbol=nonempty(entry,"symbol")?;let site=options(base,q,cancel)?.into_iter().find(|s|s.path==path&&s.symbol==symbol).ok_or("E_SCOPE: frozen transducer source entry absent from original inventory")?;let inferred=nonempty(q,"candidateBody")?;if inferred.len()>131072{return Err("E_RESOURCE: submitted source candidate body exceeds verifier bound".into());}let mut b=Budget::new(q)?;
 let linked=rust_linker::import(base,&site.path,&site.symbol,q["grant"]["memoryBytes"].as_u64().unwrap_or(128<<20)/4,cancel)?;if linked["program"]["functions"].as_object().is_some_and(|fs|!fs.is_empty()){return inter::verify(base,&site,q,&mut b,cancel);}
 let old=prepare(base,&site,q,&mut b,cancel)?;let(next,candidate)=changed(base,&site,&inferred)?;let update=Site{end:site.start+inferred.len(),..site.clone()};let new=prepare(&next,&update,q,&mut b,cancel)?;let mut proof=evidence(&old,&new,&site,q,&mut b,cancel)?;proof["candidateDigest"]=json!(digest("control.engineering.symbolic-output-source-candidate",&candidate)?);proof["receipt"]=b.receipt();Ok(proof)}
