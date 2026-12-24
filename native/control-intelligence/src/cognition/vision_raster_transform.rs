//! Robust source-qualified raster alignment. Estimate a two-dimensional
//! affine relationship from distinctive original patch correspondences,
//! independently of any camera/object identity assumption.
use serde_json::{json,Value};use std::collections::BTreeMap;
use std::sync::atomic::{AtomicBool,Ordering};
#[derive(Clone,Copy)]pub(super) struct Transform{pub(super) coefficients:[f64;6],pub(super) width:usize,pub(super) height:usize,pub(super) support:usize,pub(super) error:f64,pub(super) affine:bool}
impl Transform{
 pub(super) fn translation(x:i32,y:i32,support:usize,w:usize,h:usize)->Self{Self{coefficients:[0.,0.,x as f64,0.,0.,y as f64],width:w,height:h,support,error:0.,affine:false}}
 pub(super) fn offset(&self,x:f64,y:f64)->(f64,f64){let nx=x/(self.width-1).max(1)as f64;let ny=y/(self.height-1).max(1)as f64;let a=self.coefficients;(a[0]*nx+a[1]*ny+a[2],a[3]*nx+a[4]*ny+a[5])}
 pub(super) fn target(&self,x:f64,y:f64)->(f64,f64){let(dx,dy)=self.offset(x,y);(x+dx,y+dy)}
 pub(super) fn after_bounds(&self,l:i32,t:i32,r:i32,b:i32)->[f64;4]{
  let corners=[self.target(l as f64,t as f64),self.target(r as f64,t as f64),self.target(l as f64,b as f64),self.target(r as f64,b as f64)];
  let left=corners.iter().map(|p|p.0).fold(f64::INFINITY,f64::min);let right=corners.iter().map(|p|p.0).fold(f64::NEG_INFINITY,f64::max);
  let top=corners.iter().map(|p|p.1).fold(f64::INFINITY,f64::min);let bottom=corners.iter().map(|p|p.1).fold(f64::NEG_INFINITY,f64::max);
  [(left/self.width as f64).clamp(0.,1.),(top/self.height as f64).clamp(0.,1.),(right/self.width as f64).clamp(0.,1.),(bottom/self.height as f64).clamp(0.,1.)]
 }
 pub(super) fn evidence(&self,work:u64)->Value{json!({"kind":if self.affine{"robust-affine-raster-alignment"}else{"robust-translation-raster-alignment"},"normalizedCoordinateOffsetCoefficients":self.coefficients,"sourceGridExtent":[self.width,self.height],"distinctiveInlierPatches":self.support,"meanInlierManhattanGridResidual":self.error,"actualAffineHypothesisComparisons":work,"physicalCameraTransformEstablished":false})}
}
#[derive(Clone,Copy)]pub(super) struct Correspondence{pub(super) x:f64,pub(super) y:f64,pub(super) dx:f64,pub(super) dy:f64,pub(super) quality:f64}
fn solve(mut a:[[f64;3];3],mut b:[f64;3])->Option<[f64;3]>{
 for i in 0..3{let pivot=(i..3).max_by(|&j,&k|a[j][i].abs().total_cmp(&a[k][i].abs()))?;
  if a[pivot][i].abs()<1e-8{return None}a.swap(i,pivot);b.swap(i,pivot);
  let v=a[i][i];for j in i..3{a[i][j]/=v;}b[i]/=v;
  for j in 0..3{if j==i{continue}let factor=a[j][i];for k in i..3{a[j][k]-=factor*a[i][k];}b[j]-=factor*b[i];}
 }
 b.iter().all(|v|v.is_finite()).then_some(b)
}
fn fit(rows:&[Correspondence],w:usize,h:usize)->Option<Transform>{
 if rows.len()<3{return None}
 let mut gram=[[0.;3];3];let mut rhs_x=[0.;3];let mut rhs_y=[0.;3];
 for p in rows{let z=[p.x/(w-1).max(1)as f64,p.y/(h-1).max(1)as f64,1.];
  for i in 0..3{rhs_x[i]+=z[i]*p.dx;rhs_y[i]+=z[i]*p.dy;for j in 0..3{gram[i][j]+=z[i]*z[j];}}
 }
 let a=solve(gram,rhs_x)?;let b=solve(gram,rhs_y)?;
 let ax=1.+a[0]/(w-1).max(1)as f64;let bx=a[1]/(h-1).max(1)as f64;let ay=b[0]/(w-1).max(1)as f64;let by=1.+b[1]/(h-1).max(1)as f64;
 let det=ax*by-bx*ay;
 if !(0.65..=1.45).contains(&ax)||!(0.65..=1.45).contains(&by)||bx.abs()>0.45||ay.abs()>0.45||!(0.4..=2.1).contains(&det){return None}
 Some(Transform{coefficients:[a[0],a[1],a[2],b[0],b[1],b[2]],width:w,height:h,support:0,error:0.,affine:true})
}
fn residual(t:&Transform,p:&Correspondence)->f64{let(dx,dy)=t.offset(p.x,p.y);(dx-p.dx).abs()+(dy-p.dy).abs()}
fn qualify(mut t:Transform,rows:&[Correspondence])->(Transform,Vec<Correspondence>){
 let mut errors=0.;let inliers=rows.iter().filter(|p|{let e=residual(&t,p);if e<=2.1{errors+=e;true}else{false}}).copied().collect::<Vec<_>>();
 t.support=inliers.len();t.error=if t.support==0{f64::INFINITY}else{errors/t.support as f64};(t,inliers)
}
pub(super) fn choose(rows:&[Correspondence],baseline:Option<Transform>,w:usize,h:usize,cancel:&AtomicBool)->Result<(Option<Transform>,u64),String>{
 if rows.len()<6{return Ok((baseline,0))}
 let mut spatial=BTreeMap::<(i32,i32),Correspondence>::new();
 for p in rows{let key=((p.x*5./w as f64)as i32,(p.y*5./h as f64)as i32);if spatial.get(&key).is_none_or(|old|p.quality>old.quality){spatial.insert(key,*p);}}
 let anchors=spatial.values().copied().collect::<Vec<_>>();let base=baseline.map(|t|qualify(t,rows).0);let mut best=None;let mut work=0u64;
 for i in 0..anchors.len(){for j in i+1..anchors.len(){for k in j+1..anchors.len(){
  if cancel.load(Ordering::Acquire){return Err("E_CANCELLED: original affine raster alignment".into())}
  let a=anchors[i];let b=anchors[j];let d=anchors[k];let area=((b.x-a.x)*(d.y-a.y)-(b.y-a.y)*(d.x-a.x)).abs()/(w*h)as f64;
  if area<0.035{continue;}let Some(t)=fit(&[a,b,d],w,h)else{continue;};work+=rows.len()as u64;
  let(t,inliers)=qualify(t,rows);if t.support<6||t.support*100<rows.len()*60{continue;}
  if best.as_ref().is_none_or(|(old,_):&(Transform,Vec<Correspondence>)|t.support>old.support||(t.support==old.support&&t.error<old.error)){best=Some((t,inliers));}
 }}}
 let Some((candidate,inliers))=best else{return Ok((base,work));};
 let candidate=fit(&inliers,w,h).map(|t|qualify(t,rows).0).filter(|a|a.support>=candidate.support.saturating_sub(1)).unwrap_or(candidate);
 let slopes=candidate.coefficients[0].abs()+candidate.coefficients[1].abs()+candidate.coefficients[3].abs()+candidate.coefficients[4].abs();
 let significant=slopes>=2.0;
 let improves=base.is_none_or(|old|candidate.support>=old.support+3||(candidate.support+1>=old.support&&old.error-candidate.error>=0.6));
 Ok((if significant&&improves{Some(candidate)}else{base},work))
}
