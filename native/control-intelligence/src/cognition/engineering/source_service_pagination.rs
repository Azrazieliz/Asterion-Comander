//! Invent a repeated reviewed-read lifecycle from an original OpenAPI Link
//! Object. A response-body cursor explicitly links an operation to itself;
//! the original nullable typed cursor determines completion, and original
//! array projections establish ordered gathering. No guessed endpoint,
//! response label, external request or persistent approval is introduced.
use super::*;

pub(super) fn requested(objective:&str)->bool{
    let words=words(objective.split('{').next().unwrap_or(objective));let lower=objective.to_ascii_lowercase();
    words.iter().any(|w|matches!(w.as_str(),"pagination"|"paginate"|"paginated"))||["all pages","every page","remaining pages","follow the cursor","follow pagination"].iter().any(|s|lower.contains(s))
}
fn unescape(s:&str)->String{s.replace("~1","/").replace("~0","~")}
fn response_shape_at<'a>(mut shape:&'a Value,path:&str)->Option<&'a Value>{if path.is_empty(){return Some(shape);}for raw in path.strip_prefix('/')?.split('/'){
    let key=unescape(raw);if shape["kind"]!="record"||source_projection::record_field_optional(shape,&key){return None;}shape=shape["fields"].get(&key)?;
}Some(shape)}
fn cursor_shape(response:&Value,path:&str)->Option<Value>{
    let at=response_shape_at(response,path)?;let options=at["options"].as_array().filter(|v|at["kind"]=="union"&&v.len()==2)?;
    if options.iter().filter(|v|v["kind"]=="null").count()!=1{return None;}
    options.iter().find(|v|matches!(v["kind"].as_str(),Some("string"|"integer"|"boolean"))).cloned()
}
fn same_operation(link:&Value,path:&str,id:&str)->bool{
    if link["operationId"].as_str().is_some_and(|s|s==id){return link.get("operationRef").is_none();}
    if link.get("operationId").is_some(){return false;}link["operationRef"]==json!(format!("#/paths/{}/get",ptr(path)))
}
fn descriptor(api:&Value,stage:&Value)->Result<Option<Value>,String>{
    let net=&stage["network"];let path=nonempty(net,"originalPathTemplate")?;let id=nonempty(net,"operationId")?;
    let item=api["paths"].get(&path).ok_or("E_SCOPE: original paginated service path")?;let operation=&item["get"];
    let Some(links)=operation["responses"]["200"]["links"].as_object()else{return Ok(None);};
    let mut candidates=vec![];
    for(name,link)in links{
        if !same_operation(link,&path,&id)||link.get("server").is_some()||link.get("requestBody").is_some(){continue;}
        let Some(params)=link["parameters"].as_object()else{continue;};let cursor_links=params.iter().filter(|(_,expr)|expr.as_str().is_some_and(|s|s.starts_with("$response.body#/"))).collect::<Vec<_>>();let [(param,expr)]=cursor_links.as_slice()else{continue;};
        let Some(pointer)=expr.as_str().and_then(|s|s.strip_prefix("$response.body#")).filter(|p|p.starts_with('/'))else{continue;};
        // Additional Link parameters may preserve their exact original
        // request-side identity, but never silently override another input.
        if params.iter().filter(|(k,_)|*k!=*param).any(|(k,v)|{let name=k.strip_prefix("query.").or_else(||k.strip_prefix("path.")).unwrap_or(k);let r=net["requestParameterBindings"].as_array().into_iter().flatten().filter(|r|r["name"]==name).collect::<Vec<_>>();match r.as_slice(){[one]=>v!=&json!(format!("$request.{}.{}",one["location"].as_str().unwrap_or(""),name)),_=>true}}){continue;}
        let key=param.strip_prefix("query.").unwrap_or(param);if key.is_empty(){continue;}
        let declarations=item["parameters"].as_array().into_iter().flatten().chain(operation["parameters"].as_array().into_iter().flatten()).filter(|p|p["name"]==key).collect::<Vec<_>>();
        let [declaration]=declarations.as_slice()else{continue;};if declaration["in"]!="query"||declaration["required"]==true||declaration.get("$ref").is_some()||declaration.get("content").is_some(){continue;}
        let Some(parameter_type)=schema(&declaration["schema"],api,0)else{continue;};let Some(next_cursor_type)=cursor_shape(&net["responseSchema"],pointer)else{continue;};if !compatible(&next_cursor_type,&parameter_type){continue;}
        let Some(bindings)=stage["responseBindings"].as_array().filter(|r|!r.is_empty())else{continue;};
        // A page is only an intermediate collection. Scalar values on
        // different pages do not implicitly mean first or last; no such
        // aggregation is inferred without an original relation.
        if bindings.iter().any(|binding|binding["targetProjection"]["kind"]!="array"||binding["targetProjection"]["length"].is_number()||binding["responsePath"].as_str().and_then(|p|response_shape_at(&net["responseSchema"],p)).is_none_or(|s|s["kind"]!="array"||!compatible(s,&binding["targetProjection"]))){continue;}
        let matching=net["requestParameterBindings"].as_array().into_iter().flatten().filter(|r|r["name"]==key).collect::<Vec<_>>();if matching.len()>1||matching.first().is_some_and(|r|r["location"]!="query"){continue;}
        candidates.push(json!({"schema":"asterion.control.original-source-cursor-pagination/1","actualOriginalLinkName":name,"actualExactOriginalOpenApiLink":link,"actualOriginalServiceOperation":id,"actualCursorQueryParameter":key,"actualCursorParameterShape":parameter_type,"actualOriginalResponseCursorPointer":pointer,"actualOriginalResponseCursorNonNullShape":next_cursor_type,"actualTerminalCursorIsNull":true,"actualInitialCursorInputPath":matching.first().and_then(|r|r["originalInputField"].as_str()),"actualOriginalOrderedGatherBindings":bindings,"eachPageRequiresNewExactRequestApproval":true,"actualNoNetworkExecutionOrAuthorityGranted":true}));
    }
    if candidates.len()>1{return Err("E_SCOPE: competing original service continuation links".into());}Ok(candidates.pop())
}
fn constant(v:Value)->Value{json!({"op":"const","value":v})}
fn input(p:&str)->Value{json!({"op":"input","path":p})}
fn get(v:Value,p:&str)->Value{if p.is_empty(){v}else{json!({"op":"get","value":v,"path":p})}}
fn projected(v:Value,shape:&Value,next:&mut usize)->Result<Value,String>{
    Ok(match shape["kind"].as_str(){
        Some("record")=>{let fields=shape["fields"].as_object().ok_or("E_TYPE: original page target record")?;if fields.keys().any(|k|source_projection::record_field_optional(shape,k)){return Err("E_SCOPE: original optional page projection requires explicit value presence relation".into());}json!({"op":"record","fields":fields.iter().map(|(k,t)|Ok((k.clone(),projected(get(v.clone(),&format!("/{}",ptr(k))),t,next)?))).collect::<Result<BTreeMap<_,_>,String>>()?})},
        Some("array")=>{let item=format!("page_project_item_{}",*next);*next+=1;let index=format!("page_project_index_{}",*next);*next+=1;let body=projected(json!({"op":"var","name":item}),&shape["items"],next)?;json!({"op":"map","value":v,"itemName":item,"indexName":index,"body":body})},
        _=>v,
    })
}
fn gather_program(stages:&[Value])->Result<Value,String>{
    let mut route=json!({"op":"assert","condition":constant(json!(false)),"code":"E_UNKNOWN_ORIGINAL_PAGINATION_STAGE","value":constant(Value::Null)});
    for stage in stages.iter().rev(){let page=&stage["pagination"];if page.is_null(){continue;}let id=nonempty(stage,"id")?;let mut fields=BTreeMap::new();let mut next=0usize;
        for binding in page["actualOriginalOrderedGatherBindings"].as_array().ok_or("E_SCOPE: original page array projections")?{let target=nonempty(binding,"targetInputPath")?;let path=nonempty(binding,"responsePath").or_else(|_|binding["responsePath"].as_str().map(str::to_owned).ok_or_else(||"E_SCOPE: original page array pointer".to_owned()))?;let page_array=projected(get(input("/response"),&path),&binding["targetProjection"],&mut next)?;let prior=get(input("/accumulated"),&format!("/{}",ptr(&target)));fields.insert(target,json!({"op":"concat","args":[prior,page_array]}));}
        let cursor=get(input("/response"),&nonempty(page,"actualOriginalResponseCursorPointer")?);let body=json!({"op":"record","fields":{"terminal":{"op":"compare","operator":"eq","args":[cursor.clone(),constant(Value::Null)]},"nextCursor":cursor,"accumulated":{"op":"record","fields":fields}}});route=json!({"op":"if","condition":{"op":"compare","operator":"eq","args":[input("/stage"),constant(json!(id))]},"then":body,"else":route});
    }
    let p=program(route,&BTreeMap::new());super::super::super::analysis::pure_closed(&p)?;Ok(p)
}
pub(super) fn derive(api:&Value,stages:&mut [Value],objective:&str,b:&mut Budget,c:&AtomicBool)->Result<Option<Value>,String>{
    if !requested(objective){return Ok(None);}let mut count=0usize;
    for stage in stages.iter_mut(){if c.load(std::sync::atomic::Ordering::Acquire){return Err("E_CANCELLED: original source pagination derivation".into());}b.spend(1,1)?;if stage["cardinality"].is_object(){continue;}if let Some(spec)=descriptor(api,stage)?{stage["pagination"]=spec;count+=1;}}
    if count==0{return Ok(None);}
    let p=gather_program(stages)?;let pin=digest("control.original-source-service-pagination-program",&p)?;let evidence=json!({"schema":"asterion.control.original-source-pagination-program/1","program":p,"actualSourcePaginationProgramDigest":pin,"actualOriginalSourcePaginationStages":stages.iter().filter(|s|s["pagination"].is_object()).map(|s|json!({"stage":s["id"],"sourceContract":s["pagination"]})).collect::<Vec<_>>(),"actualEachContinuationRequiresSeparateApproval":true,"actualNoExternalNetworkExecuted":true,"actualCandidateInvokedDuringConstruction":false});b.memory(&evidence)?;Ok(Some(evidence))
}
fn percent(s:&str)->String{let mut result=String::new();for byte in s.bytes(){if byte.is_ascii_alphanumeric()||b"-._~".contains(&byte){result.push(byte as char);}else{result.push_str(&format!("%{byte:02X}"));}}result}
fn request(net:&Value,spec:&Value,context:&Value,cursor:Option<&Value>)->Result<Value,String>{
    let Some(cursor)=cursor else{let mut network=net.clone();if let Some(path)=spec["actualInitialCursorInputPath"].as_str().filter(|p|context.pointer(p).is_none()){let param=nonempty(spec,"actualCursorQueryParameter")?;network["requestParameterBindings"].as_array_mut().ok_or("E_SCOPE: original optional page binding catalog")?.retain(|r|r["name"]!=param||r["originalInputField"]!=path);}return bound_request(&network,context);};
    if !source_projection::matches_value_shape(&spec["actualCursorParameterShape"],cursor)?{return Err("E_TYPE: original page continuation cursor type".into());}
    let mut network=net.clone();let param=nonempty(spec,"actualCursorQueryParameter")?;network["requestParameterBindings"].as_array_mut().ok_or("E_SCOPE: original page request binding catalog")?.retain(|r|r["name"]!=param);
    let mut result=bound_request(&network,context)?;let url=result["url"].as_str().ok_or("E_SCOPE: original page request URL")?;let text=if let Some(s)=cursor.as_str(){s.to_owned()}else{cursor.to_string()};result["url"]=json!(format!("{url}{}{}={}",if url.contains('?'){"&"}else{"?"},percent(&param),percent(&text)));Ok(result)
}
/// Replay externally supplied original page documents without network access.
/// The exact source parameter, every separate expected request, ordered page
/// values and explicit terminal null must match the frozen source contract.
pub(super) fn replay(stage:&Value,context:&mut Value,pages:&Value,native:&Value,b:&mut Budget,c:&AtomicBool)->Result<(Value,bool),String>{
    let spec=&stage["pagination"];let rows=pages.as_array().filter(|v|!v.is_empty()).ok_or("E_EVIDENCE: independently authored pagination requires original page observations")?;
    let bindings=spec["actualOriginalOrderedGatherBindings"].as_array().ok_or("E_SCOPE: original page array bindings")?;let mut ordered=bindings.iter().map(|r|Ok((nonempty(r,"targetInputPath")?,Vec::<Value>::new()))).collect::<Result<BTreeMap<_,_>,String>>()?;
    let mut cursor=None;let mut seen=BTreeSet::new();if let Some(path)=spec["actualInitialCursorInputPath"].as_str(){if let Some(initial)=context.pointer(path){seen.insert(digest("control.original-source-page-cursor",initial)?);}}
    let mut evidence=vec![];let mut matched=true;let mut terminal=false;
    for (ordinal,row) in rows.iter().enumerate(){if c.load(std::sync::atomic::Ordering::Acquire){return Err("E_CANCELLED: original pagination evaluation".into());}b.spend(1,1)?;if terminal{return Err("E_EVIDENCE: independent page history continues beyond original null cursor".into());}
        let actual_request=request(&stage["network"],spec,context,cursor.as_ref())?;let response=&row["serviceResponse"];if !source_projection::matches_value_shape(&stage["network"]["responseSchema"],response)?{return Err("E_EVIDENCE: reviewed original page response schema mismatch".into());}
        let next=response.pointer(spec["actualOriginalResponseCursorPointer"].as_str().ok_or("E_SCOPE: original response cursor pointer")?).ok_or("E_EVIDENCE: original page cursor missing")?.clone();
        let source_native=b.run(&native["program"],&json!({"stage":stage["id"],"response":response,"accumulated":ordered}),c)?;
        for binding in bindings{let target=nonempty(binding,"targetInputPath")?;let projected=response.pointer(binding["responsePath"].as_str().ok_or("E_SCOPE: original page array pointer")?).and_then(|v|project(v,&binding["targetProjection"])).ok_or("E_EVIDENCE: original page array projection")?;ordered.get_mut(&target).ok_or("E_INTEGRITY: original page accumulation target missing")?.extend(projected.as_array().ok_or("E_TYPE: original page array")?.iter().cloned());}
        terminal=next.is_null();let equivalent=source_native["output"]==json!({"terminal":terminal,"nextCursor":next,"accumulated":ordered});if !equivalent{return Err("E_INTEGRITY: native pagination program disagrees with separate original page and cursor relation".into());}
        let page_match=actual_request==row["expectedRequest"];matched&=page_match;
        evidence.push(json!({"actualOriginalPageOrdinal":ordinal,"actualConstructedReadRequest":actual_request,"expectedRequest":row["expectedRequest"],"originalServiceResponse":response,"actualOriginalPageTerminal":terminal,"actualNativeOrderedGatherReceipt":source_native["receipt"],"matched":page_match}));
        if !terminal{if !source_projection::matches_value_shape(&spec["actualCursorParameterShape"],&next)?||!seen.insert(digest("control.original-source-page-cursor",&next)?){return Err("E_EVIDENCE: original continuation cursor repeated or violates reviewed source parameter".into());}cursor=Some(next);}
        b.memory(&json!([ordered,evidence]))?;
    }
    if !terminal{return Err("E_EVIDENCE: independently authored page history did not reach original null continuation".into());}
    for binding in bindings{let target=nonempty(binding,"targetInputPath")?;let value=json!(ordered.get(&target).ok_or("E_INTEGRITY: original ordered page result missing")?);if !source_projection::matches_value_shape(&binding["targetProjection"],&value)?{return Err("E_EVIDENCE: gathered pages violate original source result interface".into());}set(context,&target,value).ok_or("E_SCOPE: original pagination source result cannot overwrite caller data")?;}
    Ok((json!({"stage":stage["id"],"actualOriginalReadPageSequence":evidence,"actualOriginalNullContinuationReached":true,"actualPageCount":rows.len(),"actualNativeSourceAndSeparateGatherAgreement":true,"matched":matched}),matched))
}
