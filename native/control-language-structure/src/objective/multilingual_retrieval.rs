//! Match the original foreign obligation graph against independently read
//! capability descriptions. The shared concept evidence is lexical ILI
//! identity, not a literal translation, role equivalence or selected intent.
use super::*;
use crate::interlingual_bank;
type Senses=BTreeMap<String,Value>;
fn pos(t:&Term)->Option<(&'static str,&'static str)>{
    match t.pos.as_str(){"VERB"|"AUX"=>Some(("VERB","v")),"NOUN"|"PROPN"=>Some(("NOUN","n")),
        "ADJ"=>Some(("ADJ","a")),"ADV"=>Some(("ADV","r")),_=>None}
}
fn forms(model:&StructureModel,t:&Term)->BTreeSet<String>{
    let mut out=BTreeSet::from([t.word.to_lowercase()]);
    if let Some(space)=&model.semantic{out.extend(space.lemmas(&t.word));}
    out
}
struct Lexical<'a>{
    foreign:&'a StructureModel,english:&'a StructureModel,
    inter:interlingual_bank::Bank,
    foreign_cache:BTreeMap<(String,String),Senses>,english_cache:BTreeMap<(String,String),Senses>,
    remaining_cache:u64,
}
impl<'a> Lexical<'a>{
    fn new(foreign:&'a StructureModel,english:&'a StructureModel,memory:u64)->Self{
        Self{foreign,english,inter:interlingual_bank::Bank::new(memory.saturating_mul(7)/8),
            foreign_cache:BTreeMap::new(),english_cache:BTreeMap::new(),remaining_cache:memory/8}
    }
    fn foreign(&mut self,t:&Term,c:&AtomicBool)->Result<Senses>{
        let Some((role,_))=pos(t)else{return Ok(BTreeMap::new());};
        let key=(t.word.clone(),role.into());
        if let Some(v)=self.foreign_cache.get(&key){return Ok(v.clone());}
        let mut out=Senses::new();
        for form in forms(self.foreign,t){
            cancelled(c)?;
            for row in self.inter.english_senses(&self.foreign.language,&form,Some(role),c)?{
                if row["exactSharedOriginalIli"]!=true{continue;}
                let(Some(id),Some(ili))=(row["englishSourceSynset"].as_str(),row["ili"].as_str())else{continue;};
                let entry=out.entry(id.to_owned()).or_insert_with(||json!({"actualSharedOriginalIli":ili,"foreignLemmaWitnesses":[]}));
                // Preserve original distinct source senses and their exact
                // record identities in a compact, reproducible witness.
                let proof=json!({"candidateOriginalLemma":form,"actualSourceLexicalRecordDigest":hash(row.to_string().as_bytes()),
                    "actualForeignOriginalRowsDigest":hash(row["foreignSourceRows"].to_string().as_bytes()),
                    "actualEnglishOriginalConceptDigest":hash(row["englishOriginalConcept"].to_string().as_bytes())});
                if let Some(rows)=entry["foreignLemmaWitnesses"].as_array_mut(){if !rows.contains(&proof){rows.push(proof);}}
            }
        }
        let cost=serde_json::to_vec(&out).map_err(|e|e.to_string())?.len()as u64*3;
        if cost<=self.remaining_cache{self.remaining_cache-=cost;self.foreign_cache.insert(key,out.clone());}
        Ok(out)
    }
    fn english(&mut self,t:&Term,c:&AtomicBool)->Result<Senses>{
        let Some((_,role))=pos(t)else{return Ok(BTreeMap::new());};
        let key=(t.word.clone(),role.into());
        if let Some(v)=self.english_cache.get(&key){return Ok(v.clone());}
        let mut out=Senses::new();
        for form in forms(self.english,t){
            cancelled(c)?;
            for(id,ordinal)in self.inter.english_original_candidate_ids(&form,role,c)?{
                let entry=out.entry(id).or_insert_with(||json!([]));
                let proof=json!({"actualEnglishOriginalLemma":form,"originalSenseOrdinal":ordinal});
                if let Some(rows)=entry.as_array_mut(){if !rows.contains(&proof){rows.push(proof);}}
            }
        }
        let cost=serde_json::to_vec(&out).map_err(|e|e.to_string())?.len()as u64*3;
        if cost<=self.remaining_cache{self.remaining_cache-=cost;self.english_cache.insert(key,out.clone());}
        Ok(out)
    }
    fn pair(&mut self,a:&Term,b:&Term,c:&AtomicBool)->Result<(f64,Value)>{
        if pos(a)!=pos(b)||pos(a).is_none(){return Ok((0.,Value::Null));}
        let left=self.foreign(a,c)?;let right=self.english(b,c)?;
        let shared=left.iter().filter_map(|(id,foreign)|right.get(id).map(|english|json!({
            "actualSharedCanonicalSourceSynset":id,"originalForeignLexicalEvidence":foreign,
            "originalEnglishLexicalEvidence":english,"roleMeaningEstablished":false}))).collect::<Vec<_>>();
        if shared.is_empty(){return Ok((0.,Value::Null));}
        // Count actual competing original source senses rather than pretending
        // a single lexical intersection disambiguates a polysemous term.
        let ambiguity=left.len().max(right.len()).max(1)as f64;
        let score=(0.68+0.32*(shared.len()as f64/ambiguity)).min(1.0);
        Ok((score,json!({"objectiveSpan":a.span,"originalObjectiveTerm":a.word,"objectiveRole":a.role,
            "descriptorTerm":b.word,"descriptorRole":b.role,"actualSharedOriginalConceptAlternatives":shared,
            "actualForeignOriginalSenseCount":left.len(),"actualDescriptorOriginalSenseCount":right.len(),
            "actualOriginalLexicalIdentityNotContextualMeaning":true,"roleEquivalenceEstablished":false})))
    }
}
fn frame(lex:&mut Lexical<'_>,a:&Clause,b:&Clause,c:&AtomicBool)->Result<(f64,Value)>{
    let (predicate,head)=lex.pair(&a.head,&b.head,c)?;
    let mut evidence=Vec::new();if predicate>0.0{evidence.push(head);}
    let mut argument=0.;let mut weight=0.;
    let mut aligned=BTreeSet::new();
    for term in &a.terms{
        cancelled(c)?;
        let role=term.role.split(':').next().unwrap_or("");
        let core=matches!(role,"obj"|"iobj"|"nsubj"|"csubj");
        let w=if core{2.0}else{0.4};weight+=w;
        let mut best=0.;let mut variants=Vec::new();
        for desc in &b.terms{
            if role!=desc.role.split(':').next().unwrap_or(""){continue;}
            let(score,proof)=lex.pair(term,desc,c)?;
            if score>best{best=score;variants.clear();}
            if score>0.&&score==best{variants.push(proof);}
        }
        if best>0.{argument+=w*best;if core{aligned.insert(role.to_owned());}
            evidence.push(json!({"objectiveSpan":term.span,"actualCompetingSameStructuralRoleCandidates":variants}));}
    }
    let score=0.64*predicate+0.36*if weight>0.{argument/weight}else{0.};
    Ok((score,json!({"actualOriginalConceptAndRoleWitnesses":evidence,"actualPredicateSourceConceptOverlap":predicate,
        "actualAlignedCoreRoleKinds":aligned,"actualArgumentOrientationEstablished":false,"actualRoleMeaningEstablished":false})))
}
/// A renewable page over the exact ordered current descriptor inventory.
/// The caller keeps the original graph and prior positive hypotheses, so a
/// later grant never repeats the original request parse just to continue
/// acquiring an unfamiliar capability. No owner effect is implied.
pub fn page(foreign:&StructureModel,english:&StructureModel,boundary:Option<&BoundaryModel>,original:&str,graph:&Value,
    catalog:&[Value],start:usize,work:u64,memory:u64,c:&AtomicBool)->Result<Value>{
    if foreign.language=="en"||english.language!="en"||work==0||start>catalog.len(){
        return Err("E_SCOPE: original multilingual capability search".into());
    }
    let parsed=clauses(graph,&Value::Null)?;
    let primary=parsed.iter().filter(|cl|!cl.constraint&&(cl.parent==0||cl.relation.split(':').next()==Some("conj"))).map(|cl|cl.head_id).collect::<BTreeSet<_>>();
    let mut lexical=Lexical::new(foreign,english,memory/2);
    let mut hypotheses=Vec::new();let mut offset=start;let mut spent=0u64;let mut retained=0u64;
    let mut deferred=Value::Null;
    while let Some(row)=catalog.get(offset){
        cancelled(c)?;
        let extent=row["title"].as_str().map_or(0,str::len).saturating_add(row["description"].as_str().map_or(0,str::len))as u64;
        let cost=extent.max(1).saturating_mul(parsed.len().max(1)as u64);
        if offset>start&&spent.saturating_add(cost)>work{break;}
        let result=descriptor(english,None,boundary,row,memory/3,c);
        let desc=match result{
            Ok(v)=>v,
            Err(e)if e.starts_with("E_RESOURCE")=>{deferred=json!({"reason":"descriptor-structural-memory","detail":e,"actualUnprocessedDescriptorIndex":offset});break;},
            Err(e)if e.starts_with("E_OBJECTIVE: no structure")=>{offset+=1;spent=spent.saturating_add(cost);continue;},
            Err(e)=>return Err(e)
        };
        let mut coverage=Vec::new();let mut weighted=0.0f64;let mut weights=0.0f64;let mut matched=0usize;
        let evaluated=(||->Result<()>{
            for clause in &parsed{
                cancelled(c)?;
                let main=primary.contains(&clause.head_id);let weight=if clause.constraint{0.}else if main{2.}else{0.5};
                let mut best=0.;let mut alternatives=Vec::new();
                for candidate in &desc.frames{
                    let(score,proof)=frame(&mut lexical,clause,candidate,c)?;
                    if score>best{best=score;alternatives.clear();}
                    if score>0.&&score==best{alternatives.push(proof);}
                }
                weighted+=weight*best;weights+=weight;
                if main&&alternatives.iter().any(|r|r["actualPredicateSourceConceptOverlap"].as_f64().unwrap_or(0.)>0.){matched+=1;}
                coverage.push(json!({"clause":clause.head_id,"predicate":clause.head.word,"relation":clause.relation,
                    "primary":main,"negativeDirectiveConstraint":clause.constraint,"sourceSpans":clause.spans,
                    "matchScore":best,"actualCompetingOriginalConceptFrameReadings":alternatives}));
            }Ok(())
        })();
        if let Err(e)=evaluated{
            if e.starts_with("E_RESOURCE"){deferred=json!({"reason":"original-lexical-source-memory","detail":e,"actualUnprocessedDescriptorIndex":offset});break;}
            return Err(e);
        }
        if matched>0{
            let mut inputs=serde_json::Map::new();let mut missing=Vec::new();
            for f in desc.raw["inputFields"].as_array().into_iter().flatten().filter_map(Value::as_str){
                let original_role=desc.raw["argumentContracts"].as_array().into_iter().flatten().any(|r|r["name"]==f&&r["role"]=="original-user-objective");
                if original_role||desc.raw["argumentContracts"].is_null()&&f=="objective"{inputs.insert(f.into(),json!(original));}
                else{missing.push(f.to_owned());}
            }
            let hypothesis=json!({"capability":desc.raw["id"],"title":desc.raw["title"],"sourceKind":desc.raw["sourceKind"],
                "actualOriginalCapabilityDescriptorDigest":hash(desc.raw.to_string().as_bytes()),
                "candidateInputs":inputs,"missingInputs":missing,"score":weighted/weights.max(1.0),
                "primaryClauseCoverage":matched,"clauseEvidence":coverage,"includesCapabilities":desc.raw["includesCapabilities"],
                "readyForReview":matched>0&&!inputs.is_empty()&&missing.is_empty(),"originalObjectivePreserved":true,
                "meaningEstablished":false,"executionAuthorized":false,"publicationAuthorized":false});
            let bytes=serde_json::to_vec(&hypothesis).map_err(|e|e.to_string())?.len()as u64*3;
            if retained.saturating_add(bytes)>memory/6{deferred=json!({"reason":"positive-source-hypothesis-memory","actualUnprocessedDescriptorIndex":offset,"minimumAdditionalBytes":bytes});break;}
            retained+=bytes;hypotheses.push(hypothesis);
        }
        offset+=1;spent=spent.saturating_add(cost);
        if spent>=work{break;}
    }
    Ok(json!({"nextDescriptor":offset,"complete":offset==catalog.len(),"actualSourceDescriptorWorkExtent":spent,
        "hypotheses":hypotheses,"deferred":deferred,"actualOriginalForeignStructureRevision":foreign.revision,
        "actualOriginalEnglishDescriptorStructureRevision":english.revision,"actualOriginalSourceLanguage":foreign.language,
        "actualNoTranslatedObjectiveSubstitution":true,"actualMeaningNotEstablishedByLexicalOverlap":true,"externalEffectsAuthorized":false}))
}
