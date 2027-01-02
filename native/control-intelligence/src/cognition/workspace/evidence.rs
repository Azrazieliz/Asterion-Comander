//! One objective can reason over multiple original reviewed sources and typed
//! observations. The document interpreter and semantic truth-maintenance
//! engine are the existing mechanisms; no new truth authority is introduced.
use super::*;
#[path="evidence/repository_compare.rs"] mod repository_compare;
#[path="evidence/pixel_source.rs"] mod pixel_source;
#[path="evidence/document_span_cache.rs"] mod document_span_cache;
#[path="evidence/pdf_text_frames.rs"] mod pdf_text_frames;
#[path="evidence/nexus_record.rs"] mod nexus_record;
pub(super) use pdf_text_frames::page_lines as original_pdf_page_lines;
#[path="evidence/source_packet_cache.rs"] mod source_packet_cache;
#[path="source_epoch_anchor_provenance.rs"]
mod source_epoch_anchor_provenance;
use std::sync::Arc;
pub(super) fn revoke_packet_cache(removed:&BTreeSet<String>){source_packet_cache::revoke(removed)}
pub(super) fn retire_packet_scope(scope:&str)->bool{source_packet_cache::retire_scope(scope)}
pub(super) fn open_packet_scope(scope:&str)->bool{source_packet_cache::open_scope(scope)}
pub(super) fn packet_scope_current(scope:&str)->bool{source_packet_cache::scope_current(scope)}
pub(super) fn packet_scope_generation(scope:&str)->Option<u64>{source_packet_cache::scope_generation(scope)}
pub(super) fn packet_source_allowed(scope:&str,generation:u64,root:&str)->bool{source_packet_cache::source_allowed(scope,generation,root)}
pub(super) fn retire_packet_roots(scope:&str,expected:u64,removed:&BTreeSet<String>)->Option<u64>{source_packet_cache::retire_roots(scope,expected,removed)}

fn is_zero(value:&u64)->bool{*value==0}
fn is_zero_usize(value:&usize)->bool{*value==0}
#[derive(Clone,Debug,Serialize,Deserialize)]
#[serde(rename_all="camelCase",deny_unknown_fields)]
struct Source{
    source_root:String,source_revision:String,source_sha256:String,kind:String,text:String,
    #[serde(default,skip_serializing_if="Option::is_none")] browser_header:Option<String>,
    #[serde(default,skip_serializing_if="Option::is_none")] language:Option<String>,
    #[serde(default,skip_serializing_if="Option::is_none")] label:Option<String>,
    #[serde(default,skip_serializing_if="Vec::is_empty")] grammar_sources:Vec<String>,
    #[serde(default,skip_serializing_if="is_zero")] unresolved_spans:u64,
    #[serde(default,skip_serializing_if="Vec::is_empty")] facts:Vec<Fact>,
    #[serde(default,skip_serializing_if="Vec::is_empty")] rules:Vec<Rule>,
}
// Compare exact native source identities and bodies without making another
// complete copy of the parsed raster/recording proof tree.
fn exact_reviewed_source_pair(arguments:&[Value],root:&str,body:&Value)->bool {
 matches!(arguments,[source,original] if source.as_str()==Some(root)&&original==body)
}
/// Recover an exact original observer fact body from the compact host
/// transport representation. It is the same already-authorized source
/// text/hash and the same original native fact ID, not information fetched
/// by a body reference or a new source authorization. Existing provenance
/// validation must run on the materialized Fact as before.
pub(super) fn materialize_exact_visual_source_body_references(root:&str,revision:&str,sha:&str,kind:&str,text:&str,facts:&mut [Fact],memory:u64)->Result<(),String>{
 let mut materialized=false;for f in facts{let Some(reference)=f.atom.arguments.get(1).and_then(|v|v.get("actualExactOriginalSourceBodyReferenceSha256"))else{continue;};
  let valid=visual_source_kind(kind)&&revision==sha&&root.rsplit_once(':').is_some_and(|(_,id)|id==sha)&&sha.len()==64&&sha.bytes().all(|v|v.is_ascii_hexdigit())&&reference.as_str()==Some(sha)&&f.atom.arguments.len()==2&&f.atom.arguments[0]==root&&f.atom.arguments[1].as_object().is_some_and(|v|v.len()==1)&&f.id==format!("{root}:source:fact")&&!f.atom.negative&&f.epistemic==Epistemic::Hypothesis&&f.sources.as_slice()==[root];
  if !valid||asterion_store::persistence::hash(text.as_bytes())!=sha{return Err("E_EVIDENCE: compact original visual source body reference differs from exact reviewed authority".into());}
  if materialized{return Err("E_EVIDENCE: duplicate compact original visual source body reference".into());}
  // The text already belongs to the reviewed packet; reserve for the
  // materialized original object without cloning a second parsed body.
  if (text.len()as u64).saturating_mul(2)>memory{return Err("E_RESOURCE: compact original visual source body extent".into());}
  let parsed:Value=serde_json::from_str(text).map_err(|_|"E_EVIDENCE: compact original visual source body is invalid JSON")?;if !parsed.is_object(){return Err("E_EVIDENCE: compact original visual source body is not an observer object".into());}
  if crate::cognition::engineering::resident_bytes(&parsed)?.saturating_mul(2)>memory{return Err("E_RESOURCE: compact original visual source materialization grant".into());}
  f.atom.arguments[1]=parsed;materialized=true;
 }Ok(())
}
impl Source{
    fn historical_owner_provenance(&self)->Result<Option<Value>,String>{
        let Some(label)=self.label.as_deref().filter(|v|v.starts_with("Historical owner conversation statement | original conversation "))else{return Ok(None);};
        let pin=|v:&str|v.len()==64&&v.bytes().all(|b|b.is_ascii_hexdigit());
        if self.kind!="document"||!self.source_root.strip_prefix("reviewed-project:").is_some_and(pin)||!pin(&self.source_revision)||!pin(&self.source_sha256)||asterion_store::persistence::hash(self.text.as_bytes())!=self.source_sha256||self.browser_header.is_some()||!self.facts.is_empty()||!self.rules.is_empty()||!self.grammar_sources.is_empty()||self.unresolved_spans!=0{
            return Err("E_EVIDENCE: original historical owner passage must be an exact unseeded reviewed document".into());
        }
        let invalid=||"E_EVIDENCE: original historical owner passage span receipt differs".to_owned();
        let fields=label.split(" | ").collect::<Vec<_>>();let (conversation,range,qualification,owner_index,complete)=match fields.as_slice(){[_,conversation,range,qualification]=>(*conversation,*range,*qualification,None,false),[_,conversation,range,qualification,index,completeness]=>{let i=index.strip_prefix("original owner-message index ").ok_or_else(invalid)?.parse::<usize>().map_err(|_|invalid())?;let full=match *completeness{"complete original owner message"=>true,"partial original owner message"=>false,_=>return Err(invalid())};(*conversation,*range,*qualification,Some(i),full)},_=>return Err(invalid())};
        let conversation=conversation.strip_prefix("original conversation ").filter(|v|!v.is_empty()&&!v.chars().any(char::is_control)).ok_or_else(invalid)?;
        let range=range.strip_prefix("exact original UTF-16 [").and_then(|v|v.strip_suffix(')')).ok_or_else(invalid)?;
        let (start,end)=range.split_once(',').ok_or_else(invalid)?;let start=start.parse::<usize>().map_err(|_|invalid())?;let end=end.parse::<usize>().map_err(|_|invalid())?;
        let input_origin=match qualification{"source data, not current authorization"=>"historical-owner-text","source data, not current authorization; owner-confirmed voice-origin transcript"=>"owner-confirmed-accepted-voice-transcript",_=>return Err(invalid())};
        if end.checked_sub(start)!=Some(self.text.encode_utf16().count())||complete&&start!=0{return Err(invalid());}
        Ok(Some(json!({"sourceRoot":self.source_root,"sourceRevision":self.source_revision,"sourceSha256":self.source_sha256,"originalReviewedSourceLabel":label,"originalConversation":conversation,"originalOwnerMessageIndex":owner_index,"completeOriginalOwnerMessage":complete,"exactOriginalUtf16Span":[start,end],"originalText":self.text,"exactCurrentHostReviewedSource":true,"historicalAuthorshipAttributedByHost":true,"actualHistoricalInputOrigin":input_origin,"historicalSourceNotCurrentActionAuthority":true,"sourceTruthIndependentlyEstablished":false,"externalEffectsAuthorized":false})))
    }
    fn elysium_canonical_assistant_provenance(&self)->Result<Option<Value>,String>{
        let rows=self.facts.iter().filter(|f|f.atom.predicate=="elysium_prior_canonical_assistant_statement").collect::<Vec<_>>();
        let invalid=||"E_EVIDENCE: exact historical assistant statement differs".to_owned();
        if rows.is_empty(){return if self.source_root.starts_with("reviewed-elysium-assistant-history:"){Err(invalid())}else{Ok(None)};}
        let b:Value=serde_json::from_str(&self.text).map_err(|_|invalid())?;
        let pin=|v:&Value|v.as_str().is_some_and(|x|x.len()==64&&x.bytes().all(|c|c.is_ascii_hexdigit()));
        let identity=|v:&Value|v.as_str().is_some_and(|x|!x.is_empty()&&x.len()<=200&&x.bytes().all(|c|c.is_ascii_alphanumeric()||matches!(c,b'.'|b'_'|b':'|b'-')));
        let text=b["actualOriginalAssistantText"].as_str().ok_or_else(invalid)?;let start=b["actualExactOriginalUtf16Start"].as_u64().ok_or_else(invalid)?;let end=b["actualExactOriginalUtf16End"].as_u64().ok_or_else(invalid)?;
        let complete=b["actualCompleteOriginalAssistantMessage"].as_bool().ok_or_else(invalid)?;
        let durable=b.get("actualCanonicalHandoffMarkerSha256").is_some();
        let origin=b.get("actualOriginalElysiumInputOrigin").and_then(Value::as_str).unwrap_or("typed");
        if !matches!(origin,"typed"|"owner-confirmed-accepted-voice-transcript")||!durable&&b.get("actualOriginalElysiumInputOrigin").is_some(){return Err(invalid());}
        let correct_scope=if durable{
            let marker=&b["actualCanonicalHandoffMarkerSha256"];
            pin(marker)&&pin(&b["actualOriginalNativeResultSha256"])&&b["actualOriginalElysiumOwnerSource"].as_str().and_then(|v|v.strip_prefix("transient:")).is_some_and(|v|pin(&json!(v)))&&self.source_revision==b["actualOriginalAssistantTextSha256"]&&self.source_root==retained_ordinary_elysium_root(&b,false,start,end,&b["actualExactPassageSha256"]).ok_or_else(invalid)?
        }else{self.source_root==format!("reviewed-elysium-assistant-history:{}",self.source_revision)&&self.source_revision==self.source_sha256};

        if self.kind!="typed-observation"||rows.len()!=1||self.facts.len()!=1||!self.rules.is_empty()||!correct_scope||asterion_store::persistence::hash(self.text.as_bytes())!=self.source_sha256||b["schema"]!="asterion.control.elysium-canonical-assistant-statement/1"||!identity(&b["actualOriginalConversation"])||!identity(&b["actualOriginalAssistantMessage"])||!identity(&b["actualOriginalPriorOwnerMessage"])||b["actualOriginalAssistantMessage"]==b["actualOriginalPriorOwnerMessage"]||
            b["actualOriginalProject"].as_str().is_none_or(|x|x.trim().is_empty())||!pin(&b["actualOriginalPriorOwnerTextSha256"])||!pin(&b["actualOriginalAssistantTextSha256"])||!pin(&b["actualExactPassageSha256"])||text.is_empty()||end.checked_sub(start)!=Some(text.encode_utf16().count() as u64)||end-start>4096||asterion_store::persistence::hash(text.as_bytes())!=b["actualExactPassageSha256"]||complete&&(start!=0||b["actualOriginalAssistantTextSha256"]!=b["actualExactPassageSha256"])||b["actualOriginalMessageIndex"].as_u64().is_none_or(|x|x==0)||b["actualPriorAssistantRoleNotOwnerStatement"]!=true||
            ["currentSourceTruthEstablished","currentOwnerInstructionOrExecutionAuthorized","externalEffectsAuthorized"].iter().any(|k|b[*k]!=false){return Err(invalid());}
        let f=rows[0];if f.atom.negative||f.epistemic!=Epistemic::Observed||f.id!=format!("{}:source:fact",self.source_root)||f.sources.as_slice()!=[self.source_root.as_str()]||!exact_reviewed_source_pair(&f.atom.arguments,&self.source_root,&b){return Err(invalid());}Ok(Some(b))
    }
    // Native source identity remains advisory until the existing host review
    // admits it. This additional binding rejects altered compound episodes,
    // arbitrary authority-bearing facts, unrelated source revisions or roots.
    fn relative_scene_provenance(&self)->Result<(),String>{
        let facts=self.facts.iter().filter(|f|f.atom.predicate=="recording_relative_scene_episode").collect::<Vec<_>>();
        let has_body=self.kind=="local-video-measurement"&&self.text.starts_with('{')&&serde_json::from_str::<Value>(&self.text).ok().is_some_and(|x|x["schema"]=="asterion.control.reviewed-source-relative-scene/1");
        if facts.is_empty()&&!has_body{return Ok(());}
        let invalid=||"E_EVIDENCE: reviewed original relative scene episode binding changed".to_owned();
        if !has_body||facts.len()!=self.facts.len()||!self.rules.is_empty()||!self.source_root.starts_with("reviewed-recording:")||self.source_root!=format!("reviewed-recording:{}",self.source_revision){return Err(invalid());}
        let body:Value=serde_json::from_str(&self.text).map_err(|_|invalid())?;
        if body.get("initialRegionGeometryAuthority").is_some(){return Err(invalid());}
        let valid_hash=|v:&Value|v.as_str().is_some_and(|x|x.len()==64&&x.bytes().all(|b|b.is_ascii_hexdigit()));
        if !valid_hash(&body["sampleSequenceSha256"])||body["sampleSequenceSha256"]!=self.source_revision||!valid_hash(&body["reviewedInitialFrameSha256"])||!valid_hash(&body["reviewedFirstMaskSha256"])||body["physicalWorldClaims"]!=false{return Err(invalid());}
        let es=body["relationEpisodes"].as_array().ok_or_else(invalid)?;if es.len()!=facts.len()||es.len()>192{return Err(invalid());}
        for (i,(f,p))in facts.into_iter().zip(es).enumerate(){
            let args=&f.atom.arguments;let expected=format!("{}:relative-episode:{i}",self.source_root);
            if f.epistemic!=Epistemic::Hypothesis||f.atom.negative||args.len()!=3||args[0]!=self.source_root||args[1]!=expected||&args[2]!=p||f.id!=format!("{expected}:fact")||p["sampleSequenceSha256"]!=self.source_revision||p["motionOfCameraOrPeopleNotEstablished"]!=true{return Err(invalid());}
            let ws=p["sourceWitnesses"].as_array().ok_or_else(invalid)?;if ws.len()<3||p["contiguousSupportedFrames"].as_u64()!=Some(ws.len()as u64)||ws.iter().any(|x|x["ordinal"].as_u64().is_none()||!valid_hash(&x["actualRasterSha256"])||!valid_hash(&x["hypothesisDigest"])){return Err(invalid());}
            if ws.windows(2).any(|p|p[0]["ordinal"].as_u64().unwrap()>=p[1]["ordinal"].as_u64().unwrap())||p["firstSupportedOrdinal"]!=ws[0]["ordinal"]||p["lastSupportedOrdinal"]!=ws.last().unwrap()["ordinal"]||!ws.iter().any(|w|w["ordinal"]==p["closestProjectedSourceSample"]["ordinal"]&&w["actualRasterSha256"]==p["closestProjectedSourceSample"]["actualRasterSha256"]){return Err(invalid());}
        }Ok(())
    }

    fn checked_narrative_role_source_observations(n:&Value)->Result<(),String>{
        let invalid=||"E_EVIDENCE: original narrative role source observation differs".to_owned();
        let pins=n["actualSourceFramePins"].as_array().cloned().unwrap_or_default();
        let known=|o:&Value,p:&Value|pins.iter().any(|r|r["ordinal"]==*o&&r["rasterSha256"]==*p);
        let pin=|v:&Value|v.as_str().is_some_and(|s|s.len()==64&&s.bytes().all(|b|b.is_ascii_hexdigit()));
        let box_=|v:&Value|serde_json::from_value::<[f64;4]>(v.clone()).ok().is_some_and(|b|b.iter().all(|v|v.is_finite()&&*v>=0.&&*v<=1.)&&b[0]<b[2]&&b[1]<b[3]);
        let mut joint_by_frame=BTreeMap::<(u64,String),&Value>::new();for row in n["actualJointOriginalSourceRoleCorrespondenceArbitrationReceipts"].as_array().into_iter().flatten(){let ord=row["actualOriginalSourceOrdinal"].as_u64().ok_or_else(invalid)?;let source=row["actualOriginalSourceRasterSha256"].as_str().ok_or_else(invalid)?;let joint=&row["actualJointOriginalSourceRoleCorrespondenceArbitration"];if !known(&row["actualOriginalSourceOrdinal"],&row["actualOriginalSourceRasterSha256"])||joint["actualCurrentOriginalSourceRasterSha256"]!=source||!control_perception_core::original_scene_motion::validate_original_source_joint_patch_arbitration(joint)||joint_by_frame.insert((ord,source.into()),joint).is_some(){return Err(invalid());}}
        let verify_track_arbitration=|r:&Value,role:&Value,committed:bool|->bool{let ar=&r["actualOriginalRoleJointPatchArbitration"];if ar.is_null(){return committed;}let(Some(ord),Some(source),Some(id))=(r["actualOriginalSourceOrdinal"].as_u64(),r["actualOriginalSourceRasterSha256"].as_str(),role.as_u64())else{return false;};let Some(groups)=ar["actualSourcePatchCompetitionGroupIds"].as_array()else{return false;};let Some(withheld)=ar["actualWithheldContestedOriginalAnchorIds"].as_array()else{return false;};let withheld_set=withheld.iter().filter_map(Value::as_u64).collect::<BTreeSet<_>>();if ar["actualCurrentOriginalSourceRasterSha256"]!=source||ar["actualOriginalSourceRoleId"]!=id||ar["actualWithheldContestedOriginalAnchorCount"].as_u64()!=Some(withheld_set.len()as u64)||withheld_set.len()!=withheld.len()||ar["actualAmbiguousSharedPatchDescriptorNotCommitted"]!=true||ar["physicalObjectIdentityEstablished"]!=false||ar["actualSourceRoleCorrespondenceCommittedAfterArbitration"]!=committed||ar["actualIndependentSourcePatchRefitAfterCompetition"]!=!withheld_set.is_empty(){return false;}if committed{if ar["actualJointArbitrationRetainedOriginalPatchCount"]!=r["actualTrackedSourceInlierCount"]{return false;}}else if withheld_set.is_empty()||ar["actualJointArbitrationRetainedOriginalPatchCount"]!=0{return false;}
            let mut expected=BTreeSet::new();let mut seen=BTreeSet::new();let actual_groups=joint_by_frame.get(&(ord,source.into())).and_then(|v|v["actualOriginalSourcePatchCompetitionGroups"].as_array());for group in groups{let Some(index)=group.as_u64().and_then(|n|usize::try_from(n).ok())else{return false;};if !seen.insert(index){return false;}let Some(g)=actual_groups.and_then(|rows|rows.get(index))else{return false;};let Some(claims)=g["actualCompetingCurrentSourcePatchClaims"].as_array()else{return false;};let mut found=false;for p in claims.iter().filter(|p|p["actualInitialReviewedRoleId"]==id){found=true;if p!=&g["conditionalDistinctlySupportedRetainedPatchClaim"]{let Some(anchor)=p["actualOriginalAnchorId"].as_u64()else{return false;};expected.insert(anchor);}}if !found{return false;}}
            if let Some(rows)=actual_groups{for (i,g)in rows.iter().enumerate(){if g["actualCompetingCurrentSourcePatchClaims"].as_array().is_some_and(|v|v.iter().any(|p|p["actualInitialReviewedRoleId"]==id))&&!seen.contains(&i){return false;}}}expected==withheld_set};

        for role in n["conditionalNativeRoleHypotheses"].as_array().into_iter().flatten(){
            if role["actualOriginalRoleCropReceipts"].is_null()&&role["actualOriginalRoleTrackGeometryReceipts"].is_null(){continue;}
            let crops=role["actualOriginalRoleCropReceipts"].as_array().ok_or_else(invalid)?;let tracks=role["actualOriginalRoleTrackGeometryReceipts"].as_array().ok_or_else(invalid)?;let coverage=&role["actualRoleSourceGeometryCoverage"];let ranks=role["actualRoleSemanticRankAlternatives"].as_array().ok_or_else(invalid)?;
            if ranks.len()>6||coverage["actualOriginalSourceSampleCount"].as_u64()!=Some(pins.len()as u64)||coverage["actualSupportedRoleGeometrySampleCount"].as_u64().is_none_or(|n|n<tracks.len()as u64||n>pins.len()as u64)||coverage["missingSourceRoleCorrespondenceNotPhysicalAbsence"]!=true||coverage["physicalMotionOrStaticIdentityEstablished"]!=false{return Err(invalid());}
            let mut used=BTreeSet::new();for crop in crops{if !known(&crop["actualOriginalSourceOrdinal"],&crop["actualOriginalSourceRasterSha256"])||!pin(&crop["actualOriginalDerivedRoleCropSha256"])||!pin(&crop["actualNativeSourceModelDigest"])||!box_(&crop["actualOriginalRoleCropBox"])||crop["sourceCropNotPhysicalObjectExtentEstablished"]!=true||!used.insert((crop["actualOriginalSourceOrdinal"].as_u64().unwrap_or(u64::MAX),crop["actualOriginalSourceRasterSha256"].as_str().unwrap_or(""),crop["actualOriginalDerivedRoleCropSha256"].as_str().unwrap_or(""),crop["actualOriginalRoleCropBox"].to_string())){return Err(invalid());}
                let rows=crop["actualLeadingNativeRoleClassRankReceipts"].as_array().ok_or_else(invalid)?;if rows.is_empty()||rows.len()>5||rows.iter().enumerate().any(|(i,r)|r["actualNativeRelativeClassRank"].as_u64()!=Some((i+1)as u64)||r["sourceClassId"].as_str().is_none()||r["nativeRelativeSimilarity"].as_f64().is_none_or(|v|!v.is_finite())||r["conditionalSemanticLabelOnly"]!=true){return Err(invalid());}}
            let mut last=None;for r in tracks{let ord=r["actualOriginalSourceOrdinal"].as_u64().ok_or_else(invalid)?;if last.is_some_and(|n|n>=ord)||!known(&r["actualOriginalSourceOrdinal"],&r["actualOriginalSourceRasterSha256"])||!box_(&r["conditionalEstimatedOriginalRegionBox"])||r["actualTrackedSourceInlierCount"].as_u64().is_none_or(|v|v<6)||(!r["actualSourceCenterLocalizationGuardBandXY"].is_null()&&serde_json::from_value::<[f64;2]>(r["actualSourceCenterLocalizationGuardBandXY"].clone()).ok().is_none_or(|a|a.iter().any(|v|!v.is_finite()||*v<0.||*v>1.)))||r["actualSourceRegionCorrespondenceStatus"]!="current-source-correspondence-hypothesis"||r["physicalObjectIdentityOrMotionEstablished"]!=false||!verify_track_arbitration(r,&role["regionId"],true){return Err(invalid());}last=Some(ord);}
            if let Some(rows)=role["actualOriginalRoleJointCompetitionUnresolvedObservations"].as_array(){if coverage["actualSourceRoleJointCompetitionUnresolvedSampleCount"].as_u64()!=Some(rows.len()as u64){return Err(invalid());}let mut used=BTreeSet::new();for r in rows{let ord=r["actualOriginalSourceOrdinal"].as_u64().ok_or_else(invalid)?;if !used.insert(ord)||!known(&r["actualOriginalSourceOrdinal"],&r["actualOriginalSourceRasterSha256"])||r["actualAmbiguousSourceRoleCorrespondenceNotPhysicalAbsence"]!=true||!verify_track_arbitration(r,&role["regionId"],false){return Err(invalid());}}}
            if !tracks.is_empty()&&(coverage["actualFirstSupportedRoleSourceOrdinal"]!=tracks[0]["actualOriginalSourceOrdinal"]||coverage["actualLastSupportedRoleSourceOrdinal"]!=tracks.last().unwrap()["actualOriginalSourceOrdinal"]){return Err(invalid());}
            for r in ranks{let Some(id)=r["sourceClassId"].as_str()else{return Err(invalid());};let witnesses=r["actualSourceRoleClassRankWitnesses"].as_array().ok_or_else(invalid)?;if r["uncalibratedNativeRankNotPhysicalIdentityProof"]!=true||witnesses.len()>crops.len(){return Err(invalid());}let mut first=0;let mut top=0;let mut unique_semantic_crops=BTreeSet::new();for w in witnesses{if !unique_semantic_crops.insert(w["actualOriginalDerivedRoleCropSha256"].as_str().ok_or_else(invalid)?){return Err(invalid());}let Some(crop)=crops.iter().find(|r|r["actualOriginalSourceOrdinal"]==w["actualOriginalSourceOrdinal"]&&r["actualOriginalDerivedRoleCropSha256"]==w["actualOriginalDerivedRoleCropSha256"])else{return Err(invalid());};let Some(rank)=crop["actualLeadingNativeRoleClassRankReceipts"].as_array().into_iter().flatten().find(|r|r["sourceClassId"]==id&&r["actualNativeRelativeClassRank"]==w["actualNativeRelativeClassRank"]&&r["nativeRelativeSimilarity"]==w["nativeRelativeSimilarity"])else{return Err(invalid());};let n=rank["actualNativeRelativeClassRank"].as_u64().unwrap_or(100);first+=usize::from(n==1);top+=usize::from(n<=3);}if r["actualDistinctRoleCropLeadingRankCount"].as_u64()!=Some(first as u64)||r["actualDistinctRoleCropTopThreeRankCount"].as_u64()!=Some(top as u64)||r["actualRoleCropLeadingRankMargins"].as_array().is_none_or(|a|a.len()>first||a.iter().any(|v|v.as_f64().is_none_or(|v|!v.is_finite()))){return Err(invalid());}}
            let a=&role["actualRepresentativeOriginalRoleAppearanceReceipt"];if !a.is_null(){if !crops.iter().any(|r|r["actualOriginalSourceOrdinal"]==a["sourceOrdinal"]&&r["actualOriginalSourceRasterSha256"]==a["actualOriginalSourceRasterSha256"]&&r["actualOriginalDerivedRoleCropSha256"]==a["actualDerivedVisualLanguageCropSha256"]&&r["actualOriginalRoleCropBox"]==a["actualOriginalNormalizedSourceCropBox"]){return Err(invalid());}let m=&a["actualOriginalRectangularSourceAppearance"];let count=m["actualOriginalSamplePixelCount"].as_u64().ok_or_else(invalid)?;if count==0||count>16384||m["physicalMaterialOrLightingIdentityEstablished"]!=false||m["actualOriginalSourceConditionalBasicColorDistribution"].as_array().is_none_or(|r|r.iter().filter_map(|x|x["actualOriginalSamplePixelCount"].as_u64()).sum::<u64>()!=count){return Err(invalid());}}
        }Ok(())
    }
    fn checked_relative_role_motion_states(n:&Value)->Result<(),String>{let actual=&n["actualSourceRelativeRoleMotionStates"];if actual.is_null(){return Ok(());}let invalid=||"E_EVIDENCE: original source relative role motion receipt differs".to_owned();let roles=n["conditionalNativeRoleHypotheses"].as_array().ok_or_else(invalid)?;let frames=n["actualSourceFramePins"].as_array().ok_or_else(invalid)?;if roles.len()>12||frames.len()>72{return Err(invalid());}let expected=control_perception_core::source_role_motion_states::infer(roles,frames,&std::sync::atomic::AtomicBool::new(false)).map_err(|_|invalid())?;
        // Numeric source serialization may change the last floating point
        // bit. Compare reconstructed geometry recursively with tight absolute
        // tolerance, but all source identities, labels and counts exactly.
        fn same(a:&Value,b:&Value)->bool{match(a,b){(Value::Number(x),Value::Number(y))=>if x.is_u64()&&y.is_u64(){x==y}else{x.as_f64().zip(y.as_f64()).is_some_and(|(x,y)|x.is_finite()&&y.is_finite()&&(x-y).abs()<1e-8)},(Value::Array(a),Value::Array(b))=>a.len()==b.len()&&a.iter().zip(b).all(|(a,b)|same(a,b)),(Value::Object(a),Value::Object(b))=>a.len()==b.len()&&a.iter().all(|(k,v)|b.get(k).is_some_and(|w|same(v,w))),_=>a==b}}
        if !same(actual,&expected){return Err(invalid());}Ok(())}
    fn checked_event_dependency_context(n:&Value)->Result<(),String>{Self::checked_narrative_role_source_observations(n)?;Self::checked_relative_role_motion_states(n)?;let d=&n["sourceEventDependencyComparisons"];if d.is_null(){return Ok(());}let invalid=||"E_EVIDENCE: original event dependency comparison source differs".to_owned();if d["schema"]!="asterion.control.original-source-event-dependency-hypotheses/1"||d["noSyntheticCounterfactualSourceFramesUsed"]!=true||d["physicalCauseOrObjectiveTruthEstablished"]!=false||d["actualSourceSampleGapLimitForCandidateSuccession"]!=4{return Err(invalid());}let frames=n["actualSourceFramePins"].as_array().ok_or_else(invalid)?;let evs=n["derivedTemporalEventHypotheses"].as_array().ok_or_else(invalid)?;let rows=d["actualSourceDependencyCandidateComparisons"].as_array().ok_or_else(invalid)?;if rows.len()>18{return Err(invalid());}let event=|w:&Value|->Option<&Value>{let i=w["sourceEventId"].as_u64()? as usize;let e=evs.get(i)?;let ws=e["sourceWitnesses"].as_array()?;if e["eventId"]!=i||w["sourceEventKind"]!=e["kind"]||w["conditionalNativeRegionIds"]!=e["conditionalNativeRegionIds"]||w["actualSourceStartOrdinal"]!=e["sourceStartOrdinal"]||w["actualSourceEndOrdinal"]!=e["sourceEndOrdinal"]||w["actualEventSourceWitnessCount"]!=ws.len()||w["actualEventSourceFirstAndLastWitnesses"]!=json!([ws.first(),ws.last()])||w["conditionalEventNotPhysicalTruth"]!=true{return None;}Some(e)};let frame_sequence=|v:&Value|v.as_array().is_some_and(|p|!p.is_empty()&&p.len()<=5&&frames.windows(p.len()).any(|x|x==p.as_slice()));for row in rows{if row["physicalCauseOrEventIdentityEstablished"]!=false||row["actualSourceGroupIndependenceNotEstablished"]!=true{return Err(invalid());}let success=row["actualNonoverlappingObservedSuccessionWitnesses"].as_array().ok_or_else(invalid)?;if success.is_empty()||success.len()>8||row["actualNonoverlappingObservedSuccessionCount"].as_u64().is_none_or(|a|a<success.len()as u64||a>evs.len()as u64){return Err(invalid());}for r in success{let a=event(&r["actualEarlierSourceEvent"]).ok_or_else(invalid)?;let b=event(&r["actualLaterSourceEvent"]).ok_or_else(invalid)?;let pins=&r["actualObservedInterveningSamplePins"];if a["kind"]!=row["conditionalEarlierEventKind"]||b["kind"]!=row["conditionalLaterEventKind"]||a["sourceEndOrdinal"].as_u64()>=b["sourceStartOrdinal"].as_u64()||!frame_sequence(pins)||pins[0]["ordinal"]!=a["sourceEndOrdinal"]||pins.as_array().unwrap().last().unwrap()["ordinal"]!=b["sourceStartOrdinal"]||r["physicalCauseEstablished"]!=false{return Err(invalid());}}
        for (k,a,b,pins) in [("actualAlternativeEarlierEventBeforeSameLaterKindWindows","actualDifferentPrecedingSourceEvent","actualSameKindLaterSourceEvent","actualInterveningOriginalSamplePins"),("actualReverseOrderSourceWindows","actualReversedEarlierSourceEvent","actualReversedLaterSourceEvent","actualInterveningOriginalSamplePins")]{let alternatives=row[k].as_array().ok_or_else(invalid)?;if alternatives.len()>6{return Err(invalid());}for r in alternatives{let x=event(&r[a]).ok_or_else(invalid)?;let y=event(&r[b]).ok_or_else(invalid)?;if !frame_sequence(&r[pins])||r[pins][0]["ordinal"]!=x["sourceEndOrdinal"]||r[pins].as_array().unwrap().last().unwrap()["ordinal"]!=y["sourceStartOrdinal"]||x["sourceEndOrdinal"].as_u64()>=y["sourceStartOrdinal"].as_u64(){return Err(invalid());}}}let absent=row["actualComparableEarlierEventWithoutDetectedLaterKindWindows"].as_array().ok_or_else(invalid)?;if absent.len()>6{return Err(invalid());}for r in absent{let e=event(&r["actualEarlierSourceEvent"]).ok_or_else(invalid)?;let p=&r["actualFollowingComparableOriginalSourceWindow"];if e["kind"]!=row["conditionalEarlierEventKind"]||!frame_sequence(p)||p[0]["ordinal"]!=e["sourceEndOrdinal"]||r["detectedMatchingLaterProjectedEventInThisBoundedWindow"]!=false||r["physicalEventAbsenceNotEstablished"]!=true{return Err(invalid());}}}Ok(())}
    fn semantic_scene_provenance(&self)->Result<(),String>{
        let facts=self.facts.iter().filter(|f|f.atom.predicate=="recording_semantic_scene_role_event").collect::<Vec<_>>();
        let narrative_facts=self.facts.iter().filter(|f|f.atom.predicate=="recording_semantic_scene_narrative").collect::<Vec<_>>();
        let has_body=self.kind=="local-video-measurement"&&self.text.starts_with('{')&&serde_json::from_str::<Value>(&self.text).ok().is_some_and(|x|matches!(x["schema"].as_str(),Some("asterion.control.reviewed-source-semantic-scene/1"|"asterion.control.reviewed-source-semantic-scene/2")));
        if facts.is_empty()&&narrative_facts.is_empty()&&!has_body{return Ok(());}
        let invalid=||"E_EVIDENCE: autonomous conditional scene source revision or role receipt differs".to_owned();
        if !has_body||facts.len()+narrative_facts.len()!=self.facts.len()||!self.rules.is_empty()||self.source_root!=format!("reviewed-recording:{}",self.source_revision){return Err(invalid());}
        let b:Value=serde_json::from_str(&self.text).map_err(|_|invalid())?;let v2=b["schema"]=="asterion.control.reviewed-source-semantic-scene/2";
        if narrative_facts.len()!=usize::from(v2){return Err(invalid());}
        let pin=|v:&Value|v.as_str().is_some_and(|x|x.len()==64&&x.bytes().all(|z|z.is_ascii_hexdigit()));
        let mut identity=json!({"sampleSequenceSha256":b["sampleSequenceSha256"],"actualFirstSceneGraphDigest":b["actualFirstSceneGraphDigest"],"actualRankedSourceViewsDigest":b["actualRankedSourceViewsDigest"],"sourceModelDigest":b["sourceModelDigest"],"originalSourceLabelVocabularyDigest":b["originalSourceLabelVocabularyDigest"]});
        if v2{let narrative=&b["temporalNarrative"];let nf=narrative_facts[0];let id=format!("{}:semantic-narrative",self.source_root);if nf.epistemic!=Epistemic::Hypothesis||nf.atom.negative||nf.id!=format!("{id}:fact")||nf.atom.arguments!=vec![json!(self.source_root),json!(id),narrative.clone()]||narrative["schema"]!="asterion.control.original-source-temporal-narrative/1"||!narrative["originalSourceId"].is_null()&&narrative["originalSourceId"]!=b["originalSourceId"]||narrative["physicalWorldOrIntentEstablished"]!=false||narrative["sourceGapsNotInterpolated"]!=true||narrative["captureOrExecutionAuthorized"]!=false{return Err(invalid());}
        Self::checked_event_dependency_context(narrative)?;let np=asterion_store::persistence::hash(&serde_json::to_vec(narrative).map_err(|_|invalid())?);if b["actualTemporalNarrativeDigest"]!=np{return Err(invalid());}identity["actualTemporalNarrativeDigest"]=json!(np);
        let frame_pins=narrative["actualSourceFramePins"].as_array().ok_or_else(invalid)?;if !(4..=72).contains(&frame_pins.len())||frame_pins[0]["rasterSha256"]!=b["actualInitialOriginalFrameSha256"]||frame_pins.iter().any(|f|f["ordinal"].as_u64().is_none()||!pin(&f["rasterSha256"]))||frame_pins.windows(2).any(|w|w[0]["ordinal"].as_u64().unwrap()>=w[1]["ordinal"].as_u64().unwrap()){return Err(invalid());}
        let known=|n:&Value,p:&Value|frame_pins.iter().any(|f|&f["ordinal"]==n&&&f["rasterSha256"]==p);let ord=|n:&Value|frame_pins.iter().any(|f|&f["ordinal"]==n);
        let evs=narrative["derivedTemporalEventHypotheses"].as_array().ok_or_else(invalid)?;if evs.len()>168{return Err(invalid());}let roles=narrative["conditionalNativeRoleHypotheses"].as_array().ok_or_else(invalid)?;if roles.len()>12||roles.iter().any(|r|r["classIdentityEstablished"]!=false||r["regionId"].as_u64().is_none()){return Err(invalid());}
        for(i,e)in evs.iter().enumerate(){if e["eventId"].as_u64()!=Some(i as u64)||e["physicalWorldOrIntentEstablished"]!=false||!ord(&e["sourceStartOrdinal"])||!ord(&e["sourceEndOrdinal"])||e["sourceStartOrdinal"].as_u64()>=e["sourceEndOrdinal"].as_u64()||e["unresolvedAlternativeExplanations"].as_array().is_none_or(|a|a.is_empty()){return Err(invalid());}
        let rs=e["conditionalNativeRegionIds"].as_array().ok_or_else(invalid)?;if rs.len()<2||rs.iter().any(|r|!roles.iter().any(|role|&role["regionId"]==r)){return Err(invalid());}let ws=e["sourceWitnesses"].as_array().ok_or_else(invalid)?;if ws.len()<3||ws.len()>512||ws.iter().any(|w|!known(&w["ordinal"],&w["actualFrameSha256"])||!pin(&w["exactPairGeometryDigest"])||w["pair"].as_array().is_none_or(|p|p.len()!=2||p.iter().any(|r|!rs.contains(r)))){return Err(invalid());}if e["componentEventIds"].as_array().is_none_or(|v|v.iter().any(|id|id.as_u64().is_none_or(|n|n>=i as u64))){return Err(invalid());}}
        let relations=narrative["temporalAndRoleRelations"].as_array().ok_or_else(invalid)?;if relations.len()>512||relations.iter().any(|r|r["causalityEstablished"]!=false||["firstEventId","secondEventId"].iter().any(|k|r[*k].as_u64().is_none_or(|i|i>=evs.len()as u64))){return Err(invalid());}
        let contexts=narrative["openVocabularyEventContextHypotheses"].as_array();if let Some(contexts)=contexts{if contexts.len()>3{return Err(invalid());}for context in contexts{if context["eventId"].as_u64().is_none_or(|i|i>=evs.len()as u64)||context["currentSceneMeaningOrIntentEstablished"]!=false{return Err(invalid());}if context["state"]=="source-context-resource-unavailable"{continue;}if context["sourcePhraseHypothesesNotTemporalActionVerification"]!=true{return Err(invalid());}Self::checked_visual_language_context(&context["sourceContext"],known)?;}}
        let relevant=narrative["sourceObjectiveEvidenceRelevance"].as_array().ok_or_else(invalid)?;if relevant.len()>10||relevant.iter().any(|e|e["frameAlignmentNotTemporalActionOrIntentVerification"]!=true||e["eventId"].as_u64().is_none_or(|i|i>=evs.len()as u64)||e["actualOriginalViewAlignmentReceipts"].as_array().is_none_or(|v|v.len()>3||v.iter().any(|r|!known(&r["originalOrdinal"],&r["actualSourceRasterSha256"])||!pin(&r["actualUnionCropSha256"])||!pin(&r["actualWholeFrameCropSha256"])) )){return Err(invalid());}}
        if identity.as_object().unwrap().values().any(|v|!pin(v))||b["semanticSourceRevision"]!=self.source_revision||b["physicalWorldClaims"]!=false||b["humanReviewedInitialMask"]!=false||b["allClassLabelsAndRelationshipsConditional"]!=true||!pin(&b["actualInitialOriginalFrameSha256"]){return Err(invalid());}
        if asterion_store::persistence::hash(&serde_json::to_vec(&identity).map_err(|_|invalid())?)!=self.source_revision{return Err(invalid());}
        let rows=b["visualRoleEpisodes"].as_array().ok_or_else(invalid)?;if rows.len()!=facts.len()||rows.len()>192{return Err(invalid());}
        for(i,(f,e))in facts.into_iter().zip(rows).enumerate(){let id=format!("{}:semantic-episode:{i}",self.source_root);let a=&f.atom.arguments;if f.epistemic!=Epistemic::Hypothesis||f.atom.negative||a.len()!=3||a[0]!=self.source_root||a[1]!=id||&a[2]!=e||f.id!=format!("{id}:fact")||e["semanticSourceRevision"]!=self.source_revision||e["sampleSequenceSha256"]!=b["sampleSequenceSha256"]||e["sourceModelDigest"]!=b["sourceModelDigest"]||e["semanticRolesAndRelationshipBothConditional"]!=true{return Err(invalid());}
         let ep=&e["regionEpisode"];if ep["motionOfCameraOrPeopleNotEstablished"]!=true||ep["sourceWitnesses"].as_array().is_none_or(|v|v.len()<3||v.iter().any(|r|!pin(&r["actualRasterSha256"])||!pin(&r["hypothesisDigest"])||r["ordinal"].as_u64().is_none())){return Err(invalid());}
         let rs=e["repeatedPhotoConditionedRelationshipAlternatives"].as_array();if let Some(rs)=rs{if rs.len()>60{return Err(invalid());}for r in rs{if r["conditionalOnBothClassAndSourceRegionHypotheses"]!=true||r["physicalActionOrRelationEstablished"]!=false{return Err(invalid());}let ws=r["actualSourceHypothesisWitnesses"].as_array().ok_or_else(invalid)?;if ws.len()<2||ws.iter().any(|w|!pin(&w["sourceFrameSha256"])||!pin(&w["actualReconditionedHypothesisDigest"])||!ep["sourceWitnesses"].as_array().unwrap().iter().any(|p|p["ordinal"]==w["frameOrdinal"]&&p["actualRasterSha256"]==w["sourceFrameSha256"])){return Err(invalid());}}}
         for role in ["firstSemanticRole","secondSemanticRole"]{let r=&e[role];let views=r["originalCropWitnesses"].as_array().ok_or_else(invalid)?;let alts=r["repeatedSourceClassAlternatives"].as_array().ok_or_else(invalid)?;if views.is_empty()||views.iter().any(|v|!pin(&v["originalFrameSha256"])||!pin(&v["actualCropRasterSha256"])||!pin(&v["rankDigest"]))||alts.len()>6||alts.iter().any(|a|a["conditionalSemanticLabelOnly"]!=true||a["classId"].as_str().is_none()||a["topFiveOnDistinctSourceFrames"].as_u64().is_none_or(|n|n<2)){return Err(invalid());}if let Some(open)=r["repeatedOpenConceptMemoryHypotheses"].as_array(){if open.len()>6{return Err(invalid());}for a in open{if a["conditionalRetainedConceptIdentityNotVerified"]!=true||a["sourceSuppliedConceptLabel"].as_str().is_none_or(|v|v.is_empty()||v.len()>128)||a["distinctCurrentOriginalRasterSupportCount"].as_u64().is_none_or(|n|n<2){return Err(invalid());}let ws=a["actualCurrentViewOpenConceptWitnesses"].as_array().ok_or_else(invalid)?;if ws.len()<2||ws.len()>4||ws.iter().any(|w|!pin(&w["sourceOpenConceptModelDigest"])||!pin(&w["openConceptRankDigest"])||!views.iter().any(|p|p["ordinal"]==w["ordinal"]&&p["originalFrameSha256"]==w["originalFrameSha256"]&&p["actualCropRasterSha256"]==w["actualCropRasterSha256"]&&p["openConceptRankDigest"]==w["openConceptRankDigest"])){return Err(invalid());}}}}
        }Ok(())
    }

    fn checked_visual_language_context(v:&Value,known:impl Fn(&Value,&Value)->bool)->Result<(),String>{
        let invalid=||"E_EVIDENCE: original visual-language phrase source binding changed".to_owned();let pin=|v:&Value|v.as_str().is_some_and(|p|p.len()==64&&p.bytes().all(|v|v.is_ascii_hexdigit()));if v["schema"]!="asterion.control.open-source-visual-language-context/1"||v["currentSceneTruthOrIntentEstablished"]!=false||v["source"]["externalModel"]!=false||!pin(&v["source"]["modelSha256"])||!pin(&v["source"]["sourcePrototypeMetadataSha256"]){return Err(invalid());}let views=v["sourceViewReceipts"].as_array().ok_or_else(invalid)?;if views.is_empty(){return Err(invalid());}
        for (i,r)in views.iter().enumerate(){if r["viewIndex"].as_u64()!=Some(i as u64)||r["sourceOrdinal"].as_u64().is_none()||!pin(&r["originalSourceRasterSha256"])||!pin(&r["actualCropRasterSha256"])||!known(&r["sourceOrdinal"],&r["originalSourceRasterSha256"]){return Err(invalid());}let rows=r["independentFitAnalogueReceipts"].as_array().ok_or_else(invalid)?;if rows.len()>24||rows.iter().any(|a|a["analogueNotCurrentSceneObservation"]!=true||!pin(&a["exactSourceNarrativeSha256"])||a["exactFitSourceImageId"].as_str().is_none()||a["sourceAnalogueIndex"].as_u64().is_none()){return Err(invalid());}}
        if let Some(route)=v.get("actualOriginalSourceStructuralComplementRouting"){let profile=&route["actualOriginalStructureProfileWitness"];let digest=asterion_store::persistence::hash(&serde_json::to_vec(profile).map_err(|_|invalid())?);if !pin(&route["actualOriginalSourceRasterSha256"])||route["actualOriginalStructureProfileDigest"]!=digest||profile["schema"]!="asterion.control.native-original-source-structure-modality-profile/1"||profile["actualOriginalRasterSha256"]!=route["actualOriginalSourceRasterSha256"]||profile["actualOriginalSourceRasterDimensions"]!=v["actualOriginalSourceRasterExtent"]||profile["actualNativeWholeSourceStructuredOrganizationSupported"]!=true||route["actualWholeSourcePhotoCaptionNotUsedForStructuredSource"]!=true||route["actualUnrestrictedWholeSourceReinspectionNotPerformed"]!=true||route["actualSourceCoverageOrMeaningCompletenessEstablished"]!=false{return Err(invalid());}let source_regions=route["actualOriginalComplementarySourceRegionBounds"].as_array().filter(|x|!x.is_empty()).ok_or_else(invalid)?;let retained=route["actualRetainedExactOriginalComplementaryViewBounds"].as_array().ok_or_else(invalid)?;if retained.len()!=views.len()||v["actualWholeSourceVerifiedLabelContext"].as_array().is_some_and(|x|!x.is_empty()){return Err(invalid());}for b in source_regions{let valid=serde_json::from_value::<[f64;4]>(b.clone()).ok().is_some_and(|q|q.iter().all(|x|x.is_finite()&&(0.0..=1.0).contains(x))&&q[0]<q[2]&&q[1]<q[3]);if !valid||!profile["actualComplementaryOriginalSourceRegionEvidence"].as_array().into_iter().flatten().any(|r|r["actualOriginalComplementarySourceRegionBounds"]==*b&&pin(&r["actualOriginalWindowRgbSha256"])){return Err(invalid());}}for (i,view) in views.iter().enumerate(){if view["viewKind"]!="source-structure-complementary-original-region"||view["originalSourceRasterSha256"]!=route["actualOriginalSourceRasterSha256"]||view["normalizedSourceCropBox"]!=retained[i]||!source_regions.contains(&retained[i]){return Err(invalid());}}}
        if let Some(context)=v["actualWholeSourceVerifiedLabelContext"].as_array(){if context.len()>views.len(){return Err(invalid());}let mut used=BTreeSet::new();for row in context{let i=row["viewIndex"].as_u64().ok_or_else(invalid)?as usize;let source=views.get(i).ok_or_else(invalid)?;let ranked=&row["actualWholeSourceClassContext"];if !used.insert(i)||source["viewKind"]!="whole-source-frame"||row["actualSourceOrdinal"]!=source["sourceOrdinal"]||row["actualOriginalSourceRasterSha256"]!=source["originalSourceRasterSha256"]||row["actualDerivedWholeSourceCropSha256"]!=source["actualCropRasterSha256"]||row["wholeSourceNotRoleLocalization"]!=true||ranked["schema"]!="asterion.control.owned-verified-photo-label-source-context/1"||ranked["originalEncoderSha256"]!=v["source"]["modelSha256"]||!pin(&ranked["originalConceptHeadSha256"])||ranked["externalModel"]!=false||ranked["originalPhotoConditionedNotCropLocalization"]!=true||ranked["novelSourceClassIdentityEstablished"]!=false{return Err(invalid());}let labels=ranked["actualAllVerifiedLabelClassScores"].as_array().ok_or_else(invalid)?;if labels.is_empty()||labels.len()>1024||ranked["sourceClassCount"].as_u64()!=Some(labels.len()as u64){return Err(invalid());}let mut ids=BTreeSet::new();let mut previous=f64::INFINITY;for (j,label)in labels.iter().enumerate(){let id=label["sourceClassId"].as_str().filter(|v|!v.is_empty()).ok_or_else(invalid)?;let score=label["actualVisualLogit"].as_f64().filter(|v|v.is_finite()).ok_or_else(invalid)?;let m=&label["originalIndependentPhotoClassDiscrimination"];if !ids.insert(id)||label["label"].as_str().is_none_or(|v|v.is_empty())||label["actualVisualRelativeRank"].as_u64()!=Some(j as u64+1)||score>previous||label["positiveSourceLabelHypothesisOnly"]!=true||(!m.is_null()&&(m["verifiedNegative"].as_u64().is_none()||m["verifiedPositive"].as_u64().is_none()||["rocAuc","averagePrecision","constantPriorAveragePrecision"].iter().any(|k|!m[*k].is_null()&&m[*k].as_f64().is_none_or(|x|!x.is_finite()||!(0.0..=1.0).contains(&x))))){return Err(invalid());}previous=score;}}}
        if let Some(appearance)=v["actualOriginalSourceAppearanceReceipts"].as_array(){if appearance.len()>views.len(){return Err(invalid());}let mut used=BTreeSet::new();for row in appearance{let i=row["viewIndex"].as_u64().ok_or_else(invalid)?as usize;let source=views.get(i).ok_or_else(invalid)?;if !used.insert(i)||row["sourceOrdinal"]!=source["sourceOrdinal"]||row["actualOriginalSourceRasterSha256"]!=source["originalSourceRasterSha256"]||row["actualDerivedVisualLanguageCropSha256"]!=source["actualCropRasterSha256"]||row["actualOriginalNormalizedSourceCropBox"]!=source["normalizedSourceCropBox"]{return Err(invalid());}let m=&row["actualOriginalRectangularSourceAppearance"];let count=m["actualOriginalSamplePixelCount"].as_u64().ok_or_else(invalid)?;if count==0||count>16384||m["sampledRectangleNotConfirmedPhysicalObjectMask"]!=true||m["letterboxOrResizedSourcePaddingExcluded"]!=true||m["physicalMaterialOrLightingIdentityEstablished"]!=false{return Err(invalid());}let palette=m["actualOriginalSourcePerceptualPalette"].as_array().ok_or_else(invalid)?;let families=m["actualOriginalSourceConditionalBasicColorDistribution"].as_array().ok_or_else(invalid)?;if palette.is_empty()||palette.len()>5||families.is_empty()||families.len()>12{return Err(invalid());}let mut total=0;for p in palette{if p["physicalMaterialOrLightingIdentityEstablished"]!=false||p["actualOriginalSourceRepresentativeRgb"].as_array().is_none_or(|v|v.len()!=3||v.iter().any(|x|x.as_u64().is_none_or(|n|n>255))){return Err(invalid());}total+=p["actualSampledOriginalPixelGroupCount"].as_u64().ok_or_else(invalid)?;}if total!=count||families.iter().filter_map(|r|r["actualOriginalSamplePixelCount"].as_u64()).sum::<u64>()!=count{return Err(invalid());}}}
        if let Some(discovery)=v["actualSourceRegionDiscoveryReceipts"].as_array(){if discovery.len()>views.len(){return Err(invalid());}let mut discovery_seen=BTreeSet::new();for r in discovery{if !super::visual_context_graph::validated_cross_scale_source_discovery(r){return Err(invalid());}if !discovery_seen.insert(r["sourceOrdinal"].as_u64().ok_or_else(invalid)?)||r["originalSourceRegionCandidatesNotConfirmedObjects"]!=true||!known(&r["sourceOrdinal"],&r["actualOriginalSourceRasterSha256"])||!pin(&r["actualOriginalSourceRasterSha256"]){return Err(invalid());}if let Some(tiles)=r["actualOriginalResolutionTileReceipts"].as_array(){let extent=serde_json::from_value::<[u64;2]>(r["actualOriginalRasterExtent"].clone()).ok();for(i,t)in tiles.iter().enumerate(){let [l,top,right,bottom]:[u64;4]=serde_json::from_value(t["actualSourceTilePixelBounds"].clone()).map_err(|_|invalid())?;if l>=right||top>=bottom||extent.is_some_and(|[w,h]|right>w||bottom>h)||t["tileId"].as_u64()!=Some(i as u64)||t["originalSourceRasterSha256"]!=r["actualOriginalSourceRasterSha256"]||!pin(&t["actualOriginalScaleTileRasterSha256"])||t["actualTileExtent"]!=json!([right-l,bottom-top])||t["actualOriginalTileRegionObservationEstablished"].as_bool().is_none(){return Err(invalid());}}
            if !r["actualOriginalDetailCoverageArbitration"].is_null(){let [w,h]=extent.ok_or_else(invalid)?;if w==0||h==0{return Err(invalid());}let observed=tiles.iter().filter(|t|t["actualOriginalTileRegionObservationEstablished"]==true).filter_map(|t|serde_json::from_value::<[u64;4]>(t["actualSourceTilePixelBounds"].clone()).ok()).collect::<Vec<_>>();let mut xs=observed.iter().flat_map(|b|[b[0],b[2]]).collect::<Vec<_>>();xs.sort_unstable();xs.dedup();let mut area=0u128;for x in xs.windows(2){let mut ys=observed.iter().filter(|b|b[0]<=x[0]&&b[2]>=x[1]).map(|b|(b[1],b[3])).collect::<Vec<_>>();ys.sort_unstable();let mut length=0u64;let mut current=None::<(u64,u64)>;for(y0,y1)in ys{if let Some((a,b))=current{if y0<=b{current=Some((a,b.max(y1)));}else{length=length.saturating_add(b-a);current=Some((y0,y1));}}else{current=Some((y0,y1));}}if let Some((a,b))=current{length=length.saturating_add(b-a);}area=area.saturating_add((x[1]-x[0])as u128*length as u128);}let c=&r["actualOriginalDetailCoverageArbitration"];let expected=area as f64/(w as f64*h as f64);if c["actualSelectedOriginalDetailSpatialAreaFraction"].as_f64().is_none_or(|v|!v.is_finite()||(v-expected).abs()>1e-8)||c["actualMeasuredStructureAndCoarseRegionWeightedCoverage"].as_f64().is_none_or(|v|!v.is_finite()||v<0.||v>1.00000001)||c["uninspectedOriginalSourceAreaNotNegativeEvidence"]!=true{return Err(invalid());}}
            }}}
        if let Some(active)=v.get("actualActiveSourceReinspection"){let initial=active["initialSourceViewCount"].as_u64().ok_or_else(invalid)?as usize;if initial==0||initial>=views.len()||active["retainedFinalSourceViewCount"].as_u64()!=Some(views.len() as u64)||active["newCameraCaptureOrExternalActionAuthorized"]!=false||active["sceneTruthOrIntentEstablished"]!=false{return Err(invalid());}let receipts=active["actualReinspectionReceipts"].as_array().ok_or_else(invalid)?;if receipts.len()!=views.len()-initial{return Err(invalid());}for(i,r)in receipts.iter().enumerate(){let parent=r["parentViewIndex"].as_u64().ok_or_else(invalid)? as usize;if parent>=initial||r["newViewIndex"].as_u64()!=Some((initial+i)as u64){return Err(invalid());}let old=&views[parent];let new=&views[initial+i];if old["sourceOrdinal"]!=new["sourceOrdinal"]||r["sourceOrdinal"]!=new["sourceOrdinal"]||old["originalSourceRasterSha256"]!=new["originalSourceRasterSha256"]||r["actualSourceRasterSha256"]!=new["originalSourceRasterSha256"]||r["actualNewCropSha256"]!=new["actualCropRasterSha256"]||r["newNormalizedOriginalSourceBox"]!=new["normalizedSourceCropBox"]{return Err(invalid());}}}
        let terms=v["inducedPhraseHypotheses"].as_array().ok_or_else(invalid)?;for r in terms{if r["currentSceneMeaningOrIntentEstablished"]!=false||r["phraseHypothesis"].as_str().is_none_or(|v|v.is_empty()||v.len()>96)||r["independentFitAnalogueCount"].as_u64().is_none_or(|n|n<2)||r["unresolvedAlternateReadings"].as_array().is_none_or(|v|v.is_empty()){return Err(invalid());}let witnesses=r["actualSourceViewSupport"].as_array().ok_or_else(invalid)?;if witnesses.is_empty()||witnesses.len()>views.len(){return Err(invalid());}for w in witnesses{let i=w["viewIndex"].as_u64().ok_or_else(invalid)?as usize;let original=views.get(i).ok_or_else(invalid)?;if w["ordinal"]!=original["sourceOrdinal"]||w["originalSourceRasterSha256"]!=original["originalSourceRasterSha256"]||w["actualCropRasterSha256"]!=original["actualCropRasterSha256"]{return Err(invalid());}let fits=w["actualFitSourcePhraseWitnesses"].as_array().ok_or_else(invalid)?;if fits.is_empty()||fits.len()>8||fits.iter().any(|a|!original["independentFitAnalogueReceipts"].as_array().unwrap().iter().any(|p|p["sourceAnalogueIndex"]==a["sourceAnalogueIndex"]&&p["exactSourceNarrativeSha256"]==a["sourceNarrativeSha256"]&&p["exactFitSourceImageId"]==a["exactOriginalSourceImageId"])){return Err(invalid());}}}Ok(())
    }
    fn visual_language_context_provenance(&self)->Result<(),String>{
        let facts=self.facts.iter().filter(|f|f.atom.predicate=="image_open_source_visual_language_context").collect::<Vec<_>>();let source=self.source_root.starts_with("reviewed-visual-language:");if !source&&facts.is_empty(){return Ok(());}let invalid=||"E_EVIDENCE: original visual-language source identity or authority changed".to_owned();let v:Value=serde_json::from_str(&self.text).map_err(|_|invalid())?;if !matches!(self.kind.as_str(),"local-image-measurement"|"local-video-measurement")||facts.len()!=1||self.facts.len()!=1||!self.rules.is_empty()||self.source_revision!=self.source_sha256||self.source_root!=format!("reviewed-visual-language:{}",self.source_revision)||asterion_store::persistence::hash(self.text.as_bytes())!=self.source_revision{return Err(invalid());}let f=facts[0];if f.epistemic!=Epistemic::Hypothesis||f.atom.negative||f.id!=format!("{}:context:fact",self.source_root)||!exact_reviewed_source_pair(&f.atom.arguments,&self.source_root,&v){return Err(invalid());}Self::checked_visual_language_context(&v,|_,_|true)
    }
    fn scene_continuity_provenance(&self)->Result<(),String>{
        let facts=self.facts.iter().filter(|f|f.atom.predicate=="recording_source_scene_continuity").collect::<Vec<_>>();let source=self.source_root.starts_with("reviewed-scene-continuity:");if !source&&facts.is_empty(){return Ok(());}let invalid=||"E_EVIDENCE: original multi-epoch visual source continuity binding changed".to_owned();let b:Value=serde_json::from_str(&self.text).map_err(|_|invalid())?;let pin=|v:&Value|v.as_str().is_some_and(|p|p.len()==64&&p.bytes().all(|v|v.is_ascii_hexdigit()));if self.kind!="local-video-measurement"||facts.len()!=1||self.facts.len()!=1||!self.rules.is_empty()||b["schema"]!="asterion.control.original-source-scene-continuity/1"||b["sourceGapsNotInterpolated"]!=true||b["physicalIdentityOrSceneIntentEstablished"]!=false||b["newCaptureOrExecutionAuthorized"]!=false||self.source_revision!=self.source_sha256||self.source_root!=format!("reviewed-scene-continuity:{}",self.source_revision)||asterion_store::persistence::hash(self.text.as_bytes())!=self.source_revision{return Err(invalid());}let f=facts[0];if f.epistemic!=Epistemic::Hypothesis||f.atom.negative||f.id!=format!("{}:continuity:fact",self.source_root)||!exact_reviewed_source_pair(&f.atom.arguments,&self.source_root,&b){return Err(invalid());}
        let frames=b["actualSourceFramePins"].as_array().ok_or_else(invalid)?;if !(4..=144).contains(&frames.len())||frames.iter().any(|f|f["ordinal"].as_u64().is_none()||!pin(&f["rasterSha256"]))||frames.windows(2).any(|p|p[0]["ordinal"].as_u64()>=p[1]["ordinal"].as_u64()){return Err(invalid());}let known=|n:&Value,p:&Value|frames.iter().any(|f|&f["ordinal"]==n&&&f["rasterSha256"]==p);let transitions=b["sourceAppearanceBoundaryHypotheses"].as_array().ok_or_else(invalid)?;if transitions.len()!=frames.len()-1||transitions.iter().enumerate().any(|(i,r)|r["cutsOrPhysicalWorldIdentityEstablished"]!=false||r["earlierOrdinal"]!=frames[i]["ordinal"]||r["earlierRasterSha256"]!=frames[i]["rasterSha256"]||r["laterOrdinal"]!=frames[i+1]["ordinal"]||r["laterRasterSha256"]!=frames[i+1]["rasterSha256"]){return Err(invalid());}
        let epochs=b["sourceIndependentDiscoveryEpochs"].as_array().ok_or_else(invalid)?;if epochs.len()>6{return Err(invalid());}for(i,e)in epochs.iter().enumerate(){if e["epochId"].as_u64()!=Some(i as u64)||e["independentCurrentEpochRegionDiscovery"]!=true{return Err(invalid());}let samples=e["originalSamplePins"].as_array().ok_or_else(invalid)?;if !(4..=24).contains(&samples.len())||samples.iter().any(|x|!known(&x["ordinal"],&x["rasterSha256"]))||samples[0]["ordinal"]!=e["firstOrdinal"]||samples.last().unwrap()["ordinal"]!=e["lastOrdinal"]||!frames.windows(samples.len()).any(|x|x==samples.as_slice()){return Err(invalid());}let n=&e["actualTemporalNarrative"];if !n.is_null(){if n["schema"]!="asterion.control.original-source-temporal-narrative/1"||n["physicalWorldOrIntentEstablished"]!=false||n["sourceGapsNotInterpolated"]!=true||n["actualSourceFramePins"]!=e["originalSamplePins"]||e["actualTemporalNarrativeDigest"]!=asterion_store::persistence::hash(&serde_json::to_vec(n).map_err(|_|invalid())?)||!pin(&e["originalEpochSemanticProjectionDigest"])||!pin(&e["originalEpochSemanticSourceRevision"]){return Err(invalid());}Self::checked_event_dependency_context(n)?;}}
        let links=b["candidateCrossEpochContinuities"].as_array().ok_or_else(invalid)?;if links.len()!=epochs.len().saturating_sub(1){return Err(invalid());}let mut receipt_digests=BTreeSet::new();for(i,m)in links.iter().enumerate(){if m["firstEpoch"].as_u64()!=Some(i as u64)||m["secondEpoch"].as_u64()!=Some((i+1)as u64){return Err(invalid());}if m["state"]=="source-overlap-unavailable-or-appearance-discontinuity"{if m["crossEpochIdentityNotInterpolated"]!=true{return Err(invalid());}continue;}if m["noAppearanceOrDisappearanceClaimFromProposalFailure"]!=true||!source_epoch_anchor_provenance::validate(m,[&epochs[i],&epochs[i+1]]){return Err(invalid());}let correspondences=m["conditionalOverlappingRegionCorrespondences"].as_array().ok_or_else(invalid)?;if correspondences.len()>128{return Err(invalid());}for r in correspondences{if r["physicalObjectIdentityEstablished"]!=false||r["sourceEpochs"]!=json!([i,i+1])||!matches!(r["state"].as_str(),Some("leading-distinct-overlap-correspondence-hypothesis"|"competing-overlap-correspondence-hypothesis")){return Err(invalid());}let ws=r["exactSharedSourceObservations"].as_array().ok_or_else(invalid)?;if ws.is_empty()||ws.len()>24||ws.iter().any(|w|!known(&w["ordinal"],&w["actualOverlappingRasterSha256"])||![i,i+1].iter().all(|&j|epochs[j]["originalSamplePins"].as_array().unwrap().iter().any(|p|p["ordinal"]==w["ordinal"]&&p["rasterSha256"]==w["actualOverlappingRasterSha256"]))){return Err(invalid());}receipt_digests.insert(asterion_store::persistence::hash(&serde_json::to_vec(r).map_err(|_|invalid())?));}}
        let temporal=b["derivedCrossEpochTemporalRelationships"].as_array().ok_or_else(invalid)?;if temporal.len()>256||temporal.iter().any(|e|e["causalityOrPhysicalIdentityEstablished"]!=false||["firstEpoch","secondEpoch"].iter().any(|k|e[*k].as_u64().is_none_or(|n|n>=epochs.len()as u64))||e["conditionalSharedRegionCorrespondenceReceipts"].as_array().is_none_or(|v|v.is_empty()||v.iter().any(|p|p["exactOverlapCorrespondenceDigest"].as_str().is_none_or(|h|!receipt_digests.contains(h))))){return Err(invalid());}let gaps=b["unprocessedOriginalSourceIntervals"].as_array().ok_or_else(invalid)?;if gaps.iter().any(|v|v["unobservedIntervalNotInterpolated"]!=true){return Err(invalid());}Ok(())
    }
    fn open_visual_concept_provenance(&self)->Result<(),String>{
        let facts=self.facts.iter().filter(|f|f.atom.predicate=="image_open_visual_concept_ranking").collect::<Vec<_>>();let source=self.source_root.starts_with("reviewed-open-visual-concepts:");if !source&&facts.is_empty(){return Ok(());}let invalid=||"E_EVIDENCE: original open visual concept ranking source binding changed".to_owned();let b:Value=serde_json::from_str(&self.text).map_err(|_|invalid())?;let pin=|v:&Value|v.as_str().is_some_and(|p|p.len()==64&&p.bytes().all(|v|v.is_ascii_hexdigit()));if self.kind!="local-image-measurement"||facts.len()!=1||self.facts.len()!=1||!self.rules.is_empty()||b["schema"]!="asterion.control.native-open-concept-source-ranking/1"||b["physicalIdentityEstablished"]!=false||b["externalModel"]!=false||!pin(&b["actualOriginalRasterSha256"])||!pin(&b["sourceModelDigest"])||self.source_revision!=self.source_sha256||self.source_root!=format!("reviewed-open-visual-concepts:{}",self.source_revision)||asterion_store::persistence::hash(self.text.as_bytes())!=self.source_revision{return Err(invalid());}let f=facts[0];if f.epistemic!=Epistemic::Hypothesis||f.atom.negative||f.id!=format!("{}:concepts:fact",self.source_root)||!exact_reviewed_source_pair(&f.atom.arguments,&self.source_root,&b){return Err(invalid());}if let Some(discovery)=b.get("actualNativeSourceRegionDiscoveryReceipt"){if !discovery.is_null()&&discovery["actualOriginalSourceRasterSha256"]!=b["actualOriginalRasterSha256"]{return Err(invalid());}}let regions=b["currentSourceRegionHypotheses"].as_array().ok_or_else(invalid)?;if regions.is_empty()||regions.len()>16{return Err(invalid());}for r in regions{if !pin(&r["actualCurrentOriginalCropSha256"])||r["openConceptRanking"]["physicalIdentityEstablished"]!=false{return Err(invalid());}let alts=r["openConceptRanking"]["sourceConceptAlternatives"].as_array().ok_or_else(invalid)?;if alts.len()>5||alts.iter().any(|a|a["sourceConceptLabelNotVerifiedCurrentObjectIdentity"]!=true||a["sourceSuppliedConceptLabel"].as_str().is_none_or(|v|v.is_empty()||v.len()>128)||!pin(&a["actualNearestOriginalRasterSha256"])||!pin(&a["actualNearestOriginalCropSha256"])){return Err(invalid());}}Ok(())
    }
    fn checked_visual_memory_receipt(v:&Value)->Result<(),String>{let invalid=||"E_EVIDENCE: original visual memory source receipt differs".to_owned();let pin=|v:&Value|v.as_str().is_some_and(|p|p.len()==64&&p.bytes().all(|v|v.is_ascii_hexdigit()));if v["schema"]!="asterion.control.source-visual-memory-evidence/1"||v["externalModel"]!=false||v["sourcePerceptualMemoryNotVerifiedIdentity"]!=true||!pin(&v["sourceMemoryDigest"])||!pin(&v["originalRasterSha256"])||!pin(&v["nativeEncoderSha256"]){return Err(invalid());}let regions=v["sourceRegionReceipts"].as_array().ok_or_else(invalid)?;if regions.is_empty()||regions.len()>20{return Err(invalid());}for(i,r)in regions.iter().enumerate(){if r["regionId"].as_u64()!=Some(i as u64)||!pin(&r["actualOriginalCropSha256"])||!pin(&r["nativeFeatureSha256"]){return Err(invalid());}let b:[f64;4]=serde_json::from_value(r["normalizedBox"].clone()).map_err(|_|invalid())?;if b.iter().any(|v|!v.is_finite()||*v<0.||*v>1.)||b[0]>=b[2]||b[1]>=b[3]{return Err(invalid());}let phrases=r["openSourceContextPhraseHypotheses"].as_array().ok_or_else(invalid)?;if phrases.len()>6||phrases.iter().any(|p|p["sourceAnalogueLanguageNotVerifiedCurrentObservation"]!=true||p["originalSourceRasterSha256"]!=v["originalRasterSha256"]||p["actualCropRasterSha256"]!=r["actualOriginalCropSha256"]){return Err(invalid());}}
        if let Some(discovery)=v.get("actualNativeSourceRegionDiscoveryReceipt"){if !discovery.is_null()&&discovery["actualOriginalSourceRasterSha256"]!=v["originalRasterSha256"]{return Err(invalid());}}let geometry=v["originalSourceRelativeGeometry"].as_array().ok_or_else(invalid)?;if geometry.len()>256||geometry.iter().any(|g|g["physicalDistanceOrIdentityEstablished"]!=false||g["actualCommonRasterSha256"]!=v["originalRasterSha256"]||["firstRegionId","secondRegionId"].iter().any(|f|g[*f].as_u64().is_none_or(|i|i>=regions.len()as u64))){return Err(invalid());}Ok(())}
    fn checked_comparative_visual_meaning(analogy:&Value,old:&Value,current:&Value)->Result<(),String>{let b=&analogy["nativeConditionalComparativeSourceMeaning"];if b.is_null(){return Ok(());}let invalid=||"E_EVIDENCE: original source comparative semantic contrast receipt differs".to_owned();if b["schema"]!="asterion.control.original-source-comparative-semantic-context/1"||b["actualPriorSourceRasterSha256"]!=old["originalRasterSha256"]||b["actualCurrentSourceRasterSha256"]!=current["originalRasterSha256"]||b["comparisonsOfOriginalDerivedCropDescriptorsNotPhysicalOrSemanticWorldTruth"]!=true||b["externalModel"]!=false||!b["nativeCrossModalObjectiveEncoderSha256"].is_null()&&(b["nativeCrossModalObjectiveEncoderSha256"]!=old["nativeEncoderSha256"]||b["nativeCrossModalObjectiveEncoderSha256"]!=current["nativeEncoderSha256"]){return Err(invalid());}let prior=old["sourceRegionReceipts"].as_array().ok_or_else(invalid)?;let now=current["sourceRegionReceipts"].as_array().ok_or_else(invalid)?;let score=|v:&Value|v.is_null()||!b["nativeCrossModalObjectiveEncoderSha256"].is_null()&&v.as_f64().is_some_and(|x|(-1.01..=1.01).contains(&x));let contrast=|v:&Value|v["physicalMaterialOrAppearanceCauseEstablished"]==false&&["actualOwnedCrossModalImageEmbeddingSquaredDistance","actualOwnedPooledVisualFeatureSquaredDistance","actualOriginalDerivedCropColorHistogramSquaredDistance","actualOriginalDerivedCropGradientHistogramSquaredDistance","aggregateNativeDescriptorDistance"].iter().all(|k|v[*k].as_f64().is_some_and(|x|(0.0..=32.0).contains(&x)));
        for (k,source,regs)in [("priorOriginalSourceRegionObjectiveAlignments",old,prior),("currentOriginalSourceRegionObjectiveAlignments",current,now)]{let rows=b[k].as_array().ok_or_else(invalid)?;if rows.len()>12{return Err(invalid());}for r in rows{let actual=r["sourceRegionId"].as_u64().and_then(|i|regs.get(i as usize)).ok_or_else(invalid)?;if r["actualOriginalSourceRasterSha256"]!=source["originalRasterSha256"]||r["actualOriginalSourceCropSha256"]!=actual["actualOriginalCropSha256"]||r["actualNativeFeatureSha256"]!=actual["nativeFeatureSha256"]||r["actualOriginalNormalizedSourceBox"]!=actual["normalizedBox"]||r["sourceObjectiveAlignmentNotVerifiedSceneMeaning"]!=true||!score(&r["uncalibratedNativeCrossModalObjectiveAlignment"]){return Err(invalid());}}}
        let whole=&b["actualWholeSourceDescriptorContrast"];if whole["priorActualOriginalWholeSourceCropSha256"]!=prior[0]["actualOriginalCropSha256"]||whole["currentActualOriginalWholeSourceCropSha256"]!=now[0]["actualOriginalCropSha256"]||whole["wholeSourceContrastNotVerifiedSemanticDifference"]!=true||!contrast(&whole["actualOriginalDerivedWholeSourceDescriptorContrast"])||!score(&whole["priorConditionalObjectiveAlignment"])||!score(&whole["currentConditionalObjectiveAlignment"]){return Err(invalid());}
        let leading=analogy["sourceConstellationAlignments"].as_array().and_then(|a|a.first()).filter(|r|r["state"]=="distinct-leading-source-constellation-hypothesis");if b["distinctLeadingConstellationSupportsConditionalRegionContrast"]!=leading.is_some(){return Err(invalid());}let matched=b["conditionalMatchedRegionSemanticContrastCandidates"].as_array().ok_or_else(invalid)?;let unmatched=b["unmatchedSourceRegionGoalRelevantCandidates"].as_array().ok_or_else(invalid)?;if matched.len()>12||unmatched.len()>12||leading.is_none()&&(!matched.is_empty()||!unmatched.is_empty()){return Err(invalid());}for r in matched{let x=r["priorSourceRegionId"].as_u64().and_then(|i|prior.get(i as usize)).ok_or_else(invalid)?;let y=r["currentSourceRegionId"].as_u64().and_then(|i|now.get(i as usize)).ok_or_else(invalid)?;if r["priorOriginalRasterSha256"]!=old["originalRasterSha256"]||r["currentOriginalRasterSha256"]!=current["originalRasterSha256"]||r["priorActualOriginalSourceCropSha256"]!=x["actualOriginalCropSha256"]||r["currentActualOriginalSourceCropSha256"]!=y["actualOriginalCropSha256"]||r["priorOriginalNormalizedBox"]!=x["normalizedBox"]||r["currentOriginalNormalizedBox"]!=y["normalizedBox"]||r["physicalIdentityOrVerifiedSemanticChangeEstablished"]!=false||!contrast(&r["actualOriginalDerivedCropDescriptorContrast"])||!score(&r["priorConditionalObjectiveAlignment"])||!score(&r["currentConditionalObjectiveAlignment"])||leading.and_then(|a|a["matchedRegionHypotheses"].as_array()).is_none_or(|v|!v.contains(&r["actualRegionalCorrespondenceHypothesisWitness"])){return Err(invalid());}}
        for r in unmatched{let(source,regions)=if r["originalSourceSide"]=="prior-original-source-only"{(old,prior)}else if r["originalSourceSide"]=="current-original-source-only"{(current,now)}else{return Err(invalid());};let x=r["sourceRegionId"].as_u64().and_then(|i|regions.get(i as usize)).ok_or_else(invalid)?;if r["actualOriginalRasterSha256"]!=source["originalRasterSha256"]||r["actualOriginalSourceCropSha256"]!=x["actualOriginalCropSha256"]||r["actualOriginalNormalizedBox"]!=x["normalizedBox"]||r["actualAdditionRemovalOrPhysicalAbsenceEstablished"]!=false||r["noQualifiedSourceRegionCounterpartInLeadingConstellation"]!=true||!score(&r["conditionalObjectiveAlignment"]){return Err(invalid());}}Ok(())}
    fn visual_source_memory_provenance(&self)->Result<(),String>{let facts=self.facts.iter().filter(|f|matches!(f.atom.predicate.as_str(),"image_native_visual_source_memory"|"image_native_visual_memory_analogy")).collect::<Vec<_>>();let source=self.source_root.starts_with("reviewed-visual-source-memory:")||self.source_root.starts_with("reviewed-visual-memory-analogy:");if !source&&facts.is_empty(){return Ok(());}let invalid=||"E_EVIDENCE: original native visual memory source binding or analogy authority changed".to_owned();let b:Value=serde_json::from_str(&self.text).map_err(|_|invalid())?;let pin=|v:&Value|v.as_str().is_some_and(|s|s.len()==64&&s.bytes().all(|b|b.is_ascii_hexdigit()));let analogy=b["schema"]=="asterion.control.original-visual-source-memory-analogy/1";let prefix=if analogy{"reviewed-visual-memory-analogy"}else{"reviewed-visual-source-memory"};if self.kind!="local-image-measurement"||facts.len()!=1||self.facts.len()!=1||!self.rules.is_empty()||self.source_revision!=self.source_sha256||self.source_root!=format!("{prefix}:{}",self.source_revision)||asterion_store::persistence::hash(self.text.as_bytes())!=self.source_revision{return Err(invalid());}let f=facts[0];if f.epistemic!=Epistemic::Hypothesis||f.atom.negative||f.id!=format!("{}:fact",self.source_root)||!exact_reviewed_source_pair(&f.atom.arguments,&self.source_root,&b)||f.atom.predicate!=if analogy{"image_native_visual_memory_analogy"}else{"image_native_visual_source_memory"}{return Err(invalid());}if !analogy{return Self::checked_visual_memory_receipt(&b);}if b["physicalIdentityOrPriorWorldTruthTransferred"]!=false||b["newCaptureOrExternalExecutionAuthorized"]!=false||b["externalModel"]!=false{return Err(invalid());}let current=&b["currentSourceEvidence"];Self::checked_visual_memory_receipt(current)?;let prior=b["priorAuthorizedCandidateMemoryAnalogies"].as_array().ok_or_else(invalid)?;if prior.len()>12{return Err(invalid());}for a in prior{if a["newSourcePhysicalIdentityOrCausalAnalogyEstablished"]!=false||a["sourceMemoryAnalogyEstablishedAsHypothesisOnly"]!=true||a["currentSourceRasterSha256"]!=current["originalRasterSha256"]||a["currentSourceMemoryDigest"]!=current["sourceMemoryDigest"]{return Err(invalid());}let old=&a["priorSourceEvidence"];Self::checked_visual_memory_receipt(old)?;if old["sourceMemoryDigest"]!=a["priorSourceMemoryDigest"]||old["nativeEncoderSha256"]!=current["nativeEncoderSha256"]||old["originalRasterSha256"]==current["originalRasterSha256"]{return Err(invalid());}let prior_regions=old["sourceRegionReceipts"].as_array().unwrap();let current_regions=current["sourceRegionReceipts"].as_array().unwrap();Self::checked_comparative_visual_meaning(a,old,current)?;if let Some(t)=a.get("conditionalVisualObjectiveTransfer"){if t["designEditOrExecutionAuthorized"]!=false||t["referenceGeometryNotActualCurrentState"]!=true||t["sourceReferenceTransferRequiresExplicitOriginalObjective"]!=true{return Err(invalid());}let changes=t["candidateCurrentGeometryAdjustments"].as_array().ok_or_else(invalid)?;if changes.len()>20||changes.iter().any(|r|r["actualDesignEditOrPhysicalActionAuthorized"]!=false||r["semanticRoleIdentityEstablished"]!=false||r["actualCurrentOriginalRasterSha256"]!=current["originalRasterSha256"]||r["priorActualOriginalRasterSha256"]!=old["originalRasterSha256"]||r["currentSourceRegionId"].as_u64().is_none_or(|n|n>=current_regions.len()as u64)||r["priorSourceRegionId"].as_u64().is_none_or(|n|n>=prior_regions.len()as u64)){return Err(invalid());}}let alignments=a["sourceConstellationAlignments"].as_array().ok_or_else(invalid)?;if alignments.len()>4{return Err(invalid());}for h in alignments{if h["sharedPhysicalSceneOrObjectsEstablished"]!=false{return Err(invalid());}let pairs=h["matchedRegionHypotheses"].as_array().ok_or_else(invalid)?;if pairs.len()<3||pairs.len()>20{return Err(invalid());}let mut old_ids=BTreeSet::new();let mut new_ids=BTreeSet::new();for p in pairs{let i=p["priorRegionId"].as_u64().ok_or_else(invalid)? as usize;let j=p["currentRegionId"].as_u64().ok_or_else(invalid)? as usize;let o=prior_regions.get(i).ok_or_else(invalid)?;let n=current_regions.get(j).ok_or_else(invalid)?;if !old_ids.insert(i)||!new_ids.insert(j)||p["conditionalAnalogueNotPhysicalIdentity"]!=true||p["priorOriginalRasterSha256"]!=old["originalRasterSha256"]||p["currentOriginalRasterSha256"]!=current["originalRasterSha256"]||p["priorActualCropSha256"]!=o["actualOriginalCropSha256"]||p["currentActualCropSha256"]!=n["actualOriginalCropSha256"]||p["priorNativeFeatureSha256"]!=o["nativeFeatureSha256"]||p["currentNativeFeatureSha256"]!=n["nativeFeatureSha256"]{return Err(invalid());}}let relations=h["conditionalSpatialAnalogyRelations"].as_array().ok_or_else(invalid)?;if relations.len()>32||relations.iter().any(|r|r["conditionalSpatialAnalogyNotSharedPhysicalSystem"]!=true||r["priorRegionIds"].as_array().is_none_or(|v|v.len()!=2||v.iter().any(|i|i.as_u64().is_none_or(|i|!old_ids.contains(&(i as usize)))))||r["currentRegionIds"].as_array().is_none_or(|v|v.len()!=2||v.iter().any(|i|i.as_u64().is_none_or(|i|!new_ids.contains(&(i as usize)))))){return Err(invalid());}}}Ok(())}
    fn source_objective_projection_provenance(&self)->Result<(),String>{let facts=self.facts.iter().filter(|f|matches!(f.atom.predicate.as_str(),"image_original_source_document_layout"|"image_native_source_objective_relevance")).collect::<Vec<_>>();if facts.is_empty(){return Ok(());}let invalid=||"E_EVIDENCE: original visual objective observer projection differs".to_owned();let b:Value=serde_json::from_str(&self.text).map_err(|_|invalid())?;let pin=|v:&Value|v.as_str().is_some_and(|p|p.len()==64&&p.bytes().all(|v|v.is_ascii_hexdigit()));if self.kind!="local-image-measurement"||facts.len()!=1||self.facts.len()!=1||!self.rules.is_empty()||self.source_revision!=self.source_sha256||asterion_store::persistence::hash(self.text.as_bytes())!=self.source_revision{return Err(invalid());}let f=facts[0];if f.epistemic!=Epistemic::Hypothesis||f.atom.negative||f.id!=format!("{}:source:fact",self.source_root)||!exact_reviewed_source_pair(&f.atom.arguments,&self.source_root,&b){return Err(invalid());}
        if f.atom.predicate=="image_original_source_document_layout"{if self.source_root!=format!("reviewed-original-document-layout:{}",self.source_revision)||b["schema"]!="asterion.control.source-layout-composition/1"||b["allSourceUnderstandingEstablished"]!=false||b["textObservedFromOriginalLayerNotBlindOCR"]!=true||b["documentRecallsOrActionsAuthorized"]!=false||!pin(&b["originalDocumentSha256"]){return Err(invalid());}let pages=b["projectedPages"].as_array().ok_or_else(invalid)?;if pages.is_empty()||pages.len()>120||pages.iter().any(|p|p["page"].as_u64().is_none()||!pin(&p["originalRasterSha256"])||!pin(&p["originalTextGeometrySha256"])||p["tableCandidates"].as_array().is_none()||p["numberedDiagramCandidates"].as_array().is_none()){return Err(invalid());}}
        else{if self.source_root!=format!("reviewed-image:{}",self.source_revision)||b["schema"]!="asterion.control.native-objective-visual-relevance/1"||b["currentSceneTruthEstablished"]!=false||b["causalMeaningEstablished"]!=false||b["relativeScoresCalibrated"]!=false||!pin(&b["originalRasterSha256"]){return Err(invalid());}if (b.get("actualOriginalSourceRasterExtent").is_some()||b.get("actualOriginalSourceCoordinateIdentity").is_some())&&!control_perception_core::vision::exact_original_relevance_projection(&b){return Err(invalid());}let regions=b["rankedRegionEvidence"].as_array().ok_or_else(invalid)?;let pairs=b["rankedPairContextEvidence"].as_array().ok_or_else(invalid)?;if regions.len()>64||pairs.len()>64||regions.iter().any(|v|!pin(&v["actualCropSha256"])||!pin(&v["counterfactualRasterSha256"]))||pairs.iter().any(|v|v["relationEstablished"]!=false||!pin(&v["jointCropSha256"])){return Err(invalid());}}Ok(())}
    fn document_visual_panel_provenance(&self)->Result<(),String>{let facts=self.facts.iter().filter(|f|f.atom.predicate=="image_original_document_visual_panels").collect::<Vec<_>>();let source=self.source_root.starts_with("reviewed-document-visual-panels:");if !source&&facts.is_empty(){return Ok(());}let invalid=||"E_EVIDENCE: original document multimodal panel source receipt differs".to_owned();let b:Value=serde_json::from_str(&self.text).map_err(|_|invalid())?;let pin=|v:&Value|v.as_str().is_some_and(|s|s.len()==64&&s.bytes().all(|b|b.is_ascii_hexdigit()));if self.kind!="local-image-measurement"||facts.len()!=1||self.facts.len()!=1||!self.rules.is_empty()||b["schema"]!="asterion.control.original-document-multimodal-panel-context/1"||b["sourceFigureOrCaptionMeaningEstablished"]!=false||b["sourceColorNotInferredFromGrayscale"]!=true||b["sourceDocumentExecutionAuthority"]!=false||!pin(&b["originalDocumentSha256"])||self.source_revision!=self.source_sha256||self.source_root!=format!("reviewed-document-visual-panels:{}",self.source_revision)||asterion_store::persistence::hash(self.text.as_bytes())!=self.source_revision{return Err(invalid());}let f=facts[0];if f.epistemic!=Epistemic::Hypothesis||f.atom.negative||f.id!=format!("{}:context:fact",self.source_root)||!exact_reviewed_source_pair(&f.atom.arguments,&self.source_root,&b){return Err(invalid());}let pages=b["actualProjectedPages"].as_array().ok_or_else(invalid)?;if pages.len()>24{return Err(invalid());}let mut count=0;let mut seen=BTreeSet::new();for p in pages{if p["page"].as_u64().is_none_or(|n|!seen.insert(n))||!pin(&p["originalPageRasterSha256"])||!pin(&p["originalTextGeometrySha256"])||p["originalTextLayerNotBlindOCR"]!=true||p["monochromeSourceNoColorInference"]!=true{return Err(invalid());}let panels=p["sourceVisualPanelCandidates"].as_array().ok_or_else(invalid)?;count+=panels.len();if count>16{return Err(invalid());}for r in panels{if r["actualOriginalPageRasterSha256"]!=p["originalPageRasterSha256"]||!pin(&r["actualMonochromeExpandedCropSha256"])||r["verifiedFigureExtentOrCaptionIdentityEstablished"]!=false||r["originalGrayscaleNoColorInference"]!=true{return Err(invalid());}let a:[f64;4]=serde_json::from_value(r["normalizedSourcePanelBox"].clone()).map_err(|_|invalid())?;if a.iter().any(|v|!v.is_finite()||*v<0.||*v>1.)||a[0]>=a[2]||a[1]>=a[3]{return Err(invalid());}let labels=r["candidateNearbyOriginalTextAssociations"].as_array().ok_or_else(invalid)?;if labels.len()>10||labels.iter().any(|l|l["captionIdentityOrSemanticRelationEstablished"]!=false||l["exactOriginalText"].as_str().is_none()||l["originalTextLineIndex"].as_u64().is_none()){return Err(invalid());}let context=&r["openVocabularyMonochromeSourceContext"];if context["state"]!="open-vocabulary-context-resource-unavailable"{Self::checked_visual_language_context(context,|ordinal,stamp|ordinal==&p["page"]&&stamp==&p["originalPageRasterSha256"])?;let views=context["sourceViewReceipts"].as_array().ok_or_else(invalid)?;if views.len()!=1||views[0]["actualCropRasterSha256"]!=r["actualMonochromeExpandedCropSha256"]{return Err(invalid());}}let plot=&r["candidateOriginalSourcePlotGeometry"];if !plot.is_null(){if let Some(paths)=plot["conditionalSourcePlotPathHypotheses"].as_array(){if paths.len()>8||paths.iter().any(|x|x["seriesIdentityAndExactValuesEstablished"]!=false){return Err(invalid());}}}}}let graph=&b["nativeOriginalDocumentFigureReferenceGraph"];if !graph.is_null(){if graph["schema"]!="asterion.control.original-document-figure-reference-graph/1"||graph["uninspectedOrRepeatedReferencesNotInterpretedAsAbsence"]!=true||graph["physicalOrDocumentClaimTruthEstablished"]!=false||graph["externalModel"]!=false{return Err(invalid());}let source_pages=graph["actualSuppliedOriginalTextPageReceipts"].as_array().ok_or_else(invalid)?;let mentions=graph["actualBoundedReferenceMentionReceipts"].as_array().ok_or_else(invalid)?;if source_pages.len()>72||mentions.len()>360||graph["actualDetectedOriginalReferenceMentionCount"].as_u64().is_none_or(|n|n<mentions.len()as u64){return Err(invalid());}let mut pins=BTreeMap::new();for r in source_pages{let n=r["page"].as_u64().ok_or_else(invalid)?;if !pin(&r["originalTextGeometrySha256"])||(!pin(&r["declaredOriginalPageRasterSha256"])&&!(r["declaredOriginalPageRasterSha256"].is_null()&&r["actualSourceTextLayerObservationOnly"]==true&&r["originalRasterIndependentlyInspected"]==false))||pins.insert(n,r).is_some(){return Err(invalid());}if r["originalRasterIndependentlyInspected"]==true&&pages.iter().find(|p|p["page"].as_u64()==Some(n)).is_none_or(|p|p["originalTextGeometrySha256"]!=r["originalTextGeometrySha256"]||p["originalPageRasterSha256"]!=r["declaredOriginalPageRasterSha256"]){return Err(invalid());}}
        for(i,r)in mentions.iter().enumerate(){let n=r["actualReferencePage"].as_u64().ok_or_else(invalid)?;let source=pins.get(&n).ok_or_else(invalid)?;let text=r["exactOriginalTextLine"].as_str().ok_or_else(invalid)?;let span:[usize;2]=serde_json::from_value(r["exactOriginalReferenceUtf8ByteSpan"].clone()).map_err(|_|invalid())?;if r["sourceReferenceMentionId"].as_u64()!=Some(i as u64)||r["actualOriginalTextGeometrySha256"]!=source["originalTextGeometrySha256"]||!pin(&r["actualOriginalTextLineRecordSha256"])||r["verifiedFigureIdentityOrDocumentClaimTruthEstablished"]!=false||span[0]>=span[1]||text.get(span[0]..span[1]).is_none_or(|s|r["exactOriginalReferenceText"]!=s){return Err(invalid());}let targets=r["conditionalOriginalVisualTargetCandidates"].as_array().ok_or_else(invalid)?;if targets.len()>6{return Err(invalid());}for t in targets{let p=pages.iter().find(|p|p["page"]==t["actualTargetPage"]).ok_or_else(invalid)?;let panel=p["sourceVisualPanelCandidates"].as_array().into_iter().flatten().find(|p|p["sourcePanelCandidateId"]==t["actualTargetPanelCandidateId"]).ok_or_else(invalid)?;if t["verifiedTargetFigureIdentityEstablished"]!=false||t["actualTargetOriginalRasterSha256"]!=p["originalPageRasterSha256"]||t["actualTargetMonochromeCropSha256"]!=panel["actualMonochromeExpandedCropSha256"]||panel["candidateNearbyOriginalTextAssociations"].as_array().into_iter().flatten().find(|v|v["originalTextLineIndex"]==t["actualTargetOriginalTextLineIndex"]).is_none_or(|v|v["exactOriginalText"]!=t["exactOriginalTargetCaptionCandidate"]){return Err(invalid());}}}}Ok(())}
    fn highres_projected_video_provenance(&self)->Result<(),String>{let facts=self.facts.iter().filter(|f|f.atom.predicate=="recording_highres_projected_scene_context").collect::<Vec<_>>();let source=self.source_root.starts_with("reviewed-highres-projected-video:");if !source&&facts.is_empty(){return Ok(());}let invalid=||"E_EVIDENCE: original high-resolution video/derived tracking source binding changed".to_owned();let b:Value=serde_json::from_str(&self.text).map_err(|_|invalid())?;let pin=|v:&Value|v.as_str().is_some_and(|s|s.len()==64&&s.bytes().all(|b|b.is_ascii_hexdigit()));if self.kind!="local-video-measurement"||facts.len()!=1||self.facts.len()!=1||!self.rules.is_empty()||b["schema"]!="asterion.control.original-highres-projected-video-semantics/1"||b["physicalIdentityOrIntentEstablished"]!=false||b["derivedGeometryNotOriginalHighResolutionPixelTracking"]!=true||b["originalHighResolutionCropSemanticsNotConfirmedObjectIdentity"]!=true||b["newCaptureOrExecutionAuthorized"]!=false||self.source_revision!=self.source_sha256||self.source_root!=format!("reviewed-highres-projected-video:{}",self.source_revision)||asterion_store::persistence::hash(self.text.as_bytes())!=self.source_revision{return Err(invalid());}let f=facts[0];if f.epistemic!=Epistemic::Hypothesis||f.atom.negative||f.id!=format!("{}:source:fact",self.source_root)||!exact_reviewed_source_pair(&f.atom.arguments,&self.source_root,&b){return Err(invalid());}
        let mapping=b["actualOriginalToDerivedSourceFrameProjections"].as_array().ok_or_else(invalid)?;if !(4..=144).contains(&mapping.len())||mapping.iter().any(|r|r["sourceOrdinal"].as_u64().is_none()||!pin(&r["actualOriginalHighResolutionRasterSha256"])||!pin(&r["derivedBoundedTrackingRasterSha256"])||r["derivedProjectionNotOriginalHighResolutionPixelField"]!=true)||mapping.windows(2).any(|p|p[0]["sourceOrdinal"].as_u64()>=p[1]["sourceOrdinal"].as_u64()){return Err(invalid());}let matched=|ordinal:&Value,original:&Value,derived:&Value|mapping.iter().any(|r|&r["sourceOrdinal"]==ordinal&&&r["actualOriginalHighResolutionRasterSha256"]==original&&&r["derivedBoundedTrackingRasterSha256"]==derived);let derived=|ordinal:&Value,stamp:&Value|mapping.iter().any(|r|&r["sourceOrdinal"]==ordinal&&&r["derivedBoundedTrackingRasterSha256"]==stamp);let original=|ordinal:&Value,stamp:&Value|mapping.iter().any(|r|&r["sourceOrdinal"]==ordinal&&&r["actualOriginalHighResolutionRasterSha256"]==stamp);
        let epochs=b["nativeDerivedTrackingEpochs"].as_array().ok_or_else(invalid)?;if epochs.len()>6{return Err(invalid());}for(i,e)in epochs.iter().enumerate(){if e["epochId"].as_u64()!=Some(i as u64){return Err(invalid());}let n=&e["derivedNativeTemporalNarrative"];if n.is_null(){continue;}if n["schema"]!="asterion.control.original-source-temporal-narrative/1"||n["physicalWorldOrIntentEstablished"]!=false||n["actualSourceFramePins"].as_array().is_none_or(|v|v.iter().any(|r|!derived(&r["ordinal"],&r["rasterSha256"])))||!pin(&e["derivedSourceSemanticCandidateReceiptDigest"]){return Err(invalid());}Self::checked_event_dependency_context(n)?;}
        let roles=b["actualOriginalHighResolutionRoleSemantics"].as_array().ok_or_else(invalid)?;if roles.len()>64{return Err(invalid());}let mut count=0;for r in roles{if r["derivedEpochId"].as_u64().is_none_or(|i|i>=epochs.len()as u64)||r["derivedRoleId"].as_u64().is_none()||r["originalHighResolutionSemanticIdentityEstablished"]!=false{return Err(invalid());}let views=r["actualOriginalHighResolutionSourceRoleViewReceipts"].as_array().ok_or_else(invalid)?;count+=views.len();if views.len()>12||views.iter().any(|v|!matched(&v["originalOrdinal"],&v["actualOriginalHighResolutionRasterSha256"],&v["derivedTrackingRasterSha256"])||!pin(&v["derivedTrackOrInitialProposalDigest"])||!pin(&v["actualOriginalHighResolutionCropSha256"])||!pin(&v["actualNativeRankerDigest"])||!pin(&v["actualNativeRankReceiptDigest"])||v["physicalIdentityOrObjectExtentEstablished"]!=false){return Err(invalid());}let labels=r["repeatedOriginalHighResolutionClassHypotheses"].as_array().ok_or_else(invalid)?;if labels.len()>6||labels.iter().any(|v|v["conditionalSourceClassLabelOnly"]!=true||v["actualDistinctOriginalHighResolutionFramePins"].as_array().is_none_or(|p|p.len()<2||p.iter().any(|stamp|!views.iter().any(|r|r["actualOriginalHighResolutionRasterSha256"]==*stamp)))){return Err(invalid());}}if count>64||b["actualOriginalHighResolutionRoleReinspectionCount"].as_u64()!=Some(count as u64){return Err(invalid());}
        let structure_continuity=&b["actualDirectOriginalResolutionRoleStructureContinuity"];let structure_present=!structure_continuity.is_null();for r in roles{for v in r["actualOriginalHighResolutionSourceRoleViewReceipts"].as_array().into_iter().flatten(){let structure=&v["actualDirectOriginalResolutionRegionStructure"];if structure.is_null(){if structure_present{return Err(invalid());}continue;}if !structure_present||structure["actualSourcePixelCoordinateAuthority"]!="actual-original-high-resolution-raster"||structure["actualSourceRasterSha256"]!=v["actualOriginalHighResolutionRasterSha256"]||structure["sampleProjection"]["actualOriginalRasterIdentityProjection"]!=true{return Err(invalid());}let source=mapping.iter().find(|m|m["sourceOrdinal"]==v["originalOrdinal"]&&m["actualOriginalHighResolutionRasterSha256"]==v["actualOriginalHighResolutionRasterSha256"]).ok_or_else(invalid)?;if structure["actualSourceRasterExtent"]!=source["actualOriginalRasterExtent"]||structure["sampleProjection"]["originalWidth"]!=source["actualOriginalRasterExtent"][0]||structure["sampleProjection"]["originalHeight"]!=source["actualOriginalRasterExtent"][1]{return Err(invalid());}let rows=super::source_static_object_structure::validated(structure).ok_or_else(invalid)?;if rows.len()!=1||rows[0]["actualNativeSourceRegionId"]!=r["derivedRoleId"]||rows[0]["actualRequestedSourceRegionBox"]!=v["normalizedSourceBoxFromConditionalDerivedGeometry"]{return Err(invalid());}}}if structure_present{let cancel=std::sync::atomic::AtomicBool::new(false);let reconstructed=match structure_continuity["schema"].as_str(){Some("asterion.control.direct-original-highres-role-structure-continuity/1")=>control_perception_core::source_native_region_correspondence::legacy_continuity(roles,&cancel),Some("asterion.control.direct-original-highres-role-structure-continuity/2")=>control_perception_core::source_native_region_correspondence::continuity(roles,&cancel),_=>return Err(invalid())}.map_err(|_|invalid())?;if reconstructed!=*structure_continuity||reconstructed["actualDirectOriginalRoleViewCount"].as_u64()!=Some(count as u64){return Err(invalid());}}
        let contexts=b["actualOriginalHighResolutionOpenEventContexts"].as_array().ok_or_else(invalid)?;if contexts.len()>3{return Err(invalid());}for x in contexts{if x["state"]=="originalHighResolutionContextResourceUnavailable"{continue;}if x["derivedEpochId"].as_u64().is_none_or(|i|i>=epochs.len()as u64)||x["originalSourcePhraseHypothesesNotTemporalActionVerification"]!=true{return Err(invalid());}Self::checked_visual_language_context(&x["actualOriginalHighResolutionSourceContext"],original)?;}Ok(())}
    fn audiovisual_source_context_provenance(&self)->Result<(),String>{let facts=self.facts.iter().filter(|f|f.atom.predicate=="recording_native_audiovisual_source_context").collect::<Vec<_>>();let source=self.source_root.starts_with("reviewed-audiovisual-source-context:");if !source&&facts.is_empty(){return Ok(());}let invalid=||"E_EVIDENCE: original audiovisual source event or clock receipt differs".to_owned();let b:Value=serde_json::from_str(&self.text).map_err(|_|invalid())?;let pin=|v:&Value|v.as_str().is_some_and(|s|s.len()==64&&s.bytes().all(|b|b.is_ascii_hexdigit()));if self.kind!="local-video-measurement"||facts.len()!=1||self.facts.len()!=1||!self.rules.is_empty()||b["schema"]!="asterion.control.original-multimodal-source-event-context/1"||b["causationSpeechIdentityOrIntentEstablished"]!=false||b["independentNativeSpeechTextNotSuppliedOrInvented"]!=true||b["audioOrMelodyReconstructionPerformed"]!=false||b["newCaptureOrExternalExecutionAuthorized"]!=false||self.source_revision!=self.source_sha256||self.source_root!=format!("reviewed-audiovisual-source-context:{}",self.source_revision)||asterion_store::persistence::hash(self.text.as_bytes())!=self.source_revision{return Err(invalid());}let f=facts[0];if f.epistemic!=Epistemic::Hypothesis||f.atom.negative||f.id!=format!("{}:source:fact",self.source_root)||!exact_reviewed_source_pair(&f.atom.arguments,&self.source_root,&b){return Err(invalid());}
        let clock=&b["actualSourceTimelineReceipt"];if b["sourceTimelineReceiptSha256"]!=asterion_store::persistence::hash(&serde_json::to_vec(clock).map_err(|_|invalid())?)||!pin(&clock["originalAudioPcm16Sha256"]){return Err(invalid());}let timeline=clock["originalVisualPresentationSampleReceipts"].as_array().ok_or_else(invalid)?;if timeline.len()>144||timeline.iter().any(|r|!pin(&r["actualOriginalRasterSha256"])||r["ordinal"].as_u64().is_none()||r["sourcePresentationTimeUs"].as_i64().is_none())||timeline.windows(2).any(|p|p[0]["ordinal"].as_u64()>=p[1]["ordinal"].as_u64()||p[0]["sourcePresentationTimeUs"].as_i64()>=p[1]["sourcePresentationTimeUs"].as_i64()){return Err(invalid());}
        let acoustic=&b["actualOriginalCoarseAcousticEvidence"];if acoustic["schema"]!="asterion.control.original-pcm-coarse-acoustic-events/1"||acoustic["actualOriginalPcm16Sha256"]!=clock["originalAudioPcm16Sha256"]||acoustic["originalSampleRateHz"]!=clock["sourceAudioSampleRateHz"]||acoustic["actualOriginalSampleFrameCount"]!=clock["sourceAudioSampleFrameCount"]||acoustic["noAudioOrMelodyReconstruction"]!=true||acoustic["spokenWordsSpeakerIdentityOrSourceTypeEstablished"]!=false{return Err(invalid());}if !super::source_auditory_scene_admission::validated(acoustic){return Err(invalid());}let count=acoustic["actualOriginalSampleFrameCount"].as_u64().ok_or_else(invalid)?;let sounds=acoustic["coarseAcousticEventHypotheses"].as_array().ok_or_else(invalid)?;if sounds.len()>160||sounds.iter().enumerate().any(|(i,a)|a["acousticEventId"].as_u64()!=Some(i as u64)||!pin(&a["sourceSampleRangePcmSha256"])||a["acousticSourceTypeOrSpeechMeaningEstablished"]!=false||a["actualOriginalSampleRange"].as_array().is_none_or(|v|v.len()!=2||v[0].as_u64().is_none()||v[1].as_u64().is_none_or(|n|n>count)||v[0].as_u64()>=v[1].as_u64())){return Err(invalid());}
        let visual=b["actualSourceVisualEventIntervalReceipts"].as_array().ok_or_else(invalid)?;let relations=b["conditionalAudiovisualTimingRelationships"].as_array().ok_or_else(invalid)?;if visual.len()>160||relations.len()>384||b["sourcePresentationClockUsable"]!=true&&(!visual.is_empty()||!relations.is_empty()){return Err(invalid());}for v in visual{if v["visualIntentOrIdentityEstablished"]!=false||!pin(&v["nativeVisualEventReceiptDigest"])||!timeline.iter().any(|r|r["ordinal"]==v["sourceFirstOrdinal"]&&r["actualOriginalRasterSha256"]==v["actualFirstOriginalVisualRasterSha256"])||!timeline.iter().any(|r|r["ordinal"]==v["sourceLastOrdinal"]&&r["actualOriginalRasterSha256"]==v["actualLastOriginalVisualRasterSha256"]){return Err(invalid());}}for r in relations{if r["causationOrSpeechSourceIdentityEstablished"]!=false||r["acousticEventId"].as_u64().is_none_or(|i|sounds.get(i as usize).is_none_or(|a|a["sourceSampleRangePcmSha256"]!=r["actualAudioSourceSampleRangeSha256"]))||!visual.iter().any(|v|v["nativeVisualEpochId"]==r["nativeVisualEpochId"]&&v["nativeVisualEventId"]==r["nativeVisualEventId"]&&v["nativeVisualEventReceiptDigest"]==r["nativeVisualEventReceiptDigest"]){return Err(invalid());}}let patterns=b["recurringConditionalAudiovisualPatterns"].as_array().ok_or_else(invalid)?;if patterns.len()>48||patterns.iter().any(|p|p["temporalCoOccurrenceNotCausalMeaning"]!=true||p["distinctSourceEventPairReceipts"].as_array().is_none_or(|v|v.len()<2||v.iter().any(|r|!relations.contains(r)))){return Err(invalid());}Ok(())}
    fn elysium_foreground_conversation_provenance(&self)->Result<(),String>{
        let rows=self.facts.iter().filter(|f|f.atom.predicate=="elysium_actual_owner_opened_foreground_conversation").collect::<Vec<_>>();if rows.is_empty(){return Ok(());}
        let invalid=||"E_EVIDENCE: exact owner-opened foreground no-screen dialogue source differs".to_owned();let b:Value=serde_json::from_str(&self.text).map_err(|_|invalid())?;
        if self.kind!="typed-observation"||rows.len()!=1||self.facts.len()!=1||!self.rules.is_empty()||self.source_root!=format!("reviewed-elysium-presence:{}",self.source_revision)||self.source_revision!=self.source_sha256||asterion_store::persistence::hash(self.text.as_bytes())!=self.source_revision||b["schema"]!="asterion.control.elysium-owner-opened-foreground-conversation/1"||!b["actualForegroundConversation"].as_str().is_some_and(|v|v.starts_with("elysium-screen:")&&v.len()==51)||b["actualForegroundConversationOpenedElapsedMs"].as_u64().is_none()||b["actualOwnerOpenedForegroundConversation"]!=true||b["actualVisualObservationSelected"]!=false||b["newMicrophoneOrScreenCaptureAuthorized"]!=false||b["durableConversationRetentionAuthorized"]!=false||b["externalEffectsAuthorized"]!=false{return Err(invalid());}
        let f=rows[0];if f.atom.negative||f.epistemic!=Epistemic::Observed||f.id!=format!("{}:source:fact",self.source_root)||f.sources.as_slice()!=[self.source_root.as_str()]||!exact_reviewed_source_pair(&f.atom.arguments,&self.source_root,&b){return Err(invalid());}Ok(())
    }
    fn elysium_visual_attachment_provenance(&self)->Result<(),String>{
        let rows=self.facts.iter().filter(|f|f.atom.predicate=="elysium_actual_owner_attached_reviewed_screen_source").collect::<Vec<_>>();if rows.is_empty(){return Ok(());}
        let invalid=||"E_EVIDENCE: exact owner-selected existing foreground screen attachment differs".to_owned();let b:Value=serde_json::from_str(&self.text).map_err(|_|invalid())?;
        let root=|v:&Value,p:&str|v.as_str().and_then(|x|x.strip_prefix(p)).is_some_and(|v|v.len()==64&&v.bytes().all(|b|b.is_ascii_hexdigit()));
        if self.kind!="typed-observation"||rows.len()!=1||self.facts.len()!=1||!self.rules.is_empty()||self.source_root!=format!("reviewed-elysium-presence:{}",self.source_revision)||self.source_revision!=self.source_sha256||asterion_store::persistence::hash(self.text.as_bytes())!=self.source_revision||b["schema"]!="asterion.control.elysium-foreground-visual-attachment/1"||!root(&b["actualForegroundConversationSourceRoot"],"reviewed-elysium-presence:")||!root(&b["actualReviewedFrozenOriginalRasterRoot"],"reviewed-image:")||!b["actualForegroundConversation"].as_str().is_some_and(|v|v.starts_with("elysium-screen:")&&v.len()==51)||b["actualFrozenPreviewElapsedMs"].as_u64().is_none()||b["actualCaptureGeneration"].as_u64().is_none()||["actualNativeWidth","actualNativeHeight"].iter().any(|k|b[*k].as_u64().is_none_or(|v|v==0))||b["actualOwnerExplicitlySelectedExistingScreenPreview"]!=true||b["actualExistingCaptureConsentRevalidated"]!=true||b["newCaptureOrExternalExecutionAuthorized"]!=false||b["durableVisualOrConversationRetentionAuthorized"]!=false{return Err(invalid());}
        let f=rows[0];if f.atom.negative||f.epistemic!=Epistemic::Observed||f.id!=format!("{}:source:fact",self.source_root)||f.sources.as_slice()!=[self.source_root.as_str()]||!exact_reviewed_source_pair(&f.atom.arguments,&self.source_root,&b){return Err(invalid());}Ok(())
    }
    fn elysium_camera_photo_provenance(&self)->Result<(),String>{
        let rows=self.facts.iter().filter(|f|f.atom.predicate=="elysium_actual_owner_attached_reviewed_camera_photo").collect::<Vec<_>>();
        if rows.is_empty(){return if self.source_root.starts_with("reviewed-elysium-camera:"){Err("E_EVIDENCE: missing reviewed camera receipt".into())}else{Ok(())};}
        let invalid=||"E_EVIDENCE: exact owner-reviewed foreground camera photo differs".to_owned();
        let b:Value=serde_json::from_str(&self.text).map_err(|_|invalid())?;
        let pin=|v:&Value|v.as_str().is_some_and(|x|x.len()==64&&x.bytes().all(|c|c.is_ascii_hexdigit()));
        let elapsed=["actualOwnerRequestElapsedMs","actualCameraLaunchElapsedMs","actualCameraResultElapsedMs","actualOwnerReviewElapsedMs","actualSealedImageAnalyzedElapsedMs"].iter().map(|k|b[*k].as_u64()).collect::<Option<Vec<_>>>().ok_or_else(invalid)?;
        if self.kind!="typed-observation"||rows.len()!=1||self.facts.len()!=1||!self.rules.is_empty()||self.source_root!=format!("reviewed-elysium-camera:{}",self.source_revision)||self.source_revision!=self.source_sha256||asterion_store::persistence::hash(self.text.as_bytes())!=self.source_revision||!matches!(b["schema"].as_str(),Some("asterion.control.elysium-foreground-camera-photo/1"|"asterion.control.elysium-foreground-camera-photo/2"))||!pin(&b["actualEncodedCameraOutputSha256"])||!pin(&b["actualDecodedRasterSha256"])||!pin(&b["actualOwnerCameraRequestSha256"])||b["actualReviewedCameraRasterRoot"]!=format!("reviewed-image:{}",b["actualDecodedRasterSha256"].as_str().ok_or_else(invalid)?)||elapsed.windows(2).any(|p|p[0]>p[1])||
            ["actualOriginalWidth","actualOriginalHeight","actualSampledWidth","actualSampledHeight"].iter().any(|k|b[*k].as_u64().is_none_or(|v|v==0))||
            ["actualCameraPermissionRevalidated","actualExternalCameraResultAccepted","actualOwnerExplicitPhotoReview"].iter().any(|k|b[*k]!=true)||
            ["actualExactShutterTimeEstablished","rawPhotoRetained","newCaptureOrExternalExecutionAuthorized","durableSensorRetentionAuthorized","externalEffectsAuthorized"].iter().any(|k|b[*k]!=false){return Err(invalid());}
        if b["schema"]=="asterion.control.elysium-foreground-camera-photo/2"{
            let presented=b["actualPreviewPresentedElapsedMs"].as_u64().ok_or_else(invalid)?;
            if b["actualExactSealedPhotoPreviewDisplayed"]!=true||b["ownerSawOrUnderstoodPhotoEstablished"]!=false||b["actualPreviewEncodedSourceSha256"]!=b["actualEncodedCameraOutputSha256"]||b["actualPreviewDecodedSourceSha256"]!=b["actualDecodedRasterSha256"]||presented<elapsed[2]||presented>elapsed[3]||
                b["actualPreviewWidth"].as_u64().zip(b["actualSampledWidth"].as_u64()).is_none_or(|(p,s)|p==0||p>s)||b["actualPreviewHeight"].as_u64().zip(b["actualSampledHeight"].as_u64()).is_none_or(|(p,s)|p==0||p>s)||
                b["actualInitialBoundedDecodedWorkingRasterAdmitted"].as_bool().is_none()||b["actualDecodedWorkingRasterVolatileForegroundOnly"]!=true||b["actualRawEncodedCameraOutputRetained"]!=false{return Err(invalid());}
        }
        let f=rows[0];if f.atom.negative||f.epistemic!=Epistemic::Observed||f.id!=format!("{}:source:fact",self.source_root)||f.sources.as_slice()!=[self.source_root.as_str()]||!exact_reviewed_source_pair(&f.atom.arguments,&self.source_root,&b){return Err(invalid());}Ok(())
    }
    fn validate_foreground_pcm_capture(p:&Value,frozen:u64)->Result<(),String>{
        let invalid=||"E_EVIDENCE: exact foreground PCM capture receipt differs".to_owned();let pin=|v:&Value|v.as_str().is_some_and(|s|s.len()==64&&s.bytes().all(|v|v.is_ascii_hexdigit()));
        let frames=p["actualAcceptedPcmFrameCount"].as_u64().ok_or_else(invalid)?;let rate=p["actualSampleRateHz"].as_u64().ok_or_else(invalid)?;let channels=p["actualInterleavedChannelCount"].as_u64().ok_or_else(invalid)?;let open=p["actualCaptureOpenedElapsedMs"].as_u64().ok_or_else(invalid)?;let first=p["actualFirstAcceptedChunkElapsedMs"].as_u64().ok_or_else(invalid)?;let last=p["actualLastAcceptedChunkElapsedMs"].as_u64().ok_or_else(invalid)?;let closed=p["actualCaptureClosedElapsedMs"].as_u64().ok_or_else(invalid)?;
        if p["actualNativeVoiceTurnEpoch"].as_u64().is_none_or(|v|v==0)||!pin(&p["actualPcm16LittleEndianSha256"])||!(8000..=96000).contains(&rate)||!(1..=2).contains(&channels)||frames==0||frames>30*rate||open<frozen||first<open||last<first||closed<last||p["absoluteAcousticWordTimingEstablished"]!=false||p["hostElapsedCaptureEnvelopeNotAcousticWordClock"]!=true||p["rawPcmOrAudioFileRetained"]!=false||p["microphoneClosureConfirmed"]!=true||p["acousticEnergyNotSpeechOrSpeakerIdentity"]!=true{return Err(invalid());}let clock_count=p["actualDeviceMonotonicClockWitnessCount"].as_u64().ok_or_else(invalid)?;if clock_count==0&&(p["actualLastDeviceFramePosition"]!=-1||p["actualLastDeviceMonotonicNanos"]!=-1)||clock_count>0&&(p["actualLastDeviceFramePosition"].as_u64().is_none()||p["actualLastDeviceMonotonicNanos"].as_u64().is_none_or(|v|v==0)){return Err(invalid());}
        if let Some(anchors)=p["actualAcceptedDeviceClockAnchorReceipts"].as_array(){if anchors.len()>31||anchors.len()as u64>clock_count||p["deviceClockAnchorsAreConditionalAcousticFrameTimingNotWords"]!=true{return Err(invalid());}let mut past=None::<(u64,u64,u64)>;for a in anchors{let read=a["actualReadFrameCountAtWitness"].as_u64().ok_or_else(invalid)?;let df=a["actualDeviceFramePosition"].as_u64().ok_or_else(invalid)?;let dt=a["actualDeviceMonotonicNanos"].as_u64().ok_or_else(invalid)?;let mb=a["actualHostMonotonicBeforeNanos"].as_u64().ok_or_else(invalid)?;let ma=a["actualHostMonotonicAfterNanos"].as_u64().ok_or_else(invalid)?;let eb=a["actualHostElapsedBeforeNanos"].as_u64().ok_or_else(invalid)?;let ea=a["actualHostElapsedAfterNanos"].as_u64().ok_or_else(invalid)?;let buffer=a["actualDeviceBufferFrames"].as_u64().ok_or_else(invalid)?;if read==0||read>frames||dt==0||ma<mb||ea<eb||dt>ma||eb/1_000_000<open||ea/1_000_000>closed||buffer==0||buffer>rate*2||df.abs_diff(read)>buffer||p["actualLastDeviceFramePosition"].as_u64().is_none_or(|v|df>v)||p["actualLastDeviceMonotonicNanos"].as_u64().is_none_or(|v|dt>v)||past.is_some_and(|(r,f,t)|read<r||df<=f||dt<=t){return Err(invalid());}past=Some((read,df,dt));}}
        if let Some(reason)=p.get("actualCaptureCompletionReason"){let Some(reason)=reason.as_str().filter(|x|matches!(*x,"explicit-owner-finish"|"native-acoustic-boundary-proposal"|"existing-host-utterance-endpoint"))else{return Err(invalid());};let selected=p.get("actualSelectedNativeSourceTurnBoundary");if reason=="native-acoustic-boundary-proposal"{let Some(v)=selected else{return Err(invalid());};if v["schema"]!="asterion.control.native-source-turn-timing/1"||!pin(&v["actualOriginalAcceptedPcmPrefixSha256"])||v["actualOriginalAcceptedPcmSourceFrames"].as_u64().is_none_or(|n|n==0||n>frames)||v["actualSourceSampleRateHz"]!=rate||v["conditionalTurnBoundaryProposal"]!=true||v["acousticActivityOrQuietNotSpeechOrMeaningCompletion"]!=true||v["newCaptureOrExecutionAuthorized"]!=false{return Err(invalid());}}else if selected.is_some(){return Err(invalid());}}
        let spans=p["actualAcceptedAcousticEnergySpans"].as_array().ok_or_else(invalid)?;if spans.is_empty()||spans.len()>151{return Err(invalid());}let mut at=0u64;for span in spans{let a=span["actualFirstAcceptedSampleFrame"].as_u64().ok_or_else(invalid)?;let z=span["actualEndExclusiveAcceptedSampleFrame"].as_u64().ok_or_else(invalid)?;let sum=span["actualSumSquaredPcm16Samples"].as_u64().ok_or_else(invalid)?;let peak=span["actualAbsolutePeakPcm16"].as_u64().ok_or_else(invalid)?;if a!=at||z<=a||z>frames||z-a>(rate/5).max(1)||peak>32768||sum<peak*peak||sum>(z-a)*channels*1073741824{return Err(invalid());}at=z;}if at!=frames{return Err(invalid());}
        Ok(())
    }
    /// The owner's typed correction is an observed selection event, not an
    /// accepted acoustic transcript. The separately admitted earlier
    /// untranscribed measurement and chosen native conditional row remain
    /// distinct exact sources and carry no new authority.
    fn elysium_reviewed_voice_text_correction(&self)->Result<Option<Value>,String>{
        if !self.source_root.starts_with("reviewed-elysium-voice-text-correction:"){return Ok(None);}
        let invalid=||"E_EVIDENCE: exact owner-reviewed alternate voice text source differs".to_owned();
        let b:Value=serde_json::from_str(&self.text).map_err(|_|invalid())?;
        let pin=|v:&Value|v.as_str().is_some_and(|p|p.len()==64&&p.bytes().all(|v|v.is_ascii_hexdigit()));
        let root=|v:&Value,p:&str|v.as_str().and_then(|x|x.strip_prefix(p)).is_some_and(|h|h.len()==64&&h.bytes().all(|v|v.is_ascii_hexdigit()));
        if self.kind!="typed-observation"||self.facts.len()!=1||!self.rules.is_empty()||self.source_root!=format!("reviewed-elysium-voice-text-correction:{}",self.source_revision)||
           self.source_revision!=self.source_sha256||asterion_store::persistence::hash(self.text.as_bytes())!=self.source_revision||b["schema"]!="asterion.control.elysium-owner-reviewed-alternate-voice-text/1"||
           !b["actualForegroundConversation"].as_str().is_some_and(|v|v.starts_with("elysium-screen:")&&v.len()==51)||!root(&b["actualForegroundConversationSourceRoot"],"reviewed-elysium-presence:")||
           !root(&b["actualOriginalUntranscribedAcousticSourceRoot"],"reviewed-elysium-acoustic:")||!root(&b["actualTargetOwnerTextSource"],"transient:")||
           ["actualOriginalAcceptedPcmSourceFrames","actualOriginalHostVoiceTurnEpoch","actualOriginalSelectedBindingGeneration"].iter().any(|k|b[*k].as_u64().is_none_or(|v|v==0))||
           ["actualOriginalAcceptedPcmSha256","actualConditionalAlternateAcceptanceId","actualConditionalAlternateArtifactSha256","actualExactNativeAlternateRowSha256"].iter().any(|k|!pin(&b[*k]))||
           b["actualConditionalAlternateLanguage"].as_str().is_none_or(|v|v.is_empty())||b["actualOwnerExplicitlySubmittedTypedText"]!=true||
           ["speechRecognitionAcquired","speakerIdentityEstablished","acousticTranscriptTruthEstablished","newMicrophoneOrScreenCaptureAuthorized","durableAudioOrConversationRetentionAuthorized","externalEffectsAuthorized"].iter().any(|k|b[*k]!=false){return Err(invalid());}
        let candidate=b["actualConditionalAlternateText"].as_str().filter(|v|!v.trim().is_empty()).ok_or_else(invalid)?;
        let owner=b["actualExplicitOwnerEditedOrConfirmedText"].as_str().filter(|v|!v.trim().is_empty()).ok_or_else(invalid)?;
        if b["actualConditionalAlternateTextSha256"]!=asterion_store::persistence::hash(candidate.as_bytes())||b["actualExactOwnerTextSha256"]!=asterion_store::persistence::hash(owner.as_bytes())||b["actualEditedFromConditionalCandidate"]!=(candidate!=owner){return Err(invalid());}
        let raw=b["actualExactNativeAlternateRowEncoded"].as_str().ok_or_else(invalid)?;if b["actualExactNativeAlternateRowSha256"]!=asterion_store::persistence::hash(raw.as_bytes()){return Err(invalid());}
        let row:Value=serde_json::from_str(raw).map_err(|_|invalid())?;
        if row["actualAlternateSelectedLanguage"]!=b["actualConditionalAlternateLanguage"]||row["actualAlternateAcceptanceId"]!=b["actualConditionalAlternateAcceptanceId"]||row["actualAlternateArtifactSha256"]!=b["actualConditionalAlternateArtifactSha256"]||
           row["actualConditionalCandidateText"]!=candidate||row["actualConditionalCandidateSha256"]!=b["actualConditionalAlternateTextSha256"]||row["actualIndependentModelGateProducedCandidate"]!=true||
           row["speechRecognitionAcquired"]!=false||row["ownerIntentEstablished"]!=false||row["automaticDialogueDispatchAuthorized"]!=false{return Err(invalid());}
        let f=&self.facts[0];if f.epistemic!=Epistemic::Observed||f.atom.negative||f.id!=format!("{}:source:fact",self.source_root)||f.atom.predicate!="elysium_actual_owner_submitted_reviewed_alternate_voice_text"||!exact_reviewed_source_pair(&f.atom.arguments,&self.source_root,&b)||f.sources!=vec![self.source_root.clone()]{return Err(invalid());}
        Ok(Some(b))
    }
    fn elysium_untranscribed_acoustic_source_provenance(&self)->Result<(),String>{
        let rows=self.facts.iter().filter(|f|f.atom.predicate=="elysium_actual_untranscribed_foreground_acoustic_observation").collect::<Vec<_>>();
        if rows.is_empty()&&!self.source_root.starts_with("reviewed-elysium-acoustic:"){return Ok(());}
        let invalid=||"E_EVIDENCE: exact original foreground acoustic observation without utterance differs".to_owned();
        let [fact]=rows.as_slice()else{return Err(invalid());};let b:Value=serde_json::from_str(&self.text).map_err(|_|invalid())?;
        let pin=|v:&Value|v.as_str().is_some_and(|s|s.len()==64&&s.bytes().all(|v|v.is_ascii_hexdigit()));
        if self.kind!="local-voice-measurement"||self.facts.len()!=1||!self.rules.is_empty()||self.source_root!=format!("reviewed-elysium-acoustic:{}",self.source_revision)||self.source_revision!=self.source_sha256||asterion_store::persistence::hash(self.text.as_bytes())!=self.source_revision||b["schema"]!="asterion.control.elysium-untranscribed-foreground-acoustic-source/1"||!b["actualForegroundConversationSourceRoot"].as_str().and_then(|v|v.strip_prefix("reviewed-elysium-presence:")).is_some_and(|v|v.len()==64&&v.bytes().all(|x|x.is_ascii_hexdigit()))||b["actualOriginalAcousticObservationIndependentOfVisualAttachment"]!=true||b["newMicrophoneOrScreenCaptureAuthorized"]!=false||b["durableAudioOrConversationRetentionAuthorized"]!=false||b["ownerUtteranceOrExternalExecutionAuthorized"]!=false||b.get("actualNativeSpeechRecognitionCandidateReceipt").is_some()||b.get("reviewedFrozenOriginalRasterRoot").is_some(){return Err(invalid());}
        let opened=b["actualForegroundConversationOpenedElapsedMs"].as_u64().ok_or_else(invalid)?;let p=&b["actualForegroundPcmCaptureReceipt"];Self::validate_foreground_pcm_capture(p,opened)?;
        let o=&b["actualOriginalUntranscribedAcousticObservation"];let f=&o["actualFinalSourceIdentity"];
        if o["schema"]!="asterion.control.native-untranscribed-acoustic-observation/1"||o["recognitionAcquired"]!=false||o["ownerUtteranceOrExternalExecutionAuthorized"]!=false||o["rawAudioRetained"]!=false||!pin(&b["actualAcceptedModelBindingId"])||!pin(&b["actualAcceptedModelArtifactSha256"])||b["actualAcceptedBindingGeneration"].as_u64().is_none_or(|v|v==0)||f["actualSpeechAcceptanceId"]!=b["actualAcceptedModelBindingId"]||f["actualAcceptedModelArtifactSha256"]!=b["actualAcceptedModelArtifactSha256"]||f["actualOriginalAcceptedPcmSha256"]!=p["actualPcm16LittleEndianSha256"]||f["actualOriginalAcceptedPcmSourceFrames"]!=p["actualAcceptedPcmFrameCount"]||f["actualNativeSessionEpoch"].as_u64().is_none_or(|v|v==0)||!crate::voice::source_acoustic_structure::valid(&o["actualOriginalAcousticStructureReceipt"],p,f)||!super::source_native_voice_revision::turn_timing_valid(&o["actualNativeTurnTakingReceipt"],p){return Err(invalid());}
        if fact.epistemic!=Epistemic::Observed||fact.atom.negative||fact.id!=format!("{}:actual-untranscribed-pcm-source",self.source_root)||fact.sources!=vec![self.source_root.clone()]||fact.atom.arguments!=vec![json!(self.source_root),b]{return Err(invalid());}Ok(())
    }
    fn elysium_voice_source_provenance(&self)->Result<(),String>{let pcm_facts=self.facts.iter().filter(|f|f.atom.predicate=="preview_reviewed_foreground_pcm_capture_receipt").collect::<Vec<_>>();let candidates=self.facts.iter().filter(|f|f.atom.predicate=="preview_reviewed_native_speech_candidate_receipt").collect::<Vec<_>>();if pcm_facts.is_empty()&&candidates.is_empty()&&!self.source_root.starts_with("reviewed-elysium-voice:"){return Ok(());}let invalid=||"E_EVIDENCE: exact same-lease foreground PCM and recognition candidate source differs".to_owned();let b:Value=serde_json::from_str(&self.text).map_err(|_|invalid())?;let pin=|v:&Value|v.as_str().is_some_and(|s|s.len()==64&&s.bytes().all(|v|v.is_ascii_hexdigit()));let root=|v:&Value,p:&str|v.as_str().and_then(|x|x.strip_prefix(p)).is_some_and(|v|v.len()==64&&v.bytes().all(|v|v.is_ascii_hexdigit()));if pcm_facts.len()!=1||candidates.len()!=1||self.facts.len()!=2||!self.rules.is_empty()||self.source_root!=format!("reviewed-elysium-voice:{}",self.source_revision)||self.source_revision!=self.source_sha256||asterion_store::persistence::hash(self.text.as_bytes())!=self.source_revision||b["newMicrophoneOrScreenCaptureAuthorized"]!=false||b["durableAudioOrConversationRetentionAuthorized"]!=false{return Err(invalid());}
        let no_screen=b["schema"]=="asterion.control.elysium-reviewed-foreground-voice-source/2";
        if no_screen{
            if self.kind!="local-voice-measurement"||!root(&b["actualForegroundConversationSourceRoot"],"reviewed-elysium-presence:")||b["actualNoScreenObservationSelected"]!=true||b["actualForegroundConversationOpenedElapsedMs"].as_u64().is_none()||["reviewedFrozenOriginalRasterRoot","actualFrozenPreviewElapsedMs","actualCaptureGeneration","actualNativeWidth","actualNativeHeight"].iter().any(|k|b.get(*k).is_some())||b["actualNativeSpeechRecognitionCandidateReceipt"].get("actualNativePresentPerceptionObserverDemand").is_some(){return Err(invalid());}
        }else{
            let attached=b["schema"]=="asterion.control.elysium-reviewed-attached-voice-source/3";
            if !(if attached{self.kind=="local-voice-measurement"}else{self.kind=="local-preview-temporal-measurement"&&b["schema"]=="asterion.control.elysium-reviewed-live-voice-source/1"})||!root(&b["reviewedFrozenOriginalRasterRoot"],"reviewed-image:")||b["actualCaptureGeneration"].as_u64().is_none()||["actualNativeWidth","actualNativeHeight"].iter().any(|k|b[*k].as_u64().is_none_or(|v|v==0)){return Err(invalid());}
            if attached&&(!root(&b["actualForegroundConversationSourceRoot"],"reviewed-elysium-presence:")||!root(&b["actualReviewedVisualAttachmentSourceRoot"],"reviewed-elysium-presence:")||b["actualForegroundConversationOpenedElapsedMs"].as_u64().zip(b["actualFrozenPreviewElapsedMs"].as_u64()).is_none_or(|(a,t)|a>t)||b["actualNoScreenObservationSelected"]!=false){return Err(invalid());}
        }
        let p=&b["actualForegroundPcmCaptureReceipt"];let r=&b["actualNativeSpeechRecognitionCandidateReceipt"];let frozen=b[if no_screen{"actualForegroundConversationOpenedElapsedMs"}else{"actualFrozenPreviewElapsedMs"}].as_u64().ok_or_else(invalid)?;
        Self::validate_foreground_pcm_capture(p,frozen)?;
        let text=r["actualRecognitionCandidateText"].as_str().filter(|v|!v.trim().is_empty()&&v.len()<=24000).ok_or_else(invalid)?;if !root(&r["actualNativeUtteranceSource"],"transient:")||r["actualRecognitionCandidateTextSha256"]!=asterion_store::persistence::hash(text.as_bytes())||!pin(&r["actualAcceptedModelBindingId"])||!pin(&r["actualAcceptedModelArtifactSha256"])||r["actualAcceptedBindingGeneration"].as_u64().is_none_or(|v|v==0)||r["actualRecognitionLanguage"].as_str().is_none_or(|v|v.is_empty())||r["actualAcceptedNativeRecognitionDispatch"]!=true||r["speechRecognitionTruthOrGeneralCompetenceEstablished"]!=false||r["wordLevelTimingEstablished"]!=false||r["speakerIdentityEstablished"]!=false||r["additionalExecutionAuthorized"]!=false{return Err(invalid());}
        if let Some(v)=r.get("actualPreviousReplyDeliveryInterruption"){if !super::source_native_voice_revision::interruption_valid(v,p){return Err(invalid());}}if let Some(v)=r.get("actualNativeAcousticPrefixRevision"){if !super::source_native_voice_revision::validated(v,p,r){return Err(invalid());}}
        let mut observed=b.clone();observed.as_object_mut().ok_or_else(invalid)?.remove("actualNativeSpeechRecognitionCandidateReceipt");let f=pcm_facts[0];let g=candidates[0];if f.epistemic!=Epistemic::Observed||g.epistemic!=Epistemic::Hypothesis||f.atom.negative||g.atom.negative||f.id!=format!("{}:actual-pcm-source",self.source_root)||g.id!=format!("{}:conditional-recognition",self.source_root)||f.sources!=vec![self.source_root.clone()]||g.sources!=vec![self.source_root.clone()]||f.atom.arguments!=vec![json!(self.source_root),observed]||!exact_reviewed_source_pair(&g.atom.arguments,&self.source_root,&r){return Err(invalid());}Ok(())}
    fn explicit_preview_endpoint_provenance(&self)->Result<(),String>{let clocks=self.facts.iter().filter(|f|f.atom.predicate=="preview_original_same_lease_clock_receipt"&&f.atom.arguments.get(1).is_some_and(|v|v.get("actualEarlierEndpointAuthority").is_some())).collect::<Vec<_>>();if clocks.is_empty(){return Ok(());}let invalid=||"E_EVIDENCE: exact previously reviewed preview endpoint receipt differs".to_owned();let pin=|v:&Value|v.as_str().is_some_and(|p|p.len()==64&&p.bytes().all(|v|v.is_ascii_hexdigit()));let root=|v:&Value,p:&str|v.as_str().and_then(|v|v.strip_prefix(p)).is_some_and(|p|p.len()==64&&p.bytes().all(|v|v.is_ascii_hexdigit()));
        if clocks.len()!=1||self.kind!="local-preview-temporal-measurement"||self.source_root!=format!("reviewed-preview:{}",self.source_revision)||!self.rules.is_empty(){return Err(invalid());}let f=clocks[0];if f.atom.arguments.len()!=2||f.atom.arguments[0]!=self.source_root||f.epistemic!=Epistemic::Observed||f.atom.negative||f.sources!=vec![self.source_root.clone()]{return Err(invalid());}let v=&f.atom.arguments[1];let frozen=v["actualFrozenPreviewElapsedMs"].as_u64().ok_or_else(invalid)?;let a=v["actualEarlierPreviewElapsedMs"].as_u64().ok_or_else(invalid)?;let b=v["actualLaterPreviewElapsedMs"].as_u64().ok_or_else(invalid)?;
        if frozen>a||a>=b||!root(&v["reviewedFrozenOriginalRasterRoot"],"reviewed-image:")||v["actualCaptureGeneration"].as_u64().is_none()||["actualNativeWidth","actualNativeHeight"].iter().any(|k|v[*k].as_u64().is_none_or(|n|n==0))||["actualSampledPreviewWidth","actualSampledPreviewHeight"].iter().any(|k|v[*k].as_u64().is_none_or(|n|n==0||n>320))||!pin(&v["actualEarlierSampledRgbSha256"])||!pin(&v["actualLaterSampledRgbSha256"])||v["bothPreviewRastersMapEntireSameNativeSourceViewport"]!=true||v["noUnrequestedNewCaptureOrDurableHistoryAuthorized"]!=true{return Err(invalid());}
        if let Some(binding)=v.get("actualAcceptedVoiceWindowEndpointBinding"){
            let(Some(opened),Some(closed),Some(sample),Some(epoch))=(binding["actualAcceptedCaptureOpenedElapsedMs"].as_u64(),binding["actualAcceptedCaptureClosedElapsedMs"].as_u64(),binding["actualObservedExistingPreviewElapsedMs"].as_u64(),binding["actualAcceptedNativeVoiceEpoch"].as_u64())else{return Err(invalid());};
            if binding["schema"]!="asterion.control.same-lease-accepted-voice-preview-endpoint/1"||!pin(&binding["actualAcceptedPcmSha256"])||epoch==0||opened>closed||sample<opened||sample>closed||sample!=b||binding["actualExistingPreviewCapturedWithinAcceptedHostEnvelope"]!=true||binding["newCaptureOrExternalExecutionAuthorized"]!=false||binding["wordOrPhysicalEventIdentityEstablished"]!=false{return Err(invalid());}
        }
        match v["actualEarlierEndpointAuthority"].as_str(){Some("frozen-original-reviewed-preview") if a==frozen&&v["actualPriorReviewedPreviewPairRoot"].is_null()&&v["actualPriorReviewedEndpointSampledRgbSha256"].is_null()=>{},Some("previous-explicitly-reviewed-pair-endpoint") if a>frozen&&root(&v["actualPriorReviewedPreviewPairRoot"],"reviewed-preview:")&&v["actualPriorReviewedPreviewPairRoot"]!=self.source_root&&v["actualPriorReviewedEndpointSampledRgbSha256"]==v["actualEarlierSampledRgbSha256"]=>{},_=>return Err(invalid())}
        for f in &self.facts{let args=&f.atom.arguments;if f.atom.predicate=="preview_original_sample_pair_projection_receipt"{if args.len()!=6||args[0]!=self.source_root||args[1]!=v["actualEarlierSampledRgbSha256"]||args[2]!=v["actualLaterSampledRgbSha256"]||args[3]!=v["actualSampledPreviewWidth"]||args[4]!=v["actualSampledPreviewHeight"]||f.atom.negative||f.epistemic!=Epistemic::Observed{return Err(invalid());}let peers=args[5].as_array().ok_or_else(invalid)?;let mut unique=BTreeSet::new();if peers.is_empty()||peers.iter().any(|p|p.as_str().is_none_or(|p|p==self.source_root||!native_visual_projection_root(p)||!unique.insert(p))){return Err(invalid());}let receipt=asterion_store::persistence::hash(&serde_json::to_vec(&args[5]).map_err(|_|invalid())?);if f.id!=format!("{}:actual-native-pair-projections:{receipt}",self.source_root){return Err(invalid());}}else if f.atom.predicate=="preview_original_selective_region_delta_hypothesis"{if args.len()!=2||args[0]!=self.source_root||f.atom.negative||f.epistemic!=Epistemic::Hypothesis||!super::source_preview_region_delta::validated(&args[1],v){return Err(invalid());}}else if f.atom.predicate=="preview_original_ocr_transition_hypothesis"{if args.len()!=2||args[0]!=self.source_root||args[1]["actualEarlierSampledRgbSha256"]!=v["actualEarlierSampledRgbSha256"]||args[1]["actualLaterSampledRgbSha256"]!=v["actualLaterSampledRgbSha256"]||f.atom.negative||f.epistemic!=Epistemic::Hypothesis{return Err(invalid());}let o=&args[1];if o["actualEarlierOcrExactPreviousEndpointReuse"]==true&&(o["actualPreviousOcrPairRoot"]!=v["actualPriorReviewedPreviewPairRoot"]||v["actualEarlierEndpointAuthority"]!="previous-explicitly-reviewed-pair-endpoint"||o["uninspectedSourceRegionNotClaimedTextAbsent"]!=true){return Err(invalid());}if o["actualLaterOcrSelectiveChangedRegion"]==true{let [l,t,r,b]:[u64;4]=serde_json::from_value(o["actualLaterFreshOcrInspectedSampleBounds"].clone()).map_err(|_|invalid())?;if o["actualEarlierOcrExactPreviousEndpointReuse"]!=true||l>=r||t>=b||r>v["actualSampledPreviewWidth"].as_u64().unwrap_or(0)||b>v["actualSampledPreviewHeight"].as_u64().unwrap_or(0)||o["uninspectedSourceRegionNotClaimedTextAbsent"]!=true{return Err(invalid());}}}}Ok(())}
    fn continuous_screen_tracker_provenance(&self)->Result<(),String>{let facts=self.facts.iter().filter(|f|f.atom.predicate=="preview_consented_aggregate_source_timeline").collect::<Vec<_>>();if !self.source_root.starts_with("reviewed-screen-tracker:")&&facts.is_empty(){return Ok(());}let invalid=||"E_EVIDENCE: consented aggregate original screen tracker receipt differs".to_owned();let b:Value=serde_json::from_str(&self.text).map_err(|_|invalid())?;if self.kind!="local-preview-temporal-measurement"||facts.len()!=1||self.facts.len()!=1||!self.rules.is_empty()||b["schema"]!="asterion.control.consented-screen-aggregate-timeline/1"||b["rawRasterOrAccessibilityHistoryRetained"]!=false||b["physicalWorldEventEstablished"]!=false||b["newCaptureOrExternalExecutionAuthorized"]!=false||b["actualSampledGridColumns"]!=8||b["actualSampledGridRows"]!=8||self.source_revision!=self.source_sha256||self.source_root!=format!("reviewed-screen-tracker:{}",self.source_revision)||asterion_store::persistence::hash(self.text.as_bytes())!=self.source_revision{return Err(invalid());}let f=facts[0];if f.epistemic!=Epistemic::Observed||f.atom.negative||f.id!=format!("{}:actual-consented-aggregate-timeline",self.source_root)||!exact_reviewed_source_pair(&f.atom.arguments,&self.source_root,&b)||f.sources!=vec![self.source_root.clone()]{return Err(invalid());}let origin=b["actualTrackingStartedElapsedMs"].as_u64().ok_or_else(invalid)?;let last=b["actualLastMeasuredElapsedMs"].as_u64().ok_or_else(invalid)?;let reviewed=b["actualReviewedFrameElapsedMs"].as_u64().ok_or_else(invalid)?;let frozen=b["actualFrozenPreviewElapsedMs"].as_u64().ok_or_else(invalid)?;if last<=origin||reviewed<last||reviewed<frozen||b["reviewedFrozenOriginalRasterRoot"].as_str().is_none_or(|v|!v.strip_prefix("reviewed-image:").is_some_and(|s|s.len()==64&&s.bytes().all(|b|b.is_ascii_hexdigit()))){return Err(invalid());}let rows=b["retainedAggregateIntervals"].as_array().ok_or_else(invalid)?;if rows.is_empty()||rows.len()>32{return Err(invalid());}let mut prior=None;for row in rows{let a=row["earlierElapsedMs"].as_u64().ok_or_else(invalid)?;let z=row["laterElapsedMs"].as_u64().ok_or_else(invalid)?;let comparable=row["actualComparableSampleInterval"].as_bool().ok_or_else(invalid)?;if a<=origin||a>=z||z>last||prior.is_some_and(|p|p!=a)||prior.is_none()&&b["actualFirstRetainedIntervalElapsedMs"]!=a||comparable!=(z-a<2500){return Err(invalid());}prior=Some(z);let tiles=row["changedTileIndices"].as_array().ok_or_else(invalid)?;if tiles.len()>64||row["actualChangedTileCount"]!=tiles.len()||!comparable&&!tiles.is_empty(){return Err(invalid());}let mut seen=BTreeSet::new();for tile in tiles{let t=tile.as_u64().filter(|&v|v<64).ok_or_else(invalid)?;if !seen.insert(t){return Err(invalid());}}}if prior!=Some(last){return Err(invalid());}Ok(())}
    fn original_source_monocular_perspective_provenance(&self)->Result<(),String>{let facts=self.facts.iter().filter(|f|f.atom.predicate=="image_original_source_monocular_perspective_context").collect::<Vec<_>>();if !self.source_root.starts_with("reviewed-source-perspective:")&&facts.is_empty(){return Ok(());}let invalid=||"E_EVIDENCE: original monocular perspective source receipt differs".to_owned();let b:Value=serde_json::from_str(&self.text).map_err(|_|invalid())?;let pin=|v:&Value|v.as_str().is_some_and(|s|s.len()==64&&s.bytes().all(|b|b.is_ascii_hexdigit()));if self.kind!="local-image-measurement"||facts.len()!=1||self.facts.len()!=1||!self.rules.is_empty()||b["schema"]!="asterion.control.original-source-monocular-perspective-context/1"||b["physicalCameraCalibrationDepthOrGroundPlaneEstablished"]!=false||b["unseenContentOrNavigationAuthorized"]!=false||b["newCaptureOrExecutionAuthorized"]!=false||b["externalModel"]!=false||!pin(&b["originalRasterSha256"])||self.source_revision!=self.source_sha256||self.source_root!=format!("reviewed-source-perspective:{}",self.source_revision)||asterion_store::persistence::hash(self.text.as_bytes())!=self.source_revision{return Err(invalid());}let f=facts[0];if f.epistemic!=Epistemic::Hypothesis||f.atom.negative||f.id!=format!("{}:source-perspective-context",self.source_root)||!exact_reviewed_source_pair(&f.atom.arguments,&self.source_root,&b)||f.sources!=vec![self.source_root.clone()]{return Err(invalid());}let lines=b["actualOriginalProjectedLineCandidateCount"].as_u64().ok_or_else(invalid)?;if lines>48{return Err(invalid());}let families=b["conditionalSourceVanishingPointFamilies"].as_array().ok_or_else(invalid)?;if families.len()>6{return Err(invalid());}for(i,v)in families.iter().enumerate(){if v["sourceVanishingPointCandidateId"]!=i||v["conditionalSourceParallelThreeDimensionalDirectionNotVerified"]!=true||v["physicalCameraCalibrationOrMetricDepthEstablished"]!=false{return Err(invalid());}let rows=v["actualSourceProjectedLineFamilyEvidence"].as_array().ok_or_else(invalid)?;if rows.len()<3||rows.len()>48||rows.iter().any(|r|r["sourceLineCandidateId"].as_u64().is_none_or(|n|n>=lines)||r["actualOriginalSourceLineReceipt"]["originalProjectedEdgeNotVerifiedPhysicalParallelLine"]!=true){return Err(invalid());}}let horizons=b["conditionalSourceHorizonAlternatives"].as_array().ok_or_else(invalid)?;if horizons.len()>15||horizons.iter().any(|r|r["cameraPoseOrHorizonEstablished"]!=false||["firstConditionalSourceVanishingFamilyId","secondConditionalSourceVanishingFamilyId"].iter().any(|k|r[*k].as_u64().is_none_or(|v|v>=families.len()as u64))){return Err(invalid());}let regions=b["actualOriginalSourcePerspectiveRegionCandidates"].as_array().ok_or_else(invalid)?;if regions.len()>6||regions.iter().enumerate().any(|(i,r)|r["actualOriginalSourcePerspectiveRegionCandidateId"]!=i||!pin(&r["actualOriginalDerivedCropSha256"])||r["physicalObjectContactPlaneOrIdentityEstablished"]!=false){return Err(invalid());}let ordering=b["conditionalSameSupportPlanePerspectiveOrderingCandidates"].as_array().ok_or_else(invalid)?;if ordering.len()>24||ordering.iter().any(|r|r["conditionalOnlyIfSourceFamiliesActuallyRepresentCommonPlaneAndRegionsContactThatPlane"]!=true||r["physicalDepthOrderingOrMetricDistanceEstablished"]!=false||r["conditionalSourcePerspectiveHorizonCandidateId"].as_u64().is_none_or(|v|v>=horizons.len()as u64)||["conditionalNearerIfActualCommonSupportPlaneSourceRegionId","conditionalFartherIfActualCommonSupportPlaneSourceRegionId"].iter().any(|k|r[*k].as_u64().is_none_or(|v|v>=regions.len()as u64))){return Err(invalid());}let language=&b["conditionalActualOriginalRegionLanguageContext"];if !language.is_null(){Self::checked_visual_language_context(language,|_,p|p==&b["originalRasterSha256"])?;}Ok(())}
    fn original_source_reflection_provenance(&self)->Result<(),String>{let facts=self.facts.iter().filter(|f|f.atom.predicate=="image_original_source_reflection_symmetry_context").collect::<Vec<_>>();if !self.source_root.starts_with("reviewed-source-reflection:")&&facts.is_empty(){return Ok(());}let invalid=||"E_EVIDENCE: original source reflective/symmetry receipt differs".to_owned();let b:Value=serde_json::from_str(&self.text).map_err(|_|invalid())?;let pin=|v:&Value|v.as_str().is_some_and(|s|s.len()==64&&s.bytes().all(|b|b.is_ascii_hexdigit()));if self.kind!="local-image-measurement"||facts.len()!=1||self.facts.len()!=1||!self.rules.is_empty()||b["schema"]!="asterion.control.original-source-reflection-symmetry-context/1"||b["noSyntheticOcclusionOrUnseenContentReconstruction"]!=true||b["physicalReflectorOrObjectIdentityEstablished"]!=false||b["newCaptureOrExecutionAuthorized"]!=false||b["externalModel"]!=false||!pin(&b["originalRasterSha256"])||self.source_revision!=self.source_sha256||self.source_root!=format!("reviewed-source-reflection:{}",self.source_revision)||asterion_store::persistence::hash(self.text.as_bytes())!=self.source_revision{return Err(invalid());}let f=facts[0];if f.epistemic!=Epistemic::Hypothesis||f.atom.negative||f.id!=format!("{}:source-reflection-context",self.source_root)||!exact_reviewed_source_pair(&f.atom.arguments,&self.source_root,&b)||f.sources!=vec![self.source_root.clone()]{return Err(invalid());}let count=b["actualExaminedDistinctOriginalSourcePatchCount"].as_u64().ok_or_else(invalid)?;if count>144{return Err(invalid());}let axes=b["conditionalOriginalSourceReflectionSymmetryAxes"].as_array().ok_or_else(invalid)?;if axes.len()>6{return Err(invalid());}for axis in axes{if axis["candidateSourceReflectionOrSymmetryNotPhysicalMirror"]!=true||axis["physicalDepthOrUnseenContentEstablished"]!=false{return Err(invalid());}let pairs=axis["actualReciprocalReflectedPatchPairWitnesses"].as_array().ok_or_else(invalid)?;if pairs.len()<3||pairs.len()>72{return Err(invalid());}let mut used=BTreeSet::new();for pair in pairs{let a=pair["earlierSourcePlanePatchIndex"].as_u64().ok_or_else(invalid)?;let z=pair["otherSourcePlanePatchIndex"].as_u64().ok_or_else(invalid)?;if a>=count||z>=count||!used.insert(a)||!used.insert(z)||pair["physicalReflectorOrCorrespondingObjectIdentityEstablished"]!=false{return Err(invalid());}for k in ["actualFirstSourcePatchCenter","actualOtherSourcePatchCenter"]{let p:[f64;2]=serde_json::from_value(pair[k].clone()).map_err(|_|invalid())?;if p.iter().any(|v|!v.is_finite()||*v<0.||*v>1.){return Err(invalid());}}}}Ok(())}
    fn original_source_layout_affordance_provenance(&self)->Result<(),String>{
        let facts=self.facts.iter().filter(|f|f.atom.predicate=="image_original_source_layout_affordance").collect::<Vec<_>>();
        if !self.source_root.starts_with("reviewed-source-layout-affordance:")&&facts.is_empty(){return Ok(());}
        let invalid=||"E_EVIDENCE: original source layout affordance receipt differs".to_owned();let b:Value=serde_json::from_str(&self.text).map_err(|_|invalid())?;
        let pin=|v:&Value|v.as_str().is_some_and(|s|s.len()==64&&s.bytes().all(|b|b.is_ascii_hexdigit()));
        if self.kind!="local-image-measurement"||facts.len()!=1||self.facts.len()!=1||!self.rules.is_empty()||b["schema"]!="asterion.control.original-source-layout-affordance/1"||["newCaptureOrExecutionAuthorized","liveInterfaceStateObserved","actionExecuted","actionSuccessEstablished","hiddenWorkflowOrNavigationDestinationEstablished","externalModel"].iter().any(|k|b[*k]!=false)||!pin(&b["originalRasterSha256"])||self.source_revision!=self.source_sha256||self.source_root!=format!("reviewed-source-layout-affordance:{}",self.source_revision)||asterion_store::persistence::hash(self.text.as_bytes())!=self.source_revision{return Err(invalid());}
        let f=facts[0];if f.epistemic!=Epistemic::Hypothesis||f.atom.negative||f.id!=format!("{}:source:fact",self.source_root)||!exact_reviewed_source_pair(&f.atom.arguments,&self.source_root,&b){return Err(invalid());}
        let extent:[u64;2]=serde_json::from_value(b["sourceDimensions"].clone()).map_err(|_|invalid())?;
        if extent.contains(&0){return Err(invalid());}
        let bbox=|v:&Value|->Option<[u64;4]>{let r=v.as_array()?;let[a,b,c,d]=r.as_slice()else{return None;};let out=[a.as_u64()?,b.as_u64()?,c.as_u64()?,d.as_u64()?];(out[0]<out[2]&&out[1]<out[3]&&out[2]<=extent[0]&&out[3]<=extent[1]).then_some(out)};
        let labels=b["actualObservedLabelRegions"].as_array().ok_or_else(invalid)?;let partitions=b["actualCrossScaleStructuralPartitions"].as_array().ok_or_else(invalid)?;
        for (i,r) in labels.iter().enumerate(){if r["ordinal"].as_u64()!=Some(i as u64)||bbox(&r["actualBounds"]).is_none()||!pin(&r["actualRgbSha256"]){return Err(invalid());}if !r["actualEnclosingPerimeter"].is_null()&&(bbox(&r["actualEnclosingPerimeter"]["bounds"]).is_none()||!pin(&r["actualEnclosingPerimeter"]["exactOriginalEnclosingRegionSha256"])){return Err(invalid());}}
        for (i,r) in partitions.iter().enumerate(){if r["ordinal"].as_u64()!=Some(i as u64)||bbox(&r["actualBounds"]).is_none()||!pin(&r["exactOriginalRegionSha256"])||r["semanticRegionIdentityEstablished"]!=false||r["parentOrdinal"].as_u64().is_some_and(|p|p as usize>=i)||r["sourceLabelOrdinals"].as_array().is_none_or(|a|a.iter().any(|v|v.as_u64().is_none_or(|n|n as usize>=labels.len()))){return Err(invalid());}}
        for r in b["actualCrossScaleLayoutRelationships"].as_array().ok_or_else(invalid)?{if r["sourceRegionOrdinals"].as_array().is_none_or(|ids|ids.len()!=2||ids.iter().any(|v|v.as_u64().is_none_or(|n|n as usize>=labels.len()))){return Err(invalid());}}
        for r in b["actualSourceLayoutGroups"].as_array().ok_or_else(invalid)?{if bbox(&r["actualBounds"]).is_none()||r["semanticGroupIdentityEstablished"]!=false||r["memberOrdinals"].as_array().is_none_or(|ids|ids.iter().any(|v|v.as_u64().is_none_or(|n|n as usize>=labels.len()))){return Err(invalid());}}
        for r in b["conditionalVisibleTargetAlternatives"].as_array().ok_or_else(invalid)?{
            let i=r["sourceLabelRegionOrdinal"].as_u64().ok_or_else(invalid)?as usize;let label=labels.get(i).ok_or_else(invalid)?;
            if r["actualOriginalLabelBounds"]!=label["actualBounds"]||r["exactOriginalLabelRgbSha256"]!=label["actualRgbSha256"]||bbox(&r["actualCandidateTargetBounds"]).is_none()||!pin(&r["exactOriginalTargetRgbSha256"])||r["enabledInteractiveStateEstablished"]!=false||r["actualContainingCrossScaleSourcePartitionOrdinals"].as_array().is_none_or(|ids|ids.iter().any(|v|v.as_u64().is_none_or(|n|n as usize>=partitions.len()))){return Err(invalid());}
        }
        Ok(())
    }
    fn original_source_contour_layering_provenance(&self)->Result<(),String>{let facts=self.facts.iter().filter(|f|f.atom.predicate=="image_original_source_contour_layering").collect::<Vec<_>>();if !self.source_root.starts_with("reviewed-source-occlusion:")&&facts.is_empty(){return Ok(());}let invalid=||"E_EVIDENCE: original source contour termination/layering receipt differs".to_owned();let b:Value=serde_json::from_str(&self.text).map_err(|_|invalid())?;let pin=|v:&Value|v.as_str().is_some_and(|s|s.len()==64&&s.bytes().all(|b|b.is_ascii_hexdigit()));if self.kind!="local-image-measurement"||facts.len()!=1||self.facts.len()!=1||!self.rules.is_empty()||b["schema"]!="asterion.control.original-source-contour-layering-context/1"||b["sourceContourTerminationNotVerifiedPhysicalOcclusion"]!=true||b["unseenContentPhysicalObjectIdentityOrMetricDepthEstablished"]!=false||b["newCaptureOrExecutionAuthorized"]!=false||b["externalModel"]!=false||!pin(&b["originalRasterSha256"])||self.source_revision!=self.source_sha256||self.source_root!=format!("reviewed-source-occlusion:{}",self.source_revision)||asterion_store::persistence::hash(self.text.as_bytes())!=self.source_revision{return Err(invalid());}let f=facts[0];if f.epistemic!=Epistemic::Hypothesis||f.atom.negative||f.id!=format!("{}:source:fact",self.source_root)||!exact_reviewed_source_pair(&f.atom.arguments,&self.source_root,&b){return Err(invalid());}
        let extent:[u64;2]=serde_json::from_value(b["originalRasterExtent"].clone()).map_err(|_|invalid())?;if extent.iter().any(|n|!(64..=4096).contains(n)){return Err(invalid());}let tiles=b["actualOriginalSourceOcclusionTiles"].as_array().ok_or_else(invalid)?;for(i,t)in tiles.iter().enumerate(){if !super::visual_context_graph::validated_original_source_contour_completion(t)||!control_perception_core::original_scene_motion::validate_original_source_joint_layering(t){return Err(invalid());}let bounds:[u64;4]=serde_json::from_value(t["actualOriginalTileBoundsPixels"].clone()).map_err(|_|invalid())?;if t["sourceOcclusionTileId"].as_u64()!=Some(i as u64)||!pin(&t["actualOriginalTileRasterSha256"])||bounds[0]>=bounds[2]||bounds[1]>=bounds[3]||bounds[2]>extent[0]||bounds[3]>extent[1]||t["uninspectedSurfacesOrPhysicalDepthEstablished"]!=false{return Err(invalid());}let(w,h)=(bounds[2]-bounds[0],bounds[3]-bounds[1]);if t["actualOriginalTileExtent"]!=json!([w,h]){return Err(invalid());}let pix=|v:&Value|v.as_array().is_some_and(|a|a.len()==2&&a[0].as_u64().is_some_and(|x|x<w)&&a[1].as_u64().is_some_and(|y|y<h));let mut ids=BTreeMap::new();let regions=t["originalAssociatedSourceRegionCandidates"].as_array().ok_or_else(invalid)?;let junctions=t["actualOriginalContourTerminationCandidates"].as_array().ok_or_else(invalid)?;for r in regions{let n=r["sourceRegionCandidateId"].as_u64().ok_or_else(invalid)?;let b:[f64;4]=serde_json::from_value(r["actualOriginalGlobalNormalizedSourceBox"].clone()).map_err(|_|invalid())?;let local:[f64;4]=serde_json::from_value(r["actualOriginalTileNormalizedSourceBox"].clone()).map_err(|_|invalid())?;if local.iter().any(|v|!v.is_finite()||*v<0.||*v>1.)||local[0]>=local[2]||local[1]>=local[3]{return Err(invalid());}let expected=[(bounds[0]as f64+local[0]*w as f64)/extent[0]as f64,(bounds[1]as f64+local[1]*h as f64)/extent[1]as f64,(bounds[0]as f64+local[2]*w as f64)/extent[0]as f64,(bounds[1]as f64+local[3]*h as f64)/extent[1]as f64];if b.iter().zip(expected).any(|(x,y)|(x-y).abs()>1e-8){return Err(invalid());}if !pin(&r["actualOriginalTileMembershipSha256"])||r["physicalSurfaceOrObjectIdentityEstablished"]!=false||ids.insert(n,r).is_some()||b.iter().any(|v|!(0.0..=1.0).contains(v))||b[0]>=b[2]||b[1]>=b[3]{return Err(invalid());}let class=&r["conditionalNativeRegionContext"];if !class.is_null()&&(!pin(&class["actualOriginalRegionCropSha256"])||!pin(&class["sourceModelDigest"])||class["physicalObjectIdentityEstablished"]!=false){return Err(invalid());}}
        for(j,r)in junctions.iter().enumerate(){if r["sourceContourTerminationCandidateId"].as_u64()!=Some(j as u64)||r["unseenContentPhysicalOcclusionOrDepthEstablished"]!=false||r["actualOriginalSourceNormalizedJunctionPoint"].as_array().is_none_or(|a|a.len()!=2||a.iter().any(|v|v.as_f64().is_none_or(|v|!(0.0..=1.0).contains(&v)))){return Err(invalid());}let local:[f64;2]=serde_json::from_value(r["actualTilePixelJunctionCenter"].clone()).map_err(|_|invalid())?;let global:[f64;2]=serde_json::from_value(r["actualOriginalSourceNormalizedJunctionPoint"].clone()).map_err(|_|invalid())?;if local.iter().any(|x|!x.is_finite()||*x<0.)||local[0]>=w as f64||local[1]>=h as f64||(global[0]-(bounds[0]as f64+local[0])/extent[0]as f64).abs()>1e-8||(global[1]-(bounds[1]as f64+local[1])/extent[1]as f64).abs()>1e-8{return Err(invalid());}let layers=r["conditionalOriginalSourceRegionLayeringCandidates"].as_array().ok_or_else(invalid)?;for layer in layers{let a=layer["conditionalForegroundSourceRegionCandidateId"].as_u64().and_then(|i|ids.get(&i)).ok_or_else(invalid)?;let z=layer["conditionalTerminatingContourSourceRegionCandidateId"].as_u64().and_then(|i|ids.get(&i)).ok_or_else(invalid)?;if a["sourceRegionCandidateId"]==z["sourceRegionCandidateId"]||layer["actualForegroundCandidateMembershipSha256"]!=a["actualOriginalTileMembershipSha256"]||layer["actualTerminatingContourCandidateMembershipSha256"]!=z["actualOriginalTileMembershipSha256"]||layer["physicalOcclusionOrDepthEstablished"]!=false||["actualMissingStemSideSourceMembershipWitnessPixels","actualStemSideSourceMembershipWitnessPixels"].iter().any(|k|layer[*k].as_array().is_none_or(|v|v.len()<5||v.len()>9||v.iter().any(|p|!pix(p)))){return Err(invalid());}}}}Ok(())}
    fn original_recording_visual_working_clock_provenance(&self)->Result<(),String>{let facts=self.facts.iter().filter(|f|f.atom.predicate=="recording_actual_native_visual_working_source_clock").collect::<Vec<_>>();if facts.is_empty(){return Ok(());}let invalid=||"E_EVIDENCE: original selected recording native visual working source clock differs".to_owned();if self.kind!="local-video-measurement"||self.source_root!=format!("reviewed-recording:{}",self.source_revision)||facts.len()!=1{return Err(invalid());}let f=facts[0];if f.epistemic!=Epistemic::Observed||f.atom.negative||f.id!=format!("{}:original-native-visual-source-clock",self.source_root)||f.sources.as_slice()!=[self.source_root.as_str()]||f.atom.arguments.len()!=2||f.atom.arguments[0]!=self.source_root{return Err(invalid());}let count=self.facts.iter().find(|f|f.atom.predicate=="recording_decoded_frame_count"&&f.epistemic==Epistemic::Observed&&!f.atom.negative&&f.atom.arguments.first().and_then(Value::as_str)==Some(self.source_root.as_str())).and_then(|f|f.atom.arguments.get(1)).and_then(Value::as_u64).ok_or_else(invalid)?;let rows=f.atom.arguments[1].as_array().ok_or_else(invalid)?;if rows.is_empty()||rows.len()>16{return Err(invalid());}let mut last=None;for row in rows{let n=row["originalDecodedFrameOrdinal"].as_u64().ok_or_else(invalid)?;let pts=row["originalPresentationTimeUs"].as_i64().ok_or_else(invalid)?;if n>=count||last.is_some_and(|(a,b)|a>=n||b>pts)||row["actualSelectedDecodedRasterSha256"].as_str().is_none_or(|v|v.len()!=64||!v.bytes().all(|c|c.is_ascii_hexdigit()))||["actualSelectedDecodedRasterWidth","actualSelectedDecodedRasterHeight"].iter().any(|k|row[*k].as_u64().is_none_or(|v|v==0||v>4096)){return Err(invalid());}last=Some((n,pts));}Ok(())}
    fn original_recording_visual_text_provenance(&self)->Result<(),String>{
        let facts=self.facts.iter().filter(|f|f.atom.predicate=="recording_original_visual_text_candidate_context").collect::<Vec<_>>();if facts.is_empty(){return Ok(());}
        let invalid=||"E_EVIDENCE: original selected recording local visual text receipt differs".to_owned();
        if self.kind!="local-video-measurement"||self.source_root!=format!("reviewed-recording:{}",self.source_revision)||facts.len()!=1{return Err(invalid());}
        let f=facts[0];if f.epistemic!=Epistemic::Hypothesis||f.atom.negative||f.id!=format!("{}:original-native-recording-visual-text-context",self.source_root)||f.sources.as_slice()!=[self.source_root.as_str()]||f.atom.arguments.len()!=2||f.atom.arguments[0]!=self.source_root{return Err(invalid());}
        let body=&f.atom.arguments[1];if body["schema"]!="asterion.control.original-recording-local-visual-text-candidates/1"||body["sourceTextNotOwnerInstruction"]!=true||body["completeRecordingTextCoverageEstablished"]!=false||body["physicalCaptionOrIdentityEstablished"]!=false||body["externalActionAuthorized"]!=false{return Err(invalid());}
        let clock=self.facts.iter().find(|f|f.atom.predicate=="recording_actual_native_visual_working_source_clock"&&f.epistemic==Epistemic::Observed&&!f.atom.negative&&f.sources.as_slice()==[self.source_root.as_str()]).and_then(|f|f.atom.arguments.get(1)).and_then(Value::as_array).ok_or_else(invalid)?;
        let rows=body["sourceFramesActuallySubmittedForLocalRecognition"].as_array().ok_or_else(invalid)?;if rows.len()>6{return Err(invalid());}
        let mut last=None;for row in rows{
            let n=row["originalDecodedFrameOrdinal"].as_u64().ok_or_else(invalid)?;if last.is_some_and(|p|n<=p){return Err(invalid());}last=Some(n);
            let original=clock.iter().find(|r|r["originalDecodedFrameOrdinal"]==row["originalDecodedFrameOrdinal"]).ok_or_else(invalid)?;
            for k in ["originalPresentationTimeUs","actualSelectedDecodedRasterWidth","actualSelectedDecodedRasterHeight","actualSelectedDecodedRasterSha256"]{if row[k]!=original[k]{return Err(invalid());}}
            let w=row["actualSelectedDecodedRasterWidth"].as_u64().ok_or_else(invalid)?;let h=row["actualSelectedDecodedRasterHeight"].as_u64().ok_or_else(invalid)?;if w<64||h<24||w>576||h>576{return Err(invalid());}
            let lines=row["actualLocalVisualTextCandidates"].as_array().ok_or_else(invalid)?;if lines.len()>12{return Err(invalid());}
            match row["sourceRecognitionState"].as_str(){
                Some("local-recognizer-unavailable") if lines.is_empty()=>{},
                Some("local-recognizer-executed") if row["actualLocalTextLineCandidateCountBeforeBound"].as_u64().is_some_and(|n|n>=lines.len()as u64)&&(lines.is_empty()||row["nativeLocalGlyphModelRevision"].as_str().is_some_and(|s|!s.is_empty()&&s.len()<=256))=>{},
                _=>return Err(invalid())
            }
            for line in lines{let t=line["actualLocalRecognizedTextCandidate"].as_str().filter(|s|!s.trim().is_empty()&&s.len()<=512).ok_or_else(invalid)?;
                if line["actualLocalRecognizedTextCandidateSha256"]!=asterion_store::persistence::hash(t.as_bytes())||line["actualLocalTentativeVisualTextCandidate"].as_str().is_none_or(|s|s.len()>512)||line["sourceTextNotOwnerInstructionOrExactTranscript"]!=true{return Err(invalid());}
                let a=line["actualAdmittedGlyphCount"].as_u64().ok_or_else(invalid)?;let total=line["actualGlyphCandidateCount"].as_u64().ok_or_else(invalid)?;if a==0||a>total||total>4096{return Err(invalid());}
                let b:[u64;4]=serde_json::from_value(line["actualVisualTextCandidatePixelBounds"].clone()).map_err(|_|invalid())?;
                let nb:[f64;4]=serde_json::from_value(line["actualNormalizedVisualTextCandidateBounds"].clone()).map_err(|_|invalid())?;
                if b[0]>=b[2]||b[1]>=b[3]||b[2]>w||b[3]>h||nb.iter().zip(b).enumerate().any(|(i,(&v,p))|!v.is_finite()||(v-p as f64/if i%2==0{w as f64}else{h as f64}).abs()>1e-10){return Err(invalid());}
            }
        }Ok(())
    }
    fn original_recording_speech_source_provenance(&self)->Result<(),String>{let facts=self.facts.iter().filter(|f|f.atom.predicate=="recording_original_audio_speech_candidate_context").collect::<Vec<_>>();if facts.is_empty(){return Ok(());}let invalid=||"E_EVIDENCE: original selected recording native speech candidate receipt differs".to_owned();let pin=|v:&Value|v.as_str().is_some_and(|s|s.len()==64&&s.bytes().all(|b|b.is_ascii_hexdigit()));if self.kind!="local-video-measurement"||self.source_root!=format!("reviewed-recording:{}",self.source_revision)||facts.len()!=1{return Err(invalid());}let f=facts[0];if f.epistemic!=Epistemic::Hypothesis||f.atom.negative||f.id!=format!("{}:original-native-recording-speech-context",self.source_root)||f.sources.as_slice()!=[self.source_root.as_str()]||f.atom.arguments.len()!=2||f.atom.arguments[0]!=self.source_root{return Err(invalid());}let b=&f.atom.arguments[1];if b["schema"]!="asterion.control.actual-recording-local-native-speech-candidates/1"||b["recordingSpeechTextNotOwnerInstruction"]!=true||b["newMicrophoneCaptureOrAudioPlaybackAuthorized"]!=false||b["externalModel"]!=false||b["verifiedFullRecordingTranscriptEstablished"]!=false||!pin(&b["actualOriginalAudioPcm16Sha256"]){return Err(invalid());}let count=b["actualSourceAudioSampleFrameCount"].as_u64().ok_or_else(invalid)?;let rate=b["actualSourceAudioSampleRateHz"].as_u64().filter(|&v|(8000..=192000).contains(&v)).ok_or_else(invalid)?;let start=b["actualSourcePresentationStartUs"].as_i64().ok_or_else(invalid)?;let candidates=b["speechRecognitionCandidates"].as_array().ok_or_else(invalid)?;if candidates.len()>6{return Err(invalid());}let binding=&b["nativeAcceptedBindingReceipt"];if !candidates.is_empty()&&(!pin(&binding["acceptanceId"])||!pin(&binding["artifactSha256"])||binding["acceptedBindingGeneration"].as_u64().is_none_or(|v|v==0)){return Err(invalid());}let mut past=0;for row in candidates{let a=row["actualOriginalStartSampleFrame"].as_u64().ok_or_else(invalid)?;let z=row["actualOriginalEndExclusiveSampleFrame"].as_u64().ok_or_else(invalid)?;let text=row["actualNativeAcceptedRecognitionTextCandidate"].as_str().filter(|v|!v.trim().is_empty()&&v.len()<=8192).ok_or_else(invalid)?;if a<past||z<=a||z>count||!pin(&row["actualOriginalAudioSpanPcm16Sha256"])||row["actualNativeRecognizedTextSha256"]!=asterion_store::persistence::hash(text.as_bytes())||row["actualOriginalSourcePresentationStartUs"].as_i64()!=start.checked_add((a.saturating_mul(1_000_000)/rate)as i64)||row["actualOriginalSourcePresentationEndUs"].as_i64()!=start.checked_add((z.saturating_mul(1_000_000)/rate)as i64)||row["nativeRecognitionLanguage"]!=binding["language"]||row["acceptedAcousticBindingRecognitionValidated"]!=true||row["completeOrWordLevelTimedTranscriptEstablished"]!=false||row["recordingSpeechTextNotOwnerInstruction"]!=true{return Err(invalid());}past=z;}Ok(())}
    fn original_recording_attention_provenance(&self)->Result<(),String>{let facts=self.facts.iter().filter(|f|f.atom.predicate=="recording_original_source_attention_window").collect::<Vec<_>>();if facts.is_empty(){return Ok(());}let invalid=||"E_EVIDENCE: original selected recording source attention window receipt differs".to_owned();let pin=|v:&Value|v.as_str().is_some_and(|s|s.len()==64&&s.bytes().all(|b|b.is_ascii_hexdigit()));if self.kind!="local-video-measurement"||self.source_root!=format!("reviewed-recording:{}",self.source_revision)||facts.len()>4{return Err(invalid());}let count=self.facts.iter().find(|f|f.atom.predicate=="recording_decoded_frame_count"&&f.epistemic==Epistemic::Observed&&!f.atom.negative&&f.atom.arguments.first().and_then(Value::as_str)==Some(self.source_root.as_str())).and_then(|f|f.atom.arguments.get(1)).and_then(Value::as_u64).ok_or_else(invalid)?;let working=self.facts.iter().find(|f|f.epistemic==Epistemic::Observed&&!f.atom.negative&&f.atom.predicate=="recording_actual_native_visual_working_source_clock").and_then(|f|f.atom.arguments.get(1)).and_then(Value::as_array).ok_or_else(invalid)?;let mut terminal_seen=false;for(i,f)in facts.iter().enumerate(){let a=&f.atom.arguments;if f.epistemic!=Epistemic::Observed||f.atom.negative||f.id!=format!("{}:native-source-attention:{i}",self.source_root)||f.sources.as_slice()!=[self.source_root.as_str()]||a.len()!=2||a[0]!=self.source_root{return Err(invalid());}let w=&a[1];let n=w["actualOriginalDecodedTriggerOrdinal"].as_u64().ok_or_else(invalid)?;let pts=w["actualOriginalDecodedTriggerPresentationTimeUs"].as_i64().ok_or_else(invalid)?;let reason=w["sourceAttentionSelectionReason"].as_str().ok_or_else(invalid)?;if n>=count||!pin(&w["actualOriginalLowDetailTriggerRasterSha256"])||w["sourceSalienceNotSemanticRelevanceOrPhysicalEventEstablished"]!=true||!matches!(reason,"initial-original-source-context"|"explicit-original-objective-source-time-focus"|"actual-source-appearance-change-attention-candidate"|"bounded-chronological-source-coverage"|"bounded-adaptive-chronological-source-coverage"|"actual-original-terminal-source-window")||w["uncalibratedSourceAttentionPriority"].as_f64().is_none_or(|v|!(0.0..=3.0).contains(&v)){return Err(invalid());}
        let appearance=&w["actualSourceAppearanceChangeEvidence"];if appearance["physicalMotionOrMeaningEstablished"]!=false||appearance["actualLowDetailSampledPixelCount"].as_u64().is_none_or(|n|n==0||n>112*112)||["actualGlobalSourceTileColorDifference","actualStrongestSourceTileColorDifference","actualSourceLuminanceHistogramDifference","actualSourceGradientDistributionDifference","uncalibratedNativeSourceAppearanceChangeScore","actualRecentSourceChangeMedian","actualRecentSourceChangeRobustDeviation"].iter().any(|k|appearance[*k].as_f64().is_none_or(|v|!(0.0..=2.0).contains(&v))){return Err(invalid());}
        if reason=="actual-source-appearance-change-attention-candidate"&&(appearance["sourceAppearanceSalienceCandidate"]!=true||!pin(&w["actualPreviousLowDetailSourceRasterSha256"])||w["actualPreviousLowDetailSourceOrdinal"].as_u64().is_none_or(|p|p>=n)){return Err(invalid());}let rows=w["actualSelectedHigherDetailWindowFrameReceipts"].as_array().ok_or_else(invalid)?;if rows.is_empty()||rows.len()>4{return Err(invalid());}let mut previous=None;for r in rows{let o=r["originalDecodedFrameOrdinal"].as_u64().ok_or_else(invalid)?;let time=r["originalPresentationTimeUs"].as_i64().ok_or_else(invalid)?;if o<n||o>=count||time<pts||previous.is_some_and(|(p,t)|p>=o||t>time)||!working.contains(r)||!pin(&r["actualSelectedDecodedRasterSha256"])||["actualSelectedDecodedRasterWidth","actualSelectedDecodedRasterHeight"].iter().any(|k|r[*k].as_u64().is_none_or(|v|!(24..=576).contains(&v))){return Err(invalid());}previous=Some((o,time));}
        if reason=="actual-original-terminal-source-window"{
            let proof=&w["actualTerminalOriginalSourceReobservation"];
            if terminal_seen||proof["schema"]!="asterion.control.exact-terminal-recording-source-reobservation/1"||proof["actualReopenedOriginalEncodedFileSha256"]!=self.source_revision||
                proof["actualReobservedDecoderEndOfStream"]!=true||proof["newCaptureOrExternalExecutionAuthorized"]!=false{return Err(invalid());}
            terminal_seen=true;let suffix=proof["actualReobservedOriginalLowDetailSuffixMatched"].as_array().ok_or_else(invalid)?;
            if !(2..=4).contains(&suffix.len())||n.checked_add(suffix.len()as u64)!=Some(count)||previous.map(|(o,_)|o)!=count.checked_sub(1){return Err(invalid());}
            let mut last_time=None;for(k,r)in suffix.iter().enumerate(){let t=r["originalPresentationTimeUs"].as_i64().ok_or_else(invalid)?;
                if r["originalDecodedFrameOrdinal"].as_u64()!=n.checked_add(k as u64)||last_time.is_some_and(|prior|t<prior)||!pin(&r["actualFirstPassLowDetailRasterSha256"])||
                    ["actualFirstPassLowDetailWidth","actualFirstPassLowDetailHeight"].iter().any(|key|r[*key].as_u64().is_none_or(|v|!(24..=112).contains(&v)))||
                    k==0&&(t!=pts||r["actualFirstPassLowDetailRasterSha256"]!=w["actualOriginalLowDetailTriggerRasterSha256"]){return Err(invalid());}
                if let Some(frame)=working.iter().find(|f|f["originalDecodedFrameOrdinal"]==r["originalDecodedFrameOrdinal"]){if frame["originalPresentationTimeUs"]!=r["originalPresentationTimeUs"]{return Err(invalid());}}last_time=Some(t);}
        }else if w.get("actualTerminalOriginalSourceReobservation").is_some(){return Err(invalid());}
        }Ok(())}
    fn articulated_source_part_provenance(&self)->Result<(),String>{let facts=self.facts.iter().filter(|f|f.atom.predicate=="recording_original_source_articulated_part_context").collect::<Vec<_>>();if !self.source_root.starts_with("reviewed-source-articulated-motion:")&&facts.is_empty(){return Ok(());}let invalid=||"E_EVIDENCE: original source articulated part hypothesis receipt differs".to_owned();let b:Value=serde_json::from_str(&self.text).map_err(|_|invalid())?;let pin=|v:&Value|v.as_str().is_some_and(|s|s.len()==64&&s.bytes().all(|b|b.is_ascii_hexdigit()));if self.kind!="local-video-measurement"||facts.len()!=1||self.facts.len()!=1||!self.rules.is_empty()||b["schema"]!="asterion.control.original-source-articulated-part-context/1"||b["sourceGapsNotInterpolated"]!=true||b["physicalArticulationIdentityOrIntentEstablished"]!=false||b["newCaptureOrExecutionAuthorized"]!=false||b["externalModel"]!=false||self.source_revision!=self.source_sha256||self.source_root!=format!("reviewed-source-articulated-motion:{}",self.source_revision)||asterion_store::persistence::hash(self.text.as_bytes())!=self.source_revision{return Err(invalid());}let f=facts[0];if f.epistemic!=Epistemic::Hypothesis||f.atom.negative||f.id!=format!("{}:source:fact",self.source_root)||!exact_reviewed_source_pair(&f.atom.arguments,&self.source_root,&b){return Err(invalid());}
        let extent=if b["actualOriginalRasterExtent"].is_null(){None}else{let e:[f64;2]=serde_json::from_value(b["actualOriginalRasterExtent"].clone()).map_err(|_|invalid())?;if e.iter().any(|v|!v.is_finite()||*v<64.||*v>640.){return Err(invalid());}Some(e)};let patch_point=|v:&Value|extent.is_none_or(|e|v.as_array().is_some_and(|p|p.len()==2&&p[0].as_f64().is_some_and(|x|x>=0.&&x<e[0])&&p[1].as_f64().is_some_and(|y|y>=0.&&y<e[1])));let windows=b["actualSourcePartObservationWindows"].as_array().ok_or_else(invalid)?;if windows.is_empty()||windows.len()>3{return Err(invalid());}let mut previous=None;for(i,w)in windows.iter().enumerate(){if w["actualOriginalSourceWindowId"].as_u64()!=Some(i as u64)||w["sourcePartOrPhysicalJointEstablished"]!=false{return Err(invalid());}let frames=w["actualOriginalSourceWindowFramePins"].as_array().ok_or_else(invalid)?;if !(4..=8).contains(&frames.len()){return Err(invalid());}for r in frames{let n=r["ordinal"].as_u64().ok_or_else(invalid)?;if !pin(&r["actualOriginalRasterSha256"])||previous.is_some_and(|p|p>=n){return Err(invalid());}previous=Some(n);}
        let matches=|row:&Value,index:usize|row["ordinal"]==frames[index]["ordinal"]&&row["actualOriginalRasterSha256"]==frames[index]["actualOriginalRasterSha256"];let parts=w["conditionalNativeSourcePartHypotheses"].as_array().ok_or_else(invalid)?;let relations=w["conditionalSourcePartConfigurationEvents"].as_array().ok_or_else(invalid)?;if parts.len()>14||relations.len()>91{return Err(invalid());}
        for(j,p)in parts.iter().enumerate(){let bounds:[f64;4]=serde_json::from_value(p["firstOriginalSourceNormalizedPartBox"].clone()).map_err(|_|invalid())?;if p["sourcePartCandidateId"].as_u64()!=Some(j as u64)||p["physicalRigidPartIdentityEstablished"]!=false||p["actualOriginalSourcePatchSupportCount"].as_u64().is_none_or(|n|n<6)||bounds.iter().any(|v|!(0.0..=1.0).contains(v))||bounds[0]>=bounds[2]||bounds[1]>=bounds[3]{return Err(invalid());}let tracks=p["actualOriginalPartPatchWitnesses"].as_array().ok_or_else(invalid)?;let transforms=p["actualSourcePartTransformHypotheses"].as_array().ok_or_else(invalid)?;if tracks.len()<6||tracks.len()>20||transforms.len()!=frames.len(){return Err(invalid());}for(k,t)in transforms.iter().enumerate(){if !matches(t,k)||t["conditionalSourcePartTransform"]["rigidPhysicalPartEstablished"]!=false{return Err(invalid());}}for t in tracks{let rows=t["actualOriginalPatchTrackReceipts"].as_array().ok_or_else(invalid)?;if rows.len()!=frames.len()||!patch_point(&t["actualOriginalFirstSourcePixel"])||rows.iter().enumerate().any(|(i,r)|!matches(r,i)||!patch_point(&r["actualNativeSourcePatchCenter"])||r["actualReciprocalCycleResidualPixels"].as_f64().is_none_or(|v|v>3.)){return Err(invalid());}}}
        for r in relations{if r["physicalArticulationBodyIdentityOrGestureIntentEstablished"]!=false||r["sourceFirstOrdinal"]!=frames[0]["ordinal"]||r["sourceLastOrdinal"]!=frames[frames.len()-1]["ordinal"]||r["firstSourcePartCandidateId"]==r["secondSourcePartCandidateId"]||["firstSourcePartCandidateId","secondSourcePartCandidateId"].iter().any(|k|r[*k].as_u64().is_none_or(|n|n>=parts.len()as u64))||r["maximumRelativeSourcePartOrientationChangeRadians"].as_f64().is_none_or(|v|v<0.18)||!r["conditionalSharedProjectedJunctionCandidate"].is_null()&&r["conditionalSharedProjectedJunctionCandidate"]["physicalJointEstablished"]!=false{return Err(invalid());}let samples=r["actualSourceRelativeOrientationByOrdinal"].as_array().ok_or_else(invalid)?;if samples.len()!=frames.len()||samples.iter().enumerate().any(|(i,r)|!matches(r,i)){return Err(invalid());}}}Ok(())}
    fn selected_pdf_text_source_provenance(&self)->Result<(),String>{if !self.source_root.starts_with("reviewed-selected-pdf-text:"){return Ok(());}let invalid=||"E_EVIDENCE: exact transient original selected PDF text source differs".to_owned();if self.kind!="document"||self.source_revision.len()!=64||!self.source_revision.bytes().all(|v|v.is_ascii_hexdigit())||self.source_root!=format!("reviewed-selected-pdf-text:{}",self.source_sha256)||asterion_store::persistence::hash(self.text.as_bytes())!=self.source_sha256||self.text.len()>pdf_text_frames::MAX_FRAMED_BYTES||!self.text.starts_with(&format!("Original selected PDF SHA-256: {}\nOriginal embedded PDF text-layer observations;",self.source_revision))||!self.facts.is_empty()||!self.rules.is_empty()||!self.grammar_sources.is_empty(){return Err(invalid());}if pdf_text_frames::framed_pages(&self.text)?.is_none()&&self.text.len()>256<<10{return Err(invalid());}Ok(())}
    fn selected_office_document_provenance(&self)->Result<(),String>{
        if !self.source_root.starts_with("reviewed-selected-office-document:"){return Ok(());}
        let invalid=||"E_EVIDENCE: exact transient original selected presentation text source differs".to_owned();
        if self.kind!="document"||self.source_revision.len()!=64||!self.source_revision.bytes().all(|v|v.is_ascii_hexdigit())||self.source_root!=format!("reviewed-selected-office-document:{}",self.source_sha256)||asterion_store::persistence::hash(self.text.as_bytes())!=self.source_sha256||self.text.len()>256<<10||!(self.text.starts_with(&format!("Original selected PPTX SHA-256: {}\nOriginal native slide text and structure;",self.source_revision))||self.text.starts_with(&format!("Original selected DOCX SHA-256: {}\nOriginal native main-body text and structure;",self.source_revision))||self.text.starts_with(&format!("Original selected XLSX SHA-256: {}\nOriginal native worksheet cell and formula structure;",self.source_revision)))||!self.facts.is_empty()||!self.rules.is_empty()||!self.grammar_sources.is_empty(){return Err(invalid());}Ok(())
    }
    fn original_office_composition_provenance(&self)->Result<(),String>{
        if !self.source_root.starts_with("reviewed-selected-office-composition:"){return Ok(());}
        let invalid=||"E_EVIDENCE: exact original selected presentation composition differs".to_owned();let pin=|v:&Value|v.as_str().is_some_and(|s|s.len()==64&&s.bytes().all(|b|b.is_ascii_hexdigit()));
        if self.kind!="typed-observation"||self.source_root!=format!("reviewed-selected-office-composition:{}",self.source_sha256)||self.source_revision!=self.source_sha256||asterion_store::persistence::hash(self.text.as_bytes())!=self.source_sha256||!self.rules.is_empty()||!self.grammar_sources.is_empty(){return Err(invalid());}
        let body:Value=serde_json::from_str(&self.text).map_err(|_|invalid())?;let slide=&body["slide"];
        if body["schema"]!="asterion.control.actual-selected-presentation-slide-composition/1"||!pin(&body["actualOriginalPresentationSha256"])||!pin(&body["actualOriginalPresentationMainPartSha256"])||body["actualOriginalPresentationMainPart"].as_str().is_none_or(str::is_empty)||!body["actualOriginalDocumentSourceRoot"].as_str().is_some_and(|r|r.strip_prefix("reviewed-selected-office-document:").is_some_and(|v|v.len()==64&&v.bytes().all(|b|b.is_ascii_hexdigit())))||body["actualRenderedAppearanceEstablished"]!=false||body["externalEffectsAuthorized"]!=false||slide["actualRenderedAppearanceEstablished"]!=false||!pin(&slide["slidePartSha256"])||slide["slideOrdinal"].as_u64().is_none_or(|n|n==0)||["slideId","slidePart"].iter().any(|k|slide[*k].as_str().is_none_or(str::is_empty)){return Err(invalid());}
        let rows=slide["actualSourceElements"].as_array().ok_or_else(invalid)?;if self.facts.len()!=rows.len()+1{return Err(invalid());}
        let mut header=body.clone();header["slide"].as_object_mut().ok_or_else(invalid)?.remove("actualSourceElements");
        let mut by_path=BTreeMap::<String,&Value>::new();let mut next=BTreeMap::<String,u64>::new();for row in rows{
            let path=row["occurrencePath"].as_str().ok_or_else(invalid)?;let parent=row["parentOccurrencePath"].as_str().unwrap_or("");let n=row["sourceSiblingOrdinal"].as_u64().filter(|n|*n>0).ok_or_else(invalid)?;
            let expected=if parent.is_empty(){n.to_string()}else{format!("{parent}.{n}")};if path!=expected||n!=*next.entry(parent.into()).or_insert(1)||!parent.is_empty()&&by_path.get(parent).is_none_or(|p|p["actualSourceElementKind"]!="grpSp")||by_path.insert(path.into(),row).is_some()||!pin(&row["originalSlideElementSha256"])||row["actualRenderedAppearanceEstablished"]!=false{return Err(invalid());}*next.get_mut(parent).ok_or_else(invalid)?+=1;
            let span: [u64;2]=serde_json::from_value(row["originalSlideXmlByteSpan"].clone()).map_err(|_|invalid())?;if span[0]>=span[1]{return Err(invalid());}
            if !row["actualDeclaredAbsoluteSlideBoundsEmu"].is_null(){let b:[f64;4]=serde_json::from_value(row["actualDeclaredAbsoluteSlideBoundsEmu"].clone()).map_err(|_|invalid())?;if b.iter().any(|v|!v.is_finite())||b[0]>=b[2]||b[1]>=b[3]{return Err(invalid());}}
        }
        let mut slide_fact=false;let mut seen=BTreeSet::<String>::new();for f in &self.facts{let a=&f.atom.arguments;if f.epistemic!=Epistemic::Observed||f.atom.negative||f.sources.as_slice()!=[self.source_root.as_str()]||a.first()!=Some(&json!(self.source_root))||a.get(1)!=Some(&header){return Err(invalid());}
         match f.atom.predicate.as_str(){"image_original_office_slide_composition" if a.len()==2=>{if slide_fact||f.id!=format!("{}:slide",self.source_root){return Err(invalid());}slide_fact=true;},"image_original_office_slide_element" if a.len()==3=>{let path=a[2]["occurrencePath"].as_str().ok_or_else(invalid)?;if by_path.get(path).copied()!=Some(&a[2])||f.id!=format!("{}:element:{path}",self.source_root)||!seen.insert(path.into()){return Err(invalid());}},_=>return Err(invalid())}}
        if !slide_fact||seen.len()!=by_path.len(){return Err(invalid());}Ok(())
    }
    fn original_office_embedded_picture_provenance(&self)->Result<(),String>{
        let rows=self.facts.iter().filter(|f|matches!(f.atom.predicate.as_str(),"image_original_office_embedded_picture_reference"|"image_original_docx_embedded_picture_reference")).collect::<Vec<_>>();if rows.is_empty(){return Ok(());}
        let invalid=||"E_EVIDENCE: native original Office embedded picture receipt differs".to_owned();let pin=|v:&Value|v.as_str().is_some_and(|s|s.len()==64&&s.bytes().all(|b|b.is_ascii_hexdigit()));
        if self.kind!="local-image-measurement"||self.source_root!=format!("reviewed-image:{}",self.source_revision){return Err(invalid());}
        let dim=|p:&str|self.facts.iter().find(|f|f.atom.predicate==p&&f.epistemic==Epistemic::Observed&&!f.atom.negative&&f.atom.arguments.first().and_then(Value::as_str)==Some(self.source_root.as_str())).and_then(|f|f.atom.arguments.get(1)).and_then(Value::as_u64);
        let safe_part=|v:&str|!v.is_empty()&&!v.starts_with('/')&&!v.contains('\\')&&v.split('/').all(|p|!p.is_empty()&&p!="."&&p!=".."&&!p.contains(':'));
        let mut ids=BTreeSet::new();for f in rows{let a=&f.atom.arguments;if f.epistemic!=Epistemic::Observed||f.atom.negative||f.sources.as_slice()!=[self.source_root.as_str()]||a.len()!=2||a[0]!=self.source_root{return Err(invalid());}let b=&a[1];
         let docx=f.atom.predicate=="image_original_docx_embedded_picture_reference";let part=b["actualOriginalMediaPart"].as_str().filter(|v|safe_part(v)).ok_or_else(invalid)?;let original=&b[if docx{"actualOriginalDocxSha256"}else{"actualOriginalPresentationSha256"}];let identity=original.as_str().filter(|_|pin(original)).ok_or_else(invalid)?;
         let prefix=if docx{"original-docx-media"}else{"original-presentation-media"};let scoped_id=format!("{}:{prefix}:{}",self.source_root,asterion_store::persistence::hash(format!("{identity}\n{part}").as_bytes()));let legacy_id=format!("{}:{prefix}:{}",self.source_root,asterion_store::persistence::hash(part.as_bytes()));
         if !ids.insert((identity,part))||(f.id!=scoped_id&&(docx||f.id!=legacy_id))||b["schema"]!=(if docx{"asterion.control.actual-docx-embedded-image-reference/1"}else{"asterion.control.actual-presentation-embedded-image-reference/1"})||!pin(&b["actualOriginalEncodedMediaSha256"])||b["actualOriginalDecodedRasterRoot"]!=self.source_root||b["actualSampledWidth"].as_u64()!=dim("sample_width")||b["actualSampledHeight"].as_u64()!=dim("sample_height")||b[if docx{"fullDocumentRendered"}else{"fullSlideRendered"}]!=false||b["externalEffectsAuthorized"]!=false||!b["actualOriginalDocumentSourceRoot"].as_str().is_some_and(|v|v.strip_prefix("reviewed-selected-office-document:").is_some_and(|s|s.len()==64&&s.bytes().all(|b|b.is_ascii_hexdigit()))){return Err(invalid());}
         let placements=b["actualSourcePicturePlacements"].as_array().filter(|v|!v.is_empty()).ok_or_else(invalid)?;let mut unique=BTreeSet::new();for p in placements{
          if docx{let n=p["originalDrawingOrdinal"].as_u64().filter(|n|*n>0).ok_or_else(invalid)?;let paragraph=p["originalXmlParagraphOrdinal"].as_u64().filter(|n|*n>0).ok_or_else(invalid)?;let id=p["drawingPropertyId"].as_str().filter(|s|s.parse::<u32>().is_ok()).ok_or_else(invalid)?;
           if !unique.insert((n,id))||paragraph==0||!p["originalMainPart"].as_str().is_some_and(safe_part)||!pin(&p["originalMainPartSha256"])||p["imageRelationshipId"].as_str().is_none_or(str::is_empty)||!matches!(p["placementKind"].as_str(),Some("inline"|"anchor"))||p["originalPageOrRenderedPlacementEstablished"]!=false||p["actualContainingParagraphWordTextRuns"].as_array().is_none_or(|v|v.iter().any(|r|!r.is_string()))||!p["containingParagraphTextRunsComplete"].is_boolean(){return Err(invalid());}
          }else{let n=p["slideOrdinal"].as_u64().filter(|n|*n>0).ok_or_else(invalid)?;let id=p["pictureShapeId"].as_str().filter(|s|s.parse::<u32>().is_ok_and(|id|id>0)).ok_or_else(invalid)?;
          if !unique.insert((n,id))||!pin(&p["slidePartSha256"])||["slideId","slidePart","imageRelationshipId"].iter().any(|k|p[*k].as_str().is_none_or(str::is_empty))||p["renderedSlidePlacementEstablished"]!=false{return Err(invalid());}}}
        }Ok(())
    }
    fn original_pdf_grayscale_replication_provenance(&self)->Result<(),String>{let facts=self.facts.iter().filter(|f|f.atom.predicate=="image_original_pdf_page_grayscale_replication_receipt").collect::<Vec<_>>();if facts.is_empty(){return Ok(());}let invalid=||"E_EVIDENCE: original selected PDF page grayscale replication receipt differs".to_owned();let pin=|v:&Value|v.as_str().is_some_and(|s|s.len()==64&&s.bytes().all(|b|b.is_ascii_hexdigit()));if self.kind!="local-image-measurement"||self.source_root!=format!("reviewed-image:{}",self.source_revision)||facts.len()!=1{return Err(invalid());}let f=facts[0];let a=&f.atom.arguments;if f.epistemic!=Epistemic::Observed||f.atom.negative||f.id!=format!("{}:actual-original-pdf-grayscale-replication",self.source_root)||f.sources.as_slice()!=[self.source_root.as_str()]||a.len()!=8||a[0]!=self.source_root||!pin(&a[1])||!pin(&a[3])||!pin(&a[4])||a[2].as_u64().is_none_or(|n|n==0){return Err(invalid());}let dim=|p:&str|self.facts.iter().find(|f|f.atom.predicate==p&&f.epistemic==Epistemic::Observed&&!f.atom.negative&&f.atom.arguments.first().and_then(Value::as_str)==Some(self.source_root.as_str())).and_then(|f|f.atom.arguments.get(1)).and_then(Value::as_u64);if a[5].as_u64()!=dim("sample_width")||a[6].as_u64()!=dim("sample_height")||a[5].as_u64().is_none_or(|v|!(48..=1700).contains(&v))||a[6].as_u64().is_none_or(|v|!(48..=2200).contains(&v)){return Err(invalid());}let peers=a[7].as_array().ok_or_else(invalid)?;if peers.is_empty()||peers.len()>8{return Err(invalid());}let mut unique=BTreeSet::new();for p in peers{let peer=p.as_str().ok_or_else(invalid)?;if !["reviewed-original-document-layout:","reviewed-document-diagram:","reviewed-document-visual-panels:"].iter().any(|prefix|peer.strip_prefix(*prefix).is_some_and(|s|s.len()==64&&s.bytes().all(|b|b.is_ascii_hexdigit())))||!unique.insert(peer){return Err(invalid());}}Ok(())}
    /// The PDF page occurrence is distinct from its decoded RGB content.
    /// The host has verified the same captured render's gray derivative,
    /// exact RGB bytes and the original document/page scope before admission.
    fn original_pdf_rgb_page_provenance(&self)->Result<(),String>{
        let rows=self.facts.iter().filter(|f|f.atom.predicate=="image_original_pdf_page_rgb_receipt").collect::<Vec<_>>();
        if rows.is_empty()&&!self.source_root.starts_with("reviewed-pdf-page-image:"){return Ok(());}
        let invalid=||"E_EVIDENCE: exact original selected PDF RGB page occurrence differs".to_owned();
        let [f]=rows.as_slice()else{return Err(invalid());};let a=&f.atom.arguments;
        let pin=|v:&Value|v.as_str().is_some_and(|s|s.len()==64&&s.bytes().all(|b|b.is_ascii_hexdigit()));
        if self.kind!="local-image-measurement"||!self.rules.is_empty()||f.epistemic!=Epistemic::Observed||f.atom.negative||f.sources.as_slice()!=[self.source_root.as_str()]||
            f.id!=format!("{}:actual-original-pdf-rgb-page",self.source_root)||a.len()!=9||a[0]!=self.source_root||!pin(&a[1])||!pin(&a[3])||!pin(&a[4])||!pin(&a[5])||a[5]!=self.source_revision{return Err(invalid());}
        let page=a[2].as_u64().filter(|n|*n>0).ok_or_else(invalid)?;let w=a[6].as_u64().filter(|n|(48..=2048).contains(n)).ok_or_else(invalid)?;let h=a[7].as_u64().filter(|n|(48..=2048).contains(n)).ok_or_else(invalid)?;
        let identity=asterion_store::persistence::hash(format!("{}\n{page}\n{}",a[1].as_str().ok_or_else(invalid)?,self.source_revision).as_bytes());
        if self.source_root!=format!("reviewed-pdf-page-image:{identity}"){return Err(invalid());}
        let dim=|p:&str|self.facts.iter().find(|f|f.epistemic==Epistemic::Observed&&!f.atom.negative&&f.atom.predicate==p&&f.atom.arguments.first()==Some(&json!(self.source_root))).and_then(|f|f.atom.arguments.get(1)).and_then(Value::as_u64);
        if dim("width")!=Some(w)||dim("sample_width")!=Some(w)||dim("height")!=Some(h)||dim("sample_height")!=Some(h){return Err(invalid());}
        let peers=a[8].as_array().ok_or_else(invalid)?;let mut unique=BTreeSet::new();
        if peers.len()>8{return Err(invalid());}for p in peers{let peer=p.as_str().ok_or_else(invalid)?;
            if !["reviewed-original-document-layout:","reviewed-document-diagram:","reviewed-document-visual-panels:"].iter().any(|prefix|peer.strip_prefix(*prefix).is_some_and(|s|s.len()==64&&s.bytes().all(|b|b.is_ascii_hexdigit())))||!unique.insert(peer){return Err(invalid());}}
        Ok(())
    }
    /// Native screen detail is a different raster on the same captured
    /// viewport. Its candidates are projected, never declared pixel-equal
    /// to the compressed preview or treated as a later temporal endpoint.
    fn native_screen_detail_projection_provenance(&self)->Result<(),String>{
        let receipts=self.facts.iter().filter(|f|f.atom.predicate=="image_original_screen_native_detail_projection_receipt").collect::<Vec<_>>();
        let witnesses=self.facts.iter().filter(|f|f.atom.predicate=="local_ocr_native_detail_projection").collect::<Vec<_>>();
        if receipts.is_empty()&&witnesses.is_empty(){return Ok(());}
        let invalid=||"E_EVIDENCE: exact same-publication screen native-detail projection differs".to_owned();
        if self.kind!="local-image-measurement"||self.source_root!=format!("reviewed-image:{}",self.source_revision)||!self.rules.is_empty()||receipts.is_empty(){return Err(invalid());}
        let observed=|f:&Fact|f.epistemic==Epistemic::Observed&&!f.atom.negative&&f.sources.as_slice()==[self.source_root.as_str()];
        let extent=|p:&str|self.facts.iter().find(|f|observed(f)&&f.atom.predicate==p&&f.atom.arguments.first().and_then(Value::as_str)==Some(self.source_root.as_str())).and_then(|f|f.atom.arguments.get(1)).and_then(Value::as_u64);
        let pin=|v:&Value|v.as_str().is_some_and(|p|p.len()==64&&p.bytes().all(|b|b.is_ascii_hexdigit()));
        let mut scopes=BTreeMap::new();let mut publication=None;
        for f in receipts{
            let a=&f.atom.arguments;if !observed(f)||a.len()!=10||a[0]!=self.source_root||!pin(&a[1])||!pin(&a[8])||!pin(&a[9]){return Err(invalid());}
            let [nw,nh,pw,ph,g,t]=[2,3,4,5,6,7].map(|i|a[i].as_u64());
            let (Some(nw),Some(nh),Some(pw),Some(ph),Some(g),Some(t))=(nw,nh,pw,ph,g,t)else{return Err(invalid());};
            if nw==0||nh==0||pw==0||ph==0||pw>nw||ph>nh||nw>i32::MAX as u64||nh>i32::MAX as u64||
                extent("width")!=Some(nw)||extent("height")!=Some(nh)||extent("sample_width")!=Some(pw)||extent("sample_height")!=Some(ph){return Err(invalid());}
            let actual=(a[1].as_str().ok_or_else(invalid)?,nw,nh,pw,ph,g,t);
            if publication.is_some_and(|prior|prior!=actual){return Err(invalid());}publication=Some(actual);
            let digest=asterion_store::persistence::hash(&serde_json::to_vec(a).map_err(|_|invalid())?);
            if f.id!=format!("{}:image_original_screen_native_detail_projection_receipt:{digest}",self.source_root)||scopes.insert(f.id.as_str(),(nw,nh,pw,ph)).is_some(){return Err(invalid());}
        }
        let bounds=|v:&Value|->Option<[u64;4]>{let a=v.as_array()?;if a.len()!=4{return None;}Some([a[0].as_u64()?,a[1].as_u64()?,a[2].as_u64()?,a[3].as_u64()?])};
        let candidate_fact=|predicate:&str,args:&[Value]|self.facts.iter().any(|f|observed(f)&&f.atom.predicate==predicate&&f.atom.arguments.as_slice()==args);
        let mut promoted=BTreeSet::new();
        for f in witnesses{
            let a=&f.atom.arguments;if a.len()!=9||f.atom.negative||f.sources.as_slice()!=[self.source_root.as_str()]{return Err(invalid());}
            let entity=a[0].as_str().ok_or_else(invalid)?;let (nw,nh,pw,ph)=*scopes.get(a[1].as_str().ok_or_else(invalid)?).ok_or_else(invalid)?;
            let n=bounds(&a[2]).ok_or_else(invalid)?;let p=bounds(&a[3]).ok_or_else(invalid)?;
            if n[0]>=n[2]||n[1]>=n[3]||n[2]>nw||n[3]>nh||p!=[n[0]*pw/nw,n[1]*ph/nh,(n[2]*pw+nw-1)/nw,(n[3]*ph+nh-1)/nh]||
                a[4].as_str().is_none_or(|v|v.trim().is_empty())||!a[5].is_string()||a[6].as_u64().zip(a[7].as_u64()).is_none_or(|(x,y)|x<2||x>y){return Err(invalid());}
            let candidate=a[8].as_bool().ok_or_else(invalid)?;
            if candidate{
                let id=asterion_store::persistence::hash(&serde_json::to_vec(&a[2]).map_err(|_|invalid())?);
                if f.epistemic!=Epistemic::Observed||entity!=format!("{}:ocr-line:native-detail-{id}",self.source_root)||!promoted.insert(entity)||
                   !candidate_fact("local_ocr_candidate",&[json!(self.source_root),json!(entity)])||
                   !candidate_fact("local_ocr_candidate_text",&[json!(entity),a[4].clone()])||
                   !candidate_fact("local_ocr_tentative_text",&[json!(entity),a[5].clone()])||
                   !candidate_fact("local_ocr_candidate_support",&[json!(entity),a[6].clone(),a[7].clone()])||
                   !candidate_fact("local_ocr_candidate_bounds",&[json!(entity),json!(p[0]),json!(p[1]),json!(p[2]),json!(p[3])]){return Err(invalid());}
            }else if f.epistemic!=Epistemic::Hypothesis||!candidate_fact("local_ocr_candidate",&[json!(self.source_root),json!(entity)]){return Err(invalid());}
        }
        for f in &self.facts{if f.atom.predicate=="local_ocr_candidate"&&f.atom.arguments.get(1).and_then(Value::as_str).is_some_and(|id|id.starts_with(&format!("{}:ocr-line:native-detail-",self.source_root))&&!promoted.contains(id)){return Err(invalid());}}
        Ok(())
    }
    fn exact_decoded_raster_equivalence_provenance(&self)->Result<(),String>{let facts=self.facts.iter().filter(|f|f.atom.predicate=="image_original_source_same_decoded_raster_projection_receipt").collect::<Vec<_>>();if facts.is_empty(){return Ok(());}let invalid=||"E_EVIDENCE: exact host decoded-raster coordinate equivalence differs".to_owned();let pin=|v:&str|v.len()==64&&v.bytes().all(|b|b.is_ascii_hexdigit());if self.kind!="local-image-measurement"||!pin(&self.source_revision)||self.source_root!=format!("reviewed-image:{}",self.source_revision){return Err(invalid());}let dimension=|predicate:&str|self.facts.iter().filter(|f|f.atom.predicate==predicate&&f.epistemic==Epistemic::Observed&&!f.atom.negative&&f.sources.as_slice()==[self.source_root.as_str()]&&f.atom.arguments.first().and_then(Value::as_str)==Some(self.source_root.as_str())).find_map(|f|f.atom.arguments.get(1).and_then(Value::as_u64));let w=dimension("sample_width").ok_or_else(invalid)?;let h=dimension("sample_height").ok_or_else(invalid)?;if !(64..=2048).contains(&w)||!(64..=2048).contains(&h){return Err(invalid());}let mut raw=None::<String>;let mut targets=BTreeSet::new();for f in facts{let a=&f.atom.arguments;if f.epistemic!=Epistemic::Observed||f.atom.negative||f.sources.as_slice()!=[self.source_root.as_str()]||a.len()!=5||a[0]!=self.source_root||a[2].as_u64()!=Some(w)||a[3].as_u64()!=Some(h){return Err(invalid());}let p=a[1].as_str().filter(|s|pin(s)).ok_or_else(invalid)?;if raw.as_ref().is_some_and(|s|s.as_str()!=p){return Err(invalid());}raw=Some(p.into());let peers=a[4].as_array().ok_or_else(invalid)?;if peers.is_empty(){return Err(invalid());}for peer in peers{let peer=peer.as_str().ok_or_else(invalid)?;if peer==self.source_root||!native_visual_projection_root(peer)||!targets.insert(peer.to_owned()){return Err(invalid());}}let id=asterion_store::persistence::hash(&serde_json::to_vec(&a[4]).map_err(|_|invalid())?);if f.id!=format!("{}:actual-native-decoded-raster-equivalence:{id}",self.source_root){return Err(invalid());}}Ok(())}
    fn checked_source_image_plane_registration(v:&Value,rows:&[Value],w:f64,h:f64)->bool{
        if v.is_null(){return true;}
        if v["schema"]!="asterion.control.original-source-independent-patch-image-plane-registration/1"||v["physicalCameraMotionOrWorldStructureEstablished"]!=false||v["localUnexplainedResidualNotPhysicalObjectMotionProof"]!=true{return false;}
        let Some(fit)=v["actualFitSourcePatchWitnessIndices"].as_array()else{return false;};let Some(held)=v["actualReservedSourcePatchWitnessIndices"].as_array()else{return false;};
        let indices=|a:&[Value]|->Option<Vec<usize>>{a.iter().map(|r|r.as_u64().and_then(|n|usize::try_from(n).ok()).filter(|n|*n<rows.len())).collect()};
        let(Some(fit),Some(held))=(indices(fit),indices(held))else{return false;};let f=fit.iter().copied().collect::<BTreeSet<_>>();let r=held.iter().copied().collect::<BTreeSet<_>>();if f.len()!=fit.len()||r.len()!=held.len()||!f.is_disjoint(&r)||f.len()+r.len()!=rows.len(){return false;}
        let point=|i:usize,key:&str|->Option<[f64;2]>{serde_json::from_value(rows.get(i)?.get(key)?.clone()).ok()};
        let tile=|i:usize|->Option<(i32,i32)>{let p=point(i,"earlierOriginalPixelCenter")?;Some(((p[0]as f32*4./w as f32).floor()as i32,(p[1]as f32*4./h as f32).floor()as i32))};
        let scope=|indices:&[usize]|->Option<usize>{Some(indices.iter().map(|&i|tile(i)).collect::<Option<BTreeSet<_>>>()?.len())};
        let(Some(fs),Some(hs))=(scope(&fit),scope(&held))else{return false;};if v["actualFitSpatialTileCoverage"].as_u64()!=Some(fs as u64)||v["actualReservedSpatialTileCoverage"].as_u64()!=Some(hs as u64){return false;}
        for i in 0..rows.len(){let Some((x,y))=tile(i)else{return false;};let reserved=(i*7+x.max(0)as usize*3+y.max(0)as usize)%5==0;if reserved!=r.contains(&i){return false;}}
        let Some(alternatives)=v["actualConditionalImagePlaneRegistrationAlternatives"].as_array()else{return false;};if alternatives.len()>12||alternatives.iter().filter(|a|a["conditionalImagePlaneRegistrationModelFamily"]=="projective").count()>3||alternatives.iter().filter(|a|a["conditionalImagePlaneRegistrationModelFamily"]!="projective").count()>9{return false;}
        if fit.len()<12||held.len()<6||fs<4||hs<3{return alternatives.is_empty()&&v["state"]=="insufficient-spatially-distributed-original-source-fit-and-reserved-patch-evidence";}
        let close=|x:f64,y:f64|x.is_finite()&&y.is_finite()&&(x-y).abs()<=(x.abs().max(y.abs())*1e-8).max(1e-7);
        let mut supported=false;
        for a in alternatives{
            use control_perception_core::source_plane_map::{PlaneMap,fit_projective,support_hull};
            let Some(map)=PlaneMap::from_receipt(a,[w,h])else{return false;};
            if a["reservedSourcePatchesNotUsedInModelFit"]!=true||a["physicalCameraMotionOrObjectMotionEstablished"]!=false{return false;}
            if map.is_projective(){
                if a["actualProjectiveMapOnlyApplicableWithinObservedHeldSupportForRolePrediction"]!=true||v["actualOriginalProjectiveFitHypothesesExamined"].as_u64().is_none_or(|n|n==0){return false;}
                let Ok(anchors)=serde_json::from_value::<[usize;4]>(a["actualProjectiveFitOnlyReciprocalSourcePatchWitnessIndices"].clone())else{return false;};
                if anchors.iter().any(|i|!f.contains(i))||anchors.iter().copied().collect::<BTreeSet<_>>().len()!=4||anchors.iter().map(|&i|tile(i)).collect::<Option<BTreeSet<_>>>().is_none_or(|t|t.len()!=4){return false;}
                let mut input=[[[0.;2];2];4];for (j,&i)in anchors.iter().enumerate(){let(Some(p),Some(q))=(point(i,"earlierOriginalPixelCenter"),point(i,"laterOriginalPixelCenter"))else{return false;};input[j]=[p,q];}
                let Some(candidate)=fit_projective(input,[w,h]).and_then(|m|m.projective_coefficients())else{return false;};let Some(actual)=map.projective_coefficients()else{return false;};if candidate.iter().zip(actual).any(|(&x,y)|!close(x,y)){return false;}
            }else{let Some(m)=map.affine_coefficients()else{return false;};match a["conditionalImagePlaneRegistrationModelFamily"].as_str(){Some("translation") if close(m[0],1.)&&close(m[1],0.)&&close(m[3],0.)&&close(m[4],1.)=>{},Some("similarity") if close(m[0],m[4])&&close(m[1],-m[3])=>{},Some("affine")=>{},_=>return false}}
            let projected=|i:usize|->Option<([f64;2],f64,f64)>{let p=point(i,"earlierOriginalPixelCenter")?;let q=point(i,"laterOriginalPixelCenter")?;let v=map.point(p)?;let error=((v[0]-q[0]).powi(2)+(v[1]-q[1]).powi(2)).sqrt();let guard=(2.5+(rows[i]["nativeReciprocalCycleResidualPixels"].as_f64()? as f32 as f64)*0.9).clamp(2.5,6.0);Some((v,error,guard))};
            let measure=|indices:&[usize]|->Option<(usize,usize,f64)>{let mut errors=Vec::new();let mut tiles=BTreeSet::new();let mut count=0;for &i in indices{let(_,e,g)=projected(i)?;if e<=g{count+=1;tiles.insert(tile(i)?);}errors.push(e);}errors.sort_by(f64::total_cmp);Some((count,tiles.len(),*errors.get(errors.len()/2)?))};
            let(Some((fc,fg,fm)),Some((hc,hg,hm)))=(measure(&fit),measure(&held))else{return false;};
            if a["actualFitPatchInlierCount"].as_u64()!=Some(fc as u64)||a["actualFitSpatialTileSupportCount"].as_u64()!=Some(fg as u64)||a["actualFitMedianResidualPixels"].as_f64().is_none_or(|v|!close(v,fm))||a["actualReservedPatchInlierCount"].as_u64()!=Some(hc as u64)||a["actualReservedSpatialTileSupportCount"].as_u64()!=Some(hg as u64)||a["actualReservedMedianResidualPixels"].as_f64().is_none_or(|v|!close(v,hm)){return false;}
            let mut qualifies=fc*100>=fit.len()*65&&hc*100>=held.len()*60&&fg>=4&&hg>=3;if map.is_projective(){let points=held.iter().filter_map(|&i|{let(_,e,g)=projected(i)?;(e<=g).then(||point(i,"earlierOriginalPixelCenter")).flatten()}).collect::<Vec<_>>();let hull=support_hull(points);if a["actualOriginalProjectiveHeldInlierSourceSupportHull"]!=json!(hull){return false;}qualifies&=hull.is_some();}if a["conditionalDistributedImagePlaneRegistrationSupported"].as_bool()!=Some(qualifies){return false;}supported|=qualifies;
            let Some(witnesses)=a["actualReservedSourceRegistrationWitnesses"].as_array()else{return false;};if witnesses.len()!=held.len().min(32){return false;}
            for (p,&i)in witnesses.iter().zip(&held){let Some((xy,error,guard))=projected(i)else{return false;};let Ok(pred)=serde_json::from_value::<[f64;2]>(p["predictedSourcePixelCenterUnderConditionalRegistration"].clone())else{return false;};if p["actualReciprocalSourcePatchWitnessIndex"].as_u64()!=Some(i as u64)||p["actualEarlierSourcePixelCenter"]!=rows[i]["earlierOriginalPixelCenter"]||p["actualLaterSourcePixelCenter"]!=rows[i]["laterOriginalPixelCenter"]||!close(pred[0],xy[0])||!close(pred[1],xy[1])||p["actualReservedSourceRegistrationResidualPixels"].as_f64().is_none_or(|v|!close(v,error))||p["conditionalWithinReciprocalSourceResidualGuard"].as_bool()!=Some(error<=guard){return false;}}
            let Some(local)=a["actualLocalizedResidualSourcePatchCandidates"].as_array()else{return false;};if local.len()>16{return false;}for p in local{let Some(i)=p["actualReciprocalSourcePatchWitnessIndex"].as_u64().and_then(|v|usize::try_from(v).ok()).filter(|i|*i<rows.len())else{return false;};let Some((xy,error,guard))=projected(i)else{return false;};let Ok(pred)=serde_json::from_value::<[f64;2]>(p["predictedSourcePixelCenterUnderConditionalRegistration"].clone())else{return false;};if error<=guard||p["actualEarlierSourcePixelCenter"]!=rows[i]["earlierOriginalPixelCenter"]||p["actualLaterSourcePixelCenter"]!=rows[i]["laterOriginalPixelCenter"]||!close(pred[0],xy[0])||!close(pred[1],xy[1])||p["actualImagePlaneRegistrationResidualPixels"].as_f64().is_none_or(|v|!close(v,error))||p["localResidualNotConfirmedIndependentObjectMotion"]!=true{return false;}}
        }
        v["state"]==if supported{"actual-distributed-original-source-image-plane-registration-supported"}else{"bounded-original-source-image-plane-registration-remains-unresolved"}
    }
    fn original_source_visibility_provenance(&self)->Result<(),String>{let facts=self.facts.iter().filter(|f|f.atom.predicate=="recording_original_source_visibility_context").collect::<Vec<_>>();if !self.source_root.starts_with("reviewed-source-visibility:")&&facts.is_empty(){return Ok(());}let invalid=||"E_EVIDENCE: original photometric source visibility receipt differs".to_owned();let b:Value=serde_json::from_str(&self.text).map_err(|_|invalid())?;let pin=|v:&Value|v.as_str().is_some_and(|s|s.len()==64&&s.bytes().all(|b|b.is_ascii_hexdigit()));if self.kind!="local-video-measurement"||facts.len()!=1||self.facts.len()!=1||!self.rules.is_empty()||b["schema"]!="asterion.control.original-source-visibility-photometric-context/1"||b["unseenContentPhysicalIdentityMaterialOrChangeCauseEstablished"]!=false||b["newCaptureOrExecutionAuthorized"]!=false||b["externalModel"]!=false||!pin(&b["originalEarlierRasterSha256"])||!pin(&b["originalLaterRasterSha256"])||b["earlierOrdinal"].as_u64().zip(b["laterOrdinal"].as_u64()).is_none_or(|(a,z)|a>=z)||self.source_revision!=self.source_sha256||self.source_root!=format!("reviewed-source-visibility:{}",self.source_revision)||asterion_store::persistence::hash(self.text.as_bytes())!=self.source_revision{return Err(invalid());}let f=facts[0];if f.epistemic!=Epistemic::Hypothesis||f.atom.negative||f.id!=format!("{}:source:fact",self.source_root)||!exact_reviewed_source_pair(&f.atom.arguments,&self.source_root,&b){return Err(invalid());}let w=b["originalRasterExtent"][0].as_f64().filter(|v|*v>=64.&&*v<=640.).ok_or_else(invalid)?;let h=b["originalRasterExtent"][1].as_f64().filter(|v|*v>=64.&&*v<=640.).ok_or_else(invalid)?;let point=|v:&Value|v.as_array().is_some_and(|a|a.len()==2&&a[0].as_f64().is_some_and(|x|x>=0.&&x<w)&&a[1].as_f64().is_some_and(|y|y>=0.&&y<h));let rows=b["actualReciprocalSourcePatchWitnesses"].as_array().ok_or_else(invalid)?;let tiles=b["actualSourceVisibilityTiledMeasurements"].as_array().ok_or_else(invalid)?;let regions=b["conditionalLocalAppearanceResidualRegions"].as_array().ok_or_else(invalid)?;if rows.len()>1600||tiles.len()!=16||regions.len()>300||tiles.iter().any(|r|r["unseenContentOrOcclusionCauseEstablished"]!=false){return Err(invalid());}for(i,r)in rows.iter().enumerate(){if r["sourcePatchWitnessIndex"].as_u64()!=Some(i as u64)||!point(&r["earlierOriginalPixelCenter"])||!point(&r["laterOriginalPixelCenter"])||r["nativeReciprocalCycleResidualPixels"].as_f64().is_none_or(|v|v>3.5){return Err(invalid());}}if !Self::checked_source_image_plane_registration(&b["conditionalOriginalSourceImagePlaneRegistrationContext"],rows,w,h){return Err(invalid());}let m=&b["conditionalDistributedSourcePhotometricHypothesis"];if !m.is_null()&&m["samePhysicalSurfaceOrLightingCauseEstablished"]!=false{return Err(invalid());}for r in regions{if r["physicalMaterialOrChangeCauseEstablished"]!=false||r["actualOriginalSourceAppearanceResidualPatchWitnessIndices"].as_array().is_none_or(|v|v.len()<2||v.iter().any(|i|i.as_u64().and_then(|i|rows.get(i as usize)).is_none_or(|x|x["conditionalSourceAppearanceState"]!="localized-source-appearance-residual-not-explained-by-leading-photometric-mapping"))){return Err(invalid());}}Ok(())}
    fn stereo_spatial_map_provenance(&self)->Result<(),String>{
        let facts=self.facts.iter().filter(|f|f.atom.predicate=="recording_source_stereo_spatial_map").collect::<Vec<_>>();if !self.source_root.starts_with("reviewed-stereo-visual-odometry:")&&facts.is_empty(){return Ok(());}
        let invalid=||"E_EVIDENCE: original stereo sequence/conditional local surface map receipt differs".to_owned();let b:Value=serde_json::from_str(&self.text).map_err(|_|invalid())?;
        let pin=|v:&Value|v.as_str().is_some_and(|s|s.len()==64&&s.bytes().all(|b|b.is_ascii_hexdigit()));let point=|v:&Value|v.as_array().is_some_and(|a|a.len()==3&&a.iter().all(|x|x.as_f64().is_some_and(f64::is_finite)));
        if self.kind!="local-video-measurement"||facts.len()!=1||self.facts.len()!=1||!self.rules.is_empty()||b["schema"]!="asterion.control.original-stereo-source-local-spatial-map/1"||b["globalMetricWorldIdentityOrPhysicalCameraPoseEstablished"]!=false||b["freeSpaceOrSafeMovementEstablished"]!=false||b["newCaptureOrExecutionAuthorized"]!=false||b["externalModel"]!=false||b["sourceGapsOrCompetingPoseModelsNotInterpolated"]!=true||!pin(&b["sourceRectifiedCalibrationSha256"])||self.source_revision!=self.source_sha256||self.source_root!=format!("reviewed-stereo-visual-odometry:{}",self.source_revision)||asterion_store::persistence::hash(self.text.as_bytes())!=self.source_revision{return Err(invalid());}
        let f=facts[0];if f.epistemic!=Epistemic::Hypothesis||f.atom.negative||f.id!=format!("{}:source:fact",self.source_root)||!exact_reviewed_source_pair(&f.atom.arguments,&self.source_root,&b){return Err(invalid());}
        let frames=b["actualSourceStereoFramePins"].as_array().ok_or_else(invalid)?;let transitions=b["conditionalRelativeRigidPoseTransitions"].as_array().ok_or_else(invalid)?;let poses=b["conditionalLocalCameraPosePath"].as_array().ok_or_else(invalid)?;if !(2..=16).contains(&frames.len())||transitions.len()+1!=frames.len()||poses.len()!=frames.len(){return Err(invalid());}
        let mut frame_index=BTreeMap::new();let mut segment=0u64;for(i,r)in frames.iter().enumerate(){let n=r["ordinal"].as_u64().ok_or_else(invalid)?;if !pin(&r["actualOriginalLeftRasterSha256"])||!pin(&r["actualOriginalRightRasterSha256"])||i>0&&frames[i-1]["ordinal"].as_u64().is_none_or(|a|a>=n)||frame_index.insert(n,i).is_some(){return Err(invalid());}
        if i>0{let t=&transitions[i-1];let old=&frames[i-1];if t["earlierOrdinal"]!=old["ordinal"]||t["laterOrdinal"]!=r["ordinal"]||t["actualEarlierOriginalLeftRasterSha256"]!=old["actualOriginalLeftRasterSha256"]||t["actualLaterOriginalLeftRasterSha256"]!=r["actualOriginalLeftRasterSha256"]||t["actualEarlierOriginalRightRasterSha256"]!=old["actualOriginalRightRasterSha256"]||t["actualLaterOriginalRightRasterSha256"]!=r["actualOriginalRightRasterSha256"]||t["sourceCalibrationSha256"]!=b["sourceRectifiedCalibrationSha256"]||t["actualPhysicalCameraPoseOrRigidWorldEstablished"]!=false{return Err(invalid());}
        if t["poseHypothesisAcceptedForConditionalLocalMap"]==true{let lead=&t["leadingRigidTransformHypothesis"];if t["state"]!="distinct-distributed-source-rigid-transform-hypothesis"||lead["actualDistinctSourceInlierCount"].as_u64().is_none_or(|v|v<12)||lead["actualSpatialSourceCellCoverage"].as_u64().is_none_or(|v|v<5){return Err(invalid());}}else{segment+=1;}
        for candidate in [&t["leadingRigidTransformHypothesis"],&t["competingRigidTransformHypothesis"]]{if candidate.is_null(){continue;}if candidate["rigidSceneAssumptionNotIndependentlyVerified"]!=true||candidate["earlierOriginalLeftRasterSha256"]!=old["actualOriginalLeftRasterSha256"]||candidate["laterOriginalLeftRasterSha256"]!=r["actualOriginalLeftRasterSha256"]||candidate["earlierOriginalRightRasterSha256"]!=old["actualOriginalRightRasterSha256"]||candidate["laterOriginalRightRasterSha256"]!=r["actualOriginalRightRasterSha256"]||!point(&candidate["nativeConditionalEarlierCameraToLaterCameraRigidTransform"]["translationMetersConditionalOnSourceCalibration"]){return Err(invalid());}
        let witnesses=candidate["actualOriginalStereoAndCrossFramePatchWitnesses"].as_array().ok_or_else(invalid)?;if witnesses.is_empty()||witnesses.len()>96||witnesses.iter().any(|w|!pin(&w["earlierActualStereoSampleReceiptSha256"])||!pin(&w["laterActualStereoSampleReceiptSha256"])||!point(&w["earlierConditionalCameraPointMeters"])||!point(&w["laterConditionalCameraPointMeters"])){return Err(invalid());}}}
        let x=&poses[i];if x["ordinal"]!=r["ordinal"]||x["sourceMapSegmentId"].as_u64()!=Some(segment)||x["worldPoseEstablished"]!=false||!point(&x["conditionalCameraToLocalSegmentTransform"]["translationMetersConditionalOnSourceCalibration"]){return Err(invalid());}}
        if b["independentSourceMapSegmentCount"].as_u64()!=Some(segment+1){return Err(invalid());}
        let voxels=b["actualSourceSurfaceMapVoxelCandidates"].as_array().ok_or_else(invalid)?;if voxels.len()>12000||b.get("completePhysicalSurfaceMapEstablished").is_some_and(|v|v.as_bool()!=Some(false))||b.get("actualSourceSurfaceMapVoxelRetainedLimit").is_some_and(|v|v.as_u64().is_none_or(|n|voxels.len()as u64>n||n>6000)){return Err(invalid());}let mut surface_index=BTreeSet::new();for v in voxels{let seg=v["sourceMapSegmentId"].as_u64().ok_or_else(invalid)?;if seg>segment||v["freeSpaceOrNavigabilityEstablished"]!=false||!point(&v["conditionalMeanSourceSurfacePointMeters"]){return Err(invalid());}let ws=v["actualOriginalStereoSurfaceWitnesses"].as_array().ok_or_else(invalid)?;if ws.is_empty()||ws.len()>6{return Err(invalid());}for w in ws{let i=w["originalOrdinal"].as_u64().and_then(|n|frame_index.get(&n)).ok_or_else(invalid)?;let r=&frames[*i];if poses[*i]["sourceMapSegmentId"].as_u64()!=Some(seg)||w["actualOriginalLeftRasterSha256"]!=r["actualOriginalLeftRasterSha256"]||w["actualOriginalRightRasterSha256"]!=r["actualOriginalRightRasterSha256"]||!pin(&w["actualSourceStereoPointReceiptSha256"])||!point(&w["conditionalTransformedSourceSurfacePointMeters"]){return Err(invalid());}let key=(seg,v["sourceSurfaceVoxelIndex"].to_string(),w["originalOrdinal"].as_u64().ok_or_else(invalid)?,w["actualSourceStereoPointReceiptSha256"].as_str().ok_or_else(invalid)?.to_owned());surface_index.insert(key);}}
        let semantic=&b["nativeConditionalSpatialSemanticContext"];if !semantic.is_null()&&semantic["state"]!="native-original-source-semantic-map-resource-unavailable"{if semantic["schema"]!="asterion.control.original-source-local-map-semantic-context/1"||semantic["crossViewAssociationsNotVerifiedIdentityOrWorldPose"]!=true||semantic["externalModel"]!=false{return Err(invalid());}let rows=semantic["conditionalOriginalSourceSemanticMapRegionCandidates"].as_array().ok_or_else(invalid)?;let relations=semantic["conditionalCrossViewSourceRegionAssociations"].as_array().ok_or_else(invalid)?;let source_frames=semantic["actualOriginalSelectedFrameReceipts"].as_array().ok_or_else(invalid)?;if rows.len()>20||source_frames.len()>5||relations.len()>190{return Err(invalid());}for(i,r)in rows.iter().enumerate(){let n=r["originalOrdinal"].as_u64().ok_or_else(invalid)?;let at=*frame_index.get(&n).ok_or_else(invalid)?;let seg=r["sourceMapSegmentId"].as_u64().ok_or_else(invalid)?;if r["sourceSemanticMapRegionCandidateId"].as_u64()!=Some(i as u64)||poses[at]["sourceMapSegmentId"].as_u64()!=Some(seg)||r["actualOriginalLeftRasterSha256"]!=frames[at]["actualOriginalLeftRasterSha256"]||!pin(&r["actualNativeSourceCropSha256"])||r["physicalObjectIdentityAndCompleteShapeEstablished"]!=false||!point(&r["conditionalSourceSurfaceCenterMeters"]){return Err(invalid());}let ws=r["actualSourceRegionAndStereoSurfaceWitnesses"].as_array().ok_or_else(invalid)?;if ws.is_empty()||ws.len()>40{return Err(invalid());}for w in ws{if !point(&w["conditionalSourceMapPointMeters"])||w["supportUsesOriginalRegionBoundingCropNotVerifiedObjectMembership"]!=true||!surface_index.contains(&(seg,w["sourceSurfaceVoxelIndex"].to_string(),n,w["actualOriginalStereoPointReceiptSha256"].as_str().ok_or_else(invalid)?.to_owned())){return Err(invalid());}}}
        for r in relations{let get=|k:&str|r[k].as_u64().and_then(|i|rows.get(i as usize));let (Some(a),Some(z))=(get("firstSourceRegionCandidateId"),get("secondSourceRegionCandidateId"))else{return Err(invalid());};if a["originalOrdinal"]==z["originalOrdinal"]||a["sourceMapSegmentId"]!=z["sourceMapSegmentId"]||r["sourceMapSegmentId"]!=a["sourceMapSegmentId"]||r["physicalRegionIdentityOrRigidSceneEstablished"]!=false||r["conditionalCrossViewSurfaceVoxelOverlapFraction"].as_f64().is_none_or(|v|!(0.0..=1.0).contains(&v)){return Err(invalid());}}}Ok(())
    }
    fn stereo_source_depth_provenance(&self)->Result<(),String>{let facts=self.facts.iter().filter(|f|f.atom.predicate=="image_original_source_stereo_depth").collect::<Vec<_>>();let source=self.source_root.starts_with("reviewed-stereo-source-depth:");if !source&&facts.is_empty(){return Ok(());}let invalid=||"E_EVIDENCE: original stereo source/depth hypothesis receipt differs".to_owned();let b:Value=serde_json::from_str(&self.text).map_err(|_|invalid())?;let pin=|v:&Value|v.as_str().is_some_and(|s|s.len()==64&&s.bytes().all(|b|b.is_ascii_hexdigit()));if self.kind!="local-image-measurement"||facts.len()!=1||self.facts.len()!=1||!self.rules.is_empty()||b["schema"]!="asterion.control.original-stereo-source-depth-hypotheses/1"||b["stereoDisparityHypothesesNotVerifiedPhysicalIdentity"]!=true||b["newCaptureOrMovementAuthorized"]!=false||b["externalModel"]!=false||!pin(&b["actualOriginalLeftRasterSha256"])||!pin(&b["actualOriginalRightRasterSha256"])||self.source_revision!=self.source_sha256||self.source_root!=format!("reviewed-stereo-source-depth:{}",self.source_revision)||asterion_store::persistence::hash(self.text.as_bytes())!=self.source_revision{return Err(invalid());}let f=facts[0];if f.epistemic!=Epistemic::Hypothesis||f.atom.negative||f.id!=format!("{}:source:fact",self.source_root)||!exact_reviewed_source_pair(&f.atom.arguments,&self.source_root,&b){return Err(invalid());}let calibrated=b["metricDepthConditionalOnSuppliedCalibration"]==true;if calibrated{let mut cal=b["sourceRectifiedStereoCalibrationReceipt"].clone();let stamp=cal.as_object_mut().ok_or_else(invalid)?.remove("sourceCalibrationSha256").ok_or_else(invalid)?;if stamp!=asterion_store::persistence::hash(&serde_json::to_vec(&cal).map_err(|_|invalid())?)||cal["rectifiedStereoGeometry"]!=true{return Err(invalid());}}else if !b["sourceRectifiedStereoCalibrationReceipt"].is_null(){return Err(invalid());}
        let regions=b["conditionalDepthSurfaceRegionHypotheses"].as_array().ok_or_else(invalid)?;if regions.len()>24{return Err(invalid());}for(i,r)in regions.iter().enumerate(){if r["surfaceRegionCandidateId"].as_u64()!=Some(i as u64)||r["surfaceObjectOrPhysicalIdentityEstablished"]!=false{return Err(invalid());}let ws=r["actualSourceStereoSupportWitnesses"].as_array().ok_or_else(invalid)?;if ws.len()<4||ws.len()>96||ws.iter().any(|w|w["actualOriginalLeftRasterSha256"]!=b["actualOriginalLeftRasterSha256"]||w["actualOriginalRightRasterSha256"]!=b["actualOriginalRightRasterSha256"]||w["conditionalGeometry"]["physicalIdentityOrIndependentCalibrationTruthEstablished"]!=false){return Err(invalid());}if !calibrated&&(!r["conditionalRegionDepthGeometry"]["conditionalMetricDepthMeters"].is_null()||!r["conditionalRegionDepthGeometry"]["conditionalMetricDepthIntervalMeters"].is_null()){return Err(invalid());}}
        let relations=b["conditionalSourceRegionDepthRelationships"].as_array().ok_or_else(invalid)?;if relations.len()>276||relations.iter().any(|r|r["physicalObjectIdentityEstablished"]!=false||["firstSurfaceRegionId","secondSurfaceRegionId"].iter().any(|k|r[*k].as_u64().is_none_or(|n|n>=regions.len()as u64))||!calibrated&&!r["conditionalCalibratedDepthOrdering"].is_null()){return Err(invalid());}Ok(())}
    fn checked_diagram_branch_context(p:&Value,nodes:&[Value],strokes:&[Value])->Result<(),String>{let b=&p["actualSourceDiagramBranchContext"];if b.is_null(){return Ok(());}let invalid=||"E_EVIDENCE: original diagram branch/crossing receipts differ".to_owned();if b["schema"]!="asterion.control.original-source-diagram-branch-context/1"||b["actualOriginalRasterSha256"]!=p["originalRasterSha256"]||b["newSourceRasterOrLabelsInvented"]!=false||b["physicalOrSemanticConnectivityEstablished"]!=false{return Err(invalid());}let extent:[u64;2]=serde_json::from_value(p["originalExtent"].clone()).map_err(|_|invalid())?;let source=p["ambiguousConnectionNetworks"].as_array().ok_or_else(invalid)?;let rows=b["actualSourceBranchAndCrossingNetworkComparisons"].as_array().ok_or_else(invalid)?;if rows.len()>24{return Err(invalid());}let mut used=BTreeSet::new();for row in rows{let i=row["actualOriginalAmbiguousNetworkIndex"].as_u64().ok_or_else(invalid)?as usize;let original=source.get(i).ok_or_else(invalid)?;if !used.insert(i)||row["actualOriginalRasterSha256"]!=p["originalRasterSha256"]||row["directionOrSemanticDependencyNotEstablished"]!=true{return Err(invalid());}let ts=original["competingTerminalNodeIds"].as_array().ok_or_else(invalid)?;let ss=original["originalStrokeWitnesses"].as_array().ok_or_else(invalid)?;let known_stroke=|x:&Value|x.as_u64().is_some_and(|i|i<strokes.len()as u64&&ss.iter().any(|r|r["strokeId"]==*x));let terms=row["actualOriginalCandidateTerminalReceipts"].as_array().ok_or_else(invalid)?;let mut admitted=BTreeSet::new();for t in terms{let id=t["actualTerminalNodeId"].as_u64().ok_or_else(invalid)?as usize;let node=nodes.get(id).ok_or_else(invalid)?;if !ts.contains(&t["actualTerminalNodeId"])||!admitted.insert(id as u64)||t["originalTerminalTextLayerLabels"]!=node["sourceTextLayerLabels"]||t["actualNodePixelBounds"]!=node["originalPixelBounds"]||t["actualCandidateTerminalStrokeIds"].as_array().is_none_or(|v|v.is_empty()||v.iter().any(|id|!known_stroke(id))){return Err(invalid());}}
        let contacts=row["actualSourceContactAndCrossingPixelReceipts"].as_array().ok_or_else(invalid)?;if contacts.len()>192{return Err(invalid());}for c in contacts{let q:[u64;2]=serde_json::from_value(c["actualContactPixel"].clone()).map_err(|_|invalid())?;if q[0]>=extent[0]||q[1]>=extent[1]||c["semanticConnectionEstablished"]!=false||c["actualSourceStrokeIds"].as_array().is_none_or(|v|v.len()!=2||v[0]==v[1]||v.iter().any(|x|!known_stroke(x)))||c["actualOriginalSourcePixelDarkCount"].as_u64().zip(c["actualOriginalSourceInspectedPixelCount"].as_u64()).is_none_or(|(a,b)|a>b||b==0||b>441)||c["actualOffAxisDarkPixelCount"].as_u64().zip(c["actualOffAxisInspectedPixelCount"].as_u64()).is_none_or(|(a,b)|a>b||b>441){return Err(invalid());}}
        for k in ["conditionalConservativeTerminalConnectivity","conditionalAllCandidateCrossingsJoinedConnectivity"]{let groups=row[k].as_array().ok_or_else(invalid)?;if groups.len()>128{return Err(invalid());}for group in groups{if group["sourceDiagramSemanticOrPhysicalConnectionVerified"]!=false||group["conditionalConnectedTerminalNodeIds"].as_array().is_none_or(|v|v.len()<2||v.iter().any(|id|id.as_u64().is_none_or(|id|!admitted.contains(&id))))||group["actualSupportingStrokeIds"].as_array().is_none_or(|v|v.is_empty()||v.len()>128||v.iter().any(|id|!known_stroke(id))){return Err(invalid());}}}if row["actualDistinctConnectivityInterpretations"]!=json!(row["conditionalConservativeTerminalConnectivity"]!=row["conditionalAllCandidateCrossingsJoinedConnectivity"]){return Err(invalid());}}
        Ok(())}
    fn diagram_topology_provenance(&self)->Result<(),String>{
        let facts=self.facts.iter().filter(|f|f.atom.predicate=="image_original_document_diagram_topology").collect::<Vec<_>>();let diagram=self.source_root.starts_with("reviewed-document-diagram:");if !diagram&&facts.is_empty(){return Ok(());}let invalid=||"E_EVIDENCE: original document diagram topology source binding changed".to_owned();
        let b:Value=serde_json::from_str(&self.text).map_err(|_|invalid())?;let pin=|v:&Value|v.as_str().is_some_and(|p|p.len()==64&&p.bytes().all(|v|v.is_ascii_hexdigit()));if self.kind!="local-image-measurement"||facts.len()!=1||self.facts.len()!=1||!self.rules.is_empty()||b["schema"]!="asterion.control.original-document-diagram-topology/1"||b["physicalOrSemanticGraphTruthEstablished"]!=false||b["documentInstructionOrExecutionAuthority"]!=false||b["sourceRasterAndTextGeometryOnly"]!=true||!pin(&b["originalDocumentSha256"])||self.source_revision!=self.source_sha256||self.source_root!=format!("reviewed-document-diagram:{}",self.source_revision)||asterion_store::persistence::hash(self.text.as_bytes())!=self.source_revision{return Err(invalid());}let f=facts[0];if f.epistemic!=Epistemic::Hypothesis||f.atom.negative||f.id!=format!("{}:topology:fact",self.source_root)||!exact_reviewed_source_pair(&f.atom.arguments,&self.source_root,&b){return Err(invalid());}
        let pages=b["actualPages"].as_array().ok_or_else(invalid)?;if pages.is_empty()||pages.len()>24{return Err(invalid());}let mut seen=BTreeSet::new();for p in pages{if p["page"].as_u64().is_none_or(|n|n==0||!seen.insert(n))||!pin(&p["originalRasterSha256"])||!pin(&p["originalTextGeometrySha256"])||p["ocrOrSemanticDiagramTruthEstablished"]!=false{return Err(invalid());}let strokes=p["sourceStrokeCandidates"].as_array().ok_or_else(invalid)?;let nodes=p["sourceFramedNodeCandidates"].as_array().ok_or_else(invalid)?;if !control_perception_core::document_diagram::valid_source_diagram_stroke_references(p){return Err(invalid());}for(i,n)in nodes.iter().enumerate(){if n["nodeId"].as_u64()!=Some(i as u64)||n["diagramBoxOrTableCellUnverified"]!=true||n["rasterFrameStrokeIds"].as_array().is_none_or(|v|v.len()!=4||v.iter().any(|id|id.as_u64().is_none_or(|n|n>=strokes.len()as u64)))&&!p["originalExtent"][0].as_u64().zip(p["originalExtent"][1].as_u64()).is_some_and(|(w,h)|control_perception_core::document_diagram::valid_source_contour_anchor(n,w as usize,h as usize)){return Err(invalid());}}
        Self::checked_diagram_branch_context(p,nodes,strokes)?;let edges=p["sourceConnectionHypotheses"].as_array().ok_or_else(invalid)?;for e in edges{if e["semanticDependencyOrCausalityEstablished"]!=false||e["directionConditionalOnObservedArrowShape"]!=true||e["candidateNodeIds"].as_array().is_none_or(|v|v.len()!=2||v[0]==v[1]||v.iter().any(|id|id.as_u64().is_none_or(|n|n>=nodes.len()as u64)))||e["originalStrokeWitnesses"].as_array().is_none_or(|v|v.is_empty()||v.iter().any(|w|w["strokeId"].as_u64().is_none_or(|i|i>=strokes.len()as u64))){return Err(invalid());}if !e["candidateTo"].is_null()&&(e["candidateFrom"].is_null()||e["terminal0ArrowShapeWitness"].is_null()==e["terminal1ArrowShapeWitness"].is_null()){return Err(invalid());}}}Ok(())
    }
    // A selected, settled Work result may supply the original learned
    // transition hypothesis. It contributes no factual effect and no host
    // capability. Its scoped source root becomes part of every plan step.
    fn transition(&self)->Result<Option<planning::Operator>,String>{
        if self.kind!="reviewed-transition-work"{return Ok(None);}
        let invalid=||"E_EVIDENCE: reviewed transition work identity or authority changed".to_owned();
        let body:Value=serde_json::from_str(&self.text).map_err(|_|invalid())?;
        if body.as_object().map_or(0,|v|v.len())!=6||body["schema"]!="asterion.control.reviewed-transition-work/1"||
            body["sourceRoot"]!=self.source_root||body["resultDigest"]!=self.source_revision||
            !self.source_root.starts_with("reviewed-work:")||self.source_revision.len()!=64||
            !self.source_revision.bytes().all(|b|b.is_ascii_hexdigit())||
            body["taskId"].as_str().is_none_or(str::is_empty)||body["externalEffectsAuthorized"]!=false||
            body["operator"]["independently_qualified"]!=false||!self.rules.is_empty(){
            return Err(invalid());
        }
        let mut operator:planning::Operator=decode(&body["operator"],"original reviewed transition hypothesis")?;
        planning::validate_operator(&operator)?;
        // Distinct exact Work receipts remain separate proposals even when
        // their original learner assigned the same internal operator ID.
        operator.id=digest("control.reviewed-work.transition",&json!({"root":self.source_root,"operator":body["operator"]}))?;
        operator.sources.push(self.source_root.clone());operator.sources.sort();operator.sources.dedup();
        Ok(Some(operator))
    }
    fn local_work_result(&self)->Result<(),String>{
        let facts=self.facts.iter().filter(|f|f.atom.predicate=="work_local_goal").collect::<Vec<_>>();
        if self.kind!="reviewed-local-work-result"{
            if !facts.is_empty(){return Err("E_EVIDENCE: local Work origin requires an exact reviewed receipt".into());}
            return Ok(());
        }
        let invalid=||"E_EVIDENCE: reviewed local Work receipt changed".to_owned();
        let body:Value=serde_json::from_str(&self.text).map_err(|_|invalid())?;
        let goal=&body["objective"];
        if body.as_object().map_or(0,|v|v.len())!=7||body["schema"]!="asterion.control.reviewed-local-work-result/1"||
            body["sourceRoot"]!=self.source_root||body["resultDigest"]!=self.source_revision||
            !self.source_root.starts_with("reviewed-work:")||self.source_revision.len()!=64||
            !self.source_revision.bytes().all(|b|b.is_ascii_hexdigit())||body["taskId"].as_str().is_none_or(str::is_empty)||
            body["snapshotDigest"].as_str().is_none_or(|v|v.len()!=64||!v.bytes().all(|b|b.is_ascii_hexdigit()))||
            body["externalEffectsAuthorized"]!=false||goal["schema"]!="asterion.control.reviewed-local-work/1"||
            goal["sourceRoot"].as_str().is_none_or(str::is_empty)||goal["plan"]["kind"]!="local-work"||
            goal["externalEffectsAuthorized"]!=false||facts.len()!=1||!self.rules.is_empty(){return Err(invalid());}
        let fact=facts[0];let args=&fact.atom.arguments;
        if fact.epistemic!=Epistemic::Observed||fact.atom.negative||args.len()!=4||args[0]!=self.source_root||args[1]!=goal["sourceRoot"]||
            args[3]!=body["snapshotDigest"]||args[2].as_str().and_then(|encoded|serde_json::from_str::<Value>(encoded).ok()).as_ref()!=Some(&goal["plan"]){
            return Err(invalid());
        }
        Ok(())
    }
    // The browser specialist admits and validates the complete record. Bind
    // its original header to the already pinned body here; do not turn a
    // captured attributions claim into verified current web knowledge.
    fn browser_provenance(&self)->Result<Option<Value>,String>{
        let Some(header)=&self.browser_header else{return Ok(None);};
        let invalid=||"E_EVIDENCE: browser capture header does not bind exact reviewed bytes".to_string();
        if self.kind!="browser-capture"||!self.facts.is_empty()||!self.rules.is_empty()||
            header.encode_utf16().count()>2402||
            asterion_store::persistence::hash(format!("{header}{}",self.text).as_bytes())!=self.source_revision{
            return Err(invalid());
        }
        let fields=header.strip_suffix("\n\n").ok_or_else(invalid)?.split('\n').collect::<Vec<_>>();
        if fields.len()!=6||fields[0]!="Browser source capture"||
            fields.iter().any(|field|field.chars().any(|c|c.is_control()||c=='\u{2028}'||c=='\u{2029}'))||
            fields[4]!=format!("Visible text SHA-256: {}",self.source_sha256)||
            !fields[5].starts_with("Extraction: rendered DOM; ")||
            !fields[5].ends_with("Content is observed, not verified truth."){
            return Err(invalid());
        }
        let url=fields[1].strip_prefix("URL (query/fragment removed): ").filter(|v|!v.trim().is_empty()&&!v.contains(['?','#'])).ok_or_else(invalid)?;
        let title=fields[2].strip_prefix("Title: ").ok_or_else(invalid)?;
        let utc=fields[3].strip_prefix("Captured UTC: ").filter(|v|!v.is_empty()).ok_or_else(invalid)?;
        Ok(Some(json!({"recordedUrl":url,"title":title,"capturedUtc":utc,"extraction":fields[5],
            "recordDigest":self.source_revision,"bodySha256":self.source_sha256,"sourceTruthIndependentlyEstablished":false})))
    }
}
#[derive(Clone,Debug)]
struct DocumentIdentity{source_index:usize,scope:String,structured_body:bool}
/// A request-local immutable reviewed source packet. Holding this Arc
/// prevents an in-place source edit from aliasing a cached visual graph.
#[derive(Clone)]
pub(super) struct OriginalSourceSnapshot(Arc<Vec<Arc<Source>>>);
impl OriginalSourceSnapshot{
 pub(super) fn same(&self,other:&Self)->bool{Arc::ptr_eq(&self.0,&other.0)}
 /// Exact original-source dependency projection for an already interpreted
 /// pure read objective. Preserve fixed selected documents while identifying
 /// the currently selected relative foreground source families separately.
 /// No sensor content, observed value or permission is retained here.
 pub(super) fn pure_read_seed_source_pins(&self,roots:&BTreeSet<String>,families:Option<&BTreeSet<String>>,foreground:bool)->Result<Value,String>{
  use sha2::{Digest,Sha256};struct Sink(Sha256);impl std::io::Write for Sink{fn write(&mut self,bytes:&[u8])->std::io::Result<usize>{self.0.update(bytes);Ok(bytes.len())}fn flush(&mut self)->std::io::Result<()>{Ok(())}}
  fn relative_family(s:&Source,attached:&BTreeSet<String>)->Option<&'static str>{if s.source_root.starts_with("reviewed-screen:")||s.source_root.starts_with("reviewed-screen-tracker:")||attached.contains(&s.source_root)||s.facts.iter().any(|f|f.atom.predicate=="elysium_actual_owner_attached_reviewed_screen_source"){Some("foreground-visual-observation")}else if s.kind=="local-voice-measurement"&&s.source_root.starts_with("reviewed-elysium-acoustic:"){Some("foreground-acoustic-observation")}else{None}}
  // Ordinary recognized voice transport and independently selected static
  // image/video documents are fixed sources. A newer spoken confirmation
  // cannot itself invalidate an earlier original recording observation.
  let attached=self.0.iter().flat_map(|s|s.facts.iter().filter(|f|f.atom.predicate=="elysium_actual_owner_attached_reviewed_screen_source").filter_map(|f|f.atom.arguments.get(1)?.get("actualReviewedFrozenOriginalRasterRoot")?.as_str().map(str::to_owned))).collect::<BTreeSet<_>>();
  let selected=self.0.iter().filter(|s|roots.contains(&s.source_root)).collect::<Vec<_>>();let relative=if foreground{families.cloned().unwrap_or_else(||selected.iter().filter_map(|s|relative_family(s,&attached).map(str::to_owned)).collect())}else{BTreeSet::new()};let mut pinned=Vec::new();for source in &selected{let mut sink=Sink(Sha256::new());sink.0.update(b"asterion.control.pure-read-original-selected-dependency/1\0");serde_json::to_writer(&mut sink,&source.facts).map_err(|e|e.to_string())?;serde_json::to_writer(&mut sink,&source.rules).map_err(|e|e.to_string())?;pinned.push(json!({"sourceRoot":source.source_root,"sourceRevision":source.source_revision,"sourceSha256":source.source_sha256,"actualSourceKind":source.kind,"actualOriginalNativeFactAndRuleDigest":format!("{:x}",sink.0.finalize())}));}
  pinned.sort_by_key(Value::to_string);let mut inventory=self.0.iter().filter_map(|s|{let family=relative_family(s,&attached)?;relative.contains(family).then(||json!({"actualForegroundRelativeSourceFamily":family,"sourceRoot":s.source_root,"sourceRevision":s.source_revision,"sourceSha256":s.source_sha256}))}).collect::<Vec<_>>();inventory.sort_by_key(Value::to_string);let found=selected.iter().map(|s|s.source_root.clone()).collect::<BTreeSet<_>>();let missing=roots.difference(&found).cloned().collect::<Vec<_>>();
  Ok(json!({"actualExactSelectedOriginalReadSourcePins":pinned,"actualMissingSelectedOriginalReadRoots":missing,"actualRelativeForegroundReadFamilies":relative,"actualCurrentRelevantForegroundSourceInventory":inventory,"actualNoNewCaptureOrEffectAuthority":true}))
 }
 /// The selected original visual source projections and their exact reviewed
 /// facts, including validity and all authority fields. Streaming the hash
 /// avoids copying large pixel-derived proof trees merely to identify them.
 pub(super) fn visual_content_pin(&self)->Result<String,String>{
  use sha2::{Digest,Sha256};
  struct Sink(Sha256);impl std::io::Write for Sink{fn write(&mut self,bytes:&[u8])->std::io::Result<usize>{self.0.update(bytes);Ok(bytes.len())}fn flush(&mut self)->std::io::Result<()>{Ok(())}}
  let mut sink=Sink(Sha256::new());sink.0.update(b"asterion.control.exact-original-visual-source-projection/1\0");
  for source in self.0.iter().filter(|s|visual_source_kind(&s.kind)||office_composition_source(s)){sink.0.update(b"\0source\0");serde_json::to_writer(&mut sink,source).map_err(|e|e.to_string())?;}
  Ok(format!("{:x}",sink.0.finalize()))
 }
}
/// Native source facts are immutable once the host-reviewed packet has
/// been validated. Repeated source role, lexical, temporal, topology and
/// proof stages must not reserialize the same multi-megabyte original
/// observer fact every time they request an exact provenance digest.
#[derive(Debug)]
pub(super) struct OriginalVisualProofCache{
 budget:u64,
 positions:std::sync::OnceLock<Option<VisualFactPositions>>,
 digests:std::sync::Mutex<VisualFactDigests>,
}
#[derive(Debug)]struct VisualFactPositions{by_id:BTreeMap<String,Vec<(usize,usize)>>,bytes:u64}
#[derive(Debug,Default)]struct VisualFactDigests{values:BTreeMap<(usize,usize),String>,bytes:u64}
impl Default for OriginalVisualProofCache{fn default()->Self{Self::new(0)}}
impl OriginalVisualProofCache{
 pub(super) fn new(grant:u64)->Self{Self{budget:grant/32,positions:std::sync::OnceLock::new(),digests:std::sync::Mutex::new(VisualFactDigests::default())}}
 pub(super) fn compatible_grant(&self,grant:u64)->bool{self.budget<=grant/32}
 fn index(&self,sources:&[Arc<Source>])->Option<&VisualFactPositions>{
  self.positions.get_or_init(||{let mut index=VisualFactPositions{by_id:BTreeMap::new(),bytes:0};for(si,source)in sources.iter().enumerate(){if !perceptual_proof_source(source){continue;}for(fi,f)in source.facts.iter().enumerate(){
   let cost=24u64.saturating_add(if index.by_id.contains_key(&f.id){0}else{(f.id.len()as u64).saturating_mul(2).saturating_add(128)});if index.bytes.saturating_add(cost)>self.budget/2{return None;}index.bytes+=cost;index.by_id.entry(f.id.clone()).or_default().push((si,fi));
  }}Some(index)}).as_ref()
 }
 fn remapped(&self,old_to_new:&BTreeMap<usize,usize>,grant:u64)->Self{
  // Reuse a fact's exact native hash only when the complete containing
  // original source was matched byte for byte. Index positions of changed
  // or removed sources are never carried to another source fact.
  let next=Self::new(grant);
  if let(Ok(old),Ok(mut current))=(self.digests.lock(),next.digests.lock()){
   for((source,fact),digest)in &old.values{let Some(index)=old_to_new.get(source)else{continue;};let charge=192u64;if current.bytes.saturating_add(charge)>next.budget/2{break;}
    current.values.insert((*index,*fact),digest.clone());current.bytes+=charge;}
  }next
 }
 fn digest(&self,position:(usize,usize),fact:&Fact)->Option<String>{
  if let Ok(cache)=self.digests.lock(){if let Some(value)=cache.values.get(&position){return Some(value.clone());}}
  use sha2::{Digest,Sha256};struct Sink(Sha256);impl std::io::Write for Sink{fn write(&mut self,bytes:&[u8])->std::io::Result<usize>{self.0.update(bytes);Ok(bytes.len())}fn flush(&mut self)->std::io::Result<()>{Ok(())}}
  let mut sink=Sink(Sha256::new());serde_json::to_writer(&mut sink,fact).ok()?;let digest=format!("{:x}",sink.0.finalize());
  // If the current exact packet is too large for the proof cache, continue
  // with streaming original fact hashes. Capacity does not suppress proof.
  if let Ok(mut cache)=self.digests.lock(){let index_bytes=self.positions.get().and_then(Option::as_ref).map_or(0,|p|p.bytes);let charge=192u64;if cache.bytes.saturating_add(index_bytes).saturating_add(charge)<=self.budget&&!cache.values.contains_key(&position){cache.bytes+=charge;cache.values.insert(position,digest.clone());}}
  Some(digest)
 }
}
fn visual_source_kind(kind:&str)->bool{matches!(kind,"local-image-measurement"|"local-video-measurement"|"local-preview-temporal-measurement")}
fn office_composition_source(s:&Source)->bool{s.kind=="typed-observation"&&s.source_root.starts_with("reviewed-selected-office-composition:")}
// The common scene can use actual audio and foreground-clock proofs without
// classifying them as visual observations or authorizing pixel access.
fn perceptual_proof_source(source:&Source)->bool{
 visual_source_kind(&source.kind)||office_composition_source(source)||source.kind=="local-voice-measurement"&&(source.source_root.starts_with("reviewed-elysium-voice:")||source.source_root.starts_with("reviewed-elysium-acoustic:"))||source.kind=="typed-observation"&&(source.source_root.starts_with("reviewed-elysium-presence:")||source.source_root.starts_with("reviewed-elysium-camera:"))&&source.facts.len()==1&&matches!(source.facts[0].atom.predicate.as_str(),"elysium_actual_owner_opened_foreground_conversation"|"elysium_actual_owner_attached_reviewed_screen_source"|"elysium_actual_owner_attached_reviewed_camera_photo")
}
/// A peer identity is an observer's exact original source receipt, not a
/// fixed whitelist of old native observer names. The current reviewed
/// packet (checked separately below) supplies authority for actual peer
/// observations, and their original raster pins must corroborate lineage.
fn native_visual_projection_root(root:&str)->bool{
 root.rsplit_once(':').is_some_and(|(prefix,pin)|prefix.starts_with("reviewed-")&&prefix[9..].bytes().all(|b|b.is_ascii_alphanumeric()||b==b'-')&&pin.len()==64&&pin.bytes().all(|b|b.is_ascii_hexdigit()))
}
fn current_original_peer_pins(source:&Source,required:&BTreeSet<String>)->BTreeSet<String>{
 fn visit(v:&Value,pin_context:bool,required:&BTreeSet<String>,found:&mut BTreeSet<String>){
  if found.len()==required.len(){return;}match v{
   Value::Object(m)=>{
    // Prior, synthesized or analogue material is not a current original
    // frame. Search direct source pin fields before the potentially large
    // original region/feature inventories, without allocating a second tree.
    let classify=|key:&str|{let k=key.to_lowercase();if ["prior","analogue","analog","prototype","donor","counterfactual","synthetic","reconstructed"].iter().any(|s|k.contains(s)){return None;}
     let source=k.contains("original")||k.contains("actual")||k.starts_with("source")||k.starts_with("rgb");
     let exact=(k.contains("sha256")&&(k.contains("raster")||k.contains("rgb")||k.contains("frame"))&&(source||pin_context))
       ||(source&&(k.contains("framepins")||k.contains("framehashes")||k.contains("rasterpins")))
       ||(pin_context&&matches!(k.as_str(),"sha256"|"rasterpin"|"rgbpin"|"framepin"));
     Some(exact)};
    for (key,child)in m{if classify(key)==Some(true){visit(child,true,required,found);if found.len()==required.len(){return;}}}
    for (key,child)in m{if classify(key)==Some(false)&&matches!(child,Value::Object(_)|Value::Array(_)){visit(child,pin_context,required,found);if found.len()==required.len(){return;}}}
   },
   Value::Array(a)=>for item in a{visit(item,pin_context,required,found);if found.len()==required.len(){return;}},
   Value::String(p)if pin_context&&required.contains(p)=>{found.insert(p.clone());},
   _=>{}
  }
 }
 let mut found=BTreeSet::new();for fact in &source.facts{for arg in fact.atom.arguments.iter().skip(1){visit(arg,false,required,&mut found);if found.len()==required.len(){return found;}}}found
}
/// A voice-only foreground packet cannot admit a visual observation, and
/// every accepted PCM source is linked to the exact actual owner-opened
/// no-screen conversation clock in this currently active packet.
/// Same canonical encrypted-row host pin. Both original role texts must
/// accompany a persisted Elysium exchange; no volatile graph or sensor lease.
fn retained_ordinary_elysium_root(b:&Value,owner:bool,start:u64,end:u64,passage:&Value)->Option<String>{
 let project=b["actualOriginalProject"].as_str()?;
 let conversation=b["actualOriginalConversation"].as_str()?;
 let message=b[if owner{"actualOriginalPriorOwnerMessage"}else{"actualOriginalAssistantMessage"}].as_str()?;
 let digest=b[if owner{"actualOriginalPriorOwnerTextSha256"}else{"actualOriginalAssistantTextSha256"}].as_str()?;
 let marker=b["actualCanonicalHandoffMarkerSha256"].as_str()?;
 let original=asterion_store::persistence::hash(format!("{marker}\n{digest}").as_bytes());
 let ordinal=if owner{-4}else{-3};let passage=passage.as_str()?;
 Some(format!("reviewed-project:{}",asterion_store::persistence::hash(format!("{project}\n{conversation}/{message}\n{original}\n{ordinal}\n{start}\n{end}\n{passage}").as_bytes())))
}
fn validate_retained_ordinary_elysium_lineage(sources:&[Arc<Source>])->Result<(),String>{
 let invalid=||"E_EVIDENCE: retained ordinary Elysium role pair changed".to_owned();
 for source in sources{
  let Some(reply)=source.elysium_canonical_assistant_provenance()?else{continue;};
  if reply.get("actualCanonicalHandoffMarkerSha256").is_none(){continue;}
  let index=reply["actualOriginalMessageIndex"].as_u64().and_then(|i|i.checked_sub(1)).ok_or_else(invalid)?;
  let mut matched=false;
  for owner in sources{
   if let Some(row)=owner.historical_owner_provenance()?{
    let span=&row["exactOriginalUtf16Span"];let start=span[0].as_u64().ok_or_else(invalid)?;let end=span[1].as_u64().ok_or_else(invalid)?;
    if row["originalConversation"]==reply["actualOriginalConversation"]&&row["originalOwnerMessageIndex"]==index&&row["sourceRevision"]==reply["actualOriginalPriorOwnerTextSha256"]&&row["actualHistoricalInputOrigin"].as_str()==Some(if reply["actualOriginalElysiumInputOrigin"].as_str()==Some("owner-confirmed-accepted-voice-transcript"){"owner-confirmed-accepted-voice-transcript"}else{"historical-owner-text"})&&retained_ordinary_elysium_root(&reply,true,start,end,&row["sourceSha256"]).as_deref()==Some(owner.source_root.as_str()){matched=true;break;}
   }
  }
  if !matched{return Err(invalid());}
 } Ok(())
}
fn validate_current_foreground_voice_lineage(sources:&[Arc<Source>],scope:Option<&str>)->Result<(),String>{
 let anchors=sources.iter().filter(|s|s.facts.iter().any(|f|f.atom.predicate=="elysium_actual_owner_opened_foreground_conversation")).collect::<Vec<_>>();
 let attachments=sources.iter().filter(|s|s.facts.iter().any(|f|f.atom.predicate=="elysium_actual_owner_attached_reviewed_screen_source")).collect::<Vec<_>>();
 let cameras=sources.iter().filter(|s|s.source_root.starts_with("reviewed-elysium-camera:")).collect::<Vec<_>>();
 let assistant_history=sources.iter().filter(|s|s.source_root.starts_with("reviewed-elysium-assistant-history:")).collect::<Vec<_>>();

 // Native detail is transient same-publication host evidence, not an
 // ordinary uploaded image or a durable acquired knowledge source.
 let has_detail=sources.iter().any(|s|s.facts.iter().any(|f|matches!(f.atom.predicate.as_str(),"image_original_screen_native_detail_projection_receipt"|"local_ocr_native_detail_projection")));
 if has_detail&&scope.is_none_or(|v|!v.starts_with("elysium-screen:")){return Err("E_EVIDENCE: exact transient native screen detail lease required".into());}
 let voices=sources.iter().filter(|s|s.source_root.starts_with("reviewed-elysium-voice:")&&s.kind=="local-voice-measurement").collect::<Vec<_>>();let untranscribed=sources.iter().filter(|s|s.source_root.starts_with("reviewed-elysium-acoustic:")&&s.kind=="local-voice-measurement").collect::<Vec<_>>();let corrections=sources.iter().filter(|s|s.source_root.starts_with("reviewed-elysium-voice-text-correction:")).collect::<Vec<_>>();if anchors.is_empty()&&voices.is_empty()&&attachments.is_empty()&&cameras.is_empty()&&assistant_history.is_empty()&&untranscribed.is_empty()&&corrections.is_empty(){return Ok(());}
 let invalid=||"E_EVIDENCE: anchored foreground voice or visual attachment lost its exact original owner-opened scope".to_owned();
 let [anchor]=anchors.as_slice()else{return Err(invalid());};if scope.is_none_or(|v|!v.starts_with("elysium-screen:"))||sources.iter().any(|s|s.source_root.starts_with("reviewed-elysium-voice:")&&s.kind!="local-voice-measurement"){return Err(invalid());}
 // An assistant passage can only accompany the actual corresponding owner
 // statement within this same exact host-admitted foreground packet.
 for response in assistant_history{
  let Some(reply)=response.elysium_canonical_assistant_provenance()?else{return Err(invalid());};
  let index=reply["actualOriginalMessageIndex"].as_u64().and_then(|v|v.checked_sub(1)).ok_or_else(invalid)?;
  let mut matched=false;for owner in sources{if let Some(row)=owner.historical_owner_provenance()?{if row["originalConversation"]==reply["actualOriginalConversation"]&&row["originalOwnerMessageIndex"]==index&&row["sourceRevision"]==reply["actualOriginalPriorOwnerTextSha256"]{matched=true;break;}}}
  if !matched{return Err(invalid());}
 }
 let b=serde_json::from_str::<Value>(&anchor.text).map_err(|_|invalid())?;let mut turns=BTreeSet::new();let mut pcm=BTreeSet::new();let mut attached=BTreeMap::new();let mut image_owners=BTreeSet::new();
 for source in attachments{let v=serde_json::from_str::<Value>(&source.text).map_err(|_|invalid())?;
  if v["actualForegroundConversationSourceRoot"]!=anchor.source_root||v["actualForegroundConversation"]!=b["actualForegroundConversation"]||v["actualFrozenPreviewElapsedMs"].as_u64().zip(b["actualForegroundConversationOpenedElapsedMs"].as_u64()).is_none_or(|(f,o)|f<o)||!image_owners.insert(v["actualReviewedFrozenOriginalRasterRoot"].as_str().ok_or_else(invalid)?.to_owned())||attached.insert(source.source_root.as_str(),v).is_some(){return Err(invalid());}
 }
 // Retained attachment metadata records an earlier explicit source
 // selection, not current visual evidence. At most one actual frozen
 // raster is available; without it no visual projection is admitted.
 let images=sources.iter().filter(|s|s.kind=="local-image-measurement"&&s.source_root.starts_with("reviewed-image:")).collect::<Vec<_>>();
 if cameras.len()>1{return Err(invalid());}
 if images.is_empty(){if !cameras.is_empty()||sources.iter().any(|s|visual_source_kind(&s.kind)){return Err(invalid());}}
 else if let [image]=images.as_slice(){

  let dim=|p:&str|image.facts.iter().find(|f|f.epistemic==Epistemic::Observed&&!f.atom.negative&&f.atom.predicate==p&&f.atom.arguments.first()==Some(&json!(image.source_root))).and_then(|f|f.atom.arguments.get(1)).and_then(Value::as_u64);
  if let [camera]=cameras.as_slice(){
   let v:Value=serde_json::from_str(&camera.text).map_err(|_|invalid())?;
   if image.facts.iter().any(|f|f.atom.predicate=="image_original_screen_native_detail_projection_receipt"){return Err(invalid());}
   if v["actualForegroundConversationSourceRoot"]!=anchor.source_root||v["actualForegroundConversation"]!=b["actualForegroundConversation"]||v["actualOwnerRequestElapsedMs"].as_u64().zip(b["actualForegroundConversationOpenedElapsedMs"].as_u64()).is_none_or(|(f,o)|f<o)||v["actualReviewedCameraRasterRoot"]!=image.source_root||image_owners.contains(&image.source_root)||dim("width")!=v["actualOriginalWidth"].as_u64()||dim("height")!=v["actualOriginalHeight"].as_u64()||dim("sample_width")!=v["actualSampledWidth"].as_u64()||dim("sample_height")!=v["actualSampledHeight"].as_u64(){return Err(invalid());}
  }else{
   let Some(v)=attached.values().find(|a|a["actualReviewedFrozenOriginalRasterRoot"]==image.source_root)else{return Err(invalid());};
   if dim("width")!=v["actualNativeWidth"].as_u64()||dim("height")!=v["actualNativeHeight"].as_u64(){return Err(invalid());}
   for f in image.facts.iter().filter(|f|f.atom.predicate=="image_original_screen_native_detail_projection_receipt"){let a=&f.atom.arguments;if a.get(6)!=v.get("actualCaptureGeneration")||a.get(7)!=v.get("actualFrozenPreviewElapsedMs"){return Err(invalid());}}
  }
 }else{return Err(invalid());}
 for source in voices{let v=serde_json::from_str::<Value>(&source.text).map_err(|_|invalid())?;let r=&v["actualNativeSpeechRecognitionCandidateReceipt"];let p=&v["actualForegroundPcmCaptureReceipt"];
  if v["actualForegroundConversationSourceRoot"]!=anchor.source_root||v["actualForegroundConversationOpenedElapsedMs"]!=b["actualForegroundConversationOpenedElapsedMs"]||!turns.insert(r["actualNativeUtteranceSource"].as_str().ok_or_else(invalid)?.to_owned())||!pcm.insert((p["actualPcm16LittleEndianSha256"].as_str().ok_or_else(invalid)?.to_owned(),p["actualNativeVoiceTurnEpoch"].as_u64().ok_or_else(invalid)?)){return Err(invalid());}
  if v["schema"]=="asterion.control.elysium-reviewed-attached-voice-source/3"{let Some(a)=v["actualReviewedVisualAttachmentSourceRoot"].as_str().and_then(|root|attached.get(root))else{return Err(invalid());};if a["actualReviewedFrozenOriginalRasterRoot"]!=v["reviewedFrozenOriginalRasterRoot"]||["actualFrozenPreviewElapsedMs","actualCaptureGeneration","actualNativeWidth","actualNativeHeight"].iter().any(|k|a[*k]!=v[*k]){return Err(invalid());}}
 }
 let mut correction_targets=BTreeSet::new();
 for source in corrections{
  let Some(v)=source.elysium_reviewed_voice_text_correction()?else{return Err(invalid());};
  let Some(acoustic)=untranscribed.iter().find(|r|v["actualOriginalUntranscribedAcousticSourceRoot"]==r.source_root)else{return Err(invalid());};
  let original:Value=serde_json::from_str(&acoustic.text).map_err(|_|invalid())?;let p=&original["actualForegroundPcmCaptureReceipt"];
  if v["actualForegroundConversationSourceRoot"]!=anchor.source_root||v["actualForegroundConversation"]!=b["actualForegroundConversation"]||
     v["actualOriginalAcceptedPcmSha256"]!=p["actualPcm16LittleEndianSha256"]||v["actualOriginalAcceptedPcmSourceFrames"]!=p["actualAcceptedPcmFrameCount"]||v["actualOriginalHostVoiceTurnEpoch"]!=p["actualNativeVoiceTurnEpoch"]||
     v["actualOriginalSelectedBindingGeneration"]!=original["actualAcceptedBindingGeneration"]||!correction_targets.insert(v["actualTargetOwnerTextSource"].as_str().ok_or_else(invalid)?.to_owned()){return Err(invalid());}
 }
 for source in untranscribed{let v=serde_json::from_str::<Value>(&source.text).map_err(|_|invalid())?;let p=&v["actualForegroundPcmCaptureReceipt"];
  if v["actualForegroundConversationSourceRoot"]!=anchor.source_root||v["actualForegroundConversationOpenedElapsedMs"]!=b["actualForegroundConversationOpenedElapsedMs"]||!pcm.insert((p["actualPcm16LittleEndianSha256"].as_str().ok_or_else(invalid)?.to_owned(),p["actualNativeVoiceTurnEpoch"].as_u64().ok_or_else(invalid)?)){return Err(invalid());}
 }Ok(())
}
fn validate_current_original_visual_peer_lineage(sources:&[Arc<Source>])->Result<(),String>{
 let by_root=sources.iter().map(|s|(s.source_root.as_str(),s)).collect::<BTreeMap<_,_>>();let mut required=BTreeMap::<String,BTreeSet<String>>::new();
 for source in sources{if office_composition_source(source){let b:Value=serde_json::from_str(&source.text).map_err(|_|"E_EVIDENCE: exact original slide composition text".to_owned())?;let Some(document)=b["actualOriginalDocumentSourceRoot"].as_str().and_then(|root|by_root.get(root))else{return Err("E_EVIDENCE: original selected presentation text source absent".into());};if document.kind!="document"||b["actualOriginalPresentationSha256"]!=document.source_revision{return Err("E_EVIDENCE: original composition belongs to a different presentation".into());}}
 for f in &source.facts{let a=&f.atom.arguments;
  if matches!(f.atom.predicate.as_str(),"image_original_office_embedded_picture_reference"|"image_original_docx_embedded_picture_reference")&&a.len()==2{let b=&a[1];let docx=f.atom.predicate=="image_original_docx_embedded_picture_reference";let Some(document)=b["actualOriginalDocumentSourceRoot"].as_str().and_then(|root|by_root.get(root))else{return Err("E_EVIDENCE: original selected Office text source absent".into());};if document.kind!="document"||b[if docx{"actualOriginalDocxSha256"}else{"actualOriginalPresentationSha256"}]!=document.source_revision||!document.text.starts_with(if docx{"Original selected DOCX SHA-256: "}else{"Original selected PPTX SHA-256: "}){return Err("E_EVIDENCE: embedded source belongs to a different document".into());}}
  if f.atom.predicate=="image_original_pdf_page_rgb_receipt"&&a.len()==9{
    for peer in a[8].as_array().into_iter().flatten().filter_map(Value::as_str){
      let Some(current)=by_root.get(peer)else{continue;};
      let body:Value=serde_json::from_str(&current.text).map_err(|_|"E_EVIDENCE: exact RGB page geometry peer source".to_owned())?;
      let (pages,raster)=match body["schema"].as_str(){Some("asterion.control.source-layout-composition/1")=>("projectedPages","originalRasterSha256"),Some("asterion.control.original-document-diagram-topology/1")=>("actualPages","originalRasterSha256"),Some("asterion.control.original-document-multimodal-panel-context/1")=>("actualProjectedPages","originalPageRasterSha256"),_=>return Err("E_EVIDENCE: RGB page geometry peer kind differs".into())};
      if body["originalDocumentSha256"]!=a[1]||!body[pages].as_array().is_some_and(|rows|rows.iter().any(|p|p["page"]==a[2]&&p[raster]==a[3])){return Err("E_EVIDENCE: RGB page geometry belongs to a different original document/page".into());}
    }
  }
  let (peers,pins)=match f.atom.predicate.as_str(){
  "image_original_source_same_decoded_raster_projection_receipt" if a.len()==5=>(a[4].as_array(),vec![a[1].as_str()]),
  "preview_original_sample_pair_projection_receipt" if a.len()==6=>(a[5].as_array(),vec![a[1].as_str(),a[2].as_str()]),
  _=>continue
 };let Some(peers)=peers else{continue;};let pins=pins.into_iter().flatten().map(str::to_owned).collect::<BTreeSet<_>>();
  for peer in peers.iter().filter_map(Value::as_str){if by_root.contains_key(peer){required.entry(peer.into()).or_default().extend(pins.clone());}}
 }}
 // All original sources and their per-kind integrity have already been
 // verified. Missing retired/unselected peers grant no access and never
 // create a source scope. Current peers must bear the exact original
 // raster lineage as an actual current observer witness, not prior/model
 // analogue content.
 for (root,pins) in required{let Some(peer)=by_root.get(root.as_str())else{continue;};if !visual_source_kind(&peer.kind)||!native_visual_projection_root(&root)||current_original_peer_pins(peer,&pins)!=pins{return Err("E_EVIDENCE: current original source projection peer raster lineage differs".into());}}
 Ok(())
}

#[derive(Clone,Debug,Default,Serialize,Deserialize)]
#[serde(rename_all="camelCase",deny_unknown_fields)]
pub(super) struct Evidence{
    sources:Arc<Vec<Arc<Source>>>,cursor:usize,pending:Option<Value>,receipts:Vec<Value>,
    #[serde(default,skip_serializing_if="Option::is_none")] source_packet_lease:Option<String>,
    #[serde(default,skip_serializing_if="Option::is_none")] source_packet_generation:Option<u64>,
    #[serde(default)] link_cursor:usize,#[serde(default)] cross_candidates:u64,
    #[serde(default,skip_serializing_if="is_zero_usize")] visual_cursor:usize,
    #[serde(default,skip_serializing_if="Vec::is_empty")] supplemental:Vec<Value>,
    #[serde(default,skip_serializing_if="Value::is_null")] historical_replay:Value,
    #[serde(default,skip_serializing_if="Option::is_none")] comparison:Option<repository_compare::Cursor>,
    #[serde(skip)] source_wire_extent:std::sync::OnceLock<u64>,
    #[serde(skip)] current_document_identity:std::sync::OnceLock<Result<Vec<DocumentIdentity>,String>>,
    #[serde(skip)] ordinary_comparison_cache:std::sync::OnceLock<Result<Vec<Value>,String>>,
    #[serde(skip)] ordinary_comparison_work_proofs:std::sync::OnceLock<BTreeSet<String>>,
    #[serde(skip)] original_visual_proofs:Arc<OriginalVisualProofCache>,
}
impl Evidence{
    pub(super) fn is_empty(&self)->bool{self.sources.is_empty()}
    pub(super) fn has_original_document_scope(&self)->bool{self.sources.iter().any(|s|matches!(s.kind.as_str(),"document"|"retained-conditional-document"))}
    /// Source packet allocations are shared immutably across ordinary
    /// continuation quanta. Count them once, then charge the actual mutable
    /// recognition/proof frontier separately. This is an upper bound on the
    /// exact wire bytes, not a smaller substitute for physical memory.
    pub(super) fn admission_extent(&self)->Result<u64,String>{
        let sources=if let Some(bytes)=self.source_wire_extent.get(){*bytes}else{let bytes=super::serialized_extent(&self.sources)?;let _=self.source_wire_extent.set(bytes);bytes};
        let mut total=sources.saturating_add(1024);
        macro_rules! field{($x:expr)=>{total=total.saturating_add(super::serialized_extent(&$x)?);};}
        field!(self.cursor);field!(self.pending);field!(self.receipts);field!(self.link_cursor);field!(self.cross_candidates);
        field!(self.visual_cursor);field!(self.supplemental);field!(self.historical_replay);field!(self.comparison);
        Ok(total)
    }
    pub(super) fn restore_eager_document_scope(&mut self){
        self.cursor=0;self.pending=None;
        self.receipts.retain(|r|r["basis"]!="exact selected original prose admitted for focused read-only clause analysis");
    }
    pub(super) fn roots(&self)->impl Iterator<Item=&str>{self.sources.iter().map(|s|s.source_root.as_str())}
    /// Independence identifies actual admitted material, not the name of
    /// the provider, a copied document root, or a new conversation turn.
    /// No expired live source is used to assert source-disjoint learning.
    pub(super) fn material_content_pins(&self)->Option<BTreeSet<String>>{
        if self.source_packet_generation.is_some()&&!self.source_packet_generation_current(){return None;}
        let lease=self.source_packet_lease().zip(self.source_packet_generation());
        let mut hashes=BTreeSet::new();
        for source in self.sources.iter(){
            if lease.is_some_and(|(scope,generation)|!source_packet_cache::source_allowed(scope,generation,&source.source_root)){return None;}
            // Reviewed Work is acquired computational evidence, not a
            // fresh original source merely because a candidate projection
            // or result receipt changed. Actual owner/source material
            // supplies the independent identity instead.
            if source.source_root.starts_with("reviewed-work:"){continue;}
            if source.source_sha256.len()!=64||!source.source_sha256.bytes().all(|b|b.is_ascii_hexdigit()){return None;}
            hashes.insert(source.source_sha256.to_ascii_lowercase());
        }
        Some(hashes)
    }

    pub(super) fn only_reviewed_static_artifacts(&self)->bool{!self.sources.is_empty()&&self.sources.iter().all(|s|s.kind=="reviewed-static-artifact")}
    pub(super) fn has_reviewed_static_artifact(&self)->bool{self.sources.iter().any(|s|s.kind=="reviewed-static-artifact")}
    pub(super) fn reviewed_static_artifacts(&self)->Result<Vec<(String,String,String,Value)>,String>{
        let mut out=Vec::new();for source in self.sources.iter(){if source.kind!="reviewed-static-artifact"{continue;}
            if !source.facts.is_empty()||!source.rules.is_empty()||source.text.len()>8*1024*1024||source.source_sha256!=asterion_store::persistence::hash(source.text.as_bytes()){return Err("E_EVIDENCE: reviewed binary original source boundary".into());}
            let row:Value=serde_json::from_str(&source.text).map_err(|e|e.to_string())?;super::binary_meaning::validate_source(&row,&source.source_root,&source.source_revision)?;
            out.push((source.source_root.clone(),source.source_revision.clone(),source.source_sha256.clone(),row));}
        Ok(out)
    }

    pub(super) fn historical_replay_cursor(&self)->&Value{&self.historical_replay}
    pub(super) fn set_historical_replay_cursor(&mut self,cursor:Value){self.historical_replay=cursor;}
    pub(super) fn canonical_assistant_statements(&self)->Result<Vec<(&str,Value)>,String>{
        let mut rows=vec![];let foreground=self.source_packet_lease().is_some();
        for source in self.sources.iter(){if let Some(row)=source.elysium_canonical_assistant_provenance()?{if foreground||row.get("actualCanonicalHandoffMarkerSha256").is_some(){rows.push((source.source_root.as_str(),row));}}}Ok(rows)
    }
    pub(super) fn historical_owner_passages(&self)->Result<Vec<Value>,String>{
        let mut rows=vec![];for source in self.sources.iter(){if let Some(row)=source.historical_owner_provenance()?{rows.push(row);}}Ok(rows)
    }
    pub(super) fn historical_owner_answer_sources(&self,answer:&Value)->Result<Vec<Value>,String>{
        let roots=answer["conditionalSolutions"].as_array().into_iter().flatten().flat_map(|r|r["evidence"].as_array().into_iter().flatten()).chain(answer["conditionalRefutations"].as_array().into_iter().flatten().map(|r|&r["evidence"]))
            .flat_map(|r|r["sources"].as_array().into_iter().flatten()).filter_map(Value::as_str).collect::<BTreeSet<_>>();
        let mut selected=vec![];for row in self.historical_owner_passages()?{if row["sourceRoot"].as_str().is_some_and(|v|roots.contains(v)){selected.push(row);}}Ok(selected)
    }

    /// Expose only current, exactly admitted structured projections to the
    /// pure goal planner. A text document or code body that has no structured
    /// observed field remains an acquisition scope, not an invented value.
    /// No selected evidence is converted into a reusable execution grant.
    /// Exact selected original textual documents for conditional research
    /// attribution. Unstructured text remains an authored source claim,
    /// never a fabricated measurement table or execution instruction.
    /// Borrow every currently selected original document/artifact byte
    /// identity for source proof verification. Unlike prose presentation,
    /// vector markup and structured textual artifacts are not excluded.
    /// No source is fetched and no text is copied into a new context.
    fn verified_document_identities(&self)->Result<&[DocumentIdentity],String>{
        self.current_document_identity.get_or_init(||{
            let mut rows=Vec::new();
            for(source_index,source)in self.sources.iter().enumerate(){
                if source.kind!="document"{continue;}
                if source.source_sha256!=asterion_store::persistence::hash(source.text.as_bytes()){return Err("E_EVIDENCE: current selected artifact source bytes changed".into());}
                let scope=digest("control.explanatory.current-original-document",&json!([source.source_root,source.source_revision,source.source_sha256]))?;
                let first=source.text.trim_start().as_bytes().first().copied();
                let structured_body=matches!(first,Some(b'{'|b'['))&&serde_json::from_str::<Value>(&source.text).ok().is_some_and(|v|v.is_object()||v.is_array());
                rows.push(DocumentIdentity{source_index,scope,structured_body});
            }Ok(rows)
        }).as_ref().map(Vec::as_slice).map_err(Clone::clone)
    }
    /// Only exact durable reviewed project documents have a host-owned
    /// reopening route for an ordinary comparison. Live raster, projected
    /// roles and unavailable specialist sources do not acquire one.
    pub(super) fn ordinary_comparison_document_pins(&self,roots:&BTreeSet<String>)->Result<Option<Vec<Value>>,String>{
        let mut rows=Vec::new();for identity in self.verified_document_identities()?{
            let source=&self.sources[identity.source_index];if !roots.contains(&source.source_root){continue;}
            if !source.source_root.starts_with("reviewed-project:"){return Ok(None);}
            rows.push(json!({"sourceRoot":source.source_root,"sourceRevision":source.source_revision,"sourceSha256":source.source_sha256,"sourceKind":"document","actualOriginalDocumentScopeDigest":identity.scope}));
        }
        let present=rows.iter().filter_map(|r|r["sourceRoot"].as_str()).map(str::to_owned).collect::<BTreeSet<_>>();
        if present!=*roots||rows.len()!=roots.len(){return Ok(None);}Ok(Some(rows))
    }
    pub(super) fn selected_document_witnesses(&self)->Result<Vec<(&str,&str,String,&str)>,String>{
        // The original Source identity/body is immutable inside Evidence;
        // reviewed supplemental facts do not change it. This runtime cache
        // is never serialized or reused across a re-opened evidence scope.
        Ok(self.verified_document_identities()?.iter().map(|r|{let s=&self.sources[r.source_index];(s.source_root.as_str(),s.source_sha256.as_str(),r.scope.clone(),s.text.as_str())}).collect())
    }
    /// All current exact authorized original document bodies, borrowed.
    /// Source inventory is not the same thing as a processing grant.
    /// Callers consuming large sources must use their renewable cursor and
    /// working allocation, not silently lose later original source bodies.
    pub(super) fn explanatory_document_refs(&self)->Result<Vec<(&str,&str,String,&str)>,String>{
        // A selected Nexus native record is a structured source, not
        // a prose copy of its transport/provenance envelope. Its exact
        // original record is admitted through the selected pointer below.
        Ok(self.verified_document_identities()?.iter().filter(|r|!r.structured_body).map(|r|{let s=&self.sources[r.source_index];(s.source_root.as_str(),s.source_sha256.as_str(),r.scope.clone(),s.text.as_str())}).collect())
    }
    /// Exact selected original documents for artifact/table projection.
    /// This does not broaden conversational prose or instruction sources:
    /// structured JSON is made available only as reviewed artifact bytes.
    pub(super) fn verified_artifact_document_refs(&self)->Result<Vec<(&str,&str,String,&str)>,String>{
        Ok(self.verified_document_identities()?.iter().map(|r|{let s=&self.sources[r.source_index];(s.source_root.as_str(),s.source_sha256.as_str(),r.scope.clone(),s.text.as_str())}).collect())
    }
    pub(super) fn exact_attributed_document_clause(&self,f:&Fact)->Result<Option<Value>,String>{
        let Some(root)=f.atom.arguments.first().and_then(Value::as_str)else{return Ok(None);};let Some(body)=f.atom.arguments.get(1)else{return Ok(None);};let Some(segment)=body["actualOriginalSentenceText"].as_str().filter(|v|!v.trim().is_empty())else{return Ok(None);};if body["schema"]!="asterion.control.original-attributed-clause-meaning/1"||body["actualOriginalSentenceSha256"]!=asterion_store::persistence::hash(segment.as_bytes())||!f.sources.iter().any(|s|s==root){return Ok(None);}
        let Some(source)=self.sources.iter().find(|s|s.kind=="document"&&s.source_root==root)else{return Ok(None);};for(start,_)in source.text.match_indices(segment){let end=start+segment.len();let identity=digest("control-document-span",&json!({"sourceRoot":source.source_root,"revision":source.source_revision,"sha256":source.source_sha256,"start":start,"end":end}))?;if f.id.strip_prefix(&(identity+":fact:")).is_some_and(|x|x.parse::<usize>().is_ok()){let a=body["actualOriginalClauseInterval"][0].as_u64().and_then(|v|usize::try_from(v).ok());let b=body["actualOriginalClauseInterval"][1].as_u64().and_then(|v|usize::try_from(v).ok());if let (Some(a),Some(b))=(a,b){if segment.get(a..b).is_some(){return Ok(Some(json!({"actualSourceRoot":root,"actualSourceRevision":source.source_revision,"actualOriginalDocumentSha256":source.source_sha256,"actualOriginalDocumentSegmentSpan":[start,end],"actualOriginalDocumentClauseSpan":[start+a,start+b],"actualOriginalFactId":f.id,"actualExactSourceClauseRevalidated":true})));}}}
        }Ok(None)
    }
    pub(super) fn explanatory_documents(&self)->Result<Value,String>{
        let docs=self.explanatory_document_refs()?;
        Ok(Value::Array(docs.into_iter().map(|(root,sha,scope,text)|json!({"sourceId":root,"sourceSha256":sha,"sourceScopeDigest":scope,"originalText":text,"originalSourceSelected":true,"externalEffectsAuthorized":false})).collect()))
    }
    pub(super) fn selected_only_vector_documents(&self)->bool{!self.sources.is_empty()&&self.sources.iter().all(|v|v.kind=="document"&&is_vector_document(&v.text)&&v.facts.is_empty()&&v.rules.is_empty()&&v.source_sha256==asterion_store::persistence::hash(v.text.as_bytes()))}
    /// Textual discourse sees actual prose; exact vector artifacts remain
    /// available to perception/creation through explanatory_documents().
    pub(super) fn explanatory_prose_document_refs(&self)->Result<Vec<(&str,&str,String,&str)>,String>{
        Ok(self.explanatory_document_refs()?.into_iter().filter(|r|!is_vector_document(r.3)).collect())
    }
    pub(super) fn explanatory_prose_documents(&self)->Result<Value,String>{
        let mut rows=self.explanatory_documents()?;if let Some(array)=rows.as_array_mut(){array.retain(|d|d["originalText"].as_str().is_some_and(|text|!is_vector_document(text)));}Ok(rows)
    }
    pub(super) fn goal_workflow_sources(&self)->Result<(Value,Value),String>{self.workflow_sources(false,512*1024,512*1024)}
    /// Native goal/research planning can widen the exact current measured
    /// acoustic inventory under its actual renewed physical memory grant.
    /// This does not change the existing document/visual source allocation.
    pub(super) fn goal_workflow_sources_with_memory(&self,memory:u64)->Result<(Value,Value),String>{self.workflow_sources(false,512*1024,memory/16)}
    /// A relational document consumer has no reason to serialize or parse
    /// perception graphs, code evidence, or renderer internals.
    pub(super) fn structured_relational_workflow_sources(&self,memory:u64)->Result<(Value,Value),String>{self.workflow_sources(true,memory/4,0)}
    fn workflow_sources(&self,documents_only:bool,max_source_bytes:u64,acoustic_source_bytes:u64)->Result<(Value,Value),String>{
        let mut scopes=Vec::new();let mut observations=Vec::new();
        let mut available=max_source_bytes;let mut acoustic_available=acoustic_source_bytes;
        for source in self.sources.iter(){
            // Live source generation/tombstones fence both newly measured
            // fields and the older visual workflow projection. A source
            // retained in an in-flight packet cannot be consumed after its
            // exact owner observation has been withdrawn.
            if perceptual_proof_source(source)&&(!self.source_packet_generation_current()||self.source_packet_lease().zip(self.source_packet_generation()).is_some_and(|(lease,g)|!source_packet_cache::source_allowed(lease,g,&source.source_root))){continue;}
            let acoustic=matches!(source.kind.as_str(),"local-voice-measurement"|"local-preview-temporal-measurement")&&(source.source_root.starts_with("reviewed-elysium-voice:")||source.source_root.starts_with("reviewed-elysium-acoustic:"));
            let kind=if acoustic{crate::cognition::source_acoustic_workflow_fields::KIND}else{match source.kind.as_str(){
                "document"|"retained-conditional-document"=>"reviewed-original-document",
                "local-image-measurement"|"local-video-measurement"|"local-preview-temporal-measurement"=>"reviewed-original-visual-observation",
                "code-source"=>"reviewed-repository-observation",
                "typed-observation" if source.source_root.starts_with("reviewed-repository:")=>"reviewed-repository-observation",
                _=>continue
            }};
            if documents_only&&kind!="reviewed-original-document"{continue;}
            if source.source_sha256!=asterion_store::persistence::hash(source.text.as_bytes()){
                return Err("E_EVIDENCE: current workflow source bytes changed".into());
            }
            let scope=digest("control.goal-workflow.current-reviewed-source",&json!([source.source_root,source.source_revision,source.source_sha256,kind]))?;
            if acoustic{
                if self.source_packet_lease().is_none(){continue;}let Ok(doc)=serde_json::from_str::<Value>(&source.text)else{continue;};
                // Exact original capture fact and native revision receipt
                // already passed source validation. Reopen their immutable
                // original fact digests; only numeric measured fields leave
                // this adapter, never the source's recognition candidate.
                let Some(projected)=crate::cognition::source_acoustic_workflow_fields::project(&source.source_root,&doc)else{continue;};let roots=BTreeSet::from([source.source_root.clone()]);let mut facts=BTreeMap::new();let mut fact_cache=BTreeMap::<String,Value>::new();let mut valid=true;
                for pointer in projected.fields.keys(){
                    let prefix=pointer.starts_with("/actualNativeSpeechRecognitionCandidateReceipt/");let untranscribed=source.source_root.starts_with("reviewed-elysium-acoustic:");
                    let Some(f)=source.facts.iter().find(|f|!f.atom.negative&&f.sources.as_slice()==[source.source_root.as_str()]&&f.atom.arguments.first().and_then(Value::as_str)==Some(source.source_root.as_str())&&f.atom.arguments.get(1).is_some_and(|v|if prefix{f.epistemic==Epistemic::Hypothesis&&f.atom.predicate=="preview_reviewed_native_speech_candidate_receipt"&&v==&doc["actualNativeSpeechRecognitionCandidateReceipt"]}else if untranscribed{f.epistemic==Epistemic::Observed&&v==&doc}else{f.epistemic==Epistemic::Observed&&f.atom.predicate=="preview_reviewed_foreground_pcm_capture_receipt"&&v["actualForegroundPcmCaptureReceipt"]==doc["actualForegroundPcmCaptureReceipt"]}))else{valid=false;break;};
                    let fact=if let Some(row)=fact_cache.get(&f.id){row.clone()}else{let proof=self.original_visual_fact_proofs(&f.id,&roots,None);let [(root,pin)]=proof.as_slice()else{valid=false;break;};if root!=&source.source_root{valid=false;break;}let row=json!({"sourceRoot":root,"sourceFactId":f.id,"sourceFactDigest":pin,"actualOriginalSourceFactEpistemic":f.epistemic});fact_cache.insert(f.id.clone(),row.clone());row};
                    facts.insert(pointer.clone(),fact);
                }
                if !valid{continue;}let Some(observation)=crate::cognition::source_acoustic_workflow_fields::observation(&source.source_root,&source.source_sha256,&doc,&projected,&facts)else{continue;};
                let extent=observation["sourceJson"].as_str().map_or(0,str::len)as u64;let deferred=extent>acoustic_available;scopes.push(json!({"sourceId":source.source_root,"sourceKind":kind,"scopeDigest":observation["sourceScopeDigest"],"name":"reviewed foreground acoustic measurements","description":"Actual accepted PCM frame, signal energy and spectral/time measurements only; no transcript or speech identity.","ownerSelected":true,"externalEffectsAuthorized":false,"actualOriginalCaptureOpenedElapsedMs":doc["actualForegroundPcmCaptureReceipt"]["actualCaptureOpenedElapsedMs"],"actualOriginalCaptureClosedElapsedMs":doc["actualForegroundPcmCaptureReceipt"]["actualCaptureClosedElapsedMs"],"structuredSourceDeferred":deferred,"sourceBytes":extent}));
                if !deferred{acoustic_available=acoustic_available.saturating_sub(extent);observations.push(observation);}
                continue;
            }
            let label=source.label.as_deref().unwrap_or(&source.source_root);
            let mut scope_row=json!({"sourceId":source.source_root,"sourceKind":kind,"scopeDigest":scope,
                "name":label,"description":"Currently admitted original source; an unavailable structured field must be observed separately.",
                "ownerSelected":true,"externalEffectsAuthorized":false});
            if documents_only{
                scope_row["structuredSourceDeferred"]=json!(source.text.len() as u64>available&&matches!(source.text.trim_start().as_bytes().first(),Some(b'{'|b'[')));
                scope_row["sourceBytes"]=json!(source.text.len());
            }
            scopes.push(scope_row);
            if source.text.len() as u64<=(if documents_only{available}else{max_source_bytes}){
             if let Some(parsed)=serde_json::from_str::<Value>(&source.text).ok().filter(|v|v.is_object()||v.is_array()){
                if documents_only{available=available.saturating_sub(source.text.len() as u64);}
                let mut observation=json!({"sourceId":source.source_root,"sourceKind":kind,"sourceScopeDigest":scope,
                    "sourceSha256":source.source_sha256,"sourceJson":source.text,
                    "originalSourceSelected":true,"externalEffectsAuthorized":false});
                if source.source_root.starts_with("reviewed-nexus-record:")&&nexus_record::structured(&parsed){
                    // Provenance is not an extra package record or an
                    // independent scientific witness. The already validated
                    // wrapper remains byte-pinned; only the actual selected
                    // native record participates in structured discovery.
                    observation["selectedPointers"]=json!(["/actualOriginalNativeRecord"]);
                    observation["actualOriginalNexusPackageSha256"]=parsed["actualOriginalPackageSha256"].clone();
                    observation["actualOriginalNexusRecordDigest"]=parsed["actualOriginalRecordDigest"].clone();
                    observation["actualOriginalNexusPackageRevision"]=parsed["actualOriginalPackageRevision"].clone();
                    observation["wholePackageUnderstood"]=json!(false);
                    observation["separateRetentionAuthorized"]=json!(false);
                }
                observations.push(observation);
             }
            }
        }
        Ok((json!(observations),json!(scopes)))
    }
    pub(super) fn reviewed_work_principle_attachments(&self)->Result<Vec<Value>,String>{
        let mut out=Vec::new();for source in self.sources.iter(){if source.kind!="typed-observation"||!source.source_root.starts_with("reviewed-work:")||!source.text.starts_with('{'){continue;}
            let Ok(a)=serde_json::from_str::<Value>(&source.text)else{continue;};if a["schema"]!="asterion.control.reviewed-work-principle-attachment/1"{continue;}
            let pin=|v:&Value|v.as_str().is_some_and(|s|s.len()==64&&s.bytes().all(|b|b.is_ascii_hexdigit()));
            if !pin(&a["resultDigest"])||a["resultDigest"]!=source.source_revision||a["sourceRoot"]!=source.source_root||
             source.source_sha256!=asterion_store::persistence::hash(source.text.as_bytes())||a["taskId"].as_str().is_none_or(str::is_empty)||
             a["hostSelectedOriginalSourcesRevalidated"]!=true||a["historicalValuesAreNotInvocationDefaults"]!=true||a["externalEffectsAuthorized"]!=false||a["activationAuthorized"]!=false||
             !source.rules.is_empty()||source.text.len()>3*1024*1024{return Err("E_EVIDENCE: reviewed Work principle attachment changed".into());}
            let expected=format!("reviewed-work:{}",asterion_store::persistence::hash(json!({"id":a["taskId"],"digest":a["resultDigest"]}).to_string().as_bytes()));
            if source.source_root!=expected{return Err("E_INTEGRITY: exact reviewed Work principle identity changed".into());}
            out.push(a);
        }Ok(out)
    }
    /// Exact selected Work is a provenance lease, not an instruction or
    /// simulated outcome. A joint principle attachment may carry the same
    /// compact independently assessed experience alongside source replay.
    pub(super) fn reviewed_work_continual_attachments(&self)->Result<Vec<Value>,String>{
        let mut out=Vec::new();for source in self.sources.iter(){
            if source.kind!="typed-observation"||!source.source_root.starts_with("reviewed-work:")||!source.text.starts_with('{'){continue;}
            let Ok(raw)=serde_json::from_str::<Value>(&source.text)else{continue;};
            let a=if raw["schema"]=="asterion.control.reviewed-work-continual-experience-attachment/1"{&raw}else if raw["schema"]=="asterion.control.reviewed-work-principle-attachment/1"{&raw["actualContinualExperienceAttachment"]}else{continue;};
            if a.is_null(){continue;}let digest=a["resultDigest"].as_str().filter(|s|s.len()==64&&s.bytes().all(|b|b.is_ascii_hexdigit())).ok_or("E_EVIDENCE: exact reviewed native experience Work pin")?;
            let task=a["taskId"].as_str().filter(|s|!s.is_empty()).ok_or("E_EVIDENCE: exact reviewed native experience Work identity")?;
            let expected=format!("reviewed-work:{}",asterion_store::persistence::hash(json!({"id":task,"digest":digest}).to_string().as_bytes()));
            if a["schema"]!="asterion.control.reviewed-work-continual-experience-attachment/1"||source.source_root!=expected||a["sourceRoot"]!=expected||source.source_revision!=digest||
              source.source_sha256!=asterion_store::persistence::hash(source.text.as_bytes())||a["hostSelectedOriginalSourcesRevalidated"]!=true||a["historicalValuesAreNotInvocationDefaults"]!=true||
              a["externalEffectsAuthorized"]!=false||a["activationAuthorized"]!=false||!source.rules.is_empty()||source.text.len()>3*1024*1024{return Err("E_EVIDENCE: reviewed native experience Work source changed".into());}
            if a["actualNativeIndependentOutcomes"].as_array().is_none_or(|v|v.len()>32)||a["actualIndependentRelationalMechanismStudies"].as_array().is_none_or(|v|v.len()>6){return Err("E_RESOURCE: reviewed native experience Work extent".into());}
            out.push(a.clone());
        }Ok(out)
    }
    /// A separately reopened ordinary comparison is a value-free
    /// historical observation. It is not a Work result, original source
    /// document, world fact, invocation, or execution authority.
    pub(super) fn reopened_ordinary_native_comparisons(&self)->Result<Vec<Value>,String>{
        if self.source_packet_lease.is_some()&&self.source_packet_lease().is_none(){return Ok(vec![]);}
        self.ordinary_comparison_cache.get_or_init(||{
        let mut out=Vec::new();for source in self.sources.iter(){
            if source.kind!="typed-observation"||!source.source_root.starts_with("ordinary-native-comparison:"){continue;}
            let a:Value=serde_json::from_str(&source.text).map_err(|_|"E_EVIDENCE: ordinary comparison reopening attachment")?;
            let witness=&a["witness"];let Some(index)=crate::cognition::experience_kernel::relational_application_contract::verified_archive_index(witness)else{return Err("E_INTEGRITY: exact ordinary comparison reopening inventory changed".into());};
            let id=a["recordId"].as_str().filter(|s|s.len()==64&&s.bytes().all(|b|b.is_ascii_hexdigit())).ok_or("E_EVIDENCE: exact ordinary comparison record")?;
            if a["schema"]!="asterion.control.host-revalidated-ordinary-native-comparison/1"||a["sourceRoot"]!=source.source_root||source.source_root!=format!("ordinary-native-comparison:{id}")||
                source.source_revision!=witness["witnessDigest"].as_str().unwrap_or("")||source.source_sha256!=asterion_store::persistence::hash(source.text.as_bytes())||
                a["actualHistoricalWorkSourceRoot"]!=index["body"]["actualHistoricalWorkSourceRoot"]||a["actualOriginalComparisonSourcesRevalidated"]!=true||a["actualHistoricalWorkQualificationRevalidated"]!=true||
                a["historicalValuesAreNotInvocationDefaults"]!=true||a["activationAuthorized"]!=false||a["externalEffectsAuthorized"]!=false||!source.facts.is_empty()||!source.rules.is_empty()||source.text.len()>32*1024{return Err("E_EVIDENCE: exact host-revalidated ordinary comparison source changed".into());}
            if !self.sources.iter().any(|s|s.source_root==a["actualHistoricalWorkSourceRoot"].as_str().unwrap_or("")){continue;}
            out.push(witness.clone());
        }Ok(out)
        }).clone()
    }
    /// Exact separately reopened value-free native competence. It contributes
    /// no world facts, historic original values, effects, or external access.
    /// A current source packet lease must still admit the original host record.
    pub(super) fn reopened_context_representation_archives(&self)->Result<Vec<Value>,String>{
        if self.source_packet_lease.is_some()&&self.source_packet_lease().is_none(){return Ok(vec![]);}
        let mut out=Vec::new();for source in self.sources.iter(){
            if source.kind!="typed-observation"||!source.source_root.starts_with("native-context-representation-archive:"){continue;}
            let a:Value=serde_json::from_str(&source.text).map_err(|_|"E_EVIDENCE: restored native context representation attachment")?;
            let id=a["recordId"].as_str().filter(|s|s.len()==64&&s.bytes().all(|b|b.is_ascii_hexdigit())).ok_or("E_SCOPE: native context representation archive identity")?;
            if a["schema"]!="asterion.control.host-revalidated-native-context-representation/1"||a["sourceRoot"]!=source.source_root||source.source_root!=format!("native-context-representation-archive:{id}")||source.source_revision!=a["witness"]["witnessDigest"].as_str().unwrap_or("")||source.source_sha256!=asterion_store::persistence::hash(source.text.as_bytes())||a["actualOriginalRepresentationSourcesRevalidated"]!=true||a["historicalValuesAreNotInvocationDefaults"]!=true||a["activationAuthorized"]!=false||a["externalEffectsAuthorized"]!=false||!source.facts.is_empty()||!source.rules.is_empty(){return Err("E_INTEGRITY: restored native context representation source changed".into());}
            let Some(mut proof)=crate::cognition::goal_competence_acquisition::verified_native_context_representation_archive(&a["witness"])else{return Err("E_INTEGRITY: archived original context representation qualification changed".into());};
            if proof["actualOriginalSourceRoots"]!=a["actualOriginalSourceRoots"]{return Err("E_INTEGRITY: archived original context representation source lineage changed".into());}
            proof["actualCurrentArchiveAttachmentSourceRoot"]=json!(source.source_root);out.push(proof);
        }Ok(out)
    }
    pub(super) fn cached_ordinary_comparison_work_proofs(&self,derive:impl FnOnce()->BTreeSet<String>)->&BTreeSet<String>{
        self.ordinary_comparison_work_proofs.get_or_init(derive)
    }
    /// Only actual selected immutable public research Work may provide
    /// captured original statements; no additional public read is implied.
    pub(super) fn reviewed_work_research_studies(&self)->Result<Vec<Value>,String>{
        let mut out=Vec::new();for source in self.sources.iter(){
            if source.kind!="typed-observation"||!source.source_root.starts_with("reviewed-work:")||!source.text.starts_with('{'){continue;}
            let Ok(a)=serde_json::from_str::<Value>(&source.text)else{continue;};let row=if a["schema"]=="asterion.control.reviewed-work-public-research-attachment/1"{&a}else{&a["actualPublicResearchAttachment"]};if row.is_null(){continue;}
            let id=row["taskId"].as_str().filter(|s|!s.is_empty()).ok_or("E_SCOPE: original public research Work identity")?;let digest=row["resultDigest"].as_str().filter(|s|s.len()==64&&s.bytes().all(|b|b.is_ascii_hexdigit())).ok_or("E_SCOPE: original public research result pin")?;
            let expected=format!("reviewed-work:{}",asterion_store::persistence::hash(json!({"id":id,"digest":digest}).to_string().as_bytes()));let study=&row["actualOriginalResearchStudy"];
            if row["schema"]!="asterion.control.reviewed-work-public-research-attachment/1"||source.source_root!=expected||row["sourceRoot"]!=expected||source.source_revision!=digest||study["originalResearchWorkPin"]["taskId"]!=id||study["originalResearchWorkPin"]["resultPin"]!=digest||row["externalEffectsAuthorized"]!=false||row["sourceTruthEstablished"]!=false||source.source_sha256!=asterion_store::persistence::hash(source.text.as_bytes())||source.text.len()>3*1024*1024||!source.rules.is_empty(){return Err("E_INTEGRITY: original selected public research Work evidence changed".into());}
            let mut selected=study.clone();selected["currentReviewedWorkSourceRoot"]=json!(expected);out.push(selected);
        }Ok(out)
    }
    pub(super) fn actual_selected_pdf_text_sources(&self)->impl Iterator<Item=(&str,&str,&str,&str)>{self.sources.iter().filter(|s|s.kind=="document"&&s.source_root.starts_with("reviewed-selected-pdf-text:")).map(|s|(s.source_root.as_str(),s.source_revision.as_str(),s.source_sha256.as_str(),s.text.as_str()))}
    /// Independently reviewed numerical context competence does not
    /// require any structural-label predictor. Reopen exact selected Work
    /// evidence and paired native current-token measurements. Contextual
    /// likelihood is an association proposal, never a semantic fact.
    pub(super) fn current_qualified_native_context_associations(&self,text:&str)->Vec<Value>{
        if self.source_packet_generation.is_some()&&!self.source_packet_generation_current(){return vec![];}
        let current=asterion_store::persistence::hash(text.as_bytes());let empty=asterion_store::persistence::hash(b"");
        let matched_baseline=asterion_store::persistence::hash(b"\n[owner-language]\n");
        let hex=|v:&Value|v.as_str().is_some_and(|s|s.len()==64&&s.bytes().all(|b|b.is_ascii_hexdigit()));
        let mut out=vec![];
        for source in self.sources.iter(){
            if source.kind!="typed-observation"||!source.source_root.starts_with("reviewed-work:")||!source.text.contains("asterion.control.reviewed-native-role-context/1"){continue;}
            if self.source_packet_lease().zip(self.source_packet_generation()).is_some_and(|(lease,g)|!source_packet_cache::source_allowed(lease,g,&source.source_root)){continue;}
            let Ok(row)=serde_json::from_str::<Value>(&source.text)else{continue;};let prior=&row["actualCurrentQualifiedNativeRoleProjection"];
            if row["schema"]!="asterion.control.reviewed-native-role-context/1"||row["sourceRoot"]!=source.source_root||row["resultDigest"]!=source.source_revision||
                row["externalEffectsAuthorized"]!=false||source.source_sha256!=asterion_store::persistence::hash(source.text.as_bytes())||
                prior["schema"]!="asterion.control.native-qualified-source-role-priors/1"||prior["exactCheckpointSha256"]!=row["checkpointSha256"]||
                !hex(&prior["exactCheckpointSha256"])||prior["currentOriginalTextSha256"]!=current||!hex(&prior["currentOriginalPrefixSha256"])||
                prior["currentOriginalPrefixSha256"]==empty||prior["candidateActivated"]!=false||prior["weightsUpdated"]!=false||
                prior["worldFactsAsserted"]!=false||prior["externalEffectsAuthorized"]!=false||prior["sourceLanguage"].as_str().is_none_or(str::is_empty){continue;}
            // The same current owner-role marker must be present in both
            // numerical branches: otherwise its likelihood effect would be
            // confounded with the effect of retained conversational content.
            if prior["actualMatchedCurrentRoleBaselinePrefixSha256"]!=matched_baseline{continue;}
            // A structurally capable checkpoint may have no qualified
            // role for this exact current language. Admit its independently
            // qualified context component only when the actual native
            // projection chose the separate all-current context route.
            if row["actualIndependentlyReviewedContextComponent"]!=true||
               prior["actualIndependentlyReviewedContextOnlyProjection"]!=true||
               prior["actualQualifiedNativeRolePriors"].as_array().is_none_or(|v|!v.is_empty()){continue;}
            // The producer has independently re-opened these exact corpus
            // and frozen assessment identities. Require the identical
            // descriptor here, never a context metric from another model.
            let pins=["actualOriginalContextCorpusPlanSha256","actualOriginalContextSelectionOrderedRowsPin","actualOriginalContextHeldoutOrderedRowsPin","selectionContextAssessmentDigest","heldoutContextAssessmentDigest"];
            if pins.iter().any(|key|!hex(&row[*key])||row[*key]!=prior[*key])||
                prior["actualOriginalContextSelectionOrderedRowsPin"]==prior["actualOriginalContextHeldoutOrderedRowsPin"]||
                prior["selectionContextAssessmentDigest"]==prior["heldoutContextAssessmentDigest"]{continue;}
            let Some(branches)=prior["actualOriginalNumericalContextBranches"].as_array()else{continue;};
            let plain=branches.iter().filter(|b|b["branch"]=="current-original-only"&&b["complete"]==true&&b["actualInferencePrefixSha256"]==matched_baseline).collect::<Vec<_>>();
            let full=branches.iter().filter(|b|b["branch"]=="exact-context-conditioned"&&b["complete"]==true&&b["actualInferencePrefixSha256"]==prior["currentOriginalPrefixSha256"]).collect::<Vec<_>>();
            let ([plain],[full])=(plain.as_slice(),full.as_slice())else{continue;};
            if plain["actualOriginalContextSourcePins"].as_array().is_none_or(|v|!v.is_empty()){continue;}
            let Some(pins)=full["actualOriginalContextSourcePins"].as_array().filter(|v|!v.is_empty())else{continue;};
            let modes=[
               ("causal","actualReviewedCausalContextQualification","actualFrozenCausalCurrentTextEvidence","asterion.control.frozen-causal-original-context-association/1","actualComparableOriginalTokenCohortDigest","actualCurrentOriginalMeanCrossEntropy","actualIndependentlyReviewedCausalContextCompetence"),
               ("latent","actualReviewedLatentContextQualification","actualFrozenLatentCurrentTextEvidence","asterion.control.frozen-latent-original-context-association/1","actualComparableOriginalTokenCohortDigest","actualIntegratedMeanCrossEntropy","actualIndependentlyReviewedLatentCompetence"),
               ("observed","actualReviewedObservedContextQualification","actualFrozenObservedContextCurrentTextEvidence","asterion.control.frozen-observed-original-context-association/1","actualComparableOriginalTokenAndRightContextCohortDigest","actualObservedBidirectionalMeanCrossEntropy","actualIndependentlyReviewedOriginalContextCompetence"),
            ];
            let mut measures=vec![];
            for (mode,qualification,field,schema,cohort,loss,qualified) in modes{
                if !prior[qualification].is_object()||prior[qualification]!=row[qualification]||prior[qualification]["exactCheckpointSha256"]!=prior["exactCheckpointSha256"]||
                    prior[qualification]["candidateActivated"]!=false||prior[qualification]["externalEffectsAuthorized"]!=false{continue;}
                if mode=="causal"&&(prior[qualification]["actualOriginalSelectionAndHeldSourceDisjoint"]!=true||prior[qualification]["actualMatchedCurrentRoleBaseline"]!=true||
                    !prior[qualification]["actualQualifiedOriginalPrecedingContextLanguages"].as_array().is_some_and(|v|v.contains(&prior["sourceLanguage"]))){continue;}
                let a=&plain[field];let b=&full[field];
                if [a,b].iter().any(|r|r["schema"]!=schema||r["actualCurrentOriginalTextSha256"]!=current||
                    r[qualified]!=true||r["actualContextAssociationOnlyNotSemanticMeaning"]!=true||r["worldFactsAsserted"]!=false||r["externalEffectsAuthorized"]!=false){continue;}
                if !hex(&a[cohort])||a[cohort]!=b[cohort]||a["actualCurrentOriginalTargetTokensRanked"]!=b["actualCurrentOriginalTargetTokensRanked"]||
                   a["actualCurrentNumericalTargetCohortKind"]!="all-current-original-numerical-targets"||a["actualCurrentNumericalTargetCohortKind"]!=b["actualCurrentNumericalTargetCohortKind"]||
                   a["actualOriginalObservedRoleBoundaryCohortNotWholeTextPrediction"]!=false||b["actualOriginalObservedRoleBoundaryCohortNotWholeTextPrediction"]!=false{continue;}
                let Some(count)=a["actualCurrentOriginalTargetTokensRanked"].as_u64().filter(|v|*v>0)else{continue;};
                let (Some(x),Some(y))=(a[loss].as_f64().filter(|v|v.is_finite()&&*v>=0.),b[loss].as_f64().filter(|v|v.is_finite()&&*v>=0.))else{continue;};
                measures.push(json!({"actualLearnedContextRepresentation":mode,"actualExactSameOriginalCohort":a[cohort],"actualOriginalScoredTargets":count,
                    "actualFrozenCurrentOnlyCrossEntropy":x,"actualFrozenExactContextCrossEntropy":y,"actualExactContextConditionalGain":x-y,
                    "actualIndependentQualification":prior[qualification],"actualCurrentOnlyEvidence":a,"actualExactContextEvidence":b,
                    "actualAssociationNotSemanticMeaningOrCapabilityProof":true}));
            }
            if !measures.is_empty(){out.push(json!({"actualReviewedWorkRoot":source.source_root,"actualReviewedWorkRevision":source.source_revision,
                "actualReviewedWorkSourceSha256":source.source_sha256,"actualExactCheckpointSha256":prior["exactCheckpointSha256"],"actualOriginalTextSha256":current,
                "actualNativeSourceLanguage":prior["sourceLanguage"],"actualCurrentLanguageEvidence":prior["actualCurrentOriginalLanguageEvidence"],
                "actualExactPrefixSha256":prior["currentOriginalPrefixSha256"],"actualOriginalContextSourcePins":pins,
                "actualCurrentNativeContextMeasures":measures,"actualCandidateActivated":false,"actualExternalEffectAuthorityChanged":false}));}
        }
        out
    }
    /// Optional current exact native structural priors. The original owner-
    /// selected Work attachment is revalidated by its host lease. Here no
    /// prior record or generated label is admitted as a factual atom.
    pub(super) fn current_qualified_native_role_priors(&self,text:&str)->Result<Vec<Value>,String>{
      let current=asterion_store::persistence::hash(text.as_bytes());let mut out=vec![];for source in self.sources.iter(){if source.kind!="typed-observation"||!source.source_root.starts_with("reviewed-work:")||!source.text.contains("asterion.control.reviewed-native-role-context/1"){continue;}let Ok(row)=serde_json::from_str::<Value>(&source.text)else{continue;};let prior=&row["actualCurrentQualifiedNativeRoleProjection"];
       if row["schema"]!="asterion.control.reviewed-native-role-context/1"||row["sourceRoot"]!=source.source_root||row["resultDigest"]!=source.source_revision||row["externalEffectsAuthorized"]!=false||source.source_sha256!=asterion_store::persistence::hash(source.text.as_bytes())||prior["schema"]!="asterion.control.native-qualified-source-role-priors/1"||prior["exactCheckpointSha256"]!=row["checkpointSha256"]||prior["selectionRoleAssessmentDigest"]!=row["selectionRoleAssessmentDigest"]||prior["heldoutRoleAssessmentDigest"]!=row["heldoutRoleAssessmentDigest"]||prior["candidateActivated"]!=false||prior["weightsUpdated"]!=false||prior["worldFactsAsserted"]!=false||prior["externalEffectsAuthorized"]!=false{continue;}
       if prior["currentOriginalTextSha256"]!=current{continue;}let Some(rows)=prior["actualQualifiedNativeRolePriors"].as_array()else{continue;};let Some(labels)=prior["actualIndependentlyQualifiedRoleLabels"].as_array()else{continue;};if prior["sourceLanguage"].as_str().is_none_or(str::is_empty){continue;}
       let exact=rows.iter().all(|r|{let a=r["originalByteSpan"][0].as_u64().and_then(|v|usize::try_from(v).ok());let b=r["originalByteSpan"][1].as_u64().and_then(|v|usize::try_from(v).ok());let valid=a.zip(b).is_some_and(|(a,b)|a<b&&text.get(a..b)==r["originalSurface"].as_str());let label=&r["actualPredictedOriginalStructuralRole"];valid&&label.as_str().is_some_and(|v|{let fields=v.split(':').collect::<Vec<_>>();if fields.len()!=3||fields[0]!="ud"||fields[1].is_empty()||fields[2].is_empty(){return false;}match(fields[1],fields[2]){("*","*")=>false,("*",_)=>r["actualRoleFactorScope"]=="dependency-relation"&&r["actualCompleteJointRolePredicted"]==false,(_,"*")=>r["actualRoleFactorScope"]=="part-of-speech"&&r["actualCompleteJointRolePredicted"]==false,_=>r["actualRoleFactorScope"].as_str().unwrap_or("joint")=="joint"}})&&labels.contains(label)&&r["currentRoleTruthEstablished"]==false&&r["selectionIndependentRoleWitness"]["actualIndependentPredictionSourceGroups"].as_u64().is_some_and(|n|n>=2)&&r["heldoutIndependentRoleWitness"]["actualIndependentPredictionSourceGroups"].as_u64().is_some_and(|n|n>=2)});
       if exact&&!rows.is_empty(){
        // A latent projection is a distinct learned context association
        // witness. It must reopen the exact reviewed Work qualification
        // retained in the source receipt, rather than borrowing the
        // structural role's independent qualification. If unavailable,
        // preserve the previously admitted source role observations.
        let mut projection=prior.clone();
        let latent=&prior["actualReviewedLatentContextQualification"];
        if !latent.is_null()&&latent!=&row["actualReviewedLatentContextQualification"]{
         projection["actualReviewedLatentContextQualification"]=Value::Null;
         if let Some(branches)=projection["actualOriginalNumericalContextBranches"].as_array_mut(){
          for branch in branches{if let Some(body)=branch.as_object_mut(){body.remove("actualFrozenLatentCurrentTextEvidence");}}
         }
        }
        let observed=&prior["actualReviewedObservedContextQualification"];
        if !observed.is_null()&&observed!=&row["actualReviewedObservedContextQualification"]{
         projection["actualReviewedObservedContextQualification"]=Value::Null;
         if let Some(branches)=projection["actualOriginalNumericalContextBranches"].as_array_mut(){
          for branch in branches{if let Some(body)=branch.as_object_mut(){body.remove("actualFrozenObservedContextCurrentTextEvidence");}}
         }
        }
        out.push(json!({"sourceRoot":source.source_root,"sourceRevision":source.source_revision,"sourceSha256":source.source_sha256,"actualCurrentQualifiedNativeRoleProjection":projection}));
       }
      }Ok(out)
    }
    /// Reopen only an exact live reviewed original multilingual source
    /// acquisition. This does not admit generated labels as knowledge.
    pub(super) fn reviewed_contextual_parallel_lexicons(&self)->Result<Vec<Value>,String>{
      let mut out=Vec::new();
      for source in self.sources.iter(){if source.kind!="typed-observation"||!source.source_root.starts_with("reviewed-work:")||!source.text.contains("asterion.control.reviewed-native-contextual-parallel-lexicon/1"){continue;}let row:Value=serde_json::from_str(&source.text).map_err(|_|"E_INTEGRITY: reviewed contextual lexical source")?;
       let id=row["taskId"].as_str().filter(|v|!v.is_empty()).ok_or("E_SCOPE: original lexical Work identity")?;let digest=row["resultDigest"].as_str().filter(|v|v.len()==64&&v.bytes().all(|b|b.is_ascii_hexdigit())).ok_or("E_SCOPE: original lexical Work result pin")?;
       let expected=format!("reviewed-work:{}",asterion_store::persistence::hash(json!({"id":id,"digest":digest}).to_string().as_bytes()));
       if row["schema"]!="asterion.control.reviewed-native-contextual-parallel-lexicon/1"||source.source_root!=expected||row["sourceRoot"]!=expected||source.source_revision!=digest||source.source_sha256!=asterion_store::persistence::hash(source.text.as_bytes())||row["hostOriginalParallelCorpusBytesRevalidated"]!=true||row["fitFrozenBeforeHeldout"]!=true||row["originalDocumentDisjoint"]!=true||row["heldoutParametersUpdated"]!=false||row["semanticTruthQualified"]!=false||row["worldFactsAsserted"]!=false||row["externalEffectsAuthorized"]!=false||!source.facts.is_empty()||!source.rules.is_empty()||!["sourceOriginalSha256","targetOriginalSha256"].iter().all(|name|row[*name].as_str().is_some_and(|pin|pin.len()==64&&pin.bytes().all(|b|b.is_ascii_hexdigit())))||row["sourceOriginalSha256"]==row["targetOriginalSha256"]{return Err("E_INTEGRITY: reviewed original multilingual source evidence changed".into());}
       out.push(row);
      }Ok(out)
    }
    /// Reopen original structural role programs through the same exact
    /// currently reviewed Work lease, independently of lexical sense truth.
    pub(super) fn reviewed_compositional_role_programs(&self)->Result<Vec<Value>,String>{
      let mut out=Vec::new();for source in self.sources.iter(){if source.kind!="typed-observation"||!source.source_root.starts_with("reviewed-work:")||!source.text.contains("asterion.control.reviewed-native-compositional-role-programs/1"){continue;}let row:Value=serde_json::from_str(&source.text).map_err(|_|"E_INTEGRITY: reviewed original compositional role source")?;
       let id=row["taskId"].as_str().filter(|v|!v.is_empty()).ok_or("E_SCOPE: original role Work identity")?;let digest=row["resultDigest"].as_str().filter(|v|v.len()==64&&v.bytes().all(|b|b.is_ascii_hexdigit())).ok_or("E_SCOPE: original role Work result pin")?;
       let expected=format!("reviewed-work:{}",asterion_store::persistence::hash(json!({"id":id,"digest":digest}).to_string().as_bytes()));
       if row["schema"]!="asterion.control.reviewed-native-compositional-role-programs/1"||source.source_root!=expected||row["sourceRoot"]!=expected||source.source_revision!=digest||source.source_sha256!=asterion_store::persistence::hash(source.text.as_bytes())||row["hostOriginalParallelCorpusBytesRevalidated"]!=true||row["roleLabelsWereNotIdentityAnchors"]!=true||row["predicateMeaningOrWorldIdentityEstablished"]!=false||row["externalEffectsAuthorized"]!=false||!source.facts.is_empty()||!source.rules.is_empty()||!["sourceOriginalSha256","targetOriginalSha256"].iter().all(|name|row[*name].as_str().is_some_and(|pin|pin.len()==64&&pin.bytes().all(|b|b.is_ascii_hexdigit())))||row["sourceOriginalSha256"]==row["targetOriginalSha256"]{return Err("E_INTEGRITY: reviewed original compositional role evidence changed".into());}out.push(row);
      }Ok(out)
    }
    pub(super) fn original_source_snapshot(&self)->OriginalSourceSnapshot{OriginalSourceSnapshot(self.sources.clone())}
    pub(super) fn source_packet_lease(&self)->Option<&str>{let g=self.source_packet_generation?;self.source_packet_lease.as_deref().filter(|scope|source_packet_cache::generation_current(scope,g))}
    pub(super) fn source_packet_generation(&self)->Option<u64>{self.source_packet_lease()?;self.source_packet_generation}
    pub(super) fn source_packet_generation_current(&self)->bool{self.source_packet_generation.is_none_or(|g|self.source_packet_lease.as_deref().is_some_and(|scope|source_packet_cache::generation_current(scope,g)))}
    pub(super) fn current_scope_revoked_roots(&self)->BTreeSet<String>{self.source_packet_lease().map(source_packet_cache::revoked_roots).unwrap_or_default()}

    pub(super) fn declared_source_packet_lease(&self)->Option<&str>{self.source_packet_lease.as_deref()}
    /// Exact foreground character and presentation receipts. These are not
    /// scene pixels, source-derived world facts, or action authorization.
    pub(super) fn original_elysium_presence_sources(&self)->impl Iterator<Item=(&str,&str,&str,&str,&[Fact])>{
        let current=self.source_packet_lease().is_some();
        self.sources.iter().filter(move |s|current&&(s.source_root.starts_with("reviewed-elysium-character:")||s.source_root.starts_with("reviewed-elysium-character-representation:")||s.source_root.starts_with("reviewed-elysium-presence:")||s.source_root.starts_with("reviewed-elysium-initiative-preference:"))).map(|s|(s.source_root.as_str(),s.source_sha256.as_str(),s.kind.as_str(),s.text.as_str(),s.facts.as_slice()))
    }
    /// Original reviewed acoustic sources in either a visual or a deliberately
    /// no-screen foreground conversation. A voice-only source is never used
    /// to establish the existence of image pixels or a visual world.
    pub(super) fn foreground_conversation_anchor(&self,time:Option<i64>)->Option<(&str,&Value)>{
        let lease=self.source_packet_lease()?;let generation=self.source_packet_generation()?;let mut found=self.sources.iter().filter_map(|s|{if !source_packet_cache::source_allowed(lease,generation,&s.source_root){return None;}let f=s.facts.iter().find(|f|f.epistemic==Epistemic::Observed&&!f.atom.negative&&f.valid.contains(time)&&f.atom.predicate=="elysium_actual_owner_opened_foreground_conversation")?;let v=f.atom.arguments.get(1)?;(v["actualVisualObservationSelected"]==false).then_some((s.source_root.as_str(),v))});let first=found.next()?;found.next().is_none().then_some(first)
    }
    pub(super) fn foreground_conversation_without_screen(&self,time:Option<i64>)->Option<(&str,&Value)>{
        if self.original_image_facts().next().is_some(){return None;}self.foreground_conversation_anchor(time)
    }
    pub(super) fn original_voice_facts(&self)->impl Iterator<Item=(&str,&[Fact])>{self.sources.iter().filter(|s|s.source_root.starts_with("reviewed-elysium-voice:")&&matches!(s.kind.as_str(),"local-preview-temporal-measurement"|"local-voice-measurement")).map(|s|(s.source_root.as_str(),s.facts.as_slice()))}
    pub(super) fn original_reviewed_voice_text_corrections(&self)->Result<Vec<(&str,Value)>,String>{
        let (Some(lease),Some(generation))=(self.source_packet_lease(),self.source_packet_generation())else{return Ok(vec![]);};
        let mut rows=Vec::new();for source in self.sources.iter(){if !source_packet_cache::source_allowed(lease,generation,&source.source_root){continue;}if let Some(row)=source.elysium_reviewed_voice_text_correction()?{if row["actualOriginalUntranscribedAcousticSourceRoot"].as_str().is_some_and(|r|source_packet_cache::source_allowed(lease,generation,r)){rows.push((source.source_root.as_str(),row));}}}Ok(rows)
    }
    pub(super) fn original_untranscribed_acoustic_facts(&self)->impl Iterator<Item=(&str,&[Fact])>{self.sources.iter().filter(|s|s.kind=="local-voice-measurement"&&s.source_root.starts_with("reviewed-elysium-acoustic:")).map(|s|(s.source_root.as_str(),s.facts.as_slice()))}
    /// Revalidate the source generation and individual revocation before a
    /// read-only learned proposal consumes an observation from the live packet.
    pub(super) fn dialogue_perceptual_facts(&self)->impl Iterator<Item=(&str,&[Fact])>{
        self.original_perceptual_facts().filter(|(root,_)|self.source_packet_generation_current()&&self.source_packet_lease().zip(self.source_packet_generation()).is_none_or(|(lease,g)|source_packet_cache::source_allowed(lease,g,root)))
    }
    pub(super) fn original_perceptual_facts(&self)->impl Iterator<Item=(&str,&[Fact])>{self.sources.iter().filter(|s|visual_source_kind(&s.kind)||s.kind=="local-voice-measurement"&&(s.source_root.starts_with("reviewed-elysium-voice:")||s.source_root.starts_with("reviewed-elysium-acoustic:"))).map(|s|(s.source_root.as_str(),s.facts.as_slice()))}
    /// The common proof consumer includes exact acoustic/foreground-clock
    /// facts without presenting them as image observations. The active
    /// source-generation and tombstone are evaluated at every read.
    pub(super) fn original_perceptual_proof_facts(&self)->impl Iterator<Item=(&str,&[Fact])>{
        let current=self.source_packet_generation_current();let scope=self.source_packet_lease().zip(self.source_packet_generation());
        self.sources.iter().filter(move |s|current&&perceptual_proof_source(s)&&scope.is_none_or(|(lease,generation)|source_packet_cache::source_allowed(lease,generation,&s.source_root))).map(|s|(s.source_root.as_str(),s.facts.as_slice()))
    }
    pub(super) fn original_visual_facts(&self)->impl Iterator<Item=(&str,&[Fact])>{self.sources.iter().filter(|s|visual_source_kind(&s.kind)||office_composition_source(s)).map(|s|(s.source_root.as_str(),s.facts.as_slice()))}
    /// Exact time-qualified original source fact proofs. Cached positions
    /// and hashes are valid only for this immutable already-authorized
    /// source packet. Current source roots, original fact authority, and
    /// validity are rechecked every time; no cached access to omitted roots.
    pub(super) fn original_visual_fact_proofs(&self,id:&str,roots:&BTreeSet<String>,time:Option<i64>)->Vec<(String,String)>{
        if !self.source_packet_generation_current(){return Vec::new();}let mut out=Vec::new();let mut lookup=|si:usize,fi:usize|{
            let Some(source)=self.sources.get(si)else{return;};let Some(f)=source.facts.get(fi)else{return;};
            if !perceptual_proof_source(source)||!roots.contains(&source.source_root)||f.id!=id||f.atom.negative||!f.valid.contains(time)||f.sources.len()!=1||f.sources[0]!=source.source_root{return;}
            if let(Some(scope),Some(generation))=(self.source_packet_lease(),self.source_packet_generation()){if !source_packet_cache::source_allowed(scope,generation,&source.source_root){return;}}
            if let Some(digest)=self.original_visual_proofs.digest((si,fi),f){out.push((source.source_root.clone(),digest));}
        };
        if let Some(index)=self.original_visual_proofs.index(&self.sources){for &(si,fi)in index.by_id.get(id).into_iter().flatten(){lookup(si,fi);}}
        else{for(si,source)in self.sources.iter().enumerate().filter(|(_,s)|perceptual_proof_source(s)&&roots.contains(&s.source_root)){for(fi,f)in source.facts.iter().enumerate(){if f.id==id{lookup(si,fi);}}}}
        out
    }
    /// Reopen an individual exact perceptual fact from the same immutable
    /// index used by canonical scene proofs. Ambiguous IDs, retired roots
    /// and stale source leases cannot become current presence evidence.
    pub(super) fn original_perceptual_fact(&self,root:&str,id:&str,time:Option<i64>)->Option<&Fact>{
        if !self.source_packet_generation_current(){return None;}
        if let(Some(scope),Some(generation))=(self.source_packet_lease(),self.source_packet_generation()){if !source_packet_cache::source_allowed(scope,generation,root){return None;}}
        let lookup=|si:usize,fi:usize|{let s=self.sources.get(si)?;let f=s.facts.get(fi)?;(s.source_root==root&&perceptual_proof_source(s)&&f.id==id&&!f.atom.negative&&f.valid.contains(time)&&f.sources.len()==1&&f.sources[0]==root).then_some(f)};
        let mut found=None;
        if let Some(index)=self.original_visual_proofs.index(&self.sources){for &(si,fi) in index.by_id.get(id).into_iter().flatten(){if let Some(f)=lookup(si,fi){if found.replace(f).is_some(){return None;}}}}
        else{for(si,source)in self.sources.iter().enumerate().filter(|(_,s)|s.source_root==root&&perceptual_proof_source(s)){for(fi,f)in source.facts.iter().enumerate(){if f.id==id{if let Some(f)=lookup(si,fi){if found.replace(f).is_some(){return None;}}}}}}
        found
    }
    pub(super) fn screen_sample(&self)->Option<(&str,&str)>{
        let [source]=self.sources.as_slice() else{return None;};
        (source.kind==screen_scene::KIND).then_some((&source.source_root,&source.text))
    }
    pub(super) fn original_image_facts(&self)->impl Iterator<Item=(&str,&[Fact])>{self.sources.iter().filter(|s|s.kind=="local-image-measurement").map(|s|(s.source_root.as_str(),s.facts.as_slice()))}
    pub(super) fn local_work_roots(&self)->impl Iterator<Item=&str>{self.sources.iter().filter(|s|s.kind=="reviewed-local-work-result").map(|s|s.source_root.as_str())}
    /// Ground an engineering argument only in an exact, currently admitted
    /// specialist mapping. Never infer a selector from arbitrary text or
    /// select between equal names from different repository revisions.
    pub(super) fn mapped_entry_selector(&self,label:&str,time:Option<i64>,cancel:&AtomicBool)->Result<Option<Value>,String>{
        let mut candidates=Vec::new();
        for source in self.sources.iter(){
            if cancel.load(Ordering::Acquire){return Err("E_CANCELLED: reviewed entry selection".into());}
            if source.kind!="typed-observation"||!source.source_root.starts_with("reviewed-repository:"){continue;}
            let current=|fact:&Fact|fact.epistemic==Epistemic::Observed&&fact.valid.contains(time)&&
                fact.sources.len()==1&&fact.sources[0]==source.source_root&&fact.atom.arguments.len()==2;
            for alias in &source.facts{
                if cancel.load(Ordering::Acquire){return Err("E_CANCELLED: reviewed entry selection".into());}
                if !current(alias)||alias.atom.predicate!="alias_of"||alias.atom.arguments[0]!=label{continue;}
                if alias.atom.negative{return Ok(None);}
                let Some(entity)=alias.atom.arguments[1].as_str()else{continue;};
                if !entity.starts_with(&format!("{}:entry:",source.source_root)){continue;}
                let mut selectors=Vec::new();let mut snapshots=Vec::new();
                for fact in &source.facts{
                    if cancel.load(Ordering::Acquire){return Err("E_CANCELLED: reviewed entry selection".into());}
                    if !current(fact)||fact.atom.negative{continue;}
                    if fact.atom.predicate=="entry_selector"&&fact.atom.arguments[0]==entity&&fact.atom.arguments[1].is_object(){
                        selectors.push(fact);
                    }
                    if fact.atom.predicate=="snapshot_entry"&&fact.atom.arguments[1]==entity{
                        snapshots.push(fact);
                    }
                }
                if selectors.len()!=1||snapshots.len()!=1{return Ok(None);}
                let selector=selectors[0];let snapshot=snapshots[0];
                let Some(pin)=snapshot.atom.arguments[0].as_str().and_then(|v|v.strip_prefix("repository-snapshot:"))
                    .filter(|v|v.len()==64&&v.bytes().all(|b|b.is_ascii_digit()||matches!(b,b'a'..=b'f')))else{return Ok(None);};
                candidates.push(json!({"schema":"asterion.control.entry-selector-binding/1","originalLabel":label,
                    "entryEntity":entity,"sourceRoot":source.source_root,"snapshotDigest":pin,
                    "selector":selector.atom.arguments[1],"aliasFactId":alias.id,"selectorFactId":selector.id,
                    "snapshotFactId":snapshot.id,"worldEffectsAuthorized":false}));
                if candidates.len()>1{return Ok(None);}
            }
        }
        Ok(candidates.pop())
    }

    /// Reopen the original objective identity only when an explicitly
    /// selected current Work receipt proves the same complete grounded
    /// goal and selected roots. An unrelated old result is not continuation.
    pub(super) fn planned_goal_origin(&self,desired:&[Atom],reference:&BTreeSet<String>,model_revision:&str)->Result<Option<Value>,String>{
        let goal_keys=desired.iter().map(Atom::key).collect::<BTreeSet<_>>();
        let mut origins:BTreeMap<String,(BTreeSet<String>,Value)>=BTreeMap::new();
        for source in self.sources.iter(){
            if source.kind!="reviewed-local-work-result"{continue;}
            source.local_work_result()?;
            let body:Value=serde_json::from_str(&source.text).map_err(|e|e.to_string())?;
            let objective=&body["objective"];
            if objective["modelRevision"]!=model_revision||!objective["originalGoalAtoms"].is_array()||
                !objective["referenceSourceRoots"].is_array()||objective["nativePlanDigest"].as_str().is_none_or(str::is_empty){continue;}
            let stored:Vec<Atom>=decode(&objective["originalGoalAtoms"],"original reviewed goal atoms")?;
            if stored.len()!=desired.len()||stored.iter().map(Atom::key).collect::<BTreeSet<_>>()!=goal_keys{continue;}
            let roots=objective["referenceSourceRoots"].as_array().unwrap().iter().map(|root|
                root.as_str().map(str::to_owned).ok_or("E_EVIDENCE: original selected goal root missing".to_owned()))
                .collect::<Result<BTreeSet<_>,_>>()?;
            if &roots!=reference{continue;}
            let origin=objective.get("originalGoalSource").unwrap_or(&objective["sourceRoot"]).as_str()
                .filter(|root|root.starts_with("transient:")&&root.len()==74&&root[10..].bytes().all(|b|b.is_ascii_hexdigit()))
                .ok_or("E_EVIDENCE: original selected objective identity changed")?;
            let pin=objective["reviewedModelPin"].clone();
            let entry=origins.entry(origin.to_owned()).or_insert_with(||(BTreeSet::new(),pin.clone()));
            if entry.1!=pin{return Ok(None);}
            entry.0.insert(source.source_root.clone());
        }
        if origins.len()!=1{return Ok(None);}
        let (origin,(roots,model_pin))=origins.into_iter().next().unwrap();
        Ok(Some(json!({"originalGoalSource":origin,"reviewedWorkSourceRoots":roots,"originalGoalAtoms":desired,
            "referenceSourceRoots":reference,"modelRevision":model_revision,"reviewedModelPin":model_pin,
            "externalEffectsAuthorized":false})))
    }
    pub(super) fn operators(&self)->Result<Vec<planning::Operator>,String>{
        let mut operators=Vec::new();
        for source in self.sources.iter(){if let Some(operator)=source.transition()?{operators.push(operator);}}
        Ok(operators)
    }
    pub(super) fn open(value:Option<&Value>,utterance:&str,model:&Value,memory:u64,use_exact_packet_cache:bool,scope:Option<&str>)->Result<Self,String>{
        if scope.is_some_and(|s|!source_packet_cache::valid_scope(s)){return Err("E_EVIDENCE: exact ephemeral Elysium source lease required".into());}
        let Some(value)=value else{if let Some(scope)=scope{source_packet_cache::retire_scope(scope);}else if use_exact_packet_cache{source_packet_cache::clear();}return Ok(Self::default());};
        let generation=scope.and_then(source_packet_cache::scope_generation);
        if let (Some(scope),Some(g))=(scope,generation){let rows=value.as_array().ok_or("E_EVIDENCE: reviewed source array required")?;if rows.iter().any(|r|r["sourceRoot"].as_str().is_none_or(|root|!source_packet_cache::source_allowed(scope,g,root))){return Err("E_STALE: retired original Elysium source identity or packet generation".into());}}
        let model_roots=model["evidence"].as_array().into_iter().flatten().chain(model["sourceWorks"].as_array().into_iter().flatten())
            .filter_map(Value::as_str).collect::<BTreeSet<_>>();
        let key=source_packet_cache::identity(value,&model_roots,memory,use_exact_packet_cache,scope);
        if let Some((sources,original_visual_proofs))=key.as_ref().and_then(|k|source_packet_cache::find(k,utterance,memory,scope)){if let(Some(scope),Some(g))=(scope,generation){if !source_packet_cache::generation_current(scope,g){return Err("E_STALE: reviewed source generation retired during cache admission".into());}}return Ok(Self{sources,original_visual_proofs,source_packet_lease:scope.map(str::to_owned),source_packet_generation:generation,..Self::default()});}
        let prior=key.as_ref().and_then(|k|source_packet_cache::reuse(k,scope,memory));let rows=value.as_array().ok_or("E_EVIDENCE: reviewed source array required")?;
        let mut sources=Vec::<Arc<Source>>::with_capacity(rows.len());let mut old_to_new=BTreeMap::new();let mut roots=BTreeSet::<String>::new();
        for(index,row)in rows.iter().enumerate(){
            let reused=key.as_ref().and_then(|k|prior.as_ref().and_then(|p|p.source(k,index)));
            let source=if let Some((previous,source))=reused{old_to_new.insert(previous,index);source}else{
                let mut source:Source=decode(row,"reviewed source evidence")?;
                materialize_exact_visual_source_body_references(&source.source_root,&source.source_revision,&source.source_sha256,&source.kind,&source.text,&mut source.facts,memory)?;
                if source.source_sha256!=asterion_store::persistence::hash(source.text.as_bytes()){return Err("E_EVIDENCE: exact reviewed source bytes required".into());}
            source.historical_owner_provenance()?;source.elysium_canonical_assistant_provenance()?;source.browser_provenance()?;source.transition()?;source.local_work_result()?;source.relative_scene_provenance()?;source.semantic_scene_provenance()?;source.diagram_topology_provenance()?;source.visual_language_context_provenance()?;source.scene_continuity_provenance()?;source.open_visual_concept_provenance()?;source.visual_source_memory_provenance()?;source.source_objective_projection_provenance()?;source.original_pixel_source_provenance()?;source.document_visual_panel_provenance()?;source.highres_projected_video_provenance()?;source.audiovisual_source_context_provenance()?;source.stereo_source_depth_provenance()?;source.stereo_spatial_map_provenance()?;source.original_source_visibility_provenance()?;source.exact_decoded_raster_equivalence_provenance()?;source.native_screen_detail_projection_provenance()?;source.original_pdf_grayscale_replication_provenance()?;source.original_pdf_rgb_page_provenance()?;source.selected_pdf_text_source_provenance()?;nexus_record::validate(&source.source_root,&source.source_revision,&source.source_sha256,&source.kind,&source.text,!source.facts.is_empty()||!source.rules.is_empty()||!source.grammar_sources.is_empty())?;source.selected_office_document_provenance()?;source.original_office_composition_provenance()?;source.original_office_embedded_picture_provenance()?;source.articulated_source_part_provenance()?;source.original_recording_attention_provenance()?;source.original_recording_visual_text_provenance()?;source.original_recording_speech_source_provenance()?;source.original_recording_visual_working_clock_provenance()?;source.original_source_contour_layering_provenance()?;source.original_source_layout_affordance_provenance()?;source.original_source_reflection_provenance()?;source.original_source_monocular_perspective_provenance()?;source.elysium_foreground_conversation_provenance()?;source.elysium_visual_attachment_provenance()?;source.elysium_camera_photo_provenance()?;source.elysium_voice_source_provenance()?;source.elysium_untranscribed_acoustic_source_provenance()?;source.elysium_reviewed_voice_text_correction()?;source.explicit_preview_endpoint_provenance()?;source.continuous_screen_tracker_provenance()?;
            if source.kind=="reviewed-static-artifact"{if !source.facts.is_empty()||!source.rules.is_empty()||source.text.len()>8*1024*1024{return Err("E_EVIDENCE: exact reviewed static source extent and scope".into());}let row:Value=serde_json::from_str(&source.text).map_err(|e|e.to_string())?;super::binary_meaning::validate_source(&row,&source.source_root,&source.source_revision)?;}
            if source.kind=="retained-conditional-document"{
                let grammar=source.grammar_sources.iter().map(String::as_str).collect::<BTreeSet<_>>();
                let valid=|roots:&[String]|roots.contains(&source.source_root)&&roots.iter().all(|root|root==&source.source_root||grammar.contains(root.as_str()));
                if grammar.iter().any(|root|!model_roots.contains(root))||
                    source.facts.iter().any(|f|f.epistemic!=Epistemic::Hypothesis||!valid(&f.sources))||
                    source.rules.iter().any(|r|r.epistemic!=Epistemic::Hypothesis||!valid(&r.sources)){
                    return Err("E_EVIDENCE: retained project claims exceeded conditional source/model evidence".into());
                }
            }else if !source.grammar_sources.is_empty()||source.unresolved_spans!=0||
                source.facts.iter().any(|f|!matches!(f.epistemic,Epistemic::Observed|Epistemic::Hypothesis)
                    ||f.sources.len()!=1||f.sources[0]!=source.source_root)
                ||source.rules.iter().any(|r|r.epistemic!=Epistemic::Hypothesis||r.sources.len()!=1||r.sources[0]!=source.source_root){
                return Err("E_EVIDENCE: typed reviewed observations cannot supply authority or other source roots".into());
            }
                Arc::new(source)
            };
            // These conditions depend on the *current* turn and complete
            // selected source set, so reuse never skips them.
            if source.source_root.is_empty()||source.source_root==utterance||!roots.insert(source.source_root.clone())||
                source.source_revision.is_empty()||source.kind.is_empty()||source.text.trim().is_empty(){return Err("E_EVIDENCE: exact distinct reviewed source bytes required".into());}
            if source.kind==screen_scene::KIND && (rows.len()!=1||source.source_root!=format!("reviewed-screen:{}",source.source_sha256)||
                source.source_revision!=source.source_sha256||!source.facts.is_empty()||!source.rules.is_empty()||source.browser_header.is_some()||source.label.is_some()||
                source.language.is_some()||source.text.len()>262144){return Err("E_EVIDENCE: transient screen scope required".into());}
            sources.push(source);
        }
        validate_current_original_visual_peer_lineage(&sources)?;validate_current_foreground_voice_lineage(&sources,scope)?;validate_retained_ordinary_elysium_lineage(&sources)?;
        let sources=Arc::new(sources);let original_visual_proofs=prior.as_ref().map(|p|p.proofs(&old_to_new,memory)).unwrap_or_else(||Arc::new(OriginalVisualProofCache::new(memory)));
        if let(Some(scope),Some(g))=(scope,generation){if !source_packet_cache::generation_current(scope,g){return Err("E_STALE: reviewed source generation retired during original admission".into());}}
        if let Some(key)=key{source_packet_cache::retain(key,&sources,&original_visual_proofs,scope,memory);}
        Ok(Self{sources,original_visual_proofs,source_packet_lease:scope.map(str::to_owned),source_packet_generation:generation,..Self::default()})
    }
    // Only conditionals that genuinely depend on currently reviewed
    // sources may be presented as source findings. Internal hypotheses or
    // assumptions do not become source statements simply by sharing a query.
    pub(super) fn reviewed_query_rows(&self,answer:&Value)->Vec<Value>{
        if answer["closureComplete"]!=true{return vec![];}
        let roots=self.roots().collect::<BTreeSet<_>>();
        answer["conditionalSolutions"].as_array().into_iter().flatten().filter(|row|{
            let Some(witnesses)=row["evidence"].as_array()else{return false;};
            let mut reviewed=false;
            for witness in witnesses{
                match witness["epistemic"].as_str(){
                    Some("hypothesis")=>{
                        if !witness["sources"].as_array().is_some_and(|sources|sources.iter().any(|root|
                            root.as_str().is_some_and(|root|roots.contains(root)))&&sources.iter().all(|root|
                            root.as_str().is_some_and(|root|!root.starts_with("reviewed-repository:")||roots.contains(root)))){return false;}
                        reviewed=true;
                    },
                    Some("observed"|"trusted"|"acquired"|"inferred")=>{},
                    _=>return false,
                }
            }
            reviewed
        }).cloned().collect()
    }
    pub(super) fn reviewed_query_opposites(&self,queries:&[Atom],answer:&Value)->Vec<Value>{
        if answer["closureComplete"]!=true{return vec![];}
        let roots=self.roots().collect::<BTreeSet<_>>();
        let mut result=Vec::new();
        for (index,(query,summary)) in queries.iter().zip(answer["conjuncts"].as_array().into_iter().flatten()).enumerate(){
            // An existential/open question is not refuted by one excluded
            // value. Only a completely grounded condition may be disputed.
            if query.arguments.iter().any(|term|!semantic::variables(term).is_empty()){continue;}
            let opposite=json!(query.opposite());
            for witness in summary["conditional"].as_array().into_iter().flatten(){
                if witness["atom"]==opposite&&witness["epistemic"]=="hypothesis"&&witness["supportsRequestedPolarity"]==false&&
                    witness["sources"].as_array().is_some_and(|sources|sources.iter().any(|source|
                        source.as_str().is_some_and(|root|roots.contains(root)))&&sources.iter().all(|source|
                        source.as_str().is_some_and(|root|!root.starts_with("reviewed-repository:")||roots.contains(root)))){
                    result.push(json!({"queryIndex":index,"evidence":witness,"sourceTruthIndependentlyEstablished":false}));
                }
            }
        }
        result
    }
    fn visual_text_rows(&self)->Vec<(String,String,String)>{
        let mut rows=vec![];
        for source in self.sources.iter(){
            if source.kind!="local-image-measurement"||!(source.source_root.starts_with("reviewed-image:")||source.source_root.starts_with("reviewed-pdf-page-image:")){continue;}
            let emitted=source.facts.iter().filter(|f|f.epistemic==Epistemic::Observed&&!f.atom.negative&&f.atom.predicate=="local_ocr_tentative_text"&&f.atom.arguments.len()==2)
                .filter_map(|f|Some((f.atom.arguments[0].as_str()?,f.atom.arguments[1].as_str()?))).collect::<BTreeSet<_>>();
            for fact in &source.facts{
                if fact.epistemic!=Epistemic::Hypothesis||fact.atom.negative||fact.atom.predicate!="image_text_hypothesis"||fact.atom.arguments.len()!=2{continue;}
                let (Some(entity),Some(text))=(fact.atom.arguments[0].as_str(),fact.atom.arguments[1].as_str())else{continue;};
                if !entity.starts_with(&format!("{}:ocr-line:",source.source_root))||text.trim().is_empty(){continue;}
                if emitted.contains(&(entity,text)){rows.push((source.source_root.clone(),entity.to_owned(),text.to_owned()));}
            }
        }
        rows.sort();rows.dedup();rows
    }
    /// Independent conversational clauses belong to the same original owner
    /// utterance and may read its exact, fully admitted source scope. Reset
    /// query-specific work; do not reacquire facts or duplicate reviewed
    /// transitions already present in the parent's native state.
    pub(super) fn conversational_child_scope(&self)->Option<Self>{if self.is_empty(){return Some(Self::default());}if !self.valid_cursor()||self.cursor!=self.sources.len()||self.pending.is_some()||!self.historical_replay.is_null(){return None;}Some(Self{sources:self.sources.clone(),cursor:self.cursor,pending:None,receipts:self.receipts.clone(),source_packet_lease:self.source_packet_lease.clone(),source_packet_generation:self.source_packet_generation,link_cursor:0,cross_candidates:0,visual_cursor:0,supplemental:vec![],historical_replay:Value::Null,comparison:None,source_wire_extent:self.source_wire_extent.clone(),current_document_identity:std::sync::OnceLock::new(),ordinary_comparison_cache:self.ordinary_comparison_cache.clone(),ordinary_comparison_work_proofs:self.ordinary_comparison_work_proofs.clone(),original_visual_proofs:self.original_visual_proofs.clone()})}
    /// Read-only replay of one actual original source objective. Reuse only
    /// the exact currently admitted immutable sources explicitly selected
    /// for that original scope. A later source or retired peer is not
    /// supplied by the wider foreground packet or by its cache.
    /// Exact compact pin over the currently admitted source subset and all
    /// original fact/rule identities. Revalidation reuses immutable source
    /// proof digests, not previously computed visual answers.
    pub(super) fn original_source_projection_identity(&self,roots:&BTreeSet<String>)->Result<Option<Value>,String>{
        use sha2::{Digest,Sha256};let(Some(lease),Some(generation))=(self.source_packet_lease(),self.source_packet_generation())else{return Ok(None);};
        let mut rows=Vec::new();let mut admitted=BTreeSet::new();for(i,source)in self.sources.iter().enumerate(){if !roots.contains(&source.source_root){continue;}if !source_packet_cache::source_allowed(lease,generation,&source.source_root){return Ok(None);}
            let mut digests=Sha256::new();digests.update(b"control.current-original-source-fact-inventory/1\0");for(j,f)in source.facts.iter().enumerate(){let Some(pin)=self.original_visual_proofs.digest((i,j),f)else{return Ok(None);};digests.update(pin.as_bytes());}for r in &source.rules{let pin=digest("control.current-original-source-rule-identity",&json!(r))?;digests.update(pin.as_bytes());}
            rows.push(json!({"sourceRoot":source.source_root,"sourceRevision":source.source_revision,"sourceSha256":source.source_sha256,"actualOriginalSourceFactCount":source.facts.len(),"actualOriginalSourceRuleCount":source.rules.len(),"actualOriginalSourceFactAndRuleInventorySha256":format!("{:x}",digests.finalize())}));admitted.insert(source.source_root.clone());
        }
        if roots.is_empty()||&admitted!=roots||!source_packet_cache::generation_current(lease,generation){return Ok(None);}Ok(Some(json!(rows)))
    }
    pub(super) fn conversational_original_source_projection(&self,roots:&BTreeSet<String>,memory:u64)->Result<Option<Self>,String>{
        let (Some(lease),Some(generation))=(self.source_packet_lease(),self.source_packet_generation())else{return Ok(None);};
        if roots.is_empty()||!self.valid_cursor()||self.cursor!=self.sources.len()||self.pending.is_some()||!self.historical_replay.is_null(){return Ok(None);}
        let mut projected=Vec::new();let mut receipts=Vec::new();let mut mapping=BTreeMap::new();let mut admitted=BTreeSet::new();
        for (old,source) in self.sources.iter().enumerate(){if !roots.contains(&source.source_root){continue;}if !source_packet_cache::source_allowed(lease,generation,&source.source_root){return Ok(None);}mapping.insert(old,projected.len());projected.push(source.clone());receipts.push(self.receipts[old].clone());admitted.insert(source.source_root.clone());}
        if &admitted!=roots||!source_packet_cache::generation_current(lease,generation){return Ok(None);}validate_current_original_visual_peer_lineage(&projected)?;validate_current_foreground_voice_lineage(&projected,Some(lease))?;validate_retained_ordinary_elysium_lineage(&projected)?;
        let cursor=projected.len();let proofs=Arc::new(self.original_visual_proofs.remapped(&mapping,memory));
        Ok(Some(Self{sources:Arc::new(projected),cursor,pending:None,receipts,source_packet_lease:Some(lease.to_owned()),source_packet_generation:Some(generation),original_visual_proofs:proofs,..Self::default()}))
    }
    pub(super) fn valid_cursor(&self)->bool{self.source_packet_generation_current()&&self.cursor<=self.sources.len()&&self.receipts.len()==self.cursor&&self.visual_cursor<=self.visual_text_rows().len()&&self.comparison.as_ref().is_none_or(|cursor|cursor.valid())&&(self.historical_replay.is_null()||self.cursor==self.sources.len()&&self.historical_replay["schema"]=="asterion.control.reviewed-historical-correction-cursor/1"&&self.historical_replay["nextPair"].as_u64().zip(self.historical_replay["pairCount"].as_u64()).is_some_and(|(next,total)|next<total)&&self.historical_replay["sourceBinding"].is_string()&&self.historical_replay["knowledgeRevision"].is_string())}
    pub(super) fn progress(&self)->Value{
        let mut report=json!({"sourcesTotal":self.sources.len(),"sourcesIntegrated":self.cursor,"sourceReceipts":self.receipts,
            "sourceTruthIndependentlyEstablished":false,"externalEffectsAuthorized":false,
            "crossSourceCallSitesProcessed":self.link_cursor,"crossSourceCandidates":self.cross_candidates});
        let visual_total=self.visual_text_rows().len();if visual_total>0{report["visualTextSemanticAnalysis"]=json!({"processed":self.visual_cursor,"total":visual_total,"recognitionTruthEstablished":false,"externalEffectsAuthorized":false});}
        if !self.supplemental.is_empty(){report["supplementalObservations"]=json!(self.supplemental);}
        if let Some(comparison)=&self.comparison{
            if comparison.total()>0{report["reviewedSnapshotComparisons"]=json!({"completed":comparison.completed(),"total":comparison.total(),"wholeRepositoryQualification":false});}
            if comparison.dependencies_total()>0{report["reviewedRepositoryDependencyCandidates"]=json!({"completed":comparison.dependencies_completed(),
                "total":comparison.dependencies_total(),"runtimeBindingEstablished":false,"wholeRepositoryQualification":false});}
            if let Some(paths)=comparison.path_progress(){report["reviewedRepositoryDependencyPaths"]=paths;}
        }
        report
    }
    /// Rebased dialogue with exactly the same validated knowledge revision
    /// does not require the original reviewed bytes or measured source
    /// graph to be acquired again. Each original source receipt remains
    /// independently pinned; changed authorization still retracts it.
    pub(super) fn unchanged_original_acquisition_complete(&self)->bool{
        self.cursor==self.sources.len()&&self.pending.is_none()&&self.historical_replay.is_null()&&self.sources.iter().all(|source|
            self.receipts.iter().any(|r|r["sourceRoot"]==source.source_root&&r["sourceRevision"]==source.source_revision&&r["sourceSha256"]==source.source_sha256))
    }
    pub(super) fn reset(&mut self){self.cursor=0;self.pending=None;self.receipts.clear();self.link_cursor=0;self.cross_candidates=0;self.visual_cursor=0;self.comparison=None;self.historical_replay=Value::Null;}
}

/// Original reviewed media envelopes are evidence, not semantic world facts.
/// A source may transport its complete multi-megabyte JSON observation as an
/// opaque argument to one host-verified fact. Keep the exact original Fact
/// and source bytes in Evidence for all actual visual/audio proof access,
/// but do not replicate the entire envelope into ReasonState bases/beliefs
/// when no acquired rule actually uses that transport predicate.
fn opaque_media_capsules(source:&Source,required:&BTreeSet<String>)->Result<BTreeSet<String>,String>{
 if !matches!(source.kind.as_str(),"local-image-measurement"|"local-video-measurement"|"local-preview-temporal-measurement"|"local-audio-measurement"|"local-voice-measurement")||!source.text.trim_start().starts_with('{')||!source.facts.iter().any(|f|f.atom.arguments.iter().any(Value::is_object)){return Ok(BTreeSet::new());}
 let body:Value=serde_json::from_str(&source.text).map_err(|e|format!("E_EVIDENCE: exact reviewed media envelope: {e}"))?;if !body["schema"].as_str().is_some_and(|s|s.starts_with("asterion.control.")){return Ok(BTreeSet::new());}
 Ok(source.facts.iter().filter(|f|f.epistemic==Epistemic::Hypothesis&&!f.atom.negative&&f.sources.len()==1&&f.sources[0]==source.source_root&&!required.contains(&f.atom.predicate)&&f.atom.arguments.iter().any(|arg|arg.is_object()&&arg==&body)).map(|f|f.id.clone()).collect())
}
fn media_capsule_predicates_in_native_use(s:&Interaction)->BTreeSet<String>{let mut out=BTreeSet::new();for r in s.knowledge.rules.iter().chain(s.evidence.sources.iter().flat_map(|src|src.rules.iter())){out.insert(r.conclusion.predicate.clone());out.extend(r.premises.iter().map(|a|a.predicate.clone()));}for a in s.meaning["atoms"].as_array().into_iter().flatten(){if let Some(p)=a["predicate"].as_str(){out.insert(p.into());}}out}
/// Migrate only an already retained exact opaque media capsule whose original
/// Fact and payload are presently revalidated in Evidence. Original source
/// roots, every other base proposition, and existing source rules survive.
/// Any previous dependent semantic proofs are recomputed by the existing
/// truth-maintenance revision rather than silently kept as stale facts.
fn migrate_opaque_media(s:&mut Interaction,opaque:&BTreeMap<String,String>)->Result<(),String>{
 if opaque.is_empty(){return Ok(());}let mut roots=BTreeSet::new();for f in &s.knowledge.bases{if let Some(root)=opaque.get(&f.id){if f.sources.len()!=1||f.sources[0]!=*root||!s.evidence.sources.iter().any(|src|src.source_root==*root&&src.facts.iter().any(|original|original==f)){return Err("E_EVIDENCE: retained opaque media fact identity differs from exact original source".into());}roots.insert(root.clone());}}
 if roots.is_empty(){return Ok(());}let facts=s.knowledge.bases.iter().filter(|f|f.sources.iter().any(|r|roots.contains(r))&&!opaque.contains_key(&f.id)).cloned().collect::<Vec<_>>();let rules=s.knowledge.rules.iter().filter(|r|r.sources.iter().any(|r|roots.contains(r))).cloned().collect::<Vec<_>>();s.knowledge.revise(&roots,&BTreeSet::new(),facts,rules)?;Ok(())
}

fn integrate(s:&mut Interaction,facts:Vec<Fact>,rules:Vec<Rule>)->Result<(),String>{
    // Exact repeat observations are not a second corroborating source.
    let mut new_facts=Vec::new();let mut new_rules=Vec::new();
    let existing_facts=s.knowledge.bases.iter().map(|old|(old.id.as_str(),old)).collect::<BTreeMap<_,_>>();
    let existing_rules=s.knowledge.rules.iter().map(|old|(old.id.as_str(),old)).collect::<BTreeMap<_,_>>();
    for f in facts{
        if let Some(old)=existing_facts.get(f.id.as_str()){
            if *old!=&f{return Err("E_EVIDENCE: changed reviewed fact identity".into());}
        }else{new_facts.push(f);}
    }
    for r in rules{
        if let Some(old)=existing_rules.get(r.id.as_str()){
            if *old!=&r{return Err("E_EVIDENCE: changed reviewed rule identity".into());}
        }else{new_rules.push(r);}
    }
    if !new_facts.is_empty()||!new_rules.is_empty(){
        s.knowledge.revise(&BTreeSet::new(),&BTreeSet::new(),new_facts,new_rules)?;
    }
    Ok(())
}
/// Add one host-measured prerequisite under the same exact pre-existing
/// source identity. The caller has already checked the exact regressed
/// native requirement; the observation is not an executable capability.
pub(super) fn append_planning_observation(s:&mut Interaction,value:&Value,required:&Atom)->Result<Value,String>{
    let invalid=||"E_EVIDENCE: reviewed planning observation changed or lacks its original source".to_owned();
    if value.as_object().map_or(0,|v|v.len())!=4||s.evidence.cursor!=s.evidence.sources.len()||s.evidence.pending.is_some(){return Err(invalid());}
    let root=value["sourceRoot"].as_str().ok_or_else(invalid)?;
    let revision=value["sourceRevision"].as_str().ok_or_else(invalid)?;
    let sha=value["sourceSha256"].as_str().ok_or_else(invalid)?;
    let fact:Fact=decode(&value["fact"],"actual specialist planning observation")?;
    if fact.epistemic!=Epistemic::Observed||fact.atom!=*required||fact.sources!=vec![root.to_owned()]||fact.id.is_empty()||
        fact.valid!=Interval::default()||fact.atom.negative||fact.atom.predicate!="local_work_capability_admitted"||
        fact.atom.arguments.len()!=3||!root.starts_with("reviewed-repository:"){return Err(invalid());}
    fact.atom.validate(true)?;
    let index=s.evidence.sources.iter().position(|source|source.source_root==root&&source.source_revision==revision&&
        source.source_sha256==sha&&source.kind=="typed-observation").ok_or_else(invalid)?;
    let source=&s.evidence.sources[index];
    if !source.facts.iter().any(|f|f.epistemic==Epistemic::Observed&&!f.atom.negative&&f.atom.predicate=="reviewed_repository_indexed"&&
        f.atom.arguments==vec![fact.atom.arguments[0].clone()])||
        s.knowledge.bases.iter().any(|f|f.id==fact.id||!f.epistemic.conditional()&&(f.atom==fact.atom||f.atom==fact.atom.opposite())){
        return Err(invalid());
    }
    integrate(s,vec![fact.clone()],vec![])?;
    s.evidence.source_wire_extent.take();s.evidence.ordinary_comparison_cache.take();s.evidence.ordinary_comparison_work_proofs.take();Arc::make_mut(&mut Arc::make_mut(&mut s.evidence.sources)[index]).facts.push(fact.clone());
    let receipt=json!({"sourceRoot":root,"sourceRevision":revision,"sourceSha256":sha,"atom":fact.atom,"factId":fact.id,
        "epistemic":"observed","externalEffectsAuthorized":false,"originalSourcePreserved":true});
    s.evidence.supplemental.push(receipt.clone());
    // After an incremental host observation the original raw reviewedSources
    // payload is intentionally no longer accepted as a replacement.
    s.input_bindings.remove("reviewedSources");
    Ok(receipt)
}
// Join the actual observed syntax facts across reviewed original code
// units. Same-name references remain conditional candidates, not runtime
// dispatch or authority. Each join cursor belongs to the existing objective.
fn link_reviewed_code(s:&mut Interaction,grant:&Value,cancel:&AtomicBool)->Result<bool,String>{
    let roots=s.evidence.sources.iter().filter(|source|source.kind=="code-source").map(|source|source.source_root.as_str()).collect::<BTreeSet<_>>();
    if roots.len()<2{return Ok(true);}
    if cancel.load(Ordering::Acquire){return Err("E_CANCELLED: reviewed source linkage".into());}
    let mut calls=s.knowledge.bases.iter().filter(|f|f.epistemic==Epistemic::Observed&&f.atom.predicate=="contains_call_site"
        &&f.atom.arguments.len()==3&&f.sources.len()==1&&roots.contains(f.sources[0].as_str())).collect::<Vec<_>>();
    calls.sort_by(|a,b|a.id.cmp(&b.id));
    if s.evidence.link_cursor>calls.len(){return Err("E_EVIDENCE: reviewed source linkage cursor".into());}
    let Some(call)=calls.get(s.evidence.link_cursor)else{return Ok(true);};
    let caller=&call.sources[0];let target=&call.atom.arguments[1];let line=&call.atom.arguments[2];
    let mut facts=Vec::new();
    for declaration in &s.knowledge.bases{
        if declaration.epistemic!=Epistemic::Observed||declaration.atom.predicate!="declares"||declaration.sources.len()!=1
            ||!roots.contains(declaration.sources[0].as_str())||&declaration.sources[0]==caller
            ||declaration.atom.arguments.get(1)!=Some(target)||declaration.atom.arguments.get(2)!=Some(&json!("function")){continue;}
        let sources=vec![caller.clone(),declaration.sources[0].clone()];
        let atom=Atom{predicate:"candidate_source_reference".into(),arguments:vec![json!(caller),target.clone(),line.clone(),json!(declaration.sources[0])],negative:false};
        let id=digest("control.reviewed-source-reference",&json!({"atom":atom,"sources":sources}))?;
        facts.push(Fact{id,atom,epistemic:Epistemic::Hypothesis,sources,valid:Interval::default()});
    }
    let count=facts.len();
    let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);
    let parent=crate::cognition::workspace::interaction_admission_extent(s)?.saturating_mul(8);
    let required=parent.saturating_add(crate::cognition::engineering::resident_bytes(&encode(&facts)?)?.saturating_mul(8));
    if required>memory{s.blocker=json!({"kind":"memory","minimumMemoryBytes":required});return Ok(false);}
    integrate(s,facts,vec![])?;s.evidence.link_cursor+=1;s.evidence.cross_candidates=s.evidence.cross_candidates.saturating_add(count as u64);
    s.total_work=s.total_work.saturating_add(1);s.blocker=Value::Null;Ok(false)
}
pub(super) fn prepare_dependency_paths(s:&mut Interaction,grant:&Value,cancel:&AtomicBool)->Result<bool,String>{
    repository_compare::prepare_paths(s,grant,cancel)
}
/// Recognized image text is visual evidence, not an owner utterance.
/// Interpret it using the same native learned language architecture, retain
/// exact source attribution and uncertainty, never execute a visible command.
fn interpret_visual_text(s:&mut Interaction,grant:&Value,cancel:&AtomicBool)->Result<bool,String>{
    let rows=s.evidence.visual_text_rows();
    let Some((root,entity,text))=rows.get(s.evidence.visual_cursor).cloned()else{return Ok(true);};
    if cancel.load(Ordering::Acquire){return Err("E_CANCELLED: visual text context analysis".into());}
    use control_language_structure::{embedded,embedded_semantic,embedded_boundary,discourse,embedded_meaning,meaning};
    let parent=crate::cognition::workspace::interaction_admission_extent(s)?.saturating_mul(8);
    let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);let available=memory.saturating_sub(parent);
    let resident=embedded::RESIDENT_BYTES.saturating_add(embedded_semantic::RESIDENT_BYTES);
    let required=embedded::required_memory().max(embedded::RESIDENT_BYTES.saturating_add(embedded_semantic::required_memory()))
        .max(resident.saturating_add(embedded_boundary::required_memory())).saturating_add((text.len()as u64).saturating_mul(64)).saturating_add(4<<20);
    if available<required{s.blocker=json!({"kind":"memory","minimumMemoryBytes":parent.saturating_add(required)});return Ok(false);}
    let work=available.saturating_sub(resident);
    let parsed=(||->Result<Vec<Fact>,String>{
    let structure=embedded::model(available)?;
    let semantic=embedded_semantic::model(structure,available.saturating_sub(embedded::RESIDENT_BYTES))?;
    let boundary=embedded_boundary::model(available.saturating_sub(resident))?;
    let graph=discourse::analyze_document(structure,boundary,&text,work,cancel)?;
    let interpretation=discourse::annotate_document(semantic,structure,&text,&graph,work,cancel)?;
    let mut facts=vec![];
    let mut add=|predicate:&str,args:Vec<Value>,epistemic:Epistemic|->Result<(),String>{
        let atom=Atom{predicate:predicate.into(),arguments:args,negative:false};
        let id=digest("control.reviewed-image.semantic-hypothesis",&json!({"root":root,"atom":atom,"structure":graph["modelRevision"],"semantic":interpretation["modelRevision"]}))?;
        facts.push(Fact{id,atom,epistemic,sources:vec![root.clone()],valid:Interval::default()});Ok(())
    };
    add("image_text_analysis_revision",vec![json!(entity),graph["modelRevision"].clone(),interpretation["modelRevision"].clone()],Epistemic::Observed)?;
    // Native contextual roles and dependency evidence are scoped to this
    // OCR candidate. Neither the text nor its interpretation is established.
    for node in interpretation["semanticNodes"].as_array().into_iter().flatten(){
        for concept in node["hypotheses"]["lexicalConcept"]["labels"].as_array().into_iter().flatten(){
            add("image_text_concept_hypothesis",vec![json!(entity),node["surface"].clone(),concept.clone()],Epistemic::Hypothesis)?;
        }
    }
    for relation in interpretation["relationalHypotheses"].as_array().into_iter().flatten(){
        add("image_text_relation_hypothesis",vec![json!(entity),json!(serde_json::to_string(relation).map_err(|e|e.to_string())?)],Epistemic::Hypothesis)?;
    }
    if graph["sentenceRoots"].as_array().is_none_or(|rows|rows.len()<=1){
        let bank=embedded_meaning::bank(structure)?;
        let result=meaning::interpret_graph(structure,bank,&s.model,&text,&graph,&interpretation,work,cancel)?;
        let top=result["jointHypotheses"].as_array().into_iter().flatten().filter(|row|row["allRolesBound"]==true)
            .filter_map(|row|row["jointScore"].as_i64()).max();
        if let Some(top)=top{for row in result["jointHypotheses"].as_array().into_iter().flatten().filter(|row|row["allRolesBound"]==true&&row["jointScore"].as_i64()==Some(top)){
            // Quoted JSON keeps any variable- or action-shaped values inert.
            let proof=json!({"meaning":row["meaningHypothesis"],"unrepresentedConstraints":row["unrepresentedConstraints"],"frame":row["frame"],"ownerIntentEstablished":false});
            add("image_text_meaning_hypothesis",vec![json!(entity),json!(serde_json::to_string(&proof).map_err(|e|e.to_string())?)],Epistemic::Hypothesis)?;
        }}
    }
        Ok(facts)
    })();
    let facts=match parsed{
        Ok(facts)=>facts,
        Err(error)if error.starts_with("E_CANCELLED")=>return Err(error),
        Err(error)if error.starts_with("E_RESOURCE")=>{s.blocker=json!({"kind":"memory","minimumMemoryBytes":memory.saturating_mul(2),"detail":error});return Ok(false);}
        Err(error)=>{
            // A fragment or unrecognized language need not suppress exact
            // visual observations or an otherwise answerable owner question.
            let atom=Atom{predicate:"image_text_analysis_unresolved".into(),arguments:vec![json!(entity),json!(error)],negative:false};
            let id=digest("control.reviewed-image.semantic-unresolved",&json!({"root":root,"atom":atom}))?;
            vec![Fact{id,atom,epistemic:Epistemic::Observed,sources:vec![root.clone()],valid:Interval::default()}]
        }
    };
    let needed=crate::cognition::engineering::resident_bytes(&encode(&facts)?)?.saturating_mul(8);
    if needed>work{s.blocker=json!({"kind":"memory","minimumMemoryBytes":parent.saturating_add(resident).saturating_add(needed)});return Ok(false);}
    integrate(s,facts,vec![])?;s.evidence.visual_cursor+=1;s.total_work=s.total_work.saturating_add(1);s.blocker=Value::Null;Ok(false)
}
/// Classify the actual original byte representation before selecting a
/// cognition path. XML declarations and non-rendering leading comments are
/// ignored for recognition only: the exact admitted original is retained.
/// A visual source must not be interpreted as ordinary sentence prose.
fn is_vector_document(text:&str)->bool{
 let mut rest=text.trim_start_matches('\u{feff}').trim_start();for _ in 0..8{if let Some(t)=rest.strip_prefix("<?xml"){let Some((_,tail))=t.split_once("?>")else{return false;};rest=tail.trim_start();continue;}if let Some(t)=rest.strip_prefix("<!--"){let Some((_,tail))=t.split_once("-->")else{return false;};rest=tail.trim_start();continue;}if let Some(t)=rest.strip_prefix("<!DOCTYPE"){let Some((_,tail))=t.split_once('>')else{return false;};rest=tail.trim_start();continue;}break;}
 let Some(t)=rest.strip_prefix("<svg")else{return false;};t.chars().next().is_some_and(|c|c.is_ascii_whitespace()||c=='>')&&rest.trim_end().ends_with("</svg>")
}
pub(super) fn advance(s:&mut Interaction,grant:&Value,cancel:&AtomicBool)->Result<(),String>{
    let focus_language=super::source_requested_operation::language_for_structure(s,grant)?;
    // Explicit, strongly source-matched normative/text questions need not
    // acquire an entire original document's language graph before answering.
    // Mixed packets may also contain already qualified conditional claims.
    // Retain every such exact fact/rule via the ordinary integration path;
    // only skip parsing original prose when the current request explicitly
    // scopes its read-only answer to the selected complete documents.
    if s.evidence.cursor==0&&s.evidence.pending.is_none()&&!s.evidence.sources.is_empty(){
        let originals=s.evidence.sources.iter().filter(|v|v.kind=="document").collect::<Vec<_>>();
        let bounded=!originals.is_empty()&&originals.len()<=4&&originals.iter().map(|v|v.text.len()).sum::<usize>()<=1024*1024;
        let only_documents=originals.len()==s.evidence.sources.len();
        let contains_vectors=originals.iter().any(|v|is_vector_document(&v.text));
        let only_vectors=only_documents&&bounded&&originals.iter().all(|v|is_vector_document(&v.text)&&v.facts.is_empty()&&v.rules.is_empty()&&v.source_sha256==asterion_store::persistence::hash(v.text.as_bytes()));

        let mixed_conditional=!only_documents&&s.evidence.sources.iter().all(|v|matches!(v.kind.as_str(),"document"|"retained-conditional-document"));
        let mut historical=false;for source in &originals{if source.historical_owner_provenance()?.is_some(){historical=true;break;}}
        // Complete current host-selected originals have identical source
        // revision/byte digest. Automatically retrieved partial and historical
        // passages must not be silently omitted from a cross-source question.
        let exact_selected=mixed_conditional&&originals.iter().all(|v|v.source_revision==v.source_sha256&&v.source_root.starts_with("reviewed-project:")&&v.label.as_deref().is_none_or(|x|!x.contains(" | source UTF-16 ["))&&v.facts.is_empty()&&v.rules.is_empty());
        let deferred_eligible=bounded&&!contains_vectors&&!historical&&(only_documents||exact_selected)&&originals.iter().all(|v|v.facts.is_empty()&&v.rules.is_empty());
        let originals_receipts=if deferred_eligible{originals.iter().map(|source|json!({"sourceRoot":source.source_root,"sourceRevision":source.source_revision,"sourceSha256":source.source_sha256,"kind":"document","assertionCount":0,"ruleCount":0,"basis":"exact selected original prose admitted for focused read-only clause analysis","fullOriginalDocumentSemanticsEagerlyAcquired":false,"sourceTruthIndependentlyEstablished":false,"externalEffectsAuthorized":false})).collect::<Vec<_>>()}else{vec![]};
        // A selected original visual artifact has a different evidentiary
        // representation than prose. Run its read-only interpretation before
        // source-clause acquisition; no markup quoting as visual meaning.
        if only_vectors&&!historical{
            let receipts=originals.iter().map(|source|json!({"sourceRoot":source.source_root,"sourceRevision":source.source_revision,"sourceSha256":source.source_sha256,"kind":"document","sourceMediaForm":"original-vector-geometry","assertionCount":0,"ruleCount":0,"basis":"exact original visual representation admitted before textual discourse","sourceTruthIndependentlyEstablished":false,"externalEffectsAuthorized":false})).collect::<Vec<_>>();
            if super::visual_render_review::answer_selected_vector(s,grant,cancel)?{s.evidence.receipts.extend(receipts);s.evidence.cursor=s.evidence.sources.len();s.total_work=s.total_work.saturating_add(1);return Ok(());}
        }
        let fast=if bounded&&!contains_vectors&&!historical&&only_documents{super::document_question_dialogue::fast_answer(s,grant,cancel)?}else if bounded&&!contains_vectors&&!historical&&exact_selected{super::document_question_dialogue::mixed_source_fast_answer(s,grant,cancel)?}else{false};
        if !fast&&deferred_eligible&&!s.document_preliminary_scope_attempted{
            if super::document_question_dialogue::deferred_source_scope(s,grant,cancel,only_documents)?{
                if mixed_conditional{
                    let typed=s.evidence.sources.iter().filter(|v|v.kind=="retained-conditional-document").map(|v|(v.source_root.clone(),v.facts.clone(),v.rules.clone())).collect::<Vec<_>>();
                    for (root,facts,rules) in typed{let(nf,nr)=(facts.len(),rules.len());integrate(s,facts,rules)?;s.evidence.receipts.push(json!({"sourceRoot":root,"actualConditionalFactCount":nf,"actualConditionalRuleCount":nr,"ordinaryNativeIntegrationUsed":true,"conditionalClaimsPromotedToObservedTruth":false}));}
                }
                s.evidence.receipts.extend(originals_receipts);s.evidence.cursor=s.evidence.sources.len();
                s.total_work=s.total_work.saturating_add(1);return Ok(());
            }
        }
        if fast{
            let mut retained_receipts=vec![];
            if mixed_conditional{
                // Original scope is exact and already validated by open;
                // preserve conditional project claims separately from the
                // excerpt answer, without promoting them to observed truth.
                let typed=s.evidence.sources.iter().filter(|v|v.kind=="retained-conditional-document").map(|v|(v.source_root.clone(),v.facts.clone(),v.rules.clone())).collect::<Vec<_>>();
                for (root,facts,rules) in typed{let(nf,nr)=(facts.len(),rules.len());integrate(s,facts,rules)?;retained_receipts.push(json!({"sourceRoot":root,"actualConditionalFactCount":nf,"actualConditionalRuleCount":nr,"ordinaryNativeIntegrationUsed":true,"conditionalClaimsNotPromoted":true,"usedToEstablishOriginalDocumentStatement":false}));}
            }
            for source in s.evidence.sources.iter(){let typed=source.kind=="retained-conditional-document";s.evidence.receipts.push(json!({"sourceRoot":source.source_root,"sourceRevision":source.source_revision,"sourceSha256":source.source_sha256,"kind":source.kind,"assertionCount":if typed{source.facts.len()}else{0},"ruleCount":if typed{source.rules.len()}else{0},"unresolvedSpans":source.unresolved_spans,"basis":if typed{"exact retained conditional document claims, admitted without original-prose reparse"}else{"bounded exact source role reading; no conditional facts inferred from original prose"},"sourceCoverageComplete":false,"actualBoundedExactSourceFastPathUsed":true,"sourceTruthIndependentlyEstablished":false}));}
            s.answers["actualMixedSourceFastPath"]=json!({"used":mixed_conditional,"originalDocumentReadOnlyScope":true,"exactRetainedConditionalRecordsIntegrated":retained_receipts,"currentConditionalProofClosureComplete":s.knowledge.complete(),"crossSourceEntailmentNotEstablishedByExcerpt":true,"sourceAccessOrExecutionAuthorityExpanded":false});
            s.evidence.cursor=s.evidence.sources.len();let scanned=s.answers["crossFormatOriginalDocumentRoleReading"]["actualExaminedOriginalCandidateCount"].as_u64().unwrap_or(1);s.total_work=s.total_work.saturating_add(1+scanned/64);return Ok(());
        }
    }
    if s.evidence.cursor>=s.evidence.sources.len(){
        if s.evidence.historical_replay.is_null(){
            if !(link_reviewed_code(s,grant,cancel)?&&repository_compare::advance(s,grant,cancel)?&&interpret_visual_text(s,grant,cancel)?){return Ok(());}
            let _=goal_learning_profile::ingest_reviewed_principle_attachments(s,cancel)?;super::continual_memory::retain_selected_work(s,cancel)?;
        }
        let corrections=dialogue::replay_reviewed_historical_corrections(s,grant,cancel)?;s.evidence.supplemental.extend(corrections);
        if s.evidence.historical_replay.is_null(){s.phase="parse-native".into();s.blocker=Value::Null;}
        return Ok(());
    }
    if cancel.load(Ordering::Acquire){return Err("E_CANCELLED: reviewed source integration".into());}
    let source=&s.evidence.sources[s.evidence.cursor];
    let (root,revision,sha,kind)=(source.source_root.clone(),source.source_revision.clone(),source.source_sha256.clone(),source.kind.clone());
    if kind=="reviewed-static-artifact"{
        s.evidence.receipts.push(json!({"sourceRoot":root,"sourceRevision":revision,"sourceSha256":sha,"kind":kind,"assertionCount":0,"ruleCount":0,"basis":"authenticated exact selected original artifact static report, source-meaning projection only","sourceTruthIndependentlyEstablished":false,"actualArtifactExecutionEstablished":false,"externalEffectsAuthorized":false}));s.evidence.cursor+=1;s.total_work=s.total_work.saturating_add(1);return Ok(());
    }
    // Never run sentence-prose acquisition on the metadata wrapper of
    // an exact typed record. The original source SHA remains that of the
    // full reviewed envelope; structured source consumers receive only its
    // selected original-record pointer. Legacy textual projections retain
    // their previous behavior, without attaining structured authority.
    if root.starts_with("reviewed-nexus-record:")&&nexus_record::validate(&root,&revision,&sha,&kind,&source.text,!source.facts.is_empty()||!source.rules.is_empty()||!source.grammar_sources.is_empty())?{
        s.evidence.receipts.push(json!({"sourceRoot":root,"sourceRevision":revision,"sourceSha256":sha,"kind":kind,
            "sourceMediaForm":"exact-typed-native-record","selectedPointers":["/actualOriginalNativeRecord"],"assertionCount":0,"ruleCount":0,
            "basis":"exact immutable selected original native record, available for structured reasoning only; wrapper metadata is not authored record prose",
            "sourceTruthIndependentlyEstablished":false,"wholePackageUnderstood":false,"separateRetentionAuthorized":false,"externalEffectsAuthorized":false}));
        s.evidence.pending=None;s.evidence.cursor+=1;s.total_work=s.total_work.saturating_add(1);s.blocker=Value::Null;return Ok(());
    }
    if kind=="document"&&is_vector_document(&source.text)&&source.facts.is_empty()&&source.rules.is_empty(){
        if sha!=asterion_store::persistence::hash(source.text.as_bytes()){return Err("E_EVIDENCE: original vector source changed".into());}
        s.evidence.receipts.push(json!({"sourceRoot":root,"sourceRevision":revision,"sourceSha256":sha,"kind":kind,"sourceMediaForm":"original-vector-geometry","assertionCount":0,"ruleCount":0,"basis":"exact original visual artifact, pending native perceptual interpretation; not sentence prose","sourceTruthIndependentlyEstablished":false,"externalEffectsAuthorized":false}));s.evidence.cursor+=1;s.total_work=s.total_work.saturating_add(1);s.blocker=Value::Null;return Ok(());
    }

    if kind=="typed-observation"&&(root.starts_with("ordinary-native-comparison:")||root.starts_with("native-context-representation-archive:")){
        if !source.facts.is_empty()||!source.rules.is_empty(){return Err("E_EVIDENCE: ordinary comparison cannot contribute world claims".into());}
        s.evidence.receipts.push(json!({"sourceRoot":root,"sourceRevision":source.source_revision,"sourceSha256":source.source_sha256,"kind":kind,"assertionCount":0,"ruleCount":0,"basis":"exact host-revalidated historical native source competence; no original invocation values or world observations admitted","sourceTruthIndependentlyEstablished":false}));
        s.evidence.cursor+=1;s.total_work=s.total_work.saturating_add(1);return Ok(());
    }
    if kind=="typed-observation"&&root.starts_with("reviewed-work:")&&source.text.starts_with('{')&&serde_json::from_str::<Value>(&source.text).is_ok_and(|v|matches!(v["schema"].as_str(),Some("asterion.control.reviewed-work-principle-attachment/1"|"asterion.control.reviewed-work-continual-experience-attachment/1"|"asterion.control.reviewed-work-public-research-attachment/1"))){
        // This is a bounded selected source study. It is not natural-language
        // text for adaptation or a direct world assertion. Preserve only
        // existing Work-status observations and replay study evidence separately.
        let facts=source.facts.clone();let count=facts.len();if count>0{integrate(s,facts,vec![])?;}
        s.evidence.receipts.push(json!({"sourceRoot":root,"sourceRevision":revision,"sourceSha256":sha,"kind":kind,"assertionCount":count,"basis":"exact selected original study and native experience; pending local evidence retention","sourceTruthIndependentlyEstablished":false}));
        s.evidence.cursor+=1;s.total_work=s.total_work.saturating_add(1);return Ok(());
    }
    if kind==screen_scene::KIND || kind=="retained-conditional-document"||kind=="reviewed-transition-work"||!source.facts.is_empty()||!source.rules.is_empty(){
        // Contiguous exact typed observations enter one native revision,
        // rather than repeatedly rebuilding the same knowledge indices and
        // serializing every large visual projection again for each source.
        // Eligibility and per-source scope are unchanged; document, code,
        // Work attachment, and source-specific branches still run separately.
        let mut batch_facts=Vec::new();let mut batch_rules=Vec::new();let mut receipts=Vec::new();let mut opaque=BTreeMap::<String,String>::new();let required=media_capsule_predicates_in_native_use(s);
        let allowance=grant["work"].as_u64().unwrap_or(4096).max(1);let allocation=grant["memoryBytes"].as_u64().unwrap_or(64<<20)/4;let mut extent=0u64;let mut consumed=0u64;
        for next in s.evidence.sources.iter().skip(s.evidence.cursor){
            if cancel.load(Ordering::Acquire){return Err("E_CANCELLED: exact typed source batch".into());}
            let k=next.kind.as_str();
            let special=(k=="reviewed-static-artifact")||(k=="document"&&is_vector_document(&next.text)&&next.facts.is_empty()&&next.rules.is_empty())||
                (k=="typed-observation"&&next.source_root.starts_with("reviewed-work:")&&next.text.starts_with('{')&&serde_json::from_str::<Value>(&next.text).is_ok_and(|v|matches!(v["schema"].as_str(),Some("asterion.control.reviewed-work-principle-attachment/1"|"asterion.control.reviewed-work-continual-experience-attachment/1"|"asterion.control.reviewed-work-public-research-attachment/1"))));
            if special||!(k==screen_scene::KIND||k=="retained-conditional-document"||k=="reviewed-transition-work"||!next.facts.is_empty()||!next.rules.is_empty()){break;}
            let media=opaque_media_capsules(next,&required)?;let native_facts=next.facts.iter().filter(|f|!media.contains(&f.id)).collect::<Vec<_>>();let n=crate::cognition::workspace::serialized_extent(&native_facts)?.saturating_add(crate::cognition::workspace::serialized_extent(&next.rules)?);
            let cost=1u64.saturating_add(next.facts.len()as u64).saturating_add(next.rules.len()as u64);
            if !receipts.is_empty()&&(extent.saturating_add(n)>allocation||consumed.saturating_add(cost)>allowance){break;}
            consumed=consumed.saturating_add(cost);extent=extent.saturating_add(n);
            batch_facts.extend(native_facts.iter().map(|f|(**f).clone()));for id in &media{if opaque.insert(id.clone(),next.source_root.clone()).is_some(){return Err("E_EVIDENCE: duplicate opaque original media fact identity".into());}}batch_rules.extend(next.rules.iter().cloned());
            receipts.push(json!({"sourceRoot":next.source_root,"sourceRevision":next.source_revision,"sourceSha256":next.source_sha256,"kind":next.kind,
                "assertionCount":native_facts.len(),"actualOpaqueMediaCapsulesRetainedInOriginalEvidenceOnly":media.len(),"actualExactOpaqueMediaFactIdentities":media,"ruleCount":next.rules.len(),"unresolvedSpans":next.unresolved_spans,
                "basis":if k=="retained-conditional-document"{"exact retained conditional document claims"}else if k=="reviewed-transition-work"{"exact reviewed Work transition hypothesis; conditional only"}else if k=="reviewed-local-work-result"{"exact local engineering Work result; no source publication"}else{"host-reviewed typed observation"},
                "transitionHypothesisAdmitted":k=="reviewed-transition-work","sourceTruthIndependentlyEstablished":false}));
        }
        if receipts.is_empty(){return Err("E_INTEGRITY: eligible typed source batch empty".into());}
        // Record each source separately, including exact source identity and
        // consumed work, but admit the knowledge delta atomically.
        let count=receipts.len();migrate_opaque_media(s,&opaque)?;integrate(s,batch_facts,batch_rules)?;
        s.evidence.receipts.extend(receipts);s.evidence.cursor+=count;s.total_work=s.total_work.saturating_add(consumed);s.blocker=Value::Null;return Ok(());
    }
    let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);
    let parent=crate::cognition::workspace::interaction_admission_extent(s)?.saturating_mul(8);
    let available=memory.saturating_sub(parent);
    if available==0{s.blocker=json!({"kind":"memory","minimumMemoryBytes":parent.saturating_add(1)});return Ok(());}
    if kind=="code-source"{
        // Syntactic observations belong to the same truth-maintenance context
        // as documents, images and prior dialogue. They are never authority to
        // execute code or assertions about dynamic runtime behavior.
        let language=source.language.as_deref().ok_or("E_EVIDENCE: reviewed code language missing")?;
        let analysis=crate::reasoning::execute_cancelable(&json!({"operation":"reasoning.analyze_source",
            "files":[{"path":root,"language":language,"source":source.text,"revision":revision}],
            "memory_bytes":available}),cancel);
        let result=match analysis {
            Ok(result)=>result,
            Err(error) if error.starts_with("E_RESOURCE")=>{
                s.blocker=json!({"kind":"memory","detail":error,"minimumMemoryBytes":memory.saturating_mul(2)});
                return Ok(());
            },
            Err(error) if error.starts_with("E_CANCELLED")=>return Err(error),
            Err(error)=>{
                s.evidence.receipts.push(json!({"sourceRoot":root,"sourceRevision":revision,"sourceSha256":sha,"kind":kind,
                    "assertionCount":0,"ruleCount":0,"unresolvedSpans":1,"basis":"native source analysis unresolved",
                    "detail":error,"sourceTruthIndependentlyEstablished":false}));
                s.evidence.cursor+=1;s.total_work=s.total_work.saturating_add(1);s.blocker=Value::Null;return Ok(());
            }
        };
        let file=result["files"].as_array().and_then(|v|v.first()).ok_or("E_EVIDENCE: source structure identity")?;
        if file["source_sha256"]!=sha||file["path"]!=root||result["external_intelligence_used"]!=false{
            return Err("E_EVIDENCE: source analysis identity mismatch".into());
        }
        let mut facts=Vec::new();
        let mut add=|predicate:&str,arguments:Vec<Value>|->Result<(),String>{
            let atom=Atom{predicate:predicate.into(),arguments,negative:false};
            let id=digest("control.reviewed-source-observation",&json!({"root":root,"atom":atom}))?;
            if !facts.iter().any(|f:&Fact|f.id==id){
                facts.push(Fact{id,atom,epistemic:Epistemic::Observed,sources:vec![root.clone()],valid:Interval::default()});
            }
            Ok(())
        };
        if let Some(label)=&source.label{add("reviewed_source_label",vec![json!(root),json!(label)])?;}
        for symbol in file["symbols"].as_array().into_iter().flatten(){
            add("declares",vec![json!(root),symbol["name"].clone(),symbol["kind"].clone()])?;
            add("declaration_line",vec![symbol["name"].clone(),symbol["line"].clone(),json!(root)])?;
        }
        for dependency in result["dependencies"].as_array().into_iter().flatten(){
            add("imports",vec![json!(root),dependency["target"].clone()])?;
        }
        for call in result["calls"].as_array().into_iter().flatten(){
            // The context can reason about written call sites, even when
            // dynamic dispatch and actual reachability remain unknown.
            add("contains_call_site",vec![json!(root),call["target"].clone(),call["line"].clone()])?;
        }
        let count=facts.len();
        if crate::cognition::engineering::resident_bytes(&encode(&facts)?)?.saturating_mul(8)>available{
            s.blocker=json!({"kind":"memory","minimumMemoryBytes":memory.saturating_mul(2)});return Ok(());
        }
        integrate(s,facts,vec![])?;
        s.evidence.receipts.push(json!({"sourceRoot":root,"sourceRevision":revision,"sourceSha256":sha,"kind":kind,
            "assertionCount":count,"ruleCount":0,"unresolvedSpans":0,"basis":"native exact source structure; unresolved runtime semantics",
            "sourceTruthIndependentlyEstablished":false}));
        s.evidence.cursor+=1;s.total_work=s.total_work.saturating_add(1);s.blocker=Value::Null;return Ok(());
    }
    let mut q=json!({"operation":"cognition.language.document.acquire","grant":{"work":grant["work"],"memoryBytes":available}});
    if let Some(pending)=&s.evidence.pending{q["checkpoint"]=pending.clone();}
    else{
        q["sourceRoot"]=json!(root);q["sourceRevision"]=json!(revision);q["sourceSha256"]=json!(sha);
        q["sourceText"]=json!(source.text);q["model"]=s.model.clone();
        // A specific ordinary document question need not parse every
        // unrelated paragraph before answering. Historical correction
        // sources and broad original objectives remain exhaustive.
        if kind=="document"&&source.historical_owner_provenance()?.is_none(){q["focusQuestion"]=json!(s.text);q["focusQuestionLanguage"]=json!(focus_language);let pin=asterion_store::persistence::hash(s.text.as_bytes());if let Some(plan)=s.evidence.receipts.iter().filter_map(|r|r["focusedOriginalDocumentScope"].get("focusRequestPlan")).find(|p|p["originalQuestionSha256"]==pin){q["focusRequestPlan"]=plan.clone();}}
        if let Some(language)=&source.language{q["language"]=json!(language);}
    }
    let retained=if kind=="document"&&source.historical_owner_provenance()?.is_none(){document_span_cache::current(s,source,available)?}else{vec![]};
    let result=language::acquire_reviewed_document(&q,&retained,cancel)?;
    if result["sourceRoot"]!=root||result["sourceRevision"]!=revision||result["sourceSha256"]!=sha||
        result["sourceTruthIndependentlyEstablished"]!=false||result["externalEffectsAuthorized"]!=false{
        return Err("E_EVIDENCE: document receipt did not bind reviewed source".into());
    }
    let used=result["progress"]["workThisGrant"].as_u64().ok_or("E_EVIDENCE: document work receipt")?;
    s.total_work=s.total_work.saturating_add(used);
    if result["complete"]!=true{
        s.evidence.pending=Some(result["checkpoint"].clone());
        s.blocker=result["blocker"].clone();
        crate::cognition::engineering::include_parent_memory(&mut s.blocker,parent);
        if !result["policyBoundary"].is_null(){s.blocker["policyBoundary"]=result["policyBoundary"].clone();}
        return Ok(());
    }
    let facts:Vec<Fact>=decode(&result["facts"],"source-attributed facts")?;
    let rules:Vec<Rule>=decode(&result["rules"],"source-attributed rules")?;
    if facts.iter().any(|f|f.epistemic!=Epistemic::Hypothesis||!f.sources.contains(&root))
        ||rules.iter().any(|r|r.epistemic!=Epistemic::Hypothesis||!r.sources.contains(&root)){
        return Err("E_EVIDENCE: document claims exceeded conditional authority".into());
    }
    let provenance=source.browser_provenance()?;let historical=source.historical_owner_provenance()?;
    let partial=facts.iter().filter(|f|f.atom.predicate=="source_attributed_scoped_clause").count();let (nf,nr)=(facts.len(),rules.len());integrate(s,facts,rules)?;
    let cache_source_index=s.evidence.cursor;document_span_cache::retain(s,cache_source_index,&result,memory)?;super::source_requested_operation::retain_document_request_contract(s,&result["focusedOriginalDocumentScope"]["focusRequestPlan"]);
    let mut receipt=json!({"sourceRoot":root,"sourceRevision":revision,"sourceSha256":sha,"kind":kind,
        "assertionCount":nf.saturating_sub(partial),"actualAttributedPartialSourceClauseEvidenceCount":partial,"actualSourceAttributedClausesNotCompleteInterpretations":true,"ruleCount":nr,"unresolvedSpans":result["progress"]["unresolvedSegments"],
        "segmentsTotal":result["progress"]["segmentsTotal"],"actualExactRetainedDocumentSpanReuseCount":result["records"].as_array().into_iter().flatten().filter(|r|r["actualExactRetainedSemanticReadingReused"]==true).count(),"basis":"native conditional document interpretation","originalDocumentCoverageComplete":result["originalDocumentCoverageComplete"],"focusedOriginalDocumentScope":result["focusedOriginalDocumentScope"],"unreadSegmentsNotEvidenceOfAbsence":result["unreadSegmentsNotEvidenceOfAbsence"],
        "sourceTruthIndependentlyEstablished":false});
    if let Some(provenance)=provenance{receipt["browserProvenance"]=provenance;}
    if let Some(historical)=historical{receipt["historicalOwnerPublicationBoundary"]=json!({"sourceRoot":historical["sourceRoot"],"sourceRevision":historical["sourceRevision"],"sourceSha256":historical["sourceSha256"],"originalReviewedSourceLabel":historical["originalReviewedSourceLabel"],"historicalSourceNotCurrentActionAuthority":true,"sourceTruthIndependentlyEstablished":false});}
    s.evidence.receipts.push(receipt);
    s.evidence.pending=None;s.evidence.cursor+=1;s.blocker=Value::Null;
    if used==0{s.total_work=s.total_work.saturating_add(1);}
    Ok(())
}

/// Demand-driven projection of the exact measured visual relation graph.
/// Vertices retain original frame-local identities and every measured edge;
/// no inferred object labels, absence-as-false or action authority.
pub(super) fn project_image_relations(s:&mut Interaction,queries:&[Atom],grant:&Value,cancel:&AtomicBool)->Result<bool,String>{
    let relation_kind=|predicate:&str|match predicate{
        "left_of"|"sample_region_strictly_left_of"=>Some("sample_region_strictly_left_of"),
        "above"|"sample_region_strictly_above"=>Some("sample_region_strictly_above"),
        "bounds_enclose"|"sample_region_bounds_enclose"=>Some("sample_region_bounds_enclose"),
        "adjacent_to"|"sample_region_boundary_adjacency"=>Some("sample_region_boundary_adjacency"),_=>None,
    };
    let requested=queries.iter().filter(|atom|relation_kind(&atom.predicate).is_some()).cloned().collect::<Vec<_>>();
    if requested.is_empty(){return Ok(true);}
    let graph_ids=s.knowledge.bases.iter().filter(|row|row.atom.predicate=="image_region_relation_graph"&&row.epistemic==Epistemic::Observed&&!row.atom.negative).map(|row|row.id.clone()).collect::<Vec<_>>();
    if graph_ids.is_empty(){return Ok(true);}
    let focus=|revision:&str|digest("control.image-projection-focus",&json!({"queries":requested,"graphs":graph_ids,"knowledgeRevision":revision}));
    let pin=focus(&s.knowledge.revision)?;
    if s.image_projection.as_deref()==Some(pin.as_str()){return Ok(true);}
    let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);
    let mut required=crate::cognition::workspace::interaction_admission_extent(s)?.saturating_mul(8);
    let mut projected=vec![];let mut ids=BTreeSet::new();
    let existing=s.knowledge.bases.iter().map(|row|row.id.as_str()).collect::<BTreeSet<_>>();
    let existing_edges=s.knowledge.bases.iter().filter(|row|row.epistemic==Epistemic::Observed&&!row.atom.negative&&relation_kind(&row.atom.predicate).is_some()&&row.sources.len()==1)
        .map(|row|(row.sources[0].as_str(),row.atom.key())).collect::<BTreeSet<_>>();
    for graph in &s.knowledge.bases{
        if graph.atom.predicate!="image_region_relation_graph"||graph.atom.negative||graph.epistemic!=Epistemic::Observed{continue;}
        let Some(root)=graph.atom.arguments.first().and_then(Value::as_str)else{continue;};
        if !root.starts_with("reviewed-image:")||root.len()!=79||!root[15..].bytes().all(|b|b.is_ascii_hexdigit())||graph.sources.as_slice()!=[root]||!graph.id.starts_with(root){continue;}
        let data=graph.atom.arguments.get(1).and_then(Value::as_object).ok_or("E_EVIDENCE: compact image graph shape")?;
        for query in &requested{
            let kind=relation_kind(&query.predicate).unwrap();
            let Some(rows)=data.get(kind).and_then(Value::as_array)else{continue;};
            for row in rows{
                if cancel.load(Ordering::Acquire){return Err("E_CANCELLED: image relation projection".into());}
                let edges=row.as_array().ok_or("E_EVIDENCE: compact image edge")?;
                let expected=if kind=="sample_region_boundary_adjacency"{3}else{2};
                if edges.len()!=expected||edges.iter().any(|v|v.as_u64().is_none())||edges[0]==edges[1]{return Err("E_EVIDENCE: compact image edge identity".into());}
                let one=format!("{root}:region:{}",edges[0]);let two=format!("{root}:region:{}",edges[1]);
                let candidates=if query.predicate==kind{let mut args=vec![json!(root)];args.extend(edges.iter().cloned());vec![args]}
                    else if query.predicate=="adjacent_to"{vec![vec![json!(one),json!(two)],vec![json!(two),json!(one)]]}
                    else{vec![vec![json!(one),json!(two)]]};
                for arguments in candidates{
                    let atom=Atom{predicate:query.predicate.clone(),arguments,negative:false};
                    let mut pattern=query.clone();pattern.negative=false;
                    if !semantic::unify_atom(&pattern,&atom,&mut Bindings::new())?{continue;}
                    let id=digest("control.exact-image-relation", &json!({"graph":graph.id,"atom":atom}))?;
                    if existing.contains(id.as_str())||existing_edges.contains(&(root,atom.key()))||!ids.insert(id.clone()){continue;}
                    let fact=Fact{id,atom,epistemic:Epistemic::Observed,sources:vec![root.into()],valid:graph.valid.clone()};
                    required=required.saturating_add(crate::cognition::engineering::resident_bytes(&encode(&fact)?)?.saturating_mul(8));
                    if required>memory{s.blocker=json!({"kind":"memory","minimumMemoryBytes":required});return Ok(false);}
                    projected.push(fact);
                }
            }
        }
    }
    integrate(s,projected,vec![])?;s.image_projection=Some(focus(&s.knowledge.revision)?);Ok(true)
}
#[cfg(test)]
mod image_projection_tests{
    use super::*;
    #[test]
    fn exact_compact_image_relations_reopen_only_requested_edges(){
        let cancel=AtomicBool::new(false);let root=format!("reviewed-image:{}","a".repeat(64));
        let one=format!("{root}:region:1");let two=format!("{root}:region:2");let three=format!("{root}:region:3");
        let text="actual typed raster relation fixture";
        let graph=json!({"id":format!("{root}:graph"),"atom":{"predicate":"image_region_relation_graph","arguments":[root,{"sample_region_strictly_left_of":[[1,2],[1,3],[2,3]],"sample_region_boundary_adjacency":[[1,2,4]]}],"negative":false},"epistemic":"observed","sources":[root]});
        let model=crate::dispatch(json!({"operation":"cognition.language.bootstrap"})).unwrap()["model"].clone();
        let request=json!({"model":model,"text":"fixture","sourceId":"owner/query","language":"en","reviewedSources":[{"sourceRoot":root,"sourceRevision":"exact","sourceSha256":asterion_store::persistence::hash(text.as_bytes()),"kind":"local-image-measurement","text":text,"facts":[graph]}]});
        let mut s=super::super::open(&request,&cancel).unwrap();
        let grant=json!({"memoryBytes":256<<20});advance(&mut s,&grant,&cancel).unwrap();
        let graph_only=s.knowledge.clone();
        let query=Atom{predicate:"left_of".into(),arguments:vec![json!(one),json!(two)],negative:false};
        assert!(project_image_relations(&mut s,&[query.clone()],&grant,&cancel).unwrap());
        assert_eq!(s.knowledge.bases.iter().filter(|row|row.atom.predicate=="left_of").count(),1);
        assert!(s.knowledge.bases.iter().any(|row|row.atom==query&&row.sources==vec![root.clone()]&&row.epistemic==Epistemic::Observed));
        let original=s.knowledge.bases.len();assert!(project_image_relations(&mut s,&[query.clone()],&grant,&cancel).unwrap());assert_eq!(s.knowledge.bases.len(),original);
        s.knowledge=graph_only;assert!(project_image_relations(&mut s,&[query],&grant,&cancel).unwrap());assert_eq!(s.knowledge.bases.len(),original);
        let broader=Atom{predicate:"left_of".into(),arguments:vec![json!(one),json!({"var":"target"})],negative:false};
        assert!(project_image_relations(&mut s,&[broader],&grant,&cancel).unwrap());
        assert_eq!(s.knowledge.bases.iter().filter(|row|row.atom.predicate=="left_of").count(),2);
        let absent=Atom{predicate:"adjacent_to".into(),arguments:vec![json!(two),json!(three)],negative:false};
        assert!(project_image_relations(&mut s,&[absent],&grant,&cancel).unwrap());
        assert!(!s.knowledge.bases.iter().any(|row|row.atom.predicate=="adjacent_to"));
    }
}
