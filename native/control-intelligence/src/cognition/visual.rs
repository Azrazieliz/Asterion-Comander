//! Source-dependent acquisition and use of native visual descriptors. A label
//! is learned from original observations/corrections, never from a baked-in
//! object vocabulary, font table or external visual model. Fit support is not
//! independent perceptual qualification and does not authorize an action.
use super::engineering::{digest,encode,resident_bytes};
use serde::{Deserialize,Serialize};
use serde_json::{json,Value};
use std::{collections::{BTreeMap,BTreeSet},sync::atomic::{AtomicBool,Ordering}};

#[derive(Clone,Debug,Serialize,Deserialize)]
#[serde(rename_all="camelCase",deny_unknown_fields)]
struct Example { id:String,source_root:String,label:String,kind:String,shape:Value,descriptor_digest:String,partition:String }
#[derive(Clone,Debug,Serialize,Deserialize)]
#[serde(rename_all="camelCase",deny_unknown_fields)]
struct Model { schema:String,examples:Vec<Example>,generation:u64 }
fn cancelled(c:&AtomicBool)->Result<(),String>{if c.load(Ordering::Acquire){Err("E_CANCELLED: native visual computation".into())}else{Ok(())}}
fn fixed_shape(v:&Value)->Result<(Vec<f64>,f64),String>{
    if v["schema"]==crate::perception::geometry::SPATIAL{return crate::perception::geometry::spatial_shape(v);}
    if v["schema"]==crate::perception::geometry::TOPOLOGY{return crate::perception::geometry::topology_shape(v);}
    if v["schema"]=="asterion.control.visual-geometry/1"{return crate::perception::geometry::geometry_shape(v);}
    if v["schema"]!="asterion.control.visual-shape/1"{return Err("E_TYPE: original native shape descriptor required".into());}
    let values=v["occupancy"].as_array().filter(|v|v.len()==64).ok_or("E_TYPE: exact 8 by 8 shape occupancy")?;
    let values=values.iter().map(|v|v.as_u64().filter(|n|*n<=255).map(|n|n as f64/255.).ok_or_else(||"E_TYPE: shape occupancy byte".to_owned())).collect::<Result<Vec<_>,_>>()?;
    let w=v["width"].as_u64().filter(|n|*n>0&&*n<=4096).ok_or("E_TYPE: positive shape width")?;
    let h=v["height"].as_u64().filter(|n|*n>0&&*n<=4096).ok_or("E_TYPE: positive shape height")?;
    let area=v["area"].as_u64().filter(|n|*n>0&&*n<=w*h).ok_or("E_TYPE: shape pixel area")?;
    let mut minimum=0u64;let mut maximum=0u64;
    for(i,value)in v["occupancy"].as_array().unwrap().iter().enumerate(){
        let (x,y)=((i%8)as u64,(i/8)as u64);
        let capacity=(((x+1)*w).div_ceil(8)-(x*w).div_ceil(8))*(((y+1)*h).div_ceil(8)-(y*h).div_ceil(8));
        let value=value.as_u64().unwrap();
        if capacity==0{if value!=0{return Err("E_INTEGRITY: occupancy in an empty native shape bin".into());}continue;}
        let lo=(value*capacity).div_ceil(255);let hi=((value+1)*capacity).div_ceil(255).saturating_sub(1).min(capacity);
        if lo>hi{return Err("E_INTEGRITY: shape occupancy cannot come from an integer pixel count".into());}
        minimum+=lo;maximum+=hi;
    }
    if area<minimum||area>maximum{return Err("E_INTEGRITY: shape area contradicts its measured occupancy".into());}
    if !matches!(v["polarity"].as_str(),Some("dark"|"light")){return Err("E_TYPE: shape contrast polarity".into());}
    Ok((values,(w as f64/h as f64).ln()))
}
enum Descriptor{
    Fixed((Vec<f64>,f64)),
    Profile([Vec<f64>;2]),
}
fn shape(v:&Value)->Result<Descriptor,String>{
    if family(v)==crate::perception::geometry::PROFILE{
        return crate::perception::geometry::profile(v).map(Descriptor::Profile);
    }
    fixed_shape(v).map(Descriptor::Fixed)
}
// Compare unscaled per-pixel densities as piecewise constant functions of
// normalized position. A linear merge integrates the fine detail exactly
// without resampling into a fixed grid. The cumulative term measures broad
// shifts separately. Products of the admitted axes fit u64.
fn projection_distance(a:&[f64],b:&[f64])->f64{
    let (na,nb)=(a.len()as u64,b.len()as u64);
    let(mut i,mut j,mut at)=(0usize,0usize,0u64);
    let(mut fine,mut coarse,mut mass)=(0.,0.,0.);
    while i<a.len()&&j<b.len(){
        let (x,y)=((i as u64+1)*nb,(j as u64+1)*na);
        let end=x.min(y);let width=(end-at)as f64/(na*nb)as f64;
        let delta=a[i]-b[j];let next=mass+width*delta;
        fine+=width*delta*delta;
        coarse+=width*(mass*mass+mass*next+next*next)/3.;
        mass=next;at=end;
        if x==end{i+=1;}if y==end{j+=1;}
    }
    fine+coarse
}
fn measured_distance(a:&Descriptor,b:&Descriptor)->f64{
    match(a,b){
        (Descriptor::Fixed(a),Descriptor::Fixed(b))=>{
            debug_assert_eq!(a.0.len(),b.0.len());
            (a.0.iter().zip(&b.0).map(|(x,y)|(x-y).powi(2)).sum::<f64>()/a.0.len()as f64+(a.1-b.1).powi(2)).sqrt()
        }
        (Descriptor::Profile(a),Descriptor::Profile(b))=>{
            let aspect=|x:&[Vec<f64>;2]|(x[0].len()as f64/x[1].len()as f64).ln();
            ((projection_distance(&a[0],&b[0])+projection_distance(&a[1],&b[1]))/2.+(aspect(a)-aspect(b)).powi(2)).sqrt()
        }
        _=>f64::INFINITY,
    }
}
fn family(v:&Value)->&str{v["schema"].as_str().unwrap_or("")}
fn clipped(v:&Value)->bool{
    v["recognitionClipped"].as_bool().unwrap_or_else(||v["touchesTileEdges"].as_array().is_none_or(|a|a.len()!=4||a.iter().any(|b|b.as_bool()!=Some(false))))
}
fn representations(v:&Value)->Result<Vec<(&str,Descriptor)>,String>{
    let mut result=vec![(family(&v["shape"]),shape(&v["shape"])?)];
    if v["alternateShape"].is_object(){result.push((family(&v["alternateShape"]),shape(&v["alternateShape"])?));}
    if v["profile"].is_object(){result.push((family(&v["profile"]),shape(&v["profile"])?));}
    if v["topology"].is_object(){result.push((family(&v["topology"]),shape(&v["topology"])?));}
    if v["spatial"].is_object(){result.push((family(&v["spatial"]),shape(&v["spatial"])?));}
    Ok(result)
}
fn seal(m:&Model)->Result<Value,String>{let v=encode(m)?;Ok(json!({"state":v,"revision":digest("control.perception.acquired-symbols",&v)?}))}
fn open(q:&Value,cancel:&AtomicBool)->Result<Model,String>{
    if q["revision"]!=digest("control.perception.acquired-symbols",&q["state"])?{return Err("E_REVISION: acquired visual symbol model changed".into());}
    let m:Model=serde_json::from_value(q["state"].clone()).map_err(|e|format!("E_TYPE: acquired visual symbols: {e}"))?;
    if !matches!(m.schema.as_str(),"asterion.control.visual-memory/1"|"asterion.control.visual-memory/2"|"asterion.control.visual-memory/3"|"asterion.control.visual-memory/4"|"asterion.control.visual-memory/5"){return Err("E_REVISION: acquired visual symbol schema".into());}
    if m.schema.ends_with("/1")&&m.examples.iter().any(|e|family(&e.shape)!="asterion.control.visual-shape/1"){return Err("E_REVISION: legacy model cannot contain composed geometry".into());}
    if !m.schema.ends_with("/3")&&!m.schema.ends_with("/4")&&!m.schema.ends_with("/5")&&m.examples.iter().any(|e|family(&e.shape)==crate::perception::geometry::PROFILE){return Err("E_REVISION: profile requires v3 visual memory".into());}
    if !m.schema.ends_with("/4")&&!m.schema.ends_with("/5")&&m.examples.iter().any(|e|family(&e.shape)==crate::perception::geometry::TOPOLOGY){return Err("E_REVISION: topology requires v4 visual memory".into());}
    if !m.schema.ends_with("/5")&&m.examples.iter().any(|e|family(&e.shape)==crate::perception::geometry::SPATIAL){return Err("E_REVISION: spatial moments require v5 visual memory".into());}
    let mut ids=BTreeSet::new();for row in &m.examples{cancelled(cancel)?;validate(row)?;if !ids.insert(&row.id){return Err("E_INTEGRITY: duplicate visual example identity".into());}}
    Ok(m)
}
fn validate(row:&Example)->Result<(),String>{
    if row.id.is_empty()||row.source_root.is_empty()||row.label.is_empty()||row.label.len()>256||row.label.chars().any(char::is_control)
        ||!matches!(row.kind.as_str(),"glyph"|"object")||row.partition!="acquisition"{
        return Err("E_EVIDENCE: original acquisition/correction source, identity and visual label required; protected evaluation excluded".into());
    }
    if row.kind=="glyph"&&row.label.chars().count()!=1{return Err("E_TYPE: one Unicode character per acquired glyph; ligatures require separate composition evidence".into());}
    shape(&row.shape)?;
    if row.descriptor_digest!=digest("control.perception.shape",&row.shape)?{return Err("E_INTEGRITY: acquisition descriptor differs from actual source feature".into());}Ok(())
}
fn learn(q:&Value,cancel:&AtomicBool)->Result<Value,String>{
    let mut m=if q.get("model").is_some(){open(&q["model"],cancel)?}else{Model{schema:"asterion.control.visual-memory/1".into(),examples:vec![],generation:0}};
    let removed:BTreeSet<String>=serde_json::from_value(q.get("removeSources").cloned().unwrap_or(json!([]))).map_err(|e|e.to_string())?;
    m.examples.retain(|e|!removed.contains(&e.source_root));
    let examples:Vec<Example>=serde_json::from_value(q.get("examples").cloned().unwrap_or(json!([]))).map_err(|e|format!("E_TYPE: visual source examples: {e}"))?;
    let mut ids:BTreeMap<_,_>=m.examples.iter().enumerate().map(|(i,e)|(e.id.clone(),i)).collect();
    for row in examples{cancelled(cancel)?;validate(&row)?;
        if removed.contains(&row.source_root){return Err("E_SCOPE: revoked visual source cannot be reintroduced".into());}
        if let Some(&i)=ids.get(&row.id){
            if encode(&m.examples[i])?!=encode(&row)?{return Err("E_REVISION: immutable visual evidence changed; retract source and acquire a new identity".into());}
        }else{ids.insert(row.id.clone(),m.examples.len());m.examples.push(row);}
    }
    if m.examples.iter().any(|e|family(&e.shape)=="asterion.control.visual-geometry/1"){m.schema="asterion.control.visual-memory/2".into();}
    if m.examples.iter().any(|e|family(&e.shape)==crate::perception::geometry::PROFILE){m.schema="asterion.control.visual-memory/3".into();}
    if m.examples.iter().any(|e|family(&e.shape)==crate::perception::geometry::TOPOLOGY){m.schema="asterion.control.visual-memory/4".into();}
    if m.examples.iter().any(|e|family(&e.shape)==crate::perception::geometry::SPATIAL){m.schema="asterion.control.visual-memory/5".into();}
    let memory=q["grant"]["memoryBytes"].as_u64().unwrap_or(64<<20);
    if resident_bytes(&encode(&m)?)?.saturating_mul(4)>memory{return Err("E_RESOURCE: visual acquisition inventory needs a larger memory grant".into());}
    m.generation=m.generation.checked_add(1).ok_or("E_RESOURCE: visual evidence generation")?;
    let roots:BTreeSet<_>=m.examples.iter().map(|e|e.source_root.clone()).collect();
    Ok(json!({"state":"acquired","model":seal(&m)?,"sourceRoots":roots,"examples":m.examples.len(),
        "acquisition":"native scale-normalized geometric examples with source-disjoint leave-one-source-out support",
        "independentQualification":false,"activationAuthorized":false,"rawPixelsRetained":false}))
}
fn integer(v:&Value,key:&str)->Result<u64,String>{v[key].as_u64().filter(|n|*n<=i64::MAX as u64).ok_or_else(||format!("E_TYPE: exact nonnegative visual integer {key}"))}
fn axis(v:&Value,key:&str,min:u64,max:u64)->Result<u32,String>{
    let n=integer(v,key)?;if n<min||n>max{return Err(format!("E_TYPE: visual {key} outside {min}..{max}"));}Ok(n as u32)
}
fn sha(v:&Value)->bool{v.as_str().is_some_and(|s|s.len()==64&&s.bytes().all(|b|b.is_ascii_digit()||(b'a'..=b'f').contains(&b)))}
#[derive(Clone,Copy)]
struct Source<'a>{value:&'a Value,id:&'a str,generation:u64,captured:u64,now:u64,width:u32,height:u32,native_width:u32,native_height:u32}
fn observed_source(v:&Value,tile:bool)->Result<Source<'_>,String>{
    let id=v["sourceId"].as_str().filter(|s|!s.is_empty()&&s.len()<=256&&!s.chars().any(char::is_control)).ok_or("E_TYPE: bounded visual source identity")?;
    let generation=integer(v,"generation")?;if generation==0{return Err("E_PERMISSION: active host capture generation required".into());}
    let captured=integer(v,"capturedElapsedMs")?;let now=integer(v,"nowElapsedMs")?;
    if now<captured||now-captured>=2500{return Err("E_STALE: current nonfuture visual source younger than 2500 ms required".into());}
    let maximum=if tile{4096}else{1_000_000};let width=axis(v,"width",4,maximum)?;let height=axis(v,"height",4,maximum)?;
    let native_width=axis(v,"nativeWidth",1,1_000_000)?;let native_height=axis(v,"nativeHeight",1,1_000_000)?;
    if tile{
        if width as usize*height as usize>crate::perception::raster::MAX_PIXELS{return Err("E_RESOURCE: native visual tile pixel extent".into());}
        if !sha(&v["pixelSha256"])||v["pixelDigestEncoding"]!="sha256(le32(width)||le32(height)||row_major_rgb8)"
            ||v["coordinateSpace"]!="sampled_pixels"||v["rawPixelsRetained"]!=false||integer(v,"ageMs")?!=now-captured{
            return Err("E_INTEGRITY: native visual source derivation metadata".into());
        }
    }else if v.get("ageMs").is_some()&&integer(v,"ageMs")?!=now-captured{return Err("E_INTEGRITY: scene source age changed".into());}
    Ok(Source{value:v,id,generation,captured,now,width,height,native_width,native_height})
}
struct Tile<'a>{source:Source<'a>,bounds:[u32;4],frame:[u32;2],regions:Vec<&'a Value>,content_digest:&'a str}
fn observed_tile<'a>(v:&'a Value,ids:&mut BTreeSet<&'a str>,cancel:&AtomicBool)->Result<Tile<'a>,String>{
    cancelled(cancel)?;if v["schema"]!="asterion.control.visual-tile/1"{return Err("E_TYPE: original native visual tile required".into());}
    let source=observed_source(&v["source"],true)?;let geometry=&v["tile"];
    let (left,top)=(axis(geometry,"left",0,1_000_000)?,axis(geometry,"top",0,1_000_000)?);
    let (fw,fh)=(axis(geometry,"frameWidth",4,1_000_000)?,axis(geometry,"frameHeight",4,1_000_000)?);
    let bounds=[left,top,left+source.width,top+source.height];
    if bounds[2]>fw||bounds[3]>fh{return Err("E_SCOPE: observed tile outside sampled frame".into());}
    if !sha(&v["contentDigest"])||v["contentDigest"]!=digest("control.perception.scene-content",&json!({"source":v["source"],"tile":geometry,"regions":v["regions"]}))?{
        return Err("E_INTEGRITY: visual source, tile or measured regions changed".into());
    }
    let regions=v["regions"].as_array().ok_or("E_TYPE: observed tile region array")?;
    let mut area=0u64;
    for region in regions{
        cancelled(cancel)?;
        let id=region["id"].as_str().filter(|s|!s.is_empty()&&s.len()<=256&&!s.chars().any(char::is_control)).ok_or("E_TYPE: measured region identity")?;
        if !ids.insert(id){return Err("E_INTEGRITY: duplicate visual region identity".into());}
        if region["descriptorDigest"]!=digest("control.perception.shape",&region["shape"])?{return Err("E_INTEGRITY: observed visual feature changed".into());}
        if family(&region["shape"])!="asterion.control.visual-shape/1"{return Err("E_TYPE: raw tile occupancy representation required".into());}
        shape(&region["shape"])?;
        let raw=region["bounds"].as_array().filter(|a|a.len()==4).ok_or("E_TYPE: sampled visual region bounds")?;let mut b=[0u32;4];
        for(i,n)in raw.iter().enumerate(){b[i]=n.as_u64().filter(|n|*n<=1_000_000).ok_or("E_TYPE: exact bounded visual coordinate")?as u32;}
        if b[0]>=b[2]||b[1]>=b[3]||b[0]<left||b[1]<top||b[2]>bounds[2]||b[3]>bounds[3]{return Err("E_INTEGRITY: visual region outside its actual tile".into());}
        let count=integer(region,"area")?;
        if region["shape"]["width"]!=b[2]-b[0]||region["shape"]["height"]!=b[3]-b[1]||region["shape"]["area"]!=count||count==0||count<3&&region["geometry"]["smallSeamFragment"]!=true{
            return Err("E_INTEGRITY: measured region shape extent or area differs from source bounds".into());
        }
        let native=crate::perception::raster::native_bounds(b,fw,fh,source.native_width,source.native_height);
        if region["nativeBounds"]!=json!(native)||region["touchesTileEdges"]!=json!([b[0]==left,b[1]==top,b[2]==bounds[2],b[3]==bounds[3]]){
            return Err("E_INTEGRITY: measured native mapping or tile-edge flags changed".into());
        }
        if region["meanRgb"].as_array().is_none_or(|a|a.len()!=3||a.iter().any(|v|v.as_u64().is_none_or(|n|n>255)))||integer(region,"meanLuminance")?>255{
            return Err("E_TYPE: measured visual RGB and luminance bytes".into());
        }
        area=area.checked_add(count).ok_or("E_RESOURCE: measured visual area overflow")?;
    }
    let pixels=source.width as u64*source.height as u64;
    if integer(v,"processedPixels")?!=pixels||integer(v,"contrastPixels")?>pixels
        ||area.checked_add(integer(v,"discardedNoisePixels")?)!=Some(integer(v,"contrastPixels")?)
        ||v["rawPixelsRetained"]!=false||v["actionsAuthorized"]!=false{
        return Err("E_INTEGRITY: measured tile coverage or component accounting changed".into());
    }
    Ok(Tile{source,bounds,frame:[fw,fh],regions:regions.iter().collect(),content_digest:v["contentDigest"].as_str().unwrap()})
}
fn disjoint_tiles(tiles:&[Tile<'_>],cancel:&AtomicBool)->Result<(),String>{
    let mut order=tiles.iter().map(|t|t.bounds).collect::<Vec<_>>();order.sort_unstable_by_key(|b|(b[0],b[1]));
    let mut active=BTreeMap::<u32,u32>::new();let mut endings=BTreeMap::<u32,Vec<u32>>::new();
    for b in order{
        cancelled(cancel)?;
        while endings.first_key_value().is_some_and(|(x,_)|*x<=b[0]){
            let (_,rows)=endings.pop_first().unwrap();for top in rows{cancelled(cancel)?;active.remove(&top);}
        }
        if active.range(..=b[1]).next_back().is_some_and(|(_,bottom)|*bottom>b[1])
            ||active.range(b[1]..).next().is_some_and(|(top,_)|*top<b[3]){
            return Err("E_INTEGRITY: overlapping visual tiles cannot count as disjoint frame coverage".into());
        }
        active.insert(b[1],b[3]);endings.entry(b[2]).or_default().push(b[1]);
    }Ok(())
}
struct Observation<'a>{source:Source<'a>,frame:[u32;2],regions:Vec<&'a Value>,tiles:Vec<Tile<'a>>,coverage:Value,content_digest:String}
fn observation<'a>(v:&'a Value,cancel:&AtomicBool)->Result<Observation<'a>,String>{
    let mut ids=BTreeSet::new();
    let (source,frame,tiles)=match v["schema"].as_str(){
        Some("asterion.control.visual-tile/1")=>{let tile=observed_tile(v,&mut ids,cancel)?;(tile.source,tile.frame,vec![tile])},
        Some("asterion.control.multiscale-scene/1")=>{
            let source=observed_source(&v["source"],false)?;let frame=[source.width,source.height];let mut tiles=vec![];
            for value in v["tiles"].as_array().ok_or("E_TYPE: observed scene tile array")?{
                let tile=observed_tile(value,&mut ids,cancel)?;let inner=tile.source;
                if tile.frame!=frame||inner.id!=source.id||inner.generation!=source.generation||inner.captured!=source.captured
                    ||inner.now>source.now||inner.native_width!=source.native_width||inner.native_height!=source.native_height{
                    return Err("E_INTEGRITY: visual tile source differs from its enclosing scene".into());
                }tiles.push(tile);
            }disjoint_tiles(&tiles,cancel)?;(source,frame,tiles)
        },_=>return Err("E_TYPE: native tile or tiled scene observation required".into())
    };
    let processed=tiles.iter().map(|t|t.source.width as u64*t.source.height as u64).sum::<u64>();let required=frame[0]as u64*frame[1]as u64;
    let complete=processed==required;
    if v["schema"]=="asterion.control.multiscale-scene/1"{
        if integer(v,"processedPixels")?!=processed||integer(v,"requiredPixels")?!=required||integer(v,"processedTiles")?!=tiles.len()as u64
            ||integer(v,"requiredTiles")?<tiles.len()as u64||integer(v,"requiredTiles")?==0
            ||v["complete"]!=complete||v["available"]!=!tiles.is_empty()||complete&&integer(v,"requiredTiles")?!=tiles.len()as u64
            ||v["rawPixelsRetained"]!=false||v["actionsAuthorized"]!=false{
            return Err("E_INTEGRITY: explicit visual scene coverage differs from actual disjoint tiles".into());
        }
    }
    let coverage=json!({"complete":complete,"processedPixels":processed,"requiredPixels":required,"processedTiles":tiles.len(),
        "sampledFrameWidth":frame[0],"sampledFrameHeight":frame[1],"missingPixelsAreAbsentObjects":false});
    let content_digest=digest("control.perception.observation-content",&json!({"source":source.value,"tiles":tiles.iter().map(|t|t.content_digest).collect::<Vec<_>>(),"coverage":coverage}))?;
    let regions=tiles.iter().flat_map(|t|t.regions.iter().copied()).collect();
    Ok(Observation{source,frame,regions,tiles,coverage,content_digest})
}
// Old observations without seam receipts stay in their original representation.
// Do not compare incomparable descriptor families or invent missing samples.
fn composed(observed:&Observation<'_>,cancel:&AtomicBool)->Result<Vec<Value>,String>{
    let tiles=observed.tiles.iter().map(|t|(t.bounds,t.regions.as_slice())).collect::<Vec<_>>();
    let native=[observed.source.native_width,observed.source.native_height];
    if let Some(groups)=crate::perception::geometry::compose(&tiles,observed.frame,native,observed.coverage["complete"]==true,cancel)?{
        return Ok(groups);
    }
    Ok(observed.regions.iter().map(|v|(*v).clone()).collect())
}
fn feature_bytes(features:&[Value])->Result<u64,String>{
    features.iter().try_fold(0u64,|sum,value|Ok(sum.saturating_add(resident_bytes(value)?)))
}
fn recognize(q:&Value,cancel:&AtomicBool)->Result<Value,String>{
    if resident_bytes(q)?.saturating_mul(3)>q["grant"]["memoryBytes"].as_u64().unwrap_or(64<<20){return Err("E_RESOURCE: visual recognition working set".into());}
    let m=open(&q["model"],cancel)?;let observed=observation(&q["observation"],cancel)?;let features=&composed(&observed,cancel)?;
    let mut labels:BTreeMap<(String,String,String),Vec<usize>>=BTreeMap::new();
    for (i,e) in m.examples.iter().enumerate(){cancelled(cancel)?;labels.entry((e.kind.clone(),e.label.clone(),family(&e.shape).to_owned())).or_default().push(i);}
    // Every alternative retains its actual evidence. Account for the product
    // of observed regions and acquired label/source inventories before creating
    // output, rather than only charging the much smaller input JSON.
    let evidence_bytes=m.examples.iter().fold(0u64,|sum,e|sum.saturating_add(
        e.id.len() as u64+e.source_root.len() as u64+256));
    let alternatives_bytes=(features.len() as u64).saturating_mul(
        (labels.len()as u64).saturating_mul(1024).saturating_add(evidence_bytes)).saturating_mul(3);
    // Cached validated descriptors and nearest-source/index vectors are real
    // working memory. Charge them before allocating, including an empty scene.
    let descriptor_bytes=feature_bytes(features)?.saturating_add(m.examples.len()as u64*1024).saturating_add(features.len()as u64*1024);

    if resident_bytes(q)?.saturating_mul(3).saturating_add(feature_bytes(features)?.saturating_mul(2)).saturating_add(alternatives_bytes).saturating_add(descriptor_bytes)>
        q["grant"]["memoryBytes"].as_u64().unwrap_or(64<<20){
        return Err("E_RESOURCE: all visual label/evidence alternatives need a larger admitted working set".into());
    }
    // Parse and normalize each measured shape once. No label, alternative or
    // source partition is discarded by this reuse.
    let mut measured=Vec::with_capacity(m.examples.len());
    for e in &m.examples{cancelled(cancel)?;measured.push(shape(&e.shape)?);}
    let mut observed_shapes=Vec::with_capacity(features.len());
    for feature in features{cancelled(cancel)?;observed_shapes.push(representations(feature)?);}
    // Infer two complementary class envelopes from distinct acquisition
    // sources. The nearest-example bound preserves localized variants. The
    // source-balanced distribution bound gives every source equal weight,
    // regardless of how many copies/examples that source contributed.
    // Both are acquisition fit, never independent calibration.
    struct Envelope<'a>{counts:BTreeMap<&'a str,usize>,nearest:f64,balanced:f64}
    let mut envelopes=BTreeMap::new();
    for (label,examples) in &labels{
        let mut counts=BTreeMap::new();
        for &i in examples{*counts.entry(m.examples[i].source_root.as_str()).or_insert(0usize)+=1;}
        let (mut radius,mut distribution)=(0f64,0f64);
        if counts.len()>=2{
            let mut nearest=vec![f64::INFINITY;examples.len()];
            let mut balanced=vec![0f64;examples.len()];
            // One symmetric metric evaluation per unordered cross-source
            // pair; weight each source by its own example count.
            for (i,&a) in examples.iter().enumerate(){cancelled(cancel)?;for (j,&b) in examples.iter().enumerate().skip(i+1){
                cancelled(cancel)?;
                let sa=m.examples[a].source_root.as_str();let sb=m.examples[b].source_root.as_str();
                if sa==sb{continue;}
                let d=measured_distance(&measured[a],&measured[b]);nearest[i]=nearest[i].min(d);nearest[j]=nearest[j].min(d);
                balanced[i]+=d/counts[sb]as f64;balanced[j]+=d/counts[sa]as f64;
            }}
            for value in nearest{radius=radius.max(value);}
            for value in balanced{distribution=distribution.max(value/(counts.len()-1)as f64);}
        }
        envelopes.insert(label.clone(),Envelope{counts,nearest:radius,balanced:distribution});
    }
    let mut output=vec![];let mut roots=BTreeSet::new();
    for (feature_index,feature) in features.iter().enumerate(){cancelled(cancel)?;
        // Observation admission already checked both the shape digest and the
        // enclosing source/tile/region content digest before semantic use.
        let mut alternatives=vec![];
        let clipped=clipped(feature);
        for (label,examples) in &labels{
            cancelled(cancel)?;
            let Some((_,descriptor))=observed_shapes[feature_index].iter().find(|(schema,_)|*schema==label.2.as_str())else{continue;};
            let envelope=&envelopes[label];let groups=envelope.counts.len();
            let mut nearest=f64::INFINITY;let mut balanced=0f64;let mut evidence=vec![];
            for &i in examples{
                cancelled(cancel)?;let e=&m.examples[i];let d=measured_distance(descriptor,&measured[i]);
                balanced+=d/envelope.counts[e.source_root.as_str()]as f64;
                if d<nearest{nearest=d;evidence.clear();evidence.push(e.id.clone());}else if d==nearest{evidence.push(e.id.clone());}
            }
            balanced/=groups as f64;
            alternatives.push(json!({"kind":label.0,"label":label.1,"representation":label.2,"distance":nearest,"acquiredRadius":envelope.nearest,"sourceGroups":groups,
                "withinAcquiredEnvelope":groups>=2&&nearest<=envelope.nearest&&!clipped,
                "sourceBalancedDistance":balanced,"sourceBalancedRadius":envelope.balanced,
                "withinSourceBalancedEnvelope":groups>=2&&balanced<=envelope.balanced+f64::EPSILON*envelope.balanced.max(1.)*examples.len()as f64&&!clipped,
                "nearestEvidence":evidence,
                "sourceRoots":examples.iter().map(|&i|m.examples[i].source_root.clone()).collect::<BTreeSet<_>>()}));
        }
        alternatives.sort_by(|a,b|a["distance"].as_f64().unwrap().total_cmp(&b["distance"].as_f64().unwrap()));
        let accepted:Vec<_>=alternatives.iter().filter(|v|v["withinAcquiredEnvelope"]==true).collect();
        let identities=accepted.iter().map(|v|(v["kind"].as_str().unwrap(),v["label"].as_str().unwrap())).collect::<BTreeSet<_>>();
        // A distribution-supported candidate must also have localized
        // support. A rival that passes either nearest envelope keeps the
        // identity ambiguous rather than being erased by another family.
        let selected=if identities.len()==1{accepted.iter().copied().find(|v|v["withinSourceBalancedEnvelope"]==true)}else{None};
        if selected.is_some(){for value in &accepted{for root in value["sourceRoots"].as_array().unwrap(){roots.insert(root.as_str().unwrap().to_owned());}}}
        let fragments=feature.get("fragments").cloned().unwrap_or_else(||json!([feature["id"]]));
        output.push(json!({"region":feature["id"],"bounds":feature["bounds"],"nativeBounds":feature["nativeBounds"],
            "measuredShape":feature["shape"],"measuredTopology":feature["topology"],"measuredTopologyDigest":feature["topologyDigest"],"measuredSpatial":feature["spatial"],"measuredSpatialDigest":feature["spatialDigest"],"measuredProfile":feature["profile"],"measuredProfileDigest":feature["profileDigest"],"measuredDescriptorDigest":feature["descriptorDigest"],
            "fragments":fragments,"acquisitionEligibleGeometry":!clipped,"joinedBoundaryEdges":feature["joinedBoundaryEdges"].as_u64().unwrap_or(0),
            "candidateLabel":selected.map(|v|v["label"].clone()),"candidateKind":selected.map(|v|v["kind"].clone()),
            "state":if selected.is_some(){"acquired-match"}else if clipped{"incomplete-tile-shape"}else if identities.len()>1{"ambiguous"}else if identities.len()==1{"insufficient-distribution-support"}else{"unacquired"},
            "unavailableRepresentationGroups":labels.len()-alternatives.len(),"alternatives":alternatives,"independentlyCalibrated":false}));
    }
    let glyphs:Vec<_>=output.iter().filter(|r|r["candidateKind"]=="glyph").cloned().collect();
    Ok(json!({"state":"interpreted","schema":"asterion.control.visual-interpretation/1","modelRevision":q["model"]["revision"],
        "source":observed.source.value,"sourceRoots":roots,"regions":output,"glyphCandidates":glyphs,
        "coverage":observed.coverage,"observationDigest":observed.content_digest,"digestEstablishesCaptureAuthority":false,
        "evidence":"geometric nearest-example and source-balanced class distribution agreement; unresolved competing identities remain ambiguous; acquisition fit only",
        "textCompositionRequired":true,"semanticActionIdentityEstablished":false,"generalVisualUnderstanding":false,
        "independentQualification":false,"actionsAuthorized":false,"rawPixelsRetained":false}))
}
// Temporal context can disambiguate geometrically identical alternatives
// only as a measured, conditional hypothesis. Fit axis-aligned motion to
// mutually unique shape anchors, never to the ambiguous pairs being ranked.
#[derive(Clone,Copy,Debug)]
struct TemporalAxis { scale:f64, offset:f64, residual:f64 }
#[derive(Clone,Copy,Debug)]
struct TemporalTransform { x:TemporalAxis,y:TemporalAxis }
fn temporal_bounds(region:&Value)->Result<[f64;4],String>{
    let a=region["nativeBounds"].as_array().filter(|v|v.len()==4).ok_or("E_INTEGRITY: temporal native bounds")?;
    let mut b=[0.;4];for(i,v)in a.iter().enumerate(){b[i]=v.as_u64().filter(|n|*n<=1_000_000).ok_or("E_INTEGRITY: temporal native coordinate")? as f64;}
    if b[2]<=b[0]||b[3]<=b[1]{return Err("E_INTEGRITY: empty temporal native bounds".into());}Ok(b)
}
fn axis_residual(scale:f64,offset:f64,points:&[(f64,f64)])->f64{
    points.iter().map(|(a,b)|(a*scale+offset-b).abs()).fold(0.,f64::max)
}
fn fit_temporal_axis(points:&[(f64,f64)],separated:bool,tolerance:f64)->Option<TemporalAxis>{
    if points.len()<4{return None;}
    let n=points.len() as f64;
    let offset=points.iter().map(|(a,b)|b-a).sum::<f64>()/n;
    let residual=axis_residual(1.,offset,points);
    if residual<=tolerance{return Some(TemporalAxis{scale:1.,offset,residual});}
    // Endpoints alone can fit scale to a single shape. Require independently
    // separated anchor centers on this axis before allowing scale.
    if !separated{return None;}
    let mx=points.iter().map(|(a,_)|a).sum::<f64>()/n;
    let my=points.iter().map(|(_,b)|b).sum::<f64>()/n;
    let variance=points.iter().map(|(a,_)|(a-mx).powi(2)).sum::<f64>();
    if variance<=0.{return None;}
    let scale=points.iter().map(|(a,b)|(a-mx)*(b-my)).sum::<f64>()/variance;
    let offset=my-scale*mx;
    let residual=axis_residual(scale,offset,points);
    if !scale.is_finite()||scale<=0.||!offset.is_finite()||residual>tolerance{return None;}
    Some(TemporalAxis{scale,offset,residual})
}
fn temporal_transform(anchors:&[([f64;4],[f64;4])],tol:[f64;2],cancel:&AtomicBool)->Result<Option<TemporalTransform>,String>{
    if anchors.len()<2{return Ok(None);}
    let mut axes=[Vec::new(),Vec::new()];
    let mut min=[f64::INFINITY;2];let mut max=[f64::NEG_INFINITY;2];
    for(a,b)in anchors{cancelled(cancel)?;for axis in 0..2{
        let center=(a[axis]+a[axis+2])/2.;min[axis]=min[axis].min(center);max[axis]=max[axis].max(center);
        axes[axis].push((a[axis],b[axis]));axes[axis].push((a[axis+2],b[axis+2]));
    }}
    let separated=[max[0]-min[0]>tol[0]*2.,max[1]-min[1]>tol[1]*2.];
    if !separated[0]&&!separated[1]{return Ok(None);}
    let Some(x)=fit_temporal_axis(&axes[0],separated[0],tol[0])else{return Ok(None);};
    let Some(y)=fit_temporal_axis(&axes[1],separated[1],tol[1])else{return Ok(None);};
    Ok(Some(TemporalTransform{x,y}))
}
fn contextual_residual(a:[f64;4],b:[f64;4],t:TemporalTransform)->[f64;2]{
    [(a[0]*t.x.scale+t.x.offset-b[0]).abs().max((a[2]*t.x.scale+t.x.offset-b[2]).abs()),
     (a[1]*t.y.scale+t.y.offset-b[1]).abs().max((a[3]*t.y.scale+t.y.offset-b[3]).abs())]
}
fn track(q:&Value,cancel:&AtomicBool)->Result<Value,String>{
    if resident_bytes(q)?.saturating_mul(3)>q["grant"]["memoryBytes"].as_u64().unwrap_or(64<<20){return Err("E_RESOURCE: temporal visual working set".into());}
    let old=observation(&q["previous"],cancel)?;let new=observation(&q["current"],cancel)?;let(a,b)=(old.source,new.source);
    let(previous,current,now)=(a.captured,b.captured,b.now);
    if a.generation!=b.generation||a.native_width!=b.native_width||a.native_height!=b.native_height||old.frame!=new.frame
        ||current<previous||a.now>now||now-previous>=2500{return Err("E_STALE: comparable current capture generation, clock and extents required".into());}
    if current==previous{
        if a.id!=b.id{return Err("E_INTEGRITY: conflicting visual frames at one timestamp".into());}
        let previous_tiles=old.tiles.iter().map(|t|(t.bounds,t.source.value)).collect::<BTreeMap<_,_>>();
        for tile in &new.tiles{cancelled(cancel)?;if previous_tiles.get(&tile.bounds).is_some_and(|source|source["pixelSha256"]!=tile.source.value["pixelSha256"]){
            return Err("E_INTEGRITY: conflicting source pixels in the same captured tile".into());
        }}
    }
    let left=&composed(&old,cancel)?;let right=&composed(&new,cancel)?;
    let threshold=q["maximumShapeDistance"].as_f64().unwrap_or(0.25);
    if !threshold.is_finite()||threshold<0.{return Err("E_TYPE: nonnegative explicit geometric distance threshold".into());}
    let descriptor_bytes=(left.len()as u64).saturating_add(right.len()as u64).saturating_mul(1024);
    if resident_bytes(q)?.saturating_mul(3).saturating_add(feature_bytes(left)?.saturating_add(feature_bytes(right)?).saturating_mul(2)).saturating_add((left.len()as u64).saturating_mul(right.len()as u64).saturating_mul(1024)).saturating_add(descriptor_bytes)>q["grant"]["memoryBytes"].as_u64().unwrap_or(64<<20){return Err("E_RESOURCE: temporal alternatives need a larger admitted working set".into());}
    let mut previous_shapes=Vec::with_capacity(left.len());let mut current_shapes=Vec::with_capacity(right.len());
    for region in left{cancelled(cancel)?;previous_shapes.push(representations(region)?);}
    for region in right{cancelled(cancel)?;current_shapes.push(representations(region)?);}
    let mut alternatives=vec![];let mut old_counts=vec![0usize;left.len()];let mut new_counts=vec![0usize;right.len()];
    for (i,p) in previous_shapes.iter().enumerate(){cancelled(cancel)?;for (j,r) in current_shapes.iter().enumerate(){
        cancelled(cancel)?;
        if clipped(&left[i])||clipped(&right[j]){continue;}
        // When available, report projection evidence alongside the
        // established comparison. Preserve the existing threshold semantics.
        let common=p.iter().rev().filter(|(schema,_)|*schema!=crate::perception::geometry::PROFILE).find_map(|(schema,shape)|r.iter().find(|(other,_)|other==schema).map(|(_,other)|(*schema,shape,other)));
        let Some((representation,a,b))=common else{continue;};
        let d=measured_distance(a,b);if d<=threshold{
            let detail=match (p.iter().find(|(schema,_)|*schema==crate::perception::geometry::PROFILE),
                              r.iter().find(|(schema,_)|*schema==crate::perception::geometry::PROFILE)){
                (Some((_,x)),Some((_,y)))=>Some(measured_distance(x,y)),
                _=>None,
            };
            old_counts[i]+=1;new_counts[j]+=1;alternatives.push((i,j,d,representation,detail));
        }
    }}
    let left_bounds=left.iter().map(temporal_bounds).collect::<Result<Vec<_>,_>>()?;
    let right_bounds=right.iter().map(temporal_bounds).collect::<Result<Vec<_>,_>>()?;
    // One sampled-pixel uncertainty on each of the two measurements. Never
    // pretend a resized observation supplies sub-native-pixel precision.
    let tol=[2.*(a.native_width as f64/old.frame[0]as f64).max(1.),
             2.*(a.native_height as f64/old.frame[1]as f64).max(1.)];
    let mut anchors=vec![];let mut anchor_ids=vec![];
    for &(i,j,_,_,_) in &alternatives{
        cancelled(cancel)?;
        if old_counts[i]==1&&new_counts[j]==1{
            anchors.push((left_bounds[i],right_bounds[j]));
            anchor_ids.push(json!({"previous":left[i]["id"],"current":right[j]["id"]}));
        }
    }
    let transform=if current>previous{temporal_transform(&anchors,tol,cancel)?}else{None};
    let mut contextual_old=vec![0usize;left.len()];let mut contextual_new=vec![0usize;right.len()];
    let mut residuals=Vec::with_capacity(alternatives.len());
    for &(i,j,_,_,_) in &alternatives{
        cancelled(cancel)?;
        let residual=transform.map(|t|contextual_residual(left_bounds[i],right_bounds[j],t));
        if residual.is_some_and(|r|r[0]<=tol[0]&&r[1]<=tol[1]){
            contextual_old[i]+=1;contextual_new[j]+=1;
        }
        residuals.push(residual);
    }
    let mut correspondences=Vec::with_capacity(alternatives.len());
    for ((i,j,d,representation,detail),residual) in alternatives.into_iter().zip(residuals){
        cancelled(cancel)?;
        let fits=residual.is_some_and(|r|r[0]<=tol[0]&&r[1]<=tol[1]);
        let l=left_bounds[i];let r=right_bounds[j];
        correspondences.push(json!({"previous":left[i]["id"],"current":right[j]["id"],
            "previousBounds":left[i]["nativeBounds"],"currentBounds":right[j]["nativeBounds"],"shapeDistance":d,
            "representation":representation,"profileDistance":detail,
            "relation":if old_counts[i]==1&&new_counts[j]==1{"unique-geometric-correspondence"}else{"ambiguous-geometric-correspondence"},
            "conditionalTransformResidualNativePixels":residual,
            "contextualRelation":if transform.is_none(){"unavailable"}else if !fits{"inconsistent-with-anchor-transform"}
                else if contextual_old[i]==1&&contextual_new[j]==1{"reciprocal-conditional-correspondence"}else{"ambiguous-within-anchor-transform"},
            "candidateCenterDisplacementNativePixels":[(r[0]+r[2]-l[0]-l[2])/2.,(r[1]+r[3]-l[1]-l[3])/2.],
            "objectIdentityEstablished":false}));
    }
    let transform_evidence=transform.map(|t|json!({
        "method":"mutually_unique_shape_anchor_edges","anchors":anchor_ids,"scale":[t.x.scale,t.y.scale],
        "offsetNativePixels":[t.x.offset,t.y.offset],"maximumAnchorResidualNativePixels":[t.x.residual,t.y.residual],
        "toleranceNativePixels":tol,"wholeSceneMotionEstablished":false,"objectIdentityEstablished":false
    }));
    cancelled(cancel)?;
    Ok(json!({"state":"compared","schema":"asterion.control.visual-temporal/1","previousSource":a.value,"currentSource":b.value,
        "intervalMs":current-previous,"correspondences":correspondences,"distanceThreshold":threshold,
        "geometricTransformHypothesis":transform_evidence,"allShapeAlternativesRetained":true,
        "previousCoverage":old.coverage,"currentCoverage":new.coverage,"previousObservationDigest":old.content_digest,"currentObservationDigest":new.content_digest,
        "digestEstablishesCaptureAuthority":false,
        "unmatchedPrevious":left.iter().enumerate().filter(|(i,_)|old_counts[*i]==0).map(|(_,r)|r["id"].clone()).collect::<Vec<_>>(),
        "unmatchedCurrent":right.iter().enumerate().filter(|(i,_)|new_counts[*i]==0).map(|(_,r)|r["id"].clone()).collect::<Vec<_>>(),
        "missingRegionsAreAbsentObjects":false,"actionsAuthorized":false,"rawPixelsRetained":false}))
}
pub fn execute_cancelable(q:&Value,cancel:&AtomicBool)->Result<Value,String>{
    cancelled(cancel)?;match q["operation"].as_str().unwrap_or(""){
        "cognition.visual.learn"|"cognition.visual.retract"=>learn(q,cancel),
        "cognition.visual.recognize"=>recognize(q,cancel),"cognition.visual.track"=>track(q,cancel),
        _=>Err("E_OPERATION: native acquired visual operation".into())
    }
}


#[cfg(test)]
mod contextual_temporal_tests{
    use super::*;
    #[test]
    fn repeated_shapes_use_independent_anchor_context_without_identity(){
        let cancel=AtomicBool::new(false);
        let anchors=[([10.,10.,20.,20.],[30.,40.,40.,50.]),([80.,65.,95.,75.],[100.,95.,115.,105.])];
        let t=temporal_transform(&anchors,[2.,2.],&cancel).unwrap().unwrap();
        assert_eq!((t.x.scale,t.y.scale,t.x.offset,t.y.offset),(1.,1.,20.,30.));
        assert_eq!(contextual_residual([40.,40.,50.,50.],[60.,70.,70.,80.],t),[0.,0.]);
        assert!(contextual_residual([40.,40.,50.,50.],[85.,70.,95.,80.],t)[0]>2.);
        assert!(temporal_transform(&anchors[..1],[2.,2.],&cancel).unwrap().is_none());
    }
    #[test]
    fn independent_scale_and_inconsistent_anchors(){
        let cancel=AtomicBool::new(false);
        let anchors=[([10.,10.,20.,20.],[25.,37.,45.,67.]),([50.,60.,70.,80.],[105.,187.,145.,247.])];
        let t=temporal_transform(&anchors,[2.,2.],&cancel).unwrap().unwrap();
        assert!((t.x.scale-2.).abs()<1e-10&&(t.y.scale-3.).abs()<1e-10);
        let inconsistent=[anchors[0],anchors[1],([80.,90.,90.,100.],[60.,40.,70.,50.])];
        assert!(temporal_transform(&inconsistent,[2.,2.],&cancel).unwrap().is_none());
        cancel.store(true,Ordering::Release);
        assert!(temporal_transform(&anchors,[2.,2.],&cancel).is_err());
    }
}
