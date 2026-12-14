//! Exact additive geometry of measured contrast components, including
//! four-neighbour adjacency across tile seams. This is not semantic
//! segmentation. Only profiles, additive spatial moments, perimeter, Euler counts
//! and tile-boundary runs are kept;
//! neither interior pixel masks nor RGB rasters are returned.
use super::raster::{checkpoint,native_bounds};
use serde_json::{json,Value};
use std::{collections::BTreeMap,sync::atomic::AtomicBool};

const SCHEMA:&str="asterion.control.visual-geometry/1";

#[derive(Clone,Copy,Debug,Default)]
struct Moments{ x:u128,y:u128,xx:u128,yy:u128,xy:u128 }
impl Moments{
    fn add_point(&mut self,x:u128,y:u128){self.x+=x;self.y+=y;self.xx+=x*x;self.yy+=y*y;self.xy+=x*y;}
    fn translated(&mut self,m:Self,n:u128,dx:u128,dy:u128){
        self.x+=m.x+n*dx;self.y+=m.y+n*dy;
        self.xx+=m.xx+2*dx*m.x+n*dx*dx;
        self.yy+=m.yy+2*dy*m.y+n*dy*dy;
        self.xy+=m.xy+dx*m.y+dy*m.x+n*dx*dy;
    }
    fn value(self)->Value{json!([self.x.to_string(),self.y.to_string(),self.xx.to_string(),self.yy.to_string(),self.xy.to_string()])}
    fn parse(value:&Value,w:u64,h:u64,n:u64)->Result<Self,String>{
        let row=value.as_array().filter(|a|a.len()==5).ok_or("E_TYPE: five additive visual moments")?;
        let mut a=[0u128;5];for(i,v)in row.iter().enumerate(){
            let s=v.as_str().filter(|s|!s.is_empty()&&s.len()<=38&&s.bytes().all(|c|c.is_ascii_digit())).ok_or("E_TYPE: canonical visual moment integer")?;
            a[i]=s.parse().map_err(|_|"E_TYPE: visual moment integer")?;
            if a[i].to_string()!=s{return Err("E_TYPE: noncanonical visual moment integer".into());}
        }
        let m=Self{x:a[0],y:a[1],xx:a[2],yy:a[3],xy:a[4]};
        let(w,h,n)=((w-1)as u128,(h-1)as u128,n as u128);
        if m.x>n*w||m.y>n*h||m.xx>w*m.x||m.yy>h*m.y||m.xy>(w*m.y).min(h*m.x)
            ||m.xx*n<m.x*m.x||m.yy*n<m.y*m.y{
            return Err("E_INTEGRITY: impossible visual moment extent".into());
        }
        // Positive semidefiniteness without overflowing the squared u128
        // covariance of a large frame. These normalized comparisons are
        // sanity checks, not independent source authentication.
        let z=n as f64;let vx=m.xx as f64/z-(m.x as f64/z).powi(2);
        let vy=m.yy as f64/z-(m.y as f64/z).powi(2);
        let c=m.xy as f64/z-(m.x as f64/z)*(m.y as f64/z);
        let sx=(w as f64).max(1.);let sy=(h as f64).max(1.);
        if (c/(sx*sy)).powi(2)>(vx/(sx*sx)).max(0.)*(vy/(sy*sy)).max(0.)+1e-10{
            return Err("E_INTEGRITY: impossible visual covariance".into());
        }Ok(m)
    }
}
pub(crate) const SPATIAL:&str="asterion.control.visual-spatial-moments/1";
const POWERS:[(usize,usize);9]=[(3,0),(2,1),(1,2),(0,3),(4,0),(3,1),(2,2),(1,3),(0,4)];
const BINOMIAL:[[u128;5];5]=[[1,0,0,0,0],[1,1,0,0,0],[1,2,1,0,0],[1,3,3,1,0],[1,4,6,4,1]];
#[derive(Clone,Copy,Debug,Default)]
struct SpatialMoments{v:[[u128;5];5]}
impl SpatialMoments{
    fn point(&mut self,x:u128,y:u128){
        let xp=[1,x,x*x,x*x*x,x*x*x*x];let yp=[1,y,y*y,y*y*y,y*y*y*y];
        for i in 0..=4{for j in 0..=4-i{self.v[i][j]+=xp[i]*yp[j];}}
    }
    fn value(self)->Value{json!(POWERS.iter().map(|&(i,j)|self.v[i][j].to_string()).collect::<Vec<_>>())}
    fn parse(value:&Value,m:Moments,w:u64,h:u64,n:u64)->Result<Self,String>{
        let row=value.as_array().filter(|a|a.len()==POWERS.len()).ok_or("E_TYPE: nine third/fourth spatial moments")?;
        let mut out=Self::default();out.v[0][0]=n as u128;
        out.v[1][0]=m.x;out.v[0][1]=m.y;out.v[2][0]=m.xx;out.v[0][2]=m.yy;out.v[1][1]=m.xy;
        let (xmax,ymax)=((w-1)as u128,(h-1)as u128);
        for (&(i,j),v) in POWERS.iter().zip(row){
            let text=v.as_str().filter(|s|!s.is_empty()&&s.len()<=38&&s.bytes().all(|c|c.is_ascii_digit())).ok_or("E_TYPE: canonical spatial integer")?;
            let a:u128=text.parse().map_err(|_|"E_TYPE: spatial moment integer")?;
            if a.to_string()!=text{return Err("E_TYPE: noncanonical spatial moment".into());}
            let xlimit=if i>0{xmax*out.v[i-1][j]}else{u128::MAX};
            let ylimit=if j>0{ymax*out.v[i][j-1]}else{u128::MAX};
            if a>xlimit.min(ylimit){return Err("E_INTEGRITY: impossible higher spatial moment extent".into());}
            // With integer coordinates, increasing one exponent cannot lower
            // the monomial (zero remains zero). This is an independent bound.
            if i>1&&a<out.v[i-1][j]||j>1&&a<out.v[i][j-1]{
                return Err("E_INTEGRITY: impossible higher spatial moment ordering".into());
            }
            out.v[i][j]=a;
        }
        Ok(out)
    }
    fn translate(&mut self,source:&Self,dx:u128,dy:u128){
        let xp=[1,dx,dx*dx,dx*dx*dx,dx*dx*dx*dx];let yp=[1,dy,dy*dy,dy*dy*dy,dy*dy*dy*dy];
        for i in 0..=4{for j in 0..=4-i{
            // The admitted frame coordinate extent <= 1e6 and area <= 1e12
            // bound the full sum by 1e36, safely below u128::MAX.
            let mut s=0;for a in 0..=i{for b in 0..=j{
                s+=BINOMIAL[i][a]*BINOMIAL[j][b]*xp[i-a]*yp[j-b]*source.v[a][b];
            }}self.v[i][j]+=s;
        }}
    }
    fn normalized(&self,w:f64,h:f64)->Result<Vec<f64>,String>{
        let n=self.v[0][0]as f64;let mut raw=[[0f64;5];5];
        for p in 0..=4{for q in 0..=4-p{
            // Integrate over each occupied unit pixel cell instead of
            // treating it as a point. Exact replication therefore preserves
            // the continuous normalized distribution of the occupied area.
            let mut sum=0.;for i in 0..=p{for j in 0..=q{
                sum+=BINOMIAL[p][i]as f64*BINOMIAL[q][j]as f64*self.v[i][j]as f64/
                    ((p-i+1)*(q-j+1))as f64;
            }}
            raw[p][q]=sum/(n*w.powi(p as i32)*h.powi(q as i32));
            if !raw[p][q].is_finite()||raw[p][q]<0.||raw[p][q]>1.+1e-10{
                return Err("E_INTEGRITY: impossible normalized spatial moment".into());
            }
        }}
        let(x,y)=(raw[1][0],raw[0][1]);
        let mut result=vec![x,y];
        for degree in 2..=4{for p in (0..=degree).rev(){let q=degree-p;
            let mut central=0.;for i in 0..=p{for j in 0..=q{
                central+=BINOMIAL[p][i]as f64*BINOMIAL[q][j]as f64*
                    (-x).powi((p-i)as i32)*(-y).powi((q-j)as i32)*raw[i][j];
            }}
            if (p%2==0&&q%2==0)&&central< -1e-10{return Err("E_INTEGRITY: negative even central moment".into());}
            result.push(central*2f64.powi(degree as i32));
        }}
        Ok(result)
    }
}
pub(crate) fn spatial_shape(v:&Value)->Result<(Vec<f64>,f64),String>{
    if v["schema"]!=SPATIAL{return Err("E_TYPE: spatial moment descriptor".into());}
    let mut geometry=v.clone();geometry["schema"]=json!(SCHEMA);
    let(_,aspect)=geometry_shape(&geometry)?;
    let w=v["width"].as_u64().unwrap();let h=v["height"].as_u64().unwrap();let n=v["area"].as_u64().unwrap();
    let m=Moments::parse(&v["moments"],w,h,n)?;
    let spatial=SpatialMoments::parse(&v["powers"],m,w,h,n)?;
    let mut result=spatial.normalized(w as f64,h as f64)?;
    result.push(n as f64/(w as f64*h as f64));
    result.push((v["perimeter"].as_u64().unwrap()as f64/(2.*(w+h)as f64)).ln());
    Ok((result,aspect))
}
fn runs(positions:&[u32])->Vec<[u32;2]>{
    let mut result:Vec<[u32;2]>=vec![];
    for &p in positions{
        if let Some(last)=result.last_mut(){if last[1]==p{last[1]+=1;continue;}}
        result.push([p,p+1]);
    }result
}
pub(crate) fn fragment(points:&mut [usize],w:usize,h:usize,b:[usize;4],left:u32,top:u32,cancel:&AtomicBool)->Result<Value,String>{
    checkpoint(cancel)?;points.sort_unstable();let mut m=Moments::default();let mut spatial=SpatialMoments::default();let mut adjacent=0u64;let mut faces=0u64;
    let mut columns=vec![0u32;b[2]-b[0]];let mut rows=vec![0u32;b[3]-b[1]];
    let mut sides:[Vec<u32>;4]=std::array::from_fn(|_|vec![]);
    for(i,&p)in points.iter().enumerate(){
        if i%1024==0{checkpoint(cancel)?;}let(x,y)=(p%w,p/w);
        columns[x-b[0]]+=1;rows[y-b[1]]+=1;
        m.add_point((x-b[0])as u128,(y-b[1])as u128);
        spatial.point((x-b[0])as u128,(y-b[1])as u128);
        if x==0{sides[0].push(top+y as u32);}if y==0{sides[1].push(left+x as u32);}
        if x+1==w{sides[2].push(top+y as u32);}if y+1==h{sides[3].push(left+x as u32);}
        if x+1<w&&points.get(i+1)==Some(&(p+1)){adjacent+=1;}
        if y+1<h&&points.binary_search(&(p+w)).is_ok(){adjacent+=1;}
        if x+1<w&&y+1<h&&points.get(i+1)==Some(&(p+1))&&points.binary_search(&(p+w)).is_ok()&&points.binary_search(&(p+w+1)).is_ok(){faces+=1;}
    }
    Ok(json!({"schema":"asterion.control.visual-fragment/1","moments":m.value(),"perimeter":4*points.len()as u64-2*adjacent,
        "columns":columns,"rows":rows,"powers":spatial.value(),"faces2x2":faces,"edgeRuns":sides.iter().map(|p|runs(p)).collect::<Vec<_>>(),"smallSeamFragment":points.len()<3}))
}
/// The two density profiles retain one bin per actual sampled row and
/// column. No interior mask, RGB or fitted class data is needed. Offsets
/// make them additive even when one stroke crosses several tile boundaries.
pub(crate) const PROFILE:&str="asterion.control.visual-profile/1";
fn axis_counts(v:&Value,length:u32,height:u32,area:u64)->Result<Vec<u64>,String>{
    let row=v.as_array().filter(|a|a.len()==length as usize).ok_or("E_SHAPE: measured projection length")?;
    let counts=row.iter().map(|n|n.as_u64().filter(|x|*x>0&&*x<=height as u64)
        .ok_or("E_INTEGRITY: connected projection density")).collect::<Result<Vec<_>,_>>()?;
    if counts.iter().sum::<u64>()!=area{return Err("E_INTEGRITY: projection area".into());}
    Ok(counts)
}
pub(crate) fn profile(v:&Value)->Result<[Vec<f64>;2],String>{
    let axis=|k:&str|v[k].as_u64().filter(|n|*n>0&&*n<=1_000_000).map(|n|n as u32).ok_or("E_SHAPE: projection axis");
    let (w,h)=(axis("width")?,axis("height")?);
    let n=area(v,[0,0,w,h])?;
    if v["schema"]!=PROFILE||!matches!(v["polarity"].as_str(),Some("dark"|"light")){
        return Err("E_TYPE: contrast profile".into());
    }
    Ok([axis_counts(&v["columns"],w,h,n)?.into_iter().map(|v|v as f64/h as f64).collect(),
        axis_counts(&v["rows"],h,w,n)?.into_iter().map(|v|v as f64/w as f64).collect()])
}
fn aggregate_profile(fragments:&[Fragment<'_>],indices:&[usize],b:[u32;4],n:u64,cancel:&AtomicBool)->Result<Value,String>{
    if indices.iter().any(|&i|fragments[i].region["geometry"].get("columns").is_none()){return Ok(Value::Null);}
    let (w,h)=(b[2]-b[0],b[3]-b[1]);
    let mut columns=vec![0u64;w as usize];let mut rows=vec![0u64;h as usize];
    for &i in indices{
        checkpoint(cancel)?;let f=&fragments[i];let g=&f.region["geometry"];
        for (axis,name,acc,sum,square) in [(0,"columns",&mut columns,f.m.x,f.m.xx),(1,"rows",&mut rows,f.m.y,f.m.yy)]{
            let size=f.b[axis+2]-f.b[axis];let other=f.b[3-axis]-f.b[1-axis];
            let counts=axis_counts(&g[name],size,other,f.n)?;
            let(mut a,mut z)=(0u128,0u128);
            for (p,value) in counts.into_iter().enumerate(){
                if p%1024==0{checkpoint(cancel)?;}
                acc[(f.b[axis]-b[axis])as usize+p]+=value;
                a+=p as u128*value as u128;z+=p as u128*p as u128*value as u128;
            }
            if (a,z)!=(sum,square){return Err("E_INTEGRITY: projection contradicts measured moments".into());}
        }
    }
    Ok(json!({"schema":PROFILE,"columns":columns,"rows":rows,"area":n,"width":w,"height":h,
        "polarity":if fragments[indices[0]].dark{"dark"}else{"light"}}))
}
fn bounds(v:&Value)->Result<[u32;4],String>{
    let a=v.as_array().filter(|a|a.len()==4).ok_or("E_TYPE: measured geometry bounds")?;
    let mut b=[0u32;4];for(i,x)in a.iter().enumerate(){b[i]=x.as_u64().filter(|n|*n<=1_000_000).ok_or("E_TYPE: geometry coordinate")?as u32;}
    if b[0]>=b[2]||b[1]>=b[3]{return Err("E_INTEGRITY: empty measured geometry".into());}Ok(b)
}
fn area(v:&Value,b:[u32;4])->Result<u64,String>{
    v["area"].as_u64().filter(|n|*n>0&&*n<=(b[2]-b[0])as u64*(b[3]-b[1])as u64).ok_or_else(||"E_INTEGRITY: geometry area".into())
}
fn perimeter(v:&Value,b:[u32;4],n:u64)->Result<u64,String>{
    let min=2*((b[2]-b[0])as u64+(b[3]-b[1])as u64);
    v.as_u64().filter(|p|*p>=min&&*p<=2*n+2&&*p%2==0).ok_or_else(||"E_INTEGRITY: connected geometry perimeter".into())
}
#[derive(Clone,Copy)]
struct Run{lo:u32,hi:u32,index:usize,dark:bool}
type SeamKey=(u8,u32);
struct Fragment<'a>{region:&'a Value,b:[u32;4],n:u64,m:Moments,p:u64,dark:bool}
fn parse_fragment<'a>(v:&'a Value,t:[u32;4],index:usize,seams:&mut BTreeMap<SeamKey,[Vec<Run>;2]>)->Result<Fragment<'a>,String>{
    let b=bounds(&v["bounds"])?;let n=area(v,b)?;
    if b[0]<t[0]||b[1]<t[1]||b[2]>t[2]||b[3]>t[3]{return Err("E_INTEGRITY: fragment outside measured tile".into());}
    let g=&v["geometry"];if g["schema"]!="asterion.control.visual-fragment/1"{return Err("E_TYPE: measured fragment geometry".into());}
    let m=Moments::parse(&g["moments"],(b[2]-b[0])as u64,(b[3]-b[1])as u64,n)?;
    let p=perimeter(&g["perimeter"],b,n)?;
    let dark=match v["shape"]["polarity"].as_str(){Some("dark")=>true,Some("light")=>false,_=>return Err("E_TYPE: geometry polarity".into())};
    let sides=g["edgeRuns"].as_array().filter(|a|a.len()==4).ok_or("E_TYPE: four exact tile-edge run lists")?;
    let touching=[b[0]==t[0],b[1]==t[1],b[2]==t[2],b[3]==t[3]];
    if g["smallSeamFragment"]!=(n<3)||n<3&&!touching.iter().any(|x|*x){return Err("E_INTEGRITY: subminimum geometry not supported by a tile seam".into());}
    let mut edge_total=0u64;
    for(i,side)in sides.iter().enumerate(){
        let a=side.as_array().ok_or("E_TYPE: exact edge run array")?;
        if a.is_empty()==touching[i]{return Err("E_INTEGRITY: edge runs contradict tile contact".into());}
        let (axis,coordinate,low,high)=if i%2==0{(0,t[i],b[1],b[3])}else{(1,t[i],b[0],b[2])};
        let mut last=None;let mut total=0u64;
        for span in a{
            let pair=span.as_array().filter(|a|a.len()==2).ok_or("E_TYPE: half-open edge run")?;
            let lo=pair[0].as_u64().filter(|n|*n<=1_000_000).ok_or("E_TYPE: edge run start")?as u32;
            let hi=pair[1].as_u64().filter(|n|*n<=1_000_000).ok_or("E_TYPE: edge run end")?as u32;
            if lo<low||hi>high||lo>=hi||last.is_some_and(|x|lo<=x){return Err("E_INTEGRITY: noncanonical or out-of-bounds edge runs".into());}
            last=Some(hi);total+=(hi-lo)as u64;
            seams.entry((axis,coordinate)).or_default()[(i>=2)as usize].push(Run{lo,hi,index,dark});
        }
        if total>n{return Err("E_INTEGRITY: edge run exceeds component area".into());}
        edge_total+=total;
    }
    if edge_total>p{return Err("E_INTEGRITY: edge run exceeds measured perimeter".into());}
    Ok(Fragment{region:v,b,n,m,p,dark})
}
// The pixel-center cubical complex has one vertex per foreground pixel,
// one edge per four-neighbour link and one face per full 2x2 block.
// For a connected component 1 - Euler is the count of holes with
// eight-connected background. No raster or interior point mask is retained.
pub(crate) const TOPOLOGY:&str="asterion.control.visual-topology/1";
fn holes(n:u64,p:u64,faces:u64)->Result<u64,String>{
    let edges=(4*n).checked_sub(p).ok_or("E_INTEGRITY: topology perimeter")?;
    if edges%2!=0||faces>=n{return Err("E_INTEGRITY: impossible topology face/edge count".into());}
    (1+edges/2).checked_sub(n).and_then(|v|v.checked_sub(faces)).ok_or_else(||"E_INTEGRITY: impossible connected Euler characteristic".into())
}
// Cross-tile faces need both adjacent seam links. Merge contiguous intervals
// for the final component; deduplicate faces spanning both seam orientations.
type Link=(u8,u32,u32,u32,usize);
fn seam_faces(links:&[Link],joined:&mut Union,cancel:&AtomicBool)->Result<BTreeMap<usize,u64>,String>{
    let mut runs:BTreeMap<(usize,u8,u32),Vec<[u32;2]>>=BTreeMap::new();
    for &(axis,c,lo,hi,i) in links{checkpoint(cancel)?;runs.entry((joined.root(i),axis,c)).or_default().push([lo,hi]);}
    let mut counts=BTreeMap::<usize,u64>::new();
    for (&(root,_,_),spans) in runs.iter_mut(){
        checkpoint(cancel)?;spans.sort_unstable();let mut merged:Vec<[u32;2]>=Vec::new();
        for &[lo,hi] in spans.iter(){if let Some(last)=merged.last_mut(){if lo<=last[1]{last[1]=last[1].max(hi);continue;}}merged.push([lo,hi]);}
        for &[lo,hi] in &merged{*counts.entry(root).or_default()+=(hi-lo-1)as u64;}*spans=merged;
    }
    for (&(root,axis,x),vertical) in &runs{
        if axis!=0||x==0{continue;}
        for &[lo,hi] in vertical{
            for (_,horizontal) in runs.range((root,1,lo+1)..(root,1,hi)){
                checkpoint(cancel)?;
                let k=horizontal.partition_point(|r|r[1]<=x);
                if horizontal.get(k).is_some_and(|r|r[0]<x&&r[1]>x){
                    let count=counts.get_mut(&root).ok_or("E_INTEGRITY: seam face count")?;
                    *count=count.checked_sub(1).ok_or("E_INTEGRITY: duplicate seam face count")?;
                }
            }
        }
    }
    Ok(counts)
}
pub(crate) fn topology_shape(v:&Value)->Result<(Vec<f64>,f64),String>{
    if v["schema"]!=TOPOLOGY{return Err("E_TYPE: visual topology descriptor".into());}
    let mut shape=v.clone();shape["schema"]=json!(SCHEMA);
    let (mut values,aspect)=geometry_shape(&shape)?;
    let n=v["area"].as_u64().ok_or("E_TYPE: topology area")?;
    let p=v["perimeter"].as_u64().ok_or("E_TYPE: topology perimeter")?;
    let faces=v["faces2x2"].as_u64().ok_or("E_TYPE: topology faces")?;
    let count=holes(n,p,faces)?;
    if v["holes"]!=count{return Err("E_INTEGRITY: topology hole count".into());}
    // Absolute hole count is invariant under scale when the measured digital
    // topology remains resolved; density/moments still describe geometry.
    values.push((count as f64).ln_1p());
    Ok((values,aspect))
}
struct Union{parent:Vec<usize>,size:Vec<usize>,shared:Vec<u64>}
impl Union{
    fn new(n:usize)->Self{Self{parent:(0..n).collect(),size:vec![1;n],shared:vec![0;n]}}
    fn root(&mut self,mut x:usize)->usize{while self.parent[x]!=x{let grandparent=self.parent[self.parent[x]];self.parent[x]=grandparent;x=grandparent;}x}
    fn join(&mut self,a:usize,b:usize,n:u64){
        let(mut a,mut b)=(self.root(a),self.root(b));if a==b{self.shared[a]+=n;return;}
        if self.size[a]<self.size[b]{std::mem::swap(&mut a,&mut b);}
        let other_size=self.size[b];let other_shared=self.shared[b];self.parent[b]=a;self.size[a]+=other_size;self.shared[a]+=other_shared+n;
    }
}
/// Compose only admitted, nonoverlapping tiles. Old descriptors are retained
/// as a separate representation rather than inventing missing seam data.
/// Caller has already validated tile/content digests and capture identity.
pub(crate) fn compose<'a>(tiles:&[([u32;4],&[&'a Value])],frame:[u32;2],native:[u32;2],complete:bool,cancel:&AtomicBool)->Result<Option<Vec<Value>>,String>{
    let mut present=false;let mut absent=false;
    for(_,regions)in tiles{for region in *regions{checkpoint(cancel)?;if region.get("geometry").is_some(){present=true;}else{absent=true;}}}
    if present&&absent{return Err("E_REVISION: mixed visual tile geometry representations; reacquire the complete frame".into());}
    if absent{return Ok(None);}
    let mut fragments=vec![];let mut seams:BTreeMap<SeamKey,[Vec<Run>;2]>=BTreeMap::new();
    for(t,rs)in tiles{for &region in *rs{checkpoint(cancel)?;let index=fragments.len();fragments.push(parse_fragment(region,*t,index,&mut seams)?);}}
    let mut joined=Union::new(fragments.len());let mut links:Vec<Link>=Vec::new();
    for (&(axis,coordinate),sides) in seams.iter_mut(){
        checkpoint(cancel)?;
        for side in sides.iter_mut(){side.sort_unstable_by_key(|r|(r.lo,r.hi));if side.windows(2).any(|p|p[0].hi>p[1].lo){return Err("E_INTEGRITY: overlapping measured runs on one side of a tile boundary".into());}}
        let(mut i,mut j)=(0,0);
        while i<sides[0].len()&&j<sides[1].len(){
            checkpoint(cancel)?;let(a,b)=(sides[0][i],sides[1][j]);let overlap=a.hi.min(b.hi).saturating_sub(a.lo.max(b.lo));
            if overlap>0&&a.dark==b.dark{joined.join(a.index,b.index,overlap as u64);links.push((axis,coordinate,a.lo.max(b.lo),a.hi.min(b.hi),a.index));}
            if a.hi<=b.hi{i+=1;}if b.hi<=a.hi{j+=1;}
        }
    }
    let shared_faces=seam_faces(&links,&mut joined,cancel)?;
    let mut groups:BTreeMap<usize,Vec<usize>>=BTreeMap::new();
    for i in 0..fragments.len(){checkpoint(cancel)?;groups.entry(joined.root(i)).or_default().push(i);}
    let mut result=vec![];
    for(root,indices)in groups{
        checkpoint(cancel)?;let mut b=[frame[0],frame[1],0,0];let mut n=0u64;let mut p=0u64;
        let mut ids=vec![];let mut touched=false;
        for &i in &indices{
            let f=&fragments[i];b[0]=b[0].min(f.b[0]);b[1]=b[1].min(f.b[1]);b[2]=b[2].max(f.b[2]);b[3]=b[3].max(f.b[3]);n+=f.n;p+=f.p;
            ids.push(f.region["id"].as_str().ok_or("E_TYPE: measured geometry fragment identity")?);
            touched|=f.region["touchesTileEdges"].as_array().is_none_or(|a|a.iter().any(|v|v.as_bool()!=Some(false)));
        }
        // Only exact four-neighbour links remove perimeter edges. A clipped
        // or absent neighbour is never filled in.
        p=p.checked_sub(2*joined.shared[root]).ok_or("E_INTEGRITY: seam perimeter accounting")?;
        let mut m=Moments::default();
        for &i in &indices{checkpoint(cancel)?;let f=&fragments[i];m.translated(f.m,f.n as u128,(f.b[0]-b[0])as u128,(f.b[1]-b[1])as u128);}
        ids.sort_unstable();
        let geometry=json!({"schema":SCHEMA,"width":b[2]-b[0],"height":b[3]-b[1],"area":n,
            "moments":m.value(),"perimeter":p,"polarity":if fragments[indices[0]].dark{"dark"}else{"light"}});
        // Validate the aggregate with the same representation decoder used
        // for acquired examples. Digest is integrity, not capture authority.
        geometry_shape(&geometry)?;
        let descriptor_digest=asterion_store::operative::digest("control.perception.shape",&geometry).map_err(|e|e.to_string())?;
        let id=if ids.len()==1{ids[0].to_owned()}else{format!("composed:{}",asterion_store::operative::digest("control.perception.fragments",&json!(ids)).map_err(|e|e.to_string())?)};
        let outer=b[0]==0||b[1]==0||b[2]==frame[0]||b[3]==frame[1];
        let clipped=outer||(!complete&&touched)||n<3;
        let detail=aggregate_profile(&fragments,&indices,b,n,cancel)?;
        let detail_digest=if detail.is_null(){Value::Null}else{json!(asterion_store::operative::digest("control.perception.shape",&detail).map_err(|e|e.to_string())?)};
        let topology=if !clipped&&indices.iter().all(|&i|fragments[i].region["geometry"].get("faces2x2").is_some()){
            let mut faces=shared_faces.get(&root).copied().unwrap_or(0);
            for &i in &indices{checkpoint(cancel)?;let f=&fragments[i];
                let count=f.region["geometry"]["faces2x2"].as_u64().filter(|v|*v<f.n).ok_or("E_INTEGRITY: fragment face extent")?;
                holes(f.n,f.p,count)?;
                faces=faces.checked_add(count).ok_or("E_RESOURCE: visual face extent")?;
            }
            let mut value=geometry.clone();value["schema"]=json!(TOPOLOGY);value["faces2x2"]=json!(faces);value["holes"]=json!(holes(n,p,faces)?);
            topology_shape(&value)?;value
        }else{Value::Null};
        let topology_digest=if topology.is_null(){Value::Null}else{json!(asterion_store::operative::digest("control.perception.shape",&topology).map_err(|e|e.to_string())?)};
        let spatial=if !clipped&&indices.iter().all(|&i|fragments[i].region["geometry"].get("powers").is_some()){
            let mut aggregate=SpatialMoments::default();
            for &i in &indices{
                checkpoint(cancel)?;let f=&fragments[i];
                let measured=SpatialMoments::parse(&f.region["geometry"]["powers"],f.m,
                    (f.b[2]-f.b[0])as u64,(f.b[3]-f.b[1])as u64,f.n)?;
                aggregate.translate(&measured,(f.b[0]-b[0])as u128,(f.b[1]-b[1])as u128);
            }
            let mut value=geometry.clone();value["schema"]=json!(SPATIAL);value["powers"]=aggregate.value();
            spatial_shape(&value)?;value
        }else{Value::Null};
        let spatial_digest=if spatial.is_null(){Value::Null}else{json!(asterion_store::operative::digest("control.perception.shape",&spatial).map_err(|e|e.to_string())?)};
        let alternate=if indices.len()==1{fragments[indices[0]].region["shape"].clone()}else{Value::Null};
        result.push(json!({"id":id,"bounds":b,"nativeBounds":native_bounds(b,frame[0],frame[1],native[0],native[1]),
            "shape":geometry,"descriptorDigest":descriptor_digest,"alternateShape":alternate,"area":n,
            "profile":detail,"profileDigest":detail_digest,"topology":topology,"topologyDigest":topology_digest,"spatial":spatial,"spatialDigest":spatial_digest,
            "fragments":ids,"joinedBoundaryEdges":joined.shared[root],"recognitionClipped":clipped,
            "geometryEvidence":"measured moments and exact four-neighbour seam adjacency, not semantic identity"}));
    }
    result.sort_by_key(|v|(v["bounds"][1].as_u64().unwrap_or(0),v["bounds"][0].as_u64().unwrap_or(0)));
    Ok(Some(result))
}
/// Validated, scale-normalized shape family. This representation deliberately
/// cannot be compared directly to the older 8x8 occupancy representation.
pub(crate) fn geometry_shape(v:&Value)->Result<(Vec<f64>,f64),String>{
    if v["schema"]!=SCHEMA{return Err("E_TYPE: composed visual geometry descriptor".into());}
    let w=v["width"].as_u64().filter(|n|*n>0&&*n<=1_000_000).ok_or("E_TYPE: geometry width")?;
    let h=v["height"].as_u64().filter(|n|*n>0&&*n<=1_000_000).ok_or("E_TYPE: geometry height")?;
    let b=[0,0,w as u32,h as u32];let n=area(v,b)?;let p=perimeter(&v["perimeter"],b,n)?;
    let m=Moments::parse(&v["moments"],w,h,n)?;
    if !matches!(v["polarity"].as_str(),Some("dark"|"light")){return Err("E_TYPE: geometry polarity".into());}
    let(w,h,n)=(w as f64,h as f64,n as f64);
    let(x,y)=(m.x as f64/n,m.y as f64/n);
    Ok((vec![n/(w*h),(x+0.5)/w,(y+0.5)/h,
        (m.xx as f64/n-x*x).max(0.)/(w*w),(m.yy as f64/n-y*y).max(0.)/(h*h),
        (m.xy as f64/n-x*y)/(w*h),(p as f64/(2.*(w+h))).ln()],(w/h).ln()))
}

#[cfg(test)]
mod tests{
    use super::*;
    #[test]fn spatial_translation_and_exact_replication(){
        let mut all=SpatialMoments::default();let mut a=SpatialMoments::default();let mut b=SpatialMoments::default();
        for (x,y) in [(0,0),(1,0),(1,1),(2,1),(2,2)]{all.point(x,y);if x<2{a.point(x,y);}else{b.point(x-2,y-1);}}
        let mut translated=SpatialMoments::default();translated.translate(&a,0,0);translated.translate(&b,2,1);
        assert_eq!(all.v,translated.v);
        let mut scaled=SpatialMoments::default();
        for(x,y)in [(0,0),(1,0),(1,1),(2,1),(2,2)]{for dy in 0..3{for dx in 0..3{scaled.point(x*3+dx,y*3+dy);}}}
        let a=all.normalized(3.,3.).unwrap();let b=scaled.normalized(9.,9.).unwrap();
        for(x,y)in a.iter().zip(b){assert!((x-y).abs()<1e-9);}
        // Identical x/y profiles do not establish the joint distribution.
        let mut diagonal=SpatialMoments::default();let mut other=SpatialMoments::default();
        for (x,y)in [(0,0),(1,1),(2,2)]{diagonal.point(x,y);other.point(x,2-y);}
        assert_ne!(diagonal.normalized(3.,3.).unwrap(),other.normalized(3.,3.).unwrap());
    }
    #[test]fn topology_is_invariant_at_four_tile_junction(){
        let cancel=AtomicBool::new(false);
        for ring in [false,true]{
            let mut records=Vec::new();let mut boxes=Vec::new();
            for top in [0u32,3]{for left in [0u32,3]{
                let mut points=Vec::new();let mut b=[3usize,3,0,0];
                for y in 0..3{for x in 0..3{let gx=left+x as u32;let gy=top+y as u32;
                    if (1..=4).contains(&gx)&&(1..=4).contains(&gy)&&(!ring||gx==1||gx==4||gy==1||gy==4){
                        points.push(y*3+x);b=[b[0].min(x),b[1].min(y),b[2].max(x+1),b[3].max(y+1)];
                    }
                }}
                let geometry=fragment(&mut points,3,3,b,left,top,&cancel).unwrap();
                records.push(json!({"id":format!("{left}:{top}"),"bounds":[left+b[0]as u32,top+b[1]as u32,left+b[2]as u32,top+b[3]as u32],
                    "area":points.len(),"shape":{"polarity":"dark"},"touchesTileEdges":[b[0]==0,b[1]==0,b[2]==3,b[3]==3],"geometry":geometry}));
                boxes.push([left,top,left+3,top+3]);
            }}
            let refs=records.iter().map(|r|vec![r]).collect::<Vec<_>>();
            let tiles=boxes.iter().zip(&refs).map(|(b,r)|(*b,r.as_slice())).collect::<Vec<_>>();
            let groups=compose(&tiles,[6,6],[6,6],true,&cancel).unwrap().unwrap();
            assert_eq!(groups.len(),1);assert_eq!(groups[0]["topology"]["holes"],json!(if ring{1}else{0}));
            assert_eq!(groups[0]["topology"]["faces2x2"],json!(if ring{0}else{9}));
        }
    }
    #[test]fn exact_seam_and_additive_translation(){
        let c=AtomicBool::new(false);
        // left tile: pixels x=2,3 at y=1,2. right tile: x=0,1 at y=1,2.
        let mut a=vec![6,7,10,11];let mut b=vec![4,5,8,9];
        let left=json!({"id":"left","bounds":[2,1,4,3],"area":4,"shape":{"polarity":"dark"},"touchesTileEdges":[false,false,true,false],"geometry":fragment(&mut a,4,4,[2,1,4,3],0,0,&c).unwrap()});
        let right=json!({"id":"right","bounds":[4,1,6,3],"area":4,"shape":{"polarity":"dark"},"touchesTileEdges":[true,false,false,false],"geometry":fragment(&mut b,4,4,[0,1,2,3],4,0,&c).unwrap()});
        let l=[&left];let r=[&right];
        let groups=compose(&[([0,0,4,4],&l),([4,0,8,4],&r)],[8,4],[8,4],true,&c).unwrap().unwrap();
        assert_eq!(groups.len(),1);let g=&groups[0];
        assert_eq!(g["bounds"],json!([2,1,6,3]));assert_eq!(g["shape"]["area"],8);
        assert_eq!(g["profile"]["columns"],json!([2,2,2,2]));assert_eq!(g["profile"]["rows"],json!([4,4]));
        assert_eq!(g["shape"]["perimeter"],12);assert_eq!(g["shape"]["moments"],json!(["12","4","28","4","6"]));
        assert_eq!(g["joinedBoundaryEdges"],2);assert_eq!(g["recognitionClipped"],false);
        let partial=compose(&[([0,0,4,4],&l)],[8,4],[8,4],false,&c).unwrap().unwrap();
        assert_eq!(partial[0]["recognitionClipped"],true);assert_eq!(partial[0]["shape"]["area"],4);
    }
    #[test]fn opposite_polarities_and_corrupted_run_are_not_joined(){
        let c=AtomicBool::new(false);let mut a=vec![6,7,10,11];let mut b=vec![4,5,8,9];
        let left=json!({"id":"left","bounds":[2,1,4,3],"area":4,"shape":{"polarity":"dark"},"touchesTileEdges":[false,false,true,false],"geometry":fragment(&mut a,4,4,[2,1,4,3],0,0,&c).unwrap()});
        let mut right=json!({"id":"right","bounds":[4,1,6,3],"area":4,"shape":{"polarity":"light"},"touchesTileEdges":[true,false,false,false],"geometry":fragment(&mut b,4,4,[0,1,2,3],4,0,&c).unwrap()});
        let l=[&left];let r=[&right];
        assert_eq!(compose(&[([0,0,4,4],&l),([4,0,8,4],&r)],[8,4],[8,4],true,&c).unwrap().unwrap().len(),2);
        right["geometry"]["edgeRuns"][0]=json!([[0,99]]);
        let r=[&right];assert!(compose(&[([0,0,4,4],&l),([4,0,8,4],&r)],[8,4],[8,4],true,&c).is_err());
    }
}
