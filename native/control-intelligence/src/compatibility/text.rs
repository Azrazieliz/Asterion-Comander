//! Exact UTF-8 byte-range revisions. Text is inert, including HTML and code.
//! No file opens, script execution, signer, or write authority.
use serde_json::{json,Value};
use std::sync::atomic::{AtomicBool,Ordering};
pub const MAX_TEXT_BYTES:usize=256*1024;
pub const MAX_EDITS:usize=4096;
fn check(cancel:&AtomicBool)->Result<(),String>{
    if cancel.load(Ordering::Acquire){Err("E_CANCELLED: text revision stopped".into())}else{Ok(())}
}
fn append(out:&mut Vec<u8>,bytes:&[u8])->Result<(),String>{
    if bytes.len()>MAX_TEXT_BYTES.saturating_sub(out.len()){return Err("E_RESOURCE: edited text byte extent".into());}
    out.extend_from_slice(bytes);Ok(())
}
pub fn invoke(q:&Value,label:&str,raw:&[u8],hash:&str,cancel:&AtomicBool)->Result<Value,String>{
    check(cancel)?;
    let format=q["format"].as_str().filter(|s|matches!(*s,"text/plain"|"text/markdown"|"text/html"|"text/css"|"application/json"|"application/xml"|"text/tab-separated-values"))
        .ok_or("E_UNSUPPORTED: inert text format")?;
    if raw.is_empty()||raw.len()>MAX_TEXT_BYTES||raw.contains(&0){return Err("E_RESOURCE: empty, binary or oversized text source".into());}
    let original=std::str::from_utf8(raw).map_err(|_|"E_TYPE: original text requires exact UTF-8")?;
    let edits=q["edits"].as_array().filter(|v|!v.is_empty()&&v.len()<=MAX_EDITS).ok_or("E_TYPE: bounded nonempty ordered text edits required")?;
    let mut out=Vec::with_capacity(raw.len());let mut cursor=0usize;let mut previous=None;
    for edit in edits{
        check(cancel)?;
        let obj=edit.as_object().filter(|m|m.len()==4).ok_or("E_TYPE: exact text byte-range edit required")?;
        let coordinate=|name:&str|->Result<usize,String>{obj.get(name).and_then(Value::as_u64).and_then(|n|usize::try_from(n).ok()).ok_or_else(||"E_TYPE: text byte offset".into())};
        let start=coordinate("start")?;let end=coordinate("end")?;
        if start<cursor||end<start||end>raw.len()||previous.is_some_and(|p|p>=start)||
            !original.is_char_boundary(start)||!original.is_char_boundary(end){
            return Err("E_TYPE: overlapping, unordered or non-UTF-8-boundary edit".into());
        }
        let expected=obj.get("expected").and_then(Value::as_str).ok_or("E_TYPE: expected original text required")?;
        let replacement=obj.get("replacement").and_then(Value::as_str).filter(|s|!s.as_bytes().contains(&0)).ok_or("E_TYPE: inert replacement text required")?;
        if original.get(start..end)!=Some(expected){return Err("E_INTEGRITY: text edit source span changed".into());}
        append(&mut out,&raw[cursor..start])?;append(&mut out,replacement.as_bytes())?;
        cursor=end;previous=Some(start);
    }
    append(&mut out,&raw[cursor..])?;check(cancel)?;
    if out.is_empty()||std::str::from_utf8(&out).is_err(){return Err("E_TYPE: empty or invalid edited text".into());}
    let edited_hash=super::png::sha256(&out);
    Ok(json!({"schema":"asterion.control.text-result/1","operation":"artifact.text.edit",
        "source":{"id":label,"attribution":"caller-supplied-label","sha256":hash,"format":format,"integrity":"sha256-equal","authorityGranted":false},
        "format":format,"complete":true,"executesContent":false,"changed":out.as_slice()!=raw,
        "editedSha256":edited_hash,"editedBytes":out}))
}
#[cfg(test)]
mod tests{
    use super::*;
    #[test]fn exact_utf8_and_literal_html_preserve_untouched_bytes(){
        let raw="a\r\né🙂<b>x</b>\n".as_bytes();let live=AtomicBool::new(false);
        let q=json!({"format":"text/html","edits":[{"start":3,"end":5,"expected":"é","replacement":"日"},
            {"start":9,"end":9,"expected":"","replacement":"<script>literal</script>"}]});
        let r=invoke(&q,"fixture",raw,&super::super::png::sha256(raw),&live).unwrap();
        let data=r["editedBytes"].as_array().unwrap().iter().map(|b|b.as_u64().unwrap()as u8).collect::<Vec<_>>();
        assert_eq!(String::from_utf8(data).unwrap(),"a\r\n日🙂<script>literal</script><b>x</b>\n");
        assert_eq!(r["executesContent"],false);assert_eq!(r["source"]["authorityGranted"],false);
    }
    #[test]fn boundaries_stale_overlaps_and_stop_are_refused(){
        let raw="éabc".as_bytes();let live=AtomicBool::new(false);
        for rows in [
            json!([{"start":1,"end":2,"expected":"","replacement":"x"}]),
            json!([{"start":0,"end":2,"expected":"z","replacement":"x"}]),
            json!([{"start":2,"end":4,"expected":"ab","replacement":"x"},{"start":3,"end":5,"expected":"bc","replacement":"y"}]),
            json!([{"start":2,"end":2,"expected":"","replacement":"x"},{"start":2,"end":2,"expected":"","replacement":"y"}])
        ]{
            assert!(invoke(&json!({"format":"text/plain","edits":rows}),"fixture",raw,"unused",&live).is_err());
        }
        live.store(true,Ordering::Release);
        assert!(invoke(&json!({"format":"text/plain","edits":[{"start":2,"end":2,"expected":"","replacement":"x"}]}),"fixture",raw,"unused",&live).is_err());
    }
}
