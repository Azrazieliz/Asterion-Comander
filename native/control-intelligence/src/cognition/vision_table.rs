//! Infer a reusable two-dimensional document grid from measured OCR regions.
//! No spreadsheet schema, header naming, expected cell count, or document
//! class is supplied to the reconstruction. OCR remains conditional evidence;
//! structure and numerical operations are independently reported.
use serde::{Deserialize,Serialize};
use serde_json::{json,Value};
use std::collections::BTreeSet;
use std::sync::atomic::{AtomicBool,Ordering};
#[derive(Clone,Debug,Serialize,Deserialize)]
#[serde(rename_all="camelCase")]
pub(super) struct Cell{pub witness:String,pub text:String,pub tentative_text:String,pub admitted:u64,pub total:u64,pub bounds:[f64;4]}
impl Cell{fn y(&self)->f64{(self.bounds[1]+self.bounds[3])*0.5}fn h(&self)->f64{self.bounds[3]-self.bounds[1]}fn x(&self,mode:usize)->f64{match mode{0=>self.bounds[0],1=>(self.bounds[0]+self.bounds[2])*0.5,_=>self.bounds[2]}}}
fn stop(c:&AtomicBool)->Result<(),String>{if c.load(Ordering::Acquire){Err("E_CANCELLED: visual table structure".into())}else{Ok(())}}
fn median(v:&mut[f64])->f64{v.sort_by(f64::total_cmp);v[v.len()/2]}
#[derive(Clone)]struct Anchor{mode:usize,x:f64,rows:BTreeSet<usize>,members:BTreeSet<usize>}
fn candidates(cells:&[Cell],rows:&[Vec<usize>],tol:f64,c:&AtomicBool)->Result<Vec<Anchor>,String>{
 let mut out=vec![];let mut unique=BTreeSet::new();
 for mode in 0..3{for p in cells{stop(c)?;let x=p.x(mode);let mut members=BTreeSet::new();let mut support=BTreeSet::new();
 for (i,row) in rows.iter().enumerate(){let mut loc=row.iter().map(|&j|(j,(cells[j].x(mode)-x).abs())).filter(|(_,d)|*d<=tol).collect::<Vec<_>>();loc.sort_by(|a,b|a.1.total_cmp(&b.1));if loc.len()==1||loc.len()>1&&loc[0].1+tol*0.25<loc[1].1{members.insert(loc[0].0);support.insert(i);}}
 if support.len()<3||!unique.insert(members.iter().copied().collect::<Vec<_>>()){continue;}
 let mut xs=members.iter().map(|&i|cells[i].x(mode)).collect::<Vec<_>>();out.push(Anchor{mode,x:median(&mut xs),rows:support,members});
 }}
 out.sort_by(|a,b|b.rows.len().cmp(&a.rows.len()).then(a.mode.cmp(&b.mode)).then(a.x.total_cmp(&b.x)));Ok(out)
}
pub(super) fn reconstruct(cells:&[Cell],cancel:&AtomicBool)->Result<Value,String>{
 if cells.len()<6||cells.len()>2500{return Ok(json!({"state":"unresolved","reason":"insufficient or resource-bounded OCR region population"}));}
 let ids=cells.iter().map(|r|&r.witness).collect::<BTreeSet<_>>();
 if ids.len()!=cells.len()||cells.iter().any(|r|r.tentative_text.trim().is_empty()||r.admitted==0||r.total==0||r.admitted>r.total||r.bounds.iter().any(|v|!v.is_finite()||*v<0.)||r.bounds[0]>=r.bounds[2]||r.bounds[1]>=r.bounds[3]){return Err("E_EVIDENCE: exact OCR candidate geometry".into());}
 let mut h=cells.iter().map(Cell::h).collect::<Vec<_>>();let height=median(&mut h);let mut sorted=(0..cells.len()).collect::<Vec<_>>();sorted.sort_by(|&a,&b|cells[a].y().total_cmp(&cells[b].y()).then(cells[a].bounds[0].total_cmp(&cells[b].bounds[0])));
 let mut rows:Vec<Vec<usize>>=vec![];for i in sorted{stop(cancel)?;if let Some(row)=rows.last_mut(){let y=row.iter().map(|&j|cells[j].y()).sum::<f64>()/row.len()as f64;let t=row.iter().map(|&j|cells[j].h()).fold(0.,f64::max).min(cells[i].h());if (cells[i].y()-y).abs()<=t*0.65{row.push(i);continue;}}rows.push(vec![i]);}
 rows.retain(|r|r.len()>=2);if rows.len()<3{return Ok(json!({"state":"unresolved","reason":"no repeated multi-column row evidence"}));}
 for r in &mut rows{r.sort_by(|&a,&b|cells[a].bounds[0].total_cmp(&cells[b].bounds[0]));}
 let tol=(height*0.85).max(3.);let mut links=candidates(cells,&rows,tol,cancel)?;let mut selected:Vec<Anchor>=vec![];let mut used=BTreeSet::new();
 // Select nonoverlapping candidate columns by globally repeated geometric
 // support. Left, center and right alignment may differ per column.
 while let Some((idx,_))=links.iter().enumerate().filter(|(_,a)|a.members.is_disjoint(&used)).max_by(|(_,a),(_,b)|a.rows.len().cmp(&b.rows.len()).then_with(||b.mode.cmp(&a.mode)).then_with(||b.x.total_cmp(&a.x))){stop(cancel)?;let a=links.remove(idx);used.extend(a.members.iter().copied());selected.push(a);if selected.len()==32{break;}}
 if selected.len()<2{return Ok(json!({"state":"unresolved","reason":"no independently repeated column adjacency"}));}
 selected.sort_by(|a,b|{let mut l=a.members.iter().map(|&i|cells[i].bounds[0]).collect::<Vec<_>>();let mut r=b.members.iter().map(|&i|cells[i].bounds[0]).collect::<Vec<_>>();median(&mut l).total_cmp(&median(&mut r))});
 let mut matrix=vec![];let mut unresolved=0usize;let mut filled=0usize;
 let centers=selected.iter().map(|a|{let mut x=a.members.iter().map(|&i|cells[i].x(1)).collect::<Vec<_>>();median(&mut x)}).collect::<Vec<_>>();
 for(row_id,row)in rows.iter().enumerate(){stop(cancel)?;let mut assigned=vec![Value::Null;selected.len()];let mut prev=None;let mut row_filled=0;
  for &i in row{let mut m=selected.iter().enumerate().filter_map(|(j,a)|{let d=(cells[i].x(a.mode)-a.x).abs();(d<=tol).then_some((j,d,a.members.contains(&i)))}).collect::<Vec<_>>();m.sort_by(|a,b|b.2.cmp(&a.2).then(a.1.total_cmp(&b.1)));
   if m.is_empty(){let mid=cells[i].x(1);m=centers.iter().enumerate().filter_map(|(j,&center)|{let left=if j==0{f64::NEG_INFINITY}else{(centers[j-1]+center)*0.5};let right=if j+1==centers.len(){f64::INFINITY}else{(center+centers[j+1])*0.5};(mid>left+tol*0.1&&mid<right-tol*0.1&&cells[i].bounds[0]>=left-tol&&cells[i].bounds[2]<=right+tol).then_some((j,(mid-center).abs(),false))}).collect();}
   let Some(&(j,d,exact))=m.first()else{unresolved+=1;continue;};if m.get(1).is_some_and(|x|x.2==exact&&(x.1-d).abs()<tol*0.15)||!assigned[j].is_null()||prev.is_some_and(|v|j<=v){unresolved+=1;continue;}
   assigned[j]=json!(cells[i]);prev=Some(j);row_filled+=1;
  }
  if row_filled>=2{filled+=row_filled;matrix.push(json!({"sourceRowBand":row_id,"cells":assigned}));}
 }
 let possible=matrix.len()*selected.len();if matrix.len()<3||possible==0||filled*10<possible*6{return Ok(json!({"state":"unresolved","reason":"insufficient unique global grid occupancy"}));}
 // Distinguish structural header candidates from actual values only when
 // most later rows contain numerical readings that the first does not.
 let first=matrix[0]["cells"].as_array().unwrap();let header=(0..selected.len()).filter(|&j|number(&first[j]).is_none()&&(1..matrix.len()).filter(|&i|number(&matrix[i]["cells"][j]).is_some()).count()*2>=matrix.len()-1).count()>0;
 // Infer finite re-observation regions from the measured row bands and
 // repeated column centers, not missing text. This enables a later original
 // raster crop pass to challenge incomplete global OCR.
 let mut recovery=vec![];
 for row in &matrix{
  let cells_row=row["cells"].as_array().unwrap();let valid=cells_row.iter().filter(|v|!v.is_null()).collect::<Vec<_>>();
  let top=valid.iter().filter_map(|v|v["bounds"][1].as_f64()).fold(f64::INFINITY,f64::min);let bottom=valid.iter().filter_map(|v|v["bounds"][3].as_f64()).fold(f64::NEG_INFINITY,f64::max);
  if !top.is_finite()||!bottom.is_finite(){continue;}
  for(j,cell)in cells_row.iter().enumerate(){if !cell.is_null()&&cell["admitted"]==cell["total"]{continue;}
   let center=centers[j];let left=if j==0{let leftmost=selected[j].members.iter().map(|&i|cells[i].bounds[0]).fold(f64::INFINITY,f64::min);(leftmost-height).max(0.)}else{(centers[j-1]+center)*0.5};
   let right=if j+1==centers.len(){let rightmost=selected[j].members.iter().map(|&i|cells[i].bounds[2]).fold(f64::NEG_INFINITY,f64::max);rightmost+height}else{(center+centers[j+1])*0.5};
   let numeric_support=matrix.iter().filter_map(|r|{let v=&r["cells"][j];number(v).map(|_|v["witness"].clone())}).collect::<Vec<_>>();
   let numeric_context=numeric_support.len()>=3&&numeric_support.len()*2>=matrix.len().saturating_sub(1)&&(cell.is_null()||cell["tentativeText"].as_str().is_some_and(|s|s.chars().all(|c|c.is_ascii_digit()||matches!(c,'.'|'-'|'+'|'�'))));
   if left.is_finite()&&right.is_finite()&&right>left{recovery.push(json!({"sourceRowBand":row["sourceRowBand"],"column":j,"bounds":[left,(top-height*0.42).max(0.),right,bottom+height*0.42],"reason":if cell.is_null(){"missing-cell"}else{"incompletely-admitted-ocr"},"sourceWitness":cell["witness"],"numericContextCandidate":numeric_context,"numericContextWitnesses":numeric_support,"inferredCropNotObservedText":true}));}
  }
 }
 let cols=selected.iter().enumerate().map(|(i,a)|json!({"index":i,"alignment":(["left","center","right"][a.mode]),"anchorX":a.x,"supportedRowBands":a.rows,"headerCandidate":if header{first[i]["tentativeText"].clone()}else{Value::Null},"headerFullyAdmitted":header&&first[i]["admitted"]==first[i]["total"]&&first[i]["total"].as_u64().unwrap_or(0)>0})).collect::<Vec<_>>();
 Ok(json!({"schema":"asterion.control.visual-document-grid/1","state":"reconstructed","columns":cols,"rows":matrix,"headerCandidateEstablishedByTypeContrast":header,"occupiedCells":filled,"possibleCells":possible,"unassignedRecognizedRegions":unresolved,"reobservationRegions":recovery,"cellValuesAreConditionalOcrCandidates":true,"documentTruthEstablished":false,"externalModel":false}))
}
fn number(cell:&Value)->Option<f64>{if cell["total"].as_u64().unwrap_or(0)==0||cell["admitted"]!=cell["total"]{return None;}let t=cell["text"].as_str()?.trim();if t.is_empty()||!t.chars().all(|c|c.is_ascii_digit()||matches!(c,'.'|'-'|'+')){return None;}t.parse::<f64>().ok().filter(|x|x.is_finite())}
fn tokens(v:&str)->Vec<String>{v.to_lowercase().split(|c:char|!c.is_alphanumeric()).filter(|x|!x.is_empty()).map(str::to_owned).collect()}
pub(super) fn interpret(grid:&Value,objective:&str)->Value{
 if grid["state"]!="reconstructed"{return json!({"state":"unresolved","reason":"no supported grid"});}
 let w=tokens(objective);let has=|v:&str|w.iter().any(|x|x==v);let columns=grid["columns"].as_array().unwrap();let rows=grid["rows"].as_array().unwrap();
 let operation=if ["highest","largest","maximum","most"].iter().any(|x|has(x)){"maximum"}else if ["lowest","smallest","minimum","least"].iter().any(|x|has(x)){"minimum"}else if has("sum")||has("total"){"sum"}else if has("average")||has("mean"){"mean"}else{"describe"};
 let mut named=columns.iter().filter_map(|c|{if c["headerFullyAdmitted"]!=true{return None;}let name=c["headerCandidate"].as_str()?;let t=tokens(name);(!t.is_empty()&&w.windows(t.len()).any(|x|x==t)).then_some(c["index"].as_u64()?as usize)}).collect::<Vec<_>>();
 for pair in w.windows(2){if pair[0]=="column"{if let Ok(ix)=pair[1].parse::<usize>(){if ix>0&&ix<=columns.len()&&!named.contains(&(ix-1)){named.push(ix-1);}}}}
 if operation=="describe"{return json!({"state":"answered","operation":operation,"rowCount":rows.len(),"columnCount":columns.len(),"conditionalOcr":true});}
 let [column]=named.as_slice()else{return json!({"state":"unresolved","reason":"the objective does not identify a unique source header","operation":operation});};let begin=usize::from(grid["headerCandidateEstablishedByTypeContrast"]==true);
 let points=rows.iter().enumerate().skip(begin).filter_map(|(i,r)|{let cell=&r["cells"][*column];let value=number(cell)?;Some((i,value,cell.clone()))}).collect::<Vec<_>>();
 if points.is_empty()||points.len()!=rows.len()-begin{return json!({"state":"unresolved","reason":"some rows have missing or unqualified numerical OCR candidates","operation":operation,"column":column});}
 let val=match operation{"sum"=>points.iter().map(|p|p.1).sum(),"mean"=>points.iter().map(|p|p.1).sum::<f64>()/points.len()as f64,"maximum"=>points.iter().map(|p|p.1).fold(f64::NEG_INFINITY,f64::max),_=>points.iter().map(|p|p.1).fold(f64::INFINITY,f64::min)};
 let winners=if matches!(operation,"minimum"|"maximum"){points.iter().filter(|p|p.1==val).map(|p|rows[p.0].clone()).collect::<Vec<_>>()}else{vec![]};
 json!({"state":"answered","operation":operation,"column":column,"header":columns[*column]["headerCandidate"],"result":val,"rowsAtExtremum":winners,"sourceCells":points.iter().map(|p|p.2.clone()).collect::<Vec<_>>(),"conditionalOcr":true})
}
pub(super) fn execute(q:&Value,c:&AtomicBool)->Result<Value,String>{let cells:Vec<Cell>=serde_json::from_value(q["cells"].clone()).map_err(|_|"E_EVIDENCE: measured OCR cells")?;let grid=reconstruct(&cells,c)?;let answer=interpret(&grid,q["objective"].as_str().unwrap_or("describe table"));Ok(json!({"grid":grid,"answer":answer,"sourceAssertionsEstablished":false,"externalEffectsAuthorized":false}))}
