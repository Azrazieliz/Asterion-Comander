//! Recursively compose finite clausal complements as semantic terms rather
//! than flattening attributed beliefs, predictions or speech into world
//! facts. Existing term unification then reasons over exact nested content,
//! including independent negation and interrogative roles.
use super::*;
const SCHEMA:&str="asterion.control.propositional-scope/1";
#[derive(Clone)]
enum Content{Nominal(Value),Clause(Box<Clause>)}
#[derive(Clone)]
struct Clause{subject:Value,content:Content,verb:String,negative:bool,spans:Value}
struct Composer<'a>{s:&'a Interaction,text:&'a str,nodes:&'a [Value],covered:BTreeSet<u64>,active:BTreeSet<u64>,answer_count:usize,clause_count:usize}
impl<'a> Composer<'a>{
 fn node(&self,id:u64)->Option<Value>{self.nodes.iter().find(|n|n["id"].as_u64()==Some(id)).cloned()}
 fn nominal(&mut self,id:u64,slot:usize,ask:bool)->Option<(Value,Value)>{
  let node=self.node(id)?;let (text,ids,span)=phrase(self.nodes,id,self.text)?;
  if !ids.iter().all(|id|self.covered.insert(*id)){return None;}
  let value=if interrogative_role(&node,&text,ask){self.answer_count+=1;json!({"var":"answer"})}else{dialogue::open_frame_term(self.s,&text,slot,ask).ok()?};
  Some((value,span))
 }
 fn clause(&mut self,id:u64,depth:usize,ask:bool)->Option<Clause>{
  if depth>4||!self.active.insert(id)||!self.covered.insert(id){return None;}self.clause_count+=1;
  let node=self.node(id)?;if node["partOfSpeech"]!="VERB"{return None;}
  let tag=node["tag"].as_str()?;if tag.contains("Mood=Imp")||tag.contains("Tense=Past")||tag.contains("VerbForm=Ger")||tag.contains("VerbForm=Part"){return None;}
  let mut subject=None;let mut object=None;let mut complement=None;let mut negative=false;let mut marker:Option<Value>=None;
  for n in self.nodes.iter().filter(|n|n["head"].as_u64()==Some(id)){
   let kid=n["id"].as_u64()?;let word=n["surface"].as_str()?.to_ascii_lowercase();
   match n["relation"].as_str()?{
    "mark"|"obj"|"ccomp" if depth>0&&marker.is_none()&&word=="that"&&matches!(n["partOfSpeech"].as_str(),Some("SCONJ"|"PRON"))=>{marker=Some(json!({"span":n["byteSpan"],"originalGrammaticalRelation":n["relation"],"recoveredComplementizer":n["relation"]!="mark"}));self.covered.insert(kid);},
    "nsubj" if subject.is_none()=>subject=Some(kid),"obj" if object.is_none()=>object=Some(kid),"ccomp" if complement.is_none()=>complement=Some(kid),
    "aux" if matches!(word.as_str(),"do"|"does")=>{self.covered.insert(kid);},
    "neg"|"advmod" if !negative&&matches!(word.as_str(),"not"|"n't")=>{negative=true;self.covered.insert(kid);},
    "punct"=>{self.covered.insert(kid);},
    _=>return None,
   }
  }
  let (subject,subject_span)=self.nominal(subject?,0,ask)?;
  if marker.as_ref().is_some_and(|m|m["span"][1].as_u64().zip(subject_span[0].as_u64()).is_none_or(|(a,b)|a>b)){return None;}
  let (content,object_span)=match(object,complement){
   (Some(o),None)=>{let (term,span)=self.nominal(o,1,ask)?;(Content::Nominal(term),span)},
   (None,Some(c))=>{let embedded=self.clause(c,depth+1,ask)?;let span=embedded.spans.clone();(Content::Clause(Box::new(embedded)),span)},
   _=>return None,
  };
  self.active.remove(&id);
  Some(Clause{subject,content,verb:node["surface"].as_str()?.into(),negative,spans:json!({"subject":subject_span,"predicate":node["byteSpan"],"content":object_span,"complementMarker":marker})})
 }
}
fn expand(model:&control_language_structure::StructureModel,c:&Clause,memory:u64,cancel:&AtomicBool,lex:&mut LexicalRecovery)->Result<Vec<(Atom,Value)>,String>{
 let children=match &c.content{
  Content::Nominal(value)=>vec![(value.clone(),Value::Null)],
  Content::Clause(child)=>expand(model,child,memory,cancel,lex)?.into_iter().map(|(a,e)|(json!({"proposition":a}),e)).collect(),
 };
 let mut output=vec![];
 for lemma in lex.verbs(model,&c.verb,memory,cancel)?{
  let Some(predicate)=lemma["lemma"].as_str()else{continue;};
  for (term,child) in &children{
   let atom=Atom{predicate:predicate.into(),arguments:vec![c.subject.clone(),term.clone()],negative:c.negative};
   if atom.validate(false).is_err(){continue;}
   output.push((atom,json!({"sourceSpans":c.spans,"lexicalEvidence":lemma,"nestedContent":child,"scopePreserved":true})));
   if output.len()>64{return Ok(vec![]);}
  }
 }
 Ok(output)
}
fn derive(s:&Interaction,text:&str,model:&control_language_structure::StructureModel,g:&Value,rank:usize,memory:u64,cancel:&AtomicBool,lex:&mut LexicalRecovery)->Result<Vec<Value>,String>{
 let Some(nodes)=g["tokens"].as_array()else{return Ok(vec![]);};
 let Some(root)=nodes.iter().find(|n|n["head"]==0&&n["partOfSpeech"]=="VERB").and_then(|n|n["id"].as_u64())else{return Ok(vec![]);};
 let ask=text.trim_end().ends_with('?');let mut composer=Composer{s,text,nodes,covered:BTreeSet::new(),active:BTreeSet::new(),answer_count:0,clause_count:0};
 let Some(clause)=composer.clause(root,0,ask)else{return Ok(vec![]);};
 if composer.clause_count<2||composer.answer_count>1||nodes.iter().any(|n|n["id"].as_u64().is_none_or(|id|!composer.covered.contains(&id))){return Ok(vec![]);}
 let mut result=vec![];
 for (atom,evidence) in expand(model,&clause,memory,cancel,lex)?{
  if atom.validate(!ask).is_err(){continue;}
  result.push(json!({"meaning":{"act":if ask{"query"}else{"assert"},"atoms":[atom],"composition":SCHEMA,"scopeDepth":composer.clause_count},"sourceEvidence":evidence,"coveredTokens":composer.covered,"structureRank":rank}));
 }
 Ok(result)
}
pub(super) fn begin(s:&mut Interaction,grant:&Value,cancel:&AtomicBool)->Result<bool,String>{
 if !registered_utterance(&s.source)||!s.meaning.is_null()||!matches!(s.language.as_str(),"auto"|"en"){return Ok(false);}
 // Trigger structural competition only for plausible matrix-plus-clause
 // material. Without an explicit complement marker, the regular upstream
 // grammar owns the original utterance rather than forcing scope.
 if !s.text.split_whitespace().any(|w|w.eq_ignore_ascii_case("that")){return Ok(false);}
 let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);use control_language_structure::embedded;
 let newly_loaded=if embedded::loaded(){0}else{embedded::RESIDENT_BYTES};
 let model=match embedded::model(memory){Ok(m)=>m,Err(e)if e.starts_with("E_RESOURCE")=>return Ok(false),Err(e)=>return Err(e)};
 let available=memory.saturating_sub(newly_loaded);
 let baseline=control_language_structure::analyze(model,&s.text,available,cancel)?;
 let lattice=control_language_structure::joint_structure::analyze_hypotheses(model,&s.text,6,8,available/4,cancel)?;
 let mut lex=LexicalRecovery::new(available);
 let candidates=candidates(s,model,&baseline,&lattice,available,cancel,&mut lex)?;
 admit(s,candidates)
}
pub(super) fn candidates(s:&Interaction,model:&control_language_structure::StructureModel,baseline:&Value,lattice:&Value,memory:u64,cancel:&AtomicBool,lex:&mut LexicalRecovery)->Result<Vec<Value>,String>{
 let mut candidates=derive(s,&s.text,model,baseline,0,memory,cancel,lex)?;
 for (i,row) in lattice["hypotheses"].as_array().into_iter().flatten().enumerate(){candidates.extend(derive(s,&s.text,model,&row["graph"],i+1,memory,cancel,lex)?);}
 let mut seen=BTreeSet::new();candidates.retain(|c|seen.insert(c["meaning"].to_string()));Ok(candidates)
}
pub(super) fn admit(s:&mut Interaction,mut candidates:Vec<Value>)->Result<bool,String>{
 if candidates.is_empty(){return Ok(false);}
 if candidates.len()>1{
  reject(s,"propositional-scope-ambiguity",json!({"candidateCount":candidates.len(),"originalUtterancePreserved":true}));return Ok(true);
 }
 let candidate=candidates.remove(0);s.meaning=candidate["meaning"].clone();
 s.meaning["openSourceAdmission"]=json!({"originalUtteranceSource":s.source,"completeSourceCoverage":true,"nestedPropositionNotAssertedAsWorldFact":true,"externalEffectsAuthorized":false});
 s.interpretations=json!([{"meaning":s.meaning,"originalScopedStructure":candidate,"externalEffectsAuthorized":false}]);
 s.pending=None;s.phase="interpret".into();s.blocker=Value::Null;s.language="en".into();experience(s,"language.recursive-propositional-scope",1,Some(true),Value::Null);Ok(true)
}
/// Verbalize a verified nested binding without promoting its content to a
/// fact. Leaf clauses reuse the same lexical/structural native realizer;
/// nested clauses are generated from actual corpus forms then independently
/// replayed through full source scope admission.
pub(super) fn render_content(s:&Interaction,atom:&Value,grant:&Value,cancel:&AtomicBool,depth:usize)->Result<Option<String>,String>{
 if depth>4{return Ok(None);}
 let Ok(a)=decode::<Atom>(atom,"attributed proposition")else{return Ok(None);};
 if a.validate(true).is_err()||a.arguments.len()!=2{return Ok(None);}
 if a.arguments[1].is_string(){return dialogue::realize_scoped_leaf(s,atom,grant,cancel);}
 let Some(subject)=a.arguments[0].as_str()else{return Ok(None);};
 let Some(inner)=a.arguments[1].get("proposition")else{return Ok(None);};
 let Some(content)=render_content(s,inner,grant,cancel,depth+1)?else{return Ok(None);};
 let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);use control_language_structure::embedded;
 let model=embedded::model(memory)?;let Some(space)=&model.semantic else{return Ok(None);};
 let subject=dialogue::scoped_subject_label(s,subject);
 let singular=!matches!(subject.to_ascii_lowercase().as_str(),"i"|"we"|"you"|"they");
 let mut forms=space.forms.iter().filter_map(|(form,lemmas)|{
  if !(form.chars().all(char::is_alphabetic)&&(if singular&&!a.negative{form!=&a.predicate&&form.ends_with('s')}else{form==&a.predicate})){return None;}
  lemmas.iter().find(|(lemma,_)|lemma==&a.predicate).map(|(_,count)|(form.clone(),*count))
 }).collect::<Vec<_>>();
 forms.sort_by(|a,b|b.1.cmp(&a.1).then(a.0.cmp(&b.0)));let mut verified=BTreeSet::new();
 for (form,_) in forms.into_iter().take(6){
  let verb=if a.negative{format!("{} not {form}",if singular{"does"}else{"do"})}else{form};
  let text=format!("{subject} {verb} that {}",content.trim());
  let baseline=control_language_structure::analyze(model,&text,memory/4,cancel)?;
  let lattice=control_language_structure::joint_structure::analyze_hypotheses(model,&text,6,8,memory/4,cancel)?;
  let mut lex=LexicalRecovery::new(memory);
  let mut candidates=derive(s,&text,model,&baseline,0,memory,cancel,&mut lex)?;
  for (i,row) in lattice["hypotheses"].as_array().into_iter().flatten().enumerate(){candidates.extend(derive(s,&text,model,&row["graph"],i+1,memory,cancel,&mut lex)?);}
  let meanings=candidates.iter().map(|r|r["meaning"]["atoms"][0].to_string()).collect::<BTreeSet<_>>();
  if meanings.len()==1&&meanings.contains(&atom.to_string()){verified.insert(text);}
 }
 Ok(if verified.len()==1{verified.pop_first()}else{None})
}
pub(super) fn reply(s:&Interaction,grant:&Value,cancel:&AtomicBool)->Result<Option<String>,String>{
 if s.answers["closureComplete"]!=true||!s.answers["conflicts"].as_array().is_some_and(Vec::is_empty){return Ok(None);}
 let status=s.answers["status"].as_str().unwrap_or("");
 let scoped=s.meaning["composition"]==SCHEMA;
 if scoped&&s.meaning["act"]=="assert"&&status=="supported"{return Ok(Some("I retained your statement as an attribution, without treating its embedded content as an independently established fact.".into()));}
 if s.meaning["act"]!="query"{return Ok(None);}
 if scoped&&status=="unknown"{return Ok(Some("I don't have evidence establishing that attribution.".into()));}
 if scoped&&status=="refuted"{return Ok(Some("That conflicts with the attributed statements I have.".into()));}
 if status!="supported"{return Ok(None);}
 let mut contents=BTreeMap::<String,Value>::new();let mut names=BTreeSet::new();
 for solution in s.answers["solutions"].as_array().into_iter().flatten(){
  for v in solution["bindings"].as_object().into_iter().flat_map(|m|m.values()){
   if let Some(atom)=v.get("proposition"){contents.insert(atom.to_string(),atom.clone());}
   else if let Some(name)=v.as_str(){names.insert(name.to_owned());}
  }
 }
 if !contents.is_empty(){
  let mut utterances=vec![];
  for atom in contents.values().take(8){
   if let Some(text)=render_content(s,atom,grant,cancel,0)?{utterances.push(text)}
   else{utterances.push(format!("Structured content: {atom}"));}
  }
  return Ok(Some(format!("The attributed content is: {}",utterances.join(" "))));
 }
 if scoped{return Ok(Some(if names.is_empty(){"Yes, the attribution is supported by what you told me.".into()}else{format!("{} — according to your earlier statements.",names.into_iter().map(|n|dialogue::scoped_subject_label(s,&n)).collect::<Vec<_>>().join(", "))}));}
 Ok(None)
}
