//! Exact selected PDF text transport. The host frames each observed page by
//! UTF-8 byte extent, so source text resembling a page marker stays within
//! the original page. Legacy reviewed source text remains readable.
use std::collections::BTreeSet;
const FRAMED_HEADER:&str="Original embedded PDF text-layer observations; page-framed UTF-8/2; ";
pub(super) const MAX_FRAMED_BYTES:usize=2<<20;

#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub(crate) struct PageFrame{pub page:u64,pub start:usize,pub end:usize}

/// Distinguish the new exact format from legacy projection text. A declared
/// frame is invalid if any byte extent, page identity or UTF-8 boundary differs.
pub(super) fn framed_pages(text:&str)->Result<Option<Vec<PageFrame>>,String>{
    let Some((first,rest))=text.split_once('\n')else{return Ok(None)};
    let Some((second,body))=rest.split_once('\n')else{return Ok(None)};
    if !second.starts_with(FRAMED_HEADER){return Ok(None);}
    let invalid=||"E_EVIDENCE: exact original PDF text page framing differs".to_owned();
    if text.len()>MAX_FRAMED_BYTES||!first.starts_with("Original selected PDF SHA-256: "){return Err(invalid());}
    let mut at=text.len()-body.len();let mut frames=Vec::new();let mut seen=BTreeSet::new();
    while at<text.len(){
        let rest=text.get(at..).ok_or_else(invalid)?;let (marker,_)=rest.split_once('\n').ok_or_else(invalid)?;
        let marker=marker.strip_prefix("[Original PDF page ").and_then(|v|v.strip_suffix(']')).ok_or_else(invalid)?;
        let (page,rest)=marker.split_once("; rendered=").ok_or_else(invalid)?;
        let (rendered,bytes)=rest.split_once("; bytes=").ok_or_else(invalid)?;
        let page=page.parse::<u64>().ok().filter(|n|*n>0).ok_or_else(invalid)?;
        let extent=bytes.parse::<usize>().ok().filter(|n|*n>0).ok_or_else(invalid)?;
        if !matches!(rendered,"true"|"false")||!seen.insert(page){return Err(invalid());}
        let marker_len=text[at..].find('\n').ok_or_else(invalid)?;
        let start=at.checked_add(marker_len+1).ok_or_else(invalid)?;
        let end=start.checked_add(extent).ok_or_else(invalid)?;
        if !text.get(start..end).is_some_and(|p|p.ends_with('\n')){return Err(invalid());}
        frames.push(PageFrame{page,start,end});at=end;
    }
    if frames.is_empty(){return Err(invalid());}Ok(Some(frames))
}

/// Exact original source line spans and original physical page addresses.
/// Legacy markers are preserved for old retained projections; new projections
/// can never change their page attribution from payload text.
pub(crate) fn page_lines(text:&str)->Vec<(usize,usize,u64)>{
    match framed_pages(text){
        Ok(Some(frames))=>{let mut result=Vec::new();for frame in frames{let mut at=frame.start;
            for raw in text[frame.start..frame.end].split_inclusive('\n'){let start=at;at+=raw.len();let line=raw.trim_end_matches('\n');result.push((start,start+line.len(),frame.page));}}
            result},
        Err(_)=>Vec::new(),
        Ok(None)=>{let mut result=Vec::new();let mut at=0;let mut page=None;for raw in text.split_inclusive('\n'){
            let start=at;at+=raw.len();let line=raw.trim_end_matches('\n');
            if let Some(marker)=line.strip_prefix("[Original PDF page "){page=marker.split(';').next().and_then(|n|n.parse::<u64>().ok());continue;}
            if let Some(page)=page{result.push((start,start+line.len(),page));}}result}
    }
}
