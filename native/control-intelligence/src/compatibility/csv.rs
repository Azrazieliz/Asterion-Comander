//! Exact UTF-8 comma-separated data. Cells are inert strings, never formulas,
//! code, URLs, inferred types or instructions. Edits are bound to source bytes.
use serde_json::{json,Value};
use std::collections::BTreeSet;
use std::sync::atomic::{AtomicBool,Ordering};

pub const MAX_FILE_BYTES:usize=1024*1024;
pub const MAX_CELLS:usize=65_536;
const BOM:&[u8]=b"\xef\xbb\xbf";
fn check(cancel:&AtomicBool)->Result<(),String>{
    if cancel.load(Ordering::Acquire){Err("E_CANCELLED: artifact computation stopped".into())}else{Ok(())}
}
#[derive(Debug,PartialEq,Eq)]
pub struct Table{pub rows:Vec<Vec<String>>,pub bom:bool}
#[derive(Clone,Copy,PartialEq,Eq)]
enum Field{Start,Plain,Quoted,AfterQuote}
fn field(row:&mut Vec<String>,bytes:&mut Vec<u8>,cells:&mut usize)->Result<(),String>{
    *cells=cells.checked_add(1).ok_or("E_RESOURCE: CSV cell count")?;
    if *cells>MAX_CELLS{return Err("E_RESOURCE: CSV cell allocation limit".into());}
    row.push(String::from_utf8(std::mem::take(bytes)).map_err(|_|"E_TYPE: CSV requires UTF-8")?);
    Ok(())
}
pub fn parse(input:&[u8],cancel:&AtomicBool)->Result<Table,String>{
    check(cancel)?;
    if input.is_empty()||input.len()>MAX_FILE_BYTES{return Err("E_RESOURCE: CSV byte extent".into());}
    let bom=input.starts_with(BOM);
    let source=if bom{&input[BOM.len()..]}else{input};
    if source.is_empty()||source.contains(&0){return Err("E_TYPE: empty or NUL-containing CSV".into());}
    std::str::from_utf8(source).map_err(|_|"E_TYPE: CSV requires UTF-8")?;
    let(mut rows,mut row,mut cell)=(Vec::new(),Vec::new(),Vec::new());
    let(mut mode,mut at,mut cells)=(Field::Start,0,0);
    let mut ended=false;
    while at<source.len(){
        if at%1024<2{check(cancel)?;}
        let b=source[at];at+=1;
        if mode==Field::Quoted{
            if b==b'"'{mode=Field::AfterQuote;}else{cell.push(b);}
            ended=false;continue;
        }
        if mode==Field::AfterQuote&&b==b'"'{cell.push(b'"');mode=Field::Quoted;ended=false;continue;}
        match b{
            b','=>{field(&mut row,&mut cell,&mut cells)?;mode=Field::Start;ended=false;}
            b'\r'|b'\n'=>{
                if b==b'\r'{if source.get(at)!=Some(&b'\n'){return Err("E_SYNTAX: bare CR outside CSV quotes".into());}at+=1;}
                field(&mut row,&mut cell,&mut cells)?;rows.push(std::mem::take(&mut row));mode=Field::Start;ended=true;
            }
            b'"' if mode==Field::Start=>{mode=Field::Quoted;ended=false;}
            _ if mode==Field::AfterQuote||b==b'"'=>return Err("E_SYNTAX: misplaced CSV quote or trailing quoted field text".into()),
            _=>{cell.push(b);mode=Field::Plain;ended=false;}
        }
    }
    if mode==Field::Quoted{return Err("E_SYNTAX: unclosed CSV quote".into());}
    if !ended{field(&mut row,&mut cell,&mut cells)?;rows.push(row);}
    check(cancel)?;Ok(Table{rows,bom})
}
fn append(out:&mut Vec<u8>,bytes:&[u8])->Result<(),String>{
    if bytes.len()>MAX_FILE_BYTES.saturating_sub(out.len()){return Err("E_RESOURCE: edited CSV byte extent".into());}
    out.extend_from_slice(bytes);Ok(())
}
pub fn encode(table:&Table,cancel:&AtomicBool)->Result<Vec<u8>,String>{
    check(cancel)?;
    if table.rows.is_empty(){return Err("E_TYPE: empty CSV table".into());}
    let mut out=Vec::new();let mut count=0usize;
    if table.bom{append(&mut out,BOM)?;}
    for row in &table.rows{
        check(cancel)?;
        if row.is_empty(){return Err("E_TYPE: empty CSV record".into());}
        count=count.checked_add(row.len()).ok_or("E_RESOURCE: CSV cell count")?;
        if count>MAX_CELLS{return Err("E_RESOURCE: CSV cell allocation limit".into());}
        for (i,cell) in row.iter().enumerate(){
            check(cancel)?;
            if i>0{append(&mut out,b",")?;}
            if cell.as_bytes().contains(&0){return Err("E_TYPE: NUL-containing CSV cell".into());}
            let quoted=cell.is_empty()||cell.bytes().any(|b|matches!(b,b','|b'"'|b'\n'|b'\r'));
            if quoted{append(&mut out,b"\"")?;}
            let mut start=0;
            for (at,b) in cell.bytes().enumerate(){
                if at%1024==0{check(cancel)?;}
                if b==b'"'{append(&mut out,&cell.as_bytes()[start..at])?;append(&mut out,b"\"\"")?;start=at+1;}
            }
            append(&mut out,&cell.as_bytes()[start..])?;
            if quoted{append(&mut out,b"\"")?;}
        }
        append(&mut out,b"\r\n")?;
    }
    check(cancel)?;Ok(out)
}
pub(super) fn invoke(q:&Value,op:&str,label:&str,raw:&[u8],hash:&str,cancel:&AtomicBool)->Result<Value,String>{
    let mut table=parse(raw,cancel)?;
    let mut changed=0usize;
    if op=="artifact.csv.edit"{
        let edits=q["edits"].as_array().filter(|v|!v.is_empty()&&v.len()<=MAX_CELLS).ok_or("E_TYPE: nonempty bounded CSV edits required")?;
        let mut touched=BTreeSet::new();
        for edit in edits{
            check(cancel)?;
            let obj=edit.as_object().filter(|m|m.len()==4).ok_or("E_TYPE: exact CSV cell edit required")?;
            let coordinate=|name:&str|->Result<usize,String>{obj.get(name).and_then(Value::as_u64).and_then(|n|usize::try_from(n).ok()).ok_or_else(||"E_TYPE: CSV cell coordinate".into())};
            let (r,c)=(coordinate("row")?,coordinate("column")?);
            if !touched.insert((r,c)){return Err("E_TYPE: duplicate CSV cell edit".into());}
            let before=obj.get("expected").and_then(Value::as_str).ok_or("E_TYPE: expected original cell required")?;
            let after=obj.get("text").and_then(Value::as_str).filter(|s|s.len()<=MAX_FILE_BYTES&&!s.as_bytes().contains(&0)).ok_or("E_TYPE: UTF-8 replacement cell required")?;
            let cell=table.rows.get_mut(r).and_then(|row|row.get_mut(c)).ok_or("E_TYPE: CSV cell outside source")?;
            if cell.as_str()!=before{return Err("E_INTEGRITY: CSV edit source cell changed".into());}
            if cell.as_str()!=after{*cell=after.to_owned();changed+=1;}
        }
    }else if op!="artifact.csv.decode"{return Err("E_UNSUPPORTED: CSV operation".into());}
    let columns=table.rows.iter().map(Vec::len).max().unwrap_or(0);
    let ragged=table.rows.iter().any(|row|row.len()!=columns);
    let mut result=json!({"schema":"asterion.control.csv-result/1","operation":op,
        "source":{"id":label,"attribution":"caller-supplied-label","sha256":hash,"format":"csv-utf8","integrity":"sha256-equal","authorityGranted":false},
        "rowCount":table.rows.len(),"columnCount":columns,"ragged":ragged,"bom":table.bom,"changedCells":changed,
        "cellsAreText":true,"executesFormulas":false,"complete":true});
    if op=="artifact.csv.decode"{result["rows"]=json!(table.rows);}
    else{
        let output=if changed==0{raw.to_vec()}else{encode(&table,cancel)?};
        // Check the actual emitted bytes reproduce exactly the intended cells.
        if parse(&output,cancel)?!=table{return Err("E_INTERNAL: CSV round-trip mismatch".into());}
        result["csvSha256"]=json!(super::png::sha256(&output));
        result["csv"]=json!(output);
    }
    check(cancel)?;Ok(result)
}

#[cfg(test)]
mod tests{
    use super::*;
    #[test]fn quoted_unicode_multiline_ragged_and_trailing_empty(){
        let raw="\u{feff}city,note,amount\r\nLyon,\"line 1\r\nline \"\"2\"\"\",001\r\n東京,\r\n";
        let live=AtomicBool::new(false);let t=parse(raw.as_bytes(),&live).unwrap();
        assert!(t.bom);assert_eq!(t.rows,vec![vec!["city","note","amount"],vec!["Lyon","line 1\r\nline \"2\"","001"],vec!["東京",""]]);
        assert_eq!(parse(&encode(&t,&live).unwrap(),&live).unwrap(),t);
    }
    #[test]fn invalid_inputs_and_cancellation(){
        let live=AtomicBool::new(false);
        for raw in [b"\"a".as_slice(),b"a\"b",b"\"a\" x",b"a\rb",b"x\0y",b"\xff"]{assert!(parse(raw,&live).is_err());}
        assert_eq!(parse(b"\n\n",&live).unwrap().rows,vec![vec![""],vec![""]]);
        assert_eq!(parse(b"a,",&live).unwrap().rows,vec![vec!["a",""]]);
        assert!(parse(b"a",&AtomicBool::new(true)).is_err());
    }
    #[test]fn exact_edit_roundtrip_and_source_refusal(){
        let raw=b"a,b\n01,2";let live=AtomicBool::new(false);
        let q=json!({"edits":[{"row":1,"column":1,"expected":"2","text":"three,\"quoted\""}]});
        let r=invoke(&q,"artifact.csv.edit","fixture",raw,&super::super::png::sha256(raw),&live).unwrap();
        let data=r["csv"].as_array().unwrap().iter().map(|n|n.as_u64().unwrap()as u8).collect::<Vec<_>>();
        assert_eq!(parse(&data,&live).unwrap().rows[1],vec!["01","three,\"quoted\""]);
        let stale=json!({"edits":[{"row":1,"column":1,"expected":"different","text":"x"}]});
        assert!(invoke(&stale,"artifact.csv.edit","fixture",raw,"unused",&live).is_err());
    }
}
