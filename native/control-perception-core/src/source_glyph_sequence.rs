//! Owned source-independent glyph sequence recognition. A baseline-aware
//! classifier scores actual candidate pixel spans and rejects malformed
//! segments. A bounded source-pixel lattice permits touching glyphs and
//! ambiguous boundaries; generic character transitions rank alternatives but
//! never insert unseen characters or replace glyph evidence with a dictionary.
use serde_json::{json,Value};
#[path="source_glyph_recurrence.rs"]mod glyph_recurrence;
pub use glyph_recurrence::OriginalGlyphContext;
use std::sync::Arc;
use sha2::{Digest,Sha256};
use std::sync::{OnceLock,atomic::{AtomicBool,Ordering}};
type R<T>=Result<T,String>;const G:usize=12;const D:usize=G*G+5;const BIN:&[u8]=include_bytes!("../assets/generic-glyph-sequence.bin");const META:&str=include_str!("../assets/generic-glyph-sequence.json");
fn check(c:&AtomicBool)->R<()>{if c.load(Ordering::Acquire){Err("E_CANCELLED: native source glyph sequence".into())}else{Ok(())}}
fn sha(b:&[u8])->String{format!("{:x}",Sha256::digest(b))}
struct Model{chars:Vec<char>,hidden:usize,mean:Vec<f32>,std:Vec<f32>,w1:Vec<f32>,b1:Vec<f32>,w2:Vec<f32>,b2:Vec<f32>,transitions:Vec<f32>,meta:Value}
fn read_u32(b:&[u8],at:&mut usize)->R<u32>{let end=at.checked_add(4).ok_or("E_INTEGRITY: glyph sequence model offset")?;let v=u32::from_le_bytes(b.get(*at..end).ok_or("E_INTEGRITY: glyph sequence model extent")?.try_into().unwrap());*at=end;Ok(v)}
fn read_f32(b:&[u8],at:&mut usize,n:usize)->R<Vec<f32>>{let mut out=Vec::with_capacity(n);for _ in 0..n{let v=f32::from_bits(read_u32(b,at)?);if !v.is_finite(){return Err("E_INTEGRITY: glyph sequence nonfinite parameter".into());}out.push(v);}Ok(out)}
fn load()->R<Model>{if BIN.get(..10)!=Some(b"ASTOCRSEQ1"){return Err("E_INTEGRITY: owned glyph sequence magic".into());}let mut at=10;let d=read_u32(BIN,&mut at)?as usize;let hidden=read_u32(BIN,&mut at)?as usize;let n=read_u32(BIN,&mut at)?as usize;if d!=D||!(16..=256).contains(&hidden)||!(20..=128).contains(&n){return Err("E_INTEGRITY: owned glyph sequence architecture".into());}let mut chars=Vec::new();for _ in 0..n{chars.push(char::from_u32(read_u32(BIN,&mut at)?).ok_or("E_INTEGRITY: glyph sequence character class")?);}if chars.last()!=Some(&'\0'){return Err("E_INTEGRITY: glyph sequence invalid class missing".into());}let mean=read_f32(BIN,&mut at,d)?;let std=read_f32(BIN,&mut at,d)?;let w1=read_f32(BIN,&mut at,d*hidden)?;let b1=read_f32(BIN,&mut at,hidden)?;let w2=read_f32(BIN,&mut at,hidden*n)?;let b2=read_f32(BIN,&mut at,n)?;let transitions=read_f32(BIN,&mut at,27*27*27)?;if at!=BIN.len()||std.iter().any(|v|*v<=0.){return Err("E_INTEGRITY: glyph sequence parameter extent".into());}let meta:Value=serde_json::from_str(META).map_err(|e|e.to_string())?;if meta["modelSha256"]!=sha(BIN){return Err("E_REVISION: owned glyph sequence model pin".into());}Ok(Model{chars,hidden,mean,std,w1,b1,w2,b2,transitions,meta})}
fn model()->R<&'static Model>{static M:OnceLock<Result<Model,String>>=OnceLock::new();M.get_or_init(load).as_ref().map_err(Clone::clone)}
/// Per-original-source ephemeral inference reuse. Only exact feature/crop
/// representations are cached; every caller retains its distinct source
/// coordinates. Nothing from this cache is written to persistent memory.
pub struct SourceGlyphSequenceSession {
 classifications:std::collections::HashMap<(bool,[u32;D]),(Vec<Alternative>,f32)>,
 lines:std::collections::HashMap<(bool,usize,usize,String),Option<Sequence>>,
 classification_hits:u64,classification_misses:u64,line_hits:u64,line_misses:u64,
 peer_bank:glyph_recurrence::Bank,
 geometry:std::collections::HashMap<(usize,usize,String),Arc<LineGeometry>>,geometry_bytes:u64,geometry_hits:u64,geometry_misses:u64,span_bound_reuses:u64,
 beam_memory:u64,beam_work:u64,preferred_boundary_passes:u64,full_boundary_fallbacks:u64,
}
impl Default for SourceGlyphSequenceSession{fn default()->Self{Self{classifications:std::collections::HashMap::new(),lines:std::collections::HashMap::new(),classification_hits:0,classification_misses:0,line_hits:0,line_misses:0,peer_bank:glyph_recurrence::Bank::default(),geometry:std::collections::HashMap::new(),geometry_bytes:0,geometry_hits:0,geometry_misses:0,span_bound_reuses:0,beam_memory:16<<20,beam_work:0,preferred_boundary_passes:0,full_boundary_fallbacks:0}}}
impl SourceGlyphSequenceSession{pub fn configure_source_search(&mut self,memory:u64,work:u64){self.beam_memory=memory.max(1);self.beam_work=work.max(1);}
pub fn receipt(&self)->Value{json!({"actualExactGlyphClassificationReuseCount":self.classification_hits,"actualFreshGlyphClassificationCount":self.classification_misses,"actualExactLineSequenceReuseCount":self.line_hits,"actualFreshLineSequenceCount":self.line_misses,"actualBoundedGlyphCacheEntries":self.classifications.len(),"actualBoundedLineCacheEntries":self.lines.len(),"exactSourceFeatureReuseOnly":true,"actualOriginalSourceGlyphRecurrenceSession":self.peer_bank.receipt(),"actualExactLineColumnGeometryReuseCount":self.geometry_hits,"actualFreshLineColumnGeometryCount":self.geometry_misses,"actualIncrementalExactSpanBoundsReuseCount":self.span_bound_reuses,"actualExactLineGeometryCacheBytes":self.geometry_bytes,"actualPreferredOriginalBoundaryPassCount":self.preferred_boundary_passes,"actualFullOriginalBoundaryFallbackCount":self.full_boundary_fallbacks,"sourcePixelPersistenceAuthorized":false})}
fn classify(&mut self,model:&Model,f:&[f32;D],numeric:bool)->(Vec<Alternative>,f32){let key=(numeric,f.map(f32::to_bits));if let Some(v)=self.classifications.get(&key){self.classification_hits+=1;return v.clone();}self.classification_misses+=1;let v=classify(model,f,numeric);if self.classifications.len()<4096{self.classifications.insert(key,v.clone());}v}}
/// Exact column extrema and foreground-count prefix computed once from the
/// supplied original line ink. Span extrema and ink coverage are integer
/// identities; no classifier, feature values or alternative paths change.
struct LineGeometry{bounds:Option<[usize;4]>,counts:Vec<usize>,vertical:Vec<Option<[usize;2]>>,prefix:Vec<usize>}
impl LineGeometry{
 fn from_line(l:&Line<'_>,c:&AtomicBool)->R<Self>{let mut counts=vec![0usize;l.w];let mut vertical=vec![None::<[usize;2]>;l.w];let mut bounds=None::<[usize;4]>;for y in 0..l.h{check(c)?;for x in 0..l.w{if l.at(x,y)<26{continue;}counts[x]+=1;match &mut vertical[x]{Some(r)=>r[1]=y+1,slot@None=>*slot=Some([y,y+1])};match &mut bounds{Some(b)=>*b=[b[0].min(x),b[1].min(y),b[2].max(x+1),b[3].max(y+1)],slot@None=>*slot=Some([x,y,x+1,y+1])};}}let mut prefix=Vec::with_capacity(l.w+1);prefix.push(0);for &n in &counts{prefix.push(prefix.last().copied().unwrap_or(0)+n);}Ok(Self{bounds,counts,vertical,prefix})}
 fn ink(&self,a:usize,b:usize)->usize{self.prefix[b]-self.prefix[a]}
}
impl SourceGlyphSequenceSession{
 fn line_geometry(&mut self,l:&Line<'_>,pin:&str,c:&AtomicBool)->R<Arc<LineGeometry>>{let key=(l.w,l.h,pin.to_owned());if let Some(row)=self.geometry.get(&key){self.geometry_hits+=1;return Ok(row.clone());}self.geometry_misses+=1;let row=Arc::new(LineGeometry::from_line(l,c)?);let charge=(l.w as u64).saturating_mul((2*std::mem::size_of::<usize>()+std::mem::size_of::<Option<[usize;2]>>())as u64).saturating_add(384);if self.geometry_bytes.saturating_add(charge)<=2<<20{self.geometry_bytes+=charge;self.geometry.insert(key,row.clone());}Ok(row)}
}
#[derive(Clone,Debug)]pub struct Alternative{pub label:char,pub probability:f32}
#[derive(Clone,Debug)]pub struct GlyphWitness{pub bounds:[usize;4],pub label:char,pub probability:f32,pub invalid_probability:f32,pub alternatives:Vec<Alternative>,pub space_before:bool,pub source_recurrence:Option<Arc<Value>>}
#[derive(Clone,Debug)]pub struct SequencePath{pub glyphs:Vec<GlyphWitness>,pub normalized_cost:f64,pub original_ink_coverage:f64}
#[derive(Clone,Debug)]pub struct Sequence{pub text:String,pub glyphs:Vec<GlyphWitness>,pub normalized_cost:f64,pub bounds:[usize;4],pub orientation:&'static str,pub minimum_glyph_probability:f32,pub average_invalid_probability:f32,pub original_ink_coverage:f64,pub alternate_paths:Vec<SequencePath>,pub complete_boundary_search:bool}
struct Line<'a>{p:&'a[u8],w:usize,h:usize}
impl<'a> Line<'a>{fn at(&self,x:usize,y:usize)->u8{self.p[y*self.w+x]}fn bounds(&self,a:usize,z:usize)->Option<[usize;4]>{let(mut x0,mut y0,mut x1,mut y1)=(z,self.h,a,0);for y in 0..self.h{for x in a..z{if self.at(x,y)>=26{x0=x0.min(x);y0=y0.min(y);x1=x1.max(x+1);y1=y1.max(y+1);}}}if x0<x1&&y0<y1{Some([x0,y0,x1,y1])}else{None}}}
fn area(l:&Line,b:[usize;4],line_top:usize,line_h:usize)->[f32;D]{let w=b[2]-b[0];let h=b[3]-b[1];let mut f=[0.;D];for gy in 0..G{let y0=b[1]as f64+gy as f64*h as f64/G as f64;let y1=b[1]as f64+(gy+1)as f64*h as f64/G as f64;for gx in 0..G{let x0=b[0]as f64+gx as f64*w as f64/G as f64;let x1=b[0]as f64+(gx+1)as f64*w as f64/G as f64;let mut sum=0.;for y in y0.floor()as usize..(y1.ceil()as usize).min(l.h){for x in x0.floor()as usize..(x1.ceil()as usize).min(l.w){let weight=(x1.min(x as f64+1.)-x0.max(x as f64)).max(0.)*(y1.min(y as f64+1.)-y0.max(y as f64)).max(0.);sum+=weight*l.at(x,y)as f64/255.;}}f[gy*G+gx]=(sum/((x1-x0)*(y1-y0)).max(1e-8))as f32;}}f[G*G]=(w as f32/h as f32).ln().tanh();f[G*G+1]=h as f32/line_h.max(1)as f32;f[G*G+2]=w as f32/line_h.max(1)as f32;f[G*G+3]=b[1].saturating_sub(line_top)as f32/line_h.max(1)as f32;f[G*G+4]=b[3].saturating_sub(line_top)as f32/line_h.max(1)as f32;f}
#[derive(Clone)]struct Candidate{b:[usize;4],alts:Vec<Alternative>,invalid:f32,recurrence:Option<glyph_recurrence::Support>}
fn classify(model:&Model,f:&[f32;D],numeric:bool)->(Vec<Alternative>,f32){let mut h=model.b1.clone();for(i,&v)in f.iter().enumerate(){let v=(v-model.mean[i])/model.std[i];for(j,s)in h.iter_mut().enumerate(){*s+=v*model.w1[i*model.hidden+j];}}let mut o=model.b2.clone();let n=o.len();for(i,v)in h.into_iter().enumerate(){let v=v.max(0.);for(j,s)in o.iter_mut().enumerate(){*s+=v*model.w2[i*n+j];}}let max=o.iter().copied().fold(f32::NEG_INFINITY,f32::max);let z=o.iter().map(|x|(*x-max).exp()).sum::<f32>().max(1e-10);let invalid=(o[o.len()-1]-max).exp()/z;let mut alts=vec![];for(i,&label)in model.chars[..model.chars.len()-1].iter().enumerate(){if numeric&&!label.is_ascii_digit()&&!matches!(label,'+'|'-'|'−'|'.'){continue;}alts.push(Alternative{label,probability:(o[i]-max).exp()/z});}alts.sort_by(|a,b|b.probability.total_cmp(&a.probability));alts.truncate(4);(alts,invalid)}
fn transition(model:&Model,prior:&[char],next:char,space:bool)->f64{let idx=|c:char|if c.is_ascii_alphabetic(){c.to_ascii_lowercase() as usize-'a' as usize}else{26};let n=idx(next);if n==26{return 0.}let(a,b)=if space{(26,26)}else{(prior.len().checked_sub(2).and_then(|i|prior.get(i)).copied().map(idx).unwrap_or(26),prior.last().copied().map(idx).unwrap_or(26))};model.transitions[(a*27+b)*27+n]as f64}
#[derive(Clone)]
struct GlyphPrefix{previous:Option<Arc<GlyphPrefix>>,glyph:GlyphWitness,len:usize,text_hash:u64,geometry_hash:u64}
#[derive(Clone)]
struct Beam{cost:f64,tail:Option<Arc<GlyphPrefix>>,last_two:[char;2],gap:usize,ink:usize}
fn mix(mut h:u64,v:u64)->u64{h^=v;h=h.wrapping_mul(0x100000001b3);h}
impl Beam{
 fn empty()->Self{Self{cost:0.,tail:None,last_two:['\0';2],gap:0,ink:0}}
 fn len(&self)->usize{self.tail.as_ref().map_or(0,|t|t.len)}
 fn shape_hash(&self)->u64{self.tail.as_ref().map_or(0xcbf29ce484222325,|t|t.geometry_hash)}
 fn text_hash(&self)->u64{self.tail.as_ref().map_or(0xcbf29ce484222325,|t|t.text_hash)}
 fn push(&mut self,glyph:GlyphWitness){
  let mut geometry=self.shape_hash();for b in glyph.bounds{geometry=mix(geometry,b as u64);}
  let mut text=self.text_hash();if glyph.space_before{text=mix(text,' ' as u64);self.last_two=[self.last_two[1],' '];}
  text=mix(text,glyph.label as u64);self.last_two=[self.last_two[1],glyph.label];
  let len=self.len()+1;self.tail=Some(Arc::new(GlyphPrefix{previous:self.tail.clone(),glyph,len,text_hash:text,geometry_hash:geometry}));
 }
 fn glyphs(&self)->Vec<GlyphWitness>{let mut out=Vec::with_capacity(self.len());let mut t=self.tail.as_deref();while let Some(node)=t{out.push(node.glyph.clone());t=node.previous.as_deref();}out.reverse();out}
 fn same(&self,other:&Self,with_text:bool)->bool{
  if self.len()!=other.len()||self.shape_hash()!=other.shape_hash()||with_text&&self.text_hash()!=other.text_hash(){return false;}
  let mut a=self.tail.as_ref();let mut b=other.tail.as_ref();
  while let(Some(x),Some(y))=(a,b){if Arc::ptr_eq(x,y){return true;}if x.glyph.bounds!=y.glyph.bounds||with_text&&(x.glyph.label!=y.glyph.label||x.glyph.space_before!=y.glyph.space_before){return false;}a=x.previous.as_ref();b=y.previous.as_ref();}
  a.is_none()&&b.is_none()
 }
}
fn insert(beams:&mut Vec<Beam>,b:Beam,beam_limit:usize){
 if let Some(i)=beams.iter().position(|v|v.gap==b.gap&&v.same(&b,true)){if beams[i].cost<=b.cost{return;}beams.remove(i);}
 beams.push(b);beams.sort_by(|a,b|a.cost.total_cmp(&b.cost));
 // A compact persistent prefix permits exact shape/text comparison only
 // when fingerprints match, preserving all actual competing segmentation
 // variants without repeatedly materializing whole strings or coordinates.
 let mut keep=Vec::<Beam>::new();for v in beams.drain(..){let duplicates=keep.iter().filter(|old|old.same(&v,false)).count();if duplicates<2&&keep.len()<beam_limit{keep.push(v);}}
 *beams=keep;
}
fn seed_original_line(l:&Line<'_>,bounds:[usize;4],cols:&[usize],line_pin:&str,numeric:bool,context:Option<&OriginalGlyphContext>,model:&Model,session:&mut SourceGlyphSequenceSession,c:&AtomicBool)->R<()>{
 if !session.peer_bank.prepare_once(context,line_pin,l.w,l.h,numeric){return Ok(());}let lineh=bounds[3]-bounds[1];let mut x=bounds[0];while x<bounds[2]{check(c)?;if cols[x]==0{x+=1;continue;}let start=x;while x<bounds[2]&&cols[x]>0{x+=1;}let end=x;if end-start>(lineh as f64*1.48).ceil()as usize{continue;}let Some(b)=l.bounds(start,end)else{continue;};if b[3]-b[1]<2{continue;}let f=area(l,b,bounds[1],lineh);let(alts,invalid)=session.classify(model,&f,numeric);if alts.first().is_none_or(|a|a.probability<0.82)||invalid>0.08{continue;}if let Some(obs)=glyph_recurrence::Observation::new(l.p,l.w,l.h,line_pin,b,&f,context,numeric){session.peer_bank.seed(obs,&alts,invalid);}}
 Ok(())
}
/// Pre-observe independently admitted source lines before decoding any of
/// them. This is native source observation, not learned classifier training.
pub fn prepare_original_source_line(p:&[u8],w:usize,h:usize,numeric:bool,c:&AtomicBool,session:&mut SourceGlyphSequenceSession,context:&OriginalGlyphContext)->R<()>{
 if w<2||h<2||w.checked_mul(h)!=Some(p.len())||(p.len()as u64).saturating_mul(8)>session.beam_memory{return Ok(());}let l=Line{p,w,h};let line_pin=sha(p);let geometry=session.line_geometry(&l,&line_pin,c)?;let Some(b)=geometry.bounds else{return Ok(());};let lineh=b[3]-b[1];if lineh<3||b[2]-b[0]<2{return Ok(());}seed_original_line(&l,b,&geometry.counts,&line_pin,numeric,Some(context),model()?,session,c)
}
#[derive(Clone,Debug)]
pub struct OriginalLineGlyphSupport{pub probes:usize,pub actual_candidate_spans:usize,pub raw_valid_mean:f64,pub invalid_mean:f64,pub confident_spans:usize,pub measured_ink_coverage:f64,pub actual_region_priority:f64}
/// Inspect actual isolated original glyph-like spans with the owned
/// classifier before spending the full sequence lattice on this line.
/// This measures recognition feasibility, not inferred text, and does not
/// treat a textured diagram fragment as a validated label.
pub fn rank_original_line_glyph_support(p:&[u8],w:usize,h:usize,c:&AtomicBool,session:&mut SourceGlyphSequenceSession,probe_limit:usize)->R<Option<OriginalLineGlyphSupport>>{
 if w<2||h<2||w.checked_mul(h)!=Some(p.len())||probe_limit==0||(p.len()as u64).saturating_mul(8)>session.beam_memory{return Ok(None);}
 let l=Line{p,w,h};let pin=sha(p);let geometry=session.line_geometry(&l,&pin,c)?;let Some(b)=geometry.bounds else{return Ok(None);};
 let lineh=b[3]-b[1];if lineh<3{return Ok(None);}
 let cols=&geometry.counts;let mut spans=Vec::<(usize,usize)>::new();let mut x=b[0];let max=(lineh as f64*1.48).ceil()as usize;
 while x<b[2]{check(c)?;if cols[x]==0{x+=1;continue;}let a=x;while x<b[2]&&cols[x]>0{x+=1;}let z=x;
  if z-a<=max{spans.push((a,z));continue;}
  // A connected original ink run can have several actual local stroke
  // valleys. Inspect segments defined by those measured valleys, not
  // invented glyph rectangles and not a dictionary guess.
  let mut start=a;while z.saturating_sub(start)>max{
   let lo=start+(lineh/4).max(1);let hi=(start+max).min(z-1);
   if lo>=hi{break;}
   let next=(lo..=hi).filter(|i|cols[*i]<=cols[*i-1]&&cols[*i]<=cols.get(i+1).copied().unwrap_or(cols[*i])).min_by_key(|i|cols[*i]);
   let Some(next)=next else{break;};if next<=start{break;}spans.push((start,next));start=next;
  }if start<z&&z-start<=max{spans.push((start,z));}
 }
 if spans.is_empty(){return Ok(None);}
 let total=spans.len();let selected=total.min(probe_limit);
 let model=model()?;let mut prob=0.;let mut invalid=0.;let mut good=0;let mut probes=0;let mut ink=0usize;
 for i in 0..selected{
  check(c)?;let index=i*total/selected;let(a,z)=spans[index];
  let Some(bounds)=l.bounds(a,z)else{continue;};if bounds[3]-bounds[1]<2{continue;}
  let f=area(&l,bounds,b[1],lineh);let(alts,bad)=session.classify(model,&f,false);
  let top=alts.first().map_or(0.,|a|a.probability) as f64;
  let is_letter=alts.first().is_some_and(|a|a.label.is_alphanumeric());
  if top>=0.65&&bad<=0.20&&is_letter{good+=1;}
  prob+=top;invalid+=bad as f64;probes+=1;ink+=geometry.ink(a,z);
 }
 if probes==0{return Ok(None);}
 let valid=prob/probes as f64;let invalid=invalid/probes as f64;let coverage=(ink as f64/geometry.ink(0,w).max(1)as f64).min(1.0);
 let confidence=good as f64/probes as f64;
 let priority=(valid-invalid).max(0.)*0.7+confidence*0.8+coverage.sqrt()*0.3;
 Ok(Some(OriginalLineGlyphSupport{probes,actual_candidate_spans:total,raw_valid_mean:valid,invalid_mean:invalid,confident_spans:good,measured_ink_coverage:coverage,actual_region_priority:priority}))
}
fn recognize_line_inner(p:&[u8],w:usize,h:usize,numeric:bool,c:&AtomicBool,session:&mut SourceGlyphSequenceSession,line_pin:&str,context:Option<&OriginalGlyphContext>)->R<Option<Sequence>>{
 session.preferred_boundary_passes+=1;
 let first=recognize_line_pass(p,w,h,numeric,c,session,line_pin,context,true)?;
 // Strong independently measured glyphs and near-complete ink coverage can
 // retain a conditional reading from physically preferred boundaries. An
 // uncertain reading always reopens the full permitted original lattice.
 if first.as_ref().is_some_and(|v|v.glyphs.len()>=2&&v.minimum_glyph_probability>=0.86&&v.average_invalid_probability<=0.10&&v.original_ink_coverage>=0.93&&v.alternate_paths.is_empty()){return Ok(first);}
 session.full_boundary_fallbacks+=1;
 recognize_line_pass(p,w,h,numeric,c,session,line_pin,context,false)
}
fn recognize_line_pass(p:&[u8],w:usize,h:usize,numeric:bool,c:&AtomicBool,session:&mut SourceGlyphSequenceSession,line_pin:&str,context:Option<&OriginalGlyphContext>,preferred_only:bool)->R<Option<Sequence>>{if w<2||h<2||w.checked_mul(h)!=Some(p.len())||(p.len()as u64).saturating_mul(8)>session.beam_memory{return Ok(None);}let l=Line{p,w,h};let geometry=session.line_geometry(&l,line_pin,c)?;let Some(b)=geometry.bounds else{return Ok(None)};let lineh=b[3]-b[1];if lineh<3||b[2]-b[0]<2{return Ok(None);}let model=model()?;let cols=&geometry.counts;seed_original_line(&l,b,cols,line_pin,numeric,context,model,session,c)?;let total_ink=geometry.ink(0,w);let max_width=((lineh as f64*1.48).ceil()as usize).max(3).min(w);let gap_threshold=((lineh as f64*0.26).round()as usize).max(2);let beam_limit=if session.beam_work==0{5}else{((session.beam_memory/(w as u64).max(1)/256).min(session.beam_work/(w as u64).max(1)+4)).max(1)as usize};
 let beam_limit=if preferred_only{beam_limit.min(5)}else{beam_limit};
 let mut dp:Vec<Vec<Beam>>=vec![vec![];w+1];dp[b[0]].push(Beam::empty());let end=b[2];
 for x in b[0]..end{check(c)?;if dp[x].is_empty(){continue;}let current=std::mem::take(&mut dp[x]);if cols[x]==0{for mut v in current{v.gap+=1;insert(&mut dp[x+1],v,beam_limit);}continue;}let mut candidates=vec![];let mut bb=[x,h,x,0];for z in x+1..=(x+max_width).min(end){let Some([lo,hi])=geometry.vertical[z-1]else{continue;};bb[1]=bb[1].min(lo);bb[2]=z;bb[3]=bb[3].max(hi);session.span_bound_reuses+=1;if preferred_only&&z<end&&cols[z]>0&&cols[z-1]>0{
 let crossing=cols[z-1].min(cols[z]);let left=if z>1{cols[z-2]}else{0};let right=cols.get(z+1).copied().unwrap_or(0);
 let valley=crossing<=left&&crossing<=right;
 if crossing>(lineh/5).max(1)&&!valley{continue;}
}if bb[2]-bb[0]<1||bb[3]-bb[1]<2{continue;}if bb[2]-bb[0]>lineh*2{break;}let f=area(&l,bb,b[1],lineh);let(alts,invalid)=session.classify(model,&f,numeric);if alts.first().is_none_or(|v|v.probability<0.012){continue;}let recurrence=if session.peer_bank.can_infer(context,line_pin,numeric,&alts,invalid){glyph_recurrence::Observation::new(p,w,h,line_pin,bb,&f,context,numeric).and_then(|obs|session.peer_bank.infer(&obs,&alts,invalid))}else{None};candidates.push((z,Candidate{b:bb,alts,invalid,recurrence}));}
  for v in &current{let space=!numeric&&v.len()!=0&&v.gap>=gap_threshold;for(z,candidate)in &candidates{let cut=if *z<end&&cols[*z]>0{(cols[*z-1].min(cols[*z])as f64/lineh as f64)*0.46}else{0.};let ink=geometry.ink(x,*z);for(rank,alt)in candidate.alts.iter().enumerate(){let support=candidate.recurrence.as_ref().filter(|r|r.label==alt.label);if rank>=3&&support.is_none()||alt.probability<0.018&&support.is_none(){continue;}let bonus=support.map_or(0.,|r|r.bonus);let invalid_penalty=(candidate.invalid as f64*2.7).max(0.);let lexical=if numeric{0.}else{transition(model,&v.last_two,alt.label,space)*0.065};let cost=v.cost-(alt.probability as f64).max(1e-8).ln()-bonus+invalid_penalty+cut+lexical+0.07;let mut next=v.clone();next.cost=cost;next.ink+=ink;next.gap=0;next.push(GlyphWitness{bounds:candidate.b,label:alt.label,probability:alt.probability,invalid_probability:candidate.invalid,alternatives:candidate.alts.clone(),space_before:space,source_recurrence:candidate.recurrence.as_ref().map(|r|r.proof.clone())});insert(&mut dp[*z],next,beam_limit);}}
   // A clearly isolated speck may be omitted only as an explicit coverage
   // deficit with high cost. Multi-pixel evidence is not silently discarded.
   if cols[x]<=1{let mut skipped=v.clone();skipped.cost+=4.5;insert(&mut dp[x+1],skipped,beam_limit);}
  }
 }
 let Some(v)=dp[end].iter().min_by(|a,b|a.cost.total_cmp(&b.cost))else{return Ok(None)};if v.len()==0{return Ok(None);}
 let glyphs=v.glyphs();let n=glyphs.len();let mut alternate_paths=Vec::new();let mut signatures=std::collections::BTreeSet::new();
 signatures.insert(glyphs.iter().map(|g|g.bounds).collect::<Vec<_>>());
 for other in &dp[end]{if other.len()==0||other.ink as f64/(total_ink.max(1)as f64)<0.82||other.cost>v.cost+n as f64*0.45+1.{continue;}
  let g=other.glyphs();if signatures.insert(g.iter().map(|g|g.bounds).collect::<Vec<_>>()){alternate_paths.push(SequencePath{glyphs:g,normalized_cost:other.cost/other.len()as f64,original_ink_coverage:other.ink as f64/total_ink.max(1)as f64});}
 }
 let minimum=glyphs.iter().map(|g|g.probability).fold(1.,f32::min);let invalid=glyphs.iter().map(|g|g.invalid_probability).sum::<f32>()/n as f32;
 let mut text=String::new();for g in &glyphs{if g.space_before{text.push(' ');}text.push(g.label);}
 Ok(Some(Sequence{text,glyphs,normalized_cost:v.cost/n as f64,bounds:b,orientation:"upright",minimum_glyph_probability:minimum,average_invalid_probability:invalid,original_ink_coverage:v.ink as f64/total_ink.max(1)as f64,alternate_paths,complete_boundary_search:!preferred_only}))
}
pub fn recognize_line_with_session(p:&[u8],w:usize,h:usize,numeric:bool,c:&AtomicBool,session:&mut SourceGlyphSequenceSession)->R<Option<Sequence>>{check(c)?;let key=(numeric,w,h,sha(p));if let Some(v)=session.lines.get(&key){session.line_hits+=1;return Ok(v.clone());}session.line_misses+=1;let result=recognize_line_inner(p,w,h,numeric,c,session,&key.3,None)?;if session.lines.len()<128{session.lines.insert(key,result.clone());}Ok(result)}
/// Contextual source appearance cannot reuse an old line result from a
/// different peer bank or original coordinate scope. Raw classification
/// cache remains safe and reusable, while the actual path is reconsidered.
pub fn recognize_line_with_original_source_session(p:&[u8],w:usize,h:usize,numeric:bool,c:&AtomicBool,session:&mut SourceGlyphSequenceSession,context:&OriginalGlyphContext)->R<Option<Sequence>>{check(c)?;session.line_misses+=1;recognize_line_inner(p,w,h,numeric,c,session,&sha(p),Some(context))}
pub fn recognize_line(p:&[u8],w:usize,h:usize,numeric:bool,c:&AtomicBool)->R<Option<Sequence>>{recognize_line_with_session(p,w,h,numeric,c,&mut SourceGlyphSequenceSession::default())}
fn rotate(p:&[u8],w:usize,h:usize,cw:bool)->Vec<u8>{let mut out=vec![0;p.len()];for y in 0..h{for x in 0..w{let(xx,yy)=if cw{(h-1-y,x)}else{(y,w-1-x)};out[yy*h+xx]=p[y*w+x];}}out}
pub fn recognize_oriented(p:&[u8],w:usize,h:usize,numeric:bool,c:&AtomicBool)->R<Option<Sequence>>{let mut candidates=vec![];let mut session=SourceGlyphSequenceSession::default();if w>=h/2{if let Some(t)=recognize_line_with_session(p,w,h,numeric,c,&mut session)?{candidates.push(t);}}if h>=w/2{for(cw,label)in [(true,"rotated-clockwise"),(false,"rotated-counterclockwise")]{let rotated=rotate(p,w,h,cw);if let Some(mut t)=recognize_line_with_session(&rotated,h,w,numeric,c,&mut session)?{t.orientation=label;candidates.push(t);}}}candidates.sort_by(|a,b|{let score=|s:&Sequence|s.normalized_cost+2.*(1.-s.original_ink_coverage)+if s.glyphs.len()<2{0.6}else{0.};score(a).total_cmp(&score(b))});Ok(candidates.into_iter().next())}
fn glyph_rows(glyphs:&[GlyphWitness])->Vec<Value>{glyphs.iter().map(|g|json!({"conditionalGlyph":g.label.to_string(),"actualGlyphCropLocalBounds":g.bounds,"conditionalClassifierProbability":g.probability,"conditionalInvalidSegmentationProbability":g.invalid_probability,"actualOriginalSourceGlyphRecurrence":g.source_recurrence.as_deref(),"spaceBefore":g.space_before,"conditionalAlternatives":g.alternatives.iter().map(|a|json!({"label":a.label.to_string(),"probability":a.probability})).collect::<Vec<_>>(),"sourceGlyphIdentityEstablished":false})).collect()}
pub fn evidence(sequence:&Sequence)->R<Value>{let m=model()?;Ok(json!({"schema":"asterion.control.owned-generic-source-glyph-sequence/1","conditionalSourceText":sequence.text,"derivedCropLocalBounds":sequence.bounds,"derivedCropOrientation":sequence.orientation,"normalizedSequenceCost":sequence.normalized_cost,"minimumGlyphProbability":sequence.minimum_glyph_probability,"averageInvalidBoundaryProbability":sequence.average_invalid_probability,"actualSourceInkCoverage":sequence.original_ink_coverage,"actualPixelGlyphCandidates":glyph_rows(&sequence.glyphs),"actualSourceCompetingGlyphBoundaryPaths":sequence.alternate_paths.iter().map(|p|json!({"normalizedSequenceCost":p.normalized_cost,"actualSourceInkCoverage":p.original_ink_coverage,"actualPixelGlyphCandidates":glyph_rows(&p.glyphs),"sourceGlyphIdentityEstablished":false})).collect::<Vec<_>>(),"actualSegmentationPathsAreCompetingNotAdditionalObservedCharacters":true,"actualCompleteBoundarySearchPerformed":sequence.complete_boundary_search,"ownedClassifierBasisSha256":m.meta["modelSha256"],"independentGenericFontCalibration":m.meta,"actualOriginalTextIdentityEstablished":false,"dictionaryCompletionOrMissingGlyphReconstructionUsed":false,"externalModelUsed":false}))}

/// Return conditional source text only when each selected original glyph has
/// strong raw support or independently verified source recurrence.
pub fn conditional_source_text_supported(e:&Value)->bool{
 if e["schema"]!="asterion.control.owned-generic-source-glyph-sequence/1"||e["actualOriginalTextIdentityEstablished"]!=false||e["dictionaryCompletionOrMissingGlyphReconstructionUsed"]!=false||e["externalModelUsed"]!=false||e["actualSourceInkCoverage"].as_f64().is_none_or(|v|!v.is_finite()||v<0.72||v>1.){return false;}let Some(rows)=e["actualPixelGlyphCandidates"].as_array()else{return false;};if rows.is_empty()||!rows.iter().all(glyph_recurrence::supports_selected_glyph){return false;}let mut measured=String::new();for r in rows{let Some(label)=r["conditionalGlyph"].as_str()else{return false;};if label.chars().count()!=1{return false;}if r["spaceBefore"]==true{measured.push(' ');}measured.push_str(label);}e["conditionalSourceText"].as_str()==Some(measured.as_str())
}
pub(crate) fn original_peer_glyph_cost(row:&Value,label:char,raw_probability:f64)->Option<(f64,Value)>{glyph_recurrence::validated_cost(row,label,raw_probability)}
