#[path="../native/control-intelligence/src/voice/source_prosody_profile.rs"]mod profile;
use std::io::{self,Read};
fn read_f64(input:&mut impl Read)->Result<f64,Box<dyn std::error::Error>>{let mut b=[0;8];input.read_exact(&mut b)?;let v=f64::from_le_bytes(b);if !v.is_finite(){return Err("nonfinite candidate contour".into());}Ok(v)}
fn main()->Result<(),Box<dyn std::error::Error>>{
 let mut input=io::stdin().lock();let mut pitch=[0.;10];let mut gain=[0.;10];
 for i in 0..10{pitch[i]=read_f64(&mut input)?;gain[i]=read_f64(&mut input)?;}
 // The unchanged neutral phrase-trajectory formula from synthesis.rs,
 // normalized like actual original utterance-relative observations.
 let mut baseline_pitch=[0.;10];let mut baseline_gain=[0.;10];
 for i in 0..10{let x=(i as f64+0.5)/10.;let startup=(1.-(x*5.).min(1.))*0.045;let ending=((x-0.64)/0.36).clamp(0.,1.);let endcurve=ending*ending*(3.-2.*ending);
  baseline_pitch[i]=1.04-0.09*x+startup-0.045*endcurve;
  baseline_gain[i]=(0.91+0.10*(std::f64::consts::PI*x).sin()-0.12*endcurve).clamp(0.65,1.08);
 }
 let mut p=baseline_pitch;let mut g=baseline_gain;p.sort_by(f64::total_cmp);g.sort_by(f64::total_cmp);
 for i in 0..10{baseline_pitch[i]=(baseline_pitch[i]/p[5]).ln();baseline_gain[i]=(baseline_gain[i]/g[5]).ln();}
 let(mut rows,mut pitch_rows,mut gain_rows)=(0u64,0u64,0u64);
 let(mut pl,mut pb,mut gl,mut gb)=(0.,0.,0.,0.);
 loop{
  let mut header=[0;4];match input.read(&mut header[..1])?{0=>break,1=>input.read_exact(&mut header[1..])?,_=>unreachable!()};
  let n=u32::from_le_bytes(header)as usize;if n<1024||n>16_000*180{return Err("invalid original calibration PCM row".into());}
  let mut bytes=vec![0u8;n*2];input.read_exact(&mut bytes)?;let pcm=bytes.chunks_exact(2).map(|p|i16::from_le_bytes([p[0],p[1]])).collect::<Vec<_>>();
  let mut observation=profile::ProsodyProfile::default();
  observation.observe(&pcm).map_err(|e|io::Error::other(e))?;rows+=1;
  for i in 0..10{let b=&observation.bins[i];if b.voiced_utterances>0{pitch_rows+=1;pl+=(b.log_pitch-pitch[i]).abs();pb+=(b.log_pitch-baseline_pitch[i]).abs();}
   if b.utterances>0{gain_rows+=1;gl+=(b.log_gain-gain[i]).abs();gb+=(b.log_gain-baseline_gain[i]).abs();}}
 }
 if rows==0||pitch_rows==0||gain_rows==0{return Err("no actual calibration observations".into());}
 println!("{{\"observedCalibrationUtterances\":{},\"actualPitchBins\":{},\"actualGainBins\":{},\"learnedLogPitchMeanAbsoluteError\":{},\"manualLogPitchMeanAbsoluteError\":{},\"learnedLogGainMeanAbsoluteError\":{},\"manualLogGainMeanAbsoluteError\":{},\"weightsUpdated\":false,\"voiceIntelligibilityEstablished\":false}}",rows,pitch_rows,gain_rows,pl/pitch_rows as f64,pb/pitch_rows as f64,gl/gain_rows as f64,gb/gain_rows as f64);
 Ok(())
}
