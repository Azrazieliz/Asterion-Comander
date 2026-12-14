use control_intelligence::{cognition,perception};
use serde_json::{json,Value};
use std::sync::atomic::AtomicBool;
fn call(q:Value)->Value{cognition::execute_cancelable(&q,&AtomicBool::new(false)).unwrap()}
fn observation(id:&str,generation:u64,captured:u64,now:u64,shift:u32)->Value{
    let mut pixels=vec![];for y in 0..32{for x in 0..32{let v=if x>=14+shift&&x<18+shift&&y>=6&&y<26{0}else{240};pixels.extend([v,v,v]);}}
    perception::invoke_host(&json!({"operation":"perception.scene.tile","source":{"sourceId":id,"generation":generation,"capturedElapsedMs":captured,"nowElapsedMs":now,
        "width":32,"height":32,"nativeWidth":32,"nativeHeight":32},"tile":{"left":0,"top":0,"frameWidth":32,"frameHeight":32},"rgb":pixels})).unwrap()
}
fn feature(observed:&Value)->&Value{observed["regions"].as_array().unwrap().iter().find(|r|r["shape"]["polarity"]=="dark"&&r["touchesTileEdges"]==json!([false,false,false,false])).unwrap()}
fn example(id:&str,label:&str,observed:&Value)->Value{let region=feature(observed);json!({"id":id,"sourceRoot":observed["source"]["sourceId"],"label":label,"kind":"glyph","partition":"acquisition","shape":region["shape"],"descriptorDigest":region["descriptorDigest"]})}
fn recognized<'a>(reply:&'a Value,observed:&Value)->&'a Value{reply["regions"].as_array().unwrap().iter().find(|r|r["region"]==feature(observed)["id"]).unwrap()}
fn recognize(observed:&Value)->Result<Value,String>{
    let model=call(json!({"operation":"cognition.visual.learn","examples":[]}));
    cognition::execute_cancelable(&json!({"operation":"cognition.visual.recognize","model":model["model"],"observation":observed}),&AtomicBool::new(false))
}
fn reseal(tile:&mut Value){
    tile["contentDigest"]=json!(asterion_store::operative::digest("control.perception.scene-content",&json!({"source":tile["source"],"tile":tile["tile"],"regions":tile["regions"]})).unwrap());
}
#[test]fn native_pixels_feed_acquisition_unknowns_conflicts_and_retraction(){
    let observed=observation("original:frame-a",3,5000,5001,0);let second=observation("original:frame-b",3,5100,5101,1);
    let once=call(json!({"operation":"cognition.visual.learn","examples":[example("a","I",&observed)]}));
    let unknown=call(json!({"operation":"cognition.visual.recognize","model":once["model"],"observation":observed}));assert_eq!(recognized(&unknown,&observed)["state"],"unacquired");
    let twice=call(json!({"operation":"cognition.visual.learn","model":once["model"],"examples":[example("b","I",&second)]}));
    let matched=call(json!({"operation":"cognition.visual.recognize","model":twice["model"],"observation":observed}));assert_eq!(recognized(&matched,&observed)["candidateLabel"],"I");
    assert_eq!(matched["independentQualification"],false);assert_eq!(matched["actionsAuthorized"],false);
    assert_eq!(matched["coverage"]["complete"],true);assert_eq!(matched["digestEstablishesCaptureAuthority"],false);
    let conflicting=call(json!({"operation":"cognition.visual.learn","model":twice["model"],"examples":[example("c","l",&observed),example("d","l",&second)]}));
    let ambiguous=call(json!({"operation":"cognition.visual.recognize","model":conflicting["model"],"observation":observed}));assert_eq!(recognized(&ambiguous,&observed)["state"],"ambiguous");
    let removed=call(json!({"operation":"cognition.visual.retract","model":twice["model"],"removeSources":["original:frame-b"]}));
    let result=call(json!({"operation":"cognition.visual.recognize","model":removed["model"],"observation":observed}));assert_eq!(recognized(&result,&observed)["state"],"unacquired");
}
#[test]fn evaluation_partitions_and_changed_native_descriptors_are_rejected(){
    let observed=observation("original:frame",3,5000,5001,0);let mut e=example("held","I",&observed);e["partition"]=json!("evaluation");
    assert!(cognition::execute_cancelable(&json!({"operation":"cognition.visual.learn","examples":[e]}),&AtomicBool::new(false)).is_err());
    e=example("acquired","I",&observed);e["shape"]["occupancy"][0]=json!(127);
    assert!(cognition::execute_cancelable(&json!({"operation":"cognition.visual.learn","examples":[e]}),&AtomicBool::new(false)).unwrap_err().starts_with("E_INTEGRITY"));
}
#[test]fn temporal_geometric_alternatives_do_not_become_object_identities(){
    let old=observation("original:frame",3,5000,5001,0);let next=observation("next:frame",3,5100,5110,2);
    let r=call(json!({"operation":"cognition.visual.track","previous":old,"current":next,"maximumShapeDistance":0.0}));
    assert!(!r["correspondences"].as_array().unwrap().is_empty());
    for pair in r["correspondences"].as_array().unwrap(){assert_eq!(pair["objectIdentityEstablished"],false);}
    assert!(r["correspondences"].as_array().unwrap().iter().any(|r|r["previousBounds"]!=r["currentBounds"]));
    let changed=observation("changed-generation",4,5100,5110,0);
    assert!(cognition::execute_cancelable(&json!({"operation":"cognition.visual.track","previous":old,"current":changed}),&AtomicBool::new(false)).is_err());
    let conflicting=observation("original:frame",3,5000,5001,1);
    assert!(cognition::execute_cancelable(&json!({"operation":"cognition.visual.track","previous":old,"current":conflicting}),&AtomicBool::new(false)).unwrap_err().starts_with("E_INTEGRITY"));
    let observed_later=observation("previous:late-read",3,5000,5400,0);
    assert!(cognition::execute_cancelable(&json!({"operation":"cognition.visual.track","previous":observed_later,"current":next}),&AtomicBool::new(false)).unwrap_err().starts_with("E_STALE"));
}

#[test]fn observation_digest_binds_actual_source_geometry_and_every_region(){
    let observed=observation("original:frame",3,5000,5001,0);
    for path in ["/source/sourceId","/source/nowElapsedMs","/tile/left","/regions/0/nativeBounds/0","/regions/0/id"]{
        let mut changed=observed.clone();let field=changed.pointer_mut(path).unwrap();*field=if field.is_string(){json!("changed")}else{json!(17)};
        assert!(recognize(&changed).is_err(),"{path}");
    }
    let mut changed=observed.clone();changed["regions"].as_array_mut().unwrap().pop();assert!(recognize(&changed).unwrap_err().starts_with("E_INTEGRITY"));
    let result=recognize(&observed).unwrap();assert_eq!(result["coverage"]["complete"],true);assert_eq!(result["digestEstablishesCaptureAuthority"],false);
}

#[test]fn a_recomputed_checksum_does_not_make_impossible_native_geometry_valid(){
    let observed=observation("original:frame",3,5000,5001,0);
    for path in ["/regions/0/nativeBounds/0","/regions/0/shape/width","/regions/0/shape/area","/regions/0/area","/source/ageMs"]{
        let mut changed=observed.clone();let field=changed.pointer_mut(path).unwrap();*field=json!(field.as_u64().unwrap()+1);
        changed["regions"][0]["descriptorDigest"]=json!(asterion_store::operative::digest("control.perception.shape",&changed["regions"][0]["shape"]).unwrap());
        reseal(&mut changed);assert!(recognize(&changed).is_err(),"{path}");
    }
    let mut changed=observed.clone();changed["regions"][0]["touchesTileEdges"][0]=json!(!changed["regions"][0]["touchesTileEdges"][0].as_bool().unwrap());reseal(&mut changed);
    assert!(recognize(&changed).unwrap_err().starts_with("E_INTEGRITY"));
    changed=observed.clone();let duplicate=changed["regions"][0].clone();changed["regions"].as_array_mut().unwrap().push(duplicate);reseal(&mut changed);
    assert!(recognize(&changed).unwrap_err().contains("duplicate visual region"));
}

fn scene_tile(left:u32,top:u32,width:u32,height:u32,now:u64)->Value{
    let mut pixels=vec![];for y in 0..height{for x in 0..width{let v=if x==width/2||y==height/2{0}else{240};pixels.extend([v,v,v]);}}
    perception::invoke_host(&json!({"operation":"perception.scene.tile","source":{"sourceId":"original:scene","generation":7,"capturedElapsedMs":1000,"nowElapsedMs":now,
        "width":width,"height":height,"nativeWidth":101,"nativeHeight":79},"tile":{"left":left,"top":top,"frameWidth":40,"frameHeight":32},"rgb":pixels})).unwrap()
}
fn scene(tiles:Vec<Value>,complete:bool)->Value{
    let pixels=tiles.iter().map(|t|t["processedPixels"].as_u64().unwrap()).sum::<u64>();let count=tiles.len();
    json!({"schema":"asterion.control.multiscale-scene/1","source":{"sourceId":"original:scene","generation":7,"capturedElapsedMs":1000,"nowElapsedMs":1150,
        "width":40,"height":32,"nativeWidth":101,"nativeHeight":79},"tiles":tiles,"complete":complete,"available":count>0,"processedPixels":pixels,"requiredPixels":1280,
        "requiredTiles":3,"processedTiles":count,"rawPixelsRetained":false,"actionsAuthorized":false,"blocker":if complete{""}else{"work"}})
}
#[test]fn arbitrary_disjoint_tiling_proves_complete_or_explicitly_partial_coverage(){
    let tiles=vec![scene_tile(0,0,12,32,1010),scene_tile(12,0,28,12,1030),scene_tile(12,12,28,20,1040)];
    let complete=scene(tiles.clone(),true);let result=recognize(&complete).unwrap();assert_eq!(result["coverage"]["complete"],true);assert_eq!(result["coverage"]["processedPixels"],1280);
    let partial=scene(tiles[..2].to_vec(),false);let result=recognize(&partial).unwrap();assert_eq!(result["coverage"]["complete"],false);assert_eq!(result["coverage"]["processedPixels"],720);
    assert_eq!(result["coverage"]["missingPixelsAreAbsentObjects"],false);
    let empty=scene(vec![],false);assert_eq!(recognize(&empty).unwrap()["coverage"]["processedPixels"],0);
    let mut lie=partial;lie["complete"]=json!(true);assert!(recognize(&lie).unwrap_err().starts_with("E_INTEGRITY"));
    let overlap=scene(vec![scene_tile(0,0,12,32,1010),scene_tile(8,0,32,32,1030)],false);assert!(recognize(&overlap).unwrap_err().contains("overlapping visual tiles"));
    for path in ["/source/sourceId","/source/generation","/source/width","/source/nativeWidth","/source/nowElapsedMs","/requiredPixels","/processedPixels","/processedTiles"]{
        let mut changed=complete.clone();let field=changed.pointer_mut(path).unwrap();*field=if field.is_string(){json!("unrelated")}else if path.ends_with("nowElapsedMs"){json!(1005)}else{json!(field.as_u64().unwrap()+1)};
        assert!(recognize(&changed).is_err(),"{path}");
    }
}

#[test]fn descriptor_reuse_preserves_source_disjoint_envelopes_and_every_evidence_tie(){
    let mut examples=vec![];
    for (i,(width,height,group,label)) in [(3,17,"page-a","I"),(7,19,"page-a","I"),
        (4,20,"page-b","I"),(6,16,"page-c","I"),(3,17,"page-b","I"),
        (3,17,"page-a","l"),(7,19,"page-a","l")].iter().enumerate(){
        let mut pixels=vec![];for y in 0..32{for x in 0..32{let v=if x>=12&&x<12+width&&y>=6&&y<6+height{0}else{240};pixels.extend([v,v,v]);}}
        let source=perception::invoke_host(&json!({"operation":"perception.scene.tile","source":{"sourceId":format!("crop-{i}"),
            "generation":3,"capturedElapsedMs":5000,"nowElapsedMs":5001,"width":32,"height":32,"nativeWidth":32,"nativeHeight":32},
            "tile":{"left":0,"top":0,"frameWidth":32,"frameHeight":32},"rgb":pixels})).unwrap();
        let mut row=example(&format!("example-{i}"),label,&source);row["sourceRoot"]=json!(group);examples.push(row);
    }
    let acquired=call(json!({"operation":"cognition.visual.learn","examples":examples}));
    let observed=observation("live:source",3,5100,5101,0);
    let result=call(json!({"operation":"cognition.visual.recognize","model":acquired["model"],"observation":observed}));
    let distance=|a:&Value,b:&Value|{
        let bins=a["occupancy"].as_array().unwrap().iter().zip(b["occupancy"].as_array().unwrap())
            .map(|(x,y)|(x.as_u64().unwrap()as f64/255.-y.as_u64().unwrap()as f64/255.).powi(2)).sum::<f64>();
        let aspect=|s:&Value|(s["width"].as_u64().unwrap()as f64/s["height"].as_u64().unwrap()as f64).ln();
        (bins/64.+(aspect(a)-aspect(b)).powi(2)).sqrt()
    };
    for feature in observed["regions"].as_array().unwrap(){
        let row=result["regions"].as_array().unwrap().iter().find(|r|r["region"]==feature["id"]).unwrap();
        assert_eq!(row["alternatives"].as_array().unwrap().len(),2);
        for alternative in row["alternatives"].as_array().unwrap(){
            let group=examples.iter().filter(|e|e["label"]==alternative["label"]).collect::<Vec<_>>();
            let roots=group.iter().map(|e|e["sourceRoot"].as_str().unwrap()).collect::<std::collections::BTreeSet<_>>();
            let mut radius=0f64;
            if roots.len()>=2{for a in &group{let nearest=group.iter().filter(|b|a["sourceRoot"]!=b["sourceRoot"])
                .map(|b|distance(&a["shape"],&b["shape"])).fold(f64::INFINITY,f64::min);radius=radius.max(nearest);}}
            let nearest=group.iter().map(|e|distance(&feature["shape"],&e["shape"])).fold(f64::INFINITY,f64::min);
            let ties=group.iter().filter(|e|distance(&feature["shape"],&e["shape"])==nearest).map(|e|e["id"].clone()).collect::<Vec<_>>();
            assert_eq!(alternative["acquiredRadius"].as_f64().unwrap().to_bits(),radius.to_bits());
            assert_eq!(alternative["distance"].as_f64().unwrap().to_bits(),nearest.to_bits());
            assert_eq!(alternative["nearestEvidence"],json!(ties));
            assert_eq!(alternative["sourceGroups"],json!(roots.len()));
            let source_average=|shape:&Value,root:&str| {
                let rows=group.iter().filter(|e|e["sourceRoot"]==root).collect::<Vec<_>>();
                rows.iter().map(|e|distance(shape,&e["shape"])).sum::<f64>()/rows.len()as f64
            };
            let balanced=roots.iter().map(|root|source_average(&feature["shape"],root)).sum::<f64>()/roots.len()as f64;
            let mut balanced_radius=0f64;
            if roots.len()>=2{for e in &group{
                let own=e["sourceRoot"].as_str().unwrap();
                let held=roots.iter().filter(|root|**root!=own).map(|root|source_average(&e["shape"],root)).sum::<f64>()/(roots.len()-1)as f64;
                balanced_radius=balanced_radius.max(held);
            }}
            assert!((alternative["sourceBalancedDistance"].as_f64().unwrap()-balanced).abs()<1e-12);
            assert!((alternative["sourceBalancedRadius"].as_f64().unwrap()-balanced_radius).abs()<1e-12);
        }
    }
    assert_eq!(result["actionsAuthorized"],false);assert_eq!(result["independentQualification"],false);
}


fn seam_scene(id:&str,x0:u32,captured:u64,partial:bool)->Value{
    let mut tiles=vec![];
    for left in [0,16]{
        if partial&&left==16{break;}
        let mut pixels=vec![];
        for y in 0..32{for x in left..left+16{
            let v=if (x0..x0+4).contains(&x)&&(7..25).contains(&y){0}else{240};pixels.extend([v,v,v]);
        }}
        tiles.push(perception::invoke_host(&json!({"operation":"perception.scene.tile","source":{"sourceId":id,"generation":7,
            "capturedElapsedMs":captured,"nowElapsedMs":captured+10,"width":16,"height":32,"nativeWidth":32,"nativeHeight":32},
            "tile":{"left":left,"top":0,"frameWidth":32,"frameHeight":32},"rgb":pixels})).unwrap());
    }
    let count=tiles.len();
    json!({"schema":"asterion.control.multiscale-scene/1","source":{"sourceId":id,"generation":7,
        "capturedElapsedMs":captured,"nowElapsedMs":captured+20,"width":32,"height":32,"nativeWidth":32,"nativeHeight":32},
        "tiles":tiles,"complete":!partial,"available":true,"processedPixels":count*512,"requiredPixels":1024,
        "requiredTiles":2,"processedTiles":count,"rawPixelsRetained":false,"actionsAuthorized":false})
}
#[test]fn measured_cross_seam_shape_is_acquired_and_recognized_by_the_real_consumer(){
    let a=seam_scene("measured-a",14,1000,false);let b=seam_scene("measured-b",14,1100,false);
    let mut examples=vec![];
    for (i,observation)in [&a,&b].iter().enumerate(){
        let report=recognize(observation).unwrap();
        let region=report["regions"].as_array().unwrap().iter().find(|r|r["bounds"]==json!([14,7,18,25])&&r["measuredShape"]["polarity"]=="dark").unwrap();
        assert_eq!(region["fragments"].as_array().unwrap().len(),2);
        assert_eq!(region["measuredShape"]["area"],72);
        assert_eq!(region["joinedBoundaryEdges"],18);
        assert_eq!(region["measuredShape"]["perimeter"],44);
        examples.push(json!({"id":format!("seam-{i}"),"sourceRoot":observation["source"]["sourceId"],
            "label":"I","kind":"glyph","partition":"acquisition","shape":region["measuredShape"],"descriptorDigest":region["measuredDescriptorDigest"]}));
    }
    let acquired=call(json!({"operation":"cognition.visual.learn","examples":examples}));
    assert_eq!(acquired["model"]["state"]["schema"],"asterion.control.visual-memory/2");
    let result=call(json!({"operation":"cognition.visual.recognize","model":acquired["model"],"observation":b}));
    assert!(result["glyphCandidates"].as_array().unwrap().iter().any(|r|r["candidateLabel"]=="I"&&r["bounds"]==json!([14,7,18,25])));
    assert_eq!(result["independentQualification"],false);
    let partial=seam_scene("partial",14,1200,true);
    let result=call(json!({"operation":"cognition.visual.recognize","model":acquired["model"],"observation":partial}));
    assert_eq!(result["coverage"]["complete"],false);
    assert!(result["glyphCandidates"].as_array().unwrap().is_empty());
    assert!(result["regions"].as_array().unwrap().iter().any(|r|r["state"]=="incomplete-tile-shape"));
}
