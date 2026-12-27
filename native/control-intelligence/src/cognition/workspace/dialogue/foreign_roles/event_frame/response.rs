//! Native event verbalization cursor. Exact source role order, acquired
//! tense morphology and the actual output speaker determine lexical
//! candidate pools. The product is traversed lazily under renewed grants;
//! each proposed sentence is independently re-read into the original
//! event meaning (with reversible speaker/addressee projection).
use super::*;
const FIELD:&str="nativeMultilingualEventResponse";
const SCHEME:&str="asterion.control.native-multilingual-event-response/1";
#[derive(Clone,Serialize,Deserialize)]
#[serde(rename_all="camelCase")]
struct Group{identity:String,bindings:Bindings,event:String,frame:Value,witnesses:Vec<Value>,actualSourceReceipt:Value,answer_values:Vec<Value>,qualification:String}
#[derive(Clone,Serialize,Deserialize)]
#[serde(rename_all="camelCase")]
struct Piece{position:u64,choices:Vec<String>}
#[derive(Clone,Serialize,Deserialize)]
#[serde(rename_all="camelCase")]
struct Variant{pieces:Vec<Piece>,actualSourceMorphologicalChoice:Value}
#[derive(Clone,Serialize,Deserialize)]
#[serde(rename_all="camelCase")]
struct Search{variants:Vec<Variant>,variant:usize,indices:Vec<usize>,attempts:u64,display_frame:Value,original_frame:Value,model_revision:String}
#[derive(Clone,Serialize,Deserialize)]
#[serde(rename_all="camelCase")]
struct Cursor{schema:String,identity:String,source:String,language:String,groups:Vec<Group>,index:usize,active:Option<Search>,actual_surfaces:Vec<Value>,texts:Vec<String>,assertion:bool,correction:bool}
fn identity(s:&Interaction)->Result<String,String>{digest("control.source-event-response-identity",&json!([s.source,s.meaning,s.answers,s.knowledge.revision,s.time,s.language,super::super::super::super::meaning_context::project_identity(s)]))}
fn seal(p:&Cursor)->Result<Value,String>{let body=json!(p);Ok(json!({"body":body,"digest":digest("control.source-event-response",&body)?}))}
fn store(s:&mut Interaction,p:&Cursor)->Result<(),String>{s.discourse[FIELD]=seal(p)?;Ok(())}
fn text_for(s:&Interaction,value:&Value)->String{let name=value.as_str().unwrap_or("");let shown=match(s.language.as_str(),name){("fr","i")=>"vous".into(),("fr","you")=>"moi".into(),("de","i")=>"du".into(),("de","you")=>"ich".into(),_=>scoped_subject_label(s,name)};if shown.is_empty(){value.to_string()}else{shown}}
fn frame_signature(frame:&Value)->Value{let roles=frame["roles"].as_array().into_iter().flatten().map(|r|json!([r["role"],r["value"]]).to_string()).collect::<BTreeSet<_>>();json!([frame["predicate"],frame["negative"],frame["grammaticalTense"],frame["grammaticalForm"],roles])}
fn exact_live(s:&Interaction,a:&Atom,w:&Value)->bool{s.knowledge.live_relation_beliefs(&a.predicate,a.arguments.len(),s.time).any(|b|b.id==w["belief"].as_str().unwrap_or("")&&b.atom==*a&&!b.epistemic.conditional()&&json!(b.sources)==w["sources"])}
fn project_frame(frame:&Value,bindings:&Bindings)->Result<Value,String>{let mut frame=frame.clone();for r in frame["roles"].as_array_mut().ok_or("E_STATE: event response roles")?{r["value"]=semantic::substitute(&r["value"],bindings)?;}frame["event"]=semantic::substitute(&frame["event"],bindings)?;Ok(frame)}
fn actual_groups(s:&Interaction)->Result<Vec<Group>,String>{
 let frame=&s.meaning["openEventFrame"];let query_atoms=atoms(&s.meaning)?;let mut groups=BTreeMap::<String,Group>::new();let stored=records(s);
 for solution in s.answers["solutions"].as_array().into_iter().flatten(){let bindings=decode::<Bindings>(&solution["bindings"],"native event answer binding")?;let mut expected=vec![];for q in &query_atoms{expected.push(semantic::substitute_atom(q,&bindings)?);}if expected.iter().any(|a|a.validate(true).is_err()){continue;}
  let witnesses=solution["evidence"].as_array().cloned().unwrap_or_default();if expected.iter().any(|a|!witnesses.iter().any(|w|w["atom"]==json!(a)&&exact_live(s,a,w))){continue;}
  let projected=project_frame(frame,&bindings)?;let Some(event)=projected["event"].as_str()else{continue;};let record=stored.iter().find(|r|r["event"]==event&&r["actualOriginalEventFrame"]["sourceLanguage"]==s.language);
  let frame=if let Some(original)=projected.get("actualOriginalLexicalEventFrame"){project_frame(original,&bindings)?}else{record.map(|r|r["actualOriginalEventFrame"].clone()).unwrap_or(projected.clone())};let source=record.cloned().unwrap_or(Value::Null);
  let answer_values=bindings.iter().filter(|(k,_)|k.as_str()!="event").map(|(_,v)|v.clone()).collect::<Vec<_>>();let key=json!([event,bindings]).to_string();let identity=digest("control.exact-event-response-group",&json!([s.source,event,bindings]))?;
  groups.entry(key).or_insert(Group{identity,bindings,event:event.into(),frame,witnesses,actualSourceReceipt:source,answer_values,qualification:"supported-original-event-description".into()});
 }Ok(groups.into_values().collect())
}
/// A negative event description with the exact same requested roles and
/// grammatical scope is contrary source evidence, not proof that no
/// occurrence could exist at another time. Only check this on grounded
/// role queries; unfilled WH-role absence remains unknown.
fn contrary_groups(s:&Interaction)->Result<Vec<Group>,String>{
 let f=&s.meaning["openEventFrame"];if !event_vars(f).is_empty(){return Ok(vec![]);}let mut opposite=f.clone();opposite["negative"]=json!(f["negative"]!=true);let qs=build_atoms(&opposite,true,&s.text)?;let relation=&qs[0];if !s.knowledge.query_complete(&qs){return Ok(vec![]);}
 let facts=s.knowledge.query(relation,s.time)?;let mut groups=vec![];for w in facts["positive"].as_array().into_iter().flatten(){let Some(event)=w["atom"]["arguments"][0].as_str()else{continue;};let binding=Bindings::from([("event".to_owned(),json!(event))]);let mut proofs=vec![w.clone()];let mut complete=true;for q in qs.iter().skip(1){let a=semantic::substitute_atom(q,&binding)?;let r=s.knowledge.query(&a,s.time)?;if r["status"]!="supported"||r["closureComplete"]!=true{complete=false;break;}proofs.extend(r["positive"].as_array().into_iter().flatten().cloned());}
  if complete{let frame=project_frame(&opposite,&binding)?;let stored=records(s).into_iter().find(|r|r["event"]==event&&r["actualOriginalEventFrame"]["sourceLanguage"]==s.language);let frame=stored.as_ref().map(|r|r["actualOriginalEventFrame"].clone()).unwrap_or(frame);groups.push(Group{identity:digest("control.contrary-event-description",&json!([s.source,event]))?,bindings:binding,event:event.into(),frame,witnesses:proofs,actualSourceReceipt:stored.unwrap_or_default(),answer_values:vec![],qualification:"contrary-original-event-description-not-global-absence".into()});}
 }Ok(groups)
}
pub(super) fn begin(s:&mut Interaction,grant:&Value,_c:&AtomicBool)->Result<bool,String>{
 if s.meaning["composition"]!=SCHEMA||!matches!(s.language.as_str(),"fr"|"de")||!matches!(s.meaning["act"].as_str(),Some("assert"|"query"))||s.answers["closureComplete"]!=true{return Ok(false);}
 let assertion=s.meaning["act"]=="assert";let status=s.answers["status"].as_str().unwrap_or("");let groups=if status=="supported"{actual_groups(s)?}else if !assertion&&status=="unknown"{contrary_groups(s)?}else{vec![]};if groups.is_empty(){return Ok(false);}
 let p=Cursor{schema:SCHEME.into(),identity:identity(s)?,source:s.source.clone(),language:s.language.clone(),groups,index:0,active:None,actual_surfaces:vec![],texts:vec![],assertion,correction:s.meaning["eventCorrection"].is_object()};
 let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);if crate::cognition::workspace::serialized_extent(s)?.saturating_mul(8).saturating_add(crate::cognition::workspace::serialized_extent(&p)?.saturating_mul(8))>memory{return Ok(false);}
 store(s,&p)?;s.phase="multilingual-event-realize".into();s.blocker=Value::Null;Ok(true)
}
fn original_position(row:&Value)->u64{row["sourceSpan"][0].as_u64().unwrap_or(u64::MAX)}
fn role_label(s:&Interaction,pack:&control_language_structure::multilingual_pack::Pack,row:&Value,entity:&Value)->Vec<(String,String,String)>{
 let Some(name)=entity.as_str()else{return vec![];};let profile=match name{"i"=>Some("1"),"you"=>Some("2"),"we"=>Some("1"),_=>None};let tag=row["sourceParticipantWitness"]["sourceHeadTag"].as_str().unwrap_or("");let number=feature(tag,"Number").filter(|v|matches!(*v,"Sing"|"Plur")).unwrap_or(if name=="we"{"Plur"}else{"Sing"});
 if let Some(person)=profile{let key=format!("{person}:{number}");let mut rows=pack.surface["pronounProfiles"].as_object().into_iter().flatten().filter_map(|(form,p)|p[&key].as_u64().map(|n|(n,form.clone()))).collect::<Vec<_>>();rows.sort_by_key(|(n,f)|(std::cmp::Reverse(*n),f.clone()));return rows.into_iter().map(|(_,v)|(v,person.into(),number.into())).collect();}
 let label=scoped_subject_label(s,name);if label.is_empty(){vec![]}else{vec![(label,"3".into(),number.into())]}
}
fn with_case(row:&Value,value:&str)->String{let marker=&row["actualLexicalRoleOperator"]["actualOriginalCaseMarker"];let Some(case)=marker["surface"].as_str()else{return value.into();};let before=marker["byteSpan"][0].as_u64().unwrap_or(0)<original_position(row);if before{format!("{case} {value}")}else{format!("{value} {case}")}}
fn finite_surfaces(pack:&control_language_structure::multilingual_pack::Pack,lemma:&str,tense:&str,mood:&str,person:&str,number:&str)->Vec<String>{
 let exact=pack.surface["finiteVerbForms"][lemma].as_array().into_iter().flatten().filter(|r|r["tense"]==tense&&r["mood"]==mood&&(r["person"]==person||r["person"]=="_")&&(r["number"]==number||r["number"]=="_")&&r["observations"].as_u64().unwrap_or(0)>0).filter_map(|r|r["surface"].as_str().map(str::to_owned)).collect::<BTreeSet<_>>();exact.into_iter().collect()
}
fn auxiliary_surfaces(pack:&control_language_structure::multilingual_pack::Pack,lemma:&str,tense:&str,mood:&str,person:&str,number:&str)->Vec<String>{let direct=finite_surfaces(pack,lemma,tense,mood,person,number);if !direct.is_empty(){return direct;}let Some(space)=pack.model.semantic.as_ref()else{return vec![];};space.forms.iter().filter(|(_,r)|r.iter().any(|(l,n)|l==lemma&&*n>0)).map(|(f,_)|f.clone()).collect()}
impl Search{
 fn new(s:&Interaction,pack:&control_language_structure::multilingual_pack::Pack,frame:&Value)->Result<Option<Self>,String>{
  if frame["sourceLanguage"]!=s.language||event_vars(frame).len()>0{return Ok(None);}let mut display=frame.clone();for role in display["roles"].as_array_mut().ok_or("E_STATE: event surface roles")?{let value=match role["value"].as_str(){Some("i")=>Some("you"),Some("you")=>Some("i"),Some("we")=>return Ok(None),_=>None};if let Some(value)=value{role["value"]=json!(value);}}
  let roles=display["roles"].as_array().ok_or("E_STATE: event surface roles")?;let Some(subject)=roles.iter().find(|r|r["role"]=="subject")else{return Ok(None);};let subjects=role_label(s,pack,subject,&subject["value"]);let lemma=display["sourceLemma"].as_str().unwrap_or("");let form=&display["grammaticalForm"];let morph=&display["actualOriginalMorphologicalEvidence"];let pred_position=display["actualOriginalPredicateSpan"][0].as_u64().unwrap_or(u64::MAX);let mut variants=vec![];
  for(subject_form,person,number)in subjects{let mut pieces=vec![Piece{position:original_position(subject),choices:vec![with_case(subject,&subject_form)]}];let mut valid=true;
   for row in roles.iter().filter(|r|r["role"]!="subject"){let terms=role_label(s,pack,row,&row["value"]).into_iter().map(|(label,_,_)|with_case(row,&label)).collect::<BTreeSet<_>>().into_iter().collect::<Vec<_>>();if terms.is_empty(){valid=false;break;}let marker_pos=row["actualLexicalRoleOperator"]["actualOriginalCaseMarker"]["byteSpan"][0].as_u64().unwrap_or(u64::MAX);pieces.push(Piece{position:original_position(row).min(marker_pos),choices:terms});}
   if !valid{continue;}
   if form["kind"]=="simple-finite-indicative"{let verbs=finite_surfaces(pack,lemma,form["tense"].as_str().unwrap_or("_"),form["mood"].as_str().unwrap_or("Ind"),&person,&number);if verbs.is_empty(){continue;}pieces.push(Piece{position:pred_position,choices:verbs});}
   else if form["kind"]=="active-finite-auxiliary-participle"{let auxiliary=form["auxiliaryLemma"].as_str().unwrap_or("");let verbs=auxiliary_surfaces(pack,auxiliary,form["auxiliaryTense"].as_str().unwrap_or("_"),form["auxiliaryMood"].as_str().unwrap_or("Ind"),&person,&number);let Some(participle)=morph["actualOriginalPredicateToken"]["surface"].as_str()else{continue;};if verbs.is_empty(){continue;}pieces.push(Piece{position:morph["actualOriginalAuxiliaryToken"]["byteSpan"][0].as_u64().unwrap_or(u64::MAX),choices:verbs});pieces.push(Piece{position:pred_position,choices:vec![participle.into()]});}else{continue;}
   for tok in display["actualSourceNegationTokens"].as_array().into_iter().flatten(){let Some(surface)=tok["surface"].as_str()else{valid=false;break;};let mut forms=vec![surface.to_owned()];if pack.model.language=="fr"&&matches!(surface,"ne"|"n'"){for f in ["ne","n'"]{if pack.surface["negativeForms"].get(f).is_some()&&!forms.iter().any(|v|v==f){forms.push(f.into());}}}pieces.push(Piece{position:tok["byteSpan"][0].as_u64().unwrap_or(u64::MAX),choices:forms});}
   if !valid{continue;}pieces.sort_by_key(|p|p.position);if pieces.iter().any(|v|v.position==u64::MAX){continue;}variants.push(Variant{pieces,actualSourceMorphologicalChoice:json!({"actualOutputSubjectPerson":person,"actualOutputSubjectNumber":number,"actualSourceForm":form,"actualSourceRoleOrder":display["actualOriginalRoleOrder"]})});
  }
  if variants.is_empty(){return Ok(None);}Ok(Some(Self{variants,variant:0,indices:vec![],attempts:0,display_frame:display,original_frame:frame.clone(),model_revision:pack.model.revision.clone()}))
 }
 fn next(&mut self)->Option<(String,Value)>{
  let row=self.variants.get(self.variant)?;if self.indices.is_empty(){self.indices=vec![0;row.pieces.len()];}let mut text=String::new();for(p,i)in row.pieces.iter().zip(&self.indices){let token=p.choices.get(*i)?;if !text.is_empty()&&!text.ends_with(['\'','’']){text.push(' ');}text.push_str(token);}let mut chars=text.chars();let first=chars.next()?;let mut text=format!("{}{}",first.to_uppercase(),chars.as_str());text.push('.');
  let witness=row.actualSourceMorphologicalChoice.clone();let mut carry=true;for(i,choice)in self.indices.iter_mut().enumerate().rev(){*choice+=1;if *choice<row.pieces[i].choices.len(){carry=false;break;}*choice=0;}if carry{self.variant+=1;self.indices.clear();}self.attempts=self.attempts.saturating_add(1);Some((text,witness))
 }
 fn complete(&self)->bool{self.variant>=self.variants.len()}
}
fn verify_candidate(s:&Interaction,pack:&control_language_structure::multilingual_pack::Pack,search:&Search,text:&str,grant:&Value,c:&AtomicBool)->Result<Option<Value>,String>{
 if search.model_revision!=pack.model.revision{return Err("E_INTEGRITY: source event surface model changed".into());}let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);let graph=control_language_structure::analyze(&pack.model,text,memory/2,c)?;let mut rows=candidates(s,text,pack,&graph,0,grant,c)?;let decisive=graph["tokens"].as_array().is_some_and(|tokens|tokens.iter().filter(|n|matches!(rel(n).split(':').next().unwrap_or(""),"root"|"nsubj"|"obj"|"iobj"|"obl"|"aux"|"case")).all(|n|n["decisionMargin"].as_i64().unwrap_or(0)>256));
 if !decisive||rows.is_empty(){let lattice=control_language_structure::joint_structure::analyze_hypotheses(&pack.model,text,6,8,memory/4,c)?;rows=read_rows(s,text,pack,&graph,&lattice,grant,c)?;}
 let wanted=frame_signature(&search.display_frame);if rows.is_empty()||rows.iter().any(|r|!r["unresolvedEventReferences"].as_array().is_some_and(Vec::is_empty)||frame_signature(&r["meaning"]["openEventFrame"])!=wanted){return Ok(None);}
 Ok(Some(json!({"text":text,"actualOriginalSemanticFrame":search.original_frame,"actualReplayedOutputPerspectiveFrame":search.display_frame,"actualIndependentGeneratedEventReading":rows[0]["meaning"]["openEventFrame"],"actualIndependentGeneratedEventStructure":rows[0]["sourceEvidence"],"actualReversibleSpeakerAddresseeProjection":true,"actualAllOriginalRoleAndMorphologyScopePreserved":true,"exactSemanticReplay":true,"originalSourceNotNewObservation":true})))
}
fn group_text(s:&Interaction,g:&Group,surface:Option<&Value>)->String{
 let values=g.answer_values.iter().map(|v|text_for(s,v)).collect::<Vec<_>>();let opposite=g.qualification.starts_with("contrary");
 if let Some(row)=surface{let surface=row["text"].as_str().unwrap_or("");if !surface.is_empty(){if opposite{return format!("{} {}",if s.language=="de"{"Die ursprüngliche Angabe beschreibt das Gegenteil:"}else{"L’information rapportée décrit le contraire :"},surface);}return surface.into();}}
 if !values.is_empty(){return format!("{}.",values.join(", "));}
 // Preserve the actual verified source polarity, while explicitly
 // separating lack of surface realization from lack of semantic proof.
 if opposite{if s.language=="de"{"Die Quelle berichtet das Gegenteil; das ist keine globale Aussage über alle möglichen Ereignisse."}else{"La source rapporte le contraire ; cela ne prouve pas l'absence de tout autre événement."}.into()}
 else if s.language=="de"{"Die vorliegenden Angaben bestätigen das beschriebene Ereignis."}else{"Les éléments disponibles confirment l’événement décrit."}.into()
}
pub(super) fn advance(s:&mut Interaction,grant:&Value,c:&AtomicBool)->Result<(),String>{
 let saved=s.discourse[FIELD].clone();if saved["digest"]!=digest("control.source-event-response",&saved["body"])?{return Err("E_INTEGRITY: native event response checkpoint".into());}let mut p:Cursor=decode(&saved["body"],"native multilingual event response")?;if p.schema!=SCHEME||p.identity!=identity(s)?||p.source!=s.source||p.language!=s.language||p.index>p.groups.len(){return Err("E_CONTINUATION: event response source changed".into());}
 let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);let pack=match control_language_structure::multilingual_pack::get(&p.language,memory){Ok(Some(v))=>v,Ok(None)=>return Err("E_LANGUAGE: original event response language unavailable".into()),Err(e)if e.starts_with("E_RESOURCE")=>{s.blocker=json!({"kind":"memory","detail":e});return Ok(());},Err(e)=>return Err(e)};let mut work=grant["work"].as_u64().unwrap_or(0);let held=crate::cognition::workspace::serialized_extent(s)?.saturating_mul(8);
 while p.index<p.groups.len(){if c.load(Ordering::Acquire){store(s,&p)?;s.blocker=json!({"kind":"interrupted","actualEventResponseWorkRetained":true});return Ok(());}let extent=held.saturating_add(crate::cognition::workspace::serialized_extent(&p)?.saturating_mul(8));if extent>memory{store(s,&p)?;s.blocker=json!({"kind":"memory","minimumMemoryBytes":extent,"actualEventResponseWorkRetained":true});return Ok(());}if work<64{store(s,&p)?;s.blocker=json!({"kind":"primitive-grant","detail":"native event sentence realization work budget","minimumWork":64,"actualEventResponseWorkRetained":true});return Ok(());}
  let g=&p.groups[p.index];if p.active.is_none(){p.active=Search::new(s,pack,&g.frame)?;if p.active.is_none(){p.texts.push(group_text(s,g,None));p.actual_surfaces.push(json!({"group":g.identity,"actualOriginalEventFrame":g.frame,"actualVerifiedWitnesses":g.witnesses,"sourceNaturalSurfaceQualified":false}));p.index+=1;work-=1;s.total_work=s.total_work.saturating_add(1);continue;}}
  let search=p.active.as_mut().ok_or("E_STATE: event surface search")?;let before=search.clone();let Some((candidate,form))=search.next()else{p.texts.push(group_text(s,g,None));p.actual_surfaces.push(json!({"group":g.identity,"actualOriginalEventFrame":g.frame,"actualVerifiedWitnesses":g.witnesses,"actualNativeSurfaceCandidatesAttempted":search.attempts,"sourceNaturalSurfaceQualified":false}));p.active=None;p.index+=1;continue;};let mut local=grant.clone();local["work"]=json!(work);
  match verify_candidate(s,pack,search,&candidate,&local,c){Ok(Some(mut row))=>{row["actualSourceMorphologicalChoice"]=form;row["actualNativeSurfaceCandidatesAttempted"]=json!(search.attempts);row["actualVerifiedWitnesses"]=json!(g.witnesses);row["group"]=json!(g.identity);p.texts.push(group_text(s,g,Some(&row)));p.actual_surfaces.push(row);p.active=None;p.index+=1;},Ok(None)=>{},Err(e)if e.starts_with("E_RESOURCE")||e.starts_with("E_CANCELLED")=>{p.active=Some(before);store(s,&p)?;s.blocker=json!({"kind":if e.starts_with("E_CANCELLED"){"interrupted"}else{"primitive-grant"},"detail":e,"actualEventResponseWorkRetained":true});return Ok(());},Err(e)=>return Err(e)}
  work=work.saturating_sub(64);s.total_work=s.total_work.saturating_add(64);
 }
 let mut text=p.texts.join(" ");if p.assertion{let intro=match(s.language.as_str(),p.correction){("de",true)=>"Ich habe das ursprüngliche Ereignis entsprechend deiner Korrektur neu festgehalten.",("fr",true)=>"J’ai retenu l’événement corrigé.",("de",false)=>"Ich habe diese Beschreibung festgehalten.",_=>"J’ai noté cette description."};text=format!("{intro} {text}");}
 if !p.assertion{s.meaning["targetEvents"]=json!(p.groups.iter().map(|g|g.event.clone()).collect::<BTreeSet<_>>());}s.answers["actualNativeMultilingualEventResponse"]=json!({"actualOriginalEventAnswerGroups":p.groups,"actualNativeEventSurfaces":p.actual_surfaces,"actualOutputPerspectivePreserved":true,"actualNoUnverifiedWorldFactAdded":true,"actualAllOriginalVerifiedWitnessesRetained":true});if p.groups.iter().all(|g|g.qualification.starts_with("contrary")){s.answers["status"]=json!("source-contrary-event-description");}s.responses.push(json!({"text":text,"basis":"native source-qualified event proof and independently replayed output perspective"}));s.discourse.as_object_mut().map(|d|d.remove(FIELD));s.phase="done".into();s.blocker=Value::Null;Ok(())
}
