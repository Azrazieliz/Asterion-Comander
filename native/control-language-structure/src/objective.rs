//! General objective formulation from a learned dependency graph and the
//! source-grounded descriptor inventory supplied by the owning application.
//! No capability name or specific task wording is baked into the interpreter.
//! Every proposed binding retains the complete original objective, including
//! unresolved modifiers, and grants no effect authority.
use super::{analyze,hash,StructureModel,Result,cancelled,semantic_graph::SemanticGraphModel,boundary::BoundaryModel,discourse};
use serde_json::{json,Value};
use std::{collections::{BTreeMap,BTreeSet},sync::atomic::AtomicBool};
#[path="objective/multilingual_retrieval.rs"]pub mod multilingual_retrieval;
#[derive(Clone,Debug)]
struct Term{word:String,role:String,pos:String,span:Value,semantic:Value}
#[derive(Clone,Debug)]
struct Clause{head:Term,terms:Vec<Term>,parent:usize,head_id:usize,relation:String,directive:bool,constraint:bool,sentence:u64,spans:Value,scope:Value}
fn term(nodes:&[Value],semantic:&Value,id:usize,role:&str)->Option<Term>{let n=nodes.get(id.checked_sub(1)?)?;let hypothesis=semantic["semanticNodes"].as_array().and_then(|rows|rows.get(id-1)).filter(|row|row["id"]==json!(id)).map(|row|row["hypotheses"].clone()).unwrap_or_default();
    Some(Term{word:n["surface"].as_str()?.to_owned(),role:role.to_owned(),pos:n["partOfSpeech"].as_str()?.to_owned(),span:n["byteSpan"].clone(),semantic:hypothesis})}
fn content(term:&Term)->bool{matches!(term.pos.as_str(),"NOUN"|"PROPN"|"VERB"|"ADJ"|"ADV"|"PRON"|"NUM"|"X")}
fn clauses(graph:&Value,semantic:&Value)->Result<Vec<Clause>>{
    let nodes=graph["tokens"].as_array().ok_or("E_OBJECTIVE: original token graph")?;let frames=graph["frames"].as_array().ok_or("E_OBJECTIVE: original clause graph")?;
    // Original clause force is a graph, not the incidental traversal order
    // of the dependency parser's frames. A coordinated subjectless bare
    // clause can inherit a directive candidate from its actual source
    // parent (including a negative finite-auxiliary construction).
    let mut directive_heads=BTreeSet::<usize>::new();let mut inherited=BTreeMap::<usize,usize>::new();let mut children=BTreeMap::<usize,Vec<usize>>::new();
    for frame in frames{
        let Some(id)=frame["head"].as_u64().and_then(|v|usize::try_from(v).ok())else{continue;};
        let local=nodes.iter().filter(|row|row["head"]==json!(id)).collect::<Vec<_>>();
        let direct=frame["directiveMorphology"]==true||local.iter().any(|row|row["relation"]=="aux"&&row["tag"].as_str().is_some_and(|tag|tag.contains("Mood=Imp")));
        if direct{directive_heads.insert(id);}
        let question=frame.get("questionPunctuation").unwrap_or(&graph["questionPunctuation"])==true;
        let head_tag=nodes.get(id.saturating_sub(1)).and_then(|v|v["tag"].as_str()).unwrap_or("");
        let finite_aux=local.iter().any(|row|row["relation"]=="aux"&&row["partOfSpeech"]=="AUX"&&row["tag"].as_str().is_some_and(|tag|tag.contains("VerbForm=Fin")));
        let negative=local.iter().any(|row|row["tag"].as_str().is_some_and(|tag|tag.contains("Polarity=Neg")));
        let subject=local.iter().any(|row|row["relation"].as_str().is_some_and(|v|v.starts_with("nsubj")||v.starts_with("csubj")))||frame["arguments"].as_array().into_iter().flatten().any(|r|r["relation"].as_str().is_some_and(|v|v.starts_with("nsubj")||v.starts_with("csubj")));
        if question||subject||!head_tag.contains("VerbForm=Inf"){continue;}
        let relation=frame["parentRelation"].as_str().unwrap_or("");let parent=frame["parent"].as_u64().and_then(|v|usize::try_from(v).ok()).unwrap_or(0);
        if (parent==0||relation=="root")&&finite_aux&&negative{directive_heads.insert(id);}
        else if parent!=id&&parent>0&&matches!(relation,"parataxis"|"conj")&&(!finite_aux||negative){children.entry(parent).or_default().push(id);}
    }
    let mut agenda=directive_heads.iter().copied().collect::<Vec<_>>();while let Some(parent)=agenda.pop(){for &child in children.get(&parent).into_iter().flatten(){if directive_heads.insert(child){inherited.insert(child,parent);agenda.push(child);}}}
    let mut result=vec![];
    for frame in frames{let head_id=frame["head"].as_u64().and_then(|v|usize::try_from(v).ok()).ok_or("E_OBJECTIVE: clause head")?;
        let head=term(nodes,semantic,head_id,"predicate").ok_or("E_OBJECTIVE: predicate span")?;
        let local_children=nodes.iter().filter(|row|row["head"]==json!(head_id)).collect::<Vec<_>>();
        let direct_morphology=frame["directiveMorphology"]==true||local_children.iter().any(|row|row["relation"]=="aux"&&row["tag"].as_str().is_some_and(|tag|tag.contains("Mood=Imp")));
        let negative=local_children.iter().any(|row|row["tag"].as_str().is_some_and(|tag|tag.contains("Polarity=Neg")));
        let question=frame.get("questionPunctuation").unwrap_or(&graph["questionPunctuation"])==true;
        // A subjectless prohibitive clause can use a finite auxiliary and
        // a bare infinitival head; its main verb then has no imperative
        // morphological tag. Recover the actual construction and scope,
        // including a paratactic/conjoined continuation of a directive.
        let head_tag=nodes.get(head_id.saturating_sub(1)).and_then(|v|v["tag"].as_str()).unwrap_or("");
        let finite_aux=local_children.iter().filter(|row|row["relation"]=="aux"&&row["partOfSpeech"]=="AUX"&&row["tag"].as_str().is_some_and(|tag|tag.contains("VerbForm=Fin"))).map(|row|row["id"].clone()).collect::<Vec<_>>();
        let has_subject=local_children.iter().any(|row|row["relation"].as_str().is_some_and(|v|v.starts_with("nsubj")||v.starts_with("csubj")))||frame["arguments"].as_array().into_iter().flatten().any(|r|r["relation"].as_str().is_some_and(|v|v.starts_with("nsubj")||v.starts_with("csubj")));
        let negative_auxiliary_directive=!direct_morphology&&directive_heads.contains(&head_id)&&negative&&!finite_aux.is_empty();
        let inherited_directive=inherited.get(&head_id).copied();
        let directive=direct_morphology||directive_heads.contains(&head_id);
        let constraint=directive&&negative&&!question;
        let mut terms=vec![];let mut seen=BTreeSet::new();
        for arg in frame["arguments"].as_array().ok_or("E_OBJECTIVE: argument graph")?{let role=arg["relation"].as_str().ok_or("E_OBJECTIVE: observed dependency role")?;
            for id in arg["tokens"].as_array().into_iter().flatten().filter_map(Value::as_u64).filter_map(|v|usize::try_from(v).ok()){
                if seen.insert(id){if let Some(token)=term(nodes,semantic,id,role){if content(&token){terms.push(token);}}}
            }}
        result.push(Clause{head,terms,parent:frame["parent"].as_u64().unwrap_or(0)as usize,head_id,relation:frame["parentRelation"].as_str().unwrap_or("").to_owned(),directive,constraint,sentence:frame["sentence"].as_u64().unwrap_or(0),spans:frame["sourceSpans"].clone(),scope:json!({"actualOriginalNegativeAuxiliaryDirectiveCandidate":negative_auxiliary_directive,"actualInheritedOriginalDirectiveParentCandidate":inherited_directive,"originalFiniteAuxiliaryTokenIds":finite_aux,"actualOriginalSubjectRolePresent":has_subject,"originalHeadMorphology":head_tag,"originalDirectiveMorphologyCandidateNotCompleteMeaning":true,"construction":semantic["constructionRoleHypotheses"].as_array().into_iter().flatten().filter(|row|row["roleToken"]==json!(head_id)).collect::<Vec<_>>(),"sourceRelations":semantic["relationalHypotheses"].as_array().into_iter().flatten().filter(|row|row["governorCandidate"]==json!(head_id)||row["objectCandidate"]==json!(head_id)).collect::<Vec<_>>()})});
    }Ok(result)
}
fn subwords(text:&str)->BTreeSet<String>{let s=format!("^{}$",text.to_lowercase());let chars=s.chars().collect::<Vec<_>>();let mut result=BTreeSet::new();for n in 2..=chars.len().min(4){for part in chars.windows(n){result.insert(part.iter().collect());}}result}
fn similarity(model:&StructureModel,a:&str,b:&str)->(f64,&'static str){
    if a.eq_ignore_ascii_case(b){return(1.,"exact-original-form");}
    let la=model.semantic.as_ref().map(|m|m.lemmas(a)).unwrap_or_default();let lb=model.semantic.as_ref().map(|m|m.lemmas(b)).unwrap_or_default();
    if la.iter().any(|a|lb.contains(a)){return(0.98,"learned-original-lemma");}
    let aa=subwords(a);let bb=subwords(b);let union=aa.union(&bb).count().max(1);let shared=aa.intersection(&bb).count()as f64/union as f64;
    let contextual=model.semantic.as_ref().and_then(|space|space.similarity(a,b)).unwrap_or(0.).max(0.);
    // These are retrieval hypotheses. Distributional neighbors are never
    // converted into asserted lexical equivalence or effect authority.
    let score=(0.60*contextual+0.40*shared).max(shared*0.78);
    (score.clamp(0.,0.95),if contextual>shared{"learned-original-context"}else{"subword-similarity"})
}
fn concept_support(a:&Term,b:&Term)->Option<Value>{
    let left=&a.semantic["lexicalConcept"];let right=&b.semantic["lexicalConcept"];
    let left_labels=left["labels"].as_array()?;let right_labels=right["labels"].as_array()?;
    // Broad contextual classes are evidence for retrieval, not proof of
    // equivalence. Equal labels cannot make unrelated words synonyms.
    let common=left_labels.iter().filter(|label|right_labels.contains(label)).cloned().collect::<Vec<_>>();
    (!common.is_empty()&&left["decisionMargin"].as_i64().unwrap_or(0)>0&&right["decisionMargin"].as_i64().unwrap_or(0)>0).then(||json!({"commonConcepts":common,"objectiveDecisionMargin":left["decisionMargin"],"descriptorDecisionMargin":right["decisionMargin"]}))
}
fn contextual_match(model:&StructureModel,a:&Term,b:&Term)->(f64,&'static str,Option<Value>){
    let (score,basis)=similarity(model,&a.word,&b.word);let concept=concept_support(a,b);
    // It can strengthen a retrieval hypothesis only where lexical/context
    // evidence already exists. Original exact forms retain precedence.
    let score=if concept.is_some()&&score>0.0&&score<0.95{(score+0.12*score*(1.-score)).min(0.95)}else{score};
    (score,basis,concept)
}
fn frame_match(model:&StructureModel,objective:&Clause,descriptor:&Clause)->(f64,Value){
    let(pred,pred_basis,pred_concept)=contextual_match(model,&objective.head,&descriptor.head);
    let mut support=vec![json!({"objectiveSpan":objective.head.span,"descriptorTerm":descriptor.head.word,"score":pred,"basis":pred_basis,"contextualConceptEvidence":pred_concept,"role":"predicate"})];
    let mut argument=0.;let mut count=0.;let mut core_best=0f64;
    for t in &objective.terms{let mut best=(0.,None::<(&Term,&str)>);
        for d in &descriptor.terms{let(score,basis,_)=contextual_match(model,t,d);let role_factor=if t.role.split(':').next()==d.role.split(':').next(){1.0}else{0.87};let score=score*role_factor;
            if score>best.0{best=(score,Some((d,basis)));}}
        if let Some((matched,basis))=best.1{if best.0>0.0{support.push(json!({"objectiveSpan":t.span,"objectiveRole":t.role,"descriptorTerm":matched.word,"descriptorRole":matched.role,"score":best.0,"basis":basis,"contextualConceptEvidence":concept_support(t,matched)}));}}
        let core=matches!(t.role.split(':').next().unwrap_or(""),"obj"|"iobj"|"nsubj"|"csubj");
        let weight=if core{2.0}else{0.4};argument+=weight*best.0;count+=weight;
        if core{core_best=core_best.max(best.0);}
    }
    let arguments=if count==0.0{0.0}else{(argument/count+core_best)*0.5};
    (0.58*pred+0.42*arguments,json!(support))
}
#[derive(Clone)]
struct Descriptor{raw:Value,frames:Vec<Clause>}
fn descriptor(model:&StructureModel,semantic:Option<&SemanticGraphModel>,boundary:Option<&BoundaryModel>,row:&Value,memory:u64,c:&AtomicBool)->Result<Descriptor>{
    let id=row["id"].as_str().filter(|s|!s.is_empty()).ok_or("E_OBJECTIVE: registered capability ID")?;
    let title=row["title"].as_str().filter(|s|!s.trim().is_empty()).ok_or("E_OBJECTIVE: actual capability title")?;
    let body=row["description"].as_str().filter(|s|!s.trim().is_empty()).ok_or("E_OBJECTIVE: actual capability description")?;
    let fields=row["inputFields"].as_array().ok_or("E_OBJECTIVE: typed capability arguments")?;
    if fields.iter().any(|v|v.as_str().is_none_or(str::is_empty)){return Err("E_OBJECTIVE: invalid owned capability field".into());}
    // The catalog is descriptive evidence. It does not grant permission to
    // execute even a capability that the owning host marks as pure.
    let mut frames=vec![];for original in [title,body]{let graph=analyze_text(model,boundary,original,memory,c)?;let annotation=annotate(model,semantic,original,&graph,memory,c)?;frames.extend(clauses(&graph,&annotation)?);}
    if frames.is_empty(){return Err(format!("E_OBJECTIVE: no structure in registered capability {id}"));}Ok(Descriptor{raw:row.clone(),frames})
}
/// Independent literal-source obligation inventory. This uses the already
/// acquired language dependency/semantic representation, not the generated
/// artifact or capability producer's own proposed requirements. Every token
/// remains addressable, including modifiers and coordination hypotheses that
/// capability selection alone might otherwise discard.
fn obligation_contract(model:&StructureModel,original:&str,graph:&Value,semantic:&Value,parsed:&[Clause])->Value{
    let span_text=|span:&Value|->Option<&str>{
        let start=usize::try_from(span.get(0)?.as_u64()?).ok()?;
        let end=usize::try_from(span.get(1)?.as_u64()?).ok()?;
        if end<start{return None;}original.get(start..end)
    };
    let mut tokens=Vec::new();let mut modifiers=Vec::new();
    if let Some(nodes)=graph["tokens"].as_array(){
        for n in nodes{
            let span=&n["byteSpan"];let Some(text)=span_text(span)else{continue;};
            let id=n["id"].as_u64().unwrap_or(0);let head=n["head"].as_u64().unwrap_or(0);let tag=n["tag"].as_str().unwrap_or("");
            let relation=n["relation"].as_str().unwrap_or("");let pos=n["partOfSpeech"].as_str().unwrap_or("");
            let semantic_id=semantic["semanticNodes"].as_array().and_then(|v|id.checked_sub(1).and_then(|i|v.get(i as usize))).filter(|n|n["id"]==json!(id)).map(|_|id);
            let token=json!({"tokenId":id,"originalSpan":span,"originalText":text,"partOfSpeech":pos,"observedStructuralTag":tag,
                "dependentRole":relation,"predictedParent":head,"sourceSemanticNodeId":semantic_id,"roleInterpretationEstablished":false});
            let polarity=tag.contains("Polarity=Neg");let quantity=pos=="NUM"||tag.contains("NumType=")||tag.contains("PronType=Tot")||tag.contains("PronType=Neg")||relation.starts_with("nummod");
            let scope=matches!(relation.split(':').next().unwrap_or(""),"det"|"advmod"|"mark"|"cc"|"conj"|"acl"|"advcl");
            if polarity||quantity||scope{
                modifiers.push(json!({"token":token,"negativePolaritySignal":polarity,"quantitySignal":quantity,
                    "scopeOrAttachmentSignal":scope,"literalInteger":text.parse::<i64>().ok(),"exactQuantifierMeaningEstablished":false}));
            }
            tokens.push(token);
        }
    }
    let obligations=parsed.iter().map(|cl|{
        let exact=span_text(&cl.head.span).unwrap_or("");
        let roles=cl.terms.iter().map(|t|json!({"originalSpan":t.span,"originalText":span_text(&t.span),"role":t.role,"lexicalHypothesis":t.semantic})).collect::<Vec<_>>();
        let attached=modifiers.iter().filter(|m|m["token"]["predictedParent"]==json!(cl.head_id)||roles.iter().any(|r|r["originalSpan"]==m["token"]["originalSpan"])).collect::<Vec<_>>();
        json!({"clauseId":cl.head_id,"sentence":cl.sentence,"predicateSpan":cl.head.span,"originalPredicate":exact,
               "sourceSpans":cl.spans,"originalArgumentRoles":roles,"predictedParent":cl.parent,"parentRelation":cl.relation,
               "directiveMorphology":cl.directive,"negativeDirectiveSignal":cl.constraint,"attachedModifierHypotheses":attached,
               "semanticScopeAlternatives":cl.scope,"independentOutcomeEvidenceRequired":true,"meaningEstablished":false})
    }).collect::<Vec<_>>();
    json!({"schema":"asterion.control.original-objective-obligation-graph/1","originalObjective":original,"originalSha256":hash(original.as_bytes()),
       "sourceStructureRevision":model.revision,"sourceTokens":tokens,"sourceModifierSignals":modifiers,"candidateObligations":obligations,"originalStructuralScopeGraph":crate::conceptual_roles::structural_scope(model,graph,original,0).unwrap_or(Value::Null),
       "generatedCandidateConsulted":false,"actualObjectiveFulfillmentEstablished":false,"externalEffectsAuthorized":false})
}
/// Reuse an already acquired original graph; no second structural decode.
pub fn source_contract_from_graph(model:&StructureModel,original:&str,graph:&Value,semantic:&Value)->Result<Value>{
    let parsed=clauses(graph,semantic)?;
    let mut contract=obligation_contract(model,original,graph,semantic,&parsed);contract["actualOriginalScopedQuantityCandidates"]=crate::source_quantification::acquire(&contract,original,&model.language);Ok(contract)
}

fn shift_alternative_spans(v:&mut Value,offset:u64){fn shift(v:&mut Value,offset:u64){if let Some(row)=v.as_array_mut(){if row.len()==2&&row.iter().all(|n|n.is_u64()){for n in row{*n=json!(n.as_u64().unwrap().saturating_add(offset));}}}}match v{Value::Object(m)=>for(k,v)in m{if matches!(k.as_str(),"originalSpan"|"originalSourceSpan"|"sourceSpan"|"predicateSpan"|"byteSpan"){shift(v,offset);}else if k=="sourceSpans"{if let Some(rows)=v.as_array_mut(){for span in rows{shift(span,offset);}}}else{shift_alternative_spans(v,offset);}},Value::Array(a)=>for v in a{shift_alternative_spans(v,offset)},_=>{}}}
/// Keep complete alternative obligations when a competing acquired POS or
/// role analysis recognizes a predicate that the greedy structure missed.
/// The canonical original-token ledger stays unchanged; every alternative
/// maps back by exact byte span and is explicitly unresolved, not a feature
/// claimed as understood or implemented.
/// Retain compact exact-source interlingual lexical role domains from the
/// structural lattice we already acquired. Even a parse with unchanged
/// dependency structure can teach transferable concepts; do not throw its
/// source-backed role domains away merely because no clause changed.
fn compact_conceptual_profiles(concept:&Value,original:&str)->Vec<Value>{
 if concept["schema"]!="asterion.control.source-conceptual-role-hypotheses/1"||concept["externalEffectsAuthorized"]!=false{return vec![];}
 let project=|row:&Value,role:&str|->Option<Value>{
   let span=&row["originalSourceSpan"];let a=usize::try_from(span[0].as_u64()?).ok()?;let b=usize::try_from(span[1].as_u64()?).ok()?;
   if a>=b||original.get(a..b)?!=row["originalSurface"].as_str()?{return None;}
   let ids=row["originalLexicalConceptAlternatives"].as_array().into_iter().flatten().filter_map(|r|r["englishSourceSynset"].as_str().filter(|v|!v.is_empty())).map(str::to_owned).collect::<BTreeSet<_>>();
   let phrase=&row["actualOriginalWholePhraseHypothesis"];
   let whole=phrase["originalWholePhraseLexicalConceptAlternatives"].as_array().into_iter().flatten().filter_map(|r|r["englishSourceSynset"].as_str().filter(|v|!v.is_empty())).map(str::to_owned).collect::<BTreeSet<_>>();
   let mut evidence=Vec::new();
   for (kind,domains) in [("head-concept-candidate",&row["originalLexicalConceptAlternatives"]),("whole-phrase-concept-candidate",&phrase["originalWholePhraseLexicalConceptAlternatives"])]{
      for domain in domains.as_array().into_iter().flatten(){
         let Some(identity)=domain["englishSourceSynset"].as_str().filter(|v|!v.is_empty())else{continue;};
         let roots=["originalConceptSourceFileSha256","originalForeignLexicalSourceSha256","originalSynsetFileSha256"].iter()
           .filter_map(|k|domain[*k].as_str().filter(|v|v.len()==64&&v.bytes().all(|b|b.is_ascii_hexdigit()))).collect::<BTreeSet<_>>();
         if roots.is_empty(){continue;}
         let witness=json!({"actualOriginalConceptIdentity":identity,"actualOriginalConceptDomainKind":kind,"actualOriginalLexicalSourceSha256s":roots,
           "actualOriginalCandidateLemma":domain["sourceLemma"],"actualOriginalCandidateSenseOrdinal":domain["sourceSenseOrdinal"],"actualConceptNotSelected":true});
         if !evidence.contains(&witness){evidence.push(witness);}
      }
   }
   Some(json!({"originalSpan":span,"originalSurface":row["originalSurface"],"sourceRole":role,
       "actualOriginalSourceConceptCandidates":ids,"actualOriginalWholePhraseConceptCandidates":whole,"actualOriginalLexicalConceptEvidence":evidence,
       "actualOriginalSenseInventoryComplete":row["actualSourceSenseInventoryComplete"]==true,"actualOriginalConceptNotSelected":true}))
 };
 concept["sourceRoleFrames"].as_array().into_iter().flatten().filter_map(|r|{
    let predicate=project(&r["predicate"],"predicate")?;
    let arguments=r["argumentRoles"].as_array().into_iter().flatten().filter_map(|v|project(v,v["predictedDependencyRole"].as_str()?)).collect::<Vec<_>>();
    Some(json!({"actualOriginalPredicateSpan":predicate["originalSpan"],"actualOriginalPredicateConceptDomain":predicate,
       "actualOriginalArgumentConceptDomains":arguments,"actualAcquiredSourceLanguage":concept["sourceLanguage"],
       "actualSourceStructureRevision":concept["sourceStructureRevision"],"actualRoleOrEntityIdentityNotEstablished":true,"externalEffectsAuthorized":false}))
 }).collect()
}
/// Reopen an unbound categorical source candidate when independently
/// acquired lexical source evidence supports a verb, while the primary
/// nonverbal classification has no corresponding source sense. Only
/// original predicate-position structural candidates are inspected; this
/// neither prescribes their dependency role nor overrides model scores.
fn lexical_predicate_frontier(model:&StructureModel,original:&str,tokens:&[Value],start:usize,end:usize,primary:&[Value],english:&mut crate::lexical_knowledge::Bank,foreign:&mut crate::interlingual_bank::Bank,c:&AtomicBool)->Result<(BTreeMap<[usize;2],BTreeSet<String>>,Vec<Value>)>{
 let mut out=BTreeMap::new();let mut receipts=vec![];
 for (i,t) in tokens.iter().enumerate(){
  cancelled(c)?;let Some(a)=t["originalSpan"][0].as_u64().map(|v|v as usize)else{continue;};let Some(z)=t["originalSpan"][1].as_u64().map(|v|v as usize)else{continue;};
  if a<start||z>end||a>=z||primary.iter().any(|r|r["predicateSpan"]==t["originalSpan"]&&t["partOfSpeech"]=="VERB"){continue;}
  let part=match t["partOfSpeech"].as_str(){Some("ADJ")=>"a",Some("NOUN")=>"n",_=>continue};
  let boundary=i>0&&tokens[i-1]["originalSpan"][0].as_u64().is_some_and(|p|p as usize>=start)&&matches!(tokens[i-1]["partOfSpeech"].as_str(),Some("PUNCT"|"CCONJ"));
  if !boundary&&t["dependentRole"]!="root"{continue;}
  let Some(raw)=original.get(a..z).filter(|v|Some(*v)==t["originalText"].as_str())else{continue;};
  let mut forms=BTreeSet::from([raw.to_lowercase()]);if let Some(space)=&model.semantic{forms.extend(space.lemmas(raw));}
  let mut current=BTreeSet::new();let mut verbs=BTreeSet::new();let mut witnessed=vec![];let mut source_complete=true;
  for form in forms{for (pos,into) in [(part,&mut current),("v",&mut verbs)]{
   let found=if model.language=="en"{english.original_candidates(&form,pos,c).map(|v|v.into_keys().collect::<BTreeSet<_>>())}else{foreign.english_senses(&model.language,&form,Some(pos),c).map(|v|v.iter().filter_map(|r|r["englishSourceSynset"].as_str().map(str::to_owned)).collect::<BTreeSet<_>>())};
   match found{Ok(ids)=>{if !ids.is_empty(){witnessed.push(json!({"actualOriginalLexicalForm":form,"actualLexicalPartOfSpeech":pos,"actualOriginalSourceConceptIds":ids}));}into.extend(ids)},Err(e)if e.starts_with("E_CANCELLED")=>return Err(e),Err(_)=>source_complete=false}
  }}
  if source_complete&&current.is_empty()&&!verbs.is_empty(){out.entry([a-start,z-start]).or_insert_with(BTreeSet::new).insert("VERB".into());receipts.push(json!({"actualOriginalToken":t,"actualOriginalSourceSpan":[a,z],"actualPrimaryPartOfSpeechCandidate":part,"actualOriginalLexicalVerbConceptIds":verbs,"actualSourceLexicalWitnesses":witnessed,"actualSourceLexicalCategoryNotFinalMeaning":true,"actualOriginalSpeechForceNotEstablished":true}));}
 }
 Ok((out,receipts))
}
pub(crate) fn structural_alternatives(model:&StructureModel,original:&str,graph:&Value,contract:&mut Value,memory:u64,selected:Option<&BTreeSet<[usize;2]>>,c:&AtomicBool)->Result<()>{
 let segments=graph["sentenceSegments"].as_array().map(|rows|rows.iter().filter(|r|r["tokenCount"].as_u64().unwrap_or(0)>0).filter_map(|r|Some((r["byteSpan"][0].as_u64()?as usize,r["byteSpan"][1].as_u64()?as usize,r["tokenCount"].as_u64()?as usize))).collect::<Vec<_>>()).unwrap_or_else(||vec![(0,original.len(),graph["tokens"].as_array().map(Vec::len).unwrap_or(0))]);
 let base=contract["candidateObligations"].as_array().cloned().unwrap_or_default();let original_tokens=contract["sourceTokens"].as_array().cloned().unwrap_or_default();let mut alternatives=vec![];let mut potential=BTreeMap::<String,Value>::new();let mut unexamined=vec![];let mut seen_obligations=BTreeSet::<String>::new();let mut examined=0usize;let mut deferred_priority=vec![];let mut lexical_profiles=BTreeMap::<String,Value>::new();let mut retained_extent=0u64;let mut lexical_category_evidence=vec![];let mut english=crate::lexical_knowledge::Bank::new(memory/4);let mut foreign=crate::interlingual_bank::Bank::new(if model.language=="en"{0}else{memory/4});
 for (start,end,count) in segments{cancelled(c)?;if count<2{continue;}if selected.is_some_and(|spans|!spans.contains(&[start,end])){deferred_priority.push([start,end]);continue;}
  let available=(memory/2).saturating_sub(retained_extent);
  let required=(count as u64).saturating_mul(2048).saturating_add((end.saturating_sub(start) as u64).saturating_mul(64));
  if available<required{unexamined.push(json!({"sourceSpan":[start,end],"reason":"physical alternative structure memory grant","minimumEstimatedWorkingBytes":required,"retainedAlternativeBytes":retained_extent,"actualOriginalMeaningNotDiscarded":true}));continue;}
  let Some(text)=original.get(start..end)else{continue;};examined+=1;
  // Search starts with a compact diverse beam, reducing it on a tight
  // physical grant. Scope length and number of preceding sentences no
  // longer form permanent capability ceilings.
  let beam:usize=if available>=required.saturating_mul(4){4}else if available>=required.saturating_mul(2){2}else{1};
  let (frontier,lexical_evidence)=lexical_predicate_frontier(model,original,&original_tokens,start,end,&base,&mut english,&mut foreign,c)?;
  lexical_category_evidence.extend(lexical_evidence);
  let extra=frontier.values().map(BTreeSet::len).sum::<usize>();
  // Common syntax acquisition only computes alternate dependency graphs
  // and the exact lexical category evidence needed to reopen them. The
  // deeper objective learner still requests full conceptual projection;
  // ordinary specialists acquire only the semantic domains they consume.
  let acquired=if frontier.is_empty(){if selected.is_some(){crate::joint_structure::analyze_original_syntax_alternatives(model,text,beam,beam.saturating_add(2),available,c)}else{crate::joint_structure::analyze_hypotheses_with_concepts(model,text,beam,beam.saturating_add(2),available,c)}}else{crate::joint_structure::analyze_hypotheses_with_lexical_frontier(model,text,beam,beam.saturating_add(2).saturating_add(extra),available,&frontier,selected.is_none(),c)};
  let lattice=match acquired{Ok(v)=>v,Err(e)if e.starts_with("E_CANCELLED")=>return Err(e),Err(e)=>{unexamined.push(json!({"sourceSpan":[start,end],"reason":e}));continue;}};
  for hypothesis in lattice["hypotheses"].as_array().into_iter().flatten(){cancelled(c)?;let local_graph=&hypothesis["graph"];let Ok(local)=source_contract_from_graph(model,text,local_graph,&Value::Null)else{continue;};let mut concept=hypothesis["conceptualRoleHypotheses"].clone();shift_alternative_spans(&mut concept,start as u64);
  for profile in compact_conceptual_profiles(&concept,original){let key=profile.to_string();if lexical_profiles.contains_key(&key){continue;}let extent=(key.len() as u64).saturating_mul(6).saturating_add(256);if retained_extent.saturating_add(extent)>memory/2{unexamined.push(json!({"sourceSpan":[start,end],"reason":"retained conceptual source profile memory grant","actualOriginalMeaningNotDiscarded":true}));break;}retained_extent=retained_extent.saturating_add(extent);lexical_profiles.insert(key,profile);}
  let mut obligations=vec![];for original_obligation in local["candidateObligations"].as_array().into_iter().flatten(){let mut o=original_obligation.clone();shift_alternative_spans(&mut o,start as u64);let span=o["predicateSpan"].clone();let local_token=local["sourceTokens"].as_array().into_iter().flatten().find(|t|t["tokenId"]==original_obligation["clauseId"]);let pos=local_token.and_then(|t|t["partOfSpeech"].as_str()).unwrap_or("");let source_id=original_tokens.iter().find(|t|t["originalSpan"]==span).map(|t|t["tokenId"].clone()).unwrap_or(Value::Null);let base_obligation=base.iter().find(|b|b["predicateSpan"]==span);let primary_pos=original_tokens.iter().find(|t|t["originalSpan"]==span).and_then(|t|t["partOfSpeech"].as_str()).unwrap_or("");let action_candidate=matches!(pos,"VERB"|"AUX")||o["directiveMorphology"]==true;
   o["originalPrimaryTokenId"]=source_id;o["alternativePredicatePartOfSpeech"]=json!(pos);o["primaryPredicatePartOfSpeech"]=json!(primary_pos);o["sourceSentenceByteSpan"]=json!([start,end]);o["alternativeSourceStructureOnly"]=json!(true);o["meaningEstablished"]=json!(false);
   let role_shape=|v:&Value|v["originalArgumentRoles"].as_array().into_iter().flatten().map(|r|json!([r["originalSpan"],r["originalText"],r["role"]])).collect::<Vec<_>>();let signature=json!([span,o["alternativePredicatePartOfSpeech"],role_shape(&o),o["negativeDirectiveSignal"],o["directiveMorphology"],o["parentRelation"]]).to_string();let differs=base_obligation.is_none_or(|b|role_shape(b)!=role_shape(&o)||b["negativeDirectiveSignal"]!=o["negativeDirectiveSignal"]||b["directiveMorphology"]!=o["directiveMorphology"]||b["parentRelation"]!=o["parentRelation"])||pos!=primary_pos;
   if !differs||seen_obligations.contains(&signature){continue;}
   let extent=(signature.len() as u64).saturating_mul(2).saturating_add(128);
   if retained_extent.saturating_add(extent)>memory/2{unexamined.push(json!({"sourceSpan":[start,end],"reason":"retained alternative identity memory grant","actualOriginalMeaningNotDiscarded":true}));break;}
   retained_extent=retained_extent.saturating_add(extent);seen_obligations.insert(signature);
   if action_candidate&&(base_obligation.is_none()||!matches!(primary_pos,"VERB"|"AUX")&&base_obligation.is_none_or(|b|b["directiveMorphology"]!=true)){let key=span.to_string();let row=potential.entry(key).or_insert_with(||json!({"originalPredicate":o["originalPredicate"],"predicateSpan":span,"primaryPartOfSpeech":primary_pos,"competingActionReadings":[],"originalPrimaryTokenId":o["originalPrimaryTokenId"],"requiredIndependentMeaningResolution":true,"meaningEstablished":false}));let bytes=(serde_json::to_vec(&o).map_err(|e|e.to_string())?.len()as u64).saturating_mul(4).saturating_add(128);
   if retained_extent.saturating_add(bytes)<=memory/2{retained_extent=retained_extent.saturating_add(bytes);row["competingActionReadings"].as_array_mut().unwrap().push(o.clone());}
   else{row["actualFurtherCompetingActionReadingsDeferred"]=json!(true);unexamined.push(json!({"sourceSpan":[start,end],"reason":"retained alternative obligation memory grant","actualOriginalMeaningNotDiscarded":true}));}}obligations.push(o);
  }if !obligations.is_empty(){let alternative=json!({"sourceSentenceByteSpan":[start,end],"nativeTagLogScore":hypothesis["tagLogScore"],"nativeTransitionLogScore":hypothesis["transitionLogScore"],"alternativeOriginalObligations":obligations,"conceptualRoleHypotheses":concept,"actualCandidateMeaningNotEstablished":true});
      let extent=serde_json::to_vec(&alternative).map_err(|e|e.to_string())?.len()as u64*4+256;
      if retained_extent.saturating_add(extent)<=memory/2{retained_extent=retained_extent.saturating_add(extent);alternatives.push(alternative);}else{unexamined.push(json!({"sourceSpan":[start,end],"reason":"retained competing structural hypothesis memory grant","actualOriginalMeaningNotDiscarded":true}));}}}
 }
 contract["actualOriginalScopedConceptualRoleProfiles"]=json!(lexical_profiles.into_values().collect::<Vec<_>>());contract["actualAlternativeConceptualProjectionDeferredToRelevantMechanism"]=json!(selected.is_some());contract["alternativeStructuralReadings"]=json!(alternatives);contract["unresolvedPotentialObligations"]=json!(potential.into_values().collect::<Vec<_>>());contract["actualOriginalLexicallyGroundedCompetingCategoryEvidence"]=json!(lexical_category_evidence);contract["actualSourceAdaptiveAlternativeCoverageProfile"]=json!("native-source-adaptive-structural-alternatives/1");contract["actualStructuralAlternativeAcquisitionGrantBytes"]=json!(memory);contract["structuralAlternativeCoverage"]=json!({"examinedSentenceCount":examined,"unexaminedSourceSpans":unexamined,"originalLowerPrioritySourceSpansNotExpanded":deferred_priority,"actualAllSourceSpansRequested":selected.is_none(),"primaryTokensNotSilentlyRetagged":true,"scopeAmbiguityPreserved":true,"conceptualIdentityRequiresOriginalLexicalEvidence":true});Ok(())
}

/// Direct reusable obligation extraction for independent objective review.
pub fn source_contract(model:&StructureModel,semantic:Option<&SemanticGraphModel>,boundary:Option<&BoundaryModel>,original:&str,memory:u64,c:&AtomicBool)->Result<Value>{
    let graph=analyze_text(model,boundary,original,memory,c)?;
    let semantics=annotate(model,semantic,original,&graph,memory,c)?;
    let parsed=clauses(&graph,&semantics)?;let mut contract=obligation_contract(model,original,&graph,&semantics,&parsed);structural_alternatives(model,original,&graph,&mut contract,memory,None,c)?;contract["actualOriginalScopedQuantityCandidates"]=crate::source_quantification::acquire(&contract,original,&model.language);
    discourse::enrich_original_request_scope(model,&graph,original,&mut contract,memory,c)?;
    Ok(contract)
}

/// Formulate a practical objective graph over an extensible, actual capability
/// catalog. Candidate arguments are original source text, never invented
/// repository revisions, paths, or effect permissions.
pub fn formulate(model:&StructureModel,original:&str,catalog:&[Value],memory:u64,c:&AtomicBool)->Result<Value>{
    formulate_with_semantic(model,None,original,catalog,memory,c)
}
fn annotate(model:&StructureModel,semantic:Option<&SemanticGraphModel>,text:&str,graph:&Value,memory:u64,c:&AtomicBool)->Result<Value>{
    if let Some(semantic)=semantic{discourse::annotate_document(semantic,model,text,graph,memory,c)}else{Ok(Value::Null)}
}
fn analyze_text(model:&StructureModel,boundary:Option<&BoundaryModel>,original:&str,memory:u64,c:&AtomicBool)->Result<Value>{
    if let Some(boundary)=boundary{discourse::analyze_document(model,boundary,original,memory,c)}else{analyze(model,original,memory,c)}
}
pub fn formulate_with_semantic(model:&StructureModel,semantic:Option<&SemanticGraphModel>,original:&str,catalog:&[Value],memory:u64,c:&AtomicBool)->Result<Value>{
    formulate_document(model,semantic,None,original,catalog,memory,c)
}
pub fn formulate_document(model:&StructureModel,semantic:Option<&SemanticGraphModel>,boundary:Option<&BoundaryModel>,original:&str,catalog:&[Value],memory:u64,c:&AtomicBool)->Result<Value>{
    let graph=analyze_text(model,boundary,original,memory,c)?;let semantics=annotate(model,semantic,original,&graph,memory,c)?;let parsed=clauses(&graph,&semantics)?;
    if parsed.is_empty(){return Err("E_OBJECTIVE: no clause structure".into());}
    let mut source_contract=obligation_contract(model,original,&graph,&semantics,&parsed);structural_alternatives(model,original,&graph,&mut source_contract,memory,None,c)?;
    discourse::enrich_original_request_scope(model,&graph,original,&mut source_contract,memory,c)?;
    let mut ids=BTreeSet::new();let mut descriptors=vec![];
    for row in catalog{cancelled(c)?;let id=row["id"].as_str().ok_or("E_OBJECTIVE: registered capability identity")?;if !ids.insert(id){return Err("E_OBJECTIVE: duplicate capability identity".into());}descriptors.push(descriptor(model,semantic,boundary,row,memory,c)?);}
    if descriptors.is_empty(){return Ok(json!({"schema":"asterion.control.objective-understanding/1","modelRevision":model.revision,"structure":graph,"semanticGraph":semantics,"sourceObligationContract":source_contract,"hypotheses":[],"originalObjective":original,"meaningEstablished":false,"externalEffectsAuthorized":false}));}
    // Main objective and conjoined directive clauses are selected using the
    // model's observed dependency graph, not by recognizing English commands.
    // Embedded causal, condition and temporal clauses remain exact evidence
    // and may later become prerequisites; they cannot be silently dropped.
    let mut primary=BTreeSet::new();for cl in &parsed{if !cl.constraint&&(cl.parent==0||cl.relation.split(':').next()==Some("conj")){primary.insert(cl.head_id);}}
    // A predicted syntactic attachment is not a proved scope. Coordinated
    // branches can attach to the wrong head, particularly when a directive
    // contains an embedded question. Keep all coordinated objective
    // candidates instead of silently excluding a potentially intended task.
    let mut scope_candidates=vec![];
    for cl in &parsed{let objective_root=parsed.iter().find(|root|root.parent==0&&root.sentence==cl.sentence).map(|root|root.head_id);if cl.relation.split(':').next()==Some("conj")&&Some(cl.parent)!=objective_root{
        scope_candidates.push(json!({"clause":cl.head_id,"predictedParent":cl.parent,"alternativeObjectiveRoot":objective_root,"sourceSpans":cl.spans,"constructionHypotheses":cl.scope,"scopeEstablished":false}));
    }}
    let mut hypotheses=vec![];
    for d in &descriptors{
        cancelled(c)?;let mut coverage=vec![];let mut sum=0.;let mut weights=0.;let mut primary_matches=0usize;
        for cl in &parsed{let main=primary.contains(&cl.head_id);let weight=if cl.constraint{0.0}else if main{2.0}else{0.5};let mut best=(0.,Value::Null);
            for candidate in &d.frames{let (score,evidence)=frame_match(model,cl,candidate);if score>best.0{best=(score,evidence);}}
            sum+=weight*best.0;weights+=weight;if main&&best.0>0.0{primary_matches+=1;}
            coverage.push(json!({"clause":cl.head_id,"predicate":cl.head.word,"relation":cl.relation,"parent":cl.parent,"primary":main,"directiveMorphology":cl.directive,"negativeDirectiveConstraint":cl.constraint,"sentence":cl.sentence,"semanticScopeHypothesis":cl.scope,"predicateConceptHypothesis":cl.head.semantic["lexicalConcept"],"sourceSpans":cl.spans,"matchScore":best.0,"evidence":best.1}));
        }
        let mut inputs=serde_json::Map::new();let mut missing=vec![];for field in d.raw["inputFields"].as_array().unwrap(){let field=field.as_str().unwrap();
            // A registered free-text objective is intentionally not rebuilt
            // from selected keywords: the original request is passed intact.
            let original_role=d.raw["argumentContracts"].as_array().into_iter().flatten().any(|contract|contract["name"]==field&&contract["role"]=="original-user-objective");
            if original_role||d.raw["argumentContracts"].is_null()&&field=="objective"{inputs.insert(field.into(),json!(original));}else{missing.push(field.to_owned());}}
        hypotheses.push(json!({"capability":d.raw["id"],"title":d.raw["title"],"sourceKind":d.raw["sourceKind"],"candidateInputs":inputs,"missingInputs":missing,
            "score":sum/weights.max(1.0),"primaryClauseCoverage":primary_matches,"clauseEvidence":coverage,"includesCapabilities":d.raw["includesCapabilities"],"readyForReview":!primary.is_empty()&&!inputs.is_empty()&&missing.is_empty(),"originalObjectivePreserved":true,"meaningEstablished":false,"executionAuthorized":false,"publicationAuthorized":false}));
    }
    hypotheses.sort_by(|a,b|b["score"].as_f64().unwrap_or(0.).total_cmp(&a["score"].as_f64().unwrap_or(0.)).then(a["capability"].as_str().cmp(&b["capability"].as_str())));
    // Form a candidate workflow using capability ownership/coverage declared
    // by the host, never by a substring in the owner's prose. Subsuming
    // operations can cover several clauses without duplicating an engine.
    let mut clause_choices=Vec::new();
    for &head in &primary{
        let choice=hypotheses.iter().filter(|h|h["readyForReview"]==true).filter_map(|h|h["clauseEvidence"].as_array()?.iter().find(|row|row["clause"].as_u64()==Some(head as u64)).map(|row|(h,row)))
            .max_by(|a,b|a.1["matchScore"].as_f64().unwrap_or(0.).total_cmp(&b.1["matchScore"].as_f64().unwrap_or(0.)));
        if let Some((candidate,evidence))=choice{clause_choices.push(json!({"clause":head,"capability":candidate["capability"],"matchScore":evidence["matchScore"],"sourceSpans":evidence["sourceSpans"]}));}
    }
    let needed=clause_choices.iter().filter_map(|row|row["capability"].as_str()).collect::<BTreeSet<_>>();
    let subsuming=hypotheses.iter().filter(|h|h["readyForReview"]==true).find(|h|{
        let Some(id)=h["capability"].as_str()else{return false;};!needed.is_empty()&&needed.iter().all(|required|*required==id||h["includesCapabilities"].as_array().into_iter().flatten().any(|item|item.as_str()==Some(*required)))
    });
    let workflow=if let Some(h)=subsuming{json!({"kind":"consolidated-capability-hypothesis","capability":h["capability"],"candidateInputs":h["candidateInputs"],"coveredClauses":clause_choices,"sourceObjectivePreserved":true,"orderingVerified":false,"ownerMeaningConfirmationRequired":true})}
        else{json!({"kind":"multi-clause-capability-hypothesis","clauses":clause_choices,"sourceObjectivePreserved":true,"orderingVerified":false,"ownerMeaningConfirmationRequired":true})};
    // Candidate retrieval is not evidence that the owner intended the highest
    // scoring operation. The host can request clarification or confirmation.
    Ok(json!({"schema":"asterion.control.objective-understanding/1","modelRevision":model.revision,"semanticRevision":model.semantic.as_ref().map(|space|&space.revision),"originalObjective":original,"originalSha256":hash(original.as_bytes()),
        "structure":graph,"semanticGraph":semantics,"sourceObligationContract":source_contract,"primaryClauses":primary,"constraintClauses":parsed.iter().filter(|cl|cl.constraint).map(|cl|cl.head_id).collect::<Vec<_>>(),"coordinationScopeAlternatives":scope_candidates,"hypotheses":hypotheses,"workflowHypothesis":workflow,"unresolvedSemanticContentPreserved":true,"meaningEstablished":false,"candidateSelectionRequired":true,"externalEffectsAuthorized":false,"generalIntelligenceQualified":false}))
}
