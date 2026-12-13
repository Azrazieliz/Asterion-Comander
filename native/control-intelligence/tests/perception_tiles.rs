use control_intelligence::perception;
use serde_json::{json,Value};
use std::sync::atomic::AtomicBool;
fn tile(width:u32,height:u32)->Value{
    let mut rgb=vec![];
    for y in 0..height{for x in 0..width{
        let value=if x>=8&&x<12&&y>=4&&y<height-4{0}else{(60+(x*150/width))as u8};
        rgb.extend([value,value,value]);
    }}
    json!({"operation":"perception.scene.tile","source":{"sourceId":"authorized-frame","generation":9,
        "capturedElapsedMs":1000,"nowElapsedMs":1100,"width":width,"height":height,"nativeWidth":640,"nativeHeight":480},
        "tile":{"left":64,"top":32,"frameWidth":320,"frameHeight":240},"rgb":rgb})
}
#[test]fn multiscale_shapes_do_not_require_uniform_frame_border(){
    let q=tile(32,32);let r=perception::invoke_host(&q).unwrap();
    assert_eq!(r["uniformBorderRequired"],false);assert!(!r["regions"].as_array().unwrap().is_empty());
    assert_eq!(r["processedPixels"],1024);assert_eq!(r["ocrAvailable"],false);assert_eq!(r["actionsAuthorized"],false);
    let expected=asterion_store::operative::digest("control.perception.scene-content",&json!({"source":r["source"],"tile":r["tile"],"regions":r["regions"]})).unwrap();
    assert_eq!(r["contentDigest"],expected);
    for region in r["regions"].as_array().unwrap(){
        let b=region["bounds"].as_array().unwrap();let nb=region["nativeBounds"].as_array().unwrap();
        assert!(b[0].as_u64().unwrap()>=64&&b[1].as_u64().unwrap()>=32);
        for i in 0..4{assert_eq!(nb[i].as_u64().unwrap(),b[i].as_u64().unwrap()*2);}
        assert_eq!(region["shape"]["occupancy"].as_array().unwrap().len(),64);
    }
}
#[test]fn narrow_native_shapes_keep_exact_integer_bins_and_outward_native_mapping(){
    let mut q=tile(32,32);let mut rgb=vec![];
    for y in 0..32{for x in 0..32{let v=if x==14&&(6..26).contains(&y){0}else{240};rgb.extend([v,v,v]);}}
    q["rgb"]=json!(rgb);q["source"]["nativeWidth"]=json!(641);q["source"]["nativeHeight"]=json!(479);
    let r=perception::invoke_host(&q).unwrap();let line=r["regions"].as_array().unwrap().iter().find(|r|r["shape"]["polarity"]=="dark"&&r["shape"]["width"]==1).unwrap();
    assert_eq!(line["bounds"],json!([78,38,79,58]));assert_eq!(line["nativeBounds"],json!([156,75,159,116]));assert_eq!(line["shape"]["area"],20);
    for(i,value)in line["shape"]["occupancy"].as_array().unwrap().iter().enumerate(){assert_eq!(value,&json!(if i%8==0{255}else{0}));}
    let mut next=q;next["source"]["sourceId"]=json!("authorized-next-frame");next["source"]["capturedElapsedMs"]=json!(1200);next["source"]["nowElapsedMs"]=json!(1250);
    let next=perception::invoke_host(&next).unwrap();assert_eq!(r["source"]["pixelSha256"],next["source"]["pixelSha256"]);
    assert_ne!(r["contentDigest"],next["contentDigest"],"actual separate source observations must have distinct bound receipts even for identical pixels");
}
#[test]fn tile_extent_freshness_identity_and_cancellation_remain_enforced(){
    let original=tile(32,32);let mut q=original.clone();q["tile"]["left"]=json!(319);assert!(perception::invoke_host(&q).unwrap_err().starts_with("E_SCOPE"));
    q=original.clone();q["source"]["nowElapsedMs"]=json!(3500);assert!(perception::invoke_host(&q).unwrap_err().starts_with("E_STALE"));
    q=original.clone();q["source"]["pixelSha256"]=json!("00".repeat(32));assert!(perception::invoke_host(&q).unwrap_err().starts_with("E_INTEGRITY"));
    assert!(perception::invoke_host_cancelable(&original,&AtomicBool::new(true)).unwrap_err().starts_with("E_CANCELLED"));
    q=original;q["grant"]=json!({"memoryBytes":100});assert!(perception::invoke_host(&q).unwrap_err().starts_with("E_RESOURCE"));
}
