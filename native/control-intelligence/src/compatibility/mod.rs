//! Bounded, stateless artifact interoperability. The input is borrowed bytes,
//! never a filename, URI, sensor grant, publisher identity or executable.
//! A matching SHA-256 establishes integrity only; caller labels are untrusted.
pub mod png;
pub mod csv;
pub mod text;

use serde_json::{json, Value};
use std::sync::atomic::AtomicBool;

pub const MAX_REQUEST_BYTES: usize = 8 * 1024 * 1024;

pub fn inspect() -> Value {
    json!({"schema":"asterion.control.artifact-capabilities/1",
        "profile":"png-static-rgba8-v1", "codec":"native-png-zlib",
        "operations":["artifact.png.decode","artifact.png.encode","artifact.png.transcode","artifact.csv.decode","artifact.csv.edit","artifact.text.edit"],
        "additionalProfiles":["csv-utf8-inert-cells-v1","text-utf8-byte-range-edit-v1"],
        "textLimits":{"fileBytes":text::MAX_TEXT_BYTES,"edits":text::MAX_EDITS},
        "csvLimits":{"fileBytes":csv::MAX_FILE_BYTES,"cells":csv::MAX_CELLS},"csvExecutesFormulas":false,
        "limits":{"fileBytes":png::MAX_FILE_BYTES,"pixels":png::MAX_PIXELS,
            "dimension":png::MAX_DIMENSION,"metadataBytes":png::MAX_METADATA_BYTES},
        "colorTypes":[0,2,3,4,6],"bitDepths":[1,2,4,8],"packedDepthsOnlyFor":[0,3],"interlace":false,
        "colorConversion":false,"alpha":"straight","animation":false,
        "opensFiles":false,"capturesSensors":false,"executesContent":false,
        "sourceLabels":"caller-supplied; digest equality is not provenance or permission"})
}

fn bytes(value: &Value, limit: usize) -> Result<Vec<u8>, String> {
    let rows=value.as_array().ok_or("E_TYPE: expected byte array")?;
    if rows.len()>limit {return Err("E_RESOURCE: artifact byte limit".into());}
    rows.iter().map(|n|n.as_u64().and_then(|v|u8::try_from(v).ok())
        .ok_or_else(||"E_TYPE: artifact bytes must be integers in 0..255".into())).collect()
}
fn digest(value: &Value) -> Result<&str, String> {
    value.as_str().filter(|s|s.len()==64&&s.bytes().all(|c|c.is_ascii_digit()||matches!(c,b'a'..=b'f')))
        .ok_or_else(||"E_TYPE: lowercase SHA-256 required".into())
}
fn dimension(value: &Value) -> Result<u32, String> {
    value.as_u64().and_then(|n|u32::try_from(n).ok()).ok_or_else(||"E_TYPE: integer dimension required".into())
}

pub fn invoke_host(q: &Value, cancel: &AtomicBool) -> Result<Value, String> {
    if q["operation"]=="artifact.inspect" {return Ok(inspect());}
    if q["schema"]!="asterion.control.artifact-request/1" {
        return Err("E_UNSUPPORTED: artifact request schema".into());
    }
    let label=q["sourceId"].as_str().filter(|s|!s.trim().is_empty()&&s.len()<=256&&
        !s.chars().any(char::is_control)).ok_or("E_TYPE: bounded source label required")?;
    let operation=q["operation"].as_str().ok_or("E_TYPE: artifact operation required")?;
    if matches!(operation,"artifact.csv.decode"|"artifact.csv.edit"){
        let raw=bytes(&q["csv"],csv::MAX_FILE_BYTES)?;
        let actual=png::sha256(&raw);
        if digest(&q["expectedSha256"])?!=actual{return Err("E_INTEGRITY: CSV source digest mismatch".into());}
        return csv::invoke(q,operation,label,&raw,&actual,cancel);
    }
    if operation=="artifact.text.edit"{
        let raw=bytes(&q["text"],text::MAX_TEXT_BYTES)?;
        let actual=png::sha256(&raw);
        if digest(&q["expectedSha256"])?!=actual{return Err("E_INTEGRITY: text source digest mismatch".into());}
        return text::invoke(q,label,&raw,&actual,cancel);
    }
    let (image,source_hash,source_kind)=match operation {
        "artifact.png.decode"|"artifact.png.transcode"=>{
            let raw=bytes(&q["png"],png::MAX_FILE_BYTES)?;
            let actual=png::sha256(&raw);
            if digest(&q["expectedSha256"])?!=actual{return Err("E_INTEGRITY: PNG source digest mismatch".into());}
            (png::decode(&raw,cancel)?,actual,"png")
        },
        "artifact.png.encode"=>{
            if q["format"]!="rgba8-straight" {return Err("E_UNSUPPORTED: straight RGBA8 required; premultiplied bytes are not interchangeable".into());}
            let (width,height)=(dimension(&q["width"])?,dimension(&q["height"])?);
            let rgba=bytes(&q["rgba"],png::MAX_PIXELS*4)?;
            let mut image=png::Image::rgba(width,height,rgba)?;
            let actual=image.raster_sha256();
            if digest(&q["expectedRasterSha256"])?!=actual{return Err("E_INTEGRITY: dimension-bound RGBA digest mismatch".into());}
            match q["colorEncoding"].as_str(){
                Some("unmanaged")=>{},
                Some("srgb")=>image.metadata.push(png::Metadata{kind:*b"sRGB",data:vec![0],after_idat:false}),
                _=>return Err("E_UNSUPPORTED: declare unmanaged or srgb sample encoding".into()),
            }
            (image,actual,"rgba8-straight")
        },
        _=>return Err("E_UNSUPPORTED: artifact operation".into()),
    };
    let mut result=json!({"schema":"asterion.control.png-result/1","operation":operation,
        "source":{"id":label,"attribution":"caller-supplied-label","sha256":source_hash,
            "format":source_kind,"integrity":"sha256-equal","authorityGranted":false},
        "width":image.width,"height":image.height,"format":"rgba8-straight",
        "rasterSha256":image.raster_sha256(),"sourceColorType":image.source_color_type,
        "sourceBitDepth":image.source_bit_depth,"colorInterpretation":"encoded-sample-values; packed grayscale expanded exactly to 8-bit; no color conversion",
        "metadata":image.metadata.iter().map(|m|json!({"type":String::from_utf8_lossy(&m.kind),
            "bytes":m.data.len(),"sha256":png::sha256(&m.data),"afterIdat":m.after_idat})).collect::<Vec<_>>(),
        "complete":true});
    if operation=="artifact.png.decode" {result["rgba"]=json!(image.rgba);}
    else {
        let encoded=png::encode(&image,cancel)?;
        let encoded_hash=png::sha256(&encoded);
        result["byteIdenticalToInput"]=json!(source_kind=="png"&&encoded_hash==source_hash);
        result["pngSha256"]=json!(encoded_hash);
        result["png"]=json!(encoded);
        result["outputColorType"]=json!(6);
        result["sampleValuesPreserved"]=json!(true);
        result["metadataPreserved"]=json!(true);
    }
    Ok(result)
}

pub fn invoke_artifact_host_json(input: &str) -> String {
    if input.len()>MAX_REQUEST_BYTES {
        return json!({"ok":false,"error":"E_RESOURCE: artifact request exceeds 8 MiB"}).to_string();
    }
    let result=std::panic::catch_unwind(||{
        let q:Value=serde_json::from_str(input).map_err(|_|"E_SYNTAX: malformed artifact request".to_owned())?;
        invoke_host(&q,&AtomicBool::new(false))
    });
    match result {
        Ok(Ok(value))=>json!({"ok":true,"result":value}),
        Ok(Err(error))=>json!({"ok":false,"error":error}),
        Err(_)=>json!({"ok":false,"error":"E_INTERNAL: contained artifact failure"}),
    }.to_string()
}

#[no_mangle]
pub extern "system" fn Java_com_asterion_control_NativeControlKernel_invokeArtifactHost(
    mut env:jni::JNIEnv,_class:jni::objects::JClass,request:jni::objects::JString,
) -> jni::sys::jstring {
    let input:String=match env.get_string(&request){Ok(v)=>v.into(),Err(_)=>return std::ptr::null_mut()};
    match env.new_string(invoke_artifact_host_json(&input)){Ok(v)=>v.into_raw(),Err(_)=>std::ptr::null_mut()}
}
