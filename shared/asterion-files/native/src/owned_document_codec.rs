//! Deterministic conventional WordprocessingML from actual authored text and
//! native document blocks. No installed office application, network service,
//! external model, generated template content or host filesystem is required.
//! Container/paragraph structure follows the existing conventional exporter
//! and https://learn.microsoft.com/en-us/office/open-xml/word/structure-of-a-wordprocessingml-document .
use super::*;

const NS:&str="http://schemas.openxmlformats.org/wordprocessingml/2006/main";
struct Paragraph<'a>{text:&'a str,style:String}
enum DocumentBlock<'a>{Paragraph(Paragraph<'a>),Table{headers:Vec<&'a str>,rows:Vec<Vec<&'a str>>},PageBreak}
fn bound(program:&Value,key:&str)->Result<u64>{program[key].as_u64().filter(|n|*n>0).ok_or_else(||format!("E_TYPE: explicit document {key}").into())}
fn xml_extent(text:&str,b:&mut Budget,c:&AtomicBool)->Result<u64>{
    b.charge(text.len()as u64,c)?;let mut total=0u64;
    for ch in text.chars(){let bytes=match ch{
        '&'=>5,'<'=>4,'>'=>4,'\r'=>5,'\t'=>44,'\n'=>43,
        '\u{20}'..='\u{D7FF}'|'\u{E000}'..='\u{FFFD}'|'\u{10000}'..='\u{10FFFF}'=>ch.len_utf8()as u64,
        _=>return Err("E_ENCODING: authored text contains a scalar not representable in XML 1.0".into()),
    };total=total.checked_add(bytes).ok_or("E_LIMIT: document XML extent")?;}Ok(total)
}
fn text(out:&mut String,value:&str){
    for ch in value.chars(){match ch{
        '&'=>out.push_str("&amp;"),'<'=>out.push_str("&lt;"),'>'=>out.push_str("&gt;"),'\r'=>out.push_str("&#13;"),
        '\t'=>out.push_str("</w:t><w:tab/><w:t xml:space=\"preserve\">"),
        '\n'=>out.push_str("</w:t><w:br/><w:t xml:space=\"preserve\">"),_=>out.push(ch),
    }}
}
fn paragraphs<'a>(input:&'a Value,program:&Value,b:&mut Budget,c:&AtomicBool)->Result<(Vec<DocumentBlock<'a>>,u64)>{
    let maximum=bound(program,"maximumTextBytes")?;let maximum_blocks=bound(program,"maximumParagraphs")?;
    let mut blocks=Vec::new();let mut input_bytes=0u64;let mut paragraph_count=0u64;let mut expanded=0u64;
    let mut account=|value:&'a str,overhead:u64,b:&mut Budget|->Result<()>{
        input_bytes=input_bytes.checked_add(value.len()as u64).ok_or("E_LIMIT: authored document extent")?;
        paragraph_count=paragraph_count.checked_add(1).ok_or("E_LIMIT: authored paragraph extent")?;
        if input_bytes>maximum||paragraph_count>maximum_blocks{return Err("E_BUDGET: owned document content extent".into());}
        expanded=expanded.checked_add(xml_extent(value,b,c)?).and_then(|n|n.checked_add(overhead)).ok_or("E_LIMIT: authored paragraph markup")?;
        b.reserve(128)?;Ok(())
    };
    if let Some(value)=input.as_str(){
        for paragraph in value.split('\n'){account(paragraph,160,b)?;blocks.push(DocumentBlock::Paragraph(Paragraph{text:paragraph,style:"Normal".into()}));}
    }else{
        if input["schema"]!="asterion.document/1"{return Err("E_TYPE: actual authored text or native document blocks".into());}
        let source_blocks=input["blocks"].as_array().filter(|v|!v.is_empty()).ok_or("E_TYPE: actual native document blocks")?;
        for block in source_blocks{
            match block["kind"].as_str(){
                Some("table")=>{
                    let headers=block["headers"].as_array().filter(|v|!v.is_empty()).ok_or("E_TYPE: native table headers")?;
                    let rows=block["rows"].as_array().ok_or("E_TYPE: native table rows")?;
                    // Table geometry is derived from actual column count,
                    // header and row data. No arbitrary cell or row ceiling
                    // beyond the explicit native content/storage grant.
                    let mut head=Vec::new();for cell in headers{let value=cell.as_str().ok_or("E_TYPE: authored native table header")?;account(value,256,b)?;head.push(value);}
                    let mut body=Vec::new();for row in rows{let row=row.as_array().filter(|v|v.len()==head.len()).ok_or("E_TYPE: native table row width")?;let mut cells=Vec::new();
                        for cell in row{let value=cell.as_str().ok_or("E_TYPE: authored native table cell")?;account(value,256,b)?;cells.push(value);}body.push(cells);
                    }
                    // Account fixed table markup and every row wrapper.
                    account("",2048u64.saturating_add((body.len()as u64+1).saturating_mul(64)),b)?;
                    blocks.push(DocumentBlock::Table{headers:head,rows:body});
                },
                Some("page-break")=>{account("",160,b)?;blocks.push(DocumentBlock::PageBreak);},
                kind=>{
                    let value=block["text"].as_str().ok_or("E_TYPE: authored native block text")?;
                    let style=match kind{
                        Some("paragraph")=>"Normal".to_owned(),Some("quote")=>"Quote".to_owned(),Some("code")=>"Code".to_owned(),
                        Some("title")=>"Title".to_owned(),Some("subtitle")=>"Subtitle".to_owned(),Some("caption")=>"Caption".to_owned(),
                        Some("heading")=>{let level=block["level"].as_u64().filter(|n|(1..=9).contains(n)).ok_or("E_TYPE: authored heading level")?;format!("Heading{level}")},
                        _=>return Err("E_UNSUPPORTED: declared native document block kind".into()),
                    };account(value,160,b)?;blocks.push(DocumentBlock::Paragraph(Paragraph{text:value,style}));
                }
            }
        }
    }
    Ok((blocks,expanded))
}
fn render_paragraph(out:&mut String,p:&Paragraph<'_>,b:&mut Budget,c:&AtomicBool)->Result<()>{
    b.charge(p.text.len()as u64+1,c)?;
    out.push_str("<w:p><w:pPr><w:pStyle w:val=\"");out.push_str(&p.style);
    out.push_str("\"/></w:pPr><w:r><w:t xml:space=\"preserve\">");text(out,p.text);out.push_str("</w:t></w:r></w:p>");Ok(())
}
fn render_table(out:&mut String,headers:&[&str],rows:&[Vec<&str>],b:&mut Budget,c:&AtomicBool)->Result<()>{
    out.push_str("<w:tbl><w:tblPr><w:tblW w:w=\"5000\" w:type=\"pct\"/><w:tblLayout w:type=\"autofit\"/><w:tblBorders><w:top w:val=\"single\" w:sz=\"4\" w:color=\"CED6E2\"/><w:left w:val=\"single\" w:sz=\"4\" w:color=\"CED6E2\"/><w:bottom w:val=\"single\" w:sz=\"4\" w:color=\"CED6E2\"/><w:right w:val=\"single\" w:sz=\"4\" w:color=\"CED6E2\"/><w:insideH w:val=\"single\" w:sz=\"4\" w:color=\"CED6E2\"/><w:insideV w:val=\"single\" w:sz=\"4\" w:color=\"CED6E2\"/></w:tblBorders></w:tblPr>");
    for (i,row)in std::iter::once(headers).chain(rows.iter().map(Vec::as_slice)).enumerate(){
        out.push_str("<w:tr>");if i==0{out.push_str("<w:trPr><w:tblHeader/></w:trPr>");}
        for cell in row{
            b.charge(cell.len()as u64+1,c)?;out.push_str("<w:tc><w:tcPr>");
            if i==0{out.push_str("<w:shd w:fill=\"233D5B\"/>");}else if i%2==0{out.push_str("<w:shd w:fill=\"F3F6FA\"/>");}
            out.push_str("</w:tcPr><w:p><w:r>");
            if i==0{out.push_str("<w:rPr><w:b/><w:color w:val=\"FFFFFF\"/></w:rPr>");}
            out.push_str("<w:t xml:space=\"preserve\">");text(out,cell);out.push_str("</w:t></w:r></w:p></w:tc>");
        }out.push_str("</w:tr>");
    }out.push_str("</w:tbl>");Ok(())
}
fn styles()->String{
    let mut value=format!("<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?><w:styles xmlns:w=\"{NS}\"><w:style w:type=\"paragraph\" w:default=\"1\" w:styleId=\"Normal\"><w:name w:val=\"Normal\"/></w:style><w:style w:type=\"paragraph\" w:styleId=\"Quote\"><w:name w:val=\"Quote\"/><w:basedOn w:val=\"Normal\"/><w:pPr><w:ind w:left=\"720\"/></w:pPr></w:style><w:style w:type=\"paragraph\" w:styleId=\"Code\"><w:name w:val=\"Code\"/><w:basedOn w:val=\"Normal\"/><w:rPr><w:rFonts w:ascii=\"monospace\" w:hAnsi=\"monospace\"/></w:rPr></w:style>");
    for level in 1..=9{value.push_str(&format!("<w:style w:type=\"paragraph\" w:styleId=\"Heading{level}\"><w:name w:val=\"heading {level}\"/><w:basedOn w:val=\"Normal\"/><w:next w:val=\"Normal\"/><w:qFormat/><w:pPr><w:keepNext/><w:outlineLvl w:val=\"{}\"/></w:pPr><w:rPr><w:b/></w:rPr></w:style>",level-1));}
    for (id,size,color,bold) in [("Title",52,"233D5B",true),("Subtitle",26,"65758B",false),("Caption",19,"65758B",false)]{
        value.push_str(&format!("<w:style w:type=\"paragraph\" w:styleId=\"{id}\"><w:name w:val=\"{id}\"/><w:basedOn w:val=\"Normal\"/><w:pPr><w:keepNext/><w:spacing w:after=\"160\"/></w:pPr><w:rPr><w:sz w:val=\"{size}\"/><w:color w:val=\"{color}\"/>{}</w:rPr></w:style>",if bold{"<w:b/>"}else{""}));
    }
    value.push_str("</w:styles>");value
}
pub(super) fn encode(program:&Value,input:&Value,b:&mut Budget,c:&AtomicBool)->Result<Vec<u8>>{
    let start=b.live_bytes;
    let result=(||->Result<Vec<u8>>{
        let(paragraphs,expanded)=paragraphs(input,program,b,c)?;
        let xml_limit=expanded.checked_add(16384).ok_or("E_LIMIT: document package extent")?;
        let maximum=bound(program,"maximumOutputBytes")?;
        if xml_limit>maximum{return Err("E_BUDGET: conventional document package exceeds the owned output profile".into());}
        // One XML buffer, one package buffer and conservative Vec growth. The
        // enclosing kernel separately accounts the actual returned byte value.
        b.reserve(xml_limit.checked_mul(4).ok_or("E_LIMIT: document serialization workspace")?)?;
        let mut document=String::with_capacity(usize::try_from(xml_limit)?);
        document.push_str(&format!("<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?><w:document xmlns:w=\"{NS}\"><w:body>"));
        for block in &paragraphs{match block{
            DocumentBlock::Paragraph(p)=>render_paragraph(&mut document,p,b,c)?,
            DocumentBlock::Table{headers,rows}=>render_table(&mut document,headers,rows,b,c)?,
            DocumentBlock::PageBreak=>{b.charge(1,c)?;document.push_str("<w:p><w:r><w:br w:type=\"page\"/></w:r></w:p>");}
        }}
        document.push_str("<w:sectPr/></w:body></w:document>");
        let content_types="<?xml version=\"1.0\" encoding=\"UTF-8\"?><Types xmlns=\"http://schemas.openxmlformats.org/package/2006/content-types\"><Default Extension=\"rels\" ContentType=\"application/vnd.openxmlformats-package.relationships+xml\"/><Default Extension=\"xml\" ContentType=\"application/xml\"/><Override PartName=\"/word/document.xml\" ContentType=\"application/vnd.openxmlformats-officedocument.wordprocessingml.document.main+xml\"/><Override PartName=\"/word/styles.xml\" ContentType=\"application/vnd.openxmlformats-officedocument.wordprocessingml.styles+xml\"/></Types>";
        let relationships="<?xml version=\"1.0\" encoding=\"UTF-8\"?><Relationships xmlns=\"http://schemas.openxmlformats.org/package/2006/relationships\"><Relationship Id=\"rId1\" Type=\"http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument\" Target=\"word/document.xml\"/></Relationships>";
        let style_relationship="<?xml version=\"1.0\" encoding=\"UTF-8\"?><Relationships xmlns=\"http://schemas.openxmlformats.org/package/2006/relationships\"><Relationship Id=\"rId1\" Type=\"http://schemas.openxmlformats.org/officeDocument/2006/relationships/styles\" Target=\"styles.xml\"/></Relationships>";
        let styles=styles();
        let mut archive=zip::ZipWriter::new(Cursor::new(Vec::with_capacity(usize::try_from(xml_limit)?)));
        let options=zip::write::SimpleFileOptions::default().compression_method(zip::CompressionMethod::Stored)
            .last_modified_time(zip::DateTime::default()).unix_permissions(0o644);
        for(name,body)in [("[Content_Types].xml",content_types),("_rels/.rels",relationships),("word/document.xml",document.as_str()),
            ("word/_rels/document.xml.rels",style_relationship),("word/styles.xml",styles.as_str())]{
            // Stored ZIP CRC and copies are bounded actual codec work.
            b.charge((body.len()as u64).checked_mul(12).ok_or("E_LIMIT: document package work")?,c)?;
            archive.start_file(name,options)?;archive.write_all(body.as_bytes())?;
        }
        let bytes=archive.finish()?.into_inner();
        if bytes.len()as u64>xml_limit||bytes.len()as u64>maximum{return Err("E_BUDGET: actual conventional document output extent".into());}Ok(bytes)
    })();b.release(b.live_bytes.saturating_sub(start));result
}

pub(super) const DOCX_MIME:&str="application/vnd.openxmlformats-officedocument.wordprocessingml.document";
const STRICT_NS:&str="http://purl.oclc.org/ooxml/wordprocessingml/main";

fn little16(bytes:&[u8],offset:usize)->Result<u16>{
    let value=bytes.get(offset..offset.checked_add(2).ok_or("E_LIMIT: document directory offset")?)
        .ok_or("E_TRUNCATED: document directory")?;
    Ok(u16::from_le_bytes(value.try_into()?))
}
fn little32(bytes:&[u8],offset:usize)->Result<u32>{
    let value=bytes.get(offset..offset.checked_add(4).ok_or("E_LIMIT: document directory offset")?)
        .ok_or("E_TRUNCATED: document directory")?;
    Ok(u32::from_le_bytes(value.try_into()?))
}

// Validate the real central-directory extent and the exact single main
// document identity before initializing the ZIP reader. No relationships,
// local paths or filenames emitted by author content are ever resolved.
fn document_directory(bytes:&[u8],maximum:u64,b:&mut Budget,c:&AtomicBool)->Result<u64>{
    let last=bytes.len().checked_sub(22).ok_or("E_TRUNCATED: DOCX archive end")?;
    let first=last.saturating_sub(65535);
    b.charge(u64::try_from(last-first+1)?,c)?;
    let end=(first..=last).rev().find(|&i|bytes[i..].starts_with(b"PK\x05\x06")&&
        little16(bytes,i+20).is_ok_and(|comment|i+22+usize::from(comment)==bytes.len()))
        .ok_or("E_TRUNCATED: exact DOCX archive end")?;
    let count=usize::from(little16(bytes,end+10)?);
    let extent=usize::try_from(little32(bytes,end+12)?)?;
    let start=usize::try_from(little32(bytes,end+16)?)?;
    if little16(bytes,end+4)?!=0||little16(bytes,end+6)?!=0||usize::from(little16(bytes,end+8)?)!=count||
        count==0||count>=usize::from(u16::MAX)||start.checked_add(extent)!=Some(end){
        return Err("E_UNSUPPORTED: bounded single-container DOCX directory required".into());
    }
    b.reserve(u64::try_from(extent)?.checked_mul(4).and_then(|n|n.checked_add((count as u64)*768))
        .ok_or("E_LIMIT: actual DOCX index residency")?)?;
    let mut at=start;let mut main=None;
    for _ in 0..count{
        b.charge(1,c)?;
        let header=at.checked_add(46).filter(|n|*n<=end).ok_or("E_TRUNCATED: DOCX member index")?;
        if !bytes[at..header].starts_with(b"PK\x01\x02"){return Err("E_INTEGRITY: DOCX member index signature".into());}
        let name_end=header.checked_add(usize::from(little16(bytes,at+28)?)).filter(|n|*n<=end).ok_or("E_TRUNCATED: DOCX member name")?;
        let name=&bytes[header..name_end];b.charge(u64::try_from(name.len())?+1,c)?;
        if name.rsplit(|x|*x==b'/').next().is_some_and(|x|x.eq_ignore_ascii_case(b"vbaproject.bin")||x.eq_ignore_ascii_case(b"vbaData.xml")){
            return Err("E_PERMISSION: macro-bearing packages are not document evidence".into());
        }
        if name==b"word/document.xml"{
            let size=u64::from(little32(bytes,at+24)?);
            if size==0||size>maximum||size==u64::from(u32::MAX)||
                little16(bytes,at+8)?&1!=0||!matches!(little16(bytes,at+10)?,0|8)||main.replace(size).is_some(){
                return Err("E_EVIDENCE: exact single bounded, unencrypted DOCX main body required".into());
            }
        }
        at=name_end.checked_add(usize::from(little16(bytes,at+30)?)).and_then(|n|n.checked_add(usize::from(little16(bytes,at+32).ok()?)))
            .filter(|n|*n<=end).ok_or("E_TRUNCATED: DOCX member metadata")?;
    }
    if at!=end{return Err("E_INTEGRITY: actual DOCX directory count".into());}
    main.ok_or_else(||"E_EVIDENCE: actual DOCX main document part is absent".into())
}

fn qname(s:&str)->bool{
    let mut parts=s.split(':');
    let valid=|p:&str|p.bytes().next().is_some_and(|c|c.is_ascii_alphabetic()||c==b'_')&&
        p.bytes().all(|c|c.is_ascii_alphanumeric()||matches!(c,b'_'|b'.'|b'-'));
    parts.next().is_some_and(valid)&&parts.next().is_none_or(valid)&&parts.next().is_none()
}
fn word_text(text:&str,out:&mut String)->Result<()>{
    let mut rest=text;
    while let Some(at)=rest.find('&'){
        out.push_str(&rest[..at]);
        let encoded=&rest[at+1..];
        let end=encoded.find(';').filter(|n|*n<=12).ok_or("E_ENCODING: bounded DOCX XML entity reference")?;
        let entity=&encoded[..end];
        let ch=match entity{
            "amp"=>'&',"lt"=>'<',"gt"=>'>',"quot"=>'"',"apos"=>'\'',
            value=>{
                let number=if let Some(hex)=value.strip_prefix("#x"){u32::from_str_radix(hex,16).ok()}
                    else{value.strip_prefix('#').and_then(|s|s.parse::<u32>().ok())};
                number.and_then(char::from_u32).filter(|c|matches!(*c,
                    '\t'|'\n'|'\r'|'\u{20}'..='\u{D7FF}'|'\u{E000}'..='\u{FFFD}'|'\u{10000}'..='\u{10FFFF}'))
                    .ok_or("E_PERMISSION: only literal XML 1.0 document entities are admitted")?
            },
        };
        out.push(ch);rest=&encoded[end+1..];
    }
    out.push_str(rest);Ok(())
}
fn tag_end(bytes:&[u8],at:usize)->Result<usize>{
    let mut quote=0;
    for (offset,byte) in bytes[at..].iter().copied().enumerate(){
        if quote!=0{if byte==quote{quote=0;}}
        else if byte==b'>'{return Ok(at+offset);}
        else if matches!(byte,b'\''|b'"'){quote=byte;}
        else if byte==b'<'{return Err("E_ENCODING: nested DOCX XML tag start".into());}
    }
    Err("E_TRUNCATED: DOCX XML tag".into())
}
fn xml_attributes<'a>(mut text:&'a str,mut visit:impl FnMut(&'a str,&'a str)->Result<()>)->Result<()>{
    text=text.trim_start();
    while !text.is_empty(){
        let equal=text.find('=').ok_or("E_ENCODING: DOCX XML attribute assignment")?;
        let key=text[..equal].trim_end();
        if !qname(key){return Err("E_ENCODING: DOCX XML attribute name".into());}
        let value=text[equal+1..].trim_start();
        let quote=value.as_bytes().first().copied().filter(|ch|matches!(*ch,b'\''|b'"')).ok_or("E_ENCODING: quoted DOCX XML attribute")?;
        let end=value[1..].find(char::from(quote)).ok_or("E_TRUNCATED: DOCX XML attribute")?+1;
        if value[1..end].contains('<'){return Err("E_ENCODING: invalid DOCX XML attribute text".into());}
        visit(key,&value[1..end])?;
        text=&value[end+1..];
        if !text.is_empty()&&!text.as_bytes()[0].is_ascii_whitespace(){return Err("E_ENCODING: separated DOCX XML attributes".into());}
        text=text.trim_start();
    }
    Ok(())
}

struct WordTag<'a>{name:&'a str,word:&'a str,body:bool,suppressed:bool,xml_start:usize,text_start:usize}
struct WordTable{ordinal:u64,parent:Option<u64>,start:usize,rows:Vec<Value>,cells:Vec<Value>,row_start:usize,header:bool,ambiguous_geometry:bool}
fn main_body_projection(xml:&str,b:&mut Budget,c:&AtomicBool)->Result<(String,u64,u64,Vec<Value>)>{
    b.charge(u64::try_from(xml.len())?.checked_mul(5).ok_or("E_LIMIT: DOCX XML scan")?,c)?;
    if xml.chars().any(|c|!matches!(c,'\t'|'\n'|'\r'|'\u{20}'..='\u{D7FF}'|'\u{E000}'..='\u{FFFD}'|'\u{10000}'..='\u{10FFFF}')){
        return Err("E_ENCODING: invalid DOCX XML 1.0 character".into());
    }
    let bom=if xml.starts_with('\u{feff}'){3}else{0};let xml=xml.strip_prefix('\u{feff}').unwrap_or(xml);
    let bytes=xml.as_bytes();let mut at=0;let mut out=String::new();
    let mut stack:Vec<WordTag<'_>>=Vec::new();let mut prefix=None;let mut namespace=None;
    let(mut paragraphs,mut omitted,mut body_count)=(0u64,0u64,0u64);let mut tables=Vec::<WordTable>::new();let mut structured=Vec::new();let mut next_table=0u64;
    while at<bytes.len(){
        b.charge(1,c)?;
        if bytes[at]!=b'<'{
            let next=xml[at..].find('<').map_or(bytes.len(),|i|at+i);
            let text=&xml[at..next];
            if stack.last().is_some_and(|node|node.body&&!node.suppressed&&node.word=="t"){
                word_text(text,&mut out)?;
            }else if stack.is_empty()&&!text.trim().is_empty(){return Err("E_ENCODING: content outside the document root".into());}
            at=next;continue;
        }
        if xml[at..].starts_with("<!--"){
            at=xml[at+4..].find("-->").ok_or("E_TRUNCATED: DOCX XML comment")?+at+7;continue;
        }
        if at==0&&xml.starts_with("<?xml "){
            at=xml.find("?>").ok_or("E_TRUNCATED: DOCX XML declaration")?+2;continue;
        }
        if xml[at..].starts_with("<!")||xml[at..].starts_with("<?"){
            return Err("E_PERMISSION: DOCX XML declarations, DTDs and external entity resolution are forbidden".into());
        }
        let xml_start=at+bom;let end=tag_end(bytes,at+1)?;let tag=&xml[at+1..end];at=end+1;
        if let Some(close)=tag.strip_prefix('/'){
            let node=stack.pop().ok_or("E_ENCODING: unexpected DOCX XML close")?;
            if close.trim_end()!=node.name{return Err("E_ENCODING: unbalanced DOCX XML document".into());}
            if node.body&&!node.suppressed{match node.word{
                "tc"=>if let Some(table)=tables.last_mut(){b.reserve(256)?;table.cells.push(json!({"projectedTextSpan":[node.text_start,out.len()],"originalDocumentXmlByteSpan":[node.xml_start,at+bom]}));},
                "tr"=>if let Some(table)=tables.last_mut(){b.reserve(256)?;table.rows.push(json!({"cells":std::mem::take(&mut table.cells),"originalDocumentXmlByteSpan":[table.row_start,at+bom],"declaredRepeatedHeader":table.header}));table.header=false;},
                "tbl"=>if let Some(table)=tables.pop(){b.reserve(256)?;structured.push(json!({"tableOrdinal":table.ordinal,"parentTableOrdinal":table.parent,"sourceDocumentXmlByteSpan":[table.start,at+bom],"observedRows":table.rows,"mergedOrComplexGridGeometryUnresolved":table.ambiguous_geometry,"tableDataNotInferred":true}));},
                _=>{}
            }}continue;
        }
        if stack.last().is_some_and(|node|node.word=="t"){return Err("E_ENCODING: nested tag inside DOCX literal text".into());}
        let tag=tag.trim_end();let empty=tag.ends_with('/');
        let tag=if empty{tag[..tag.len()-1].trim_end()}else{tag};
        let split=tag.find(char::is_whitespace).unwrap_or(tag.len());let name=&tag[..split];
        if !qname(name){return Err("E_ENCODING: DOCX XML element name".into());}
        let (p,local)=name.split_once(':').unwrap_or(("",name));
        if stack.is_empty(){
            if prefix.is_some()||empty||local!="document"{return Err("E_TYPE: exact WordprocessingML main document root".into());}
            let key=if p.is_empty(){"xmlns".to_owned()}else{format!("xmlns:{p}")};
            let mut found=None;
            xml_attributes(&tag[split..],|attr,value|{
                if attr==key{
                    if found.replace(value).is_some(){return Err("E_ENCODING: duplicate DOCX namespace declaration".into());}
                }else if (attr=="xmlns"||attr.starts_with("xmlns:"))&&(value==NS||value==STRICT_NS){
                    return Err("E_UNSUPPORTED: multiple DOCX primary WordprocessingML prefixes".into());
                }
                Ok(())
            })?;
            namespace=found.filter(|value|*value==NS||*value==STRICT_NS);
            if namespace.is_none(){return Err("E_TYPE: actual WordprocessingML namespace".into());}
            prefix=Some(p);
        }else{
            let primary=prefix.ok_or("E_TYPE: actual DOCX primary namespace")?;
            xml_attributes(&tag[split..],|attr,value|{
                let binding=if attr=="xmlns"{Some("")}else{attr.strip_prefix("xmlns:")};
                if let Some(bound)=binding{
                    if (bound==primary&&Some(value)!=namespace)||(bound!=primary&&Some(value)==namespace){
                        return Err("E_UNSUPPORTED: DOCX source reassigns its primary WordprocessingML namespace".into());
                    }
                }
                Ok(())
            })?;
        }
        let word=if prefix==Some(p){local}else{""};
        let body=if stack.len()==1&&word=="body"{body_count+=1;true}
            else{stack.last().is_some_and(|parent|parent.body)};
        let omit=body&&(matches!(word,"del"|"moveFrom"|"drawing"|"pict"|"object"|"altChunk"|"instrText"|"footnoteReference"|"endnoteReference"|"commentReference")||
            matches!(local,"AlternateContent"|"oMath"|"oMathPara"));
        if omit{omitted+=1;}
        let suppressed=omit||stack.last().is_some_and(|node|node.suppressed);
        if body&&!suppressed{
            match word{
                "tbl"=>{let parent=tables.last().map(|t|t.ordinal);if let Some(parent)=tables.last_mut(){parent.ambiguous_geometry=true;}b.reserve(256)?;next_table+=1;tables.push(WordTable{ordinal:next_table,parent,start:xml_start,rows:Vec::new(),cells:Vec::new(),row_start:0,header:false,ambiguous_geometry:false});},
                "tr"=>if let Some(table)=tables.last_mut(){table.row_start=xml_start;table.header=false;},
                "tblHeader"=>if let Some(table)=tables.last_mut(){table.header=true;},
                "gridSpan"|"vMerge"|"hMerge"=>if let Some(table)=tables.last_mut(){table.ambiguous_geometry=true;},
                _=>{}
            }
            if word=="p"{if paragraphs>0{out.push('\n');}paragraphs+=1;}
            else if matches!(word,"tab"|"br"|"cr"|"t")&&stack.iter().any(|parent|parent.word=="p"&&parent.body){
                if word=="tab"{out.push('\t');}
                else if matches!(word,"br"|"cr"){out.push('\n');}
            }else if word=="t"{return Err("E_ENCODING: DOCX text lacks an actual body paragraph".into());}
        }
        if empty&&body&&!suppressed{match word{
            "tc"=>if let Some(table)=tables.last_mut(){b.reserve(256)?;table.cells.push(json!({"projectedTextSpan":[out.len(),out.len()],"originalDocumentXmlByteSpan":[xml_start,at+bom]}));},
            "tr"=>if let Some(table)=tables.last_mut(){b.reserve(256)?;table.rows.push(json!({"cells":[],"originalDocumentXmlByteSpan":[xml_start,at+bom],"declaredRepeatedHeader":table.header}));table.header=false;},
            "tbl"=>if let Some(table)=tables.pop(){b.reserve(256)?;structured.push(json!({"tableOrdinal":table.ordinal,"parentTableOrdinal":table.parent,"sourceDocumentXmlByteSpan":[table.start,at+bom],"observedRows":[],"mergedOrComplexGridGeometryUnresolved":false,"tableDataNotInferred":true}));},
            _=>{}
        }}
        if !empty{
            if (stack.len()as u64).saturating_mul(128)>b.max_bytes.saturating_sub(b.live_bytes){return Err("E_RESOURCE_EXHAUSTED: DOCX XML nesting".into());}
            stack.push(WordTag{name,word,body,suppressed,xml_start,text_start:out.len()});
        }
    }
    if !stack.is_empty()||!tables.is_empty()||body_count!=1||paragraphs==0||out.is_empty(){
        return Err("E_EVIDENCE: no complete supported DOCX main-body text surface".into());
    }
    structured.sort_by_key(|r|r["tableOrdinal"].as_u64().unwrap_or(0));Ok((out,paragraphs,omitted,structured))
}
#[cfg(test)]fn main_body_text(xml:&str,b:&mut Budget,c:&AtomicBool)->Result<(String,u64,u64)>{let(text,paragraphs,omitted,_)=main_body_projection(xml,b,c)?;Ok((text,paragraphs,omitted))}


pub(super) fn decode_main_text(program:&Value,bytes:&[u8],b:&mut Budget,c:&AtomicBool)->Result<Value>{
    b.with_live_scope(|b|{
        let maximum=program["maximumDocumentXmlBytes"].as_u64().unwrap_or(b.max_bytes/16).min(b.max_bytes/16);
        let extent=document_directory(bytes,maximum,b,c)?;
        // Incoming archive, document XML, derived text and parser stack are
        // all bounded. Count actual inflated bytes even on bad input.
        b.reserve(extent.checked_mul(4).and_then(|n|n.checked_add(65536)).ok_or("E_LIMIT: actual DOCX text workspace")?)?;
        let mut archive=zip::ZipArchive::new(Cursor::new(bytes))?;
        let mut part=archive.by_name("word/document.xml")?;
        if part.size()!=extent{return Err("E_INTEGRITY: DOCX body extent differs from authenticated directory".into());}
        let mut xml=Vec::new();xml.try_reserve_exact(usize::try_from(extent)?)?;
        let mut chunk=[0u8;8192];
        loop{
            b.charge(1,c)?;
            let n=std::io::Read::read(&mut part,&mut chunk)?;
            if n==0{break;}
            b.charge(u64::try_from(n)?.checked_mul(16).ok_or("E_LIMIT: DOCX inflate work")?,c)?;
            if xml.len().checked_add(n).is_none_or(|size|size as u64>extent){
                return Err("E_INTEGRITY: inflated DOCX body exceeds its declared extent".into());
            }
            xml.extend_from_slice(&chunk[..n]);
        }
        if xml.len()as u64!=extent{return Err("E_TRUNCATED: actual DOCX body bytes".into());}
        let (text,paragraphs,omitted,tables)=main_body_projection(std::str::from_utf8(&xml)?,b,c)?;
        b.charge(u64::try_from(bytes.len())?.checked_add(extent).ok_or("E_LIMIT: exact DOCX evidence digests")?,c)?;
        Ok(json!({"text":text,"sourceSha256":format!("{:x}",Sha256::digest(bytes)),
            "native":{"sourceFormat":"docx","documentCoverage":{"projectedPart":"word/document.xml",
                "projectedPartSha256":format!("{:x}",Sha256::digest(&xml)),"scope":"main-body-supported-literal-text",
                "bodyParagraphs":paragraphs,"omittedBodyNodes":omitted,"actualStructuredTableProjections":tables,"tableTextCoordinate":"exact-byte-span-in-main-body-text-projection","selectedProjectionFullyObserved":true,
                "originalPackageFullyInterpreted":false,
                "relationshipPartsFollowed":false,"claimsCanonicalTruth":false}}}))
    })
}

#[cfg(test)]
mod tests{
    use super::*;
    use std::io::Read;
    fn profile()->Value{json!({"maximumTextBytes":1<<20,"maximumParagraphs":65536,"maximumOutputBytes":4<<20})}
    fn xml(bytes:&[u8],name:&str)->Result<String>{let mut archive=zip::ZipArchive::new(Cursor::new(bytes))?;let mut text=String::new();archive.by_name(name)?.read_to_string(&mut text)?;Ok(text)}
    #[test]fn acquired_docx_preserves_raw_digest_and_separates_main_text_coverage()->Result<()>{
        let cancel=AtomicBool::new(false);let mut b=Budget::new(32<<20,100_000_000);
        let text="Owner & <scope>.\nActual tab:\tβ";
        let bytes=encode(&profile(),&json!(text),&mut b,&cancel)?;
        let decoded=decode_main_text(&profile(),&bytes,&mut b,&cancel)?;
        assert_eq!(decoded["text"],text);
        assert_eq!(decoded["sourceSha256"],format!("{:x}",Sha256::digest(&bytes)));
        assert_eq!(decoded["native"]["documentCoverage"]["projectedPart"],"word/document.xml");
        assert_eq!(decoded["native"]["documentCoverage"]["originalPackageFullyInterpreted"],false);
        assert!(decode_main_text(&json!({"maximumDocumentXmlBytes":8}),&bytes,&mut b,&cancel).is_err());
        assert_eq!(b.live_bytes,0);Ok(())
    }
    #[test]fn docx_projection_never_expands_custom_entities_or_offers_omitted_drawing_text()->Result<()>{
        let cancel=AtomicBool::new(false);let mut b=Budget::new(32<<20,1_000_000);
        assert!(main_body_text("<!DOCTYPE w:document [<!ENTITY leak SYSTEM 'file:///private'>]>",&mut b,&cancel).is_err());
        let xml=format!("<w:document xmlns:w=\"{NS}\"><w:body><w:p><w:r><w:t>real&#x20;text</w:t><w:drawing><w:t>nonbody drawing</w:t></w:drawing></w:r></w:p></w:body></w:document>");
        let (text,paragraphs,omitted)=main_body_text(&xml,&mut b,&cancel)?;
        assert_eq!((text.as_str(),paragraphs,omitted),("real text",1,1));
        assert!(main_body_text(&xml.replace("real&#x20;text","&unsupported;"),&mut b,&cancel).is_err());Ok(())
    }
    #[test]fn deterministic_real_document_package_preserves_unicode_whitespace_and_escape_boundaries()->Result<()>{
        let cancel=AtomicBool::new(false);let input=json!("日本語 & <voice>\n\n  \tα\rβ 🐉");let mut b=Budget::new(32<<20,100_000_000);
        let first=encode(&profile(),&input,&mut b,&cancel)?;let second=encode(&profile(),&input,&mut b,&cancel)?;assert_eq!(first,second);
        let document=xml(&first,"word/document.xml")?;assert!(document.contains("日本語 &amp; &lt;voice&gt;"));assert!(document.contains("<w:tab/>"));assert!(document.contains("α&#13;β 🐉"));assert_eq!(document.matches("<w:p>").count(),3);
        assert!(xml(&first,"[Content_Types].xml")?.contains("word/styles.xml"));assert_eq!(b.live_bytes,0);Ok(())
    }
    #[test]fn actual_heading_and_body_blocks_remain_editable_document_structure()->Result<()>{
        let input=json!({"schema":"asterion.document/1","blocks":[{"kind":"heading","level":2,"text":"Actual scene"},{"kind":"paragraph","text":"Authored\ncontent"}]});
        let cancel=AtomicBool::new(false);let mut b=Budget::new(32<<20,100_000_000);let bytes=encode(&profile(),&input,&mut b,&cancel)?;
        let document=xml(&bytes,"word/document.xml")?;assert!(document.contains("w:val=\"Heading2\""));assert!(document.contains("<w:br/>"));assert!(xml(&bytes,"word/styles.xml")?.contains("<w:outlineLvl w:val=\"1\"/>"));Ok(())
    }
    #[test]fn cancellation_unrepresentable_scalars_and_bounds_prevent_output()->Result<()>{
        let cancel=AtomicBool::new(false);let mut b=Budget::new(32<<20,100_000_000);
        assert!(encode(&profile(),&json!("illegal\u{1}"),&mut b,&cancel).is_err());assert_eq!(b.live_bytes,0);
        let mut p=profile();p["maximumParagraphs"]=json!(1);assert!(encode(&p,&json!("a\nb"),&mut b,&cancel).is_err());assert_eq!(b.live_bytes,0);
        let stop=AtomicBool::new(true);assert!(encode(&profile(),&json!("actual text"),&mut b,&stop).is_err());Ok(())
    }
}
