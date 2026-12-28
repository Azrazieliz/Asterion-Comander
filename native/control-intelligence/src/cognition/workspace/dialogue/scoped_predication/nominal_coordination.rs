//! Coordinated nominal participants are a single scope-bearing argument,
//! not the first mentioned entity plus an incidental modifier. A source
//! conjunction does not establish that its predicate distributes over the
//! members. Keep original member identity, alternatives, and connector
//! evidence independently of subsequent query or correction.
use super::*;
const MODE:&str="source-coordinated-group";
pub(super) fn group(v:&Value)->Option<&Value>{if v["mode"]==MODE{v["term"].get("nominalCoordination")}else{None}}
fn canonical_member(v:&Value)->Value{let mut result=v.clone();if let Some(row)=result.as_object_mut(){row.remove("display");if matches!(row.get("mode").and_then(Value::as_str),Some("named-entity"|"source-resolved-entity"|"exact-entity")){row.remove("actualNominalHeadPartOfSpeech");row.insert("mode".into(),json!("exact-entity"));}}result}
fn coordination_children(composer:&Composer<'_>,root:u64,exclude:&BTreeSet<u64>)->Vec<u64>{let mut children=composer.kids(root).into_iter().filter(|i|!exclude.contains(i)&&composer.node(*i).is_some_and(|n|rel(&n).split(':').next()==Some("conj")&&matches!(pos(&n),"NOUN"|"PROPN"|"PRON"|"NUM"|"ADJ"))).collect::<Vec<_>>();children.sort_by_key(|i|composer.node(*i).and_then(|n|span(&n)).map(|(a,_)|a).unwrap_or(usize::MAX));children}
pub(super) fn applies(composer:&Composer<'_>,root:u64,exclude:&BTreeSet<u64>)->bool{!coordination_children(composer,root,exclude).is_empty()}
pub(super) fn compose(composer:&mut Composer<'_>,root:u64,exclude:&BTreeSet<u64>,slot:usize)->Result<Option<Value>,String>{
 let children=coordination_children(composer,root,exclude);if children.is_empty(){return Ok(None);}let before=composer.covered.clone();let mut head_excluded=exclude.clone();head_excluded.extend(children.iter().copied());let head_cc=composer.kids(root).into_iter().filter(|i|!exclude.contains(i)&&composer.node(*i).is_some_and(|n|rel(&n).split(':').next()==Some("cc"))).collect::<Vec<_>>();head_excluded.extend(head_cc.iter().copied());
 let Some(head)=composer.nominal(root,&head_excluded,slot)?else{return Ok(None);};let mut members=vec![head];let mut edges=Vec::new();let mut operator_set=BTreeSet::<String>::new();let mut unresolved=false;let mut pending_head_cc=head_cc;
 for child in children{let mut child_excluded=BTreeSet::new();let mut markers=composer.kids(child).into_iter().filter(|i|composer.node(*i).is_some_and(|n|rel(&n).split(':').next()==Some("cc"))).collect::<Vec<_>>();
  child_excluded.extend(markers.iter().copied());if markers.is_empty()&&!pending_head_cc.is_empty(){markers.append(&mut pending_head_cc);}
  let mut marker_rows=vec![];let mut edge_ops=BTreeSet::new();for marker in markers{let Some(n)=composer.node(marker)else{return Ok(None);};let op=super::super::composed_scope::original_operator(&composer.model.language,&n);let Some(tree)=composer.exact_tree(marker,&BTreeSet::new())?else{return Ok(None);};if let Some(op)=op{edge_ops.insert(op.to_owned());operator_set.insert(op.to_owned());}else{unresolved=true;}marker_rows.push(json!({"actualOriginalCoordinationToken":n,"actualOriginalConnectorScope":tree,"actualOriginalLogicalConnector":op}));}
  if edge_ops.len()>1{unresolved=true;}let Some(member)=composer.nominal(child,&child_excluded,slot)?else{return Ok(None);};edges.push(json!({"actualParentNominalTokenId":root,"actualChildNominalTokenId":child,"actualOriginalCoordinationMarkers":marker_rows,"actualConnectorSemantics":edge_ops,"actualNoPredicateDistributionInferred":true}));members.push(member);
 }
 if !pending_head_cc.is_empty(){return Ok(None);}let ids=composer.covered.difference(&before).copied().collect::<BTreeSet<_>>();let Some(source_span)=composer.source_span(&ids)else{return Ok(None);};let Some((lo,hi))=source_span[0].as_u64().zip(source_span[1].as_u64())else{return Ok(None);};let Some(raw)=composer.text.get(lo as usize..hi as usize)else{return Ok(None);};
 // An asyndetic list is only semantically resolved when some original
 // homogeneous connector actually establishes its relation. Mixed
 // operators or unrecognized markers remain attached source scope.
 let operator=if !unresolved&&operator_set.len()==1{operator_set.first().cloned().unwrap()}else{"source-attachment-unresolved".into()};
 let mut canonical=members.iter().map(|m|canonical_member(&m["actualCanonicalOperand"])).collect::<Vec<_>>();if matches!(operator.as_str(),"all"|"any"){canonical.sort_by_key(Value::to_string);}
 let mut term=json!({"operator":operator,"members":canonical,"predicateDistributionEstablished":false});
 if operator=="source-attachment-unresolved"{term["originalAttachmentSequence"]=json!(edges.iter().map(|e|json!({"actualOriginalConnectorTerms":e["actualOriginalCoordinationMarkers"].as_array().into_iter().flatten().map(|m|&m["actualOriginalConnectorScope"]).collect::<Vec<_>>(),"actualConnectorSemantics":e["actualConnectorSemantics"]})).collect::<Vec<_>>());}
 let operand=json!({"mode":MODE,"term":{"nominalCoordination":term},"head":null,"constraints":[],"display":raw,"grammaticalNumber":if operator=="all"{json!("Plur")}else{Value::Null},"actualNominalHeadPartOfSpeech":"COORDINATION"});
 let result=json!({"actualCanonicalOperand":operand,"actualOriginalRoleHead":composer.node(root),"actualOriginalRoleSourceSpan":source_span,"actualOriginalRoleTokenIds":ids,"actualReferenceWitness":{"actualSourceNominalCoordination":true,"actualOriginalMemberWitnesses":members,"actualOriginalCoordinationEdges":edges,"actualConnectorScopeResolved":operator!="source-attachment-unresolved","actualNoCollectiveToDistributiveInference":true,"actualFirstMemberNotEquivalentToWholeGroup":true},"actualSourceRoleDescriptionNotUnqualifiedIdentity":true});
 composer.witnesses.push(result.clone());Ok(Some(result))
}
/// Source participant mention, not membership as an independent predicate
/// or distribution of the containing proposition.
pub(in crate::cognition::workspace::dialogue) fn mentioned_entities<'a>(v:&'a Value,out:&mut BTreeSet<&'a str>){if matches!(v["mode"].as_str(),Some("named-entity"|"source-resolved-entity"|"exact-entity")){if let Some(entity)=v["term"].as_str(){out.insert(entity);}}else if let Some(g)=group(v){for member in g["members"].as_array().into_iter().flatten(){mentioned_entities(member,out);}}}

