//! Native canonical-role generation without a whole original sentence.
//! Source-trained finite morphology, lexical forms and observed constituent
//! order supply candidate domains. Typed role, modifier and embedded-clause
//! scope compose a projective surface program; renewable breadth-first
//! search independently reparses each output to its entire admitted meaning.
//! This is language generation, not a quoted original sentence or a new fact.
use super::*;
use super::surface::ResultState;
use std::{collections::VecDeque,ops::Bound::{Excluded,Unbounded}};
#[path="canonical_surface/target_projection.rs"] mod target_projection;
#[path="canonical_surface/source_inverse.rs"] mod source_inverse;
#[path="canonical_surface/order_memory.rs"] mod order_memory;
use target_projection::Target;
const SCHEMA:&str="asterion.control.canonical-scoped-surface/1";
const PREPARATION:&str="asterion.control.canonical-scoped-surface-source-preparation/1";
#[derive(Clone,Serialize,Deserialize)]
struct Form{surface:String,evidence:Value}
#[derive(Clone,Serialize,Deserialize)]
struct Leaf{kind:String,forms:Vec<Form>,#[serde(default)] grammar_role:String}
#[derive(Clone,Serialize,Deserialize)]
#[serde(tag="kind",content="index",rename_all="camelCase")]
enum Part{Leaf(usize),Group(usize)}
#[derive(Clone,Serialize,Deserialize)]
struct Group{kind:String,parts:Vec<Part>,permutable:bool,#[serde(default)] grammar_role:String}
#[derive(Clone,Serialize,Deserialize)]
struct State{lexical:Vec<usize>,orders:Vec<Vec<usize>>,first_axis:usize}
#[derive(Clone,Serialize,Deserialize)]
struct Expansion{state:State,next_axis:usize,#[serde(default)] prioritized_axes:Vec<usize>}
#[derive(Clone,Serialize,Deserialize)]
struct Preparation{schema:String,binding:String,atom:Atom,target:Target,language:String,query:bool,grammar_revision:String,source_inventory_revision:Value,wanted:BTreeSet<String>,#[serde(default)] pending_wanted:BTreeSet<String>,found:BTreeMap<String,Vec<Form>>,stage:String,last:Option<String>,work:u64,#[serde(default)] indexed_prefix_used:bool,#[serde(default)] completed_lemmas_reused:usize}
#[derive(Clone,Serialize,Deserialize)]
struct Program{
 schema:String,binding:String,atom:Atom,target:Target,language:String,query:bool,
 grammar_revision:String,source_inventory_revision:Value,
 leaves:Vec<Leaf>,groups:Vec<Group>,root:usize,frontier:VecDeque<State>,#[serde(default)] priority_frontier:VecDeque<(State,Value)>,
 attempts:u64,work:u64,preparation_work:u64,#[serde(default)] productive_order_preparation_work:u64,#[serde(default)] expansion:Option<Expansion>,
 #[serde(default)] exact_text_competing_meaning:BTreeMap<String,Value>,#[serde(default)] exact_unresolved_lattice_memo:BTreeSet<String>,#[serde(default)] direct_competing_rejections:u64,#[serde(default)] exact_rejection_memo_reuses:u64,#[serde(default)] lattice_attempts:u64,
}
struct Builder<'a>{s:&'a Interaction,model:&'a control_language_structure::StructureModel,pack:Option<&'a control_language_structure::multilingual_pack::Pack>,inventory:&'a Value,leaves:Vec<Leaf>,groups:Vec<Group>,inverse:BTreeMap<String,Vec<Form>>,memory:u64,cancel:&'a AtomicBool}
fn binding(s:&Interaction,a:&Atom,query:bool)->Result<String,String>{digest("control.canonical-scoped-surface-binding",&json!([s.source,s.knowledge.revision,s.time,s.language,a,query,super::super::super::meaning_context::project_identity(s)]))}
fn seal(p:&Program)->Result<Value,String>{let body=json!(p);Ok(json!({"schema":SCHEMA,"body":body,"digest":digest("control.canonical-scoped-surface-cursor",&body)?}))}
fn safe_text(text:&str)->bool{!text.trim().is_empty()&&!text.chars().any(|c|c.is_control())}
fn identity_forms(v:&Value)->Option<Vec<String>>{let rows=v["alternatives"].as_array()?;let mut result=rows.iter().map(Value::as_str).collect::<Option<Vec<_>>>()?.into_iter().filter(|v|safe_text(v)).map(str::to_owned).collect::<Vec<_>>();result.sort();result.dedup();(!result.is_empty()).then_some(result)}
fn unique_forms(mut forms:Vec<Form>)->Vec<Form>{let mut seen=BTreeSet::new();forms.retain(|f|safe_text(&f.surface)&&seen.insert(f.surface.clone()));forms}
fn perspective(term:&Value)->Option<&'static str>{match term.as_str(){Some("i")=>Some("2"),Some("you")=>Some("1"),_=>None}}
fn role_dependency(role:&str)->&str{match role.split(':').next().unwrap_or(role){"subject"=>"nsubj","object"=>"obj","indirect-object"=>"iobj",_=>"obl"}}
fn role_priority(role:&str)->usize{match role.split(':').next().unwrap_or(role){"subject"=>0,"predicate"=>1,"object"=>2,"indirect-object"=>3,"particle"=>4,"modifier"=>5,"temporal"=>6,"location"=>7,"oblique"=>8,"embedded"=>9,_=>10}}
fn tree_priority(role:&str)->usize{match role.split(':').next().unwrap_or(role){"mark"|"case"=>0,"det"|"nummod"=>1,"nsubj"|"csubj"=>2,"aux"|"cop"=>3,"amod"|"compound"|"flat"|"fixed"=>4,"head"=>5,"obj"|"iobj"=>6,"advmod"|"obl"|"nmod"=>7,"acl"|"advcl"|"xcomp"|"ccomp"=>8,"cc"|"conj"=>9,_=>10}}
fn join_tokens(language:&str,values:&[String])->String{let mut result=String::new();for text in values{let text=text.trim();if text.is_empty(){continue;}if !result.is_empty()&&language!="ja"&&!result.ends_with(['\'','’'])&&!text.starts_with(['\'','’',',','.',':',';','?','!']){result.push(' ');}result.push_str(text);}result}
fn cap(text:&str)->String{let mut chars=text.chars();chars.next().map(|c|format!("{}{}",c.to_uppercase(),chars.as_str())).unwrap_or_default()}
fn preparation_cursor(p:&Preparation)->Result<Value,String>{let body=json!(p);Ok(json!({"schema":PREPARATION,"body":body,"digest":digest("control.canonical-scoped-source-preparation-cursor",&body)?}))}
fn prepare_wanted(target:&Target,query:bool)->BTreeSet<String>{
 let a=&target.atom;let mut wanted=BTreeSet::new();let Some(frame)=a.arguments.get(1)else{return wanted;};let scope=&frame["scope"];
 wanted_identity(scope,&mut wanted);
 let en_support=a.arguments.first().is_some_and(|p|p["language"]=="en")&&(a.negative||query&&frame["roles"].as_array().is_none_or(|r|!r.iter().any(|r|r["role"]=="subject"&&!semantic::variables(&r["operand"]["term"]).is_empty())));
 if en_support||scope["auxiliaryOperators"].as_array().is_some_and(|v|!v.is_empty()){wanted.extend(target.predicates.iter().filter_map(|p|p["lemma"].as_str()).map(str::to_owned));}
 for row in frame["roles"].as_array().into_iter().flatten(){if row["operand"]["mode"]=="source-bare-description"||row["operand"]["display"].as_str().is_none_or(|v|!safe_text(v)){wanted_identity(&row["operand"],&mut wanted);}if let Some((_,encoded))=row["role"].as_str().and_then(|v|v.split_once(':')){if let Ok(cases)=serde_json::from_str::<Value>(encoded){wanted_identity(&cases,&mut wanted);}}}wanted
}
fn prepare(s:&Interaction,a:&Atom,query:bool,model:&control_language_structure::StructureModel,pack:Option<&control_language_structure::multilingual_pack::Pack>,inventory:&Value,cursor:&mut Value,grant:&Value,c:&AtomicBool)->Result<(Option<(Target,BTreeMap<String,Vec<Form>>,u64)>,u64,Option<String>),String>{
 let mut work=0u64;let mut p=if cursor.is_null(){let Some(target)=target_projection::project(s,a,grant,c)?else{return Ok((None,0,Some("E_SOURCE: no independently qualified canonical target-language role projection".into())));};let wanted=prepare_wanted(&target,query);
  let seed=source_inverse::bootstrap(model,pack,inventory,&wanted,grant,c)?;work=seed.work;
  Preparation{schema:PREPARATION.into(),binding:binding(s,a,query)?,atom:a.clone(),target,language:s.language.clone(),query,grammar_revision:model.revision.clone(),source_inventory_revision:inventory["revision"].clone(),wanted,pending_wanted:seed.pending,found:seed.found,stage:seed.stage,last:seed.last,work:0,indexed_prefix_used:seed.indexed_prefix_used,completed_lemmas_reused:seed.completed_lemmas_reused}}
 else{if cursor["schema"]!=PREPARATION||cursor["digest"]!=digest("control.canonical-scoped-source-preparation-cursor",&cursor["body"])?{return Err("E_INTEGRITY: canonical scoped original lexical cursor".into());}let mut p=decode::<Preparation>(&cursor["body"],"canonical source grammar lexical preparation")?;if p.binding!=binding(s,a,query)?||p.atom!=*a||p.grammar_revision!=model.revision||p.source_inventory_revision!=inventory["revision"]||p.wanted!=prepare_wanted(&p.target,query)||!p.pending_wanted.is_subset(&p.wanted){return Err("E_INTEGRITY: canonical lexical preparation source changed".into());}
  // Backward compatible older exact cursor had no source inverse prefix.
  if cursor["body"].get("pending_wanted").is_none(){p.pending_wanted=p.wanted.clone();}p};
 let maximum=grant["work"].as_u64().unwrap_or(0);let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);let mut resident=crate::cognition::workspace::serialized_extent(&p)?.saturating_mul(8);
 if p.wanted.is_empty(){*cursor=Value::Null;return Ok((Some((p.target,BTreeMap::new(),p.work)),work,None));}
 loop{
  if resident>memory/4{resident=crate::cognition::workspace::serialized_extent(&p)?.saturating_mul(8);if resident>memory/4{p.work=p.work.saturating_add(work);*cursor=preparation_cursor(&p)?;return Ok((None,work,Some("E_RESOURCE: native original lexical realization inventory memory".into())));}}
  if p.stage=="complete"{for rows in p.found.values_mut(){rows.sort_by_key(|r|(std::cmp::Reverse(r.evidence["actualOriginalAttestedLexicalSurfaceCount"].as_u64().unwrap_or(1)),r.surface.clone()));let forms=std::mem::take(rows);*rows=unique_forms(forms);}
   source_inverse::remember(model,inventory,&p.found,memory);p.target.proof["actualImmutableOriginalSourceInversePrefixReused"]=json!(p.indexed_prefix_used);p.target.proof["actualCompletedOriginalLemmaLookupsReused"]=json!(p.completed_lemmas_reused);
   *cursor=Value::Null;return Ok((Some((p.target,p.found,p.work.saturating_add(work))),work,None));}
  if work>=maximum||c.load(Ordering::Acquire){p.work=p.work.saturating_add(work);*cursor=preparation_cursor(&p)?;return Ok((None,work,None));}
  if p.stage=="semantic"{let Some(space)=&model.semantic else{p.stage="foreign".into();p.last=None;continue;};let next=match p.last.as_ref(){Some(last)=>space.forms.range::<String,_>((Excluded(last.clone()),Unbounded)).next(),None=>space.forms.iter().next()};
   let Some((surface,rows))=next else{p.stage="foreign".into();p.last=None;continue;};p.last=Some(surface.clone());work+=1;
   for (lemma,count)in rows{if p.pending_wanted.contains(lemma){let v=Form{surface:surface.clone(),evidence:json!({"actualOriginalSourceLemma":lemma,"actualOriginalAttestedLexicalSurfaceCount":count,"actualSourceSemanticRevision":space.revision})};resident=resident.saturating_add(crate::cognition::workspace::serialized_extent(&v)?.saturating_mul(16));p.found.entry(lemma.clone()).or_default().push(v);}}
   continue;
  }
  if p.stage=="foreign"{let Some(pack)=pack else{p.stage="complete".into();continue;};let next=match p.last.as_ref(){Some(last)=>pack.finite_source_lemmas.range::<String,_>((Excluded(last.clone()),Unbounded)).next(),None=>pack.finite_source_lemmas.iter().next()};
   let Some((surface,lemmas))=next else{p.stage="complete".into();continue;};p.last=Some(surface.clone());work+=1;
   for lemma in lemmas{if p.pending_wanted.contains(lemma){let v=Form{surface:surface.clone(),evidence:json!({"actualOriginalSourceLemma":lemma,"actualOriginalFiniteMorphologySurface":surface,"actualSourceMorphologyInventoryRevision":pack.surface["revision"]})};resident=resident.saturating_add(crate::cognition::workspace::serialized_extent(&v)?.saturating_mul(16));p.found.entry(lemma.clone()).or_default().push(v);}}
   continue;
  }
  return Err("E_INTEGRITY: unknown native canonical lexical preparation stage".into());
 }
}
fn wanted_identity(v:&Value,wanted:&mut BTreeSet<String>){let mut pending=vec![v];while let Some(v)=pending.pop(){match v{Value::Object(m)=>{if let Some(rows)=m.get("alternatives").and_then(Value::as_array){wanted.extend(rows.iter().filter_map(Value::as_str).map(str::to_owned));}pending.extend(m.values());},Value::Array(a)=>pending.extend(a),_=>{}}}}
impl Builder<'_>{
 fn leaf(&mut self,kind:&str,forms:Vec<Form>)->Option<Part>{let forms=unique_forms(forms);if forms.is_empty(){return None;}let i=self.leaves.len();self.leaves.push(Leaf{kind:kind.into(),forms,grammar_role:order_memory::anonymous_role(kind)});Some(Part::Leaf(i))}
 fn group(&mut self,kind:&str,parts:Vec<Part>,permutable:bool)->Option<Part>{if parts.is_empty(){return None;}let i=self.groups.len();self.groups.push(Group{kind:kind.into(),parts,permutable,grammar_role:order_memory::anonymous_role(kind)});Some(Part::Group(i))}
 fn annotate_part(&mut self,part:&Part,role:&str){let tag=order_memory::anonymous_role(role);match part{Part::Leaf(i)=>self.leaves[*i].grammar_role=tag,Part::Group(i)=>self.groups[*i].grammar_role=tag}}
 fn lexical(&self,identity:&Value)->Option<Vec<Form>>{if identity["language"]!=self.model.language{return None;}let lemmas=identity_forms(identity)?;let mut forms=vec![];for lemma in lemmas{if let Some(rows)=self.inverse.get(&lemma){forms.extend(rows.clone());}forms.push(Form{surface:lemma.clone(),evidence:json!({"actualOriginalSourceLexicalLemmaOperand":lemma,"actualOriginalCanonicalLexicalIdentity":identity,"inflectionStillRequiresNativeReplay":true})});}Some(unique_forms(forms))}
 fn tree(&mut self,tree:&Value)->Option<Part>{
  let identity=&tree["lexicalIdentity"];let domain=self.lexical(identity)?;let head=self.leaf("source-lexical-tree-head",domain)?;let mut items=vec![(tree_priority("head"),head)];
  for child in tree["children"].as_array()?{let relation=child["relation"].as_str()?;let item=self.tree(child)?;self.annotate_part(&item,relation);items.push((tree_priority(relation),item));}
  items.sort_by_key(|r|r.0);self.group("source-dependent-constituent-tree",items.into_iter().map(|(_,v)|v).collect(),true)
 }
 /// Compose an unfamiliar nominal expression from the actual typed
 /// operand and source-attested lexical forms. The group is kept as a
 /// single role: coordination never distributes the containing predicate.
 fn constructed_nominal(&mut self,operand:&Value,role:&str,query:bool)->Result<Option<Part>,String>{
  if self.cancel.load(Ordering::Acquire){return Err("E_CANCELLED: composed native role surface".into());}
  let mode=operand["mode"].as_str().unwrap_or("");let term=&operand["term"];
  if mode=="source-coordinated-group"{
   let group=&term["nominalCoordination"];let operator=group["operator"].as_str().unwrap_or("");if !matches!(operator,"all"|"any")||group["predicateDistributionEstablished"]!=false{return Ok(None);}let Some(members)=group["members"].as_array()else{return Ok(None);};if members.len()<2{return Ok(None);}
   let mut connectors=vec![];for row in control_language_structure::discourse_function_inventory::forms(self.model,self.cancel)?.iter(){let Some(surface)=row["surface"].as_str()else{continue;};let node=json!({"surface":surface,"partOfSpeech":row["partOfSpeech"],"relation":"cc"});if super::super::composed_scope::original_operator(&self.model.language,&node)==Some(operator){connectors.push(Form{surface:surface.into(),evidence:json!({"actualOriginalSourceCoordinationOperator":operator,"actualNativeSourceConnectiveForm":row,"actualTopLevelPredicateDistributionNotInferred":true})});}}
   if connectors.is_empty(){return Ok(None);}let core_role=role.split(':').next().unwrap_or(role);let mut parts=vec![];
   for (index,member) in members.iter().enumerate(){if index>0{let Some(p)=self.leaf("source-coordination-connector",connectors.clone())else{return Ok(None);};parts.push(p);}let Some(p)=self.role(&json!({"role":core_role,"operand":member}),query)?else{return Ok(None);};parts.push(p);}
   return Ok(self.group("source-coordinated-nominal-operand",parts,false));
  }
  let Some(constraints)=operand["constraints"].as_array()else{return Ok(None);};
  if mode!="source-bare-description"&&constraints.is_empty(){return Ok(None);}
  let head=if mode=="source-bare-description"{let Some(forms)=self.lexical(&operand["head"])else{return Ok(None);};forms}else if matches!(mode,"named-entity"|"exact-entity"|"source-resolved-entity"|"source-literal"){
   let Some(value)=term.as_str().filter(|v|safe_text(v))else{return Ok(None);};vec![Form{surface:addressed(self.s,value),evidence:json!({"actualOriginalCanonicalNominalIdentity":term})}]
  }else{return Ok(None);};
  let Some(head)=self.leaf("source-composed-nominal-head",head)else{return Ok(None);};let mut children=vec![(tree_priority("head"),head)];
  for child in constraints{let relation=child["relation"].as_str().unwrap_or("");let Some(part)=self.tree(child)else{return Ok(None);};self.annotate_part(&part,relation);children.push((tree_priority(relation),part));}
  children.sort_by_key(|r|r.0);Ok(self.group("source-composed-nominal-operand",children.into_iter().map(|(_,p)|p).collect(),true))
 }
 fn case_role(&mut self,role:&str,noun:Part)->Result<Option<Part>,String>{
  if let Some((kind,encoded))=role.split_once(':'){if !matches!(kind,"temporal"|"location"|"oblique"){return Ok(None);}let Ok(cases)=serde_json::from_str::<Vec<Value>>(encoded)else{return Ok(None);};let mut parts=vec![];
   for case in cases{let Some(markers)=self.lexical(&case)else{return Ok(None);};let Some(mark)=self.leaf("source-case-operator",markers)else{return Ok(None);};parts.push(mark);}
   if self.model.language=="ja"{parts.insert(0,noun);}else{parts.push(noun);}return Ok(self.group("source-case-marked-role",parts,true));
  }
  Ok(Some(noun))
 }
 fn role(&mut self,row:&Value,query:bool)->Result<Option<Part>,String>{
  let role=row["role"].as_str().unwrap_or("");let operand=&row["operand"];let term=&operand["term"];let mut domains=Vec::new();
  // Preserve the established original display route; invoke structural
  // composition when it cannot supply an original exact operand surface.
  if operand["display"].as_str().is_none_or(|v|!safe_text(v)){let leaves=self.leaves.len();let groups=self.groups.len();if let Some(part)=self.constructed_nominal(operand,role,query)?{return self.case_role(role,part);}self.leaves.truncate(leaves);self.groups.truncate(groups);}
  if let Some(person)=perspective(term).filter(|_|matches!(operand["mode"].as_str(),Some("source-resolved-entity"|"exact-entity"))){
   for(surface,profiles)in self.inventory["pronounProfiles"].as_object().into_iter().flatten(){let profile=format!("{person}:Sing");let count=profiles[&profile].as_u64().or_else(||if self.model.language=="en"&&person=="2"{profiles["2:_"].as_u64()}else{None}).unwrap_or(0);if count==0{continue;}
    if self.model.language=="en"&&person=="1"{let correct=if role=="subject"{surface.eq_ignore_ascii_case("i")}else{surface.eq_ignore_ascii_case("me")};if !correct{continue;}}
    let morphology=if let Some(pack)=self.pack{control_language_structure::source_morphosyntax::token_profiles(pack,&json!({"surface":surface,"partOfSpeech":"PRON","tag":"PRON","relation":role_dependency(role)}),self.memory/8)?}else{None};
    if let Some(proof)=&morphology{if !proof["actualOriginalRoleCompatibleProfiles"].as_array().is_some_and(|rows|rows.iter().any(|r|r["features"]["Person"].as_str().is_some_and(|p|p.split(',').any(|v|v==person))&&r["features"]["Number"].as_str().is_some_and(|p|p.split(',').any(|v|v=="Sing"))&&r["relation"].as_str().is_some_and(|r|r.split(':').next()==Some(role_dependency(role))))){continue;}}
    domains.push((count,Form{surface:surface.clone(),evidence:json!({"actualSourceCorpusPronounProfile":profile,"actualObservedSourceRoleProfile":morphology,"exactCanonicalParticipant":term,"outputSpeakerPerspectiveRequiresReplay":true})}));
   }
  }else if let Some(raw)=operand["display"].as_str().filter(|v|safe_text(v)){
   if semantic::variables(term).is_empty()||query{domains.push((1,Form{surface:raw.into(),evidence:json!({"actualOriginalCanonicalRoleDisplay":raw,"actualCanonicalRoleOperand":operand,"completeNominalScopeRequiresReplay":true})}));}
  }else if matches!(operand["mode"].as_str(),Some("named-entity"|"source-literal"|"source-resolved-entity"|"exact-entity")){if let Some(raw)=term.as_str().filter(|v|safe_text(v)){domains.push((1,Form{surface:raw.into(),evidence:json!({"actualExactCanonicalRoleValue":term})}));}}
  if perspective(term).is_none()&&semantic::variables(term).is_empty()&&matches!(operand["mode"].as_str(),Some("named-entity"|"source-resolved-entity"|"source-literal"|"query-variable"|"exact-entity")){
   if let Some(raw)=term.as_str().filter(|v|safe_text(v)){let display=addressed(self.s,raw);domains.push((2,Form{surface:display,evidence:json!({"actualCanonicalResolvedRoleTerm":term,"actualGeneratedIdentityMustReplay":true})}));}
   else if term.is_number()||term.is_boolean(){domains.push((2,Form{surface:term.to_string(),evidence:json!({"actualCanonicalScalarRoleTerm":term})}));}
  }
  if operand["mode"]=="source-bare-description"&&operand["constraints"].as_array().is_some_and(Vec::is_empty){if let Some(forms)=self.lexical(&operand["head"]){domains.extend(forms.into_iter().map(|f|(1,f)));}}
  if domains.is_empty(){return Ok(None);}domains.sort_by(|a,b|b.0.cmp(&a.0).then(a.1.surface.cmp(&b.1.surface)));
  let forms=domains.into_iter().map(|(_,v)|v).collect::<Vec<_>>();let Some(noun)=self.leaf(role,forms)else{return Ok(None);};self.case_role(role,noun)
 }

 fn finite(&self,lemma:&str,persons:&BTreeSet<String>,numbers:&BTreeSet<String>,tenses:&BTreeSet<String>,mood:Option<&str>)->Result<Vec<Form>,String>{
  let mut forms=Vec::<(u64,Form)>::new();for row in self.inventory["finiteVerbForms"][lemma].as_array().into_iter().flatten(){
   let Some(text)=row["surface"].as_str()else{continue;};let Some(person)=row["person"].as_str()else{continue;};let Some(number)=row["number"].as_str()else{continue;};let tense=row["tense"].as_str().unwrap_or("");
   if !persons.contains(person)&&!(self.model.language=="en"&&tense=="Past"&&lemma!="be")||!numbers.contains(number)&&!(self.model.language=="en"&&tense=="Past"&&lemma!="be")||!tenses.is_empty()&&!tenses.contains(tense)||mood.is_some_and(|m|row["mood"]!=m){continue;}
   forms.push((row["observations"].as_u64().unwrap_or(1),Form{surface:text.into(),evidence:json!({"actualSourceFiniteMorphology":row,"actualOriginalLemma":lemma,"actualOriginalSourceInventoryRevision":self.inventory["revision"]})}));
  }
  // Actual source paradigms can fill missing slots in any acquired
  // language when the complete original morphology is specified. The
  // induced form still has to reparse through the same full source scope.
  if self.pack.is_some(){let requested_mood=mood.unwrap_or("Ind");for person in persons{for number in numbers{for tense in tenses{
   if forms.iter().any(|(_,f)|f.evidence["actualSourceFiniteMorphology"]["person"]==*person&&f.evidence["actualSourceFiniteMorphology"]["number"]==*number&&f.evidence["actualSourceFiniteMorphology"]["tense"]==*tense&&f.evidence["actualSourceFiniteMorphology"]["mood"]==requested_mood){continue;}
   let rows=match control_language_structure::multilingual_surface::native_finite_generation_candidates(self.inventory,lemma,person,number,tense,requested_mood,self.memory/2,self.cancel){Ok(v)=>v,Err(e)if e.starts_with("E_RESOURCE")=>continue,Err(e)=>return Err(e)};
   for row in rows{if let Some(text)=row["surface"].as_str(){forms.push((row["observations"].as_u64().unwrap_or(0),Form{surface:text.into(),evidence:json!({"actualSourceInducedFiniteMorphology":row,"actualOriginalLemma":lemma,"actualOriginalSourceInventoryRevision":self.inventory["revision"]})}));}}
  }}}}
  if self.model.language=="en"&&persons.contains("3")&&mood.is_none_or(|m|m=="Ind"){for tense in tenses{for number in numbers{for row in control_language_structure::compositional_surface::original_finite_surface_candidates(lemma,tense,number=="Sing")?{if let Some(text)=row["surface"].as_str(){forms.push((row["observations"].as_u64().unwrap_or(0),Form{surface:text.into(),evidence:json!({"actualSourceInducedFiniteMorphology":row,"actualOriginalLemma":lemma,"actualOriginalSourceInventoryRevision":self.inventory["revision"]})}));}}}}}
  forms.sort_by(|a,b|b.0.cmp(&a.0).then(a.1.surface.cmp(&b.1.surface)));Ok(unique_forms(forms.into_iter().map(|(_,f)|f).collect()))
 }
 fn negative(&self,which:&str)->Vec<Form>{
  let language=self.model.language.as_str();let mut rows=self.inventory["negativeForms"].as_object().into_iter().flatten().filter_map(|(form,count)|{
   // These are grammatical polarity operators supported by the same
   // canonical scope interpreter; lexical evidence and replay both apply.
   let accepted=match(language,which){("en",_)=>matches!(form.as_str(),"not"|"n't"),("fr","prefix")=>matches!(form.as_str(),"ne"|"n'"),("fr",_)=>form=="pas",("de",_)=>true,_=>false};
   accepted.then_some((count.as_u64().unwrap_or(0),Form{surface:form.clone(),evidence:json!({"actualOriginalNegativeMarkerSourceCount":count,"actualOriginalSourceInventoryRevision":self.inventory["revision"],"exactCanonicalNegationRequiresReplay":true})}))
  }).collect::<Vec<_>>();rows.sort_by(|a,b|b.0.cmp(&a.0));rows.into_iter().map(|(_,v)|v).collect()
 }
}
fn agreement(operand:&Value)->(BTreeSet<String>,BTreeSet<String>){let person_role=perspective(&operand["term"]).filter(|_|operand["mode"]=="source-resolved-entity");let persons=if let Some(person)=person_role{BTreeSet::from([person.into()])}else{BTreeSet::from(["3".into()])};let numbers=if let Some(number)=operand["grammaticalNumber"].as_str().filter(|v|matches!(*v,"Sing"|"Plur")){BTreeSet::from([number.into()])}else if person_role.is_some(){BTreeSet::from(["Sing".into()])}else{BTreeSet::from(["Sing".into(),"Plur".into()])};(persons,numbers)}
fn strings(v:&Value)->Option<BTreeSet<String>>{Some(v.as_array()?.iter().map(Value::as_str).collect::<Option<Vec<_>>>()?.into_iter().map(str::to_owned).collect())}
fn construct(s:&Interaction,original:&Atom,target:Target,query:bool,model:&control_language_structure::StructureModel,pack:Option<&control_language_structure::multilingual_pack::Pack>,inventory:&Value,inverse:BTreeMap<String,Vec<Form>>,preparation_work:u64,grant:&Value,c:&AtomicBool)->Result<Option<Program>,String>{
 let a=&target.atom;let [predicate,frame]=a.arguments.as_slice()else{return Ok(None);};if predicate["language"]!=s.language{return Ok(None);}let Some(lemma)=predicate["lemma"].as_str().filter(|v|safe_text(v))else{return Ok(None);};
 let scope=&frame["scope"];let Some(roles)=frame["roles"].as_array()else{return Ok(None);};let subjects=roles.iter().filter(|r|r["role"]=="subject").collect::<Vec<_>>();let [subject]=subjects.as_slice()else{return Ok(None);};
 let vars=a.arguments.iter().flat_map(semantic::variables).collect::<BTreeSet<_>>();if !query&&!vars.is_empty()||query&&vars.len()>1{return Ok(None);}
 let (persons,numbers)=agreement(&subject["operand"]);let Some(tenses)=strings(&scope["tenseAlternatives"])else{return Ok(None);};
 if tenses.is_empty(){return Ok(None);}let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);
 let mut b=Builder{s,model,pack,inventory,leaves:vec![],groups:vec![],inverse,memory,cancel:c};
 let mut blocks=Vec::<(String,Part,bool)>::new();
 for row in roles{let Some(role)=row["role"].as_str()else{return Ok(None);};let Some(part)=b.role(row,query)?else{return Ok(None);};let wh=!semantic::variables(&row["operand"]["term"]).is_empty();blocks.push((role.into(),part,wh));}
 let aux=scope["auxiliaryOperators"].as_array().ok_or("E_SOURCE: canonical auxiliary scope")?;
 let support_do=model.language=="en"&&aux.is_empty()&&(a.negative||query&&!blocks.iter().any(|(r,_,w)|r=="subject"&&*w))&&lemma!="be";
 let mut verb_parts=vec![];
 if a.negative&&model.language=="fr"{let forms=b.negative("prefix");let Some(p)=b.leaf("negative-prefix",forms)else{return Ok(None);};verb_parts.push(("negative-prefix".to_owned(),p));}
 if support_do{let forms=b.finite("do",&persons,&numbers,&tenses,Some("Ind"))?;let Some(p)=b.leaf("finite-grammatical-support",forms)else{return Ok(None);};verb_parts.push(("finite-auxiliary".into(),p));}
 for (index,operator)in aux.iter().enumerate(){let Some(lemmas)=identity_forms(&operator["operator"])else{return Ok(None);};let mut forms=Vec::new();for auxiliary in lemmas{
  if index==0{forms.extend(b.finite(&auxiliary,&persons,&numbers,&tenses,operator["actualMood"].as_str())?);}
  if index>0||forms.is_empty(){let Some(lexical)=b.lexical(&operator["operator"])else{return Ok(None);};forms.extend(lexical);}
 }let Some(p)=b.leaf("source-semantic-auxiliary",forms)else{return Ok(None);};verb_parts.push((if index==0{"finite-auxiliary".into()}else{"nonfinite-auxiliary".into()},p));}
 if a.negative&&matches!(model.language.as_str(),"en"|"fr")&&!verb_parts.is_empty(){let forms=b.negative("suffix");let Some(p)=b.leaf("negative-scope-marker",forms)else{return Ok(None);};verb_parts.push(("negative".into(),p));}
 let mut forms=vec![];for predicate in &target.predicates{let Some(target_lemma)=predicate["lemma"].as_str()else{continue;};if support_do||!aux.is_empty(){let identity=json!({"language":model.language,"alternatives":[target_lemma]});let Some(mut local)=b.lexical(&identity)else{continue;};if support_do{local.sort_by_key(|r|r.surface!=target_lemma);}forms.extend(local);}else{forms.extend(b.finite(target_lemma,&persons,&numbers,&tenses,Some(scope["actualFiniteRootMood"].as_str().unwrap_or("Ind")))?);}}
 let Some(root)=b.leaf("canonical-predicate-lemma",forms)else{return Ok(None);};verb_parts.push(("predicate".into(),root));
 if a.negative&&(!matches!(model.language.as_str(),"en"|"fr")||verb_parts.iter().all(|(r,_)|r!="negative")){let forms=b.negative("suffix");let Some(p)=b.leaf("negative-scope-marker",forms)else{return Ok(None);};verb_parts.push(("negative".into(),p));}
 for (role,part) in verb_parts{blocks.push((role,part,false));}
 for identity in scope["particleOperators"].as_array().into_iter().flatten(){let Some(forms)=b.lexical(identity)else{return Ok(None);};let Some(part)=b.leaf("source-particle",forms)else{return Ok(None);};blocks.push(("particle".into(),part,false));}
 for tree in scope["mandatorySourceModifiers"].as_array().into_iter().flatten(){let Some(part)=b.tree(tree)else{return Ok(None);};blocks.push(("modifier".into(),part,false));}
 for tree in scope["mandatoryEmbeddedClauseScopes"].as_array().into_iter().flatten(){let Some(part)=b.tree(&tree["actualEmbeddedSourceScope"])else{return Ok(None);};blocks.push(("embedded".into(),part,false));}
 // Start with the actual dominant source constituent order. Other
 // projective orders remain hypotheses only, and need exact independent
 // replay, not an assumed language-specific word-order rule.
 let dominant=inventory["roleOrderCounts"].as_object().into_iter().flatten().max_by_key(|(_,n)|n.as_u64().unwrap_or(0)).map(|(r,_)|r.split_whitespace().map(str::to_owned).collect::<Vec<_>>()).unwrap_or_default();
 blocks.sort_by_key(|(role,_,wh)|{
  if query&&*wh{return 0;}
  if query&&role=="finite-auxiliary"{return 1;}
  let core=dominant.iter().position(|v|v==role).map(|p|p*8+8);
  match role.as_str(){"negative-prefix"=>core.unwrap_or(16).saturating_sub(2),"finite-auxiliary"=>core.unwrap_or(16).saturating_sub(1),"nonfinite-auxiliary"=>core.unwrap_or(16),"negative"=>if support_do||!aux.is_empty(){15}else{core.unwrap_or(16)+1},_=>core.unwrap_or(32+role_priority(role))}
 });
 for (role,part,_) in &blocks{b.annotate_part(part,role);}
 let Some(Part::Group(root))=b.group("original-composed-clause",blocks.into_iter().map(|(_,p,_)|p).collect(),true)else{return Ok(None);};
 let initial=State{lexical:vec![0;b.leaves.len()],orders:b.groups.iter().map(|g|(0..g.parts.len()).collect()).collect(),first_axis:0};
 let mut p=Program{schema:SCHEMA.into(),binding:binding(s,original,query)?,atom:original.clone(),target,language:s.language.clone(),query,grammar_revision:model.revision.clone(),source_inventory_revision:inventory["revision"].clone(),leaves:b.leaves,groups:b.groups,root,frontier:VecDeque::from([initial]),priority_frontier:VecDeque::new(),attempts:0,work:0,preparation_work,productive_order_preparation_work:0,expansion:None,exact_text_competing_meaning:BTreeMap::new(),exact_unresolved_lattice_memo:BTreeSet::new(),direct_competing_rejections:0,exact_rejection_memo_reuses:0,lattice_attempts:0};
 let (proposals,used)=order_memory::proposals(s,&p,memory,grant["work"].as_u64().unwrap_or(0)/4,c)?;p.productive_order_preparation_work=used;p.priority_frontier=VecDeque::from(proposals);Ok(Some(p))
}
fn next_permutation(v:&mut[usize])->bool{let Some(i)=(1..v.len()).rev().find(|&i|v[i-1]<v[i])else{return false;};let j=(i..v.len()).rev().find(|&j|v[i-1]<v[j]).unwrap();v.swap(i-1,j);v[i..].reverse();true}
fn valid_state(p:&Program,state:&State)->bool{
 state.lexical.len()==p.leaves.len()&&state.orders.len()==p.groups.len()&&state.first_axis<=p.leaves.len().saturating_add(p.groups.len())&&state.lexical.iter().zip(&p.leaves).all(|(&i,l)|i<l.forms.len())&&state.orders.iter().zip(&p.groups).all(|(order,g)|order.len()==g.parts.len()&&order.iter().copied().collect::<BTreeSet<_>>()==(0..g.parts.len()).collect::<BTreeSet<_>>())
}
fn valid_program(p:&Program)->bool{
 p.root<p.groups.len()&&p.leaves.iter().all(|l|!l.forms.is_empty())&&p.groups.iter().enumerate().all(|(i,g)|!g.parts.is_empty()&&g.parts.iter().all(|r|match r{Part::Leaf(k)=>*k<p.leaves.len(),Part::Group(k)=>*k<i}))&&p.frontier.iter().all(|state|valid_state(p,state))&&p.priority_frontier.iter().all(|(state,_)|valid_state(p,state))&&p.expansion.as_ref().is_none_or(|e|valid_state(p,&e.state)&&if e.prioritized_axes.is_empty(){e.next_axis<=p.leaves.len().saturating_add(p.groups.len())}else{e.next_axis<=e.prioritized_axes.len()&&e.prioritized_axes.iter().copied().collect::<BTreeSet<_>>()==(e.state.first_axis..p.leaves.len().saturating_add(p.groups.len())).collect::<BTreeSet<_>>()})
}
fn rendered(p:&Program,state:&State)->Option<(String,Value)>{
 let mut stack=vec![Part::Group(p.root)];let mut words=vec![];let mut witnesses=vec![];
 while let Some(part)=stack.pop(){match part{Part::Leaf(i)=>{let leaf=p.leaves.get(i)?;let form=leaf.forms.get(*state.lexical.get(i)?)?;words.push(form.surface.clone());witnesses.push(json!({"actualSourceSemanticSurfaceSlot":leaf.kind,"actualGeneratedSurface":form.surface,"actualAcquiredSourceFormEvidence":form.evidence}));},Part::Group(i)=>{let g=p.groups.get(i)?;let order=state.orders.get(i)?;if order.len()!=g.parts.len(){return None;}for &j in order.iter().rev(){stack.push(g.parts.get(j)?.clone());}}}}
 let text=join_tokens(&p.language,&words);let mut text=if p.language=="ja"{text}else{cap(&text)};if p.query{if !text.ends_with(['?','？']){while text.ends_with(['.','。','!','！']){text.pop();}text.push(if p.language=="ja"{'？'}else{'?'});}}else if !text.ends_with(['.','。']){if text.ends_with(['?','？']){return None;}text.push(if p.language=="ja"{'。'}else{'.'});}
 Some((text,json!({"actualSourceSemanticSurfaceSlots":witnesses,"actualConstituentOrderHypothesis":state.orders,"actualNoWholeOriginalSentenceSubstitution":true})))
}
fn replay(s:&Interaction,p:&Program,model:&control_language_structure::StructureModel,pack:Option<&control_language_structure::multilingual_pack::Pack>,text:&str,g:&Value,grant:&Value,c:&AtomicBool)->Result<Option<(bool,Value)>,String>{
 if g["originalSha256"]!=asterion_store::persistence::hash(text.as_bytes())||g["questionPunctuation"].as_bool().is_some_and(|v|v!=p.query){return Ok(None);}let Some(nodes)=g["tokens"].as_array()else{return Ok(None);};let roots=nodes.iter().filter(|r|r["head"]==0&&pos(r)=="VERB").collect::<Vec<_>>();let [root]=roots.as_slice()else{return Ok(None);};let Some(root_id)=id(root)else{return Ok(None);};
 let mut index=BTreeMap::new();let mut children=BTreeMap::<u64,Vec<u64>>::new();for(i,n)in nodes.iter().enumerate(){let Some(key)=id(n)else{return Ok(None);};if index.insert(key,i).is_some(){return Ok(None);}if let Some(h)=n["head"].as_u64().filter(|v|*v!=0){children.entry(h).or_default().push(key);}}
 let mut composer=Composer{s,text,surface_replay:true,desired_scope:false,model,pack,nodes,index,children,covered:BTreeSet::new(),active:BTreeSet::new(),forms:BTreeMap::new(),witnesses:vec![],reference_memo:None,query_binders:nested_query::binders(nodes,p.query),memory:grant["memoryBytes"].as_u64().unwrap_or(64<<20),remaining:(nodes.len()as u64).saturating_mul(8).max(1),ask:p.query,repair_end:None,repair_witness:Value::Null,c};
 let Some(clause)=composer.clause(root_id)?else{return Ok(None);};if composer.covered.len()!=nodes.len(){return Ok(None);}let forms=words(&composer.forms(root_id)?);let predicate=forms.first().filter(|_|forms.len()==1).and_then(|v|p.target.predicates.iter().find(|pred|pred["lemma"].as_str()==Some(v.as_str())));let exact_predicate=predicate.is_some();
 let mut agreement_valid=true;let mut agreement_witnesses=vec![];
 let expected_subject=p.target.atom.arguments[1]["roles"].as_array().and_then(|v|v.iter().find(|r|r["role"]=="subject")).map(|r|&r["operand"]);
 if let Some(operand)=expected_subject{let (persons,numbers)=agreement(operand);let finite=std::iter::once(*root).chain(composer.kids(root_id).into_iter().filter_map(|i|nodes.iter().find(|n|id(n)==Some(i)&&rel(n).starts_with("aux")))).filter(|n|tag(n).contains("VerbForm=Fin")||feature(tag(n),"Mood").is_some()&&feature(tag(n),"Tense").is_some()).collect::<Vec<_>>();
  if let [finite]=finite.as_slice(){let person=feature(tag(finite),"Person");let number=feature(tag(finite),"Number");if person.is_some_and(|v|!persons.contains(v))||number.is_some_and(|v|!numbers.contains(v)&&!(model.language=="en"&&feature(tag(finite),"Tense")==Some("Past")&&pos(finite)!="AUX")){agreement_valid=false;}
   let observed=finite["surface"].as_str().unwrap_or("");let source_forms=p.leaves.iter().filter(|l|matches!(l.kind.as_str(),"canonical-predicate-lemma"|"finite-grammatical-support"|"source-semantic-auxiliary")).flat_map(|l|l.forms.iter()).filter(|f|f.surface.eq_ignore_ascii_case(observed)).filter(|f|f.evidence["actualSourceFiniteMorphology"].is_object()||f.evidence["actualSourceInducedFiniteMorphology"].is_object()).map(|f|f.evidence.clone()).collect::<Vec<_>>();
   // A modal with no source finite inflection profile is only admissible
   // if no contradictory grammatical agreement is visible and the source
   // parser supplies explicit role-compatible person/number morphology.
   if source_forms.is_empty()&&(person.is_none()||number.is_none())&&perspective(&operand["term"]).is_some()&&operand["mode"]=="source-resolved-entity"{agreement_valid=false;}
   agreement_witnesses.push(json!({"actualGeneratedFiniteToken":finite,"actualExpectedSubjectPersonCandidates":persons,"actualExpectedSubjectNumberCandidates":numbers,"actualAcquiredFiniteSurfaceAgreementWitnesses":source_forms,"actualGeneratedSourcePerson":person,"actualGeneratedSourceNumber":number}));
  }else if perspective(&operand["term"]).is_some()&&operand["mode"]=="source-resolved-entity"{agreement_valid=false;}
 }
 let expected_scope=&p.target.atom.arguments[1]["scope"];let Some(actual_roles)=super::surface::role_keys(&json!(clause.roles))else{return Ok(None);};let Some(wanted_roles)=super::surface::role_keys(&p.target.atom.arguments[1]["roles"])else{return Ok(None);};
 let counts=|roles:&[(String,String)]|{let mut counts=BTreeMap::<(String,String),usize>::new();for role in roles{*counts.entry(role.clone()).or_default()+=1;}counts};let actual_counts=counts(&actual_roles);let wanted_counts=counts(&wanted_roles);
 let different_roles=actual_counts.keys().chain(wanted_counts.keys()).filter(|key|actual_counts.get(*key)!=wanted_counts.get(*key)).map(|(r,_)|r.split(':').next().unwrap_or(r).to_owned()).collect::<BTreeSet<_>>();let different_scope=clause.scope.as_object().into_iter().flat_map(|m|m.keys()).chain(expected_scope.as_object().into_iter().flat_map(|m|m.keys())).filter(|k|clause.scope[k.as_str()]!=expected_scope[k.as_str()]).cloned().collect::<BTreeSet<_>>();
 let projected=p.target.proof["actualRecursiveContentScopeProjection"]==true;
 let equal_scope=if projected{target_projection::projected_equal(&clause.scope,expected_scope,"")}else{clause.scope==*expected_scope};
 let equal_roles=if projected{
  let normalize=|rows:&[(String,String)]|rows.iter().map(|(role,value)|serde_json::from_str::<Value>(value).ok().map(|operand|json!({"role":role,"operand":operand}))).collect::<Option<Vec<_>>>();
  normalize(&actual_roles).zip(normalize(&wanted_roles)).is_some_and(|(a,b)|target_projection::projected_equal(&json!(a),&json!(b),"roles"))
 }else{actual_roles==wanted_roles};
 let same=exact_predicate&&agreement_valid&&clause.negative==p.target.atom.negative&&equal_scope&&equal_roles;
 Ok(Some((same,json!({"actualIndependentWholeClauseCanonicalReplay":same,"actualProjectedContentIdentityScopeReplay":equal_scope,"actualProjectedOriginalRoleReplay":equal_roles,"actualPredicateIdentityMatches":exact_predicate,"actualFiniteAgreementQualified":agreement_valid,"actualNegationScopeMatches":clause.negative==p.target.atom.negative,"actualDifferentRoleKinds":different_roles,"actualDifferentPredicateScopeFields":different_scope,"actualGeneratedSourceFiniteAgreement":agreement_witnesses,"actualGeneratedRootForms":forms,"actualIndependentlyQualifiedTargetPredicate":predicate,"actualGeneratedRoleBindings":clause.roles,"actualGeneratedPredicateScope":clause.scope,"actualGeneratedNegativePolarity":clause.negative,"actualGeneratedSourceTokenCoverage":composer.covered,"actualGeneratedSourceRoleWitnesses":composer.witnesses,"actualGeneratedWholeStructure":g}))))
}
fn mismatch(v:&Value)->Value{json!({"actualPredicateIdentityMatches":v["actualPredicateIdentityMatches"],"actualFiniteAgreementQualified":v["actualFiniteAgreementQualified"],"actualNegationScopeMatches":v["actualNegationScopeMatches"],"actualDifferentRoleKinds":v["actualDifferentRoleKinds"],"actualDifferentPredicateScopeFields":v["actualDifferentPredicateScopeFields"]})}
fn reject_candidate(p:&mut Program,state:State,diagnostic:&Value,prioritized:bool){
 if prioritized{p.priority_frontier.pop_front();return;}
 let roles=diagnostic["actualDifferentRoleKinds"].as_array().into_iter().flatten().filter_map(Value::as_str).collect::<BTreeSet<_>>();let scope=diagnostic["actualDifferentPredicateScopeFields"].as_array().into_iter().flatten().filter_map(Value::as_str).collect::<BTreeSet<_>>();let predicate=diagnostic["actualPredicateIdentityMatches"]==false;let agreement=diagnostic["actualFiniteAgreementQualified"]==false;let polarity=diagnostic["actualNegationScopeMatches"]==false;
 let count=p.leaves.len().saturating_add(p.groups.len());let mut axes=(state.first_axis..count).collect::<Vec<_>>();
 // Source role/feature mismatch chooses the next candidate proposals,
 // never which meanings may be considered. Every remaining independent
 // grammatical/lexical axis still appears in the original frontier.
 axes.sort_by_key(|&axis|{if axis<p.leaves.len(){let kind=p.leaves[axis].kind.as_str();let base=kind.split(':').next().unwrap_or(kind);
  if roles.contains(base)||agreement&&base=="subject"||predicate&&kind=="canonical-predicate-lemma"||polarity&&kind.contains("negative")||agreement&&kind.contains("finite")||!scope.is_empty()&&(kind.contains("lexical-tree")||kind.contains("auxiliary")||kind.contains("particle")||kind.contains("negative")){0}else{2}
 }else{let group=&p.groups[axis-p.leaves.len()];if !roles.is_empty()&&group.kind=="original-composed-clause"||!scope.is_empty()&&group.kind=="source-dependent-constituent-tree"{1}else{3}}});
 p.frontier.pop_front();p.expansion=Some(Expansion{state,next_axis:0,prioritized_axes:axes});
}
pub(super) fn search(s:&Interaction,a:&Atom,query:bool,cursor:&mut Value,grant:&Value,c:&AtomicBool)->Result<ResultState,String>{
 if a.predicate!=PREDICATE||a.validate(!query).is_err()||!matches!(s.language.as_str(),"en"|"fr"|"de"|"ja")||a.arguments.first().is_none(){return Ok(ResultState::Unsupported);}
 let maximum=grant["work"].as_u64().unwrap_or(0);let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);if maximum<64{return Ok(ResultState::Pending(0));}
 let pack=if s.language=="en"{None}else{control_language_structure::multilingual_pack::get(&s.language,memory)?};let (model,inventory)=if let Some(pack)=pack{(&pack.model,&pack.surface)}else if s.language=="en"{(control_language_structure::embedded::model(memory)?,control_language_structure::compositional_surface::original_surface_inventory()?)}else{return Ok(ResultState::Unsupported);};
 let mut work=0u64;let mut preparation_this_grant=0u64;let mut p=if cursor.is_null()||cursor["schema"]==PREPARATION{let (inventory_rows,used,blocked)=prepare(s,a,query,model,pack,inventory,cursor,grant,c)?;work=used;preparation_this_grant=used;if let Some(e)=blocked{if e.starts_with("E_SOURCE"){return Ok(ResultState::Unsupported);}return Ok(ResultState::Blocked(e,work));}let Some((target,inverse,preparation_work))=inventory_rows else{return Ok(ResultState::Pending(work));};let mut construction_grant=grant.clone();construction_grant["work"]=json!(maximum.saturating_sub(work));let Some(p)=construct(s,a,target,query,model,pack,inventory,inverse,preparation_work,&construction_grant,c)?else{*cursor=Value::Null;return Ok(if work>0{ResultState::Exhausted(work)}else{ResultState::Unsupported});};work=work.saturating_add(p.productive_order_preparation_work);p}else{if cursor["schema"]!=SCHEMA||cursor["digest"]!=digest("control.canonical-scoped-surface-cursor",&cursor["body"])?{return Err("E_INTEGRITY: canonical scoped surface cursor".into());}let p=decode::<Program>(&cursor["body"],"canonical scoped surface program")?;if p.binding!=binding(s,a,query)?||p.atom!=*a||p.grammar_revision!=model.revision||p.source_inventory_revision!=inventory["revision"]||!valid_program(&p){return Err("E_INTEGRITY: canonical scoped source or grammar revision changed".into());}p};
 let mut resident=crate::cognition::workspace::serialized_extent(&p)?.saturating_mul(8);let mut growth=0u64;
 loop{if p.frontier.is_empty()&&p.priority_frontier.is_empty()&&p.expansion.is_none(){*cursor=Value::Null;return Ok(ResultState::Exhausted(work));}if c.load(Ordering::Acquire)||maximum.saturating_sub(work)<64{p.work=p.work.saturating_add(work.saturating_sub(preparation_this_grant));*cursor=seal(&p)?;return Ok(ResultState::Pending(work));}
  if growth>=memory/64||resident.saturating_add(growth)>memory/3{resident=crate::cognition::workspace::serialized_extent(&p)?.saturating_mul(8);growth=0;}if resident.saturating_add(growth)>memory/3{p.work=p.work.saturating_add(work.saturating_sub(preparation_this_grant));*cursor=seal(&p)?;return Ok(ResultState::Blocked("E_RESOURCE: canonical scoped realization search frontier exceeds memory grant".into(),work));}
  if let Some(mut expand)=p.expansion.take(){let axes=p.leaves.len()+p.groups.len();let limit=if expand.prioritized_axes.is_empty(){axes}else{expand.prioritized_axes.len()};if expand.next_axis<limit{let axis=if expand.prioritized_axes.is_empty(){expand.next_axis}else{expand.prioritized_axes[expand.next_axis]};expand.next_axis+=1;let mut next=expand.state.clone();let advanced=if axis<p.leaves.len(){let n=next.lexical[axis].saturating_add(1);if n<p.leaves[axis].forms.len(){next.lexical[axis]=n;true}else{false}}else{let i=axis-p.leaves.len();p.groups[i].permutable&&next_permutation(&mut next.orders[i])};if advanced{next.first_axis=axis;growth=growth.saturating_add(crate::cognition::workspace::serialized_extent(&next)?.saturating_mul(8));p.frontier.push_back(next);}if expand.next_axis<limit{p.expansion=Some(expand);}work=work.saturating_add(1);continue;}else{continue;}}
  let (state,prior_order)=if let Some((state,receipt))=p.priority_frontier.front(){(state.clone(),Some(receipt.clone()))}else{(p.frontier.front().cloned().ok_or("E_STATE: canonical scoped surface frontier")?,None)};let prioritized=prior_order.is_some();let Some((text,choices))=rendered(&p,&state)else{return Err("E_INTEGRITY: canonical scoped surface constituent choice".into());};
  let text_key=asterion_store::persistence::hash(text.as_bytes());
  if let Some(previous)=p.exact_text_competing_meaning.get(&text_key).cloned(){p.exact_rejection_memo_reuses=p.exact_rejection_memo_reuses.saturating_add(1);work=work.saturating_add(1);reject_candidate(&mut p,state,&previous,prioritized);continue;}
  let available=maximum.saturating_sub(work);let direct=match control_language_structure::analyze(model,&text,memory,c){Ok(v)=>v,Err(e)if e.starts_with("E_RESOURCE")||e.starts_with("E_CANCELLED")=>{p.work=p.work.saturating_add(work.saturating_sub(preparation_this_grant));*cursor=seal(&p)?;return Ok(ResultState::Blocked(e,work));},Err(e)=>return Err(e)};
  let tokens=direct["tokens"].as_array().map(Vec::len).unwrap_or(1).max(1)as u64;
  let direct_cost=64u64.max(tokens).min(available);let direct_result=replay(s,&p,model,pack,&text,&direct,grant,c);
  let direct_result=match direct_result{Ok(v)=>v,Err(e)if e.starts_with("E_RESOURCE")||e.starts_with("E_CANCELLED")=>{p.work=p.work.saturating_add(work.saturating_sub(preparation_this_grant));*cursor=seal(&p)?;return Ok(ResultState::Blocked(e,work));},Err(e)=>return Err(e)};
  if let Some((false,proof))=&direct_result{
   // Acceptance already requires that *no* complete competing generated
   // meaning exists. This directly replayed contradictory meaning is a
   // sufficient rejection witness independent of any larger syntax beam.
   let diagnostic=mismatch(proof);growth=growth.saturating_add(crate::cognition::workspace::serialized_extent(&diagnostic)?.saturating_mul(8)).saturating_add(128);p.exact_text_competing_meaning.insert(text_key,diagnostic.clone());p.direct_competing_rejections=p.direct_competing_rejections.saturating_add(1);p.attempts=p.attempts.saturating_add(1);work=work.saturating_add(direct_cost);reject_candidate(&mut p,state,&diagnostic,prioritized);continue;
  }
  let workspace=memory/4;let per_beam=tokens.saturating_mul(2240).saturating_add(4096);
  let memory_width=((workspace.saturating_sub(1<<20)/per_beam.max(1))as f64).sqrt()as u64;let work_width=((available/tokens.max(1))as f64).sqrt()as u64;let width=memory_width.min(work_width).max(1);let graphs=width.saturating_mul(2);
  let lattice_key=digest("control.canonical-surface-exact-unresolved-lattice",&json!([text_key,width,graphs,workspace]))?;
  if p.exact_unresolved_lattice_memo.contains(&lattice_key){p.exact_rejection_memo_reuses=p.exact_rejection_memo_reuses.saturating_add(1);work=work.saturating_add(direct_cost);reject_candidate(&mut p,state,&Value::Null,prioritized);continue;}
  let lattice=match control_language_structure::joint_structure::analyze_hypotheses(model,&text,width as usize,graphs as usize,workspace,c){Ok(v)=>v,Err(e)if e.starts_with("E_RESOURCE")||e.starts_with("E_CANCELLED")=>{p.work=p.work.saturating_add(work.saturating_sub(preparation_this_grant));*cursor=seal(&p)?;return Ok(ResultState::Blocked(e,work));},Err(e)=>return Err(e)};
  let cost=64u64.max(tokens.saturating_mul(width).saturating_mul(width)).min(available);let mut verified=vec![];if let Some((true,proof))=direct_result{verified.push(proof);}let mut competing=None;
  // A complete competing alternative is sufficient to reject this exact
  // surface; the remainder cannot change that acceptance condition.
  for g in lattice["hypotheses"].as_array().into_iter().flatten().map(|r|&r["graph"]){if let Some((matches,proof))=replay(s,&p,model,pack,&text,g,grant,c)?{if matches{verified.push(proof);}else{competing=Some(mismatch(&proof));break;}}}
  work=work.saturating_add(cost);p.attempts=p.attempts.saturating_add(1);p.lattice_attempts=p.lattice_attempts.saturating_add(1);
  if !verified.is_empty()&&competing.is_none(){let anonymous_shape=order_memory::shape(&p);let anonymous_pin=order_memory::shape_pin(&anonymous_shape)?;*cursor=Value::Null;return Ok(ResultState::Realized(json!({"text":text,"meaning":{"act":if query{"query"}else{"assert"},"atoms":[a]},"realizer":SCHEMA,"actualOriginalCanonicalReplyAtom":a,"actualSourceQualifiedTargetLanguageProjection":p.target.proof,"actualTargetRoleScope":p.target.atom,"actualCompleteOriginalSourceScopePreserved":true,"actualAcquiredCanonicalSurfaceProgram":choices,"actualIndependentGeneratedWholeClauseReplays":verified,"actualNoCompetingCompleteGeneratedMeaningAmongExaminedNativeAlternatives":true,"actualGeneratedStructuralBeamWidth":width,"actualGeneratedStructuralAlternativeGrant":graphs,"actualWholeStructuralSearchExhaustive":lattice["exactWholeSearch"],"actualOriginalSourceInventoryRevision":p.source_inventory_revision,"actualOriginalStructureRevision":p.grammar_revision,"actualNativeDerivedClauseNoWholeOriginalSentenceRequired":true,"actualAnonymousCanonicalGrammarShape":anonymous_shape,"actualAnonymousProductiveConstituentTopology":order_memory::productive_topology(&p),"actualProductiveConstituentOrderPreparationWork":p.productive_order_preparation_work,"actualAnonymousCanonicalGrammarShapeDigest":anonymous_pin,"actualQualifiedConstituentOrder":state.orders,"actualReusedAnonymousPriorSourceGrammarOrder":prior_order,"actualPriorGrammarSolutionStillIndependentlyReplayed":true,"actualSourceLexicalPreparationWork":p.preparation_work,"actualNativeSurfaceCandidateSearchWork":p.work.saturating_add(work.saturating_sub(preparation_this_grant)),"actualNativeSurfaceCandidatesAttempted":p.attempts,"actualCompleteCompetingDirectReadingsRejectedWithoutLattice":p.direct_competing_rejections,"actualExactDuplicateRejectedSurfaceSearchesReused":p.exact_rejection_memo_reuses,"actualExpensiveIndependentLatticeSearches":p.lattice_attempts,"actualNoCompetingGrammarAlternativePrunedByDiagnostic":true,"actualOutputSpeakerPerspectiveRevalidated":true,"actualGeneratedSourceTextNotOwnerInstruction":true,"worldFactsAsserted":false,"externalModel":false}),work));}
  let diagnostic=if let Some(proof)=competing{growth=growth.saturating_add(crate::cognition::workspace::serialized_extent(&proof)?.saturating_mul(8)).saturating_add(128);p.exact_text_competing_meaning.insert(text_key,proof.clone());proof}else{p.exact_unresolved_lattice_memo.insert(lattice_key);growth=growth.saturating_add(128);Value::Null};
  reject_candidate(&mut p,state,&diagnostic,prioritized);
 }
}

pub(super) fn remember(s:&mut Interaction,value:&Value,grant:&Value)->Result<(),String>{order_memory::remember(s,value,grant)}
pub(super) fn roots(s:&Interaction)->BTreeSet<String>{order_memory::roots(s)}
pub(super) fn surviving(s:&Interaction,removed:&BTreeSet<String>)->Value{order_memory::surviving(s,removed)}
