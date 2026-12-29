//! Shape abstraction measured from the exact segmentation membership, without
//! a category dictionary or learned image-label score. Run connectivity and
//! normalized central moments preserve different structure under recoloring,
//! translation, scale and rotation. They describe the observed mask only.
use serde_json::{json, Map, Value};
use std::{collections::BTreeMap, sync::atomic::{AtomicBool, Ordering}};

type R<T> = Result<T, String>;
type Span = (usize, usize);
#[path="source_mask_scale_space.rs"] mod source_mask_scale_space;
#[path="source_mask_contour.rs"] mod source_mask_contour;
#[path="source_mask_thin_graph.rs"] mod source_mask_thin_graph;
pub use source_mask_contour::ContourProfile;
use crate::source_observed_table::{Column,Inventory,Role,Table};
use std::collections::BTreeSet;
const SCHEMA: &str = "asterion.control.original-membership-invariant-structure/1";
const SHARED_SCHEMA:&str="asterion.control.exact-original-shared-membership-run-algebra/1";
pub(super) fn shared_state(counts:[u64;4],outside:[u64;2])->&'static str{
 let [both,first,second,_]=counts;let union=both.saturating_add(first).saturating_add(second);let a=both.saturating_add(first);let b=both.saturating_add(second);if union==0||a==0||b==0{return "competing-source-membership-extents-unresolved";}
 let iou=both as f64/union as f64;let contained=[both as f64/a as f64,both as f64/b as f64];let coverage=[a as f64/a.saturating_add(outside[0]) as f64,b as f64/b.saturating_add(outside[1]) as f64];
 // Compare every available original membership pixel, not the sampled
 // landmark lattice. Shared support alone cannot identify large unseen
 // portions of a source role; require actual observed member coverage.
 if iou>=0.62&&coverage.iter().all(|v|*v>=0.65){"recurring-source-membership-overlap"}
 else if contained[0]>=0.82&&contained[1]<0.65&&coverage[0]>=0.82{"first-observed-membership-partly-contained-by-second"}
 else if contained[1]>=0.82&&contained[0]<0.65&&coverage[1]>=0.82{"second-observed-membership-partly-contained-by-first"}
 else if iou<0.06&&first>0&&second>0&&coverage.iter().all(|v|*v>=0.5){"distinct-observed-source-memberships"}
 else{"competing-source-membership-extents-unresolved"}
}
pub(super) fn shared_receipt_digest(v:&Value)->String{use sha2::{Digest,Sha256};format!("{:x}",Sha256::digest(serde_json::to_vec(v).unwrap_or_default()))}
fn pin(v:&Value)->bool{v.as_str().is_some_and(|x|x.len()==64&&x.bytes().all(|b|b.is_ascii_hexdigit()))}
fn rect(v:&Value,w:u64,h:u64)->Option<[u64;4]>{let b:[u64;4]=serde_json::from_value(v.clone()).ok()?;(b[0]<b[2]&&b[1]<b[3]&&b[2]<=w&&b[3]<=h).then_some(b)}
/// Revalidate the exact shared run algebra carried by an original source
/// comparison. This receipt is geometry of two observed masks, not a
/// declaration of physical identity or the unobserved out-of-tile region.
pub fn exact_shared_membership_state(comparison:&Value)->Option<&'static str>{
 let v=&comparison["actualExactOriginalSharedMembershipAlgebra"];if v["schema"]!=SHARED_SCHEMA||v["actualAllSharedOriginalMembershipPixelsCompared"]!=true||v["actualUnobservedCounterpartMembershipNotInferred"]!=true||v["physicalObjectIdentityOrCompleteExtentEstablished"]!=false||!pin(&v["actualExactOriginalSharedMembershipAlgebraSha256"]){return None;}
 let mut payload=v.clone();let sha=payload.as_object_mut()?.remove("actualExactOriginalSharedMembershipAlgebraSha256")?;if sha.as_str()!=Some(shared_receipt_digest(&payload).as_str()){return None;}
 let extent:[u64;2]=serde_json::from_value(v["actualOriginalRasterExtent"].clone()).ok()?;let(w,h)=(extent[0],extent[1]);let b=rect(&v["actualExactSharedObservedOriginalPixelBounds"],w,h)?;if comparison["actualSharedObservedOriginalPixelBounds"]!=json!(b)||comparison["conditionalMembershipObserverScope"]!="exact-shared-original-pixel-observer-scope"{return None;}
 let source=v["actualOriginalSourceRasterSha256"].as_str()?;if !pin(&v["actualOriginalSourceRasterSha256"]){return None;}
 let mut total_members=[0u64;2];for(i,observer)in [&comparison["actualFirstSourceMembershipObserverReceipt"],&comparison["actualSecondSourceMembershipObserverReceipt"]].into_iter().enumerate(){if observer["sourceMembershipAuthority"]!="exact-original-source-tile-membership"||observer["projectedCoarseMembershipNotOriginalPixelMask"]!=false||observer["actualSourceMembershipObserverRasterSha256"].as_str()!=Some(source)||observer["actualOriginalRasterExtent"]!=json!(extent)||observer["actualSourceMembershipMaskSha256"]!=v["actualOriginalSourceMaskDigests"][i]||!pin(&v["actualOriginalSourceMaskDigests"][i]){return None;}let origin=rect(&observer["actualSourceMembershipOriginalCoordinateBounds"],w,h)?;let local:[u64;2]=serde_json::from_value(observer["actualSourceMembershipObserverExtent"].clone()).ok()?;if local!=[origin[2]-origin[0],origin[3]-origin[1]]||b[0]<origin[0]||b[1]<origin[1]||b[2]>origin[2]||b[3]>origin[3]{return None;}total_members[i]=observer["actualMembershipObserverPixelCount"].as_u64()?;if total_members[i]==0||total_members[i]>local[0].checked_mul(local[1])?{return None;}}
 if v["actualOriginalMaskObservedMemberCounts"]!=json!(total_members)||!pin(&v["actualFitOriginalMembershipRunDigest"])||!pin(&v["actualHeldOriginalMembershipRunDigest"]){return None;}
 let fit:[u64;4]=serde_json::from_value(v["actualExactFitOriginalMembershipCounts"].clone()).ok()?;let held:[u64;4]=serde_json::from_value(v["actualExactHeldOriginalMembershipCounts"].clone()).ok()?;let mut combined=[0u64;4];for i in 0..4{combined[i]=fit[i].checked_add(held[i])?;}
 let area=(b[2]-b[0]).checked_mul(b[3]-b[1])?;let first_partition=area/2+u64::from(area%2==1&&((b[0]&1)^(b[1]&1))==0);let ftotal=fit.iter().try_fold(0u64,|sum,n|sum.checked_add(*n))?;let htotal=held.iter().try_fold(0u64,|sum,n|sum.checked_add(*n))?;if ftotal!=first_partition||htotal!=area-first_partition||v["actualExactSharedOriginalMembershipCounts"]!=json!(combined){return None;}
 let used=[combined[0].checked_add(combined[1])?,combined[0].checked_add(combined[2])?];let outside=[total_members[0].checked_sub(used[0])?,total_members[1].checked_sub(used[1])?];if v["actualKnownOriginalMaskMembershipOutsideSharedObservationCounts"]!=json!(outside){return None;}
 let state=shared_state(combined,outside);(v["actualExactSharedMembershipRelationship"].as_str()==Some(state)&&comparison["conditionalSourceMembershipRelationship"].as_str()==Some(state)).then_some(state)
}
fn check(c: &AtomicBool) -> R<()> {
    if c.load(Ordering::Acquire) { Err("E_CANCELLED: original membership structure".into()) } else { Ok(()) }
}

/// The graph is over original horizontal foreground (or complement) runs.
/// Foreground uses four-connectivity and complement uses its eight-connected
/// dual, so diagonally touching foreground corners cannot enclose a false hole.
#[derive(Default)]
struct RunGraph { parent: Vec<usize>, size: Vec<usize>, exterior: Vec<bool> }
impl RunGraph {
    fn add(&mut self, area: usize, exterior: bool) -> usize {
        let id = self.parent.len(); self.parent.push(id); self.size.push(area); self.exterior.push(exterior); id
    }
    fn root(&mut self, id: usize) -> usize {
        let mut r = id;
        while self.parent[r] != r { r = self.parent[r]; }
        let mut a = id;
        while self.parent[a] != a { let next = self.parent[a]; self.parent[a] = r; a = next; }
        r
    }
    fn join(&mut self, a: usize, b: usize) {
        let (mut x, mut y) = (self.root(a), self.root(b));
        if x == y { return; }
        if self.size[x] < self.size[y] { std::mem::swap(&mut x, &mut y); }
        self.parent[y] = x;
        self.size[x] += self.size[y];
        self.exterior[x] |= self.exterior[y];
    }
    fn components(&self, enclosed_only: bool) -> Vec<usize> {
        let mut areas = self.parent.iter().enumerate().filter(|(i,p)| *i == **p && (!enclosed_only || !self.exterior[*i])).map(|(i,_)| self.size[i]).collect::<Vec<_>>();
        areas.sort_unstable_by(|a,b| b.cmp(a)); areas
    }
}

fn connectivity(rows: &[Vec<Span>], bbox: [usize;4], complement: bool, cancel: &AtomicBool) -> R<Vec<usize>> {
    let [x0,y0,x1,y1] = bbox;
    let mut graph = RunGraph::default();
    let mut previous: Vec<(Span,usize)> = Vec::new();
    for y in y0..y1 {
        check(cancel)?;
        let mut spans = Vec::<Span>::new();
        if complement {
            let mut cursor = x0;
            for &(l,r) in &rows[y] {
                if cursor < l { spans.push((cursor,l)); }
                cursor = r;
            }
            if cursor < x1 { spans.push((cursor,x1)); }
        } else {
            for &(l,r) in &rows[y] {
                if let Some(last) = spans.last_mut().filter(|z| z.1 == l) { last.1 = r; } else { spans.push((l,r)); }
            }
        }
        let current = spans.into_iter().map(|(l,r)| {
            let outside = l == x0 || r == x1 || y == y0 || y+1 == y1;
            ((l,r),graph.add(r-l,outside))
        }).collect::<Vec<_>>();
        let mut start = 0;
        for &((l,r),id) in &current {
            while start < previous.len() && if complement { previous[start].0.1 < l } else { previous[start].0.1 <= l } { start += 1; }
            let mut k = start;
            while k < previous.len() && if complement { previous[k].0.0 <= r } else { previous[k].0.0 < r } {
                graph.join(id,previous[k].1); k += 1;
            }
        }
        previous = current;
    }
    Ok(graph.components(complement))
}

/// Hu's seven moment invariants from exact pixel-center integrals. Do not
/// perform a resized binary-mask approximation (which could erase cavities).
/// Reflection changes the sign of the final invariant; a later comparison
/// may explicitly permit that transformation without losing its evidence.
fn central_moments(rows: &[Vec<Span>], area: f64, center: [f64;2], c: &AtomicBool) -> R<([f64;7],[f64;2])> {
    let [cx,cy] = center;
    let mut mu = [0f64;7];
    let mut fourth=[0f64;5];
    for (y,runs) in rows.iter().enumerate() {
        check(c)?;
        let dy = y as f64 + 0.5 - cy;
        for &(l,r) in runs {
            let n = (r-l) as f64;
            let dx = (l+r) as f64 * 0.5 - cx;
            // Sum of exact centered equally spaced pixel-center powers.
            let v = n * (n*n-1.) / 12.;
            let sx = n*dx;
            let xx = n*dx*dx+v;
            let xxx = n*dx*dx*dx+3.*dx*v;
            let x4 = n*dx.powi(4)+6.*dx*dx*v+n*(n*n-1.)*(3.*n*n-7.)/240.;
            fourth[0]+=x4; fourth[1]+=xxx*dy; fourth[2]+=xx*dy*dy;
            fourth[3]+=sx*dy.powi(3); fourth[4]+=n*dy.powi(4);
            mu[0] += xx; mu[1] += sx*dy; mu[2] += n*dy*dy;
            mu[3] += xxx; mu[4] += xx*dy; mu[5] += sx*dy*dy; mu[6] += n*dy*dy*dy;
        }
    }
    let [m40,m31,m22,m13,m04]=fourth;
    let radial4=m40+2.*m22+m04;
    let radial2=mu[0]+mu[2];
    // Observe fourth-order radial concentration and angular harmonic power.
    // A circular and a fourfold-symmetric contour can share nearly identical
    // low-order Hu moments; this channel can distinguish them without names.
    let angular4=(m40-6.*m22+m04).hypot(4.*(m31-m13));
    let higher=[if radial2>0.{area*radial4/(radial2*radial2)}else{0.},if radial4>0.{(angular4/radial4).clamp(0.,1.)}else{0.}];
    for z in &mut mu[..3] { *z /= area*area; }
    for z in &mut mu[3..] { *z /= area.powf(2.5); }
    let [e20,e11,e02,e30,e21,e12,e03] = mu;
    let (a,b,c,d) = (e30-3.*e12,3.*e21-e03,e30+e12,e21+e03);
    Ok(([
        e20+e02,
        (e20-e02).powi(2)+4.*e11.powi(2),
        a*a+b*b, c*c+d*d,
        a*c*(c*c-3.*d*d)+b*d*(3.*c*c-d*d),
        (e20-e02)*(c*c-d*d)+4.*e11*c*d,
        b*c*(c*c-3.*d*d)-a*d*(3.*c*c-d*d),
    ],higher))
}

/// Exact per-mask topology and size-normalized component/cavity structure.
/// The observer boundary is distinct from an artificial tight membership box:
/// touching the former leaves the complete extent of that mask unresolved.
pub(super) fn measure(rows: &[Vec<Span>], extent: [usize;2], bbox: [usize;4], area: f64,
                      center: [f64;2], cancel: &AtomicBool) -> R<Map<String,Value>> {
    if area <= 0. || bbox[0] >= bbox[2] || bbox[1] >= bbox[3] || bbox[2] > extent[0] || bbox[3] > extent[1] || rows.len() != extent[1] {
        return Err("E_INTEGRITY: original invariant structure extent".into());
    }
    let fg = connectivity(rows,bbox,false,cancel)?;
    let holes = connectivity(rows,bbox,true,cancel)?;
    let observed_area: usize = fg.iter().sum();
    if observed_area as f64 != area { return Err("E_INTEGRITY: original membership graph area".into()); }
    let hole_area = holes.iter().sum::<usize>() as f64;
    let (moments,higher) = central_moments(rows, area, center, cancel)?;
    let closed = bbox[0] > 0 && bbox[1] > 0 && bbox[2] < extent[0] && bbox[3] < extent[1];
    let largest = fg.first().copied().unwrap_or(0) as f64 / area;
    let void_fraction = hole_area/(hole_area+area);
    let largest_void = holes.first().copied().unwrap_or(0) as f64/(hole_area+area);
    let components_energy = fg.iter().map(|&a| (a as f64/area).powi(2)).sum::<f64>();
    let hole_energy = holes.iter().map(|&a| (a as f64/(hole_area+area)).powi(2)).sum::<f64>();
    let mut out = Map::new();
    out.insert("actualOriginalMembershipInvariantStructureSchema".into(),json!(SCHEMA));
    out.insert("actualObserverMembershipTopologyClosedInObservedWindow".into(),json!(closed));
    out.insert("actualObserverMembershipTopologyWitness".into(),json!({
        "actualForegroundConnectivity":4,"actualBackgroundConnectivity":8,
        "actualObservedConnectedComponentCount":fg.len(),"actualObservedEnclosedComplementCount":holes.len(),
        "actualLargestObservedComponentAreaFraction":largest,
        "actualObservedEnclosedComplementAreaFraction":void_fraction,
        "actualLargestEnclosedComplementAreaFraction":largest_void,
        "actualForegroundComponentAreaConcentration":components_energy,
        "actualEnclosedComplementAreaConcentration":hole_energy,
        "actualObserverExtentTouchingBoundary":!closed,
        "conditionalObservedMembershipNotPhysicalObjectOrHoleCount":true,
    }));
    // Only closed observer membership supplies comparable whole-mask scalar
    // propositions. Never materialize unknown truncated extent as zero holes.
    if closed {
        for (k,v) in [
            ("actualObserverMembershipConnectedComponentCount",json!(fg.len())),
            ("actualObserverMembershipEnclosedComplementCount",json!(holes.len())),
            ("actualObserverMembershipEulerCharacteristic",json!(fg.len() as i64-holes.len() as i64)),
            ("actualObserverMembershipLargestComponentAreaFraction",json!(largest)),
            ("actualObserverMembershipEnclosedComplementAreaFraction",json!(void_fraction)),
            ("actualObserverMembershipLargestEnclosedComplementAreaFraction",json!(largest_void)),
            ("actualObserverMembershipComponentAreaConcentration",json!(components_energy)),
            ("actualObserverMembershipEnclosedComplementAreaConcentration",json!(hole_energy)),
        ] { out.insert(k.into(),v); }
        if higher.iter().all(|v|v.is_finite()) {
            out.insert("actualObserverMembershipRadialFourthMomentConcentration".into(),json!(higher[0]));
            out.insert("actualObserverMembershipFourthAngularHarmonicPower".into(),json!(higher[1]));
        }
        for (i,&v) in moments.iter().enumerate() {
            if v.is_finite() { out.insert(format!("actualObserverMembershipHuInvariant{}",i+1),json!(v)); }
        }
    }
    Ok(out)
}

/// Extend the same exact closed membership measurement without invalidating
/// its previously available topology when the scale-space work is deferred.
pub(super) fn measure_with_scale_space(rows:&[Vec<Span>],extent:[usize;2],bbox:[usize;4],area:f64,center:[f64;2],perimeter:usize,source:&str,mask:&str,origin:[usize;4],budget:&mut u64,workspace:u64,cancel:&AtomicBool)->R<Map<String,Value>>{
    let mut out=measure(rows,extent,bbox,area,center,cancel)?;
    out.insert("actualOriginalMembershipDistanceBinding".into(),json!({"originalRasterSha256":source,"exactMaskSha256":mask,"originalCoordinateBounds":origin}));
    let contour=match source_mask_contour::observe(rows,extent,perimeter,&out["actualOriginalMembershipDistanceBinding"],budget,workspace,cancel){Ok(v)=>v,Err(e) if e.starts_with("E_RESOURCE")=>json!({"schema":"asterion.control.original-mask-observed-directed-contours/1","state":"resource-deferred-original-contour-allocation","actualCompleteObservedMaskBoundaryTraced":false,"unobservedBoundaryNotAbsenceOrClosure":true}),Err(e)=>return Err(e)};
    out.insert("actualOriginalObservedDirectedContourStructure".into(),contour);
    let scale_space=if out["actualObserverMembershipTopologyClosedInObservedWindow"]==true {
        let components=out["actualObserverMembershipConnectedComponentCount"].as_u64().ok_or("E_INTEGRITY: original closed topology component count")? as usize;
        match source_mask_scale_space::measure_scale(rows,bbox,area as usize,components,&out["actualOriginalMembershipDistanceBinding"],budget,workspace,cancel){
            Ok(v)=>v,Err(e) if e.starts_with("E_RESOURCE")=>json!({"schema":"asterion.control.original-mask-euclidean-thickness-scale-space/1","actualCompleteOriginalMembershipDistanceFieldEstablished":false,"state":"resource-deferred-original-mask-distance-allocation","actualResourceBlocker":e,"unknownScaleSpaceNotZeroStructure":true}),Err(e)=>return Err(e),
        }
    }else{json!({"schema":"asterion.control.original-mask-euclidean-thickness-scale-space/1","actualCompleteOriginalMembershipDistanceFieldEstablished":false,"state":"unresolved-open-original-observer-membership","unknownScaleSpaceNotZeroStructure":true})};
    out.insert("actualOriginalMembershipDistanceFieldScaleSpace".into(),scale_space);
    let graph=if out["actualObserverMembershipTopologyClosedInObservedWindow"]==true {let components=out["actualObserverMembershipConnectedComponentCount"].as_u64().ok_or("E_INTEGRITY: observed branch component count")?;let holes=out["actualObserverMembershipEnclosedComplementCount"].as_u64().ok_or("E_INTEGRITY: observed branch complement count")?;match source_mask_thin_graph::measure(rows,bbox,area as u64,components,holes,&out["actualOriginalMembershipDistanceBinding"],budget,workspace,cancel){Ok(v)=>v,Err(e)if e.starts_with("E_RESOURCE")=>json!({"schema":"asterion.control.original-visible-membership-branch-graph/1","state":"resource-deferred-visible-branch-graph-allocation","actualCompleteVisibleMembershipBranchGraphEstablished":false,"actualResourceBlocker":e,"actualDeferredOrOpenGraphNotEmptyStructure":true,"physicalObjectSkeletonEstablished":false}),Err(e)=>return Err(e)}}else{source_mask_thin_graph::unavailable()};
    out.insert("actualOriginalVisibleMembershipBranchGraph".into(),graph);Ok(out)
}

/// Reusable non-label structure representation for native acquisition and
/// comparison. The input must be an exact original-scale closed mask receipt.
/// Shape and topology remain separate; neither should be confused with color
/// or a current semantic label in learned similarity or correspondence.
#[derive(Clone, Debug)]
pub struct InvariantProfile { topology: [f64;7], moments: [f64;7], higher:[f64;2], scale_space:Option<BTreeMap<String,f64>>, branch_graph:Option<BTreeMap<String,f64>> }
impl InvariantProfile {
    pub fn from_shape(shape: &Value) -> Option<Self> {
        if shape["actualOriginalMembershipInvariantStructureSchema"] != SCHEMA || shape["actualOriginalScaleMembership"] != true || shape["actualExactObserverMembershipNotConfirmedObjectOutline"] != true || shape["actualObserverMembershipTopologyClosedInObservedWindow"] != true { return None; }
        let n = |k: &str| shape[k].as_f64().filter(|x| x.is_finite());
        let components=n("actualObserverMembershipConnectedComponentCount")?;
        let holes=n("actualObserverMembershipEnclosedComplementCount")?;
        let mut topology=[components,holes,n("actualObserverMembershipLargestComponentAreaFraction")?,n("actualObserverMembershipEnclosedComplementAreaFraction")?,n("actualObserverMembershipLargestEnclosedComplementAreaFraction")?,n("actualObserverMembershipComponentAreaConcentration")?,n("actualObserverMembershipEnclosedComplementAreaConcentration")?];
        if components < 1. || holes < 0. || components.fract()!=0. || holes.fract()!=0. || topology[2..].iter().any(|&v| !(0.0..=1.0).contains(&v)) { return None; }
        // Bounded monotonic count encoding preserves every finite count, rather
        // than clamping all multi-component shapes to the same value.
        for v in &mut topology[..2] { *v=(*v/(1.+*v)).clamp(0.,1.); }
        let scale=[0.1,0.01,0.001,0.001,1e-6,1e-4,1e-6];
        let mut moments=[0.;7];
        for i in 0..7 { moments[i]=(n(&format!("actualObserverMembershipHuInvariant{}",i+1))?/scale[i]).asinh().tanh(); }
        let higher=[n("actualObserverMembershipRadialFourthMomentConcentration")?,n("actualObserverMembershipFourthAngularHarmonicPower")?];
        if higher[0]<0. || !(0.0..=1.0).contains(&higher[1]) { return None; }
        let scale_space=n("actualObserverMembershipPixelArea").filter(|a|*a>0.&&a.fract()==0.).and_then(|area|source_mask_scale_space::features(&shape["actualOriginalMembershipDistanceFieldScaleSpace"],&shape["actualObserverMembershipBounds"],&shape["actualOriginalMembershipDistanceBinding"],area as u64,components as u64));
        let branch_graph=n("actualObserverMembershipPixelArea").filter(|a|*a>0.&&a.fract()==0.).and_then(|area|source_mask_thin_graph::features(&shape["actualOriginalVisibleMembershipBranchGraph"],&shape["actualObserverMembershipBounds"],&shape["actualOriginalMembershipDistanceBinding"],area as u64,components as u64,holes as u64));
        Some(Self{topology,moments,higher:[(higher[0]-1.).tanh(),higher[1]],scale_space,branch_graph})
    }
    pub fn features(&self) -> BTreeMap<String,f64> {
        let mut f=BTreeMap::new();
        for (i,k) in ["connected-components","enclosed-complement-count","largest-component-area-fraction","enclosed-complement-area-fraction","largest-enclosed-complement-area-fraction","component-area-concentration","enclosed-complement-area-concentration"].into_iter().enumerate() { f.insert(format!("composition:original-mask-topology:{k}"),self.topology[i]); }
        for (i,&v) in self.moments.iter().enumerate() { f.insert(format!("composition:original-mask-invariant-moment:{}",i+1),v); }
        f.insert("composition:original-mask-radial-fourth-moment-concentration".into(),self.higher[0]);
        f.insert("composition:original-mask-fourth-angular-harmonic-power".into(),self.higher[1]);
        if let Some(extra)=&self.scale_space {f.extend(extra.clone());}if let Some(extra)=&self.branch_graph {f.extend(extra.clone());}
        f
    }
    /// Independent topology and continuous shape differences. Reflection is
    /// explicit, not silently assimilated. Recoloring has no place in this
    /// geometry comparison; the caller retains original appearance separately.
    pub fn distance(&self, other: &Self, reflected: bool) -> [f64;2] {
        let topology=self.topology.iter().zip(other.topology).map(|(&a,b)|(a-b).abs()).sum::<f64>()/7.;
        let count=(self.topology[0]-other.topology[0]).abs().max((self.topology[1]-other.topology[1]).abs());
        let topology=0.5*topology+0.5*count;
        let shape=self.moments.iter().zip(other.moments).enumerate().map(|(i,(&a,b))|(a-if i==6&&reflected{-b}else{b}).abs()/2.).sum::<f64>()/7.;
        let higher=(self.higher[0]-other.higher[0]).abs().max((self.higher[1]-other.higher[1]).abs());
        [topology,0.5*shape+0.5*higher]
    }
}
fn col(name:&'static str,unit:&'static str,role:Role,additive:bool,weighted_by:Option<usize>)->Column{Column{name,unit,role,additive,weighted_by}}
fn measure_col(name:&'static str,unit:&'static str,additive:bool)->Column{col(name,unit,Role::Measure,additive,None)}
fn table(name:&'static str,scope:&'static str,binding:&Value,digest:&str,columns:Vec<Column>,rows:Vec<Vec<u64>>)->Table{Table{name,scope,source_binding:binding.clone(),receipt_digest:digest.into(),columns,rows}}
/// Explicit typed schemas of actual native observed geometry. These
/// tables describe source-coordinate population and index semantics;
/// the generic observation engine, not the domain, chooses reductions
/// from the original rule/query demand.
fn scale_tables(shape:&Value)->Option<Vec<Table>>{
 let v=&shape["actualOriginalMembershipDistanceFieldScaleSpace"];let binding=&shape["actualOriginalMembershipDistanceBinding"];let area=shape["actualObserverMembershipPixelArea"].as_f64().filter(|x|*x>0.&&x.fract()==0.)? as u64;let components=shape["actualObserverMembershipConnectedComponentCount"].as_u64()?;
 source_mask_scale_space::features(v,&shape["actualObserverMembershipBounds"],binding,area,components)?;
 let digest=v["actualOriginalDistanceScaleSpaceReceiptSha256"].as_str()?;let hist:Vec<[u64;2]>=serde_json::from_value(v["actualOriginalSquaredDistanceHistogram"].clone()).ok()?;let persist:Vec<[u64;4]>=serde_json::from_value(v["actualPersistentOriginalThicknessComponentIntervals"].clone()).ok()?;let scope="complete-closed-original-pixel-membership-observer-not-physical-object";
 let branch=persist.iter().filter(|r|r[2]==0).try_fold(0u64,|sum,r|sum.checked_add(r[3]))?;let maximum=hist.last()?[0];
 let summary=table("source_projected_mask_scale_space",scope,binding,digest,vec![measure_col("maximum_squared_core_radius_pixels","px^2",false),measure_col("persistent_thick_core_branch_count","1",false),measure_col("terminal_thick_core_component_count","1",false),measure_col("complete_original_membership_pixel_area","px^2",false)],vec![vec![maximum,branch,components,area]]);
 let histogram=table("source_projected_mask_distance_histogram",scope,binding,digest,vec![col("squared_boundary_distance","px^2",Role::Index,false,Some(1)),measure_col("membership_pixel_area","px^2",true)],hist.into_iter().map(|r|r.to_vec()).collect());
 let persistence=table("source_projected_mask_thickness_persistence",scope,binding,digest,vec![col("birth_squared_distance","px^2",Role::Index,false,Some(3)),col("merge_squared_distance","px^2",Role::Index,false,Some(3)),col("terminal_state","1",Role::Group(vec![(0,"merging_core_branches"),(1,"terminal_core_components")]),false,None),measure_col("component_multiplicity","1",true),col("squared_distance_level_difference","px^2",Role::Measure,false,Some(3))],persist.into_iter().map(|r|vec![r[0],r[1],r[2],r[3],r[0]-r[1]]).collect());
 let mut erosion=BTreeMap::<u64,Vec<u64>>::new();for row in v["actualExactObservedMembershipErosionTopologies"].as_array()?{let threshold=row["actualOriginalSquaredDistanceThreshold"].as_u64()?;let values=vec![threshold,row["actualRetainedOriginalMembershipPixels"].as_u64()?,row["actualConnectedErodedMembershipComponents"].as_u64()?,row["actualEnclosedErodedComplementComponents"].as_u64()?,row["actualLargestErodedMembershipComponentPixels"].as_u64()?,row["actualErodedEnclosedComplementPixels"].as_u64()?];if let Some(old)=erosion.insert(threshold,values.clone()){if old!=values{return None;}}}
 let erosion=table("source_projected_mask_sampled_erosion","complete-observed-mask-geometry-only-at-actual-sampled-distance-thresholds",binding,digest,vec![col("squared_distance_threshold","px^2",Role::Index,false,None),measure_col("retained_pixel_area","px^2",false),measure_col("connected_component_count","1",false),measure_col("enclosed_complement_component_count","1",false),measure_col("largest_component_pixel_area","px^2",false),measure_col("enclosed_complement_pixel_area","px^2",false)],erosion.into_values().collect());
 Some(vec![summary,histogram,persistence,erosion])
}
fn contour_tables(appearance:&Value)->Option<Vec<Table>>{
 ContourProfile::from_appearance(appearance)?;let v=&appearance["actualSourceMembershipShapeMeasurements"]["actualOriginalObservedDirectedContourStructure"];let binding=&v["actualOriginalMembershipDistanceBinding"];let digest=v["actualOriginalObservedContourReceiptSha256"].as_str()?;let known=v["actualObservedOriginalBoundaryPixels"].as_u64()?;let unknown=v["actualUnknownObserverExteriorBoundaryEdges"].as_u64()?;let transitions=v["actualUnresolvedBoundaryVertexTransitions"].as_u64()?;let arcs=v["actualObservedDirectedContourArcs"].as_array()?;
 let scope="complete-inventory-of-actually-observed-membership-boundary-arcs-not-hidden-contour";let mut rows=Vec::new();let mut closed=0u64;for(i,a)in arcs.iter().enumerate(){let len=a["actualObservedBoundaryLengthPixels"].as_u64()?;let cycle=a["actualClosedObservedBoundaryCycle"].as_bool()?;closed+=u64::from(cycle);rows.push(vec![i as u64,u64::from(cycle),len]);}
 let summary=table("source_projected_mask_observed_boundary",scope,binding,digest,vec![measure_col("observed_boundary_length_pixels","px",false),measure_col("unknown_observer_exterior_boundary_edge_length_pixels","px",false),measure_col("observed_directed_contour_arc_count","1",false),measure_col("observed_closed_contour_cycle_count","1",false),measure_col("observed_open_contour_arc_count","1",false),measure_col("unresolved_observed_boundary_vertex_transition_count","1",false)],vec![vec![known,unknown,arcs.len()as u64,closed,arcs.len()as u64-closed,transitions]]);
 let arcs=table("source_projected_mask_observed_contour_arcs",scope,binding,digest,vec![col("arc_ordinal","1",Role::Index,false,None),col("arc_closed_observation","1",Role::Group(vec![(0,"open_observed_arcs"),(1,"closed_observed_cycles")]),false,None),measure_col("observed_arc_length_pixels","px",true)],rows);
 Some(vec![summary,arcs])
}
fn branch_tables(shape:&Value)->Option<Vec<Table>>{
 let v=&shape["actualOriginalVisibleMembershipBranchGraph"];let binding=&shape["actualOriginalMembershipDistanceBinding"];let area=shape["actualObserverMembershipPixelArea"].as_f64().filter(|x|*x>0.&&x.fract()==0.)? as u64;let components=shape["actualObserverMembershipConnectedComponentCount"].as_u64()?;let holes=shape["actualObserverMembershipEnclosedComplementCount"].as_u64()?;source_mask_thin_graph::features(v,&shape["actualObserverMembershipBounds"],binding,area,components,holes)?;
 let digest=v["actualVisibleBranchGraphReceiptSha256"].as_str()?;let vertices:Vec<[u64;2]>=serde_json::from_value(v["actualVisibleGraphVertices"].clone()).ok()?;let paths:Vec<Vec<u64>>=serde_json::from_value(v["actualCompleteVisibleGraphPaths"].clone()).ok()?;let edges=v["actualObservedGraphCardinalEdgeCount"].as_u64()?;let retained=v["actualRetainedVisibleMemberCount"].as_u64()?;let cycle_rank=edges.checked_add(components)?.checked_sub(retained)?;
 let endpoints=vertices.iter().filter(|r|r[1]==1).count()as u64;let junctions=vertices.iter().filter(|r|r[1]>2).count()as u64;let isolated=vertices.iter().filter(|r|r[1]==0).count()as u64;
 let scope="complete-topology-reduced-closed-original-pixel-membership-graph-not-physical-object-skeleton";
 let summary=table("source_projected_mask_visible_branch_graph",scope,binding,digest,vec![measure_col("visible_graph_endpoint_count","1",false),measure_col("visible_graph_junction_count","1",false),measure_col("visible_graph_isolated_point_count","1",false),measure_col("visible_graph_cardinal_cycle_rank","1",false),measure_col("visible_graph_path_count","1",false),measure_col("visible_graph_total_cardinal_path_length_pixels","px",false),measure_col("visible_graph_retained_membership_area","px^2",false)],vec![vec![endpoints,junctions,isolated,cycle_rank,paths.len()as u64,edges,retained]]);
 let [w,_h]:[u64;2]=serde_json::from_value(v["actualVisibleBranchGraphPaddedGridExtent"].clone()).ok()?;let b:[u64;4]=serde_json::from_value(shape["actualObserverMembershipBounds"].clone()).ok()?;let origin:[u64;4]=serde_json::from_value(binding["originalCoordinateBounds"].clone()).ok()?;
 let ids=vertices.iter().enumerate().map(|(i,r)|(r[0],i as u64)).collect::<BTreeMap<_,_>>();let mut adjacent=BTreeMap::<u64,Vec<u64>>::new();let mut path_rows=Vec::new();for(i,p)in paths.iter().enumerate(){let a=*ids.get(p.first()?)?;let z=*ids.get(p.last()?)?;adjacent.entry(a).or_default().push(z);adjacent.entry(z).or_default().push(a);path_rows.push(vec![i as u64,u64::from(a==z),a,z,p.len().saturating_sub(1)as u64]);}
 let mut component=BTreeMap::<u64,u64>::new();let mut count=0u64;for i in 0..vertices.len()as u64{if component.contains_key(&i){continue;}component.insert(i,count);let mut pending=vec![i];while let Some(n)=pending.pop(){for &z in adjacent.get(&n).into_iter().flatten(){if !component.contains_key(&z){component.insert(z,count);pending.push(z);}}}count+=1;}if count!=components{return None;}
 let mut vertex_rows=Vec::new();for(i,r)in vertices.iter().enumerate(){let x=origin[0].checked_add(b[0])?.checked_add((r[0]%w).checked_sub(1)?)?;let y=origin[1].checked_add(b[1])?.checked_add((r[0]/w).checked_sub(1)?)?;if x>=origin[2]||y>=origin[3]{return None;}vertex_rows.push(vec![i as u64,*component.get(&(i as u64))?,r[1],x,y]);}
 let path_table=table("source_projected_mask_visible_branch_paths",scope,binding,digest,vec![col("path_ordinal","1",Role::Index,false,None),col("path_closed_observation","1",Role::Group(vec![(0,"open_visible_graph_paths"),(1,"closed_visible_graph_paths")]),false,None),col("path_first_vertex_ordinal","1",Role::Index,false,None),col("path_second_vertex_ordinal","1",Role::Index,false,None),measure_col("visible_graph_path_length_pixels","px",true)],path_rows);
 let vertices=table("source_projected_mask_visible_branch_vertices",scope,binding,digest,vec![col("vertex_ordinal","1",Role::Index,false,None),col("visible_graph_connected_component_ordinal","1",Role::Index,false,None),measure_col("visible_graph_vertex_degree","1",false),measure_col("visible_graph_vertex_original_x_pixel","px",false),measure_col("visible_graph_vertex_original_y_pixel","px",false)],vertex_rows);
 Some(vec![summary,path_table,vertices])
}
/// Exact original source-bound structured quantities consumed by the
/// ordinary native measurement-premise mechanism. The full source receipt
/// is revalidated first; neither incomplete geometry nor unobserved table
/// cells become numerical zero.
pub fn verified_observed_quantities(appearance:&Value,requested:&BTreeSet<String>,wildcard:bool,work:&mut u64,memory:u64,cancel:&AtomicBool)->R<Inventory>{
 let mut out=Inventory::default();if appearance["schema"]!="asterion.control.source-mask-member-appearance/1"||appearance["actualDerivedOverviewNotOriginalMembership"]!=false||appearance["actualExactOriginalMembershipNotConfirmedPhysicalObject"]!=true{return Ok(out);}let observer=&appearance["actualSourceMembershipObserver"];let shape=&appearance["actualSourceMembershipShapeMeasurements"];let binding=&shape["actualOriginalMembershipDistanceBinding"];if observer["sourceMembershipAuthority"]!="exact-original-source-tile-membership"||!pin(&appearance["actualOriginalSourceRasterSha256"])||!pin(&observer["actualSourceMembershipMaskSha256"])||binding["originalRasterSha256"]!=appearance["actualOriginalSourceRasterSha256"]||binding["exactMaskSha256"]!=observer["actualSourceMembershipMaskSha256"]||binding["originalCoordinateBounds"]!=observer["actualSourceMembershipOriginalCoordinateBounds"]{return Ok(out);}
 let targets=[("actualOriginalMembershipDistanceFieldScaleSpace","actualCompleteOriginalMembershipDistanceFieldEstablished"),("actualOriginalObservedDirectedContourStructure","actualCompleteObservedMaskBoundaryTraced"),("actualOriginalVisibleMembershipBranchGraph","actualCompleteVisibleMembershipBranchGraphEstablished")];let mut bytes=0u64;
 for (field,valid_flag)in targets{check(cancel)?;let v=&shape[field];if v[valid_flag]!=true{continue;}let size=(serde_json::to_vec(v).map_err(|e|e.to_string())?.len()as u64).saturating_mul(4);let cost=(size/16).max(1);if cost>*work||size.saturating_add(bytes)>memory{out.resource_deferred+=1;continue;}*work-=cost;
  let tables=match field{"actualOriginalMembershipDistanceFieldScaleSpace"=>scale_tables(shape),"actualOriginalObservedDirectedContourStructure"=>contour_tables(appearance),_=>branch_tables(shape)};let Some(tables)=tables else{continue;};
  for table in tables{let mut result=table.materialize(requested,wildcard,work,memory.saturating_sub(bytes).saturating_sub(size),cancel)?;out.resource_deferred+=result.resource_deferred;for item in result.quantities.drain(..){let cost=(serde_json::to_vec(&item.witness).map_err(|e|e.to_string())?.len()as u64).saturating_mul(2).saturating_add(256);if bytes.saturating_add(size).saturating_add(cost)>memory{out.resource_deferred+=1;continue;}bytes+=cost;out.quantities.push(item);}}
 }Ok(out)
}
