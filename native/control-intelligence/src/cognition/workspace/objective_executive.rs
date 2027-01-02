//! Objective-level state inside the ordinary Interaction. Existing native
//! structural meaning, source proof, discourse and executable mechanisms
//! supply the evidence. A selected mechanism is not itself a fulfilled goal.
use super::*;
const OUTCOME:&str="asterion.control.objective-outcome/1";
const GOAL_RELATION_MEANING:&str="original-goal-relation-meaning";
#[path="objective_executive/source_join.rs"] mod source_join;
#[derive(Clone,Debug,Serialize,Deserialize)]
#[serde(rename_all="camelCase")]
pub(super) struct Obligation{
    id:String,original_span:[usize;2],original_clause_sha256:String,kind:String,required:bool,
    #[serde(default)] meaning:Value,state:String,#[serde(default)] evidence_digests:Vec<String>,#[serde(default)] surface_state:String,
}
#[derive(Clone,Debug,Serialize,Deserialize)]
#[serde(rename_all="camelCase")]
pub(super) struct Executive{
    original_source:String,original_text:String,original_text_sha256:String,original_offset:u64,
    original_language:String,structural_contract_digest:Option<String>,
    obligations:Vec<Obligation>,#[serde(default)] source_segments:Vec<Value>,
    // Exact original acquired scope/attachment witnesses, not inferred
    // causal facts. They preserve dependent content across execution.
    #[serde(default,skip_serializing_if="Vec::is_empty")] meaning_dependencies:Vec<Value>,
    #[serde(default,skip_serializing_if="Vec::is_empty")] pragmatic_demands:Vec<Value>,
    #[serde(default)] selected_mechanism:Option<String>,
    #[serde(default)] attempts:Vec<Value>,
    #[serde(default)] source_tried:BTreeSet<String>,
    #[serde(default)] source_mechanism_work:BTreeMap<String,Value>,
    #[serde(default)] source_deferrals:BTreeMap<String,Value>,
    #[serde(default)] read_alternative_active:bool,
    #[serde(default)] source_alternative_contributions:Vec<Value>,
    #[serde(default)] source_gap_signatures:BTreeSet<String>,
    #[serde(default)] common_parse_result:Option<Value>,
    #[serde(default)] common_source_parse_attempted:bool,
    #[serde(default)] common_source_parse_checkpoint:Option<Value>,
    #[serde(default)] common_parse_started:bool,
    #[serde(default)] common_parse_finished:bool,
    #[serde(default)] terminal_observed:bool,
    #[serde(default)] terminal_content_observers_ran:bool,
    #[serde(default)] independent_scope_attempted:bool,
    #[serde(default)] deferred_source_scopes:Vec<[usize;2]>,
    #[serde(default)] active_scope:Option<[usize;2]>,
    #[serde(default)] contributions:Vec<Value>,
    #[serde(default)] original_contribution:Option<Value>,
    #[serde(default)] ordinary_reconsideration_attempted:bool,
}
fn sha(text:&str)->String{asterion_store::persistence::hash(text.as_bytes())}
fn bounds(text:&str,v:&Value)->Option<[usize;2]>{let a=usize::try_from(v[0].as_u64()?).ok()?;let b=usize::try_from(v[1].as_u64()?).ok()?;(a<b&&text.get(a..b).is_some()).then_some([a,b])}
fn row_bounds(text:&str,row:&Value)->Option<[usize;2]>{
    let mut spans=row["sourceSpans"].as_array().into_iter().flatten().filter_map(|s|bounds(text,s)).collect::<Vec<_>>();
    if let Some(span)=bounds(text,&row["predicateSpan"]){spans.push(span);}
    let a=spans.iter().map(|s|s[0]).min()?;let b=spans.iter().map(|s|s[1]).max()?;Some([a,b])
}
fn obligation(source:&str,text:&str,span:[usize;2],kind:&str,required:bool,meaning:Value)->Result<Obligation,String>{
    let original=text.get(span[0]..span[1]).ok_or("E_INTEGRITY: original objective scope coordinates")?;
    let pin=sha(original);let id=digest("control.original-objective-obligation",&json!([source,sha(text),span,kind,meaning["clauseId"],meaning["predicateSpan"]]))?;
    Ok(Obligation{id,original_span:span,original_clause_sha256:pin,kind:kind.into(),required,meaning,state:"unresolved".into(),evidence_digests:vec![],surface_state:"pending".into()})
}
/// Reconcile actual independently acquired structural alternatives with
/// original predicate identity. An earlier greedy category is not a permanent
/// ceiling on the objective. Preserve competing readings; only an exact
/// original lexical category witness plus explicit alternate directive
/// morphology can introduce a newly required unresolved action. Nothing here
/// establishes operation authority or completion.
fn retain_competing_source_obligations(source:&str,text:&str,contract:&Value,obligations:&mut Vec<Obligation>)->Result<Vec<Value>,String>{
    let mut dependencies=Vec::new();
    if contract["originalObjective"]!=text||contract["originalSha256"]!=sha(text)||contract["actualSourceAdaptiveAlternativeCoverageProfile"]!="native-source-adaptive-structural-alternatives/1"{return Ok(dependencies);}
    let graph_pin=digest("control.original-objective-competing-structure",contract)?;
    for alternate in contract["alternativeStructuralReadings"].as_array().into_iter().flatten(){
        if alternate["actualCandidateMeaningNotEstablished"]!=true{continue;}
        for row in alternate["alternativeOriginalObligations"].as_array().into_iter().flatten(){
            let Some(span)=bounds(text,&row["predicateSpan"])else{continue;};
            if text.get(span[0]..span[1])!=row["originalPredicate"].as_str()||row["alternativeSourceStructureOnly"]!=true||row["meaningEstablished"]!=false{continue;}
            if let Some(old)=obligations.iter_mut().find(|o|o.meaning["predicateSpan"]==row["predicateSpan"]){
                let mut readings=old.meaning["independentStructuralReadings"].as_array().cloned().unwrap_or_default();
                if !readings.contains(row){readings.push(row.clone());old.meaning["independentStructuralReadings"]=json!(readings);}
            }
        }
    }
    for potential in contract["unresolvedPotentialObligations"].as_array().into_iter().flatten(){
        let Some(predicate)=bounds(text,&potential["predicateSpan"])else{continue;};
        if potential["requiredIndependentMeaningResolution"]!=true||potential["meaningEstablished"]!=false||text.get(predicate[0]..predicate[1])!=potential["originalPredicate"].as_str(){continue;}
        let Some(token)=contract["sourceTokens"].as_array().into_iter().flatten().find(|r|r["originalSpan"]==potential["predicateSpan"]&&r["tokenId"]==potential["originalPrimaryTokenId"])else{continue;};
        let lexical=contract["actualOriginalLexicallyGroundedCompetingCategoryEvidence"].as_array().into_iter().flatten().find(|r|
            r["actualOriginalSourceSpan"]==potential["predicateSpan"]&&r["actualOriginalToken"]==*token&&r["actualOriginalLexicalVerbConceptIds"].as_array().is_some_and(|v|!v.is_empty())&&r["actualSourceLexicalCategoryNotFinalMeaning"]==true);
        let readings=potential["competingActionReadings"].as_array().map(Vec::as_slice).unwrap_or(&[]);
        let candidates=readings.iter().filter(|r|r["predicateSpan"]==potential["predicateSpan"]&&r["alternativeSourceStructureOnly"]==true&&r["meaningEstablished"]==false).cloned().collect::<Vec<_>>();
        let mut candidate_spans=candidates.iter().filter_map(|r|row_bounds(text,r));let child=candidate_spans.next().unwrap_or(predicate);
        let parent=candidates.first().and_then(|r|bounds(text,&r["sourceSentenceByteSpan"])).unwrap_or(child);
        let exact=json!({"originalObjectiveSha256":sha(text),"originalStructureGraphDigest":graph_pin,"parentScope":parent,"childScope":child,
          "actualStructuralAttachment":"competing-original-predicate-role","actualOriginalPredicateSpan":predicate,"actualOriginalCompetingActionReadings":candidates,
          "actualExactOriginalLexicalCategoryWitness":lexical,"actualDependencyMayChangeWholeObjective":lexical.is_some(),"actualScopeHypothesisOnly":true,"externalEffectsAuthorized":false});
        if !dependencies.contains(&exact){dependencies.push(exact);}
        if lexical.is_none()||obligations.iter().any(|o|o.required&&o.meaning["predicateSpan"]==potential["predicateSpan"]){continue;}
        let Some(chosen)=candidates.iter().find(|r|r["directiveMorphology"]==true&&matches!(r["parentRelation"].as_str(),Some("root"|"conj"|"parataxis"))&&r["originalPrimaryTokenId"]==token["tokenId"])else{continue;};
        let Some(span)=row_bounds(text,chosen)else{continue;};let mut row=chosen.clone();row["clauseId"]=token["tokenId"].clone();
        row["actualRequiredOriginalAlternativeResolution"]=true.into();row["independentStructuralReadings"]=json!(candidates);
        let kind=if row["negativeDirectiveSignal"]==true{"constraint"}else{"requested-outcome"};
        obligations.push(obligation(source,text,span,kind,true,row)?);
    }
    Ok(dependencies)
}
impl Executive{
    /// Conservative exact-content accounting over the common executive.
    /// Source-derived JSON proof contributions are counted directly without
    /// serializing the same large retained graphs on every cognitive phase.
    pub(super) fn admission_extent(&self)->Result<u64,String>{
        let mut bytes=4096u64;
        macro_rules! fields{($($f:ident),+)=>{$(bytes=bytes.saturating_add(super::serialized_extent(&self.$f)?);)+};}
        fields!(original_source,original_text,original_text_sha256,original_offset,original_language,structural_contract_digest,
            selected_mechanism,source_tried,read_alternative_active,source_gap_signatures,common_source_parse_attempted,common_parse_started,common_parse_finished,
            terminal_observed,terminal_content_observers_ran,independent_scope_attempted,deferred_source_scopes,active_scope,ordinary_reconsideration_attempted);
        for rows in [&self.source_segments,&self.meaning_dependencies,&self.pragmatic_demands,&self.attempts,&self.source_alternative_contributions,&self.contributions]{bytes=bytes.saturating_add(super::json_rows_wire_extent(rows));}
        for v in [&self.common_parse_result,&self.common_source_parse_checkpoint,&self.original_contribution]{bytes=bytes.saturating_add(v.as_ref().map(super::json_wire_extent).unwrap_or(4));}
        for entries in [&self.source_mechanism_work,&self.source_deferrals]{for (key,value) in entries{bytes=bytes.saturating_add(super::serialized_extent(key)?).saturating_add(super::json_wire_extent(value)).saturating_add(2);}}
        bytes=bytes.saturating_add(2);
        for o in &self.obligations{
            // Exact small scalar fields plus JSON meaning and a conservative
            // object/property-name envelope. No proof evidence is omitted.
            bytes=bytes.saturating_add(256).saturating_add(super::serialized_extent(&o.id)?)
              .saturating_add(super::serialized_extent(&o.original_span)?).saturating_add(super::serialized_extent(&o.original_clause_sha256)?)
              .saturating_add(super::serialized_extent(&o.kind)?).saturating_add(super::serialized_extent(&o.required)?)
              .saturating_add(super::json_wire_extent(&o.meaning)).saturating_add(super::serialized_extent(&o.state)?)
              .saturating_add(super::serialized_extent(&o.evidence_digests)?).saturating_add(super::serialized_extent(&o.surface_state)?);
        }
        Ok(bytes)
    }
    fn new(s:&Interaction)->Result<Self,String>{
        let text=s.compound["originalText"].as_str().unwrap_or(&s.text);let offset=s.compound["originalOffset"].as_u64().unwrap_or(s.source_text_origin_offset);let span=[0,text.len()];let root=obligation(&s.source,text,span,"whole-objective",true,Value::Null)?;
        Ok(Self{original_source:s.source.clone(),original_text:text.to_owned(),original_text_sha256:sha(text),original_offset:offset,original_language:s.language.clone(),structural_contract_digest:None,obligations:vec![root],source_segments:vec![],meaning_dependencies:vec![],pragmatic_demands:vec![],selected_mechanism:None,attempts:vec![],source_tried:BTreeSet::new(),source_mechanism_work:BTreeMap::new(),source_deferrals:BTreeMap::new(),read_alternative_active:false,source_alternative_contributions:vec![],source_gap_signatures:BTreeSet::new(),common_parse_result:None,common_source_parse_attempted:false,common_source_parse_checkpoint:None,common_parse_started:false,common_parse_finished:false,terminal_observed:false,terminal_content_observers_ran:false,independent_scope_attempted:false,deferred_source_scopes:vec![],active_scope:None,contributions:vec![],original_contribution:None,ordinary_reconsideration_attempted:false})
    }
    fn valid(&self,s:&Interaction)->bool{
        self.original_source==s.source&&sha(&self.original_text)==self.original_text_sha256&&self.obligations.iter().all(|o|self.original_text.get(o.original_span[0]..o.original_span[1]).is_some_and(|v|sha(v)==o.original_clause_sha256))&&
        self.meaning_dependencies.iter().all(|r|r["originalObjectiveSha256"]==self.original_text_sha256&&r["externalEffectsAuthorized"]==false&&
            bounds(&self.original_text,&r["parentScope"]).is_some()&&bounds(&self.original_text,&r["childScope"]).is_some())&&
        self.pragmatic_demands.iter().all(|r|r["originalObjectiveSha256"]==self.original_text_sha256&&r["externalEffectsAuthorized"]==false&&
            bounds(&self.original_text,&r["originalDemandSpan"]).is_some()&&bounds(&self.original_text,&r["originalRequestedScope"]).is_some())&&
        if let Some([a,b])=self.active_scope{self.original_text.get(a..b)==Some(s.text.as_str())&&self.original_offset.checked_add(a as u64)==Some(s.source_text_origin_offset)}else{self.original_text==s.text||compound::active(s)||s.discourse["nativeMixedDialogueExecution"].is_object()&&open_dialogue::mixed_execution_valid(s)}
    }
    fn apply_contract(&mut self,contract:&Value)->Result<(),String>{
        if contract["originalObjective"]!=self.original_text||contract["originalSha256"]!=self.original_text_sha256{return Ok(());}
        let rows=contract["candidateObligations"].as_array().map(Vec::as_slice).unwrap_or(&[]);let requested=control_language_structure::discourse::requested_content_clauses(contract);
        let mut next=Vec::new();
        // Preserve actual original topology and role spans, including
        // negation/conditions; nested clauses describe dependencies instead
        // of silently becoming independent executable requests.
        for row in rows{
            let Some(span)=row_bounds(&self.original_text,row)else{continue;};
            let force=control_language_structure::discourse::original_clause_request_force(contract,row);
            let primary=super::source_requested_operation::primary_scope(row,rows)||force["actualOriginalControlledOwnerOutcome"].is_object();
            let negative=row["negativeDirectiveSignal"]==true;
            let selected=requested.iter().any(|r|r["clauseId"]==row["clauseId"]);
            let constraint=negative||row["parentRelation"]=="advcl"&&selected;
            let required=constraint||primary&&selected;
            let kind=if constraint{"constraint"}else if primary&&selected{"requested-outcome"}else{"context-or-dependent-meaning"};
            next.push(obligation(&self.original_source,&self.original_text,span,kind,required,row.clone())?);
        }
        let segments=contract["actualOriginalRequestSentenceSegments"].as_array().cloned().unwrap_or_default();
        // An explicit original question cannot disappear merely because
        // the acquired predicate or dependency graph did not recover it.
        // Leave the entire exact question available for ordinary reasoning
        // and for the alternative native scope agenda.
        retain_unmapped_questions(&self.original_source,&self.original_text,&segments,&mut next)?;
        for evidence in retain_competing_source_obligations(&self.original_source,&self.original_text,contract,&mut next)?{if !self.meaning_dependencies.contains(&evidence){self.meaning_dependencies.push(evidence);}}
        if !next.iter().any(|r|r.required){return Ok(());}
        self.structural_contract_digest=Some(digest("control.original-objective-structure",contract)?);
        self.source_segments=segments;
        next.extend(self.obligations.iter().filter(|o|o.kind==GOAL_RELATION_MEANING).cloned());self.obligations=next;self.retain_meaning_dependencies(contract)?;Ok(())
    }
    /// Incorporate the actual shared acquired structural scope graph. Only
    /// exact original clause/token identities are admitted. Attached content
    /// can constrain an objective without becoming a separate executable
    /// command; competing attachments remain distinct structural hypotheses.
    fn retain_meaning_dependencies(&mut self,contract:&Value)->Result<(),String>{
        if contract["originalObjective"]!=self.original_text||contract["originalSha256"]!=self.original_text_sha256{return Ok(());}
        let graph=&contract["originalStructuralScopeGraph"];
        let Some(linguistic_pin)=control_language_structure::discourse::original_linguistic_scope_digest(contract)else{return Ok(());};
        if graph["schema"]!="asterion.control.original-scoped-role-graph/1"||graph["originalSourceSha256"]!=linguistic_pin||graph["externalEffectsAuthorized"]!=false{return Ok(());}
        let row_index=contract["candidateObligations"].as_array().into_iter().flatten().filter_map(|r|Some((r["clauseId"].as_u64()?,r))).collect::<BTreeMap<_,_>>();
        let clause_index=graph["clauses"].as_array().into_iter().flatten().filter_map(|r|Some((r["clauseTokenId"].as_u64()?,r))).collect::<BTreeMap<_,_>>();
        let graph_pin=digest("control.original-objective-scoped-dependency-graph",graph)?;
        // Why/when/how/what/capability are meaning requirements of the
        // original goal, not interchangeable requests for any fact.
        // Consume the actual acquired source operator alternatives and
        // their exact owner speech-force attachment.
        let demands=&graph["actualScopedPragmaticDemandGraph"];
        if demands["schema"]=="asterion.control.source-scoped-pragmatic-demand-graph/1"&&demands["actualOriginalSourceSha256"]==linguistic_pin&&
            demands["actualOriginalSharedRequestForceReconciled"]==true&&demands["externalEffectsAuthorized"]==false{
            for row in demands["actualExactIndependentDemandOccurrences"].as_array().into_iter().flatten(){
                let occurrence=&row["actualOriginalDemandOccurrence"];let Some(span)=bounds(&self.original_text,&occurrence["originalSpan"])else{continue;};
                if self.original_text.get(span[0]..span[1])!=occurrence["originalText"].as_str(){continue;}
                let mut families=row["actualDemandMeaningAlternatives"]["candidateSemanticOperatorFamilies"].as_array().cloned().unwrap_or_default();
                families.sort_by_key(Value::to_string);families.dedup();if families.is_empty(){continue;}
                let owner=row["actualEmbeddedDemandContentOfOriginalPrimaryRequestCandidate"]["actualPrimaryRequestClauseTokenId"].as_u64().or_else(||row["actualNearestOriginalClauseTokenId"].as_u64());
                let scope=owner.and_then(|owner|row_index.get(&owner).and_then(|r|row_bounds(&self.original_text,r))).unwrap_or(span);
                let witness=digest("control.actual-original-pragmatic-demand",row)?;
                let record=json!({"originalObjectiveSha256":self.original_text_sha256,"originalStructureGraphDigest":graph_pin,"actualOriginalPragmaticDemandEvidenceDigest":witness,
                    "originalDemandSpan":span,"originalRequestedScope":scope,"actualOriginalDemandSemanticAlternatives":families,"actualOriginalDemandRole":row["actualOriginalDemandRole"],
                    "actualIndependentOwnerRequestForceCandidate":row["actualIndependentOwnerRequestForceCandidate"],"actualEmbeddedDemandOfOriginalRequest":row["actualEmbeddedDemandContentOfOriginalPrimaryRequestCandidate"],
                    "actualContextualReadOnlyDemandMayNeedPriorObjective":row["actualContextualReadOnlyDemandMayNeedPriorObjective"],"actualOriginalStructuralRequestForce":row["actualOriginalStructuralRequestForce"],"actualDemandMeaningAlternativesNotResolvedByStructure":true,"externalEffectsAuthorized":false});
                if !self.pragmatic_demands.contains(&record){self.pragmatic_demands.push(record);}
            }
            for row in demands["actualTemporalQualifierScopes"].as_array().into_iter().flatten(){
                let occurrence=&row["actualOriginalTemporalRole"]["actualRoleHead"];let Some(span)=bounds(&self.original_text,&occurrence["originalSpan"])else{continue;};
                if self.original_text.get(span[0]..span[1])!=occurrence["originalText"].as_str(){continue;}
                let owner=row["actualQualifiedClauseTokenId"].as_u64();let scope=owner.and_then(|id|row_index.get(&id).and_then(|r|row_bounds(&self.original_text,r))).unwrap_or(span);
                let record=json!({"originalObjectiveSha256":self.original_text_sha256,"originalStructureGraphDigest":graph_pin,
                    "actualOriginalPragmaticDemandEvidenceDigest":digest("control.actual-original-temporal-qualifier",row)?,
                    "originalDemandSpan":span,"originalRequestedScope":scope,"actualOriginalDemandSemanticAlternatives":["original-temporal-qualifier"],
                    "actualOriginalTemporalRole":row["actualOriginalTemporalRole"],"actualOriginalTemporalOperatorReadings":row["actualOriginalTemporalOperatorReadings"],
                    "actualClockTimeOrDeadlineNotYetIndependentlyGrounded":true,"actualDemandMeaningAlternativesNotResolvedByStructure":true,"externalEffectsAuthorized":false});
                if !self.pragmatic_demands.contains(&record){self.pragmatic_demands.push(record);}
            }
        }
        for edge in graph["scopeEdges"].as_array().into_iter().flatten(){
            let (Some(parent),Some(child))=(edge["parentClauseTokenId"].as_u64(),edge["childClauseTokenId"].as_u64())else{continue;};
            let (Some(p),Some(ch))=(row_index.get(&parent).copied(),row_index.get(&child).copied())else{continue;};
            let (Some(ps),Some(cs))=(row_bounds(&self.original_text,p),row_bounds(&self.original_text,ch))else{continue;};
            let (Some(p_pred),Some(c_pred))=(bounds(&self.original_text,&p["predicateSpan"]),bounds(&self.original_text,&ch["predicateSpan"]))else{continue;};
            if parent==child||p_pred==c_pred||p["sentence"]!=ch["sentence"]{continue;}
            let relation=edge["actualPredictedAttachment"].as_str().unwrap_or("");
            let Some(frame)=clause_index.get(&child)else{continue;};
            let hard_attached=!matches!(relation,"conj"|"parataxis")||
                frame["hasIndependentSubject"]!=true||frame["localOperatorWitnesses"].as_array().is_some_and(|a|!a.is_empty())||
                clause_index.get(&parent).is_some_and(|v|v["localOperatorWitnesses"].as_array().is_some_and(|a|!a.is_empty()))||
                edge["originalOperatorMarkers"].as_array().is_some_and(|markers|markers.iter().any(|m|m["candidateOperatorMeanings"].as_array().is_some_and(|a|a.iter().any(|v|v!="coordination-scope-unresolved"))));
            let controlled=demands["actualOriginalAddressedVolitionalOutcomeCandidates"].as_array().into_iter().flatten().find(|r|
                r["actualOriginalOwnerVolitionalClauseTokenId"].as_u64()==Some(parent)&&r["actualOriginalAddressedOutcomeClauseTokenId"].as_u64()==Some(child)&&
                r["actualDirectFirstPersonVolitionalOutcomeCandidate"]==true&&r["externalEffectsAuthorized"]==false);
            let exact=json!({"originalObjectiveSha256":self.original_text_sha256,"originalStructureGraphDigest":graph_pin,"originalStructureRevision":graph["sourceStructureRevision"],
                "actualOriginalControlledOwnerOutcome":controlled,"parentScope":ps,"childScope":cs,"parentPredicateSpan":p_pred,"childPredicateSpan":c_pred,"actualStructuralAttachment":relation,
                "actualAttachedOperatorWitnesses":edge["originalOperatorMarkers"],"actualChildLocalOperatorWitnesses":frame["localOperatorWitnesses"],
                "actualAcquiredCompositionalScopeAlternatives":edge["actualCompositionalRelationScopeAlternatives"],
                "actualPossibleImplicitControllerSourceRoles":frame["possibleImplicitControllerSourceRoles"],"actualDependencyMayChangeWholeObjective":hard_attached,
                "actualScopeHypothesisOnly":true,"logicalCausalRelationEstablished":false,"externalEffectsAuthorized":false});
            if !self.meaning_dependencies.contains(&exact){self.meaning_dependencies.push(exact);}
        }
        // Separate sentences can refer back to an earlier answer or source
        // participant. Original third-person/demonstrative role witnesses
        // mark a possible dependence, not a guessed identity. Do not isolate
        // such a question from the scope that could give it meaning.
        let segments=contract["actualOriginalRequestSentenceSegments"].as_array().map(Vec::as_slice).unwrap_or(&[]);
        for pair in segments.windows(2){
            let (Some(parent),Some(child))=(bounds(&self.original_text,&pair[0]["byteSpan"]),bounds(&self.original_text,&pair[1]["byteSpan"]))else{continue;};
            if parent[1]>child[0]||pair[1]["questionPunctuation"]!=true{continue;}
            let refs=contract["sourceTokens"].as_array().into_iter().flatten().filter(|t|{
                let tag=t["observedStructuralTag"].as_str().unwrap_or("");
                bounds(&self.original_text,&t["originalSpan"]).is_some_and(|[a,b]|a>=child[0]&&b<=child[1])&&
                    ((t["partOfSpeech"]=="PRON"&&tag.contains("PronType=Prs")&&tag.contains("Person=3"))||tag.contains("PronType=Dem")||t["dependentRole"]=="ref")
            }).collect::<Vec<_>>();
            if refs.is_empty(){continue;}
            let exact=json!({"originalObjectiveSha256":self.original_text_sha256,"originalStructureGraphDigest":graph_pin,"parentScope":parent,"childScope":child,
                "actualStructuralAttachment":"potential-discourse-reference","actualOriginalReferenceWitnesses":refs,"actualDependencyMayChangeWholeObjective":true,
                "actualScopeHypothesisOnly":true,"referencedParticipantIdentityEstablished":false,"externalEffectsAuthorized":false});
            if !self.meaning_dependencies.contains(&exact){self.meaning_dependencies.push(exact);}
        }
        Ok(())
    }
}
fn retain_unmapped_questions(source:&str,text:&str,segments:&[Value],obligations:&mut Vec<Obligation>)->Result<(),String>{
    for segment in segments{
        if segment["questionPunctuation"]!=true{continue;}
        let Some([a,b])=bounds(text,&segment["byteSpan"])else{continue;};
        let raw=&text[a..b];
        // The acquired segment is only an explicit question witness when
        // its original bytes actually contain the terminal punctuation.
        if !raw.trim_end().ends_with(['?','？']){continue;}
        if obligations.iter().any(|r|r.required&&r.kind!="constraint"&&a<=r.original_span[0]&&r.original_span[1]<=b){continue;}
        obligations.push(obligation(source,text,[a,b],"uninterpreted-question-scope",true,json!({
            "actualOriginalQuestionSegment":segment,"actualOriginalScopeNotYetInterpreted":true,
            "actualStructuralMeaningEstablished":false}))?);
    }Ok(())
}
/// The ordinary first-pass graph is a proposal, not permanent authority.
/// Independently acquired semantic structure may expose an original
/// request it missed. Merge by exact predicate source identity and retain
/// all earlier proof records; a new scope can never retroactively inherit
/// a whole-response success.
pub(super) fn reconcile_analyzed_contract(s:&mut Interaction,contract:&Value)->Result<(),String>{
    ensure(s)?;
    let Some(e)=s.executive.as_mut()else{return Ok(());};
    if e.active_scope.is_some()||e.original_text!=s.text||contract["originalObjective"]!=e.original_text||
       contract["originalSha256"]!=e.original_text_sha256{return Ok(());}
    if e.structural_contract_digest.is_none(){return e.apply_contract(contract);}
    e.retain_meaning_dependencies(contract)?;
    let rows=contract["candidateObligations"].as_array().map(Vec::as_slice).unwrap_or(&[]);
    let selected=control_language_structure::discourse::requested_content_clauses(contract);
    let segments=contract["actualOriginalRequestSentenceSegments"].as_array().map(Vec::as_slice).unwrap_or(&[]);
    let mut added=Vec::new();
    for row in rows{
        let force=control_language_structure::discourse::original_clause_request_force(contract,row);
        if !selected.iter().any(|r|r["clauseId"]==row["clauseId"])||
           !(super::source_requested_operation::primary_scope(row,rows)||force["actualOriginalControlledOwnerOutcome"].is_object()){continue;}
        let Some(span)=row_bounds(&e.original_text,row)else{continue;};
        let predicate=&row["predicateSpan"];if bounds(&e.original_text,predicate).is_none(){continue;}
        let explicit=force["actualPositiveOriginalRequestForceCandidate"]==true||row["negativeDirectiveSignal"]==true||
            segments.iter().any(|seg|seg["root"]==row["clauseId"]&&seg["questionPunctuation"]==true);
        if !explicit{continue;}
        // Same source predicate => alternative relationship hypothesis,
        // not an additional command. Different original source predicates
        // remain independently evaluable.
        if let Some(old)=e.obligations.iter_mut().find(|r|r.required&&r.meaning["predicateSpan"]==*predicate){
            if old.meaning["independentStructuralReadings"].as_array().is_none_or(|v|!v.contains(row)){
                let mut alternatives=old.meaning["independentStructuralReadings"].as_array().cloned().unwrap_or_default();
                if old.meaning["originalArgumentRoles"]!=row["originalArgumentRoles"]||old.meaning["negativeDirectiveSignal"]!=row["negativeDirectiveSignal"]||old.meaning["parentRelation"]!=row["parentRelation"]{
                    alternatives.push(row.clone());old.meaning["independentStructuralReadings"]=json!(alternatives);
                }
            }
            continue;
        }
        // The richer source process may establish the actual controlled
        // owner outcome where the earlier structure saw only its matrix
        // desire. Retain the matrix as exact operative context, but do
        // not continue treating a statement of desire as a separate task.
        if let Some(matrix)=force["actualOriginalControlledOwnerOutcome"]["actualOriginalVolitionalPredicate"]["originalSpan"].as_array(){
          for old in e.obligations.iter_mut().filter(|o|o.required&&o.meaning["predicateSpan"].as_array()==Some(matrix)&&o.meaning["directiveMorphology"]!=true&&o.meaning["negativeDirectiveSignal"]!=true){
            old.required=false;old.kind="context-or-dependent-meaning".into();old.surface_state="context-only".into();
          }
        }
        let kind=if row["negativeDirectiveSignal"]==true{"constraint"}else{"requested-outcome"};
        // A preexisting uninterpreted question is its enclosing original
        // scope, not a second request; refine it without discarding history
        // or granting fulfillment to the newly discovered meaning.
        if kind=="requested-outcome"{
            if let Some(old)=e.obligations.iter_mut().find(|r|r.kind=="uninterpreted-question-scope"&&r.original_span[0]<=span[0]&&span[1]<=r.original_span[1]){
                old.meaning["actualRecoveredOriginalScopeCandidate"]=row.clone();
                old.state="unresolved".into();old.evidence_digests.clear();
                old.required=false;old.kind="context-or-dependent-meaning".into();
            }
        }
        let item=obligation(&e.original_source,&e.original_text,span,kind,true,row.clone())?;
        added.push(item.id.clone());e.obligations.push(item);
    }
    let before=e.obligations.len();
    for evidence in retain_competing_source_obligations(&e.original_source,&e.original_text,contract,&mut e.obligations)?{if !e.meaning_dependencies.contains(&evidence){e.meaning_dependencies.push(evidence);}}
    retain_unmapped_questions(&e.original_source,&e.original_text,segments,&mut e.obligations)?;
    added.extend(e.obligations[before..].iter().map(|o|o.id.clone()));
    if e.source_segments.is_empty()&&!segments.is_empty(){e.source_segments=segments.to_vec();}
    if !added.is_empty(){
        e.terminal_observed=false;
        e.attempts.push(json!({"mechanism":"native-independent-objective-reconciliation","actualIndependentStructureDigest":digest("control.independent-original-objective-structure",contract)?,"actualNewOrRefinedObligationIds":added,
            "actualOriginalScopeRequiresOwnEvidence":true,"effectAuthorityGranted":false}));
    }
    Ok(())
}
pub(super) fn valid(s:&Interaction)->bool{s.executive.as_ref().is_none_or(|e|e.valid(s))}
/// One native original-language structural acquisition is shared by the
/// whole objective, document/visual reasoning and subsequent specialists.
/// An unavailable structural model leaves the original objective intact.
pub(super) fn ensure(s:&mut Interaction)->Result<(),String>{if s.executive.is_none()&&s.phase!="deleted"{s.executive=Some(Executive::new(s)?);}Ok(())}
/// The common executive retains model-originated solution hypotheses on the
/// same immutable original objective as structured alternatives. No proof,
/// capability qualification or authority is created by a learned proposal.
pub(super) fn retain_common_learned_hypothesis(s:&mut Interaction,identity:&str){
 if let Some(e)=s.executive.as_mut(){if e.original_text!=s.text||e.original_source!=s.source||e.attempts.iter().any(|r|r["actualCommonLearnedProposalDigest"]==identity){return;}e.attempts.push(json!({"mechanism":"native-learned-objective-proposal","actualCommonLearnedProposalDigest":identity,"actualOriginalObjectiveSha256":e.original_text_sha256,"actualCompetingMethodMaterialRetained":true,"actualWholeObjectiveNotEstablishedByProposal":true,"externalEffectsAuthorized":false}));}
}

pub(super) fn prepare(s:&mut Interaction,grant:&Value,c:&AtomicBool)->Result<(),String>{
    ensure(s)?;
    if s.executive.as_ref().is_some_and(|e|e.active_scope.is_some()||e.original_text!=s.text)||compound::active(s){return Ok(());}
    let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);
    const PROFILE:&str="native-source-pragmatic-composition/4";
    let cached=super::source_requested_operation::cached_contract_for_current_grant(s,memory).cloned();
    let cached_digest=cached.as_ref().map(|contract|digest("control.original-objective-structure",contract)).transpose()?;
    if let Some(e)=s.executive.as_ref(){
        let previous=e.attempts.iter().rev().find(|a|a["mechanism"]=="native-original-request-structure"&&a["actualSourcePragmaticCompositionProfile"]==PROFILE);
        if let Some(pin)=cached_digest.as_deref(){
          if e.structural_contract_digest.as_deref()==Some(pin)||previous.is_some_and(|r|r["actualAcquiredOriginalStructureDigest"]==pin){if let Some(contract)=cached.as_ref(){super::source_activity_lifecycle_context::acquire(s,contract,grant,c)?;}return Ok(());}
        }else if previous.is_some_and(|r|r["actualAcquisitionMemoryGrant"].as_u64().is_some_and(|n|n>=memory)){return Ok(());}
    }
    let contract=if let Some(contract)=cached{contract}else{
        let language=super::source_requested_operation::language_for_structure(s,grant)?;
        let model=if language=="en"{control_language_structure::embedded::model(memory/2).ok()}else{control_language_structure::multilingual_pack::get(&language,memory/2).ok().flatten().map(|p|&p.model)};
        if let Some(model)=model{super::source_requested_operation::request_contract(s,model,memory,c)?}else{Value::Null}
    };
    let digest=if contract.is_object(){Some(digest("control.original-objective-structure",&contract)?)}else{None};
    if contract.is_object(){reconcile_analyzed_contract(s,&contract)?;super::source_activity_lifecycle_context::acquire(s,&contract,grant,c)?;}
    if let Some(e)=s.executive.as_mut(){e.attempts.push(json!({"mechanism":"native-original-request-structure","actualSourcePragmaticCompositionProfile":PROFILE,
      "actualAcquisitionMemoryGrant":memory,"actualAcquiredOriginalStructureDigest":digest,"originalStructureAvailable":e.structural_contract_digest.is_some(),
      "actualPragmaticAcquisitionDeferred":contract["actualPragmaticDemandAcquisitionDeferred"].is_object(),
      "meaningEstablished":false,"effectAuthorityGranted":false}));}
    Ok(())
}

// Preserve meaning failures separately from the work or answer they constrain.
// A flattened successful atom or a specialist's whole-span answer cannot
// certify an original unresolved attachment. The relation scope is renewable:
// a verified replacement of the actual original reading can discharge the
// *meaning* obligation without proving the desired result occurred.
fn retain_original_goal_relation_meaning(s:&mut Interaction)->Result<(),String>{
    let records=dialogue::current_conditional_goal_records(s);
    if records.is_empty(){return Ok(());}
    let Some(e)=s.executive.as_mut()else{return Ok(());};
    let Some(delta)=s.source_text_origin_offset.checked_sub(e.original_offset).and_then(|v|usize::try_from(v).ok())else{return Ok(());};
    let Some(end)=delta.checked_add(s.text.len())else{return Ok(());};
    let scope=[delta,end];
    if e.original_text.get(delta..end)!=Some(s.text.as_str()){return Ok(());}
    let incomplete=records.iter().filter(|r|r["conditionalGoalReading"]["actualOriginalGoalRelationScopeUnresolved"]==true||r["conditionalGoalReading"]["actualOriginalRelationReadingSelectionUnresolved"]==true).collect::<Vec<_>>();
    let conflicting=records.len()>1;
    let selected=&s.meaning["actualOriginalConditionalGoalRecord"];
    let independent_complete=if incomplete.is_empty()&&!conflicting{
        let r=&records[0];(selected["digest"]==r["digest"]&&r["conditionalGoalReading"]["actualAllOriginalRelationshipMeaningsEstablished"]==true&&r["conditionalGoalReading"]["allOriginalSourceTokensRepresented"]==true&&r["conditionalGoalReading"]["actualVolitionalForceUnresolved"]!=true).then_some(r)
    }else{None};
    if incomplete.is_empty()&&!conflicting{
        if let Some(record)=independent_complete{
            let proof=digest("control.exact-original-goal-relationship-meaning",&json!([s.source,scope,record["digest"]]))?;
            for o in e.obligations.iter_mut().filter(|o|o.kind==GOAL_RELATION_MEANING&&o.original_span==scope){
                o.state="fulfilled".into();o.evidence_digests=vec![proof.clone()];
                o.meaning["actualRecoveredOriginalRelationshipSourceDigest"]=record["digest"].clone();
            }
        }
        return Ok(());
    }
    let candidates=records.iter().map(|r|json!({
        "recordDigest":r["digest"],"originalGoalRoot":r["conditionalGoalReading"]["goalRoot"],
        "originalMatrixRoot":r["conditionalGoalReading"]["matrixRoot"],
        "originalRelationshipScopes":r["conditionalGoalReading"]["actualOriginalAdditionalGoalRelations"].as_array().into_iter().flatten().map(|rel|{
            let edge=&rel["originalRelationScopeEdge"];
            json!({"originalEdge":edge["actualOriginalRelationEdge"],"operatorAlternatives":edge["actualOriginalRelationScopeAlternatives"],
                "actualRelationMeaningUnresolved":edge["actualOriginalRelationMeaningUnresolved"],
                "actualParticipantMeaningEstablished":rel["content"]["actualOriginalRelationClauseMeaningEstablished"]})
        }).collect::<Vec<_>>()
    })).collect::<Vec<_>>();
    let meaning=json!({"actualOriginalScopeMeaningCandidates":candidates,"actualUnresolvedScopeMeaningNotOutcomeFailure":true,"externalEffectsAuthorized":false});
    if let Some(o)=e.obligations.iter_mut().find(|o|o.kind==GOAL_RELATION_MEANING&&o.original_span==scope){
        if o.meaning!=meaning||o.state=="fulfilled"{o.meaning=meaning;o.state="unresolved".into();o.surface_state="pending".into();o.evidence_digests.clear();e.terminal_observed=false;}
    }else{
        e.obligations.push(obligation(&e.original_source,&e.original_text,scope,GOAL_RELATION_MEANING,true,meaning)?);e.terminal_observed=false;
    }
    Ok(())
}
fn unresolved_original_goal_relation_meaning(s:&Interaction)->bool{
    let current=dialogue::current_conditional_goal_records(s);
    if current.len()>1||current.iter().any(|r|r["conditionalGoalReading"]["actualOriginalGoalRelationScopeUnresolved"]==true||r["conditionalGoalReading"]["actualOriginalRelationReadingSelectionUnresolved"]==true){return true;}
    s.executive.as_ref().is_some_and(|e|{
        let [a,b]=e.active_scope.unwrap_or([0,e.original_text.len()]);
        e.obligations.iter().any(|o|o.kind==GOAL_RELATION_MEANING&&o.state!="fulfilled"&&a<=o.original_span[0]&&o.original_span[1]<=b)
    })
}
fn refresh(s:&mut Interaction)->Result<(),String>{
    if s.executive.as_ref().is_some_and(|e|e.structural_contract_digest.is_none()&&e.active_scope.is_none()&&e.original_text==s.text){
        if let Some(contract)=super::source_requested_operation::cached_current_contract(s).cloned(){s.executive.as_mut().unwrap().apply_contract(&contract)?;}
    }retain_original_goal_relation_meaning(s)
}
pub(super) fn selected(s:&mut Interaction,mechanism:&str){
    if let Some(e)=s.executive.as_mut(){e.selected_mechanism=Some(mechanism.into());let attempt=json!({"mechanism":mechanism,"scope":e.active_scope,"phase":s.phase,"status":s.answers["status"],"actualSelectionNotWholeObjectiveProof":true});if e.attempts.last()!=Some(&attempt){e.attempts.push(attempt);}}
}
pub(super) fn read_only_scope(s:&Interaction)->bool{s.executive.as_ref().is_some_and(|e|e.active_scope.is_some()||e.read_alternative_active)}
pub(super) fn active_read_reconsideration(s:&Interaction)->bool{s.executive.as_ref().is_some_and(|e|e.read_alternative_active)}
/// Applicability comes from actual native interpretation and original
/// structural request scope rather than arbitrary words in owner text.
pub(super) fn actual_read_objective(s:&Interaction)->bool{
 if read_only_scope(s)||compound::is_read_only(&s.meaning)||
    s.meaning["act"]=="native-mixed-discourse"&&s.meaning["actualIndependentSpeechActOperations"].as_array().is_some_and(|ops|!ops.is_empty()&&ops.iter().all(|op|op["originalSpeechAct"]=="query")){return true;}
 if s.executive.as_ref().and_then(|e|e.common_parse_result.as_ref()).is_some_and(|r|{
    let candidates=r["interpretations"].as_array().map(Vec::as_slice).unwrap_or(&[]);!candidates.is_empty()&&candidates.iter().all(|i|compound::is_read_only(&i["meaning"]))
 }){return true;}
 super::source_requested_operation::cached_current_contract(s).is_some_and(|contract|
    contract["actualOriginalRequestSentenceSegments"].as_array().is_some_and(|segments|!segments.is_empty()&&segments.iter().all(|row|row["questionPunctuation"]==true))&&
    !contract["candidateObligations"].as_array().into_iter().flatten().any(|r|r["directiveMorphology"]==true))
}
pub(super) fn actual_partial(a:&Value)->bool{
    // Producers already express an unfinished original objective as a
    // typed negative fact. Preserve that meaning in every consumer of
    // partial evidence, not only in the terminal completion check. In
    // particular, a useful local answer with explicit outstanding scope
    // cannot increment the mechanism's whole resolved experience count.
    a["objectiveComplete"]==false||
    a["actualContextualPragmaticDemandReview"]["actualDemandAnswerNotFullyEstablished"]==true||
    a["actualOriginalSourceCompositionCoherence"]["actualSharedRoleAssignmentEstablished"]==false||
    a["nativePublicationWork"]["state"].as_str().is_some_and(|state|matches!(state,"unresolved"|"partial-native-artifact-source"))||
    a["actualUnresolvedOriginalScopes"].as_array().is_some_and(|v|!v.is_empty())||
    a["unresolvedObligations"].as_array().is_some_and(|v|!v.is_empty())||
    a["actualUnresolvedOriginalSourceObligations"].as_array().is_some_and(|v|!v.is_empty())||
    a["allAnswered"]==false||a["actualAllOriginalSourceObligationsFulfilled"]==false||
    ledger(a).is_some_and(|l|l["actualAllOriginalSourceObligationsFulfilled"]!=true||l["actualOriginalSourceObligationOutcomes"].as_array().into_iter().flatten().any(|r|r["state"]!="fulfilled"||r["originalEvidenceDigests"].as_array().is_none_or(|v|v.is_empty())))||
    a["actualNativeCompoundSourceRecovery"]["originallyUnrecognizedScopesRemainUnresolved"]==true||
    a["actualNativeUnifiedVisualScene"]["actualOrdinarySharedPerceptualSourceAcquisition"]["actualSourceGraphNotAdmittedOrInsufficient"]==true||
    a["actualOriginalDocumentProofAcquisition"]["state"]=="unresolved"||
    a["synthesis"]["body"]["actualStructuredSourceInventory"]["actualInventoryComplete"]==false||a["synthesis"]["body"]["nextResearchObjectives"].as_array().is_some_and(|v|!v.is_empty())||
    a["status"].as_str().is_some_and(|status|status.contains("unresolved")||status.contains("partial")||status.contains("blocked")||status.contains("incomplete"))||
    a["candidate"]["state"].as_str().is_some_and(|state|state.contains("unresolved")||state.contains("blocked"))||
    a["execution"]["state"].as_str().is_some_and(|state|state.contains("blocked")||state.contains("unresolved"))
}
pub(super) fn local_partial_experience(s:&Interaction,gap:Value)->Value{
    let l=ledger(&s.answers);
    let unresolved=l.into_iter().flat_map(|l|l["actualOriginalSourceObligationOutcomes"].as_array().into_iter().flatten()).filter(|row|row["state"]!="fulfilled").map(|r|json!({"originalSpan":r["originalSpan"],"originalClauseSha256":r["originalClauseSha256"],"nativeMeaningDigest":r["nativeMeaningDigest"],"actualState":r["state"],"originalEvidenceDigests":r["originalEvidenceDigests"]})).collect::<Vec<_>>();
    json!({"actualLocalOperationProducedPartialObjectiveEvidence":true,"originalSource":s.source,"originalObjectiveSha256":sha(&s.text),"answerStatus":s.answers["status"],"actualUnresolvedSourceProofScopes":unresolved,
        "actualOriginalSourceGraphIncomplete":s.answers["actualNativeUnifiedVisualScene"]["actualOrdinarySharedPerceptualSourceAcquisition"]["actualSourceGraphNotAdmittedOrInsufficient"],"actualOriginalUnrecognizedScope":s.answers["actualNativeCompoundSourceRecovery"]["originallyUnrecognizedScopesRemainUnresolved"],"actualProducerExplicitObjectiveCompletion":s.answers["objectiveComplete"],"actualOriginalUnresolvedSourceObligations":s.answers["actualUnresolvedOriginalSourceObligations"],"mechanismReportedGap":gap,"objectiveFulfillmentNotEstablished":true})
}
/// Verify local query delivery against actual current native beliefs. A
/// returned status or closure flag alone cannot certify supported/refuted
/// original content; source-specific conditional graphs use their own
/// independently pinned obligation ledgers instead.
struct QueryProofIndex<'a>{beliefs:BTreeMap<&'a str,&'a semantic::Belief>,grounded:BTreeSet<String>}
impl<'a> QueryProofIndex<'a>{
    fn for_queries(s:&'a Interaction,queries:&[Atom])->Self{
        // The reasoner already owns exact predicate/scalar indexes and
        // includes both polarities. Reopen precisely the candidate postings
        // necessary for this original query rather than hashing every belief
        // in a project's entire durable graph on each response validation.
        let mut slots=BTreeSet::new();let mut unique=BTreeSet::new();
        for atom in queries{
            let key=atom.key();if !unique.insert(key){continue;}
            let mut next=0;while let Some(slot)=s.knowledge.next_query_candidate(atom,next){
                next=slot.saturating_add(1);slots.insert(slot);
            }
        }
        let beliefs=slots.into_iter().filter_map(|slot|s.knowledge.beliefs.get(slot).and_then(Option::as_ref))
            .filter(|b|b.valid.contains(s.time)&&!b.epistemic.conditional()).map(|b|(b.id.as_str(),b)).collect::<BTreeMap<_,_>>();
        let grounded=beliefs.values().map(|b|b.atom.key()).collect();
        Self{beliefs,grounded}
    }
}
// Within one actual native request the source outcome can be inspected
// by the objective executive, late dialogue composition and final delivery.
// Reuse the exact independently checked result only while all semantic,
// source, proof and current knowledge identities remain unchanged.
#[derive(Default)]struct LocalProofMemo{depth:usize,entries:BTreeMap<&'static str,(String,bool)>}
thread_local!{static LOCAL_PROOF_MEMO:std::cell::RefCell<LocalProofMemo>=std::cell::RefCell::new(LocalProofMemo::default());}
pub(super) struct LocalProofRequestScope;
pub(super) fn local_proof_request_scope()->LocalProofRequestScope{
 LOCAL_PROOF_MEMO.with(|cell|{let mut memo=cell.borrow_mut();if memo.depth==0{memo.entries.clear();}memo.depth+=1;});LocalProofRequestScope
}
impl Drop for LocalProofRequestScope{fn drop(&mut self){LOCAL_PROOF_MEMO.with(|cell|{let mut memo=cell.borrow_mut();memo.depth=memo.depth.saturating_sub(1);if memo.depth==0{memo.entries.clear();}});}}
fn local_proof_pin<T:Serialize>(s:&Interaction,inputs:&T)->Option<String>{
 use sha2::{Digest,Sha256};
 struct Sink(Sha256);impl std::io::Write for Sink{
  fn write(&mut self,b:&[u8])->std::io::Result<usize>{self.0.update(b);Ok(b.len())}
  fn flush(&mut self)->std::io::Result<()>{Ok(())}
 }
 let mut sink=Sink(Sha256::new());
 let exact=(&s.source,&s.text,&s.language,&s.meaning,&s.knowledge.revision,s.knowledge.revision_number,s.knowledge.work,s.time,
  &s.context_revisions,s.evidence.source_packet_lease(),super::meaning_context::project_identity(s),inputs);
 serde_json::to_writer(&mut sink,&exact).ok()?;Some(format!("{:x}",sink.0.finalize()))
}
fn memo_proof<T:Serialize>(s:&Interaction,kind:&'static str,inputs:&T,validate:impl FnOnce()->bool)->bool{
 if !LOCAL_PROOF_MEMO.with(|c|c.borrow().depth>0){return validate();}
 let Some(pin)=local_proof_pin(s,inputs)else{return validate();};
 if let Some(value)=LOCAL_PROOF_MEMO.with(|c|c.borrow().entries.get(kind).filter(|(old,_)|old==&pin).map(|(_,value)|*value)){return value;}
 let value=validate();LOCAL_PROOF_MEMO.with(|c|{c.borrow_mut().entries.insert(kind,(pin,value));});value
}
fn closed_query_proof(s:&Interaction,status:&str)->bool{
    let a=&s.answers;let actual=(status,&a["closureComplete"],&a["solutions"],&a["conjuncts"],&a["alternatives"],&a["alternativesSupported"],&a["alternativesRefuted"],&a["queryOperator"],&a["conflicts"],&a["aggregate"]);
    memo_proof(s,"closed-original-native-query",&actual,||{
      let Ok(queries)=super::atoms(&s.meaning)else{return false;};
      let index=QueryProofIndex::for_queries(s,&queries);
      closed_query_witness(s,&index,&queries,s.meaning["act"].as_str().unwrap_or(""),a,s.meaning.get("excludedBinding"),status)
    })
}
fn owner_definition_proof(s:&Interaction)->bool{
 let inputs=(&s.answers["sourceOwnerDefinedRelationQuery"],&s.discourse["sourceOwnerLexemes"],&s.responses);
 memo_proof(s,"source-owner-defined-relation",&inputs,||dialogue::validated_owner_definition_result(s).is_some())
}
fn closed_query_witness(s:&Interaction,index:&QueryProofIndex<'_>,queries:&[Atom],act:&str,a:&Value,excluded:Option<&Value>,status:&str)->bool{
    if a["closureComplete"]!=true||!matches!(act,"query"|"count-query"|"alternative-query"){return false;}
    if !s.knowledge.query_complete(queries){return false;}
    let exact=|row:&Value,wanted:&Atom|row["belief"].as_str().and_then(|id|index.beliefs.get(id).copied()).is_some_and(|b|
        &b.atom==wanted&&decode::<Atom>(&row["atom"],"actual native query belief").is_ok_and(|atom|atom==b.atom)&&decode::<BTreeSet<String>>(&row["sources"],"actual native query source roots").is_ok_and(|roots|roots==b.sources));
    // The same current belief and opposite-polarity index serves every
    // independent component without repeatedly enumerating the world.
    let grounded=&index.grounded;
    let determined=|row:&Value,q:&Atom,positive:bool|{
        if q.validate(true).is_err()||row["query"]!=json!(q){return false;}
        let (want,opposite,field)=if positive{(q.clone(),q.opposite(),"positive")}else{(q.opposite(),q.clone(),"negative")};
        !grounded.contains(&opposite.key())&&row[field].as_array().is_some_and(|rs|!rs.is_empty()&&rs.iter().all(|r|exact(r,&want)))
    };
    if act=="alternative-query"{
        let Some(rows)=a["alternatives"].as_array()else{return false;};
        if a["queryOperator"]!="or"||rows.len()!=queries.len(){return false;}
        let mut supported=0usize;
        for(row,q)in rows.iter().zip(queries){match row["status"].as_str(){
            Some("supported") if determined(row,q,true)=>supported+=1,
            Some("refuted") if determined(row,q,false)=>{},
            _=>return false
        }}
        return a["alternativesSupported"]==json!(supported)&&a["alternativesRefuted"]==json!(queries.len()-supported)&&(status=="supported"&&supported>0||status=="refuted"&&supported==0);
    }
    let Some(conjuncts)=a["conjuncts"].as_array()else{return false;};
    if conjuncts.len()!=queries.len()||conjuncts.iter().zip(queries).any(|(r,q)|r["query"]!=json!(q)){return false;}
    if status=="refuted"{return act=="query"&&conjuncts.iter().zip(queries).any(|(r,q)|r["status"]=="refuted"&&determined(r,q,false));}
    if status!="supported"||a["conflicts"].as_array().is_some_and(|v|!v.is_empty()){return false;}
    let Some(rows)=a["solutions"].as_array().filter(|v|!v.is_empty())else{return false;};
    let variables=queries.iter().flat_map(|q|q.arguments.iter().flat_map(semantic::variables)).collect::<BTreeSet<_>>();
    let mut distinct=BTreeSet::new();
    for row in rows{
        let Ok(binding)=decode::<Bindings>(&row["bindings"],"actual native query joined binding")else{return false;};
        if binding.keys().cloned().collect::<BTreeSet<_>>()!=variables||binding.values().any(|v|!semantic::variables(v).is_empty()){return false;}
        if excluded.is_some_and(|excluded|binding.values().any(|v|v==excluded||excluded.as_array().is_some_and(|set|set.contains(v)))){return false;}
        let Some(witnesses)=row["evidence"].as_array().filter(|v|v.len()==queries.len())else{return false;};
        for(q,witness)in queries.iter().zip(witnesses){
            let Ok(want)=semantic::substitute_atom(q,&binding)else{return false;};
            if want.validate(true).is_err()||grounded.contains(&want.opposite().key())||!exact(witness,&want){return false;}
        }
        distinct.insert(row["bindings"].to_string());
    }
    if act=="count-query"{!variables.is_empty()&&a["aggregate"]["operation"]=="count-distinct-bindings"&&a["aggregate"]["verifiedMatchesOnly"]==true&&a["aggregate"]["count"]==json!(distinct.len())}else{true}
}
/// Prove each factorized question against the actual native world. An
/// independently refuted question is answered, not an unresolved task;
/// no Cartesian result is invented and no component may be dropped.
#[derive(Clone)]
struct FactorizedScopeProof{indices:Vec<usize>,pin:String}
fn factorized_qualified_components(s:&Interaction)->Option<Vec<FactorizedScopeProof>>{
    let a=&s.answers;let factor=&a["actualFactorizedJointAnswer"];
    if s.meaning["act"]!="query"||s.meaning.get("excludedBinding").is_some_and(|v|!v.is_null())||
        factor["actualOriginalMeaning"]!=s.meaning["actualFactorizedJointDiscourse"]||
        factor["actualIndependentComponentsNotCartesianExpanded"]!=true||factor["actualJointSolutionsNotInvented"]!=true{return None;}
    let all=super::atoms(&s.meaning).ok()?;
    let groups=decode::<Vec<Vec<usize>>>(&factor["actualOriginalQueryComponents"],"exact independent question components").ok()?;
    let answers=factor["actualVerifiedComponentAnswers"].as_array()?;
    if groups.len()<2||groups.len()!=answers.len(){return None;}
    let mut seen=BTreeSet::new();let mut variable_scopes=BTreeSet::new();
    for indices in &groups{
        if indices.is_empty()||indices.iter().any(|j|*j>=all.len()||!seen.insert(*j)){return None;}
        let variables=indices.iter().flat_map(|i|all[*i].arguments.iter().flat_map(semantic::variables)).collect::<BTreeSet<_>>();
        if !variables.is_disjoint(&variable_scopes){return None;}variable_scopes.extend(variables);
    }
    if seen.len()!=all.len(){return None;}
    let responses=s.responses.iter().filter_map(|r|r["text"].as_str()).collect::<Vec<_>>().join("\n");
    if responses.trim().is_empty(){return None;}
    let proof_index=QueryProofIndex::for_queries(s,&all);
    let native=factor["actualNativeRealizations"].as_array();
    let receipt=&a["actualResumableProofDiscourseProgram"];let program=&receipt["program"];
    let mut proven=Vec::new();
    for(i,(indices,answer))in groups.iter().zip(answers).enumerate(){
        let queries=indices.iter().map(|j|all[*j].clone()).collect::<Vec<_>>();
        let status=answer["status"].as_str().unwrap_or("");
        if !matches!(status,"supported"|"refuted")||!closed_query_witness(s,&proof_index,&queries,"query",answer,None,status){continue;}
        let delivered=if let Some(rows)=native{
            let relevant=rows.iter().filter(|r|r["component"]==json!(i)&&r["actualComponentStatus"]==status&&r["text"].as_str().is_some_and(|v|!v.is_empty()&&responses.contains(v))).collect::<Vec<_>>();
            if status=="supported"{
                answer["solutions"].as_array().is_some_and(|solutions|!solutions.is_empty()&&solutions.iter().all(|solution|{
                    let Ok(bindings)=decode::<Bindings>(&solution["bindings"],"factorized delivered binding")else{return false;};
                    let Ok(grounded)=queries.iter().map(|q|semantic::substitute_atom(q,&bindings)).collect::<Result<Vec<_>,_>>()else{return false;};
                    relevant.iter().any(|r|r["exactBindingTuple"]==solution["bindings"]&&r["actualVerifiedPropositions"]==json!(grounded)&&r["actualWitnesses"]==solution["evidence"])
                }))
            }else{
                let opposites=answer["conjuncts"].as_array().into_iter().flatten().filter(|row|row["status"]=="refuted").filter_map(|row|decode::<Atom>(&row["query"],"factorized contrary original query").ok().map(|a|a.opposite()).filter(|a|a.validate(true).is_ok())).collect::<Vec<_>>();
                !opposites.is_empty()&&relevant.iter().any(|r|r["actualWitnesses"]==answer["conjuncts"]&&r["actualVerifiedPropositions"]==json!(opposites))
            }
        }else{
            // The common proof-discourse renderer is an alternative
            // delivery of these same verified native components.
            if receipt["actualAllOriginalAnswerGroupsPreserved"]!=true||receipt["newWorldFactsAsserted"]!=false||
                program["source"]!=s.source||program["stage"]!="complete"||program["queryOutcome"]["actualIndependentOriginalComponentOutcomes"].as_array().is_none_or(|v|v.len()!=groups.len()){false}else{
                let relevant=program["groups"].as_array().into_iter().flatten().filter(|g|g["scope"]["actualOriginalQueryComponentIndex"]==json!(i)&&g["scope"]["actualOriginalQueryIndices"]==json!(indices)).collect::<Vec<_>>();
                !relevant.is_empty()&&relevant.iter().all(|g|program["paragraphs"].as_array().into_iter().flatten().any(|p|p["group"]==g["identity"]&&p["text"].as_str().is_some_and(|v|!v.is_empty()&&responses.contains(v))))
            }
        };
        if delivered{
            let pin=digest("control.exact-delivered-factorized-original-component",&json!([s.source,s.knowledge.revision,indices,queries,answer,sha(&responses)])).ok()?;
            proven.push(FactorizedScopeProof{indices:indices.clone(),pin});
        }
    }
    Some(proven)
}
fn factorized_question_proof(s:&Interaction)->bool{
    s.answers["closureComplete"]==true&&factorized_qualified_components(s).is_some_and(|p|
        !p.is_empty()&&p.len()==s.answers["actualFactorizedJointAnswer"]["actualOriginalQueryComponents"].as_array().map_or(0,Vec::len))
}
/// Apply only native source factor roles whose original atom remains the
/// exact current query after the declared occurrence binding (including
/// alpha-renaming the one open answer variable). This enables a later
/// unresolved independent question to continue without re-answering an
/// already delivered one or certifying a constraint from query success.
fn apply_factorized_scopes(e:&mut Executive,meaning:&Value,proofs:&[FactorizedScopeProof])->Result<(),String>{
    let d=&meaning["actualFactorizedJointDiscourse"];
    if d["originalSource"]!=e.original_source||d["originalTextSha256"]!=e.original_text_sha256{return Ok(());}
    let Some(factors)=d["actualSelectedSourceClauseFactors"].as_array()else{return Ok(());};
    let Ok(atoms)=super::atoms(meaning)else{return Ok(());};
    if factors.len()!=atoms.len(){return Ok(());}
    let bindings=decode::<Bindings>(&d["actualResolvedOccurrenceBindings"],"original factorized occurrence bindings").unwrap_or_default();
    let alpha=|atom:&Atom|->Option<Atom>{
        let vars=atom.arguments.iter().flat_map(semantic::variables).collect::<BTreeSet<_>>();
        if vars.len()!=1{return Some(atom.clone());}
        let key=vars.into_iter().next()?;let mut replacement=Bindings::new();replacement.insert(key,json!({"var":"__owner_query_answer_scope"}));
        semantic::substitute_atom(atom,&replacement).ok()
    };
    for proof in proofs{
        for &i in &proof.indices{
            let(Some(f),Some(current))=(factors.get(i),atoms.get(i))else{continue;};
            let Ok(raw)=super::atoms(&f["meaning"])else{continue;};
            let [raw]=raw.as_slice()else{continue;};
            let Ok(bound)=semantic::substitute_atom(raw,&bindings)else{continue;};
            if bound!=*current&&!alpha(&bound).zip(alpha(current)).is_some_and(|(a,b)|a==b){continue;}
            let role=&f["sourceRoles"];
            let Some(predicate)=bounds(&e.original_text,&role["predicateSpan"])else{continue;};
            let span=if let Some(s)=bounds(&e.original_text,&f["actualOriginalSentenceSpan"]){
                if f["actualOriginalSentenceSha256"].as_str().is_some_and(|p|p!=sha(&e.original_text[s[0]..s[1]])){continue;}s
            }else{
                let sides=["subjectSpan","predicateSpan","objectSpan"].iter().filter_map(|k|bounds(&e.original_text,&role[*k])).collect::<Vec<_>>();
                let(Some(a),Some(b))=(sides.iter().map(|s|s[0]).min(),sides.iter().map(|s|s[1]).max())else{continue;};[a,b]
            };
            let contained=e.obligations.iter().enumerate().filter(|(_,o)|o.required&&span[0]<=o.original_span[0]&&o.original_span[1]<=span[1]).map(|(i,_)|i).collect::<Vec<_>>();
            for(j,o)in e.obligations.iter_mut().enumerate(){
                if !o.required||o.kind=="constraint"||o.kind==GOAL_RELATION_MEANING||o.state=="conflicting"{continue;}
                let exact= bounds(&e.original_text,&o.meaning["predicateSpan"])==Some(predicate);
                if exact||contained.len()==1&&contained[0]==j{
                    let pin=digest("control.exact-delivered-factorized-source-scope",&json!([proof.pin,f,current,o.original_span,o.original_clause_sha256]))?;
                    o.state="fulfilled".into();if !o.evidence_digests.contains(&pin){o.evidence_digests.push(pin);}
                }
            }
        }
    }Ok(())
}
// A domain producer contributes an independently checked original-scope
// result to the common executive. Dependency/input identity and the final
// native source surface are pinned separately from the producer's status.
fn event_scope_inputs(s:&Interaction)->Option<String>{
 let docs=s.evidence.selected_document_witnesses().ok()?;
 let sources=docs.iter().map(|(root,hash,scope,_)|(*root,*hash,scope)).collect::<Vec<_>>();
 let a=&s.answers;local_proof_pin(s,&(&a["sourceEventReasoning"],&a["sourceEventGraphReasoning"],&a["actualOriginalSourceEventProof"],&a["actualOriginalSourceEventGraphProof"],&a["actualNativePrerequisiteSourceProof"],&s.meaning["actualOriginalPrerequisiteQuestionReading"],sources))
}
fn seal_common_original_result(s:&Interaction,kind:&str,input:&str,proof:&Value,complete:bool,text:&str)->Result<Value,String>{
 let body=json!({"schema":"asterion.control.common-original-source-result/1","kind":kind,
    "actualCurrentSourceInputsDigest":input,"actualOriginalOwnerSource":s.source,"actualOriginalObjectiveSha256":sha(&s.text),
    "actualOriginalSourceOffset":s.source_text_origin_offset,"actualKnowledgeRevision":s.knowledge.revision,
    "actualProjectIdentity":super::meaning_context::project_identity(s),"actualOriginalProofScopeComplete":complete,
    "actualOriginalProofSurface":text,"actualOriginalProofSurfaceSha256":sha(text),"actualIndependentlyReplayedSourceProof":proof,
    "wholeObjectiveFulfillmentEstablishedByLocalProof":false,"independentCompetenceEstablished":false,"actualExternalEffectAuthorityChanged":false});
 Ok(json!({"digest":digest("control.common-original-source-result",&body)?,"body":body}))
}
fn common_original_result_valid(s:&Interaction,record:&Value,kind:&str,input:Option<String>)->bool{
 let b=&record["body"];let Some(text)=b["actualOriginalProofSurface"].as_str().filter(|v|!v.trim().is_empty())else{return false;};
 b["schema"]=="asterion.control.common-original-source-result/1"&&b["kind"]==kind&&input.is_some()&&b["actualCurrentSourceInputsDigest"].as_str()==input.as_deref()&&
 b["actualOriginalOwnerSource"]==s.source&&b["actualOriginalObjectiveSha256"]==sha(&s.text)&&b["actualOriginalSourceOffset"]==s.source_text_origin_offset&&
 b["actualKnowledgeRevision"]==s.knowledge.revision&&b["actualProjectIdentity"]==json!(super::meaning_context::project_identity(s))&&
 b["actualOriginalProofSurfaceSha256"]==sha(text)&&b["actualOriginalProofScopeComplete"].is_boolean()&&
 b["actualExternalEffectAuthorityChanged"]==false&&record["digest"].as_str()==digest("control.common-original-source-result",b).ok().as_deref()&&
 s.responses.iter().filter_map(|row|row["text"].as_str()).collect::<Vec<_>>().join("\n").contains(text)
}
fn common_event_certificate_valid(s:&Interaction)->bool{
 let record=&s.answers["actualCommonOriginalProofContributions"]["native-event-relation"];if !record.is_object(){return false;}let b=&record["body"];let proof=&b["actualIndependentlyReplayedSourceProof"];
 if !common_original_result_valid(s,record,"native-event-relation",event_scope_inputs(s))||
    proof["schema"]!="asterion.control.validated-native-original-event-result/1"||proof["actualSource"]!=s.source||proof["actualOriginalTextSha256"]!=sha(&s.text)||
    proof["actualOriginalSourceOffset"]!=s.source_text_origin_offset||proof["actualKnowledgeRevision"]!=s.knowledge.revision||proof["actualProject"]!=json!(super::meaning_context::project_identity(s))||
    proof["actualAllOriginalRelationProofsComplete"]!=b["actualOriginalProofScopeComplete"]||proof["actualOriginalSourceScopeDeliveryText"]!=b["actualOriginalProofSurface"]||
    proof["actualOriginalSourceScopeDeliverySha256"]!=b["actualOriginalProofSurfaceSha256"]||proof["actualOriginalSemanticAndSourceScopeReplayed"]!=true||
    proof["externalEffectsAuthorized"]!=false||proof["worldFactsAsserted"]!=false||proof["causalIdentificationEstablished"]!=false{return false;}
 proof["actualRelationProofReceiptDigest"].as_str()==digest("control.validated-original-event-proof",&proof["actualVerifiedOriginalRelationReports"]).ok().as_deref()
}
fn common_event_certificate_current(s:&Interaction)->bool{
 common_event_certificate_valid(s)&&s.answers["actualCommonOriginalProofContributions"]["native-event-relation"]["body"]["actualOriginalProofScopeComplete"]==true
}
fn endpoint_scope_inputs(s:&Interaction)->Option<String>{
 let a=&s.answers;local_proof_pin(s,&(&s.meaning["actualOriginalQueryRole"],&a["actualAttributedReportedEndpoint"],&a["actualCompetingRelatedSourceStatements"]))
}
fn common_endpoint_certificate_current(s:&Interaction)->bool{
 let record=&s.answers["actualCommonOriginalProofContributions"]["native-attributed-endpoint"];let b=&record["body"];let proof=&b["actualIndependentlyReplayedSourceProof"];
 common_original_result_valid(s,record,"native-attributed-endpoint",endpoint_scope_inputs(s))&&
 proof["schema"]=="asterion.control.validated-native-attributed-endpoint/1"&&proof["actualOriginalSource"]==s.source&&proof["actualOriginalSourceTextSha256"]==sha(&s.text)&&proof["actualOriginalSourceOffset"]==s.source_text_origin_offset&&proof["actualKnowledgeRevision"]==s.knowledge.revision&&
 proof["actualOriginalQueryRole"]==s.meaning["actualOriginalQueryRole"]&&proof["actualCurrentAttributedEndpointProof"]==s.answers["actualAttributedReportedEndpoint"]&&proof["actualCurrentCompetingSourceStatements"].as_array().is_some_and(Vec::is_empty)&&s.answers["actualCompetingRelatedSourceStatements"]==proof["actualCurrentCompetingSourceStatements"]&&
 proof["actualLiveSourceInventoryReplayed"]==true&&proof["actualOriginalLexicalAndDirectionalRoleReplayed"]==true&&proof["actualCompleteOriginalAttributedEndpointRequest"]==true&&b["actualOriginalProofScopeComplete"]==true&&proof["actualExactDeliveryText"]==b["actualOriginalProofSurface"]&&proof["actualExactDeliverySha256"]==b["actualOriginalProofSurfaceSha256"]&&proof["actualExternalWorldValueIndependentlyEstablished"]==false&&proof["worldFactsAsserted"]==false&&proof["externalEffectsAuthorized"]==false
}
fn conditional_scope_inputs(s:&Interaction)->Option<String>{
 let a=&s.answers;local_proof_pin(s,&(&a["actualScopeReadings"],&a["actualNativeConditionalBindingDelivery"],&s.meaning["actualOriginalScopes"],s.evidence.roots().collect::<Vec<_>>()))
}
fn common_conditional_certificate_valid(s:&Interaction)->bool{
 let record=&s.answers["actualCommonOriginalProofContributions"]["native-conditional-binding"];if !record.is_object(){return false;}
 let b=&record["body"];let proof=&b["actualIndependentlyReplayedSourceProof"];
 common_original_result_valid(s,record,"native-conditional-binding",conditional_scope_inputs(s))&&
 proof["schema"]=="asterion.control.validated-conditional-binding-delivery/1"&&proof["actualOriginalSource"]==s.source&&
 proof["actualOriginalSourceTextSha256"]==sha(&s.text)&&proof["actualOriginalSourceOffset"]==s.source_text_origin_offset&&proof["actualKnowledgeRevision"]==s.knowledge.revision&&
 proof["actualOriginalScopeDigest"].as_str()==digest("control.exact-conditional-binding-scopes",&s.meaning["actualOriginalScopes"]).ok().as_deref()&&
 proof["actualOriginalSourceProofDigest"].as_str()==digest("control.exact-conditional-binding-proof-rows",&s.answers["actualScopeReadings"]).ok().as_deref()&&
 proof["actualExactDeliveryText"]==b["actualOriginalProofSurface"]&&proof["actualExactDeliverySha256"]==b["actualOriginalProofSurfaceSha256"]&&
 proof["actualAllOriginalAnswerScopesProvedAndDelivered"]==b["actualOriginalProofScopeComplete"]&&
 proof["actualAllOriginalConditionalProofComputationsAndSurfacesComplete"]==true&&proof["actualAllConditionalSourceRootsAndNativeProofAncestryReplayed"]==true&&
 proof["actualEveryOriginalConditionalBindingJoinIndependentlyReconstructed"]==true&&proof["actualConditionalScopeNotWorldObservation"]==true&&
 proof["worldFactsAsserted"]==false&&proof["externalEffectsAuthorized"]==false
}
fn common_conditional_certificate_current(s:&Interaction)->bool{
 common_conditional_certificate_valid(s)&&s.answers["actualCommonOriginalProofContributions"]["native-conditional-binding"]["body"]["actualOriginalProofScopeComplete"]==true
}
fn validated_own_process_useful(s:&Interaction,answer:&str)->bool{
 // Partial historical understanding (e.g. observed execution duration
 // without an actual clock-time witness) is meaningful only if the
 // original owner demand and each claimed source occurrence still replay.
 let Some(review)=super::operational_self_dialogue::own_process_review(s)else{return false;};
 let Some(text)=review["actualExactDeliveryText"].as_str().filter(|v|!v.trim().is_empty()&&answer.contains(v))else{return false;};
 review["actualOriginalSource"]==s.source&&review["actualOriginalSourceSha256"]==sha(&s.text)&&
 review["actualExactDeliveryTextSha256"]==sha(text)&&review["actualObservedHistoricalProcessAndDemandReviewRevalidated"]==true&&
 review["actualNoExternalEffectOrGeneralCapabilityInferred"]==true&&review["actualMeaningfulHistoricalProcessExplanation"]==true
}
fn pragmatic_scope_inputs(s:&Interaction)->Option<String>{
 let review=&s.answers["actualContextualPragmaticDemandReview"];
 if !review.is_object()||s.meaning["act"]!="source-context-review"{return None;}
 local_proof_pin(s,&(review,&s.answers["sourceIntent"]))
}
fn common_pragmatic_certificate_valid(s:&Interaction)->bool{
 let record=&s.answers["actualCommonOriginalProofContributions"]["native-pragmatic-demand"];
 if !record.is_object(){return false;}
 let b=&record["body"];let p=&b["actualIndependentlyReplayedSourceProof"];
 if !common_original_result_valid(s,record,"native-pragmatic-demand",pragmatic_scope_inputs(s))||
    p["actualOriginalSource"]!=s.source||p["actualOriginalSourceSha256"]!=sha(&s.text)||p["actualCurrentKnowledgeRevision"]!=s.knowledge.revision||
    p["actualExactDeliveryText"]!=b["actualOriginalProofSurface"]||p["actualExactDeliveryTextSha256"]!=b["actualOriginalProofSurfaceSha256"]||
    p["actualAllOriginalDemandsFulfilled"]!=b["actualOriginalProofScopeComplete"]||p["actualReviewSourceAndDeliveryRevalidated"]!=true||
    p["actualNoExternalEffectOrGeneralCapabilityInferred"]!=true{return false;}
 let Some(rows)=p["actualValidatedDemandOccurrences"].as_array().filter(|v|!v.is_empty())else{return false;};
 let text=b["actualOriginalProofSurface"].as_str().unwrap_or("");
 let mut seen=BTreeSet::new();
 for row in rows{
   let Some(a)=row["actualOriginalDemandSourceSpan"][0].as_u64().and_then(|v|v.checked_sub(s.source_text_origin_offset)).and_then(|v|usize::try_from(v).ok())else{return false;};
   let Some(z)=row["actualOriginalDemandSourceSpan"][1].as_u64().and_then(|v|v.checked_sub(s.source_text_origin_offset)).and_then(|v|usize::try_from(v).ok())else{return false;};
   if a>=z||s.text.get(a..z).is_none()||!seen.insert([a,z])||row["actualCurrentEvidenceRevalidated"]!=true||
      !row["actualOriginalDemandFulfilled"].is_boolean()||!row["actualMeaningfulIndependentPartialAnswer"].is_boolean(){return false;}
   if row["actualMeaningfulIndependentPartialAnswer"]==true{
      let Some(surface)=row["actualScopeDeliveryText"].as_str().filter(|v|!v.trim().is_empty()&&text.contains(v))else{return false;};
      if row["actualScopeDeliveryTextSha256"]!=sha(surface){return false;}
   }else if row["actualOriginalDemandFulfilled"]==true{return false;}
 }
 p["actualAllOriginalDemandsFulfilled"]==json!(rows.iter().all(|r|r["actualOriginalDemandFulfilled"]==true))&&
 p["actualMeaningfulPartialAnswer"]==json!(rows.iter().any(|r|r["actualMeaningfulIndependentPartialAnswer"]==true))
}
fn common_pragmatic_proof_current(s:&Interaction)->bool{
 common_pragmatic_certificate_valid(s)&&s.answers["actualCommonOriginalProofContributions"]["native-pragmatic-demand"]["body"]["actualOriginalProofScopeComplete"]==true
}
fn common_pragmatic_useful(s:&Interaction)->bool{
 common_pragmatic_certificate_valid(s)&&s.answers["actualCommonOriginalProofContributions"]["native-pragmatic-demand"]["body"]["actualIndependentlyReplayedSourceProof"]["actualMeaningfulPartialAnswer"]==true
}
/// A complete observed answer about several different original pragmatic
/// occurrences may discharge each corresponding original scope only where
/// the acquired source graph independently binds that scope to those very
/// demands. A useful fragment never resolves an entire clause by proximity.
fn apply_pragmatic_scopes(e:&mut Executive,certificate:&Value)->Result<(),String>{
 if e.active_scope.is_some(){return Ok(());}
 let p=&certificate["body"]["actualIndependentlyReplayedSourceProof"];
 let Some(rows)=p["actualValidatedDemandOccurrences"].as_array()else{return Ok(());};
 for o in &mut e.obligations{
   if !o.required||o.kind!="requested-outcome"||o.state=="conflicting"{continue;}
   let demands=e.pragmatic_demands.iter().filter(|r|r["actualIndependentOwnerRequestForceCandidate"]==true&&bounds(&e.original_text,&r["originalRequestedScope"])==Some(o.original_span)).collect::<Vec<_>>();
   if demands.is_empty(){continue;}
   let mut pins=BTreeSet::new();
   for demand in demands{
    let Some([a,b])=bounds(&e.original_text,&demand["originalDemandSpan"])else{pins.clear();break;};
    let (Some(a),Some(b))=(e.original_offset.checked_add(a as u64),e.original_offset.checked_add(b as u64))else{pins.clear();break;};
    let matches=rows.iter().filter(|row|row["actualOriginalDemandFulfilled"]==true&&row["actualOriginalDemandSourceSpan"][0].as_u64().is_some_and(|x|x<=a)&&row["actualOriginalDemandSourceSpan"][1].as_u64().is_some_and(|x|x>=b)).collect::<Vec<_>>();
    let [row]=matches.as_slice()else{pins.clear();break;};
    pins.insert(digest("control.exact-delivered-original-pragmatic-occurrence",&json!([certificate["digest"],row]))?);
   }
   if !pins.is_empty(){o.state="fulfilled".into();for pin in pins{if !o.evidence_digests.contains(&pin){o.evidence_digests.push(pin);}}}
 }
 Ok(())
}
// Scope certificates come from independently replayed producers, not from
// their terminal status or an assertion that the whole response succeeded.
#[derive(Clone)]
struct CommonOriginalScope{row:Value,span:[usize;2],surface:String,pin:String,producer_digest:String}
fn sealed_common_scopes(a:&Value,text:&str,source:&str,origin:u64,revision:&str,responses:&[Value])->Vec<CommonOriginalScope>{
 let mut out=Vec::new();let joined=responses.iter().filter_map(|r|r["text"].as_str()).collect::<Vec<_>>().join("\n");
 for kind in ["native-event-relation","native-conditional-binding"]{
  let record=&a["actualCommonOriginalProofContributions"][kind];let body=&record["body"];let proof=&body["actualIndependentlyReplayedSourceProof"];
  if body["schema"]!="asterion.control.common-original-source-result/1"||body["kind"]!=kind||body["actualOriginalOwnerSource"]!=source||body["actualOriginalObjectiveSha256"]!=sha(text)||body["actualOriginalSourceOffset"]!=origin||body["actualKnowledgeRevision"]!=revision||body["actualExternalEffectAuthorityChanged"]!=false||record["digest"].as_str()!=digest("control.common-original-source-result",body).ok().as_deref(){continue;}
  for row in proof["actualVerifiedOriginalObligationScopes"].as_array().into_iter().flatten(){
   let Some(span)=bounds(text,&row["originalSpan"])else{continue;};let Some(predicate)=bounds(text,&row["predicateSpan"])else{continue;};
   let role=row["actualSourceProofCoverageRole"].as_str().unwrap_or("");
   if !matches!((kind,role),("native-event-relation","requested-event-relation")|("native-conditional-binding","requested-conditional-answer"))||row["actualCompleteOriginalClauseScopeReplayed"]!=true||row["actualSourceContractObligationKind"]!="requested-outcome"||row["actualSourceContractObligationRequired"]!=true||row["actualOriginalOwnerSource"]!=source||row["actualOriginalObjectiveSha256"]!=sha(text)||row["actualOriginalSourceOffset"]!=origin||row["originalClauseSha256"]!=sha(&text[span[0]..span[1]])||row["actualExternalEffectAuthorityChanged"]!=false||predicate[0]<span[0]||predicate[1]>span[1]{continue;}
   let surface=if let Some(surface)=row["actualScopeDeliveryText"].as_str().filter(|v|!v.trim().is_empty()&&joined.contains(v)){
    if row["actualScopeDeliverySha256"]!=sha(surface){continue;}surface.to_owned()
   }else{
    // Several conditional branches may be delivered interleaved with
    // independent requests. Retain their actual lines and only compose
    // them from independently pinned original surfaces.
    let Some(lines)=row["actualScopeDeliverySurfaces"].as_array().filter(|v|!v.is_empty())else{continue;};
    let Some(lines)=lines.iter().map(|line|{let v=line["actualScopeDeliveryText"].as_str()?.trim_end_matches('\n');let original=line["actualScopeDeliveryText"].as_str()?;(!v.trim().is_empty()&&line["actualScopeDeliverySha256"]==sha(original)&&(joined.contains(original)||joined.contains(v))).then_some(v)}).collect::<Option<Vec<_>>>()else{continue;};lines.join("\n")
   };
   let Some(tokens)=row["actualCoveredSourceTokenSpans"].as_array().filter(|v|!v.is_empty())else{continue;};
   if tokens.iter().any(|token|bounds(text,&token["originalSpan"]).and_then(|[x,y]|text.get(x..y))!=token["originalText"].as_str()){continue;}
   let Some(id)=row["obligationId"].as_str()else{continue;};if digest("control.original-objective-obligation",&json!([source,sha(text),span,"requested-outcome",row["clauseId"],row["predicateSpan"]])).ok().as_deref()!=Some(id){continue;}
   let Ok(producer_digest)=digest("control.combined-native-source-outcome-row",&json!([record["digest"],row]))else{continue;};
   let Ok(pin)=digest("control.exact-delivered-common-original-source-scope",&json!([record["digest"],row,sha(&surface)]))else{continue;};
   out.push(CommonOriginalScope{row:row.clone(),span,surface,pin,producer_digest});
  }
 }out
}
fn current_common_scopes(s:&Interaction)->Vec<CommonOriginalScope>{
 let event=common_event_certificate_valid(s);let conditional=common_conditional_certificate_valid(s);
 if !event&&!conditional{return vec![];}
 sealed_common_scopes(&s.answers,&s.text,&s.source,s.source_text_origin_offset,&s.knowledge.revision,&s.responses).into_iter().filter(|v|match v.row["actualSourceProofCoverageRole"].as_str(){Some("requested-event-relation")=>event,Some("requested-conditional-answer")=>conditional,_=>false}).collect()
}
fn apply_common_scopes(e:&mut Executive,scopes:&[CommonOriginalScope])->Result<(),String>{
 // A child has a separate structural contract. The executive's existing
 // exact child-scope proof path handles it; never equate relative IDs.
 if e.active_scope.is_some(){return Ok(());}
 for scope in scopes{
  let row=&scope.row;
  for o in &mut e.obligations{
   if !o.required||o.kind!="requested-outcome"||o.state=="conflicting"||o.original_span!=scope.span||row["obligationId"]!=o.id||row["originalClauseSha256"]!=o.original_clause_sha256||row["predicateSpan"]!=o.meaning["predicateSpan"]{continue;}
   let pin=&row["actualSourceContractRowDigest"];let matched=if digest("control.exact-verified-source-contract-row",&o.meaning).ok().as_deref()==pin.as_str(){true}else{let mut original=o.meaning.clone();if let Some(obj)=original.as_object_mut(){obj.remove("independentStructuralReadings");}digest("control.exact-verified-source-contract-row",&original).ok().as_deref()==pin.as_str()};
   if !matched{continue;}o.state="fulfilled".into();if !o.evidence_digests.contains(&scope.pin){o.evidence_digests.push(scope.pin.clone());}
  }
 }Ok(())
}
pub(super) fn prepare_terminal_native_proof(s:&mut Interaction,grant:&Value,c:&AtomicBool)->Result<(),String>{
 if s.phase!="done"{return Ok(());}
 let(kind,input,complete_field,text_field)=if s.meaning["act"]=="source-event-relation-query"{
    if common_event_certificate_valid(s){return Ok(());}
    ("native-event-relation",event_scope_inputs(s),"actualAllOriginalRelationProofsComplete","actualOriginalSourceScopeDeliveryText")
 }else if s.meaning["act"]=="source-composed-scope-query"&&s.meaning["actualConditionalBindingProjection"]==true{
    if common_conditional_certificate_valid(s){return Ok(());}
    ("native-conditional-binding",conditional_scope_inputs(s),"actualAllOriginalAnswerScopesProvedAndDelivered","actualExactDeliveryText")
 }else if s.meaning["act"]=="source-proposition-discourse-query"&&s.meaning["actualOriginalContextOperation"]=="reported-directed-endpoint"{
    if common_endpoint_certificate_current(s){return Ok(());}
    ("native-attributed-endpoint",endpoint_scope_inputs(s),"actualCompleteOriginalAttributedEndpointRequest","actualExactDeliveryText")
 }else if s.meaning["act"]=="source-context-review"&&s.answers["actualContextualPragmaticDemandReview"].is_object(){
    if common_pragmatic_certificate_valid(s){return Ok(());}
    ("native-pragmatic-demand",pragmatic_scope_inputs(s),"actualAllOriginalDemandsFulfilled","actualExactDeliveryText")
 }else{return Ok(());};
 let Some(input)=input else{return Ok(());};
 let prior=&s.answers["actualCommonOriginalProofValidationAttempts"][kind];
 if prior["actualCurrentSourceInputsDigest"]==input&&prior["actualWorkGrant"].as_u64().unwrap_or(0)>=grant["work"].as_u64().unwrap_or(0)&&
    prior["actualMemoryGrant"].as_u64().unwrap_or(0)>=grant["memoryBytes"].as_u64().unwrap_or(0){return Ok(());}
 let validation=if kind=="native-event-relation"{dialogue::validated_source_event_result(s,grant,c)}else if kind=="native-attributed-endpoint"{dialogue::validated_reported_endpoint(s,grant,c)}else if kind=="native-pragmatic-demand"{
   let text=s.responses.iter().filter_map(|r|r["text"].as_str()).collect::<Vec<_>>().join("\n");
   dialogue::validate_current_pragmatic_review(s,&text,grant,c)
 }else{dialogue::validated_conditional_binding_result(s,grant,c)};
 let mut attempt=json!({"actualCurrentSourceInputsDigest":input,"actualWorkGrant":grant["work"],"actualMemoryGrant":grant["memoryBytes"],"actualCompleteOriginalSourceProofNotEstablished":true});
 match validation{
    Ok(Some(proof))=>if let(Some(complete),Some(text))=(proof[complete_field].as_bool(),proof[text_field].as_str()){
       let record=seal_common_original_result(s,kind,&input,&proof,complete,text)?;
       s.answers["actualCommonOriginalProofContributions"][kind]=record;
       attempt["actualProofCertificateRetained"]=json!(true);
       attempt["actualCompleteOriginalSourceProofNotEstablished"]=json!(!complete);
    },
    Ok(None)=>{},
    Err(e) if e.starts_with("E_CANCELLED")=>return Err(e),
    Err(e)=>{attempt["actualPhysicalProofValidationDeferred"]=json!(e.starts_with("E_RESOURCE"));attempt["actualDiagnostic"]=json!(e);}
 }
 s.answers["actualCommonOriginalProofValidationAttempts"][kind]=attempt;
 Ok(())
}
pub(super) fn local_proof_complete(s:&Interaction)->bool{
    if s.phase!="done"||actual_partial(&s.answers)||s.answers["objectiveComplete"]==false||unresolved_original_goal_relation_meaning(s){return false;}
    let a=&s.answers;let status=a["status"].as_str().unwrap_or("");
    // A qualified self-process explanation reopens actual earlier source
    // and current original reference, not a generic capability status.
    if super::operational_self_dialogue::own_process_proof(s){return true;}
    // The acquired definition changes the actual query representation.
    // Prove the original predicate through its current source-bound DAG
    // and current native branch witnesses, not the unresolved raw predicate.
    if a["sourceOwnerDefinedRelationQuery"].is_object(){return owner_definition_proof(s);}
    if s.meaning["act"]=="source-interrupted-original-visual-read"{return super::source_speech_expression::verified_interrupted_visual_read(s);}
    if s.meaning["act"]=="source-foreground-attached-visual-continuation"{return super::source_elysium_av_context::validated_attached_visual_continuation(s,true);}
    if s.meaning["act"]=="source-context-review"&&a["actualContextualPragmaticDemandReview"].is_object(){return common_pragmatic_proof_current(s);}
    if s.meaning["act"]=="source-planned-activity-dependency-query"{return super::source_activity_lifecycle_context::validated(s,true);}
    if s.meaning["act"]=="source-proposition-discourse-query"&&s.meaning["actualOriginalContextOperation"]=="reported-directed-endpoint"{return common_endpoint_certificate_current(s);}
    if s.meaning["act"]=="source-event-relation-query"{return common_event_certificate_current(s);}
    if s.meaning["act"]=="source-composed-scope-query"&&s.meaning["actualConditionalBindingProjection"]==true{return common_conditional_certificate_current(s);}
    if status=="compound-answered"{return a["allAnswered"]==true&&a["containsSourceInferredReadings"]!=true&&compound::verified_complete(s);}
    if a["actualFactorizedJointAnswer"].is_object(){return factorized_question_proof(s);}
    if matches!(s.meaning["composition"].as_str(),Some(SOURCE_REFERENCE|"independently-learned-semantic-frame/1")){return false;}
    // Existing proven computation routes keep their result. A query also
    // needs a closed proof scope; supported text alone is not its witness.
    if status=="supported"&&s.meaning["act"]=="assert"{
        // Completion of an original assertion is exact attribution and
        // retention, not external verification of the statement's truth.
        // Previously every acquired assertion entered the query-only
        // closure check, which necessarily rejected its speech act.
        let Ok(atoms)=super::atoms(&s.meaning)else{return false;};
        return a["closureComplete"]==true&&s.responses.iter().any(|r|r["text"].as_str().is_some_and(|v|!v.trim().is_empty()))&&
            atoms.into_iter().all(|atom|super::owner_statement_fact(s,atom).is_ok_and(|wanted|
                s.knowledge.bases.iter().any(|f| f.id==wanted.id&&f.atom==wanted.atom&&f.sources==wanted.sources&&
                    f.epistemic==Epistemic::Trusted&&f.valid.contains(s.time))));
    }
    if matches!(status,"supported"|"refuted"){return closed_query_proof(s,status);}
    if status=="formal-computed"&&a["actualNativeExactAlgebraProof"].is_object(){return super::formal_discourse::verified_outcome(s);}
    if status=="formal-computed"{return a["receipt"].is_object()||a["formalEntailment"].is_object()&&s.responses.iter().any(|r|r["formalEntailment"]==a["formalEntailment"]);}
    if status=="linear-solved"{return a["matrixInput"].is_object()&&a["result"]["verification"]["certificate_recomputed"]==true;}
    if status=="grounded-concept-computed"{
        return a["externalEffectsAuthorized"]==false&&a["sourceEvidence"].as_array().is_some_and(|v|!v.is_empty())&&
            (a["executionObserved"]==true&&(a["receipt"].is_object()||a["receipts"].as_array().is_some_and(|v|!v.is_empty()))||a["independentReplayVerified"]==true&&a["resultEstablished"]==true);
    }
    if status=="translated"{return a["semanticTransfer"]==true;}
    // An attributed social act and a fully executed native pure skill have
    // real completion witnesses, independent of frontier qualification.
    if s.meaning["act"]=="source-social-act"{let r=&a["socialAct"];return r["schema"]=="asterion.control.source-backed-social-act/1"&&r["originalUtterance"]==s.text&&r["sourceCoverage"]=="whole original phrase"&&!r["sourceEvidence"].is_null()&&r["externalEffectsAuthorized"]==false&&!s.responses.is_empty();}
    if s.meaning["act"]=="run-native-computation-skill"{let r=&a["execution"];return r["schema"]=="asterion.control.native-computation-skill-execution/1"&&r["state"]=="completed"&&r["executionEstablished"]==true&&r["stageReceipts"].as_array().is_some_and(|v|!v.is_empty())&&!r["results"].is_null()&&r["externalEffectsAuthorized"]==false;}
    // A qualified original read can be fulfilled by an actual pure native
    // computation selected through the shared acquired-skill agenda. Replay
    // its exact result binding and source-scoped intent rather than trusting
    // a generic computation-completed marker.
    if matches!(s.meaning["act"].as_str(),Some("source-grounded-native-goal"|"project-learned-competence-goal"))&&a["actualOriginalAcceptedReadMeaning"].is_object(){
        let execution=&a["actualNativeGraphExecution"];let selected=&a["selectedGoal"];let profile=&a["valueFreeGoalProfileCandidate"];let original=&profile["body"];
        if !matches!(status,"source-grounded-native-goal-completed"|"project-competence-native-goal-completed")||!compound::is_read_only(&a["actualOriginalAcceptedReadMeaning"])||a["actualOriginalReadRoleInterpretationEstablished"]!=true||
            a["actualObjectiveFulfillmentEstablished"]==false||execution["state"]!="completed"||execution["externalEffectsAuthorized"]!=false||profile["digest"]!=sha(&original.to_string())||
            original["originalSource"]!=s.source||original["originalObjectiveSha256"]!=sha(&s.text)||original["originalGoalDraftDigest"]!=a["actualGoalDraftDigest"]||original["originalSelectedNode"]!=selected["node"]||original["selectedOutputRole"]!=selected["outputPath"]||original["selectedOutputShape"]!=selected["shape"]{return false;}
        let(Some(node),Some(path))=(selected["node"].as_str(),selected["outputPath"].as_str())else{return false;};
        let Some(node_output)=execution["outputs"].get(node)else{return false;};let Some(output)=node_output.pointer(path)else{return false;};
        let receipts=execution["receipts"].as_array().into_iter().flatten().filter(|r|r["node"]==node&&r["kind"]=="native").collect::<Vec<_>>();
        let [receipt]=receipts.as_slice()else{return false;};
        return a["actualRequestedOutput"]==*output&&digest("control.hybrid-workflow.node-output",node_output).is_ok_and(|pin|receipt["outputDigest"]==pin)&&crate::cognition::native_skill::validate_observed_value(output,&selected["shape"],path).is_ok();
    }
    if status=="attributed-rule-retained"{
        return s.meaning["act"]=="rule"&&a["source"]==s.source&&s.knowledge.rules.iter().any(|r|r.sources.contains(&s.source)&&json!(r.premises)==s.meaning["premises"]&&json!(r.conclusion)==s.meaning["conclusion"]);
    }
    if status=="learning-updated"{
        let r=&s.learning.receipt;return a["revision"].is_string()&&((matches!(r["state"].as_str(),Some("rolled-back"|"already-confirmed"|"attested"))&&r["revision"]==a["revision"])||r["state"]=="activated"&&r["candidateRevision"]==a["revision"]&&r["source"]==s.source);
    }
    if status=="observed-selected-goal"{
        return a["selectedGoalOnly"]==true&&a["closureComplete"]==true&&a["observations"].as_array().is_some_and(|rows|!rows.is_empty()&&rows.iter().all(|r|s.knowledge.bases.iter().any(|f|f.epistemic==Epistemic::Observed&&f.valid.contains(s.time)&&json!(f.atom)==r["atom"]&&f.sources.iter().all(|source|r["sourceRoots"].as_array().is_some_and(|roots|roots.iter().any(|v|v==source))))));
    }
    status=="catalog"&&s.meaning["act"]=="concept-catalog"&&a["modelRevision"]==s.model["revision"]&&a["concepts"].is_array()&&a["externalEffectsAuthorized"]==false
}
fn ledger<'a>(a:&'a Value)->Option<&'a Value>{
    let l=&a["actualOriginalSourceObligationOutcomeLedger"];
    (l["schema"]=="asterion.control.native-original-source-obligation-outcomes/1").then_some(l)
}
/// Reconcile the original executive inventory with a separately acquired
/// read-only source scope. A dependent content predicate can cease being an
/// *independent* requested outcome only through exact original structural
/// evidence. Its prior meaning, attempts and proof history remain retained;
/// no source answer or fulfillment flag selects this structural alternative.
fn reconcile_read_only_source_dependents(e:&mut Executive,a:&Value,offset:usize)->Result<(),String>{
 if offset!=0||e.active_scope.is_some(){return Ok(());}
 let candidates=[&a["actualOriginalNativeObjectiveContract"]["actualOriginalStructuralObligationContract"],&a["actualNativeUnifiedSceneOrdinaryReasoning"]["actualOriginalNativeObjectiveContract"]["actualOriginalStructuralObligationContract"],&a["actualOriginalStructuralObligationContract"]];
 let Some(contract)=candidates.into_iter().find(|r|r["originalObjective"]==e.original_text&&r["originalSha256"]==e.original_text_sha256&&r["externalEffectsAuthorized"]==false)else{return Ok(());};
 for scope in control_language_structure::discourse::read_only_requested_content_hypotheses(contract){
  if scope["actualReadOnlyCompositionalArgumentOperationCandidate"]!=true||scope["actualIndependentActionAuthorityEstablished"]!=false{continue;}
  let Some(parent_span)=row_bounds(&e.original_text,&scope)else{continue;};let parent_predicate=&scope["predicateSpan"];
  if !e.obligations.iter().any(|o|o.required&&o.kind=="requested-outcome"&&o.original_span==parent_span&&o.meaning["predicateSpan"]==*parent_predicate){continue;}
  for witness in scope["actualReadOnlyCompositionalArgumentScopeAlternatives"].as_array().into_iter().flatten(){
   if witness["actualSelectedCoherentMatrixReading"]!=true||witness["actualIndependentRequestForceAbsent"]!=true||witness["actualOriginalDependentContentNotDiscarded"]!=true||witness["externalEffectsAuthorized"]!=false{continue;}
   let dependent=&witness["actualOriginalCompetingDependentContent"];let Some(child_span)=row_bounds(&e.original_text,dependent)else{continue;};if parent_span[0]>child_span[0]||child_span[1]>parent_span[1]||parent_span==child_span||dependent["negativeDirectiveSignal"]==true||dependent["directiveMorphology"]==true||control_language_structure::discourse::original_clause_request_force(contract,dependent)["actualPositiveOriginalRequestForceCandidate"]==true{continue;}
   let receipt=json!({"schema":"asterion.control.original-compositional-dependent-request-scope/1","originalObjectiveSha256":e.original_text_sha256,"parentScope":parent_span,"childScope":child_span,"actualOriginalMatrixPredicateSpan":parent_predicate,"actualOriginalDependentPredicateSpan":dependent["predicateSpan"],"actualRevalidatedOriginalRoleWitness":witness,"actualDependentMeaningRetainedNotIndependentTask":true,"actualFulfillmentNotInferredFromReclassification":true,"externalEffectsAuthorized":false});
   let mut changed=false;for old in e.obligations.iter_mut().filter(|o|o.required&&o.kind=="requested-outcome"&&o.original_span==child_span&&o.meaning["predicateSpan"]==dependent["predicateSpan"]&&o.meaning["negativeDirectiveSignal"]!=true){old.required=false;old.kind="context-or-dependent-meaning".into();old.surface_state="context-only".into();old.meaning["actualReadOnlyDependentContentReconciliation"]=receipt.clone();changed=true;}
   if changed{for parent in e.obligations.iter_mut().filter(|o|o.required&&o.kind=="requested-outcome"&&o.original_span==parent_span&&o.meaning["predicateSpan"]==*parent_predicate){parent.meaning["actualRecoveredCompositionalReadOnlyMatrixScope"]=scope.clone();}if !e.meaning_dependencies.contains(&receipt){e.meaning_dependencies.push(receipt);}}
  }
 }
 Ok(())
}
fn apply_ledger(e:&mut Executive,a:&Value,offset:usize)->Result<bool,String>{
    let Some(l)=ledger(a)else{return Ok(false);};
    let text=if offset==0{e.original_text.as_str()}else{e.original_text.get(offset..).unwrap_or("")};
    let scoped=e.active_scope.and_then(|[start,end]|e.original_text.get(start..end)).unwrap_or(text);
    if l["actualOriginalObjectiveSource"]!=e.original_source||l["actualOriginalObjectiveSha256"]!=sha(scoped)||l["externalEffectsAuthorized"]==true{return Ok(false);}
    reconcile_read_only_source_dependents(e,a,offset)?;let text=if offset==0{e.original_text.as_str()}else{e.original_text.get(offset..).unwrap_or("")};let scoped=e.active_scope.and_then(|[start,end]|e.original_text.get(start..end)).unwrap_or(text);
    let Some(rows)=l["actualOriginalSourceObligationOutcomes"].as_array().filter(|v|!v.is_empty())else{return Ok(false);};
    // A native reader may identify several different obligations within the
    // same original clause. Resolve the whole original clause only when
    // every separately represented role in that scope has actual evidence.
    // Order of local producer rows cannot erase an unresolved or opposed role.
    type Group<'a>=Vec<(&'a Value,&'a str,BTreeSet<String>)>;
    let mut groups=BTreeMap::<[usize;2],Group<'_>>::new();
    let mut admitted=0;
    for row in rows{
        let Some([a,b])=bounds(scoped,&row["originalSpan"])else{continue;};let Some(a)=a.checked_add(offset)else{continue;};let Some(b)=b.checked_add(offset)else{continue;};
        let Some(raw)=e.original_text.get(a..b)else{continue;};if row["originalClauseSha256"]!=sha(raw){continue;}
        let pins=row["originalEvidenceDigests"].as_array().into_iter().flatten().filter_map(Value::as_str).filter(|v|v.len()==64&&v.bytes().all(|b|b.is_ascii_hexdigit())).map(str::to_owned).collect::<BTreeSet<_>>();
        let mut state=row["state"].as_str().unwrap_or("unresolved");
        if !matches!(state,"fulfilled"|"conditional"|"unresolved"|"conflicting"|"deferred"){continue;}
        if state=="fulfilled"&&(pins.is_empty()||row["nativeMeaningDigest"].as_str().is_none_or(|v|v.len()!=64||!v.bytes().all(|b|b.is_ascii_hexdigit()))){state="unresolved";}
        admitted+=1;groups.entry([a,b]).or_default().push((row,state,pins));
    }
    let complete=l["actualAllOriginalSourceObligationsFulfilled"]==true&&admitted==rows.len()&&!groups.is_empty()&&groups.values().flatten().all(|(_,state,_)|*state=="fulfilled");
    let full_original_partition=complete&&offset==0&&e.active_scope.is_none()&&{
        let mut end=0usize;let mut valid=true;
        for &[a,b] in groups.keys(){if a>end&&e.original_text.get(end..a).is_none_or(|v|!v.trim().is_empty()){valid=false;break;}end=end.max(b);}
        valid&&e.original_text.get(end..).is_some_and(|v|v.trim().is_empty())
    };
    let partition_pins=if full_original_partition{groups.values().flatten().flat_map(|(_,_,pins)|pins.iter().cloned()).collect::<BTreeSet<_>>()}else{BTreeSet::new()};
    for ([a,b],group) in groups{
        let raw=&e.original_text[a..b];
        let state=if group.iter().any(|(_,v,_)|*v=="conflicting"){"conflicting"}
            else if group.iter().any(|(_,v,_)|*v=="unresolved"){"unresolved"}
            else if group.iter().any(|(_,v,_)|*v=="deferred"){"deferred"}
            else if group.iter().any(|(_,v,_)|*v=="conditional"){"conditional"}else{"fulfilled"};
        let pins=group.iter().filter(|(_,v,_)|*v=="fulfilled").flat_map(|(_,_,p)|p.iter().cloned()).collect::<BTreeSet<_>>();
        let explicit_resolution=group.iter().all(|(r,_,_)|r["actualOppositionResolvedByOriginalEvidence"]==true);
        let covered=e.obligations.iter().enumerate().filter(|(_,o)|o.required&&a<=o.original_span[0]&&o.original_span[1]<=b).map(|(i,_)|i).collect::<Vec<_>>();
        // A broad whole-response receipt can discharge one exact contained
        // source request when the producer proved all of its native roles.
        // It cannot silently certify several independent directives.
        let broad=complete&&covered.len()==1;
        let mut matched=false;
        for (i,o) in e.obligations.iter_mut().enumerate(){
            let exact=o.original_span==[a,b]&&o.original_clause_sha256==sha(raw);
            if o.kind!=GOAL_RELATION_MEANING&&(exact||broad&&covered[0]==i&&o.kind=="requested-outcome"){
                matched=true;
                if state=="fulfilled"&&!pins.is_empty()&&(o.state!="conflicting"||explicit_resolution){
                    o.state="fulfilled".into();for pin in &pins{if !o.evidence_digests.contains(pin){o.evidence_digests.push(pin.clone());}}
                }else if state=="conflicting"||o.state!="fulfilled"&&o.state!="conflicting"{o.state=state.into();}
            }
        }
        if !matched{
            // The producer discovered an original scope that the common
            // structural reader did not recognize. Keep its exact group and
            // roles as new obligations, not a generic answer category.
            let evidence=Value::Array(group.iter().map(|(r,_,_)|(*r).clone()).collect());
            let mut item=obligation(&e.original_source,&e.original_text,[a,b],"source-qualified-obligation",true,evidence)?;
            item.state=state.into();item.evidence_digests=pins.into_iter().collect();e.obligations.push(item);
        }
    }
    if full_original_partition&&!partition_pins.is_empty(){
        for o in e.obligations.iter_mut().filter(|o|o.kind=="whole-objective"&&o.required&&o.state!="conflicting"){
            o.state="fulfilled".into();for p in &partition_pins{if !o.evidence_digests.contains(p){o.evidence_digests.push(p.clone());}}
        }
    }
    Ok(complete)
}
pub(super) fn actual_research_source_evidence(a:&Value)->bool{
    let b=&a["synthesis"]["body"];if b["schema"]!="asterion.control.original-source-research-synthesis/1"||b["originalObjectiveSource"].as_str().is_none(){return false;}
    b["exactOriginalPassages"].as_array().into_iter().flatten().any(|r|r["source"]["sourceId"].is_string()&&r["source"]["sourceSha256"].is_string()&&r["sourceSpan"].as_array().is_some_and(|v|v.len()==2)&&r["originalSpan"].as_str().is_some_and(|text|r["originalSpanSha256"]==sha(text)))||
    b["actualTypedFieldWitnesses"].as_array().into_iter().flatten().any(|r|r["source"]["sourceId"].is_string()&&r["source"]["sourceSha256"].is_string()&&r["fieldPath"].is_string()&&r["valueDigest"]==sha(&r["actualObservedValue"].to_string()))
}
/// A partial generated project is a concrete artifact, not proof of
/// objective fulfillment. Reopen its exact source identity and file bytes
/// before allowing another interpretation to displace it in ordinary delivery.
fn exact_isolated_project_artifact(a:&Value,source:&str,text:&str)->bool{
 let v=&a["candidate"];
 if v["schema"]!="asterion.control.isolated-original-project-source-preview/1"||v["actualNativeProjectPreviewOnly"]!=true||v["sourceRoot"]!=source||v["originalObjective"]!=text||v["originalObjectiveSha256"]!=sha(text)||v["publicationAuthorized"]!=false||v["externalEffectsAuthorized"]!=false||v["productionActivationAuthorized"]!=false||!v["complete"].is_boolean(){return false;}
 let Some(files)=v["generatedFiles"].as_array().filter(|v|!v.is_empty())else{return false;};
 if v["actualNativeOriginalRouteCandidate"]["generatedFiles"]!=v["generatedFiles"]{return false;}
 let mut identity=BTreeMap::<String,String>::new();
 for f in files{let(Some(path),Some(file),Some(pin))=(f["path"].as_str(),f["source"].as_str(),f["sha256"].as_str())else{return false;};if path.is_empty()||path.starts_with('/')||path.contains('\\')||path.split('/').any(|p|p.is_empty()||p=="."||p=="..")||sha(file)!=pin||identity.insert(path.into(),pin.into()).is_some(){return false;}}
 digest("control.conversation.isolated-project-source-preview",&json!(identity)).is_ok_and(|hash|v["actualSourceArtifactDigest"]==hash)
}
pub(super) fn substantive_evidence(a:&Value)->bool{
    let nonempty=|v:&Value|v.as_array().is_some_and(|r|!r.is_empty())||v.as_object().is_some_and(|r|!r.is_empty())||v.as_str().is_some_and(|r|!r.trim().is_empty());
    let mut pending=vec![a];
    while let Some(a)=pending.pop(){
        let attributed=&a["actualCommonOriginalProofContributions"]["native-attributed-endpoint"]["body"]["actualIndependentlyReplayedSourceProof"];
        if attributed["actualLiveSourceInventoryReplayed"]==true&&attributed["actualOriginalLexicalAndDirectionalRoleReplayed"]==true&&nonempty(&attributed["actualCurrentAttributedEndpointProof"]["actualOriginalSourceRoots"])&&nonempty(&attributed["actualExactDeliveryText"]){return true;}
        if actual_research_source_evidence(a)||nonempty(&a["actualOriginalPassages"])||nonempty(&a["conditionalSolutions"])||nonempty(&a["solutions"])||
            a["actualOriginalSourceObligationOutcomeLedger"]["actualOriginalSourceObligationOutcomes"].as_array().into_iter().flatten().any(|r|r["originalEvidenceDigests"].as_array().is_some_and(|p|!p.is_empty()))||
            nonempty(&a["execution"]["stageReceipts"])&&nonempty(&a["execution"]["results"])||
            nonempty(&a["candidate"]["source"])||nonempty(&a["candidate"]["files"])||
            a["actualNativeGraphExecution"]["state"]=="completed"&&a["actualNativeGraphExecution"]["externalEffectsAuthorized"]==false&&nonempty(&a["actualNativeGraphExecution"]["receipts"])&&!a["actualRequestedOutput"].is_null(){return true;}
        for field in ["actualOriginalScopedContributions","actualPriorOriginalSourceContributions"]{
            for r in a[field].as_array().into_iter().flatten(){
                if r["actualLocalProofComplete"]==true{return true;}if r["answers"].is_object(){pending.push(&r["answers"]);}
            }
        }
        for field in ["actualPriorObjectiveContribution","originalWholeObjectiveContribution"]{
            let r=&a[field];if r["actualLocalProofComplete"]==true{return true;}if r["answers"].is_object(){pending.push(&r["answers"]);}
        }
        if a["actualCurrentSourceContribution"].is_object(){pending.push(&a["actualCurrentSourceContribution"]);}
    }false
}
/// Diagnose the missing dependency of an actual original objective. These
/// are evidence-bearing hypotheses, not a closed inventory of competencies.
/// Unknown gaps remain open; a blocker supplies a route, not proof.
fn gap_report(s:&Interaction,e:&Executive)->Value{
    let a=&s.answers;let kind=s.blocker["kind"].as_str().unwrap_or("");
    let unresolved=e.obligations.iter().filter(|o|o.required&&o.state!="fulfilled").map(|o|json!({"id":o.id,"originalSpan":o.original_span,"state":o.state,"evidenceDigests":o.evidence_digests})).collect::<Vec<_>>();
    let mut hypotheses=Vec::new();
    let mut add=|dimension:&str,basis:Value,alternative:&str|hypotheses.push(json!({"dimension":dimension,"observedBasis":basis,"proposedAlternative":alternative,"causeEstablished":false}));
    if s.phase=="awaiting-action"{add("authority",json!({"phase":s.phase,"planKind":s.plan["kind"]}),"retain-pending-reviewed-action");}
    if super::source_agenda::physical_blocker(&s.blocker){
        add("physical-computation",s.blocker.clone(),"resume-with-appropriate-physical-grant");
    }
    if matches!(kind,"linguistic-evidence"|"linguistic-acquisition")||s.meaning.is_null()&&e.structural_contract_digest.is_some()||e.obligations.iter().any(|o|o.required&&o.kind=="uninterpreted-question-scope"&&o.state!="fulfilled"){
        add("representation",json!({"blocker":s.blocker,"structure":e.structural_contract_digest,"competingInterpretations":s.interpretations.as_array().map_or(0,Vec::len)}),"reconsider-original-objective");
    }
    if matches!(kind,"operational-acquisition")||s.meaning["act"]=="query"&&a["status"]=="unknown"&&!a["sourceOwnerDefinedRelationQuery"].is_object(){
        add("knowledge-or-operation",json!({"blocker":s.blocker,"meaningAct":s.meaning["act"],"answerStatus":a["status"]}),"reviewed-native-acquisition-or-alternative-reasoning");
    }
    if kind=="expressive-knowledge"{add("communication-realization",s.blocker.clone(),"retain-exact-understood-meaning-and-acquire-missing-surface");}
    if a["sourceOwnerDefinedRelationQuery"].is_object()&&!owner_definition_proof(s){
       let r=&a["sourceOwnerDefinedRelationQuery"];
       add("source-proof-coverage",json!({"actualOriginalDefinitionScopeEstablished":r["actualCompleteOriginalDefinitionScopeEstablished"],"actualNativeTargetStatus":r["actualTargetProof"]["status"],"actualOriginalDefinitionClosureDigest":r["actualDefinitionClosureReceipt"]["digest"]}),"reconsider-unresolved-original-definition-branches");
    }
    let communication=&a["actualSemanticCommunicationPlan"];
    if communication.is_object()&&(communication["actualCompleteSourceScopeDelivery"]==false||
       communication["actualProofAncestryRequested"]==true&&communication["actualDeferredDerivationRootSlots"].as_array().is_some_and(|v|!v.is_empty())){
       add("communication-realization",json!({"actualOriginalQueryScope":communication["originalQueryAtoms"],"actualUnshownBindingCount":communication["unshownVerifiedBindingCount"],"actualDeferredProofSlots":communication["actualDeferredDerivationRootSlots"],"actualAllOriginalAnswerGroupsPresented":communication["actualAllOriginalAnswerGroupsPresented"]}),"retain-native-proof-and-renew-only-unfinished-realization");
    }
    let transport=&a["actualOriginalNativeResponseDelivery"]["body"];
    if transport["actualAllCurrentOriginalSurfacesTransported"]==false{
       add("communication-transport",json!({"actualOriginalProofSurfaces":transport["actualOriginalProofSurfaces"],"actualFinalAnswerSha256":transport["actualFinalAnswerSha256"]}),"restore-exact-current-native-output-without-new-reasoning");
    }
    if e.obligations.iter().any(|o|o.required&&o.state=="conflicting"){
        add("competing-evidence",json!({"unresolvedObligations":unresolved}),"preserve-and-reconsider-opposing-original-evidence");
    }
    if ledger(a).is_some()&&!unresolved.is_empty(){
        add("source-proof-coverage",json!({"sourceLedger":ledger(a).map(|l|&l["actualAllOriginalSourceObligationsFulfilled"]),"unresolvedObligations":unresolved}),"renew-original-source-proof");
    }
    if a["execution"]["executionEstablished"]==false||a["candidate"]["state"]=="unresolved"||a["candidate"]["state"]=="blocked"||original_construction_gap(s){
        add("execution-or-construction",json!({"executionState":a["execution"]["state"],"candidateState":a["candidate"]["state"],"originalConstructionStatus":a["status"],"originalConstructionContractDigest":s.meaning["contractDigest"],"originalConstructionContractComplete":a["contract"]["complete"],"unresolvedObligations":a["unresolvedObligations"]}),"reviewed-alternative-construction");
    }
    if !unresolved.is_empty()&&e.obligations.iter().any(|o|o.required&&o.state=="fulfilled"){
        add("objective-composition",json!({"unresolvedObligations":unresolved}),"continue-unfulfilled-original-scopes");
    }
    drop(add);if hypotheses.is_empty()&&!unresolved.is_empty(){hypotheses.push(json!({"dimension":"undetermined","observedBasis":{"meaningAvailable":!s.meaning.is_null(),"sourceCoverageAvailable":ledger(a).is_some()},"proposedAlternative":"retain-unresolved-objective","causeEstablished":false}));}
    json!({"schema":"asterion.control.actual-objective-gap/1","originalObjectiveSha256":e.original_text_sha256,"unresolvedObligations":unresolved,"actualOriginalPragmaticDemandAlternatives":e.pragmatic_demands,"actualProvedScopesWithIncompleteSurface":e.obligations.iter().filter(|o|o.required&&o.state=="fulfilled"&&o.surface_state=="proof-retained-delivery-incomplete").map(|o|json!({"id":o.id,"originalSpan":o.original_span,"sourceProofState":o.state,"surfaceState":o.surface_state,"evidenceDigests":o.evidence_digests})).collect::<Vec<_>>(),"hypotheses":hypotheses,"externalEffectsAuthorityChanged":false})
}
/// Construction may have recognized an objective without generating its
/// implementation. Reopen understanding against the original owner scope,
/// not an alleged completed project or a new operation/effect request.
fn original_construction_gap(s:&Interaction)->bool{
 let a=&s.answers;let m=&s.meaning;
 m["act"]=="construct-original-native-mechanism"&&m["utteranceSource"]==s.source&&
 a["status"]=="original-native-construction-unresolved"&&a["externalEffectsAuthorized"]==false&&
 a["publicationAuthorized"]==false&&
 (m["originalObjectiveSha256"]==sha(&s.text)||
  a["candidate"]["sourceRoot"]==s.source&&a["candidate"]["originalObjective"]==s.text)
}
fn mixed_assertion_operated(s:&Interaction)->bool{
    s.answers["actualMixedDialogueResults"].as_array().into_iter().flatten().any(|r|
        r["actualOriginalOperation"]["originalSpeechAct"]=="assert"&&r["actualDeferredOriginalDependencyOperation"]!=true)
}
fn admits_reconsideration(s:&Interaction,e:&Executive)->bool{
    // A mixed stream has already sequenced its actual source revisions.
    // Reconsidering the complete original after one failed operation must
    // not replay already accepted statements/corrections. Its independent
    // read scopes are handled by the native mixed continuation itself.
    if mixed_assertion_operated(s){return false;}
    if exact_isolated_project_artifact(&s.answers,&s.source,&s.text){return false;}
    if e.ordinary_reconsideration_attempted||!s.objective_analysis_authorized||!s.objective_analysis.is_null()||!matches!(s.phase.as_str(),"done"|"blocked"){return false;}
    let gap=gap_report(s,e);let hypotheses=gap["hypotheses"].as_array().map(Vec::as_slice).unwrap_or(&[]);
    if hypotheses.iter().any(|h|matches!(h["dimension"].as_str(),Some("authority"|"physical-computation"))){return false;}
    let genuine_read_or_reviewed_goal=s.meaning["act"]=="query"||ledger(&s.answers).is_some()||!s.objective_catalog.is_null()||
        original_construction_gap(s)||e.obligations.iter().filter(|o|o.required).count()>1;
    genuine_read_or_reviewed_goal&&hypotheses.iter().any(|h|matches!(h["dimension"].as_str(),Some("representation"|"knowledge-or-operation"|"competing-evidence"|"source-proof-coverage"|"execution-or-construction"|"objective-composition")))
}
/// Preserve the independently evaluated output before optional observers and
/// rhetorical planners run. A renderer may propose a nicer expression, but
/// it cannot erase an original proof surface merely by returning text.
pub(super) struct OriginalDelivery {source:String,objective:String,meaning:String,surfaces:Vec<(usize,String,String)>}
pub(super) fn capture_original_delivery(s:&Interaction)->Option<OriginalDelivery>{
 if s.phase!="done"{return None;}
 let original=s.responses.iter().filter_map(|row|row["text"].as_str()).collect::<Vec<_>>().join("\n");
 if !(local_proof_complete(s)||combined_scope_proof_valid(s,&original)||exact_isolated_project_artifact(&s.answers,&s.source,&s.text)||substantive_evidence(&s.answers)||dialogue::verified_current_source_report_evidence(s,&original)||super::formal_discourse::verified_analysis(s)||common_event_certificate_valid(s)||common_conditional_certificate_valid(s)||integration_dialogue::validated_integration_proposal(s)||s.answers["candidate"]["actualOriginalAuthoringPlan"]["body"]["schema"]=="asterion.control.original-source-document-composition/1"){return None;}
 let surfaces=s.responses.iter().enumerate().filter_map(|(i,row)|{
   let text=row["text"].as_str().filter(|v|!v.trim().is_empty())?;
   Some((i,text.to_owned(),digest("control.source-turn-response",row).ok()?))
 }).collect::<Vec<_>>();
 if surfaces.is_empty(){return None;}
 Some(OriginalDelivery{source:s.source.clone(),objective:sha(&s.text),meaning:digest("control.delivery-original-meaning",&s.meaning).ok()?,surfaces})
}
impl OriginalDelivery{
 pub(super) fn current_for_delivery(&self,s:&Interaction)->bool{
  self.source==s.source&&self.objective==sha(&s.text)&&digest("control.delivery-original-meaning",&s.meaning).is_ok_and(|v|v==self.meaning)&&
  self.surfaces.iter().all(|(ordinal,text,pin)|s.responses.get(*ordinal).is_some_and(|row|row["text"]==*text&&digest("control.source-turn-response",row).ok().as_ref()==Some(pin)))
 }
 /// Retain the exact source proof as primary when a competing presentation
 /// omitted it. Do not copy previous utterances into a corrected objective;
 /// this contract is only about current input and current producer output.
 pub(super) fn preserve(&self,s:&Interaction,answer:&mut String)->bool{
  if !self.current_for_delivery(s){return false;}
  let missing=self.surfaces.iter().any(|(_,v,_)|!answer.contains(v.as_str()));
  if !missing{return false;}
  let mut original=self.surfaces.iter().map(|(_,text,_)|text.clone()).collect::<Vec<_>>().join("\n");
  // An argument, correction, clarification or additional reasoning can
  // be useful but is not an independent replacement for the source result.
  // Keep the alternate when it actually adds material, not a second copy.
  let proposed=answer.trim();
  if !proposed.is_empty()&&!original.contains(proposed)&&(
       s.meaning["explain"]==true||s.meaning["purposeExplanation"].is_object()||
       s.meaning["conversationIntent"]["explanatoryPurpose"]==true||
       s.revision_receipt["replacementSource"]==s.source||
       s.answers["actualUnresolvedOriginalScopes"].as_array().is_some_and(|v|!v.is_empty())||
       s.answers["actualNativeConditionalAcousticClarification"].is_object()){
    original.push_str("\n\n");original.push_str(proposed);
  }
  // Additional native response rows from the observers retain their own
  // exact text and are not lost when the primary result is restored.
  for row in &s.responses{
    if let Some(text)=row["text"].as_str().filter(|v|!v.trim().is_empty()&&!original.contains(*v)){
      original.push('\n');original.push_str(text);
    }
  }
  *answer=original;true
 }
 pub(super) fn receipt(&self,s:&Interaction,answer:&str,restored:bool)->Result<Value,String>{
  let current=self.current_for_delivery(s);
  let rows=self.surfaces.iter().map(|(ordinal,text,pin)|{
   let span=answer.find(text.as_str()).map(|a|[a,a+text.len()]);
   json!({"actualOriginalResponseOrdinal":ordinal,"actualOriginalResponseDigest":pin,"actualOriginalSurfaceSha256":sha(text),"actualFinalAnswerByteSpan":span})
  }).collect::<Vec<_>>();
  let all=current&&!rows.is_empty()&&rows.iter().all(|r|r["actualFinalAnswerByteSpan"].is_array());
  let body=json!({"schema":"asterion.control.original-native-response-delivery/1","originalSource":self.source,"originalTextSha256":self.objective,
    "actualOriginalMeaningDigest":self.meaning,"actualFinalAnswerSha256":sha(answer),"actualOriginalProofSurfaces":rows,
    "actualAllCurrentOriginalSurfacesTransported":all,"actualSourceProofSurfaceRestored":restored,
    "meaningOrCompetenceEstablishedByTransport":false,"externalEffectsAuthorized":false});
  Ok(json!({"digest":digest("control.original-native-response-delivery",&body)?,"body":body}))
 }
}
// A closed native proof and a complete communicative surface are two
// different results. The surface inventory has exact byte coordinates in
// the response that the ordinary host actually receives.
pub(super) fn verified_local_scope_delivery(s:&Interaction,answer:&str)->bool{!answer.trim().is_empty()&&verified_semantic_plan_delivery(s,answer)}
fn verified_semantic_plan_delivery(s:&Interaction,answer:&str)->bool{
 if !dialogue::verified_current_native_dialogue_delivery(s,answer){return false;}
 let p=&s.answers["actualSemanticCommunicationPlan"];
 if p.is_null()||p["actualResponseSha256"].is_null(){return true;} // legacy route retains its original proof semantics
 if p["schema"]!="asterion.control.native-proof-response-plan/1"||p["originalSource"]!=s.source||p["originalTextSha256"]!=sha(&s.text)||
  p["externalEffectsAuthorized"]!=false||p["actualKnowledgeRevision"]!=s.knowledge.revision||p["actualResponseStatus"]!=s.answers["status"]||
  p["originalMeaning"]["act"]!=s.meaning["act"]||p["originalMeaning"]["excludedBinding"]!=s.meaning["excludedBinding"]{return false;}
 let Ok(queries)=super::atoms(&s.meaning)else{return false;};if p["originalQueryAtoms"]!=json!(queries){return false;}
 let Some(response)=s.responses.iter().find(|r|r["basis"]=="exact-native-proof-communicative-plan"&&r["text"].as_str().is_some_and(|v|p["actualResponseSha256"]==sha(v))).and_then(|r|r["text"].as_str())else{return false;};
 if !answer.contains(response){return false;}
 let surface=|row:&Value|->Option<&str>{
   let [a,b]=bounds(response,&row["actualResponseByteSpan"])?;let text=response.get(a..b)?;
   (row["actualResponseSpanSha256"]==sha(text)).then_some(text)
 };
 let act=s.meaning["act"].as_str().unwrap_or("");let status=s.answers["status"].as_str().unwrap_or("");
 let explain=s.meaning["explain"]==true||s.meaning["conversationIntent"]["explanatoryPurpose"]==true;
 if p["actualProofAncestryRequested"]!=explain{return false;}
 if act=="count-query"{
    let count=&p["actualPrimaryCountValueSurface"];let Some(n)=s.answers["aggregate"]["count"].as_u64()else{return false;};
    if p["actualCountAggregate"]!=s.answers["aggregate"]||count["actualAggregateValue"].as_u64()!=Some(n)||surface(count).is_none_or(|v|!v.contains(&n.to_string())){return false;}
    if !explain{return true;}
 }
 let (Some(groups),Some(rendered))=(p["actualIndependentBindingOrAlternativeGroups"].as_array(),p["actualGroupedSourceScopeRealizations"].as_array())else{return false;};
 if groups.is_empty()||rendered.len()!=groups.len()||p["unshownVerifiedBindingCount"].as_u64()!=Some(0){return false;}
 let mut shown=BTreeMap::new();let mut end=0;
 for row in rendered{
    let Some(i)=row["actualOriginalGroupOrdinal"].as_u64().and_then(|x|usize::try_from(x).ok()).filter(|x|*x<groups.len())else{return false;};
    let Some([a,b])=bounds(response,&row["actualResponseByteSpan"])else{return false;};
    let Some(text)=surface(row)else{return false;};
    if a<end||shown.insert(i,(row,text)).is_some(){return false;}end=b;
 }
 if p["actualDisplayedGroupOrdinals"]!=json!(shown.keys().collect::<Vec<_>>()) {return false;}
 let mut roots=BTreeSet::<usize>::new();let mut seen=BTreeSet::<String>::new();let mut independent=Vec::<String>::new();
 let binding_label=|binding:&Value|->Option<String>{
    let b=binding.as_object()?;if b.is_empty(){return None;}
    Some(b.iter().map(|(k,v)|{let value=v.as_str().map(|x|dialogue::scoped_subject_label(s,x)).unwrap_or_else(||v.to_string());if b.len()==1{value}else{format!("{k}: {value}")}}).collect::<Vec<_>>().join(", "))
 };
 let mut label_counts=BTreeMap::<String,usize>::new();
 for g in groups{if let Some(label)=binding_label(&g["actualCompleteJointBinding"]){*label_counts.entry(label).or_default()+=1;}}

 // Each displayed proposition must replay an actual current native belief,
 // including identity, exact argument values and polarity, not only a
 // structurally similar proposition or a cited status.
 for (i,g) in groups.iter().enumerate(){
    let Some((render,paragraph))=shown.get(&i).copied()else{return false;};
    let Some(claims)=g["actualVerifiedClaims"].as_array()else{return false;};
    let mut actual_atoms=Vec::new();
    for claim in claims{
       let Ok(atom)=decode::<Atom>(&claim["atom"],"actual delivered native semantic atom")else{return false;};
       let evidence=&claim["evidence"];let Some(witnesses)=evidence["actualQueryWitnesses"].as_array().filter(|v|!v.is_empty())else{return false;};
       let Some(slots)=evidence["actualDerivationRootSlots"].as_array().filter(|v|!v.is_empty())else{return false;};
       let mut current=BTreeSet::new();
       for slot in slots{
          let Some(slot)=slot.as_u64().and_then(|v|usize::try_from(v).ok())else{return false;};
          let Some(b)=s.knowledge.beliefs.get(slot).and_then(Option::as_ref)else{return false;};
          if b.atom!=atom||b.epistemic.conditional()||!b.valid.contains(s.time)||!witnesses.iter().any(|w|w["belief"]==b.id&&w["atom"]==json!(b.atom)&&w["sources"]==json!(b.sources)){return false;}
          current.insert(b.id.as_str());roots.insert(slot);
       }
       if current.len()!=witnesses.len()||witnesses.iter().any(|w|w["belief"].as_str().is_none_or(|id|!current.contains(id))){return false;}
       actual_atoms.push(atom);
    }
    if g["actualCompleteJointBinding"].is_object(){
       let binding=&g["actualCompleteJointBinding"];let Ok(b)=decode::<Bindings>(binding,"delivered joined binding")else{return false;};
       let expected=queries.iter().map(|q|semantic::substitute_atom(q,&b)).collect::<Result<Vec<_>,_>>();if expected.ok().as_ref()!=Some(&actual_atoms)||
       !s.answers["solutions"].as_array().is_some_and(|v|v.iter().any(|r|r["bindings"]==*binding))||!seen.insert(binding.to_string()){return false;}
    }else{
       let field=if act=="alternative-query"{"originalAlternative"}else{"originalIndependentConjunct"};
       let Some(q)=g.get(field).and_then(|v|decode::<Atom>(v,"delivered independent original query").ok())else{return false;};
       let source_rows=if act=="alternative-query"{&s.answers["alternatives"]}else{&s.answers["conjuncts"]};
       let expected_status=if act=="alternative-query"{&g["status"]}else{&g["actualIndividualConjunctStatus"]};
       if !queries.contains(&q)||!source_rows.as_array().is_some_and(|v|v.iter().any(|r|r["query"]==json!(q)&&r["status"]==*expected_status))||
        render["actualOriginalSourceScope"]!=json!(q){return false;}independent.push(q.key());
       let scoped=&render["actualOriginalScopeRealization"];
       if scoped["actualOriginalScopeAtom"]!=json!(q)||scoped["actualDisplayedSolverStatus"]!=*expected_status||
        scoped["actualOriginalScopeText"].as_str().is_none_or(|v|v.trim().is_empty()||!paragraph.contains(v.trim()))||
        scoped["actualDisplayedStatusText"].as_str().is_none_or(|v|v.trim().is_empty()||!paragraph.contains(v)){return false;}
       for a in &actual_atoms{if !(semantic::unify_atom(&q,a,&mut Bindings::new()).unwrap_or(false)||semantic::unify_atom(&q.opposite(),a,&mut Bindings::new()).unwrap_or(false)){return false;}}
    }
    let label=render["actualBindingLabel"].as_str();
    let expected_label=binding_label(&g["actualCompleteJointBinding"]).map(|name|if label_counts.get(&name).copied().unwrap_or(0)>1{format!("{name} [{}]",g["actualCompleteJointBinding"])}else{name});
    if label!=expected_label.as_deref()||label.is_some_and(|v|!paragraph.contains(v)){return false;}
    let Some(surfaces)=render["actualGroupClaimRealizations"].as_array()else{return false;};
    if label.is_none()||explain{
       if surfaces.len()!=claims.len(){return false;}
       for (claim,realized) in claims.iter().zip(surfaces){
          if realized["actualVerifiedAtom"]!=claim["atom"]||realized["exactSourceEvidence"]!=claim["evidence"]||
            realized["actualSurfaceText"].as_str().is_none_or(|v|v.trim().is_empty()||!paragraph.contains(v.trim())){return false;}
       }
    }
 }
 if act=="alternative-query"||status=="refuted"{if independent!=queries.iter().map(Atom::key).collect::<Vec<_>>(){return false;}}else{
    let expected=s.answers["solutions"].as_array().into_iter().flatten().map(|r|r["bindings"].to_string()).collect::<BTreeSet<_>>();if seen!=expected{return false;}
 }
 if explain{
    let Some(nodes)=p["actualSourceDerivationNodes"].as_object()else{return false;};
    let Some(segments)=p["actualLogicalExplanationSegments"].as_array()else{return false;};
    let mut visited=BTreeSet::new();let mut agenda=roots.into_iter().collect::<Vec<_>>();
    while let Some(slot)=agenda.pop(){if !visited.insert(slot){continue;}
       let Some(b)=s.knowledge.beliefs.get(slot).and_then(Option::as_ref)else{return false;};
       let Some(node)=nodes.get(&slot.to_string())else{return false;};
       if b.epistemic.conditional()||!b.valid.contains(s.time)||node["beliefId"]!=b.id||node["exactGroundedAtom"]!=json!(b.atom)||node["actualOriginalSourceRoots"]!=json!(b.sources){return false;}
       if let Some(rule)=&b.rule{
         let r=&node["actualNativeRuleReplay"];
         if r["ruleId"]!=*rule||r["actualRuleBinding"]!=json!(b.bindings)||node["parentSlots"]!=json!(b.parents)||node["sourceContraryWitnessPresent"]!=false{return false;}
         let Some(actual)=s.knowledge.rules.iter().find(|row|row.id==*rule&&!row.epistemic.conditional())else{return false;};
         let Ok(conclusion)=semantic::substitute_atom(&actual.conclusion,&b.bindings)else{return false;};
         let Ok(premises)=actual.premises.iter().map(|a|semantic::substitute_atom(a,&b.bindings)).collect::<Result<Vec<_>,_>>()else{return false;};
         if conclusion!=b.atom||r["exactGroundedConclusion"]!=json!(conclusion)||r["exactGroundedPremises"]!=json!(premises)||r["originalSourceRoots"]!=json!(actual.sources){return false;}
         let multiset=|items:Vec<&Atom>|{let mut counts=BTreeMap::<String,usize>::new();for a in items{*counts.entry(a.key()).or_default()+=1;}counts};
         let parents=b.parents.iter().filter_map(|p|s.knowledge.beliefs.get(*p).and_then(Option::as_ref).filter(|v|!v.epistemic.conditional()&&v.valid.contains(s.time)&&v.sources.is_subset(&b.sources)).map(|v|&v.atom)).collect::<Vec<_>>();
         if parents.len()!=b.parents.len()||multiset(parents)!=multiset(premises.iter().collect()){return false;}
         if !segments.iter().any(|seg|seg["actualIndependentRuleReplay"]==*r&&surface(seg).is_some_and(|text|seg["actualNativePremiseAndConclusionSurfaces"].as_array().is_some_and(|v|!v.is_empty()&&v.iter().all(|s|s["actualSurfaceText"].as_str().is_some_and(|t|!t.trim().is_empty()&&text.contains(t.trim())))))){return false;}
         agenda.extend(b.parents.iter().copied());
       }
    }
 }
 true
}
fn valid_original_delivery(s:&Interaction,answer:&str)->bool{
 let record=&s.answers["actualOriginalNativeResponseDelivery"];
 if record.is_null(){return true;} // legacy/unqualified routes keep their own independently checked proof contracts
 let b=&record["body"];
 if b["schema"]!="asterion.control.original-native-response-delivery/1"||b["originalSource"]!=s.source||b["originalTextSha256"]!=sha(&s.text)||
  b["actualOriginalMeaningDigest"].as_str()!=digest("control.delivery-original-meaning",&s.meaning).ok().as_deref()||
  b["actualFinalAnswerSha256"]!=sha(answer)||b["externalEffectsAuthorized"]!=false||
  record["digest"].as_str()!=digest("control.original-native-response-delivery",b).ok().as_deref()||b["actualAllCurrentOriginalSurfacesTransported"]!=true{return false;}
 b["actualOriginalProofSurfaces"].as_array().is_some_and(|rows|!rows.is_empty()&&rows.iter().all(|row|{
  let Some(response)=row["actualOriginalResponseOrdinal"].as_u64().and_then(|i|usize::try_from(i).ok()).and_then(|i|s.responses.get(i))else{return false;};
  let Some(text)=response["text"].as_str()else{return false;};
  row["actualOriginalResponseDigest"].as_str()==digest("control.source-turn-response",response).ok().as_deref()&&row["actualOriginalSurfaceSha256"]==sha(text)&&
  bounds(answer,&row["actualFinalAnswerByteSpan"]).and_then(|[a,b]|answer.get(a..b))==Some(text)
 }))
}
pub(super) fn outcome(s:&mut Interaction,answer:&str,processing:&str)->Result<Value,String>{
    if s.phase=="deleted"{return Ok(json!({"schema":OUTCOME,"objectiveId":s.id,"phase":"deleted","processingState":"deleted","answerState":"none","fulfillmentState":"deleted","objectiveComplete":false,"meaningfulAnswerDelivered":false,"answerSha256":Value::Null,"originalSource":"","originalTextSha256":sha(""),"obligations":[],"effectState":"none","verifiedExternalEffect":false,"qualificationState":"unqualified","independentlyDemonstratedCompetence":false,"successfulTransferEstablished":false,"ownerSatisfactionEstablished":false,"externalEffectsAuthorityChanged":false}));}
    ensure(s)?;refresh(s)?;
    let delivered=valid_original_delivery(s,answer)&&verified_semantic_plan_delivery(s,answer);let delivery_receipt_present=s.answers["actualOriginalNativeResponseDelivery"].is_object();let proof=local_proof_complete(s);let partial=actual_partial(&s.answers);let combined=combined_scope_proof_valid(s,answer);
    let a=&s.answers;
    let factorized_scopes=if a["actualFactorizedJointAnswer"].is_object(){factorized_qualified_components(s).unwrap_or_default()}else{vec![]};let original_scopes=current_common_scopes(s);
    let report_evidence=dialogue::verified_current_source_report_evidence(s,answer);
    let pragmatic_evidence=common_pragmatic_useful(s)&&delivered;let historical_process_evidence=validated_own_process_useful(s,answer)&&delivered;
    let pragmatic_certificate=common_pragmatic_certificate_valid(s).then(||s.answers["actualCommonOriginalProofContributions"]["native-pragmatic-demand"].clone());
    let research_projection=if a["synthesis"].is_object(){independently_projected_research_answer(s)?}else{false};
    let source_evidence=super::source_activity_lifecycle_context::validated(s,false)||delivered&&!exact_conditional_source_surfaces(a,&s.text,&s.source,&s.evidence.roots().collect::<BTreeSet<_>>()).is_empty()||substantive_evidence(a)||report_evidence||pragmatic_evidence||historical_process_evidence||!factorized_scopes.is_empty()||super::formal_discourse::verified_analysis(s)||common_event_certificate_valid(s)||common_conditional_certificate_valid(s)||integration_dialogue::validated_integration_proposal(s)||super::source_document_authoring::verified_candidate(s)||super::source_speech_expression::interrupted_visual_read_evidence(s)||super::source_elysium_av_context::validated_attached_visual_continuation(s,false);
    // A pure blocked diagnostic or generic uncertainty string is delivered
    // as such, not counted as a meaningful answer to the original objective.
    let surface_available=!answer.trim().is_empty()&&s.phase=="done"&&!s.meaning.is_null()&&a.as_object().is_some_and(|v|!v.is_empty());
    let useful=!answer.trim().is_empty()&&(proof||combined||source_evidence)&&s.phase!="deleted";
    {let e=s.executive.as_mut().unwrap();let offset=e.active_scope.map_or(0,|scope|scope[0]);let _=apply_ledger(e,&s.answers,offset)?;apply_compound(e,&s.answers)?;apply_factorized_scopes(e,&s.meaning,&factorized_scopes)?;apply_common_scopes(e,&original_scopes)?;if let Some(certificate)=&pragmatic_certificate{apply_pragmatic_scopes(e,certificate)?;}}
    // A replayed lifecycle proof can answer distinct predicates in one
    // sentence. Bind each exact structural obligation to its actual source
    // answer row and the delivered surface, rather than counting a single
    // response as only one (or every) objective.
    let lifecycle_rows=if delivered{super::source_activity_lifecycle_context::verified_request_rows(s)}else{vec![]};
    let e=s.executive.as_mut().unwrap();
    if e.active_scope.is_none(){
      for (source,row) in lifecycle_rows{
        let Some(span)=row_bounds(&e.original_text,&source)else{continue;};
        let pin=digest("control.exact-delivered-activity-request-scope",&json!([e.original_source,e.original_text_sha256,source,row,sha(answer)]))?;
        for o in e.obligations.iter_mut().filter(|o|o.required&&o.kind=="requested-outcome"&&o.state!="conflicting"&&o.original_span==span&&o.meaning["predicateSpan"]==source["predicateSpan"]){
          let mut actual=o.meaning.clone();if let Some(obj)=actual.as_object_mut(){obj.remove("independentStructuralReadings");}
          if actual!=source{continue;}
          o.state="fulfilled".into();if !o.evidence_digests.contains(&pin){o.evidence_digests.push(pin.clone());}
        }
      }
    }
    let required=e.obligations.iter().filter(|o|o.required).count();
    // A proven single complete original operation retains its exact native
    // witness. It is not generalized to multiple source requests.
    if proof&&!partial&&required==1&&e.active_scope.is_none(){
        let pin=digest("control.actual-original-objective-result",&json!([s.meaning,s.answers,s.responses]))?;
        let original=&e.original_text;
        for o in e.obligations.iter_mut().filter(|o|o.required&&o.state!="conflicting"&&o.kind!="constraint"&&o.kind!=GOAL_RELATION_MEANING&&
            (o.kind!="uninterpreted-question-scope"||original.get(o.original_span[0]..o.original_span[1]).is_some_and(|v|v.trim()==original.trim()))){o.state="fulfilled".into();if !o.evidence_digests.contains(&pin){o.evidence_digests.push(pin.clone());}}
    }
    let complete=s.phase=="done"&&delivered&&(!partial||combined)&&required>0&&e.obligations.iter().filter(|o|o.required).all(|o|o.state=="fulfilled")&&e.active_scope.is_none();
    for obligation in &mut e.obligations{
       obligation.surface_state=if !obligation.required{"context-only"}else if obligation.state!="fulfilled"{"unresolved"}
       else if !matches!(s.phase.as_str(),"done"|"blocked")||answer.trim().is_empty(){"proof-retained-delivery-pending"}
       else if delivered&&(combined||delivery_receipt_present&&required==1)&&useful{"current-exact-native-surface-retained"}
       else if delivered&&delivery_receipt_present&&useful{"whole-native-response-retained-scope-surface-not-isolated"}
       else if delivered&&useful{"legacy-delivery-not-independently-pinned"}
       else{"proof-retained-delivery-incomplete"}.into();
    }
    let fulfillment=if s.phase=="deleted"{"deleted"}else if s.phase=="awaiting-action"{"awaiting-action"}else if !matches!(s.phase.as_str(),"done"|"blocked"){"in-progress"}else if complete{"complete"}else if useful||e.obligations.iter().any(|o|o.required&&o.state=="fulfilled"){"partial"}else{"unresolved"};
    let effect=if s.phase=="awaiting-action"||s.plan.is_object()&&s.plan["kind"].is_string(){"planned"}else{"none"};
    let answer_state=if useful{if complete{"meaningful"}else{"partial"}}else if surface_available{"partial"}else{"none"};
    // Learning from an effect authorization request or a refused physical
    // grant as though the objective failed would systematically select
    // against correct planning and expensive unfinished reasoning. The
    // actual interaction outcome still reports these states immediately.
    let feedback_deferred=s.phase=="awaiting-action"||super::source_agenda::physical_blocker(&s.blocker)||
        !e.source_deferrals.is_empty()&&!complete&&e.source_deferrals.values().any(|r|r["actualResourceRefusalNotCompetenceFailure"]==true);
    let feedback_attributed=delivered&&(proof||combined||!factorized_scopes.is_empty()||!original_scopes.is_empty()||report_evidence||research_projection||pragmatic_evidence||historical_process_evidence);
    let terminal=if !feedback_deferred&&!e.terminal_observed&&e.active_scope.is_none()&&matches!(s.phase.as_str(),"done"|"blocked"){
        e.terminal_observed=true;
        e.selected_mechanism.clone().map(|m|{
           let root_attempts=e.attempts.iter().filter(|r|r["actualSourceCandidateProduced"]==true&&r["scope"].is_null()).collect::<Vec<_>>();
           let features=root_attempts.iter().rev().find(|r|r["mechanism"]==m).map(|r|r["actualSourceAgendaFeatures"].clone()).unwrap_or_default();
           let isolated=root_attempts.len()==1&&root_attempts[0]["mechanism"]==m&&e.contributions.is_empty()&&
               s.answers["actualOriginalScopedContributions"].as_array().is_none_or(Vec::is_empty)&&s.answers["actualPriorObjectiveContribution"].is_null()&&
               s.answers["actualPriorOriginalSourceContributions"].as_array().is_none_or(Vec::is_empty);
           (m,features,isolated)
        })
    }else{None};
    let observed_mechanism=terminal.as_ref().and_then(|(id,_,isolated)|(*isolated).then_some(id.clone()));
    if let Some((mechanism,features,isolated))=terminal{
        let record=s.experiences.entry(mechanism.clone()).or_default();if complete{record.objective_fulfilled=record.objective_fulfilled.saturating_add(1);}else{record.objective_not_fulfilled=record.objective_not_fulfilled.saturating_add(1);}
        if isolated{super::source_agenda::record_whole_outcome(s,&mechanism,&features,complete,feedback_attributed);}
    }
    let mut gap=gap_report(s,s.executive.as_ref().unwrap());
    gap["actualObservedFinalObjectiveDimensions"]=json!({"actualLocalNativeProofEstablished":proof,"actualExactNativeSurfaceTransportEstablished":if delivery_receipt_present||combined{json!(delivered)}else{Value::Null},"actualMeaningfulNativeAnswer":useful,"actualWholeOriginalObjectiveComplete":complete,"actualIndependentCompetenceNotEstablishedByInteraction":true,"actualMechanismOutcomeFeedbackDeferred":feedback_deferred,"actualIndependentlyBoundPartialScopeFeedback":feedback_attributed&&!complete});
    if !complete{
        if let Some(id)=observed_mechanism{if let Some(record)=s.experiences.get_mut(&id){record.last_gap=gap.clone();}}
    }
    let e=s.executive.as_ref().unwrap();
    Ok(json!({"schema":OUTCOME,"objectiveId":s.id,"originalSource":e.original_source,"originalTextSha256":e.original_text_sha256,"phase":s.phase,
        "processingState":processing,"answerState":answer_state,"fulfillmentState":fulfillment,"objectiveComplete":complete,
        "answerSha256":if answer.is_empty(){Value::Null}else{json!(sha(answer))},"meaningfulAnswerDelivered":useful,"actualOriginalProofSurfaceDeliveryVerified":delivered&&delivery_receipt_present,
        "effectState":effect,"verifiedExternalEffect":false,"qualificationState":"unqualified","independentlyDemonstratedCompetence":false,
        "successfulTransferEstablished":false,"ownerSatisfactionEstablished":false,"obligations":e.obligations,
        "originalStructuralContractDigest":e.structural_contract_digest,"actualSelectedMechanism":e.selected_mechanism,
        "actualMechanismAttempts":e.attempts,"actualCapabilityGap":gap,"actualScopedContributionCount":e.contributions.len()+s.answers["actualOriginalScopedContributions"].as_array().map_or(0,Vec::len),
        "actualOriginalMeaningDependencies":e.meaning_dependencies,"actualOriginalPragmaticDemandAlternatives":e.pragmatic_demands,
        "externalEffectsAuthorityChanged":false}))
}

fn apply_compound(e:&mut Executive,a:&Value)->Result<(),String>{
    if !matches!(a["status"].as_str(),Some("compound-answered"|"compound-answered-partial")){return Ok(());}
    for row in a["clauses"].as_array().into_iter().flatten(){
        let clause=&row["clause"];let (Some(start),Some(end))=(clause["startByte"].as_u64().and_then(|v|usize::try_from(v).ok()),clause["endByte"].as_u64().and_then(|v|usize::try_from(v).ok()))else{continue;};
        let Some(raw)=e.original_text.get(start..end)else{continue;};if Some(raw)!=clause["text"].as_str(){continue;}
        let proved=clause["sourceInferredSingleMeaning"]!=true&&compound::verified_child(row,&e.original_source,&e.original_text,e.original_offset);
        let pins=if proved{vec![digest("control.actual-compound-original-result",row)?]}else{vec![]};
        let candidates=e.obligations.iter().enumerate().filter(|(_,o)|o.required&&start<=o.original_span[0]&&o.original_span[1]<=end).map(|(i,_)|i).collect::<Vec<_>>();
        // A clause's exact joint interpretation covers all of its own roles
        // only if the original compound producer explicitly qualified it.
        if proved&&clause["verifiedSingleMeaning"]==true&&!candidates.is_empty(){
            for i in candidates{let o=&mut e.obligations[i];if o.state=="conflicting"||o.kind==GOAL_RELATION_MEANING{continue;}o.state="fulfilled".into();for pin in &pins{if !o.evidence_digests.contains(pin){o.evidence_digests.push(pin.clone());}}}
        }else if row["answer"]["status"]=="conditional"{for i in candidates{if e.obligations[i].state!="fulfilled"&&e.obligations[i].kind!=GOAL_RELATION_MEANING{e.obligations[i].state="conditional".into();}}}
    }
    Ok(())
}
fn contribution(s:&mut Interaction,scope:Option<[usize;2]>,proof:bool)->Value{
    // Transfer the already owned source/proof trees into the contribution.
    // json! serializes even an owned expression through a borrowed Value,
    // deep copying it. A single ordinary visual alternative can exceed
    // ten MiB of exact proof. Move those trees rather than recreating them.
    let mut row=json!({"originalScope":scope,"actualLocalProofComplete":proof,"processingPhase":s.phase,"language":s.language,"sourceKnowledgeRevision":s.knowledge.revision,
        "actualSelectedSourceMechanism":s.executive.as_ref().and_then(|e|e.selected_mechanism.clone()),"actualOriginalSource":s.source,"actualOriginalScopeSha256":sha(&s.text)});
    let body=row.as_object_mut().expect("contribution metadata object");
    body.insert("meaning".into(),std::mem::take(&mut s.meaning));
    body.insert("answers".into(),std::mem::take(&mut s.answers));
    body.insert("interpretations".into(),std::mem::take(&mut s.interpretations));
    body.insert("responses".into(),Value::Array(std::mem::take(&mut s.responses)));
    body.insert("responseMeanings".into(),Value::Array(std::mem::take(&mut s.response_meanings)));
    body.insert("responseIndex".into(),json!(std::mem::take(&mut s.response_index)));
    body.insert("plan".into(),std::mem::take(&mut s.plan));
    body.insert("capabilityPlans".into(),std::mem::take(&mut s.capability_plans));
    body.insert("blocker".into(),std::mem::take(&mut s.blocker));row
}
fn question_scopes(e:&Executive)->Vec<[usize;2]>{
    if e.obligations.iter().any(|o|o.required&&(o.kind=="constraint"||o.kind==GOAL_RELATION_MEANING)){return vec![];}
    let mut spans=Vec::new();let mut end=0;
    for segment in &e.source_segments{
        if segment["questionPunctuation"]!=true{return vec![];}
        let Some([a,b])=bounds(&e.original_text,&segment["byteSpan"])else{return vec![];};
        if a<end||e.original_text.get(end..a).is_none_or(|v|!v.trim().is_empty()){return vec![];}
        end=b;spans.push([a,b]);
    }
    if e.original_text.get(end..).is_none_or(|v|!v.trim().is_empty()){return vec![];}
    if spans.len()==1{
        let mut clauses=e.obligations.iter().filter(|o|o.required&&o.kind=="requested-outcome").map(|o|o.original_span).collect::<Vec<_>>();clauses.sort_unstable();clauses.dedup();
        if clauses.len()<2||clauses.windows(2).any(|p|p[0][1]>p[1][0]){return vec![];}spans=clauses;
    }
    if spans.len()<2{return vec![];}
    // A focus slice must retain dependent original content/possible
    // referents. Merge only the actual source spans linked by an acquired
    // scope hypothesis; never split a condition, complement or unresolved
    // controller into a standalone read/action.
    for dependency in &e.meaning_dependencies{
        if dependency["actualDependencyMayChangeWholeObjective"]!=true{continue;}
        let (Some(p),Some(ch))=(bounds(&e.original_text,&dependency["parentScope"]),bounds(&e.original_text,&dependency["childScope"]))else{continue;};
        let union=[p[0].min(ch[0]),p[1].max(ch[1])];
        let intersect=|a:[usize;2],b:[usize;2]|a[0]<b[1]&&b[0]<a[1];
        if !spans.iter().any(|v|intersect(*v,p)||intersect(*v,ch)){continue;}
        let mut combined=union;let mut remaining=Vec::new();
        for span in spans{if intersect(span,combined){combined=[combined[0].min(span[0]),combined[1].max(span[1])];}else{remaining.push(span);}}
        remaining.push(combined);remaining.sort_unstable();
        let mut merged=Vec::<[usize;2]>::new();for span in remaining{if let Some(last)=merged.last_mut().filter(|v|v[1]>span[0]){last[1]=last[1].max(span[1]);}else{merged.push(span);}}spans=merged;
    }
    if spans.len()<2{return vec![];}
    spans.into_iter().filter(|[a,b]|e.obligations.iter().any(|o|o.required&&o.state!="fulfilled"&&*a<=o.original_span[0]&&o.original_span[1]<=*b)).collect()
}
fn load_next(s:&mut Interaction)->Result<bool,String>{
    let e=s.executive.as_mut().ok_or("E_STATE: missing native objective continuation")?;
    if e.deferred_source_scopes.is_empty(){return Ok(false);}
    let [a,b]=e.deferred_source_scopes.remove(0);let text=e.original_text.get(a..b).ok_or("E_INTEGRITY: exact unresolved original scope")?.to_owned();
    e.active_scope=Some([a,b]);e.selected_mechanism=None;e.source_tried.clear();e.source_mechanism_work.clear();e.source_deferrals.clear();e.read_alternative_active=false;e.source_gap_signatures.clear();e.source_alternative_contributions.clear();e.common_parse_result=None;e.common_source_parse_attempted=false;e.common_source_parse_checkpoint=None;e.common_parse_started=false;e.common_parse_finished=false;s.text=text;s.source_text_origin_offset=e.original_offset.checked_add(a as u64).ok_or("E_LIMIT: original source span")?;
    s.language=e.original_language.clone();s.meaning=Value::Null;s.interpretations=Value::Null;s.answers=Value::Null;s.responses.clear();s.response_meanings.clear();s.response_index=0;s.pending=None;s.plan=Value::Null;s.capability_plans=Value::Null;s.blocker=Value::Null;s.phase="parse-native".into();s.image_projection=None;s.document_semantic_cursor=None;s.document_query_proof=None;s.document_preliminary_scope_attempted=false;
    Ok(true)
}
fn restore(s:&mut Interaction,mut root:Value){
    if let Some(e)=s.executive.as_mut(){e.selected_mechanism=root["actualSelectedSourceMechanism"].as_str().map(str::to_owned);}
    s.meaning=std::mem::take(&mut root["meaning"]);s.answers=std::mem::take(&mut root["answers"]);s.interpretations=std::mem::take(&mut root["interpretations"]);s.responses=root["responses"].as_array().cloned().unwrap_or_default();
    s.response_meanings=root["responseMeanings"].as_array().cloned().unwrap_or_default();s.response_index=root["responseIndex"].as_u64().and_then(|v|usize::try_from(v).ok()).unwrap_or_default();s.plan=std::mem::take(&mut root["plan"]);s.capability_plans=std::mem::take(&mut root["capabilityPlans"]);s.blocker=std::mem::take(&mut root["blocker"]);s.phase=root["processingPhase"].as_str().unwrap_or("done").to_owned();
}
/// A specialist completing a local source computation is not a terminal
/// decision for the entire original objective. Use the actual root source
/// sentence scopes to continue unresolved independent read questions in the
/// same Interaction. General mixed/effectful goals remain on the existing
/// native planner/owner-review path; never dispatch an effect from this
/// read-only continuation.
/// Reuse already proved original roles when the executive resumes only
/// the remaining independent questions. The prior producer's whole answer
/// must not disappear, and its unsupported neighboring prose must not be
/// treated as a proved answer to the new child scope.
fn prior_scope_surfaces(s:&Interaction,root:&Value,children:&[Value])->(Vec<Value>,Vec<[usize;2]>){
    let a=&root["answers"];
    let mut surfaces=Vec::new();let mut undelivered=Vec::new();
    let old_responses=root["responses"].as_array().map(Vec::as_slice).unwrap_or(&[]);
    for scope in sealed_common_scopes(a,&s.text,&s.source,s.source_text_origin_offset,&s.knowledge.revision,old_responses){
        let [start,end]=scope.span;if children.iter().any(|r|bounds(&s.text,&r["originalScope"]).is_some_and(|[x,y]|start<y&&x<end)){continue;}
        if !s.executive.as_ref().is_some_and(|e|e.obligations.iter().any(|o|o.state=="fulfilled"&&o.original_span==scope.span&&o.evidence_digests.contains(&scope.pin))){continue;}
        surfaces.push(json!({"originalText":&s.text[start..end],"sourceSpan":scope.span,"meaning":{"act":"source-qualified-scope","actualOriginalSourceRelativeEvidence":true},"answer":scope.surface,"answerReceipt":{"actualCommonVerifiedOriginalObligationScope":scope.row,"actualNativeScopeEvidenceDigest":scope.pin,"actualOriginalScopeAlreadyEvaluated":true},"answered":true,"state":"done","answerLanguage":root["language"],"actualOriginalScopeDeferred":false,"externalEffectsAuthorized":false}));
    }
    let Some(l)=ledger(a).filter(|l|l["actualOriginalObjectiveSource"]==s.source&&l["actualOriginalObjectiveSha256"]==sha(&s.text))else{return (surfaces,undelivered);};
    let prior_rows=&a["actualNativeUnifiedSceneOrdinaryReasoning"]["actualIndependentSourceObligationAnswers"];
    for row in l["actualOriginalSourceObligationOutcomes"].as_array().into_iter().flatten(){
        if row["state"]!="fulfilled"||row["originalEvidenceDigests"].as_array().is_none_or(|v|v.is_empty()){continue;}
        let Some([start,end])=bounds(&s.text,&row["originalSpan"])else{continue;};let raw=&s.text[start..end];
        if row["originalClauseSha256"]!=sha(raw)||children.iter().any(|r|bounds(&s.text,&r["originalScope"]).is_some_and(|[x,y]|start<y&&x<end)){continue;}
        let mut proofs=Vec::new();let mut texts=BTreeSet::new();
        for index in row["proofRowIndices"].as_array().into_iter().flatten().filter_map(Value::as_u64).filter_map(|n|usize::try_from(n).ok()){
            let Some(proof)=prior_rows.as_array().and_then(|v|v.get(index))else{continue;};
            if bounds(&s.text,&proof["actualOriginalObjectiveSpan"])!=Some([start,end])||proof["actualOriginalObjectiveClause"]!=raw||proof["actualOriginalObjectiveClauseSha256"]!=sha(raw){continue;}
            if let Some(text)=proof["answerText"].as_str().filter(|v|!v.trim().is_empty()){texts.insert(text.to_owned());proofs.push(proof.clone());}
        }
        // A source-native compound producer has its own exact clause text
        // and qualification; preserve that surface rather than generating
        // a new claim from a source-status string.
        for clause in a["clauses"].as_array().into_iter().flatten(){
            if clause["clause"]["startByte"].as_u64()!=Some(start as u64)||clause["clause"]["endByte"].as_u64()!=Some(end as u64)||clause["clause"]["text"]!=raw||clause["answered"]!=true||clause["actualSourceQuestionEvaluatedIndependently"]!=true||clause["clause"]["verifiedSingleMeaning"]!=true{continue;}
            if let Some(text)=clause["answer"].as_str().or_else(||clause["answerText"].as_str()).filter(|v|!v.trim().is_empty()){texts.insert(text.to_owned());proofs.push(clause.clone());}
        }
        if texts.is_empty(){undelivered.push([start,end]);continue;}
        surfaces.push(json!({"originalText":raw,"sourceSpan":[start,end],"meaning":{"act":"source-qualified-scope","originalNativeMeaningDigest":row["nativeMeaningDigest"],"actualOriginalSourceRelativeEvidence":true},"answer":texts.into_iter().collect::<Vec<_>>().join("\n"),"answerReceipt":{"actualOriginalSourceObligationOutcome":row,"actualNativeProducerProofRows":proofs,"actualOriginalScopeAlreadyEvaluated":true},"answered":true,"state":"done","answerLanguage":root["language"],"actualOriginalScopeDeferred":false,"externalEffectsAuthorized":false}));
    }
    (surfaces,undelivered)
}
pub(super) fn advance(s:&mut Interaction,grant:&Value,c:&AtomicBool)->Result<(),String>{
    if !matches!(s.phase.as_str(),"done"|"blocked"|"awaiting-action")||s.answers["nativePublicationWork"].is_object()||compound::active(s)||s.discourse["nativeMixedDialogueExecution"].is_object()||s.executive.is_none(){return Ok(());}
    if c.load(Ordering::Acquire){return Ok(());}
    // The reviewed evidence acquisition path can itself deliver a native
    // document/scene candidate before parse. It still enters the same
    // objective analysis, not a bypass around its obligations.
    refresh(s)?;if s.executive.as_ref().is_some_and(|e|e.structural_contract_digest.is_none()&&e.active_scope.is_none())&&!s.evidence.is_empty(){prepare(s,grant,c)?;}
    prepare_terminal_native_proof(s,grant,c)?;
    let candidate_proof=local_proof_complete(s);
    record_local_source_outcome(s,candidate_proof)?;
    if consider_source_alternative(s,grant,candidate_proof)?{return Ok(());}
    let changed_by_combination=s.executive.as_ref().is_some_and(|e|!e.source_alternative_contributions.is_empty());
    settle_source_alternatives(s,candidate_proof,grant,c)?;
    let local_complete=if changed_by_combination{local_proof_complete(s)}else{candidate_proof};let original_scopes=current_common_scopes(s);if let Some(e)=s.executive.as_mut(){apply_common_scopes(e,&original_scopes)?;}
    let scoped_text=s.responses.iter().filter_map(|r|r["text"].as_str()).collect::<Vec<_>>().join("\n");
    let scoped_surface_complete=verified_semantic_plan_delivery(s,&scoped_text);
    let active=s.executive.as_ref().and_then(|e|e.active_scope);
    if let Some([start,end])=active{
        // Re-use the exact native proof and discourse from this original
        // child before loading the next scope. The child cannot acquire
        // effect authority or mark later obligations delivered.
        let ledger_complete={let e=s.executive.as_mut().unwrap();apply_ledger(e,&s.answers,start)?};
        {let e=s.executive.as_mut().unwrap();
            let indices=e.obligations.iter().enumerate().filter(|(_,o)|o.required&&start<=o.original_span[0]&&o.original_span[1]<=end).map(|(i,_)|i).collect::<Vec<_>>();
            if local_complete&&scoped_surface_complete&&indices.len()==1{let pin=digest("control.actual-native-scoped-objective-result",&json!([s.source,s.text,s.meaning,s.answers]))?;let o=&mut e.obligations[indices[0]];if o.state!="conflicting"&&o.kind!="constraint"&&o.kind!=GOAL_RELATION_MEANING{o.state="fulfilled".into();if !o.evidence_digests.contains(&pin){o.evidence_digests.push(pin);}}}
        }
        // Read-only sources can retain qualified discourse on this exact
        // span; unqualified terminal alternatives do not assert facts.
        if s.phase=="done"{super::meaning_context::observe(s,grant,c);dialogue::retain_mixed_operation_history(s);}
        let row=contribution(s,active,(local_complete||ledger_complete)&&scoped_surface_complete);
        let e=s.executive.as_mut().unwrap();e.contributions.push(row);e.active_scope=None;
        if load_next(s)?{return Ok(());}
        let (root_text,root_offset,root_language,root,rows,unresolved,all)={
            let e=s.executive.as_mut().unwrap();let unresolved=e.obligations.iter().filter(|o|o.required&&o.state!="fulfilled").cloned().collect::<Vec<_>>();
            (e.original_text.clone(),e.original_offset,e.original_language.clone(),e.original_contribution.take().unwrap_or(Value::Null),std::mem::take(&mut e.contributions),unresolved.clone(),unresolved.is_empty())
        };
        s.text=root_text;s.source_text_origin_offset=root_offset;s.language=root_language;s.phase="done".into();s.pending=None;s.plan=Value::Null;s.capability_plans=Value::Null;s.blocker=Value::Null;
        let mut scopes=rows.iter().filter_map(|row|{let [a,b]=bounds(&s.text,&row["originalScope"])?;let original=s.text.get(a..b)?;let local=row["responses"].as_array().into_iter().flatten().filter_map(|r|r["text"].as_str()).collect::<Vec<_>>().join("\n");Some(json!({"originalText":original,"sourceSpan":[a,b],"meaning":row["meaning"],"answer":local,"answerReceipt":row["answers"],"answered":row["actualLocalProofComplete"],"state":row["processingPhase"],"answerLanguage":row["language"],"actualOriginalScopeDeferred":false,"externalEffectsAuthorized":false}))}).collect::<Vec<_>>();
        let(prior_scopes,mut undelivered)=prior_scope_surfaces(s,&root,&rows);scopes.extend(prior_scopes);
        if let Some(e)=s.executive.as_ref(){for o in e.obligations.iter().filter(|o|o.required&&o.state=="fulfilled"){
            if !scopes.iter().any(|r|r["answered"]==true&&bounds(&s.text,&r["sourceSpan"]).is_some_and(|[a,b]|a<=o.original_span[0]&&o.original_span[1]<=b))&&!undelivered.contains(&o.original_span){undelivered.push(o.original_span);}
        }}
        scopes.sort_by_key(|r|r["sourceSpan"][0].as_u64().unwrap_or(u64::MAX));
        let (mut text,mut communication)=dialogue::compose_evaluated_scopes(s,&scopes,grant,c)?;
        if text.trim().is_empty(){
            // The common language planner may defer under a physical grant.
            // Every already evaluated exact native response remains available
            // without repeating perceptual or semantic acquisition.
            text=scopes.iter().filter_map(|r|r["answer"].as_str()).filter(|v|!v.trim().is_empty()).collect::<Vec<_>>().join("\n");
            if communication.is_object(){communication["actualExactNativeScopeSurfaceFallback"]=json!(true);}
        }
        if !undelivered.is_empty()||text.trim().is_empty(){
            let prior=root["responses"].as_array().into_iter().flatten().filter_map(|r|r["text"].as_str()).collect::<Vec<_>>().join("\n");
            if !prior.trim().is_empty()&&!text.contains(&prior){
                if !text.trim().is_empty(){text.push_str("\n");}
                text.push_str(match s.language.as_str(){"fr"=>"Lecture antérieure des sources (avant la résolution des autres questions) :\n","de"=>"Frühere Quellenauswertung (vor Bearbeitung der weiteren Fragen):\n","ja"=>"残りの質問を処理する前の情報源の解釈：\n",_=>"Earlier source interpretation (before the remaining questions were processed):\n"});text.push_str(&prior);
            }
        }
        s.meaning=json!({"act":"source-objective-composition","utteranceSource":s.source,"actualEarlierWholeObjectiveMeaning":root["meaning"],"actualOriginalScopeMeanings":rows.iter().map(|r|&r["meaning"]).collect::<Vec<_>>()});
        s.interpretations=Value::Array(rows.iter().flat_map(|r|r["interpretations"].as_array().into_iter().flatten().cloned()).collect());
        s.answers=json!({"status":"unified-objective-scope-result","allAnswered":all&&undelivered.is_empty()&&!text.trim().is_empty(),"actualUnresolvedOriginalScopes":unresolved,"actualOriginalScopeProofSurfaceNotIsolated":undelivered,
            "originalWholeObjectiveContribution":root,"actualOriginalScopedContributions":rows,"actualSharedCompoundCommunication":communication,"externalEffectsAuthorized":false});
        s.responses=if text.trim().is_empty(){vec![]}else{vec![json!({"text":text,"basis":"native-original-objective-scope-composition"})]};s.response_meanings.clear();s.response_index=0;
        return Ok(());
    }
    if s.executive.as_ref().is_some_and(|e|e.ordinary_reconsideration_attempted&&e.original_contribution.is_some()){
        let prior=s.executive.as_mut().unwrap().original_contribution.take().unwrap();
        let ledger_improvement={let e=s.executive.as_mut().unwrap();let before=e.obligations.iter().filter(|o|o.required&&o.state=="fulfilled").count();apply_ledger(e,&s.answers,0)?;apply_compound(e,&s.answers)?;let after=e.obligations.iter().filter(|o|o.required&&o.state=="fulfilled").count();after>before};
        let prior_artifact=exact_isolated_project_artifact(&prior["answers"],&s.source,&s.text);
        let alternate_artifact=exact_isolated_project_artifact(&s.answers,&s.source,&s.text);
        let prior_supported=prior["actualLocalProofComplete"]==true||substantive_evidence(&prior["answers"])||prior_artifact;
        let alternate_supported=local_complete||ledger_improvement||substantive_evidence(&s.answers);
        // Keep the better source-bound result when a re-read yields only
        // unsupported prose. Opposing candidate evidence remains available
        // but is not concatenated into a seemingly settled answer.
        if (prior_supported&&!alternate_supported||prior_artifact&&!alternate_artifact)&&s.phase!="awaiting-action"{
            let alternative=contribution(s,None,false);restore(s,prior);
            if s.answers.is_object(){s.answers["actualUnsuccessfulObjectiveReconsideration"]=alternative;}
        }else if s.answers.is_object(){s.answers["actualPriorObjectiveContribution"]=prior;}
        return Ok(());
    }
    if s.phase=="awaiting-action"{return Ok(());}
    let can_reconsider=s.executive.as_ref().is_some_and(|e|admits_reconsideration(s,e));
    let resource_admitted=super::interaction_admission_extent(s)?.saturating_mul(8)<=grant["memoryBytes"].as_u64().unwrap_or(64<<20).saturating_mul(7)/8;
    let mut reconsider=false;
    {
        let e=s.executive.as_mut().unwrap();apply_ledger(e,&s.answers,0)?;apply_compound(e,&s.answers)?;
        // Full proof for a single scope is finalized by the common outcome.
        let required=e.obligations.iter().filter(|o|o.required).count();
        let sole_local=e.obligations.iter().find(|o|o.required).is_some_and(|o|o.kind!="uninterpreted-question-scope"||
            e.original_text.get(o.original_span[0]..o.original_span[1]).is_some_and(|v|v.trim()==e.original_text.trim()));
        if required<=1&&local_complete&&sole_local||e.obligations.iter().filter(|o|o.required).all(|o|o.state=="fulfilled"){return Ok(());}
        if e.original_contribution.is_some(){return Ok(());}
        let scopes=if e.independent_scope_attempted{vec![]}else{question_scopes(e)};
        if scopes.is_empty(){
            if can_reconsider&&resource_admitted&&!e.ordinary_reconsideration_attempted{e.ordinary_reconsideration_attempted=true;reconsider=true;}else{return Ok(());}
        }else{e.independent_scope_attempted=true;e.deferred_source_scopes=scopes;}
    }
    let diagnosis=gap_report(s,s.executive.as_ref().unwrap());
    let mut prior=contribution(s,None,local_complete);prior["actualGapBeforeAlternative"]=diagnosis; s.executive.as_mut().unwrap().original_contribution=Some(prior);
    if reconsider{
        // begin() requires an uncommitted meaning. The earlier contribution
        // owns the moved original state and is the comparison baseline.
        // Keep the new interpretation empty and unable to erase its proof
        // or inherit authority, including original construction gaps.
        s.meaning=Value::Null;s.interpretations=Value::Null;s.answers=Value::Null;
        s.responses.clear();s.response_meanings.clear();s.response_index=0;
        s.plan=Value::Null;s.capability_plans=Value::Null;s.pending=None;
        if objective_understanding::begin(s,false){
            // A source result already exists. Admit the actual next
            // computation before exposing a suspended interaction which
            // would otherwise hide that source response entirely.
            if let Some(required)=objective_understanding::reconsideration_memory_need(s,grant)?{
                let prior=s.executive.as_mut().unwrap().original_contribution.take().unwrap();restore(s,prior);s.objective_analysis=Value::Null;
                if s.answers.is_object(){s.answers["actualDeferredOriginalObjectiveReconsideration"]=json!({"actualOwnerObjectiveSha256":sha(&s.text),"minimumMemoryBytes":required,"actualAvailableMemoryBytes":grant["memoryBytes"],"actualEarlierSourceResultRetained":true,"actualFurtherReconsiderationNotCompleted":true});}
                return Ok(());
            }
            s.objective_analysis["actualPriorPartialObjectiveEvidenceRetained"]=json!(true);s.objective_analysis["actualGapBeforeAlternative"]=s.executive.as_ref().unwrap().original_contribution.as_ref().unwrap()["actualGapBeforeAlternative"].clone();selected(s,"common-native-objective-reconsideration");return Ok(());}
        let prior=s.executive.as_mut().unwrap().original_contribution.take().unwrap();restore(s,prior);return Ok(());
    }
    load_next(s)?;Ok(())
}

/// A complete original directive with an independently required outcome must
/// compete for whole-objective construction before sentence-local dialogue
/// can partition the text. This is a shared objective property, never a
/// software vocabulary match or evidence that the directive is understood.
/// If no whole construction mechanism admits it, ordinary sequence handling
/// remains available for independent directives and conversational context.
pub(super) fn pending_original_directed_outcome(s:&Interaction)->bool{
 s.executive.as_ref().is_some_and(|e|e.active_scope.is_none()&&e.original_source==s.source&&e.original_text==s.text&&e.obligations.iter().any(|o|o.kind=="requested-outcome"&&o.state!="fulfilled"&&o.meaning["directiveMorphology"]==true&&o.meaning["independentOutcomeEvidenceRequired"]==true))
}
pub(super) fn should_common_parse(s:&Interaction)->bool{
    let Some(e)=&s.executive else{return false;};
    if e.active_scope.is_some()||e.common_parse_result.is_some()||e.common_parse_finished{return false;}
    if e.common_parse_started{return s.pending.is_some();}
    // A real reviewed source or an explicit prior dialogue selection needs
    // its source-bound interpretation, not a closed grammar's short replay.
    // Other ordinary text starts with native compositional language.
    if !s.evidence.is_empty()||s.phase!="parse-native"||s.pending.is_some(){return false;}
    !s.discourse.as_object().into_iter().flatten().any(|(key,value)|key.to_ascii_lowercase().contains("pending")&&!value.is_null()&&value!=false&&value.as_object().is_none_or(|v|!v.is_empty()))
}
pub(super) fn common_parse_started(s:&mut Interaction){if let Some(e)=s.executive.as_mut(){e.common_parse_started=true;}}
pub(super) fn retain_common_parse(s:&mut Interaction,result:Value){if let Some(e)=s.executive.as_mut(){e.common_parse_started=false;e.common_parse_finished=true;e.common_parse_result=Some(result);e.attempts.push(json!({"mechanism":"ordinary-native-compositional-language","actualCompleteParse":true,"wholeObjectiveNotEstablishedByParsing":true}));}}
/// The current replayed native hypothesis is shared with the source agenda.
/// Source mechanisms may use its semantic topology for choosing strategies
/// without treating the candidate as proof, authority or a final answer.
/// A reviewed source does not bypass shared native comprehension. Give the
/// same native parser a bounded first opportunity; retain its exact cursor
/// if the original language remains unresolved. Source proofs can proceed
/// without waiting for an unrelated closed grammar search to exhaust itself.
/// The deferred native parser resumes only if the original scope needs it.
pub(super) fn prepare_common_source_parse(s:&mut Interaction,grant:&Value,c:&AtomicBool)->Result<(),String>{
    let Some(e)=s.executive.as_ref()else{return Ok(());};
    if e.common_source_parse_attempted||e.common_parse_finished||e.common_parse_started||e.common_parse_result.is_some()||s.pending.is_some()||s.phase!="parse-native"||s.evidence.is_empty()&&!read_only_scope(s){return Ok(());}
    let work=grant["work"].as_u64().unwrap_or(0)/4;if work==0{return Ok(());}
    let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);let resident=super::interaction_admission_extent(s)?.saturating_mul(8);
    let available=memory.saturating_sub(resident);if available==0{return Ok(());}
    let mut parse_grant=grant.clone();parse_grant["work"]=json!(work);parse_grant["memoryBytes"]=json!(available);
    let structured=super::source_requested_operation::structured_literal_receipt(&s.text);let mut request=json!({"model":s.model,"text":super::source_requested_operation::linguistic_source_text(&s.text),"grant":parse_grant,"compoundComprehension":true});
    if s.language!="auto"{request["language"]=json!(s.language);}if matches!(s.language.as_str(),"auto"|"en"){request["editorialReplay"]=json!(true);}
    let mut result=match super::language::parse(&request,c){Ok(v)=>v,Err(e)if e.starts_with("E_RESOURCE")=>{s.executive.as_mut().unwrap().common_source_parse_attempted=true;return Ok(());},Err(e)=>return Err(e)};
    if let Some(receipt)=structured{result["actualOriginalStructuredLiteralSource"]=receipt;result["actualFullLinguisticScopeNotClaimedByPrefix"]=json!(true);}
    let terminal=result["state"]!="suspended";let used=result["progress"]["grantWork"].as_u64().unwrap_or(0);
    super::experience(s,"language.parse-original-source-shared",used,terminal.then_some(matches!(result["state"].as_str(),Some("understood"|"compound-understood"))),Value::Null);
    s.executive.as_mut().unwrap().common_source_parse_attempted=true;
    if terminal{
        let extent=super::serialized_extent(&result)?.saturating_mul(8);let retained=resident.saturating_add(extent)<=memory;
        if retained{retain_common_parse(s,result);}else{s.executive.as_mut().unwrap().attempts.push(json!({"mechanism":"ordinary-native-source-language-proposal","actualOptionalCompletedParseRetained":false,"actualPhysicalRetentionBytes":extent,"actualSourceMechanismsMayProceedWithoutMeaningClaim":true}));}
    }else{
        let checkpoint=result.get("checkpoint").filter(|v|v.is_object()).map(|cp|json!({"originalSource":s.source,"originalTextSha256":sha(&s.text),"language":s.language,"modelRevision":s.model["revision"],"body":cp}));
        let retained=checkpoint.as_ref().is_some_and(|cp|super::serialized_extent(cp).is_ok_and(|bytes|resident.saturating_add(bytes.saturating_mul(8))<=memory.saturating_sub(memory/4)));
        let e=s.executive.as_mut().unwrap();e.common_source_parse_checkpoint=if retained{checkpoint}else{None};e.attempts.push(json!({"mechanism":"ordinary-native-source-language-proposal","originalScope":e.active_scope,"actualNativeParsePhysicallyDeferred":true,"actualDeferredParseRetainedWithinMemory":retained,"actualSourceMechanismsMayProceedWithoutMeaningClaim":true}));
    }
    Ok(())
}
fn exact_common_source_checkpoint(s:&Interaction,cp:&Value)->bool{cp["originalSource"]==s.source&&cp["originalTextSha256"]==sha(&s.text)&&cp["language"]==s.language&&cp["modelRevision"]==s.model["revision"]&&cp["body"].is_object()}
pub(super) fn common_source_parse_attempted(s:&Interaction)->bool{s.executive.as_ref().is_some_and(|e|e.common_source_parse_attempted)}
pub(super) fn has_common_source_parse_checkpoint(s:&Interaction)->bool{s.executive.as_ref().and_then(|e|e.common_source_parse_checkpoint.as_ref()).is_some_and(|cp|exact_common_source_checkpoint(s,cp))}
pub(super) fn take_common_source_parse_checkpoint(s:&mut Interaction)->Option<Value>{let cp=s.executive.as_mut()?.common_source_parse_checkpoint.take()?;exact_common_source_checkpoint(s,&cp).then(||cp["body"].clone())}
pub(super) fn common_source_parse_meaning(s:&Interaction)->Option<&Value>{
    let e=s.executive.as_ref()?;let result=e.common_parse_result.as_ref()?;
    if result["state"]!="understood"||result["actualFullLinguisticScopeNotClaimedByPrefix"]==true{return None;}
    let [row]=result["interpretations"].as_array()?.as_slice()else{return None;};
    if row["surfaceReplayed"]!=true||!compound::is_read_only(&row["meaning"]){return None;}Some(&row["meaning"])
}
pub(super) fn take_common_parse(s:&mut Interaction)->Option<Value>{s.executive.as_mut()?.common_parse_result.take()}
pub(super) fn finish_common_parse(s:&mut Interaction){if let Some(e)=s.executive.as_mut(){e.common_parse_started=false;e.common_parse_finished=true;}}

pub(super) fn invalidate_proofs(s:&mut Interaction){if let Some(e)=s.executive.as_mut(){for o in &mut e.obligations{o.state="unresolved".into();o.evidence_digests.clear();o.surface_state="pending".into();}e.terminal_observed=false;e.terminal_content_observers_ran=false;e.common_parse_result=None;e.common_source_parse_attempted=false;e.common_source_parse_checkpoint=None;e.common_parse_finished=false;e.common_parse_started=false;e.attempts.clear();e.source_tried.clear();e.source_mechanism_work.clear();e.source_deferrals.clear();e.read_alternative_active=false;e.source_gap_signatures.clear();e.source_alternative_contributions.clear();e.selected_mechanism=None;let had_subwork=e.active_scope.is_some()||e.original_contribution.is_some();e.original_contribution=None;e.contributions.clear();e.independent_scope_attempted=false;e.ordinary_reconsideration_attempted=false;e.deferred_source_scopes.clear();if e.active_scope.take().is_some(){s.text=e.original_text.clone();s.source_text_origin_offset=e.original_offset;s.language=e.original_language.clone();}if had_subwork{s.meaning=Value::Null;s.interpretations=Value::Null;s.pending=None;s.phase="parse-native".into();}}}

pub(super) fn source_work<'a>(s:&'a Interaction,identity:&str)->Option<&'a Value>{s.executive.as_ref()?.source_mechanism_work.get(identity)}
pub(super) fn retain_source_work(s:&mut Interaction,identity:&str,work:Option<Value>){if let Some(e)=s.executive.as_mut(){if let Some(work)=work{e.source_mechanism_work.insert(identity.into(),work);}else{e.source_mechanism_work.remove(identity);}}}
pub(super) fn source_tried(s:&Interaction,identity:&str)->bool{s.executive.as_ref().is_some_and(|e|e.source_tried.contains(identity))}
/// A resource refusal is neither failed competence nor a completed source
/// search. Retain the exact blocked computation separately from scored attempts.
pub(super) fn source_deferral<'a>(s:&'a Interaction,identity:&str)->Option<&'a Value>{s.executive.as_ref()?.source_deferrals.get(identity)}
pub(super) fn retain_source_deferral(s:&mut Interaction,identity:&str,record:Option<Value>){
 if let Some(e)=s.executive.as_mut(){if let Some(row)=record{e.source_deferrals.insert(identity.into(),row);}else{e.source_deferrals.remove(identity);}}
}
/// Keep actual source-mechanism execution cost attributed across grants,
/// and qualify each local original objective separately. The last selected
/// contributor must never inherit the successes of all earlier scopes.
pub(super) fn active_source_execution(s:&Interaction)->Option<(String,Value)>{
    let e=s.executive.as_ref()?;let selected=e.selected_mechanism.as_ref()?;
    if matches!(s.phase.as_str(),"parse"|"parse-native"|"done"|"blocked"|"awaiting-action"|"deleted"){return None;}
    let row=e.attempts.iter().rev().find(|r|r["mechanism"]==selected.as_str()&&r["scope"]==json!(e.active_scope)&&r["actualSourceCandidateProduced"]==true&&r["actualLocalOutcomeRecorded"]!=true)?;
    Some((selected.clone(),row["actualSourceAgendaFeatures"].clone()))
}
/// A conditional research response is useful only when its proof replay,
/// original source bytes and exact delivered answer projection survive a
/// separate recheck. This is not a claim of world truth or qualification.
fn independently_projected_research_answer(s:&Interaction)->Result<bool,String>{
    let body=&s.answers["synthesis"]["body"];let network=&body["sourceConditionalArgumentNetwork"];let presentation=&body["actualNativeResearchPresentation"];
    if body["originalObjectiveSource"]!=s.source||body["originalObjective"]!=s.text||s.answers["synthesis"]["digest"]!=sha(&body.to_string())||network["independentNativeCertificateReplay"]["verified"]!=true||presentation["actualExactOriginalQuestionProjectionDelivered"]!=true{return Ok(false);}
    let Some(n)=presentation["actualPresentationBytes"].as_u64().and_then(|v|usize::try_from(v).ok())else{return Ok(false);};
    if !s.responses.iter().any(|r|r["text"].as_str().and_then(|v|v.get(..n)).is_some_and(|v|presentation["actualOriginalResearchPresentationSha256"]==sha(v))){return Ok(false);}
    let Some(l)=ledger(&s.answers).filter(|l|l["actualOriginalObjectiveSource"]==s.source&&l["actualOriginalObjectiveSha256"]==sha(&s.text)&&l["externalEffectsAuthorized"]==false)else{return Ok(false);};
    let mut pins=BTreeSet::new();for row in l["actualOriginalSourceObligationOutcomes"].as_array().into_iter().flatten(){
       if row["state"]!="conditional"||!bounds(&s.text,&row["originalSpan"]).is_some_and(|[a,b]|row["originalClauseSha256"]==sha(&s.text[a..b])){continue;}
       pins.extend(row["originalEvidenceDigests"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned));
    }if pins.is_empty(){return Ok(false);}
    let refs=s.evidence.explanatory_document_refs()?;let mut found=BTreeSet::new();
    for witness in network["actualOriginalPassageWitnessInventory"].as_object().into_iter().flatten().map(|(_,v)|v){
       let pin=digest("control.original-research-proof-source-witness",witness)?;if !pins.contains(&pin){continue;}
       let source=&witness["source"];let Some(a)=witness["sourceSpan"][0].as_u64().and_then(|v|usize::try_from(v).ok())else{continue;};let Some(b)=witness["sourceSpan"][1].as_u64().and_then(|v|usize::try_from(v).ok())else{continue;};
       if refs.iter().any(|(root,hash,scope,text)|source["sourceId"]==*root&&source["sourceSha256"]==*hash&&source["sourceScopeDigest"]==scope.as_str()&&text.get(a..b).is_some_and(|v|witness["originalSpan"]==v&&witness["originalSpanSha256"]==sha(v))){found.insert(pin);}
    }Ok(found==pins)
}
fn record_local_source_outcome(s:&mut Interaction,proof:bool)->Result<(),String>{
    if !matches!(s.phase.as_str(),"done"|"blocked")||super::source_agenda::physical_blocker(&s.blocker){return Ok(());}
    let Some(e)=s.executive.as_ref()else{return Ok(());};let Some(id)=e.selected_mechanism.clone()else{return Ok(());};
    let Some(index)=e.attempts.iter().rposition(|r|r["mechanism"]==id&&r["scope"]==json!(e.active_scope)&&r["actualSourceCandidateProduced"]==true&&r["actualLocalOutcomeRecorded"]!=true)else{return Ok(());};
    let text=s.responses.iter().filter_map(|r|r["text"].as_str()).collect::<Vec<_>>().join("\n");
    let common_scopes=current_common_scopes(s);
    let factorized_scopes=if s.answers["actualFactorizedJointAnswer"].is_object(){factorized_qualified_components(s).unwrap_or_default()}else{vec![]};
    // Partial output has expected value when an independent exact proof
    // binds at least one original scope and its current delivered text.
    // Generic candidate records do not become positive observations.
    let attributed=!proof&&(!common_scopes.is_empty()||(!factorized_scopes.is_empty()&&!text.trim().is_empty()&&verified_semantic_plan_delivery(s,&text))||
        independently_projected_research_answer(s)?||dialogue::verified_current_source_report_evidence(s,&text)||common_pragmatic_useful(s)&&verified_semantic_plan_delivery(s,&text)||validated_own_process_useful(s,&text)&&verified_semantic_plan_delivery(s,&text));
    let delivered=proof&&!text.trim().is_empty()&&verified_semantic_plan_delivery(s,&text);
    let profiles=unresolved_meaning_profiles(s);
    // Exact current native scope proof may improve our knowledge of this
    // mechanism's capabilities, independently of other scopes' outcomes.
    // The existing shared proof validators, not the producer's status,
    // decide what was observed.
    let pragmatic=common_pragmatic_certificate_valid(s).then(||s.answers["actualCommonOriginalProofContributions"]["native-pragmatic-demand"].clone());
    {let e=s.executive.as_mut().unwrap();apply_factorized_scopes(e,&s.meaning,&factorized_scopes)?;apply_common_scopes(e,&common_scopes)?;if let Some(certificate)=&pragmatic{apply_pragmatic_scopes(e,certificate)?;}}
    let mut scope_observations=Vec::new();
    if let Some(e)=s.executive.as_ref(){
        let [a,b]=e.active_scope.unwrap_or([0,e.original_text.len()]);
        let single=e.obligations.iter().filter(|o|o.required&&a<=o.original_span[0]&&o.original_span[1]<=b).count()==1&&profiles.len()==1;
        for mut profile in profiles{
            let Some(o)=e.obligations.iter().find(|o|o.id==profile["obligationId"])else{continue;};
            let local_exact=single&&o.kind!="constraint"&&o.state!="conflicting"&&(o.kind!="uninterpreted-question-scope"||o.original_span==[a,b]);
            let state=if o.state=="fulfilled"&&!o.evidence_digests.is_empty()||local_exact&&delivered&&proof{"original-scope-proof-established"}
                else if local_exact&&!proof&&!attributed{"attempt-did-not-establish-original-scope"}else{continue;};
            profile["actualObservedMechanismScopeOutcome"]=json!(state);profile["actualIndependentBroadCompetenceEstablished"]=json!(false);scope_observations.push(profile);
        }
    }
    let row=&mut s.executive.as_mut().unwrap().attempts[index];let features=row["actualSourceAgendaFeatures"].clone();row["actualLocalOutcomeRecorded"]=json!(true);row["actualLocalObligationComplete"]=json!(proof);row["actualLocalAttributedEvidenceDelivered"]=json!(attributed);row["actualCurrentLocalProofSurfaceComplete"]=json!(delivered);row["actualObservedOriginalMeaningScopeOutcomes"]=json!(scope_observations);
    super::source_agenda::record_goal_outcome(s,&id,&features,proof,attributed,delivered);
    super::source_agenda::record_scope_knowledge(s,&id,&scope_observations);Ok(())
}
/// Abstract the *required original meaning* a mechanism will have to
/// establish. Local syntax, operator scope and actual dependent content
/// are productive structural roles rather than a fixed task inventory.
/// The native deeper source acquisition already recovered independent
/// interlingual lexical concept domains. Reuse shared source-role candidates
/// from those actual alternate parses; never make a guessed lexical sense
/// or a matching word an observed entity or a proved intention.
fn observed_original_concept_domains(contract:&Value,e:&Executive)->BTreeMap<[usize;2],Vec<Value>>{
 if contract["originalObjective"]!=e.original_text||contract["originalSha256"]!=e.original_text_sha256{return BTreeMap::new();}
 let mut domains=BTreeMap::<[usize;2],Vec<BTreeSet<(String,String,String)>>>::new();
 for frame in contract["actualOriginalScopedConceptualRoleProfiles"].as_array().into_iter().flatten(){
   if frame["externalEffectsAuthorized"]!=false||frame["actualRoleOrEntityIdentityNotEstablished"]!=true{continue;}
   let Some(pred)=bounds(&e.original_text,&frame["actualOriginalPredicateSpan"])else{continue;};
   let mut row=BTreeSet::new();
   for role in std::iter::once(&frame["actualOriginalPredicateConceptDomain"]).chain(frame["actualOriginalArgumentConceptDomains"].as_array().into_iter().flatten()){
      let Some(span)=bounds(&e.original_text,&role["originalSpan"])else{continue;};
      if e.original_text.get(span[0]..span[1])!=role["originalSurface"].as_str()||role["actualOriginalSenseInventoryComplete"]!=true||role["actualOriginalConceptNotSelected"]!=true{continue;}
      let Some(kind)=role["sourceRole"].as_str().filter(|v|!v.is_empty())else{continue;};
      for (form,field) in [("head-concept-candidate","actualOriginalSourceConceptCandidates"),("whole-phrase-concept-candidate","actualOriginalWholePhraseConceptCandidates")]{
        for concept in role[field].as_array().into_iter().flatten().filter_map(Value::as_str).filter(|v|!v.is_empty()){
           row.insert((kind.to_owned(),form.to_owned(),concept.to_owned()));
        }
      }
   }
   domains.entry(pred).or_default().push(row);
 }
 domains.into_iter().filter_map(|(pred,rows)|{
   let mut iter=rows.into_iter();let Some(mut common)=iter.next()else{return None;};
   for r in iter{common.retain(|entry|r.contains(entry));}
   if common.is_empty(){return None;}Some((pred,common.into_iter().map(|(role,form,concept)|json!([role,form,concept])).collect()))
 }).collect()
}
pub(super) fn unresolved_meaning_profiles(s:&Interaction)->Vec<Value>{
 let Some(e)=s.executive.as_ref()else{return vec![];};let [start,end]=e.active_scope.unwrap_or([0,e.original_text.len()]);
 let roots=s.evidence.roots().collect::<BTreeSet<_>>();
 let material_pins=s.evidence.material_content_pins();
 let mut concepts=observed_original_concept_domains(&s.objective_analysis["sourceObligationContract"],e);
 if concepts.is_empty(){if let Some(contract)=super::source_requested_operation::cached_current_contract(s){concepts=observed_original_concept_domains(contract,e);}}
 e.obligations.iter().filter(|o|o.required&&o.state!="fulfilled"&&start<=o.original_span[0]&&o.original_span[1]<=end).filter_map(|o|{
    let mut roles=o.meaning["originalArgumentRoles"].as_array().into_iter().flatten().map(|r|r["role"].clone()).collect::<Vec<_>>();roles.sort_by_key(Value::to_string);
    let mut operators=o.meaning["attachedModifierHypotheses"].as_array().into_iter().flatten().map(|m|json!([m["negativePolaritySignal"],m["quantitySignal"],m["scopeOrAttachmentSignal"],m["token"]["dependentRole"],m["token"]["observedStructuralTag"]])).collect::<Vec<_>>();operators.sort_by_key(Value::to_string);
    let mut dependencies=e.meaning_dependencies.iter().filter(|r|bounds(&e.original_text,&r["parentScope"]).is_some_and(|[a,b]|a<=o.original_span[0]&&o.original_span[1]<=b)||bounds(&e.original_text,&r["childScope"]).is_some_and(|[a,b]|a<=o.original_span[0]&&o.original_span[1]<=b)).map(|r|json!([r["actualStructuralAttachment"],r["actualDependencyMayChangeWholeObjective"]])).collect::<Vec<_>>();dependencies.sort_by_key(Value::to_string);dependencies.dedup();
    let mut demands=e.pragmatic_demands.iter().filter(|d|bounds(&e.original_text,&d["originalRequestedScope"]).is_some_and(|[a,b]|a<=o.original_span[0]&&o.original_span[1]<=b||o.original_span[0]<=a&&b<=o.original_span[1])).map(|d|json!([d["actualOriginalDemandSemanticAlternatives"],d["actualContextualReadOnlyDemandMayNeedPriorObjective"],d["actualOriginalDemandRole"]])).collect::<Vec<_>>();demands.sort_by_key(Value::to_string);demands.dedup();
    let mut abstract_meaning=json!({"requirementKind":o.kind,"originalArgumentRoleTopology":roles,"originalOperatorTopology":operators,"originalParentRelation":o.meaning["parentRelation"],"negativeDirective":o.meaning["negativeDirectiveSignal"],"directiveMorphology":o.meaning["directiveMorphology"],"actualSourceAddressedVolitionalOutcome":e.meaning_dependencies.iter().any(|r|r["actualOriginalControlledOwnerOutcome"].is_object()&&r["childPredicateSpan"]==o.meaning["predicateSpan"]),"attachedMeaningDependencies":dependencies,"actualOriginalPragmaticDemandAlternatives":demands});
    if let Some(domains)=bounds(&e.original_text,&o.meaning["predicateSpan"]).and_then(|v|concepts.get(&v)){abstract_meaning["actualSharedOriginalSourceConceptRoleCandidates"]=json!(domains);}
    let profile=digest("control.actual-objective-abstract-meaning-profile",&abstract_meaning).ok()?;
    // Repeated identical material within the same source/context cannot
    // manufacture fresh independent mechanism-success feedback.
    let observation=digest("control.actual-objective-scope-observation-context",&json!([o.original_clause_sha256,roots,s.knowledge.revision,super::meaning_context::project_identity(s)])).ok()?;
    // Revisions and repeated turns on identical source are useful causal
    // context, not independently new generalization material.
    let material=material_pins.as_ref().and_then(|pins|digest("control.original-objective-scope-material",&json!([o.original_clause_sha256,pins])).ok());
    Some(json!({"obligationId":o.id,"originalScope":o.original_span,"actualOriginalScopeProfile":profile,
        "actualOriginalScopeObservationContext":observation,"actualOriginalScopeMaterialIdentity":material,"abstractOriginalRequiredMeaning":abstract_meaning,"actualCurrentProofState":o.state}))
 }).collect()
}
pub(super) fn record_source_attempt(s:&mut Interaction,identity:&str,produced:bool,elapsed_ms:f64,features:&BTreeSet<String>,strategy:&Value){
    if let Some(e)=s.executive.as_mut(){e.source_tried.insert(identity.into());e.attempts.push(json!({"mechanism":identity,"scope":e.active_scope,"actualSourceCandidateProduced":produced,"actualElapsedMs":elapsed_ms,"actualSourceAgendaFeatures":features,"actualOriginalMechanismUnderstandingBeforeAttempt":strategy,"actualSelectionNotWholeObjectiveProof":true}));}
}

/// A partially fulfilled source-grounded candidate may renew the agenda
/// only if there are different applicable mechanisms and a genuinely new
/// unresolved-obligation state. The original source proof and its inputs
/// remain in this same Interaction. Identical unresolved states do not
/// trigger an endless tour of every legacy specialist.
fn consider_source_alternative(s:&mut Interaction,grant:&Value,candidate_proof:bool)->Result<bool,String>{
    if mixed_assertion_operated(s){return Ok(false);}
    // A composed native query that could not acquire adequate evidence is
    // itself an ordinary candidate. It must not bypass all other source or
    // context mechanisms merely because its first route was not a specialist.
    let read_alternative=actual_read_objective(s)&&s.plan.is_null()&&s.capability_plans.is_null()&&
        s.executive.as_ref().is_some_and(|e|e.selected_mechanism.is_some()||e.common_parse_finished||ledger(&s.answers).is_some());
    if !matches!(s.phase.as_str(),"done"|"blocked")||(!read_alternative&&ledger(&s.answers).is_none())||!super::source_agenda::remaining(s){return Ok(false);}
    if super::source_agenda::physical_blocker(&s.blocker){return Ok(false);}
    let a=s.executive.as_ref().and_then(|e|e.active_scope).map_or(0,|scope|scope[0]);
    let factorized_scopes=if s.answers["actualFactorizedJointAnswer"].is_object(){factorized_qualified_components(s).unwrap_or_default()}else{vec![]};let original_scopes=current_common_scopes(s);
    let e=s.executive.as_mut().unwrap();
    apply_ledger(e,&s.answers,a)?;apply_compound(e,&s.answers)?;apply_factorized_scopes(e,&s.meaning,&factorized_scopes)?;apply_common_scopes(e,&original_scopes)?;
    // A native mechanism may have proven its computation while another
    // requested scope or constraint remains unaddressed. Only a genuinely
    // single-scope proof or the exact already-covered objective may stop
    // considering other admitted original meaning mechanisms.
    if candidate_proof{
        let [start,end]=e.active_scope.unwrap_or([0,e.original_text.len()]);
        let local=e.obligations.iter().filter(|o|o.required&&start<=o.original_span[0]&&o.original_span[1]<=end).collect::<Vec<_>>();
        let single=local.len()==1&&local[0].kind!="constraint"&&local[0].state!="conflicting"&&
            (local[0].kind!="uninterpreted-question-scope"||local[0].original_span==[start,end]);
        if single||!local.is_empty()&&local.iter().all(|o|o.state=="fulfilled"){return Ok(false);}
    }
    if e.active_scope.is_none()&&!question_scopes(e).is_empty(){return Ok(false);}
    let gaps=e.obligations.iter().filter(|o|o.required&&o.state!="fulfilled").map(|o|json!([o.id,o.state,o.evidence_digests])).collect::<Vec<_>>();
    if gaps.is_empty(){return Ok(false);}
    // The gap and the computation frontier are distinct. Two different
    // mechanisms can expose the same gap without exhausting other applicable
    // mechanisms. Only an unchanged gap AND unchanged attempt frontier closes
    // this particular reconsideration; each source mechanism remains finite.
    if let Some(id)=e.selected_mechanism.clone().filter(|id|super::source_agenda::is_mechanism(id)){e.source_tried.insert(id);}
    let signature=digest("control.original-source-obligation-gap",&json!([e.active_scope,gaps,e.source_tried,s.meaning["act"],s.meaning["atoms"],s.answers["status"],s.answers["actualOriginalSourceObligationOutcomeLedger"]]))?;
    if e.source_gap_signatures.contains(&signature){return Ok(false);}
    // Preserve the actual candidate under the current physical grant. If
    // this large evidence already exhausts the quantum, expose the partial
    // result rather than allocating another graph at the owner's expense.
    let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);
    if super::interaction_admission_extent(s)?.saturating_mul(8)>memory.saturating_sub(memory/8){return Ok(false);}
    s.executive.as_mut().unwrap().source_gap_signatures.insert(signature);
    let scope=s.executive.as_ref().and_then(|e|e.active_scope);
    let prior=contribution(s,scope,candidate_proof);
    // Keep an exact compositional read candidate available as a shared
    // hypothesis. Later source mechanisms may extend or refute it; no
    // owner meaning, constraints or known reference is discarded.
    if read_alternative&&compound::is_read_only(&prior["meaning"]){s.meaning=prior["meaning"].clone();s.interpretations=prior["interpretations"].clone();}
    let e=s.executive.as_mut().unwrap();
    // Identical evidence and meanings remain one contribution, while the
    // independent attempt receipts identify every tried mechanism.
    if !e.source_alternative_contributions.iter().any(|old|old["meaning"]==prior["meaning"]&&old["answers"]==prior["answers"]&&old["responses"]==prior["responses"]&&old["actualLocalProofComplete"]==prior["actualLocalProofComplete"]&&old["sourceKnowledgeRevision"]==prior["sourceKnowledgeRevision"]){
        e.source_alternative_contributions.push(prior);
    }
    e.read_alternative_active=read_alternative;e.selected_mechanism=None;
    s.phase="parse-native".into();s.pending=None;s.blocker=Value::Null;s.response_meanings.clear();s.response_index=0;
    Ok(true)
}
#[derive(Clone)]
struct ScopeSurface{span:[usize;2],text:String,pins:BTreeSet<String>,producer_row_digest:String,common_certificate:bool}
/// Native source answers may contain several proof rows and an explanatory
/// whole response. Isolate only exact qualified original role surfaces,
/// never copy every sentence of a partial earlier candidate into a new one.
fn exact_source_surfaces(a:&Value,text:&str,source:&str,origin:u64,revision:&str,responses:&[Value])->Vec<ScopeSurface>{
    let mut result=sealed_common_scopes(a,text,source,origin,revision,responses).into_iter().map(|r|ScopeSurface{span:r.span,text:r.surface,pins:[r.pin].into_iter().collect(),producer_row_digest:r.producer_digest,common_certificate:true}).collect::<Vec<_>>();
    let Some(l)=ledger(a).filter(|l|l["actualOriginalObjectiveSource"]==source&&l["actualOriginalObjectiveSha256"]==sha(text))else{return result;};
    let Some(outcomes)=l["actualOriginalSourceObligationOutcomes"].as_array()else{return result;};
    let reading=&a["actualNativeUnifiedSceneOrdinaryReasoning"]["actualIndependentSourceObligationAnswers"];
    for row in outcomes{
        let Some([start,end])=bounds(text,&row["originalSpan"])else{continue;};let raw=&text[start..end];
        if row["originalClauseSha256"]!=sha(raw)||row["state"]!="fulfilled"||outcomes.iter().any(|r|r["originalSpan"]==row["originalSpan"]&&r["state"]!="fulfilled"){continue;}
        let pins=row["originalEvidenceDigests"].as_array().into_iter().flatten().filter_map(Value::as_str).filter(|v|v.len()==64&&v.bytes().all(|b|b.is_ascii_hexdigit())).map(str::to_owned).collect::<BTreeSet<_>>();
        let Ok(producer_row_digest)=digest("control.combined-native-source-outcome-row",row)else{continue;};if pins.is_empty(){continue;}
        let mut surfaces=BTreeSet::new();
        for i in row["proofRowIndices"].as_array().into_iter().flatten().filter_map(Value::as_u64).filter_map(|v|usize::try_from(v).ok()){
            let Some(proof)=reading.as_array().and_then(|r|r.get(i))else{continue;};
            if bounds(text,&proof["actualOriginalObjectiveSpan"])!=Some([start,end])||proof["actualOriginalObjectiveClause"]!=raw||proof["actualOriginalObjectiveClauseSha256"]!=sha(raw)||!matches!(proof["actualSourceObligationState"].as_str(),Some("source-qualified"|"conditional-source-joint-binding")){continue;}
            if let Some(surface)=proof["answerText"].as_str().filter(|v|!v.trim().is_empty()){surfaces.insert(surface.to_owned());}
        }
        let observed=&a["actualNativeObservedSourceFieldProof"];
        if outcomes.len()==1&&[start,end]==[0,text.len()]&&observed["schema"]=="asterion.control.native-observed-source-field-proof/1"&&observed["originalQuestionSource"]==source&&observed["originalQuestionSha256"]==sha(text)&&observed["actualFullOriginalReadInterpretationEstablished"]==true&&digest("control.exact-observed-source-field-proof",observed).is_ok_and(|d|pins.contains(&d)){
            for r in responses{if r["basis"]=="exact-native-observed-source-role-proof"{if let Some(v)=r["text"].as_str().filter(|v|!v.trim().is_empty()){surfaces.insert(v.to_owned());}}}
        }
        if !surfaces.is_empty(){result.push(ScopeSurface{span:[start,end],text:surfaces.into_iter().collect::<Vec<_>>().join("\n"),pins,producer_row_digest,common_certificate:false});}
    }
    result
}
/// A locally verified conditional source consequence remains useful even
/// when other obligations in the enclosing sentence are unfulfilled. Bind
/// its exact producer row and canonical proof to the original source scope.
/// This transport is deliberately separate from full-scope certificates.
fn exact_conditional_source_surfaces(a:&Value,text:&str,source:&str,live:&BTreeSet<&str>)->Vec<(String,Value)>{
 let Some(l)=ledger(a).filter(|l|l["actualOriginalObjectiveSource"]==source&&l["actualOriginalObjectiveSha256"]==sha(text))else{return vec![];};
 let reading=&a["actualNativeUnifiedSceneOrdinaryReasoning"];let scene=&a["actualNativeUnifiedVisualScene"];
 if reading["actualOriginalObjective"]!=text||reading["actualOriginalObjectiveSource"]!=source||
    !scene["actualSourceRoots"].as_array().is_some_and(|r|!r.is_empty()&&r.iter().all(|v|v.as_str().is_some_and(|v|live.contains(v)))){
    return vec![];
 }
 let mut out=vec![];let Some(rows)=reading["actualIndependentSourceObligationAnswers"].as_array()else{return out;};
 for row in rows{
   let record=&row["actualVerifiedLocalSourceConstraintSurface"];let b=&record["body"];
   let Some([a,z])=bounds(text,&b["actualOriginalScope"])else{continue;};let raw=&text[a..z];
   let Some(surface)=b["actualExactSourceConstraintSurface"].as_str().filter(|v|!v.trim().is_empty())else{continue;};
   if b["schema"]!="asterion.control.exact-local-source-constraint-replay/1"||record["digest"]!=sha(&b.to_string())||
      b["actualOriginalObjectiveSource"]!=source||b["actualOriginalObjectiveSha256"]!=sha(text)||b["actualOriginalClauseSha256"]!=sha(raw)||
      b["actualExactSourceConstraintSurfaceSha256"]!=sha(surface)||b["actualIndependentReplayedGraphOrQuantityConsequence"]!=true||
      b["actualWholeClauseOrObjectiveFulfillmentEstablished"]!=false||b["externalEffectsAuthorized"]!=false||
      row["actualOriginalObjectiveSpan"]!=b["actualOriginalScope"]||row["actualOriginalObjectiveClause"]!=raw||
      !row["actualOriginalSourceWitnesses"].as_array().is_some_and(|v|v.len()==1&&b["actualVerifiedLocalSourceWitnessDigest"]==sha(&v[0].to_string())||b["actualIndependentPixelNetworkReplay"]==true&&b["actualCanonicalSourceProofDigest"]==scene["actualCanonicalMeaningGraphProof"]["actualCanonicalMeaningGraphDigest"]&&b["actualVerifiedLocalSourceWitnessSetDigest"]==sha(&row["actualOriginalSourceWitnesses"].to_string()))||
      !b["actualVerifiedSourceRoots"].as_array().is_some_and(|v|!v.is_empty()&&v.iter().all(|r|r.as_str().is_some_and(|r|live.contains(r)))){continue;}
   if !out.iter().any(|(t,_)|t==surface){out.push((surface.to_owned(),record.clone()));}
 }

 for outcome in l["actualOriginalSourceObligationOutcomes"].as_array().into_iter().flatten(){
   let Some([start,end])=bounds(text,&outcome["originalSpan"])else{continue;};let raw=&text[start..end];
   if outcome["state"]=="conflicting"||outcome["originalClauseSha256"]!=sha(raw){continue;}
   for i in outcome["proofRowIndices"].as_array().into_iter().flatten().filter_map(Value::as_u64).filter_map(|v|usize::try_from(v).ok()){
    let Some(row)=rows.get(i)else{continue;};
    if row["actualOriginalObjectiveSpan"]!=outcome["originalSpan"]||row["actualOriginalObjectiveClause"]!=raw||row["actualOriginalObjectiveClauseSha256"]!=sha(raw)||
       !matches!(row["actualSourceObligationState"].as_str(),Some("conditional-source-contextual-explanation"|"conditional-source-counterfactual"))||
       row["actualCanonicalSourceDependencyClosureAvailable"]!=true||row["actualOriginalSourceWitnesses"].as_array().is_none_or(Vec::is_empty){continue;}
    let proof=&row["actualCanonicalOriginalSourceDependencyProof"];
    if proof["status"]!="competing-source-interpretation"||proof["actualSourceCompositionClosureComplete"]!=true||
       proof["actualIndependentSourceRuleContraryEvidence"]==true||proof["actualQualifiedSourceExpressionSupport"]["status"]!="supported"||
       proof["actualSourceDependencyExpressionIds"].as_array().is_none_or(Vec::is_empty){continue;}
    let pin=sha(&proof.to_string());if !outcome["originalEvidenceDigests"].as_array().is_some_and(|v|v.iter().any(|d|d.as_str()==Some(pin.as_str()))){continue;}
    let Some(surface)=row["answerText"].as_str().filter(|v|!v.trim().is_empty())else{continue;};
    let receipt=json!({"actualOriginalSource":source,"actualOriginalScope":[start,end],"actualOriginalClauseSha256":sha(raw),
      "actualConditionalCanonicalProofDigest":pin,"actualExactNativeProducerRowDigest":digest("control.exact-conditional-source-surface",row).ok(),
      "actualExactSurfaceSha256":sha(surface),"actualConditionalSourceSurfaceNotWholeObjectiveProof":true,"externalEffectsAuthorized":false});
    if !out.iter().any(|(t,_)|t==surface){out.push((surface.to_owned(),receipt));}
   }
 }
 out
}
fn response_surface(responses:&[Value],text:&str)->Option<Value>{
    for(i,response)in responses.iter().enumerate(){if let Some(full)=response["text"].as_str(){if let Some(start)=full.find(text){return Some(json!({"responseOrdinal":i,"exactResponseByteSpan":[start,start+text.len()],"actualDeliveredSurfaceSha256":sha(text)}));}}}None
}
/// Only the exact ledger rows actually selected for the combined answer
/// enter cross-contribution reasoning. Other candidates remain evidence,
/// not interchangeable proof of the selected original role.
fn selected_join_rows<'a>(inputs:impl IntoIterator<Item=&'a Value>,selected:&[Value],source:&str,text:&str)->BTreeMap<String,&'a Value>{
 let ids=selected.iter().filter_map(|r|r["nativeProducerRowDigest"].as_str()).collect::<BTreeSet<_>>();
 let mut rows=BTreeMap::new();let text_pin=sha(text);
 for input in inputs{
  if let Some(l)=ledger(input).filter(|v|v["actualOriginalObjectiveSource"]==source&&v["actualOriginalObjectiveSha256"]==text_pin){
   for row in l["actualOriginalSourceObligationOutcomes"].as_array().into_iter().flatten().filter(|v|v["state"]=="fulfilled"){
    if let Ok(pin)=digest("control.combined-native-source-outcome-row",row){if ids.contains(pin.as_str()){rows.entry(pin).or_insert(row);}}
   }
  }
 }rows
}
fn combined_scope_proof_valid(s:&Interaction,answer:&str)->bool{
 if s.phase!="done"||!s.plan.is_null()||!s.capability_plans.is_null()||s.answers["nativePublicationWork"].is_object(){return false;}
 let Some(e)=&s.executive else{return false;};let record=&s.answers["actualCombinedOriginalScopeAnswerProof"];let body=&record["body"];
 if e.active_scope.is_some()||body["schema"]!="asterion.control.combined-original-source-answer-proof/1"||body["originalSource"]!=s.source||body["originalTextSha256"]!=sha(&s.text)||body["externalEffectsAuthorized"]!=false||digest("control.combined-original-source-answer-proof",body).ok().as_deref()!=record["digest"].as_str(){return false;}
 let Some(rows)=body["fulfilledOriginalObligationSurfaces"].as_array()else{return false;};
 let required=e.obligations.iter().filter(|r|r.required).collect::<Vec<_>>();if required.len()<2||rows.len()!=required.len(){return false;}
 let inputs=evidence_contributions(s);
 let role_rows=selected_join_rows(inputs.iter().copied(),rows,&s.source,&s.text);
 let role_refs=role_rows.iter().map(|(pin,row)|(pin.as_str(),*row)).collect::<Vec<_>>();
 let live=s.evidence.roots().collect::<BTreeSet<_>>();
 if !source_join::verify(&body["actualCrossContributionSourceRoleJoin"],&role_refs,&s.text,&s.source,s.source_text_origin_offset,&live){return false;}
 let mut producer_digests=BTreeSet::new();
 for input in inputs{if let Some(l)=ledger(input).filter(|l|l["actualOriginalObjectiveSource"]==s.source&&l["actualOriginalObjectiveSha256"]==sha(&s.text)){for row in l["actualOriginalSourceObligationOutcomes"].as_array().into_iter().flatten(){if row["state"]=="fulfilled"{if let Ok(pin)=digest("control.combined-native-source-outcome-row",row){producer_digests.insert(pin);}}}}}
 // Earlier accepted original scope certificates are immutable contributions;
 // their scope pin must also be present on the actual executive obligation.
 // Exact delivery is checked against the final composed surface below.
 let all_responses=s.responses.as_slice();
 for input in evidence_contributions(s){for scope in sealed_common_scopes(input,&s.text,&s.source,s.source_text_origin_offset,&s.knowledge.revision,all_responses){if e.obligations.iter().any(|o|o.original_span==scope.span&&o.evidence_digests.contains(&scope.pin)){producer_digests.insert(scope.producer_digest);}}}
 required.iter().all(|o|{
    let matching=rows.iter().filter(|r|r["obligationId"]==o.id).collect::<Vec<_>>();let [row]=matching.as_slice()else{return false;};
    if o.state!="fulfilled"||row["originalSpan"]!=json!(o.original_span)||row["originalClauseSha256"]!=o.original_clause_sha256||row["nativeProducerRowDigest"].as_str().is_none_or(|v|!producer_digests.contains(v)){return false;}
    let pins=row["originalEvidenceDigests"].as_array().into_iter().flatten().filter_map(Value::as_str).collect::<Vec<_>>();if pins.is_empty()||!pins.iter().all(|p|o.evidence_digests.iter().any(|v|v.as_str()==*p)){return false;}
    let surface=&row["actualDeliveredSurface"];let Some(text)=surface["responseOrdinal"].as_u64().and_then(|v|usize::try_from(v).ok()).and_then(|i|s.responses.get(i)).and_then(|r|r["text"].as_str())else{return false;};
    bounds(text,&surface["exactResponseByteSpan"]).and_then(|[start,end]|text.get(start..end)).is_some_and(|v|surface["actualDeliveredSurfaceSha256"]==sha(v)&&answer.contains(v))
 })
}
fn settle_source_alternatives(s:&mut Interaction,current_proof:bool,grant:&Value,c:&AtomicBool)->Result<(),String>{
    let original_scopes=current_common_scopes(s);
    let Some(e)=s.executive.as_mut()else{return Ok(());};
    if e.source_alternative_contributions.is_empty(){return Ok(());}
    let offset=e.active_scope.map_or(0,|scope|scope[0]);apply_ledger(e,&s.answers,offset)?;apply_common_scopes(e,&original_scopes)?;
    if current_proof{let [start,end]=e.active_scope.unwrap_or([0,e.original_text.len()]);let targets=e.obligations.iter().enumerate().filter(|(_,o)|o.required&&start<=o.original_span[0]&&o.original_span[1]<=end).map(|(i,_)|i).collect::<Vec<_>>();
        if targets.len()==1{let pin=digest("control.actual-source-alternative-proof",&json!([s.source,s.text,s.meaning,s.answers]))?;let o=&mut e.obligations[targets[0]];if o.state!="conflicting"&&o.kind!="constraint"&&o.kind!=GOAL_RELATION_MEANING&&
            (o.kind!="uninterpreted-question-scope"||o.original_span==[start,end]){o.state="fulfilled".into();if !o.evidence_digests.contains(&pin){o.evidence_digests.push(pin);}}}}
    let mut prior=std::mem::take(&mut e.source_alternative_contributions);
    let scope=e.active_scope;let unresolved_conflict=e.obligations.iter().any(|o|o.required&&o.state=="conflicting");
    e.read_alternative_active=false;
    let mut current_supported=current_proof||substantive_evidence(&s.answers);
    if !current_supported&&!unresolved_conflict&&s.phase!="awaiting-action"{
        let best=prior.iter().rposition(|r|r["actualLocalProofComplete"]==true||substantive_evidence(&r["answers"]));
        // If alternate routes had no evidential contribution, preserve
        // the original interpreted question and its concrete gap instead
        // of replacing it with a generic alternative-exhaustion message.
        let fallback=best.or_else(||(s.blocker["kind"]=="original-read-alternatives-exhausted").then(||prior.iter().position(|r|compound::is_read_only(&r["meaning"]))).flatten());
        if let Some(i)=fallback{
            let selected=prior.remove(i);let failed=contribution(s,scope,false);restore(s,selected);prior.push(failed);current_supported=best.is_some();
        }
    }
    let e=s.executive.as_mut().unwrap();
    let current_spans=ledger(&s.answers).filter(|l|l["actualOriginalObjectiveSource"]==s.source&&l["actualOriginalObjectiveSha256"]==sha(&s.text)).into_iter().flat_map(|l|l["actualOriginalSourceObligationOutcomes"].as_array().into_iter().flatten()).filter(|row|row["state"]=="fulfilled"&&row["originalEvidenceDigests"].as_array().is_some_and(|p|!p.is_empty())).filter_map(|row|bounds(&s.text,&row["originalSpan"])).collect::<Vec<_>>();
    let mut surfaces=exact_source_surfaces(&s.answers,&s.text,&s.source,s.source_text_origin_offset,&s.knowledge.revision,&s.responses);surfaces.retain(|r|!r.common_certificate||e.obligations.iter().any(|o|o.state=="fulfilled"&&r.pins.iter().all(|p|o.evidence_digests.contains(p))));
    let mut occupied=current_spans;let mut previous_exact=vec![];let mut fallback=vec![];
    let live=s.evidence.roots().collect::<BTreeSet<_>>();
    let mut conditional_surfaces=exact_conditional_source_surfaces(&s.answers,&s.text,&s.source,&live);
    for row in &prior{
        if row["actualOriginalSource"]!=s.source||row["actualOriginalScopeSha256"]!=sha(&s.text){continue;}
        let earlier=&row["answers"];let local_conditionals=exact_conditional_source_surfaces(earlier,&s.text,&s.source,&live);let supported=row["actualLocalProofComplete"]==true||substantive_evidence(earlier)||!local_conditionals.is_empty();if !supported{continue;}
        let local_responses=row["responses"].as_array().map(Vec::as_slice).unwrap_or(&[]);
        for candidate in local_conditionals{
          if !conditional_surfaces.iter().any(|(t,_)|t==&candidate.0){conditional_surfaces.push(candidate);}
        }
        for surface in exact_source_surfaces(earlier,&s.text,&s.source,s.source_text_origin_offset,&s.knowledge.revision,local_responses){
            if surface.common_certificate&&!e.obligations.iter().any(|o|o.state=="fulfilled"&&surface.pins.iter().all(|p|o.evidence_digests.contains(p))){continue;}
            let[a,b]=surface.span;if occupied.iter().any(|[x,y]|a<*y&&*x<b){continue;}
            occupied.push(surface.span);previous_exact.push(surface);
        }
        if !current_supported&&fallback.is_empty(){fallback.extend(local_responses.iter().filter(|r|r["text"].as_str().is_some_and(|v|!v.trim().is_empty())).cloned());}
    }
    if !current_supported&&s.responses.is_empty(){s.responses=fallback;}
    // Do not suppress a supported conditional calculation merely because
    // a later source alternative delivered excerpts or another local proof.
    // These surfaces are never inserted into the full-obligation proof join.
    if !conditional_surfaces.is_empty(){
      let mut retained=Vec::new();
      for (surface,receipt) in conditional_surfaces{
        if response_surface(&s.responses,&surface).is_none(){s.responses.push(json!({"text":surface,"basis":"exact-retained-conditional-source-consequence"}));}
        retained.push(receipt);
      }
      s.answers["actualRetainedConditionalSourceSurfaces"]=json!(retained);
    }
    surfaces.extend(previous_exact);surfaces.sort_by_key(|r|r.span);
    for surface in &surfaces{
        if response_surface(&s.responses,&surface.text).is_none(){s.responses.push(json!({"text":surface.text,"basis":"exact-original-source-obligation-surface-composition"}));}
    }
    // A genuinely combined source result requires an original proof row
    // and an actual delivered surface for *every* distinct required role,
    // not merely a flag from an earlier partially understood objective.
    let mut combined=Value::Null;let mut cross_scope_join=Value::Null;
    if scope.is_none()&&!unresolved_conflict&&s.phase=="done"&&s.plan.is_null()&&s.capability_plans.is_null(){
        let required=e.obligations.iter().filter(|o|o.required).collect::<Vec<_>>();
        let mut delivered=Vec::new();
        if required.len()>1{
            for o in &required{
                if o.state!="fulfilled"{continue;}
                let Some(surface)=surfaces.iter().find(|r|{
                    let[a,b]=r.span;let contained=a<=o.original_span[0]&&o.original_span[1]<=b;
                    contained&&(r.span==o.original_span||required.iter().filter(|x|a<=x.original_span[0]&&x.original_span[1]<=b).count()==1)&&r.pins.iter().all(|p|o.evidence_digests.contains(p))
                })else{continue;};
                if let Some(actual)=response_surface(&s.responses,&surface.text){
                    delivered.push(json!({"obligationId":o.id,"originalSpan":o.original_span,"originalClauseSha256":o.original_clause_sha256,"originalEvidenceDigests":surface.pins,"nativeProducerRowDigest":surface.producer_row_digest,"actualDeliveredSurface":actual}));
                }
            }
            if delivered.len()==required.len(){
                // Disjoint byte spans alone do not prove compatibility of
                // source-bound references repeated across the original
                // objective. Reopen the exact chosen producer rows.
                let inputs=std::iter::once(&s.answers).chain(prior.iter().map(|r|&r["answers"]));
                let rows=selected_join_rows(inputs,&delivered,&s.source,&s.text);
                let refs=rows.iter().map(|(pin,row)|(pin.as_str(),*row)).collect::<Vec<_>>();
                let live=s.evidence.roots().collect::<BTreeSet<_>>();
                cross_scope_join=source_join::find(&refs,&s.text,&s.source,s.source_text_origin_offset,&live,grant,c)?;
                s.total_work=s.total_work.saturating_add(cross_scope_join["actualSourceJoinWorkConsumed"].as_u64().unwrap_or(0));
                if cross_scope_join["actualSharedRoleAssignmentEstablished"]==true{
                    let body=json!({"schema":"asterion.control.combined-original-source-answer-proof/1","originalSource":s.source,"originalTextSha256":sha(&s.text),"fulfilledOriginalObligationSurfaces":delivered,"actualCrossContributionSourceRoleJoin":cross_scope_join,"externalEffectsAuthorized":false});
                    combined=json!({"digest":digest("control.combined-original-source-answer-proof",&body)?,"body":body});
                }
            }
        }
    }
    // Keep every original local result distinct. A partially answered local
    // candidate cannot invalidate a separately qualified other obligation,
    // nor may it be silently promoted to a complete source interpretation.
    let unresolved=e.obligations.iter().filter(|o|o.required&&o.state!="fulfilled").cloned().collect::<Vec<_>>();
    let conflict=unresolved.iter().any(|o|o.state=="conflicting");
    if s.phase=="awaiting-action"{if s.answers.is_object(){s.answers["actualPriorOriginalSourceContributions"]=Value::Array(prior);}return Ok(());}
    // Preserve the actual native producer's result and meaning for its
    // normal downstream proof/presentation consumers, along with exact
    // earlier competing evidence and all unresolved original obligations.
    if !s.answers.is_object(){s.answers=json!({});}
    if combined.is_object(){s.answers["actualCombinedOriginalScopeAnswerProof"]=combined;}
    let coherent=cross_scope_join.is_null()||cross_scope_join["actualSharedRoleAssignmentEstablished"]==true;
    if cross_scope_join.is_object(){s.answers["actualOriginalSourceCompositionCoherence"]=cross_scope_join;}
    if !coherent{s.responses.push(json!({"text":match s.language.as_str(){
        "fr"=>"Les réponses partielles sont conservées, mais leur interprétation commune des références d’origine n’est pas encore établie.",
        "de"=>"Die Teilantworten bleiben erhalten, aber eine gemeinsame Deutung ihrer ursprünglichen Referenzen ist noch nicht belegt.",
        "ja"=>"部分回答は保持されていますが、元の参照の整合した解釈はまだ確立されていません。",
        _=>"The partial answers are retained, but a coherent interpretation of their shared original references has not yet been established."
    },"basis":"unresolved-cross-contribution-source-role-join"}));}
    s.answers["actualOriginalObjectiveSource"]=json!(e.original_source);
    s.answers["actualOriginalObjectiveSha256"]=json!(sha(&s.text));
    s.answers["actualPriorOriginalSourceContributions"]=Value::Array(prior);
    s.answers["actualUnresolvedOriginalScopes"]=json!(unresolved);
    s.answers["actualAllOriginalSourceObligationsFulfilled"]=json!(unresolved.is_empty()&&coherent);
    s.answers["actualCompetingSourceInterpretationsRetained"]=json!(conflict||!coherent);
    s.answers["externalEffectsAuthorized"]=json!(false);
    if conflict{s.responses.push(json!({"text":match s.language.as_str(){"fr"=>"Les interprétations des sources restent contradictoires pour une partie de la demande.","de"=>"Für einen Teil der Anfrage bleiben die Quellenauslegungen widersprüchlich.","ja"=>"依頼の一部について、情報源の解釈はまだ矛盾しています。",_=>"Some source interpretations still conflict on part of the original request."},"basis":"unresolved-original-source-obligation"}));}
    Ok(())
}

/// Actual answer evidence remains addressable after the common executive
/// composes multiple obligations. A nested result has no additional source
/// authority; admit it only under its exact original owner scope and bytes.
pub(super) fn evidence_contributions(s:&Interaction)->Vec<&Value>{
    let Some(e)=&s.executive else{return vec![&s.answers];};
    let root=[0,e.original_text.len()];let mut agenda=vec![(&s.answers,e.active_scope.unwrap_or(root))];let mut result=Vec::new();
    while let Some((answer,scope))=agenda.pop(){
        result.push(answer);
        for key in ["actualPriorOriginalSourceContributions","actualOriginalScopedContributions"]{
            for row in answer[key].as_array().into_iter().flatten(){
                let span=if row["originalScope"].is_null(){Some(root)}else{bounds(&e.original_text,&row["originalScope"])};
                let Some(span)=span else{continue;};let Some(text)=e.original_text.get(span[0]..span[1])else{continue;};
                if row["actualOriginalSource"]==e.original_source&&row["actualOriginalScopeSha256"]==sha(text)&&row["answers"].is_object(){agenda.push((&row["answers"],span));}
            }
        }
        for key in ["actualPriorObjectiveContribution","originalWholeObjectiveContribution"]{
            let row=&answer[key];let span=if row["originalScope"].is_null(){Some(root)}else{bounds(&e.original_text,&row["originalScope"])};
            let Some(span)=span else{continue;};let Some(text)=e.original_text.get(span[0]..span[1])else{continue;};
            if row["actualOriginalSource"]==e.original_source&&row["actualOriginalScopeSha256"]==sha(text)&&row["answers"].is_object(){agenda.push((&row["answers"],span));}
        }
        if answer["actualOriginalObjectiveSource"]==e.original_source&&e.original_text.get(scope[0]..scope[1]).is_some_and(|text|answer["actualOriginalObjectiveSha256"]==sha(text))&&answer["actualCurrentSourceContribution"].is_object(){agenda.push((&answer["actualCurrentSourceContribution"],scope));}
    }result
}
/// Reuse the common executive's actually verified source surfaces as
/// learned context, not as new owner authority. The model sees their exact
/// original scopes and observed/conditional status, so a computation or
/// observation can inform the next proposal even when its root is unchanged.
pub(super) fn learned_current_result_material(s:&Interaction,extent:u64)->Vec<(String,Value)>{
 let mut rows=BTreeMap::<String,(String,Value)>::new();let live=s.evidence.roots().collect::<BTreeSet<_>>();let mut retained=0u64;
 let mut add=|surface:String,receipt:Value|{let key=sha(&receipt.to_string());if rows.contains_key(&key){return;}let required=(surface.len()as u64).saturating_add(super::json_wire_extent(&receipt)).saturating_add(128);if retained.saturating_add(required)<=extent{retained=retained.saturating_add(required);rows.insert(key,(surface,receipt));}};
 for input in evidence_contributions(s){
  for surface in exact_source_surfaces(input,&s.text,&s.source,s.source_text_origin_offset,&s.knowledge.revision,&s.responses){
   let pin=sha(&surface.text);let receipt=json!({"actualOriginalSourceRoot":s.source,"actualOriginalScope":surface.span,"actualExactNativeResultSurfaceSha256":pin,"actualNativeProducerRowDigest":surface.producer_row_digest,"actualOriginalEvidenceDigests":surface.pins,"actualVerifiedLocalSourceResult":true,"actualWholeObjectiveNotEstablishedByContext":true,"actualResultNotInstructionAuthority":true,"externalEffectsAuthorized":false});
   add(surface.text,receipt);
  }
  for (surface,proof) in exact_conditional_source_surfaces(input,&s.text,&s.source,&live){
   let pin=sha(&surface);let receipt=json!({"actualOriginalSourceRoot":s.source,"actualExactNativeResultSurfaceSha256":pin,"actualConditionalSourceProofSha256":sha(&proof.to_string()),"actualConditionalResultNotUnconditionalFact":true,"actualResultNotInstructionAuthority":true,"externalEffectsAuthorized":false});
   add(surface,receipt);
  }
  // Executed native model-originated source can supply an actual observed
  // value for further reasoning. This is not a successful independent
  // assessment, nor is the source program itself promoted to competence.
  for candidate in input["actualIsolatedSourcePreviewAlternatives"].as_array().into_iter().flatten().chain(input.get("candidate").into_iter()){
   if candidate["originalObjectiveSha256"]!=sha(&s.text)||candidate["sourceRoot"]!=s.source||candidate["actualOriginalSourceOriginatedByNativeGeneration"]!=true||candidate["externalEffectsAuthorized"]!=false{continue;}
   for observation in candidate["actualNativeLearnedClosedProgramObservations"].as_array().into_iter().flatten(){
    let run=&observation["actualNativeExecutionObservation"];let Some(path)=observation["actualOriginalSourcePath"].as_str()else{continue;};let Some(pin)=observation["actualOriginalSourceSha256"].as_str()else{continue;};
    if !super::original_construction::linked_learned_observation_matches(candidate,observation)||observation["actualExecutionEstablished"]!=true||run["state"]!="completed"||run.get("result").is_none()||!run["receipt"].is_object()||!candidate["generatedFiles"].as_array().into_iter().flatten().any(|f|f["path"]==path&&f["sha256"]==pin&&f["source"].as_str().is_some_and(|text|sha(text)==pin)){continue;}
    let value=&run["result"];if super::json_wire_extent(value)>extent{continue;}let surface=value.to_string();let receipt=json!({"actualOriginalSourceRoot":s.source,"actualNativeSourcePath":path,"actualNativeSourceSha256":pin,"actualNativeCallable":observation["actualOriginalCallableName"],"actualLinkedSourceArtifactDigest":observation["actualNativeLinkedArtifactEvidence"]["actualSourceArtifactDigest"],"actualLinkedSourceClosureDigest":observation["actualNativeLinkedArtifactEvidence"]["closureDigest"],"actualNativeExecutionReceiptSha256":sha(&run["receipt"].to_string()),"actualExactNativeResultSurfaceSha256":sha(&surface),"actualObservedCandidateValueNotIndependentProof":true,"actualWholeObjectiveNotEstablishedByContext":true,"actualResultNotInstructionAuthority":true,"externalEffectsAuthorized":false});
    add(surface,receipt);
   }
  }
 }
 // Other native proof families already share the whole local completion
 // contract. Reuse its exact native response surfaces without introducing
 // an independent whitelist of maths, document, research or skill modes.
 if s.phase=="done"&&local_proof_complete(s){
  let result_pin=sha(&s.answers.to_string());for (ordinal,row) in s.responses.iter().enumerate(){if let Some(surface)=row["text"].as_str().filter(|v|!v.trim().is_empty()){
   let receipt=json!({"actualOriginalSourceRoot":s.source,"actualOriginalObjectiveSha256":sha(&s.text),"actualNativeResultReceiptSha256":result_pin,"actualOriginalResponseOrdinal":ordinal,"actualExactNativeResultSurfaceSha256":sha(surface),"actualLocalObjectiveProofAvailable":true,"actualObservedNativeAnswerNotIndependentWorldTruth":true,"actualResultNotInstructionAuthority":true,"externalEffectsAuthorized":false});add(surface.to_owned(),receipt);
  }}
 }
 drop(add);rows.into_values().collect()
}
pub(super) fn terminal_content_observers_needed(s:&Interaction)->bool{s.executive.as_ref().is_none_or(|e|!e.terminal_content_observers_ran)}
pub(super) fn terminal_content_observers_ran(s:&mut Interaction){if let Some(e)=s.executive.as_mut(){e.terminal_content_observers_ran=true;}}
