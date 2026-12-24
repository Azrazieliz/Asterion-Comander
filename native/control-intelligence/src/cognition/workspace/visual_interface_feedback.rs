//! Interface readability reasoning from exact original raster measurements.
//! Text-like geometry is a candidate, not recognized control/DOM semantics.
//! Suggested color changes are independently derived mathematical alternatives;
//! no source, action, publication or accessibility qualification is inferred.
use super::*;
#[derive(Clone,Copy)]struct Color(u8,u8,u8);
impl Color{fn parse(s:&str)->Option<Self>{if s.len()!=7||!s.starts_with('#'){return None;}let n=u32::from_str_radix(&s[1..],16).ok()?;Some(Self((n>>16)as u8,(n>>8)as u8,n as u8))}fn hex(self)->String{format!("#{:02X}{:02X}{:02X}",self.0,self.1,self.2)}fn luma(self)->f64{fn linear(v:u8)->f64{let x=v as f64/255.;if x<=0.04045{x/12.92}else{((x+0.055)/1.055).powf(2.4)}}0.2126*linear(self.0)+0.7152*linear(self.1)+0.0722*linear(self.2)}fn ratio(self,b:Self)->f64{let(a,b)=(self.luma(),b.luma());(a.max(b)+0.05)/(a.min(b)+0.05)}fn blend(self,target:u8,n:u16)->Self{fn mix(a:u8,b:u8,n:u16)->u8{((a as u32*(255-n)as u32+b as u32*n as u32+127)/255)as u8}Self(mix(self.0,target,n),mix(self.1,target,n),mix(self.2,target,n))}fn delta(self,b:Self)->u32{let diff=|a:u8,b:u8|(a as i32-b as i32).unsigned_abs().pow(2);diff(self.0,b.0)+diff(self.1,b.1)+diff(self.2,b.2)}}
#[derive(Clone,Copy)]struct Box2{l:u64,t:u64,r:u64,b:u64}
impl Box2{fn read(v:&[Value],at:usize)->Option<Self>{let b=Self{l:v.get(at)?.as_u64()?,t:v.get(at+1)?.as_u64()?,r:v.get(at+2)?.as_u64()?,b:v.get(at+3)?.as_u64()?};(b.l<b.r&&b.t<b.b).then_some(b)}fn inside(self,b:Self)->bool{self.l>=b.l&&self.t>=b.t&&self.r<=b.r&&self.b<=b.b}fn coords(self)->Value{json!([self.l,self.t,self.r,self.b])}fn center(self,w:u64,h:u64)->(f64,f64){((self.l+self.r)as f64/(2.*w as f64),(self.t+self.b)as f64/(2.*h as f64))}fn aspect(self)->f64{(self.r-self.l)as f64/(self.b-self.t)as f64}}
struct Mark{id:String,line:Box2,surface:Box2,fg:Color,bg:Color,ratio:f64,groups:u64,pixels:u64}
struct Audit{root:String,w:u64,h:u64,surfaces:u64,marks:Vec<Mark>}
fn audits(s:&Interaction)->Vec<Audit>{let mut out=vec![];for(root,facts)in s.evidence.original_image_facts(){let safe=facts.iter().filter(|f|f.epistemic==Epistemic::Observed&&!f.atom.negative&&f.valid.contains(s.time)&&f.sources.len()==1&&f.sources[0]==root).collect::<Vec<_>>();
 let Some(scope)=safe.iter().find(|f|f.atom.predicate=="image_interface_raster_audit_scope"&&f.atom.arguments.first().and_then(Value::as_str)==Some(root))else{continue;};let a=&scope.atom.arguments;let (Some(w),Some(h),Some(surfaces),Some(count))=(a.get(1).and_then(Value::as_u64),a.get(2).and_then(Value::as_u64),a.get(3).and_then(Value::as_u64),a.get(4).and_then(Value::as_u64))else{continue;};if w==0||h==0||count>100||a.get(5)!=Some(&json!(false)){continue;}
 let frame=Box2{l:0,t:0,r:w,b:h};let mut marks=vec![];let mut identities=BTreeSet::new();
 for f in &safe{if f.atom.predicate!="image_interface_local_readability_measurement"{continue;}let a=&f.atom.arguments;if a.first().and_then(Value::as_str)!=Some(root){continue;}
 let (Some(id),Some(line),Some(surface),Some(fg),Some(bg),Some(observed),Some(groups),Some(pixels))=(a.get(1).and_then(Value::as_str),Box2::read(a,2),Box2::read(a,6),a.get(10).and_then(Value::as_str).and_then(Color::parse),a.get(11).and_then(Value::as_str).and_then(Color::parse),a.get(12).and_then(Value::as_f64),a.get(13).and_then(Value::as_u64),a.get(14).and_then(Value::as_u64))else{continue;};
 if !id.starts_with(root)||!identities.insert(id.to_owned())||!line.inside(surface)||!surface.inside(frame)||groups<3||pixels<12||!observed.is_finite()||(fg.ratio(bg)-observed).abs()>0.015{continue;}
 marks.push(Mark{id:id.into(),line,surface,fg,bg,ratio:observed,groups,pixels});}
 if marks.len()as u64==count{out.push(Audit{root:root.into(),w,h,surfaces,marks});}
 }out}
/// A raster's measured dominant foreground may differ from the source
/// color by rounding/antialiasing. Do not select the bare mathematical
/// boundary; derive a minimal proposal that still meets the reference
/// under an explicit conservative per-channel variation. This is a
/// hypothesis to be re-rendered, not a claim that variation is bounded.
fn robust_contrast(fg:Color,bg:Color,tolerance:u8)->f64{
 let up=|c:Color|Color(c.0.saturating_add(tolerance),c.1.saturating_add(tolerance),c.2.saturating_add(tolerance));
 let down=|c:Color|Color(c.0.saturating_sub(tolerance),c.1.saturating_sub(tolerance),c.2.saturating_sub(tolerance));
 if fg.luma()<=bg.luma(){let (f,b)=(up(fg),down(bg));if f.luma()>b.luma(){1.}else{f.ratio(b)}}else{let(f,b)=(down(fg),up(bg));if f.luma()<b.luma(){1.}else{f.ratio(b)}}
}
fn proposal(m:&Mark)->Option<Value>{
 if m.ratio>=4.5{return None;}
 let tolerance=3u8;let mut best=None::<Color>;
 for target in [0,255]{for n in 1..=255{let c=m.fg.blend(target,n);if robust_contrast(c,m.bg,tolerance)>=4.5{if best.is_none_or(|b|c.delta(m.fg)<b.delta(m.fg)){best=Some(c);}break;}}}
 best.map(|c|json!({"proposedForeground":c.hex(),"unchangedObservedBackground":m.bg.hex(),"predictedContrast":c.ratio(m.bg),"predictedConservativeContrast":robust_contrast(c,m.bg,tolerance),"perChannelVariationAssumption":tolerance,"actualRenderingVariationBoundEstablished":false,"model":"minimal discrete RGB interpolation meeting reference under conservative foreground/background channel variation","actualRevisedRenderObserved":false}))
}
fn entries(a:&Audit)->Vec<Value>{a.marks.iter().map(|m|json!({"sourceRoot":a.root,"candidate":m.id,"sampleBounds":m.line.coords(),"observedSurfaceBounds":m.surface.coords(),"observedForeground":m.fg.hex(),"observedBackground":m.bg.hex(),"measuredContrast":m.ratio,"separatedForegroundColumnGroups":m.groups,"foregroundPixelCount":m.pixels,"belowReferenceContrast":m.ratio<4.5,"proposedColorAlternative":proposal(m),"actualTextIdentityEstablished":false,"actualTouchTargetEstablished":false})).collect()}
fn comparisons(a:&Audit,b:&Audit)->Vec<Value>{
 let mut out=vec![];let mut used=BTreeSet::new();for m in &a.marks{let (x,y)=m.line.center(a.w,a.h);let mut matches=b.marks.iter().filter_map(|n|{let (u,v)=n.line.center(b.w,b.h);let distance=((x-u).powi(2)+(y-v).powi(2)).sqrt();let shape=(m.line.aspect()/n.line.aspect()).ln().abs();(distance<0.09&&shape<0.6).then_some((n,distance+shape*0.05))}).collect::<Vec<_>>();matches.sort_by(|x,y|x.1.total_cmp(&y.1));let Some((n,score))=matches.first()else{continue;};if matches.get(1).is_some_and(|x|(x.1-score).abs()<0.025)||!used.insert(n.id.clone()){continue;}
 let reverse=a.marks.iter().filter(|p|{let (u,v)=p.line.center(a.w,a.h);let (x,y)=n.line.center(b.w,b.h);((u-x).powi(2)+(v-y).powi(2)).sqrt()<0.09&&(p.line.aspect()/n.line.aspect()).ln().abs()<0.6}).count();if reverse!=1{continue;}
 out.push(json!({"beforeSource":a.root,"afterSource":b.root,"beforeCandidate":m.id,"afterCandidate":n.id,"beforeContrast":m.ratio,"afterContrast":n.ratio,"contrastDelta":n.ratio-m.ratio,"correspondence":"unique normalized position and similar observed shape","sameSemanticControlEstablished":false}));}
 out
}
pub(super) fn answer(s:&mut Interaction,_grant:&Value,cancel:&AtomicBool)->Result<bool,String>{
 let q=s.text.to_lowercase();let scope=["interface","screen","design","layout","app"].iter().any(|v|q.contains(v));let intent=["usability","readability","contrast","feedback","review","improve","quality","revision"].iter().any(|v|q.contains(v));if !scope||!intent{return Ok(false);}
 if cancel.load(std::sync::atomic::Ordering::Acquire){return Err("E_CANCELLED: visual interface feedback".into());}
 let rows=audits(s);if rows.is_empty()||rows.len()>2{return Ok(false);}let count=rows.iter().map(|a|a.marks.len()).sum::<usize>();let low=rows.iter().flat_map(|a|a.marks.iter()).filter(|m|m.ratio<4.5).count();let measured=rows.iter().map(|a|json!({"sourceRoot":a.root,"sampleWidth":a.w,"sampleHeight":a.h,"inspectedUniformSurfaces":a.surfaces,"candidates":entries(a)})).collect::<Vec<_>>();
 let compare=if rows.len()==2{comparisons(&rows[0],&rows[1])}else{vec![]};let mut text=format!("I measured {count} localized text-like raster groups across the selected interface image(s). {low} have foreground/background contrast below the 4.5:1 reference.");
 if count==0{text.push_str(" No reliable local readability candidate was established; a screenshot alone cannot identify actual interactive control semantics.");}
 for a in &rows{for m in a.marks.iter().filter(|m|m.ratio<4.5).take(4){if let Some(c)=proposal(m){text.push_str(&format!(" At sample ({},{}), {} on {} measures {:.2}:1. A proposed foreground {} reaches {:.2}:1 mathematically, with a conservative rendering margin; it has not been rendered.",m.line.l,m.line.t,m.fg.hex(),m.bg.hex(),m.ratio,c["proposedForeground"].as_str().unwrap_or(""),c["predictedContrast"].as_f64().unwrap_or(0.)));}}}
 if !compare.is_empty(){text.push_str(&format!(" I found {} uniquely corresponding raster groups across the two observed images; their measured contrast changes are retained.",compare.len()));}
 text.push_str(" These are measured pixel relationships, not proof of actual text content, touch-target size, DOM layout, application source identity, or overall usability.");
 let roots=rows.iter().map(|a|a.root.clone()).collect::<Vec<_>>();
 s.meaning=json!({"act":"visual-interface-feedback","composition":"exact-raster-interface-review/1","utteranceSource":s.source,"operandSources":roots});s.answers=json!({"status":"visual-interface-feedback","schema":"asterion.control.visual-interface-feedback/1","sourceAudits":measured,"comparisonCandidates":compare,"referenceContrast":4.5,"sourceRoots":roots,"actualRasterEvidenceObserved":true,"actualRevisedRenderObserved":false,"touchTargetEstablished":false,"verifiedDomLayout":false,"userFacingQualityEstablished":false,"externalEffectsAuthorized":false});
 s.responses.push(json!({"text":text}));s.phase="done".into();s.blocker=Value::Null;Ok(true)
}
