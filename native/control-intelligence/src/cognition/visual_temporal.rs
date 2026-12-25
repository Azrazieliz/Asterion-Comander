//! Temporal integration of host-supplied visual observations.
//! This tracks hypotheses, not pixels or verified scene truth. Checkpoints require
//! authenticated host retention; a digest alone is not authority.
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::collections::BTreeSet;
use std::sync::atomic::{AtomicBool, Ordering};
const SCHEMA: &str = "asterion.control.visual-temporal/1";
const MAX_TRACKS: usize = 256;
const MAX_OBSERVATIONS: usize = 128;
const MAX_GAP_MS: u64 = 2000;
const MARGIN: f64 = 0.12;
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Observation {
    bbox: [f64; 4],
    #[serde(default)] label: String,
    #[serde(default)] kind: String,
    #[serde(default)] source_key: Option<String>,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Track {
    id: u64,
    observation: Observation,
    velocity: [f64; 2],
    last_seen_ms: u64,
    missed: u32,
    ambiguous: bool,
    association_score: f64,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Scene {
    schema: String,
    stream_id: String,
    revision: u64,
    frame_id: u64,
    time_ms: u64,
    next_id: u64,
    tracks: Vec<Track>,
}
fn valid_observation(o: &Observation) -> bool {
    let b = o.bbox;
    b.iter().all(|x| x.is_finite() && *x >= 0.0 && *x <= 1.0) && b[0] < b[2] && b[1] < b[3]
        && o.label.len() <= 256 && o.kind.len() <= 128
        && o.source_key.as_ref().map_or(true, |s| !s.is_empty() && s.len() <= 128)
}
fn digest(v: &Value) -> Result<String, String> {
    asterion_store::operative::digest("control.vision.temporal", v).map_err(|e| e.to_string())
}
fn seal(s: &Scene) -> Result<Value, String> {
    let v = serde_json::to_value(s).map_err(|e| e.to_string())?;
    Ok(json!({"digest": digest(&v)?, "value": v}))
}
fn open(q: &Value) -> Result<Option<Scene>, String> {
    let Some(cp) = q.get("checkpoint") else { return Ok(None); };
    let v = cp.get("value").ok_or("E_TYPE: visual checkpoint value")?;
    if cp.get("digest").and_then(Value::as_str) != Some(digest(v)?.as_str()) { return Err("E_INTEGRITY: visual checkpoint".into()); }
    let s: Scene = serde_json::from_value(v.clone()).map_err(|e| format!("E_TYPE: visual checkpoint: {e}"))?;
    let mut ids = BTreeSet::new(); let mut keys = BTreeSet::new();
    if s.schema != SCHEMA || s.stream_id.is_empty() || s.stream_id.len() > 128 || s.revision == 0 || s.frame_id == 0 || s.time_ms == 0 || s.next_id == 0
        || s.tracks.len() > MAX_TRACKS || s.tracks.iter().any(|t| {
            !valid_observation(&t.observation) || t.id == 0 || t.id >= s.next_id || !ids.insert(t.id)
                || t.observation.source_key.as_ref().map_or(false, |k| !keys.insert(k.clone()))
                || t.last_seen_ms > s.time_ms || t.missed > 3 || t.velocity.iter().any(|x| !x.is_finite() || x.abs() > 2.0)
                || !t.association_score.is_finite() || !(0.0..=1.0).contains(&t.association_score)
        }) { return Err("E_REVISION: invalid visual checkpoint".into()); }
    Ok(Some(s))
}
fn center(b: [f64; 4]) -> [f64; 2] { [(b[0]+b[2])*0.5, (b[1]+b[3])*0.5] }
fn iou(a: [f64; 4], b: [f64; 4]) -> f64 {
    let w = (a[2].min(b[2])-a[0].max(b[0])).max(0.0); let h = (a[3].min(b[3])-a[1].max(b[1])).max(0.0);
    let intersection = w*h;
    intersection / ((a[2]-a[0])*(a[3]-a[1]) + (b[2]-b[0])*(b[3]-b[1]) - intersection)
}
fn score(t: &Track, o: &Observation, now: u64) -> Option<f64> {
    if now.saturating_sub(t.last_seen_ms) > MAX_GAP_MS { return None; }
    if !t.observation.kind.is_empty() && !o.kind.is_empty() && t.observation.kind != o.kind { return None; }
    let keyed = match (&t.observation.source_key, &o.source_key) { (Some(a), Some(b)) if a != b => return None, (Some(_), Some(_)) => true, _ => false };
    let dt = (now - t.last_seen_ms) as f64 / 1000.0; let b = t.observation.bbox;
    let dx = t.velocity[0]*dt; let dy = t.velocity[1]*dt; let predicted = [b[0]+dx,b[1]+dy,b[2]+dx,b[3]+dy];
    let a = center(predicted); let c = center(o.bbox);
    let distance = ((a[0]-c[0]).powi(2)+(a[1]-c[1]).powi(2)).sqrt();
    let scale = ((b[2]-b[0]).hypot(b[3]-b[1])*1.5 + dt*0.05).clamp(0.05, 0.4);
    let spatial = iou(predicted,o.bbox).max((1.0-distance/scale).max(0.0));
    let label = !o.label.is_empty() && o.label.eq_ignore_ascii_case(&t.observation.label);
    if spatial < 0.15 { return None; } // A reused source key alone is not identity evidence.
    let value = 0.65*spatial + if keyed { 0.2 } else { 0.0 } + if label { 0.15 } else { 0.0 };
    if value >= 0.45 { Some(value.min(1.0)) } else { None }
}
fn choice(values: &[Option<f64>]) -> Option<usize> {
    let mut ranks: Vec<(usize, f64)> = values.iter().enumerate().filter_map(|(i,v)| v.map(|x| (i,x))).collect();
    ranks.sort_by(|a,b| b.1.partial_cmp(&a.1).unwrap().then_with(|| a.0.cmp(&b.0)));
    if ranks.is_empty() || (ranks.len() > 1 && ranks[0].1-ranks[1].1 < MARGIN) { None } else { Some(ranks[0].0) }
}
fn observe(q: &Value, cancel: &AtomicBool) -> Result<Value, String> {
    let stream = q["streamId"].as_str().filter(|s| !s.is_empty() && s.len() <= 128).ok_or("E_INPUT: streamId")?;
    let frame = q["frameId"].as_u64().filter(|v| *v > 0).ok_or("E_INPUT: frameId")?;
    let now = q["timeMs"].as_u64().filter(|v| *v > 0).ok_or("E_INPUT: timeMs")?;
    let expected = q["expectedRevision"].as_u64().ok_or("E_INPUT: expectedRevision")?;
    let observations: Vec<Observation> = serde_json::from_value(q.get("observations").cloned().ok_or("E_INPUT: observations")?).map_err(|e| format!("E_TYPE: observations: {e}"))?;
    let mut keys = BTreeSet::new();
    if observations.len() > MAX_OBSERVATIONS || observations.iter().any(|o| !valid_observation(o) || o.source_key.as_ref().map_or(false, |k| !keys.insert(k.clone()))) {
        return Err("E_INPUT: invalid or duplicate visual observations".into());
    }
    let mut s = open(q)?.unwrap_or(Scene { schema: SCHEMA.into(), stream_id: stream.into(), revision: 0, frame_id: 0, time_ms: 0, next_id: 1, tracks: vec![] });
    if s.stream_id != stream || expected != s.revision || frame <= s.frame_id || now <= s.time_ms { return Err("E_REVISION: visual stream order or revision".into()); }
    if cancel.load(Ordering::Relaxed) { return Err("E_CANCELLED: visual observation".into()); }
    let matrix: Vec<Vec<Option<f64>>> = s.tracks.iter().map(|t| observations.iter().map(|o| score(t,o,now)).collect()).collect();
    let rows: Vec<Option<usize>> = matrix.iter().map(|r| choice(r)).collect();
    let cols: Vec<Option<usize>> = (0..observations.len()).map(|j| choice(&matrix.iter().map(|r| r[j]).collect::<Vec<_>>())).collect();
    let mut used = vec![false; observations.len()]; let mut events = Vec::<Value>::new();
    for i in 0..s.tracks.len() {
        if cancel.load(Ordering::Relaxed) { return Err("E_CANCELLED: visual observation".into()); }
        let selected = rows[i].filter(|&j| cols[j] == Some(i)); let t = &mut s.tracks[i];
        if let Some(j) = selected {
            let old = center(t.observation.bbox); let new = center(observations[j].bbox);
            let dt = (now-t.last_seen_ms) as f64 / 1000.0;
            for axis in 0..2 { t.velocity[axis] = (0.4*t.velocity[axis] + 0.6*(new[axis]-old[axis])/dt).clamp(-2.0,2.0); }
            let moved = t.observation.bbox != observations[j].bbox; let mut o = observations[j].clone();
        if o.source_key.is_none() { o.source_key = t.observation.source_key.clone(); }
            t.observation = o; t.last_seen_ms = now; t.missed = 0; t.ambiguous = false; t.association_score = matrix[i][j].unwrap();
            used[j] = true; events.push(json!({"kind":"associated","trackId":t.id,"observationIndex":j,"moved":moved}));
        } else {
            t.missed += 1;
            t.ambiguous = matrix[i].iter().any(Option::is_some) || observations.iter().any(|o| o.source_key.is_some() && o.source_key == t.observation.source_key);
            t.association_score *= 0.7;
            events.push(json!({"kind":if t.ambiguous {"uncertain"} else {"notObserved"},"trackId":t.id}));
        }
    }
    s.tracks.retain(|t| { let keep = t.missed <= 3 && now.saturating_sub(t.last_seen_ms) <= MAX_GAP_MS; if !keep { events.push(json!({"kind":"lost","trackId":t.id})); } keep });
    for (j,o) in observations.iter().enumerate() {
        if used[j] { continue; }
        let conflict = matrix.iter().any(|r| r[j].is_some()) || s.tracks.iter().any(|t| o.source_key.is_some() && o.source_key == t.observation.source_key);
        if conflict { events.push(json!({"kind":"unresolved","observationIndex":j})); continue; }
        if s.tracks.len() >= MAX_TRACKS { return Err("E_RESOURCE: visual track limit".into()); }
        let id = s.next_id; s.next_id = s.next_id.checked_add(1).ok_or("E_RESOURCE: visual track identity")?;
        s.tracks.push(Track { id, observation:o.clone(), velocity:[0.0,0.0], last_seen_ms:now, missed:0, ambiguous:false, association_score:0.0 });
        events.push(json!({"kind":"started","trackId":id,"observationIndex":j}));
    }
    s.revision = s.revision.checked_add(1).ok_or("E_RESOURCE: visual revision")?; s.frame_id=frame; s.time_ms=now;
    if cancel.load(Ordering::Relaxed) { return Err("E_CANCELLED: visual observation".into()); }
    Ok(json!({"schema":SCHEMA,"checkpoint":seal(&s)?,"revision":s.revision,"frameId":frame,"tracks":s.tracks,"events":events,"sceneTruthEstablished":false,"requiresHostSerialization":true}))
}
fn revalidate(q: &Value, cancel: &AtomicBool) -> Result<Value, String> {
    if cancel.load(Ordering::Relaxed) { return Err("E_CANCELLED: visual revalidation".into()); }
    let s = open(q)?.ok_or("E_INPUT: visual checkpoint required")?;
    let expected = q["expectedRevision"].as_u64().ok_or("E_INPUT: expectedRevision")?;
    let id = q["trackId"].as_u64().filter(|v| *v > 0).ok_or("E_INPUT: trackId")?;
    let now = q["nowMs"].as_u64().ok_or("E_INPUT: nowMs")?;
    let max_age = q["maxAgeMs"].as_u64().filter(|v| *v > 0 && *v <= 1000).ok_or("E_INPUT: maxAgeMs")?;
    if now < s.time_ms { return Err("E_REVISION: visual clock moved backwards".into()); }
    let track = s.tracks.iter().find(|t| t.id == id);
    let reason = if expected != s.revision { "revisionChanged" } else if let Some(t) = track {
        if t.ambiguous { "ambiguous" } else if t.missed != 0 { "notObserved" } else if t.association_score < 0.45 { "unconfirmed" }
        else if now-t.last_seen_ms > max_age { "stale" } else { "current" }
    } else { "lost" };
    let bbox = if reason == "current" { json!(track.unwrap().observation.bbox) } else { Value::Null };
    Ok(json!({"schema":SCHEMA,"revision":s.revision,"frameId":s.frame_id,"trackId":id,"reason":reason,"bbox":bbox,"actionAuthorized":false,"requiresHostFreshnessCheck":true,"sceneTruthEstablished":false}))
}
pub(super) fn execute_cancelable(q: &Value, cancel: &AtomicBool) -> Result<Value, String> {
    match q["operation"].as_str() {
        Some("cognition.vision.temporal.observe") => observe(q,cancel),
        Some("cognition.vision.temporal.revalidate") => revalidate(q,cancel),
        _ => Err("E_UNSUPPORTED: temporal visual cognition".into()),
    }
}

#[cfg(test)]
#[path = "visual_temporal_tests.rs"]
mod tests;
