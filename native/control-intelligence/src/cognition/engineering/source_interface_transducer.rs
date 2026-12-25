//! Prove a new caller for arbitrary independent total Boolean answers from
//! its unchanged owned interfaces, then measure the *actual* linked programs
//! under their current dependency implementations. Never count hypothetical
//! interface evaluations as observed source-program speedups.
use super::{body,domain,evidence,guards,input,selected,witnesses,Prepared};
use super::super::{calls,changed,recipes,source_types,synthesis,work,ratio,reduced};use super::super::super::Site;
use super::super::super::super::{analysis,digest,nonempty,resident_bytes,rust_linker,transfer_learning::Budget};
use serde_json::{json,Value};use std::collections::BTreeSet;use std::sync::atomic::AtomicBool;
fn prepared(raw:&Value,p:&Value,ns:&[String],ts:&[Value],q:&Value,budget:&mut Budget,cancel:&AtomicBool)->Result<Prepared,String>{
 let src=json!({"program":p,"binding":raw["binding"]});analysis::pure_closed(p)?;let m=recipes::extract(p,ns,&q["grant"],cancel)?;budget.spend(1,m.discovery_work)?;let(ev,guard)=guards(&m,&src,ns,ts,cancel)?;Ok(Prepared{source:src,m,ev,guard,types:ts.to_vec()})
}
struct Pair{raw:Value,lift:calls::Lift,abstracted:Prepared,concrete:Prepared}
fn pair(snap:&Value,site:&Site,q:&Value,budget:&mut Budget,cancel:&AtomicBool)->Result<Pair,String>{
 let raw=rust_linker::import(snap,&site.path,&site.symbol,q["grant"]["memoryBytes"].as_u64().unwrap_or(128<<20)/4,cancel)?;
 if raw["state"]!="linked"||raw["binding"]["returnProjection"]!="json"{return Err("E_SCOPE: original dependent JSON source closure did not link".into());}analysis::pure_closed(&raw["program"])?;
 let lift=calls::lift(snap,&raw,site,q,budget,cancel)?;let abstracted=prepared(&raw,&lift.abstracted,&lift.names,&lift.types,q,budget,cancel)?;
 let concrete=prepared(&raw,&lift.concrete,&site.parameters,&source_types(&raw,&site.parameters)?,q,budget,cancel)?;Ok(Pair{raw,lift,abstracted,concrete})
}
fn verification(old:&Pair,new:&Pair,site:&Site,q:&Value,budget:&mut Budget,cancel:&AtomicBool)->Result<Value,String>{
 if old.lift.names!=new.lift.names||old.lift.types!=new.lift.types||old.lift.applications!=new.lift.applications{return Ok(json!({"state":"source-transducer-original-call-interfaces-changed","originalApplications":old.lift.applications,"revisedApplications":new.lift.applications,"equivalenceEstablished":false,"publicationAuthorized":false}));}
 let abstract_site=Site{parameters:old.lift.names.clone(),..site.clone()};let hypothetical=evidence(&old.abstracted,&new.abstracted,&abstract_site,q,budget,cancel)?;
 if hypothetical["state"]!="source-transducer-symbolic-output-equivalence-qualified"{let mut f=hypothetical;f["comparisonScope"]=json!("all independent possible original callee outcomes, not only the current implementation");return Ok(f);}
 let mut ev=old.concrete.ev.clone();ev.extend(new.concrete.ev.iter().cloned());let guard_domain=domain(&ev,q,cancel)?;let ws=witnesses(&guard_domain)?;let(mut before,mut after)=((0u64,0u64),(0u64,0u64));let mut rows=vec![];
 for(i,v)in ws.iter().enumerate(){let(inp,args)=input(site,v)?;let oc=selected(&old.concrete.m,&old.concrete.guard,&inp,budget,cancel)?;let nc=selected(&new.concrete.m,&new.concrete.guard,&inp,budget,cancel)?;
   let o=budget.run(&old.raw["program"],&inp,cancel)?;let n=budget.run(&new.raw["program"],&inp,cancel)?;
   if o["output"]!=n["output"]||o["output"]!=recipes::actual(&old.concrete.m.recipes[oc],&args)?||n["output"]!=recipes::actual(&new.concrete.m.recipes[nc],&args)?{return Err("E_EVIDENCE: actual linked caller does not agree with its composed source guard domain".into());}
   let ow=work(&o)?;let nw=work(&n)?;before.0+=ow.0;before.1+=ow.1;after.0+=nw.0;after.1+=nw.1;
   rows.push(json!({"cellIndex":i,"originalRecipeId":oc,"revisedRecipeId":nc,"actualOutput":o["output"]}));}
 Ok(json!({"state":"source-transducer-symbolic-output-equivalence-qualified","completeTypedGuardDomain":guard_domain,"completeSourceGuardCells":ws.len(),"actualMatchedOutputRecipesAndWitnesses":rows,
 "originalSymbolicOutputRecipes":old.concrete.m.recipes,"revisedSymbolicOutputRecipes":new.concrete.m.recipes,
 "actualNativeStepsBefore":before.0,"actualNativeStepsAfter":after.0,"actualNativePrimitiveWorkBefore":before.1,"actualNativePrimitiveWorkAfter":after.1,"actualNoRegressionInEitherNativeMetricAndStrictImprovement":reduced(before,after),
 "dynamicOutputProvenancePreservedEverywhereWithinEachGuardCell":true,"outputNeedNotBeConstantWithinARegion":true,"allDistinctOriginalSourceCallApplicationsPreserved":true,
 "originalAndRevisedSourceCallApplications":old.lift.applications,"actualInterfaceParametricProof":{"completeHypotheticalCallerCells":hypothetical["completeSourceGuardCells"],"proofFormals":old.lift.names,"completeHypotheticalGuardDomain":hypothetical["completeTypedGuardDomain"],"matchedSymbolicRecipes":hypothetical["actualMatchedOutputRecipesAndWitnesses"],"permitsAllIndependentBooleanAnswersForPreservedPureTotalApplications":true,"hypotheticalResultsAreNotActualCalleeMeasurements":true},
 "sourceCostMeasuredOnRealLinkedProgramsNotSurrogates":true,"publicationAuthorized":false,"activationAuthorized":false}))
}
pub(super) fn infer(base:&Value,site:&Site,q:&Value,budget:&mut Budget,cancel:&AtomicBool)->Result<(Vec<((u64,u64),Value)>,Value),String>{
 let old=pair(base,site,q,budget,cancel)?;let p=&old.abstracted;let abs_site=Site{parameters:old.lift.names.clone(),..site.clone()};let d=domain(&p.ev,q,cancel)?;let mut labels=vec![];let mut used=BTreeSet::new();
 for w in witnesses(&d)?{let(i,args)=input(&abs_site,w)?;let k=selected(&p.m,&p.guard,&i,budget,cancel)?;let observed=budget.run(&p.source["program"],&i,cancel)?;if observed["output"]!=recipes::actual(&p.m.recipes[k],&args)?{return Err("E_EVIDENCE: hypothetical caller source result not reconstructed from output origins".into());}labels.push(k);used.insert(k);}
 if used.len()<2{return Err("E_EVIDENCE: dependent source caller has only one possible qualified output recipe".into());}let terminals=p.m.recipes.iter().map(|r|recipes::render_json(r,&old.lift.rust_names)).collect::<Result<Vec<_>,_>>()?;
 let remaining=q["grant"]["primitiveWork"].as_u64().unwrap_or(10000000).saturating_sub(budget.receipt()["nativePrimitiveWork"].as_u64().unwrap_or(0));let mut grant=q["grant"].clone();grant["maxDecisionSearchWork"]=json!(remaining.min(grant["maxDecisionSearchWork"].as_u64().unwrap_or(1500000)));
 let(models,search_work)=synthesis::transducers(&d,&labels,&old.lift.rust_names,&terminals,&json!({"grant":grant,"actualSourceFormalPredicateCosts":old.lift.weights}),cancel)?;budget.spend(1,search_work)?;
 let entry=json!({"language":"rust","path":site.path,"symbol":site.symbol});let mut all=vec![];let mut winners=vec![];
 for model in models{let inferred=nonempty(&model,"nativeSynthesizedRustBody")?;let(next,candidate)=changed(base,site,&inferred)?;let new_site=Site{end:site.start+inferred.len(),..site.clone()};let new=pair(&next,&new_site,q,budget,cancel)?;let proof=verification(&old,&new,site,q,budget,cancel)?;
  all.push(json!({"candidateDigest":digest("control.engineering.interface-parametric-source-algorithm",&candidate)?,"verification":proof["state"],"nativeWorkImprovement":proof["actualNoRegressionInEitherNativeMetricAndStrictImprovement"]}));
  if proof["state"]!="source-transducer-symbolic-output-equivalence-qualified"||proof["actualNoRegressionInEitherNativeMetricAndStrictImprovement"]!=true{continue;}
  let score=(ratio(proof["actualNativePrimitiveWorkBefore"].as_u64().unwrap(),proof["actualNativePrimitiveWorkAfter"].as_u64().unwrap()),ratio(proof["actualNativeStepsBefore"].as_u64().unwrap(),proof["actualNativeStepsAfter"].as_u64().unwrap()));
  let r=json!({"sourceEntry":entry,"originalParameters":site.parameters,"originalFormalTypes":old.concrete.types,"candidate":candidate,"actualBehaviorInferredDecisionProgram":model,"completeSymbolicOutputVerification":proof,"algorithmDerivedFromOriginalGuardedBehaviorNotSourceTransplantation":true,"sourceInterfacesPreservedNotSpecializedAway":true});budget.memory(&r)?;winners.push((score,r));
 }
 Ok((winners,json!({"entry":entry,"independentSourceCallApplications":old.lift.applications.len(),"originalReachableOutputRecipes":used.len(),"originalAbstractCallerCells":labels.len(),"actualComparedAlgorithms":all})))
}
pub(super) fn verify(base:&Value,site:&Site,q:&Value,budget:&mut Budget,cancel:&AtomicBool)->Result<Value,String>{
 let inferred=nonempty(q,"candidateBody")?;let old=pair(base,site,q,budget,cancel)?;let(next,candidate)=changed(base,site,&inferred)?;let revised=Site{end:site.start+inferred.len(),..site.clone()};let new=pair(&next,&revised,q,budget,cancel)?;let mut proof=verification(&old,&new,site,q,budget,cancel)?;proof["candidateDigest"]=json!(digest("control.engineering.interface-parametric-source-algorithm",&candidate)?);proof["receipt"]=budget.receipt();Ok(proof)
}
