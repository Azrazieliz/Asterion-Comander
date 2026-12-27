//! Reopen acquired executable operations in the repository's ordinary typed
//! grammar. Historical observations reopen the old mechanism; their values
//! never become productions or examples for the new objective.
use super::*;
fn hex(s:&str)->bool{s.len()==64&&s.bytes().all(|b|b.is_ascii_hexdigit())}
fn identities(v:&Value,p:&mut BTreeSet<String>,depth:usize){if depth>10{return;}match v{
 Value::Object(o)=>for(k,v)in o{if matches!(k.as_str(),"sourceRoot"|"sourceId"|"sourceSha256"|"sha256"|"creationSource"|"sourceDependencies"|"originalSourceContentPins"|"derivedSkillSources"|"upstreamSourceContentPins"|"sourceContentLineage"|"originalIndependentWitnessSha256s"){collect_strings(v,p,0);}else if !matches!(k.as_str(),"program"|"sourceExamples"|"input"|"output"|"expected"|"text"){identities(v,p,depth+1);}},
 Value::Array(a)=>for v in a{identities(v,p,depth+1)},_=>{}}
}
fn collect_strings(v:&Value,p:&mut BTreeSet<String>,depth:usize){if depth>5{return;}match v{Value::String(s)=>{p.insert(s.clone());},Value::Array(a)=>for x in a{collect_strings(x,p,depth+1)},Value::Object(o)=>for x in o.values(){collect_strings(x,p,depth+1)},_=>{}}}
fn contract(v:&Value,depth:usize)->Option<Value>{if depth>32{return None;}let mut shape=match v["kind"].as_str()?{
 "integer"|"number"|"boolean"|"string"|"null"=>json!({"kind":v["kind"]}),
 "array"=>json!({"kind":"array","items":contract(v.get("item").or_else(||v.get("items"))?,depth+1)?}),
 "union"=>{let mut options=v["variants"].as_array()?.iter().map(|x|contract(x,depth+1)).collect::<Option<Vec<_>>>()?;options.sort_by_key(Value::to_string);options.dedup();if options.is_empty(){return None;}json!({"kind":"union","options":options})},
 "record"=>{let mut fields=serde_json::Map::new();let mut optional=Vec::new();for(k,x)in v["fields"].as_object()?{if x["optional"]==true{optional.push(k.clone());}fields.insert(k.clone(),contract(x,depth+1)?);}let mut record=json!({"kind":"record","fields":fields,"additional":false});if !optional.is_empty(){record["optionalFields"]=json!(optional);}record},_=>return None};
 if v["nullable"]==true&&shape["kind"]!="null"{shape=json!({"kind":"union","options":[shape,{"kind":"null"}]});}Some(shape)}
pub(super) fn acquire(q:&Value,input:&Value,output:&Value,capacity:usize,b:&mut Budget,c:&AtomicBool)->Result<(Vec<Donor>,Value),String>{
 let catalog=&q["liveProjectCompetenceCatalog"];
 if catalog["schema"]!="asterion.control.transient-qualified-project-competence-catalog/1"||catalog["externalEffectsAuthorized"]!=false||capacity==0{return Ok((vec![],Value::Null));}
 let mut current=BTreeSet::new();for key in ["sourceRoot","independentEvaluationDocument","actualProtectedIndependentSourceIdentity","sourceObservations","reviewedSourceRepositories","snapshot","actualUnifiedExperienceDeficiency"]{identities(&q[key],&mut current,0);}if let Some(root)=q["sourceRoot"].as_str(){current.insert(root.into());}if let Some(text)=q["objective"].as_str(){current.insert(asterion_store::persistence::hash(text.as_bytes()));}for f in q["snapshot"]["files"].as_array().into_iter().flatten(){if let Some(s)=f["source"].as_str(){current.insert(asterion_store::persistence::hash(s.as_bytes()));}}
 let mapping=json!({"inputRoles":input["fields"].as_object().into_iter().flatten().map(|(k,v)|json!({"fieldRole":k,"shape":v})).collect::<Vec<_>>(),"outputShape":output});
 let ranked=super::super::super::experience_kernel::rank_skills(&catalog["capsules"],&mapping);
 let required=q["actualRequiredRetainedExperienceDonorInventory"].as_array();let required_count=required.map(|a|a.iter().filter(|r|r["root"].as_str().is_some_and(|id|id.starts_with("retained-native-experience:"))).count());let admitted_capacity=required_count.unwrap_or(capacity);
 if admitted_capacity>capacity{return Err("E_RESOURCE: current grant cannot reopen all exact previously qualified experience ports".into());}
 let mut ds=vec![];let mut selected=serde_json::Map::new();let mut pins=vec![];
 for(name,_)in ranked{if ds.len()>=admitted_capacity{break;}let cap=&catalog["capsules"][&name];if super::super::super::native_skill::validate_capsule(cap).is_err(){continue;}let Some(identity)=catalog["capsulePins"].as_array().into_iter().flatten().find(|r|r["artifactDigest"]==cap["digest"]&&r["originResultPin"].as_str().is_some_and(hex)&&r["nativeCatalogAlias"].as_str().is_none_or(|alias|alias==name))else{continue;};
 let mut lineage=BTreeSet::new();identities(&cap["body"],&mut lineage,0);identities(identity,&mut lineage,0);if !lineage.is_disjoint(&current){continue;}let mut admitted=false;
 for stage in cap["body"]["stages"].as_array().into_iter().flatten(){if ds.len()>=admitted_capacity{break;}if !stage["originalEvidenceSources"].as_array().into_iter().flatten().any(|r|r["supportKind"]=="independent-assessment"&&r["sourceSha256"].as_str().is_some_and(hex)){continue;}
 let root=format!("retained-native-experience:{}:{}",cap["digest"].as_str().unwrap_or(""),stage["id"].as_str().unwrap_or(""));let symbol=format!("{}:{}",name,stage["id"].as_str().unwrap_or(""));
 if required.is_some_and(|a|!a.iter().any(|r|r["root"]==root&&r["port"]==symbol)){continue;}
 let Some(input_contract)=contract(&stage["inputShape"],0) else{continue;};let Some(args)=input_contract["fields"].as_object().filter(|x|!x.is_empty())else{continue;};let Some(return_shape)=contract(&stage["outputShape"],0)else{continue;};source_projection::matches_value_shape(&return_shape,&Value::Null)?;for ty in args.values(){source_projection::matches_value_shape(ty,&Value::Null)?;}let p=&stage["program"];analysis::pure_closed(p)?;
 let mut receipts=vec![];for row in stage["sourceExamples"].as_array().into_iter().flatten().take(3){let run=b.run(p,&row["input"],c)?;if run["output"]!=row["output"]{receipts.clear();break;}receipts.push(json!({"originalSourceRowDigest":row["sourceRowDigest"],"actualReopenedNativeReceipt":run["receipt"]}));}if receipts.len()<2{continue;}
 let pin=digest("control.target-source-program",p)?;if required.is_some_and(|a|!a.iter().any(|r|r["root"]==root&&r["port"]==symbol&&r["programDigest"]==pin)){return Err("E_INTEGRITY: exact previously qualified retained source program changed".into());}let(link,entry)=mechanism_linker::link(p,&format!("repository-native-experience:{root}:{symbol}"))?;
 let mut source_binding=json!({"actualRetainedCapsuleDigest":cap["digest"],"actualOriginalStage":stage["id"],"originalEvidenceSources":stage["originalEvidenceSources"],"inheritedOriginalSourceIdentities":lineage,"actualOriginalSourceContentPins":cap["body"]["originalSourceContentPins"],"actualReviewedProjectOriginResultPin":identity["originResultPin"],"actualPriorSourceReplay":receipts,"currentSemanticRoleBindingEstablished":false,"currentIndependentOutcomeEstablished":false,"externalEffectsAuthorized":false});
 if input_contract["optionalFields"].as_array().is_some_and(|a|!a.is_empty()){source_binding["actualOriginalWholeInputShape"]=input_contract.clone();}
 ds.push(Donor{root,symbol,language:"native-reviewed-experience".into(),program:p.clone(),names:args.iter().map(|(k,v)|(k.clone(),v.clone())).collect(),return_shape,source_binding,link,entry,pin});admitted=true;
 }if admitted{selected.insert(name,cap.clone());pins.push(identity.clone());}}
 if let Some(inventory)=required{if ds.len()!=admitted_capacity{return Err("E_EVIDENCE: exact previously qualified native experience source inventory is no longer available".into());}ds.sort_by_key(|d|inventory.iter().position(|r|r["root"]==d.root&&r["port"]==d.symbol).unwrap_or(usize::MAX));}
 let retained=if selected.is_empty(){Value::Null}else{json!({"schema":catalog["schema"],"externalEffectsAuthorized":false,"capsules":selected,"capsulePins":pins})};Ok((ds,retained))
}
