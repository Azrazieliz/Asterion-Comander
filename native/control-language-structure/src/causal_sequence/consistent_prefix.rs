//! A renewable causal carry under the *current* learned coefficients.
//! Reusing a hidden state computed before an optimizer step changes the
//! effective recurrent/attention model within an original source record.
//! Detached gradients remain truncated, but the forward input is replayed
//! from the exact earlier source token sequence under the current version.
use super::*;

/// Persistent evidence of the actual training execution profile. Earlier
/// coefficients and their prior assessments are retained, but do not
/// acquire this corrected forward-carry provenance by migration alone.
#[derive(Clone,Debug,Serialize,Deserialize)]
#[serde(rename_all="camelCase")]
pub(super) struct Evidence{
    first_consistent_update:u64,last_consistent_update:u64,
    supervised_current_weight_targets:u64,original_prefix_replay_tokens:u64,original_prefix_rebases:u64,
    #[serde(default,skip_serializing_if="zero_u64")]observed_context_targets:u64,
    #[serde(default,skip_serializing_if="zero_u64")]observed_context_derivative_targets:u64,
    #[serde(default,skip_serializing_if="zero_u64")]observed_context_reverse_steps:u64,
    #[serde(default,skip_serializing_if="zero_u64")]observed_context_role_derivative_targets:u64,
    #[serde(default,skip_serializing_if="zero_f64")]observed_context_loss:f64,
}
impl Evidence{
    pub(super) fn new(updates:u64)->Self{Self{first_consistent_update:updates,last_consistent_update:updates,supervised_current_weight_targets:0,original_prefix_replay_tokens:0,original_prefix_rebases:0,observed_context_targets:0,observed_context_derivative_targets:0,observed_context_reverse_steps:0,observed_context_role_derivative_targets:0,observed_context_loss:0.}}
    pub(super) fn valid(&self,updates:u64)->bool{self.first_consistent_update<=self.last_consistent_update&&self.last_consistent_update<=updates&&self.observed_context_derivative_targets<=self.observed_context_targets&&self.observed_context_loss.is_finite()&&self.observed_context_loss>=0.}
    pub(super) fn has_observed_context(&self)->bool{self.observed_context_derivative_targets>0&&self.observed_context_reverse_steps>0}
    pub(super) fn has_observed_role_context(&self)->bool{self.observed_context_role_derivative_targets>0&&self.observed_context_reverse_steps>0}
    pub(super) fn retain_observed_context(&mut self,targets:u64,derivatives:u64,reverse:u64,roles:u64,loss:f64){
        self.observed_context_targets=self.observed_context_targets.saturating_add(targets);
        self.observed_context_derivative_targets=self.observed_context_derivative_targets.saturating_add(derivatives);
        self.observed_context_reverse_steps=self.observed_context_reverse_steps.saturating_add(reverse);
        self.observed_context_role_derivative_targets=self.observed_context_role_derivative_targets.saturating_add(roles);
        self.observed_context_loss+=loss;
    }
    pub(super) fn retain(&mut self,updates:u64,targets:u64,replayed:u64,rebases:u64){
        self.last_consistent_update=updates;
        self.supervised_current_weight_targets=self.supervised_current_weight_targets.saturating_add(targets);
        self.original_prefix_replay_tokens=self.original_prefix_replay_tokens.saturating_add(replayed);
        self.original_prefix_rebases=self.original_prefix_rebases.saturating_add(rebases);
    }
}
pub(super) fn step_work(m:&Checkpoint)->u64{
    let d=m.config.width as u64;let l=m.config.depth as u64;
    l.saturating_mul(d.saturating_mul(d).saturating_mul(4).saturating_add(d.saturating_mul((if m.config.gated_memory{26}else{8})+if m.config.normalized_recurrent{12}else{0}))).saturating_add(d.saturating_mul(2)).max(1)
}
pub(super) fn append_state(m:&Checkpoint,cursor:&mut FitCursor,id:usize){
    cursor.recurrent_state=m.step(id,&cursor.recurrent_state);
    if m.config.attention_heads>0{if let Some(history)=cursor.attention_history.as_mut(){
        history.push(cursor.recurrent_state[m.config.depth-1].clone());
        let surplus=history.len().saturating_sub(m.config.context.saturating_sub(1));if surplus>0{history.drain(..surplus);}
    }}
}
pub(super) fn reset(m:&Checkpoint,cursor:&mut FitCursor){
    cursor.recurrent_state=m.initial();if let Some(history)=cursor.attention_history.as_mut(){history.clear();}
    cursor.state_weights_revision=Some(m.updates);cursor.rebase_token=None;
}
/// Returns only actual replay work, with no target gradient, optimizer
/// update, additional training token accounting or independent assessment.
pub(super) fn refresh(m:&Checkpoint,cursor:&mut FitCursor,ids:&[usize],work:&mut u64,c:&AtomicBool)->Result<(bool,u64,bool)>{
    if cursor.state_weights_revision==Some(m.updates)&&cursor.rebase_token.is_none(){return Ok((true,0,false));}
    if cursor.next_token==0{reset(m,cursor);return Ok((true,0,false));}
    if cursor.next_token>ids.len().saturating_sub(1){return Err("E_INTEGRITY: original causal prefix exceeds source record".into());}
    let started=cursor.rebase_token.is_none()||cursor.state_weights_revision!=Some(m.updates);
    if started{
        // The currently retained hidden state is from an old parameter
        // revision (or an older checkpoint without a forward revision).
        // Discard only that transient carry; all learned coefficients and
        // original approved evidence remain intact.
        reset(m,cursor);cursor.rebase_token=Some(0);
    }
    let mut at=cursor.rebase_token.ok_or("E_INTEGRITY: source prefix cursor")?;
    let cost=step_work(m);let mut replayed=0u64;
    while at<cursor.next_token&&*work>=cost{
        cancelled(c)?;*work-=cost;append_state(m,cursor,ids[at]);at+=1;replayed+=1;
        cursor.rebase_token=Some(at);
    }
    if at==cursor.next_token{cursor.rebase_token=None;Ok((true,replayed,started))}
    else{Ok((false,replayed,started))}
}
