//! Native whole-clause surface realization. Source-scoped meaning is the
//! invariance contract; exact admitted originals supply nominal/qualifier
//! blocks, actual source corpus profiles supply morphology and alternative
//! role order, and independent generated-text structure must recover every
//! role, tense, restriction, polarity and participant perspective.
use super::*;

const CURSOR:&str="asterion.control.native-scoped-surface-program/1";
#[derive(Clone,Serialize,Deserialize)]
struct Form{surface:String,source_witness:Value}
#[derive(Clone,Serialize,Deserialize)]
struct Slot{start:usize,end:usize,role:String,forms:Vec<Form>}
#[derive(Clone,Serialize,Deserialize)]
struct Order{slots:Vec<usize>,source_witness:Value}
#[derive(Clone,Serialize,Deserialize)]
struct Program{
 schema:String,binding:String,original_atom:Atom,target_atom:Atom,source_fact:Value,original_text:String,grammar_revision:String,source_surface_revision:Value,
 slots:Vec<Slot>,orders:Vec<Order>,order:usize,digits:Vec<usize>,attempts:u64,
 source_role_spans:Vec<Value>,native_source_graph:Value,
}
pub(in crate::cognition::workspace::dialogue) enum ResultState{Realized(Value,u64),Pending(u64),Blocked(String,u64),Exhausted(u64),Unsupported}
fn binding(s:&Interaction,a:&Atom)->Result<String,String>{digest("control.scoped-native-surface-current",&json!([s.source,s.language,s.knowledge.revision,s.time,a,super::super::super::meaning_context::project_identity(s)]))}
fn seal(p:&Program)->Result<Value,String>{let body=json!(p);Ok(json!({"body":body,"digest":digest("control.scoped-native-surface-program",&body)?}))}
fn source_fact(s:&Interaction,a:&Atom)->Option<Value>{s.knowledge.bases.iter().find(|f|f.atom==*a&&!f.epistemic.conditional()&&f.valid.contains(s.time)&&f.sources.first().is_some_and(|source|registered_utterance(source)&&owner_statement_id(source,a).ok().as_deref()==Some(f.id.as_str()))).map(|f|json!({"actualOriginalOwnerStatementFactId":f.id,"actualOriginalOwnerStatementSources":f.sources,"actualExactSourceScopedAtom":a}))}
fn operand_key(v:&Value)->Value{let mut o=v.clone();if let Some(row)=o.as_object_mut(){row.remove("display");row.remove("actualNominalHeadPartOfSpeech");if matches!(row.get("mode").and_then(Value::as_str),Some("named-entity"|"source-resolved-entity"))||row.get("mode").and_then(Value::as_str)==Some("query-variable")&&row.get("term").is_some_and(|v|v.is_string()||v.is_number()||v.is_boolean())&&row.get("head").is_none_or(Value::is_null)&&row.get("constraints").and_then(Value::as_array).is_some_and(Vec::is_empty){row.insert("mode".into(),json!("exact-entity"));if row.get("term").and_then(Value::as_str).is_some_and(|v|matches!(v,"i"|"you"))&&row.get("grammaticalNumber").is_none_or(|v|v.is_null()||v=="Sing"){row.insert("grammaticalNumber".into(),json!("Sing"));}}}o}
pub(super) fn role_keys(v:&Value)->Option<Vec<(String,String)>>{let mut out=v.as_array()?.iter().map(|r|Some((r["role"].as_str()?.into(),operand_key(&r["operand"]).to_string()))).collect::<Option<Vec<_>>>()?;out.sort();Some(out)}
fn equivalent(a:&Atom,b:&Atom)->bool{a.predicate==PREDICATE&&b.predicate==PREDICATE&&a.negative==b.negative&&a.arguments.len()==2&&b.arguments.len()==2&&evaluation::predicate_identity(&a.arguments[0],&b.arguments[0]).is_some()&&a.arguments[1]["scope"]==b.arguments[1]["scope"]&&role_keys(&a.arguments[1]["roles"]).is_some_and(|v|Some(v)==role_keys(&b.arguments[1]["roles"]))}
fn target(s:&Interaction,a:&Atom)->Option<(Atom,Value)>{
 if a.arguments.first()?["language"]==s.language{return Some((a.clone(),source_fact(s,a)?));}
 // Translation is possible only when an independently attributed original
 // target-language proposition already has exact shared lexical relation
 // orientation AND complete unchanged canonical operands and scope.
 let mut choices=BTreeMap::<String,(Atom,Value)>::new();for f in &s.knowledge.bases{if f.atom.arguments.first().is_none_or(|p|p["language"]!=s.language)||!equivalent(a,&f.atom){continue;}if let Some(w)=source_fact(s,&f.atom){choices.entry(canonical_key(&f.atom)).or_insert((f.atom.clone(),w));}}
 if choices.len()==1{choices.into_values().next()}else{None}
}
fn graph_index(nodes:&[Value])->Option<(BTreeMap<u64,usize>,BTreeMap<u64,Vec<u64>>)> {let mut index=BTreeMap::new();let mut children=BTreeMap::<u64,Vec<u64>>::new();for(i,n)in nodes.iter().enumerate(){let key=id(n)?;if index.insert(key,i).is_some(){return None;}if let Some(h)=n["head"].as_u64().filter(|v|*v!=0){children.entry(h).or_default().push(key);}}Some((index,children))}
fn subtree(root:u64,skip:&BTreeSet<u64>,children:&BTreeMap<u64,Vec<u64>>)->Option<BTreeSet<u64>>{let mut agenda=vec![root];let mut visited=BTreeSet::new();while let Some(node)=agenda.pop(){if skip.contains(&node){continue;}if !visited.insert(node){return None;}agenda.extend(children.get(&node).into_iter().flatten().copied());}Some(visited)}
fn subtree_span(text:&str,nodes:&[Value],index:&BTreeMap<u64,usize>,ids:&BTreeSet<u64>)->Option<(usize,usize)>{
 let mut ranges=ids.iter().map(|i|span(&nodes[*index.get(i)?])).collect::<Option<Vec<_>>>()?;ranges.sort();let &(start,mut end)=ranges.first()?;for(a,b)in ranges.into_iter().skip(1){if a<end||!text.get(end..a)?.chars().all(char::is_whitespace){return None;}end=b;}
 if start>=end||text.get(start..end).is_none(){None}else{Some((start,end))}
}
fn role_name(model:&control_language_structure::StructureModel,nodes:&[Value],index:&BTreeMap<u64,usize>,children:&BTreeMap<u64,Vec<u64>>,node:&Value,passive:bool,memory:u64)->Result<Option<(String,BTreeSet<u64>)>,String>{
 let relation=rel(node);let primary=relation.split(':').next().unwrap_or("");let Some(root)=id(node)else{return Ok(None);};let mut cases=BTreeSet::new();let mut case_terms=vec![];
 for i in children.get(&root).into_iter().flatten(){let child=&nodes[index[i]];if rel(child)=="case"{if children.get(i).is_some_and(|v|!v.is_empty()){return Ok(None);}cases.insert(*i);case_terms.push(lexical_identity(&model.language,&source_lexical_forms::token_forms(model,child,memory)?));}}
 let role=if relation=="nsubj:pass"{"object".into()}else if passive&&relation=="obl:agent"{"subject".into()}else{match primary{
  "nsubj"=>"subject".into(),"obj"=>"object".into(),"iobj"=>"indirect-object".into(),"obl"=>format!("{}:{}",if relation=="obl:tmod"{"temporal"}else if relation=="obl:loc"{"location"}else{"oblique"},json!(case_terms)),_=>return Ok(None)
 }};
 Ok(Some((role,cases)))
}
fn perspective(term:&Value)->Option<&'static str>{match term.as_str(){Some("i")=>Some("2"),Some("you")=>Some("1"),_=>None}}
fn participant_forms(pack:&control_language_structure::multilingual_pack::Pack,node:&Value,person:&str,memory:u64)->Result<Vec<Form>,String>{
 let mut rows=vec![];let relation=rel(node).split(':').next().unwrap_or("");let number="Sing";let profile=format!("{person}:{number}");
 for(form,profiles)in pack.surface["pronounProfiles"].as_object().into_iter().flatten(){let count=profiles[&profile].as_u64().unwrap_or(0);if count==0{continue;}
  let request=json!({"surface":form,"partOfSpeech":"PRON","tag":"PRON","relation":relation});
  let original=control_language_structure::source_morphosyntax::token_profiles(pack,&request,memory/4)?;
  if let Some(record)=&original{if !record["actualOriginalRoleCompatibleProfiles"].as_array().is_some_and(|v|v.iter().any(|r|r["relation"].as_str().is_some_and(|v|v.split(':').next()==Some(relation))&&r["features"]["Person"].as_str().is_some_and(|v|v.split(',').any(|p|p==person))&&r["features"]["Number"].as_str().is_some_and(|v|v.split(',').any(|n|n==number)))){continue;}}
  rows.push((count,Form{surface:form.clone(),source_witness:json!({"actualOriginalSourcePronounPersonNumberProfile":profiles,"actualSourcePronounRoleMorphology":original,"actualRequestedGeneratedPerson":person,"actualRequestedGeneratedNumber":number,"actualSourceSurfaceRevision":pack.surface["revision"]})}));
 }
 rows.sort_by(|a,b|b.0.cmp(&a.0).then(a.1.surface.cmp(&b.1.surface)));Ok(rows.into_iter().map(|(_,f)|f).collect())
}
fn finite_forms(pack:&control_language_structure::multilingual_pack::Pack,node:&Value,lemma:&str,person:&str,number:&str,memory:u64)->Result<Vec<Form>,String>{
 let mut forms=BTreeMap::<String,(u64,Value)>::new();let tag=tag(node);let tense=feature(tag,"Tense");let mood=feature(tag,"Mood").unwrap_or("Ind");
 let actual_lemmas=if pos(node)=="VERB"{BTreeSet::from([lemma.to_owned()])}else{words(&source_lexical_forms::token_forms(&pack.model,node,memory)?).into_iter().collect()};
 for lemma in actual_lemmas{for row in pack.surface["finiteVerbForms"][&lemma].as_array().into_iter().flatten(){
  if row["person"]!=person||row["number"]!=number||row["mood"]!=mood||tense.is_some_and(|v|row["tense"]!=v){continue;}let Some(surface)=row["surface"].as_str()else{continue;};let count=row["observations"].as_u64().unwrap_or(0);if count==0{continue;}
  forms.entry(surface.into()).or_insert((count,json!({"actualOriginalFiniteMorphology":row,"actualOriginalFiniteLemma":lemma,"actualOriginalSourceInventoryRevision":pack.surface["revision"]})));
 }}
 if pos(node)=="AUX"{let mut query=node.clone();query["tag"]=json!("AUX");if let Some(profiles)=control_language_structure::source_morphosyntax::token_profiles(pack,&query,memory/4)?{let matching=profiles["actualOriginalRoleCompatibleProfiles"].as_array().into_iter().flatten().filter(|r|r["features"]["Person"].as_str().is_some_and(|v|v.split(',').any(|p|p==person))&&r["features"]["Number"].as_str().is_some_and(|v|v.split(',').any(|n|n==number))&&tense.is_none_or(|t|r["features"]["Tense"]==t)&&r["features"]["Mood"]==mood).collect::<Vec<_>>();if !matching.is_empty(){if let Some(surface)=node["surface"].as_str(){forms.insert(surface.into(),(1,json!({"actualOriginalAuxiliaryRoleProfiles":matching,"actualSourceMorphologyReceipt":profiles["qualification"]})));}}}}
 let mut rows=forms.into_iter().map(|(surface,(count,source_witness))|(count,Form{surface,source_witness})).collect::<Vec<_>>();rows.sort_by(|a,b|b.0.cmp(&a.0).then(a.1.surface.cmp(&b.1.surface)));Ok(rows.into_iter().map(|(_,f)|f).collect())
}
fn plan(s:&Interaction,a:&Atom,pack:&control_language_structure::multilingual_pack::Pack,grant:&Value,c:&AtomicBool)->Result<Option<Program>,String>{
 let Some((target,source_fact))=target(s,a)else{return Ok(None);};let a_source=&target.arguments[1];let Some(original)=a_source["actualOriginalSourceClauseDisplay"].as_str().map(str::to_owned)else{return Ok(None);};if original.trim().is_empty(){return Ok(None);}
 let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);let native=control_language_structure::analyze(&pack.model,&original,memory,c)?;
 let Some(nodes)=native["tokens"].as_array()else{return Ok(None);};let roots=nodes.iter().filter(|n|n["head"]==0&&pos(n)=="VERB").collect::<Vec<_>>();let [root]=roots.as_slice()else{return Ok(None);};let Some(root_id)=id(root)else{return Ok(None);};let Some((index,children))=graph_index(nodes)else{return Ok(None);};
 let passive=children.get(&root_id).into_iter().flatten().any(|i|matches!(rel(&nodes[index[i]]),"nsubj:pass"|"aux:pass"));
 let Some(expected)=a_source["roles"].as_array()else{return Ok(None);};let mut used=BTreeSet::new();let mut slots=vec![];let mut witnesses=vec![];let mut handled_pronouns=BTreeSet::new();let mut subject_person=None;
 for id in children.get(&root_id).into_iter().flatten(){let node=&nodes[index[id]];let Some((role,cases))=role_name(&pack.model,nodes,&index,&children,node,passive,memory)?else{continue;};
  let mut excluded=cases.clone();for n in nodes.iter().filter(|n|pos(n)=="PUNCT"){if let Some(i)=super::id(n){excluded.insert(i);}}
  let Some(ids)=subtree(*id,&excluded,&children)else{return Ok(None);};let Some((start,end))=subtree_span(&original,nodes,&index,&ids)else{return Ok(None);};
  let raw=original.get(start..end).unwrap_or("");let matching=expected.iter().enumerate().filter(|(i,r)|!used.contains(i)&&r["role"]==role&&r["operand"]["display"]==raw).collect::<Vec<_>>();let [(at,expect)]=matching.as_slice()else{return Ok(None);};used.insert(*at);
  let term=&expect["operand"]["term"];let mut forms=vec![Form{surface:raw.into(),source_witness:json!({"actualOriginalRoleSurfaceSpan":[start,end],"actualOriginalRoleSourceTokens":ids})}];
  if pos(node)=="PRON"{
   if ids.len()!=1{return Ok(None);}handled_pronouns.insert(*id);
   if let Some(person)=perspective(term){if feature(tag(node),"Number")==Some("Plur"){return Ok(None);}forms=participant_forms(pack,node,person,memory)?;if forms.is_empty(){return Ok(None);}if rel(node).split(':').next()==Some("nsubj"){subject_person=Some(person.to_owned());}}
   else if let Some(name)=term.as_str().filter(|v|!matches!(*v,"we"|"us"|"they"|"it")&&!v.trim().is_empty()){
    forms=vec![Form{surface:name.into(),source_witness:json!({"actualOriginalResolvedParticipant":term,"actualPreviouslyAdmittedSourceReference":expect["operand"],"actualGeneratedExplicitParticipantName":true})}];
   }else{return Ok(None);}
  }
  slots.push(Slot{start,end,role:role.clone(),forms});witnesses.push(json!({"actualOriginalRole":role,"actualOriginalRoleSourceSpan":[start,end],"actualOriginalRoleHead":node,"actualOriginalRoleOperand":expect["operand"],"actualOriginalCaseSourceTokenIds":cases}));
 }
 if used.len()!=expected.len(){return Ok(None);}
 // Unmapped first/second-person material anywhere inside a descriptor or
 // embedded scope cannot silently switch its speaker with the outer reply.
 if nodes.iter().any(|n|matches!(feature(tag(n),"Person"),Some("1"|"2"))&&matches!(pos(n),"PRON"|"DET")&&id(n).is_some_and(|i|!handled_pronouns.contains(&i))){return Ok(None);}
 let lemma=target.arguments[0]["lemma"].as_str().unwrap_or("");
 let root_and_aux=std::iter::once(*root).chain(children.get(&root_id).into_iter().flatten().map(|i|&nodes[index[i]]).filter(|n|rel(n).starts_with("aux"))).collect::<Vec<_>>();
 let finite=root_and_aux.iter().filter(|n|tag(n).contains("VerbForm=Fin")||feature(tag(n),"Mood").is_some()&&feature(tag(n),"Tense").is_some()).copied().collect::<Vec<_>>();
 let [finite]=finite.as_slice()else{return Ok(None);};let Some((start,end))=span(finite)else{return Ok(None);};let raw=original.get(start..end).unwrap_or("");
 let mut verb_forms=vec![Form{surface:raw.into(),source_witness:json!({"actualOriginalFiniteToken":finite,"actualOriginalSourceForm":true})}];
 if let Some(person)=subject_person.as_deref(){verb_forms=finite_forms(pack,finite,lemma,person,"Sing",memory)?;if verb_forms.is_empty(){return Ok(None);}}
 else if let (Some(person),Some(number))=(feature(tag(finite),"Person"),feature(tag(finite),"Number")){
  verb_forms.extend(finite_forms(pack,finite,lemma,person,number,memory)?);
 }
 let mut seen_forms=BTreeSet::new();verb_forms.retain(|f|seen_forms.insert(f.surface.clone()));
 slots.push(Slot{start,end,role:"predicate".into(),forms:verb_forms});
 slots.sort_by_key(|r|r.start);if slots.windows(2).any(|p|p[0].end>p[1].start)||slots.iter().any(|r|r.forms.is_empty()){return Ok(None);}
 let identity=(0..slots.len()).collect::<Vec<_>>();let mut orders=vec![Order{slots:identity.clone(),source_witness:json!({"actualNativeOriginalSourceRoleOrder":true,"actualOriginalSourceRoleGraph":native["root"]})}];
 // Source-attested alternative core orders apply compositionally to the
 // full clause; all other source-qualified blocks stay at their own
 // original positions. Only a fresh complete parse can admit the result.
 if id(finite)==Some(root_id)&&children.get(&root_id).into_iter().flatten().all(|i|!matches!(rel(&nodes[index[i]]),"neg"|"advmod"|"aux"|"aux:pass"|"compound:prt")){
  let core=slots.iter().enumerate().filter(|(_,r)|matches!(r.role.as_str(),"subject"|"predicate"|"object")).map(|(i,r)|(r.role.as_str(),i)).collect::<BTreeMap<_,_>>();
  if core.len()==3{let mut positions=core.values().copied().collect::<Vec<_>>();positions.sort();let mut candidates=pack.surface["roleOrderCounts"].as_object().into_iter().flatten().filter_map(|(order,count)|Some((count.as_u64()?,order))).collect::<Vec<_>>();candidates.sort_by(|a,b|b.0.cmp(&a.0).then(a.1.cmp(b.1)));
   for (count,words) in candidates{let proposed=words.split_whitespace().map(|r|core.get(r).copied()).collect::<Option<Vec<_>>>();let Some(proposed)=proposed else{continue;};if proposed.len()!=3||proposed.iter().copied().collect::<BTreeSet<_>>().len()!=3{continue;}let mut order=identity.clone();for (&at,&from)in positions.iter().zip(&proposed){order[at]=from;}if !orders.iter().any(|r|r.slots==order){orders.push(Order{slots:order,source_witness:json!({"actualOriginalCorpusCoreRoleOrder":words,"actualSourceObservedRoleOrderCount":count,"actualOriginalSourceInventoryRevision":pack.surface["revision"],"otherOriginalScopeBlocksRetained":true})});}}
  }
 }
 let digits=vec![0;slots.len()];Ok(Some(Program{schema:CURSOR.into(),binding:binding(s,a)?,original_atom:a.clone(),target_atom:target,source_fact,original_text:original,grammar_revision:pack.model.revision.clone(),source_surface_revision:pack.surface["revision"].clone(),slots,orders,order:0,digits,attempts:0,source_role_spans:witnesses,native_source_graph:native}))
}
fn text(p:&Program)->Option<(String,Value)>{let order=p.orders.get(p.order)?;let mut output=String::new();let mut from=0;let mut surface=vec![];for (position,slot)in p.slots.iter().enumerate(){let source=*order.slots.get(position)?;let item=p.slots.get(source)?;let form=item.forms.get(*p.digits.get(source)?)?;output.push_str(p.original_text.get(from..slot.start)?);let start=output.len();output.push_str(&form.surface);surface.push(json!({"actualGeneratedSourceSlot":item.role,"actualGeneratedOutputSpan":[start,output.len()],"actualGeneratedSurface":form.surface,"actualSourceSurfaceWitness":form.source_witness}));from=slot.end;}output.push_str(p.original_text.get(from..)?);
 // Render sentence-initial case from the original language's actual
 // source convention, preserving exact generated span bytes (only apply
 // a same-width uppercase projection; otherwise keep the source form).
 if p.original_text.chars().next().is_some_and(char::is_uppercase){if let Some(first)=output.chars().next(){let upper=first.to_uppercase().collect::<String>();if upper.len()==first.len_utf8(){output.replace_range(..first.len_utf8(),&upper);if let Some(f)=surface.first_mut(){if f["actualGeneratedOutputSpan"][0]==0{if let Some(end)=f["actualGeneratedOutputSpan"][1].as_u64().map(|v|v as usize){f["actualGeneratedSurface"]=json!(output.get(..end).unwrap_or(""));}}}}}}
 Some((output,json!({"actualGeneratedRoleOrder":order.source_witness,"actualGeneratedRoleSurfaceChoices":surface})))}
fn next(p:&mut Program){for i in (0..p.digits.len()).rev(){p.digits[i]+=1;if p.digits[i]<p.slots[i].forms.len(){return;}p.digits[i]=0;}p.order=p.order.saturating_add(1);}
fn recover(s:&Interaction,p:&Program,pack:&control_language_structure::multilingual_pack::Pack,generated:&str,g:&Value,grant:&Value,c:&AtomicBool)->Result<Option<(bool,Value)>,String>{
 let Some(nodes)=g["tokens"].as_array()else{return Ok(None);};let roots=nodes.iter().filter(|n|n["head"]==0&&pos(n)=="VERB").collect::<Vec<_>>();let [root]=roots.as_slice()else{return Ok(None);};let Some(root_id)=id(root)else{return Ok(None);};let Some((index,children))=graph_index(nodes)else{return Ok(None);};
 let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);let mut composer=Composer{s,text:generated,surface_replay:true,desired_scope:false,model:&pack.model,pack:Some(pack),nodes,index,children,covered:BTreeSet::new(),active:BTreeSet::new(),forms:BTreeMap::new(),witnesses:vec![],reference_memo:None,query_binders:nested_query::binders(nodes,false),memory,remaining:(nodes.len()as u64).saturating_mul(8).max(1),ask:false,repair_end:None,repair_witness:Value::Null,c};
 let Some(clause)=composer.clause(root_id)?else{return Ok(None);};if composer.covered.len()!=nodes.len(){return Ok(None);}
 let forms=words(&composer.forms(root_id)?);let predicate=&p.target_atom.arguments[0];let Some(lemma)=predicate["lemma"].as_str()else{return Ok(None);};let exact_predicate=forms.len()==1&&forms.first().is_some_and(|v|v==lemma);
 let mut agreement=vec![];let mut agreement_valid=true;
 for witness in &composer.witnesses{let role=&witness["actualOriginalRoleHead"];let reference=&witness["actualReferenceWitness"];
  if rel(role).split(':').next()!=Some("nsubj")||reference["actualGeneratedSpeakerPerspective"]!=true{continue;}
  let (Some(person),Some(number))=(reference["actualGeneratedOriginalPerson"].as_str(),reference["actualGeneratedOriginalNumber"].as_str())else{agreement_valid=false;continue;};
  let finite=std::iter::once(*root).chain(composer.kids(root_id).into_iter().filter_map(|i|nodes.iter().find(|n|id(n)==Some(i)&&rel(n).starts_with("aux")))).filter(|n|tag(n).contains("VerbForm=Fin")||feature(tag(n),"Tense").is_some()&&feature(tag(n),"Mood").is_some()).collect::<Vec<_>>();
  let [finite]=finite.as_slice()else{agreement_valid=false;continue;};
  if feature(tag(finite),"Person").is_some_and(|v|v!=person)||feature(tag(finite),"Number").is_some_and(|v|v!=number){agreement_valid=false;continue;}
  let observed=finite_forms(pack,finite,lemma,person,number,memory)?.into_iter().filter(|v|finite["surface"].as_str().is_some_and(|f|f.eq_ignore_ascii_case(&v.surface))).collect::<Vec<_>>();
  if observed.is_empty(){agreement_valid=false;continue;}
  agreement.push(json!({"actualGeneratedSubjectRole":role,"actualGeneratedFiniteToken":finite,"actualOriginalAttestedSubjectFiniteAgreement":observed}));
 }
 let expected=&p.target_atom.arguments[1];let same=exact_predicate&&agreement_valid&&clause.negative==p.target_atom.negative&&clause.scope==expected["scope"]&&role_keys(&json!(clause.roles)).is_some_and(|v|Some(v)==role_keys(&expected["roles"]));
 Ok(Some((same,json!({"actualGeneratedSubjectFiniteAgreement":agreement,"actualGeneratedOriginalRootMorphology":forms,"actualGeneratedIndependentRoot":g["root"],"actualGeneratedCanonicalRoleScopes":clause.roles,"actualGeneratedFullPredicateScope":clause.scope,"actualGeneratedPolarity":clause.negative,"actualGeneratedSourceRoleWitnesses":composer.witnesses,"actualOriginalGeneratedTokenCoverage":composer.covered,"actualVerifiedCanonicalPredicate":predicate,"actualWholeSemanticReplay":same}))))
}
fn original_source_search(s:&Interaction,a:&Atom,cursor:&mut Value,grant:&Value,c:&AtomicBool)->Result<ResultState,String>{
 if a.predicate!=PREDICATE||!matches!(s.language.as_str(),"fr"|"de"|"ja")||a.validate(true).is_err(){return Ok(ResultState::Unsupported);}
 let maximum=grant["work"].as_u64().unwrap_or(0);let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);if maximum<64{return Ok(ResultState::Pending(0));}
 let Some(pack)=control_language_structure::multilingual_pack::get(&s.language,memory)?else{return Ok(ResultState::Unsupported);};
 let mut work=0u64;let mut p=if cursor.is_null(){let Some(p)=plan(s,a,pack,grant,c)?else{return Ok(ResultState::Unsupported);};work=64;p}else{
  if cursor["digest"].as_str()!=Some(digest("control.scoped-native-surface-program",&cursor["body"])?.as_str()){return Err("E_INTEGRITY: scoped surface continuation".into());}
  let p=decode::<Program>(&cursor["body"],"scope surface program")?;
  if p.schema!=CURSOR||p.binding!=binding(s,a)?||p.original_atom!=*a||p.grammar_revision!=pack.model.revision||p.source_surface_revision!=pack.surface["revision"]||source_fact(s,&p.target_atom).as_ref()!=Some(&p.source_fact)||p.digits.len()!=p.slots.len()||p.digits.iter().zip(&p.slots).any(|(i,r)|*i>=r.forms.len())||p.order>p.orders.len(){return Err("E_INTEGRITY: scope surface source binding changed".into());}
  p
 };
 if crate::cognition::workspace::serialized_extent(&p)?.saturating_mul(8)>memory/4{*cursor=seal(&p)?;return Ok(ResultState::Blocked("E_RESOURCE: native scoped surface program resident extent".into(),work));}
 while p.order<p.orders.len(){
  if c.load(Ordering::Acquire)||maximum.saturating_sub(work)<64{*cursor=seal(&p)?;return Ok(ResultState::Pending(work));}
  let Some((generated,choices))=text(&p)else{return Err("E_INTEGRITY: native scoped surface candidate slots".into());};
  if generated==p.original_text{next(&mut p);work+=1;continue;}
  let mut candidate_cost=64u64;
  let replay=(||->Result<Option<Value>,String>{
   let g=control_language_structure::analyze(&pack.model,&generated,memory,c)?;
   let tokens=g["tokens"].as_array().map(Vec::len).unwrap_or(1).max(1)as u64;
   let budget=maximum.saturating_sub(work);let workspace=memory/4;
   // Actual granted memory limits the learned joint grammar beam, not a
   // fixed language/complexity ceiling. Record the examined frontier.
   let per_beam=tokens.saturating_mul(2240).saturating_add(4096);
   let memory_width=((workspace.saturating_sub(1<<20)/per_beam.max(1))as f64).sqrt()as u64;
   let work_width=((budget/tokens.max(1))as f64).sqrt()as u64;
   let width=memory_width.min(work_width).max(1);
   let graphs=width.saturating_mul(2);
   candidate_cost=64u64.max(tokens.saturating_mul(width).saturating_mul(width)).min(budget);
   let lattice=control_language_structure::joint_structure::analyze_hypotheses(&pack.model,&generated,width as usize,graphs as usize,workspace,c)?;
   let mut verified=vec![];let mut contradictory=vec![];
   for candidate in std::iter::once(&g).chain(lattice["hypotheses"].as_array().into_iter().flatten().map(|r|&r["graph"])){
    if let Some((same,receipt))=recover(s,&p,pack,&generated,candidate,grant,c)?{if same{verified.push(receipt);}else{contradictory.push(receipt);}}
   }
   if verified.is_empty()||!contradictory.is_empty(){return Ok(None);}
   Ok(Some(json!({"text":generated,"meaning":{"act":"assert","atoms":[p.original_atom]},"realizer":"native-original-source-whole-scoped-role-generation/1","actualCompleteOriginalSourceScopePreserved":true,"actualOriginalCanonicalReplyAtom":p.original_atom,"actualIndependentlyAttributedTargetLanguageAtom":p.target_atom,"actualTargetOriginalSourceFact":p.source_fact,"actualOriginalSourceRoleSpans":p.source_role_spans,"actualGeneratedMorphosyntacticProgram":choices,"actualIndependentGeneratedWholeClauseReplays":verified,"actualNoCompetingCompleteGeneratedMeaningAmongExaminedNativeAlternatives":true,"actualGeneratedStructuralBeamWidth":width,"actualGeneratedStructuralAlternativeGrant":graphs,"actualWholeStructuralSearchExhaustive":lattice["exactWholeSearch"],"actualOriginalSourceInventoryRevision":p.source_surface_revision,"actualOriginalStructureRevision":p.grammar_revision,"actualGeneratedSourceTextNotOwnerInstruction":true,"actualOutputSpeakerPerspectiveRevalidated":true,"actualNativeGeneratedTextChangedFromOriginal":true,"externalModel":false,"worldFactsAsserted":false})))
  })();
  match replay{Ok(Some(v))=>{*cursor=Value::Null;return Ok(ResultState::Realized(v,work.saturating_add(candidate_cost)));},Ok(None)=>{p.attempts=p.attempts.saturating_add(1);next(&mut p);work=work.saturating_add(candidate_cost);},Err(e)if e.starts_with("E_RESOURCE")||e.starts_with("E_CANCELLED")=>{*cursor=seal(&p)?;return Ok(ResultState::Blocked(e,work));},Err(e)=>return Err(e)}
 }
 *cursor=Value::Null;Ok(ResultState::Exhausted(work))
}

/// Independent canonical and original-source surface mechanisms share
/// the same renewable request. Do not make an already available exact
/// original-target language realization wait for an exhaustive new
/// grammatical search; both frontiers remain source-pinned.
pub(in crate::cognition::workspace::dialogue) fn search(s:&Interaction,a:&Atom,cursor:&mut Value,grant:&Value,c:&AtomicBool)->Result<ResultState,String>{
 const JOINT:&str="asterion.control.independent-scoped-surface-search/1";
 if a.predicate!=PREDICATE||a.validate(true).is_err(){return Ok(ResultState::Unsupported);}
 let pin=binding(s,a)?;let mut state=if cursor.is_null(){json!({"schema":JOINT,"binding":pin,"canonical":null,"original":null,"canonicalComplete":false,"originalComplete":false,"next":"canonical"})}
 else if cursor["schema"]==JOINT{if cursor["binding"]!=pin{return Err("E_INTEGRITY: independent source surface binding changed".into());}cursor.clone()}
 else if cursor["actualSurfaceRoute"]=="canonical"{json!({"schema":JOINT,"binding":pin,"canonical":cursor["cursor"],"original":null,"canonicalComplete":false,"originalComplete":false,"next":"original"})}
 else if cursor["actualSurfaceRoute"]=="original"{json!({"schema":JOINT,"binding":pin,"canonical":null,"original":cursor["cursor"],"canonicalComplete":true,"originalComplete":false,"next":"original"})}
 else{json!({"schema":JOINT,"binding":pin,"canonical":null,"original":cursor,"canonicalComplete":true,"originalComplete":false,"next":"original"})};
 // Fast incumbent native scope grammar already independently realizes
 // these complete simple clauses. It is not a source quotation.
 if cursor.is_null()&&s.language=="en"&&grant["work"].as_u64().unwrap_or(0)>=64{if let Some(row)=super::super::surface_graph::realize_source_scoped(s,a,grant,c)?.filter(|v|v["actualSourceAttributedSurfaceNotGeneratedGrammar"]!=true){return Ok(ResultState::Realized(row,64));}}
 let mut work=0u64;let mut blocker=None;let mut attempted=BTreeSet::new();let maximum=grant["work"].as_u64().unwrap_or(0);
 if s.language=="en"{state["originalComplete"]=json!(true);}
 loop{if state["canonicalComplete"]==true&&state["originalComplete"]==true{*cursor=Value::Null;return Ok(if work==0{ResultState::Unsupported}else{ResultState::Exhausted(work)});}
  let remaining=maximum.saturating_sub(work);if remaining<64||c.load(Ordering::Acquire){*cursor=state;return Ok(if let Some(e)=blocker{ResultState::Blocked(e,work)}else{ResultState::Pending(work)});}
  let canonical=state["canonicalComplete"]!=true&&(state["next"]!="original"||state["originalComplete"]==true);
  let (field,done,next)=if canonical{("canonical","canonicalComplete","original")}else{("original","originalComplete","canonical")};
  if !attempted.insert(field){*cursor=state;return Ok(if let Some(e)=blocker{ResultState::Blocked(e,work)}else{ResultState::Pending(work)});}
  let mut inner=state[field].clone();let parallel=state["canonicalComplete"]!=true&&state["originalComplete"]!=true;let amount=if parallel{(remaining/2).max(64).min(remaining)}else{remaining};let mut local=grant.clone();local["work"]=json!(amount);
  let result=if canonical{super::canonical_surface::search(s,a,false,&mut inner,&local,c)}else{original_source_search(s,a,&mut inner,&local,c)};
  let result=match result{Ok(v)=>v,Err(e)if e.starts_with("E_RESOURCE")||e.starts_with("E_CANCELLED")=>ResultState::Blocked(e,0),Err(e)=>return Err(e)};
  state["next"]=json!(next);state[field]=inner;
  match result{ResultState::Realized(v,w)=>{*cursor=Value::Null;return Ok(ResultState::Realized(v,work.saturating_add(w)));},
   ResultState::Pending(w)=>work=work.saturating_add(w),ResultState::Blocked(e,w)=>{work=work.saturating_add(w);blocker=Some(e);},
   ResultState::Exhausted(w)=>{work=work.saturating_add(w);state[done]=json!(true);state[field]=Value::Null;},ResultState::Unsupported=>{state[done]=json!(true);state[field]=Value::Null;}}
 }
}
pub(in crate::cognition::workspace::dialogue) fn query_search(s:&Interaction,a:&Atom,cursor:&mut Value,grant:&Value,c:&AtomicBool)->Result<ResultState,String>{super::canonical_surface::search(s,a,true,cursor,grant,c)}

pub(in crate::cognition::workspace::dialogue) fn remember_canonical_surface(s:&mut Interaction,v:&Value,grant:&Value)->Result<(),String>{super::canonical_surface::remember(s,v,grant)}
