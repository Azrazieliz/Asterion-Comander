//! Local two-layer predicate encoder. Inputs are subword features, not turn
//! identities. Both layers receive error gradients. Only quantized integers
//! cross JSON/JNI so a resumed checkpoint has exactly the same parameters.
use super::*;

const INITIAL_WIDTH:usize=32;
fn initial_width()->usize{INITIAL_WIDTH}
fn is_initial_width(width:&usize)->bool{*width==INITIAL_WIDTH}
const SCALE:f64=8192.;
const MIN_SCORE:f64=0.62;
const MIN_MARGIN:f64=0.28;
// Bump when update, replay, or assessment semantics change. A terminal fit
// memo is valid only for the identical native algorithm and evidence.
const FIT_PROTOCOL:u16=6;
type Row=Vec<i32>;
fn disabled(value:&bool)->bool{!*value}
#[derive(Clone,Copy)]
enum Projection{Learn,Legacy,Acquired}
#[derive(Clone,Serialize,Deserialize,Debug)]
struct Network{
    #[serde(default="initial_width",skip_serializing_if="is_initial_width")]
    width:usize,
    embeddings:BTreeMap<String,Row>,
    output:BTreeMap<String,Row>,
    #[serde(default,skip_serializing_if="disabled")]
    evidence_only:bool,
}
impl Default for Network{fn default()->Self{Self{width:INITIAL_WIDTH,embeddings:BTreeMap::new(),output:BTreeMap::new(),evidence_only:false}}}
fn feature_id(bytes:&[u8])->u32{
    bytes.iter().fold(2166136261u32,|h,b|(h^u32::from(*b)).wrapping_mul(16777619))
}
fn inflectional_stem(word:&str)->std::borrow::Cow<'_,str>{
    if let Some(base)=word.strip_suffix("ies"){return format!("{base}y").into();}
    word.strip_suffix('s').filter(|_|!word.ends_with("ss")).unwrap_or(word).into()
}
// A reversative or negative derivation is not an inflection. Similar
// embeddings for "link"/"unlink" cannot establish predicate identity.
// Only trigger on an actually learned base (or its evidenced opposite),
// never on prefix-like spelling alone. Do not invent a negated predicate.
fn contrasted_base(stem:&str)->Option<&str>{
    ["un","dis","non","de","anti"].into_iter().filter_map(|prefix|stem.strip_prefix(prefix))
        .map(|r|r.strip_prefix('-').unwrap_or(r)).find(|r|!r.is_empty())
}
fn distinct_polarity_family(left:&str,right:&str)->bool{
    contrasted_base(left)==Some(right)||contrasted_base(right)==Some(left)
}
fn features(word:&str)->Vec<String>{
    // Strong shared stem, weaker surface affixes. Different contexts can
    // reuse the same learned relation without storing the surrounding text.
    let stem=inflectional_stem(word);
    let marked=format!("^{stem}$");
    let mut keys=vec![];
    for size in 2..=4{
        for piece in marked.as_bytes().windows(size){keys.push(feature_id(piece).to_string());}
    }
    keys.push(feature_id(word.as_bytes()).to_string());keys
}
fn init(id:&str,width:usize)->Row{
    let mut seed=feature_id(id.as_bytes());
    (0..width).map(|_|{
        seed^=seed<<13;seed^=seed>>17;seed^=seed<<5;
        (seed%8193)as i32-4096
    }).collect()
}
fn scalar(n:i32)->f64{n as f64/SCALE}
fn quantize(n:f64)->i32{(n*SCALE).round()as i32}
fn restore_rows(rows:&mut BTreeMap<String,Row>,before:BTreeMap<String,Option<Row>>){
    for (key,row) in before{
        if let Some(row)=row{rows.insert(key,row);}else{rows.remove(&key);}
    }
}
impl Network{
    fn valid_width(&self)->bool{
        self.width>0&&self.embeddings.values().chain(self.output.values()).all(|row|row.len()==self.width)
    }
    // Preserve every old parameter and prediction before fitting. New
    // hidden dimensions have deterministic initialization; new output
    // coordinates start at exactly zero and carry no evidence of their own.
    fn grown(&self,width:usize,cancel:&AtomicBool)->Result<Self,String>{
        if width<=self.width||!self.valid_width(){return Err("E_STATE: invalid native predicate capacity transition".into());}
        if cancel.load(Ordering::Acquire){return Err("E_CANCELLED: predicate capacity growth".into());}
        let mut next=self.clone();
        for (key,row) in &mut next.embeddings{
            if cancel.load(Ordering::Acquire){return Err("E_CANCELLED: predicate capacity growth".into());}
            let initialized=init(key,width);row.extend_from_slice(&initialized[self.width..]);
        }
        for row in next.output.values_mut(){
            if cancel.load(Ordering::Acquire){return Err("E_CANCELLED: predicate capacity growth".into());}
            row.resize(width,0);
        }
        next.width=width;Ok(next)
    }
    fn projection(&self)->Projection{
        if self.evidence_only{Projection::Acquired}else{Projection::Legacy}
    }
    fn encode(&self,keys:&[String],projection:Projection)->Option<Vec<f64>>{
        self.encode_extent(keys,projection,keys.len())
    }
    fn encode_extent(&self,keys:&[String],projection:Projection,extent:usize)->Option<Vec<f64>>{
        if self.width==0||extent==0{return None;}
        let mut h=vec![0.;self.width];let mut acquired=false;
        for key in keys{
            let initialized;
            let row=if let Some(row)=self.embeddings.get(key){
                if row.len()!=self.width{return None;}acquired=true;row
            }else if matches!(projection,Projection::Acquired){continue;}
            else{initialized=init(key,self.width);&initialized};
            for (dst,&x) in h.iter_mut().zip(row){*dst+=scalar(x);}
        }
        // Even old revisions must abstain if none of their fitted features
        // support this surface. Initial rows are not observations.
        if !acquired&&!matches!(projection,Projection::Learn){return None;}
        let norm=(extent as f64).sqrt();
        for x in &mut h{*x=(*x/norm).tanh();}Some(h)
    }
    fn score(row:&Row,h:&[f64])->f64{
        row.iter().zip(h).map(|(&w,&x)|scalar(w)*x).sum()
    }
    fn predict(&self,word:&str)->Option<(&str,i32)>{
        self.predict_with(word,self.projection())
    }
    fn predict_with(&self,word:&str,projection:Projection)->Option<(&str,i32)>{
        if self.output.is_empty()||self.output.values().any(|row|row.len()!=self.width){return None;}
        let h=self.encode(&features(word),projection)?;let mut best=("",0.);let mut second=0.0_f64;
        for (name,row) in &self.output{
            let score=Self::score(row,&h);
            if score>best.1{second=best.1;best=(name.as_str(),score);}
            else{second=second.max(score);}
        }
        let margin=best.1-second;
        (best.1>=MIN_SCORE&&margin>=MIN_MARGIN).then_some((best.0,quantize(margin)))
    }
    // Distance from the same absolute-score and separation gates used in serving.
    // Quantization makes a genuinely improving plateau distinguishable from a
    // cycle without introducing a lifetime epoch budget. Only fit forms call this.
    fn fit_status(&self,word:&str,target:&str)->(bool,u64){
        self.fit_status_with(word,target,self.projection())
    }
    fn fit_status_with(&self,word:&str,target:&str,projection:Projection)->(bool,u64){
        let keys=features(word);
        self.fit_features(&keys,target,projection,keys.len())
    }
    fn fit_features(&self,keys:&[String],target:&str,projection:Projection,extent:usize)->(bool,u64){
        let Some(h)=self.encode_extent(keys,projection,extent)else{
            return (false,((MIN_SCORE+MIN_MARGIN)*SCALE).ceil() as u64);
        };
        let mut target_score=0.;let mut rival=0.0_f64;
        for (name,row) in &self.output{
            let score=Self::score(row,&h);
            if name==target{target_score=score;}else{rival=rival.max(score);}
        }
        let margin=target_score-rival;
        let distance=(MIN_SCORE-target_score).max(0.)+(MIN_MARGIN-margin).max(0.);
        (target_score>=MIN_SCORE&&margin>=MIN_MARGIN,(distance*SCALE).ceil() as u64)
    }
    fn update(&mut self,word:&str,target:&str,local_first:bool,shared_only:bool)->bool{
        let keys=features(word);
        let extent=keys.len();
        if shared_only&&extent>1{
            // The final coordinate memorizes the spelling. Fit without it
            // under the full serving normalization. If the fitting form
            // remains wrong, return the touched rows to their exact pre-fit
            // state before later attempting exact-form fitting.
            let shared=&keys[..extent-1];
            let before_hidden=shared.iter().map(|key|(key.clone(),self.embeddings.get(key).cloned()))
                .collect::<BTreeMap<_,_>>();
            let mut before_output=BTreeMap::new();
            self.update_features(shared,target,local_first,extent,Some(&mut before_output));
            let accepted=self.fit_features(&keys,target,self.projection(),extent).0;
            if !accepted{
                restore_rows(&mut self.embeddings,before_hidden);
                restore_rows(&mut self.output,before_output);
            }
            return accepted;
        }
        self.update_features(&keys,target,local_first,extent,None);
        true
    }
    fn update_features(&mut self,keys:&[String],target:&str,local_first:bool,extent:usize,
                       mut before_output:Option<&mut BTreeMap<String,Option<Row>>>){
        // Learning may initialize newly observed coordinates. Serving does
        // not treat that initialization as evidence for unrelated inputs.
        let Some(h)=self.encode_extent(keys,Projection::Learn,extent)else{return;};
        let norm=h.iter().map(|x|x*x).sum::<f64>()+0.001;
        let mut back=vec![0.;self.width];
        if !self.output.contains_key(target){
            if let Some(before)=before_output.as_deref_mut(){before.insert(target.to_owned(),None);}
            self.output.insert(target.to_owned(),vec![0;self.width]);
        }
        // Project current scores onto the target floor and the classifier's
        // separation constraints. A rival that is already separated does not
        // receive a negative gradient just because its score is positive.
        // Leave headroom for rounding both rows after the fixed-input update.
        let margin=MIN_MARGIN+(1.0+h.iter().map(|x|x.abs()).sum::<f64>())/SCALE;
        let mut target_score=0.0_f64;
        let mut barriers=Vec::new();
        let scores=self.output.iter().map(|(label,row)|{
            let score=Self::score(row,&h);
            if label==target{target_score=score;}else{barriers.push(score+margin);}
            score
        }).collect::<Vec<_>>();
        // For a fixed target score z, each rival's closest feasible score is
        // min(old, z - margin). The least-squares target is the mean of its
        // old score and the active rival barriers, clamped to the target floor.
        let mut projected=target_score.max(1.0);
        barriers.retain(|barrier|*barrier>projected);
        barriers.sort_unstable_by(|a,b|b.total_cmp(a));
        let mut sum=target_score;
        for (index,barrier) in barriers.into_iter().enumerate(){
            if barrier<=projected{break;}
            sum+=barrier;
            projected=(sum/(index as f64+2.0)).max(1.0);
        }
        let rival_ceiling=projected-margin;
        for ((label,row),score) in self.output.iter_mut().zip(scores){
            let residual=if label==target{projected-score}else{(rival_ceiling-score).min(0.0)};
            if residual==0.0{continue;}
            if let Some(before)=before_output.as_deref_mut(){before.entry(label.clone()).or_insert_with(||Some(row.clone()));}
            for j in 0..self.width{
                // Both derivatives must refer to the network that produced score.
                let weight=scalar(row[j]);
                back[j]+=residual*weight*(1.-h[j]*h[j]);
                row[j]=quantize(weight+residual*h[j]/norm);
            }
        }
        if back.iter().all(|&x|x==0.0){
            // The fitted output weights still depend on this form's newly
            // acquired coordinates, even if no hidden derivative is needed.
            for key in keys{
                if !self.embeddings.contains_key(key){
                    let row=init(key,self.width);self.embeddings.insert(key.clone(),row);
                }
            }
            return;
        }
        let rate=0.12/(extent as f64).sqrt();
        let mut multiplicity=BTreeMap::<&str,usize>::new();
        for key in keys{*multiplicity.entry(key.as_str()).or_default()+=1;}
        let mut protected=Vec::new();
        for (key,count) in multiplicity{
            let step=rate*count as f64;
            if let Some(row)=self.embeddings.get_mut(key){
                if local_first{protected.push((key,step));}
                else{Self::move_embedding(row,&back,step);}
            }else{
                let mut row=init(key,self.width);
                Self::move_embedding(&mut row,&back,step);
                self.embeddings.insert(key.to_owned(),row);
            }
        }
        // Keep earlier hidden features intact when the output correction and
        // new local coordinates already meet the real recognition gates.
        // Widen on an actual fit error, never on a synthetic transfer result.
        if !protected.is_empty()&&!self.fit_features(keys,target,self.projection(),extent).0{
            for (key,step) in protected{
                if let Some(row)=self.embeddings.get_mut(key){Self::move_embedding(row,&back,step);}
            }
        }
    }
    fn move_embedding(row:&mut Row,back:&[f64],rate:f64){
        // Repeated subwords contribute multiplicity to the derivative, not
        // multiple separately rounded parameter writes.
        for (weight,&gradient) in row.iter_mut().zip(back){
            *weight=quantize(scalar(*weight)+rate*gradient);
        }
    }
}

#[derive(Clone,Serialize,Deserialize,Debug)]
struct Observation{
    form:String,label:String,source:String,
    #[serde(default,skip_serializing_if="Option::is_none")]
    attested_revision:Option<String>,
}
impl Observation{
    fn probe(&self)->String{
        let w=&self.form;
        if let Some(b)=w.strip_suffix("ies"){format!("{b}y")}
        else if let Some(b)=w.strip_suffix('s').filter(|_|!w.ends_with("ss")){b.into()}
        else if let Some(b)=w.strip_suffix('y'){format!("{b}ies")}
        else{format!("{w}s")}
    }
}
#[derive(Clone,Default,Serialize,Deserialize,Debug)]
struct Revision{net:Network,replay:Vec<Observation>}
impl Revision{
    fn prediction(&self,word:&str)->Option<(&str,i32)>{
        let (label,margin)=self.net.predict(word)?;
        let stem=inflectional_stem(word);let mut contrast=false;
        for row in &self.replay{
            if row.label!=label{continue;}
            let learned=inflectional_stem(&row.form);
            if learned==stem{return Some((label,margin));}
            contrast|=distinct_polarity_family(&stem,&learned);
        }
        (!contrast).then_some((label,margin))
    }
    fn record(&mut self,observation:Observation){
        // A generated inflection is not testimony about a different surface.
        // Only a new attribution for the same form supersedes an observation.
        self.replay.retain(|row|row.form!=observation.form);
        self.replay.push(observation);
    }

    fn genuine_holdouts(&self,basis:&Network)->BTreeSet<usize>{
        let fit_sources=self.replay.iter().filter(|row|row.attested_revision.is_none())
            .map(|row|row.source.as_str()).collect::<BTreeSet<_>>();
        self.replay.iter().enumerate().filter_map(|(i,row)|
            (row.attested_revision.is_some()&&!fit_sources.contains(row.source.as_str())
                &&!basis.embeddings.contains_key(&feature_id(row.form.as_bytes()).to_string())).then_some(i)
        ).collect()
    }
    fn probe_schedule(&self,genuine:&BTreeSet<usize>)->Vec<Option<String>>{
        let witnessed=genuine.iter().map(|&i|self.replay[i].label.as_str()).collect::<BTreeSet<_>>();
        let observed=self.replay.iter().map(|row|row.form.as_str()).collect::<BTreeSet<_>>();
        let generated=self.replay.iter().enumerate().map(|(i,row)|
            (row.attested_revision.is_none()&&!genuine.contains(&i)&&!witnessed.contains(row.label.as_str()))
                .then(||row.probe()))
            .collect::<Vec<_>>();
        let mut labels=BTreeMap::<&str,Option<&str>>::new();
        for (row,form) in self.replay.iter().zip(&generated){
            let Some(form)=form else{continue;};
            // A fit form cannot count as transfer evidence, and incompatible
            // generated labels cannot veto separately attested meanings.
            if observed.contains(form.as_str()){continue;}
            let label=labels.entry(form.as_str()).or_insert(Some(row.label.as_str()));
            if *label!=Some(row.label.as_str()){*label=None;}
        }
        let mut scheduled=BTreeSet::new();
        generated.iter().map(|form|{
            let form=form.as_ref()?;
            (labels.get(form.as_str()).is_some_and(Option::is_some)&&scheduled.insert(form.as_str()))
                .then(||form.clone())
        }).collect()
    }
}
#[derive(Clone,Serialize,Deserialize,Debug)]
struct ContradictedPrediction{
    revision:String,predicate:String,margin8192:i32,
}
#[derive(Clone,Serialize,Deserialize,Debug)]
struct UnresolvedCorrection{
    expected:String,source:String,
    #[serde(default,skip_serializing_if="Option::is_none")]
    contradicted:Option<ContradictedPrediction>,
}
#[derive(Clone,Serialize,Deserialize,Debug)]
struct RejectedFit{
    input:String,source:String,receipt:Value,
}
// The last-known-good state includes the evidence masks, not just weights.
// Own only entries removed by promotion; entries untouched by promotion stay
// in the live maps. Feedback received after promotion has priority on undo.
#[derive(Clone,Default,Serialize,Deserialize,Debug)]
struct RollbackEvidence{
    deferred:BTreeMap<String,Observation>,
    corrections:BTreeMap<String,UnresolvedCorrection>,
    rejected:BTreeMap<String,RejectedFit>,
    later_feedback:BTreeMap<String,Observation>,
}
#[derive(Clone,Default,Serialize,Deserialize,Debug)]
#[serde(default)]
pub(super) struct Learning{
    active:Revision,
    previous:Option<Revision>,
    // Learned turn semantics share the authenticated per-conversation
    // context, revocation path and native checkpoint with lexical learning.
    #[serde(default,skip_serializing_if="super::context_model::ContextModel::is_empty")]
    pub(super) contextual:super::context_model::ContextModel,
    #[serde(default,skip_serializing_if="super::paraphrase_feedback::Feedback::is_empty")]
    pub(super) paraphrase:super::paraphrase_feedback::Feedback,
    #[serde(default,rename="sourceSemantic",skip_serializing_if="super::joint_meaning::Feedback::is_empty")]
    pub(super) source_semantic:super::joint_meaning::Feedback,
    #[serde(default,skip_serializing_if="Option::is_none")]
    rollback_evidence:Option<RollbackEvidence>,
    // Only explicit feedback with a fitted form may wait for more evidence.
    // These are observations, not active parameters or predictions.
    #[serde(default,skip_serializing_if="BTreeMap::is_empty")]
    deferred:BTreeMap<String,Observation>,
    #[serde(default,skip_serializing_if="BTreeMap::is_empty")]
    corrections:BTreeMap<String,UnresolvedCorrection>,
    #[serde(default,skip_serializing_if="BTreeMap::is_empty")]
    rejected:BTreeMap<String,RejectedFit>,
    #[serde(default)] pub(super) receipt:Value,
}
#[derive(Serialize,Deserialize,Debug)]
struct Trial{
    candidate:Revision, explicit:bool, cursor:usize, assessing:bool, passed:bool,
    #[serde(default)] errors:usize,
    #[serde(default)] preceding_errors:Option<usize>,
    #[serde(default)] rehearsals:usize,
    // Optional on old checkpoints: an incomplete legacy assessment must not
    // declare a plateau using a loss measured over only part of its fit set.
    #[serde(default)] fit_deficit:Option<u64>,
    #[serde(default)] preceding_deficit:Option<u64>,
    // Stored with the cursor, never recomputed between slices of an assessment.
    #[serde(default)] probes:Option<Vec<Option<String>>>,
    #[serde(default,skip_serializing_if="Vec::is_empty")]
    deferred_forms:Vec<String>,
    // Old checkpoints can finish with their existing projection. New trials
    // verify the stricter projection in the same resumable assessment pass.
    #[serde(default,skip_serializing_if="Option::is_none")]
    evidence_only_passed:Option<bool>,
    #[serde(default)] fit_protocol:u16,
    #[serde(default)] genuine_holdouts:BTreeSet<usize>,
    #[serde(default)] control_failures:usize,
    // Source-separated deferred forms which the serving parameters never
    // fitted. Values are correctness under the pre-update serving predictor.
    #[serde(default,skip_serializing_if="BTreeMap::is_empty")]
    transfer_control_baseline:BTreeMap<usize,bool>,
    #[serde(default,skip_serializing_if="disabled")]
    shared_first:bool,
    #[serde(default,skip_serializing_if="disabled")]
    shared_fit_attempted:bool,
    #[serde(default,skip_serializing_if="disabled")]
    shared_fit_reverted:bool,
    // Resumed legacy candidates may be assessed, but their failed fits
    // are not memoized as if freshly run under the current optimizer.
    #[serde(default,skip_serializing_if="disabled")]
    may_memoize_fit:bool,
    #[serde(default,skip_serializing_if="Option::is_none")]
    capacity_baseline:Option<(usize,u64)>,
    #[serde(default,skip_serializing_if="Option::is_none")]
    pending_width:Option<usize>,
    #[serde(default,skip_serializing_if="is_zero")]
    capacity_growths:usize,
}
fn is_zero(v:&usize)->bool{*v==0}
impl Learning{
    pub(super) fn predict(&self,word:&str)->Option<(&str,i32)>{
        let prediction=self.active.prediction(word)?;
        // An unresolved owner correction cannot supply a prediction. It can
        // invalidate a conflicting result until serving parameters learn it.
        if self.corrections.get(word).is_some_and(|c|c.expected!=prediction.0){return None;}
        Some(prediction)
    }
    pub(super) fn sources(&self)->impl Iterator<Item=String>+'_{
        self.previous.iter().chain(std::iter::once(&self.active)).flat_map(|r|r.replay.iter())
            .chain(self.deferred.values()).map(|o|o.source.clone())
            .chain(self.corrections.values().map(|c|c.source.clone()))
            .chain(self.rejected.values().map(|fit|fit.source.clone()))
            .chain(self.contextual.sources())
            .chain(self.paraphrase.sources())
            .chain(self.source_semantic.sources())
            .chain(self.rollback_evidence.iter().flat_map(|undo|
                undo.deferred.values().chain(undo.later_feedback.values()).map(|o|o.source.clone())
                .chain(undo.corrections.values().map(|c|c.source.clone()))
                .chain(undo.rejected.values().map(|fit|fit.source.clone()))))
    }
    fn fit_input(&self,replay:&[Observation],genuine:&BTreeSet<usize>)->Result<String,String>{
        // Source IDs are tracked separately as provenance. Changing only the
        // attribution of the same form/label does not change a fit. Changed
        // form order, attestation status or parameters do.
        let rows=replay.iter().map(|row|{
            (row.form.as_str(),row.label.as_str(),row.attested_revision.is_some())
        }).collect::<Vec<_>>();
        digest("control.local.fit.input",&json!({"protocol":FIT_PROTOCOL,"parameters":self.active.net,"replay":rows,"heldOutControls":genuine}))
    }
    fn retain_unresolved_correction(&mut self,sample:&Observation)->Result<(),String>{
        let prior=self.active.prediction(&sample.form).map(|(label,margin)|(label.to_owned(),margin));
        if prior.as_ref().is_some_and(|(label,_)|label==&sample.label){
            self.corrections.remove(&sample.form);
            return Ok(());
        }
        // If serving already abstained, no new wrong prediction needs to be
        // masked. Keep a preexisting conflict pending under the latest evidence.
        if prior.is_none()&&!self.corrections.contains_key(&sample.form){return Ok(());}
        let contradicted=if let Some((predicate,margin8192))=prior{
            let revision=digest("control.local.parameters",&encode(&self.active.net)?)?;
            Some(ContradictedPrediction{revision,predicate,margin8192})
        }else{None};
        self.corrections.insert(sample.form.clone(),UnresolvedCorrection{
            expected:sample.label.clone(),source:sample.source.clone(),contradicted,
        });
        Ok(())
    }
}
fn begin(s:&mut Interaction,form:&str,label:&str,explicit:bool)->Result<(),String>{
    let active=&s.learning.active;
    let mut observation=Observation{form:form.into(),label:label.into(),source:s.source.clone(),attested_revision:None};
    if explicit&&s.learning.previous.is_some(){
        let undo=s.learning.rollback_evidence.get_or_insert_with(RollbackEvidence::default);
        undo.deferred.remove(form);undo.corrections.remove(form);undo.rejected.remove(form);
        undo.later_feedback.insert(form.into(),observation.clone());
    }
    let corroborated=if explicit&&!s.learning.deferred.is_empty(){
        let known=active.replay.iter().map(|row|row.form.as_str()).collect::<BTreeSet<_>>();
        let counterpart=observation.probe();
        s.learning.deferred.values().filter(|row|
            row.form!=form&&row.label==label&&row.source!=observation.source&&
            (!known.contains(row.form.as_str())||s.learning.corrections.get(row.form.as_str())
                .is_some_and(|c|c.expected==row.label&&c.source==row.source))&&
            (row.form==counterpart||row.probe()==form))
            .cloned().collect::<Vec<_>>()
    }else{Vec::new()};
    if explicit&&corroborated.is_empty()
        &&active.replay.iter().any(|row|row.form==form&&row.label==label)
        &&active.prediction(form).is_some_and(|(p,_)|p==label){
        let pin=digest("control.local.parameters",&encode(&active.net)?)?;
        s.learning.corrections.remove(form);
        s.learning.deferred.remove(form);
        s.learning.rejected.remove(form);
        s.learning.receipt=json!({"state":"already-confirmed","revision":pin,
            "source":s.source,"explicitCorrection":true,"parametersUpdated":false});
        s.pending=None;
        return conclude_explicit(s,&observation,&pin);
    }
    // Score the authentic, not-yet-trained form against the serving
    // parameters before mutating a candidate. Honest confirmation of an
    // existing generalization adds real evidence without repeating fitting.
    if explicit&&corroborated.is_empty()&&active.net.evidence_only
        &&!s.learning.deferred.contains_key(form)
        &&!active.replay.iter().any(|row|row.form==form||row.source==observation.source)
        &&!active.net.embeddings.contains_key(&feature_id(form.as_bytes()).to_string())
        &&active.prediction(form).is_some_and(|(p,_)|p==label){
        let pin=digest("control.local.parameters",&encode(&active.net)?)?;
        observation.attested_revision=Some(pin.clone());
        s.learning.active.record(observation.clone());
        s.learning.corrections.remove(form);
        s.learning.rejected.clear();
        s.learning.receipt=json!({"state":"attested","revision":pin,"source":s.source,
            "explicitCorrection":true,"parametersUpdated":false,
            "observedHeldOutPrediction":true,"independentGeneralizationQualified":false});
        s.pending=None;
        return conclude_explicit(s,&observation,&pin);
    }
    let mut candidate=active.clone();
    let deferred_forms=corroborated.iter().map(|row|row.form.clone()).collect();
    // An owner-authorized form that was deferred after a rejected trial is
    // not part of the serving fit. When a distinct source later teaches a
    // related form, reserve the deferred example instead of fitting both.
    // Pin eligibility and the actual baseline before any candidate update.
    let baseline_by_form={
        let mut source_counts=BTreeMap::<&str,usize>::new();
        for row in &corroborated{*source_counts.entry(row.source.as_str()).or_default()+=1;}
        let active_sources=active.replay.iter().map(|row|row.source.as_str()).collect::<BTreeSet<_>>();
        let active_forms=active.replay.iter().map(|row|row.form.as_str()).collect::<BTreeSet<_>>();
        let mut baseline_by_form=BTreeMap::new();
        for row in &corroborated{
            if source_counts.get(row.source.as_str())==Some(&1)&&!active_sources.contains(row.source.as_str())
                &&!active_forms.contains(row.form.as_str())
                &&!active.net.embeddings.contains_key(&feature_id(row.form.as_bytes()).to_string()){
                baseline_by_form.insert(row.form.clone(),
                    s.learning.predict(&row.form).is_some_and(|(label,_)|label==row.label));
            }
        }
        baseline_by_form
    };
    for row in corroborated{candidate.record(row);}
    candidate.record(observation.clone());
    let transfer_control_baseline=candidate.replay.iter().enumerate().filter_map(|(i,row)|
        baseline_by_form.get(row.form.as_str()).map(|&correct|(i,correct))).collect::<BTreeMap<_,_>>();
    let mut genuine_holdouts=candidate.genuine_holdouts(&active.net);
    genuine_holdouts.extend(transfer_control_baseline.keys().copied());
    if explicit{
        if let Some(rejected)=s.learning.rejected.get(form){
            if rejected.input==s.learning.fit_input(&candidate.replay,&genuine_holdouts)?{
                let mut receipt=rejected.receipt.clone();
                s.learning.retain_unresolved_correction(&observation)?;
                receipt["reusedFitRejection"]=json!(true);
                receipt["feedbackSource"]=json!(s.source);
                receipt["unresolvedCorrection"]=json!(s.learning.corrections.get(form));
                s.learning.receipt=receipt;
                s.pending=None;
                reject(s,"learning-assessment",s.learning.receipt.clone());
                return Ok(());
            }
        }
    }
    if candidate.net.output.is_empty(){candidate.net.evidence_only=true;}
    let evidence_only_passed=(!candidate.net.evidence_only).then_some(true);
    let probes=Some(candidate.probe_schedule(&genuine_holdouts));
    let shared_first={
        let keys=features(form);
        let (exact,stem_features)=keys.split_last().ok_or("E_STATE: missing lexical features")?;
        // An identical stem with a different demonstrated label cannot
        // disambiguate by shared representation. Check fitting evidence
        // only; consulting a transfer/attested row here would leak labels.
        !stem_features.is_empty()&&!stem_features.contains(exact)&&
            !active.replay.iter().any(|row|row.form==form)&&
            !candidate.replay.iter().enumerate().any(|(i,row)|
                row.attested_revision.is_none()&&!genuine_holdouts.contains(&i)&&row.label!=label&&
                    features(&row.form).split_last().is_some_and(|(_,features)|features==stem_features))
    };
    s.pending=Some(encode(&Trial{candidate,explicit,cursor:0,assessing:false,passed:true,errors:0,preceding_errors:None,rehearsals:0,fit_deficit:Some(0),preceding_deficit:None,probes,deferred_forms,evidence_only_passed,fit_protocol:FIT_PROTOCOL,genuine_holdouts,control_failures:0,transfer_control_baseline,shared_first,shared_fit_attempted:false,shared_fit_reverted:false,may_memoize_fit:true,capacity_baseline:None,pending_width:None,capacity_growths:0})?);
    s.phase="adapt".into();s.blocker=Value::Null;
    Ok(())
}

pub(super) fn instruction(s:&mut Interaction)->Result<bool,String>{
    let lower=s.text.trim().trim_end_matches(['.','!']).to_lowercase();
    let tokens=lower.split_whitespace().collect::<Vec<_>>();
    if let Some(form)=s.discourse["unresolvedRelation"]["form"].as_str().map(str::to_owned){
        let response=match tokens.as_slice(){
            [word]|["i","meant",word]|["i","mean",word]|["it","means",word]|["to",word]=>dialogue::relation(word),
            _=>None,
        };
        if let Some(relation)=response{
            s.meaning=json!({"act":"teach-relation","form":form,"predicate":relation});
            begin(s,&form,relation,true)?;
            return Ok(true);
        }
    }
    match tokens.as_slice(){
        ["by",form,"i","mean",label]|[form,"means",label]|["when","i","say",form,"i","mean",label]=>{
            let Some(relation)=dialogue::relation(label)else{return Ok(false);};
            let form=form.trim_matches([',','"','\'']);
            if !form.chars().all(char::is_alphabetic)||form.is_empty()||dialogue::relation(form).is_some(){return Ok(false);}
            s.meaning=json!({"act":"teach-relation","form":form,"predicate":relation});
            begin(s,form,relation,true)?;
        },
        ["undo"|"rollback","learning"]|["undo"|"revert","the","last","learning","update"]=>{
            let Some(previous)=s.learning.previous.take()else{reject(s,"no-learning-predecessor",Value::Null);return Ok(true);};
            s.learning.active=previous;
            let pin=digest("control.local.parameters",&encode(&s.learning.active.net)?)?;
            if let Some(undo)=s.learning.rollback_evidence.take(){
                for (key,row) in undo.deferred{s.learning.deferred.entry(key).or_insert(row);}
                for (key,row) in undo.corrections{s.learning.corrections.entry(key).or_insert(row);}
                // A failed-fit memo is still gated by the full fit input.
                for (key,row) in undo.rejected{s.learning.rejected.entry(key).or_insert(row);}
                // Roll back parameters, not the owner's subsequent feedback.
                // Recheck the restored predictor rather than reviving a margin
                // measured against the discarded network. Never fit on undo.
                for (form,row) in undo.later_feedback{
                    let predicted=s.learning.active.prediction(&form);
                    if predicted.is_some_and(|(label,_)|label==row.label){
                        s.learning.corrections.remove(&form);
                    }else{
                        let contradicted=predicted.map(|(label,margin8192)|ContradictedPrediction{
                            revision:pin.clone(),predicate:label.to_owned(),margin8192,
                        });
                        s.learning.corrections.insert(form,UnresolvedCorrection{
                            expected:row.label,source:row.source,contradicted,
                        });
                    }
                }
            }
            s.learning.receipt=json!({"state":"rolled-back","revision":pin});
            s.meaning=json!({"act":"rollback-learning"});
            s.answers=json!({"status":"learning-updated","revision":pin});
            s.responses.push(json!({"text":format!("Restored {} learned relation forms.",s.learning.active.replay.len())}));
            s.phase="done".into();
        },
        _=>return Ok(false)
    }
    Ok(true)
}

// Automatic supervision requires a proved answer and an independently
// recognized lexical form. Never use a prediction as its own target.
pub(super) fn observe(s:&mut Interaction)->Result<(),String>{
    s.phase="done".into();
    if s.meaning.get("lexicalCorrection").is_some()||s.language!="en"||s.answers["closureComplete"]!=true||!matches!(s.answers["status"].as_str(),Some("supported"|"refuted"))||
        s.meaning["atoms"].as_array().is_none_or(|a|a.len()!=1){return Ok(());}
    let Some(label)=s.meaning["atoms"][0]["predicate"].as_str().map(str::to_owned)else{return Ok(());};
    if matches!(label.as_str(),"be"|"have"){return Ok(());}
    let text=s.text.trim().trim_end_matches(['.','?','!']).to_lowercase();
    let mut matches=text.split_whitespace().filter(|w|dialogue::relation(w)==Some(label.as_str()));
    let Some(form)=matches.next()else{return Ok(());};
    if matches.next().is_some()||s.learning.predict(form).is_some_and(|(p,_)|p==label){return Ok(());}
    begin(s,form,&label,false)
}

// Training, replay and assessment share the workspace's renewable grant.
// The serving network changes only after every retained form and every
// distinct, compatible transfer probe pass. A failed trial leaves it untouched.
pub(super) fn advance(s:&mut Interaction,grant:&Value,cancel:&AtomicBool)->Result<(),String>{
    let mut trial:Trial=decode(s.pending.as_ref().ok_or("E_STATE: missing learning cursor")?,"learning cursor")?;
    // Inspect the old cursor before any replay/probe migration can reset it.
    // Once a reserved row was reachable in a fitting pass, the absence of an
    // exact embedding is not used as proof that shared weights are clean.
    let old_fit_reached_control=trial.fit_protocol<2&&trial.candidate.replay.iter()
        .enumerate().any(|(i,row)|row.attested_revision.is_some()&&
            (trial.assessing||trial.rehearsals>0||i<trial.cursor));
    // V4 could suspend after a failed shared update and before exact
    // fallback, with the failed update still in the candidate. Only that
    // partial trial needs rebasing so V5 can rebuild it transactionally.
    let old_failed_shared_pending=trial.fit_protocol==4&&trial.shared_fit_attempted
        &&!trial.assessing&&trial.rehearsals==0&&trial.cursor.checked_add(1)==Some(trial.candidate.replay.len());
    if trial.probes.is_none(){
        // Older trials could drop observations when a generated probe matched
        // the correction. Restore that evidence without discarding parameters
        // already trained. A partial assessment under the old schedule cannot
        // be used for activation.
        let observation=trial.candidate.replay.pop().ok_or("E_STATE: missing learning observation")?;
        trial.candidate.replay=s.learning.active.replay.clone();
        trial.candidate.record(observation);
        trial.probes=Some(trial.candidate.probe_schedule(&BTreeSet::new()));
        trial.cursor=0;trial.assessing=false;trial.passed=true;
        trial.errors=0;trial.preceding_errors=None;
        trial.fit_deficit=Some(0);trial.preceding_deficit=None;
    }
    if trial.fit_protocol!=FIT_PROTOCOL{
        let mut genuine=trial.candidate.genuine_holdouts(&s.learning.active.net);
        genuine.extend(trial.transfer_control_baseline.keys().copied());
        // Only a first fitting pass strictly before every protected row can
        // establish that an old in-flight candidate did not fit those rows.
        // Rebase that one candidate on serving parameters, not the app state.
        if old_fit_reached_control||old_failed_shared_pending{
            trial.candidate.net=s.learning.active.net.clone();
            trial.cursor=0;trial.assessing=false;trial.rehearsals=0;
            trial.shared_fit_attempted=false;trial.shared_fit_reverted=false;
        }else if trial.assessing{trial.cursor=0;}
        if trial.candidate.net.output.is_empty(){trial.candidate.net.evidence_only=true;}
        trial.evidence_only_passed=(!trial.candidate.net.evidence_only).then_some(true);
        trial.probes=Some(trial.candidate.probe_schedule(&genuine));
        trial.genuine_holdouts=genuine;trial.control_failures=0;
        trial.passed=true;trial.errors=0;trial.preceding_errors=None;
        trial.fit_deficit=Some(0);trial.preceding_deficit=None;
        trial.fit_protocol=FIT_PROTOCOL;
    }
    if !trial.candidate.net.valid_width()||!s.learning.active.net.valid_width(){return Err("E_STATE: inconsistent stored predicate parameter dimensions".into());}
    let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);
    let retained=(serde_json::to_vec(s).map_err(|e|e.to_string())?.len() as u64).saturating_mul(8);
    if let Some(width)=trial.pending_width{
        let rows=trial.candidate.net.embeddings.len().saturating_add(trial.candidate.net.output.len()) as u64;
        let need=retained.saturating_add(rows.saturating_add(8).saturating_mul(width as u64).saturating_mul(16));
        if need>memory{
            s.blocker=json!({"kind":"memory","minimumMemoryBytes":need,"reason":"predicate-capacity-growth"});
            s.pending=Some(encode(&trial)?);return Ok(());
        }
        match trial.candidate.net.grown(width,cancel){
            Ok(net)=>trial.candidate.net=net,
            Err(e) if e.starts_with("E_CANCELLED:")=>{s.blocker=json!({"kind":"interrupted"});s.pending=Some(encode(&trial)?);return Ok(());},
            Err(e)=>return Err(e),
        }
        trial.pending_width=None;trial.capacity_growths+=1;
        trial.cursor=0;trial.assessing=false;trial.passed=true;
        trial.errors=0;trial.control_failures=0;trial.fit_deficit=Some(0);
        trial.preceding_errors=None;trial.preceding_deficit=None;trial.rehearsals+=1;
        if trial.evidence_only_passed.is_some(){trial.evidence_only_passed=Some(true);}
        // Capacity growth owns its own renewable quantum. Resume fitting
        // only after the expanded candidate has been checkpointed.
        s.blocker=Value::Null;
        experience(s,"learning.capacity-growth",1,None,json!({"candidateWidth":width}));
        s.pending=Some(encode(&trial)?);return Ok(());
    }
    let working=retained.saturating_add((trial.candidate.net.width as u64).saturating_mul(64));
    if working>memory{
        s.blocker=json!({"kind":"memory","minimumMemoryBytes":working,"reason":"predicate-parameter-workspace"});
        s.pending=Some(encode(&trial)?);return Ok(());
    }
    s.blocker=Value::Null;
    let count=trial.candidate.replay.len();
    let probes=trial.probes.as_ref().ok_or("E_STATE: missing learning qualification schedule")?;
    if count==0||trial.cursor>=count||probes.len()!=count||trial.transfer_control_baseline.keys()
        .any(|&i|i>=count-1||!trial.genuine_holdouts.contains(&i)){
        return Err("E_STATE: invalid learning cursor".into());
    }
    let mut used=0;
    while used<grant["work"].as_u64().unwrap_or(1){
        if cancel.load(Ordering::Acquire){s.blocker=json!({"kind":"interrupted"});break;}
        let sample=&trial.candidate.replay[trial.cursor];
        let net=&mut trial.candidate.net;
        let held_out=sample.attested_revision.is_some()||trial.transfer_control_baseline.contains_key(&trial.cursor);
        if trial.assessing{
            let (correct,deficit)=if held_out{
                (net.predict(&sample.form).is_some_and(|(p,_)|p==sample.label),0)
            }else{net.fit_status(&sample.form,&sample.label)};
            let transfer=probes[trial.cursor].as_deref().is_none_or(|form|
                net.predict(form).is_some_and(|(p,_)|p==sample.label));
            if !correct{
                if held_out{trial.control_failures+=1;}
                else{
                    trial.errors+=1;
                    if let Some(total)=trial.fit_deficit.as_mut(){
                        *total=(*total).saturating_add(deficit);
                    }
                }
            }
            trial.passed&=correct&&transfer;
            if trial.evidence_only_passed==Some(true){
                let acquired_fit=net.fit_status_with(&sample.form,&sample.label,Projection::Acquired).0;
                let acquired_transfer=probes[trial.cursor].as_deref().is_none_or(|form|
                    net.predict_with(form,Projection::Acquired).is_some_and(|(p,_)|p==sample.label));
                trial.evidence_only_passed=Some(acquired_fit&&acquired_transfer);
            }
        }else if !held_out{
            let correct=net.fit_status(&sample.form,&sample.label).0;
            if !correct||trial.cursor+1==count&&trial.rehearsals==0{
                // Neither synthetic checks nor actual reserved controls
                // become optimization targets, even on regression.
                let share=trial.shared_first&&!trial.shared_fit_attempted&&trial.cursor+1==count&&trial.rehearsals==0;
                let shared_fit_passed=net.update(&sample.form,&sample.label,trial.rehearsals==0,share);
                if share{
                    trial.shared_fit_attempted=true;
                    // A reverted fit leaves the same cursor ready for the
                    // separately metered and resumable exact-form update.
                    if !shared_fit_passed{trial.shared_fit_reverted=true;used+=1;continue;}
                }
            }
        }
        trial.cursor+=1;used+=1;
        if trial.cursor==count{
            if trial.assessing{
                // Stop when original fit forms no longer improve, not merely
                // because the number of incorrect labels is unchanged. The
                // compared pair is discrete, nonnegative and strictly decreasing.
                // Neither synthetic probe outcomes nor probe margins drive updates.
                let stalled=trial.preceding_errors.is_some_and(|prior|{
                    trial.errors>prior||(trial.errors==prior&&trial.fit_deficit.zip(trial.preceding_deficit)
                        .is_some_and(|(now,before)|now>=before))
                });
                if trial.evidence_only_passed==Some(true)||trial.errors==0{break;}
                if stalled{
                    // Expand only from an actual fitting plateau, not
                    // independent or synthetic transfer failures. Another
                    // expansion is warranted only if the previous larger
                    // representation genuinely improved fitting evidence.
                    let fit=(trial.errors,trial.fit_deficit.unwrap_or(u64::MAX));
                    if trial.capacity_baseline.is_none_or(|prior|fit<prior){
                        let width=trial.candidate.net.width.checked_mul(2).ok_or("E_RESOURCE: native predicate width address space")?;
                        trial.capacity_baseline=Some(fit);trial.pending_width=Some(width);
                    }
                    break;
                }
                trial.preceding_errors=Some(trial.errors);trial.preceding_deficit=trial.fit_deficit;
                trial.errors=0;trial.control_failures=0;trial.fit_deficit=Some(0);trial.rehearsals+=1;
                trial.passed=true;trial.cursor=0;trial.assessing=false;
                if trial.evidence_only_passed.is_some(){trial.evidence_only_passed=Some(true);}
            }else{trial.cursor=0;trial.assessing=true;}
        }
    }
    experience(s,"learning.adaptation",used,None,Value::Null);
    if trial.pending_width.is_some()||trial.cursor!=count{s.pending=Some(encode(&trial)?);return Ok(());}
    let sample=trial.candidate.replay.last().unwrap().clone();
    if trial.evidence_only_passed==Some(true){
        // Upgrade only after every retained form and compatible transfer
        // check passed under the same projection that will serve the model.
        trial.candidate.net.evidence_only=true;
        trial.passed=true;
        trial.errors=0;trial.control_failures=0;trial.fit_deficit=Some(0);
    }
    let pin=digest("control.local.parameters",&encode(&trial.candidate.net)?)?;
    if trial.passed{
        // Future revisions preserve these as controls. They were checked only
        // after fitting and never contributed fit loss, gradients or retries.
        for &i in trial.transfer_control_baseline.keys(){
            trial.candidate.replay[i].attested_revision=Some(pin.clone());
        }
        let mut undo=RollbackEvidence::default();
        for form in std::iter::once(&sample.form).chain(trial.deferred_forms.iter()){
            if let Some(row)=s.learning.deferred.remove(form){undo.deferred.insert(form.clone(),row);}
            if trial.explicit{
                if let Some(row)=s.learning.corrections.remove(form){undo.corrections.insert(form.clone(),row);}
            }
        }
        undo.rejected=std::mem::take(&mut s.learning.rejected);
        s.learning.rollback_evidence=Some(undo);
    }else if trial.explicit{
        s.learning.retain_unresolved_correction(&sample)?;
        // A transfer rejection does not revoke the owner's demonstrated form.
        // Keep only its attributed evidence for a later related observation;
        // never publish the failed parameter candidate into serving state.
        if trial.errors==0{s.learning.deferred.insert(sample.form.clone(),sample.clone());}
        else{s.learning.deferred.remove(&sample.form);}
    }
    s.learning.receipt=json!({"state":if trial.passed{"activated"}else{"retained-prior"},
        "candidateRevision":pin,"rehearsals":trial.rehearsals,"checkedForms":count,
        "servingWidthBefore":s.learning.active.net.width,"candidateWidth":trial.candidate.net.width,"fitDrivenCapacityGrowths":trial.capacity_growths,"inflectionProbes":probes.iter().flatten().count(),"source":s.source,
        "fitErrors":trial.errors,"fitDeficit8192":trial.fit_deficit,
        "distinctSourceHeldOutForms":trial.genuine_holdouts.len(),
        "attestedControlFailures":trial.control_failures,
        "sharedSubwordFitAttempted":trial.shared_fit_attempted,
        "sharedSubwordFitReverted":trial.shared_fit_reverted,
        "deferredFormsReservedForTransfer":trial.transfer_control_baseline.len(),
        "correctBeforeOnReservedDeferredForms":trial.transfer_control_baseline.values().filter(|&&correct|correct).count(),
        "newlyCorrectOnReservedDeferredForms":if trial.passed{
            trial.transfer_control_baseline.values().filter(|&&correct|!correct).count()
        }else{0},
        "corroboratingPriorForms":trial.deferred_forms.len(),
        "candidateUsesAcquiredFeaturesOnly":trial.candidate.net.evidence_only,
        "unresolvedCorrection":s.learning.corrections.get(&sample.form),
        "awaitingMoreEvidence":!trial.passed&&trial.explicit&&trial.errors==0,
        "explicitCorrection":trial.explicit,"independentGeneralizationQualified":false});
    s.pending=None;
    if trial.passed{
        s.learning.previous=Some(std::mem::replace(&mut s.learning.active,trial.candidate));
    }else if trial.explicit&&trial.may_memoize_fit{
        let input=s.learning.fit_input(&trial.candidate.replay,&trial.genuine_holdouts)?;
        s.learning.rejected.insert(sample.form.clone(),RejectedFit{
            input,source:sample.source.clone(),receipt:s.learning.receipt.clone(),
        });
    }
    if trial.explicit{
        if !trial.passed{reject(s,"learning-assessment",s.learning.receipt.clone());return Ok(());}
        return conclude_explicit(s,&sample,&pin);
    }
    s.phase="done".into();Ok(())
}

fn conclude_explicit(s:&mut Interaction,sample:&Observation,pin:&str)->Result<(),String>{
    let gap=s.discourse.get("unresolvedRelation").filter(|g|g["form"]==sample.form).cloned();
    if let Some(gap)=gap{
        // Re-enter the actual semantic and proof path. A learning receipt
        // cannot stand in for the answer to the open question.
        let (label,margin)=s.learning.predict(&sample.form).ok_or("E_STATE: confirmed form not recognized")?;
        let atom=Atom{predicate:label.to_owned(),arguments:decode(&gap["arguments"],"pending question")?,
            negative:gap["negative"].as_bool().ok_or("E_TYPE: pending polarity")?};
        atom.validate(false)?;
        if let Some(d)=s.discourse.as_object_mut(){d.remove("unresolvedRelation");}
        s.meaning=json!({"act":"query","atoms":[atom],"composition":"relational-discourse/1",
            "lexicalCorrection":{"form":sample.form,"revision":pin,"margin8192":margin,
                "questionSource":gap["source"],"feedbackSource":s.source}});
        s.interpretations=json!([{"meaning":s.meaning}]);
        s.language="en".into();s.phase="interpret".into();return Ok(());
    }
    s.answers=json!({"status":"learning-updated","revision":pin});
    s.responses.push(json!({"text":format!("{} → {}",sample.form,sample.label)}));
    s.phase="done".into();Ok(())
}

#[cfg(test)]
mod capacity_tests{
    use super::*;
    #[test]
    fn exact_legacy_parameters_expand_without_changing_serving_predictions(){
        let mut network=Network::default();network.evidence_only=true;
        network.update("archive","retain",false,false);
        network.update("inspect","review",false,false);
        let before=network.predict("archive").map(|(label,margin)|(label.to_owned(),margin));
        let other=network.predict("inspect").map(|(label,margin)|(label.to_owned(),margin));
        let legacy=serde_json::to_value(&network).unwrap();
        assert!(legacy.get("width").is_none(),"default legacy digest must not change");
        let restored:Network=serde_json::from_value(legacy.clone()).unwrap();
        assert!(restored.valid_width());assert_eq!(serde_json::to_value(&restored).unwrap(),legacy);
        let expanded=restored.grown(96,&AtomicBool::new(false)).unwrap();
        assert_eq!(expanded.width,96);
        assert!(expanded.valid_width());
        assert_eq!(expanded.predict("archive").map(|(label,margin)|(label.to_owned(),margin)),before);
        assert_eq!(expanded.predict("inspect").map(|(label,margin)|(label.to_owned(),margin)),other);
        assert_eq!(expanded.output["retain"][..INITIAL_WIDTH],restored.output["retain"]);
        assert!(expanded.output["retain"][INITIAL_WIDTH..].iter().all(|v|*v==0));
        assert!(restored.grown(96,&AtomicBool::new(true)).is_err());
        let mut learned=expanded.clone();learned.update("organize","arrange",false,false);
        assert_eq!(learned.width,96);assert!(learned.valid_width());
        assert!(learned.output["arrange"][INITIAL_WIDTH..].iter().any(|v|*v!=0),"new capacity must participate in actual learning");
    }
    #[test]
    fn actual_fit_plateau_requests_capacity_and_preserves_prior_until_assessment(){
        let cancel=AtomicBool::new(false);
        let mut s=open(&json!({"text":"test source-authored relation correction","sourceId":"utterance:capacity-observation","language":"en"}),&cancel).unwrap();
        // One-dimensional positive-margin scoring can distinguish at most
        // two directional classes. A third separately observed relation
        // therefore provides a genuine representational fit obstacle.
        s.learning.active.net.width=1;s.learning.active.net.evidence_only=true;
        for (form,label,source) in [("archive","retain","owner/earlier-a"),("inspect","review","owner/earlier-b")]{
            s.learning.active.net.update(form,label,false,false);
            s.learning.active.record(Observation{form:form.into(),label:label.into(),source:source.into(),attested_revision:None});
        }
        let prior=serde_json::to_value(&s.learning.active.net).unwrap();
        begin(&mut s,"organize","arrange",true).unwrap();
        let grant=json!({"work":32,"memoryBytes":64<<20});
        let mut suspended_for_growth=false;let mut rounds=0;
        while s.phase=="adapt"{
            let trial:Trial=decode(s.pending.as_ref().unwrap(),"capacity regression cursor").unwrap();
            if trial.pending_width.is_some()&&!suspended_for_growth{
                let pin=serde_json::to_value(&trial.candidate.net).unwrap();
                let retained=(serde_json::to_vec(&s).unwrap().len() as u64)*8;
                advance(&mut s,&json!({"work":32,"memoryBytes":retained+1}),&cancel).unwrap();
                assert_eq!(s.blocker["kind"],"memory");
                let pending:Trial=decode(s.pending.as_ref().unwrap(),"renewable growth cursor").unwrap();
                assert_eq!(serde_json::to_value(&pending.candidate.net).unwrap(),pin);
                assert_eq!(serde_json::to_value(&s.learning.active.net).unwrap(),prior);
                suspended_for_growth=true;
            }
            advance(&mut s,&grant,&cancel).unwrap();rounds+=1;
            assert!(rounds<2000,"The finite fit-driven capacity experiment did not settle");
        }
        assert!(suspended_for_growth,"Actual observed fit plateau did not request new capacity");
        assert!(s.learning.receipt["candidateWidth"].as_u64().unwrap()>1&&s.learning.receipt["fitDrivenCapacityGrowths"].as_u64().unwrap()>0);
        if s.learning.receipt["state"]!="activated"{assert_eq!(serde_json::to_value(&s.learning.active.net).unwrap(),prior);}
        assert_eq!(s.learning.receipt["independentGeneralizationQualified"],false);
    }
}
