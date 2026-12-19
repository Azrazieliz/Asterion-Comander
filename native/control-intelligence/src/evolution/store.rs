//! Host-owned versioned source journal. Candidate Executables cannot address
//! this directory. Hashes detect corruption; this is not protection against a
//! malicious operating system or another actor with the same app UID.
use super::{source, Domain, Expr};
use asterion_store::{operative::{canonical,durable}, Package};
use fs2::FileExt;
use serde::{Deserialize,Serialize};
use serde_json::{json,Value};
use sha2::{Digest,Sha256};
use std::{fs::{self,File,OpenOptions},io::{Read,Write},path::{Path,PathBuf}};

const MAX_RECORD_BYTES: u64 = 16 << 20;

pub(super) fn hash(bytes: &[u8]) -> String { format!("{:x}",Sha256::digest(bytes)) }
fn encoded(value: &Value) -> Result<Vec<u8>,String> { canonical(value).map_err(|e|e.to_string()) }
fn valid_pin(pin: &str) -> bool { pin.len()==64 && pin.bytes().all(|c|c.is_ascii_digit() || (b'a'..=b'f').contains(&c)) }

#[derive(Default,Serialize,Deserialize,Clone)]
#[serde(deny_unknown_fields)]
struct State { current:String,previous:String,epoch:u64,history:Vec<Value> }

pub(super) struct Store { root:PathBuf,_lock:File,state:State,recovered:bool }
impl Store {
    pub fn open(root: &Path) -> Result<Self,String> {
        if !root.is_absolute() { return Err("E_AUTHORITY: absolute app-private workspace required".into()); }
        if fs::symlink_metadata(root).is_ok_and(|m|m.file_type().is_symlink()) { return Err("E_PATH: evolution root cannot be a symbolic link".into()); }
        fs::create_dir_all(root).map_err(|e|format!("E_STORAGE: create evolution workspace: {e}"))?;
        let root=root.canonicalize().map_err(|e|e.to_string())?;
        for directory in ["records","packages","trials","experiments"] {
            let path=root.join(directory);
            if fs::symlink_metadata(&path).is_ok_and(|m|m.file_type().is_symlink()) { return Err("E_PATH: candidate store directory is a symbolic link".into()); }
            fs::create_dir_all(path).map_err(|e|e.to_string())?;
        }
        let lock_path=root.join("LOCK");
        if fs::symlink_metadata(&lock_path).is_ok_and(|m|m.file_type().is_symlink()) { return Err("E_PATH: evolution lock is a symbolic link".into()); }
        let lock=OpenOptions::new().read(true).write(true).create(true).truncate(false).open(lock_path).map_err(|e|e.to_string())?;
        lock.try_lock_exclusive().map_err(|e|format!("E_BUSY: another source experiment owns the workspace: {e}"))?;
        let mut store=Self{root,_lock:lock,state:State::default(),recovered:false};
        if store.root.join("CURRENT").exists() {
            match store.load_state("CURRENT") {
                Ok(state)=>store.state=state,
                Err(current_error)=>{
                    let state=store.load_state("RECOVERY").map_err(|recovery_error|format!("E_RECOVERY: current revision invalid ({current_error}); last working pointer invalid ({recovery_error}); no candidate guessed"))?;
                    store.state=state;
                    store.recovered=true;
                    store.write_state("CURRENT",&store.state)?;
                }
            }
        } else if store.root.join("RECOVERY").exists() {
            store.state=store.load_state("RECOVERY")?;
            store.recovered=true;
            store.write_state("CURRENT",&store.state)?;
        }
        Ok(store)
    }
    fn read(path:&Path,maximum:u64)->Result<Vec<u8>,String>{
        let metadata=fs::symlink_metadata(path).map_err(|e|format!("E_STORAGE: retained file missing: {e}"))?;
        if !metadata.is_file() || metadata.file_type().is_symlink() || metadata.len()>maximum {return Err("E_INTEGRITY: retained regular file extent".into());}
        let mut bytes=Vec::new();
        File::open(path).map_err(|e|e.to_string())?.take(maximum+1).read_to_end(&mut bytes).map_err(|e|e.to_string())?;
        if bytes.len() as u64>maximum {return Err("E_RESOURCE: retained file exceeded read allowance".into());}
        Ok(bytes)
    }
    fn load_state(&self,name:&str)->Result<State,String>{
        let envelope:Value=serde_json::from_slice(&Self::read(&self.root.join(name),MAX_RECORD_BYTES)?).map_err(|e|e.to_string())?;
        if envelope["schema"]!="asterion.control.source-succession/1" || envelope["sha256"]!=hash(&encoded(&envelope["state"])?) {return Err("E_INTEGRITY: succession pointer checksum".into());}
        let state:State=serde_json::from_value(envelope["state"].clone()).map_err(|e|e.to_string())?;
        for pin in [&state.current,&state.previous] {
            if pin.is_empty(){continue;}
            // A verifier upgrade is not torn storage. Never silently replace
            // this intact pointer with an older (possibly empty) recovery.
            match self.record(pin) {
                Err(e) if e.starts_with("E_REQUALIFY:")=>(),
                other=>{other?;}
            }
        }
        Ok(state)
    }
    fn write_state(&self,name:&str,state:&State)->Result<(),String>{
        let value=serde_json::to_value(state).map_err(|e|e.to_string())?;
        let envelope=json!({"schema":"asterion.control.source-succession/1","sha256":hash(&encoded(&value)?),"state":value});
        self.atomic(name,&encoded(&envelope)?)
    }
    fn atomic(&self,name:&str,bytes:&[u8])->Result<(),String>{
        let mut temporary=tempfile::NamedTempFile::new_in(&self.root).map_err(|e|e.to_string())?;
        temporary.write_all(bytes).map_err(|e|e.to_string())?;
        temporary.as_file().sync_all().map_err(|e|e.to_string())?;
        durable::replace(temporary.path(),&self.root.join(name)).map_err(|e|e.to_string())
    }
    pub fn current(&self)->Result<String,String>{Ok(self.state.current.clone())}
    pub fn previous(&self)->&str{&self.state.previous}
    pub fn current_record(&self)->Result<Value,String>{
        if self.state.current.is_empty(){return Err("E_UNAVAILABLE: no verified executable source retained".into());}
        self.record(&self.state.current)
    }
    pub fn retained_record(&self,revision:&str)->Result<Value,String>{self.record(revision)}
    pub fn package_path(&self,record:&Value)->Result<PathBuf,String>{
        self.open_package(record)?;
        let digest=record["packageSha256"].as_str().ok_or("E_INTEGRITY: retained package identity")?;
        Ok(self.root.join("packages").join(format!("{digest}.asterion")))
    }
    pub fn read_checkpoint(&self)->Result<Option<Value>,String>{
        if !self.root.join("CHECKPOINT").exists(){return Ok(None);}
        let bytes=Self::read(&self.root.join("CHECKPOINT"),MAX_RECORD_BYTES)?;
        let envelope:Value=serde_json::from_slice(&bytes).map_err(|e|format!("E_INTEGRITY: checkpoint syntax: {e}"))?;
        if envelope["schema"]!="asterion.control.source-experiment-checkpoint/1" || envelope["sha256"]!=hash(&encoded(&envelope["body"])?) {
            return Err("E_INTEGRITY: checkpoint checksum".into());
        }
        Ok(Some(envelope["body"].clone()))
    }
    fn record(&self,pin:&str)->Result<Value,String>{
        let record=self.integrity_record(pin)?;
        if record["verifierRevision"]!=super::verifier::revision() && self.qualification(pin,&record)?.is_none() {
            return Err("E_REQUALIFY: verifier source changed; recompile and verify the exact retained revision before use".into());
        }
        Ok(record)
    }
    // Integrity is necessary, never sufficient for invocation. Only the
    // independent replay path may use a record without fresh qualification.
    pub(super) fn integrity_record(&self,pin:&str)->Result<Value,String>{
        if !valid_pin(pin){return Err("E_TYPE: exact source revision digest required".into());}
        let bytes=Self::read(&self.root.join("records").join(format!("{pin}.json")),MAX_RECORD_BYTES)?;
        if hash(&bytes)!=pin{return Err("E_INTEGRITY: executable revision changed bytes".into());}
        let record:Value=serde_json::from_slice(&bytes).map_err(|e|e.to_string())?;
        if record["schema"]!="asterion.control.executable-revision/1" {return Err("E_TYPE: retained executable schema".into());}
        if !record["verifierRevision"].as_str().is_some_and(valid_pin){return Err("E_INTEGRITY: missing verifier identity".into());}
        let expression:Expr=serde_json::from_value(record["expression"].clone()).map_err(|e|e.to_string())?;
        let domain:Domain=serde_json::from_value(record["domain"].clone()).map_err(|e|e.to_string())?;
        let generated=source(&expression,&domain);
        if record["source"]!=generated || record["sourceSha256"]!=hash(generated.as_bytes()){return Err("E_INTEGRITY: retained source and executable syntax disagree".into());}
        self.open_package(&record)?;
        if !record["promotionReceipt"].is_null() {
            self.verify_promotion(&record)?;
        }
        if !record["heldoutEvidence"].is_null() {
            super::challenge::verify_binding(self,&record)
                .map_err(|e|format!("E_REQUALIFY: prior held-out evidence not intact: {e}"))?;
        }
        Ok(record)
    }
    fn qualification_path(&self,pin:&str)->Result<PathBuf,String>{
        if !valid_pin(pin){return Err("E_TYPE: exact requalification target required".into());}
        Ok(self.root.join("experiments").join(format!("requalified-{}-{}.pin",pin,super::verifier::revision())))
    }

    pub(super) fn qualification(&self,pin:&str,record:&Value)->Result<Option<String>,String>{
        if record["verifierRevision"]==super::verifier::revision(){return Ok(None);}
        let path=self.qualification_path(pin)?;
        if !path.try_exists().map_err(|e|format!("E_REQUALIFY: evidence unavailable: {e}"))?{return Ok(None);}
        let read=(||->Result<String,String>{
            let digest=String::from_utf8(Self::read(&path,64)?).map_err(|e|e.to_string())?;
            let proof=self.experiment_read(&digest)?;
            if proof["schema"]!="asterion.control.retained-requalification/1" || proof["targetRevision"]!=pin
                || proof["verifierRevision"]!=super::verifier::revision() || proof["previousVerifierRevision"]!=record["verifierRevision"]
                || proof["sourceSha256"]!=record["sourceSha256"] || proof["packageSha256"]!=record["packageSha256"]
                || proof["packageRevision"]!=record["packageRevision"] || proof["domain"]!=record["domain"]
                || proof["verified"]!=true || proof["packageRecompiled"]!=true || proof["proof"]["equal"]!=true
                || proof["checkedInputs"].as_u64().unwrap_or(0)==0 {
                return Err("evidence binding changed".into());
            }
            Ok(digest)
        })();
        read.map(Some).map_err(|e|format!("E_REQUALIFY: retained evidence must be verified: {e}"))
    }

    pub(super) fn qualify(&self,pin:&str,record:&Value,evidence:&Value)->Result<String,String>{
        let path=self.qualification_path(pin)?;
        let digest=self.experiment(evidence)?;
        durable::create_immutable(&path,digest.as_bytes()).map_err(|e|e.to_string())?;
        self.qualification(pin,record)?.ok_or_else(||"E_INTEGRITY: missing requalification evidence".into())
    }

    pub(super) fn package_hash(path:&Path)->Result<String,String>{
        Ok(hash(&Self::read(path,MAX_RECORD_BYTES)?))
    }

    pub fn open_package(&self,record:&Value)->Result<Package,String>{
        let digest=record["packageSha256"].as_str().filter(|pin|valid_pin(pin)).ok_or("E_INTEGRITY: native package digest missing")?;
        let path=self.root.join("packages").join(format!("{digest}.asterion"));
        let bytes=Self::read(&path,MAX_RECORD_BYTES)?;
        if hash(&bytes)!=digest{return Err("E_INTEGRITY: compiled package changed bytes".into());}
        let package=Package::open(path).map_err(|e|e.to_string())?;
        if record["packageRevision"].as_str()!=Some(package.head("main").map_err(|e|e.to_string())?.as_str()) {return Err("E_INTEGRITY: executable package revision mismatch".into());}
        Ok(package)
    }
    pub fn retain(&self,body:&Value,package_path:&Path)->Result<String,String>{
        let bytes=Self::read(package_path,MAX_RECORD_BYTES)?;
        let package_hash=hash(&bytes);
        let package_path=self.root.join("packages").join(format!("{package_hash}.asterion"));
        durable::create_immutable(&package_path,&bytes).map_err(|e|e.to_string())?;
        let mut record=body.clone();
        record["sourceSha256"]=json!(hash(record["source"].as_str().ok_or("E_TYPE: source text")?.as_bytes()));
        record["packageSha256"]=json!(package_hash);
        let encoded=encoded(&record)?;
        let revision=hash(&encoded);
        durable::create_immutable(&self.root.join("records").join(format!("{revision}.json")),&encoded).map_err(|e|e.to_string())?;
        self.record(&revision)?;
        Ok(revision)
    }
    // Bind the proof and both measurements to exact candidate bytes and
    // the same independent inputs, not merely to a lower step count.
    fn promotion_subject(record:&Value)->Result<Value,String>{
        let evidence=&record["evidence"];
        let rows=record["retainedInputs"].as_array().filter(|rows|!rows.is_empty())
            .ok_or("E_EVIDENCE: optimization has no independent inputs")?;
        let baseline=evidence["baselineRuntimeSteps"].as_u64().ok_or("E_EVIDENCE: missing baseline measurement")?;
        let candidate=evidence["runtimeSteps"].as_u64().ok_or("E_EVIDENCE: missing candidate measurement")?;
        if candidate>=baseline || evidence["cases"]!=json!(rows.len()) {
            return Err("E_EVIDENCE: candidate did not improve on the same input cohort".into());
        }
        Ok(json!({"parent":record["parent"],"sourceSha256":record["sourceSha256"],
            "packageSha256":record["packageSha256"],"packageRevision":record["packageRevision"],
            "domain":record["domain"],"verifierRevision":record["verifierRevision"],
            "cohortSha256":hash(&encoded(&record["retainedInputs"])?),"cases":rows.len(),
            "baselineRuntimeSteps":baseline,"candidateRuntimeSteps":candidate,
            "heldoutEvidence":record["heldoutEvidence"]}))
    }
    fn check_promotion_proof(proof:&Value,domain:&Value)->Result<(),String>{
        if proof["equal"]!=true || proof["allIntermediatesSafeOnDomain"]!=true || proof["qualifiedDomain"]!=*domain {
            return Err("E_EVIDENCE: promotion requires exact equivalence and safe intermediates on the retained domain".into());
        }
        Ok(())
    }
    pub(super) fn stage_promotion(&self,parent:&str,staged:&str)->Result<String,String>{
        let record=self.record(staged)?;
        if record["parent"]!=parent || record["evidence"]["kind"]!="verified-nonactive-candidate" {
            return Err("E_EVIDENCE: promotion target is not a verified nonactive candidate of this baseline".into());
        }
        let proof=&record["evidence"]["proof"];
        Self::check_promotion_proof(proof,&record["domain"])?;
        self.experiment(&json!({"schema":"asterion.control.source-promotion-receipt/1",
            "stagedRevision":staged,"subject":Self::promotion_subject(&record)?,"proof":proof}))
    }
    fn verify_promotion(&self,record:&Value)->Result<(),String>{
        let pin=record["promotionReceipt"].as_str().ok_or("E_INTEGRITY: promotion receipt identity")?;
        let receipt=self.experiment_read(pin)?;
        if receipt["schema"]!="asterion.control.source-promotion-receipt/1"
            || !receipt["stagedRevision"].as_str().is_some_and(valid_pin)
            || receipt["subject"]!=Self::promotion_subject(record)? {
            return Err("E_INTEGRITY: promotion receipt is not bound to retained source and measurements".into());
        }
        Self::check_promotion_proof(&receipt["proof"],&record["domain"])
    }
    pub fn activate(&mut self,expected:&str,revision:&str,reason:&str)->Result<(),String>{
        if self.state.current!=expected{return Err("E_CONFLICT: evolution source pointer changed".into());}
        let record=self.record(revision)?;
        if reason=="verified-source-optimization"
            && (record["parent"]!=expected || !record["promotionReceipt"].as_str().is_some_and(valid_pin)){
            return Err("E_EVIDENCE: optimization requires an immutable promotion receipt and the exact active baseline".into());
        }
        let mut next=self.state.clone();
        next.previous=next.current.clone();
        next.current=revision.to_owned();
        next.epoch=next.epoch.checked_add(1).ok_or("E_RESOURCE: succession epoch exhausted")?;
        next.history.push(json!({"from":expected,"to":revision,"reason":reason,"epoch":next.epoch}));
        self.write_state("RECOVERY",&self.state)?;
        self.write_state("CURRENT",&next)?;
        self.state=next;
        Ok(())
    }
    pub fn rollback(&mut self,expected:&str)->Result<Value,String>{
        if self.state.current!=expected{return Err("E_CONFLICT: rollback requires exact current revision".into());}
        if self.state.previous.is_empty(){return Err("E_UNAVAILABLE: no previous functional source revision".into());}
        let previous=self.state.previous.clone();
        self.activate(expected,&previous,"owner-requested-rollback")?;
        Ok(json!({"rolledBack":true,"previous":expected,"current":previous,"epoch":self.state.epoch,"installedApplicationModified":false}))
    }
    pub fn checkpoint(&self,body:&Value)->Result<(),String>{
        self.atomic("CHECKPOINT",&encoded(&json!({"schema":"asterion.control.source-experiment-checkpoint/1","body":body,
            "sha256":hash(&encoded(body)?)}))?)
    }
    fn slot(&self,name:&str)->Result<PathBuf,String>{
        if !matches!(name,"CHALLENGE"|"ASSESSMENT"){return Err("E_TYPE: unknown evidence slot".into());}
        Ok(self.root.join("experiments").join(name))
    }
    pub(super) fn sealed(&self,name:&str)->Result<Option<(String,Value)>,String>{
        let path=self.slot(name)?;
        match fs::symlink_metadata(&path) {
            Err(e) if e.kind()==std::io::ErrorKind::NotFound=>return Ok(None),
            Err(e)=>return Err(format!("E_STORAGE: evidence slot unavailable: {e}")),
            Ok(_)=>()
        }
        let digest=String::from_utf8(Self::read(&path,64)?).map_err(|_|"E_INTEGRITY: evidence pointer encoding")?;
        let body=self.experiment_read(&digest)?;
        Ok(Some((digest,body)))
    }
    pub(super) fn seal(&self,name:&str,body:&Value)->Result<String,String>{
        let path=self.slot(name)?;
        let digest=self.experiment(body)?;
        durable::create_immutable(&path,digest.as_bytes()).map_err(|e|e.to_string())?;
        let (stored,_)=self.sealed(name)?.ok_or("E_INTEGRITY: challenge receipt disappeared")?;
        if stored!=digest{return Err("E_INTEGRITY: challenge receipt identity changed".into());}
        Ok(stored)
    }
    pub(super) fn experiment_read(&self,digest:&str)->Result<Value,String>{
        if !valid_pin(digest){return Err("E_TYPE: exact experiment identity required".into());}
        let bytes=Self::read(&self.root.join("experiments").join(format!("{digest}.json")),MAX_RECORD_BYTES)?;
        if hash(&bytes)!=digest{return Err("E_INTEGRITY: immutable experiment bytes changed".into());}
        serde_json::from_slice(&bytes).map_err(|e|format!("E_INTEGRITY: experiment syntax: {e}"))
    }
    pub fn experiment(&self,body:&Value)->Result<String,String>{
        let bytes=encoded(body)?;
        if bytes.len() as u64>MAX_RECORD_BYTES{return Err("E_RESOURCE: native experiment journal extent".into());}
        let digest=hash(&bytes);
        durable::create_immutable(&self.root.join("experiments").join(format!("{digest}.json")),&bytes).map_err(|e|e.to_string())?;
        Ok(digest)
    }
    pub fn trial_directory(&self)->Result<tempfile::TempDir,String>{
        tempfile::Builder::new().prefix("candidate-").tempdir_in(self.root.join("trials")).map_err(|e|e.to_string())
    }
    pub fn artifact(&self)->Result<Value,String>{
        let record=self.current_record()?;
        let digest=record["packageSha256"].as_str().ok_or("E_INTEGRITY: package artifact identity")?;
        Ok(json!({"kind":"asterion-native-executable","filename":"ControlCandidate.asterion",
            "file":self.root.join("packages").join(format!("{digest}.asterion")),"sha256":digest,
            "revision":self.state.current,"packageRevision":record["packageRevision"],"sourceSha256":record["sourceSha256"],
            "source":record["source"],"entrypoint":"ControlCandidate/apply","domain":record["domain"]}))
    }
    pub fn inspect(&self)->Result<Value,String>{
        let record=if self.state.current.is_empty(){Value::Null}else{
            match self.current_record(){
                Ok(record)=>record,
                Err(reason) if reason.starts_with("E_REQUALIFY:")=>return Ok(json!({
                    "current":self.state.current,"previous":self.state.previous,"epoch":self.state.epoch,
                    "requalificationRequired":true,"reason":reason,"verifierRevision":super::verifier::revision(),
                    "artifact":null,"activeRevisionStillVerified":false,"installedApplicationModified":false})),
                Err(error)=>return Err(error),
            }
        };
        let qualification=if record.is_null(){None}else{self.qualification(&self.state.current,&record)?};
        let checkpoint=(||->Result<Value,String>{
            if !self.root.join("CHECKPOINT").exists(){return Ok(Value::Null);}
            let bytes=Self::read(&self.root.join("CHECKPOINT"),MAX_RECORD_BYTES)?;
            let envelope:Value=serde_json::from_slice(&bytes).map_err(|e|format!("E_INTEGRITY: experiment checkpoint syntax: {e}"))?;
            if envelope["sha256"]!=hash(&encoded(&envelope["body"])?) {return Err("E_INTEGRITY: experiment checkpoint checksum".into());}
            Ok(envelope["body"].clone())
        })().unwrap_or_else(|error|json!({"state":"checkpoint-unavailable","error":error,"activeRevisionStillVerified":true}));
        let artifact=if self.state.current.is_empty(){Value::Null}else{self.artifact()?};
        Ok(json!({"current":self.state.current,"previous":self.state.previous,"epoch":self.state.epoch,"history":self.state.history,
            "artifact":artifact,"requalificationRequired":false,"qualification":qualification,
            "recoveredPreviousPointer":self.recovered,"record":record,"checkpoint":checkpoint,
            "scope":"native bounded guarded arithmetic and positive-constant-divisor quotient executable source; host journal protected by capability separation from the candidate",
            "generalIntelligenceQualified":false,"hostUidTamperResistance":false,"installedApplicationModified":false}))
    }
}
