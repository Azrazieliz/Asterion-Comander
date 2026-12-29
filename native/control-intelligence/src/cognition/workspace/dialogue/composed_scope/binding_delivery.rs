//! Exact answer-role groups in a conditional semantic formula. A single
//! truth status cannot describe an open question, or distinguish two
//! assumptions with different answers. Replay the join projection and
//! deliver each original question/assumption scope without merging roles.
use super::*;

fn binding_values(atoms:&[Atom],answer:&Value)->Result<(Vec<Value>,Vec<Value>,bool),String>{
 let wanted=atoms.iter().flat_map(|a|a.arguments.iter().flat_map(semantic::variables)).collect::<BTreeSet<_>>();
 let mut values=BTreeMap::new();let mut conflicts=BTreeMap::new();
 let valid_binding=|v:&Value| v.as_object().is_some_and(|b|b.len()==wanted.len()&&wanted.iter().all(|n|b.get(n).is_some_and(|v|semantic::variables(v).is_empty())));
 let mut replayed=!wanted.is_empty();
 for row in answer["solutions"].as_array().into_iter().flatten(){
  if !valid_binding(&row["bindings"]){replayed=false;continue;}
  let binds=decode::<Bindings>(&row["bindings"],"source conditional variable projection")?;
  let Some(witnesses)=row["evidence"].as_array()else{replayed=false;continue;};
  if witnesses.len()!=atoms.len(){replayed=false;continue;}
  let mut exact=true;
  for(q,w)in atoms.iter().zip(witnesses){let derived=semantic::substitute_atom(q,&binds)?;
   if derived.validate(true).is_err()||w["atom"]!=json!(derived)||w["supportsRequestedPolarity"]!=true||w["belief"].as_str().is_none_or(str::is_empty)||w["sources"].as_array().is_none_or(Vec::is_empty){exact=false;break;}}
  if !exact{replayed=false;continue;}values.entry(row["bindings"].to_string()).or_insert_with(||row["bindings"].clone());
 }
 for row in answer["conflicts"].as_array().into_iter().flatten(){if !valid_binding(&row["bindings"]){replayed=false;continue;}conflicts.entry(row["bindings"].to_string()).or_insert_with(||row["bindings"].clone());}
 // One conflicting tuple is never counted or delivered as unambiguous.
 for key in conflicts.keys(){values.remove(key);}
 Ok((values.into_values().collect(),conflicts.into_values().collect(),replayed))
}
fn collect(expression:&Expr,proof:&Value,assumptions:&[Atom],reading:usize,path:&mut Vec<usize>,out:&mut Vec<Value>)->Result<(),String>{
 match expression{
  Expr::BindingQuery{atoms,act,excluded,source_surface,evidence}=>{
   let expected=json!({"act":act,"atoms":atoms,"excludedBinding":excluded});let answer=&proof["actualNativeJoinedAnswer"];let receipt=&answer["actualReadOnlyLocalSourceQueryProof"];
   let mut expected_world=expected.clone();expected_world["schema"]=json!("asterion.control.contextual-native-original-query/1");
   let qualified=proof["kind"]=="binding-query"&&proof["actualOriginalAnswerQuery"]==expected&&proof["actualOriginalAssumptions"]==json!(assumptions)&&!assumptions.is_empty()&&answer["closureComplete"]==true&&answer["hypotheticalOnly"]==true&&answer["sourceTruthIndependentlyEstablished"]==false&&receipt["actualOriginalNativeQueryScope"]==expected_world&&receipt["actualOriginalAssumptions"]==json!(assumptions)&&receipt["actualAllQualifiedProofJoinsReevaluated"]==true&&receipt["worldFactsAsserted"]==false;
   let (values,conflicts,replayed)=binding_values(atoms,answer)?;
   let count=answer["aggregate"]["count"].as_u64();let count_verified=if act=="count-query"{count.is_some_and(|n|n==values.len()as u64&&conflicts.is_empty())}else{count.is_none()};
   let complete=qualified&&replayed&&(act!="count-query"||count_verified||answer["status"]!="supported");
   out.push(json!({"originalReadingOrdinal":reading,"originalScopePath":path,"actualOriginalQuerySourceSurface":source_surface,"actualOriginalQueryClauseRoot":evidence["actualProjectedSourceClauseRoot"],"actualOriginalQuery":expected,"actualOriginalAssumptions":assumptions,"actualDistinctSupportedBindingTuples":values,"actualDistinctConflictingBindingTuples":conflicts,"actualVerifiedCount":if complete&&count_verified{count}else{None},"actualNativeStatus":if complete{answer["status"].clone()}else{json!("unknown")},"actualExactWitnessProjectionReplayed":complete,"actualRequestedTupleScopeEstablished":complete,"actualOpenWorldKnownMatchesOnly":true,"hypotheticalOnly":true,"worldFactsAsserted":false}));
  },
  Expr::Given{then,..}=>{
   let branches=proof["branches"].as_array().map(Vec::as_slice).unwrap_or(&[]);
   if branches.is_empty()&&binding_query_count(then)>0{out.push(json!({"originalReadingOrdinal":reading,"originalScopePath":path,"actualRequestedTupleScopeEstablished":false,"actualOriginalAssumptionScopeUnresolved":true,"actualOriginalConditionalScope":expression}));}
   for(i,b)in branches.iter().enumerate(){path.push(i);if let Ok(next)=decode::<Vec<Atom>>(&b["assumptions"],"actual original conditional binding assumptions"){collect(then,&b["actualTargetProof"],&next,reading,path,out)?;}else if binding_query_count(then)>0{out.push(json!({"originalReadingOrdinal":reading,"originalScopePath":path,"actualRequestedTupleScopeEstablished":false,"actualOriginalAssumptionScopeUnresolved":true,"actualOriginalConditionalScope":expression}));}path.pop();}
  },
  Expr::All{children,..}=>{let rows=proof["children"].as_array().map(Vec::as_slice).unwrap_or(&[]);for(i,child)in children.iter().enumerate(){if binding_query_count(child)==0{continue;}path.push(i);collect(child,rows.get(i).unwrap_or(&Value::Null),assumptions,reading,path,out)?;path.pop();}},
  _=>{},
 }Ok(())
}
fn exact_term(v:&Value)->String{v.as_str().map(str::to_owned).unwrap_or_else(||v.to_string())}
fn tuples(v:&Value)->String{v.as_array().into_iter().flatten().map(|b|{let Some(roles)=b.as_object()else{return b.to_string();};if roles.len()==1{return roles.values().next().map(exact_term).unwrap_or_default();}format!("({})",roles.iter().map(|(slot,v)|format!("{slot}: {}",exact_term(v))).collect::<Vec<_>>().join(", "))}).collect::<Vec<_>>().join("; ")}
fn assumption(atom:&Atom)->String{format!("{}{}({})",if atom.negative{"¬"}else{""},atom.predicate,atom.arguments.iter().map(exact_term).collect::<Vec<_>>().join(", "))}
/// Preparation cost is explicit; a completed proof is retained while an
/// insufficient surface grant is renewed, never silently truncated.
pub(super) fn work_required(rows:&[Value])->Result<u64,String>{Ok((crate::cognition::workspace::serialized_extent(&rows)?/64).max(1))}
pub(super) fn compose(s:&Interaction,expressions:&[Expr],proof_rows:&[Value])->Result<(String,Value,bool),String>{
 let mut scopes=vec![];for(i,(expr,row))in expressions.iter().zip(proof_rows).enumerate(){collect(expr,&row["actualIndependentScopeProof"],&[],i,&mut vec![],&mut scopes)?;}
 let complete=!scopes.is_empty()&&scopes.iter().all(|v|v["actualRequestedTupleScopeEstablished"]==true);
 let signatures=scopes.iter().map(|r|json!([r["actualOriginalQuery"],r["actualDistinctSupportedBindingTuples"],r["actualDistinctConflictingBindingTuples"],r["actualNativeStatus"],r["actualVerifiedCount"]]).to_string()).collect::<BTreeSet<_>>();
 let invariant=complete&&signatures.len()==1;
 let established_values=complete&&scopes.iter().all(|r|r["actualNativeStatus"]=="supported"&&r["actualDistinctSupportedBindingTuples"].as_array().is_some_and(|v|!v.is_empty())&&r["actualDistinctConflictingBindingTuples"].as_array().is_some_and(Vec::is_empty)&&(r["actualOriginalQuery"]["act"]!="count-query"||r["actualVerifiedCount"].is_u64()));
 let(lang,head,under,unresolved,results,conflict,none,count_label,ending)=match s.language.as_str(){
  "fr"=>("fr","Voici les réponses par contexte hypothétique.","Sous l’hypothèse","Le contexte ou le résultat exact reste à établir.","Résultats étayés","Valeurs contradictoires","Aucune correspondance n’est établie.","Nombre de correspondances vérifiées","Ces résultats dépendent des hypothèses indiquées; ils ne constituent pas des observations."),
  "de"=>("de","Hier sind die Antworten für die jeweiligen hypothetischen Kontexte.","Unter der Annahme","Der genaue Kontext oder das Ergebnis ist noch ungeklärt.","Belegte Ergebnisse","Widersprüchliche Werte","Keine Übereinstimmung ist belegt.","Anzahl belegter Übereinstimmungen","Diese Ergebnisse gelten unter den genannten Annahmen; sie sind keine Beobachtungen."),
  "ja"=>("ja","仮定ごとの回答です。","仮定","正確な文脈または結果はまだ確定していません。","裏付けられた結果","矛盾する値","一致はまだ確認されていません。","確認済みの一致数","これらは仮定に基づく結果であり、観測事実ではありません。"),
  _=>("en","Here are the answers in each hypothetical context.","Under the assumption","The exact context or result is not established yet.","Supported results","Conflicting values","No matching answer is established.","Verified matching values","These results depend on the stated assumptions; they are not observations.")};
 let mut text=head.to_owned();let mut displayed=vec![];
 for row in &scopes{let a=decode::<Vec<Atom>>(&row["actualOriginalAssumptions"],"present exact conditional assumptions").unwrap_or_default();let raw=a.iter().map(assumption).collect::<Vec<_>>().join("; ");let q=row["actualOriginalQuerySourceSurface"].as_str().unwrap_or("");
  let mut body=if raw.is_empty(){format!("\n{unresolved}")}else{format!("\n{under} {raw}: “{}”.",q.trim_end_matches(['?','？','.']))};
  if row["actualRequestedTupleScopeEstablished"]==true{let values=tuples(&row["actualDistinctSupportedBindingTuples"]);let conflicting=tuples(&row["actualDistinctConflictingBindingTuples"]);if !values.is_empty(){body.push_str(&format!(" {results}: {values}."));}else if conflicting.is_empty(){body.push(' ');body.push_str(none);}if !conflicting.is_empty(){body.push_str(&format!(" {conflict}: {conflicting}."));}if let Some(n)=row["actualVerifiedCount"].as_u64(){body.push_str(&format!(" {count_label}: {n}."));}}
  else if !raw.is_empty(){body.push(' ');body.push_str(unresolved);}text.push_str(&body);displayed.push(json!({"actualOriginalScopePath":row["originalScopePath"],"actualOriginalReadingOrdinal":row["originalReadingOrdinal"],"actualOriginalQueryClauseRoot":row["actualOriginalQueryClauseRoot"],"actualDeliveredText":body,"actualDeliveredTextSha256":asterion_store::persistence::hash(body.as_bytes()),"actualCanonicalBindingTuples":row["actualDistinctSupportedBindingTuples"],"actualConflictingBindingTuples":row["actualDistinctConflictingBindingTuples"]}));
 }
 text.push('\n');text.push_str(ending);Ok((text,json!({"actualOriginalConditionalBindingScopes":scopes,"actualIndependentConditionalScopeSurfaces":displayed,"actualAllOriginalAnswerScopesDelivered":true,"actualAllOriginalBindingWitnessProjectionsReplayed":complete,"actualBindingOutcomeInvariantAcrossContexts":invariant,"actualEveryOriginalConditionalAnswerValueEstablished":established_values,"actualSurfaceLanguage":lang,"actualAssumptionCanonicalStructuralFallback":true,"actualNoCrossScopeBindingMerge":true,"hypotheticalOnly":true,"worldFactsAsserted":false,"externalEffectsAuthorized":false}),complete))
}

fn contract(expr:&Expr)->Option<&Value>{match expr{Expr::BindingQuery{evidence,..}=>Some(&evidence["actualOriginalSourceObligationContract"]),Expr::Given{then,..}=>contract(then),Expr::All{children,..}=>children.iter().find_map(contract),_=>None}}
fn admitted_leaf(s:&Interaction,atoms:&[Atom],evidence:&Value,contract:&Value,covered:&mut BTreeSet<u64>)->bool{
 if evidence["meaning"]["atoms"]!=json!(atoms)||!referent_context::correction_references_live(s,&evidence["meaning"])||!(evidence["completeSourceCoverage"]==true||evidence["sourceEvidence"]["completeSourceCoverage"]==true||evidence["meaning"]["actualSourceScopedPredication"]["actualCompleteOriginalSourceTokenCoverage"]==true&&evidence["meaning"]["actualSourceScopedPredication"]["actualLexicalMeaningKnown"]==true&&atoms.len()==1&&evidence["meaning"]["actualSourceScopedPredication"]["actualOriginalCanonicalScopedAtom"]==json!(atoms[0])){return false;}
 let Some(tokens)=evidence["actualProjectedSourceTokenWitnesses"].as_array().filter(|v|!v.is_empty())else{return false;};let Some(ledger)=contract["sourceTokens"].as_array()else{return false;};
 for row in tokens{let Some(id)=row["tokenId"].as_u64()else{return false;};let Some(a)=ledger.iter().find(|t|t["tokenId"]==id&&t["originalSpan"]==row["originalSpan"]&&t["originalText"]==row["originalText"])else{return false;};let Some((lo,hi))=a["originalSpan"][0].as_u64().zip(a["originalSpan"][1].as_u64())else{return false;};if s.text.get(lo as usize..hi as usize)!=a["originalText"].as_str(){return false;}covered.insert(id);}
 evidence["actualProjectedSourceClauseRoot"].as_u64().is_some_and(|id|tokens.iter().any(|t|t["tokenId"]==id))
}
fn operator_live(s:&Interaction,op:&Value,contract:&Value,covered:&mut BTreeSet<u64>,expected:&str)->bool{
 let scope=&contract["originalStructuralScopeGraph"];let Some(parent)=op["parentClauseTokenId"].as_u64()else{return false;};let Some(child)=op["childClauseTokenId"].as_u64()else{return false;};
 let Some(edge)=scope["scopeEdges"].as_array().into_iter().flatten().find(|e|e["parentClauseTokenId"]==parent&&e["childClauseTokenId"]==child&&e["actualPredictedAttachment"]==op["actualPredictedAttachment"]&&e["originalOperatorMarkers"]==op["originalOperatorMarkers"])else{return false;};
 let Some(tokens)=op["actualCompleteOperatorTokenScope"]["actualOriginalOperatorTokens"].as_array().filter(|v|!v.is_empty())else{return false;};let Some(ledger)=contract["sourceTokens"].as_array()else{return false;};
 let Some(m)=edge["originalOperatorMarkers"].as_array().and_then(|v|if v.len()==1{v.first()}else{None})else{return false;};let candidate=m["candidateOperatorMeanings"].as_array().and_then(|v|if v.len()==1{v.first().and_then(Value::as_str)}else{None});let source_kind=if edge["actualPredictedAttachment"]=="advcl"{match candidate{Some("conditional-trigger")=>Some("given"),Some("exception-condition")=>Some("unless"),_=>None}}else if edge["actualPredictedAttachment"]=="conj"{let marker=m["originalMarker"]["tokenId"].as_u64();tokens.iter().find(|t|id(t)==marker).and_then(|t|original_operator(&s.language,t))}else{None};
 if source_kind!=Some(expected){return false;}
 for token in tokens{let Some(i)=id(token)else{return false;};let Some(row)=ledger.iter().find(|r|r["tokenId"]==i&&r["originalSpan"]==token["byteSpan"]&&r["originalText"]==token["surface"])else{return false;};let Some((lo,hi))=row["originalSpan"][0].as_u64().zip(row["originalSpan"][1].as_u64())else{return false;};if s.text.get(lo as usize..hi as usize)!=row["originalText"].as_str(){return false;}covered.insert(i);}true
}
fn source_scope(s:&Interaction,expr:&Expr,c:&Value,covered:&mut BTreeSet<u64>)->bool{match expr{
 Expr::Ground{atoms,evidence}=>admitted_leaf(s,atoms,evidence,c,covered),
 Expr::BindingQuery{atoms,act,excluded,evidence,source_surface}=>{let mut spans=evidence["actualProjectedSourceTokenWitnesses"].as_array().cloned().unwrap_or_default();spans.sort_by_key(|r|r["originalSpan"][0].as_u64());let replay=spans.iter().filter_map(|r|r["originalText"].as_str()).collect::<Vec<_>>().join(" ");evidence["actualOriginalSourceObligationContract"]==*c&&evidence["meaning"]["act"]==*act&&evidence["meaning"]["excludedBinding"]==*excluded&&replay==*source_surface&&admitted_leaf(s,atoms,evidence,c,covered)},
 Expr::Given{guard,then,source_operator}=>{let expected=if matches!(guard.as_ref(),Expr::Not{source_operator:op,..} if op==source_operator){"unless"}else{"given"};operator_live(s,source_operator,c,covered,expected)&&source_scope(s,guard,c,covered)&&source_scope(s,then,c,covered)},
 Expr::All{children,source_operator}|Expr::Any{children,source_operator}=>operator_live(s,source_operator,c,covered,if matches!(expr,Expr::All{..}){"all"}else{"any"})&&children.iter().all(|e|source_scope(s,e,c,covered)),
 Expr::Not{child,source_operator}=>operator_live(s,source_operator,c,covered,"unless")&&source_scope(s,child,c,covered),
 _=>false}}
fn replay_query_scopes(s:&Interaction,expr:&Expr,proof:&Value,assumptions:&[Atom],grant:&Value,work:&mut u64,c:&AtomicBool)->Result<bool,String>{
 if *work==0||c.load(Ordering::Acquire){return Ok(false);}*work-=1;match expr{
  Expr::BindingQuery{atoms,act,excluded,..}=>{let q=json!({"schema":"asterion.control.contextual-native-original-query/1","act":act,"atoms":atoms,"excludedBinding":excluded});let answer=&proof["actualNativeJoinedAnswer"];if proof["kind"]!="binding-query"||proof["actualOriginalAssumptions"]!=json!(assumptions)||answer["actualReadOnlyLocalSourceQueryProof"]["actualOriginalNativeQueryScope"]!=q||answer["closureComplete"]!=true{return Ok(false);}let mut local=grant.clone();local["work"]=json!(*work);let cost=crate::cognition::workspace::serialized_extent(answer)?/64+1;let valid=binding_proof::validate(s,&q,assumptions,answer,&local,c)?;*work=work.saturating_sub(cost);Ok(valid)},
  Expr::Given{guard,then,..}=>{let Some(normalized)=guard_branches(guard,false,work,grant["memoryBytes"].as_u64().unwrap_or(64<<20)/4)?else{return Ok(false);};let Some(actual)=proof["branches"].as_array()else{return Ok(false);};if normalized.len()!=actual.len(){return Ok(false);}for(mut branch,row)in normalized.into_iter().zip(actual){branch.extend_from_slice(assumptions);branch.sort_by_key(Atom::key);branch.dedup();if exact_assumption_conflict(&branch)||row["assumptions"]!=json!(branch)||!replay_query_scopes(s,then,&row["actualTargetProof"],&branch,grant,work,c)?{return Ok(false);}}Ok(true)},
  Expr::All{children,..}=>{let Some(rows)=proof["children"].as_array()else{return Ok(false);};if rows.len()!=children.len(){return Ok(false);}for(child,row)in children.iter().zip(rows){if binding_query_count(child)==0||!replay_query_scopes(s,child,row,assumptions,grant,work,c)?{return Ok(false);}}Ok(true)},
  _=>Ok(false)
 }
}
fn source_clause_roles(expr:&Expr,guard:bool,roles:&mut BTreeMap<u64,BTreeSet<&'static str>>){match expr{
 Expr::BindingQuery{evidence,..}=>{if let Some(root)=evidence["actualProjectedSourceClauseRoot"].as_u64(){roles.entry(root).or_default().insert("requested-conditional-answer");}},
 Expr::Ground{evidence,..}=>if guard{if let Some(root)=evidence["actualProjectedSourceClauseRoot"].as_u64(){roles.entry(root).or_default().insert("hypothetical-condition-context");}},
 Expr::Given{guard:condition,then,..}=>{source_clause_roles(condition,true,roles);source_clause_roles(then,guard,roles);},
 Expr::All{children,..}|Expr::Any{children,..}|Expr::Unresolved{children,..}=>for child in children{source_clause_roles(child,guard,roles);},
 Expr::Not{child,..}=>source_clause_roles(child,guard,roles),
 _=>{}
}}
fn established_query_scope(row:&Value)->bool{row["actualRequestedTupleScopeEstablished"]==true&&row["actualNativeStatus"]=="supported"&&row["actualDistinctSupportedBindingTuples"].as_array().is_some_and(|v|!v.is_empty())&&row["actualDistinctConflictingBindingTuples"].as_array().is_some_and(Vec::is_empty)&&(row["actualOriginalQuery"]["act"]!="count-query"||row["actualVerifiedCount"].is_u64())}
fn scope_coverage(s:&Interaction,expressions:&[Expr],proof_rows:&[Value],delivery:&Value,text:&str)->Result<Vec<Value>,String>{
 let scopes=delivery["actualOriginalConditionalBindingScopes"].as_array().map(Vec::as_slice).unwrap_or(&[]);let surfaces=delivery["actualIndependentConditionalScopeSurfaces"].as_array().map(Vec::as_slice).unwrap_or(&[]);
 let mut alternatives=BTreeMap::<(String,String),Vec<Value>>::new();
 for (i,(expr,proof))in expressions.iter().zip(proof_rows).enumerate(){let Some(contract)=contract(expr)else{return Ok(vec![]);};let mut covered=BTreeSet::new();if !source_scope(s,expr,contract,&mut covered){return Ok(vec![]);}let mut roles=BTreeMap::new();source_clause_roles(expr,false,&mut roles);
  let all_this_reading=scopes.iter().filter(|r|r["originalReadingOrdinal"]==i).collect::<Vec<_>>();let reading_established=!all_this_reading.is_empty()&&all_this_reading.iter().all(|r|established_query_scope(r));
  for (root,kinds)in roles{let Some(role)=kinds.iter().next().copied().filter(|_|kinds.len()==1)else{continue;};
   let selected=all_this_reading.iter().copied().filter(|r|r["actualOriginalQueryClauseRoot"]==root).collect::<Vec<_>>();
   let established=if role=="requested-conditional-answer"{!selected.is_empty()&&selected.iter().all(|r|established_query_scope(r))}else{reading_established};if !established{continue;}
   let pin=digest("control.exact-conditional-binding-proven-clause",&json!([root,role,selected,proof]))?;
   if let Some(mut item)=super::super::original_scope_coverage::coverage(s,contract,root,&covered,role,&pin)?{item["actualOriginalReadingOrdinal"]=json!(i);let Some(identity)=item["obligationId"].as_str()else{continue;};alternatives.entry((identity.to_owned(),role.to_owned())).or_default().push(item);}
  }
 }
 let mut result=vec![];for((_,role),mut rows)in alternatives{let represented=rows.iter().filter_map(|r|r["actualOriginalReadingOrdinal"].as_u64()).collect::<BTreeSet<_>>();if represented.len()!=expressions.len(){continue;}let mut item=rows.remove(0);let Some(root)=item["clauseId"].as_u64()else{continue;};item["actualAlternativeSourceScopeProofs"]=json!(std::iter::once(item.clone()).chain(rows).collect::<Vec<_>>());item["actualEveryOriginalCompetingScopeReadingCovered"]=json!(true);
  if role=="requested-conditional-answer"{
   let delivered=surfaces.iter().filter(|r|r["actualOriginalQueryClauseRoot"]==root).filter_map(|r|{let value=r["actualDeliveredText"].as_str()?;if value.trim().is_empty()||r["actualDeliveredTextSha256"]!=asterion_store::persistence::hash(value.as_bytes())||!text.contains(value){return None;}Some(value)}).collect::<Vec<_>>();
   let combined=delivered.join("");let expected=scopes.iter().filter(|r|r["actualOriginalQueryClauseRoot"]==root).count();if delivered.len()==expected&&!combined.is_empty(){
    // The full table may interleave other interrogatives. Only claim a
    // contiguous isolated response surface when these exact scope lines
    // occur together. Otherwise retain each independently bound line.
    item["actualScopeDeliverySurfaces"]=json!(delivered.iter().map(|t|json!({"actualScopeDeliveryText":t,"actualScopeDeliverySha256":asterion_store::persistence::hash(t.as_bytes())})).collect::<Vec<_>>());
    if text.contains(&combined){item["actualScopeDeliveryText"]=json!(combined);item["actualScopeDeliverySha256"]=json!(asterion_store::persistence::hash(combined.as_bytes()));}
   }
  }result.push(item);
 }Ok(result)
}
pub(super) fn validate_result(s:&Interaction,grant:&Value,c:&AtomicBool)->Result<Option<Value>,String>{
 if s.meaning["act"]!="source-composed-scope-query"||s.meaning["actualConditionalBindingProjection"]!=true||s.meaning["originalUtteranceSource"]!=s.source||s.meaning["actualSourceSemanticScopeComplete"]!=true||s.answers["actualCompleteSourceConditionalBindingTable"]!=true||s.answers["closureComplete"]!=true||s.answers["worldFactsAsserted"]!=false||s.answers["externalEffectsAuthorized"]!=false{return Ok(None);}
 let expressions=decode::<Vec<Expr>>(&s.meaning["actualOriginalScopes"],"original conditional answer scopes")?;let Some(rows)=s.answers["actualScopeReadings"].as_array()else{return Ok(None);};if expressions.is_empty()||expressions.len()!=rows.len(){return Ok(None);}let mut work=grant["work"].as_u64().unwrap_or(0);
 for(expr,row)in expressions.iter().zip(rows){let Some(contract)=contract(expr)else{return Ok(None);};if contract["originalObjective"]!=s.text||contract["originalSha256"]!=asterion_store::persistence::hash(s.text.as_bytes())||row["actualOriginalScope"]!=json!(expr)||!qualified_conditional_binding_scope(expr,false){return Ok(None);}let expected=contract["sourceTokens"].as_array().into_iter().flatten().filter_map(|r|r["tokenId"].as_u64()).collect::<BTreeSet<_>>();let mut covered=BTreeSet::new();if expected.is_empty()||!source_scope(s,expr,contract,&mut covered)||covered!=expected||!replay_query_scopes(s,expr,&row["actualIndependentScopeProof"],&[],grant,&mut work,c)?{return Ok(None);}}
 let (text,delivery,complete)=compose(s,&expressions,rows)?;if !complete||delivery!=s.answers["actualNativeConditionalBindingDelivery"]||!s.responses.iter().any(|r|r["text"]==text&&r["basis"]=="actual-composed-source-conditional-binding-proof"){return Ok(None);}
 let coverage=scope_coverage(s,&expressions,rows,&delivery,&text)?;
 Ok(Some(json!({"schema":"asterion.control.validated-conditional-binding-delivery/1","actualVerifiedOriginalObligationScopes":coverage,"actualOriginalSource":s.source,"actualOriginalSourceTextSha256":asterion_store::persistence::hash(s.text.as_bytes()),"actualOriginalSourceOffset":s.source_text_origin_offset,"actualKnowledgeRevision":s.knowledge.revision,"actualOriginalScopeDigest":digest("control.exact-conditional-binding-scopes",&s.meaning["actualOriginalScopes"])?,"actualOriginalSourceProofDigest":digest("control.exact-conditional-binding-proof-rows",&s.answers["actualScopeReadings"])?,"actualExactDeliveryText":text,"actualExactDeliverySha256":asterion_store::persistence::hash(text.as_bytes()),"actualAllOriginalAnswerScopesProvedAndDelivered":delivery["actualEveryOriginalConditionalAnswerValueEstablished"]==true,"actualAllOriginalConditionalProofComputationsAndSurfacesComplete":true,"actualAllConditionalSourceRootsAndNativeProofAncestryReplayed":true,"actualEveryOriginalConditionalBindingJoinIndependentlyReconstructed":true,"actualConditionalScopeNotWorldObservation":true,"worldFactsAsserted":false,"externalEffectsAuthorized":false})))
}
