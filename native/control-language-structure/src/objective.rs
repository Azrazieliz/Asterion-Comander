//! General objective formulation from a learned dependency graph and the
//! source-grounded descriptor inventory supplied by the owning application.
//! No capability name or specific task wording is baked into the interpreter.
//! Every proposed binding retains the complete original objective, including
//! unresolved modifiers, and grants no effect authority.
use super::{analyze,hash,StructureModel,Result,cancelled};
use serde_json::{json,Value};
use std::{collections::BTreeSet,sync::atomic::AtomicBool};
#[derive(Clone,Debug)]
struct Term{word:String,role:String,pos:String,span:Value}
#[derive(Clone,Debug)]
struct Clause{head:Term,terms:Vec<Term>,parent:usize,head_id:usize,relation:String,directive:bool,spans:Value}
fn term(nodes:&[Value],id:usize,role:&str)->Option<Term>{let n=nodes.get(id.checked_sub(1)?)?;Some(Term{word:n["surface"].as_str()?.to_owned(),role:role.to_owned(),pos:n["partOfSpeech"].as_str()?.to_owned(),span:n["byteSpan"].clone()})}
fn content(term:&Term)->bool{matches!(term.pos.as_str(),"NOUN"|"PROPN"|"VERB"|"ADJ"|"ADV"|"PRON"|"NUM"|"X")}
fn clauses(graph:&Value)->Result<Vec<Clause>>{
    let nodes=graph["tokens"].as_array().ok_or("E_OBJECTIVE: original token graph")?;let frames=graph["frames"].as_array().ok_or("E_OBJECTIVE: original clause graph")?;
    let mut result=vec![];
    for frame in frames{let head_id=frame["head"].as_u64().and_then(|v|usize::try_from(v).ok()).ok_or("E_OBJECTIVE: clause head")?;
        let head=term(nodes,head_id,"predicate").ok_or("E_OBJECTIVE: predicate span")?;let mut terms=vec![];let mut seen=BTreeSet::new();
        for arg in frame["arguments"].as_array().ok_or("E_OBJECTIVE: argument graph")?{let role=arg["relation"].as_str().ok_or("E_OBJECTIVE: observed dependency role")?;
            for id in arg["tokens"].as_array().into_iter().flatten().filter_map(Value::as_u64).filter_map(|v|usize::try_from(v).ok()){
                if seen.insert(id){if let Some(token)=term(nodes,id,role){if content(&token){terms.push(token);}}}
            }}
        result.push(Clause{head,terms,parent:frame["parent"].as_u64().unwrap_or(0)as usize,head_id,relation:frame["parentRelation"].as_str().unwrap_or("").to_owned(),directive:frame["directiveMorphology"]==true,spans:frame["sourceSpans"].clone()});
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
fn frame_match(model:&StructureModel,objective:&Clause,descriptor:&Clause)->(f64,Value){
    let(pred,pred_basis)=similarity(model,&objective.head.word,&descriptor.head.word);
    let mut support=vec![json!({"objectiveSpan":objective.head.span,"descriptorTerm":descriptor.head.word,"score":pred,"basis":pred_basis,"role":"predicate"})];
    let mut argument=0.;let mut count=0.;let mut core_best=0f64;
    for t in &objective.terms{let mut best=(0.,None::<(&Term,&str)>);
        for d in &descriptor.terms{let(score,basis)=similarity(model,&t.word,&d.word);let role_factor=if t.role.split(':').next()==d.role.split(':').next(){1.0}else{0.87};let score=score*role_factor;
            if score>best.0{best=(score,Some((d,basis)));}}
        if let Some((matched,basis))=best.1{if best.0>0.0{support.push(json!({"objectiveSpan":t.span,"objectiveRole":t.role,"descriptorTerm":matched.word,"descriptorRole":matched.role,"score":best.0,"basis":basis}));}}
        let core=matches!(t.role.split(':').next().unwrap_or(""),"obj"|"iobj"|"nsubj"|"csubj");
        let weight=if core{2.0}else{0.4};argument+=weight*best.0;count+=weight;
        if core{core_best=core_best.max(best.0);}
    }
    let arguments=if count==0.0{0.0}else{(argument/count+core_best)*0.5};
    (0.58*pred+0.42*arguments,json!(support))
}
#[derive(Clone)]
struct Descriptor{raw:Value,frames:Vec<Clause>}
fn descriptor(model:&StructureModel,row:&Value,memory:u64,c:&AtomicBool)->Result<Descriptor>{
    let id=row["id"].as_str().filter(|s|!s.is_empty()).ok_or("E_OBJECTIVE: registered capability ID")?;
    let title=row["title"].as_str().filter(|s|!s.trim().is_empty()).ok_or("E_OBJECTIVE: actual capability title")?;
    let body=row["description"].as_str().filter(|s|!s.trim().is_empty()).ok_or("E_OBJECTIVE: actual capability description")?;
    let fields=row["inputFields"].as_array().ok_or("E_OBJECTIVE: typed capability arguments")?;
    if fields.iter().any(|v|v.as_str().is_none_or(str::is_empty)){return Err("E_OBJECTIVE: invalid owned capability field".into());}
    // The catalog is descriptive evidence. It does not grant permission to
    // execute even a capability that the owning host marks as pure.
    let mut frames=clauses(&analyze(model,title,memory,c)?)?;frames.extend(clauses(&analyze(model,body,memory,c)?)?);
    if frames.is_empty(){return Err(format!("E_OBJECTIVE: no structure in registered capability {id}"));}Ok(Descriptor{raw:row.clone(),frames})
}
/// Formulate a practical objective graph over an extensible, actual capability
/// catalog. Candidate arguments are original source text, never invented
/// repository revisions, paths, or effect permissions.
pub fn formulate(model:&StructureModel,original:&str,catalog:&[Value],memory:u64,c:&AtomicBool)->Result<Value>{
    let graph=analyze(model,original,memory,c)?;let parsed=clauses(&graph)?;
    if parsed.is_empty(){return Err("E_OBJECTIVE: no clause structure".into());}
    let mut ids=BTreeSet::new();let mut descriptors=vec![];
    for row in catalog{cancelled(c)?;let id=row["id"].as_str().ok_or("E_OBJECTIVE: registered capability identity")?;if !ids.insert(id){return Err("E_OBJECTIVE: duplicate capability identity".into());}descriptors.push(descriptor(model,row,memory,c)?);}
    if descriptors.is_empty(){return Ok(json!({"schema":"asterion.control.objective-understanding/1","modelRevision":model.revision,"structure":graph,"hypotheses":[],"originalObjective":original,"meaningEstablished":false,"externalEffectsAuthorized":false}));}
    // Main objective and conjoined directive clauses are selected using the
    // model's observed dependency graph, not by recognizing English commands.
    // Embedded causal, condition and temporal clauses remain exact evidence
    // and may later become prerequisites; they cannot be silently dropped.
    let mut primary=BTreeSet::new();for cl in &parsed{if cl.parent==0||cl.relation.split(':').next()==Some("conj"){primary.insert(cl.head_id);}}
    let mut hypotheses=vec![];
    for d in &descriptors{
        cancelled(c)?;let mut coverage=vec![];let mut sum=0.;let mut weights=0.;let mut primary_matches=0usize;
        for cl in &parsed{let main=primary.contains(&cl.head_id);let weight=if main{2.0}else{0.5};let mut best=(0.,Value::Null);
            for candidate in &d.frames{let (score,evidence)=frame_match(model,cl,candidate);if score>best.0{best=(score,evidence);}}
            sum+=weight*best.0;weights+=weight;if main&&best.0>0.0{primary_matches+=1;}
            coverage.push(json!({"clause":cl.head_id,"predicate":cl.head.word,"relation":cl.relation,"parent":cl.parent,"primary":main,"directiveMorphology":cl.directive,"sourceSpans":cl.spans,"matchScore":best.0,"evidence":best.1}));
        }
        let mut inputs=serde_json::Map::new();let mut missing=vec![];for field in d.raw["inputFields"].as_array().unwrap(){let field=field.as_str().unwrap();
            // A registered free-text objective is intentionally not rebuilt
            // from selected keywords: the original request is passed intact.
            let original_role=d.raw["argumentContracts"].as_array().into_iter().flatten().any(|contract|contract["name"]==field&&contract["role"]=="original-user-objective");
            if original_role||d.raw["argumentContracts"].is_null()&&field=="objective"{inputs.insert(field.into(),json!(original));}else{missing.push(field.to_owned());}}
        hypotheses.push(json!({"capability":d.raw["id"],"title":d.raw["title"],"sourceKind":d.raw["sourceKind"],"candidateInputs":inputs,"missingInputs":missing,
            "score":sum/weights.max(1.0),"primaryClauseCoverage":primary_matches,"clauseEvidence":coverage,"includesCapabilities":d.raw["includesCapabilities"],"readyForReview":!inputs.is_empty()&&missing.is_empty(),"originalObjectivePreserved":true,"meaningEstablished":false,"executionAuthorized":false,"publicationAuthorized":false}));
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
        "structure":graph,"primaryClauses":primary,"hypotheses":hypotheses,"workflowHypothesis":workflow,"unresolvedSemanticContentPreserved":true,"meaningEstablished":false,"candidateSelectionRequired":true,"externalEffectsAuthorized":false,"generalIntelligenceQualified":false}))
}
