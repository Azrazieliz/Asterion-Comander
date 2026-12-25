//! Original source-acquired recurrent grammar used bidirectionally: the
//! same source-language production that can compose several proof clauses
//! can read new ordinary human language that outruns the single-tree parser.
use super::*;
pub(super) fn read(s:&Interaction,model:&control_language_structure::StructureModel,baseline:&Value,memory:u64,cancel:&AtomicBool,lex:&mut LexicalRecovery)->Result<Vec<Value>,String>{
 if !s.objective_analysis_authorized||correction_requested(s)||!registered_utterance(&s.source){return Ok(vec![]);}let native=control_language_structure::nary_discourse::source_reading_candidates(&s.text)?;if native.is_empty(){return Ok(vec![]);}
 let parse=|text:&str|->Result<Vec<Value>,String>{let a=control_language_structure::analyze(model,text,memory,cancel)?;let b=control_language_structure::joint_structure::analyze_hypotheses(model,text,6,8,memory/4,cancel)?;Ok(std::iter::once(a).chain(b["hypotheses"].as_array().into_iter().flatten().map(|r|r["graph"].clone())).collect())};
 let mut candidates=vec![];
 for shape in native{
  let Some(first)=control_language_structure::nary_discourse::initial_segment(&shape)else{continue;};let Some(agenda)=control_language_structure::nary_discourse::inherited_segments(&shape,&parse(&first)?)else{continue;};let mut actual=vec![];
  for next in agenda["actualInheritedConjunctInputs"].as_array().into_iter().flatten(){let Some(text)=next["exactInheritedReplayText"].as_str()else{continue;};actual.push(parse(text)?);}
  let Some(frame)=control_language_structure::nary_discourse::interpret_source_readings(&shape,&agenda,&actual)else{continue;};
  let Some(roles)=frame["independentlyReadLexicalRoles"].as_array()else{continue;};let mut alternatives=vec![(vec![],vec![],true)];
  for row in roles{
   let(Some(a),Some(b),Some(surface))=(row["subject"].as_str(),row["object"].as_str(),row["predicateSurface"].as_str())else{alternatives.clear();break;};
   let(Ok(left),Ok(right))=(dialogue::open_frame_term(s,a,0,false),dialogue::open_frame_term(s,b,1,false))else{alternatives.clear();break;};
   if !left.is_string()||!right.is_string(){alternatives.clear();break;}
   let tokens=row["actualNativeStructure"]["tokens"].as_array().into_iter().flatten().filter_map(|t|t["id"].as_u64()).collect::<Vec<_>>();if tokens.is_empty(){alternatives.clear();break;}
   let mut local=vec![];for witness in lex.verbs(model,surface,memory,cancel)?{
    let Some(p)=witness["lemma"].as_str()else{continue;};let atom=Atom{predicate:p.into(),arguments:vec![left.clone(),right.clone()],negative:false};if atom.validate(true).is_err(){continue;}
    let known=s.knowledge.bases.iter().any(|f|f.atom.predicate==p&&f.atom.arguments.len()==2&&f.valid.contains(s.time));
    let candidate=json!({"meaning":{"act":"assert","atoms":[atom],"composition":SCHEMA},"sourceRoles":{"subjectSpan":row["subjectSpan"],"predicateSpan":row["predicateSpan"],"objectSpan":row["objectSpan"],"originalPredicate":surface,"negative":false,"subjectInheritedFromActualFirstClause":row["subjectInherited"]},"lexicalEvidence":witness,"sourceTokensCovered":tokens,"sourceTokenScope":"independently reparsed clause; role spans mapped to original full utterance","completeSourceCoverage":true});
    for (prior,proofs,all_known) in &alternatives{let mut atoms=prior.clone();atoms.push(json!(atom));let mut rows=proofs.clone();rows.push(candidate.clone());local.push((atoms,rows,*all_known&&known));if local.len()>64{return Ok(vec![]);}}
   }alternatives=local;if alternatives.is_empty(){break;}
  }
  for(atoms,proofs,known)in alternatives{candidates.push(json!({"meaning":{"act":"assert","atoms":atoms,"composition":SCHEMA,"coordination":"conjunction"},"sourceClauseEvidence":proofs,"sourceTokensCovered":baseline["tokens"].as_array().into_iter().flatten().filter_map(|t|t["id"].as_u64()).collect::<Vec<_>>(),"sourceSegmentation":"original source-acquired recurrent additive grammar; all clauses independently reperformed","originalIndependentSourceGrammar":frame,"structureRank":32,"knownPredicateInConversation":known,"completeSourceCoverage":true}));if candidates.len()>64{return Ok(vec![]);}}
 }
 if crate::cognition::engineering::resident_bytes(&json!(candidates))?.saturating_mul(2)>memory{return Ok(vec![]);}Ok(candidates)
}
