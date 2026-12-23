//! Derive compositional acquisition observations from independent, attributed
//! paraphrase pairs and exact native inner-surface proofs. No task-specific
//! wrapper table, external model, invented syntax annotation, or activation.
use super::*;
use std::collections::BTreeSet;

const SCHEMA:&str="asterion.control.paraphrase-alignment-cursor/1";
#[derive(Clone,Debug,Serialize,Deserialize)]
#[serde(rename_all="camelCase")]
struct State{schema:String,binding:String,cursor:usize,observations:Vec<Value>,receipts:Vec<Value>,#[serde(default,skip_serializing_if="Vec::is_empty")] evaluations:Vec<Value>,pending:Option<Value>,work:u64,digest:String}
/// The host renews the total physical native grant. A child request is
/// measured only within its residual workspace, so translate it through
/// every retained outer frame rather than reporting a smaller grant.
fn lift_memory(mut blocker:Value,reserved:u64)->Value{
    for key in ["minimumMemoryBytes","requestedMemoryBytes"]{
        if let Some(bytes)=blocker[key].as_u64(){blocker[key]=json!(bytes.saturating_add(reserved));}
    }
    blocker
}
fn seal(s:&mut State)->Result<(),String>{s.digest.clear();s.digest=digest("control.paraphrase-alignment-cursor",&serde_json::to_value(&*s).map_err(|e|e.to_string())?)?;Ok(())}
fn locate_unique(needle:&str,surface:&str)->Result<Option<(usize,usize,String)>,String>{
    let mut variants=vec![needle.to_owned()];
    if let Some(first)=needle.chars().next().filter(|ch|ch.is_ascii_alphabetic()){
        let changed=if first.is_ascii_uppercase(){first.to_ascii_lowercase()}else{first.to_ascii_uppercase()};
        variants.push(format!("{changed}{}",&needle[first.len_utf8()..]));
    }
    let mut candidates=vec![];
    for variant in variants{for(start,_)in surface.match_indices(&variant){
        let end=start+variant.len();
        if variant.chars().next().is_some_and(|c|c.is_ascii_alphanumeric())&&surface[..start].chars().next_back().is_some_and(|c|c.is_ascii_alphanumeric()){continue;}
        if variant.chars().next_back().is_some_and(|c|c.is_ascii_alphanumeric())&&surface[end..].chars().next().is_some_and(|c|c.is_ascii_alphanumeric()){continue;}
        candidates.push((start,end,variant.clone()));
    }}
    if candidates.len()>1{return Err("E_LANGUAGE_ALIGNMENT: ambiguous retained original role surface".into());}Ok(candidates.pop())
}
fn exact_wrapper(inner:&str,outer:&str)->Result<Option<(usize,usize,String)>,String>{
    let Some((start,end,matched))=locate_unique(inner,outer)?else{return Ok(None);};
    if start==0&&end==outer.len(){return Err("E_LANGUAGE_ALIGNMENT: no new original wrapper surface".into());}
    if inner.chars().count()!=matched.chars().count(){return Err("E_LANGUAGE_ALIGNMENT: inner surface offsets changed".into());}
    Ok(Some((start,end,matched)))
}
fn span_pair(value:&Value)->Result<(usize,usize),String>{
    let pair=value.as_array().filter(|v|v.len()==2).ok_or("E_LANGUAGE_ALIGNMENT: exact source span")?;
    let a=pair[0].as_u64().and_then(|v|usize::try_from(v).ok()).ok_or("E_LANGUAGE_ALIGNMENT: span start")?;
    let b=pair[1].as_u64().and_then(|v|usize::try_from(v).ok()).ok_or("E_LANGUAGE_ALIGNMENT: span end")?;
    if a>=b{return Err("E_LANGUAGE_ALIGNMENT: empty source span".into());}Ok((a,b))
}
fn shifted(value:&Value,offset:isize)->Result<Value,String>{
    let(a,b)=span_pair(value)?;
    Ok(json!([a.checked_add_signed(offset).ok_or("E_RESOURCE: shifted span")?,b.checked_add_signed(offset).ok_or("E_RESOURCE: shifted span")?]))
}
#[derive(Clone,Copy)]
struct Edit{start:usize,end:usize,delta:isize}
impl Edit{
    fn map(self,span:&Value)->Result<Value,String>{
        let(a,b)=span_pair(span)?;
        if b<=self.start{return Ok(span.clone());}
        if a>=self.end{return shifted(span,self.delta);}
        if a<=self.start&&b>=self.end{
            let end=b.checked_add_signed(self.delta).filter(|end|*end>a).ok_or("E_LANGUAGE_ALIGNMENT: replacement erases source span")?;
            return Ok(json!([a,end]));
        }
        Err("E_LANGUAGE_ALIGNMENT: a changed lexical surface crosses an original constituent boundary".into())
    }
}
/// A uniquely anchored change inside just one acquired lexical witness can
/// teach a new expression of that meaning. No synonym dictionary, inferred
/// owner intention, or rewritten source is used; the owner confirmed the
/// whole sentence equivalence and independent selection still must pass.
fn lexical_replacement(inner:&str,outer:&str,aligned:&BTreeMap<String,&Value>)->Result<Option<AlignmentPlan>,String>{
    let original=inner.chars().collect::<Vec<_>>();let revised=outer.chars().collect::<Vec<_>>();
    let prefix=original.iter().zip(&revised).take_while(|(a,b)|a==b).count();
    let suffix=original[prefix..].iter().rev().zip(revised[prefix..].iter().rev()).take_while(|(a,b)|a==b).count();
    let end=original.len()-suffix;let changed_end=revised.len()-suffix;
    if prefix==end&&prefix==changed_end{return Ok(None);}
    let delta=isize::try_from(revised.len()).ok().and_then(|n|isize::try_from(original.len()).ok().and_then(|o|n.checked_sub(o))).ok_or("E_RESOURCE: lexical replacement delta")?;
    let edit=Edit{start:prefix,end,delta};
    let mut witnesses=vec![];
    for (id,row) in aligned{
        let lexical=&row["lexical"];if lexical.is_null(){continue;}
        let(a,b)=span_pair(&lexical["characterSpan"])?;
        // Inserting at a boundary is ambiguous between adjacent roles. A
        // replacement must lie in an actual lexical span, not punctuation.
        if a<=prefix&&end<=b&&(prefix<end||(a<prefix&&prefix<b)){
            let mapped=edit.map(&lexical["characterSpan"])?;let(c,d)=span_pair(&mapped)?;
            let old=original.get(a..b).ok_or("E_LANGUAGE_ALIGNMENT: original lexical characters")?.iter().collect::<String>();
            let new=revised.get(c..d).ok_or("E_LANGUAGE_ALIGNMENT: replaced lexical characters")?.iter().collect::<String>();
            if lexical["surface"]!=old||new.trim()!=new||new.is_empty()||new.chars().any(|ch|ch.is_control())||new==old{continue;}
            witnesses.push((id.clone(),json!({"node":id,"lexeme":lexical["lexeme"],"oldCharacterSpan":[a,b],"newCharacterSpan":[c,d],"originalSurface":old,"newSurface":new})));
        }
    }
    if witnesses.len()!=1{return Ok(None);}
    let(node,witness)=witnesses.remove(0);
    // Reject a partly overlapping tree before deriving any annotation.
    for row in aligned.values(){for span in array(row,"characterSpans")?{edit.map(span)?;}if !row["lexical"].is_null(){edit.map(&row["lexical"]["characterSpan"])?;}}
    Ok(Some(AlignmentPlan::LexicalReplacement{edit,node,witness}))
}
#[derive(Clone,Debug)]
struct SlotAlignment{old:(usize,usize),new:(usize,usize),unchanged:bool}
fn map_slot_boundary(position:usize,slots:&[SlotAlignment])->Result<usize,String>{
    let mut delta=0isize;
    for slot in slots{
        if position<slot.old.0{break;}
        if position==slot.old.0{return Ok(slot.new.0);}
        if position<slot.old.1{
            if !slot.unchanged{return Err("E_LANGUAGE_ALIGNMENT: changed lexical form contains an ungrounded constituent boundary".into());}
            return slot.new.0.checked_add(position-slot.old.0).ok_or("E_RESOURCE: lexical boundary".into());
        }
        if position==slot.old.1{return Ok(slot.new.1);}
        delta=isize::try_from(slot.new.1).ok().and_then(|n|isize::try_from(slot.old.1).ok().and_then(|o|n.checked_sub(o))).ok_or("E_RESOURCE: lexical boundary delta")?;
    }
    position.checked_add_signed(delta).ok_or("E_RESOURCE: lexical mapped position".into())
}
fn map_slots(span:&Value,slots:&[SlotAlignment])->Result<Value,String>{
    let(a,b)=span_pair(span)?;let a=map_slot_boundary(a,slots)?;let b=map_slot_boundary(b,slots)?;
    if a>=b{return Err("E_LANGUAGE_ALIGNMENT: multiple lexical changes erase a constituent".into());}Ok(json!([a,b]))
}
fn usable_lexical_surface(text:&str)->bool{!text.is_empty()&&text.trim()==text&&!text.chars().any(|ch|ch.is_control())}
/// Exact preserved non-lexical gaps permit independently confirmed changes
/// to multiple acquired forms without assuming a fixed sentence length.
/// Earliest and latest feasible segmentations must agree. Ambiguous changes
/// or wholly unanchored role permutations remain unresolved.
fn multiple_lexical_replacements(inner:&str,outer:&str,aligned:&BTreeMap<String,&Value>)->Result<Option<AlignmentPlan>,String>{
    let mut original=vec![];
    for(id,row)in aligned{let lexical=&row["lexical"];if lexical.is_null(){continue;}
        let(a,b)=span_pair(&lexical["byteSpan"])?;let(c,d)=span_pair(&lexical["characterSpan"])?;
        let Some(surface)=inner.get(a..b)else{return Err("E_LANGUAGE_ALIGNMENT: original lexical byte span".into());};
        if lexical["surface"]!=surface{return Err("E_LANGUAGE_ALIGNMENT: original lexical surface changed".into());}
        original.push((a,b,c,d,id.as_str(),lexical));
    }
    original.sort_by_key(|row|(row.0,row.1));
    if original.len()<2||original.windows(2).any(|p|p[0].1>=p[1].0){return Ok(None);}
    let first=original.first().ok_or("E_LANGUAGE_ALIGNMENT: lexical anchor")?;let last=original.last().ok_or("E_LANGUAGE_ALIGNMENT: lexical anchor")?;
    let prefix=&inner[..first.0];let suffix=&inner[last.1..];
    if !outer.starts_with(prefix)||!outer.ends_with(suffix)||prefix.len().saturating_add(suffix.len())>=outer.len(){return Ok(None);}
    let start=prefix.len();let end=outer.len()-suffix.len();let gaps=original.windows(2).map(|p|&inner[p[0].1..p[1].0]).collect::<Vec<_>>();
    let mut front=vec![];let mut at=start;
    for gap in &gaps{
        let Some((relative,_))=outer[at..end].match_indices(*gap).find(|(i,_)|usable_lexical_surface(&outer[at..at+*i]))else{return Ok(None);};
        let stop=at+relative;front.push((at,stop));at=stop+gap.len();
    }
    if !usable_lexical_surface(&outer[at..end]){return Ok(None);}front.push((at,end));
    let mut back=vec![];at=end;
    for gap in gaps.iter().rev(){
        let Some((relative,_))=outer[start..at].rmatch_indices(*gap).find(|(i,_)|usable_lexical_surface(&outer[start+*i+gap.len()..at]))else{return Ok(None);};
        let stop=start+relative;back.push((stop+gap.len(),at));at=stop;
    }
    if !usable_lexical_surface(&outer[start..at]){return Ok(None);}back.push((start,at));back.reverse();
    if front!=back||front.len()!=original.len(){return Ok(None);}
    let mut slots=vec![];let mut witnesses=vec![];let mut unchanged=0usize;
    for(row,(a,b))in original.iter().zip(front){
        let old=&inner[row.0..row.1];let new=&outer[a..b];let c=outer[..a].chars().count();let d=c+new.chars().count();
        let same=old==new;if !same&&original.iter().any(|other|other.4!=row.4 && &inner[other.0..other.1]==new){return Ok(None);}
        if same{unchanged+=1;}else{witnesses.push(json!({"node":row.4,"lexeme":row.5["lexeme"],"oldCharacterSpan":[row.2,row.3],"newCharacterSpan":[c,d],"originalSurface":old,"newSurface":new}));}
        slots.push(SlotAlignment{old:(row.2,row.3),new:(c,d),unchanged:same});
    }
    if unchanged==0||witnesses.len()<2{return Ok(None);}
    for row in aligned.values(){for span in array(row,"characterSpans")?{map_slots(span,&slots)?;}if !row["lexical"].is_null(){map_slots(&row["lexical"]["characterSpan"],&slots)?;}}
    Ok(Some(AlignmentPlan::MultipleLexicalReplacement{slots,witnesses}))
}
enum AlignmentPlan{
    Wrapper{start:usize,end:usize,matched:String,offset:isize},
    Rearranged{shifts:BTreeMap<String,isize>,root_lexical:Option<Value>,anchors:Vec<Value>},
    LexicalReplacement{edit:Edit,node:String,witness:Value},
    MultipleLexicalReplacement{slots:Vec<SlotAlignment>,witnesses:Vec<Value>},
}
fn rearrange(inner:&str,outer:&str,tree:&Value,aligned:&BTreeMap<String,&Value>)->Result<AlignmentPlan,String>{
    let root=text(tree,"root")?;let mut nodes=BTreeMap::new();for node in array(tree,"nodes")?{nodes.insert(text(node,"id")?.to_owned(),node);}
    let root_node=nodes.get(root).ok_or("E_LANGUAGE_ALIGNMENT: original root")?;
    let root_alignment=aligned.get(root).ok_or("E_LANGUAGE_ALIGNMENT: original root span")?;
    let mut shifts=BTreeMap::new();let mut anchors=vec![];let mut ranges=vec![];
    for edge in array(root_node,"children")?{
        let id=text(edge,"id")?;let row=aligned.get(id).ok_or("E_LANGUAGE_ALIGNMENT: original child span")?;
        let source_spans=array(row,"byteSpans")?;let char_spans=array(row,"characterSpans")?;
        if source_spans.len()!=1||char_spans.len()!=1{return Err("E_LANGUAGE_ALIGNMENT: rearranging a discontinuous child requires a segmented alignment".into());}
        let (a,b)=span_pair(&source_spans[0])?;let (ca,cb)=span_pair(&char_spans[0])?;
        let needle=inner.get(a..b).ok_or("E_LANGUAGE_ALIGNMENT: original child surface")?;
        let(start,end,matched)=locate_unique(needle,outer)?.ok_or("E_LANGUAGE_ALIGNMENT: original semantic child surface missing in new wording")?;
        if needle.chars().count()!=matched.chars().count(){return Err("E_LANGUAGE_ALIGNMENT: child character mapping changed".into());}
        let target=outer[..start].chars().count();let delta=isize::try_from(target).ok().and_then(|x|isize::try_from(ca).ok().and_then(|a|x.checked_sub(a))).ok_or("E_RESOURCE: child source shift")?;
        let mut pending=vec![id.to_owned()];
        while let Some(node_id)=pending.pop(){
            if shifts.insert(node_id.clone(),delta).is_some(){return Err("E_LANGUAGE_ALIGNMENT: overlapping original semantic child ownership".into());}
            let original=aligned.get(&node_id).ok_or("E_LANGUAGE_ALIGNMENT: descendant source alignment")?;
            for span in array(original,"characterSpans")?{let(a,b)=span_pair(span)?;if a<ca||b>cb{return Err("E_LANGUAGE_ALIGNMENT: descendant lies outside retained child source span".into());}}
            for child in array(nodes.get(&node_id).ok_or("E_LANGUAGE_ALIGNMENT: missing descendant proof node")?,"children")?{pending.push(text(child,"id")?.to_owned());}
        }
        ranges.push((start,end));anchors.push(json!({"role":edge["role"],"node":id,"originalByteSpan":[a,b],"newByteSpan":[start,end],"actualSurface":matched}));
    }
    let mut root_lexical=None;
    if root_node["lexeme"].is_string(){
        let lexical=&root_alignment["lexical"];let needle=text(lexical,"surface")?;
        let(start,end,matched)=locate_unique(needle,outer)?.ok_or("E_LANGUAGE_ALIGNMENT: original relation lexical surface missing in new wording")?;
        if needle.chars().count()!=matched.chars().count(){return Err("E_LANGUAGE_ALIGNMENT: relation character mapping changed".into());}
        let a=outer[..start].chars().count();root_lexical=Some(json!([a,a+matched.chars().count()]));
        ranges.push((start,end));anchors.push(json!({"role":"$lexical","lexeme":root_node["lexeme"],"originalByteSpan":lexical["byteSpan"],"newByteSpan":[start,end],"actualSurface":matched}));
    }
    ranges.sort_unstable();
    if anchors.len()<2||ranges.windows(2).any(|p|p[0].1>p[1].0)||shifts.len()+1!=nodes.len(){return Err("E_LANGUAGE_ALIGNMENT: unique independent nonoverlapping original roles required".into());}
    Ok(AlignmentPlan::Rearranged{shifts,root_lexical,anchors})
}
fn semantic_paths(value:&Value,path:&str,out:&mut serde_json::Map<String,Value>){
    if value.as_object().is_some_and(|v|v.len()==1){
        if let Some(child)=value["$child"].as_str(){out.insert(path.into(),json!(child));return;}
        if value["$lexical"]==true{out.insert(path.into(),json!("$lexical"));return;}
        if value.get("$literal").is_some()||value.get("$extend").is_some(){return;}
    }
    match value{
        Value::Object(rows)=>for(key,row)in rows{semantic_paths(row,&format!("{path}/{}",key.replace('~',"~0").replace('/',"~1")),out);},
        Value::Array(rows)=>for(i,row)in rows.iter().enumerate(){semantic_paths(row,&format!("{path}/{i}"),out);},
        _=>{}
    }
}
fn validate_sources(pairs:&[Value])->Result<(),String>{
    let mut fit=BTreeSet::new();let mut selection=BTreeSet::new();let mut evaluation=BTreeSet::new();let mut ids=BTreeSet::new();let mut fit_surfaces=BTreeSet::new();let mut selection_surfaces=BTreeSet::new();let mut evaluation_surfaces=BTreeSet::new();
    for row in pairs{
        if !ids.insert(text(row,"id")?.to_owned()){return Err("E_SCOPE: duplicate paraphrase observation identity".into());}
        let mut roots=BTreeSet::new();
        for field in ["sourceWork","innerSource","outerSource","confirmationSource"]{
            let value=text(row,field)?;if value.trim().is_empty()||!roots.insert(value.to_owned()){return Err("E_SCOPE: independently attributed original and confirmation sources required".into());}
        }
        let partition=text(row,"partition")?;let set=match partition{"fit"=>&mut fit,"selection"=>&mut selection,"evaluation"=>&mut evaluation,_=>return Err("E_SCOPE: fit, independent selection or additional transfer evaluation partition".into())};
        set.extend(roots);
        let surfaces=match partition{"fit"=>&mut fit_surfaces,"selection"=>&mut selection_surfaces,_=>&mut evaluation_surfaces};surfaces.insert(text(row,"outerText")?.to_owned());
    }
    if fit.is_empty()||selection.is_empty()||!fit.is_disjoint(&selection)||!fit_surfaces.is_disjoint(&selection_surfaces)||!fit.is_disjoint(&evaluation)||!selection.is_disjoint(&evaluation)||!fit_surfaces.is_disjoint(&evaluation_surfaces)||!selection_surfaces.is_disjoint(&evaluation_surfaces){return Err("E_SCOPE: paraphrase fit, selection and additional evaluation sources must be disjoint".into());}Ok(())
}
fn verified_proof<'a>(model:&LanguageModel,pair:&'a Value,proof:&'a Value)->Result<(&'a Value,Value),String>{
    let verified=if let Some(expected)=pair.get("verifiedMeaning").filter(|v|!v.is_null()){expected}else if pair["confirmedEquivalent"]==true{&proof["meaning"]}else{return Err("E_LANGUAGE_ALIGNMENT: independently confirmed equivalent meaning required".into());};
    if proof["surfaceReplayed"]!=true||proof["meaning"]!=*verified{return Err("E_LANGUAGE_ALIGNMENT: exact inner semantic proof does not match independently confirmed outer meaning".into());}
    let receipt=&proof["sourceAlignment"];
    if receipt["schema"]!="asterion.control.acquired-source-alignment/1"||receipt["complete"]!=true||
        receipt["surfaceScope"]!="exact-original-surface"||receipt["surfaceSha256"]!=asterion_store::persistence::hash(text(pair,"innerText")?.as_bytes())||receipt["modelRevision"]!=model.revision{
        return Err("E_LANGUAGE_ALIGNMENT: original source-aligned proof not available".into());
    }
    let mut body=receipt.clone();let pin=body.as_object_mut().ok_or("E_LANGUAGE_ALIGNMENT: source receipt")?.remove("digest").ok_or("E_LANGUAGE_ALIGNMENT: source receipt digest")?;
    if pin!=digest("control.acquired-source-alignment",&body)?{return Err("E_LANGUAGE_ALIGNMENT: source alignment changed".into());}
    Ok((verified,pin))
}
/// An extra independently confirmed unfamiliar combination needs a semantic
/// target, not an invented tree. It never enters grammar fitting or the
/// original annotated selection gate, which is still mandatory.
fn independent_evaluation(model:&LanguageModel,pair:&Value,proof:&Value)->Result<(Value,Value),String>{
    let (meaning,pin)=verified_proof(model,pair,proof)?;
    let outer=text(pair,"outerText")?;let inner=text(pair,"innerText")?;
    if outer==inner||outer.trim().is_empty(){return Err("E_LANGUAGE_ALIGNMENT: new original independent evaluation wording required".into());}
    let row=json!({"id":pair["id"],"sourceWork":pair["sourceWork"],"sourceRoot":pair["outerSource"],"sourceRoots":[pair["innerSource"].clone(),pair["outerSource"].clone(),pair["confirmationSource"].clone()],
        "text":outer,"language":pair["language"],"meaning":meaning});
    let receipt=json!({"id":pair["id"],"innerSource":pair["innerSource"],"outerSource":pair["outerSource"],"confirmationSource":pair["confirmationSource"],
        "innerSourceAlignmentDigest":pin,"outerSha256":asterion_store::persistence::hash(outer.as_bytes()),"verifiedMeaning":meaning,"alignmentMode":"independent-meaning-only","newWrapperDiscovered":false,"activationAuthorized":false,"usedForFitting":false});
    Ok((row,receipt))
}
fn observation(model:&LanguageModel,pair:&Value,proof:&Value)->Result<(Value,Value),String>{
    let inner=text(pair,"innerText")?;let outer=text(pair,"outerText")?;let language=text(pair,"language")?;
    let (verified,pin)=verified_proof(model,pair,proof)?;let receipt=&proof["sourceAlignment"];
    let total=outer.chars().count();let tree=&proof["tree"];let root=text(tree,"root")?;let mut aligned=BTreeMap::new();
    for row in array(receipt,"nodes")?{if aligned.insert(text(row,"node")?.to_owned(),row).is_some(){return Err("E_LANGUAGE_ALIGNMENT: duplicate aligned proof node".into());}}
    let plan=if let Some((start,end,matched))=exact_wrapper(inner,outer)?{
        AlignmentPlan::Wrapper{start,end,matched,offset:isize::try_from(outer[..start].chars().count()).map_err(|_|"E_RESOURCE: wrapper source offset")?}
    }else if let Some(replacement)=lexical_replacement(inner,outer,&aligned)?{replacement}else if let Some(replacement)=multiple_lexical_replacements(inner,outer,&aligned)?{replacement}else{rearrange(inner,outer,tree,&aligned)?};
    let mut nodes=vec![];
    for node in array(tree,"nodes")?{
        let id=text(node,"id")?;let row=aligned.remove(id).ok_or("E_LANGUAGE_ALIGNMENT: original node alignment missing")?;
        if row["category"]!=node["category"]{return Err("E_LANGUAGE_ALIGNMENT: proof category changed".into());}
        let (offset,root_rearranged)=match &plan{AlignmentPlan::Wrapper{offset,..}=>(*offset,false),AlignmentPlan::Rearranged{shifts,..} if id!=root=>(*shifts.get(id).ok_or("E_LANGUAGE_ALIGNMENT: descendant shift missing")?,false),AlignmentPlan::Rearranged{..}=>(0,true),AlignmentPlan::LexicalReplacement{..}|AlignmentPlan::MultipleLexicalReplacement{..}=>(0,false)};
        let spans=if root_rearranged{vec![json!([0,total])]}else{array(row,"characterSpans")?.iter().map(|span|match &plan{AlignmentPlan::LexicalReplacement{edit,..}=>edit.map(span),AlignmentPlan::MultipleLexicalReplacement{slots,..}=>map_slots(span,slots),_=>shifted(span,offset)}).collect::<Result<Vec<_>,_>>()?};
        let mut features=node["features"].clone();features.as_object_mut().ok_or("E_LANGUAGE_ALIGNMENT: proof node feature map")?.remove(SEMANTIC_CORRESPONDENCE);
        let mut alignment=serde_json::Map::new();semantic_paths(&row["semanticRecipe"],"",&mut alignment);
        let mut value=json!({"id":id,"category":node["category"],"features":features,"children":node["children"],"lexeme":node["lexeme"],"spans":spans,"meaning":row["meaning"],"semanticAlignment":alignment});
        if let Some(lexeme)=node["lexeme"].as_str(){
            let lexical=&row["lexical"];
            if lexical["lexeme"]!=lexeme||lexical["meaning"]!=node["controlLexicalMeaning"]{return Err("E_LANGUAGE_ALIGNMENT: lexical semantic identity changed".into());}
            let declared=array(&model.grammar,"lexemes")?.iter().find(|r|r["id"]==lexeme).ok_or("E_LANGUAGE_ALIGNMENT: original lexical declaration")?;
            value["lemma"]=declared["lemma"].clone();value["language"]=declared["language"].clone();value["lexicalFeatures"]=node["controlLexicalForm"]["features"].clone();
            value["lexicalSpan"]=if root_rearranged{match &plan{AlignmentPlan::Rearranged{root_lexical,..}=>root_lexical.clone().ok_or("E_LANGUAGE_ALIGNMENT: new root lexical span")?,_=>return Err("E_LANGUAGE_ALIGNMENT: root rearrangement state".into())}}else{match &plan{AlignmentPlan::LexicalReplacement{edit,..}=>edit.map(&lexical["characterSpan"])? ,AlignmentPlan::MultipleLexicalReplacement{slots,..}=>map_slots(&lexical["characterSpan"],slots)?,_=>shifted(&lexical["characterSpan"],offset)?}};value["lexicalMeaning"]=lexical["meaning"].clone();
        }
        nodes.push(value);
    }
    if !aligned.is_empty(){return Err("E_LANGUAGE_ALIGNMENT: unused original aligned proof".into());}
    let mut observed_root=root.to_owned();
    let alignment_receipt;
    match plan{
        AlignmentPlan::Wrapper{start,end,matched,..}=>{
            let inner_root=nodes.iter().find(|node|node["id"]==root).ok_or("E_LANGUAGE_ALIGNMENT: original root missing")?;
            let category=inner_root["category"].clone();let features=inner_root["features"].clone();
            let wrapper="derived-wrapper-root";
            if nodes.iter().any(|node|node["id"]==wrapper){return Err("E_LANGUAGE_ALIGNMENT: wrapper root identity collision".into());}
            nodes.push(json!({"id":wrapper,"category":category,"features":features,"children":[{"role":"inner","id":root}],"lexeme":null,"spans":[[0,total]],"meaning":verified,"semanticAlignment":{"":"inner"}}));
            observed_root=wrapper.into();alignment_receipt=json!({"alignmentMode":"wrapper","innerByteSpanInOuter":[start,end],"actualInnerSurface":matched,"caseVariant":matched!=inner,"newWrapperDiscovered":true});
        },
        AlignmentPlan::Rearranged{anchors,..}=>{alignment_receipt=json!({"alignmentMode":"root-role-rearrangement","anchors":anchors,"newWrapperDiscovered":false});},
        AlignmentPlan::LexicalReplacement{node,witness,..}=>{alignment_receipt=json!({"alignmentMode":"single-lexical-replacement","changedNode":node,"lexicalWitness":witness,"newWrapperDiscovered":false});},
        AlignmentPlan::MultipleLexicalReplacement{witnesses,..}=>{alignment_receipt=json!({"alignmentMode":"multiple-lexical-replacements","lexicalWitnesses":witnesses,"newWrapperDiscovered":false});}
    }
    let roots=["innerSource","outerSource","confirmationSource"].iter().map(|key|pair[*key].clone()).collect::<Vec<_>>();
    let row=json!({"id":pair["id"],"sourceWork":pair["sourceWork"],"sourceRoots":roots,"partition":pair["partition"],"language":language,"text":outer,"events":[],"tree":{"root":observed_root,"nodes":nodes}});
    let mut derivation=json!({"id":pair["id"],"innerSource":pair["innerSource"],"outerSource":pair["outerSource"],"confirmationSource":pair["confirmationSource"],
        "innerSourceAlignmentDigest":pin,"outerSha256":asterion_store::persistence::hash(outer.as_bytes()),"verifiedMeaning":verified,"activationAuthorized":false});
    derivation.as_object_mut().ok_or("E_LANGUAGE_ALIGNMENT: derivation receipt")?.extend(alignment_receipt.as_object().ok_or("E_LANGUAGE_ALIGNMENT: alignment receipt")?.clone());

    Ok((row,derivation))
}
pub(super) fn derive(q:&Value,cancel:&AtomicBool)->Result<Value,String>{
    let model=read_model(q)?;let pairs=array(q,"pairs")?;validate_sources(pairs)?;
    let binding=digest("control.paraphrase-alignment-input",&json!({"model":model.revision,"pairs":pairs}))?;
    let mut s=if let Some(cp)=q.get("checkpoint"){
        let mut s:State=serde_json::from_value(cp.clone()).map_err(|e|format!("E_CHECKPOINT: paraphrase alignment {e}"))?;let expected=s.digest.clone();seal(&mut s)?;
        if s.digest!=expected||s.schema!=SCHEMA||s.binding!=binding||s.cursor!=s.observations.len().saturating_add(s.evaluations.len())||s.cursor!=s.receipts.len()||s.cursor>pairs.len(){return Err("E_REVISION: paraphrase alignment source changed".into());}s
    }else{State{schema:SCHEMA.into(),binding,cursor:0,observations:vec![],receipts:vec![],evaluations:vec![],pending:None,work:0,digest:String::new()}};
    let budget=q["grant"]["work"].as_u64().unwrap_or(100000);let memory=q["grant"]["memoryBytes"].as_u64().unwrap_or(256<<20);let mut used=0;let mut blocker=Value::Null;
    while s.cursor<pairs.len(){
        if cancel.load(Ordering::Acquire){blocker=json!({"kind":"interrupted"});break;}
        let remaining=budget.saturating_sub(used);if remaining==0{blocker=json!({"kind":"work"});break;}
        let reserved=crate::cognition::engineering::resident_bytes(&json!(s))?.saturating_mul(4).saturating_add(crate::cognition::engineering::resident_bytes(q)?.saturating_mul(2));
        if reserved>=memory{blocker=json!({"kind":"memory","minimumMemoryBytes":reserved.saturating_add(1)});break;}
        let pair=&pairs[s.cursor];
        let mut child_grant=q.get("grant").cloned().unwrap_or_else(||json!({}));child_grant["work"]=json!(remaining);child_grant["memoryBytes"]=json!(memory-reserved);let mut request=json!({"model":q["model"],"text":pair["innerText"],"language":pair["language"],"retainAcquisitionAlignment":true,"grant":child_grant});
        if let Some(cp)=&s.pending{request["checkpoint"]=cp.clone();}
        let result=parser::parse_single(&request,cancel)?;
        let work=result["progress"]["grantWork"].as_u64().ok_or("E_LANGUAGE_INVARIANT: inner native proof work")?;
        let charged=if result["state"]!="suspended"{work.max(1)}else{work};
        used=used.checked_add(charged).filter(|used|*used<=budget).ok_or("E_RESOURCE: paraphrase proof work")?;s.work=s.work.checked_add(charged).ok_or("E_RESOURCE: paraphrase work counter")?;
        if result["state"]=="suspended"{
            s.pending=Some(result["checkpoint"].clone());
            // Same exact primitive/read shortfall translation used by the
            // retained integration proof. The child grant is only residual.
            blocker=integration::child_blocker(&result,memory-reserved,reserved,&request["grant"]);
            break;
        }
        if result["state"]!="understood"||result["interpretations"].as_array().is_none_or(|rows|rows.len()!=1){return Err("E_LANGUAGE_ALIGNMENT: independently confirmed inner utterance has no unique native source proof".into());}
        let evaluation=pair["partition"]=="evaluation";
        let(row,receipt)=if evaluation{independent_evaluation(&model,pair,&result["interpretations"][0])?}else{observation(&model,pair,&result["interpretations"][0])?};
        if evaluation{s.evaluations.push(row);}else{s.observations.push(row);}s.receipts.push(receipt);s.pending=None;s.cursor+=1;
    }
    let complete=s.cursor==pairs.len();let checkpoint=if complete{Value::Null}else{seal(&mut s)?;serde_json::to_value(&s).map_err(|e|e.to_string())?};
    Ok(json!({"schema":"asterion.control.paraphrase-observations/1","state":if complete{"derived"}else{"suspended"},"complete":complete,
        "observations":if complete{json!(s.observations)}else{Value::Null},"transferEvaluations":if complete{json!(s.evaluations)}else{Value::Null},"derivationReceipts":s.receipts,"checkpoint":checkpoint,"blocker":blocker,
        "progress":{"grantWork":used,"totalWork":s.work,"pairsProcessed":s.cursor},"candidateActivationAuthorized":false,"independentQualificationEstablished":false,"externalEffectsAuthorized":false}))
}

/// Carry the derived original observations directly into the existing
/// independent grammar integration gate. The host can submit confirmed
/// utterance pairs; it does not have to author parse trees or orchestrate
/// separate model-learning requests.
pub(super) fn integrate_pairs(q:&Value,cancel:&AtomicBool)->Result<Value,String>{
    if q.get("observations").is_some(){return Err("E_LANGUAGE_ALIGNMENT: choose original annotated observations or confirmed paraphrase pairs".into());}
    let model=read_model(q)?;
    // Transfer sources must stay separate even from predecessor retention.
    let retention_roots=array(q,"retention")?.iter().filter_map(|row|row["sourceRoot"].as_str()).collect::<BTreeSet<_>>();
    for row in array(q,"paraphrasePairs")?.iter().filter(|row|row["partition"]=="evaluation"){
        if ["sourceWork","innerSource","outerSource","confirmationSource"].iter().filter_map(|field|row[*field].as_str()).any(|root|retention_roots.contains(root)){return Err("E_SCOPE: additional transfer evaluation overlaps predecessor retention".into());}
    }
    let mut criteria=q["policy"].clone();
    criteria.as_object_mut().ok_or("E_LANGUAGE_ALIGNMENT: language qualification policy")?.retain(|key,_|!key.starts_with("maximum")&&key!="grammarLimits");
    let binding=digest("control.paraphrase-integration-input",&json!({"model":model.revision,"pairs":q["paraphrasePairs"],"retention":q["retention"],"criteria":criteria}))?;
    let mut state=if let Some(cp)=q.get("checkpoint"){
        let value=&cp["state"];if cp["digest"]!=digest("control.paraphrase-integration-cursor",value)?||value["schema"]!="asterion.control.paraphrase-integration-cursor/1"||value["binding"]!=binding{return Err("E_REVISION: paraphrase integration source changed".into());}
        value.clone()
    }else{json!({"schema":"asterion.control.paraphrase-integration-cursor/1","binding":binding,"phase":"derive","quanta":0})};
    state["quanta"]=json!(state["quanta"].as_u64().ok_or("E_CHECKPOINT: paraphrase integration work")?.checked_add(1).ok_or("E_RESOURCE: paraphrase integration work")?);
    state["grantWork"]=json!(0);
    let memory=q["grant"]["memoryBytes"].as_u64().unwrap_or(256<<20);
    let reserve=crate::cognition::engineering::resident_bytes(q)?.saturating_mul(2).saturating_add(crate::cognition::engineering::resident_bytes(&state)?.saturating_mul(2));
    let suspend=|state:&Value,blocker:Value|->Result<Value,String>{Ok(json!({"state":"suspended","complete":false,"objectiveComplete":false,"blocker":blocker,
        "checkpoint":{"state":state,"digest":digest("control.paraphrase-integration-cursor",state)?},"progress":{"grantWork":state["grantWork"],"stage":state["phase"],"quanta":state["quanta"],"childProgress":state["childProgress"]},"activationAuthorized":false,"externalEffectsAuthorized":false}))};
    if reserve>=memory{return suspend(&state,json!({"kind":"memory","minimumMemoryBytes":reserve.saturating_add(1)}));}
    let mut grant=q.get("grant").cloned().unwrap_or_else(||json!({}));grant["memoryBytes"]=json!(memory-reserve);
    if state["phase"]=="derive"{
        let mut request=json!({"model":q["model"],"pairs":q["paraphrasePairs"],"grant":grant});
        if let Some(cp)=state.get("child"){request["checkpoint"]=cp.clone();}
        let result=derive(&request,cancel)?;state["grantWork"]=result["progress"]["grantWork"].clone();state["childProgress"]=result["progress"].clone();
        if result["complete"]==true{
            state["observations"]=result["observations"].clone();state["transferEvaluations"]=result["transferEvaluations"].clone();state["derivationReceipts"]=result["derivationReceipts"].clone();
            state.as_object_mut().ok_or("E_CHECKPOINT: paraphrase integration state")?.remove("child");state["phase"]=json!("integrate");
            return suspend(&state,Value::Null);
        }
        state["child"]=result["checkpoint"].clone();return suspend(&state,lift_memory(result["blocker"].clone(),reserve));
    }
    if state["phase"]=="transfer-evaluation"{
        let rows=array(&state,"transferEvaluations")?;let index=state["transferIndex"].as_u64().and_then(|i|usize::try_from(i).ok()).ok_or("E_CHECKPOINT: transfer index")?;
        if index>=rows.len(){
            let mut result=state["integrated"].clone();result["progress"]=json!({"grantWork":state["grantWork"],"stage":"transfer-evaluation","quanta":state["quanta"]});result["independentTransferPassed"]=json!(true);result["transferResults"]=state["transferResults"].clone();return Ok(result);
        }
        let row=rows[index].clone();let candidate=&state["integrated"]["model"];
        let mut request=json!({"model":candidate,"text":row["text"],"language":row["language"],"grant":grant});
        if let Some(cp)=state.get("child"){request["checkpoint"]=cp.clone();}
        let checked=parser::parse_single(&request,cancel)?;state["grantWork"]=checked["progress"]["grantWork"].clone();
        if checked["state"]=="suspended"{
            state["childProgress"]=checked["progress"].clone();state["child"]=checked["checkpoint"].clone();return suspend(&state,integration::child_blocker(&checked,memory-reserve,reserve,&request["grant"]));
        }
        let reading=&checked["interpretations"][0];let exact=checked["state"]=="understood"&&checked["completeSearch"]==true&&checked["interpretations"].as_array().is_some_and(|rows|rows.len()==1)&&
            reading["surfaceReplayed"]==true&&reading["normalizedSurface"].is_null()&&reading["editorialReplay"].is_null()&&reading["meaning"]==row["meaning"];
        state["transferResults"].as_array_mut().ok_or("E_CHECKPOINT: transfer results")?.push(json!({"observation":row["id"],"sourceRoot":row["sourceRoot"],"sourceWork":row["sourceWork"],"state":checked["state"],"exact":exact,"interpretations":checked["interpretations"],"usedForFitting":false}));
        if !exact{
            let mut result=state["integrated"].clone();result["progress"]=json!({"grantWork":state["grantWork"],"stage":"transfer-evaluation","quanta":state["quanta"]});result["state"]=json!("integration-rejected");result["reason"]=json!("An additional independent, unannotated transfer reading failed");result["model"]=json!(model);
            result["independentTransferPassed"]=json!(false);result["transferResults"]=state["transferResults"].clone();return Ok(result);
        }
        state.as_object_mut().ok_or("E_CHECKPOINT: transfer cursor")?.remove("child");state["transferIndex"]=json!(index+1);return suspend(&state,Value::Null);
    }
    if state["phase"]!="integrate"{return Err("E_CHECKPOINT: paraphrase integration stage".into());}
    let mut request=json!({"model":q["model"],"observations":state["observations"],"retention":q["retention"],"policy":q["policy"],"grant":grant});
    if let Some(cp)=state.get("child"){request["checkpoint"]=cp.clone();}
    let mut result=integration::integrate_source_aligned(&request,cancel)?;state["grantWork"]=result["progress"]["grantWork"].clone();
    if result["complete"]==true{
        result["automaticallyDerivedAnnotations"]=json!(true);result["paraphraseDerivationReceipts"]=state["derivationReceipts"].clone();
        if result["state"]=="integrated-within-observations"&&state["transferEvaluations"].as_array().is_some_and(|rows|!rows.is_empty()){
            state["integrated"]=result;state["phase"]=json!("transfer-evaluation");state["transferIndex"]=json!(0);state["transferResults"]=json!([]);
            state.as_object_mut().ok_or("E_CHECKPOINT: transfer cursor")?.remove("child");return suspend(&state,Value::Null);
        }
        return Ok(result);
    }
    state["childProgress"]=result["progress"].clone();state["child"]=result["checkpoint"].clone();suspend(&state,lift_memory(result["blocker"].clone(),reserve))
}
