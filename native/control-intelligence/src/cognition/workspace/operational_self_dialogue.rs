//! Ordinary questions about this intelligence's actual operational state
//! select the existing scoped host inventory operation. The host refreshes
//! actual source/runtime/permission/receipt observations before native model
//! synthesis. No external authority or sensor capture is introduced.
use super::*;
const LAST:&str="lastOperationalSelfObservation";
pub(super) fn begin(s:&mut Interaction)->Result<bool,String>{
 if !s.meaning.is_null()||!s.objective_analysis_authorized{return Ok(false);}
 let lower=s.text.trim().to_ascii_lowercase();let words=lower.split(|c:char|!c.is_alphanumeric()).filter(|v|!v.is_empty()).collect::<BTreeSet<_>>();
 let operational=["capabilities","capability","abilities","voice","recognition","synthesis","elysium","runtime","source","architecture","qualification","qualified","verified","installed","available","permissions","resources","limitations","tools","plugins","connectors","health","memory"].iter().any(|w|words.contains(w));
 let self_reference=["you","your","yourself","asterion","control","elysium"].iter().any(|w|words.contains(w));let question=lower.ends_with('?')||["what ","how ","which ","are ","can ","describe ","explain ","tell me ","show me "].iter().any(|prefix|lower.starts_with(prefix));
 let explicit=["what can you do","what are your capabilities","what are your limitations","what is your current state","what do you know about yourself","what are you capable of"].iter().any(|phrase|lower.starts_with(phrase));
 let followup=s.discourse[LAST]["snapshotDigest"].is_string()&&lower.starts_with("what about ")&&operational;
 if !(explicit||operational&&self_reference&&question||followup){return Ok(false);}
 let plan=json!({"kind":"catalog","resource":"capabilities","originalOperationalQuestion":s.text,"refreshActualObservationRequired":true,"hostAuthorityGranted":false});
 s.meaning=json!({"act":"invoke","composition":"current-operational-self-evidence/1","arguments":plan,"utteranceSource":s.source,"hostAuthorityGranted":false});s.plan=plan;s.phase="awaiting-action".into();s.blocker=Value::Null;s.answers=json!({"status":"current-operational-self-observation-requested","externalEffectsAuthorized":false,"sensorCaptureAuthorized":false});Ok(true)
}
pub(super) fn roots(s:&Interaction)->impl Iterator<Item=&str>{s.discourse[LAST]["sourceRoot"].as_str().into_iter()}
pub(super) fn retract(s:&mut Interaction,removed:&BTreeSet<String>){if roots(s).any(|p|removed.contains(p)){if let Some(m)=s.discourse.as_object_mut(){m.remove(LAST);}}}
