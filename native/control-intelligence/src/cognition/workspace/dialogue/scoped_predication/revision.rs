//! Slot-level source correction. A complete independently read replacement
//! may revise one exactly identified role or scope operand, rather than
//! retracting every statement sharing a predicate or noun.
use super::*;

fn canonical_operand(v:&Value)->Value{let mut v=v.clone();if let Some(row)=v.as_object_mut(){row.remove("display");row.remove("actualNominalHeadPartOfSpeech");}v}
fn exact_entity(operand:&Value)->bool{matches!(operand["mode"].as_str(),Some("named-entity"|"source-resolved-entity"|"source-literal"))&&!operand["term"].is_null()}
fn roles(a:&Atom)->Option<BTreeMap<String,Vec<Value>>>{
 let mut out=BTreeMap::<String,Vec<Value>>::new();
 for r in a.arguments.get(1)?["roles"].as_array()?{out.entry(r["role"].as_str()?.into()).or_default().push(r["operand"].clone());}
 Some(out)
}
pub(super) fn slots(a:&Atom,b:&Atom)->Option<Value>{
 let (p,q)=(a.arguments.first()?,b.arguments.first()?);
 let predicate=evaluation::predicate_identity(p,q)?;
 let (ar,br)=(roles(a)?,roles(b)?);if ar.keys().ne(br.keys()){return None;}
 let (mut unchanged,mut changes,mut anchors)=(vec![],vec![],vec![]);
 for (role,left) in &ar{let right=br.get(role)?;if left.len()!=right.len(){return None;}
  let mut remaining=right.clone();let mut old=vec![];
  for l in left{if let Some(at)=remaining.iter().position(|r|canonical_operand(l)==canonical_operand(r)){
    let r=remaining.remove(at);let receipt=json!({"role":role,"actualPriorOperand":l,"actualReplacementOperand":r});
    if exact_entity(l)&&exact_entity(&r){anchors.push(receipt.clone());}unchanged.push(receipt);
   }else{old.push(l.clone());}}
  if !old.is_empty(){let [l]=old.as_slice()else{return None;};let [r]=remaining.as_slice()else{return None;};changes.push(json!({"kind":"argument-role","role":role,"actualPriorOperand":l,"actualReplacementOperand":r}));}
 }
 let old_scope=&a.arguments[1]["scope"];let new_scope=&b.arguments[1]["scope"];let (old,new)=(old_scope.as_object()?,new_scope.as_object()?);if old.keys().ne(new.keys()){return None;}
 for (field,l) in old{let r=new.get(field)?;if l!=r{changes.push(json!({"kind":"predication-scope","role":field,"actualPriorOperand":l,"actualReplacementOperand":r}));}}
 if a.negative!=b.negative{changes.push(json!({"kind":"polarity","actualPriorOperand":a.negative,"actualReplacementOperand":b.negative}));}
 let [change]=changes.as_slice()else{return None;};if anchors.is_empty(){return None;}
 // Do not casually rewrite a quantifier restriction, ambiguous description,
 // modal/nested operator scope, or change event polarity and participants
 // together. The original complete source reading controls all other slots.
 if change["kind"]=="argument-role"&&(!exact_entity(&change["actualPriorOperand"])||!exact_entity(&change["actualReplacementOperand"])){return None;}
 if change["kind"]=="predication-scope"&&!matches!(change["role"].as_str(),Some("tenseAlternatives"|"aspectAlternatives"|"mandatorySourceModifiers"|"particleOperators")){return None;}
 Some(json!({"actualSharedPredicateIdentity":predicate,"actualExactUnchangedOriginalArgumentRoles":unchanged,"actualUnchangedEntityIdentityAnchors":anchors,"actualSingleChangedSourceSlot":change,"actualNoOtherSourceMeaningChanged":true}))
}
/// The complete replacement is independently interpreted first. Only then
/// run a source-qualified correction search; an exhausted work grant must
/// never silently turn that correction into an unrelated assertion.
const CURSOR:&str="asterion.control.renewable-scoped-source-correction/1";
#[derive(Clone,Serialize,Deserialize)]struct Cursor{schema:String,binding:String,candidate:usize,fact:usize,alignment_fact:Option<String>,alignment:Option<revision_alignment::Alignment>,matches:BTreeMap<String,Value>,work:u64}
fn binding(s:&Interaction)->Result<String,String>{digest("control.native-scoped-source-correction-context",&json!([s.source,asterion_store::persistence::hash(s.text.as_bytes()),s.source_text_origin_offset,s.language,s.knowledge.revision,s.time,super::super::super::meaning_context::project_identity(s),s.evidence.roots().collect::<Vec<_>>(),digest("control.native-scoped-independent-correction-readings",&s.interpretations)?]))}
fn seal(p:&Cursor)->Result<Value,String>{let body=json!(p);Ok(json!({"schema":CURSOR,"body":body,"digest":digest("control.native-scoped-correction-continuation",&body)?}))}
pub(super) fn active(s:&Interaction)->bool{s.phase=="cross-context-correction-resolve"&&s.meaning["act"]=="source-scoped-correction-pending"&&s.pending.as_ref().is_some_and(|p|p["schema"]==CURSOR)}
fn candidate_atom(s:&Interaction,i:usize)->Result<(Atom,Value),String>{let row=s.interpretations.get(i).ok_or("E_SCOPE: original scoped correction candidate index")?;let m=&row["meaning"];let record=&m["actualSourceScopedPredication"];let repair=&record["actualSourceRepairOperator"];
 if m["act"]!="assert"||repair.is_null()||record["actualOriginalSource"]!=s.source||record["actualOriginalSourceTextSha256"]!=asterion_store::persistence::hash(s.text.as_bytes())||record["actualOriginalSourceOffset"].as_u64()!=Some(s.source_text_origin_offset)||record["actualCompleteOriginalSourceTokenCoverage"]!=true||!m["supersedesFact"].is_null(){return Err("E_INTEGRITY: exact independently interpreted source correction changed".into());}
 let atoms=atoms(m)?;let [a]=atoms.as_slice()else{return Err("E_SCOPE: original scoped correction statement".into());};if a.predicate!=PREDICATE||record["actualOriginalCanonicalScopedAtom"]!=json!(a){return Err("E_SCOPE: exact source correction canonical statement".into());}a.validate(true)?;Ok((a.clone(),repair.clone()))
}
pub(super) fn begin(s:&mut Interaction,readings:Vec<Value>,language:&str)->Result<bool,String>{
 if readings.is_empty()||!registered_utterance(&s.source){return Ok(false);}s.language=language.into();s.interpretations=json!(readings);for i in 0..readings.len(){candidate_atom(s,i)?;}
 s.meaning=json!({"act":"source-scoped-correction-pending","actualOriginalSource":s.source,"actualOriginalSourceTextSha256":asterion_store::persistence::hash(s.text.as_bytes()),"actualIndependentCompleteReplacementReadingCount":readings.len(),"actualCorrectionSearchNotWorldAssertion":true,"externalEffectsAuthorized":false});
 s.pending=Some(seal(&Cursor{schema:CURSOR.into(),binding:binding(s)?,candidate:0,fact:0,alignment_fact:None,alignment:None,matches:BTreeMap::new(),work:0})?);s.phase="cross-context-correction-resolve".into();s.blocker=Value::Null;Ok(true)
}
fn eligible(s:&Interaction,f:&Fact)->bool{f.atom.predicate==PREDICATE&&!f.epistemic.conditional()&&f.valid.contains(s.time)&&f.sources.first().is_some_and(|owner|registered_utterance(owner)&&owner!=&s.source&&owner_statement_id(owner,&f.atom).ok().as_deref()==Some(f.id.as_str()))}
fn record(p:&mut Cursor,f:&Fact,replacement:&Atom,repair:&Value,delta:Option<Value>)->Result<(),String>{
 let mut receipt=json!({"priorFactId":f.id,"actualOriginalPriorAtom":f.atom,"actualOriginalPriorSources":f.sources,"actualCurrentScopedReplacement":replacement,"actualOriginalCurrentRepairOperator":repair,"actualNoOtherScopeRevised":true,"actualOriginalSourceOccurrenceIdentity":f.atom.arguments[1]["actualSourceEventIdentity"]});
 if let Some(delta)=delta{receipt["actualExactSourceSlotRevision"]=delta;}else{receipt["actualExactUnchangedScope"]=json!(true);}
 let key=digest("control.scoped-correction-distinct-source-role-replacement",&json!([f.id,canonical_key(replacement),receipt["actualExactSourceSlotRevision"]["actualSingleChangedSourceSlot"],receipt["actualExactUnchangedScope"]]))?;p.matches.entry(key).or_insert(json!({"actualOriginalReplacementReadingOrdinal":p.candidate,"actualSourceScopedCorrection":receipt}));Ok(())
}
fn next_fact(p:&mut Cursor){p.fact+=1;p.alignment=None;p.alignment_fact=None;}
fn finish(s:&mut Interaction,p:Cursor,used:u64)->Result<(),String>{
 if p.matches.len()==1{let selection=p.matches.into_values().next().unwrap();let ordinal=selection["actualOriginalReplacementReadingOrdinal"].as_u64().ok_or("E_INTEGRITY: original selected correction reading")?as usize;let (replacement,repair)=candidate_atom(s,ordinal)?;let mut meaning=s.interpretations[ordinal]["meaning"].clone();let mut revision=selection["actualSourceScopedCorrection"].clone();if revision["actualCurrentScopedReplacement"]!=json!(replacement)||revision["actualOriginalCurrentRepairOperator"]!=repair||!s.knowledge.bases.iter().any(|f|eligible(s,f)&&revision["priorFactId"]==f.id&&revision["actualOriginalPriorAtom"]==json!(f.atom)&&revision["actualOriginalPriorSources"]==json!(f.sources)){return Err("E_REVISION: independently selected original scoped correction no longer matches current source".into());}revision["actualEveryEligibleCurrentOriginalCorrectionScopeExamined"]=json!(true);revision["actualNativeSourceCorrectionAlignmentWork"]=json!(p.work);revision["actualIndependentCompleteReplacementReadingsExamined"]=json!(s.interpretations.as_array().map(Vec::len).unwrap_or(0));meaning["supersedesFact"]=revision["priorFactId"].clone();meaning["actualSourceScopedPredicationRevision"]=revision;let mut selected=s.interpretations[ordinal].clone();selected["meaning"]=meaning.clone();s.interpretations=json!([selected]);s.meaning=meaning;s.answers=Value::Null;s.phase="interpret".into();s.pending=None;s.blocker=Value::Null;experience(s,"semantic.source-scoped-correction-alignment",used,Some(true),Value::Null);return Ok(());}
 let ambiguous=!p.matches.is_empty();s.answers=json!({"status":if ambiguous{"source-correction-target-ambiguous"}else{"source-correction-target-unresolved"},"actualIndependentReplacementReadings":s.interpretations.as_array().into_iter().flatten().map(|r| &r["meaning"]["atoms"]).collect::<Vec<_>>(),"actualDistinctQualifiedOriginalCorrectionTargets":p.matches.values().collect::<Vec<_>>(),"actualEveryEligibleCurrentOriginalCorrectionScopeExamined":true,"actualNativeSourceCorrectionAlignmentWork":p.work,"earlierFactsPreserved":true,"externalEffectsAuthorized":false});s.meaning=json!({"act":"source-conversation-clarification","actualOriginalSource":s.source,"actualCompleteReplacementMeaningRetained":true,"actualNoCorrectionTargetSelected":true,"externalEffectsAuthorized":false});let text=match(s.language.as_str(),ambiguous){("fr",true)=>"Plusieurs énoncés antérieurs correspondent à cette correction. Lequel souhaitez-vous modifier ?",("fr",false)=>"J’ai compris la nouvelle formulation, mais je ne retrouve pas un énoncé antérieur correspondant précisément à cette correction. Pouvez-vous préciser lequel ?",("de",true)=>"Mehrere frühere Aussagen passen zu dieser Korrektur. Welche möchtest du ändern?",("de",false)=>"Ich habe die neue Formulierung verstanden, kann aber die frühere Aussage nicht eindeutig zuordnen. Welche meinst du?",("ja",true)=>"訂正に一致する元の記述が複数あります。どの記述を訂正しますか？",("ja",false)=>"新しい記述は理解しましたが、訂正対象となる以前の記述を特定できません。どの記述ですか？",(_,true)=>"Several earlier statements could be the one you're correcting. Which one do you mean?",(_,false)=>"I've understood the replacement, but can't identify the exact earlier statement it corrects. Which statement do you mean?"};s.responses.push(json!({"text":text,"basis":"native-exact-source-scope-correction-clarification"}));s.phase="blocked".into();s.pending=None;s.blocker=json!({"kind":"clarification","actualNoOriginalStatementChanged":true});experience(s,"semantic.source-scoped-correction-alignment",used,Some(false),json!({"actualDistinctCorrectionTargets":p.matches.len()}));Ok(())
}
fn suspend(s:&mut Interaction,p:&Cursor,used:u64,blocker:Value)->Result<(),String>{s.pending=Some(seal(p)?);s.blocker=blocker;s.answers=json!({"status":"source-scoped-correction-pending","actualOriginalReplacementReadingOrdinal":p.candidate,"actualOriginalSourceFactOrdinal":p.fact,"actualPendingIndependentRoleAlignmentRetained":p.alignment.is_some(),"actualQualifiedPartialCorrectionTargetCount":p.matches.len(),"actualCompletedNativeSourceCorrectionWork":p.work,"actualNoOriginalStatementChanged":true,"externalEffectsAuthorized":false});experience(s,"semantic.source-scoped-correction-alignment",used,None,Value::Null);Ok(())}
pub(super) fn advance(s:&mut Interaction,grant:&Value,c:&AtomicBool)->Result<(),String>{
 if !active(s){return Err("E_STATE: source scoped correction continuation".into());}let cp=s.pending.as_ref().ok_or("E_STATE: original source correction cursor")?;if cp["digest"]!=digest("control.native-scoped-correction-continuation",&cp["body"])?{return Err("E_INTEGRITY: original source correction cursor".into());}let mut p=decode::<Cursor>(&cp["body"],"source scoped correction cursor")?;let count=s.interpretations.as_array().map(Vec::len).ok_or("E_SCOPE: independent source correction readings")?;
 if p.schema!=CURSOR||p.binding!=binding(s)?||p.candidate>count||p.fact>s.knowledge.bases.len()||p.alignment.is_some()!=p.alignment_fact.is_some()||p.alignment_fact.as_ref().is_some_and(|id|s.knowledge.bases.get(p.fact).is_none_or(|f|&f.id!=id)){return Err("E_INTEGRITY: exact original scoped correction context changed".into());}
 let maximum=grant["work"].as_u64().unwrap_or(0);let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);let baseline=crate::cognition::workspace::serialized_extent(s)?.saturating_mul(8).saturating_sub(crate::cognition::workspace::serialized_extent(&s.pending)?.saturating_mul(8));let available=memory.saturating_sub(baseline);let mut banks=concept_projection::Banks::new(available/2);let mut used=0u64;let mut cached=None::<(usize,Atom,Value)>;
 loop{if p.candidate==count{return finish(s,p,used);}if used>=maximum||c.load(Ordering::Acquire){return suspend(s,&p,used,json!({"kind":if c.load(Ordering::Acquire){"interrupted"}else{"renewable-work-grant"}}));}let extent=crate::cognition::workspace::serialized_extent(&p)?.saturating_mul(8);if extent>available/2{return suspend(s,&p,used,json!({"kind":"memory","minimumMemoryBytes":baseline.saturating_add(extent.saturating_mul(2))}));}
  if p.fact==s.knowledge.bases.len(){p.candidate+=1;p.fact=0;p.alignment=None;p.alignment_fact=None;used+=1;p.work=p.work.saturating_add(1);continue;}
  if cached.as_ref().is_none_or(|(i,_,_)|*i!=p.candidate){let (atom,repair)=candidate_atom(s,p.candidate)?;cached=Some((p.candidate,atom,repair));}let (_,atom,repair)=cached.as_ref().unwrap();let fact=&s.knowledge.bases[p.fact];
  if let Some(alignment)=p.alignment.as_mut(){let progress=match alignment.step(&fact.atom,atom,&mut banks,c){Ok(v)=>v,Err(e)if e.starts_with("E_RESOURCE")||e.starts_with("E_CANCELLED")=>{return suspend(s,&p,used,json!({"kind":if e.starts_with("E_CANCELLED"){"interrupted"}else{"native-source-role-resource"},"detail":e}));},Err(e)=>return Err(e)};match progress{revision_alignment::Progress::Pending=>{},revision_alignment::Progress::Absent=>next_fact(&mut p),revision_alignment::Progress::Complete(proofs)=>{for proof in proofs{record(&mut p,fact,atom,repair,Some(proof))?;}next_fact(&mut p);}}
  }else if !eligible(s,fact){next_fact(&mut p);}else if canonical_key(&fact.atom)==canonical_key(&atom.opposite()){record(&mut p,fact,atom,repair,None)?;next_fact(&mut p);}else if let Some(alignment)=revision_alignment::Alignment::start(&fact.atom,atom){p.alignment=Some(alignment);p.alignment_fact=Some(fact.id.clone());}else{next_fact(&mut p);}
  used+=1;p.work=p.work.saturating_add(1);
 }
}
fn display(v:&Value)->Option<&str>{v["display"].as_str().filter(|v|!v.is_empty()).or_else(||v.as_str())}
pub(super) fn explanation(revision:&Value,language:&str)->Option<String>{
 let change=&revision["actualExactSourceSlotRevision"]["actualSingleChangedSourceSlot"];
 if change["kind"]!="argument-role"{return None;}
 let old=display(&change["actualPriorOperand"])?;let new=display(&change["actualReplacementOperand"])?;
 if old==new{return None;}
 Some(match language{"fr"=>format!("Je remplace donc {old} par {new} dans cet énoncé, sans modifier les autres éléments."),"de"=>format!("Ich ersetze also in dieser Aussage {old} durch {new}; die übrigen Angaben bleiben unverändert."),"ja"=>format!("この記述の「{old}」を「{new}」に訂正し、ほかの内容は変更しません。"),_=>format!("I've corrected that statement from {old} to {new}, keeping the other details unchanged.")})
}
