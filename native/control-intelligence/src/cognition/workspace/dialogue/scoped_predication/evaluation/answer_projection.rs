//! A completed proof is a relation of original requested role bindings,
//! not an unordered bag of names. Build the actual answer groups under
//! renewable physical work, retaining references to original proof rows
//! rather than copying the same source fact for every partial assignment.
use super::*;
#[derive(Clone,Serialize,Deserialize)]
struct Group{bindings:Value,facts:BTreeMap<usize,Vec<usize>>,representative:usize}
#[derive(Clone,Serialize,Deserialize,Default)]
pub(super) struct Projection{fact:usize,row:usize,support:BTreeMap<String,Group>,contrary:BTreeMap<String,Group>,unresolved:Vec<(usize,usize)>,conditional:Vec<(usize,usize)>,fact_base_extent:u64,output_extent:u64}
fn selected_fact(fact:&Value,indices:&[usize])->Result<Value,String>{let fields=fact.as_object().ok_or("E_INTEGRITY: source proof object")?;let mut selected=fields.iter().filter(|(k,_)|k.as_str()!="actualCompleteSourceRoleBindings").map(|(k,v)|(k.clone(),v.clone())).collect::<serde_json::Map<String,Value>>();let rows=indices.iter().map(|i|fact["actualCompleteSourceRoleBindings"].get(*i).ok_or("E_INTEGRITY: exact selected source proof row")).collect::<Result<Vec<_>,_>>()?;selected.insert("actualCompleteSourceRoleBindings".into(),json!(rows));Ok(Value::Object(selected))}
fn source_rank(fact:&Value)->(usize,usize){let a=&fact["actualOriginalSourceAtom"]["arguments"][1];(a["roles"].as_array().map(Vec::len).unwrap_or(usize::MAX),a["actualOriginalSourceClauseDisplay"].as_str().map(str::len).unwrap_or(usize::MAX))}
impl Projection{
 pub(super) fn complete(&self,facts:&[Value])->bool{self.fact>=facts.len()}
 pub(super) fn step(&mut self,variables:&BTreeSet<String>,facts:&[Value])->Result<(),String>{
  let Some(fact)=facts.get(self.fact)else{return Ok(());};let all=&fact["actualCompleteSourceRoleBindings"];let Some(row)=all.get(self.row)else{self.fact+=1;self.row=0;self.fact_base_extent=0;return Ok(());};
  if self.row==0{self.fact_base_extent=crate::cognition::workspace::serialized_extent(fact)?.saturating_sub(crate::cognition::workspace::serialized_extent(all)?);}
  let index=(self.fact,self.row);let row_extent=crate::cognition::workspace::serialized_extent(row)?.saturating_add(16);self.row+=1;
  if row["actualDefiniteDescriptionIdentityUnresolved"]==true{self.unresolved.push(index);self.output_extent=self.output_extent.saturating_add(self.fact_base_extent).saturating_add(row_extent.saturating_mul(2)).saturating_add(128);return Ok(());}
  if row["actualConceptReadingUnresolved"]==true{self.conditional.push(index);self.output_extent=self.output_extent.saturating_add(self.fact_base_extent).saturating_add(row_extent.saturating_mul(2)).saturating_add(128);return Ok(());}
  let bindings=&row["actualNativeGroundBindings"];if variables.iter().any(|name|bindings.get(name).is_none()){return Ok(());}
  let Some(polarity)=fact["actualExplicitSourcePolarityMatchesOriginalQuery"].as_bool()else{return Err("E_INTEGRITY: scoped answer proof polarity missing".into());};
  let fact_index=self.fact;let key=bindings.to_string();let target=if polarity{&mut self.support}else{&mut self.contrary};
  let new_group=!target.contains_key(&key);let entry=target.entry(key).or_insert_with(||Group{bindings:bindings.clone(),facts:BTreeMap::new(),representative:fact_index});
  let new_fact=!entry.facts.contains_key(&fact_index);entry.facts.entry(fact_index).or_default().push(index.1);if source_rank(fact)<source_rank(&facts[entry.representative]){entry.representative=fact_index;}
  self.output_extent=self.output_extent.saturating_add(row_extent);if new_group{self.output_extent=self.output_extent.saturating_add(crate::cognition::workspace::serialized_extent(bindings)?.saturating_mul(2)).saturating_add(128);}if new_fact{self.output_extent=self.output_extent.saturating_add(self.fact_base_extent).saturating_add(128);}Ok(())
 }
 pub(super) fn materialize(&self,facts:&[Value])->Result<(BTreeMap<String,Value>,BTreeMap<String,Value>,Vec<Value>,Vec<Value>),String>{
  let groups=|m:&BTreeMap<String,Group>|->Result<BTreeMap<String,Value>,String>{m.iter().map(|(key,g)|{let evidence=g.facts.iter().map(|(i,indices)|->Result<Value,String>{let fact=facts.get(*i).ok_or("E_INTEGRITY: scoped answer proof source ordinal")?;selected_fact(fact,indices)}).collect::<Result<Vec<_>,_>>()?;Ok((key.clone(),json!({"bindings":g.bindings,"actualScopedSourceEvidence":evidence,"actualExactSourceProofOrdinals":g.facts.keys().copied().collect::<Vec<_>>()}))) }).collect()};
  let rows=|indices:&[(usize,usize)],key:&str|->Result<Vec<Value>,String>{indices.iter().map(|(a,b)|{let fact=facts.get(*a).ok_or("E_INTEGRITY: scoped unresolved fact ordinal")?;let row=fact["actualCompleteSourceRoleBindings"].get(*b).ok_or("E_INTEGRITY: scoped unresolved binding ordinal")?;let mut result=json!({"actualSourceMatch":selected_fact(fact,&[*b])?});result[key]=row.clone();Ok(result)}).collect()};
  Ok((groups(&self.support)?,groups(&self.contrary)?,rows(&self.unresolved,"actualUnresolvedSourceRole")?,rows(&self.conditional,"actualConditionalSourceConceptInterpretation")?))
 }
 pub(super) fn materialized_extent(&self,facts:&[Value])->Result<u64,String>{if !self.complete(facts){return Err("E_STATE: source answer projection not complete".into());}Ok(self.output_extent)}
 /// One concise, independently witnessed source proposition per relevant
 /// complete binding scope. Direct variable answers use their actual tuple
 /// values; proof-surface search is reserved for an explanatory purpose.
 pub(super) fn surface_queue(&self,facts:&[Value],variables:&BTreeSet<String>,explain:bool)->Result<Vec<Atom>,String>{
  if !variables.is_empty()&&!explain{return Ok(vec![]);}let mut seen=BTreeSet::new();let mut result=vec![];
  for groups in [&self.support,&self.contrary]{for g in groups.values(){let fact=facts.get(g.representative).ok_or("E_INTEGRITY: scoped representative source proof")?;let atom=decode::<Atom>(&fact["actualOriginalSourceAtom"],"actual scoped representative source proposition")?;if seen.insert(atom.key()){result.push(atom);}}}Ok(result)
 }
}
fn role_label(language:&str,role:&str)->String{let role=if role.starts_with("obl:tmod"){"temporal"}else if role.starts_with("obl:loc"){"location"}else{role.split(':').next().unwrap_or(role)};match(language,role){
 ("fr","nsubj"|"subject")=>"sujet",("fr","obj"|"object")=>"objet",("fr","iobj"|"indirect-object")=>"complément indirect",("fr","temporal")=>"moment",("fr","location")=>"lieu",("fr",_)=>"argument",
 ("de","nsubj"|"subject")=>"Subjekt",("de","obj"|"object")=>"Objekt",("de","iobj"|"indirect-object")=>"indirektes Objekt",("de","temporal")=>"Zeit",("de","location")=>"Ort",("de",_)=>"Argument",
 ("ja","nsubj"|"subject")=>"主語",("ja","obj"|"object")=>"目的語",("ja","iobj"|"indirect-object")=>"間接目的語",("ja","temporal")=>"時",("ja","location")=>"場所",("ja",_)=>"項",
 (_,"nsubj"|"subject")=>"subject",(_,"obj"|"object")=>"object",(_,"iobj"|"indirect-object")=>"indirect object",(_,"temporal")=>"time",(_,"location")=>"location",_=>"argument"
 }.to_owned()}
fn requested_roles(s:&Interaction,q:&Atom,variables:&BTreeSet<String>)->Vec<Value>{
 let mut rows=vec![];let mut used=BTreeSet::new();let current=&s.meaning["actualSourceScopedPredication"]["actualOriginalScopedInterrogativeRoles"];
 for b in current.as_array().into_iter().flatten(){let Some(name)=b["actualRequestedVariable"].as_str().filter(|n|variables.contains(*n))else{continue;};if !used.insert(name.to_owned()){continue;}let role=b["actualDependencyRolePathToMatrix"].as_array().and_then(|v|v.first()).and_then(Value::as_str).unwrap_or("");let token=&b["actualOriginalInterrogativeToken"];let grammar_label=role_label(&s.language,role);let direct=q.arguments.get(1).into_iter().flat_map(|f|f["roles"].as_array().into_iter().flatten()).find(|r|r["operand"]["mode"]=="query-variable"&&semantic::variable(&r["operand"]["term"])==Some(name)).and_then(|r|r["operand"]["display"].as_str()).filter(|v|!v.trim().is_empty());let label=direct.or_else(||token["surface"].as_str()).filter(|v|!v.trim().is_empty()).map(str::to_owned).unwrap_or_else(||grammar_label.clone());
  rows.push(json!({"variable":name,"label":label,"actualGrammaticalRoleLabel":grammar_label,"actualOriginalInterrogative":token["surface"],"actualOriginalInterrogativeByteSpan":token["byteSpan"],"actualOriginalDependencyRolePath":b["actualDependencyRolePathToMatrix"],"actualOriginalSourceRoleBinder":b}));
 }
 rows.sort_by_key(|r|r["actualOriginalInterrogativeByteSpan"][0].as_u64().unwrap_or(u64::MAX));
 for(name,role)in q.arguments.get(1).into_iter().flat_map(|f|f["roles"].as_array().into_iter().flatten()).flat_map(|r|semantic::variables(&r["operand"]["term"]).into_iter().map(move|v|(v,r))){
  if !variables.contains(&name)||!used.insert(name.clone()){continue;}let label=role_label(&s.language,role["role"].as_str().unwrap_or(""));rows.push(json!({"variable":name,"label":label,"actualOriginalScopedRole":role["role"],"actualOriginalRequestedOperand":role["operand"]}));
 }
 for name in variables.difference(&used){rows.push(json!({"variable":name,"label":role_label(&s.language,""),"actualOriginalRoleLabelUnresolved":true}));}
 let mut counts=BTreeMap::<String,usize>::new();for row in &rows{if let Some(label)=row["label"].as_str(){*counts.entry(label.into()).or_default()+=1;}}let mut occurrence=BTreeMap::<String,usize>::new();for row in &mut rows{let label=row["label"].as_str().unwrap_or("").to_owned();if counts.get(&label).copied().unwrap_or(0)>1{let index=occurrence.entry(label.clone()).or_default();*index+=1;row["label"]=json!(format!("{label} ({} {})",row["actualGrammaticalRoleLabel"].as_str().unwrap_or(""),*index));}}
 rows
}
fn display_group(row:&Value,roles:&[Value],language:&str)->Value{
 let cells=roles.iter().filter_map(|role|{let name=role["variable"].as_str()?;let value=row["bindings"].get(name)?;let label=original_binding_display(row,value);let native=!label.trim().is_empty();let label=if native{label}else{match language{"fr"=>"valeur source non exprimable avec certitude","de"=>"sprachlich nicht eindeutig ausdrückbarer Quellenwert","ja"=>"元の値を言語で確定できません",_=>"source value not independently expressible"}.into()};Some(json!({"actualOriginalRequestedRole":role,"actualGroundBinding":value,"actualNaturalValueLabel":label,"actualValueSurfaceQualified":native}))}).collect::<Vec<_>>();
 let text=if cells.len()==1{cells[0]["actualNaturalValueLabel"].as_str().unwrap_or("").to_owned()}else{cells.iter().map(|v|format!("{}: {}",v["actualOriginalRequestedRole"]["label"].as_str().unwrap_or(""),v["actualNaturalValueLabel"].as_str().unwrap_or(""))).collect::<Vec<_>>().join("; ")};
 json!({"actualOriginalBindingTuple":row["bindings"],"actualRoleValues":cells,"text":text,"actualTuplePreserved":true,"actualAllValuesNaturallyExpressed":cells.len()==roles.len()&&cells.iter().all(|v|v["actualValueSurfaceQualified"]==true),"actualExactSourceProofOrdinals":row["actualExactSourceProofOrdinals"]})
}
fn intro(language:&str,kind:&str)->&'static str{match(language,kind){
 ("fr","supported")=>"Les énoncés correspondants indiquent",("fr","conflict")=>"Les sources se contredisent pour",("fr","excluded")=>"Les sources excluent explicitement ces correspondances",("fr","conditional-opposition")=>"Correspondances possiblement contraires, non confirmées",("fr",_)=>"Réponses possibles, sans identité ou sens confirmé",
 ("de","supported")=>"Die passenden Aussagen ergeben",("de","conflict")=>"Die Quellen widersprechen sich bei",("de","excluded")=>"Die Quellen schließen diese Zuordnungen ausdrücklich aus",("de","conditional-opposition")=>"Mögliche entgegenstehende Zuordnungen, nicht bestätigt",("de",_)=>"Mögliche Antworten ohne bestätigte Identität oder Lesart",
 ("ja","supported")=>"一致する記述から分かる内容",("ja","conflict")=>"記述が矛盾する組み合わせ",("ja","excluded")=>"記述で明示的に否定された組み合わせ",("ja","conditional-opposition")=>"反対の可能性がある未確認の組み合わせ",("ja",_)=>"対象や意味が未確定の回答候補",
 (_,"supported")=>"The matching statements identify",(_,"conflict")=>"The sources disagree for",(_,"excluded")=>"The sources explicitly rule out",(_,"conditional-opposition")=>"Possible opposing matches, not yet confirmed",_=>"Possible answers, with identity or meaning still unresolved"
}}
fn category_rows(rows:&BTreeMap<String,Value>,keys:impl Iterator<Item=String>,roles:&[Value],language:&str)->Vec<Value>{keys.filter_map(|k|rows.get(&k)).map(|r|display_group(r,roles,language)).collect()}
fn section(language:&str,category:&str,rows:&[Value],single_role:bool)->String{
 let header=intro(language,category);if rows.len()==1||single_role{let body=rows.iter().filter_map(|r|r["text"].as_str()).collect::<Vec<_>>().join(if language=="ja"{"、"}else{", "});format!("{header}: {body}{}",if language=="ja"{"。"}else{"."})}else{format!("{header}:\n{}",rows.iter().filter_map(|r|r["text"].as_str()).map(|r|format!("• {r}")).collect::<Vec<_>>().join("\n"))}
}
pub(super) fn presentation(s:&Interaction,q:&Atom,support:&BTreeMap<String,Value>,contrary:&BTreeMap<String,Value>,uncertain:&[Value],conditional:&[Value])->Value{
 let variables=q.arguments.iter().flat_map(semantic::variables).collect::<BTreeSet<_>>();if variables.is_empty(){return Value::Null;}let roles=requested_roles(s,q,&variables);let mut categories=Vec::new();let yes=category_rows(support,support.keys().filter(|k|!contrary.contains_key(*k)).cloned(),&roles,&s.language);let conflict=category_rows(support,support.keys().filter(|k|contrary.contains_key(*k)).cloned(),&roles,&s.language);let no=category_rows(contrary,contrary.keys().filter(|k|!support.contains_key(*k)).cloned(),&roles,&s.language);
 for (kind,rows) in [("supported",yes),("conflict",conflict),("excluded",no)]{if !rows.is_empty(){categories.push(json!({"kind":kind,"rows":rows,"text":section(&s.language,kind,&rows,roles.len()==1)}));}}
 let mut possible=BTreeMap::<bool,BTreeMap<String,Value>>::new();for (source,key) in uncertain.iter().map(|r|(r,"actualUnresolvedSourceRole")).chain(conditional.iter().map(|r|(r,"actualConditionalSourceConceptInterpretation"))){let b=&source[key]["actualNativeGroundBindings"];if variables.iter().any(|n|b.get(n).is_none())||support.contains_key(&b.to_string())||contrary.contains_key(&b.to_string()){continue;}let Some(polarity)=source["actualSourceMatch"]["actualExplicitSourcePolarityMatchesOriginalQuery"].as_bool()else{continue;};let row=json!({"bindings":b,"actualScopedSourceEvidence":[source["actualSourceMatch"]]});possible.entry(polarity).or_default().entry(b.to_string()).or_insert_with(||{let mut result=display_group(&row,&roles,&s.language);result["actualConditionalSourcePolarityMatchesOriginalQuery"]=json!(polarity);result["actualUnresolvedIdentityOrConceptReading"]=json!(true);result});}
 for (polarity,rows) in possible.into_iter().rev(){let kind=if polarity{"conditional-support"}else{"conditional-opposition"};let rows=rows.into_values().collect::<Vec<_>>();categories.push(json!({"kind":kind,"rows":rows,"text":section(&s.language,kind,&rows,roles.len()==1)}));}
 let text=categories.iter().filter_map(|r|r["text"].as_str()).collect::<Vec<_>>().join("\n");let mut context=vec![];let predicate=q.arguments.first().and_then(|r|r["lemma"].as_str()).unwrap_or("");if !predicate.is_empty(){context.push(predicate.to_owned());}for role in q.arguments.get(1).into_iter().flat_map(|r|r["roles"].as_array().into_iter().flatten()){if semantic::variables(&role["operand"]["term"]).is_empty(){if let Some(display)=role["operand"]["display"].as_str().filter(|v|!v.is_empty()){context.push(display.to_owned());}}}
 json!({"schema":"asterion.control.native-scoped-answer-presentation/1","text":text,"actualRequestedRelationLabel":context.join(" · "),"actualOriginalRequestedRoles":roles,"actualAnswerCategories":categories,"actualBindingTupleAssociationPreserved":true,"actualOriginalQuery":q,"actualNoCrossTupleBindingJoin":true,"actualNoUnsupportedMeaningAsserted":true})
}
