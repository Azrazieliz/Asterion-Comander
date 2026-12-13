//! The binary packages are built by WP09's real signed constructor. The
//! geometry is intentionally synthetic. It proves rendering, not competence.
use super::*;
use ed25519_dalek::SigningKey;
use std::{fs, path::PathBuf, process::{Command, Stdio}};

const NS:&str="b57fe368-412d-44a7-93d8-68a5ba303486";

#[test]
fn projection_reservation_cancel_before_start_is_sticky_and_exact(){
    let mut registry=Reservations::new();
    let older=registry.reserve().unwrap();
    let newer=registry.reserve().unwrap();
    registry.cancel(newer);
    assert!(matches!(registry.start(newer),Err(CANCELLED)));
    // Canceling the newer request never advances a global retirement floor.
    let signal=registry.start(older).unwrap();
    assert!(signal.check().is_ok());
    registry.finish(older);
    registry.release(newer);
    registry.release(older);
    assert!(registry.entries.is_empty());
}

#[test]
fn projection_reservation_release_prevents_reuse_and_retains_single_flight(){
    let mut registry=Reservations::new();
    let first=registry.reserve().unwrap();
    let other=registry.reserve().unwrap();
    let signal=registry.start(first).unwrap();
    registry.release(first);
    assert_eq!(signal.check(),Err(CANCELLED));
    assert!(matches!(registry.start(first),Err(CANCELLED)));
    // Retirement cancels the work but does not permit concurrent allocation
    // before its existing render guard has actually left.
    assert!(registry.start(other).is_err());
    registry.finish(other);
    assert!(registry.start(other).is_err());
    registry.finish(first);
    assert!(registry.start(other).unwrap().check().is_ok());
    registry.finish(other);
    registry.release(other);
    let fresh=registry.reserve().unwrap();
    assert!(fresh>other&&fresh!=first);
    assert!(matches!(registry.start(first),Err(CANCELLED)));
    registry.release(first); // A late duplicate close cannot retire the new work.
    assert!(registry.start(fresh).unwrap().check().is_ok());
}

#[test]
fn projection_reservation_storage_is_bounded_and_released(){
    let mut registry=Reservations::new();
    let pending:Vec<_>=(0..64).map(|_|registry.reserve().unwrap()).collect();
    assert!(registry.reserve().is_err());
    for token in &pending{registry.cancel(*token);}
    assert!(registry.reserve().is_err()); // Cancellation does not pretend a ticket was released.
    for token in &pending{registry.release(*token);}
    assert!(registry.entries.is_empty());
    let fresh=registry.reserve().unwrap();
    assert!(fresh>*pending.last().unwrap());
    registry.release(fresh);
    registry.next=i64::MAX;
    assert!(registry.reserve().is_err());
    assert!(registry.entries.is_empty());
}

#[test]
fn projection_reservation_stop_does_not_wait_for_active_work(){
    use std::{sync::{mpsc,Barrier},thread,time::{Duration,Instant}};
    let registry=Arc::new(Mutex::new(Reservations::new()));
    let token=registry.lock().unwrap().reserve().unwrap();
    let signal=registry.lock().unwrap().start(token).unwrap();
    let entered=Arc::new(Barrier::new(2));
    let (release_work,wait_release)=mpsc::channel();
    let worker_registry=Arc::clone(&registry);
    let worker_entered=Arc::clone(&entered);
    let worker=thread::spawn(move||{
        worker_entered.wait();
        wait_release.recv_timeout(Duration::from_secs(5)).unwrap();
        assert_eq!(signal.check(),Err(CANCELLED));
        worker_registry.lock().unwrap().finish(token);
    });
    entered.wait();
    let (stopped,wait_stop)=mpsc::channel();
    let stop_registry=Arc::clone(&registry);
    let stopper=thread::spawn(move||{
        let started=Instant::now();
        stop_registry.lock().unwrap().release(token);
        stopped.send(started.elapsed()).unwrap();
    });
    // The active worker is deliberately still held at the barrier. Release is
    // an immediate signal, not a join on parsing, drawing or callback delivery.
    let elapsed=wait_stop.recv_timeout(Duration::from_secs(1)).unwrap();
    assert_eq!(registry.lock().unwrap().active,Some(token));
    release_work.send(()).unwrap();stopper.join().unwrap();worker.join().unwrap();
    assert!(registry.lock().unwrap().entries.is_empty());
    eprintln!("projection reservation stop with active worker held: {} ns (host signal only)",elapsed.as_nanos());
}

fn object(n:usize)->String{format!("{NS}:9f33a981-de1f-48f5-8970-{n:012x}")}
fn fixture(path:&Path,change:impl FnOnce(&mut Value)){
    let key=SigningKey::from_bytes(&[0x5c;32]);
    let key_path=path.with_extension("synthetic-key");
    fs::write(&key_path,key.to_bytes()).unwrap();
    let public:String=key.verifying_key().as_bytes().iter().map(|b|format!("{b:02x}")).collect();
    let (root,person,model,plate,study,detail)=(object(1),object(2),object(3),object(4),object(5),object(6));
    let identity=json!({"canonicalForm":"Signed geometry","name":"Authored host counterexample",
        "representations":{"model":model,"canonical":plate,"clinical":study,"detail/test":detail},
        "voice":{"availability":{"schema":"asterion.character-vocal-availability/1",
            "canonicalIdentity":"Signed geometry","state":"missing-evidence",
            "scope":"currently-retained-authorized-knowledge","sampleObjects":[],"mechanismObjects":[],
            "sampleCount":0,"playbackAvailable":false,"identityRealizationAvailable":false,
            "identityMechanism":null,"constructionComplete":false,"independentAcceptance":"required",
            "evidenceScope":["authored-visual-only-source"],"summary":"No attributed recordings.",
            "missingObligations":[{"role":"character.voice.samples","state":"missing-evidence"},
                {"role":"character.voice.mechanisms","state":"not-acquired"}]}}});
    let drawing=json!({"kind":"native-illustration","independent":true,"frame":"authored","units":"px",
        "width":16,"height":24,"paths":[{"id":"geometric-region","closed":true,
            "points":[[1,1],[14,1],[1,21]],"fill":"#cf5a2e"}],
        "palette":[{"rgb":[207,90,46]}],"legend":[{"text":"Synthetic geometric region"}]});
    let mesh=json!({"frame":"native","units":"m","vertices":[[-1.,-1.,0.],[1.,-1.,0.],[0.2,1.,0.]],
        "faces":[[0,1,2]],"normals":[[0.,0.,1.],[0.,0.,1.],[0.,0.,1.]],
        "material":{"baseColor":[0.8,0.2,0.1,1.0],"unlit":true}});
    let role=|id:&str,kind:&str,payload:Value|json!({"id":id,"kind":"Object","type":kind,
        "authority":NS,"payload":payload,"evidence":[]});
    let objects=json!({
        (&root):{"id":root,"kind":"Object","type":"asterion:profile","payload":{
            "content":{"character.identity":[person],"character.model":[model],"character.canonical":[plate],
                "character.clinical":[study],"character.details":[detail],"character.voice.samples":[],"character.voice.mechanisms":[]},
            "data":{"character":{"identity":identity}},"operations":{}}},
        (&person):role(&person,"character:identity",identity.clone()),
        (&model):role(&model,"native:representation",mesh),
        (&plate):role(&plate,"native:representation",drawing.clone()),
        (&study):role(&study,"native:representation",drawing.clone()),
        (&detail):role(&detail,"native:representation",drawing.clone())
    });
    let mut request=json!({"construct":true,"edit":true,"path":path,"namespace":NS,"profile":"K01",
        "signingKeyFile":key_path,"trustedKeys":{(NS):[public]},"chunks":[],
        "records":{"objects":objects,"assertions":{},"relations":{},"mechanisms":{}},
        "exports":{"asterion.profile":{"object":root,"policy":{},"closureRoots":[{"table":"objects","id":root}],
            "contract":{"id":"asterion.character.profile/1","version":1,"owner_revision":"self",
                "inputs":{},"outputs":{"native":{"semantic_id":"asterion:character/native","native_type":"character:native",
                    "schema_revision":"asterion.native/1","shape":[],"unit":null,"frame":null,"orientation":null,
                    "range":{"lower":null,"upper":null},"statuses":["known","unknown","conflicted","inapplicable"]}},
                "effects":[],"preconditions":[],"postconditions":[],"numeric_policy":"strict-reference-v1",
                "fidelity":{},"reference_checks":[],"applicability":"owned-character-profile"}}},
        "ownedRoots":[],"evidenceRoots":[],"validationReceipts":[],
        "budget":{"work":1_000_000_000u64,"memory_bytes":256<<20,"read_bytes":128<<20,
            "output_bytes":16<<20,"depth":128,"branches":100_000}
    });
    change(&mut request);
    asterion_store::native_construct::construct(&request,&AtomicBool::new(false)).unwrap();
}

// A 3x2 true-color PNG: red, green, blue; cyan, magenta, transparent.
// Stored DEFLATE block, no decoder or test dependency needed to author it.
const PLATE_PNG:&[u8]=&[
    137,80,78,71,13,10,26,10,0,0,0,13,73,72,68,82,0,0,0,3,0,0,0,2,8,6,0,0,0,157,
    116,102,26,0,0,0,37,73,68,65,84,120,1,1,26,0,229,255,0,255,0,0,255,0,255,0,255,0,0,255,
    255,0,0,255,255,255,255,0,255,255,0,0,0,0,162,119,11,245,233,170,208,243,0,0,0,0,73,69,78,68,
    174,66,96,130
];
fn signed_surface_glb(with_channels:bool)->Vec<u8>{
    surface_glb(with_channels,|_,_|{})
}
fn surface_glb(with_channels:bool,change:impl FnOnce(&mut Value,&mut Vec<u8>))->Vec<u8>{
    let mut buffer=Vec::new();
    for position in [-1f32,-1.,0.,1.,-1.,0.,0.2,1.,0.]{buffer.extend(position.to_le_bytes());}
    for index in 0u32..3{buffer.extend(index.to_le_bytes());}
    let mut document=json!({
        "asset":{"version":"2.0"},"scene":0,"scenes":[{"nodes":[0]}],
        "nodes":[{"mesh":0}],"meshes":[{"primitives":[{"attributes":{"POSITION":0},"indices":1,"material":0}]}],
        "buffers":[{"byteLength":buffer.len()}],"bufferViews":[
            {"buffer":0,"byteOffset":0,"byteLength":36},{"buffer":0,"byteOffset":36,"byteLength":12}],
        "accessors":[{"bufferView":0,"componentType":5126,"count":3,"type":"VEC3","min":[-1,-1,0],"max":[1,1,0]},
            {"bufferView":1,"componentType":5125,"count":3,"type":"SCALAR"}],
        "extensionsUsed":["KHR_materials_unlit"],
        "materials":[{"extensions":{"KHR_materials_unlit":{}},"pbrMetallicRoughness":{"baseColorFactor":[1,0,0,1]}}]
    });
    if with_channels{
        // Actual glTF FLOAT accessors. A nonzero source epoch, changing X
        // scale and Z rotation make a shifted, static or wrapped pose visible.
        let s=std::f32::consts::FRAC_1_SQRT_2;
        for (kind,samples) in [
            ("SCALAR",vec![4f32,5.,6.]),
            ("VEC3",vec![1.,1.,1.,0.375,1.,1.,1.,1.,1.]),
            ("VEC4",vec![0.,0.,0.,1.,0.,0.,s,s,0.,0.,1.,0.]),
        ]{
            let views=document["bufferViews"].as_array_mut().unwrap();
            let index=views.len();
            views.push(json!({"buffer":0,"byteOffset":buffer.len(),"byteLength":4*samples.len()}));
            let mut accessor=json!({"bufferView":index,"componentType":5126,"count":3,"type":kind});
            if kind=="SCALAR"{accessor["min"]=json!([4.]);accessor["max"]=json!([6.]);}
            document["accessors"].as_array_mut().unwrap().push(accessor);
            for sample in samples{buffer.extend(sample.to_le_bytes());}
        }
        document["animations"]=json!([{
            "samplers":[{"input":2,"output":3,"interpolation":"LINEAR"},{"input":2,"output":4,"interpolation":"LINEAR"}],
            "channels":[{"sampler":0,"target":{"node":0,"path":"scale"}},
                {"sampler":1,"target":{"node":0,"path":"rotation"}}]}]);
    }
    change(&mut document,&mut buffer);
    document["buffers"][0]["byteLength"]=json!(buffer.len());
    let mut scene=serde_json::to_vec(&document).unwrap();
    while scene.len()%4!=0{scene.push(b' ');}
    let mut out=b"glTF".to_vec();
    out.extend(2u32.to_le_bytes());out.extend(((28+scene.len()+buffer.len())as u32).to_le_bytes());
    for (tag,bytes) in [(0x4e4f534au32,scene),(0x004e4942u32,buffer)]{
        out.extend((bytes.len()as u32).to_le_bytes());out.extend(tag.to_le_bytes());out.extend(bytes);
    }
    out
}
fn add_resource(q:&mut Value,id:&str,mime:&str,raw:&[u8])->Value{
    use asterion_store::neutral::{ChunkKind,Digest as ChunkDigest};
    let mut references=Vec::new();
    // Force range assembly across real native chunks, inside the GLB and PNG.
    let (a,b)=raw.split_at(raw.len()/2);
    for bytes in [a,b]{
        let hash=ChunkDigest::chunk(ChunkKind::NATIVE,bytes).to_string();
        q["ownedRoots"].as_array_mut().unwrap().push(json!(hash));
        q["chunks"].as_array_mut().unwrap().push(json!({"kind":ChunkKind::NATIVE.0,
            "bytes":bytes,"expectedSha256":format!("{:x}",Sha256::digest(bytes))}));
        references.push(json!({"chunk":hash,"kind":ChunkKind::NATIVE.0,"bytes":bytes.len()}));
    }
    let sha=format!("{:x}",Sha256::digest(raw));
    q["records"]["objects"][id]=json!({"id":id,"kind":"Object","type":"native:resource","authority":NS,
        "payload":{"mime":mime,"size":raw.len(),"sha256":sha,"chunks":references}});
    json!({"resource":id,"mime":mime,"bytes":raw.len(),"sha256":sha})
}
fn binary_fixture(path:&Path,change:impl FnOnce(&mut Value)){
    binary_surface(path,false,change)
}
fn binary_surface(path:&Path,with_channels:bool,change:impl FnOnce(&mut Value)){
    binary_bytes(path,&signed_surface_glb(with_channels),change);
}
fn binary_bytes(path:&Path,bytes:&[u8],change:impl FnOnce(&mut Value)){
    fixture(path,|q|{
        let mut model=add_resource(q,&object(7),"model/gltf-binary",bytes);
        model["frame"]=json!("native");model["units"]=json!("m");
        let mut plate=add_resource(q,&object(8),"image/png",PLATE_PNG);
        plate["width"]=json!(3);plate["height"]=json!(2);plate["independent"]=json!(true);
        plate["palette"]=json!([{"rgb":[255,0,0]}]);plate["legend"]=json!([{"text":"Synthetic color cells"}]);
        q["records"]["objects"][object(3)]["payload"]=model;
        q["records"]["objects"][object(4)]["payload"]=plate;
        change(q);
    });
}

#[test]
fn binary_unassigned_active_surface_does_not_inherit_an_unused_palette(){
    let dir=tempfile::tempdir().unwrap();
    let c=Signal::default();
    for mode in ["unassigned","absent","second","inactive","vertex"]{
        let path=dir.path().join(format!("{mode}.asterion"));
        let data=surface_glb(false,|doc,buffer|{
            let mut plain=doc["meshes"][0].clone();
            plain["primitives"][0].as_object_mut().unwrap().remove("material");
            if matches!(mode,"second"|"inactive"){
                doc["meshes"].as_array_mut().unwrap().push(plain);
                doc["nodes"].as_array_mut().unwrap().push(json!({"mesh":1,"translation":[2.5,0,0]}));
                if mode=="second"{doc["scenes"][0]["nodes"]=json!([0,1]);}
            }else{
                if matches!(mode,"absent"|"vertex"){
                    doc.as_object_mut().unwrap().remove("materials");
                    doc.as_object_mut().unwrap().remove("extensionsUsed");
                }
                if mode=="vertex"{
                    doc["bufferViews"].as_array_mut().unwrap().push(json!({"buffer":0,"byteOffset":buffer.len(),"byteLength":48}));
                    doc["accessors"].as_array_mut().unwrap().push(json!({"bufferView":2,"componentType":5126,"count":3,"type":"VEC4"}));
                    for _ in 0..3{for color in [0f32,0.,1.,1.]{buffer.extend(color.to_le_bytes());}}
                    plain["primitives"][0]["attributes"]["COLOR_0"]=json!(2);
                }
                doc["meshes"][0]=plain;
            }
        });
        let asset=NativeAsset::load(&data,&Value::Null,Value::Null,&RenderBudget::default(),&c.cancel).unwrap();
        let rendered=asset.describe()["primitives"].as_array().unwrap();
        assert_eq!(rendered.len(),if mode=="second"{2}else{1});
        let target=if mode=="second"{1}else{0};
        let selected=rendered.iter().find(|row|row["node"]==target).unwrap();
        let expected=if matches!(mode,"unassigned"|"second"){1}else{0};
        assert_eq!(selected["material"],expected,"{mode}: actual material slot");
        binary_bytes(&path,&data,|q|{
            // An unreferenced swatch outside the actual GLB is not a fallback.
            q["records"]["objects"][object(3)]["payload"]["material"]=json!({"baseColor":[0,1,0,1]});
        });
        let unchanged=fs::read(&path).unwrap();
        let selected=display(&path,AUTO,"",0.,&c).unwrap();
        match mode{
            "vertex"=>{
                assert_eq!(selected.mode,MODEL,"the actual rendered vertex colors must remain usable");
                let [a,r,_,b]=selected.pixels.argb[288*416+208].to_be_bytes();
                assert!(a==255&&b>r,"the blue vertex attribute did not reach the projected surface");
            },
            "inactive"=>{
                assert_eq!(selected.mode,MODEL,"a mesh outside this scene must not suppress the selected view");
                assert_eq!(selected.pixels.argb[288*416+208]as u32,0xffff0000);
            },
            _=>{
                assert_eq!(selected.mode,PLATE,"{mode}: renderer-generated white was shown as authored appearance");
                assert_eq!(selected.candidates,PLATE);
                assert!(display(&path,MODEL,&selected.revision,0.,&c).is_err());
            },
        }
        assert_eq!(fs::read(&path).unwrap(),unchanged);
        assert_eq!(c.host.load(Ordering::Acquire),0);
    }
}

#[test]
fn scoped_character_selection_pins_revision_before_automatic_representation_choice(){
    let dir=tempfile::tempdir().unwrap();let path=dir.path().join("scope.asterion");
    binary_fixture(&path,|_|{});let c=Signal::default();
    let original=display(&path,AUTO,"",0.,&c).unwrap();
    let pinned=display(&path,AUTO,&original.revision,0.,&c).unwrap();
    assert_eq!(pinned.revision,original.revision);assert_eq!(pinned.representation,original.representation);
    assert_eq!(pinned.pixels.argb,original.pixels.argb);
    let wrong=if original.revision=="0".repeat(64){"1".repeat(64)}else{"0".repeat(64)};
    assert_eq!(display(&path,AUTO,&wrong,0.,&c).err(),Some(STALE));
    assert_eq!(display(&path,MODEL,"",0.,&c).err(),Some(BAD));
    assert_eq!(display(&path,PLATE,"",0.,&c).err(),Some(BAD));
    assert_eq!(c.host.load(Ordering::Acquire),0);
}

#[test]
fn binary_resources_render_original_glb_and_png_across_chunks(){
    let dir=tempfile::tempdir().unwrap();
    let path=dir.path().join("assets.asterion");
    binary_fixture(&path,|_|{});
    let before=fs::read(&path).unwrap();
    let c=Signal::default();
    let first=display(&path,AUTO,"",0.,&c).unwrap();
    assert_eq!(first.mode,MODEL);
    assert_eq!(first.candidates,MODEL|PLATE);
    assert_eq!(first.pixels.argb[288*416+208]as u32,0xffff0000);
    assert!(first.pixels.argb[0]==0&&first.timeline.windows.is_empty());
    let turned=display(&path,MODEL,&first.revision,0.5,&c).unwrap();
    assert!(turned.pixels.argb!=first.pixels.argb);
    let drawing=display(&path,PLATE,&first.revision,0.,&c).unwrap();
    assert_eq!((drawing.pixels.width,drawing.pixels.height),(3,2));
    assert_eq!(drawing.pixels.argb.iter().map(|n|*n as u32).collect::<Vec<_>>(),
        [0xffff0000,0xff00ff00,0xff0000ff,0xff00ffff,0xffff00ff,0]);
    assert_eq!(fs::read(&path).unwrap(),before);
    assert_eq!(c.host.load(Ordering::Acquire),0);
}

#[test]
fn original_glb_channel_clock_rotates_and_scales_the_actual_visible_surface(){
    let dir=tempfile::tempdir().unwrap();
    let path=dir.path().join("channels.asterion");
    binary_surface(&path,true,|_|{});
    let before=fs::read(&path).unwrap();
    let c=Signal::default();
    let base=display(&path,AUTO,"",0.,&c).unwrap();
    assert_eq!(base.timeline.windows,vec![0.,4.,6.,0.],"float accessors are not native rational keys");
    let sample=|phase,key|project(&path,MODEL,&base.revision,0.,
        Sample{representation:&base.representation,clip:0,phase,key},&c);
    assert!(sample(0,0).is_err(),"an imported clock cannot claim native key authority");
    let start=sample(0,-1).unwrap();
    let center=sample(500,-1).unwrap();
    let end=sample(1000,-1).unwrap();
    assert_eq!([start.timeline.seconds,center.timeline.seconds,end.timeline.seconds],[4.,5.,6.]);
    let extent=|pixels:&Pixels|{
        let (mut x0,mut y0,mut x1,mut y1)=(pixels.width,pixels.height,0,0);
        for (offset,pixel) in pixels.argb.iter().enumerate(){
            if (*pixel as u32)>>24==0{continue;}
            let (x,y)=(offset as u32%pixels.width,offset as u32/pixels.width);
            x0=x0.min(x);x1=x1.max(x);y0=y0.min(y);y1=y1.max(y);
        }
        (x1+1-x0,y1+1-y0)
    };
    let (w,h)=extent(&start.pixels);
    let (mw,mh)=extent(&center.pixels);
    assert!(w.abs_diff(h)<=2&&mw>2*mh,"X scale at a 90 degree Z rotation must compress the visible height");
    assert!(start.pixels.argb==base.pixels.argb&&end.pixels.argb!=base.pixels.argb);
    assert!(start.pixels.argb.iter().rev().eq(end.pixels.argb.iter()),
        "the authored 180 degree endpoint was not the flipped start surface");
    assert_eq!(fs::read(&path).unwrap(),before);
}

#[test]
fn binary_resources_refuse_mismatched_canonical_image_binding(){
    let dir=tempfile::tempdir().unwrap();
    let mut incorrectly_shown=Vec::new();
    for (field,wrong) in [("sha256",json!("0".repeat(64))),("bytes",json!(PLATE_PNG.len()+1)),("mime",json!("image/jpeg"))]{
        let path=dir.path().join(format!("stale-{field}.asterion"));
        binary_fixture(&path,|q|q["records"]["objects"][object(4)]["payload"][field]=wrong);
        let c=Signal::default();
        let model=display(&path,AUTO,"",0.,&c).unwrap();
        assert_eq!(model.mode,MODEL);
        if display(&path,PLATE,&model.revision,0.,&c).is_ok()||model.candidates&PLATE!=0{incorrectly_shown.push(field);}
        assert_eq!(c.host.load(Ordering::Acquire),0);
    }
    assert!(incorrectly_shown.is_empty(),"canonical image ignored signed mismatches: {incorrectly_shown:?}");
}

#[test]
fn binary_resources_require_matching_glb_media_type(){
    let dir=tempfile::tempdir().unwrap();
    let path=dir.path().join("mislabeled-glb.asterion");
    binary_fixture(&path,|q|q["records"]["objects"][object(7)]["payload"]["mime"]=json!("image/png"));
    let c=Signal::default();
    let attempted=display(&path,AUTO,"",0.,&c);
    assert!(!attempted.is_ok_and(|v|v.mode==MODEL),"a GLB was displayed from a signed image resource");
    assert_eq!(c.host.load(Ordering::Acquire),0);
}

#[test]
fn binary_resources_matching_declarations_are_not_proof_of_original_bytes(){
    let dir=tempfile::tempdir().unwrap();
    let path=dir.path().join("stale-pair.asterion");
    binary_fixture(&path,|q|for n in [4,8]{
        q["records"]["objects"][object(n)]["payload"]["sha256"]=json!("0".repeat(64));
    });
    let c=Signal::default();
    let model=display(&path,AUTO,"",0.,&c).unwrap();
    assert!(display(&path,PLATE,&model.revision,0.,&c).is_err(),
        "matching stale records must not replace the original byte check");
    assert_eq!(c.host.load(Ordering::Acquire),0);
}

#[test]
fn signed_geometry_and_plate_are_distinct_exact_surfaces_and_never_edited(){
    let dir=tempfile::tempdir().unwrap();
    let path=dir.path().join("geometry.asterion");
    fixture(&path,|_|{});
    let before=fs::read(&path).unwrap();
    let c=Signal::default();
    let first=display(&path,AUTO,"",0.,&c).unwrap();
    assert_eq!(first.mode,MODEL);
    assert_eq!(first.namespace,NS);
    assert_eq!(first.identity,object(2));
    assert_eq!(first.representation,object(3));
    assert_eq!(first.candidates,MODEL|PLATE);
    assert!(first.timeline.windows.is_empty());
    assert!(project(&path,MODEL,&first.revision,0.,Sample{representation:&object(3),clip:0,phase:0,key:-1},&c).is_err());
    assert!(first.pixels.argb.iter().any(|&p|p!=0));
    let rotated=display(&path,MODEL,&first.revision,0.45,&c).unwrap();
    assert_ne!(rotated.pixels.argb,first.pixels.argb);
    let canonical=display(&path,PLATE,&first.revision,0.,&c).unwrap();
    assert_eq!(canonical.identity,first.identity);
    assert_eq!(canonical.representation,object(4));
    assert_eq!((canonical.pixels.width,canonical.pixels.height),(16,24));
    assert_eq!(canonical.pixels.argb[3*16+3] as u32,0xffcf5a2e);
    assert_eq!(canonical.pixels.argb[23*16+15],0);
    assert_eq!(fs::read(&path).unwrap(),before);
    assert_eq!(c.host.load(Ordering::Acquire),0);
}

#[test]
fn visual_only_revision_does_not_invent_mesh_materials(){
    let dir=tempfile::tempdir().unwrap();
    let path=dir.path().join("plate.asterion");
    fixture(&path,|q|{q["records"]["objects"][object(3)]["payload"].as_object_mut().unwrap().remove("material");});
    let c=Signal::default();
    let selected=display(&path,AUTO,"",0.,&c).unwrap();
    assert_eq!(selected.mode,PLATE);
    assert_eq!(selected.candidates,PLATE);
    assert_eq!(selected.pixels.argb[3*16+3] as u32,0xffcf5a2e);
    assert!(display(&path,MODEL,&selected.revision,0.,&c).is_err());
    assert_eq!(display(&path,PLATE,&"0".repeat(64),0.,&c).err(),Some(STALE));
    c.stop();
    assert_eq!(display(&path,AUTO,"",0.,&c).err(),Some(CANCELLED));
}

#[test]
fn mismatched_signed_identity_and_unsupported_policy_never_render(){
    let dir=tempfile::tempdir().unwrap();
    let mismatch=dir.path().join("mismatch.asterion");
    fixture(&mismatch,|q|{q["records"]["objects"][object(2)]["payload"]["representations"]["canonical"]=json!(object(5));});
    let c=Signal::default();
    assert_eq!(display(&mismatch,AUTO,"",0.,&c).err(),Some(BAD));
    let policy=dir.path().join("policy.asterion");
    fixture(&policy,|q|{q["exports"]["asterion.profile"]["policy"]=json!({"unavailable":"fixture"});});
    assert_eq!(display(&policy,AUTO,"",0.,&c).err(),Some(RIGHTS));
    let fake=dir.path().join("forged.asterion");
    fs::write(&fake,br#"{"profile":"K01","name":"only a string"}"#).unwrap();
    assert!(display(&fake,AUTO,"",0.,&c).is_err());
    let bytes=fs::read(&mismatch).unwrap();
    fs::write(&fake,&bytes[..bytes.len()/2]).unwrap();
    assert!(display(&fake,AUTO,"",0.,&c).is_err());
    assert!(display(&mismatch,MODEL,"",0.,&c).is_err());
    assert!(display(&mismatch,AUTO,"",f32::NAN,&c).is_err());
    assert_eq!(c.host.load(Ordering::Acquire),0);
}

#[test]
#[ignore="Run after cargo build --lib, setting CONTROL_CHARACTER_TEST_LIBRARY to the absolute cdylib path"]
fn jni_projects_the_selected_document_without_a_source_path_in_java(){
    let dir=tempfile::tempdir().unwrap();
    let path=dir.path().join("stdin.asterion");
    signed_timeline(&path);
    run_jni(&path,&[]);
}

#[test]
#[ignore="Run after cargo build --lib, setting CONTROL_CHARACTER_TEST_LIBRARY to the absolute cdylib path"]
fn jni_projects_bound_binary_resources_from_one_descriptor(){
    let dir=tempfile::tempdir().unwrap();
    let path=dir.path().join("chunks.asterion");
    binary_fixture(&path,|_|{});
    let before=fs::read(&path).unwrap();
    run_jni(&path,&["resources"]);
    assert_eq!(fs::read(&path).unwrap(),before);
}

#[test]
#[ignore="Run after cargo build --lib, setting CONTROL_CHARACTER_TEST_LIBRARY to the absolute cdylib path"]
fn jni_projects_authored_glb_rotation_and_scale(){
    let dir=tempfile::tempdir().unwrap();
    let path=dir.path().join("channels.asterion");
    binary_surface(&path,true,|_|{});
    run_jni(&path,&["glb-channels"]);
}

fn run_jni(path:&Path,options:&[&str]){
    let library=PathBuf::from(std::env::var("CONTROL_CHARACTER_TEST_LIBRARY").unwrap()).canonicalize().unwrap();
    let root=Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let run=Command::new("python3").arg(root.join("tests/native_control/test_elysium_character.py"))
        .arg(library).args(options).stdin(Stdio::from(fs::File::open(path).unwrap())).status().unwrap();
    assert!(run.success());
}

#[test]
fn metadata_only_material_and_unfilled_bitmap_slot_are_not_visual_evidence(){
    let mut model=json!({"frame":"body","units":"m","vertices":[[0,0,0],[1,0,0],[0,1,0]],
        "faces":[[0,1,2]],"material":{"name":"not authored appearance"}});
    assert!(!can_model(&model));
    model["materials"]=json!([{"id":"authored","baseColor":[1,0,0,1]}]);
    assert!(!can_model(&model),"unreferenced material changed compatibility");
    model["material"]=json!(0);
    assert!(can_model(&model));
    let mut drawing=json!({"independent":true,"width":200,"height":1200,
        "palette":{"ink":"#ddaa44"},"legend":{"first":"test"},
        "layers":[{"id":"line","paths":[{"closed":true,"points":[[2,2],[5,4],[4,2]]}]}]});
    assert_eq!(plate_extent(&drawing).unwrap(),[96,576]);
    drawing["layers"][0]["registeredBitmapSource"]=json!({"state":"unacquired"});
    assert!(plate_extent(&drawing).is_err(),"an unresolved layer is missing original pixels");
    drawing["layers"][0]["registeredBitmapSource"]=Value::Null;
    drawing["independent"]=Value::Bool(false);
    assert!(plate_extent(&drawing).is_err());
}

fn signed_timeline(path:&Path){
    fixture(path,|q|{
        let model=&mut q["records"]["objects"][object(3)]["payload"];
        model["id"]=json!("geometric-surface");
        model["timeline"]=json!({
            "units":{"position":"m","time":"s","rotation":"unit-quaternion-xyzw"},
            "times":[{"numerator":0,"denominator":1},{"numerator":3,"denominator":2},{"numerator":2,"denominator":1}],
            "duration":{"numerator":2,"denominator":1},"periodic":false,
            "channels":[{"target":{"kind":"component","id":"geometric-surface"},
                "path":"scale","interpolation":"LINEAR","samples":[[1.,1.,1.],[0.35,1.,1.],[0.75,1.,1.]]}]});
    });
}

// Two disjoint synthetic panels. The K01 mesh slot contains the complete
// geometry, not a surrogate surface or an exception to derivative validation.
// The retained scene partitions those very same triangles; only the right
// tip has positive weight on the moving child joint.
fn articulated_panels(layout:&str)->Value{
    let left=json!([[-1.,-0.5,0.],[-0.2,-0.5,0.],[-0.6,0.5,0.]]);
    let right=json!([[0.2,-0.5,0.],[1.,-0.5,0.],[0.6,0.5,0.]]);
    let identity=json!([[1,0,0,0],[0,1,0,0],[0,0,1,0],[0,0,0,1]]);
    let red=if layout=="components"{"anchor-id"}else{"Anchor"};
    json!({"frame":"world","units":"m","matrixConvention":"row-major",
        "vertices":[left[0],left[1],left[2],right[0],right[1],right[2]],"faces":[[0,1,2],[3,4,5]],
        "materials":[{"id":"anchor-id","name":"Anchor","baseColor":[1,0,0,1],"unlit":true},
            {"id":"hinge-id","name":"Hinge","baseColor":[0,1,0,1],"unlit":true}],
        (layout):[{"id":"fixed","vertices":left,"faces":[[0,1,2]],"material":red},
            {"id":"flex","positions":right,"triangles":[[0,1,2]],"faceMaterials":[1],
             "joint_indices":[[0],[0],[0,1]],"weights":[[1],[1],[0.5,0.5]]}],
        "joints":[{"id":"origin"},{"id":"slide","parent":"origin"}],
        "inverse_bind_matrices":[identity,identity],
        "timeline":{"units":{"position":"m","time":"s","rotation":"unit-quaternion-xyzw"},
            "times":[{"numerator":0,"denominator":1},{"numerator":3,"denominator":2},{"numerator":2,"denominator":1}],
            "duration":{"numerator":2,"denominator":1},"periodic":false,
            "channels":[{"target":{"kind":"joint","id":"slide"},"path":"translation","interpolation":"LINEAR",
                "samples":[[0,0,0],[0,-1,0],[0,-0.5,0]]}]}})
}

fn signed_panels(path:&Path,model:Value){
    fixture(path,|q|q["records"]["objects"][object(3)]["payload"]=model);
}

#[test]
fn multipart_signed_skin_moves_only_the_weighted_panel(){
    let dir=tempfile::tempdir().unwrap();
    for layout in ["components","parts"]{
        let path=dir.path().join(format!("{layout}.asterion"));
        let raw=articulated_panels(layout);
        let c=Signal::default();
        NativeAsset::from_mesh(&raw,Value::Null,&RenderBudget::default(),&c.cancel).unwrap();
        signed_panels(&path,raw);
        let before=fs::read(&path).unwrap();
        let base=display(&path,AUTO,"",0.,&c).unwrap();
        assert_eq!(base.mode,MODEL,"{layout}: signed authored parts were replaced by the drawing");
        assert_eq!(base.candidates,MODEL|PLATE);
        assert_eq!(base.timeline.windows,vec![0.,0.,2.,3.]);
        let key=|key|project(&path,MODEL,&base.revision,0.,
            Sample{representation:&base.representation,clip:0,phase:0,key},&c).unwrap();
        let middle=key(1);
        let end=key(2);
        assert_eq!(middle.timeline.source_time,"3/2");
        assert_eq!(end.timeline.source_time,"2/1");
        let red=0xffff0000u32 as i32;
        let green=0xff00ff00u32 as i32;
        let count=|image:&Display,color|image.pixels.argb.iter().filter(|&&p|p==color).count();
        let area=count(&base,red);
        assert!(area>1000&&area==count(&base,green));
        for frame in [&middle,&end]{
            assert!(base.pixels.argb.iter().zip(&frame.pixels.argb).all(|(&a,&b)|
                (a==red)==(b==red)&&(b==red||b==green||b==0)),"the stationary panel or palette changed");
        }
        // The signed 1/2 influence on a unit drop halves the triangle height;
        // at the final -1/2 displacement it retains three quarters. Raster edges
        // account for a sub-row discrepancy. No synthetic replacement pose.
        assert!((count(&middle,green)*2).abs_diff(area)<area/50);
        assert!((count(&end,green)*4).abs_diff(area*3)<area/25);
        assert_eq!(fs::read(&path).unwrap(),before);
        assert_eq!(c.host.load(Ordering::Acquire),0);
    }
}

#[test]
fn multipart_material_and_geometry_authority_follows_the_rendered_layout(){
    for layout in ["components","parts"]{
        let native=articulated_panels(layout);
        assert!(can_model(&native));
        let mut wrong=native.clone();
        wrong.as_object_mut().unwrap().remove("vertices");
        assert!(!can_model(&wrong),"no actual K01 mesh slot");
        let other=if layout=="components"{"parts"}else{"components"};
        wrong=native.clone();
        wrong[other]=native[layout].clone();
        assert!(!can_model(&wrong),"two candidate layouts");
        wrong=native.clone();
        wrong[layout][0]["material"]=json!(if layout=="components"{"Anchor"}else{"anchor-id"});
        assert!(!can_model(&wrong),"a different palette naming convention was used");
        wrong=native.clone();
        wrong[layout][0]["positions"]=native[layout][1]["positions"].clone();
        assert!(!can_model(&wrong),"conflicting vertex aliases");
        wrong=native.clone();
        wrong[layout][0]["triangles"]=json!([[0,2,1]]);
        assert!(!can_model(&wrong),"conflicting face aliases");
        wrong=native.clone();
        wrong[layout][1]["faceMaterials"]=json!([]);
        assert!(!can_model(&wrong),"missing per-face assignment");
        wrong=native.clone();
        wrong[layout][1]["faceMaterials"]=json!([2]);
        assert!(!can_model(&wrong),"unbound palette index");
        wrong=native.clone();
        wrong[layout][1].as_object_mut().unwrap().remove("faceMaterials");
        wrong[layout][1]["colors"]=json!({"0":[[0,1,0,1],[0,1,0,1],[0,1,0,1]]});
        assert!(can_model(&wrong),"actual per-vertex color rejected");
        wrong[layout][1]["colors"]["0"].as_array_mut().unwrap().pop();
        assert!(!can_model(&wrong),"incomplete per-vertex color");
    }
}

#[test]
fn flat_per_face_bindings_take_precedence_over_the_base_swatch(){
    let mut model=json!({"frame":"native","units":"m","vertices":[[0,0,0],[1,0,0],[0,1,0]],
        "faces":[[0,1,2]],"material":{"baseColor":[1,0,0,1]},"faceMaterials":[0],
        "materials":[{"gltf":{"name":"Only a name"},"baseColor":[1,0,0,1]}]});
    assert!(!can_model(&model),"a retained glTF material ignores the adjacent native baseColor");
    model["materials"][0]["gltf"]["pbrMetallicRoughness"]=json!({"baseColorFactor":[1,0,0,1]});
    assert!(can_model(&model));
    model["materials"][0]=json!({"emissive":[0,0,0]});
    assert!(!can_model(&model),"zero emissive is only the renderer default");
    model["materials"][0]=json!({"name":"Blue","baseColor":[0,0,1,1]});
    model.as_object_mut().unwrap().remove("faceMaterials");
    model["material"]=json!("Blue");
    assert!(can_model(&model),"flat name binding missing");
}

#[test]
fn multipart_broken_skin_is_not_replaced_with_an_unposed_model(){
    let dir=tempfile::tempdir().unwrap();
    let c=Signal::default();
    for bad in ["weight","joint","bind","target"]{
        let path=dir.path().join(format!("{bad}.asterion"));
        let mut raw=articulated_panels("parts");
        match bad{
            "weight"=>raw["parts"][1]["weights"][2]=json!([0.5,0.2]),
            "joint"=>raw["parts"][1]["joint_indices"][2]=json!([0,2]),
            "bind"=>{raw.as_object_mut().unwrap().remove("inverse_bind_matrices");},
            _=>raw["timeline"]["channels"][0]["target"]["id"]=json!("not-a-joint"),
        }
        assert!(can_model(&raw),"the palette is still valid; reject the broken skin at the actual renderer");
        assert!(NativeAsset::from_mesh(&raw,Value::Null,&RenderBudget::default(),&c.cancel).is_err());
        signed_panels(&path,raw);
        let plate=display(&path,AUTO,"",0.,&c).unwrap();
        assert_eq!(plate.mode,PLATE,"{bad}: broken rig masqueraded as a supported model");
        assert_eq!(plate.candidates,PLATE);
        assert!(plate.timeline.windows.is_empty());
        assert!(display(&path,MODEL,&plate.revision,0.,&c).is_err());
        assert_eq!(c.host.load(Ordering::Acquire),0);
    }
}

#[test]
fn multipart_aggregate_swatch_does_not_authorize_unpainted_or_unrelated_parts(){
    let dir=tempfile::tempdir().unwrap();
    let c=Signal::default();
    for bad in ["missing","override","vertex","face"]{
        let path=dir.path().join(format!("{bad}.asterion"));
        let mut raw=articulated_panels("components");
        raw["material"]=json!({"baseColor":[0.,0.,1.,1.]});
        match bad{
            "missing"=>{raw["components"][0].as_object_mut().unwrap().remove("material");},
            "override"=>{
                raw["components"][1]["material"]=json!(0);
                raw["materials"][1]=json!({"id":"metadata-only","unlit":true});
            },
            "vertex"=>raw["vertices"][5][0]=json!(0.9),
            _=>raw["faces"][1]=json!([3,5,4]),
        }
        signed_panels(&path,raw);
        let plate=display(&path,AUTO,"",0.,&c).unwrap();
        assert_eq!(plate.mode,PLATE,"{bad}: unused root material was accepted as actual appearance");
        assert_eq!(plate.candidates,PLATE);
        assert!(display(&path,MODEL,&plate.revision,0.,&c).is_err());
        assert_eq!(c.host.load(Ordering::Acquire),0);
    }
}

#[test]
#[ignore="Run after cargo build --lib, setting CONTROL_CHARACTER_TEST_LIBRARY to the absolute cdylib path"]
fn jni_projects_multipart_signed_skin_and_its_original_key(){
    let dir=tempfile::tempdir().unwrap();
    let path=dir.path().join("two-panels.asterion");
    signed_panels(&path,articulated_panels("components"));
    let before=fs::read(&path).unwrap();
    run_jni(&path,&["multipart"]);
    assert_eq!(fs::read(&path).unwrap(),before);
}

#[test]
fn owner_sample_uses_original_clock_geometry_and_does_not_wrap(){
    let dir=tempfile::tempdir().unwrap();
    let path=dir.path().join("timeline.asterion");
    signed_timeline(&path);
    let unchanged=fs::read(&path).unwrap();
    let c=Signal::default();
    let first=display(&path,AUTO,"",0.,&c).unwrap();
    assert_eq!(first.mode,MODEL);
    // Compare to an independent invocation of the actual retained model at its own key.
    let doc=Document::open(&path,&first.revision,&c).unwrap();
    let raw=doc.read(&object(3),"native:representation").unwrap();
    let budget=RenderBudget::default();
    let asset=NativeAsset::from_mesh(&raw,Value::Null,&budget,&c.cancel).unwrap();
    let explicit=|time:f64|{
        let mut view=NativeView::default();
        view.yaw=0.;view.pitch=0.;view.animation=Some(0);view.time=time;view.loop_animation=false;
        view.background=Some([0,0,0,0]);
        let frame=asset.render(416,LONG_SIDE,&view,&budget,&c.cancel).unwrap();
        Pixels::decode(frame.width(),frame.height(),frame.rgba()).unwrap().argb
    };
    let at_key=explicit(1.5);
    assert!(at_key!=first.pixels.argb);
    drop(doc);
    assert_eq!(first.timeline.windows,vec![0.,0.,2.,3.]);
    let sample=|reference:&str,clip,phase|project(&path,MODEL,&first.revision,0.,
        Sample{representation:reference,clip,phase,key:-1},&c);
    assert_eq!(sample(&object(4),0,750).err(),Some(STALE));
    assert!(sample(&object(3),1,750).is_err());
    assert!(sample("",0,750).is_err());
    assert!(sample(&object(3),0,1001).is_err());
    let chosen=sample(&object(3),0,750).unwrap();
    assert_eq!(chosen.timeline.seconds,1.5);
    assert!(sample(&object(3),0,375).unwrap().pixels.argb==explicit(0.75));
    assert!(sample(&object(3),0,1000).unwrap().pixels.argb==explicit(2.));
    assert!(chosen.pixels.argb==at_key,"display still returned the unsampled model instead of the selected 3/2 s key");
    assert_eq!(fs::read(&path).unwrap(),unchanged);
}

#[test]
fn timeline_respects_nonzero_source_start_and_excludes_missing_or_non_temporal_tracks(){
    let description=json!({"animation":{"clips":[
        {"index":0,"start":1.5,"end":2.5,"channels":0},
        {"index":1,"start":4.,"end":4.,"surfaceTracks":1},
        {"index":2,"start":4.5,"end":6.,"channels":1},
        {"index":3,"start":9.,"end":8.,"channels":1},
        {"index":8,"start":1.,"end":2.,"channels":2}
    ]}});
    let mut timeline=Timeline::from_asset(&description);
    assert_eq!(timeline.windows,vec![2.,4.5,6.,0.]);
    let mut view=NativeView::default();
    for (phase,time) in [(0,4.5),(500,5.25),(1000,6.)]{
        timeline.apply(&mut view,&description,Sample{representation:"verified",clip:2,phase,key:-1}).unwrap();
        assert_eq!(view.animation,Some(2));
        assert_eq!(view.time,time);
        assert!(!view.loop_animation);
    }
}

#[test]
fn material_or_float_clips_do_not_promise_the_geometry_source_clock(){
    let clock=json!({"units":"s","encoding":"rational","times":[
        {"numerator":0,"denominator":1},{"numerator":1,"denominator":1}]});
    let description=json!({"animation":{"clips":[
        {"index":0,"start":0.,"end":1.,"materialChannels":1,"clock":clock},
        {"index":1,"start":0.,"end":1.,"materialChannels":0,"channels":1,"clock":null},
        {"index":2,"start":0.,"end":1.,"materialChannels":0,"channels":1,"clock":clock}
    ]}});
    let mut timeline=Timeline::from_asset(&description);
    assert_eq!(timeline.windows,vec![0.,0.,1.,0.,1.,0.,1.,0.,2.,0.,1.,2.]);
    let mut view=NativeView::default();
    let request=Sample{representation:"verified",clip:2,phase:0,key:1};
    for clip in [0,1]{
        assert!(timeline.apply(&mut view,&description,Sample{clip,..request}).is_err());
        assert_eq!(view.animation,None);
    }
    timeline.apply(&mut view,&description,request).unwrap();
    assert_eq!(view.animation,Some(2));
    assert_eq!(timeline.source_time,"1/1");
}

fn signed_short_step(path:&Path){
    fixture(path,|q|{
        let model=&mut q["records"]["objects"][object(3)]["payload"];
        model["id"]=json!("short-step");
        model["timeline"]=json!({
            "units":{"position":"m","time":"s","rotation":"unit-quaternion-xyzw"},
            "times":[{"numerator":0,"denominator":1},{"numerator":1,"denominator":3},
                {"numerator":10001,"denominator":30000},{"numerator":1,"denominator":1}],
            "duration":{"numerator":1,"denominator":1},"periodic":false,
            "channels":[{"target":{"kind":"component","id":"short-step"},
                "path":"scale","interpolation":"STEP","samples":[[1.,1.,1.],[0.35,1.,1.],[0.8,1.,1.],[0.9,1.,1.]]}]});
    });
}

#[test]
fn short_signed_step_can_be_selected_by_its_original_key_not_the_nearest_slider_tick(){
    let dir=tempfile::tempdir().unwrap();
    let path=dir.path().join("step.asterion");
    signed_short_step(&path);
    let unchanged=fs::read(&path).unwrap();
    // There is no 1/1000 delay in [1/3, 10001/30000).
    assert!(!(0..=1000).any(|p|p*3>=1000&&p*30<10001));
    let c=Signal::default();
    let base=display(&path,AUTO,"",0.,&c).unwrap();
    let doc=Document::open(&path,&base.revision,&c).unwrap();
    let raw=doc.read(&object(3),"native:representation").unwrap();
    let budget=RenderBudget::default();
    let asset=NativeAsset::from_mesh(&raw,Value::Null,&budget,&c.cancel).unwrap();
    let native_at=|time:f64|{
        let mut view=NativeView::default();
        view.yaw=0.;view.pitch=0.;view.animation=Some(0);view.time=time;view.loop_animation=false;
        view.background=Some([0,0,0,0]);
        let frame=asset.render(416,LONG_SIDE,&view,&budget,&c.cancel).unwrap();
        Pixels::decode(frame.width(),frame.height(),frame.rgba()).unwrap().argb
    };
    let expected=native_at(1./3.);
    assert!(native_at(0.333)!=expected&&native_at(0.334)!=expected);
    drop(doc);
    let sample=Sample{representation:&base.representation,clip:0,phase:0,key:1};
    let rendered=project(&path,MODEL,&base.revision,0.,sample,&c).unwrap();
    assert!(rendered.pixels.argb==expected,"selected source key did not reach the 1/3 s authored STEP");
    assert_eq!(rendered.timeline.source_time,"1/3");
    assert_eq!(rendered.timeline.key,1);
    let at=|key,phase|project(&path,MODEL,&base.revision,0.,Sample{key,phase,..sample},&c);
    assert_eq!(at(2,0).unwrap().timeline.source_time,"10001/30000");
    assert_eq!(at(3,0).unwrap().timeline.source_time,"1/1");
    assert!(at(4,0).is_err()&&at(-2,0).is_err()&&at(1,333).is_err());
    assert!(at(-1,333).unwrap().pixels.argb!=expected&&at(-1,334).unwrap().pixels.argb!=expected);
    assert_eq!(fs::read(&path).unwrap(),unchanged);
}
