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
  Expr::BindingQuery{atoms,act,excluded,source_surface,..}=>{
   let expected=json!({"act":act,"atoms":atoms,"excludedBinding":excluded});let answer=&proof["actualNativeJoinedAnswer"];let receipt=&answer["actualReadOnlyLocalSourceQueryProof"];
   let mut expected_world=expected.clone();expected_world["schema"]=json!("asterion.control.contextual-native-original-query/1");
   let qualified=proof["kind"]=="binding-query"&&proof["actualOriginalAnswerQuery"]==expected&&proof["actualOriginalAssumptions"]==json!(assumptions)&&!assumptions.is_empty()&&answer["closureComplete"]==true&&answer["hypotheticalOnly"]==true&&answer["sourceTruthIndependentlyEstablished"]==false&&receipt["actualOriginalNativeQueryScope"]==expected_world&&receipt["actualOriginalAssumptions"]==json!(assumptions)&&receipt["actualAllQualifiedProofJoinsReevaluated"]==true&&receipt["worldFactsAsserted"]==false;
   let (values,conflicts,replayed)=binding_values(atoms,answer)?;
   let count=answer["aggregate"]["count"].as_u64();let count_verified=if act=="count-query"{count.is_some_and(|n|n==values.len()as u64&&conflicts.is_empty())}else{count.is_none()};
   let complete=qualified&&replayed&&(act!="count-query"||count_verified||answer["status"]!="supported");
   out.push(json!({"originalReadingOrdinal":reading,"originalScopePath":path,"actualOriginalQuerySourceSurface":source_surface,"actualOriginalQuery":expected,"actualOriginalAssumptions":assumptions,"actualDistinctSupportedBindingTuples":values,"actualDistinctConflictingBindingTuples":conflicts,"actualVerifiedCount":if complete&&count_verified{count}else{None},"actualNativeStatus":if complete{answer["status"].clone()}else{json!("unknown")},"actualExactWitnessProjectionReplayed":complete,"actualRequestedTupleScopeEstablished":complete,"actualOpenWorldKnownMatchesOnly":true,"hypotheticalOnly":true,"worldFactsAsserted":false}));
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
 let(lang,head,under,unresolved,results,conflict,none,count_label,ending)=match s.language.as_str(){
  "fr"=>("fr","Voici les réponses par contexte hypothétique.","Sous l’hypothèse","Le contexte ou le résultat exact reste à établir.","Résultats étayés","Valeurs contradictoires","Aucune correspondance n’est établie.","Nombre de correspondances vérifiées","Ces résultats dépendent des hypothèses indiquées; ils ne constituent pas des observations."),
  "de"=>("de","Hier sind die Antworten für die jeweiligen hypothetischen Kontexte.","Unter der Annahme","Der genaue Kontext oder das Ergebnis ist noch ungeklärt.","Belegte Ergebnisse","Widersprüchliche Werte","Keine Übereinstimmung ist belegt.","Anzahl belegter Übereinstimmungen","Diese Ergebnisse gelten unter den genannten Annahmen; sie sind keine Beobachtungen."),
  "ja"=>("ja","仮定ごとの回答です。","仮定","正確な文脈または結果はまだ確定していません。","裏付けられた結果","矛盾する値","一致はまだ確認されていません。","確認済みの一致数","これらは仮定に基づく結果であり、観測事実ではありません。"),
  _=>("en","Here are the answers in each hypothetical context.","Under the assumption","The exact context or result is not established yet.","Supported results","Conflicting values","No matching answer is established.","Verified matching values","These results depend on the stated assumptions; they are not observations.")};
 let mut text=head.to_owned();let mut displayed=vec![];
 for row in &scopes{let a=decode::<Vec<Atom>>(&row["actualOriginalAssumptions"],"present exact conditional assumptions").unwrap_or_default();let raw=a.iter().map(assumption).collect::<Vec<_>>().join("; ");let q=row["actualOriginalQuerySourceSurface"].as_str().unwrap_or("");
  let mut body=if raw.is_empty(){format!("\n{unresolved}")}else{format!("\n{under} {raw}: “{}”.",q.trim_end_matches(['?','？','.']))};
  if row["actualRequestedTupleScopeEstablished"]==true{let values=tuples(&row["actualDistinctSupportedBindingTuples"]);let conflicting=tuples(&row["actualDistinctConflictingBindingTuples"]);if !values.is_empty(){body.push_str(&format!(" {results}: {values}."));}else if conflicting.is_empty(){body.push(' ');body.push_str(none);}if !conflicting.is_empty(){body.push_str(&format!(" {conflict}: {conflicting}."));}if let Some(n)=row["actualVerifiedCount"].as_u64(){body.push_str(&format!(" {count_label}: {n}."));}}
  else if !raw.is_empty(){body.push(' ');body.push_str(unresolved);}text.push_str(&body);displayed.push(json!({"actualOriginalScopePath":row["originalScopePath"],"actualOriginalReadingOrdinal":row["originalReadingOrdinal"],"actualDeliveredText":body,"actualCanonicalBindingTuples":row["actualDistinctSupportedBindingTuples"],"actualConflictingBindingTuples":row["actualDistinctConflictingBindingTuples"]}));
 }
 text.push('\n');text.push_str(ending);Ok((text,json!({"actualOriginalConditionalBindingScopes":scopes,"actualIndependentConditionalScopeSurfaces":displayed,"actualAllOriginalAnswerScopesDelivered":true,"actualAllOriginalBindingWitnessProjectionsReplayed":complete,"actualBindingOutcomeInvariantAcrossContexts":invariant,"actualSurfaceLanguage":lang,"actualAssumptionCanonicalStructuralFallback":true,"actualNoCrossScopeBindingMerge":true,"hypotheticalOnly":true,"worldFactsAsserted":false,"externalEffectsAuthorized":false}),complete))
}
