//! Codec regressions with independent expected sample bytes. Synthetic files
//! measure PNG interoperability, not perception, Character identity or assets.
use control_intelligence::compatibility::{self,png::{self,Image,Metadata}};
use flate2::{write::ZlibEncoder,Compression};
use serde_json::{json,Value};
use std::{io::Write,sync::atomic::AtomicBool};
fn live()->AtomicBool{AtomicBool::new(false)}
fn chunk(kind:&[u8;4],data:&[u8])->Vec<u8>{
    let mut out=(data.len()as u32).to_be_bytes().to_vec();
    out.extend(kind);out.extend(data);out.extend(crc32fast::hash(&out[4..]).to_be_bytes());out
}
fn zlib(raw:&[u8])->Vec<u8>{let mut e=ZlibEncoder::new(Vec::new(),Compression::fast());e.write_all(raw).unwrap();e.finish().unwrap()}
fn fixture(w:u32,h:u32,color:u8,depth:u8,scans:&[u8],before:&[Vec<u8>],after:&[Vec<u8>])->Vec<u8>{
    assembled(w,h,color,depth,&zlib(scans),before,after)
}
fn assembled(w:u32,h:u32,color:u8,depth:u8,idat:&[u8],before:&[Vec<u8>],after:&[Vec<u8>])->Vec<u8>{
    let mut out=b"\x89PNG\r\n\x1a\n".to_vec();
    let mut header=w.to_be_bytes().to_vec();header.extend(h.to_be_bytes());header.extend([depth,color,0,0,0]);
    out.extend(chunk(b"IHDR",&header));for item in before{out.extend(item);}
    let mid=idat.len()/2;out.extend(chunk(b"IDAT",&idat[..mid]));out.extend(chunk(b"IDAT",&idat[mid..]));
    for item in after{out.extend(item);}out.extend(chunk(b"IEND",&[]));out
}
fn rgba()->Image{Image::rgba(2,2,vec![255,0,19,0,3,200,7,128,9,0,255,255,0,0,0,1]).unwrap()}
fn error(raw:&[u8])->String{png::decode(raw,&live()).unwrap_err()}

#[test]
fn all_five_filters_expand_independent_rows(){
    // Grayscale row samples [10,40,90] then [30,60,120]. Precomputed filtered
    // bytes use different neighbors for Sub, Up, Average and Paeth tie breaks.
    for (filter,second) in [(0,[30,60,120]),(1,[30,30,60]),(2,[20,20,30]),(3,[25,25,45]),(4,[20,20,30])]{
        let raw=fixture(3,2,0,8,&[0,10,40,90,filter,second[0],second[1],second[2]],&[],&[]);
        assert_eq!(png::decode(&raw,&live()).unwrap().rgba,
            [10,10,10,255,40,40,40,255,90,90,90,255,30,30,30,255,60,60,60,255,120,120,120,255]);
    }
}

#[test]
fn rgba_filter_stride_is_four_not_one(){
    let raw=fixture(2,1,6,8,&[1,10,20,30,40,40,40,40,40],&[],&[]);
    assert_eq!(png::decode(&raw,&live()).unwrap().rgba,[10,20,30,40,50,60,70,80]);
}

#[test]
fn every_admitted_color_type_and_transparency_preserves_samples(){
    let gray=fixture(2,1,0,8,&[0,19,0],&[chunk(b"tRNS",&[0,19])],&[]);
    assert_eq!(png::decode(&gray,&live()).unwrap().rgba,[19,19,19,0,0,0,0,255]);
    let rgb=fixture(2,1,2,8,&[0,1,2,3,4,5,6],&[chunk(b"tRNS",&[0,1,0,2,0,3])],&[]);
    assert_eq!(png::decode(&rgb,&live()).unwrap().rgba,[1,2,3,0,4,5,6,255]);
    let indexed=fixture(3,1,3,8,&[0,1,0,2],&[chunk(b"PLTE",&[1,2,3,9,8,7,5,6,4]),chunk(b"tRNS",&[0,128])],&[]);
    assert_eq!(png::decode(&indexed,&live()).unwrap().rgba,[9,8,7,128,1,2,3,0,5,6,4,255]);
    let gray_alpha=fixture(2,1,4,8,&[0,27,42,19,0],&[],&[]);
    assert_eq!(png::decode(&gray_alpha,&live()).unwrap().rgba,[27,27,27,42,19,19,19,0]);
    let a=rgba();let encoded=png::encode(&a,&live()).unwrap();assert_eq!(png::decode(&encoded,&live()).unwrap(),a);
}

#[test]
fn encoded_samples_under_zero_alpha_are_not_erased(){
    let a=rgba();let raw=png::encode(&a,&live()).unwrap();
    assert_eq!(&png::decode(&raw,&live()).unwrap().rgba[..4],&[255,0,19,0]);
    assert_eq!(png::encode(&a,&live()).unwrap(),raw);
}

#[test]
fn color_and_text_metadata_roundtrip_with_original_idat_sides(){
    let source=fixture(1,1,2,8,&[0,12,34,56],&[
        chunk(b"sRGB",&[2]),chunk(b"gAMA",&45455u32.to_be_bytes()),
        chunk(b"pHYs",&[0,0,11,19,0,0,11,19,1]),chunk(b"tEXt",b"Author\0Fixture")],
        &[chunk(b"tEXt",b"Comment\0After pixels")]);
    let first=png::decode(&source,&live()).unwrap();
    let second=png::decode(&png::encode(&first,&live()).unwrap(),&live()).unwrap();
    assert_eq!(first.rgba,second.rgba);assert_eq!(first.metadata,second.metadata);
    assert_eq!(first.source_color_type,2);assert_eq!(second.source_color_type,6);
}

#[test]
fn malformed_metadata_and_unsupported_color_management_refuse(){
    for m in [chunk(b"sRGB",&[4]),chunk(b"gAMA",&[0,0,0,0]),chunk(b"pHYs",&[0;8]),
        chunk(b"tEXt",b"\0text"),chunk(b"tEXt",b"bad  key\0x"),chunk(b"iCCP",b"profile\0\0"),
        chunk(b"sBIT",&[8,8,8]),chunk(b"abCd",b"unknown")]{
        assert!(png::decode(&fixture(1,1,2,8,&[0,1,2,3],&[m],&[]),&live()).is_err());
    }
    let late=fixture(1,1,6,8,&[0,1,2,3,4],&[],&[chunk(b"sRGB",&[0])]);assert!(error(&late).contains("sRGB"));
}

#[test]
fn static_codec_never_silently_flattens_animation(){
    for k in [b"acTL",b"fcTL",b"fdAT"]{
        let raw=fixture(1,1,6,8,&[0,1,2,3,4],&[chunk(k,&[0;8])],&[]);
        assert!(error(&raw).contains("APNG"));
    }
}

#[test]
fn incomplete_files_never_release_partial_pixels(){
    let raw=png::encode(&rgba(),&live()).unwrap();
    for end in 0..raw.len(){assert!(png::decode(&raw[..end],&live()).is_err(),"prefix {end}");}
    let mut trailing=raw.clone();trailing.push(0);assert!(error(&trailing).contains("trailing"));
}

#[test]
fn every_crc_is_checked_including_ancillary(){
    let mut raw=fixture(1,1,6,8,&[0,1,2,3,4],&[chunk(b"tEXt",b"Title\0fixture")],&[]);
    raw[41]^=1;assert!(error(&raw).contains("CRC"));
    let mut raw=png::encode(&rgba(),&live()).unwrap();let last=raw.len()-1;raw[last]^=1;
    assert!(error(&raw).contains("CRC"));
}

#[test]
fn unknown_critical_invalid_type_and_unsupported_header_refuse(){
    for k in [b"ABCD",b"ab1d",b"abcd"]{
        let raw=fixture(1,1,6,8,&[0,1,2,3,4],&[chunk(k,&[])],&[]);assert!(png::decode(&raw,&live()).is_err());
    }
    for (color,depth) in [(6,16),(2,4),(4,1),(1,8),(5,8)]{
        assert!(error(&fixture(1,1,color,depth,&[0,0,0,0,0],&[],&[])).contains("UNSUPPORTED"));
    }
    let mut raw=fixture(1,1,6,8,&[0,1,2,3,4],&[],&[]);raw[28]=1;
    let crc=crc32fast::hash(&raw[12..29]).to_be_bytes();raw[29..33].copy_from_slice(&crc);
    assert!(error(&raw).contains("interlace"));
}

#[test]
fn packed_grayscale_and_indexed_rows_ignore_padding_bits(){
    for (depth,packed,expected) in [(1,vec![0b1010_0000],vec![255,0,255]),
        (2,vec![0b00_01_11_00],vec![0,85,255]),(4,vec![0x05,0xf0],vec![0,85,255])]{
        let mut scans=vec![0];scans.extend(packed);
        let image=png::decode(&fixture(3,1,0,depth,&scans,&[],&[]),&live()).unwrap();
        assert_eq!(image.rgba.iter().step_by(4).copied().collect::<Vec<_>>(),expected);
        assert_eq!(image.rgba.len(),12);assert_eq!(image.source_bit_depth,depth);
    }
    let raw=fixture(3,1,3,1,&[0,0b1011_1111],&[chunk(b"PLTE",&[10,20,30,40,50,60])],&[]);
    assert_eq!(png::decode(&raw,&live()).unwrap().rgba,[40,50,60,255,10,20,30,255,40,50,60,255]);
}

#[test]
fn zlib_bombs_extra_streams_and_short_rows_refuse(){
    for scans in [vec![0;4],vec![0;6],vec![0;1024*1024]]{
        let raw=fixture(1,1,6,8,&scans,&[],&[]);assert!(error(&raw).contains("zlib"));
    }
    let mut stream=zlib(&[0,1,2,3,4]);stream.extend(zlib(&[0]));
    assert!(error(&assembled(1,1,6,8,&stream,&[],&[])).contains("trailing compressed"));
}

#[test]
fn palette_ranges_lengths_and_order_are_enforced(){
    for before in [vec![],vec![chunk(b"PLTE",&[1,2])],vec![chunk(b"PLTE",&[1,2,3])],
        vec![chunk(b"tRNS",&[0]),chunk(b"PLTE",&[1,2,3])]]{
        assert!(png::decode(&fixture(1,1,3,8,&[0,1],&before,&[]),&live()).is_err());
    }
    let mut raw=fixture(1,1,6,8,&[0,1,2,3,4],&[],&[]);
    let end=raw.len()-12;raw.splice(end..end,chunk(b"IDAT",&[]));
    assert!(png::decode(&raw,&live()).is_ok()); // Empty consecutive IDAT is legal.
    let end=raw.len()-12;raw.splice(end..end,chunk(b"tEXt",b"X\0Y"));
    let end=raw.len()-12;raw.splice(end..end,chunk(b"IDAT",&[]));assert!(error(&raw).contains("consecutive"));
}

#[test]
fn invalid_filters_and_duplicate_essential_chunks_fail(){
    assert!(error(&fixture(1,1,6,8,&[5,1,2,3,4],&[],&[])).contains("filter"));
    let mut raw=png::encode(&rgba(),&live()).unwrap();let duplicate=raw[8..33].to_vec();raw.splice(33..33,duplicate);
    assert!(error(&raw).contains("IHDR"));
}

#[test]
fn dimensions_metadata_and_file_resource_limits_are_admitted_before_inflation(){
    for (w,h) in [(0,1),(4097,1),(512,513),(u32::MAX,u32::MAX)]{
        assert!(error(&fixture(w,h,6,8,&[],&[],&[])).contains("RESOURCE"));
    }
    assert!(Image::rgba(1,1,vec![0;3]).is_err());
    let mut image=rgba();image.metadata=vec![Metadata{kind:*b"tEXt",data:vec![65;png::MAX_METADATA_BYTES+1],after_idat:false}];
    assert!(png::encode(&image,&live()).unwrap_err().contains("RESOURCE"));
    assert!(error(&vec![0;png::MAX_FILE_BYTES+1]).contains("RESOURCE"));
}

#[test]
fn cancellation_is_observed_before_producing_an_artifact(){
    let cancelled=AtomicBool::new(true);let raw=png::encode(&rgba(),&live()).unwrap();
    assert!(png::decode(&raw,&cancelled).unwrap_err().contains("CANCELLED"));
    assert!(png::encode(&rgba(),&cancelled).unwrap_err().contains("CANCELLED"));
}

fn request(raw:&[u8])->Value{json!({"schema":"asterion.control.artifact-request/1","operation":"artifact.png.decode",
    "sourceId":"fixture-only","png":raw,"expectedSha256":png::sha256(raw)})}
#[test]
fn artifact_host_rejects_bad_digests_schema_types_and_premultiplication(){
    let raw=png::encode(&rgba(),&live()).unwrap();let q=request(&raw);
    let result=compatibility::invoke_host(&q,&live()).unwrap();assert_eq!(result["source"]["authorityGranted"],false);
    for field in ["schema","expectedSha256","sourceId"]{let mut bad=q.clone();bad[field]=json!("");assert!(compatibility::invoke_host(&bad,&live()).is_err());}
    let mut bad=q.clone();bad["png"][0]=json!(1.5);assert!(compatibility::invoke_host(&bad,&live()).is_err());
    let mut bad=q.clone();bad["expectedSha256"]=json!("0".repeat(64));assert!(compatibility::invoke_host(&bad,&live()).unwrap_err().contains("INTEGRITY"));
    let image=rgba();let q=json!({"schema":"asterion.control.artifact-request/1","operation":"artifact.png.encode","sourceId":"fixture",
        "format":"rgba8-straight","width":image.width,"height":image.height,"rgba":image.rgba,
        "expectedRasterSha256":image.raster_sha256(),"colorEncoding":"unmanaged"});
    assert!(compatibility::invoke_host(&q,&live()).is_ok());
    let mut bad=q.clone();bad["format"]=json!("rgba8-premultiplied");assert!(compatibility::invoke_host(&bad,&live()).is_err());
    let mut bad=q.clone();bad["width"]=json!(1);bad["height"]=json!(4);assert!(compatibility::invoke_host(&bad,&live()).unwrap_err().contains("INTEGRITY"));
}

#[test]
fn transcode_is_sample_exact_and_keeps_caller_labels_untrusted(){
    let raw=fixture(2,1,2,8,&[0,12,34,56,78,90,123],&[],&[]);
    let mut q=request(&raw);q["operation"]=json!("artifact.png.transcode");
    let result=compatibility::invoke_host(&q,&live()).unwrap();
    let encoded:Vec<u8>=serde_json::from_value(result["png"].clone()).unwrap();
    assert_eq!(png::decode(&encoded,&live()).unwrap().rgba,png::decode(&raw,&live()).unwrap().rgba);
    assert_eq!(result["source"]["attribution"],"caller-supplied-label");
    assert_eq!(result["sampleValuesPreserved"],true);assert_eq!(result["outputColorType"],6);
}

#[test]
fn malformed_json_and_oversize_requests_get_failure_envelopes(){
    for text in ["broken".to_owned(),"[]".to_owned()," ".repeat(compatibility::MAX_REQUEST_BYTES+1)]{
        let result:Value=serde_json::from_str(&compatibility::invoke_artifact_host_json(&text)).unwrap();
        assert_eq!(result["ok"],false);assert!(result.get("result").is_none());
    }
}
