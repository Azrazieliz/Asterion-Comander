//! Control's transient, read-only visitor for an owner-selected K01.
//! No Control request may name a path, mint trust, run package code, or publish a record here.
//! The sole Android entry point takes a borrowed, already-open document descriptor.
use asterion_store::{
    host, native_session, neutral::identity::SemanticId, neutral_view,
    scene_asset::{NativeAsset, NativeView, RenderBudget},
};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::{
    cell::{Cell,OnceCell}, collections::BTreeMap, path::Path,
    sync::{atomic::{AtomicBool, AtomicU64, Ordering}, Arc, Mutex},
};

const AUTO:i32=0;
const PLATE:i32=1;
const MODEL:i32=2;
const LONG_SIDE:u32=576;
const MEMORY:usize=96<<20;
const ASSET_BYTES:usize=16<<20;
const MODEL_NODES:usize=4096;
const BAD:&str="Incompatible Character Knowledge or missing authored content.";
const INVALID:&str="The selected K01 could not be verified within the display limits.";
const STALE:&str="The selected revision changed. Select the file again.";
const CANCELLED:&str="Character display cancelled.";
const RIGHTS:&str="The document has a policy this viewer cannot authorize.";
const UNAVAILABLE:&str="No supported authored representation could be rendered.";
type Result<T>=std::result::Result<T,&'static str>;

fn require(ok:bool,reason:&'static str)->Result<()>{if ok{Ok(())}else{Err(reason)}}
fn text(value:&Value)->Result<&str>{
    value.as_str().filter(|s|!s.trim().is_empty()&&s.len()<=1024).ok_or(BAD)
}
fn populated(value:&Value)->bool{
    value.as_object().is_some_and(|v|!v.is_empty()) || value.as_array().is_some_and(|v|!v.is_empty())
}

#[derive(Default)]
struct Signal{cancel:AtomicBool,host:AtomicU64}
impl Signal{
    fn check(&self)->Result<()>{require(!self.cancel.load(Ordering::Acquire),CANCELLED)}
    fn stop(&self){
        self.cancel.store(true,Ordering::Release);
        let id=self.host.load(Ordering::Acquire);
        if id!=0{host::cancel(id);}
    }
}
// Rendering stays single-flight, but foreground callers may reserve independent
// future reads. Register before publishing cancellable Java work: cancelling a
// reservation must also win before native rendering begins. Exact handles avoid
// a global token floor that would invalidate an unrelated older manifestation.
struct Reservations{next:i64,entries:BTreeMap<i64,Arc<Signal>>,active:Option<i64>}
impl Reservations{
    const fn new()->Self{Self{next:1,entries:BTreeMap::new(),active:None}}
    fn reserve(&mut self)->Result<i64>{
        require(self.entries.len()<64,"Too many pending Character projections.")?;
        let next=self.next.checked_add(1).ok_or(INVALID)?;
        let token=self.next;self.next=next;
        self.entries.insert(token,Arc::new(Signal::default()));Ok(token)
    }
    fn start(&mut self,token:i64)->Result<Arc<Signal>>{
        let signal=self.entries.get(&token).ok_or(CANCELLED)?;
        signal.check()?;
        require(self.active.is_none(),"A Character projection is already in progress.")?;
        self.active=Some(token);Ok(Arc::clone(signal))
    }
    fn cancel(&self,token:i64){if let Some(signal)=self.entries.get(&token){signal.stop();}}
    fn release(&mut self,token:i64){if let Some(signal)=self.entries.remove(&token){signal.stop();}}
    fn finish(&mut self,token:i64){if self.active==Some(token){self.active=None;}}
}
static ACTIVE:Mutex<Reservations>=Mutex::new(Reservations::new());
struct Active(Arc<Signal>,i64);
impl Active{
    fn start(token:i64)->Result<Self>{
        let mut active=ACTIVE.lock().map_err(|_|INVALID)?;
        Ok(Self(active.start(token)?,token))
    }
}
impl Drop for Active{
    fn drop(&mut self){if let Ok(mut active)=ACTIVE.lock(){active.finish(self.1);}}
}

struct Document<'a>{id:u64,signal:&'a Signal,namespace:String,revision:String}
impl Drop for Document<'_>{
    fn drop(&mut self){
        self.signal.host.store(0,Ordering::Release);
        host::close(self.id);
    }
}
impl<'a> Document<'a>{
    fn open(path:&Path,pin:&str,signal:&'a Signal)->Result<Self>{
        signal.check()?;
        require(path.metadata().is_ok_and(|v|v.is_file())&&
            native_session::recognizes(path).unwrap_or(false),BAD)?;
        // Use the registered opening path, including any process-wide WP09 memory grant.
        let id=host::open(path.to_str().ok_or(BAD)?,&json!({
            "inspectUntrusted":true,"edit":false,"compute":false,"construct":false,
            "budget":{"work":120_000_000u64,"memory_bytes":MEMORY,"read_bytes":48<<20,
                "output_bytes":4<<20,"depth":128,"branches":100_000}
        })).map_err(|_|INVALID)?;
        signal.host.store(id,Ordering::Release);
        let mut doc=Self{id,signal,namespace:String::new(),revision:String::new()};
        let caps=doc.request(json!({"method":"capabilities"}))?;
        require(caps["protocol"]=="asterion.native/1"&&caps["profile"]=="K01"&&
            caps["authority"]=="VerifiedOriginOnly"&&caps["compute"]==false&&caps["edit"]==false,BAD)?;
        doc.namespace=text(&caps["namespace"])?.to_owned();
        doc.revision=text(&caps["revision"])?.to_owned();
        require(pin.is_empty()||doc.revision==pin,STALE)?;
        let inspect=doc.request(json!({"method":"inspect"}))?;
        require(inspect["namespace"]==doc.namespace&&inspect["revision"]==doc.revision&&
            inspect["discovery"].get("privateClinicalDraft").is_none(),BAD)?;
        Ok(doc)
    }
    fn request(&self,q:Value)->Result<Value>{
        self.signal.check()?;
        let reply=host::request(self.id,&q).map_err(|_|INVALID)?;
        self.signal.check()?;
        Ok(reply)
    }
    fn query(&self,mut q:Value)->Result<Value>{
        q["method"]=json!("nativeQuery");
        q["namespace"]=json!(self.namespace);
        q["revision"]=json!(self.revision);
        let result=self.request(q)?;
        require(result["complete"]==true&&result["revision"]==self.revision&&
            result["namespace"]==self.namespace,STALE)?;
        Ok(result)
    }
    fn owns(&self,id:&str)->bool{
        id.parse::<SemanticId>().is_ok_and(|parsed|parsed.namespace.to_string()==self.namespace&&parsed.to_string()==id)
    }
    fn read(&self,id:&str,kind:&str)->Result<Value>{
        require(self.owns(id),BAD)?;
        let mut reply=self.query(json!({"operation":"get","kind":"objects","id":id,"limit":1}))?;
        let rows=reply["records"].as_array_mut().filter(|rows|rows.len()==1).ok_or(BAD)?;
        let item=&mut rows[0];
        require(item["id"]==id&&item["kind"]=="Object"&&item["type"]==kind&&
            (item["authority"]==self.namespace||(kind=="asterion:profile"&&item.get("authority").is_none()))&&
            item["payload"].is_object(),BAD)?;
        Ok(item["payload"].take())
    }
    fn selection(&self)->Result<Selection>{
        let manifest=self.query(json!({"operation":"manifestMetadata"}))?;
        require(manifest["schema"]=="asterion.native-manifest-metadata/1"&&manifest["profile"]=="K01"&&
            manifest["observation"]=="actual-signed-manifest"&&manifest["canonicalMutation"]==false,BAD)?;
        let export=&manifest["exports"]["asterion.profile"];
        // An Android read permission is not publisher trust or a licence override.
        require(export["policy"].as_object().is_some_and(|v|v.is_empty()),RIGHTS)?;
        let profile=text(&export["object"])?;
        let validation=self.request(json!({"method":"derivativeValidate","namespace":self.namespace,
            "revision":self.revision,"expected":self.revision}))?;
        require(validation["state"]=="structurally-admissible",BAD)?;
        let root=self.read(profile,"asterion:profile")?;
        let single=|role:&str|->Result<&str>{
            let entries=root["content"][role].as_array().filter(|v|v.len()==1).ok_or(BAD)?;
            let id=text(&entries[0])?;
            require(self.owns(id)&&id!=profile,BAD)?;
            Ok(id)
        };
        let identity=single("character.identity")?;
        let model=single("character.model")?;
        let plate=single("character.canonical")?;
        require(model!=plate&&model!=identity&&plate!=identity,BAD)?;
        // Do not display private studies or equipment under a relabelled canonical slot.
        for (role,entries) in root["content"].as_object().ok_or(BAD)?{
            if !matches!(role.as_str(),"character.identity"|"character.model"|"character.canonical"){
                require(!entries.as_array().is_some_and(|v|v.iter().any(|id|id==model||id==plate||id==identity)),BAD)?;
            }
        }
        let entity=self.read(identity,"character:identity")?;
        let original=&root["data"]["character"]["identity"];
        let form=text(&entity["canonicalForm"])?;
        require(original["canonicalForm"]==form&&
            original["representations"]==entity["representations"]&&
            entity["representations"]["canonical"]==plate&&entity["representations"]["model"]==model,BAD)?;
        Ok(Selection{identity:identity.to_owned(),model:model.to_owned(),plate:plate.to_owned(),form:form.to_owned()})
    }
}
struct Selection{identity:String,model:String,plate:String,form:String}

// The renderer can only resolve actual resources in this signed revision.
// Aggregate counts are bounded even when the file repeats one tiny texture many times.
#[derive(Clone,Copy)]
struct Resource<'a>{id:&'a str,size:u64,sha:&'a str}
struct Resources<'a,'b>{doc:&'a Document<'b>,left:Cell<usize>,calls:Cell<u32>}
impl Resources<'_,'_>{
    // A valid document signature alone does not establish that its selected
    // representation and the separate owned byte record agree. Bind both
    // before offering that view, but fetch bytes only if actually rendered.
    fn binding<'a>(&self,native:&'a Value,mode:i32)->Result<Option<Resource<'a>>>{
        let Some(reference)=native.get("resource")else{return Ok(None);};
        let id=text(reference)?;
        let meta=self.doc.read(id,"native:resource")?;
        let size=meta["size"].as_u64().filter(|n|*n>0&&*n<=ASSET_BYTES as u64).ok_or(INVALID)?;
        let sha=text(&native["sha256"])?;
        let mime=text(&native["mime"])?;
        require(native["bytes"]==size&&meta["sha256"]==sha&&meta["mime"]==mime&&
            sha.len()==64&&sha.bytes().all(|c|c.is_ascii_digit()||matches!(c,b'a'..=b'f'))&&
            ((mode==MODEL&&mime=="model/gltf-binary")||(mode==PLATE&&mime.starts_with("image/"))),INVALID)?;
        Ok(Some(Resource{id,size,sha}))
    }
    fn fetch(&self,source:Resource<'_>,limit:usize)->Result<Vec<u8>>{
        self.calls.set(self.calls.get().checked_sub(1).ok_or(INVALID)?);
        require(source.size>0&&source.size<=limit.min(self.left.get()) as u64,INVALID)?;
        self.left.set(self.left.get()-source.size as usize);
        let raw=host::range(self.doc.id,source.id,0,source.size).map_err(|_|INVALID)?;
        self.doc.signal.check()?;
        require(raw.len() as u64==source.size&&source.sha==format!("{:x}",Sha256::digest(&raw)),INVALID)?;
        Ok(raw)
    }
    fn resolve(&self,id:&str,limit:usize,_:&AtomicBool)->asterion_store::Result<Vec<u8>>{
        require(self.calls.get()!=0,INVALID)?;
        let meta=self.doc.read(id,"native:resource")?;
        let source=Resource{id,size:meta["size"].as_u64().ok_or(INVALID)?,sha:text(&meta["sha256"])?};
        self.fetch(source,limit).map_err(Into::into)
    }
}

struct Pixels{width:u32,height:u32,argb:Vec<i32>}
impl Pixels{
    fn decode(width:u32,height:u32,raw:&[u8])->Result<Self>{
        require(width>0&&height>0&&width.max(height)<=LONG_SIDE&&raw.len()==(width*height*4) as usize,INVALID)?;
        require(raw.chunks_exact(4).any(|p|p[3]!=0),UNAVAILABLE)?;
        let argb=raw.chunks_exact(4).map(|p|i32::from_be_bytes([p[3],p[0],p[1],p[2]])).collect();
        Ok(Self{width,height,argb})
    }
}

struct Display{
    revision:String,namespace:String,identity:String,representation:String,form:String,
    mode:i32,candidates:i32,pixels:Pixels,timeline:Timeline,
}
fn backed_layers(layer:&Value,depth:usize)->bool{
    if depth>32{return false;}
    if layer.get("registeredBitmapSource").is_some()&&!layer["registeredBitmap"].is_object(){return false;}
    layer.get("layers").is_none_or(|rows|rows.as_array().is_some_and(|children|
        children.iter().all(|child|child.is_object()&&backed_layers(child,depth+1))))
}
fn plate_extent(native:&Value)->Result<[u32;2]>{
    require(native["independent"]!=false&&backed_layers(native,0)&&
        !matches!(native["construction"]["method"].as_str(),Some("crop"|"project-3d"|"render-3d"))&&
        populated(&native["palette"])&&populated(&native["legend"])&&
        (populated(&native["paths"])||populated(&native["layers"])||native["resource"].is_string()),UNAVAILABLE)?;
    let dimension=|field:&str,index:usize|->Result<u32>{
        let value=native.get(field).unwrap_or(&native["extent"][index]);
        value.as_u64().filter(|v|(1..=16_384).contains(v)).map(|n|n as u32).ok_or(UNAVAILABLE)
    };
    let (w,h)=(dimension("width",0)?,dimension("height",1)?);
    let extent=w.max(h);
    let fit=|n:u32|if extent<=LONG_SIDE{n}else{((n*LONG_SIDE+extent/2)/extent).max(1)};
    Ok([fit(w),fit(h)])
}

// The underlying mesh kernel deliberately supplies default white when no
// material is provided. That's useful for an inspector, not a K01 appearance.
fn authored_material(value:&Value)->bool{
    let emission=|v:&Value|v.as_array().is_some_and(|rgb|
        rgb.len()==3&&rgb.iter().any(|n|n.as_f64().is_some_and(|n|n>0.)));
    if let Some(original)=value.get("gltf"){
        // WP09 honors these two native overrides on a retained original,
        // not an unrelated native baseColor or baseTexture next to gltf.
        let pbr=&original["pbrMetallicRoughness"];
        return populated(&value["base_color"])||populated(&value["texture_rgba"])||
            populated(&pbr["baseColorFactor"])||populated(&pbr["baseColorTexture"])||
            (original["extensions"].get("KHR_materials_unlit").is_none()&&
                original["extensions"]["KHR_materials_emissive_strength"]["emissiveStrength"].as_f64()!=Some(0.)&&
                emission(&original["emissiveFactor"]));
    }
    ["baseColor","base_color","baseTexture","texture_rgba"].into_iter().any(|key|populated(&value[key]))||
        (value["unlit"]!=true&&emission(&value["emissive"]))
}
fn painted_mesh(native:&Value)->bool{
    let (Some(vertices),Some(faces))=(native["vertices"].as_array(),native["faces"].as_array())else{return false;};
    if vertices.len()<3||faces.is_empty(){return false;}
    let parts=native["parts"].as_array();
    let components=native["components"].as_array();
    let catalog=native["materials"].as_array().map(Vec::as_slice).unwrap_or_default();
    let indexed=|slot:&Value|slot.as_u64().and_then(|n|usize::try_from(n).ok())
        .and_then(|n|catalog.get(n)).is_some_and(authored_material);
    // Mirror scene_native::material_slot's layout-specific names and first
    // match. Index references once; a repeated label must not rescan the file.
    let names=OnceCell::new();
    let painted=|part:&Value,vertex_count:usize,face_count:usize|{
        let colors=&part["colors"];
        if colors.as_array().or_else(||colors["0"].as_array()).is_some_and(|rows|rows.len()==vertex_count){return true;}
        // A per-face binding replaces the part material. Neither an unused
        // swatch nor the renderer's default white is authored appearance.
        if !part["faceMaterials"].is_null(){
            return part["faceMaterials"].as_array().is_some_and(|rows|rows.len()==face_count&&rows.iter().all(indexed));
        }
        let assigned=&part["material"];
        if let Some(label)=assigned.as_str(){
            let labels=names.get_or_init(||{
                let mut labels=BTreeMap::new();
                for row in catalog{
                    let original=row.get("gltf").unwrap_or(row);
                    let name=if parts.is_some(){row["name"].as_str()}
                        else if components.is_none(){row["id"].as_str().or_else(||original["name"].as_str())}
                        else if row.get("gltf").is_some(){original["name"].as_str()}
                        else{row["id"].as_str()};
                    if let Some(name)=name{labels.entry(name).or_insert(row);}
                }
                labels
            });
            return labels.get(label).is_some_and(|row|authored_material(row));
        }
        authored_material(assigned)||indexed(assigned)
    };
    let Some(rows)=parts.or(components)else{return painted(native,vertices.len(),faces.len());};
    if rows.is_empty()||rows.len()>MODEL_NODES||(parts.is_some()&&components.is_some()){return false;}
    // K01 requires a complete top-level mesh. WP09 renders the partition
    // instead. Admit only exact contiguous bind-coordinate partitions with
    // the same local-to-global triangle incidence and winding. Never invent
    // a mesh from parts, or substitute geometry for a different root.
    let (mut vertex,mut face)=(0,0);
    for part in rows{
        let Some(points)=part.get("vertices").or_else(||part.get("positions")).and_then(Value::as_array)else{return false;};
        let Some(triangles)=part.get("faces").or_else(||part.get("triangles")).and_then(Value::as_array)else{return false;};
        if points.len()<3||triangles.is_empty()||vertices.get(vertex..vertex+points.len())!=Some(points.as_slice())||
            part.get("positions").is_some_and(|v|v.as_array()!=Some(points))||
            part.get("triangles").is_some_and(|v|v.as_array()!=Some(triangles))||
            !painted(part,points.len(),triangles.len()){return false;}
        for triangle in triangles{
            let Some(indices)=triangle.as_array().filter(|v|v.len()==3)else{return false;};
            let Some(global)=faces.get(face).and_then(Value::as_array).filter(|v|v.len()==3)else{return false;};
            if !indices.iter().zip(global).all(|(local,root)|local.as_u64().is_some_and(|n|
                n<points.len() as u64&&root.as_u64()==Some(vertex as u64+n))){return false;}
            face+=1;
        }
        vertex+=points.len();
    }
    vertex==vertices.len()&&face==faces.len()
}

fn can_model(native:&Value)->bool{
    text(&native["frame"]).is_ok()&&text(&native["units"]).is_ok()&&
    if native.get("resource").is_some(){
        native["mime"]=="model/gltf-binary"&&native["resource"].is_string()&&native["sha256"].is_string()
    }else{
        painted_mesh(native)
    }
}

// WP09 assigns a synthetic white material at the index immediately after
// the original glTF palette. Inspect only the active scene's decoded
// primitives: a material on another mesh cannot paint an unbound primitive.
// COLOR_0 is independently authored and is actually read by the renderer.
fn bound_glb_surfaces(description:&Value)->bool{
    let default_slot=description["materials"].as_array().map_or(0,Vec::len) as u64;
    description["primitives"].as_array().is_some_and(|rows|!rows.is_empty()&&rows.iter().all(|row|{
        row["material"].as_u64().is_some_and(|slot|slot<default_slot||(slot==default_slot&&
            row["attributes"].as_array().is_some_and(|attrs|attrs.iter().any(|a|a=="Colors(0)"))))
    }))
}

fn draw_plate(native:&Value,resources:&Resources<'_,'_>,binding:Option<Resource<'_>>)->Result<Pixels>{
    let extent=plate_extent(native)?;
    let (raster,_,_)=neutral_view::rasterize_illustration_bounded(native,Some(extent),
        &|id,limit,cancel|match binding{
            Some(source) if source.id==id=>resources.fetch(source,limit).map_err(Into::into),
            _=>resources.resolve(id,limit,cancel),
        },&resources.doc.signal.cancel,
        MEMORY as u64,450_000_000).map_err(|_|UNAVAILABLE)?;
    // A solid sheet, even an opaque one, is not a displayed character.
    require(raster.as_raw().chunks_exact(4).any(|p|p!=&raster.as_raw()[..4]),UNAVAILABLE)?;
    Pixels::decode(raster.width(),raster.height(),raster.as_raw())
}

// No invented timeline and no package invocation. Offer only actual decoded
// tracks with usable source times. These small descriptors cross JNI, never names,
// programs, frame buffers for other times, or persistent native handles.
struct Timeline{windows:Vec<f64>,clip:i32,phase:i32,seconds:f64,key:i32,source_time:String}
impl Timeline{
    fn absent()->Self{Self{windows:Vec::new(),clip:-1,phase:0,seconds:-1.,key:-1,source_time:String::new()}}
    fn from_asset(description:&Value)->Self{
        let mut out=Self::absent();
        let Some(rows)=description["animation"]["clips"].as_array()else{return out;};
        if rows.len()>1024{return out;}
        for (index,row) in rows.iter().enumerate(){
            let (Some(a),Some(b))=(row["start"].as_f64(),row["end"].as_f64())else{continue;};
            let tracks=["channels","surfaceTracks","materialChannels"].into_iter()
                .any(|k|row[k].as_u64().is_some_and(|count|count!=0))||row["mechanicalCoordinatePath"]==true;
            if tracks&&row["index"]==index&&a.is_finite()&&b.is_finite()&&a>=0.&&b>a&&b<=1e12{
                // The native renderer exposes its retained rational clock for
                // authored geometry. Do not equate imported float keys or a
                // material visibility window with that exact key capability.
                let clock=&row["clock"];
                let keys=if clock["units"]=="s"&&clock["encoding"]=="rational"&&row["materialChannels"]==0{
                    clock["times"].as_array().and_then(|v|i32::try_from(v.len()).ok()).unwrap_or(0)
                }else{0};
                out.windows.extend([index as f64,a,b,f64::from(keys)]);
            }
        }
        out
    }
    fn apply(&mut self,view:&mut NativeView,description:&Value,request:Sample<'_>)->Result<()>{
        if request.clip== -1{return Ok(());}
        let window=self.windows.chunks_exact(4).find(|row|row[0]==f64::from(request.clip))
            .ok_or("This model has no matching supported timeline.")?;
        // Never wrap the last phase to the beginning. A clip may start after zero.
        let (a,b)=(window[1],window[2]);
        let time=if request.key>=0{
            // Resolve the key on this newly verified object. Callers cannot
            // supply a fraction or silently round a short STEP onto the slider.
            require(f64::from(request.key)<window[3],BAD)?;
            let clip=&description["animation"]["clips"][request.clip as usize];
            let instant=&clip["clock"]["times"][request.key as usize];
            let n=instant["numerator"].as_u64().ok_or(BAD)?;
            let d=instant["denominator"].as_u64().filter(|d|*d!=0).ok_or(BAD)?;
            self.source_time=format!("{n}/{d}");
            self.key=request.key;
            // Use WP09's display-clock conversion; the receipt keeps the
            // authored numerator and denominator, not a decimal reconstruction.
            n as f64/d as f64
        }else{
            match request.phase{
                0=>a,1000=>b,phase=>a+(b-a)*(f64::from(phase)/1000.),
            }
        };
        require((a..=b).contains(&time),INVALID)?;
        view.animation=Some(request.clip as usize);
        view.loop_animation=false;
        view.time=time;
        self.clip=request.clip;self.phase=request.phase;self.seconds=time;
        Ok(())
    }
}
#[derive(Clone,Copy)]
struct Sample<'a>{representation:&'a str,clip:i32,phase:i32,key:i32}
impl Sample<'_>{
    fn check(&self,mode:i32)->Result<()>{
        require((self.representation.is_empty()||mode!=AUTO)&&
            ((self.clip== -1&&self.phase==0&&self.key== -1)||(mode==MODEL&&!self.representation.is_empty()&&
                self.clip>=0&&((self.key== -1&&(0..=1000).contains(&self.phase))||
                    (self.key>=0&&self.phase==0)))),BAD)
    }
}

// Only project() calls this, after its single full-mesh and resource preflight.
fn draw_model(id:&str,native:&Value,resources:&Resources<'_,'_>,binding:Option<Resource<'_>>,yaw:f32,sample:Sample<'_>)->Result<(Pixels,Timeline)>{
    let cancel=&resources.doc.signal.cancel;
    let budget=RenderBudget{resource_bytes:ASSET_BYTES,decoded_bytes:MEMORY,
        vertices:250_000,triangles:500_000,texture_pixels:8_388_608,
        fragment_work:100_000_000,nodes:MODEL_NODES};
    let origin=json!({"address":id,"revision":resources.doc.revision,"namespace":resources.doc.namespace});
    let asset=if let Some(source)=binding{
        let raw=resources.fetch(source,ASSET_BYTES)?;
        NativeAsset::load(&raw,native,origin,&budget,cancel)
    }else{
        NativeAsset::from_mesh_resources(native,origin,&budget,&|id,limit,c|resources.resolve(id,limit,c),cancel)
    }.map_err(|_|UNAVAILABLE)?;
    if binding.is_some(){require(bound_glb_surfaces(asset.describe()),UNAVAILABLE)?;}
    let mut view=NativeView::default();
    view.yaw=yaw;
    view.pitch=0.;
    view.background=Some([0,0,0,0]);
    view.loop_animation=false;
    let mut timeline=Timeline::from_asset(asset.describe());
    timeline.apply(&mut view,asset.describe(),sample)?;
    let frame=asset.render(416,LONG_SIDE,&view,&budget,cancel).map_err(|_|UNAVAILABLE)?;
    require(frame.face_ids().iter().any(|id|*id!=u32::MAX),UNAVAILABLE)?;
    Ok((Pixels::decode(frame.width(),frame.height(),frame.rgba())?,timeline))
}

#[cfg(test)]
fn display(path:&Path,mode:i32,pin:&str,yaw:f32,signal:&Signal)->Result<Display>{
    project(path,mode,pin,yaw,Sample{representation:"",clip:-1,phase:0,key:-1},signal)
}
fn project(path:&Path,mode:i32,pin:&str,yaw:f32,sample:Sample<'_>,signal:&Signal)->Result<Display>{
    sample.check(mode)?;
    require(matches!(mode,AUTO|MODEL|PLATE)&&yaw.is_finite()&&yaw.abs()<=std::f32::consts::TAU&&
        (mode==MODEL||yaw==0.)&&((mode==AUTO)==pin.is_empty()),BAD)?;
    let doc=Document::open(path,pin,signal)?;
    let selected=doc.selection()?;
    if !sample.representation.is_empty(){
        require(sample.representation==if mode==MODEL{&selected.model}else{&selected.plate},STALE)?;
    }
    let plate=doc.read(&selected.plate,"native:representation")?;
    let model=doc.read(&selected.model,"native:representation")?;
    let resources=Resources{doc:&doc,left:Cell::new(ASSET_BYTES),calls:Cell::new(32)};
    let plate_source=resources.binding(&plate,PLATE);
    let model_source=resources.binding(&model,MODEL);
    signal.check()?;
    // A mismatched selected resource never silently becomes a different view.
    let model_supported=can_model(&model);
    if mode==PLATE{plate_source?;}else if model_supported{model_source?;}
    let mut candidates=0;
    if plate_source.is_ok()&&plate_extent(&plate).is_ok(){candidates|=PLATE;}
    if model_source.is_ok()&&model_supported{candidates|=MODEL;}
    signal.check()?;
    let model_result=if mode!=PLATE&&candidates&MODEL!=0{
        draw_model(&selected.model,&model,&resources,model_source?,yaw,sample)
    }else{
        Err(UNAVAILABLE)
    };
    signal.check()?;
    let (used,representation,pixels,timeline)=match model_result{
        Ok((pixels,timeline))=>(MODEL,selected.model,pixels,timeline),
        Err(UNAVAILABLE) if mode!=MODEL&&candidates&PLATE!=0=>{
            // A missing model capability isn't evidence of a rig. Only genuine
            // canonical artwork can substitute, never a projected placeholder.
            if mode==AUTO{candidates&=!MODEL;}
            (PLATE,selected.plate,draw_plate(&plate,&resources,plate_source?)?,Timeline::absent())
        },
        Err(message)=>return Err(message),
    };
    signal.check()?;
    Ok(Display{namespace:doc.namespace.clone(),revision:doc.revision.clone(),
        identity:selected.identity,representation,form:selected.form,mode:used,candidates,pixels,timeline})
}

fn java_frame<'a>(env:&mut jni::JNIEnv<'a>,display:Display)->jni::errors::Result<jni::objects::JObject<'a>>{
    use jni::objects::JValue;
    let pixels=env.new_int_array(display.pixels.argb.len() as i32)?;
    env.set_int_array_region(&pixels,0,&display.pixels.argb)?;
    let times=env.new_double_array(display.timeline.windows.len() as i32)?;
    env.set_double_array_region(&times,0,&display.timeline.windows)?;
    let source_time=env.new_string(display.timeline.source_time)?;
    let revision=env.new_string(display.revision)?;
    let namespace=env.new_string(display.namespace)?;
    let identity=env.new_string(display.identity)?;
    let representation=env.new_string(display.representation)?;
    let form=env.new_string(display.form)?;
    env.new_object("com/asterion/control/ElysiumCharacter$Frame",
        "(Ljava/lang/String;Ljava/lang/String;Ljava/lang/String;Ljava/lang/String;Ljava/lang/String;IIII[I[DIIDILjava/lang/String;)V",
        &[JValue::Object(&revision),JValue::Object(&namespace),JValue::Object(&identity),
          JValue::Object(&representation),JValue::Object(&form),JValue::Int(display.mode),JValue::Int(display.candidates),
          JValue::Int(display.pixels.width as i32),JValue::Int(display.pixels.height as i32),JValue::Object(&pixels),
          JValue::Object(&times),JValue::Int(display.timeline.clip),JValue::Int(display.timeline.phase),
          JValue::Double(display.timeline.seconds),JValue::Int(display.timeline.key),JValue::Object(&source_time)])
}

#[no_mangle]
pub extern "system" fn Java_com_asterion_control_ElysiumCharacter_renderSelected(
    mut env:jni::JNIEnv,_class:jni::objects::JClass,descriptor:jni::sys::jint,mode:jni::sys::jint,
    revision:jni::objects::JString,yaw:jni::sys::jfloat,token:jni::sys::jlong,
    representation:jni::objects::JString,clip:jni::sys::jint,phase:jni::sys::jint,key:jni::sys::jint
)->jni::sys::jobject{
    let result=std::panic::catch_unwind(std::panic::AssertUnwindSafe(||->Result<jni::sys::jobject>{
        require(descriptor>=0,BAD)?;
        let pin:String=env.get_string(&revision).map_err(|_|BAD)?.into();
        let representation:String=env.get_string(&representation).map_err(|_|BAD)?.into();
        let guard=Active::start(token)?;
        // The caller holds this read-only descriptor until the synchronous return.
        // No path, dependency, grant, or executable comes from the chosen document.
        let path=format!("/proc/self/fd/{descriptor}");
        let image=project(Path::new(&path),mode,&pin,yaw,Sample{representation:&representation,clip,phase,key},&guard.0)?;
        Ok(java_frame(&mut env,image).map_err(|_|INVALID)?.into_raw())
    })).unwrap_or(Err(INVALID));
    match result{
        Ok(image)=>image,
        Err(message)=>{
            if !env.exception_check().unwrap_or(true){let _=env.throw_new("java/lang/IllegalStateException",message);}
            std::ptr::null_mut()
        }
    }
}

#[no_mangle]
pub extern "system" fn Java_com_asterion_control_ElysiumCharacter_cancel(
    _env:jni::JNIEnv,_class:jni::objects::JClass,token:jni::sys::jlong
){
    if let Ok(active)=ACTIVE.lock(){active.cancel(token);}
}

#[no_mangle]
pub extern "system" fn Java_com_asterion_control_ElysiumCharacter_reserveProjection(
    mut env:jni::JNIEnv,_class:jni::objects::JClass,
)->jni::sys::jlong{
    match ACTIVE.lock().map_err(|_|INVALID).and_then(|mut registry|registry.reserve()){
        Ok(token)=>token,
        Err(message)=>{let _=env.throw_new("java/lang/IllegalStateException",message);0},
    }
}
#[no_mangle]
pub extern "system" fn Java_com_asterion_control_ElysiumCharacter_releaseProjection(
    _env:jni::JNIEnv,_class:jni::objects::JClass,token:jni::sys::jlong,
){
    if let Ok(mut active)=ACTIVE.lock(){active.release(token);}
}

#[cfg(test)]
mod tests;
