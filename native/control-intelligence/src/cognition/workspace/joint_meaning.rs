//! Source-grounded joint semantic hypotheses resolve a previously unparsed
//! ordinary question only after the owner confirms the candidate reading.
//! Never represent confirmation as independent original surface replay,
//! acquired competence, or new fact authority.
use super::*;
#[path="joint_meaning/transported_frame.rs"] mod transported_frame;
pub(super) fn transported_frame_proposals(s:&Interaction,source:&BTreeMap<String,Value>,program:&Value,target_lemma:&str,lexical:&Value,operator:&Value,grant:&Value,c:&AtomicBool)->Result<(Vec<Value>,u64,bool),String>{transported_frame::proposals(s,source,program,target_lemma,lexical,operator,grant,c)}
const FIELD:&str="pendingSourceSemanticHypothesis";
const SCHEMA:&str="asterion.control.source-semantic-clarification/1";
/// Retain owner-authored source and distinct confirmation as source
/// evidence, not an exact-text interpretation table. The existing native
/// context model can fit transferable patterns from eligible rows.
#[derive(Clone,Debug,Default,Serialize,Deserialize)]
#[serde(rename_all="camelCase")]
pub(super) struct Feedback{
    observations:BTreeMap<String,Value>,
    #[serde(default,skip_serializing_if="Vec::is_empty")] order:Vec<String>,
    #[serde(default,skip_serializing_if="Option::is_none")] candidate:Option<control_language_structure::meaning::Bank>,
    #[serde(default,skip_serializing_if="String::is_empty")] candidate_model_revision:String,
    #[serde(default,skip_serializing_if="Option::is_none")] previous_candidate:Option<control_language_structure::meaning::Bank>,
    #[serde(default,skip_serializing_if="String::is_empty")] previous_model_revision:String,
    #[serde(default,skip_serializing_if="Value::is_null")] assessment:Value,
    #[serde(default)] assessed_distinct:usize,
    #[serde(default)] pending_source_fit:bool,
    #[serde(default,skip_serializing_if="BTreeMap::is_empty")] deferred_open_graphs:BTreeMap<String,Value>,
}
impl Feedback{
    pub(super) fn is_empty(&self)->bool{self.observations.is_empty()&&self.deferred_open_graphs.is_empty()}
    pub(super) fn admitted(&self)->BTreeSet<String>{self.observations.values().flat_map(|row|[&row["originalSource"],&row["confirmationSource"],&row["context"]["source"]]).filter_map(Value::as_str).filter(|id|registered_utterance(id)).map(str::to_owned).collect()}
    pub(super) fn active_independent_bank(&self,revision:&Value)->bool{self.active_bank(revision).is_some()}
    fn active_bank(&self,revision:&Value)->Option<&control_language_structure::meaning::Bank>{
        self.candidate.as_ref().filter(|bank|revision.as_str()==Some(self.candidate_model_revision.as_str())&&bank.independent_selection["independentTransferPassed"]==true)
    }
    fn eligible(&self,revision:&Value)->Vec<Value>{
        let mut seen=BTreeSet::new();let mut authored=BTreeSet::new();
        self.order.iter().filter_map(|id|self.observations.get(id)).filter(|row|{
            if row["languageModelRevision"]!=*revision{return false;}
            let(Some(original),Some(source),Some(confirmation))=(row["originalSha256"].as_str(),row["originalSource"].as_str(),row["confirmationSource"].as_str())else{return false;};
            if source==confirmation||seen.contains(original)||authored.contains(source)||authored.contains(confirmation){return false;}
            seen.insert(original.to_owned());authored.insert(source.to_owned());authored.insert(confirmation.to_owned());true
        }).cloned().collect()
    }
    pub(super) fn sources(&self)->impl Iterator<Item=String>+'_{
        self.observations.values().flat_map(|row|[&row["originalSource"],&row["confirmationSource"],&row["context"]["source"]])
        .chain(self.deferred_open_graphs.values().flat_map(|row|[&row["body"]["originalSource"],&row["body"]["confirmationSource"]].into_iter().chain(row["body"]["actualOriginalSourceDependencies"].as_array().into_iter().flatten())))
        .filter_map(Value::as_str).filter(|id|registered_utterance(id)).map(str::to_owned)
    }
    /// A frame's proof includes lexical and construction evidence, not just
    /// the two owner utterances. Preserve every root needed for requalification.
    pub(super) fn provenance(&self)->BTreeSet<String>{
        let mut roots=self.sources().collect::<BTreeSet<_>>();
        for row in self.observations.values(){
            let proof=&row["hypothesis"];
            roots.extend(row["actualOwnerReviewedIndependentOpenGraph"]["actualOriginalSourceDependencies"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned));
            roots.extend(["sourceRoots","sourceWorks"].into_iter().flat_map(|key|proof[key].as_array().into_iter().flatten()).filter_map(Value::as_str).map(str::to_owned));
            for role in proof["resolvedRoles"].as_array().into_iter().flatten(){
                roots.extend(role["lexicalEvidence"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned));
            }
        }
        roots
    }

}
pub(super) fn clear(s:&mut Interaction){if let Some(row)=s.discourse.as_object_mut(){row.remove(FIELD);}}
pub(super) fn roots(s:&Interaction)->impl Iterator<Item=&str>{
    s.discourse[FIELD]["body"]["sourceDependencies"].as_array().into_iter().flatten().filter_map(Value::as_str)
}
fn admissible(row:&Value)->bool{
    (row["ownerConfirmable"]==true||row["ownerReviewablePartial"]==true)&&row["allRolesBound"]==true&&
        row["independentOriginalSurfaceReplay"]==false&&row["semanticMeaningEstablished"]==false&&row["externalEffectsAuthorized"]==false&&
        row["unrepresentedConstraints"].is_array()&&(semantic_choice::admissible(&row["meaningHypothesis"])||
            (row["meaningHypothesis"]["act"]=="assert"&&row["unrepresentedConstraints"].as_array().is_some_and(Vec::is_empty)&&
                atoms(&row["meaningHypothesis"]).is_ok_and(|rows|!rows.is_empty()&&rows.iter().all(|atom|atom.validate(true).is_ok()))))
}
fn confirmed_predicates(s:&Interaction,surface:&str)->BTreeMap<String,BTreeSet<String>>{
    let mut result=BTreeMap::<String,BTreeSet<String>>::new();let form=surface.to_lowercase();
    for observation in s.learning.source_semantic.observations.values(){
        if observation["ownerMeaningConfirmed"]!=true||observation["languageModelRevision"]!=s.model["revision"]{continue;}
        let (Some(original),Some(source),Some(confirmation))=(observation["originalText"].as_str(),observation["originalSource"].as_str(),observation["confirmationSource"].as_str())else{continue;};
        if source==confirmation||!registered_utterance(source)||!registered_utterance(confirmation)||observation["originalSha256"]!=asterion_store::persistence::hash(original.as_bytes()){continue;}
        for role in observation["hypothesis"]["resolvedRoles"].as_array().into_iter().flatten(){
            if !role["pointer"].as_str().is_some_and(|p|p.starts_with("/atoms/")&&p.ends_with("/predicate")){continue;}
            let (Some(prior),Some(value))=(role["originalSurface"].as_str(),role["value"].as_str())else{continue;};
            if prior.to_lowercase()!=form||role["sourceSpan"][0].as_u64().zip(role["sourceSpan"][1].as_u64()).and_then(|(a,b)|original.get(a as usize..b as usize))!=Some(prior){continue;}
            result.entry(value.to_owned()).or_default().extend([source.to_owned(),confirmation.to_owned()]);
        }
    }result
}
fn evidence_valid(s:&Interaction,reading:&Value)->bool{
    let mut known=s.model["evidence"].as_array().into_iter().flatten().chain(s.model["sourceWorks"].as_array().into_iter().flatten()).filter_map(Value::as_str).map(str::to_owned).collect::<BTreeSet<_>>();known.extend(s.learning.source_semantic.admitted());
    ["sourceRoots","sourceWorks"].iter().all(|key|reading[*key].as_array().is_some_and(|rows|!rows.is_empty()&&rows.iter().all(|root|root.as_str().is_some_and(|root|known.contains(root)))))&&
        reading["resolvedRoles"].as_array().is_some_and(|rows|!rows.is_empty()&&rows.iter().all(|row|{
            match row["basis"].as_str(){
                Some("original-acquired-form"|"original-acquired-lemma"|"learned-lemma-hypothesis"|"learned-morphology-hypothesis")=>row["lexicalEvidence"].as_array().is_some_and(|roots|!roots.is_empty()&&roots.iter().all(|root|root.as_str().is_some_and(|root|known.contains(root)))),
                Some("source-predicate-lemma-hypothesis"|"source-predicate-synset-hypothesis")=>{
                    // The current source (or the authenticated pending original
                    // from the immediately preceding clarification) supplies
                    // the observed lexical form, not a pre-established fact.
                    let pending=&s.discourse[FIELD]["body"];
                    let lexical=&row["lexicalEvidence"];
                    let (source,original)=if lexical==&json!([s.source]){(s.source.as_str(),s.text.as_str())}
                        else{let(Some(source),Some(original))=(pending["originalSource"].as_str(),pending["originalText"].as_str())else{return false;};
                            if pending["originalUtteranceSha256"]!=asterion_store::persistence::hash(original.as_bytes())||lexical!=&json!([source]){return false;}(source,original)};
                    let Some(span)=row["sourceSpan"].as_array().filter(|v|v.len()==2)else{return false;};
                    let (Some(a),Some(b))=(span[0].as_u64().and_then(|v|usize::try_from(v).ok()),span[1].as_u64().and_then(|v|usize::try_from(v).ok()))else{return false;};
                    let exact=(registered_utterance(source)||source.starts_with("transient:"))&&original.get(a..b).is_some_and(|text|row["originalSurface"]==text)&&
                        row["value"].as_str().is_some_and(|value|!value.is_empty()&&value.chars().all(char::is_alphabetic))&&row["pointer"].as_str().is_some_and(|p|p.ends_with("/predicate"));
                    exact&&(row["basis"]!="source-predicate-synset-hypothesis"||lexical_relation_valid(row))
                },
                Some("owner-confirmed-predicate")=>{
                    let (Some(surface),Some(value))=(row["originalSurface"].as_str(),row["value"].as_str())else{return false;};
                    confirmed_predicates(s,surface).get(value).is_some_and(|roots|json!(roots)==row["lexicalEvidence"])
                },
                Some("reviewed-source-alias")=>{
                    let Some(surface)=row["originalSurface"].as_str()else{return false;};
                    let Ok(Some((target,roots,ids)))=lexical_context::unique_source_alias(s,None,surface)else{return false;};
                    target==row["value"]&&json!(roots)==row["lexicalEvidence"]&&ids.iter().map(String::as_str).collect::<BTreeSet<_>>()==row["aliasFactIds"].as_array().into_iter().flatten().filter_map(Value::as_str).collect::<BTreeSet<_>>()
                },_=>false,
            }
        }))
}
fn lexical_relation_valid(row:&Value)->bool{
    use control_language_structure::lexical_knowledge as lexical;
    let proof=&row["sourceLexicalRelationEvidence"];
    if proof["sourceRoot"]!=lexical::SOURCE_ROOT||proof["originalArchiveSha256"]!=lexical::ORIGINAL_SHA256||proof["originalSurface"]!=row["originalSurface"]||proof["member"]!=row["value"]{return false;}
    let (Some(lemma),Some(member),Some(synset))=(proof["lemma"].as_str(),proof["member"].as_str(),proof["synset"].as_str())else{return false;};
    let Ok(memory)=lexical::minimum_verification_memory()else{return false;};let cancel=AtomicBool::new(false);
    let mut bank=lexical::Bank::new(memory);
    // Synset membership is immutable original corpus evidence, not a claim
    // of contextual equivalence. Owner review remains necessary.
    if !bank.verify_synonym(lemma,member,synset,&cancel).unwrap_or(false){return false;}
    let Some(surface)=row["originalSurface"].as_str()else{return false;};
    if bank.verify_synonym(surface,member,synset,&cancel).unwrap_or(false)||surface.eq_ignore_ascii_case(lemma){return true;}
    // An inflection absent from WordNet's original form inventory must be
    // supported by the pinned original corpus lemma inventory. The objective
    // analysis already admits this native structural component.
    use control_language_structure::embedded;
    if !embedded::loaded(){return false;}
    embedded::model(embedded::required_memory()).ok().and_then(|model|model.semantic.as_ref()).is_some_and(|space|space.lemmas(surface).iter().any(|candidate|candidate==lemma))
}
/// Source aliases are admitted only through the existing lexical-context
/// authority. Search original token-bounded mentions, preserve exact fact
/// roots, and do not invent a lexical form for a similarly spelled entity.
pub(super) fn source_aliases(s:&Interaction,model:&control_language_structure::StructureModel,text:&str,graph:&Value,memory:u64,cancel:&AtomicBool)->Result<Vec<Value>,String>{
    let Some(nodes)=graph["tokens"].as_array()else{return Ok(vec![]);};
    let labels=s.knowledge.bases.iter().filter(|fact|fact.atom.predicate=="alias_of"&&!fact.atom.negative&&!fact.epistemic.conditional()&&fact.valid.contains(s.time))
        .filter_map(|fact|fact.atom.arguments.first().and_then(Value::as_str)).map(str::to_lowercase).collect::<BTreeSet<_>>();
    let max=labels.iter().map(|label|label.len()).max().unwrap_or(0);
    let mut aliases=vec![];let mut lexical_proposal_extent=0u64;
    let mut lexical_bank=control_language_structure::lexical_knowledge::Bank::new(memory/4);
    let mut contextual_bank=control_language_structure::contextual_sense::Bank::new(memory/4);
    let words=nodes.iter().map(|n|n["surface"].as_str().unwrap_or("").to_owned()).collect::<Vec<_>>();
    let mut owned=BTreeSet::<String>::new();
    for entry in s.model["grammar"]["lexemes"].as_array().into_iter().flatten().filter(|v|v["language"]=="en"&&v["category"]=="utterance"){
        if let Some(id)=entry["id"].as_str(){for meaning in s.model["lexicalMeanings"][id].as_array().into_iter().flatten(){
            if let Some(value)=meaning["value"].as_str(){owned.insert(value.to_owned());}}}
    }
    let mut learned=BTreeSet::new();for row in s.learning.source_semantic.observations.values(){if row["ownerMeaningConfirmed"]!=true||row["languageModelRevision"]!=s.model["revision"]{continue;}for role in row["hypothesis"]["resolvedRoles"].as_array().into_iter().flatten(){if role["pointer"].as_str().is_some_and(|p|p.starts_with("/atoms/")&&p.ends_with("/predicate")){if let Some(value)=role["value"].as_str(){learned.insert(value.to_owned());}}}}
    owned.extend(learned.iter().cloned());
    let predicate_heads=graph["frames"].as_array().into_iter().flatten().filter_map(|r|r["head"].as_u64()).collect::<BTreeSet<_>>();
    for node in nodes{if cancel.load(Ordering::Acquire){return Err("E_CANCELLED: current lexical predicate proposals".into());}
        let pos=node["partOfSpeech"].as_str().unwrap_or("");let token_id=node["id"].as_u64().unwrap_or(0);
        // Any actual clause predicate occurrence can carry an acquired
        // concept. Nominal/adjectival predicates remain predicates, never
        // guesses that similarly named entities have the same identity.
        if !matches!(pos,"VERB"|"NOUN"|"ADJ"|"ADV")||node["relation"]!="root"&&!predicate_heads.contains(&token_id){continue;}
        let(Some(a),Some(b),Some(token))=(node["byteSpan"][0].as_u64().and_then(|v|usize::try_from(v).ok()),node["byteSpan"][1].as_u64().and_then(|v|usize::try_from(v).ok()),node["id"].as_u64())else{continue;};
        let Some(surface)=text.get(a..b).filter(|v|!v.is_empty()&&v.chars().all(char::is_alphabetic))else{continue;};
        let Some(target_index)=nodes.iter().position(|row|row["id"].as_u64()==Some(token))else{continue;};
        let confirmed=confirmed_predicates(s,surface);
        if !confirmed.is_empty(){for(value,roots)in confirmed{aliases.push(json!({"kind":"owner-confirmed-predicate","surface":surface,"sourceSpan":[a,b],"sourceTokens":[token],"meaning":value,"sourceRoots":roots,"actualPriorOwnerFormNotCurrentSenseAuthority":true}));}}
        if let Some(space)=&model.semantic{
            let mut candidates=space.lemmas(surface).into_iter().collect::<BTreeSet<_>>();
            // An unobserved inflection may still be a corpus-supported edit
            // of a predicate actually acquired from the owner's original
            // lexical confirmation. It is not accepted as a new form until
            // the owner confirms the reading (or separately assessed edit).
            if !learned.is_empty(){let morphology=control_language_structure::morphology::owned(space,cancel)?;
                for(lemma,_,_)in morphology.infer(surface,&learned,cancel)?{candidates.insert(lemma);}}
            for lemma in &candidates{if pos=="VERB"&&!lemma.is_empty()&&lemma.chars().all(char::is_alphabetic){aliases.push(json!({"kind":"source-predicate-hypothesis","surface":surface,"sourceSpan":[a,b],"sourceTokens":[token],"meaning":lemma,"sourceRoots":[s.source],"lexicalMeaningAcquired":false}));}}
            // Author-owned lexical values may be related to an unfamiliar
            // original verb through an exact human-authored synset. This
            // broadens the hypotheses presented for review but does NOT
            // treat disambiguation or synonymy as an established binding.
            candidates.insert(surface.to_lowercase());let mut proposed=BTreeMap::<String,Vec<Value>>::new();let mut original_inventory=BTreeMap::<String,BTreeSet<String>>::new();let mut contextual_inventory_complete=true;let mut source_inventory_complete=true;
            for lemma in candidates{
                let lookup=match lexical_bank.lookup(&lemma,Some(pos),text,cancel){Ok(v)=>v,Err(e)if e.starts_with("E_RESOURCE")=>{source_inventory_complete=false;continue;},Err(e)=>return Err(e)};
                let mut senses=lookup["senses"].as_array().cloned().unwrap_or_default();
                let ranking=match contextual_bank.rank(&lemma,pos,&words,target_index,cancel){
                    Ok(v)=>v,Err(e)if e.starts_with("E_RESOURCE")=>{contextual_inventory_complete=false;Value::Null},Err(e)=>return Err(e)};
                let ids=senses.iter().filter_map(|r|r["lexicalSense"]["synset"].as_str()).map(str::to_owned).collect::<BTreeSet<_>>();if !ids.is_empty(){original_inventory.insert(lemma.clone(),ids);}
                let ranked=ranking["rankings"].as_array().into_iter().flatten().enumerate().filter_map(|(i,r)|r["synset"].as_str().map(|id|(id,i))).collect::<BTreeMap<_,_>>();
                senses.sort_by_key(|row|row["lexicalSense"]["synset"].as_str().and_then(|id|ranked.get(id).copied()).unwrap_or(usize::MAX));
                for sense in &senses{
                    let (Some(original_lemma),Some(synset))=(sense["lexicalSense"]["lemma"].as_str(),sense["lexicalSense"]["synset"].as_str())else{continue;};
                    for member in sense["originalSynset"]["members"].as_array().into_iter().flatten().filter_map(Value::as_str){
                        let member=member.to_lowercase();if !owned.contains(&member)||!member.chars().all(char::is_alphabetic){continue;}
                        let mut proof=json!({"schema":"asterion.control.original-lexical-synset-hypothesis/1","originalSurface":surface,"lemma":original_lemma,"member":member,"synset":synset,"actualSourcePredicatePartOfSpeech":pos,
                            "sourceRoot":control_language_structure::lexical_knowledge::SOURCE_ROOT,"originalArchiveSha256":control_language_structure::lexical_knowledge::ORIGINAL_SHA256,
                            "originalLexicalFileSha256":sense["originalLexicalFileSha256"],"originalSynsetFileSha256":sense["originalSynsetFileSha256"],
                            "contextScore":sense["contextScore"],"contextualMeaningEstablished":false});
                        if let Some(position)=ranked.get(synset){proof["sourceContextualSense"]=json!({"sourceRoot":ranking["sourceRoot"],"modelSourceSha256":ranking["modelSourceSha256"],"assessmentSha256":ranking["assessmentSha256"],"sourceExpansionAssessmentSha256":ranking["sourceExpansionAssessmentSha256"],
                            "rank":position+1,"originalSenseCount":ranking["rankings"].as_array().map_or(0,Vec::len),"candidate":ranking["rankings"][*position],
                            "independentAggregateImprovement":true,"contextualMeaningEstablished":false});}
                        let rows=proposed.entry(member).or_default();if !rows.iter().any(|r|r["lemma"]==proof["lemma"]&&r["synset"]==proof["synset"]){rows.push(proof);}
                    }
                }
            }
            let complete_senses=original_inventory.values().flatten().cloned().collect::<BTreeSet<_>>();
            let represented=proposed.values().flatten().filter_map(|r|r["synset"].as_str()).map(str::to_owned).collect::<BTreeSet<_>>();
            let unrepresented=complete_senses.difference(&represented).cloned().collect::<BTreeSet<_>>();
            for (member,mut proofs)in proposed{
                // Independent contextual scores order only the original
                // source sense proposals. Retain every original synset
                // with this member and all residual unrepresented senses.
                proofs.sort_by_key(|r|(r["sourceContextualSense"]["rank"].as_u64().unwrap_or(u64::MAX),std::cmp::Reverse(r["contextScore"].as_u64().unwrap_or(0))));
                let Some(mut proof)=proofs.first().cloned()else{continue;};proof["actualAlternativeOriginalSenseProofs"]=json!(proofs);proof["actualCompleteOriginalSourceSenseInventory"]=json!(original_inventory);proof["actualUnrepresentedOriginalSourceSenseIds"]=json!(unrepresented);proof["actualContextualRankingAvailableForAllOriginalLemmas"]=json!(contextual_inventory_complete);proof["actualSourceSenseInventoryComplete"]=json!(source_inventory_complete);
                aliases.push(json!({"kind":"source-predicate-synset-hypothesis","surface":surface,"sourceSpan":[a,b],"sourceTokens":[token],"meaning":member,"sourceRoots":[s.source],"sourceLexicalRelationEvidence":proof,"lexicalMeaningAcquired":false}));
                lexical_proposal_extent=lexical_proposal_extent.saturating_add(crate::cognition::engineering::resident_bytes(aliases.last().expect("proposal appended"))?.saturating_mul(4));if lexical_proposal_extent>memory/2{return Err("E_RESOURCE: complete original source predicate concept alternatives".into());}
            }
        }
    }
    drop(lexical_bank);drop(contextual_bank);
    if labels.is_empty(){return Ok(aliases);}
    let index=semantic::BaseFactIndex::build(&s.knowledge.bases,memory/4,cancel)?;
    for (i,node)in nodes.iter().enumerate(){if cancel.load(Ordering::Acquire){return Err("E_CANCELLED: current source aliases".into());}
        let Some(a)=node["byteSpan"][0].as_u64().map(|n|n as usize)else{continue;};
        for (j,end)in nodes[i..].iter().enumerate(){let Some(b)=end["byteSpan"][1].as_u64().map(|n|n as usize)else{continue;};
            if b.saturating_sub(a)>max.saturating_mul(4){break;}let Some(surface)=text.get(a..b)else{continue;};
            if !labels.contains(&surface.to_lowercase()){continue;}
            if let Some((meaning,roots,ids))=lexical_context::unique_source_alias(s,index.as_ref(),surface)?{
                aliases.push(json!({"surface":surface,"sourceSpan":[a,b],"sourceTokens":nodes[i..=i+j].iter().map(|row|row["id"].clone()).collect::<Vec<_>>(),
                    "meaning":meaning,"sourceRoots":roots,"factIds":ids,"lexicalMeaningAcquired":false,"externalEffectsAuthorized":false}));
            }
        }
    }Ok(aliases)
}
pub(super) fn bank<'a>(s:&'a Interaction,structure:&control_language_structure::StructureModel)->Result<&'a control_language_structure::meaning::Bank,String>{
    if let Some(bank)=s.learning.source_semantic.active_bank(&s.model["revision"]){control_language_structure::meaning::validate_bank(structure,bank)?;Ok(bank)}
    else{control_language_structure::embedded_meaning::bank(structure)}
}
fn valid_frame_revision(s:&Interaction,value:&Value)->bool{
    value==control_language_structure::embedded_meaning::FRAME_REVISION||s.learning.source_semantic.active_bank(&s.model["revision"]).is_some_and(|bank|value==bank.revision.as_str())
}
/// Induce a local word-form edit from two chronological, distinct original
/// owner-confirmed lexical roles, then test it against subsequent applicable
/// source-disjoint forms. Neither the current proposed word nor any held
/// behavior is permitted to select or change the edit.
fn independent_role_morphology(s:&Interaction,role:&Value)->Option<Value>{
    #[derive(Clone)]struct Form{surface:String,value:String,source:String,confirmation:String}
    fn edit(surface:&str,value:&str)->Option<(String,String)>{
        let prefix=surface.chars().zip(value.chars()).take_while(|(a,b)|a==b).count();if prefix<2{return None;}
        let remove=surface.chars().skip(prefix).collect::<String>();let append=value.chars().skip(prefix).collect::<String>();
        if remove.is_empty()||remove.chars().count()>4||append.chars().count()>4{return None;}Some((remove,append))
    }
    let apply=|form:&str,remove:&str,append:&str|->Option<String>{let stem=form.strip_suffix(remove)?;if stem.chars().count()<2{return None;}Some(format!("{stem}{append}"))};
    let surface=role["originalSurface"].as_str()?.to_lowercase();let value=role["value"].as_str()?.to_lowercase();
    if !surface.chars().all(char::is_alphabetic)||!value.chars().all(char::is_alphabetic){return None;}
    let feedback=&s.learning.source_semantic;let mut observed=vec![];let mut forms=BTreeSet::new();let mut sources=BTreeSet::new();
    for id in &feedback.order{let Some(row)=feedback.observations.get(id)else{continue;};
        if row["ownerMeaningConfirmed"]!=true||row["languageModelRevision"]!=s.model["revision"]||row["meaning"]["act"]!="query"{continue;}
        let original=row["originalText"].as_str()?;let source=row["originalSource"].as_str()?;let confirmation=row["confirmationSource"].as_str()?;
        if source==confirmation||!registered_utterance(source)||!registered_utterance(confirmation)||sources.contains(source)||sources.contains(confirmation)||row["originalSha256"]!=asterion_store::persistence::hash(original.as_bytes()){continue;}
        let previous=row["hypothesis"]["resolvedRoles"].as_array().into_iter().flatten().find(|p|p["pointer"]==role["pointer"]&&p["observedDependencyPath"]==role["observedDependencyPath"]&&matches!(p["basis"].as_str(),Some("learned-lemma-hypothesis"|"learned-morphology-hypothesis"|"source-predicate-lemma-hypothesis")));
        let Some(previous)=previous else{continue;};let old_surface=previous["originalSurface"].as_str()?.to_lowercase();let old_value=previous["value"].as_str()?.to_lowercase();
        if old_surface==surface||old_surface==old_value||!old_surface.chars().all(char::is_alphabetic)||!old_value.chars().all(char::is_alphabetic)||!forms.insert(old_surface.clone()){continue;}
        sources.insert(source.to_owned());sources.insert(confirmation.to_owned());observed.push(Form{surface:old_surface,value:old_value,source:source.into(),confirmation:confirmation.into()});
    }
    let first=observed.first()?;let second=observed.get(1)?;let (remove,append)=edit(&first.surface,&first.value)?;
    if edit(&second.surface,&second.value)!=Some((remove.clone(),append.clone())){return None;}
    let describe=|row:&Form|json!({"originalSource":row.source,"confirmationSource":row.confirmation,"originalSurface":row.surface,"lexicalValue":row.value});
    let mut held=vec![];for row in observed.iter().skip(2){if let Some(prediction)=apply(&row.surface,&remove,&append){if prediction!=row.value{return None;}held.push(describe(row));}}
    if held.is_empty()||apply(&surface,&remove,&append).as_deref()!=Some(&value){return None;}
    Some(json!({"basis":"independently-assessed-original-word-form-edit/1","removedSuffix":remove,"appendedSuffix":append,
        "fitSources":[describe(first),describe(second)],"independentHeldSources":held,"currentSurface":surface,"lexicalValue":value,"semanticRole":role["pointer"],
        "morphologyGeneralizationEstablished":true,"independentGeneralLanguageQualified":false,"currentExampleFitted":false}))
}
/// A previously owner-confirmed lexical role can ground the same original
/// word-form in a new structural context. This is not exact utterance replay:
/// the current independent frame must bind every role and every constraint,
/// and a conflicting prior confirmation leaves the new form unresolved.
/// Reuse an independently owner-confirmed semantic role across a new
/// source form through its exact original concept identity, not common
/// spelling or ranking. Distinct original source and confirmation pairs
/// must have agreed on this canonical operation in compatible roles;
/// a genuinely ambiguous source inventory remains a proposal.
fn independent_source_concept_role(s:&Interaction,role:&Value)->Option<Value>{
 let proof=&role["sourceLexicalRelationEvidence"];if proof["actualSourceSenseInventoryComplete"]!=true||!lexical_relation_valid(role){return None;}
 let inventory=proof["actualCompleteOriginalSourceSenseInventory"].as_object()?;if inventory.is_empty()||!proof["actualUnrepresentedOriginalSourceSenseIds"].as_array().is_some_and(Vec::is_empty){return None;}
 let sense=proof["synset"].as_str()?;let current=role["originalSurface"].as_str()?;let value=role["value"].as_str()?;let pos=proof["actualSourcePredicatePartOfSpeech"].as_str()?;let lexical_pos=match pos{"VERB"=>"v","NOUN"=>"n","ADJ"=>"a","ADV"=>"r",_=>return None};
 if !matches!(pos,"VERB"|"NOUN"|"ADJ"|"ADV")||role["actualSourceRolePartOfSpeech"]!=pos||role["actualSourceRoleCategory"]!="utterance"||!role["pointer"].as_str().is_some_and(|p|p.starts_with("/atoms/")&&p.ends_with("/predicate")){return None;}
 let memory=control_language_structure::lexical_knowledge::minimum_verification_memory().ok()?;let cancel=AtomicBool::new(false);let mut bank=control_language_structure::lexical_knowledge::Bank::new(memory);
 // Independently reopen the actual lexical source inventories and actual
 // acquired original word forms. The contextual ranking is a proposal,
 // never the reason a different source concept disappears.
 let model=control_language_structure::embedded::model(control_language_structure::embedded::required_memory()).ok()?;let mut expected=BTreeSet::from([current.to_lowercase()]);if let Some(space)=&model.semantic{expected.extend(space.lemmas(current));}
 let mut all=BTreeSet::new();for original in expected{let actual=bank.original_candidates(&original,lexical_pos,&cancel).ok()?.into_keys().collect::<BTreeSet<_>>();if actual.is_empty(){continue;}if inventory.get(&original).is_none_or(|v|*v!=json!(actual)){return None;}all.extend(actual);}
 for (form,recorded) in inventory{let actual=bank.original_candidates(form,lexical_pos,&cancel).ok()?.into_keys().collect::<BTreeSet<_>>();if *recorded!=json!(actual){return None;}all.extend(actual);}
 if all!=BTreeSet::from([sense.to_owned()]){return None;}
 let mut donors=Vec::new();let mut forms=BTreeSet::new();let mut author_sources=BTreeSet::from([s.source.clone()]);
 for row in s.learning.source_semantic.observations.values(){
  if row["ownerMeaningConfirmed"]!=true||row["languageModelRevision"]!=s.model["revision"]||row["meaning"]["act"]!="query"{continue;}
  let(Some(original),Some(source),Some(confirmation))=(row["originalText"].as_str(),row["originalSource"].as_str(),row["confirmationSource"].as_str())else{continue;};
  if source==confirmation||!registered_utterance(source)||!registered_utterance(confirmation)||author_sources.contains(source)||author_sources.contains(confirmation)||row["originalSha256"]!=asterion_store::persistence::hash(original.as_bytes()){continue;}
  for prior in row["hypothesis"]["resolvedRoles"].as_array().into_iter().flatten(){
   if prior["pointer"]!=role["pointer"]||prior["observedDependencyPath"]!=role["observedDependencyPath"]||prior["expectedDependencyPath"]!=role["expectedDependencyPath"]{continue;}
   let Some(form)=prior["originalSurface"].as_str()else{continue;};let Some((a,b))=prior["sourceSpan"][0].as_u64().zip(prior["sourceSpan"][1].as_u64())else{continue;};if original.get(a as usize..b as usize)!=Some(form)||form.eq_ignore_ascii_case(current){continue;}
   let prior_proof=&prior["sourceLexicalRelationEvidence"];
   // A previous meaning proved from the original synset (or an exact
   // unambiguous original form in that same concept) is a donor.
   let prior_pos=prior["actualSourceRolePartOfSpeech"].as_str().unwrap_or(pos);if prior_pos!=pos{continue;}
   let same_concept=prior_proof["synset"]==sense&&lexical_relation_valid(prior)||bank.original_candidates(form,lexical_pos,&cancel).ok().is_some_and(|v|v.len()==1&&v.contains_key(sense));
   if !same_concept{continue;}if prior["value"]!=value{return None;}
   if !forms.insert(form.to_lowercase()){continue;}author_sources.extend([source.to_owned(),confirmation.to_owned()]);donors.push(json!({"originalSource":source,"confirmationSource":confirmation,"originalForm":form,"actualOriginalFormSpan":[a,b],"actualOriginalSense":sense,"actualConfirmedLexicalValue":value,"actualConfirmedRole":prior["pointer"]}));break;
  }
 }
 if donors.len()<2{return None;}Some(json!({"basis":"source-disjoint-original-concept-role-transfer/1","actualOriginalSense":sense,"actualOriginalCurrentLexicalRole":role,"actualIndependentlyOwnerConfirmedDonors":donors,"actualOriginalLearnedConceptRoleSharedByDistinctForms":true,"actualOriginalCurrentSourceNotFitted":true,"contextualRankingNotAuthority":true,"globalLexicalRuleEstablished":false,"independentGeneralLanguageQualified":false}))
}
fn complete_semantic_scope(row:&Value)->bool{
 row["unrepresentedConstraints"].as_array().is_some_and(Vec::is_empty)&&row["resolvedRoles"].as_array().is_some_and(|roles|!roles.is_empty()&&roles.iter().all(|role|role["expectedDependencyPath"]==role["observedDependencyPath"]))
}
fn confirmed_lexical_roles(s:&Interaction,proof:&Value)->Option<Vec<Value>>{
    if proof["ownerConfirmable"]==true{return Some(vec![]);}
    if proof["ownerReviewablePartial"]!=true||!proof["unrepresentedConstraints"].as_array().is_some_and(Vec::is_empty){return None;}
    let mut evidence=vec![];
    for role in proof["resolvedRoles"].as_array()?{
        match role["basis"].as_str(){
            Some("original-acquired-form"|"original-acquired-lemma"|"reviewed-source-alias")=>continue,
            Some("source-predicate-synset-hypothesis")=>{evidence.push(independent_source_concept_role(s,role)?);continue;}
            Some("learned-lemma-hypothesis"|"learned-morphology-hypothesis"|"owner-confirmed-predicate")=>{},_=>return None,
        }
        let mut found=vec![];
        for row in s.learning.source_semantic.observations.values(){
            if row["ownerMeaningConfirmed"]!=true||row["languageModelRevision"]!=s.model["revision"]||row["meaning"]["act"]!="query"{continue;}
            let original=row["originalText"].as_str()?;let source=row["originalSource"].as_str()?;let confirmation=row["confirmationSource"].as_str()?;
            if source==confirmation||!registered_utterance(source)||!registered_utterance(confirmation)||row["originalSha256"]!=asterion_store::persistence::hash(original.as_bytes()){continue;}
            for previous in row["hypothesis"]["resolvedRoles"].as_array().into_iter().flatten(){
                if previous["originalSurface"]!=role["originalSurface"]||previous["pointer"]!=role["pointer"]||previous["observedDependencyPath"]!=role["observedDependencyPath"]||previous["sourceSpan"][0].as_u64().zip(previous["sourceSpan"][1].as_u64()).and_then(|(a,b)|original.get(a as usize..b as usize))!=previous["originalSurface"].as_str(){continue;}
                if previous["value"]!=role["value"]{return None;}
                found.push(json!({"originalSource":source,"confirmationSource":confirmation,"originalSurface":role["originalSurface"],"semanticRole":role["pointer"],"lexicalValue":role["value"],"originalRoleConfirmed":true,"morphologyGeneralizationEstablished":false}));
            }
        }
        if found.is_empty(){evidence.push(independent_role_morphology(s,role)?);}else{evidence.extend(found);}
    }
    (!evidence.is_empty()).then_some(evidence)
}
fn independently_assessed_query(s:&Interaction,proof:&Value)->Option<Vec<Value>>{
    let meaning=&proof["meaningHypothesis"];
    let learned=s.learning.source_semantic.active_bank(&s.model["revision"]).is_some_and(|bank|{
        let admitted=s.learning.source_semantic.admitted();
        bank.frames.iter().any(|frame|proof["frame"]==frame.id&&frame.source_roots.iter().any(|root|admitted.contains(root)))
    });
    let exact=proof["resolvedRoles"].as_array().is_some_and(|roles|!roles.is_empty()&&roles.iter().all(|role|role["expectedDependencyPath"]==role["observedDependencyPath"]));
    if !learned||!exact||!matches!(meaning["act"].as_str(),Some("query"|"count-query"|"alternative-query"))||!admissible(proof)||!evidence_valid(s,proof){return None;}
    confirmed_lexical_roles(s,proof)
}
/// A learned construction can be reused for a separate, exact original
/// question. Distinct supported possible meanings must not be collapsed.
/// No new owner utterance or training observation is manufactured here.
pub(super) fn independent_read_only_clause(s:&Interaction,original:&str,hypotheses:&Value)->Result<Option<Value>,String>{
    if hypotheses["schema"]!="asterion.control.dependency-semantic-hypotheses/1"||!valid_frame_revision(s,&hypotheses["frameRevision"])||
        hypotheses["originalSha256"]!=asterion_store::persistence::hash(original.as_bytes())||hypotheses["meaningEstablished"]!=false{return Ok(None);}
    let Some(rows)=hypotheses["jointHypotheses"].as_array()else{return Ok(None);};let mut meanings=BTreeSet::new();let mut qualified=None;
    for reading in rows.iter().filter(|row|admissible(row)&&evidence_valid(s,row)){
        let evidence=independently_assessed_query(s,reading);
        if evidence.is_some()||complete_semantic_scope(reading)||reading["ownerConfirmable"]==true{meanings.insert(digest("control.source-semantic-choice-meaning",&reading["meaningHypothesis"])?);}
        if let Some(evidence)=evidence{qualified=Some((reading,evidence));}
    }
    if meanings.len()!=1{return Ok(None);}let Some((proof,lexical_evidence))=qualified else{return Ok(None);};
    let mut meaning=proof["meaningHypothesis"].clone();meaning["composition"]=json!("independently-learned-semantic-frame/1");
    Ok(Some(json!({"meaning":meaning,"surfaceReplayed":false,"independentlyAssessedFrame":true,"sourceSemanticHypothesis":proof,"ownerConfirmedLexicalRoleEvidence":lexical_evidence,"originalClauseSha256":hypotheses["originalSha256"],"independentCompetenceEstablished":false})))
}
pub(super) fn offer(s:&mut Interaction,hypotheses:&Value)->Result<bool,String>{offer_with_admission(s,hypotheses,true)}
pub(super) fn offer_review_only(s:&mut Interaction,hypotheses:&Value)->Result<bool,String>{offer_with_admission(s,hypotheses,false)}
/// Independently learned read-only frame alternatives may give an answer
/// invariant across all complete original meanings. This does not admit a
/// partial or unqualified frame, choose an owner meaning, or fit new data.
pub(super) fn offer_review_with_invariance(s:&mut Interaction,hypotheses:&Value,grant:&Value,cancel:&AtomicBool)->Result<bool,String>{
 let mut rows=vec![];let mut ambiguous=Value::Null;
 if hypotheses["schema"]=="asterion.control.dependency-semantic-hypotheses/1"&&valid_frame_revision(s,&hypotheses["frameRevision"])&&hypotheses["originalSha256"]==asterion_store::persistence::hash(s.text.as_bytes())&&hypotheses["meaningEstablished"]==false{
  let complete=hypotheses["jointHypotheses"].as_array().into_iter().flatten().filter(|r|complete_semantic_scope(r)&&admissible(r)&&evidence_valid(s,r)).collect::<Vec<_>>();
  if complete.len()>=2{
   for proof in complete{let Some(evidence)=independently_assessed_query(s,proof)else{rows.clear();break;};rows.push(json!({"meaning":proof["meaningHypothesis"],"independentlyAssessedFrame":true,"sourceSemanticHypothesis":proof,"ownerConfirmedLexicalRoleEvidence":evidence,"surfaceReplayed":false}));}
   if rows.len()>=2{if let Some(mut assessment)=semantic_choice::assess_acquired_read_only(s,&rows,grant,cancel)?{if assessment["invariantAnswerDelivered"]==true{return Ok(true);}ambiguous=std::mem::take(&mut assessment);}}
  }
 }
 if !offer_with_admission(s,hypotheses,false)?{return Ok(false);}
 if ambiguous.is_object(){let choices=&s.discourse[FIELD]["body"]["choices"];let mut lines=vec![];for c in ambiguous["conditionalCases"].as_array().into_iter().flatten(){let Some(row)=choices.as_array().into_iter().flatten().find(|r|digest("control.acquired-choice-meaning",&r["hypothesis"]["meaningHypothesis"]).ok().as_deref()==c["meaningDigest"].as_str())else{continue;};if let (Some(label),Some(content))=(row["label"].as_str(),c["content"].as_str()){lines.push(format!("{label} — {content}"));}}
  if !lines.is_empty(){if let Some(response)=s.responses.last_mut(){let previous=response["text"].as_str().unwrap_or("").to_owned();response["text"]=json!(format!("The source evidence gives these possible results:\n{}\n\n{previous}",lines.join("\n")));}s.answers["actualConditionalMeaningProofs"]=ambiguous;}
 }
 Ok(true)
}

fn offer_with_admission(s:&mut Interaction,hypotheses:&Value,allow_independent_admission:bool)->Result<bool,String>{
    if hypotheses["schema"]!="asterion.control.dependency-semantic-hypotheses/1"||!valid_frame_revision(s,&hypotheses["frameRevision"])||
        hypotheses["originalSha256"]!=asterion_store::persistence::hash(s.text.as_bytes())||hypotheses["meaningEstablished"]!=false{return Ok(false);}
    let Some(readings)=hypotheses["jointHypotheses"].as_array()else{return Ok(false);};
    let mut meanings=BTreeSet::new();let mut choices=vec![];let mut sources=BTreeSet::from([s.source.clone()]);
    let complete=readings.iter().any(|row|complete_semantic_scope(row)&&admissible(row)&&evidence_valid(s,row));
    let best_partial=readings.iter().filter(|row|admissible(row)&&evidence_valid(s,row)).filter_map(|row|row["jointScore"].as_i64()).max();
    for reading in readings.iter().filter(|row|admissible(row)&&evidence_valid(s,row)&&(if complete{complete_semantic_scope(row)}else{row["jointScore"].as_i64()==best_partial})){
        let meaning=&reading["meaningHypothesis"];let pin=digest("control.source-semantic-choice-meaning",meaning)?;
        if !meanings.insert(pin.clone()){continue;}
        sources.extend(reading["sourceRoots"].as_array().into_iter().flatten().chain(reading["sourceWorks"].as_array().into_iter().flatten()).filter_map(Value::as_str).map(str::to_owned));
        for role in reading["resolvedRoles"].as_array().into_iter().flatten(){sources.extend(role["lexicalEvidence"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned));}
        let mut label=semantic_choice::label(meaning)?;
        if meaning["act"]=="assert"{label=label.replacen("Ask about ","Remember the statement ",1);}
        if reading["ownerConfirmable"]!=true{
            let original_words=reading["unrepresentedConstraints"].as_array().into_iter().flatten().filter_map(|row|row["surface"].as_str()).collect::<Vec<_>>();
            if !original_words.is_empty(){label.push_str(&format!(" (not fully understood: {})",original_words.join(" ")));}else{label.push_str(" (unconfirmed lexical form)");}
        }
        choices.push(json!({"label":label,"meaningDigest":pin,"hypothesis":reading}));
    }
    if choices.is_empty(){return Ok(false);}
    let mut label_counts=BTreeMap::<String,usize>::new();for row in &choices{*label_counts.entry(nonempty(row,"label")?).or_default()+=1;}
    if label_counts.values().any(|&count|count!=1){return Ok(false);}
    if allow_independent_admission&&choices.len()==1{
        let proof=&choices[0]["hypothesis"];let meaning=&proof["meaningHypothesis"];
        // A previously learned, independently assessed construction can be
        // used for a new read-only question without another teaching turn.
        if let Some(lexical_evidence)=independently_assessed_query(s,proof){
            s.meaning=meaning.clone();s.meaning["composition"]=json!("independently-learned-semantic-frame/1");
            s.interpretations=json!([{"meaning":s.meaning,"surfaceReplayed":false,"independentlyAssessedFrame":true,"sourceSemanticHypothesis":proof,"ownerConfirmedLexicalRoleEvidence":lexical_evidence,"independentCompetenceEstablished":false}]);
            semantic_choice::clear(s);lexical_context::clear_pending(s);goal_input::clear(s);clear(s);
            s.pending=None;s.answers=Value::Null;s.blocker=Value::Null;s.phase="interpret".into();s.language="en".into();
            experience(s,"language.independently-learned-source-query",1,None,Value::Null);
            return Ok(true);
        }
    }
    let teaching_context=context_features(s).map(|mut context|{context["evidenceSource"]=json!(s.source);context}).unwrap_or_default();
    let body=json!({"schema":SCHEMA,"originalSource":s.source,"modelRevision":s.model["revision"],"structureRevision":control_language_structure::embedded::MODEL_REVISION,
        "frameRevision":hypotheses["frameRevision"],"language":"en","time":s.time,"originalUtteranceSha256":hypotheses["originalSha256"],"originalText":s.text,"context":teaching_context,"choices":choices,"sourceDependencies":sources});
    let pin=digest("control.source-semantic-choice",&body)?;
    if !s.discourse.is_object(){s.discourse=json!({});}
    semantic_choice::clear(s);lexical_context::clear_pending(s);goal_input::clear(s);
    s.discourse[FIELD]=json!({"body":body,"digest":pin});
    let public=choices.iter().enumerate().map(|(i,row)|json!({"option":i+1,"label":row["label"]})).collect::<Vec<_>>();
    let mut response=if public.len()==1{String::from("I found a possible reading of your message from the language I have acquired. Is this what you mean?")}else{String::from("I found several possible readings of your message. Which did you mean?")};
    for row in &public{response.push_str(&format!("\n{}. {}",row["option"],row["label"].as_str().unwrap_or("")));}
    if public.len()==1{response.push_str("\nYou can reply yes, choose option 1, or restate the request.");}else{response.push_str("\nYou can reply with the option number or restate the request.");}
    s.meaning=Value::Null;s.answers=json!({"status":"source-semantic-hypothesis","options":public,"meaningEstablished":false,"externalEffectsAuthorized":false});
    s.capability_plans["pendingSemanticChoices"]=json!(public);s.responses.clear();s.response_meanings.clear();s.response_index=0;s.responses.push(json!({"text":response}));
    reject(s,"source-semantic-clarification",json!({"options":public,"originalSource":s.source,"originalUtterancePreserved":true,"independentOriginalSurfaceReplay":false}));Ok(true)
}
pub(super) fn choose(s:&mut Interaction,grant:&Value)->Result<bool,String>{
    let Some(record)=s.discourse.get(FIELD).cloned()else{return Ok(false);};
    let body=&record["body"];
    if body["schema"]!=SCHEMA||record["digest"]!=digest("control.source-semantic-choice",body)?{return Err("E_EVIDENCE: pending source semantic hypothesis changed".into());}
    let choices=body["choices"].as_array().filter(|rows|!rows.is_empty()).ok_or("E_EVIDENCE: missing source semantic hypotheses")?;
    let labels=choices.iter().map(|row|row["label"].clone()).collect::<Vec<_>>();
    let yes=choices.len()==1&&matches!(s.text.trim().trim_end_matches(['.','!']).to_ascii_lowercase().as_str(),"yes"|"confirm meaning");
    let Some(index)=(if yes{Some(0)}else{dialogue::select_option(&s.text,&labels)})else{clear(s);return Ok(false);};
    if body["modelRevision"]!=s.model["revision"]||body["structureRevision"]!=control_language_structure::embedded::MODEL_REVISION||!valid_frame_revision(s,&body["frameRevision"]){
        clear(s);reject(s,"source-semantic-revoked",json!({"needsNewRequest":true}));return Ok(true);
    }
    let choice=&choices[index];let proof=&choice["hypothesis"];let meaning=&proof["meaningHypothesis"];
    if !admissible(proof)||!evidence_valid(s,proof)||choice["meaningDigest"]!=digest("control.source-semantic-choice-meaning",meaning)?{
        return Err("E_EVIDENCE: selected source semantic hypothesis changed".into());
    }
    let needed=crate::cognition::engineering::resident_bytes(&json!(s))?.saturating_mul(8).saturating_add(crate::cognition::engineering::resident_bytes(choice)?.saturating_mul(4));
    if needed>grant["memoryBytes"].as_u64().unwrap_or(64<<20){s.blocker=json!({"kind":"memory","minimumMemoryBytes":needed});return Ok(true);}
    s.meaning=meaning.clone();s.meaning["composition"]=json!("owner-confirmed-source-semantic-hypothesis/1");
    s.meaning["clarifiedBy"]=json!({"schema":SCHEMA,"source":body["originalSource"],"referenceSources":body["sourceDependencies"],"option":index+1,"originalUtteranceSha256":body["originalUtteranceSha256"],"frameRevision":body["frameRevision"]});
    s.interpretations=json!([{"meaning":s.meaning,"surfaceReplayed":false,"surfaceScope":"original-owner-utterance","ownerConfirmedSourceHypothesis":true,
        "sourceSemanticHypothesis":proof,"originalSemanticHypothesisDigest":choice["meaningDigest"],"independentCompetenceEstablished":false}]);
    s.language="en".into();s.time=decode(&body["time"],"original source semantic hypothesis time")?;
    clear(s);s.pending=None;s.answers=Value::Null;s.blocker=Value::Null;s.phase="interpret".into();
    remember_feedback(s,body,choice,proof,meaning)?;
    experience(s,"language.owner-source-semantic-clarification",1,Some(true),Value::Null);Ok(true)
}

/// Reuse an exact owner-confirmed active affirmative construction as lexical
/// evidence in the existing synchronous generator. Only the original verb
/// span is acquired, never an entire response or held answer. The model is
/// scoped to response generation and is rebuilt from surviving evidence.
pub(super) fn learned_generation_model(s:&Interaction,communicative:&Value,cancel:&AtomicBool)->Result<Option<Value>,String>{
    if s.language!="en"||communicative["act"]!="assert"||s.answers["status"]!="supported"||s.answers["closureComplete"]!=true||
        !s.answers["conflicts"].as_array().is_some_and(Vec::is_empty){return Ok(None);}
    let target=atoms(communicative)?;
    if target.is_empty()||target.iter().any(|a|a.validate(true).is_err()){return Ok(None);}
    let known=s.model["grammar"]["lexemes"].as_array().into_iter().flatten().filter(|l|l["language"]=="en"&&l["category"]=="utterance"&&l["forms"].as_array().is_some_and(|forms|forms.iter().any(|f|f["features"]["construction"]=="assert"))).filter_map(|l|l["id"].as_str()).flat_map(|id|s.model["lexicalMeanings"][id].as_array().into_iter().flatten()).filter_map(|m|m["value"].as_str()).collect::<BTreeSet<_>>();
    let needed=target.iter().filter(|atom|!atom.negative&&!known.contains(atom.predicate.as_str())).map(|a|a.predicate.as_str()).collect::<BTreeSet<_>>();
    if needed.is_empty(){return Ok(None);}
    fn exact_span(original:&str,role:&Value)->Option<(usize,usize)>{
        let span=role["sourceSpan"].as_array().filter(|s|s.len()==2)?;
        let a=usize::try_from(span[0].as_u64()?).ok()?;let b=usize::try_from(span[1].as_u64()?).ok()?;
        if a>=b||original.get(a..b)!=role["originalSurface"].as_str(){return None;}Some((a,b))
    }
    let mut observations=vec![];
    for row in s.learning.source_semantic.eligible(&s.model["revision"]){
        if row["ownerMeaningConfirmed"]!=true||row["meaning"]["act"]!="assert"||row["hypothesis"]["meaningHypothesis"]!=row["meaning"]||
            row["meaningDigest"]!=digest("control.source-semantic-choice-meaning",&row["meaning"])?{continue;}
        let (Some(original),Some(source),Some(confirmation))=(row["originalText"].as_str(),row["originalSource"].as_str(),row["confirmationSource"].as_str())else{continue;};
        if source==confirmation||!registered_utterance(source)||!registered_utterance(confirmation)||row["originalSha256"]!=asterion_store::persistence::hash(original.as_bytes()){continue;}
        let Ok(statement)=atoms(&row["meaning"])else{continue;};if statement.len()!=1||statement[0].negative||statement[0].arguments.len()!=2||statement[0].validate(true).is_err()||!needed.contains(statement[0].predicate.as_str()){continue;}
        let roles=&row["hypothesis"]["resolvedRoles"];let role=|pointer:&str,path:Value|->Option<&Value>{
            let mut rows=roles.as_array()?.iter().filter(|r|r["pointer"]==pointer&&r["observedDependencyPath"]==path&&r["expectedDependencyPath"]==path);
            let one=rows.next()?;if rows.next().is_some(){None}else{Some(one)}
        };
        let (Some(subject),Some(verb),Some(object))=(role("/atoms/0/arguments/0",json!([{"direction":"down","relation":"nsubj"}])),role("/atoms/0/predicate",json!([])),role("/atoms/0/arguments/1",json!([{"direction":"down","relation":"obj"}])))else{continue;};
        if verb["value"]!=statement[0].predicate||subject["value"]!=json!(statement[0].arguments[0])||object["value"]!=json!(statement[0].arguments[1]){continue;}
        let (Some((a,b)),Some((c,d)),Some((e,f)))=(exact_span(original,subject),exact_span(original,verb),exact_span(original,object))else{continue;};
        if !(a<b&&b<c&&c<d&&d<e&&e<f)||!original[..a].trim().is_empty()||!original[b..c].trim().is_empty()||!original[d..e].trim().is_empty()||
            !matches!(original[f..].trim(),""|"."){continue;}
        let surface=&original[c..d];if !surface.chars().all(char::is_alphabetic){continue;}
        let lemma=&statement[0].predicate;let onset=if lemma.to_lowercase().starts_with(['a','e','i','o','u']){"vowel"}else{"consonant"};
        observations.push(json!({"sourceWork":source,"sourceRoots":[source,confirmation],"text":original,
            "lexicalSpan":[original[..c].chars().count(),original[..d].chars().count()],"lexeme":format!("en:confirmed-predicate:{lemma}"),
            "category":"utterance","language":"en","lemma":lemma,"features":{"construction":"assert","language":"en","onset":onset},"meaning":lemma}));
    }
    if observations.is_empty(){return Ok(None);}
    let model=language::execute_cancelable(&json!({"operation":"cognition.language.extend_lexicon","model":s.model,"observations":observations}),cancel)?;
    Ok(model.get("model").cloned())
}

/// A novel predicate may have verified symbolic meaning before the owned
/// surface generator has learned a corresponding verb form. An exact owner
/// assertion already present in the verified answer is independent original
/// response evidence, not a synthesized or memorized prompt answer.
pub(super) fn render_confirmed_original_statement(s:&Interaction,communicative:&Value)->Option<Value>{
    if s.language!="en"||communicative["act"]!="assert"||s.answers["status"]!="supported"||s.answers["closureComplete"]!=true||
        !s.answers["conflicts"].as_array().is_some_and(Vec::is_empty){return None;}
    let target=atoms(communicative).ok()?;if target.is_empty()||target.iter().any(|a|a.validate(true).is_err()){return None;}
    let target_keys=target.iter().map(Atom::key).collect::<BTreeSet<_>>();
    for id in s.learning.source_semantic.order.iter().rev(){let Some(row)=s.learning.source_semantic.observations.get(id)else{continue;};
        if row["ownerMeaningConfirmed"]!=true||row["languageModelRevision"]!=s.model["revision"]||row["meaning"]["act"]!="assert"{continue;}
        let(Some(original),Some(source),Some(confirmation))=(row["originalText"].as_str(),row["originalSource"].as_str(),row["confirmationSource"].as_str())else{continue;};
        if source==confirmation||!registered_utterance(source)||!registered_utterance(confirmation)||row["originalSha256"]!=asterion_store::persistence::hash(original.as_bytes()){continue;}
        let Ok(statement)=atoms(&row["meaning"])else{continue;};if statement.iter().map(Atom::key).collect::<BTreeSet<_>>()!=target_keys{continue;}
        let source_bound=target.iter().all(|atom|s.answers["solutions"].as_array().into_iter().flatten().flat_map(|solution|solution["evidence"].as_array().into_iter().flatten()).any(|ev|{
            ev["atom"]==json!(atom)&&ev["supportsRequestedPolarity"]==true&&matches!(ev["epistemic"].as_str(),Some("trusted"|"observed"|"verified"))&&
                ev["sources"].as_array().is_some_and(|roots|roots.iter().any(|r|r==source)&&roots.iter().any(|r|r==confirmation))
        }));
        if source_bound{return Some(json!({"text":original,"basis":"exact-owner-confirmed-statement","sourceRoots":[source,confirmation],"symbolicallyVerified":true,"independentSurfaceGenerationEstablished":false}));}
    }None
}

fn feedback_receipt(s:&mut Interaction,mut receipt:Value){
    receipt["schema"]=json!("asterion.control.context-learning/1");receipt["feedbackSource"]=json!(s.source);
    receipt["labelBasis"]=json!("owner-confirmed-source-semantic-hypothesis");receipt["canonicalLanguageModelChanged"]=json!(false);
    receipt["independentOriginalSurfaceReplay"]=json!(false);s.context_learning_receipt=receipt;
}
fn remember_feedback(s:&mut Interaction,body:&Value,choice:&Value,proof:&Value,meaning:&Value)->Result<(),String>{
    let Some(original)=body["originalText"].as_str()else{return Ok(());}; // old pending reading remains usable, not retroactively learnable
    let Some(original_source)=body["originalSource"].as_str().filter(|id|registered_utterance(id))else{return Ok(());};
    if !registered_utterance(&s.source)||s.source==original_source{return Ok(());} // history-off is never silently retained
    if body["originalUtteranceSha256"]!=asterion_store::persistence::hash(original.as_bytes()){return Err("E_EVIDENCE: original semantic feedback bytes changed".into());}
    let observation=json!({"schema":"asterion.control.confirmed-source-semantic-observation/1","originalSource":original_source,
        "confirmationSource":s.source,"originalText":original,"originalSha256":body["originalUtteranceSha256"],"meaning":meaning,
        "meaningDigest":choice["meaningDigest"],"hypothesis":proof,"context":body["context"],"languageModelRevision":s.model["revision"],
        "structureRevision":body["structureRevision"],"frameRevision":body["frameRevision"],"ownerMeaningConfirmed":true,
        "independentOriginalSurfaceReplay":false,"canonicalModelActivationAuthorized":false});
    let feedback=&mut s.learning.source_semantic;
    if feedback.observations.contains_key(original_source){return Ok(());}
    feedback.observations.insert(original_source.to_owned(),observation);feedback.order.push(original_source.to_owned());
    let distinct=feedback.eligible(&s.model["revision"]).len();if distinct>=3&&distinct>feedback.assessed_distinct{feedback.pending_source_fit=true;}
    let context=&body["context"];
    if context["evidenceSource"]!=original_source||context["source"].as_str().is_none_or(|id|!registered_utterance(id)){
        feedback_receipt(s,json!({"state":"retained-source-evidence","evidenceAccepted":true,"contextModelFitted":false,"activeRevision":Value::Null}));
        if s.learning.source_semantic.pending_source_fit{s.phase="joint-source-adapt".into();}return Ok(());
    }
    // Owner's answer to an explicit meaning proposal is a supervised
    // label, not a prediction's self-confirmation. The existing learner
    // still independently partitions original authored and approval
    // sources and will not activate an unqualified candidate.
    match s.learning.contextual.learn(original,context,meaning,&s.source){
        Ok(mut receipt)=>{receipt["sourceSemanticEvidenceRetained"]=json!(true);if receipt["state"]=="training"{s.phase="joint-context-adapt".into();}feedback_receipt(s,receipt);}
        Err(error)=>feedback_receipt(s,json!({"state":"retained-source-evidence","sourceSemanticEvidenceRetained":true,"contextModelFitted":false,"reason":error})),
    }
    if s.phase=="interpret"&&s.learning.source_semantic.pending_source_fit{s.phase="joint-source-adapt".into();}Ok(())
}
/// Keep the independently reviewed source graph on its own acquisition
/// frontier until original lexical/source evidence has actually reopened.
fn reopen_open_graph(s:&mut Interaction,key:&str,grant:&Value,c:&AtomicBool)->Result<bool,String>{
    let Some(retained)=s.learning.source_semantic.deferred_open_graphs.get(key).cloned()else{return Ok(false);};
    let body=&retained["body"];
    if retained["digest"]!=digest("control.reviewed-open-source-graph",body)?{return Err("E_EVIDENCE: reviewed original open graph changed".into());}
    if let Some(record)=s.learning.source_semantic.deferred_open_graphs.get_mut(key){record["actualAcquisitionAttempts"]=json!(retained["actualAcquisitionAttempts"].as_u64().unwrap_or(0).saturating_add(1));}
    let mut work=0u64;
    let prepared=super::open_dialogue::source_induction::prepare(s,body,grant,c,&mut work);
    s.total_work=s.total_work.saturating_add(work);
    match prepared{
        Ok(Some(observation))=>{
            let feedback=&mut s.learning.source_semantic;
            feedback.deferred_open_graphs.remove(key);
            if !feedback.observations.contains_key(key){feedback.observations.insert(key.into(),observation);}
            let distinct=feedback.eligible(&s.model["revision"]).len();if distinct>=3&&distinct>feedback.assessed_distinct{feedback.pending_source_fit=true;}
            feedback_receipt(s,json!({"state":"retained-independently-reopened-original-graph-evidence","actualNovelSemanticGraphAcquisitionObservation":true,"actualOriginalOwnerReviewedSource":key,"sourceSemanticEvidenceRetained":true,"contextModelFitted":false,"actualIndependentTransferNotYetEstablished":true,"actualWorkAdmissionConsumed":work}));
            Ok(true)
        }
        Ok(None)=>{
            if let Some(record)=s.learning.source_semantic.deferred_open_graphs.get_mut(key){record["state"]=json!("unresolved-exact-original-role-alignment");}
            feedback_receipt(s,json!({"state":"retained-original-graph-awaiting-competence","actualOriginalOwnerReviewedSource":key,"sourceSemanticEvidenceRetained":true,"actualIndependentAlignmentEstablished":false,"contextModelFitted":false,"actualWorkAdmissionConsumed":work}));Ok(false)
        }
        Err(error)=>{
            if let Some(record)=s.learning.source_semantic.deferred_open_graphs.get_mut(key){record["state"]=json!(if error.starts_with("E_RESOURCE")||error.starts_with("E_CANCELLED"){"deferred-source-acquisition"}else{"unresolved-exact-original-role-alignment"});record["actualAcquisitionDiagnostic"]=json!(error);}
            feedback_receipt(s,json!({"state":"retained-original-graph-acquisition-deferred","actualOriginalOwnerReviewedSource":key,"sourceSemanticEvidenceRetained":true,"contextModelFitted":false,"actualIndependentAlignmentEstablished":false,"actualWorkAdmissionConsumed":work}));Ok(false)
        }
    }
}
pub(super) fn remember_open_graph(s:&mut Interaction,source:Value,grant:&Value,c:&AtomicBool)->Result<(),String>{
    let Some(key)=source["originalSource"].as_str().filter(|v|registered_utterance(v)).map(str::to_owned)else{return Ok(());};
    if source["confirmationSource"]!=s.source||!registered_utterance(&s.source)||key==s.source||s.learning.source_semantic.observations.contains_key(&key)||s.learning.source_semantic.deferred_open_graphs.contains_key(&key){return Ok(());}
    let pin=digest("control.reviewed-open-source-graph",&source)?;
    let feedback=&mut s.learning.source_semantic;
    if !feedback.order.contains(&key){feedback.order.push(key.clone());}
    feedback.deferred_open_graphs.insert(key.clone(),json!({"body":source,"digest":pin,"state":"deferred-source-acquisition"}));
    // Keep normal owner-confirmed interpretation available even when
    // acquisition has to wait for a later explicitly admitted grant.
    if reopen_open_graph(s,&key,grant,c)?&&s.learning.source_semantic.pending_source_fit{s.phase="joint-source-adapt".into();}
    Ok(())
}
pub(super) fn advance_learning(s:&mut Interaction,grant:&Value,cancel:&AtomicBool)->Result<(),String>{
    let receipt=s.learning.contextual.advance(grant["work"].as_u64().unwrap_or(10000),cancel)?;
    let used=receipt["workThisGrant"].as_u64().unwrap_or(0);s.total_work=s.total_work.saturating_add(used);
    if receipt["state"]=="training"{s.blocker=if receipt["interrupted"]==true{json!({"kind":"interrupted"})}else{Value::Null};}
    else{s.phase=if s.learning.source_semantic.pending_source_fit{"joint-source-adapt".into()}else{"interpret".into()};s.blocker=Value::Null;}
    feedback_receipt(s,receipt);Ok(())
}

/// Assess owner-confirmed original readings on separate authored source
/// groups. If physical admission is insufficient, keep the evidence and
/// the earlier candidate; the ordinary question remains answerable.
pub(super) fn advance_source_learning(s:&mut Interaction,grant:&Value,cancel:&AtomicBool)->Result<(),String>{
    let next=s.learning.source_semantic.order.iter().filter_map(|key|s.learning.source_semantic.deferred_open_graphs.get(key).filter(|row|row["state"]=="deferred-source-acquisition"&&row["body"]["languageModelRevision"]==s.model["revision"]).map(|row|(row["actualAcquisitionAttempts"].as_u64().unwrap_or(0),key))).min_by_key(|(attempts,_)|*attempts).map(|(_,key)|key.clone());
    if let Some(key)=next{
        let before=s.total_work;
        let opened=reopen_open_graph(s,&key,grant,cancel)?;
        if cancel.load(Ordering::Acquire){s.blocker=json!({"kind":"interrupted"});return Ok(());}
        // Never fit a second candidate from a grant whose actual source
        // acquisition was just admitted. Re-enter with a new grant.
        if opened||s.total_work>before{return Ok(());}
    }
    let rows=s.learning.source_semantic.eligible(&s.model["revision"]);
    if rows.len()<3||!s.learning.source_semantic.pending_source_fit{s.phase="interpret".into();s.blocker=Value::Null;return Ok(());}
    let reserve=crate::cognition::engineering::serialized_resident_bytes(s)?.saturating_mul(2);
    let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);let available=memory.saturating_sub(reserve);
    if available<control_language_structure::embedded::required_memory(){s.blocker=json!({"kind":"memory","minimumMemoryBytes":reserve.saturating_add(control_language_structure::embedded::required_memory())});return Ok(());}
    let structure=control_language_structure::embedded::model(available)?;
    let base=control_language_structure::embedded_meaning::bank(structure)?;
    let incumbent=s.learning.source_semantic.active_bank(&s.model["revision"]);
    match control_language_structure::meaning::fit_confirmed_continual(structure,base,incumbent,&s.model,&rows,available,cancel){
        Ok(receipt)=>{
            let feedback=&mut s.learning.source_semantic;feedback.assessed_distinct=rows.len();feedback.pending_source_fit=false;
            feedback.assessment=receipt["assessment"].clone();
            if receipt["state"]=="local-candidate-assessed"&&receipt["assessment"]["independentTransferPassed"]==true{
                let bank:control_language_structure::meaning::Bank=decode(&receipt["candidate"],"independent local original semantic frames")?;
                control_language_structure::meaning::validate_bank(structure,&bank)?;
                let model_revision=s.model["revision"].as_str().unwrap_or("");
                if feedback.candidate_model_revision==model_revision&&feedback.candidate.as_ref().is_some_and(|prior|prior.independent_selection["independentTransferPassed"]==true&&prior.revision!=bank.revision){feedback.previous_candidate=feedback.candidate.take();feedback.previous_model_revision=feedback.candidate_model_revision.clone();}
                else if feedback.previous_model_revision!=model_revision{feedback.previous_candidate=None;feedback.previous_model_revision.clear();}
                feedback.candidate=Some(bank);feedback.candidate_model_revision=model_revision.into();
                feedback.assessment["exactRecoverablePriorValidatedMeaningBankRevision"]=json!(feedback.previous_candidate.as_ref().map(|prior|&prior.revision));
            }
            if !s.context_learning_receipt.is_object(){s.context_learning_receipt=json!({});}
            s.context_learning_receipt["sourceSemanticFrameAssessment"]=receipt["assessment"].clone();
            s.total_work=s.total_work.saturating_add(rows.len()as u64);
        },
        Err(error) if error.starts_with("E_CANCELLED")=>{s.blocker=json!({"kind":"interrupted"});return Ok(());},
        Err(error)=>{
            s.learning.source_semantic.assessment=json!({"state":"retained-original-evidence","diagnostic":error,"candidateActivated":false});
            if !error.starts_with("E_RESOURCE"){s.learning.source_semantic.pending_source_fit=false;s.learning.source_semantic.assessed_distinct=rows.len();}
        }
    }
    s.phase="interpret".into();s.blocker=Value::Null;Ok(())
}

#[cfg(test)]
mod generation_projection_tests{
    use super::*;
    #[test]
    fn original_confirmed_verb_span_joins_native_grammar_for_new_ground_statement(){
        let cancel=AtomicBool::new(false);
        let source=format!("utterance:{}",asterion_store::persistence::hash(b"original statement"));
        let confirmation=format!("utterance:{}",asterion_store::persistence::hash(b"original confirmation"));
        let original="Nexus acquires Knowledge.";
        let mut s=super::super::open(&json!({"text":"test response","sourceId":"fixture-generation-projection","language":"en"}),&cancel).unwrap();
        let antecedent=json!({"act":"assert","atoms":[{"predicate":"acquire","arguments":["nexus","knowledge"],"negative":false}]});
        let target=json!({"act":"assert","atoms":[{"predicate":"acquire","arguments":["control","memory"],"negative":false}]});
        let subject_path=json!([{"direction":"down","relation":"nsubj"}]);let object_path=json!([{"direction":"down","relation":"obj"}]);
        let row=json!({"originalSource":source,"confirmationSource":confirmation,"originalText":original,"originalSha256":asterion_store::persistence::hash(original.as_bytes()),"languageModelRevision":s.model["revision"],"ownerMeaningConfirmed":true,
            "meaning":antecedent,"meaningDigest":digest("control.source-semantic-choice-meaning",&antecedent).unwrap(),
            "hypothesis":{"meaningHypothesis":antecedent,"resolvedRoles":[
                {"pointer":"/atoms/0/arguments/0","sourceSpan":[0,5],"originalSurface":"Nexus","value":"nexus","observedDependencyPath":subject_path,"expectedDependencyPath":subject_path},
                {"pointer":"/atoms/0/predicate","sourceSpan":[6,14],"originalSurface":"acquires","value":"acquire","observedDependencyPath":[],"expectedDependencyPath":[]},
                {"pointer":"/atoms/0/arguments/1","sourceSpan":[15,24],"originalSurface":"Knowledge","value":"knowledge","observedDependencyPath":object_path,"expectedDependencyPath":object_path}]}});
        s.learning.source_semantic.order.push(source.clone());s.learning.source_semantic.observations.insert(source.clone(),row);
        s.answers=json!({"status":"supported","closureComplete":true,"conflicts":[]});
        let model_pin=s.model["revision"].clone();let derived=learned_generation_model(&s,&target,&cancel).unwrap().unwrap();
        assert_ne!(derived["revision"],model_pin);assert_eq!(s.model["revision"],model_pin);
        let mut q=json!({"model":derived,"meaning":target,"language":"en","grant":{"work":20000,"memoryBytes":128<<20}});
        for _ in 0..50{let r=language::realize(&q,&cancel).unwrap();if r["state"]!="suspended"{
            assert_eq!(r["state"],"realized","{r}");assert_eq!(r["text"],"Control acquires memory.");
            assert_eq!(r["selected"]["meaning"],target);
            let evidence=r["selected"]["evidence"].as_array().unwrap();assert!(evidence.contains(&json!(source))&&evidence.contains(&json!(confirmation)));
            s.learning.source_semantic.observations.remove(&source);
            assert!(learned_generation_model(&s,&target,&cancel).unwrap().is_none());return;
        }q["generationCheckpoint"]=r["generationCheckpoint"].clone();}
        panic!("source-scoped lexical generation never settled");
    }
}
