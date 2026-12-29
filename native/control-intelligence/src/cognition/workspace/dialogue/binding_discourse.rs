//! Complete proof-backed relational answer discourse. The original answer
//! relation is compacted into a reduced decision diagram over exact bound
//! variables, not a bag of names or a guessed Cartesian product. A second
//! traversal independently reconstructs all original tuples before delivery.
use super::*;

struct Budget{remaining:u64,memory:u64,extent:u64}
impl Budget{
 fn charge(&mut self,n:u64,c:&AtomicBool)->Result<(),String>{if c.load(Ordering::Acquire){return Err("E_CANCELLED: complete answer relation discourse".into());}if self.remaining<n{return Err("E_RESOURCE: renewable original answer factorization work".into());}self.remaining-=n;Ok(())}
 fn reserve(&mut self,n:u64)->Result<(),String>{self.extent=self.extent.saturating_add(n);if self.extent>self.memory{return Err("E_RESOURCE: complete original answer relation discourse".into());}Ok(())}
}
fn key(b:&Bindings)->String{json!(b).to_string()}
fn list(lang:&str,values:&[String])->String{
 let Some(last)=values.last()else{return String::new();};if values.len()==1{return last.clone();}
 let (separator,join)=match lang{"fr"=>(", "," et "),"de"=>(", "," und "),"ja"=>("、","、"),_=>(", "," and ")};
 format!("{}{}{}",values[..values.len()-1].join(separator),join,last)
}
fn qualification(lang:&str)->&'static str{match lang{"fr"=>"Les éléments disponibles établissent les réponses suivantes :","de"=>"Die vorliegenden Belege stützen folgende Antworten:","ja"=>"根拠から確認できる回答：",_=>"The supported answers are:"}}
fn rectangle_note(lang:&str)->&'static str{match lang{"fr"=>"Chaque combinaison indiquée est étayée.","de"=>"Jede angegebene Kombination ist belegt.","ja"=>"記載したすべての組み合わせに根拠があります。",_=>"Every combination shown here is supported."}}
fn raw_label(s:&Interaction,v:&Value)->String{v.as_str().map(|name|scoped_subject_label(s,name)).unwrap_or_else(||v.to_string())}
fn source_role_labels(s:&Interaction,variables:&BTreeSet<String>)->BTreeMap<String,Value>{
 let mut out=BTreeMap::new();for var in variables{
  let mut exact=Vec::new();for role in s.meaning["sourceRoleParticipants"].as_array().into_iter().flatten(){if !semantic::variables(&role["entity"]).contains(var){continue;}let Some((a,b))=role["originalSourceSpan"][0].as_u64().zip(role["originalSourceSpan"][1].as_u64())else{continue;};let Some(raw)=s.text.get(a as usize..b as usize).filter(|v|!v.is_empty())else{continue;};
   let head=role["sourceHeadSurface"].as_str().unwrap_or("");let interrogative=role["sourceHeadTag"].as_str().is_some_and(|tag|tag.contains("PronType=Int"));if head.is_empty()||!raw.contains(head){continue;}if interrogative{exact.push(json!({"text":raw,"actualOriginalInterrogativeSourceSpan":[a,b],"actualOriginalSourceSemanticRole":role["role"],"actualOriginalLabelNotInferred":true}));}
  }
  exact.sort_by_key(|r|r["actualOriginalInterrogativeSourceSpan"][0].as_u64());exact.dedup_by(|a,b|a["text"]==b["text"]);
  let value=if exact.len()==1{exact.remove(0)}else{json!({"text":var,"actualOriginalNativeVariableIdentifier":var,"actualNoUnverifiedRoleLabelInvented":true})};out.insert(var.clone(),value);
 }out
}
fn query_scope(s:&Interaction,queries:&[Atom])->bool{
 s.meaning["act"]=="query"&&!queries.is_empty()&&s.answers["status"]=="supported"&&s.answers["closureComplete"]==true&&s.answers["absenceIsFalse"]==false&&s.answers["conflicts"].as_array().is_none_or(Vec::is_empty)&&!s.answers["conditionalSolutions"].as_array().is_some_and(|v|!v.is_empty())&&s.meaning["explain"]!=true&&s.meaning["purposeExplanation"].is_null()&&s.meaning["conversationIntent"]["explanatoryPurpose"]!=true&&s.meaning["openEventFrame"].is_null()&&s.meaning["relativeConjunction"]!=true&&s.meaning["sourceTypedAnswerConstraint"].is_null()&&s.meaning["sourceTypedAnswerConstraints"].is_null()&&s.meaning["scenarioSource"].is_null()&&s.answers["reviewedSourceQuery"].is_null()
}
fn query_variables(queries:&[Atom])->BTreeSet<String>{queries.iter().flat_map(|a|a.arguments.iter().flat_map(semantic::variables)).collect()}
fn exact_binding(value:&Value,variables:&BTreeSet<String>)->Option<Bindings>{
 let decoded=decode::<Bindings>(value,"native answer relation exact tuple").ok()?;if decoded.len()!=variables.len()||variables.iter().any(|name|decoded.get(name).is_none_or(|v|!semantic::variables(v).is_empty())){return None;}Some(decoded)
}
/// Build a lossless decision diagram bottom-up. Identical suffix relation
/// nodes share a branch, which is exactly the condition under which a
/// single list on an earlier role may apply to all its members.
fn factor(rows:&BTreeMap<String,Bindings>,order:&[String],budget:&mut Budget,c:&AtomicBool)->Result<(String,BTreeMap<String,Value>),String>{
 let leaf=digest("control.native-answer-factor-node",&json!({"leaf":true}))?;let mut nodes=BTreeMap::from([(leaf.clone(),json!({"leaf":true}))]);let mut frontier=BTreeMap::<Vec<String>,String>::new();
 for row in rows.values(){budget.charge(1,c)?;let mut prefix=Vec::new();for var in order{let Some(value)=row.get(var)else{return Err("E_SCOPE: original answer tuple role missing".into());};prefix.push(value.to_string());}budget.reserve(prefix.iter().map(|v|v.len()as u64+32).sum())?;frontier.insert(prefix,leaf.clone());}
 for var in order.iter().rev(){
  let mut groups=BTreeMap::<Vec<String>,BTreeMap<String,Vec<String>>>::new();
  for (mut path,child) in frontier{budget.charge(1,c)?;let Some(value)=path.pop()else{return Err("E_INTEGRITY: original answer factor prefix".into());};groups.entry(path).or_default().entry(child).or_default().push(value);}
  let mut next=BTreeMap::new();for(path,arms)in groups{let mut encoded=Vec::new();for (child,mut values) in arms{budget.charge(1,c)?;values.sort();values.dedup();let values=values.into_iter().map(|v|serde_json::from_str::<Value>(&v).map_err(|e|e.to_string())).collect::<Result<Vec<_>,_>>()?;encoded.push(json!({"actualExactRoleValues":values,"actualSuffixRelationNode":child}));}
   let body=json!({"leaf":false,"actualOriginalQueryVariable":var,"actualDisjointRoleValueArms":encoded});let id=digest("control.native-answer-factor-node",&body)?;if !nodes.contains_key(&id){budget.reserve(crate::cognition::workspace::serialized_extent(&body)?.saturating_mul(4))?;nodes.insert(id.clone(),body);}next.insert(path,id);
  }frontier=next;
 }
 let root=frontier.remove(&Vec::<String>::new()).ok_or("E_INTEGRITY: original answer factor root")?;if !frontier.is_empty(){return Err("E_INTEGRITY: incomplete original answer factor root".into());}Ok((root,nodes))
}
/// Independent expansion checks every source tuple. No omitted branch,
/// overlapping role assignment or invented cross-combination is tolerated.
fn expand(root:&str,nodes:&BTreeMap<String,Value>,expected:&BTreeMap<String,Bindings>,budget:&mut Budget,c:&AtomicBool)->Result<BTreeSet<String>,String>{
 let mut todo=vec![(root.to_owned(),Bindings::new())];let mut actual=BTreeSet::new();
 while let Some((id,prior))=todo.pop(){budget.charge(1,c)?;let node=nodes.get(&id).ok_or("E_INTEGRITY: answer factor reference")?;if node["leaf"]==true{let k=key(&prior);if !expected.contains_key(&k)||!actual.insert(k){return Err("E_INTEGRITY: factor introduced or duplicated an original binding".into());}continue;}let name=node["actualOriginalQueryVariable"].as_str().ok_or("E_INTEGRITY: factor role")?;
  if prior.get(name).is_some(){return Err("E_INTEGRITY: repeated factor variable".into());}for arm in node["actualDisjointRoleValueArms"].as_array().into_iter().flatten(){let child=arm["actualSuffixRelationNode"].as_str().ok_or("E_INTEGRITY: original answer factor child")?;for value in arm["actualExactRoleValues"].as_array().into_iter().flatten(){budget.charge(1,c)?;let mut row=prior.clone();row.insert(name.to_owned(),value.clone());todo.push((child.to_owned(),row));if todo.len().saturating_add(actual.len())>expected.len().saturating_mul(2){return Err("E_INTEGRITY: factor expansion exceeded original relation".into());}}}
 }
 if actual.len()!=expected.len(){return Err("E_INTEGRITY: factor did not preserve all original bindings".into());}Ok(actual)
}
/// Render each exact rectangular term. Distinct canonical values with the
/// same apparent name retain their individuality in the actual delivery.
fn sections(s:&Interaction,root:&str,nodes:&BTreeMap<String,Value>,rows:&BTreeMap<String,Bindings>,labels:&BTreeMap<String,Value>,budget:&mut Budget,c:&AtomicBool)->Result<(String,Vec<Value>),String>{
 let mut display=BTreeMap::<String,String>::new();let mut by_label=BTreeMap::<String,BTreeSet<String>>::new();for tuple in rows.values(){for value in tuple.values(){let k=value.to_string();let label=raw_label(s,value);by_label.entry(label.clone()).or_default().insert(k.clone());display.entry(k).or_insert(label);}}
 for(k,label)in &mut display{if by_label.get(label.as_str()).is_some_and(|set|set.len()>1){let reference=match s.language.as_str(){"fr"=>"référence","de"=>"Referenz","ja"=>"識別子",_=>"reference"};*label=format!("{label} ({reference}: {k})");}}
 let mut todo=vec![(root.to_owned(),Vec::<(String,Vec<Value>)>::new())];let mut out=Vec::new();let mut delivered=BTreeSet::new();
 while let Some((id,path))=todo.pop(){budget.charge(1,c)?;let node=nodes.get(&id).ok_or("E_INTEGRITY: answer factor surface node")?;
  if node["leaf"]==true{
   let mut clauses=Vec::new();let mut multiple=0usize;for (name,values)in &path{let mut parts=values.iter().map(|v|display.get(&v.to_string()).cloned().ok_or("E_INTEGRITY: missing exact answer value label")).collect::<Result<Vec<_>,_>>()?;parts.sort();let text=list(&s.language,&parts);if values.len()>1{multiple+=1;}clauses.push(if labels.len()==1{text}else{format!("{}: {text}",labels.get(name).and_then(|v|v["text"].as_str()).unwrap_or(name))});}
   let mut text=clauses.join(if s.language=="ja"{"；"}else{"; "});if !text.ends_with(['.','!','?','。','！','？']){text.push(if s.language=="ja"{'。'}else{'.'});}if multiple>1{if s.language!="ja"{text.push(' ');}text.push_str(rectangle_note(&s.language));}
   // Bind the actual rendered rectangle to all and only its original
   // source tuples. Matching the complete typed values prevents a name
   // collision or a renderer from silently expanding the result.
   let mut covered=Vec::new();let mut rectangle=vec![(0usize,Bindings::new())];while let Some((depth,prior))=rectangle.pop(){budget.charge(1,c)?;if depth==path.len(){let k=key(&prior);if !rows.contains_key(&k)||!delivered.insert(k.clone()){return Err("E_INTEGRITY: overlapping or invented answer surface scope".into());}covered.push(k);continue;}let(name,values)=&path[depth];for value in values{let mut next=prior.clone();next.insert(name.clone(),value.clone());rectangle.push((depth+1,next));if rectangle.len().saturating_add(delivered.len())>rows.len().saturating_mul(2){return Err("E_INTEGRITY: rendered rectangle exceeds original answer relation".into());}}}
   if covered.is_empty(){return Err("E_INTEGRITY: ungrounded answer surface scope".into());}budget.reserve(text.len()as u64+covered.iter().map(|k|k.len()as u64+32).sum::<u64>())?;
   out.push(json!({"text":text,"actualOriginalBindingKeysCovered":covered,"actualExactFactorRoleDomains":path,"actualFullRectangleIndependentlyVerified":true}));continue;
  }
  let var=node["actualOriginalQueryVariable"].as_str().ok_or("E_INTEGRITY: original surface factor role")?;
  for arm in node["actualDisjointRoleValueArms"].as_array().into_iter().flatten().rev(){let child=arm["actualSuffixRelationNode"].as_str().ok_or("E_INTEGRITY: original surface factor child")?;let vals=arm["actualExactRoleValues"].as_array().ok_or("E_INTEGRITY: original factor values")?;budget.charge(1,c)?;let mut scoped=path.clone();scoped.push((var.into(),vals.clone()));todo.push((child.into(),scoped));}
 }
 if delivered.len()!=rows.len(){return Err("E_INTEGRITY: original answer delivery omitted bindings".into());}
 let lines=out.iter().filter_map(|r|r["text"].as_str()).collect::<Vec<_>>().join("\n");let text=if out.len()==1{format!("{}{}{}",qualification(&s.language),if s.language=="ja"{""}else{" "},lines)}else{format!("{}\n{lines}",qualification(&s.language))};Ok((text,out))
}
/// Consume either independently checked current graph answer groups or
/// independently revalidated native query solution witnesses. The caller
/// supplies original complete grounded claim receipts for each binding.
pub(super) fn compose_checked(s:&Interaction,queries:&[Atom],groups:&[Value],grant:&Value,c:&AtomicBool)->Result<Option<Value>,String>{
 if !query_scope(s,queries)||!matches!(s.language.as_str(),"en"|"fr"|"de"|"ja"){return Ok(None);}let variables=query_variables(queries);if variables.is_empty(){return Ok(None);}
 let total=grant["work"].as_u64().unwrap_or(0);let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);let mut budget=Budget{remaining:total,memory:memory/4,extent:0};
 let run=(||->Result<Option<Value>,String>{
  let mut tuples=BTreeMap::<String,Bindings>::new();let mut evidence=BTreeMap::<String,Value>::new();for group in groups{budget.charge(1,c)?;let Some(binding)=exact_binding(&group["actualOriginalBinding"],&variables)else{return Ok(None);};let expected=queries.iter().map(|a|semantic::substitute_atom(a,&binding)).collect::<Result<Vec<_>,_>>()?;let Some(claims)=group["groundedOriginalClaims"].as_array()else{return Ok(None);};if expected.iter().any(|a|a.validate(true).is_err()||!claims.iter().any(|r|r["atom"]==json!(a)&&r["actualSourceWitnesses"].as_array().is_some_and(|w|!w.is_empty()))){return Ok(None);}let k=key(&binding);if tuples.insert(k.clone(),binding).is_some(){return Ok(None);}budget.reserve(crate::cognition::workspace::serialized_extent(group)?.saturating_mul(4))?;evidence.insert(k,group.clone());}
  if tuples.len()<2{return Ok(None);}let mut expected=BTreeSet::new();for row in s.answers["solutions"].as_array().into_iter().flatten(){budget.charge(1,c)?;let Some(binding)=exact_binding(&row["bindings"],&variables)else{return Ok(None);};expected.insert(key(&binding));}
  if tuples.keys().cloned().collect::<BTreeSet<_>>()!=expected{return Ok(None);}
  let labels=source_role_labels(s,&variables);let mut order=variables.into_iter().collect::<Vec<_>>();let unique=|var:&str|tuples.values().filter_map(|row|row.get(var)).map(Value::to_string).collect::<BTreeSet<_>>().len();let mut cardinality=BTreeMap::new();for var in &order{budget.charge(tuples.len()as u64,c)?;cardinality.insert(var.clone(),unique(var));}
  order.sort_by_key(|v|(cardinality[v],labels[v]["actualOriginalInterrogativeSourceSpan"][0].as_u64().unwrap_or(u64::MAX),v.clone()));
  let(root,nodes)=factor(&tuples,&order,&mut budget,c)?;let actual=expand(&root,&nodes,&tuples,&mut budget,c)?;if actual!=expected{return Ok(None);}
  let(text,sections)=sections(s,&root,&nodes,&tuples,&labels,&mut budget,c)?;let proof=evidence.into_values().collect::<Vec<_>>();
  Ok(Some(json!({"operator":"native-binding-partitioned-answer","text":text,"actualCompleteAnswerFactorization":{"actualRoot":root,"actualNodes":nodes,"actualOriginalDimensionOrder":order,"actualOriginalRoleLabels":labels,"actualOriginalBindingKeys":expected,"actualIndependentExpansionVerified":true,"actualOriginalSurfaceSections":sections,"actualNoCrossProductOverUnrelatedBindings":true},"actualBindingGroups":proof,"actualAllOriginalJoinedAnswerBindingsDelivered":true,"actualAllOriginalConjunctProofScopesRetained":true,"actualQuestionScopeNotRegenerated":true,"actualSourceLanguage":s.language,"actualOutputTextSha256":asterion_store::persistence::hash(text.as_bytes()),"actualOriginalSource":s.source,"actualKnowledgeRevision":s.knowledge.revision,"actualEvaluationTime":s.time,"actualOriginalQueryAtoms":queries,"actualFactorizationWork":total.saturating_sub(budget.remaining),"unshownBindingRows":0,"namedBindingsNotCrossCombined":true,"worldPopulationNotEstablished":true,"externalEffectsAuthorized":false})))
 })();match run{Err(e)if e.starts_with("E_RESOURCE")=>Ok(None),v=>v}
}
pub(super) fn compose(s:&Interaction,grant:&Value,c:&AtomicBool)->Result<Option<Value>,String>{
 let queries=atoms(&s.meaning).unwrap_or_default();if !query_scope(s,&queries){return Ok(None);}let variables=query_variables(&queries);if variables.is_empty(){return Ok(None);}
 let mut groups=BTreeMap::<String,Value>::new();let mut extent=0u64;let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);let mut work=grant["work"].as_u64().unwrap_or(0);
 for solution in s.answers["solutions"].as_array().into_iter().flatten(){if c.load(Ordering::Acquire){return Err("E_CANCELLED: original binding proof discourse".into());}if work==0{return Ok(None);}work-=1;let Some(bindings)=exact_binding(&solution["bindings"],&variables)else{return Ok(None);};let k=key(&bindings);if groups.contains_key(&k){continue;}
  let mut claims=Vec::new();let mut seen=BTreeSet::new();for a in &queries{if work==0{return Ok(None);}work-=1;let grounded=semantic::substitute_atom(a,&bindings)?;if grounded.validate(true).is_err(){return Ok(None);}if !seen.insert(grounded.key()){continue;}
   let mut witnesses=Vec::new();for row in solution["evidence"].as_array().into_iter().flatten().filter(|r|r["atom"]==json!(grounded)){if s.knowledge.live_relation_beliefs(&grounded.predicate,grounded.arguments.len(),s.time).any(|b|b.atom==grounded&&b.valid.contains(s.time)&&!b.epistemic.conditional()&&row["belief"].as_str()==Some(b.id.as_str())&&row["sources"]==json!(b.sources)){witnesses.push(row.clone());}}
   if witnesses.is_empty()||s.knowledge.live_relation_beliefs(&grounded.predicate,grounded.arguments.len(),s.time).any(|b|b.atom==grounded.opposite()){return Ok(None);}claims.push(json!({"atom":grounded,"actualSourceWitnesses":witnesses}));
  }let group=json!({"actualOriginalBinding":bindings,"groundedOriginalClaims":claims,"wholeConjunctionWitnessed":true,"distinctBindingMembershipPreserved":true});extent=extent.saturating_add(crate::cognition::workspace::serialized_extent(&group)?.saturating_mul(4));if extent>memory/4{return Ok(None);}groups.insert(k,group);
 }
 let mut local=grant.clone();local["work"]=json!(work);compose_checked(s,&queries,&groups.into_values().collect::<Vec<_>>(),&local,c)
}
