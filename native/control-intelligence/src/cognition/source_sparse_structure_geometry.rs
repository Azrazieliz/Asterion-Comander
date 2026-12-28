//! Whole-original-source sparse organization independent of horizontal/vertical
//! long-stroke density or a desired objective. A cheap contrast-grounded run
//! topology recovers diagonal/curved thin components, arbitrary enclosed
//! regions, compact anchors, and recurrent neighboring glyph geometry. The
//! result is observer-selection evidence, not an image or object class.
use super::{check,R};
use serde_json::{json,Value};
use sha2::{Digest,Sha256};
use std::{collections::BTreeMap,sync::atomic::AtomicBool};
type Rect=[usize;4];
#[derive(Default)]struct Bin{n:u64,border:u64,total:[u64;3]}
#[derive(Default)]pub(super) struct Palette{bins:BTreeMap<u16,Bin>,total:u64,border:u64}
impl Palette{
 pub(super) fn observe(&mut self,c:[u8;3],border:bool){let key=((c[0]as u16>>4)<<8)|((c[1]as u16>>4)<<4)|(c[2]as u16>>4);let e=self.bins.entry(key).or_default();e.n+=1;e.border+=u64::from(border);for (a,x)in e.total.iter_mut().zip(c){*a+=x as u64;}self.total+=1;self.border+=u64::from(border);}
 fn ground(&self)->Option<([f64;3],f64,f64,f64)>{let (_,mode)=self.bins.iter().max_by_key(|(_,b)|b.n)?;if self.total==0||self.border==0{return None;}let center=mode.total.map(|v|v as f64/mode.n as f64);let mut n=0u64;let mut border=0u64;let mut sum=[0u64;3];let mut extent=0f64;for b in self.bins.values(){let v=b.total.map(|v|v as f64/b.n as f64);let d=v.iter().zip(center).map(|(&x,y)|(x-y).abs()).fold(0.,f64::max);if d>22.{continue;}n+=b.n;border+=b.border;for(i,x)in b.total.iter().enumerate(){sum[i]+=x;}extent=extent.max(d);}let support=n as f64/self.total as f64;let border=border as f64/self.border as f64;if n==0||support<0.44||border<0.38{return None;}Some((sum.map(|x|x as f64/n as f64),support,border,(extent*1.6+20.).clamp(25.,57.)))}
}
#[derive(Clone,Copy)]struct Region{b:Rect,pixels:usize,border:bool}
#[derive(Default)]struct Runs{parents:Vec<usize>,region:Vec<Region>}
impl Runs{
 fn add(&mut self,l:usize,r:usize,y:usize,w:usize,h:usize)->usize{let id=self.parents.len();self.parents.push(id);self.region.push(Region{b:[l,y,r,y+1],pixels:r-l,border:l==0||r==w||y==0||y+1==h});id}
 fn root(&mut self,i:usize)->usize{let mut x=i;while self.parents[x]!=x{x=self.parents[x];}let mut j=i;while self.parents[j]!=j{let z=self.parents[j];self.parents[j]=x;j=z;}x}
 fn join(&mut self,a:usize,b:usize){let(mut x,mut y)=(self.root(a),self.root(b));if x==y{return;}if self.region[x].pixels<self.region[y].pixels{std::mem::swap(&mut x,&mut y);}let v=self.region[y];let r=&mut self.region[x];r.b=[r.b[0].min(v.b[0]),r.b[1].min(v.b[1]),r.b[2].max(v.b[2]),r.b[3].max(v.b[3])];r.pixels+=v.pixels;r.border|=v.border;self.parents[y]=x;}
 fn components(&self)->Vec<Region>{self.parents.iter().enumerate().filter(|(i,p)|*i==**p).map(|(i,_)|self.region[i]).collect()}
}
fn join_rows(graph:&mut Runs,old:&[(usize,usize,usize)],new:&[(usize,usize,usize)],diagonal:bool){let mut k=0;for &(l,r,id)in new{while k<old.len()&&if diagonal{old[k].1<l}else{old[k].1<=l}{k+=1;}let mut j=k;while j<old.len()&&if diagonal{old[j].0<=r}else{old[j].0<r}{graph.join(id,old[j].2);j+=1;}}}
fn width(b:Rect)->usize{b[2]-b[0]}fn height(b:Rect)->usize{b[3]-b[1]}fn area(b:Rect)->usize{width(b)*height(b)}
fn union(a:Rect,b:Rect)->Rect{[a[0].min(b[0]),a[1].min(b[1]),a[2].max(b[2]),a[3].max(b[3])]}
fn intersection(a:Rect,b:Rect)->usize{a[2].min(b[2]).saturating_sub(a[0].max(b[0]))*a[3].min(b[3]).saturating_sub(a[1].max(b[1]))}
fn center(b:Rect)->[f64;2]{[(b[0]+b[2])as f64*0.5,(b[1]+b[3])as f64*0.5]}
fn distinct(a:Rect,b:Rect)->bool{intersection(a,b)*100<area(a).min(area(b))*70}
fn normalized(r:Region)->Value{json!({"actualOriginalSourcePixelBounds":r.b,"actualOriginalRunComponentPixelCount":r.pixels,"actualOriginalRunComponentFillingFraction":r.pixels as f64/area(r.b).max(1)as f64,"actualOriginalRegionTouchesSourceBorder":r.border})}
/// Local comparable compact components along a measured axis, without
/// presuming word identity or requiring dense horizontal/vertical stroke rows.
/// Rotated and short line configurations remain real geometry candidates.
fn glyph_groups(regions:&[Region],w:usize,h:usize,work:u64,c:&AtomicBool)->R<(Vec<Value>,bool)>{
 let max=(w.min(h)/5).clamp(10,160);let mut glyphs=regions.iter().copied().filter(|r|!r.border&&r.pixels>=2&&r.pixels<=18000&&width(r.b)>=1&&height(r.b)>=2&&width(r.b).max(height(r.b))<=max&&width(r.b)<=height(r.b)*6&&height(r.b)<=width(r.b)*8).collect::<Vec<_>>();glyphs.sort_by_key(|r|(r.b[1],r.b[0]));
 let mut grid=BTreeMap::<(usize,usize),Vec<usize>>::new();let cell=(max/2).max(8);for(i,r)in glyphs.iter().enumerate(){let q=center(r.b);grid.entry((q[0]as usize/cell,q[1]as usize/cell)).or_default().push(i);}
 let mut graph=Runs::default();for(i,_)in glyphs.iter().enumerate(){graph.add(i,i+1,0,glyphs.len().max(1),1);}let mut comparisons=0u64;let cap=work.saturating_mul(8);let mut deferred=false;let mut links=Vec::new();
 for(i,a)in glyphs.iter().enumerate(){check(c)?;let ac=center(a.b);let s=width(a.b).max(height(a.b)).max(2);let range=(s*5).div_ceil(cell)+1;let key=(ac[0]as usize/cell,ac[1]as usize/cell);for yy in key.1.saturating_sub(range)..=(key.1+range).min(h/cell){for xx in key.0.saturating_sub(range)..=(key.0+range).min(w/cell){for &j in grid.get(&(xx,yy)).into_iter().flatten(){if j<=i{continue;}if comparisons>=cap{deferred=true;break;}comparisons+=1;let b=glyphs[j];let bc=center(b.b);let t=width(b.b).max(height(b.b)).max(2);if s.max(t)>s.min(t)*3{continue;}let dx=(ac[0]-bc[0]).abs();let dy=(ac[1]-bc[1]).abs();let d=dx.hypot(dy);if d<(s.min(t)as f64)*0.45||d>(s.max(t)as f64)*4.5||!distinct(a.b,b.b){continue;}
  // Comparable projection baseline along either axis, or diagonal
  // succession with comparable component extents. A later source observer
  // still decides actual letters/roles rather than trusting this grouping.
  let aligned=dx.min(dy)<(s.max(t)as f64)*0.45||dx>0.6*s.min(t)as f64&&dy>0.6*s.min(t)as f64&&dx.max(dy)<2.4*dx.min(dy);
  if !aligned{continue;}graph.join(i,j);links.push((i,j));
 }if deferred{break;}}if deferred{break;}}if deferred{break;}}
 let mut groups=BTreeMap::<usize,Vec<usize>>::new();for i in 0..glyphs.len(){groups.entry(graph.root(i)).or_default().push(i);}let mut edges_by_group=BTreeMap::<usize,usize>::new();for(a,_)in links{*edges_by_group.entry(graph.root(a)).or_default()+=1;}let mut out=vec![];for(root,ids)in &groups{if ids.len()<2{continue;}let b=ids.iter().map(|&i|glyphs[i].b).reduce(union).unwrap();let ink=ids.iter().map(|&i|glyphs[i].pixels).sum::<usize>();if area(b)==0||ink*100>area(b)*78{continue;}let edges=edges_by_group.get(root).copied().unwrap_or(0);if edges+1<ids.len(){continue;}out.push(json!({"actualOriginalSourcePixelBounds":b,"actualComparableDisjointOriginalComponentCount":ids.len(),"actualComparableOriginalComponentGeometryLinkCount":edges,"actualOriginalComponentInkPixels":ink,"actualOriginalComponentBounds":ids.iter().map(|&i|glyphs[i].b).collect::<Vec<_>>(),"actualConditionalGlyphOrganizationNotTextIdentity":true}));}Ok((out,deferred))
}

pub(super) fn analyze(rgb:&[u8],w:usize,h:usize,pin:&str,palette:&Palette,work:u64,memory:u64,c:&AtomicBool)->R<Value>{
 let Some((ground,support,border,threshold))=palette.ground()else{return Ok(json!({"schema":"asterion.control.original-sparse-source-run-topology/1","actualOriginalRasterSha256":pin,"actualOriginalSparseOrganizationSupported":false,"state":"source-ground-color-not-selectively-resolved","actualOtherSourceOrganizationNotExcluded":true}));};
 let n=w.checked_mul(h).ok_or("E_RESOURCE: native sparse source topology extent")?;if n as u64>work.saturating_mul(512)||n.checked_mul(3)!=Some(rgb.len()){return Ok(json!({"schema":"asterion.control.original-sparse-source-run-topology/1","actualOriginalRasterSha256":pin,"actualOriginalSparseOrganizationSupported":false,"state":"original-sparse-topology-source-work-deferred","actualOriginalSourcePixelCount":n,"actualOtherSourceOrganizationNotExcluded":true}));}
 let mut graph=[Runs::default(),Runs::default()];let mut prev:[Vec<(usize,usize,usize)>;2]=[vec![],vec![]];let mut fg=0usize;let mut hash=Sha256::new();
 let foreground=|y:usize,x:usize|{let i=(y*w+x)*3;let d=[(rgb[i]as f64-ground[0]).abs(),(rgb[i+1]as f64-ground[1]).abs(),(rgb[i+2]as f64-ground[2]).abs()];d.iter().copied().fold(0.,f64::max)>=threshold||d.iter().sum::<f64>()>=threshold*1.8};
 for y in 0..h{check(c)?;let mut rows:[Vec<(usize,usize,usize)>;2]=[vec![],vec![]];let mut l=0;let mut current=usize::from(foreground(y,0));for x in 1..=w{let next=if x==w{2}else{usize::from(foreground(y,x))};if next==current{continue;}let id=graph[current].add(l,x,y,w,h);rows[current].push((l,x,id));if current==1{fg+=x-l;for v in [y,l,x]{hash.update((v as u64).to_le_bytes());}}l=x;current=next;let cost=(graph[0].parents.len()+graph[1].parents.len())as u64*96;if cost>memory/3{return Ok(json!({"schema":"asterion.control.original-sparse-source-run-topology/1","actualOriginalRasterSha256":pin,"actualOriginalSparseOrganizationSupported":false,"state":"original-sparse-topology-run-memory-deferred","actualOriginalScannedRowsBeforeDeferral":y,"actualOtherSourceOrganizationNotExcluded":true}));}}
  // Eight-connected foreground preserves genuine diagonal paths; its dual
  // four-connected complement preserves enclosed interiors without falsely
  // leaking through one-pixel diagonal contours.
  for i in 0..2{join_rows(&mut graph[i],&prev[i],&rows[i],i==1);}prev=rows;
 }
 let foreground=graph[1].components();let background=graph[0].components();let fraction=fg as f64/n.max(1)as f64;let scale=(w.min(h)/75).max(10);let long=(w.min(h)/18).max(22);let mut anchors=vec![];let mut thin=vec![];let mut enclosed=vec![];
 for r in &background{let(bw,bh)=(width(r.b),height(r.b));if !r.border&&bw>=scale&&bh>=scale&&r.pixels*5>=area(r.b)&&area(r.b)<n*3/4{enclosed.push(*r);}}
 for r in &foreground{let(bw,bh)=(width(r.b),height(r.b));let diagonal=(bw as f64).hypot(bh as f64);let fill=r.pixels as f64/area(r.b).max(1)as f64;let aspect=bw.max(bh)as f64/bw.min(bh).max(1)as f64;if !r.border&&bw>=scale&&bh>=scale&&fill>=0.28&&aspect<=5.&&area(r.b)<n/4{anchors.push(*r);}if diagonal>=long as f64&&r.pixels as f64/diagonal<=(w.min(h)/70).max(4)as f64&&(fill<0.42||aspect>=5.){thin.push(*r);}}
 // Deduplicate enclosing shapes against a compact component of nearly the
 // same observed footprint, not against an imagined named entity.
 anchors.retain(|a|enclosed.iter().all(|b|distinct(a.b,b.b)));let (glyphs,glyph_deferred)=glyph_groups(&foreground,w,h,work,c)?;
 let mut large_glyph_groups=0usize;for r in &glyphs{if r["actualComparableDisjointOriginalComponentCount"].as_u64().unwrap_or(0)>=3{large_glyph_groups+=1;}}
 let anchor_count=anchors.len()+enclosed.len();let structured=fraction<=0.46&&((enclosed.len()>=2&&(!thin.is_empty()||!glyphs.is_empty()))||(anchor_count>=2&&(!thin.is_empty()||large_glyph_groups>=1))||(thin.len()>=2&&glyphs.len()>=2)||(large_glyph_groups>=2&&glyphs.len()>=2));
 let mut direct=enclosed.iter().chain(&anchors).map(|r|r.b).collect::<Vec<_>>();direct.extend(glyphs.iter().filter_map(|r|serde_json::from_value::<[usize;4]>(r["actualOriginalSourcePixelBounds"].clone()).ok()));
 let envelope=direct.iter().copied().chain(thin.iter().map(|r|r.b)).reduce(union);let total_direct=direct.len();direct.sort_by_key(|b|std::cmp::Reverse(area(*b)));direct.truncate(usize::try_from(memory/24/128).unwrap_or(usize::MAX));let receipt=|r:&Region|normalized(*r);let source_pin=format!("{:x}",hash.finalize());
 let mut body=json!({"schema":"asterion.control.original-sparse-source-run-topology/1","actualOriginalRasterSha256":pin,"actualOriginalRasterDimensions":[w,h],"actualOriginalRawPixelScanComplete":true,"actualOriginalSourcePixelCount":n,"actualSourceDominantGroundRgb":ground,"actualSampledGroundSupport":support,"actualSampledBorderGroundSupport":border,"actualSourceContrastThreshold":threshold,"actualOriginalContrastForegroundRunSha256":source_pin,"actualOriginalForegroundPixelFraction":fraction,"actualOriginalForegroundConnectedComponentCount":foreground.len(),"actualOriginalEnclosedBackgroundRegionCount":enclosed.len(),"actualOriginalCompactAnchorCandidateCount":anchors.len(),"actualOriginalThinArbitraryOrientationComponentCount":thin.len(),"actualOriginalComparableGlyphGeometryGroupCount":glyphs.len(),"actualOriginalIndependentSparseStructureRegionBounds":direct,"actualOriginalIndependentSparseStructureRegionCount":total_direct,"actualOriginalSparseStructureEnvelope":envelope,"actualOriginalSparseOrganizationSupported":structured,"actualGlyphComparisonResourceDeferred":glyph_deferred,"actualOtherSourceOrganizationNotExcluded":true,"actualNoClassTextOrCausalityEstablished":true});
 // Keep actual source witness groups under the source memory grant without
 // silently discarding their measured total count or qualification status.
 let mut retained=0u64;for(key,rows)in [("actualOriginalEnclosedRegionEvidence",enclosed.iter().map(receipt).collect::<Vec<_>>()),("actualOriginalCompactAnchorEvidence",anchors.iter().map(receipt).collect::<Vec<_>>()),("actualOriginalThinComponentEvidence",thin.iter().map(receipt).collect::<Vec<_>>()),("actualOriginalComparableGlyphGeometryEvidence",glyphs)]{let total=rows.len();let mut admitted=vec![];for row in rows{let cost=serde_json::to_vec(&row).map_err(|e|e.to_string())?.len()as u64*4;if retained.saturating_add(cost)>memory/12{continue;}retained+=cost;admitted.push(row);}body[key]=json!({"actualRetainedSourceEvidence":admitted,"actualOriginalEvidenceCandidateCount":total});}
 Ok(body)
}
