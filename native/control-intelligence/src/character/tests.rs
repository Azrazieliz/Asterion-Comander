//! The binary packages are built by WP09's real signed constructor. The
//! geometry is intentionally synthetic. It proves rendering, not competence.
use super::*;
use ed25519_dalek::SigningKey;
use std::{fs, path::PathBuf, process::{Command, Stdio}};

const NS:&str="b57fe368-412d-44a7-93d8-68a5ba303486";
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
    let library=PathBuf::from(std::env::var("CONTROL_CHARACTER_TEST_LIBRARY").unwrap()).canonicalize().unwrap();
    let root=Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let dir=tempfile::tempdir().unwrap();
    let path=dir.path().join("stdin.asterion");
    signed_timeline(&path);
    let run=Command::new("python3").arg(root.join("tests/native_control/test_elysium_character.py"))
        .arg(library).stdin(Stdio::from(fs::File::open(&path).unwrap())).status().unwrap();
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
