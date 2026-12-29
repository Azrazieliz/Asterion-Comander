use super::Table;use serde_json::Value;use std::io::{Cursor,Write};use std::collections::BTreeSet;use std::sync::atomic::AtomicBool;
type Parts=Vec<(String,String)>;
const CT:&str="http://schemas.openxmlformats.org/package/2006/content-types";
const REL:&str="http://schemas.openxmlformats.org/package/2006/relationships";
const OFFICE:&str="http://schemas.openxmlformats.org/officeDocument/2006/relationships";
const SHEET:&str="http://schemas.openxmlformats.org/spreadsheetml/2006/main";
const P:&str="http://schemas.openxmlformats.org/presentationml/2006/main";
const A:&str="http://schemas.openxmlformats.org/drawingml/2006/main";
fn xml(s:&str)->String{s.chars().filter(|c|matches!(*c,'\t'|'\r'|'\n')||*c>=' '&&*c!='\u{fffe}'&&*c!='\u{ffff}').collect::<String>().replace('&',"&amp;").replace('<',"&lt;").replace('>',"&gt;").replace('"',"&quot;").replace('\'',"&apos;")}
fn part(parts:&mut Parts,name:impl Into<String>,body:String){parts.push((name.into(),format!(r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>{body}"#)));}
fn relationships(values:&[(String,String,String)])->String{let mut body=format!(r#"<Relationships xmlns="{REL}">"#);for(id,kind,target)in values{body.push_str(&format!(r#"<Relationship Id="{}" Type="{OFFICE}/{}" Target="{}"/>"#,xml(id),xml(kind),xml(target)));}body.push_str("</Relationships>");body}
fn content_types(values:&[(String,String)])->String{let mut r=format!(r#"<Types xmlns="{CT}"><Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/><Default Extension="xml" ContentType="application/xml"/>"#);for(path,mime)in values{r.push_str(&format!(r#"<Override PartName="/{}" ContentType="{}"/>"#,xml(path),xml(mime)));}r.push_str("</Types>");r}
fn cell_name(mut index:usize)->String{let mut out=String::new();index+=1;while index>0{index-=1;out.push((b'A'+(index%26)as u8)as char);index/=26;}out.chars().rev().collect()}
fn cell(value:&Value,col:usize,row:usize,style:usize)->String{let address=format!("{}{row}",cell_name(col));if value.is_null(){return format!(r#"<c r="{address}" s="{style}"/>"#);}if let Some(b)=value.as_bool(){return format!(r#"<c r="{address}" s="{style}" t="b"><v>{}</v></c>"#,u8::from(b));}if let Some(n)=value.as_number(){
 // Excel's numeric value precision is ~15 decimal digits. Preserve larger
 // integers or higher-precision decimals exactly as strings, not rounded.
 if n.to_string().chars().filter(|c|c.is_ascii_digit()).count()<=15{return format!(r#"<c r="{address}" s="{style}"><v>{n}</v></c>"#);}}
 let text=value.as_str().map(str::to_owned).unwrap_or_else(||value.to_string());
 format!(r#"<c r="{address}" s="{style}" t="inlineStr"><is><t xml:space="preserve">{}</t></is></c>"#,xml(&text))
}
fn sheet_name(raw:&str,used:&mut BTreeSet<String>)->String{let clean=raw.chars().map(|c|if "[]:*?/\\'".contains(c){' '}else{c}).collect::<String>();let base=if clean.trim().is_empty(){"Evidence".to_owned()}else{clean};for i in 0u64..{let suffix=if i==0{String::new()}else{format!(" {i}")};let max=31usize.saturating_sub(suffix.encode_utf16().count());let mut units=0;let mut s=String::new();for ch in base.chars(){if units+ch.len_utf16()>max{break;}units+=ch.len_utf16();s.push(ch);}s.push_str(&suffix);if used.insert(s.to_lowercase()){return s;}}unreachable!()}

pub(super) fn workbook(tables:&[Table])->Result<Parts,String>{
 let mut parts=vec![];let mut declarations=vec![("xl/workbook.xml".into(),"application/vnd.openxmlformats-officedocument.spreadsheetml.sheet.main+xml".into()),("xl/styles.xml".into(),"application/vnd.openxmlformats-officedocument.spreadsheetml.styles+xml".into())];
 let mut book=format!(r#"<workbook xmlns="{SHEET}" xmlns:r="{OFFICE}"><sheets>"#);let mut rels=vec![("rIdStyles".into(),"styles".into(),"styles.xml".into())];let mut names=BTreeSet::new();
 for(i,table)in tables.iter().enumerate(){let n=i+1;let name=sheet_name(&table.title,&mut names);let filename=format!("xl/worksheets/sheet{n}.xml");declarations.push((filename.clone(),"application/vnd.openxmlformats-officedocument.spreadsheetml.worksheet+xml".into()));rels.push((format!("rId{n}"),"worksheet".into(),format!("worksheets/sheet{n}.xml")));book.push_str(&format!(r#"<sheet name="{}" sheetId="{n}" r:id="rId{n}"/>"#,xml(&name)));
 let mut sheet=format!(r#"<worksheet xmlns="{SHEET}"><sheetViews><sheetView workbookViewId="0"><pane ySplit="1" topLeftCell="A2" activePane="bottomLeft" state="frozen"/></sheetView></sheetViews><cols>"#);
 for(c,header)in table.columns.iter().enumerate(){let observed=table.rows.iter().take(128).map(|row|row.get(c).map(|v|v.as_str().map(|s|s.chars().count()).unwrap_or_else(||v.to_string().len())).unwrap_or(0)).max().unwrap_or(0);let width=(header.len().max(observed)+2).clamp(12,72);sheet.push_str(&format!(r#"<col min="{}" max="{}" width="{width}" customWidth="1"/>"#,c+1,c+1));}
 sheet.push_str(r#"</cols><sheetData><row r="1">"#);for(c,h)in table.columns.iter().enumerate(){sheet.push_str(&cell(&Value::String(h.clone()),c,1,1));}sheet.push_str("</row>");
 for(r,row)in table.rows.iter().enumerate(){sheet.push_str(&format!(r#"<row r="{}">"#,r+2));for(c,v)in row.iter().enumerate(){sheet.push_str(&cell(v,c,r+2,0));}sheet.push_str("</row>");}
 sheet.push_str("</sheetData>");if !table.columns.is_empty(){sheet.push_str(&format!(r#"<autoFilter ref="A1:{}{}"/>"#,cell_name(table.columns.len()-1),table.rows.len()+1));}sheet.push_str("</worksheet>");part(&mut parts,filename,sheet);
 }book.push_str("</sheets></workbook>");part(&mut parts,"xl/workbook.xml",book);part(&mut parts,"xl/_rels/workbook.xml.rels",relationships(&rels));
 part(&mut parts,"xl/styles.xml",format!(r#"<styleSheet xmlns="{SHEET}"><fonts count="2"><font><sz val="11"/><name val="Calibri"/></font><font><b/><color rgb="FFFFFFFF"/><sz val="11"/><name val="Calibri"/></font></fonts><fills count="3"><fill><patternFill patternType="none"/></fill><fill><patternFill patternType="gray125"/></fill><fill><patternFill patternType="solid"><fgColor rgb="FF234A80"/><bgColor indexed="64"/></patternFill></fill></fills><borders count="1"><border><left/><right/><top/><bottom/><diagonal/></border></borders><cellStyleXfs count="1"><xf numFmtId="0" fontId="0" fillId="0" borderId="0"/></cellStyleXfs><cellXfs count="2"><xf numFmtId="0" fontId="0" fillId="0" borderId="0" xfId="0"/><xf numFmtId="0" fontId="1" fillId="2" borderId="0" xfId="0" applyFont="1" applyFill="1"/></cellXfs><cellStyles count="1"><cellStyle name="Normal" xfId="0" builtinId="0"/></cellStyles></styleSheet>"#));
 part(&mut parts,"_rels/.rels",relationships(&[("rId1".into(),"officeDocument".into(),"xl/workbook.xml".into())]));part(&mut parts,"[Content_Types].xml",content_types(&declarations));Ok(parts)
}
fn shape(id:usize,name:&str,x:i64,y:i64,w:i64,h:i64,fill:&str,text:&str,size:u32,color:&str)->String{
 format!(r#"<p:sp><p:nvSpPr><p:cNvPr id="{id}" name="{}"/><p:cNvSpPr txBox="1"/><p:nvPr/></p:nvSpPr><p:spPr><a:xfrm><a:off x="{x}" y="{y}"/><a:ext cx="{w}" cy="{h}"/></a:xfrm><a:prstGeom prst="rect"><a:avLst/></a:prstGeom>{}<a:ln><a:noFill/></a:ln></p:spPr><p:txBody><a:bodyPr wrap="square"/><a:lstStyle/><a:p><a:r><a:rPr lang="en-US" sz="{size}"><a:solidFill><a:srgbClr val="{color}"/></a:solidFill></a:rPr><a:t>{}</a:t></a:r><a:endParaRPr lang="en-US"/></a:p></p:txBody></p:sp>"#,xml(name),if fill.is_empty(){"<a:noFill/>".to_string()}else{format!(r#"<a:solidFill><a:srgbClr val="{fill}"/></a:solidFill>"#)},xml(text))
}
fn group()->&'static str{r#"<p:nvGrpSpPr><p:cNvPr id="1" name=""/><p:cNvGrpSpPr/><p:nvPr/></p:nvGrpSpPr><p:grpSpPr><a:xfrm><a:off x="0" y="0"/><a:ext cx="0" cy="0"/><a:chOff x="0" y="0"/><a:chExt cx="0" cy="0"/></a:xfrm></p:grpSpPr>"#}
fn slide(shapes:&str)->String{format!(r#"<p:sld xmlns:p="{P}" xmlns:a="{A}" xmlns:r="{OFFICE}"><p:cSld><p:bg><p:bgPr><a:solidFill><a:srgbClr val="F3F5FA"/></a:solidFill><a:effectLst/></p:bgPr></p:bg><p:spTree>{}{shapes}</p:spTree></p:cSld><p:clrMapOvr><a:masterClrMapping/></p:clrMapOvr></p:sld>"#,group())}
fn short(s:&str,max:usize)->String{s.chars().take(max).collect()}
fn text(v:&Value)->String{v.as_str().map(str::to_owned).unwrap_or_else(||if v.is_null(){String::new()}else{v.to_string()})}
fn table_slide(table:&Table)->String{
 let mut shapes=shape(2,"Editable title",350000,220000,11300000,650000,"",&short(&table.title,110),3000,"192D4A");
 shapes.push_str(&shape(3,"Exact evidence provenance",350000,970000,11300000,450000,"",&format!("Source identity: {} · {} rows · {} fields",table.provenance,table.rows.len(),table.columns.len()),1100,"536782"));
 // Select columns with actually populated content, excluding the redundant
 // receipt column. Numeric data is kept exact in the editable workbook.
 let cols=table.columns.iter().enumerate().filter(|(_,name)|name.as_str()!="sourceReceiptSha256").take(5).collect::<Vec<_>>();let widths=if cols.is_empty(){1}else{(11400000/cols.len())as i64};let mut id=4;
 for(j,(col,name))in cols.iter().enumerate(){let x=350000+j as i64*widths;shapes.push_str(&shape(id,"Editable field",x,1450000,widths-25000,520000,"234A80",&short(name,40),1300,"FFFFFF"));id+=1;
  for(i,row)in table.rows.iter().take(6).enumerate(){let value=row.get(*col).map(text).unwrap_or_default();shapes.push_str(&shape(id,"Editable observed cell",x,2010000+i as i64*610000,widths-25000,580000,"FFFFFF",&short(&value,95),1200,"192D4A"));id+=1;}
 }
 if table.rows.len()>6||table.columns.len()>5{shapes.push_str(&shape(id,"Coverage note",350000,6000000,11300000,350000,"","Preview only; all admitted exact fields and records are in the editable workbook.",1300,"536782"));}
 slide(&shapes)
}
fn chart_slide(table:&Table)->Option<String>{
 if table.rows.len()<2||table.rows.len()>8192{return None;}let label=table.columns.iter().enumerate().find(|(i,k)|!k.to_ascii_lowercase().contains("sha")&&table.rows.iter().take(8).all(|row|row.get(*i).and_then(Value::as_str).is_some_and(|s|s.len()<=80)))?.0;
 let numeric=table.columns.iter().enumerate().filter(|(i,k)|!k.to_ascii_lowercase().contains("sha")&&!k.ends_with("_ms")&&!k.ends_with("At")&&table.rows.iter().take(8).all(|row|row.get(*i).and_then(Value::as_f64).is_some_and(|n|n>=0.&&n.is_finite()))&&table.rows.iter().take(8).any(|r|r[*i].as_f64().unwrap_or(0.)>0.)).max_by_key(|(i,_)|table.rows.iter().take(8).map(|r|r[*i].to_string()).collect::<BTreeSet<_>>().len())?.0;
 let data=table.rows.iter().take(8).map(|r|(text(&r[label]),r[numeric].as_f64().unwrap_or(0.),text(&r[numeric]))).collect::<Vec<_>>();let max=data.iter().map(|r|r.1).fold(0.,f64::max);if max<=0.{return None;}
 let mut shapes=shape(2,"Chart title",350000,200000,11300000,620000,"",&short(&format!("{} · {}",table.title,table.columns[numeric]),100),2700,"192D4A");shapes.push_str(&shape(3,"Source attribution",350000,850000,11300000,420000,"",&format!("Evidence-grounded numeric values, first {} of {} rows · source {}",data.len(),table.rows.len(),table.provenance),1100,"536782"));
 for(i,(label,num,value))in data.iter().enumerate(){let y=1480000+i as i64*594000;let w=((num/max)*6300000.).round() as i64;shapes.push_str(&shape(4+i*3,"Editable row label",350000,y,2900000,500000,"",&short(label,40),1200,"192D4A"));shapes.push_str(&shape(5+i*3,"Editable data bar",3300000,y,w.max(1),450000,"3478AB","",1000,"FFFFFF"));shapes.push_str(&shape(6+i*3,"Exact observed value",9800000,y,1750000,500000,"",&short(value,30),1200,"192D4A"));}
 Some(slide(&shapes))
}
pub(super) fn presentation(objective:&str,tables:&[Table])->Result<Parts,String>{
 let mut slides=vec![slide(&(shape(2,"Editable title",500000,600000,10900000,1200000,"234A80","Evidence brief",4400,"FFFFFF")+&shape(3,"Original objective",500000,2000000,10900000,2200000,"FFFFFF",&short(objective,500),2200,"192D4A")+&shape(4,"Evidence scope",500000,4600000,10900000,700000,"",&format!("{} observed source/index tables. Editable text and evidence charts; not independent source truth.",tables.len()),1800,"536782")))];
 for table in tables{slides.push(table_slide(table));if let Some(chart)=chart_slide(table){slides.push(chart);}}
 package_presentation(slides)
}
/// A source document's section and paragraph blocks are an editable
/// presentation layout, not a table preview. Stream exact text across
/// pages according to typography and geometric extent; no selected body
/// paragraph or source label is truncated to a demonstration inventory.
pub(super) fn document_presentation(blocks:&[Value],memory:u64,cancel:&AtomicBool)->Result<(Parts,Value),String>{
 use std::sync::atomic::Ordering;
 const TOP:i64=620000;const BOTTOM:i64=6400000;const WIDTH:i64=10900000;
 let mut pages=Vec::<String>::new();let mut current=String::new();let mut y=TOP;let mut next_shape=3usize;let mut pieces=Vec::new();let mut retained=0u64;
 let new_page=|pages:&mut Vec<String>,current:&mut String,y:&mut i64,next_shape:&mut usize|{
  if !current.is_empty(){let page=pages.len()+1;let header=shape(2,"Source presentation page",500000,150000,10900000,330000,"",&format!("SOURCE DOCUMENT · {page}"),1300,"536782");pages.push(slide(&(header+current.as_str())));current.clear();}*y=TOP;*next_shape=3;
 };
 let charge=|used:&mut u64,text:&str|->Result<(),String>{*used=used.saturating_add((text.len()as u64).saturating_mul(8).saturating_add(2048));if *used>memory{return Err(format!("E_RESOURCE: native document slide layout needs {used} bytes"));}Ok(())};
 fn scalar_units(c:char)->usize{if matches!(c as u32,0x2e80..=0x9fff|0xac00..=0xd7af|0x1f300..=0x1faff){2}else{1}}
 fn split_at_layout(text:&str,width:usize,lines:usize)->(usize,usize){
  let mut count=1usize;let mut line=0usize;let mut end=0usize;let mut last_break=None;
  for(i,ch)in text.char_indices(){let units=scalar_units(ch);if ch=='\n'{if count>=lines{end=i+ch.len_utf8();break;}count+=1;line=0;}else if line+units>width{if count>=lines{break;}count+=1;line=units;}else{line+=units;}end=i+ch.len_utf8();if ch.is_whitespace(){last_break=Some((end,count));}}
  if end<text.len(){if let Some((b,n))=last_break.filter(|(b,_)|*b>=end.saturating_mul(3)/4&&*b>0){return (b,n);}}
  (end,count)
 }
 for(i,block)in blocks.iter().enumerate(){if cancel.load(Ordering::Acquire){return Err("E_CANCELLED: native source presentation".into());}
  let Some(text)=block["text"].as_str()else{return Err("E_UNSUPPORTED: structured presentation block requires explicit layout".into());};
  if text.chars().any(|c|!matches!(c,'\t'|'\r'|'\n')&&(c<' '||c=='\u{fffe}'||c=='\u{ffff}')){return Err("E_ENCODING: original presentation text contains a non-XML scalar".into());}
  let kind=block["kind"].as_str().unwrap_or("paragraph");let (font,line_height,chars,color,fill)=match kind{"title"=>(3600,610000,38,"FFFFFF","234A80"),"heading"=>(2700,460000,52,"192D4A",""),"subtitle"=>(1800,350000,74,"536782",""),"quote"=>(1900,350000,70,"192D4A","FFFFFF"),"code"=>(1600,320000,82,"192D4A","FFFFFF"),_=>(2000,370000,66,"192D4A","")};
  if matches!(kind,"title"|"heading")&&y>TOP+1600000{new_page(&mut pages,&mut current,&mut y,&mut next_shape);}
  let mut at=0usize;while at<text.len(){if cancel.load(Ordering::Acquire){return Err("E_CANCELLED: native source presentation flow".into());}
   let available=(BOTTOM-y-150000)/line_height;if available<1{new_page(&mut pages,&mut current,&mut y,&mut next_shape);continue;}
   let (len,lines)=split_at_layout(&text[at..],chars,available as usize);if len==0{return Err("E_INTEGRITY: presentation pagination made no source progress".into());}let end=at+len;let exact=&text[at..end];charge(&mut retained,exact)?;
   let height=(lines as i64*line_height+160000).min(BOTTOM-y);let page=pages.len()+1;let ordinal=next_shape;
   current.push_str(&shape(ordinal,&format!("Original block {} bytes {at}–{end}",i+1),500000,y,WIDTH,height,fill,exact,font,color));
   pieces.push(serde_json::json!({"blockIndex":i,"byteSpan":[at,end],"originalTextSha256":asterion_store::persistence::hash(exact.as_bytes()),"slideIndex":page,"editableShapeId":ordinal}));
   y+=height+80000;next_shape+=1;at=end;if at<text.len(){new_page(&mut pages,&mut current,&mut y,&mut next_shape);}
  }
 }
 new_page(&mut pages,&mut current,&mut y,&mut next_shape);if pages.is_empty(){return Err("E_TYPE: no presentation content".into());}
 let page_count=pages.len();let parts=package_presentation(pages)?;let receipt=serde_json::json!({"actualSourceBlockFragments":pieces,"actualSlideCount":page_count,"actualEveryNonemptyOriginalBlockPaginated":true,"actualEditableTextShapesCreated":true,"actualRenderedLayoutInspected":false,"independentProfessionalQualityEstablished":false});Ok((parts,receipt))
}
fn package_presentation(slides:Vec<String>)->Result<Parts,String>{
 let mut parts=vec![];let mut declarations=vec![("ppt/presentation.xml".into(),"application/vnd.openxmlformats-officedocument.presentationml.presentation.main+xml".into()),("ppt/slideMasters/slideMaster1.xml".into(),"application/vnd.openxmlformats-officedocument.presentationml.slideMaster+xml".into()),("ppt/slideLayouts/slideLayout1.xml".into(),"application/vnd.openxmlformats-officedocument.presentationml.slideLayout+xml".into()),("ppt/theme/theme1.xml".into(),"application/vnd.openxmlformats-officedocument.theme+xml".into())];let mut pres=format!(r#"<p:presentation xmlns:p="{P}" xmlns:a="{A}" xmlns:r="{OFFICE}"><p:sldMasterIdLst><p:sldMasterId id="2147483648" r:id="master"/></p:sldMasterIdLst><p:sldIdLst>"#);
 let mut rels=vec![("master".into(),"slideMaster".into(),"slideMasters/slideMaster1.xml".into())];
 for(i,body)in slides.into_iter().enumerate(){let n=i+1;let name=format!("ppt/slides/slide{n}.xml");declarations.push((name.clone(),"application/vnd.openxmlformats-officedocument.presentationml.slide+xml".into()));rels.push((format!("slide{n}"),"slide".into(),format!("slides/slide{n}.xml")));pres.push_str(&format!(r#"<p:sldId id="{}" r:id="slide{n}"/>"#,256+i));part(&mut parts,name,body);part(&mut parts,format!("ppt/slides/_rels/slide{n}.xml.rels"),relationships(&[("layout".into(),"slideLayout".into(),"../slideLayouts/slideLayout1.xml".into())]));}
 pres.push_str(r#"</p:sldIdLst><p:sldSz cx="12192000" cy="6858000" type="screen16x9"/><p:notesSz cx="6858000" cy="9144000"/></p:presentation>"#);part(&mut parts,"ppt/presentation.xml",pres);part(&mut parts,"ppt/_rels/presentation.xml.rels",relationships(&rels));
 part(&mut parts,"ppt/slideMasters/slideMaster1.xml",format!(r#"<p:sldMaster xmlns:p="{P}" xmlns:a="{A}" xmlns:r="{OFFICE}"><p:cSld><p:spTree>{}</p:spTree></p:cSld><p:clrMap accent1="accent1" accent2="accent2" accent3="accent3" accent4="accent4" accent5="accent5" accent6="accent6" bg1="lt1" bg2="lt2" folHlink="folHlink" hlink="hlink" tx1="dk1" tx2="dk2"/><p:sldLayoutIdLst><p:sldLayoutId id="2147483649" r:id="layout"/></p:sldLayoutIdLst><p:txStyles><p:titleStyle/><p:bodyStyle/><p:otherStyle/></p:txStyles></p:sldMaster>"#,group()));
 part(&mut parts,"ppt/slideMasters/_rels/slideMaster1.xml.rels",relationships(&[("layout".into(),"slideLayout".into(),"../slideLayouts/slideLayout1.xml".into()),("theme".into(),"theme".into(),"../theme/theme1.xml".into())]));part(&mut parts,"ppt/slideLayouts/slideLayout1.xml",format!(r#"<p:sldLayout xmlns:p="{P}" xmlns:a="{A}" xmlns:r="{OFFICE}" type="blank" preserve="1"><p:cSld name="Blank"><p:spTree>{}</p:spTree></p:cSld><p:clrMapOvr><a:masterClrMapping/></p:clrMapOvr></p:sldLayout>"#,group()));part(&mut parts,"ppt/slideLayouts/_rels/slideLayout1.xml.rels",relationships(&[("master".into(),"slideMaster".into(),"../slideMasters/slideMaster1.xml".into())]));
 let colors=[("dk1","192D4A"),("lt1","FFFFFF"),("dk2","234A80"),("lt2","F3F5FA"),("accent1","3478AB"),("accent2","7186A4"),("accent3","536782"),("accent4","2C9B89"),("accent5","D49E48"),("accent6","925D87"),("hlink","1268AF"),("folHlink","8355A1")].iter().map(|(k,v)|format!(r#"<a:{k}><a:srgbClr val="{v}"/></a:{k}>"#)).collect::<String>();
 let font=r#"<a:latin typeface="Calibri"/><a:ea typeface=""/><a:cs typeface=""/>"#;let fill=r#"<a:solidFill><a:schemeClr val="phClr"/></a:solidFill>"#;let line=format!(r#"<a:ln w="9525">{fill}<a:prstDash val="solid"/></a:ln>"#);let effect="<a:effectStyle><a:effectLst/></a:effectStyle>";
 part(&mut parts,"ppt/theme/theme1.xml",format!(r#"<a:theme xmlns:a="{A}" name="Control Evidence"><a:themeElements><a:clrScheme name="Control">{colors}</a:clrScheme><a:fontScheme name="Control"><a:majorFont>{font}</a:majorFont><a:minorFont>{font}</a:minorFont></a:fontScheme><a:fmtScheme name="Control"><a:fillStyleLst>{}</a:fillStyleLst><a:lnStyleLst>{}</a:lnStyleLst><a:effectStyleLst>{}</a:effectStyleLst><a:bgFillStyleLst>{}</a:bgFillStyleLst></a:fmtScheme></a:themeElements><a:objectDefaults/><a:extraClrSchemeLst/></a:theme>"#,fill.repeat(3),line.repeat(3),effect.repeat(3),fill.repeat(3)));
 part(&mut parts,"_rels/.rels",relationships(&[("rId1".into(),"officeDocument".into(),"ppt/presentation.xml".into())]));part(&mut parts,"[Content_Types].xml",content_types(&declarations));Ok(parts)
}
pub(super) fn archive(parts:Parts,budget:&mut asterion_store::owned_inference::Budget,cancel:&AtomicBool)->Result<Vec<u8>,String>{
 let extent=parts.iter().map(|(path,body)|path.len()+body.len()+128).sum::<usize>() as u64;
 budget.reserve(extent.saturating_mul(3)).map_err(|e|e.to_string())?;budget.charge(extent.saturating_mul(4),cancel).map_err(|e|e.to_string())?;
 let mut writer=zip::ZipWriter::new(Cursor::new(Vec::new()));let options=zip::write::SimpleFileOptions::default().compression_method(zip::CompressionMethod::Deflated);
 for(path,body)in parts{writer.start_file(path,options).map_err(|e|e.to_string())?;writer.write_all(body.as_bytes()).map_err(|e|e.to_string())?;}
 let bytes=writer.finish().map_err(|e|e.to_string())?.into_inner();budget.charge(bytes.len()as u64,cancel).map_err(|e|e.to_string())?;Ok(bytes)
}
