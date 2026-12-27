//! Cross-turn hypothetical comparison over the same exactly re-admitted
//! sources. The prior answer is a hypothetical proof, never a current fact.
//! Compare independently recomputed source rules rather than translating a
//! withdrawn premise into its opposite or assuming missing support is false.
use super::*;
const FIELD:&str="sourceDocumentCounterfactualContinuity";
fn pin(v:&Value)->String{asterion_store::persistence::hash(v.to_string().as_bytes())}
fn exact_sources(s:&Interaction)->Result<Value,String>{
 let docs=s.evidence.explanatory_prose_documents()?;
 let rows=docs.as_array().into_iter().flatten().map(|d|json!({"actualOriginalSourceRoot":d["sourceId"],"actualOriginalSourceSha256":d["sourceSha256"],"actualOriginalSourceScopeDigest":d["sourceScopeDigest"]})).collect::<Vec<_>>();
 Ok(json!(rows))
}
fn current_relation(row:&Value)->Option<(String,Value)>{
 let receipt=&row["originalSourceReceipt"];let consequence=&row["originalSourceConsequence"];
 let raw=consequence["exactOriginalContent"].as_str().filter(|v|!v.is_empty())?;
 if receipt["actualOriginalSourceRoot"].as_str().is_none()||receipt["exactOriginalClauseSha256"].as_str().is_none(){return None;}
 let key=pin(&json!([receipt,consequence["exactContentTokenRoleKey"],row["actualSourceConsequenceLanguage"]]));
 let supported=(row["sourceConditionSatisfiedUnderSourceQualifiedSemanticHypotheticalReading"]==true||row["sourceConditionSatisfiedUnderExactHypotheticalReading"]==true)&&row["actualHypotheticalConsequenceConflictedOrDependsOnConflict"]!=true;
 let state=if row["actualHypotheticalConsequenceConflictedOrDependsOnConflict"]==true{"contrary-source-evidence"}else if supported{"source-conditionally-supported"}else if row["actualConsequenceConditionalOnSeparateQuestionAlternative"]==true{"alternative-dependent"}else{"unestablished-source-prerequisite"};
 Some((key,json!({"state":state,"originalSourceReceipt":receipt,"originalSourceConsequence":raw,"actualOriginalSemanticConsequenceRoleKey":consequence["exactContentTokenRoleKey"],"actualHypotheticalProofId":row["actualSourceHypotheticalProofId"],"actualSupportedSeparateQuestionAlternativeIndexes":row["actualSupportedSeparateHypotheticalWorldIndexes"]})))
}
fn lang_text(lang:&str,state:&str,raw:&str)->String{match (lang,state){
 ("fr","retained")=>format!("Dans les deux hypothèses, la source soutient conditionnellement : {raw}"),
 ("fr","new")=>format!("Dans la nouvelle hypothèse, la source soutient maintenant conditionnellement : {raw}"),
 ("fr","not-reestablished")=>format!("L’ancienne hypothèse permettait cette conséquence : {raw}. Elle n’est pas établie sous les nouvelles prémisses, ce qui ne prouve pas son contraire."),
 ("de","retained")=>format!("Unter beiden Annahmen stützt die Quelle bedingt: {raw}"),
 ("de","new")=>format!("Unter der neuen Annahme stützt die Quelle nun bedingt: {raw}"),
 ("de","not-reestablished")=>format!("Unter der früheren Annahme war dies gestützt: {raw}. Unter den neuen Voraussetzungen ist es nicht belegt; das Gegenteil ist damit nicht bewiesen."),
 ("ja","retained")=>format!("両方の仮定で資料が条件付きで支持するのは：{raw}"),
 ("ja","new")=>format!("新しい仮定で資料が条件付きで支持するのは：{raw}"),
 ("ja","not-reestablished")=>format!("以前の仮定で支持された帰結：{raw}。新しい前提で成立するとは確認できず、反対が証明されたわけでもありません。"),
 (_,"retained")=>format!("Both hypothetical readings conditionally support: {raw}"),
 (_,"new")=>format!("Under the new premise, the source now conditionally supports: {raw}"),
 (_,"not-reestablished")=>format!("The earlier premise conditionally supported: {raw}. That has not been re-established with the new premise; this does not establish its opposite."),
 _=>String::new()
}}
pub(super) fn retain_compare(s:&mut Interaction,assessment:&Value,grant:&Value,c:&AtomicBool)->Result<(Value,Vec<String>),String>{
 let plan=&assessment["actualQuestionConditionalPlan"];if !plan.is_object(){return Ok((Value::Null,vec![]));}
 let sources=exact_sources(s)?;if sources.as_array().is_none_or(Vec::is_empty){return Ok((Value::Null,vec![]));}
 let budget=grant["memoryBytes"].as_u64().unwrap_or(64<<20)/256;
 let mut rows=BTreeMap::new();let mut size=0u64;let mut incomplete=assessment["actualSourceHypotheticalSearchIncomplete"]==true||assessment["actualSeparateQuestionWorldEnumerationIncomplete"]==true;
 for row in assessment["actualSourceConditionalMatches"].as_array().into_iter().flatten(){
  if c.load(Ordering::Acquire){return Err("E_CANCELLED: original counterfactual continuity".into());}
  let Some((id,rel))=current_relation(row)else{continue;};let extent=crate::cognition::workspace::serialized_extent(&rel)?;
  if size.saturating_add(extent)>budget{incomplete=true;continue;}size+=extent;rows.insert(id,rel);
 }
 let prior=s.discourse[FIELD].clone();
 let previous_root=prior["originalOwnerSource"].as_str().unwrap_or("");
 let immediate=s.discourse["sourceConversationIntentGraph"].as_array().and_then(|v|v.first()).is_some_and(|v|v["originalSource"]==previous_root);
 let current_goal=&plan["originalGuardedConsequence"]["exactContentTokenRoleKey"];let prior_goal=&prior["actualQuestionPlan"]["originalGuardedConsequence"]["exactContentTokenRoleKey"];
 let same_goal=!current_goal.is_null()&&current_goal==prior_goal&&plan["originalSourceLanguage"]==prior["actualQuestionPlan"]["originalSourceLanguage"];
 let old=prior["actualSourceConsequenceRelations"].as_object();
 let shared_rule=old.is_some_and(|o|rows.keys().any(|k|o.contains_key(k)));
 let prior_payload=json!({"sources":prior["actualOriginalSourcePins"],"originalOwnerSource":prior["originalOwnerSource"],"questionPlan":prior["actualQuestionPlan"],"relations":prior["actualSourceConsequenceRelations"]});let exact_old=prior["schema"]=="asterion.control.document-counterfactual-context/1"&&prior["stateDigest"]==pin(&prior_payload)&&prior["actualOriginalSourcePins"]==sources;
 let compatible=immediate&&exact_old&&(same_goal||shared_rule)&&plan["originalGuardClauses"]!=prior["actualQuestionPlan"]["originalGuardClauses"];
 let mut delta=vec![];let mut statements=vec![];
 if compatible{if let Some(old)=old{
  let ids=old.keys().chain(rows.keys()).cloned().collect::<BTreeSet<_>>();
  for key in ids{
   let before=old.get(&key);let after=rows.get(&key);
   let was=before.is_some_and(|v|v["state"]=="source-conditionally-supported");
   let now=after.is_some_and(|v|v["state"]=="source-conditionally-supported");
   let state=match(was,now){(true,true)=>"retained",(false,true)=>"new",(true,false)=>"not-reestablished",_=>continue};
   let r=json!({"actualExactSourceRuleIdentity":key,"priorConditionalReading":before,"currentIndependentConditionalReading":after,"change":state,"currentSearchIncomplete":incomplete,"priorSearchIncomplete":prior["actualSearchIncomplete"],"notReestablishedIsNotNegation":true,"worldFactAsserted":false});
   let extent=crate::cognition::workspace::serialized_extent(&r)?;if size.saturating_add(extent)>budget{break;}size+=extent;
   if let Some(raw)=after.or(before).and_then(|v|v["originalSourceConsequence"].as_str()){statements.push(lang_text(&s.language,state,raw));}
   delta.push(r);
  }
 }}
 let payload=json!({"sources":sources,"originalOwnerSource":s.source,"questionPlan":plan,"relations":rows});
 s.discourse[FIELD]=json!({"schema":"asterion.control.document-counterfactual-context/1","originalOwnerSource":s.source,"actualQuestionPlan":plan,"actualSourceConsequenceRelations":rows,"actualOriginalSourcePins":sources,"stateDigest":pin(&payload),"actualSearchIncomplete":incomplete,"worldFactsAsserted":false,"sourcePermissionNotInferredFromHistory":true});
 Ok((json!({"schema":"asterion.control.document-counterfactual-comparison/1","actualIndependentlyRecomputedSourceAlternativesCompared":compatible,"actualPriorOwnerSource":if compatible{json!(previous_root)}else{Value::Null},"actualSameGoalRoleOrSharedRule":same_goal||shared_rule,"actualSeparateHypotheticalConsequenceChanges":delta,"currentResourceBoundedSearchComplete":!incomplete,"currentSourceCoverageComplete":false,"worldFactsAsserted":false,"externalEffectsAuthorized":false}),statements))
}

pub(super) fn roots(s:&Interaction)->BTreeSet<String>{let prior=&s.discourse[FIELD];let mut out=prior["actualOriginalSourcePins"].as_array().into_iter().flatten().filter_map(|r|r["actualOriginalSourceRoot"].as_str()).map(str::to_owned).collect::<BTreeSet<_>>();if let Some(root)=prior["originalOwnerSource"].as_str(){out.insert(root.to_owned());}out}
pub(super) fn surviving(s:&Interaction,removed:&BTreeSet<String>)->Value{if roots(s).is_disjoint(removed){s.discourse[FIELD].clone()}else{Value::Null}}
