//! Turn an objective-derived multi-skill DAG into an independently tested
//! portable skill. Original execution values never become learned defaults;
//! interfaces derive from actual retained capsules and reviewed graph edges.
use serde_json::{json,Value};
use std::collections::{BTreeMap,BTreeSet};
use std::sync::atomic::{AtomicBool,Ordering};
use super::{native_skill,goal_workflow_discovery};
type R<T>=Result<T,String>;
#[path="goal_composite_harvest.rs"]mod harvest;
fn sha(s:&str)->String{asterion_store::persistence::hash(s.as_bytes())}
fn st<'a>(v:&'a Value,k:&str)->R<&'a str>{v[k].as_str().filter(|s|!s.is_empty()).ok_or_else(||format!("E_TYPE: composite skill {k}"))}
fn stop(c:&AtomicBool)->R<()>{if c.load(Ordering::Acquire){Err("E_CANCELLED: composite skill acquisition".into())}else{Ok(())}}
fn parts(ptr:&str)->R<(&str,&str)>{
    let s=ptr.strip_prefix('/').ok_or("E_TYPE: original capsule stage pointer")?;
    let (stage,p)=s.split_once('/').unwrap_or((s,""));
    let rest=if p.is_empty(){""}else{&s[stage.len()..]};
    if !stage.starts_with("step")||stage[4..].parse::<usize>().is_err(){return Err("E_TYPE: original capsule stage pointer".into());}
    Ok((stage,rest))
}
fn canon(s:&str)->String{s.chars().filter(|c|c.is_alphanumeric()).flat_map(char::to_lowercase).collect()}
fn insert(v:&mut Value,p:&str,x:Value)->R<()>{
    let mut dst=v;
    let mut it=p.strip_prefix('/').ok_or("E_TYPE: composed input pointer")?.split('/').peekable();
    while let Some(part)=it.next(){
        let key=part.replace("~1","/").replace("~0","~");
        let m=dst.as_object_mut().ok_or("E_TYPE: composed input parent")?;
        if it.peek().is_none(){
            if m.insert(key,x).is_some(){return Err("E_SCOPE: duplicate composed input mapping".into());}return Ok(());
        }
        dst=m.entry(key).or_insert_with(||json!({}));
    }
    Err("E_TYPE: empty composed input pointer".into())
}
fn compatible(v:&Value,s:&Value)->bool{
    if v.is_null(){return s["nullable"]==true||s["kind"]=="null";}
    match s["kind"].as_str(){
        Some("integer")=>v.is_i64(),Some("number")=>v.is_number(),Some("boolean")=>v.is_boolean(),Some("string")=>v.is_string(),
        Some("array")=>v.as_array().is_some_and(|a|a.iter().all(|v|compatible(v,&s["item"]))),
        Some("record")=>v.as_object().is_some_and(|m|s["fields"].as_object().is_some_and(|f|f.iter().all(|(k,s)|m.get(k).map(|v|compatible(v,s)).unwrap_or(s["optional"]==true)))),
        _=>false
    }
}
fn compose(q:&Value,c:&AtomicBool,pure_study:bool)->R<(Value,String,BTreeSet<String>)>{
    let d=&q["goalDraft"];let b=&d["body"];let objective=st(b,"originalObjective")?;
    if d["digest"]!=sha(&b.to_string())||b["status"]!="review-source-derived-workflow"||
        b["externalEffectsAuthorized"]!=false||q["reviewedGoalDraftDigest"]!=d["digest"]||
        (!pure_study&&q["originalObjectiveConstraintsReviewed"]!=true){return Err("E_SCOPE: exact source-derived graph and original objective review required".into());}
    if pure_study{
        // A pure locally evaluated candidate is not an owner-reviewed
        // operational graph. Unrepresented literal constraints still need
        // independent review and cannot be bypassed by autonomous discovery.
        let critical=b["independentOriginalObjectiveCoverageReview"]["candidateUnrepresentedModifierSignals"].as_array().into_iter().flatten()
            .any(|m|m["negativePolaritySignal"]==true||m["quantitySignal"]==true);
        if critical||b["sharedObjectiveAnalysis"]["constraintClauses"].as_array().is_some_and(|a|!a.is_empty()){
            return Err("E_SCOPE: original goal constraints require separate review before candidate study".into());
        }
    }
    let mut nodes=BTreeMap::new();let mut caps=Vec::new();let mut roots=BTreeSet::new();let mut offset=0usize;
    for n in b["nodes"].as_array().ok_or("E_TYPE: source-derived goal graph")?{
        stop(c)?;let id=st(n,"id")?;let cap=q["skills"].get(st(n,"capabilityId")?).ok_or("E_SCOPE: retained original skill not available")?;
        native_skill::validate_capsule(cap)?;
        if n["capabilityDigest"]!=cap["digest"]||nodes.insert(id,(caps.len()+1,offset)).is_some(){return Err("E_INTEGRITY: original graph skill identity changed".into());}
        let stages=cap["body"]["stages"].as_array().unwrap();
        for r in stages.iter().filter_map(|s|s["sourceRoot"].as_str()){roots.insert(r.into());}
        roots.insert(st(&cap["body"],"creationSource")?.into());
        roots.extend(cap["body"]["derivedSkillSources"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned));
        roots.extend(stages.iter().flat_map(|s|s["originalEvidenceSources"].as_array().into_iter().flatten()).filter_map(|r|r["sourceId"].as_str()).map(str::to_owned));
        offset+=stages.len();caps.push(cap.clone());
    }
    for r in b["inputBindings"].as_array().into_iter().flatten().filter_map(|r|r["source"]["sourceId"].as_str()){roots.insert(r.into());}
    let mut links=Vec::new();
    for l in b["links"].as_array().ok_or("E_TYPE: original graph edges")?{
        let (from,_)=nodes.get(st(l,"fromNode")?).ok_or("E_INTEGRITY: original graph producer absent")?;
        let (to,_)=nodes.get(st(l,"toNode")?).ok_or("E_INTEGRITY: original graph consumer absent")?;
        let (a,ap)=parts(st(l,"fromPath")?)?;let (z,zp)=parts(st(l,"toPath")?)?;
        links.push(json!({"fromStage":format!("skill{from}:{a}"),"fromPath":ap,"toStage":format!("skill{to}:{z}"),"toPath":zp}));
    }
    let outcome=&b["selectedGoal"];let (_,offset)=nodes.get(st(outcome,"node")?).ok_or("E_INTEGRITY: original selected output absent")?;
    let (stage,remaining)=parts(st(outcome,"outputPath")?)?;
    let i=stage[4..].parse::<usize>().map_err(|_|"E_TYPE: original goal output stage")?;
    let result_path=format!("/step{}{remaining}",offset+i);
    // A one-node original graph can be independently evaluated as the
    // whole goal without pretending a new multi-stage composition exists.
    if pure_study&&caps.len()==1&&links.is_empty(){return Ok((caps.remove(0),st(outcome,"outputPath")?.to_owned(),roots));}
    let digest=st(d,"digest")?;
    let result=native_skill::compose(&json!({"name":format!("goal-composition-{}",&digest[..16]),"objective":objective,
        "sourceRoot":format!("objective-derived-composition:{digest}"),"capsules":caps,"links":links,
        "inferMatchingPorts":false,"grant":q["grant"]}),c)?;
    if result["state"]!="native-computation-skill-created"{return Err("E_EVIDENCE: original graph cannot instantiate portable composition".into());}
    Ok((result["capsule"].clone(),result_path,roots))
}
fn collect_tables(v:&Value,path:&str,out:&mut Vec<(String,Vec<Value>)>,depth:u8,c:&AtomicBool)->R<()>{
    stop(c)?;if depth>10||out.len()>64{return Err("E_RESOURCE: original composite assessment tables".into());}
    if let Some(rows)=v.as_array(){
        if (2..=128).contains(&rows.len())&&rows.iter().all(Value::is_object){out.push((path.to_owned(),rows.clone()));}
    }else if let Some(m)=v.as_object(){for(k,v)in m{collect_tables(v,&format!("{path}/{}",k.replace('~',"~0").replace('/',"~1")),out,depth+1,c)?;}}
    Ok(())
}
#[derive(Clone)]
struct SourceField { pointer:String, leaf:String, ancestry:Vec<String> }
/// Enumerate original nested record roles; arrays remain a single typed
/// collection rather than allowing arbitrary cross-item splicing. The shape
/// check uses all rows but never outcome equality or prediction accuracy.
fn fields(rows:&[Value],shape:&Value,c:&AtomicBool)->R<Vec<SourceField>>{
 fn walk(v:&Value,p:&str,ancestry:&[String],depth:usize,out:&mut Vec<SourceField>,c:&AtomicBool)->R<()>{
  stop(c)?;if depth>10||out.len()>512{return Err("E_RESOURCE: original assessment nested role extent".into());}
  if !p.is_empty(){out.push(SourceField{pointer:p.to_owned(),leaf:ancestry.last().cloned().unwrap_or_default(),ancestry:ancestry.to_vec()});}
  if let Some(fields)=v.as_object(){for(k,v)in fields{let mut nested=ancestry.to_vec();nested.push(k.clone());walk(v,&format!("{p}/{}",k.replace('~',"~0").replace('/',"~1")),&nested,depth+1,out,c)?;}}
  Ok(())
 }
 let mut candidates=Vec::new();walk(&rows[0],"",&[],0,&mut candidates,c)?;
 candidates.retain(|f|rows.iter().all(|r|r.pointer(&f.pointer).is_some_and(|v|compatible(v,shape))));Ok(candidates)
}
fn overlaps(a:&str,b:&str)->bool{a==b||a.strip_prefix(b).is_some_and(|p|p.starts_with('/'))||b.strip_prefix(a).is_some_and(|p|p.starts_with('/'))}
fn role_evidence(port:&str,field:&SourceField)->(usize,&'static str){
 let path=port.split('/').filter(|p|!p.is_empty()).map(|p|canon(&p.replace("~1","/").replace("~0","~"))).collect::<Vec<_>>();
 let source=field.ancestry.iter().map(|p|canon(p)).collect::<Vec<_>>();
 let suffix=path.iter().rev().zip(source.iter().rev()).take_while(|(a,b)|a==b).count();
 if suffix>=2{(100+suffix*20,"exact-nested-role-and-type")}else if suffix==1{(100,"exact-label-and-type")}else{(0,"typed-role-alternative")}
}
fn seal(v:&Value)->Value{json!({"body":v,"digest":sha(&v.to_string())})}
pub(super) fn acquire(q:&Value,c:&AtomicBool)->R<Value>{acquire_inner(q,c,false)}
/// Internal pure study qualification path. This is intentionally not an
/// external operation or an authorization to retain/activate a candidate.
pub(super) fn acquire_pure_candidate(q:&Value,c:&AtomicBool)->R<Value>{acquire_inner(q,c,true)}
pub(super) fn harvested_current_original_input(harvested:&Value,definition:&Value)->R<Option<Value>>{harvest::current_original_input(harvested,definition)}
fn acquire_inner(q:&Value,c:&AtomicBool,pure_study:bool)->R<Value>{
    stop(c)?;let (cap,target,roots)=compose(q,c,pure_study)?;
    let capability=goal_workflow_discovery::capability("composite",&cap)?;
    let target_port=capability.outputs.iter().find(|p|p.path==target).ok_or("E_INVARIANT: composed objective result port absent")?;
    let mut choices=Vec::new();let mut original_rows=BTreeMap::new();let mut all_exact_search_complete=true;
    let mut source_ids=BTreeSet::new();let mut source_digests=BTreeSet::new();
    let mut original_goal_source_pins:BTreeSet<_>=q["goalDraft"]["body"]["inputBindings"].as_array().into_iter().flatten()
        .flat_map(|b|std::iter::once(b["source"]["sourceSha256"].as_str()).flatten().chain(b["source"]["originalIndependentWitnessSha256s"].as_array().into_iter().flatten().filter_map(Value::as_str))).collect();
    original_goal_source_pins.extend(cap["body"]["originalSourceContentPins"].as_array().into_iter().flatten().filter_map(Value::as_str));
    for r in cap["body"]["stages"].as_array().into_iter().flatten().flat_map(|s|s["originalEvidenceSources"].as_array().into_iter().flatten()){original_goal_source_pins.extend(std::iter::once(r["sourceSha256"].as_str()).flatten().chain(r["originalIndependentWitnessSha256s"].as_array().into_iter().flatten().filter_map(Value::as_str)));}
    for r in q["sourceObservations"].as_array().into_iter().flatten().filter(|r|r["sourceId"].as_str().is_some_and(|id|roots.contains(id))){original_goal_source_pins.extend(r["originalIndependentWitnessSha256s"].as_array().into_iter().flatten().filter_map(Value::as_str));}
    for row in q["sourceObservations"].as_array().into_iter().flatten(){
        if !q["evaluationSourceIds"].as_array().into_iter().flatten().any(|id|id==&row["sourceId"]){continue;}
        let id=st(row,"sourceId")?;let source_sha=st(row,"sourceSha256")?;let scope=st(row,"sourceScopeDigest")?;
        let raw=st(row,"sourceJson")?;
        let upstream=row["originalIndependentWitnessSha256s"].as_array().into_iter().flatten().map(|p|p.as_str().filter(|p|p.len()==64&&p.bytes().all(|b|b.is_ascii_hexdigit())).ok_or("E_SCOPE: original independent composite upstream witness")).collect::<Result<BTreeSet<_>,_>>()?;
        if upstream.iter().any(|p|original_goal_source_pins.contains(p))||roots.contains(id)||original_goal_source_pins.contains(source_sha)||!source_ids.insert(id)||!source_digests.insert(source_sha)||raw.len()>512*1024||
            sha(raw)!=source_sha||row["originalSourceSelected"]!=true||row["externalEffectsAuthorized"]!=false||
            row["providerReportedOnly"]==true{return Err("E_SCOPE: separately selected independent composite outcome evidence required".into());}
        let doc:Value=serde_json::from_str(raw).map_err(|_|"E_TYPE: original composite assessment source")?;
        let mut tables=Vec::new();
        if let Some(p)=row.get("selectedPointers"){
            for path in p.as_array().ok_or("E_SCOPE: original assessment field pointers")?{
                let p=path.as_str().ok_or("E_TYPE: original assessment pointer")?;
                collect_tables(doc.pointer(p).ok_or("E_SCOPE: original assessment pointer missing")?,p,&mut tables,0,c)?;
            }
        }else{collect_tables(&doc,"",&mut tables,0,c)?;}
        for(path,rows) in tables{
            let table_key=sha(&json!([id,source_sha,scope,path]).to_string());
            // The independently selected original assessment may expose
            // complete named record fields instead of flattened children.
            // Use exact same-name typed whole records only, ensuring the
            // evaluation input cannot join values from unrelated columns.
            let mut records=Vec::<&goal_workflow_discovery::Port>::new();
            for record in &capability.input_records{
                if records.iter().any(|r|record.path.strip_prefix(r.path.as_str()).is_some_and(|p|p.starts_with('/'))){continue;}
                let exact=fields(&rows,&record.shape,c)?.into_iter().filter(|f|role_evidence(&record.path,f).0>=100).count();
                if exact==1{records.push(record);}
            }
            let mut ports=records.iter().copied().chain(capability.inputs.iter().filter(|p|!records.iter().any(|r|p.path.strip_prefix(r.path.as_str()).is_some_and(|tail|tail.starts_with('/'))))).map(|p|(p.path.as_str(),&p.shape,false)).collect::<Vec<_>>();
            ports.push((target.as_str(),&target_port.shape,true));
            let mut beam=vec![(0usize,BTreeSet::<String>::new(),Vec::<Value>::new())];
            let mut complete_exact_search=true;
            for(port,shape,output) in ports{
                let mut next=Vec::new();
                let candidates=fields(&rows,shape,c)?;
                for (score,used,bindings) in beam{
                    for f in &candidates{
                        if used.iter().any(|p|overlaps(p,&f.pointer)){continue;}
                        let(rank,evidence)=role_evidence(port,f);
                        if !output&&rank==0&&records.iter().any(|r|r.path.as_str()==port){continue;}
                        let mut seen=used.clone();seen.insert(f.pointer.clone());
                        let mut b=bindings.clone();b.push(json!({"port":port,"field":f.leaf,"sourceFieldPointer":f.pointer,"sourceAncestry":f.ancestry,"correspondenceEvidence":evidence,"expectedOutput":output,"shape":shape}));
                        next.push((score+rank,seen,b));
                    }
                }
                let exact=|v:&Vec<Value>|v.iter().all(|b|b["correspondenceEvidence"]!="typed-role-alternative");
                // Exact-role alternatives precede merely structural ones,
                // and truncation can never masquerade as a unique mapping.
                next.sort_by(|a,b|exact(&b.2).cmp(&exact(&a.2)).then_with(||b.0.cmp(&a.0)).then_with(||json!(a.2).to_string().cmp(&json!(b.2).to_string())));
                if next.iter().skip(16).any(|x|exact(&x.2)){complete_exact_search=false;}
                next.truncate(16);beam=next;if beam.is_empty(){break;}
            }
            all_exact_search_complete&=complete_exact_search;
            for(score,_,bindings) in beam{
                let mut m=json!({"sourceId":id,"sourceSha256":source_sha,"sourceScopeDigest":scope,"originalIndependentWitnessSha256s":upstream,"collectionPointer":path,
                    "tableKey":table_key,"rowCount":rows.len(),"bindings":bindings,"exactRoleScore":score,"exactRoleSearchComplete":complete_exact_search,
                    "requiresOriginalOutcomeMappingReview":true,"providerReportedOnly":false});
                m["mappingDigest"]=json!(sha(&m.to_string()));choices.push(m);
                if choices.len()>128{return Err("E_RESOURCE: narrow composite assessment source extent".into());}
            }
            original_rows.insert(table_key,rows);
        }
    }
    choices.sort_by(|a,b|b["exactRoleScore"].as_u64().cmp(&a["exactRoleScore"].as_u64()));
    let scope=sha(&json!([cap["digest"],target,choices,all_exact_search_complete]).to_string());
    let Some(selection)=q["selectedMappingDigest"].as_str()else{
        return Ok(json!({"state":"review-composite-skill-independent-assessment","scopeDigest":scope,"mappingChoices":choices,"exactRoleSearchComplete":all_exact_search_complete,
            "portableCandidate":cap,"targetOutputPath":target,"originalGoalExecutionValuesEmbeddedInSkill":false,"activationAuthorized":false,"externalEffectsAuthorized":false}));
    };
    if q["scopeDigest"]!=scope{return Err("E_SCOPE: exact current composite assessment mapping required".into());}
    let m=choices.iter().find(|m|m["mappingDigest"]==selection).ok_or("E_SCOPE: unreviewed original composite assessment mapping")?;
    let rows=original_rows.get(st(m,"tableKey")?).ok_or("E_SCOPE: original assessment table missing")?;
    let mut cases=Vec::new();let mut input_pins=BTreeMap::new();
    for row in rows{
        let mut inputs=json!({});let mut expected=Value::Null;
        for bind in m["bindings"].as_array().unwrap(){
            let v=row.pointer(st(bind,"sourceFieldPointer")?).ok_or("E_EVIDENCE: original composite assessment role pointer missing")?.clone();
            if bind["expectedOutput"]==true{expected=v;}else{insert(&mut inputs,st(bind,"port")?,v)?;}
        }
        let pin=sha(&inputs.to_string());
        if let Some(old)=input_pins.insert(pin.clone(),expected.clone()){if old!=expected{return Err("E_EVIDENCE: contradictory identical assessment input labels".into());}continue;}
        cases.push(json!({"input":inputs,"expected":expected,"inputPin":pin}));
    }
    if cap["body"]["stages"].as_array().is_some_and(|a|a.len()==1)&&cap["body"]["links"].as_array().is_some_and(Vec::is_empty){let known=cap["body"]["stages"][0]["sourceExamples"].as_array().into_iter().flatten().map(|r|sha(&json!({"step1":r["input"]}).to_string())).collect::<BTreeSet<_>>();if cases.iter().any(|r|r["inputPin"].as_str().is_some_and(|p|known.contains(p))){return Err("E_SCOPE: independent whole graph assessment repeats actual retained construction input".into());}}
    if cases.len()<2{return Err("E_EVIDENCE: distinct independently observed assessment inputs required".into());}
    let mut cursor=if q["checkpoint"].is_null(){
        let mut initial=json!({"schema":"asterion.control.composite-assessment-cursor/1","scopeDigest":scope,"mappingDigest":selection,"next":0,"child":null,"receipts":[],"harvest":null,"currentWholeReceipt":null});
        if pure_study{
            if let Some(candidate)=harvest::prepare(&cap,&target,m,&q["grant"],c)?{initial["harvest"]=candidate;return Ok(json!({"state":"suspended","checkpoint":seal(&initial),"evaluatedCases":0,"actualReferenceTerminalHarvestFrozen":true,"externalEffectsAuthorized":false,"activationAuthorized":false}));}
        }
        initial
    }else{
        let cp=&q["checkpoint"];if cp["digest"]!=sha(&cp["body"].to_string()){return Err("E_INTEGRITY: composite assessment cursor".into());}cp["body"].clone()
    };
    if cursor["scopeDigest"]!=scope||cursor["mappingDigest"]!=selection{return Err("E_SCOPE: original assessment changed".into());}
    harvest::validate(&cursor["harvest"],&cap,&target,m)?;
    let at=cursor["next"].as_u64().ok_or("E_TYPE: composite cursor row")? as usize;
    if at>cases.len()||cursor["receipts"].as_array().is_none_or(|r|r.len()!=at){return Err("E_INTEGRITY: composite assessment cursor row mismatch".into());}
    if at==cases.len(){
        let passed=cursor["receipts"].as_array().unwrap().iter().all(|r|r["matchedIndependentOriginalOutcome"]==true);
        let retained=if passed{native_skill::with_whole_graph_assessment(&cap,&json!({"sourceId":m["sourceId"],"sourceSha256":m["sourceSha256"],"sourceScopeDigest":m["sourceScopeDigest"],"originalIndependentWitnessSha256s":m["originalIndependentWitnessSha256s"],"supportKind":"independent-assessment"}))?}else{cap.clone()};
        let acquired=if passed{harvest::qualify(&cursor["harvest"],&retained,m,cases.len())?}else{None};
        return Ok(json!({"state":if passed{"composite-skill-independent-assessment-passed"}else{"composite-skill-independent-assessment-failed"},
            "capsule":retained,"actualEvaluatedCapsuleDigest":cap["digest"],"retainedProgramAndInterfaceUnchanged":true,"selectedOriginalAssessment":m,"originalOutcomeComparisonReceipts":cursor["receipts"],
            "sourceDisjointEvaluationPassed":passed,"originalObjectiveFulfillmentEstablished":false,"actualIndependentlyQualifiedHarvestedTerminalMechanism":acquired,
            "originalGoalExecutionValuesEmbeddedInSkill":false,"activationAuthorized":false,"publicationAuthorized":false,
            "externalEffectsAuthorized":false,"requiresHostOriginalSourceAuthenticationBeforeRetention":true}));
    }
    let max_memory=q["grant"]["memoryBytes"].as_u64().unwrap_or(128<<20);
    let held=(q.to_string().len() as u64).saturating_add(json!(cases).to_string().len() as u64)
        .saturating_add(cursor.to_string().len() as u64).saturating_mul(4).saturating_add(65536);
    let memory=max_memory.checked_sub(held).filter(|m|*m>0).ok_or("E_RESOURCE: composite original assessment parent memory grant")?;
    let grant=json!({"memoryBytes":memory,"steps":q["grant"]["steps"].as_u64().or_else(||q["grant"]["work"].as_u64()).unwrap_or(8000)});
    let row=&cases[at];
    // Independent harvested execution has its own resumable cursor. Never
    // use an independently observed expected outcome to rebuild the
    // frozen callable or select a different candidate.
    if !cursor["currentWholeReceipt"].is_null(){
        let prior=cursor["currentWholeReceipt"].clone();
        if prior["observedInputSha256"]!=row["inputPin"]||prior["expectedOutcomeSha256"]!=sha(&row["expected"].to_string()){return Err("E_INTEGRITY: harvest prior whole-goal outcome case changed".into());}
        if harvest::advance(&mut cursor["harvest"],row,&prior,&grant,c)?{
            cursor["receipts"].as_array_mut().unwrap().push(prior);cursor["next"]=json!(at+1);cursor["currentWholeReceipt"]=Value::Null;
        }
    }else{
        if cursor["child"].is_null(){
            let started=native_skill::start(&json!({"capsule":cap,"inputs":row["input"],"requestId":format!("composition-{at}"),"grant":grant}),c)?;
            cursor["child"]=started["checkpoint"].clone();
        }
        let actual=native_skill::resume(&json!({"checkpoint":cursor["child"],"grant":grant}),c)?;
        if actual["state"]=="suspended"{cursor["child"]=actual["checkpoint"].clone();}
        else if actual["state"]=="completed"{
            let value=actual["results"].pointer(&target).ok_or("E_INVARIANT: original composite target not executed")?;
            let receipt=json!({"observedInputSha256":row["inputPin"],"expectedOutcomeSha256":sha(&row["expected"].to_string()),"actualOutputSha256":sha(&value.to_string()),"matchedIndependentOriginalOutcome":value==&row["expected"],"actualExecutionReceipts":actual["stageReceipts"],"actualNativeSteps":actual["totalSteps"]});
            cursor["child"]=Value::Null;
            if !cursor["harvest"].is_null()&&cursor["harvest"]["failed"]!=true&&receipt["matchedIndependentOriginalOutcome"]==true{
                cursor["currentWholeReceipt"]=receipt;
            }else{cursor["receipts"].as_array_mut().unwrap().push(receipt);cursor["next"]=json!(at+1);}
        }else{return Ok(json!({"state":"composite-skill-independent-assessment-blocked","actualExecution":actual,"activationAuthorized":false,"externalEffectsAuthorized":false}));}
    }
    Ok(json!({"state":"suspended","checkpoint":seal(&cursor),"evaluatedCases":cursor["next"],"externalEffectsAuthorized":false,"activationAuthorized":false}))
}
