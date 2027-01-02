//! Typed, fail-closed admission and recognition leases for temporal /2.
//! Trust roots, evaluation policy, clock high-water and microphone authority
//! belong to the trusted host, NEVER to voice requests or model metadata.
//! This module does not install a default trust root or enable existing JNI.
//! Signatures use the existing Asterion canonical JSON and Ed25519 trust primitives.
use super::{input::{InputConfig,PcmStream},scorer,temporal::{self,Model,Stream},temporal_artifact,source_profile::{self,Profile,Bridge,Clock}};
use ed25519_dalek::{Signature,VerifyingKey};
use serde::{Deserialize,Serialize};
use serde_json::{json,Value};
use sha2::{Digest,Sha256};
use std::{collections::{BTreeMap,BTreeSet},sync::{Arc,Mutex,OnceLock,atomic::{AtomicBool,Ordering}},time::{SystemTime,UNIX_EPOCH}};

pub const ACCEPTANCE:&str="asterion.control.speech.acceptance/1";
pub const REVOCATIONS:&str="asterion.control.speech.revocations/1";
pub const AUDIO_PROFILE:&str=source_profile::ORIGINAL_ID;
const MAX_RECORD:usize=64*1024;
const MAX_REVOCATIONS:usize=4096;
const MAX_INSTALLED:usize=16;
fn hash(s:&str)->bool{s.len()==64&&s.bytes().all(|b|b.is_ascii_digit()||(b'a'..=b'f').contains(&b))}
fn digest<T:Serialize>(v:&T)->Result<String,String>{
    Ok(scorer::sha256(&serde_json::to_vec(v).map_err(|e|e.to_string())?))
}
fn message<T:Serialize>(domain:&str,v:&T)->Result<Vec<u8>,String>{
    let value=serde_json::to_value(v).map_err(|e|e.to_string())?;
    let canonical=asterion_store::canonical(&value).map_err(|e|e.to_string())?;
    let mut m=domain.as_bytes().to_vec();m.push(0);m.extend_from_slice(canonical.as_bytes());
    if m.len()>MAX_RECORD{return Err("E_ACCEPTANCE_LIMIT: signed record too large".into());}Ok(m)
}
fn verify<T:Serialize>(key:&VerifyingKey,domain:&str,v:&T,signature:&[u8;64])->Result<(),String>{
    key.verify_strict(&message(domain,v)?,&Signature::from_bytes(signature))
        .map_err(|_|"E_ACCEPTANCE_SIGNATURE: unauthorized or altered record".into())
}
fn now()->Result<u64,String>{SystemTime::now().duration_since(UNIX_EPOCH).map(|d|d.as_secs()).map_err(|_|"E_ACCEPTANCE_CLOCK: invalid host clock".into())}

#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq)]
#[serde(deny_unknown_fields,rename_all="camelCase")]
pub struct Acceptance {
    pub schema:String,pub artifact_sha256:String,pub native_inputs_sha256:String,
    pub temporal_contract_sha256:String,pub spec_sha256:String,pub vocabulary_sha256:String,
    pub evidence_sha256:String,pub evaluation_manifest_sha256:String,pub independent_report_sha256:String,
    pub evaluation_policy_sha256:String,pub language:String,pub audio_profile:String,pub scope:String,
    pub issued_at:u64,pub valid_until:u64,
}
impl Acceptance{
    pub fn identity(&self)->Result<String,String>{Ok(scorer::sha256(&message(ACCEPTANCE,self)?))}
}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq)]
#[serde(deny_unknown_fields,rename_all="camelCase")]
pub struct RevocationSnapshot{
    pub schema:String,pub evaluation_policy_sha256:String,pub sequence:u64,
    pub issued_at:u64,pub valid_until:u64,pub revoked_acceptance_ids:BTreeSet<String>,
}
/// The host must provide these pins independently of downloaded acceptance
/// envelopes. Persist the highest observed snapshot and clock across restarts.
/// No constructor accepts a JSON request or defaults to a development key.
pub struct TrustPolicy{
    evaluator:VerifyingKey,revocation_authority:VerifyingKey,policy_sha256:String,scope:String,
}
impl TrustPolicy{
    pub fn new(evaluator:[u8;32],revocation_authority:[u8;32],policy_sha256:String,scope:String)->Result<Self,String>{
        if !hash(&policy_sha256)||scope.is_empty()||scope.len()>128{return Err("E_ACCEPTANCE_POLICY: independently pinned policy and scope required".into());}
        let evaluator=VerifyingKey::from_bytes(&evaluator).map_err(|_|"E_ACCEPTANCE_KEY: invalid evaluator key")?;
        let revocation_authority=VerifyingKey::from_bytes(&revocation_authority).map_err(|_|"E_ACCEPTANCE_KEY: invalid revocation key")?;
        if evaluator.is_weak()||revocation_authority.is_weak(){return Err("E_ACCEPTANCE_KEY: weak trust key".into());}
        Ok(Self{evaluator,revocation_authority,policy_sha256,scope})
    }
}
// Only the explicitly provisioned package host uses this private ledger.
// Snapshot signatures are replay-verified by Registry::new; clock persistence
// fails closed before a later second can authorize a lease.
const HOST_STATE_SCHEMA:&str="asterion.control.private-voice-registry-state/1";
const HOST_STATE_LIMIT:usize=128*1024;
#[derive(Serialize,Deserialize)]
#[serde(deny_unknown_fields,rename_all="camelCase")]
struct HostState{schema:String,snapshot:RevocationSnapshot,signature_hex:String,clock_high_water:u64}
struct HostLedger{file:std::path::PathBuf,signature:[u8;64]}
fn signature_hex(s:&[u8;64])->String{s.iter().map(|b|format!("{b:02x}")).collect()}
pub fn decode_signature(s:&str)->Result<[u8;64],String>{
    let bytes=s.as_bytes();if bytes.len()!=128||!bytes.iter().all(|b|b.is_ascii_digit()||(b'a'..=b'f').contains(b)){return Err("E_ACCEPTANCE_SIGNATURE: exact lowercase signature required".into());}
    let mut out=[0u8;64];for(i,chunk)in bytes.chunks_exact(2).enumerate(){let digit=|c:u8|if c.is_ascii_digit(){c-b'0'}else{c-b'a'+10};out[i]=(digit(chunk[0])<<4)|digit(chunk[1]);}Ok(out)
}
impl HostLedger{
    fn open(private_dir:&std::path::Path,signature:[u8;64])->Result<(Self,Option<HostState>),String>{
        let dir=private_dir.canonicalize().map_err(|_|"E_ACCEPTANCE_HOST: private state directory unavailable")?;
        if !dir.is_dir(){return Err("E_ACCEPTANCE_HOST: private state directory required".into());}
        let file=dir.join("accepted-native-voice-state.json");
        let prior=match std::fs::symlink_metadata(&file){
            Ok(m)=>{if !m.file_type().is_file(){return Err("E_ACCEPTANCE_HOST: invalid private state file".into());}
                let bytes=temporal_artifact::read_bounded(&file,HOST_STATE_LIMIT)?;
                let saved:HostState=serde_json::from_slice(&bytes).map_err(|_|"E_ACCEPTANCE_HOST: malformed private state")?;
                if saved.schema!=HOST_STATE_SCHEMA||saved.clock_high_water<saved.snapshot.issued_at{return Err("E_ACCEPTANCE_HOST: invalid private state".into());}Some(saved)},
            Err(e) if e.kind()==std::io::ErrorKind::NotFound=>None,
            Err(_)=>return Err("E_ACCEPTANCE_HOST: cannot inspect private state".into()),
        };
        Ok((Self{file,signature},prior))
    }
    fn persist(&self,snapshot:&RevocationSnapshot,signature:&[u8;64],clock:u64)->Result<(),String>{
        use std::io::Write;
        let parent=self.file.parent().ok_or("E_ACCEPTANCE_HOST: private parent unavailable")?;
        let state=HostState{schema:HOST_STATE_SCHEMA.into(),snapshot:snapshot.clone(),signature_hex:signature_hex(signature),clock_high_water:clock};
        let raw=serde_json::to_vec(&state).map_err(|_|"E_ACCEPTANCE_HOST: private state encoding failed")?;
        if raw.len()>HOST_STATE_LIMIT{return Err("E_ACCEPTANCE_HOST: private state exceeds signed snapshot bound".into());}
        let mut pending=tempfile::NamedTempFile::new_in(parent).map_err(|_|"E_ACCEPTANCE_HOST: private state write unavailable")?;
        pending.write_all(&raw).and_then(|_|pending.as_file().sync_all()).map_err(|_|"E_ACCEPTANCE_HOST: private state write failed")?;
        pending.persist(&self.file).map_err(|_|"E_ACCEPTANCE_HOST: atomic private state replacement failed")?;
        std::fs::File::open(parent).and_then(|d|d.sync_all()).map_err(|_|"E_ACCEPTANCE_HOST: private state directory sync failed")?;
        Ok(())
    }
}
struct Installed{record:Acceptance,model:Arc<Model>}
/// Initialized only by the separately authorized host with a verified trust policy.
/// No request, JNI artifact field or settings Boolean can install trust here.
static HOST_REGISTRY:OnceLock<Mutex<Registry>>=OnceLock::new();
pub fn initialize_host_registry(registry:Registry)->Result<(),String>{
    HOST_REGISTRY.set(Mutex::new(registry)).map_err(|_|"E_ACCEPTANCE_HOST: already initialized; use verified registry transitions".into())
}
pub fn with_host_registry<T>(f:impl FnOnce(&mut Registry)->Result<T,String>)->Result<T,String>{
    let mut registry=HOST_REGISTRY.get().ok_or("E_ACCEPTANCE_HOST: independently authorized registry is not installed")?.lock().map_err(|_|"E_ACCEPTANCE_HOST: registry unavailable")?;
    f(&mut registry)
}
pub fn host_registry_initialized()->bool{HOST_REGISTRY.get().is_some()}
pub struct Registry{
    policy:TrustPolicy,snapshot:RevocationSnapshot,installed:BTreeMap<String,Installed>,
    active:Option<String>,selected_by_language:BTreeMap<String,String>,generation:u64,clock_high_water:u64,instance:Arc<()>,ledger:Option<HostLedger>,
}
impl Registry{
    /// persisted_snapshot is the host's independently retained last signed
    /// snapshot, not state read from the candidate artifact. A fresh install
    /// must obtain its initial snapshot through the authorized host.
    pub fn new(policy:TrustPolicy,snapshot:RevocationSnapshot,signature:[u8;64],
        persisted_snapshot:Option<(&RevocationSnapshot,[u8;64])>,persisted_clock:u64)->Result<Self,String>{
        let clock=now()?;
        if clock<persisted_clock{return Err("E_ACCEPTANCE_CLOCK: clock rollback".into());}
        Self::verify_snapshot(&policy,&snapshot,&signature,clock)?;
        if let Some((old,sig))=persisted_snapshot{
            verify(&policy.revocation_authority,REVOCATIONS,old,&sig)?;
            if old.schema!=REVOCATIONS||old.evaluation_policy_sha256!=policy.policy_sha256
                ||snapshot.sequence<old.sequence||snapshot.issued_at<old.issued_at||!old.revoked_acceptance_ids.is_subset(&snapshot.revoked_acceptance_ids)
                ||(snapshot.sequence==old.sequence&&snapshot!=*old){
                return Err("E_ACCEPTANCE_REVOCATION: snapshot rollback or equivocation".into());
            }
        }
        Ok(Self{policy,snapshot,installed:BTreeMap::new(),active:None,selected_by_language:BTreeMap::new(),generation:0,clock_high_water:clock,instance:Arc::new(()),ledger:None})
    }
    /// Separate release/bootstrap host only. The caller supplies the real
    /// trusted policy independently of the signed model package; the native
    /// registry itself re-verifies rollback state and commits it before any
    /// model can be installed or selected. Not a voice request operation.
    pub fn new_persistent(policy:TrustPolicy,snapshot:RevocationSnapshot,signature:[u8;64],private_dir:&std::path::Path)->Result<Self,String>{
        let(ledger,prior)=HostLedger::open(private_dir,signature)?;
        let prior_signature=prior.as_ref().map(|old|decode_signature(&old.signature_hex)).transpose()?;
        let persisted=prior.as_ref().zip(prior_signature).map(|(old,sig)|(&old.snapshot,sig));
        let clock=prior.as_ref().map_or(0,|old|old.clock_high_water);
        let mut registry=Self::new(policy,snapshot,signature,persisted,clock)?;
        // Persist even if later model admission fails: a valid newer signed
        // revocation observation must not be discarded by an unrelated model.
        ledger.persist(&registry.snapshot,&signature,registry.clock_high_water)?;
        registry.ledger=Some(ledger);Ok(registry)
    }
    fn verify_snapshot(p:&TrustPolicy,r:&RevocationSnapshot,sig:&[u8;64],clock:u64)->Result<(),String>{
        if r.schema!=REVOCATIONS||r.evaluation_policy_sha256!=p.policy_sha256||r.sequence==0
            ||r.issued_at>clock||r.valid_until<=clock||r.valid_until<=r.issued_at
            ||r.revoked_acceptance_ids.len()>MAX_REVOCATIONS||r.revoked_acceptance_ids.iter().any(|id|!hash(id)){
            return Err("E_ACCEPTANCE_REVOCATION: invalid or stale signed snapshot".into());
        }
        verify(&p.revocation_authority,REVOCATIONS,r,sig)
    }
    fn clock(&mut self)->Result<u64,String>{
        let clock=now()?;if clock<self.clock_high_water{return Err("E_ACCEPTANCE_CLOCK: clock rollback".into());}
        if clock>self.clock_high_water{if let Some(ledger)=&self.ledger{ledger.persist(&self.snapshot,&ledger.signature,clock)?;}self.clock_high_water=clock;}Ok(clock)
    }
    fn current(&mut self)->Result<u64,String>{
        let clock=self.clock()?;
        if clock>=self.snapshot.valid_until{return Err("E_ACCEPTANCE_REVOCATION: refresh required".into());}Ok(clock)
    }
    fn advance_generation(&mut self)->Result<(),String>{
        self.generation=self.generation.checked_add(1).ok_or("E_ACCEPTANCE_LIMIT: generation exhausted")?;Ok(())
    }
    pub fn update_revocations(&mut self,snapshot:RevocationSnapshot,signature:[u8;64])->Result<(),String>{
        let clock=self.clock()?;Self::verify_snapshot(&self.policy,&snapshot,&signature,clock)?;
        if snapshot.sequence<=self.snapshot.sequence||!self.snapshot.revoked_acceptance_ids.is_subset(&snapshot.revoked_acceptance_ids)
            ||snapshot.issued_at<self.snapshot.issued_at{
            return Err("E_ACCEPTANCE_REVOCATION: nonmonotonic or incomplete snapshot".into());
        }
        let next=self.generation.checked_add(1).ok_or("E_ACCEPTANCE_LIMIT: generation exhausted")?;
        if let Some(ledger)=&mut self.ledger{ledger.persist(&snapshot,&signature,clock)?;ledger.signature=signature;}
        self.generation=next;self.snapshot=snapshot;
        self.installed.retain(|id,_|!self.snapshot.revoked_acceptance_ids.contains(id));
        if self.active.as_ref().is_some_and(|id|!self.installed.contains_key(id)){self.active=None;}
        self.selected_by_language.retain(|_,id|self.installed.contains_key(id));
        Ok(())
    }
    pub fn clock_high_water(&self)->u64{self.clock_high_water}
    pub fn revocation_snapshot(&self)->&RevocationSnapshot{&self.snapshot}
    /// Installs exact signed bytes, does not select or enable capture.
    pub fn install(&mut self,bytes:&[u8],record:Acceptance,signature:[u8;64])->Result<String,String>{
        let clock=self.current()?;
        if env!("CONTROL_BUILD_DIRTY")!="false"||env!("CONTROL_BUILD_EXPLICIT_PIN")!="true"{
            return Err("E_ACCEPTANCE_BUILD: independently pinned clean native build required".into());
        }
        if record.schema!=ACCEPTANCE||record.evaluation_policy_sha256!=self.policy.policy_sha256||record.scope!=self.policy.scope
            ||Profile::from_id(&record.audio_profile).is_err()||record.native_inputs_sha256!=env!("CONTROL_BUILD_INPUTS_SHA256")
            ||record.issued_at>clock||record.valid_until<=clock||record.valid_until<=record.issued_at
            ||[&record.artifact_sha256,&record.native_inputs_sha256,&record.temporal_contract_sha256,&record.spec_sha256,
                &record.vocabulary_sha256,&record.evidence_sha256,&record.evaluation_manifest_sha256,&record.independent_report_sha256,
                &record.evaluation_policy_sha256].iter().any(|h|!hash(h)){
            return Err("E_ACCEPTANCE_SCOPE: invalid, incompatible or stale acceptance".into());
        }
        verify(&self.policy.evaluator,ACCEPTANCE,&record,&signature)?;
        let id=record.identity()?;
        if self.snapshot.revoked_acceptance_ids.contains(&id){return Err("E_ACCEPTANCE_REVOKED".into());}
        let model=temporal_artifact::decode_model(bytes,&record.artifact_sha256)?;
        if model.training_updates==0||model.spec.confidence_gate.is_none()||record.language!=model.spec.language||record.evidence_sha256!=model.evidence_sha256
            ||record.audio_profile!=model.spec.audio_profile.id()
            ||record.temporal_contract_sha256!=digest(&temporal::contract_for(&model.spec))?
            ||record.spec_sha256!=digest(&model.spec)?||record.vocabulary_sha256!=digest(&model.spec.vocabulary)?{
            return Err("E_ACCEPTANCE_BINDING: signed scope does not bind this trained model".into());
        }
        if !self.installed.contains_key(&id)&&self.installed.len()>=MAX_INSTALLED{return Err("E_ACCEPTANCE_LIMIT: installed records".into());}
        self.installed.insert(id.clone(),Installed{record,model:Arc::new(model)});Ok(id)
    }
    /// Explicit selection or rollback only to an installed, current, unrevoked
    /// signed record. Never selects a mutable development checkpoint.
    pub fn select(&mut self,id:&str)->Result<(),String>{
        let clock=self.current()?;
        let item=self.installed.get(id).ok_or("E_ACCEPTANCE_MISSING")?;
        if item.record.valid_until<=clock||self.snapshot.revoked_acceptance_ids.contains(id){return Err("E_ACCEPTANCE_REVOKED_OR_EXPIRED".into());}
        let language=item.record.language.clone();
        self.advance_generation()?;self.selected_by_language.clear();self.selected_by_language.insert(language,id.to_owned());self.active=Some(id.to_owned());Ok(())
    }
    /// A separately trusted host may explicitly select several already
    /// independently accepted language models. No request, candidate,
    /// recognition outcome or preference can add an ID to this set. A
    /// single-select retains its original replacement semantics.
    pub fn select_language_set(&mut self,ids:&[String],primary:&str)->Result<(),String>{
        let clock=self.current()?;if ids.is_empty()||ids.len()>MAX_INSTALLED||!ids.iter().any(|id|id==primary){return Err("E_ACCEPTANCE_SCOPE: explicit language selection and primary required".into());}
        let mut selected=BTreeMap::new();for id in ids{let item=self.installed.get(id).ok_or("E_ACCEPTANCE_MISSING")?;
            if item.record.valid_until<=clock||self.snapshot.revoked_acceptance_ids.contains(id){return Err("E_ACCEPTANCE_REVOKED_OR_EXPIRED".into());}
            if selected.insert(item.record.language.clone(),id.clone()).is_some(){return Err("E_ACCEPTANCE_SCOPE: select one exact model per input language".into());}
        }
        self.advance_generation()?;self.active=Some(primary.to_owned());self.selected_by_language=selected;Ok(())
    }
    pub fn deactivate(&mut self)->Result<(),String>{self.advance_generation()?;self.active=None;self.selected_by_language.clear();Ok(())}
    fn check(&mut self,lease:&Lease)->Result<(),String>{
        let clock=self.current()?;
        if !Arc::ptr_eq(&self.instance,&lease.instance)||self.generation!=lease.generation
            ||!self.selected_by_language.values().any(|id|id==&lease.id)
            ||self.snapshot.revoked_acceptance_ids.contains(&lease.id)
            ||self.installed.get(&lease.id).is_none_or(|i|i.record.valid_until<=clock){
            return Err("E_ACCEPTANCE_STALE: retired recognition lease".into());
        }Ok(())
    }
    /// Read only the independently installed and selected current acceptance.
    /// No candidate, preference, or request can create the registry or select
    /// a model through this query. The generation pins a subsequent open.
    pub fn active_binding(&mut self)->Result<Value,String>{self.active_language_binding(None)}
    pub fn active_language_binding(&mut self,language:Option<&str>)->Result<Value,String>{
        let clock=self.current()?;
        let id=match language{Some(locale)=>self.selected_by_language.get(locale),None=>self.active.as_ref()}.ok_or("E_ACCEPTANCE_MISSING")?;
        let item=self.installed.get(id).ok_or("E_ACCEPTANCE_MISSING")?;
        if item.record.valid_until<=clock||self.snapshot.revoked_acceptance_ids.contains(id){
            return Err("E_ACCEPTANCE_REVOKED_OR_EXPIRED".into());
        }
        self.binding_receipt(id,item)
    }
    fn binding_receipt(&self,id:&str,item:&Installed)->Result<Value,String>{
        let profile=Profile::from_id(&item.record.audio_profile)?;
        Ok(json!({"schema":"asterion.control.voice-active-binding/1","acceptanceId":id,
            "artifactSha256":item.record.artifact_sha256,"language":item.record.language,
            "audioProfile":profile.id(),"sampleRate":profile.source_rate(),"channels":profile.channels(),
            "maximumSeconds":super::source_profile::MAX_SOURCE_SECONDS,"generation":self.generation,
            "validUntil":item.record.valid_until.min(self.snapshot.valid_until),
            "microphoneAuthorized":false,"productionActivationGranted":false}))
    }
    /// A read-only inventory of independently selected, current signed
    /// input bindings. Installed but unselected candidates are not exposed.
    pub fn selected_language_bindings(&mut self)->Result<Value,String>{
        let clock=self.current()?;let mut selected=Vec::new();
        for (locale,id) in &self.selected_by_language{let item=self.installed.get(id).ok_or("E_ACCEPTANCE_MISSING")?;
            if item.record.language!=*locale{return Err("E_ACCEPTANCE_SCOPE: selected language binding differs".into());}
            if item.record.valid_until>clock&&!self.snapshot.revoked_acceptance_ids.contains(id){selected.push(self.binding_receipt(id,item)?);}
        }
        Ok(json!({"schema":"asterion.control.voice-selected-language-bindings/1","generation":self.generation,"bindings":selected,"microphoneAuthorized":false,"productionActivationGranted":false}))
    }
    pub fn binding_generation(&self)->u64{self.generation}
    /// Native recognition boundary, for a host that has independently granted
    /// this PCM stream. This API never opens a microphone. The host still owns
    /// capture authorization, session generation and cancellation.
    pub fn start(&mut self,language:&str,audio_profile:&str)->Result<AcceptedSession,String>{
        let clock=self.current()?;
        let id=self.selected_by_language.get(language).ok_or("E_ACCEPTANCE_MISSING")?;
        let item=self.installed.get(id).ok_or("E_ACCEPTANCE_MISSING")?;
        if item.record.language!=language||item.record.audio_profile!=audio_profile
            ||item.record.valid_until<=clock||self.snapshot.revoked_acceptance_ids.contains(id){
            return Err("E_ACCEPTANCE_SCOPE: no current accepted recognition for this input".into());
        }
        let lease=Lease{instance:self.instance.clone(),generation:self.generation,id:id.clone(),artifact_sha256:item.record.artifact_sha256.clone()};
        Ok(AcceptedSession{lease,stream:Stream::new_shared(item.model.clone(),0)?,
            input:PcmStream::new(InputConfig::default())?,bridge:Bridge::new(item.model.spec.audio_profile)?,closed:false,source_digest:Sha256::new()})
    }
}
struct Lease{instance:Arc<()>,generation:u64,id:String,artifact_sha256:String}
/// A result is authorized only at finalization and must be rechecked immediately
/// before use (including after a host queue or async handoff).
pub struct AcceptedRecognition{lease:Lease,text:String,conditional_alignment:Value,conditional_language_review:Value}
impl AcceptedRecognition{
    pub(crate) fn conditional_alignment(&self)->&Value{&self.conditional_alignment}
    pub(crate) fn conditional_language_review(&self)->&Value{&self.conditional_language_review}
    pub fn authorize_use<'a>(&'a self,registry:&mut Registry)->Result<&'a str,String>{registry.check(&self.lease)?;Ok(&self.text)}
    pub fn acceptance_id(&self)->&str{&self.lease.id}
    pub fn artifact_sha256(&self)->&str{&self.lease.artifact_sha256}
}
pub struct AcceptedSession{lease:Lease,stream:Stream,input:PcmStream,bridge:Bridge,closed:bool,source_digest:Sha256}
impl AcceptedSession{
    pub fn cancel(&mut self){self.closed=true;self.bridge.cancel();self.input.cancel();self.stream.cancel();}
    pub fn profile(&self)->Profile{self.bridge.profile()}
    pub fn source_frames(&self)->u64{self.bridge.source_frames()}
    pub fn analysis_samples(&self)->u64{self.bridge.analysis_samples()}
    pub fn acceptance_id(&self)->&str{&self.lease.id}
    pub fn artifact_sha256(&self)->&str{&self.lease.artifact_sha256}
    pub(crate) fn original_prefix_sha256(&self)->String{format!("{:x}",self.source_digest.clone().finalize())}
    pub(crate) fn live_lexical_snapshot(&self)->Option<super::source_live_lexical_lattice::Snapshot>{Some(self.stream.live_lexical_snapshot()?.with_clock(self.bridge.live_prefix_clock()?))}
    pub(crate) fn check_live_prefix(&self,registry:&mut Registry,stopped:&AtomicBool)->Result<(),String>{
        if self.closed||stopped.load(Ordering::Acquire){return Err("E_ACCEPTANCE_STALE: partial source retired".into());}registry.check(&self.lease)?;Ok(())
    }
    pub(crate) fn partial_hypotheses(&self,registry:&mut Registry,stopped:&AtomicBool)->Result<Value,String>{
        self.check_live_prefix(registry,stopped)?;
        let mut v=self.stream.prefix_hypotheses();if v.is_null(){return Ok(v);}
        v["actualOriginalAcceptedPcmPrefixSha256"]=json!(self.original_prefix_sha256());v["actualOriginalAcceptedPcmSourceFrames"]=json!(self.source_frames());v["actualCurrentAnalysisSamples"]=json!(self.analysis_samples());v["actualAcceptedModelArtifactSha256"]=json!(self.artifact_sha256());v["actualSpeechAcceptanceId"]=json!(self.acceptance_id());v["schema"]=json!("asterion.control.native-accepted-acoustic-prefix-observation/1");
        if stopped.load(Ordering::Acquire){return Err("E_CANCELLED: partial source retired".into());}Ok(v)
    }
    pub fn push(&mut self,registry:&mut Registry,first_sample:u64,pcm:&[i16])->Result<(),String>{
        self.push_interruptible(registry,first_sample,pcm,&AtomicBool::new(false))
    }
    pub fn push_interruptible(&mut self,registry:&mut Registry,first_sample:u64,pcm:&[i16],stopped:&AtomicBool)->Result<(),String>{
        if self.closed{return Err("E_ACCEPTANCE_STALE: session closed".into());}
        let result=(||{registry.check(&self.lease)?;
            let converted=self.bridge.push(first_sample,pcm,stopped)?;
            let batch=self.input.push_i16(converted.first_local_sample,&converted.pcm)?;
            for frame in &batch.frames{if stopped.load(Ordering::Acquire){return Err("E_CANCELLED: accepted session retired".into());}self.stream.push(frame)?;}
            if stopped.load(Ordering::Acquire){return Err("E_CANCELLED: accepted session retired".into());}let mut bytes=Vec::with_capacity(pcm.len()*2);for sample in pcm{bytes.extend_from_slice(&sample.to_le_bytes());}self.source_digest.update(&bytes);bytes.fill(0);Ok(())})();
        if result.is_err(){self.cancel();}result
    }
    pub fn finish(self,registry:&mut Registry,truncated:bool)->Result<Option<AcceptedRecognition>,String>{
        self.finish_interruptible(registry,truncated,&AtomicBool::new(false))
    }
    pub fn finish_interruptible(self,registry:&mut Registry,truncated:bool,stopped:&AtomicBool)->Result<Option<AcceptedRecognition>,String>{
        Ok(self.finish_with_clock(registry,truncated,stopped)?.0)
    }
    pub fn finish_with_clock(self,registry:&mut Registry,truncated:bool,stopped:&AtomicBool)
        ->Result<(Option<AcceptedRecognition>,Option<Clock>),String>{let(recognition,clock,_)=self.finish_with_lexical_clock(registry,truncated,stopped)?;Ok((recognition,clock))}
    pub(crate) fn finish_with_lexical_clock(mut self,registry:&mut Registry,truncated:bool,stopped:&AtomicBool)
        ->Result<(Option<AcceptedRecognition>,Option<Clock>,Option<super::source_live_lexical_lattice::Snapshot>),String>{
        if self.closed||stopped.load(Ordering::Acquire){return Err("E_ACCEPTANCE_STALE: session closed".into());}
        registry.check(&self.lease)?;
        if self.bridge.analysis_samples()==0{self.cancel();return Ok((None,None,None));}
        let clock=self.bridge.finish(truncated)?;
        if truncated{self.cancel();return Ok((None,Some(clock),None));}
        for frame in self.input.finish(false)?.frames{
            if stopped.load(Ordering::Acquire){return Err("E_CANCELLED: accepted session retired".into());}
            self.stream.push(&frame)?;
        }
        let result=self.stream.finish(false)?;registry.check(&self.lease)?;let lexical=self.stream.take_final_lexical_snapshot().and_then(|snapshot|super::source_profile::PrefixClock::from_final(&clock).map(|p|snapshot.with_clock(p)));
        if stopped.load(Ordering::Acquire){return Err("E_CANCELLED: accepted session retired".into());}
        let Some(text)=result.get("finalHypothesis").and_then(Value::as_str).filter(|s|!s.trim().is_empty())else{return Ok((None,Some(clock),lexical));};
        let conditional_alignment=super::source_acoustic_constituent_lattice::bind_source_clock(result["actualNativeFinalLexicalConstituents"].clone(),&clock).unwrap_or(Value::Null);
        Ok((Some(AcceptedRecognition{lease:self.lease,text:text.to_owned(),conditional_alignment,conditional_language_review:result["actualConditionalSelectedLanguageReviewPriority"].clone()}),Some(clock),lexical))
    }
}
pub fn inspect()->Value{json!({"signedAcceptanceSchema":ACCEPTANCE,"revocationSchema":REVOCATIONS,
    "audioProfile":AUDIO_PROFILE,"convertedProfilesRequireTheirOwnAcceptance":true,"requiresIndependentPolicy":true,"defaultTrustRootInstalled":false,"hostRegistryInitialized":host_registry_initialized(),
    "jniProductionAdmissionConnected":true,"androidTrustProvisioningConnected":false,"recognitionAcquired":false})}

#[cfg(test)]
mod tests{
    use super::*;
    use ed25519_dalek::{Signer,SigningKey};
    fn sign<T:Serialize>(k:&SigningKey,domain:&str,v:&T)->[u8;64]{k.sign(&message(domain,v).unwrap()).to_bytes()}
    fn setup()->(SigningKey,SigningKey,Registry){
        // Synthetic fixture keys, never part of non-test runtime configuration.
        let e=SigningKey::from_bytes(&[11;32]);let r=SigningKey::from_bytes(&[12;32]);let clock=now().unwrap();
        let p=TrustPolicy::new(e.verifying_key().to_bytes(),r.verifying_key().to_bytes(),"1".repeat(64),"fixture-only".into()).unwrap();
        let s=RevocationSnapshot{schema:REVOCATIONS.into(),evaluation_policy_sha256:"1".repeat(64),sequence:1,
            issued_at:clock,valid_until:clock+3600,revoked_acceptance_ids:BTreeSet::new()};
        let signature=sign(&r,REVOCATIONS,&s);let registry=Registry::new(p,s,signature,None,0).unwrap();
        (e,r,registry)
    }
    fn fixture()->(Vec<u8>,Acceptance){
        // Synthetic fitted marker exercises admission mechanics only, not competence.
        let spec=temporal::Spec{language:"en".into(),vocabulary:vec!["".into(),"a".into()],hidden:16,seed:1,beam_width:2,maximum_tokens:8,minimum_sequence_margin:1.0,encoder_profile:temporal::EncoderProfile::StaticLeakV1,audio_profile:super::super::source_profile::Profile::Original16k,confidence_gate:None,lexical_prior:std::collections::BTreeMap::new()};
        let m=Model::new(spec.clone()).unwrap();let m=Model::from_parameters(spec,"2".repeat(64),1,m.parameters().to_vec()).unwrap();
        let gate=super::super::temporal_confidence::Gate::fixture();let base=gate.base_artifact_sha256.clone();let m=m.with_gate(gate,&base).unwrap();
        let bytes=temporal_artifact::inference_bytes(&m).unwrap();let clock=now().unwrap();
        let a=Acceptance{schema:ACCEPTANCE.into(),artifact_sha256:scorer::sha256(&bytes),
            native_inputs_sha256:env!("CONTROL_BUILD_INPUTS_SHA256").into(),temporal_contract_sha256:digest(&temporal::contract()).unwrap(),
            spec_sha256:digest(&m.spec).unwrap(),vocabulary_sha256:digest(&m.spec.vocabulary).unwrap(),evidence_sha256:m.evidence_sha256,
            evaluation_manifest_sha256:"3".repeat(64),independent_report_sha256:"4".repeat(64),evaluation_policy_sha256:"1".repeat(64),
            language:"en".into(),audio_profile:AUDIO_PROFILE.into(),scope:"fixture-only".into(),issued_at:clock,valid_until:clock+1800};
        (bytes,a)
    }
    #[test]fn pins_and_revocation_invalidate_sessions(){
        let(e,r,mut registry)=setup();let(bytes,record)=fixture();
        assert!(registry.start("en",AUDIO_PROFILE).is_err());
        assert!(registry.install(&bytes,record.clone(),[0;64]).is_err());
        let sig=sign(&e,ACCEPTANCE,&record);let mut altered=record.clone();altered.language="fr".into();
        assert!(registry.install(&bytes,altered,sig).is_err());
        let id=registry.install(&bytes,record,sig).unwrap();registry.select(&id).unwrap();
        assert!(registry.start("fr",AUDIO_PROFILE).is_err());
        let mut session=registry.start("en",AUDIO_PROFILE).unwrap();
        let mut snapshot=registry.revocation_snapshot().clone();snapshot.sequence+=1;snapshot.revoked_acceptance_ids.insert(id.clone());
        let sig=sign(&r,REVOCATIONS,&snapshot);registry.update_revocations(snapshot.clone(),sig).unwrap();
        assert!(session.push(&mut registry,0,&[0;320]).is_err());
        assert!(registry.select(&id).is_err());assert!(registry.update_revocations(snapshot,sig).is_err());
    }
    #[test]fn cancellation_and_silence_never_return_recognition(){
        let(e,_,mut registry)=setup();let(bytes,record)=fixture();let sig=sign(&e,ACCEPTANCE,&record);
        let id=registry.install(&bytes,record,sig).unwrap();registry.select(&id).unwrap();
        let mut session=registry.start("en",AUDIO_PROFILE).unwrap();session.push(&mut registry,0,&[0;640]).unwrap();
        assert!(session.finish(&mut registry,false).unwrap().is_none());
        let mut session=registry.start("en",AUDIO_PROFILE).unwrap();session.cancel();assert!(session.finish(&mut registry,false).is_err());
    }
}
