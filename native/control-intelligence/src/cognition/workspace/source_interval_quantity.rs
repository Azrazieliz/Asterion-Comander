//! A source interval is a measured quantity in its own coordinate system.
//! Conversion to SI seconds is independent of clock synchronization, event
//! identification and causal interpretation. Both reasoning consumers use
//! the same original integer endpoint/guard and sample-rate proof.
use serde_json::{json,Value};

pub(crate) struct Quantity{
 pub(crate) ticks:u64,pub(crate) guard:u64,pub(crate) bounds:[u64;2],
 pub(crate) denominator:Option<u64>,pub(crate) kind:String,pub(crate) witness:Value
}
impl Quantity{
 pub(crate) fn range(&self)->[f64;2]{let d=self.denominator.unwrap_or(1)as f64;[self.bounds[0]as f64/d,self.bounds[1]as f64/d]}
}
fn valid_pin(v:&str)->bool{v.len()==64&&v.bytes().all(|v|v.is_ascii_hexdigit())}
pub(crate) fn from_source(root:&str,observation:&str,scope:&Value,interval:&Value,attrs:&[Value])->Option<Quantity>{
 if root.is_empty()||observation.is_empty()||scope["kind"]!="clock"{return None;}
 let units=scope["units"].as_str().filter(|s|!s.is_empty())?;
 let clock=scope["clock"].as_str().filter(|s|!s.is_empty())?;
 let start=interval["start"].as_i64()?;let end=interval["end"].as_i64()?;
 let ticks=u64::try_from(end as i128-start as i128).ok()?;let guard=interval["guard"].as_u64()?.checked_mul(2)?;
 let bounds=[ticks.saturating_sub(guard),ticks.checked_add(guard)?];
 let mut calibration=Value::Null;
 let denominator=match units{
  "same-lease-elapsed-us"|"presentation-us"|"original-pcm-relative-us" if valid_pin(clock)=>Some(1_000_000),
  "accepted-pcm-frame" if root.starts_with("reviewed-elysium-voice:")||root.starts_with("reviewed-elysium-acoustic:")=>{
   // Reconstruct the native producer's actual PCM source coordinate identity.
   // An unsigned sample-rate attribute alone is not a clock calibration.
   let mut candidates=std::collections::BTreeSet::new();
   for a in attrs{
    let(Some(pin),Some(rate),Some(frames))=(a["actualOriginalPcmSha256"].as_str().filter(|x|valid_pin(x)),a["actualSampleRateHz"].as_u64(),a["actualAcceptedPcmFrameCount"].as_u64())else{continue;};
    if !(8000..=96000).contains(&rate)||frames==0||start<0||u64::try_from(end).ok().is_none_or(|x|x>frames){continue;}
    let identity=asterion_store::persistence::hash(&serde_json::to_vec(&("actual-accepted-pcm-relative-frame-domain/1",root,pin,rate,frames)).ok()?);
    if identity==clock&&a["actualSourceTemporalCoordinateDigest"]==clock{candidates.insert((pin.to_owned(),rate,frames));}
   }
   if candidates.len()==1{let(pin,rate,frames)=candidates.into_iter().next()?;calibration=json!({"actualAcceptedPcmSha256":pin,"actualAcceptedPcmSampleRateHz":rate,"actualAcceptedPcmFrameCount":frames,"actualReconstructedOriginalPcmClock":clock});Some(rate)}else{None}
  }
  _=>None
 };
 // Meaning follows the original observer kind, not the numerical unit.
 // Two observations expressed in seconds may describe quite different
 // things (e.g. acquisition envelope and candidate acoustic activity).
 let kind=match observation{
  "reviewed-foreground-accepted-audio-envelope"=>"host microphone capture envelope",
  "reviewed-accepted-pcm-energy-span"=>"accepted PCM energy span",
  "reviewed-accepted-original-pcm-span"=>"accepted original PCM span",
  "conditional-native-acoustic-activity-interval"=>"conditional acoustic activity candidate extent",
  "conditional-native-source-turn-boundary"=>"conditional acoustic quiet boundary extent",
  "conditional-accepted-native-acoustic-prefix"=>"accepted acoustic prefix extent",
  "reviewed-source-preview-endpoint-interval"=>"reviewed preview endpoint interval",
  "reviewed-source-aggregate-screen-interval"=>"reviewed aggregate screen interval",
  "conditional-accepted-pcm-host-clock-projection"=>"conditional acoustic host-clock projection interval",
  _=>observation
 }.to_owned();
 let witness=json!({"schema":"asterion.control.native-original-source-interval-quantity/1","actualOriginalSourceRoot":root,"actualOriginalObservationKind":observation,"actualOriginalSourceInterval":interval,"actualOriginalSourceClockScope":scope,"actualOriginalSourceUnit":units,"actualExactDurationTicks":ticks,"actualConservativeCombinedEndpointGuardTicks":guard,"actualExactDurationTickBounds":bounds,"actualOriginalDurationMeaning":kind,"actualExactSecondsPerTick":denominator.map(|d|[1,d]),"actualOriginalUnitCalibration":calibration,"actualSourceReportedIntervalNotPhysicalEventDuration":true,"physicalEventOrSpeechDurationEstablished":false,"crossClockSynchronizationEstablished":false});
 Some(Quantity{ticks,guard,bounds,denominator,kind,witness})
}
/// Exact signed rational difference of two interval amounts. It does not
/// subtract their timestamps or claim a common time origin.
pub(crate) fn difference(a:&Value,b:&Value)->Option<([f64;2],Value)>{
 if a["schema"]!="asterion.control.native-original-source-interval-quantity/1"||b["schema"]!=a["schema"]||a["actualOriginalObservationKind"]!=b["actualOriginalObservationKind"]{return None;}
 let [al,au]=serde_json::from_value::<[u64;2]>(a["actualExactDurationTickBounds"].clone()).ok()?;
 let [bl,bu]=serde_json::from_value::<[u64;2]>(b["actualExactDurationTickBounds"].clone()).ok()?;
 let [1,ad]=serde_json::from_value::<[u64;2]>(a["actualExactSecondsPerTick"].clone()).ok()? else{return None;};
 let [1,bd]=serde_json::from_value::<[u64;2]>(b["actualExactSecondsPerTick"].clone()).ok()? else{return None;};
 if ad==0||bd==0||ad>1_000_000||bd>1_000_000{return None;}
 let denominator=(ad as i128)*(bd as i128);
 let low=(al as i128)*(bd as i128)-(bu as i128)*(ad as i128);
 let high=(au as i128)*(bd as i128)-(bl as i128)*(ad as i128);
 // Serialize full exact signed arithmetic without relying on i128 JSON number support.
 let range=[low as f64/denominator as f64,high as f64/denominator as f64];
 Some((range,json!({"actualExactSignedSecondsDifferenceNumeratorBounds":[low.to_string(),high.to_string()],"actualExactSecondsDifferenceDenominator":denominator.to_string(),"actualIndependentlyCalibratedComparableDurationAmounts":true,"actualOriginalObservationKind":a["actualOriginalObservationKind"],"crossClockSynchronizationEstablished":false})))
}
