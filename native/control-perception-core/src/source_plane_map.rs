//! Common original-source image-plane map algebra. A perspective map is
//! a conditional registration of actually observed image coordinates, not
//! camera calibration, a depth model or physical object correspondence.
use serde_json::Value;
pub type Point=[f64;2];
#[derive(Clone,Debug)]
pub enum PlaneMap{Affine([f64;6]),Projective{normalized:[f64;8],extent:Point}}
fn cross(a:Point,b:Point,c:Point)->f64{(b[0]-a[0])*(c[1]-a[1])-(b[1]-a[1])*(c[0]-a[0])}
fn normalized(p:Point,e:Point)->Point{let s=e[0].max(e[1]);[(p[0]-e[0]*0.5)/s,(p[1]-e[1]*0.5)/s]}
fn valid_extent(e:Point)->bool{e.iter().all(|v|v.is_finite()&&*v>0.)}
fn finite(p:Point)->bool{p.iter().all(|v|v.is_finite())}
/// Exact four-correspondence normalized homography hypothesis, solving its
/// eight independent coefficients by scaled pivoted Gaussian elimination.
/// Every source and target triple must have independent planar geometry.
pub fn fit_projective(rows:[[Point;2];4],extent:Point)->Option<PlaneMap>{
 if !valid_extent(extent)||rows.iter().flatten().any(|p|!finite(*p)){return None;}let p=rows.map(|r|normalized(r[0],extent));let q=rows.map(|r|normalized(r[1],extent));for i in 0..4{for j in i+1..4{for k in j+1..4{if cross(p[i],p[j],p[k]).abs()<=1e-5||cross(q[i],q[j],q[k]).abs()<=1e-5{return None;}}}}
 let mut a=[[0.;9];8];for i in 0..4{let[x,y]=p[i];let[u,v]=q[i];a[i*2]=[x,y,1.,0.,0.,0.,-u*x,-u*y,u];a[i*2+1]=[0.,0.,0.,x,y,1.,-v*x,-v*y,v];}
 for k in 0..8{let pivot=(k..8).max_by(|&i,&j|a[i][k].abs().total_cmp(&a[j][k].abs()))?;if a[pivot][k].abs()<1e-9{return None;}a.swap(k,pivot);let divisor=a[k][k];for j in k..9{a[k][j]/=divisor;}let row=a[k];for i in 0..8{if i==k{continue;}let m=a[i][k];for j in k..9{a[i][j]-=m*row[j];}}}
 let x=std::array::from_fn(|i|a[i][8]);let map=PlaneMap::Projective{normalized:x,extent};if !map.well_conditioned(){return None;}let tolerance=extent[0].max(extent[1])*1e-6;for row in rows{let z=map.point(row[0])?;if (z[0]-row[1][0]).hypot(z[1]-row[1][1])>tolerance{return None;}}Some(map)
}
impl PlaneMap{
 pub fn is_projective(&self)->bool{matches!(self,Self::Projective{..})}
 pub fn affine_coefficients(&self)->Option<[f64;6]>{if let Self::Affine(m)=self{Some(*m)}else{None}}
 pub fn projective_coefficients(&self)->Option<[f64;8]>{if let Self::Projective{normalized,..}=self{Some(*normalized)}else{None}}
 pub fn point(&self,p:Point)->Option<Point>{if !finite(p){return None;}let z=match self{Self::Affine(m)=>[m[0]*p[0]+m[1]*p[1]+m[2],m[3]*p[0]+m[4]*p[1]+m[5]],Self::Projective{normalized:m,extent:e}=>{let [x,y]=normalized(p,*e);let den=m[6]*x+m[7]*y+1.;if !den.is_finite()||den<=1e-9*(1.+(m[6]*x).abs()+(m[7]*y).abs()){return None;}let s=e[0].max(e[1]);[(m[0]*x+m[1]*y+m[2])*s/den+e[0]*0.5,(m[3]*x+m[4]*y+m[5])*s/den+e[1]*0.5]}};finite(z).then_some(z)}
 pub fn well_conditioned(&self)->bool{match self{Self::Affine(m)=>m.iter().all(|v|v.is_finite()),Self::Projective{normalized:m,extent:e}=>{if !valid_extent(*e)||m.iter().any(|v|!v.is_finite()){return false;}let d=m[0]*(m[4]-m[5]*m[7])-m[1]*(m[3]-m[5]*m[6])+m[2]*(m[3]*m[7]-m[4]*m[6]);if d.abs()<1e-8||!d.is_finite(){return false;}for x in [0.,e[0]]{for y in [0.,e[1]]{if self.point([x,y]).is_none(){return false;}}}true}}}
 pub fn from_receipt(row:&Value,extent:Point)->Option<Self>{if !valid_extent(extent){return None;}let map=if row["conditionalImagePlaneRegistrationModelFamily"]=="projective"{if row["actualOriginalProjectiveNormalizationExtent"]!=serde_json::json!(extent){return None;}let m:[f64;8]=serde_json::from_value(row["conditionalOriginalSourceNormalizedProjectivePixelMap"].clone()).ok()?;if !row["conditionalOriginalSourceAffinePixelMap"].is_null(){return None;}Self::Projective{normalized:m,extent}}else{let m:[f64;6]=serde_json::from_value(row["conditionalOriginalSourceAffinePixelMap"].clone()).ok()?;Self::Affine(m)};map.well_conditioned().then_some(map)}
 /// Linear fractional functions have extrema over a guarded rectangle at
 /// its corners when the denominator remains positive throughout it.
 pub fn normalized_bounds(&self,b:[f64;4],extent:Point,support:Option<&[Point]>)->Option<[f64;4]>{if !valid_extent(extent)||b.iter().any(|v|!v.is_finite())||b[0]>b[2]||b[1]>b[3]{return None;}let mut out=[f64::INFINITY,f64::INFINITY,f64::NEG_INFINITY,f64::NEG_INFINITY];for x in [b[0],b[2]]{for y in [b[1],b[3]]{let p=[x*extent[0],y*extent[1]];if self.is_projective()&&!support.is_some_and(|h|inside_support(h,p)){return None;}let z=self.point(p)?;for k in 0..2{let v=z[k]/extent[k];out[k]=out[k].min(v);out[k+2]=out[k+2].max(v);}}}Some(out)}
}
/// Convex observed support of independently held inlier source patches.
pub fn support_hull(mut p:Vec<Point>)->Option<Vec<Point>>{if p.iter().any(|v|!finite(*v)){return None;}p.sort_by(|a,b|a[0].total_cmp(&b[0]).then(a[1].total_cmp(&b[1])));p.dedup();if p.len()<3{return None;}let mut lower=Vec::new();let mut upper=Vec::new();for &v in &p{while lower.len()>=2&&cross(lower[lower.len()-2],lower[lower.len()-1],v)<=0.{lower.pop();}lower.push(v);}for &v in p.iter().rev(){while upper.len()>=2&&cross(upper[upper.len()-2],upper[upper.len()-1],v)<=0.{upper.pop();}upper.push(v);}lower.pop();upper.pop();lower.extend(upper);if lower.len()<3{return None;}let area=(0..lower.len()).map(|i|{let a=lower[i];let b=lower[(i+1)%lower.len()];a[0]*b[1]-b[0]*a[1]}).sum::<f64>()*0.5;(area>1e-6).then_some(lower)}
pub fn inside_support(h:&[Point],p:Point)->bool{h.len()>=3&&finite(p)&&h.iter().all(|v|finite(*v))&&(0..h.len()).all(|i|cross(h[i],h[(i+1)%h.len()],p)>=-1e-7)}
pub fn projective_support(row:&Value,map:&PlaneMap)->Option<Vec<Point>>{if !map.is_projective(){return None;}let h:Vec<Point>=serde_json::from_value(row["actualOriginalProjectiveHeldInlierSourceSupportHull"].clone()).ok()?;if support_hull(h.clone()).as_ref()!=Some(&h){return None;}Some(h)}

