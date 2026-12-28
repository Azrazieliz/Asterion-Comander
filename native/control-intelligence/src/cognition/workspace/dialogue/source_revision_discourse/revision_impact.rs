//! Current logical implications of the independently selected original
//! correction history. Traverse the actual retained proof dependency DAG,
//! never reconstruct missing historical facts or equate logical dependency
//! with a physical cause. Multiple correction roots can jointly support
//! one conclusion; alternative independent current proofs remain explicit.
use super::*;
use std::collections::VecDeque;
const SCHEMA:&str="asterion.control.source-revision-impact/1";
#[derive(Clone,Serialize,Deserialize)]
struct Root{source:String,atom:Atom,step:usize}
#[derive(Clone,Serialize,Deserialize)]
struct Candidate{atom:Atom,slots:BTreeSet<usize>,root_ordinals:BTreeSet<usize>}
#[derive(Clone,Serialize,Deserialize)]
struct Cursor{
 schema:String,binding:String,roots:Vec<Root>,scan:usize,stage:String,
 children:BTreeMap<usize,Vec<usize>>,supports:BTreeMap<usize,BTreeSet<usize>>,
 frontier:VecDeque<usize>,queued:BTreeSet<usize>,edge_position:usize,
 candidates:BTreeMap<String,Candidate>,candidate_order:Vec<String>,position:usize,
 other_support:BTreeMap<String,Vec<usize>>,opposing_support:BTreeMap<String,Vec<usize>>,
 results:Vec<Value>,native_surfaces:Vec<Value>,work:u64,
}
fn binding(s:&Interaction)->Result<String,String>{digest("control.source-revision-impact-binding",&json!([s.source,s.knowledge.revision,s.time,s.language,s.meaning["selectedRevisionSources"],s.answers["actualRevisionHistory"],s.answers["actualSourceRevisionLineage"],super::super::super::meaning_context::project_identity(s)]))}
fn seal(p:&Cursor)->Result<Value,String>{let body=json!(p);Ok(json!({"body":body,"digest":digest("control.source-revision-impact-cursor",&body)?}))}
fn store(s:&mut Interaction,p:&Cursor,blocker:Value)->Result<(),String>{s.pending=Some(seal(p)?);s.phase="source-revision-impact".into();s.blocker=blocker;Ok(())}
fn qualified(s:&Interaction,slot:usize)->Option<&crate::cognition::semantic::Belief>{s.knowledge.beliefs.get(slot)?.as_ref().filter(|b|!b.epistemic.conditional()&&b.valid.contains(s.time)&&b.atom.validate(true).is_ok())}
fn source_root_index(roots:&[Root])->BTreeMap<(String,String),BTreeSet<usize>>{let mut index=BTreeMap::<(String,String),BTreeSet<usize>>::new();for(i,r)in roots.iter().enumerate(){index.entry((r.source.clone(),r.atom.key())).or_default().insert(i);}index}
fn active_roots(s:&Interaction)->Vec<Root>{
 let mut roots=vec![];let mut seen=BTreeSet::<(String,String)>::new();
 for row in s.answers["actualRevisionHistory"].as_array().into_iter().flatten(){
  let Some(source)=row["actualHistoricalRevision"]["revisionSource"].as_str().filter(|v|registered_utterance(v))else{continue;};
  let Some(step)=row["actualOriginalRevisionOrdinal"].as_u64()else{continue;};
  if row["selectedChange"]["historicalConditionalStatementPreserved"]==true{continue;}
  for current in row["currentReplacementProofs"].as_array().into_iter().flatten(){let Some(atom)=atom(&current["replacementAtom"])else{continue;};
   // A correction's source attribution is necessary even when a
   // separate proof independently establishes the identical proposition.
   if seen.insert((source.into(),atom.key())){roots.push(Root{source:source.into(),atom,step:step as usize});}
  }
 }
 roots
}
pub(super) fn begin(s:&mut Interaction,grant:&Value)->Result<bool,String>{
 let roots=active_roots(s);if roots.is_empty(){return Ok(false);}
 let p=Cursor{schema:SCHEMA.into(),binding:binding(s)?,roots,scan:0,stage:"index".into(),children:BTreeMap::new(),supports:BTreeMap::new(),frontier:VecDeque::new(),queued:BTreeSet::new(),edge_position:0,candidates:BTreeMap::new(),candidate_order:vec![],position:0,other_support:BTreeMap::new(),opposing_support:BTreeMap::new(),results:vec![],native_surfaces:vec![],work:0};
 let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);let required=crate::cognition::workspace::serialized_extent(s)?.saturating_add(crate::cognition::workspace::serialized_extent(&p)?).saturating_mul(4);
 store(s,&p,if required>memory{json!({"kind":"memory","minimumMemoryBytes":required})}else{Value::Null})?;Ok(true)
}
fn push(p:&mut Cursor,slot:usize){if p.queued.insert(slot){p.frontier.push_back(slot);}}
fn current_status(s:&Interaction,p:&Cursor,key:&str,candidate:&Candidate)->Result<Value,String>{
 let mut current_dependency_proofs=vec![];
 let independent=p.other_support.get(key).into_iter().flatten().filter_map(|&i|qualified(s,i).map(|b|b.id.clone())).collect::<Vec<_>>();
 let contrary=p.opposing_support.get(key).into_iter().flatten().filter_map(|&i|qualified(s,i).map(|b|b.id.clone())).collect::<Vec<_>>();
 for &slot in &candidate.slots{let b=qualified(s,slot).ok_or("E_INTEGRITY: correction-dependent current proof disappeared")?;let root_ordinals=p.supports.get(&slot).cloned().unwrap_or_default();let parents=b.parents.iter().filter_map(|&i|qualified(s,i).map(|p|json!({"belief":p.id,"atom":p.atom,"actualSources":p.sources}))).collect::<Vec<_>>();
  current_dependency_proofs.push(json!({"actualBelief":b.id,"actualBeliefSlot":slot,"actualRootCorrectionOrdinals":root_ordinals,"actualOriginalSourceRule":b.rule,"actualOriginalParentProofs":parents,"actualSourceRoots":b.sources,"actualCurrentProofDependsOnCorrectionSource":true}));}
 let complete=s.knowledge.query_complete(std::slice::from_ref(&candidate.atom));
 let status=if !contrary.is_empty(){"inconsistent"}else if complete{"supported"}else{"supported-proof-opposition-not-exhaustively-checked"};
 Ok(json!({"actualCurrentImplicationAtom":candidate.atom,"actualCurrentImplicationStatus":status,"actualAllRelevantNativeQueryDependenciesComplete":complete,"actualCorrectionDependentProofs":current_dependency_proofs,"actualOtherCurrentProofBeliefIds":independent,"actualContraryCurrentProofBeliefIds":contrary,"actualOriginalCorrectionRoots":candidate.root_ordinals,"actualAllCurrentKnownProofsDependOnSelectedCorrection":complete&&independent.is_empty()&&!current_dependency_proofs.is_empty(),"necessityOfCorrectionNotEstablished":true,"physicalCauseNotEstablished":true}))
}
fn surface(s:&Interaction,atom:&Atom,grant:&Value,c:&AtomicBool)->Result<Option<String>,String>{
 let value=if s.language=="en"{realize_scoped_leaf(s,&json!(atom),grant,c)}else{super::super::surface_graph::realize_multilingual(s,atom,grant,c).map(|r|r.and_then(|v|v["text"].as_str().map(str::to_owned)))};
 match value{Ok(v)=>Ok(v),Err(e)if e.starts_with("E_RESOURCE")=>Ok(None),Err(e)=>Err(e)}
}
fn finish(s:&mut Interaction,p:Cursor,grant:&Value)->Result<(),String>{
 // Prefer joint proof dependencies, then direct ordinary consequences.
 // A presentation budget is separate from semantic closure: all current
 // proved consequences remain in the answer receipt.
 let mut items=p.native_surfaces.clone();items.sort_by_key(|r|(std::cmp::Reverse(r["actualJointCorrectionDependencyCount"].as_u64().unwrap_or(0)),r["actualOriginalProofDepth"].as_u64().unwrap_or(u64::MAX)));
 let lang=s.language.as_str();let mut realized=Vec::new();let mut spoken=Vec::new();let mut omitted=0usize;let mut presentation_used=0usize;
 let budget=(grant["memoryBytes"].as_u64().unwrap_or(64<<20)/1024).min(usize::MAX as u64)as usize;
 for item in &items{let Some(text)=item["text"].as_str()else{continue;};let line=match (lang,item["status"].as_str().unwrap_or(""),item["actualOtherCurrentProofAvailable"]==true){
  ("fr","inconsistent",_)=>format!("{text} (les preuves actuelles se contredisent)."),("de","inconsistent",_)=>format!("{text} (die aktuellen Belege widersprechen sich)."),("ja","inconsistent",_)=>format!("{text}（現在の根拠は矛盾しています。）"),(_,"inconsistent",_)=>format!("{text} (current evidence conflicts)."),
  ("fr","supported",true)=>format!("{text} Cela dispose également d’une autre preuve."),("de","supported",true)=>format!("{text} Dafür gibt es außerdem einen anderen Beleg."),("ja","supported",true)=>format!("{text} 別の根拠もあります。"),(_,"supported",true)=>format!("{text} There is also separate current support."),
  (_,"supported",false)=>text.into(),
  ("fr",_,_)=>format!("{text} La preuve existe, mais la recherche d’éléments contraires n’est pas achevée."),("de",_,_)=>format!("{text} Dafür gibt es einen Beleg, aber mögliche Gegenbelege sind noch nicht vollständig geprüft."),("ja",_,_)=>format!("{text} 根拠はありますが、反証の調査は未完了です。"),_=>format!("{text} There is a supporting proof, but opposing evidence has not been exhaustively checked.")};
  let line=if item["actualAllCurrentKnownProofsDependOnSelectedCorrection"]==true&&item["status"]=="supported"{format!("{line} {}",match lang{"fr"=>"Chaque preuve actuelle de cette conclusion utilise au moins une correction.","de"=>"Jeder aktuelle Beleg dafür verwendet mindestens eine dieser Korrekturen.","ja"=>"この結論の現在の根拠はいずれも、訂正の少なくとも一つを使っています。",_=>"Every current proof of this conclusion uses at least one of the corrections."})}else{line};
  let line=if item["actualJointCorrectionDependencyCount"].as_u64().unwrap_or(0)>1{format!("{} {line}",match lang{"fr"=>"En reliant plusieurs de ces corrections :","de"=>"Aus mehreren dieser Korrekturen gemeinsam:","ja"=>"複数の訂正を合わせると：",_=>"Taken together, the corrections support:"})}else{line};
  if presentation_used.saturating_add(line.len())>budget{omitted+=1;continue;}presentation_used+=line.len();realized.push(line);spoken.push(item["actualAtom"].clone());
 }
 let unrendered=p.results.len().saturating_sub(items.len());
 let mut text=if realized.is_empty(){String::new()}else{format!("{} {}",match lang{"fr"=>"Ces corrections interviennent dans les déductions actuelles suivantes :","de"=>"Diese Korrekturen gehen in folgende aktuelle Schlussfolgerungen ein:","ja"=>"これらの訂正は、現在の次の推論に関係しています：",_=>"These corrections support the following current deductions:"},realized.join(" "))};
 if omitted+unrendered>0{let n=omitted+unrendered;if !text.is_empty(){text.push('\n');}text.push_str(&match lang{"fr"=>format!("{n} autre(s) déduction(s) ont été conservées, sans formulation complète dans cette réponse."),"de"=>format!("{n} weitere Schlussfolgerungen sind festgehalten, aber hier nicht vollständig formuliert."),"ja"=>format!("ほかに{n}件の推論を保持していますが、この応答では完全に表現できていません。"),_=>format!("{n} further deductions are retained but not fully verbalized in this response.")});}
 if text.is_empty()&&p.supports.values().any(|v|!v.is_empty()){text=match lang{"fr"=>"Je ne trouve pas d’autre déduction actuelle dont la preuve dépende directement ou indirectement de ces corrections.","de"=>"Ich finde keine weitere aktuelle Schlussfolgerung, deren Beleg direkt oder indirekt von diesen Korrekturen abhängt.","ja"=>"これらの訂正に直接または間接的に依存する、他の現在の推論は確認できません。",_=>"I found no further current deduction with an actual proof depending on these corrections."}.into();}
 if !text.is_empty(){s.responses.push(json!({"text":text,"basis":"source-correction-native-logical-implications"}));}
 s.answers["actualNativeSourceRevisionImplications"]=json!({"schema":SCHEMA,"actualOriginalCorrectionRoots":p.roots,"actualCurrentCorrectionDependentProofResults":p.results,"actualNativeImplicationSurfaces":p.native_surfaces,"actualSpokenImplicationAtoms":spoken,"actualAllCurrentRetainedBeliefsScanned":true,"actualCompleteReachabilityOfCurrentProofGraph":true,"actualDerivedPropositionCount":p.candidate_order.len(),"actualWork":p.work,"omittedFromText":omitted+unrendered,"historicalStatementTruthNotRecreated":true,"causalIdentificationEstablished":false,"knowledgeUnmodified":true,"externalEffectsAuthorized":false});
 s.phase="done".into();s.pending=None;s.blocker=Value::Null;Ok(())
}

pub(super) fn advance(s:&mut Interaction,grant:&Value,c:&AtomicBool)->Result<(),String>{
 let cursor=s.pending.as_ref().ok_or("E_STATE: source revision impact continuation")?;let mut p=decode::<Cursor>(&cursor["body"],"source revision impact cursor")?;
 if p.schema!=SCHEMA||p.binding!=binding(s)?||cursor["digest"]!=digest("control.source-revision-impact-cursor",&cursor["body"])?||p.scan>s.knowledge.beliefs.len()||p.position>p.candidate_order.len(){return Err("E_INTEGRITY: native source revision proof cursor changed".into());}
 let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);let mut remaining=grant["work"].as_u64().unwrap_or(0);let start=remaining;let mut growth=0u64;let mut held=crate::cognition::workspace::serialized_extent(s)?.saturating_mul(4);let baseline=held.saturating_sub(crate::cognition::workspace::serialized_extent(cursor)?.saturating_mul(4));let root_index=source_root_index(&p.roots);let qualified_rules=s.knowledge.rules.iter().filter(|r|!r.epistemic.conditional()&&!r.sources.is_empty()).map(|r|r.id.as_str()).collect::<BTreeSet<_>>();
 while remaining>0&&!c.load(Ordering::Acquire){
  if growth>=memory/32{held=crate::cognition::workspace::serialized_extent(&p)?.saturating_mul(4).saturating_add(baseline);growth=0;}
  if held.saturating_add(growth)>memory{let used=start-remaining;p.work=p.work.saturating_add(used);s.total_work=s.total_work.saturating_add(used);return store(s,&p,json!({"kind":"memory","minimumMemoryBytes":held.saturating_add(growth)}));}
  match p.stage.as_str(){
   "index"=>{if p.scan==s.knowledge.beliefs.len(){p.stage="propagate".into();p.scan=0;continue;}let i=p.scan;p.scan+=1;remaining-=1;if let Some(b)=qualified(s,i){
     if b.rule.is_none(){let mut found=BTreeSet::new();let key=b.atom.key();for source in &b.sources{if let Some(ids)=root_index.get(&(source.clone(),key.clone())){found.extend(ids.iter().copied());}}if !found.is_empty(){p.supports.insert(i,found);push(&mut p,i);growth=growth.saturating_add(128);}}
     else if b.parents.iter().all(|&parent|qualified(s,parent).is_some())&&b.rule.as_ref().is_some_and(|id|qualified_rules.contains(id.as_str())){for parent in &b.parents{p.children.entry(*parent).or_default().push(i);growth=growth.saturating_add(32);}}
   }},
   "propagate"=>{let Some(&i)=p.frontier.front()else{p.stage="collect".into();p.scan=0;continue;};if let Some(&next)=p.children.get(&i).and_then(|v|v.get(p.edge_position)){p.edge_position+=1;remaining-=1;let add=p.supports.get(&i).cloned().unwrap_or_default();let target=p.supports.entry(next).or_default();let old=target.len();target.extend(add);if target.len()>old{growth=growth.saturating_add((target.len()-old)as u64*24);push(&mut p,next);}}
    else{p.frontier.pop_front();p.queued.remove(&i);p.edge_position=0;remaining-=1;}},
   "collect"=>{if p.scan==s.knowledge.beliefs.len(){p.candidate_order=p.candidates.keys().cloned().collect();p.stage="assess".into();p.scan=0;continue;}let i=p.scan;p.scan+=1;remaining-=1;let Some(root_ordinals)=p.supports.get(&i)else{continue;};let Some(b)=qualified(s,i).filter(|b|b.rule.is_some())else{continue;};
    if p.roots.iter().any(|r|r.atom==b.atom||r.atom.opposite()==b.atom){continue;}
    let key=b.atom.key();if !p.candidates.contains_key(&key){growth=growth.saturating_add(crate::cognition::workspace::serialized_extent(&b.atom)?.saturating_mul(8));}let row=p.candidates.entry(key).or_insert_with(||Candidate{atom:b.atom.clone(),slots:BTreeSet::new(),root_ordinals:BTreeSet::new()});row.slots.insert(i);row.root_ordinals.extend(root_ordinals);growth=growth.saturating_add(256);},
   "assess"=>{if p.scan==s.knowledge.beliefs.len(){p.stage="realize".into();continue;}let i=p.scan;p.scan+=1;remaining-=1;let Some(b)=qualified(s,i)else{continue;};let key=b.atom.key();if p.candidates.get(&key).is_some_and(|r|!r.slots.contains(&i)){p.other_support.entry(key).or_default().push(i);growth=growth.saturating_add(64);}let opposite=b.atom.opposite().key();if p.candidates.contains_key(&opposite){p.opposing_support.entry(opposite).or_default().push(i);growth=growth.saturating_add(64);}},
   "realize"=>{if p.position==p.candidate_order.len(){let used=start-remaining;p.work=p.work.saturating_add(used);s.total_work=s.total_work.saturating_add(used);return finish(s,p,grant);}
    let key=&p.candidate_order[p.position];let candidate=p.candidates.get(key).ok_or("E_INTEGRITY: current revision consequence missing")?;let assessment=current_status(s,&p,key,candidate)?;remaining-=1;
    let mut local=grant.clone();local["work"]=json!(remaining);if let Some(text)=surface(s,&candidate.atom,&local,c)?{let joint=candidate.slots.iter().filter_map(|i|p.supports.get(i).map(BTreeSet::len)).max().unwrap_or(0);p.native_surfaces.push(json!({"actualAtom":candidate.atom,"text":text,"status":assessment["actualCurrentImplicationStatus"],"actualAllCurrentKnownProofsDependOnSelectedCorrection":assessment["actualAllCurrentKnownProofsDependOnSelectedCorrection"],"actualOtherCurrentProofAvailable":assessment["actualOtherCurrentProofBeliefIds"].as_array().is_some_and(|r|!r.is_empty()),"actualJointCorrectionDependencyCount":joint,"actualOriginalProofDepth":candidate.slots.iter().filter_map(|&i|qualified(s,i).map(|b|b.rules_used.len())).min(),"actualProofWitnesses":candidate.slots}));}
    growth=growth.saturating_add(crate::cognition::workspace::serialized_extent(&assessment)?.saturating_mul(4));p.results.push(assessment);p.position+=1;growth=growth.saturating_add(2048);remaining=remaining.saturating_sub(16);},
   _=>return Err("E_INTEGRITY: unknown native revision impact stage".into())
  }
 }
 let used=start-remaining;p.work=p.work.saturating_add(used);s.total_work=s.total_work.saturating_add(used);store(s,&p,json!({"kind":if c.load(Ordering::Acquire){"interrupted"}else{"renewable-work-grant"}}))
}
