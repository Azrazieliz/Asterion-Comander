//! Original PPTX slide composition, not a graphics renderer. Reuse the
//! source-pinned package and existing namespace-aware Office XML reader.
//! Keep exact local element order/transforms and explicitly unresolved
//! unsupported and inherited appearance; never invent a raster from them.
use super::*;
const DRAWING:&str="http://schemas.openxmlformats.org/drawingml/2006/main";
#[derive(Copy,Clone)]struct Map{sx:f64,sy:f64,dx:f64,dy:f64}
impl Map{
 fn rect(self,x:i64,y:i64,w:i64,h:i64)->Option<[f64;4]>{let l=self.sx*x as f64+self.dx;let t=self.sy*y as f64+self.dy;let r=l+self.sx*w as f64;let b=t+self.sy*h as f64;[l,t,r,b].iter().all(|n|n.is_finite()).then_some([l,t,r,b])}
 fn group(self,x:i64,y:i64,w:i64,h:i64,cx:i64,cy:i64,cw:i64,ch:i64)->Option<Self>{if cw<=0||ch<=0||w<=0||h<=0{return None;}let sx=self.sx*w as f64/cw as f64;let sy=self.sy*h as f64/ch as f64;let m=Self{sx,sy,dx:self.dx+self.sx*x as f64-sx*cx as f64,dy:self.dy+self.sy*y as f64-sy*cy as f64};[m.sx,m.sy,m.dx,m.dy].iter().all(|n|n.is_finite()).then_some(m)}
}
fn direct(t:&Tree,i:usize,name:&str,ns:&str)->Option<usize>{t.nodes[i].children.iter().copied().find(|&n|local(&t.nodes[n].name)==name&&t.namespace(n)==Some(ns))}
fn exact_transform(t:&Tree,i:usize,kind:&str)->Option<usize>{match kind{
 "grpSp"=>direct(t,i,"grpSpPr",PRESENTATION).and_then(|n|direct(t,n,"xfrm",DRAWING)),
 "graphicFrame"=>direct(t,i,"xfrm",PRESENTATION),
 "sp"|"pic"|"cxnSp"=>direct(t,i,"spPr",PRESENTATION).and_then(|n|direct(t,n,"xfrm",DRAWING)),_=>None}}
fn pair(t:&Tree,i:usize,name:&str,a:&str,b:&str)->Option<(i64,i64)>{let n=direct(t,i,name,DRAWING)?;Some((t.attr(n,a)?.parse().ok()?,t.attr(n,b)?.parse().ok()?))}
fn literal_transform(t:&Tree,n:usize)->Value{let component=|name:&str,a:&str,b:&str|direct(t,n,name,DRAWING).map(|i|json!([t.attr(i,a),t.attr(i,b)]));json!({"offset":component("off","x","y"),"extent":component("ext","cx","cy"),"childOffset":component("chOff","x","y"),"childExtent":component("chExt","cx","cy"),"rotation60000thsDegree":t.attr(n,"rot"),"flipH":t.attr(n,"flipH"),"flipV":t.attr(n,"flipV")})}
fn axis_aligned(t:&Tree,n:usize)->bool{t.attr(n,"rot").is_none_or(|v|v.parse::<i64>().ok()==Some(0))&&["flipH","flipV"].iter().all(|k|t.attr(n,k).is_none_or(|v|matches!(v,"0"|"false")))}
fn direct_meta(t:&Tree,n:usize,kind:&str)->Option<usize>{let tag=match kind{"sp"=>"nvSpPr","pic"=>"nvPicPr","grpSp"=>"nvGrpSpPr","graphicFrame"=>"nvGraphicFramePr","cxnSp"=>"nvCxnSpPr",_=>return None};direct(t,n,tag,PRESENTATION).and_then(|v|direct(t,v,"cNvPr",PRESENTATION))}
fn literal_fill(t:&Tree,n:usize)->Value{
 let Some(sp)=direct(t,n,"spPr",PRESENTATION)else{return Value::Null;};let chosen=t.nodes[sp].children.iter().copied().filter(|&v|t.namespace(v)==Some(DRAWING)&&matches!(local(&t.nodes[v].name),"solidFill"|"noFill"|"gradFill"|"pattFill"|"blipFill"|"grpFill")).collect::<Vec<_>>();
 let [f]=chosen.as_slice()else{return Value::Null;};let colors=t.nodes[*f].children.iter().filter(|&&v|t.namespace(v)==Some(DRAWING)).map(|&v|json!({"originalColorElement":local(&t.nodes[v].name),"originalAttributes":t.nodes[v].attrs,"actualColorModifierElements":t.nodes[v].children.iter().map(|&m|json!({"element":local(&t.nodes[m].name),"attributes":t.nodes[m].attrs})).collect::<Vec<_>>() })).collect::<Vec<_>>();json!({"literalFillElement":local(&t.nodes[*f].name),"literalColorOrFillChildren":colors,"renderedColorEstablished":false})
}
fn scan(t:&Tree,parent:usize,chain:&str,map:Option<Map>,raw:&[u8],slide:&Value,rows:&mut Vec<Value>,budget:&mut asterion_store::owned_inference::Budget,c:&AtomicBool)->Result<(),String>{
 let mut ordinal=0usize;
 for &i in &t.nodes[parent].children{stop(c)?;let kind=local(&t.nodes[i].name);let ns=t.namespace(i).unwrap_or("");if ns==PRESENTATION&&matches!(kind,"nvGrpSpPr"|"grpSpPr"){continue;}ordinal+=1;let occurrence=if chain.is_empty(){ordinal.to_string()}else{format!("{chain}.{ordinal}")};
  let supported=ns==PRESENTATION&&matches!(kind,"sp"|"pic"|"grpSp"|"graphicFrame"|"cxnSp");let tag=if supported{kind}else{"unsupported-original-element"};let meta=if supported{direct_meta(t,i,kind)}else{None};let id=meta.and_then(|m|t.attr(m,"id"));
  let transform=if supported{exact_transform(t,i,kind)}else{None};let (mut rect,mut child_map)=(None,None);if let (Some(n),Some(m))=(transform,map){if axis_aligned(t,n){if let (Some((x,y)),Some((w,h)))=(pair(t,n,"off","x","y"),pair(t,n,"ext","cx","cy")){if w>0&&h>0{rect=m.rect(x,y,w,h);if kind=="grpSp"{if let(Some((cx,cy)),Some((cw,ch)))=(pair(t,n,"chOff","x","y"),pair(t,n,"chExt","cx","cy")){child_map=m.group(x,y,w,h,cx,cy,cw,ch);}}}}}}
  let text=if tag=="sp"{slide["shapes"].as_array().into_iter().flatten().find(|v|id.is_some_and(|id|v["shapeId"]==id)).map(|v|v["text"].clone())}else{None};
  let crop=if tag=="pic"{direct(t,i,"blipFill",PRESENTATION).and_then(|v|direct(t,v,"srcRect",DRAWING)).map(|n|t.nodes[n].attrs.clone())}else{None};
  let range=raw.get(t.nodes[i].start..t.nodes[i].end).ok_or_else(||fail("exact original slide element span"))?;
  let row=json!({"occurrencePath":occurrence,"parentOccurrencePath":if chain.is_empty(){None}else{Some(chain)},"sourceSiblingOrdinal":ordinal,"originalElementNamespace":ns,"originalElementName":kind,"actualSourceElementKind":tag,
     "originalShapeId":id,"originalShapeName":meta.and_then(|m|t.attr(m,"name")),"originalShapeDescription":meta.and_then(|m|t.attr(m,"descr")),"originalSlideXmlByteSpan":[t.nodes[i].start,t.nodes[i].end],"originalSlideElementSha256":hash(range),
     "literalLocalTransform":transform.map(|n|literal_transform(t,n)),"actualDeclaredAbsoluteSlideBoundsEmu":rect,"originalTextFromExistingNativeShapeObservation":text,"literalOriginalPictureCrop":crop,"literalOriginalFill":literal_fill(t,i),"actualRenderedAppearanceEstablished":false});
  let cost=super::super::engineering::resident_bytes(&row)?.saturating_mul(2);budget.reserve(cost).map_err(|e|e.to_string())?;budget.charge(range.len()as u64+1,c).map_err(|e|e.to_string())?;rows.push(row);
  if tag=="grpSp"{scan(t,i,&occurrence,child_map,raw,slide,rows,budget,c)?;}
 }
 Ok(())
}
pub(super) fn observe(p:&Package,model:&Value,budget:&mut asterion_store::owned_inference::Budget,c:&AtomicBool)->Result<Value,String>{
 let main=relation_kind(&relations(p,"")?,"officeDocument")?;let pres=part_tree(p,&main,PRESENTATION,"presentation")?;
 let size=direct(&pres,pres.root,"sldSz",PRESENTATION).and_then(|n|Some((pres.attr(n,"cx")?.parse::<u64>().ok()?,pres.attr(n,"cy")?.parse::<u64>().ok()?))).filter(|(w,h)|*w>0&&*h>0);
 let mut compositions=Vec::new();for(ordinal,slide)in model["slides"].as_array().into_iter().flatten().enumerate(){stop(c)?;let path=required(slide,"part")?;let raw=p.get(path).ok_or_else(||fail("original slide bytes missing"))?;let t=part_tree(p,path,PRESENTATION,"sld")?;let tree=direct(&t,t.root,"cSld",PRESENTATION).and_then(|n|direct(&t,n,"spTree",PRESENTATION));let mut elements=Vec::new();
  let Some(tree)=tree else{compositions.push(json!({"slideOrdinal":ordinal+1,"slideId":slide["slideId"],"slidePart":path,"slidePartSha256":slide["partSha256"],"state":"original-shape-tree-unresolved","originalSlideExtentEmu":size,"actualSourceElements":[],"actualRenderedAppearanceEstablished":false}));continue;};
  let root_transform=exact_transform(&t,tree,"grpSp");let identity=Map{sx:1.,sy:1.,dx:0.,dy:0.};let root_map=if let Some(k)=root_transform{if !axis_aligned(&t,k){None}else{match (pair(&t,k,"off","x","y"),pair(&t,k,"ext","cx","cy"),pair(&t,k,"chOff","x","y"),pair(&t,k,"chExt","cx","cy")){(Some((0,0)),Some((0,0)),Some((0,0)),Some((0,0)))=>Some(identity),(Some((x,y)),Some((w,h)),Some((cx,cy)),Some((cw,ch)))=>identity.group(x,y,w,h,cx,cy,cw,ch),_=>None}}}else{Some(identity)};
  let state=match scan(&t,tree,"",root_map,raw,slide,&mut elements,budget,c){Ok(())=>"original-shape-tree-observed",Err(e)if e.starts_with("E_CANCELLED")=>return Err(e),Err(e)if e.starts_with("E_RESOURCE")||e.starts_with("E_BUDGET")||e.starts_with("E_LIMIT")=>"original-shape-tree-resource-partial",Err(e)=>return Err(e)};
  let mut counts=BTreeMap::<String,usize>::new();for row in &elements{if let Some(id)=row["originalShapeId"].as_str(){*counts.entry(id.into()).or_default()+=1;}}
  for row in &mut elements{let unique=state=="original-shape-tree-observed"&&row["originalShapeId"].as_str().is_some_and(|id|counts.get(id)==Some(&1));row["actualOriginalShapeIdUniqueWithinSlide"]=json!(unique);}
  let layout=relations(p,path).ok().and_then(|r|relation_kind(&r,"slideLayout").ok()).and_then(|part|p.get(&part).map(|raw|json!({"originalLayoutPart":part,"originalLayoutPartSha256":hash(raw),"inheritedLayoutAppearanceEstablished":false})));
  compositions.push(json!({"slideOrdinal":ordinal+1,"slideId":slide["slideId"],"slidePart":path,"slidePartSha256":slide["partSha256"],"state":state,"originalSlideExtentEmu":size,"originalSlideLayoutReference":layout,"literalOriginalRootShapeTreeTransform":root_transform.map(|n|literal_transform(&t,n)),"actualSourceElements":elements,"actualSourceElementTreeInventoryComplete":state=="original-shape-tree-observed","actualRenderedAppearanceEstablished":false}));
 }
 Ok(json!({"schema":"asterion.control.original-presentation-slide-compositions/1","actualSlides":compositions,"actualOriginalPresentationMainPart":main,"actualOriginalPresentationMainPartSha256":hash(p.get(&main).ok_or_else(||fail("original presentation main bytes"))?),"actualRenderedAppearanceEstablished":false,"externalEffectsAuthorized":false,"externalRetrievalPerformed":false}))
}

#[cfg(test)]mod tests{
 use super::*;
 #[test]fn ordered_geometry_keeps_group_transform_and_unknown_appearance_separate(){
  let slide=format!(r#"<p:sld xmlns:p="{PRESENTATION}" xmlns:a="{DRAWING}"><p:cSld><p:spTree><p:nvGrpSpPr/><p:grpSpPr/><p:sp><p:nvSpPr><p:cNvPr id="2" name="Left text"/></p:nvSpPr><p:spPr><a:xfrm><a:off x="10" y="20"/><a:ext cx="40" cy="50"/></a:xfrm></p:spPr></p:sp><p:grpSp><p:nvGrpSpPr><p:cNvPr id="3"/></p:nvGrpSpPr><p:grpSpPr><a:xfrm><a:off x="100" y="200"/><a:ext cx="200" cy="300"/><a:chOff x="5" y="10"/><a:chExt cx="100" cy="100"/></a:xfrm></p:grpSpPr><p:pic><p:nvPicPr><p:cNvPr id="4"/></p:nvPicPr><p:spPr><a:xfrm><a:off x="10" y="20"/><a:ext cx="20" cy="30"/></a:xfrm></p:spPr></p:pic><p:sp><p:nvSpPr><p:cNvPr id="5"/></p:nvSpPr><p:spPr><a:xfrm rot="60000"><a:off x="20" y="30"/><a:ext cx="10" cy="10"/></a:xfrm></p:spPr></p:sp></p:grpSp><p:graphicFrame><p:nvGraphicFramePr><p:cNvPr id="6"/></p:nvGraphicFramePr></p:graphicFrame></p:spTree></p:cSld></p:sld>"#);
  let tree=Tree::parse(&slide).unwrap();let st=direct(&tree,direct(&tree,tree.root,"cSld",PRESENTATION).unwrap(),"spTree",PRESENTATION).unwrap();let mut rows=Vec::new();let c=AtomicBool::new(false);let mut budget=asterion_store::owned_inference::Budget::new(1<<20,10000000);
  scan(&tree,st,"",Some(Map{sx:1.,sy:1.,dx:0.,dy:0.}),slide.as_bytes(),&json!({"shapes":[{"shapeId":"2","text":"Exact source text"}]}),&mut rows,&mut budget,&c).unwrap();
  assert_eq!(rows.len(),5);assert_eq!(rows[0]["occurrencePath"],"1");assert_eq!(rows[0]["originalTextFromExistingNativeShapeObservation"],"Exact source text");assert_eq!(rows[0]["actualDeclaredAbsoluteSlideBoundsEmu"],json!([10.,20.,50.,70.]));assert_eq!(rows[2]["occurrencePath"],"2.1");assert_eq!(rows[2]["actualDeclaredAbsoluteSlideBoundsEmu"],json!([110.,230.,150.,320.]));assert_eq!(rows[3]["actualDeclaredAbsoluteSlideBoundsEmu"],Value::Null);assert_eq!(rows[4]["actualSourceElementKind"],"graphicFrame");assert_eq!(rows[4]["actualRenderedAppearanceEstablished"],false);assert_eq!(rows[2]["originalSlideElementSha256"],hash(&slide.as_bytes()[rows[2]["originalSlideXmlByteSpan"][0].as_u64().unwrap() as usize..rows[2]["originalSlideXmlByteSpan"][1].as_u64().unwrap() as usize]));
 }
}
