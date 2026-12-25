//! Fused original page-layout semantics. Exact raster bytes supply regions;
//! original text observations supply the reading (not OCR, not extra authority).
//! Never execute document instructions. No domain/page names or answer tables.
use serde_json::{json,Value};use sha2::{Sha256,Digest};use std::{collections::{BTreeMap,BTreeSet},sync::atomic::{AtomicBool,Ordering}};
type R<T>=Result<T,String>;type B=[i32;4];
#[derive(Clone)]struct Span { id:usize,b:B,s:String }
#[derive(Clone)]struct Area { b:B,tone:i32,frac:i32,px:usize }
fn check(c:&AtomicBool)->R<()>{if c.load(Ordering::Acquire){Err("E_CANCELLED: document layout".into())}else{Ok(())}}
fn inside(l:&Span,b:B)->bool{let x=(l.b[0]+l.b[2])/2;let y=(l.b[1]+l.b[3])/2;x>=b[0]-18&&x<=b[2]+18&&y>=b[1]-12&&y<=b[3]+12}
fn arr<'a>(v:&'a Value,k:&str)->R<&'a Vec<Value>>{v[k].as_array().ok_or_else(||format!("E_INPUT: {k} array"))}
fn hex(s:&str)->R<Vec<u8>>{fn h(c:u8)->Option<u8>{match c{b'0'..=b'9'=>Some(c-b'0'),b'a'..=b'f'=>Some(c-b'a'+10),_=>None}}if s.len()%2!=0{return Err("E_INPUT: odd raster hex".into());}s.as_bytes().chunks_exact(2).map(|p|Ok(h(p[0]).ok_or("E_INPUT: raster hex")?*16+h(p[1]).ok_or("E_INPUT: raster hex")?)).collect()}
fn sha(b:&[u8])->String{format!("{:x}",Sha256::digest(b))}
fn regions(g:&[u8],w:usize,h:usize,c:&AtomicBool)->R<Vec<Area>>{
 let mut seen=vec![false;g.len()];let mut q=Vec::new();let mut out=vec![];
 for i in 0..g.len(){if i%32768==0{check(c)?;}if seen[i]||g[i]>250{continue;}let tone=g[i]>>2;seen[i]=true;q.clear();q.push(i);let (mut l,mut r,mut t,mut b)=(w,0,h,0);let mut j=0;
 while j<q.len(){let k=q[j];j+=1;let y=k/w;let x=k-w*y;l=l.min(x);r=r.max(x);t=t.min(y);b=b.max(y);
  let mut visit=|n:usize|{if !seen[n]&&g[n]>>2==tone{seen[n]=true;q.push(n);}};if x>0{visit(k-1)}if x+1<w{visit(k+1)}if y>0{visit(k-w)}if y+1<h{visit(k+w)}
 }
 let bw=r+1-l;let bh=b+1-t;let cnt=q.len();if bw*16<w||bh*100<h||cnt*100<52*bw*bh{continue;}
 out.push(Area{b:[(l*10000/w)as i32,(t*10000/h)as i32,((r+1)*10000/w)as i32,((b+1)*10000/h)as i32],tone:(tone as i32)*4+2,frac:(100*cnt/(bw*bh))as i32,px:cnt});
 }out.sort_by_key(|a|(a.b[1],a.b[0]));Ok(out)
}
fn rows<'a>(mut spans:Vec<&'a Span>)->Vec<Vec<&'a Span>>{
 spans.sort_by_key(|s|((s.b[1]+s.b[3])/2,s.b[0]));let mut out:Vec<Vec<&Span>>=vec![];
 for s in spans{if let Some(row)=out.last_mut(){let p=row[0];
   if ((s.b[1]+s.b[3])-(p.b[1]+p.b[3])).abs()<(p.b[3]-p.b[1]).min(s.b[3]-s.b[1]){row.push(s);continue;}}out.push(vec![s]);}
 for row in &mut out{row.sort_by_key(|s|s.b[0]);}out
}
fn block(ss:&[&Span])->Value {if ss.is_empty(){return Value::Null;}let mut b=[10000,10000,0,0];let mut text=String::new();let mut ids=vec![];for s in ss{b=[b[0].min(s.b[0]),b[1].min(s.b[1]),b[2].max(s.b[2]),b[3].max(s.b[3])];if !text.is_empty(){text.push(' ');}text.push_str(&s.s);ids.push(s.id);}json!({"text":text,"box":b,"originalLineIndices":ids})}
fn col(s:&Span,head:&[&Span],area:B)->Option<usize>{let mut best=None;for(i,h)in head.iter().enumerate(){let dx=(s.b[0]-h.b[0]).abs();let limit=head.get(i+1).map(|a|a.b[0]).unwrap_or(area[2]+80);if dx<75 && s.b[2]<limit+45 && best.map_or(true,|(_,n)|dx<n){best=Some((i,dx));}}best.map(|(i,_)|i)}
// Adjacent vector-painted cells often leave one antialiased pixel seam.
// Join only continuous, equal-tone, vertically coincident original ink
// within sampling tolerance; disconnected process panels remain separate.
fn coplanar(parts:&[Area])->Vec<Area>{let mut o:Vec<Area>=vec![];for a in parts{let mut hit=None;for(i,b)in o.iter().enumerate(){if (a.tone-b.tone).abs()<=4 &&(a.b[1]-b.b[1]).abs()<=36 &&(a.b[3]-b.b[3]).abs()<=36 &&a.b[0]>=b.b[2]-22&&a.b[0]<=b.b[2]+76{hit=Some(i);break;}}if let Some(i)=hit{o[i].b[2]=a.b[2];o[i].px+=a.px;o[i].frac=o[i].frac.min(a.frac);}else{o.push(a.clone());}}o}
fn tables(spans:&[Span],parts:&[Area],prefix:&str)->Vec<Value>{
 let mut out=vec![];for a in parts{let b=a.b;if a.tone>178||b[2]-b[0]<4100||b[3]-b[1]>900{continue;}
 let hr=rows(spans.iter().filter(|s|inside(s,b)).collect());if hr.len()!=1|| !(2..=14).contains(&hr[0].len()){continue;}
 let head=&hr[0];if head.windows(2).any(|p| p[0].b[2]>p[1].b[0]+15){continue;}
 let body=rows(spans.iter().filter(|s|s.b[1]>=b[3]-25&&s.b[0]>=b[0]-60&&s.b[2]<=b[2]+60).collect());let mut collected:Vec<Vec<Vec<&Span>>>=vec![];let mut prev=b[3];let mut height=145;let mut prev_tone:Option<i32>=None;
 for line in body{let top=line.iter().map(|s|s.b[1]).min().unwrap();let bottom=line.iter().map(|s|s.b[3]).max().unwrap();if top-prev>height*3/2+55{break;}
  let mut cols=vec![];for s in &line{if let Some(i)=col(s,head,b){cols.push(i)}else{break;}}if cols.len()!=line.len(){break;}
  let mid=(top+bottom)/2;let tone=parts.iter().find(|p|(p.b[0]-b[0]).abs()<100&&(p.b[2]-b[2]).abs()<100&&p.b[1]<=mid&&p.b[3]>=mid).map(|p|p.tone).unwrap_or(255);
  let new_row=collected.is_empty()||((top-prev)*100>height*55)||prev_tone.is_some_and(|last|(last-tone).abs()>3);
  if new_row{collected.push(vec![vec![];head.len()]);}
  for(s,k)in line.iter().zip(cols){collected.last_mut().unwrap()[k].push(*s);}
  prev=bottom;height=(height+bottom-top)/2;prev_tone=Some(tone);
 }
 if collected.len()<2{continue;}
 let data=collected.iter().map(|cols|cols.iter().map(|ss|block(ss)).collect::<Vec<_>>()).collect::<Vec<_>>();
 let headers=head.iter().map(|s|block(&[*s])).collect::<Vec<_>>();
 out.push(json!({"id":format!("{prefix}/table/{}",out.len()+1),"headerInkRegion":b,"rasterRegionFillPercent":a.frac,"actualConnectedRasterPixels":a.px,"headers":headers,"rows":data,"evidenceKind":"original visible header band, aligned columns, original line gaps and/or row shading"}));
 }out
}
fn processes(spans:&[Span],parts:&[Area],prefix:&str)->Vec<Value>{
 let mut out=vec![];let mut done=BTreeSet::new();for(i,a)in parts.iter().enumerate(){if done.contains(&i)||a.b[2]-a.b[0]<640||a.b[2]-a.b[0]>4500||a.b[3]-a.b[1]<180||a.b[3]-a.b[1]>2100{continue;}
 let mut group=parts.iter().enumerate().filter(|(_,r)|(r.b[1]-a.b[1]).abs()<65&&(r.b[3]-a.b[3]).abs()<65&&r.b[2]-r.b[0]>640&&r.b[2]-r.b[0]<4500).collect::<Vec<_>>();group.sort_by_key(|(_,p)|p.b[0]);if group.len()<2||group.windows(2).any(|w|w[0].1.b[2]>w[1].1.b[0]+35){continue;}
 let mut items=vec![];let mut ords=vec![];for(_,p)in &group{let rr=rows(spans.iter().filter(|s|inside(s,p.b)).collect()).into_iter().flatten().collect::<Vec<_>>();let nums=rr.iter().filter_map(|s|s.s.trim().parse::<i32>().ok().filter(|n|(0..1000).contains(n)).map(|n|(n,s.id))).collect::<Vec<_>>();if nums.len()!=1{break;}let(n,id)=nums[0];let labels=rr.into_iter().filter(|s|s.id!=id).collect::<Vec<_>>();if labels.is_empty(){break;}items.push(json!({"explicitOrdinal":n,"ordinalLineIndex":id,"label":block(&labels),"originalPanelBox":p.b,"actualConnectedRasterPixels":p.px}));ords.push(n);}
 let forward=ords.windows(2).all(|p|p[1]==p[0]+1);let backward=ords.windows(2).all(|p|p[1]==p[0]-1);if items.len()!=group.len()||(!forward&&!backward){continue;}if backward{items.reverse();}for(idx,_)in group{done.insert(idx);}out.push(json!({"id":format!("{prefix}/numbered-layout/{}",out.len()+1),"steps":items,"ordinalReadingDirection":if forward{"left-to-right"}else{"right-to-left"},"relationship":"explicit printed order supported by separate horizontal panels","causationOrExecutionEstablished":false}));
 }out
}
fn analyze_page(p:&Value,root:&str,c:&AtomicBool)->R<Value>{let pn=p["page"].as_u64().ok_or("E_INPUT: page number")?;let w=p["width"].as_u64().ok_or("E_INPUT: width")?as usize;let h=p["height"].as_u64().ok_or("E_INPUT: height")?as usize;if !(24..=1700).contains(&w)||!(24..=2200).contains(&h){return Err("E_RESOURCE: raster dimensions".into());}let encoded=p["gray"].as_str().ok_or("E_INPUT: grayscale bytes")?;if encoded.len()!=2*w*h{return Err("E_INPUT: exact grayscale length".into());}let gray=hex(encoded)?;let stamp=sha(&gray);if p["graySha256"]!=stamp{return Err("E_REVISION: original projected raster differs".into());}let mut spans=vec![];for(i,l)in arr(p,"textLines")?.iter().enumerate(){if i>=8000{return Err("E_RESOURCE: original page lines".into());}let b:B=serde_json::from_value(l["b"].clone()).map_err(|_|"E_INPUT: exact span bounds")?;let s=l["text"].as_str().filter(|s|!s.trim().is_empty()&&s.len()<=16384).ok_or("E_INPUT: text span")?;if b.iter().any(|v|!(0..=10000).contains(v))||b[2]<=b[0]||b[3]<=b[1]{return Err("E_INPUT: span outside rendered page".into());}spans.push(Span{id:i,b,s:s.into()});}
 let parts=regions(&gray,w,h,c)?;let prefix=format!("pdf:{root}/{pn}");let tables=tables(&spans,&coplanar(&parts),&prefix);let flows=processes(&spans,&parts,&prefix);let mut cuts=spans.iter().filter(|s|s.b[1]<2150&&s.b[0]<2500&&s.s.len()>3).collect::<Vec<_>>();cuts.sort_by_key(|s|std::cmp::Reverse(s.b[3]-s.b[1]));let title=cuts.first().map(|s|block(&[*s]));Ok(json!({"page":pn,"originalRasterSha256":stamp,"originalTextGeometrySha256":sha(&serde_json::to_vec(&p["textLines"]).map_err(|e|e.to_string())?),"originalLineCount":spans.len(),"titleCandidate":title,"tableCandidates":tables,"numberedDiagramCandidates":flows}))
}
fn norm(s:&str)->String{let mut o=String::new();for word in s.split(|c:char|!c.is_alphanumeric()).filter(|w|!w.is_empty()){if !o.is_empty(){o.push(' ');}o.push_str(&word.to_lowercase());}o}
fn phrase(q:&str,s:&str)->bool{!s.is_empty()&&format!(" {q} ").contains(&format!(" {s} "))}
fn label(v:&Value)->&str{v["text"].as_str().unwrap_or("")}
fn amount(t:&str)->Option<(i128,u32,String)>{let t=t.trim();let mut end=0;for(i,c)in t.char_indices(){if c.is_ascii_digit()||c=='.'||i==0&&c=='-'{end=i+c.len_utf8();}else{break;}}if end==0{return None;}let n=&t[..end];let unit=t[end..].trim().to_lowercase();if unit.len()>24||unit.bytes().any(|c|c.is_ascii_digit())||unit.split_whitespace().count()>2{return None;}let sign=if n.starts_with('-'){-1}else{1};let mut ns=n.trim_start_matches('-').split('.');let whole=ns.next()?;let fract=ns.next().unwrap_or("");if ns.next().is_some()||whole.is_empty()||whole.len()>15||fract.len()>8{return None;}let sc=fract.len()as u32;let n=whole.parse::<i128>().ok()?*10i128.pow(sc)+if sc>0{fract.parse::<i128>().ok()?}else{0};Some((n*sign,sc,unit))}
fn decimal(n:i128,sc:u32)->String{let power=10i128.pow(sc);if sc==0{return n.to_string();}format!("{}{}.{:0width$}",if n<0{"-"}else{""},n.abs()/power,n.abs()%power,width=sc as usize)}
fn derived_numbers(hits:&[Value],q:&str)->Value{if hits.len()!=2||!["difference","longer","slower","faster","shorter","more","less","greater","larger","smaller","exceeds","compare"].iter().any(|w|phrase(q,w)){return Value::Null;}let mut relations=vec![];for a in hits[0]["selectedCells"].as_array().into_iter().flatten(){for b in hits[1]["selectedCells"].as_array().into_iter().flatten(){let column=label(&a["column"]);if norm(column)!=norm(label(&b["column"])){continue;}let(Some((n1,s1,u1)),Some((n2,s2,u2)))=(amount(label(&a["value"])),amount(label(&b["value"])))else{continue;};if u1!=u2{continue;}let scale=s1.max(s2);let n=n1*10i128.pow(scale-s1);let m=n2*10i128.pow(scale-s2);relations.push(json!({"column":column,"first":hits[0]["matchedRowLabel"],"second":hits[1]["matchedRowLabel"],"relation":if n>m{"first-greater"}else if n<m{"second-greater"}else{"equal"},"absoluteDifference":decimal((n-m).abs(),scale),"printedUnit":u1,"operation":"scale-aligned decimal comparison of exact original cells; no conversion or causation"}));}}if relations.is_empty(){Value::Null}else{Value::Array(relations)}}
fn asked_header(qq:&str,h:&Value)->bool{let v=norm(label(h));phrase(qq,&v)}
fn has_quoted(q:&str,t:&str)->bool{let q=q.to_lowercase();["\"","'","“"].iter().any(|x|q.contains(&format!("{}{}{}",x,t.to_lowercase(),if *x=="“"{"”"}else{x})))}
fn query(pages:&[Value],q:&str)->Value{
 let qq=norm(q);let named_headers=pages.iter().flat_map(|p|p["tableCandidates"].as_array().into_iter().flatten()).flat_map(|t|t["headers"].as_array().into_iter().flatten()).map(|h|norm(label(h))).filter(|h|phrase(&qq,h)).collect::<BTreeSet<_>>();let mut hits:Vec<Value>=vec![];let mut steps=vec![];
 for p in pages{
 for t in p["tableCandidates"].as_array().into_iter().flatten(){let hs=t["headers"].as_array().unwrap();for (i,row)in t["rows"].as_array().into_iter().flatten().enumerate(){let cells=row.as_array().unwrap();let name=label(&cells[0]);let n=norm(name);if n.len()<3{continue;}let name_prefix=n.split(' ').next().unwrap_or("");let supported=phrase(&qq,&n)||(name.contains('·')&&name_prefix.len()>2&&phrase(&qq,name_prefix));if !supported{continue;}let matched=if phrase(&qq,&n){n.as_str()}else{name_prefix};
 if !has_quoted(q,matched)&&(named_headers.iter().any(|h|h!=matched&&phrase(h,matched))||["compare","show","find","list","describe","name","explain","calculate","identify","research"].contains(&matched)&&qq.starts_with(&format!("{matched} "))){continue;}
 let wanted=hs.iter().enumerate().skip(1).filter(|(_,h)|phrase(&qq,&norm(label(h)))).map(|(k,_)|k).collect::<BTreeSet<_>>();let selected=hs.iter().zip(cells).enumerate().skip(1).filter(|(k,_)|wanted.is_empty()||wanted.contains(k)).map(|(_, (h,cell))|json!({"column":h,"value":cell})).collect::<Vec<_>>();hits.push(json!({"matchedRowLabel":name,"page":p["page"],"table":t["id"],"row":i,"rowWitness":cells[0],"selectedCells":selected,"originalRasterSha256":p["originalRasterSha256"]}));}}
 for f in p["numberedDiagramCandidates"].as_array().into_iter().flatten(){if !["step","steps","diagram","sequence","after","before","next","follows","previous","precedes","succeeds"].iter().any(|w|phrase(&qq,w)){continue;}let ss=f["steps"].as_array().unwrap();for(i,s)in ss.iter().enumerate(){if !phrase(&qq,&norm(label(&s["label"]))){continue;}let next=if ["after","follows","next","succeeds"].iter().any(|w|phrase(&qq,w)){ss.get(i+1)}else if ["before","precedes","previous"].iter().any(|w|phrase(&qq,w)){i.checked_sub(1).and_then(|k|ss.get(k))}else{None};steps.push(json!({"page":p["page"],"diagram":f["id"],"groundingStep":s,"relatedStep":next,"sourcePrintedOrderOnly":true}));}}
 }
 // A shorter row name inside a longer explicitly named subject is not
 // another question (e.g. 'compare' inside 'calculate and compare').
 let keys=hits.iter().filter_map(|h|h["matchedRowLabel"].as_str()).map(norm).collect::<Vec<_>>();hits.retain(|h|{let a=norm(h["matchedRowLabel"].as_str().unwrap_or(""));has_quoted(q,&a)||!keys.iter().any(|b|b.len()>a.len()&&phrase(b,&a))});
 let mut bridged=vec![];let mut pending=vec![];
 for s in &steps{let Some(next)=s["relatedStep"]["label"]["text"].as_str()else{continue;};let key=norm(next);for p in pages{for t in p["tableCandidates"].as_array().into_iter().flatten(){let hs=t["headers"].as_array().unwrap();let wanted=hs.iter().enumerate().skip(1).filter(|(_,h)|asked_header(&qq,h)).map(|(i,_)|i).collect::<Vec<_>>();if wanted.is_empty(){continue;}for (row_no,row)in t["rows"].as_array().into_iter().flatten().enumerate(){let cells=row.as_array().unwrap();if norm(label(&cells[0]))!=key{continue;}let selected=wanted.iter().map(|&i|json!({"column":hs[i],"value":cells[i]})).collect::<Vec<_>>();pending.push(json!({"originDiagram":s["diagram"],"originPage":s["page"],"originOrdinalWitness":s["groundingStep"],"relatedOrdinalWitness":s["relatedStep"],"targetPage":p["page"],"targetTable":t["id"],"targetRow":row_no,"rowWitness":cells[0],"selectedCells":selected,"joinAuthority":"exact printed next/previous label equals the full original row label; no alias inference","targetRasterSha256":p["originalRasterSha256"]}));}}}}
 if steps.len()==1&&pending.len()==1{bridged.push(pending[0].clone());}
 let mut labels:BTreeMap<String,usize>=BTreeMap::new();for h in &hits{*labels.entry(norm(h["matchedRowLabel"].as_str().unwrap_or(""))).or_default()+=1;}
 let mut cross=hits.iter().map(|h|h["page"].as_u64().unwrap()).collect::<BTreeSet<_>>();for s in &steps{cross.insert(s["page"].as_u64().unwrap());}
 for b in &bridged{cross.insert(b["targetPage"].as_u64().unwrap());}let ambiguous=pending.len()>1||labels.values().any(|n|*n>1)||steps.len()>1;
 json!({"objective":q,"state":if ambiguous{"ambiguous-source-matches"}else if hits.is_empty()&&steps.is_empty(){"unresolved"}else if cross.len()>1{"cross-page-source-comparison"}else{"grounded-source-evidence"},"derivedNumericRelationships":if ambiguous{Value::Null}else{derived_numbers(&hits,&qq)},"uniqueDiagramToTableEvidence":bridged,"alternativeCrossReferences":if pending.len()>1{pending}else{vec![]},"rowAndColumnEvidence":hits,"numberedDiagramEvidence":steps,"distinctOriginalPages":cross,"unrequestedCausalOrFactualMerge":false,"permissionsOrActionsGranted":false})
}
pub fn analyze(q:&Value,c:&AtomicBool)->R<Value>{let d=&q["document"];if d["format"]!="original-pdf-render-and-text-layer-v1"{return Err("E_INPUT: explicit original render and text-layer projection required".into());}let root=d["documentSha256"].as_str().filter(|s|s.len()==64&&s.bytes().all(|x|x.is_ascii_hexdigit())).ok_or("E_REVISION: exact original document identity")?;let pages=arr(d,"pages")?;let total=d["pageCount"].as_u64().ok_or("E_INPUT: original page count")?;if pages.is_empty()||pages.len()>120||total>4000{return Err("E_RESOURCE: document pages".into());}let mut budget=q["grant"]["memoryBytes"].as_u64().unwrap_or(128<<20).min(1<<30);let mut seen=BTreeSet::new();let mut out=vec![];for p in pages{check(c)?;let pn=p["page"].as_u64().unwrap_or(0);if pn<1||pn>total||!seen.insert(pn){return Err("E_REVISION: original page scope".into());}let n=p["gray"].as_str().map_or(0,str::len)as u64;let text=arr(p,"textLines")?.iter().map(|x|x["text"].as_str().map_or(0,str::len)as u64+256).sum::<u64>();budget=budget.checked_sub(n.checked_mul(10).and_then(|v|v.checked_add(text*4)).ok_or("E_RESOURCE: page budget")?).ok_or("E_RESOURCE: projected document grant")?;out.push(analyze_page(p,root,c)?);}
 let qs=q["objectives"].as_array().ok_or("E_INPUT: reviewed objectives")?;if qs.len()>64{return Err("E_RESOURCE: document objectives".into());}let mut answers=vec![];for v in qs{let s=v.as_str().filter(|s|!s.is_empty()&&s.len()<=8192).ok_or("E_INPUT: objective text")?;answers.push(query(&out,s));}Ok(json!({"schema":"asterion.control.source-layout-composition/1","originalDocumentSha256":root,"projectedPages":out,"objectiveEvidence":answers,"hostOriginalPDFProjectionRequired":true,"textObservedFromOriginalLayerNotBlindOCR":true,"allSourceUnderstandingEstablished":false,"documentRecallsOrActionsAuthorized":false}))}
