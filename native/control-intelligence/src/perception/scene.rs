//! Locally adapted contrast features over separately admitted image tiles.
//! The whole image need not have a uniform border or fit in one native request.
//! These are measured shapes, not assumed semantic objects or action targets.
use super::{integer, source, source_json, TransientRgb};
use super::raster::{checkpoint, native_bounds, MAX_PIXELS};
use serde_json::{json,Value};
use sha2::{Digest,Sha256};
use std::{collections::VecDeque,sync::atomic::AtomicBool};

fn integral(values:&[u16],w:usize,h:usize,cancel:&AtomicBool)->Result<Vec<u64>,String>{
    let mut result=vec![0u64;(w+1)*(h+1)];
    for y in 0..h{checkpoint(cancel)?;let mut row=0;for x in 0..w{row+=values[y*w+x] as u64;result[(y+1)*(w+1)+x+1]=result[y*(w+1)+x+1]+row;}}
    Ok(result)
}
fn sum(integral:&[u64],stride:usize,x0:usize,y0:usize,x1:usize,y1:usize)->u64{
    integral[y1*stride+x1]+integral[y0*stride+x0]-integral[y0*stride+x1]-integral[y1*stride+x0]
}
fn threshold(rgb:&[u8],w:usize,h:usize,cancel:&AtomicBool)->Result<(Vec<u8>,Vec<u16>),String>{
    let mut luminance=Vec::with_capacity(w*h);
    for(i,p)in rgb.chunks_exact(3).enumerate(){if i%4096==0{checkpoint(cancel)?;}luminance.push(((77u32*p[0]as u32+150u32*p[1]as u32+29u32*p[2]as u32)>>8)as u16);}
    let table=integral(&luminance,w,h,cancel)?;let mut mask=vec![0u8;w*h];
    // Both polarities and three neighbourhood scales are measured. No global
    // background, hardcoded palette, text alphabet or border vote is assumed.
    for y in 0..h{checkpoint(cancel)?;for x in 0..w{
        let value=luminance[y*w+x]as i64;let mut positive=0;let mut negative=0;
        for radius in [3usize,7,15]{
            let (x0,y0,x1,y1)=(x.saturating_sub(radius),y.saturating_sub(radius),(x+radius+1).min(w),(y+radius+1).min(h));
            let mean=(sum(&table,w+1,x0,y0,x1,y1)/((x1-x0)*(y1-y0))as u64)as i64;
            if value-mean>=16{positive+=1;}if mean-value>=16{negative+=1;}
        }
        // A two-scale agreement reduces single-pixel codec noise. This is a
        // disclosed geometric filter, not a confidence score about content.
        mask[y*w+x]=if negative>=2{1}else if positive>=2{2}else{0};
    }}Ok((mask,luminance))
}

fn cell_capacities(width:usize,height:usize)->[u32;64]{
    // floor(position*8/extent)==cell exactly on the half-open integer interval
    // [ceil(cell*extent/8),ceil((cell+1)*extent/8)). Empty bins stay empty when
    // an extent is below eight pixels; no bounding-box raster scan is needed.
    let axis=|extent:usize|std::array::from_fn::<_,8,_>(|i|((i+1)*extent).div_ceil(8)-(i*extent).div_ceil(8));
    let x=axis(width);let y=axis(height);
    std::array::from_fn(|i|(x[i%8]*y[i/8])as u32)
}

pub(super) fn invoke(q:&Value,cancel:&AtomicBool)->Result<Value,String>{
    checkpoint(cancel)?;
    if q.get("cancelled").is_some_and(|v|v!=&json!(false)){return Err("E_CANCELLED: native scene stopped or invalid cancellation flag".into());}
    let mut s=source(&q["source"],true)?;
    let (w,h)=(s.width as usize,s.height as usize);let n=w*h;
    let tile=&q["tile"];
    let axis=|key:&str|integer(tile,key).and_then(|v|u32::try_from(v).map_err(|_|format!("E_TYPE: tile {key}")));
    let (left,top,fw,fh)=(axis("left")?,axis("top")?,axis("frameWidth")?,axis("frameHeight")?);
    if fw==0||fh==0||fw>1_000_000||fh>1_000_000||left.checked_add(s.width).is_none_or(|v|v>fw)||top.checked_add(s.height).is_none_or(|v|v>fh){return Err("E_SCOPE: tile outside the exact sampled frame".into());}
    let pixels=q["rgb"].as_array().filter(|v|v.len()==n*3).ok_or("E_TYPE: exact tiled RGB8 extent required")?;
    let memory=q["grant"]["memoryBytes"].as_u64().unwrap_or(32<<20);
    // Account for JSON channels, mask, integral image, work queue and feature
    // descriptors before processing. A rejected tile is retriable unchanged.
    let reserve=(n as u64).saturating_mul(256).saturating_add(131072);
    if reserve>memory{return Err(format!("E_RESOURCE: native tile needs at least {reserve} bytes of admitted working memory"));}
    let mut rgb=TransientRgb(Vec::with_capacity(n*3));
    for (i,p) in pixels.iter().enumerate(){if i%4096==0{checkpoint(cancel)?;}rgb.0.push(p.as_u64().filter(|v|*v<=255).ok_or("E_TYPE: exact RGB8 channel")? as u8);}
    let mut hash=Sha256::new();hash.update(s.width.to_le_bytes());hash.update(s.height.to_le_bytes());hash.update(&rgb.0);s.pixel_sha256=format!("{:x}",hash.finalize());
    if q["source"].get("pixelSha256").is_some_and(|v|v!=&json!(s.pixel_sha256)){return Err("E_INTEGRITY: tile raster changed".into());}
    let (mut mask,luminance)=threshold(&rgb.0,w,h,cancel)?;
    let mut regions=vec![];let mut discarded=0usize;let mut contrast_pixels=0usize;let mut feature_memory=0u64;
    for start in 0..n{
        if start%1024==0{checkpoint(cancel)?;}let polarity=mask[start];if polarity==0{continue;}
        let mut pending=VecDeque::from([start]);mask[start]=0;let mut points=vec![];
        let mut bounds=[w,h,0,0];let mut color=[0u64;3];let mut intensity=0u64;
        while let Some(p)=pending.pop_front(){
            if points.len()%1024==0{checkpoint(cancel)?;}
            let (x,y)=(p%w,p/w);points.push(p);bounds[0]=bounds[0].min(x);bounds[1]=bounds[1].min(y);bounds[2]=bounds[2].max(x+1);bounds[3]=bounds[3].max(y+1);
            for c in 0..3{color[c]+=rgb.0[p*3+c]as u64;}intensity+=luminance[p]as u64;
            for neighbour in [x.checked_sub(1).map(|v|y*w+v),(x+1<w).then_some(y*w+x+1),y.checked_sub(1).map(|v|v*w+x),(y+1<h).then_some((y+1)*w+x)].into_iter().flatten(){
                if mask[neighbour]==polarity{mask[neighbour]=0;pending.push_back(neighbour);}
            }
        }
        contrast_pixels+=points.len();
        // Keep subminimum components only at a tile edge, where an adjacent
        // measured fragment can establish the larger connected shape.
        if points.len()<3&&bounds[0]!=0&&bounds[1]!=0&&bounds[2]!=w&&bounds[3]!=h{discarded+=points.len();continue;}
        if reserve.saturating_add(feature_memory).saturating_add(8192)>memory{
            return Err("E_RESOURCE: scene feature inventory exceeds admitted memory; retry this exact tile with a larger grant".into());
        }
        let (bw,bh)=(bounds[2]-bounds[0],bounds[3]-bounds[1]);let mut cells=[0u32;64];let capacity=cell_capacities(bw,bh);
        for(i,&p)in points.iter().enumerate(){if i%1024==0{checkpoint(cancel)?;}cells[((p/w-bounds[1])*8/bh)*8+(p%w-bounds[0])*8/bw]+=1;}
        let occupancy:Vec<u8>=cells.iter().zip(capacity).map(|(a,b)|if b==0{0}else{(a*255/b)as u8}).collect();
        let whole=[left+bounds[0]as u32,top+bounds[1]as u32,left+bounds[2]as u32,top+bounds[3]as u32];
        let shape=json!({"schema":"asterion.control.visual-shape/1","occupancy":occupancy,"width":bw,"height":bh,
            "area":points.len(),"polarity":if polarity==1{"dark"}else{"light"}});
        let descriptor_digest=asterion_store::operative::digest("control.perception.shape",&shape).map_err(|e|e.to_string())?;
        let geometry=super::geometry::fragment(&mut points,w,h,bounds,left,top,cancel)?;
        let region=json!({"id":format!("tile:{left}:{top}:{}:{}",&s.pixel_sha256[..12],regions.len()),"bounds":whole,
            "nativeBounds":native_bounds(whole,fw,fh,s.native_width,s.native_height),"shape":shape,"descriptorDigest":descriptor_digest,
            "area":points.len(),"meanRgb":color.map(|c|c/points.len()as u64),"meanLuminance":intensity/points.len()as u64,
            "touchesTileEdges":[bounds[0]==0,bounds[1]==0,bounds[2]==w,bounds[3]==h],"semanticClass":null,
            "geometry":geometry,"evidence":"four-connected local-contrast agreement at multiple scales"});
        let cost=(serde_json::to_vec(&region).map_err(|e|e.to_string())?.len()as u64).saturating_mul(8).max(8192);
        feature_memory=feature_memory.saturating_add(cost);
        if reserve.saturating_add(feature_memory)>memory{return Err("E_RESOURCE: measured geometry exceeds the exact tile grant".into());}
        regions.push(region);
    }
    drop(rgb);mask.fill(0);
    // Reading order is a geometric hypothesis. Keep exact source boxes and
    // overlap rather than silently converting arbitrary shapes to characters.
    regions.sort_by_key(|r|(r["bounds"][1].as_u64().unwrap_or(0),r["bounds"][0].as_u64().unwrap_or(0)));
    let mut lines:Vec<(u64,u64,Vec<Value>)>=vec![];
    for region in &regions{
        checkpoint(cancel)?;
        let (y0,y1)=(region["bounds"][1].as_u64().unwrap(),region["bounds"][3].as_u64().unwrap());
        let mut matches=vec![];
        for (i,(lo,hi,_)) in lines.iter().enumerate(){if i%128==0{checkpoint(cancel)?;}let overlap=y1.min(*hi).saturating_sub(y0.max(*lo));if overlap*2>=((y1-y0).min(hi-lo)){matches.push(i);}}
        if matches.len()==1{let row=&mut lines[matches[0]];row.0=row.0.min(y0);row.1=row.1.max(y1);row.2.push(region["id"].clone());}
        else{lines.push((y0,y1,vec![region["id"].clone()]));}
    }
    checkpoint(cancel)?;
    let source=source_json(&s);let tile=json!({"left":left,"top":top,"frameWidth":fw,"frameHeight":fh});
    let content_digest=asterion_store::operative::digest("control.perception.scene-content",&json!({"source":source,"tile":tile,"regions":regions})).map_err(|e|e.to_string())?;
    checkpoint(cancel)?;
    Ok(json!({"schema":"asterion.control.visual-tile/1","source":source,"tile":tile,"contentDigest":content_digest,
        "contentDigestScope":"source+tile+regions; integrity only, not host capture authority",
        "regions":regions,"lineHypotheses":lines.into_iter().map(|(y0,y1,ids)|json!({"verticalSpan":[y0,y1],"regions":ids,"textEstablished":false})).collect::<Vec<_>>(),
        "contrastPixels":contrast_pixels,"discardedNoisePixels":discarded,"processedPixels":n,"tilePixelLimit":MAX_PIXELS,
        "uniformBorderRequired":false,"scales":[7,15,31],"contrastThreshold":16,"minimumScaleAgreement":2,
        "rawPixelsRetained":false,"ocrAvailable":false,"actionsAuthorized":false,"generalVisualSemantics":false,
        "limitations":["Local contrast components are not semantic objects.","Tile-edge components retain exact boundary runs for measured adjacent-tile composition; local thresholds may still split shapes.",
            "Only supplied sampled pixels were processed; unobserved resolution is not reconstructed.","Geometric reading-order hypotheses need acquired visual and linguistic evidence."]}))
}

#[cfg(test)]
mod tests{
    use super::*;
    #[test]
    fn analytical_cell_capacities_match_actual_integer_pixel_partitions(){
        for width in 1..=97{for height in 1..=41{
            let mut scanned=[0u32;64];for y in 0..height{for x in 0..width{scanned[(y*8/height)*8+x*8/width]+=1;}}
            assert_eq!(cell_capacities(width,height),scanned,"{width} by {height}");
        }}
        assert_eq!(cell_capacities(4096,16).iter().sum::<u32>(),65536);
    }
}
