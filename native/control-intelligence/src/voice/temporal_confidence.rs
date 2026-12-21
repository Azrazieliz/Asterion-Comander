//! Acoustic rejection policy selected on development evidence only.
//! Not a probability, evaluator signature, or recognition authority.
use serde::{Deserialize,Serialize};
pub const SCHEMA:&str="asterion.control.temporal-confidence-gate/1";
fn pin(s:&str)->bool{s.len()==64&&s.bytes().all(|b|b.is_ascii_digit()||(b'a'..=b'f').contains(&b))}
fn bounded(x:f64,min:f64,max:f64)->bool{x.is_finite()&&(min..=max).contains(&x)}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq)]
#[serde(deny_unknown_fields,rename_all="camelCase")]
pub struct Features{
    pub sequence_margin:f64,pub active_frame_fraction:f64,pub greedy_nonblank_fraction:f64,
    pub mean_best_sequence_log_mass:f64,pub mean_posterior_entropy:f64,
}
impl Features{
    pub fn valid(&self)->bool{bounded(self.sequence_margin,0.0,1000.0)&&bounded(self.active_frame_fraction,0.0,1.0)
        &&bounded(self.greedy_nonblank_fraction,0.0,1.0)&&bounded(self.mean_best_sequence_log_mass,-1e6,0.0)
        &&bounded(self.mean_posterior_entropy,0.0,5.0)}
}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq)]
#[serde(deny_unknown_fields,rename_all="camelCase")]
pub struct Gate{
    pub schema:String,pub base_artifact_sha256:String,pub development_evidence_sha256:String,
    pub development_manifest_sha256:String,pub calibration_policy_sha256:String,
    pub minimum_sequence_margin:f64,pub minimum_active_fraction:f64,pub minimum_greedy_nonblank_fraction:f64,
    pub minimum_mean_best_sequence_log_mass:f64,pub maximum_mean_posterior_entropy:f64,
}
impl Gate{
    pub fn validate(&self)->Result<(),String>{
        if self.schema!=SCHEMA||![&self.base_artifact_sha256,&self.development_evidence_sha256,
            &self.development_manifest_sha256,&self.calibration_policy_sha256].iter().all(|s|pin(s))
            ||!bounded(self.minimum_sequence_margin,0.0,1000.0)||!bounded(self.minimum_active_fraction,0.0,1.0)
            ||!bounded(self.minimum_greedy_nonblank_fraction,0.0,1.0)||!bounded(self.minimum_mean_best_sequence_log_mass,-1e6,0.0)
            ||!bounded(self.maximum_mean_posterior_entropy,0.0,5.0){
            return Err("E_CTC_CALIBRATION: invalid rejection policy or evidence binding".into());
        }Ok(())
    }
    pub fn accepts(&self,f:&Features)->bool{self.validate().is_ok()&&f.valid()
        &&f.sequence_margin>=self.minimum_sequence_margin&&f.active_frame_fraction>=self.minimum_active_fraction
        &&f.greedy_nonblank_fraction>=self.minimum_greedy_nonblank_fraction
        &&f.mean_best_sequence_log_mass>=self.minimum_mean_best_sequence_log_mass
        &&f.mean_posterior_entropy<=self.maximum_mean_posterior_entropy}
    #[cfg(test)]
    pub(crate) fn fixture()->Self{Self{schema:SCHEMA.into(),base_artifact_sha256:"1".repeat(64),development_evidence_sha256:"2".repeat(64),
        development_manifest_sha256:"3".repeat(64),calibration_policy_sha256:"4".repeat(64),minimum_sequence_margin:1.0,
        minimum_active_fraction:0.2,minimum_greedy_nonblank_fraction:0.1,minimum_mean_best_sequence_log_mass:-3.0,maximum_mean_posterior_entropy:2.0}}
}
#[cfg(test)]
mod tests{
    use super::*;
    #[test]fn thresholds_inclusive_and_nonfinite_refused(){
        let g=Gate::fixture();let mut f=Features{sequence_margin:1.0,active_frame_fraction:0.2,greedy_nonblank_fraction:0.1,
            mean_best_sequence_log_mass:-3.0,mean_posterior_entropy:2.0};
        assert!(g.accepts(&f));f.mean_posterior_entropy=2.1;assert!(!g.accepts(&f));
        f.mean_posterior_entropy=f64::NAN;assert!(!g.accepts(&f));
    }
}
