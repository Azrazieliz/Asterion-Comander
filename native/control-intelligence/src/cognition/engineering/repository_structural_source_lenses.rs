//! Reversible original record lenses let independently authored procedures
//! expose equivalent operands and result roles despite different nesting,
//! grouping and names. The existing native anti-unification/synthesis engine
//! compares exact pure wrappers around the original callable closures.
//! Source semantics are never established by structural resemblance alone.
use super::*;

#[derive(Clone,Debug)]
struct Leaf{path:String,shape:Value}
#[derive(Clone,Debug,serde::Serialize,serde::Deserialize,Default)]
struct OutputCursor{selected:Vec<usize>,next:Vec<usize>,done:bool}
#[derive(Clone)]
struct Pair{a:usize,z:usize,a_input_root:Value,z_input_root:Value,a_input:Vec<Leaf>,z_input:Vec<Leaf>,a_output:Vec<Leaf>,z_output:Vec<Leaf>,legacy:bool}
fn stop(c:&AtomicBool)->Result<(),String>{if c.load(Ordering::Acquire){Err("E_CANCELLED: native structural source abstraction".into())}else{Ok(())}}
fn record(d:&Donor,legacy:bool)->Value{if legacy{json!({"kind":"record","fields":d.names.iter().cloned().collect::<BTreeMap<_,_>>(),"additional":false})}else{donor_input_contract(d)}}
fn collect(shape:&Value,path:&str,out:&mut Vec<Leaf>,remaining:&mut usize)->Option<()>{
    if *remaining==0{return None;}*remaining-=1;
    if shape["kind"]=="record"&&shape["additional"]!=true{
        let fields=shape["fields"].as_object()?;
        // Never reconstruct a missing optional field or discard unconstrained
        // original fields. Such a record remains a single opaque typed role.
        if !fields.is_empty()&&fields.keys().all(|k|!source_projection::record_field_optional(shape,k)){
            for(k,v)in fields{collect(v,&format!("{path}/{}",escape(k)),out,remaining)?;}
            return Some(());
        }
    }
    if shape["kind"]=="any"||!shape["kind"].is_string(){return None;}
    out.push(Leaf{path:path.into(),shape:shape.clone()});Some(())
}
fn leaves(shape:&Value)->Option<Vec<Leaf>>{let mut result=vec![];let mut remaining=usize::MAX;collect(shape,"",&mut result,&mut remaining)?;Some(result)}
fn field_names(fields:&[Leaf])->BTreeMap<String,String>{
    let mut last_counts=BTreeMap::new();let segment=|path:&str|path.rsplit('/').next().unwrap_or("").replace("~1","/").replace("~0","~");
    for leaf in fields{*last_counts.entry(segment(&leaf.path)).or_insert(0usize)+=1;}
    let mut names=BTreeSet::new();let mut result=BTreeMap::new();
    for (i,leaf) in fields.iter().enumerate(){
        let last=segment(&leaf.path);let mut name=if !last.is_empty()&&last_counts.get(&last)==Some(&1){last}else if !leaf.path.is_empty(){format!("source_path{}",leaf.path)}else{"source_value".into()};
        if !names.insert(name.clone()){name=format!("structural_source_role_{i}");while !names.insert(name.clone()){name.push('_');}}
        result.insert(leaf.path.clone(),name);
    }result
}
fn shape_compat(a:&Value,z:&Value)->bool{common_output(a,z,0).is_some()}
/// Actual perfect typed top-level role correspondence, not merely every
/// port having some compatible port (which can miss a Hall deficiency).
fn ordinary_bijection(a:&Donor,z:&Donor)->bool{
    if a.names.len()!=z.names.len(){return false;}
    fn augment(i:usize,edges:&[Vec<usize>],owners:&mut[Option<usize>],seen:&mut[bool])->bool{
        for j in &edges[i]{if seen[*j]{continue;}seen[*j]=true;
            if owners[*j].is_none()||augment(owners[*j].unwrap(),edges,owners,seen){owners[*j]=Some(i);return true;}
        }false
    }
    let edges=a.names.iter().map(|(_,ty)|z.names.iter().enumerate().filter(|(_,(_,other))|shape_intersection(ty,other,0).is_some()).map(|(i,_)|i).collect::<Vec<_>>()).collect::<Vec<_>>();
    let mut owners=vec![None;z.names.len()];
    (0..a.names.len()).all(|i|augment(i,&edges,&mut owners,&mut vec![false;z.names.len()]))
}
fn pair_for_mode(a:usize,z:usize,donors:&[Donor],legacy:bool,force:bool)->Option<Pair>{
    let x=&donors[a];let y=&donors[z];if !disjoint(x,y){return None;}
    let presence=!legacy&&(source_shapes::root_presence(x)||source_shapes::root_presence(y));
    let ordinary=common_output(&x.return_shape,&y.return_shape,0).is_some()&&ordinary_bijection(x,y);
    if ordinary&&!force&&!presence{return None;}
    let a_input_root=record(x,legacy);let z_input_root=record(y,legacy);
    // Root optional arguments are carried as actual whole records on both
    // sides. The linked call receives the exact presence/absence structure,
    // rather than fabricated required named arguments or inserted defaults.
    let (a_input,z_input)=if presence{(vec![Leaf{path:String::new(),shape:a_input_root.clone()}],vec![Leaf{path:String::new(),shape:z_input_root.clone()}])}else{(leaves(&a_input_root)?,leaves(&z_input_root)?)};
    let output_presence=!legacy&&common_output(&x.return_shape,&y.return_shape,0).is_some()&&(source_shapes::variant_contract(&x.return_shape)||source_shapes::variant_contract(&y.return_shape));
    let (a_output,z_output)=if output_presence{(vec![Leaf{path:String::new(),shape:x.return_shape.clone()}],vec![Leaf{path:String::new(),shape:y.return_shape.clone()}])}else{(leaves(&x.return_shape)?,leaves(&y.return_shape)?)};
    if a_input.is_empty()||a_output.is_empty()||a_input.len()!=z_input.len()||a_output.len()!=z_output.len(){return None;}
    if a_input.iter().any(|a|!z_input.iter().any(|z|shape_intersection(&a.shape,&z.shape,0).is_some()))||
      z_input.iter().any(|z|!a_input.iter().any(|a|shape_intersection(&a.shape,&z.shape,0).is_some()))||
      a_output.iter().any(|a|!z_output.iter().any(|z|shape_compat(&a.shape,&z.shape))){return None;}
    Some(Pair{a,z,a_input_root,z_input_root,a_input,z_input,a_output,z_output,legacy})
}
fn pair_for(a:usize,z:usize,donors:&[Donor])->Option<Pair>{pair_for_mode(a,z,donors,false,false)}
fn output_options(p:&Pair,i:usize)->Vec<usize>{
    let mut options=p.z_output.iter().enumerate().filter(|(_,r)|shape_compat(&p.a_output[i].shape,&r.shape)).map(|(i,_)|i).collect::<Vec<_>>();
    options.sort_by_key(|j|(p.a_output[i].path!=p.z_output[*j].path,*j));options
}
fn valid_mapping(p:&Pair,m:&[usize])->bool{
    m.len()==p.a_output.len()&&m.iter().collect::<BTreeSet<_>>().len()==m.len()&&m.iter().enumerate().all(|(i,j)|p.z_output.get(*j).is_some_and(|r|shape_compat(&p.a_output[i].shape,&r.shape)))
}
fn valid_cursor(p:&Pair,x:&OutputCursor)->bool{
    x.selected.len()<=p.a_output.len()&&x.selected.iter().collect::<BTreeSet<_>>().len()==x.selected.len()&&
      x.selected.iter().enumerate().all(|(i,j)|p.z_output.get(*j).is_some_and(|r|shape_compat(&p.a_output[i].shape,&r.shape)))&&
      (x.done||x.next.len()==x.selected.len()+1||x.selected.is_empty()&&x.next.is_empty())&&x.next.iter().enumerate().all(|(i,k)|if i==p.a_output.len(){*k==0}else{i<p.a_output.len()&&*k<=output_options(p,i).len()})
}
fn next_mapping(p:&Pair,x:&mut OutputCursor,b:&mut Budget,c:&AtomicBool)->Result<Option<Vec<usize>>,String>{
    if x.next.is_empty()&&!x.done{x.next.push(0);}
    while !x.done{
        stop(c)?;b.spend(1,1)?;
        let i=x.selected.len();
        if i==p.a_output.len(){let result=x.selected.clone();x.next.pop();if x.selected.pop().is_none(){x.done=true;}return Ok(Some(result));}
        let options=output_options(p,i);let k=x.next[i];
        if k>=options.len(){x.next.pop();if x.selected.pop().is_none(){x.done=true;}continue;}
        x.next[i]+=1;let j=options[k];if x.selected.contains(&j){continue;}
        x.selected.push(j);x.next.push(0);
    }
    Ok(None)
}
fn input_expr(s:&Value,path:&str,names:&BTreeMap<String,String>)->Option<Value>{
    if let Some(name)=names.get(path){return Some(json!({"op":"input","path":format!("/{}",escape(name))}));}
    let fields=s["fields"].as_object()?;Some(json!({"op":"record","fields":fields.iter().map(|(k,v)|Some((k.clone(),input_expr(v,&format!("{path}/{}",escape(k)),names)?))).collect::<Option<BTreeMap<_,_>>>()?}))
}
fn get(base:Value,path:&str)->Value{if path.is_empty(){base}else{json!({"op":"get","value":base,"path":path})}}
fn lens_input(leaves:&[Leaf])->Value{let names=field_names(leaves);json!(leaves.iter().map(|r|json!({"actualOriginalInputPath":r.path,"abstractSourceField":names[&r.path],"actualOriginalInputShape":r.shape})).collect::<Vec<_>>())}
fn output_lens(p:&Pair,mapping:&[usize])->Value{
    let names=field_names(&p.a_output);
    json!(p.a_output.iter().enumerate().map(|(i,a)|{let z=&p.z_output[mapping[i]];json!({"abstractResultField":names[&a.path],
        "firstOriginalOutputPath":a.path,"secondOriginalOutputPath":z.path,"firstOriginalResultType":a.shape,"secondOriginalResultType":z.shape})}).collect::<Vec<_>>())
}
fn wrap(d:&Donor,root:&Value,inputs:&[Leaf],output:&Value,side:usize)->Result<Donor,String>{
    let names=field_names(inputs);let input=input_expr(root,"",&names).ok_or("E_INTEGRITY: exact original record reconstruction lens")?;
    let key=if side==0{"firstOriginalOutputPath"}else{"secondOriginalOutputPath"};
    let type_key=if side==0{"firstOriginalResultType"}else{"secondOriginalResultType"};
    let fields=output.as_array().ok_or("E_INTEGRITY: exact source result lens")?;
    let original=identity(d);
    let source_pin=digest("control.structural-source-lens-wrapper",&json!([original,lens_input(inputs),output,side]))?;
    let (defs,entry)=mechanism_linker::link(&d.program,&format!("structural-original-source:{source_pin}"))?;
    let value=json!({"op":"var","name":"structural_source_original_result"});
    // Both scalar/array originals receive a scalar/array result if they
    // have no record wrapping. Otherwise return a closed named record of
    // exact source projections; no field is synthesized from a guess.
    let direct=fields.len()==1&&fields[0]["firstOriginalOutputPath"]==""&&fields[0]["secondOriginalOutputPath"]=="";
    let (result,result_shape)=if direct{(value.clone(),d.return_shape.clone())}else{
        (json!({"op":"record","fields":fields.iter().map(|row|{
            let name=nonempty(row,"abstractResultField")?;let path=row[key].as_str().ok_or("E_INTEGRITY: exact original output path")?;
            Ok((name,get(value.clone(),path)))
        }).collect::<Result<BTreeMap<_,_>,String>>()?}),
        json!({"kind":"record","fields":fields.iter().map(|r|Ok((nonempty(r,"abstractResultField")?,r[type_key].clone()))).collect::<Result<BTreeMap<_,_>,String>>()?,"additional":false}))
    };
    let p=program(json!({"op":"let","bindings":[{"name":"structural_source_original_result","value":{"op":"call","name":entry,"args":[input]}}],"body":result}),&defs);
    analysis::pure_closed(&p)?;
    let pin=digest("control.target-source-program",&p)?;
    let (link,entry)=mechanism_linker::link(&p,&format!("structurally-lensed-original:{source_pin}"))?;
    Ok(Donor{root:d.root.clone(),symbol:format!("{}:typed-structural-lens",d.symbol),language:d.language.clone(),program:p,
        names:inputs.iter().map(|r|(names[&r.path].clone(),r.shape.clone())).collect(),return_shape:result_shape,
        source_binding:json!({"originalSourceIdentity":original,"originalSourceBinding":d.source_binding,
            "actualOriginalSourceInputRecordLens":lens_input(inputs),"actualOriginalOutputRoleLens":output,
            "actualOriginalSourceProgramDigest":d.pin,"externalEffectsAuthorized":false}),link,entry,pin})
}
fn wrappers(p:&Pair,donors:&[Donor],mapping:&[usize])->Result<(Vec<Donor>,Value),String>{
    if !valid_mapping(p,mapping){return Err("E_INTEGRITY: exact original result lens mapping".into());}
    let output=output_lens(p,mapping);
    let a=&donors[p.a];let z=&donors[p.z];
    let wrapped=vec![wrap(a,&p.a_input_root,&p.a_input,&output,0)?,wrap(z,&p.z_input_root,&p.z_input,&output,1)?];
    let mut proof=json!({"schema":"asterion.control.original-structural-source-lenses/1",
        "actualOriginalSourceImplementations":[identity(a),identity(z)],
        "actualFirstOriginalInputLens":lens_input(&p.a_input),"actualSecondOriginalInputLens":lens_input(&p.z_input),
        "actualOriginalResultRoleMapping":mapping,"actualOriginalOutputLens":output,
        "actualWrappedSourceImplementations":wrapped.iter().map(identity).collect::<Vec<_>>(),
        "actualExactOriginalFieldPathsPreserved":true,"actualOriginalSemanticRoleEquivalenceEstablishedByStructureAlone":false,
        "externalEffectsAuthorized":false});
    if !p.legacy{proof["sourceRepresentationRevision"]=json!(source_shapes::REVISION);proof["actualOriginalInputRecordShapesPreserved"]=json!([p.a_input_root,p.z_input_root]);}
    Ok((wrapped,proof))
}
fn outer(inner:&Value,proof:&Value)->Result<Value,String>{
    let mut body=inner["body"].clone();
    if inner["digest"]!=digest("control.cross-source-executable-abstraction",&body)?||
       body["sourceImplementations"]!=proof["actualWrappedSourceImplementations"]||body.get("actualOriginalStructuralSourceLens").is_some(){
        return Err("E_INTEGRITY: exact wrapped source abstraction changed".into());
    }
    body["sourceImplementations"]=proof["actualOriginalSourceImplementations"].clone();
    body["actualOriginalStructuralSourceLens"]=json!({"originalProjectionProof":proof,"wrappedAbstractionDigest":inner["digest"]});
    Ok(json!({"digest":digest("control.cross-source-executable-abstraction",&body)?,"body":body}))
}

/// Reconstruct both exact source wrappers from the original declarations,
/// then use the same old source abstraction replay admission. There is no
/// separate trust contract or stored adapter guessed from a target label.
pub(super) fn reopen_lensed(artifact:&Value,originals:&[Donor],b:&mut Budget,c:&AtomicBool)->Result<Donor,String>{
    let body=&artifact["body"];let lens=&body["actualOriginalStructuralSourceLens"];let proof=&lens["originalProjectionProof"];
    if proof["schema"]!="asterion.control.original-structural-source-lenses/1"||proof["externalEffectsAuthorized"]!=false||
        body["sourceImplementations"]!=proof["actualOriginalSourceImplementations"]{
        return Err("E_INTEGRITY: exact original structural source lens provenance".into());
    }
    let source=body["sourceImplementations"].as_array().filter(|a|a.len()==2).ok_or("E_INTEGRITY: original structural source pair")?;
    let index=|r:&Value|originals.iter().position(|d|identity(d)==*r);
    let a=index(&source[0]).ok_or("E_PROVENANCE: first original source lens closure unavailable")?;
    let z=index(&source[1]).ok_or("E_PROVENANCE: second original source lens closure unavailable")?;
    let legacy=proof["sourceRepresentationRevision"].is_null();if !legacy&&proof["sourceRepresentationRevision"]!=source_shapes::REVISION{return Err("E_INTEGRITY: unknown original structural representation revision".into());}let p=pair_for_mode(a,z,originals,legacy,true).ok_or("E_PROVENANCE: original structural source shape relation changed")?;
    let mapping:Vec<usize>=serde_json::from_value(proof["actualOriginalResultRoleMapping"].clone()).map_err(|_|"E_INTEGRITY: original source result mapping")?;
    let (wrapped,actual_proof)=wrappers(&p,originals,&mapping)?;
    if actual_proof!=*proof{return Err("E_INTEGRITY: exact structural source field projection changed".into());}
    let mut inner_body=body.clone();inner_body.as_object_mut().ok_or("E_INTEGRITY: original source abstraction object")?.remove("actualOriginalStructuralSourceLens");
    inner_body["sourceImplementations"]=proof["actualWrappedSourceImplementations"].clone();
    let inner=json!({"digest":digest("control.cross-source-executable-abstraction",&inner_body)?,"body":inner_body});
    if inner["digest"]!=lens["wrappedAbstractionDigest"]||outer(&inner,&actual_proof)?!=*artifact{
        return Err("E_INTEGRITY: exact original wrapped abstraction provenance changed".into());
    }
    let alignment=read_alignment(&inner["body"]["sourceRoleAlignment"]).ok_or("E_INTEGRITY: original structural role alignment")?;
    for (rows_key,coverage_key) in [("sourceDevelopmentReplay","actualIndependentSourceInputCoordinateDevelopmentCoverage"),("sourceDerivedReservedReplay","actualIndependentSourceInputCoordinateReservedCoverage")]{
        let rows=inner["body"][rows_key].as_array().ok_or("E_INTEGRITY: original structural source probe records")?;
        let inputs=rows.iter().filter(|r|r["actualSourcePairIndex"]==0).map(|r|r["anonymousSourceProbe"].clone()).collect::<Vec<_>>();
        let coverage=coordinate_coverage(&alignment,&inputs).ok_or("E_INTEGRITY: structural source input coordinate evidence missing")?;
        if inner["body"][coverage_key]!=coverage{return Err("E_INTEGRITY: exact structural source coordinate evidence changed".into());}
    }
    let admitted=super::reopen(&json!([inner]),&wrapped,b,c)?;
    if admitted.len()!=1||body["frozenProgramDigest"].as_str()!=Some(admitted[0].pin.as_str()){return Err("E_INTEGRITY: original structural abstraction replay missing".into());}
    super::donor(artifact)
}

/// Original output role mapping and inner typed source search cursors are
/// renewable against the exact source inventory. Incomplete competing
/// output correspondence is retained rather than arbitrarily selecting it.
pub(super) fn acquire(q:&Value,donors:&[Donor],capacity:usize,checkpoint:&Value,b:&mut Budget,c:&AtomicBool)->Result<(Vec<Donor>,Vec<Value>,Value),String>{
    if capacity==0{return Ok((vec![],vec![],Value::Null));}
    let memory=b.memory_limit();let source_manifest=digest("control.structural-source-abstraction-corpus",&json!(donors.iter().map(identity).collect::<Vec<_>>()))?;
    let mut pairs=vec![];let mut pair_bytes=0u64;
    for a in 0..donors.len(){for z in a+1..donors.len(){stop(c)?;b.spend(1,1)?;if let Some(pair)=pair_for(a,z,donors){
        for leaf in pair.a_input.iter().chain(&pair.z_input).chain(&pair.a_output).chain(&pair.z_output){pair_bytes=pair_bytes.saturating_add(super::super::super::resident_bytes(&leaf.shape)?.saturating_mul(2)).saturating_add(leaf.path.len()as u64).saturating_add(128);}
        if pair_bytes>memory/8{return Err("E_RESOURCE: native structural source correspondence inventory needs renewed memory".into());}
        pairs.push(pair);
    }}}
    pairs.sort_by_key(|p|(! (donors[p.a].language!=donors[p.z].language),p.a,p.z));
    let pair_inventory=digest("control.structural-source-representation-pair-inventory",&json!(pairs.iter().map(|p|json!({"first":p.a,"second":p.z,"firstInput":lens_input(&p.a_input),"secondInput":lens_input(&p.z_input),"firstOutput":p.a_output.iter().map(|l|json!([l.path,l.shape])).collect::<Vec<_>>(),"secondOutput":p.z_output.iter().map(|l|json!([l.path,l.shape])).collect::<Vec<_>>() })).collect::<Vec<_>>()))?;
    let mut at=0usize;let mut cursor=OutputCursor::default();let mut mapping:Option<Vec<usize>>=None;
    let mut inner=Value::Null;let mut artifacts=vec![];let mut viable=vec![];let mut gaps=vec![];
    if !checkpoint.is_null(){
        let body=&checkpoint["body"];
        if checkpoint["digest"]!=digest("control.structural-source-discovery-cursor",body)?||body["schema"]!="asterion.control.structural-source-discovery-cursor/1"||body["originalSourceCorpusDigest"]!=source_manifest||body["externalEffectsAuthorized"]!=false{return Err("E_INTEGRITY: exact structural source discovery continuation changed".into());}
        artifacts=body["completedArtifacts"].as_array().cloned().ok_or("E_INTEGRITY: retained structural source artifacts")?;
        if body["sourceRepresentationRevision"]==source_shapes::REVISION&&body["sourcePairInventoryDigest"]==pair_inventory{
            at=body["nextPairIndex"].as_u64().ok_or("E_INTEGRITY: structural source pair cursor")?as usize;
            cursor=serde_json::from_value(body["outputRoleCursor"].clone()).map_err(|_|"E_INTEGRITY: structural source role cursor")?;
            if !body["pendingOutputMapping"].is_null(){mapping=Some(serde_json::from_value(body["pendingOutputMapping"].clone()).map_err(|_|"E_INTEGRITY: exact pending structural output mapping")?);}
            inner=body["pendingWrappedSearch"].clone();viable=body["currentPairAlternatives"].as_array().cloned().ok_or("E_INTEGRITY: retained structural source role alternatives")?;
            if at>pairs.len()||pairs.get(at).is_some_and(|p|!valid_cursor(p,&cursor)||mapping.as_ref().is_some_and(|m|!valid_mapping(p,m))){return Err("E_INTEGRITY: original structural source cursor outside exact corpus".into());}
        }else{gaps.push(json!({"actualEarlierStructuralSourceRoleFrontierRe-derivedForExpandedRepresentation":true,"actualRetainedCompletedSourceAbstractionsRequireReplay":artifacts.len()}));}
    }
    let mut completed=vec![];
    // Reopen previous evidence before adding its executable abstraction to
    // the current source catalog. Preserve checkpoint on resource renewal.
    for artifact in &artifacts{match reopen_lensed(artifact,donors,b,c){Ok(d)=>completed.push(d),Err(e)if e.starts_with("E_RESOURCE")=>return Ok((vec![],artifacts.clone(),json!({"actualStructuralSourceLensSearchIncomplete":true,"actualStructuralSourceLensRenewalRequired":e,"structuralSourceLensCheckpoint":checkpoint}))),Err(e)=>return Err(e)}}
    let mut attempted=0u64;let mut qualified_now=BTreeSet::<String>::new();
    'pairs:while at<pairs.len()&&artifacts.len()<capacity{
        stop(c)?;
        if b.remaining_steps()<512||b.remaining_primitive()<4096{break;}
        let pair=&pairs[at];
        let extended=source_shapes::root_presence(&donors[pair.a])||source_shapes::root_presence(&donors[pair.z])||pair.a_input.iter().chain(&pair.z_input).chain(&pair.a_output).chain(&pair.z_output).any(|l|source_shapes::variant_contract(&l.shape)||source_shapes::numeric_variant(&l.shape));if artifacts.iter().any(|r|r["body"]["sourceImplementations"]==json!([identity(&donors[pair.a]),identity(&donors[pair.z])])&&(!extended||r["body"]["actualOriginalStructuralSourceLens"]["originalProjectionProof"]["sourceRepresentationRevision"]==source_shapes::REVISION)){at+=1;cursor=OutputCursor::default();mapping=None;inner=Value::Null;viable.clear();continue;}
        while !cursor.done||mapping.is_some(){
            if b.remaining_steps()<512||b.remaining_primitive()<4096{break 'pairs;}
            let current=match mapping.take(){Some(v)=>v,None=>match next_mapping(pair,&mut cursor,b,c){Ok(Some(v))=>v,Ok(None)=>break,Err(e)if e.starts_with("E_RESOURCE")=>break 'pairs,Err(e)=>return Err(e)}};
            let (wrapped,proof)=wrappers(pair,donors,&current)?;
            let child=json!({"grant":{"steps":b.remaining_steps(),"primitiveWork":b.remaining_primitive(),"memoryBytes":memory,
                "maxCrossSourceAbstractionObservations":q["grant"]["maxCrossSourceAbstractionObservations"].as_u64().unwrap_or((b.remaining_steps()/96).max(1))},
                "actualStructuralSourceLensRequiresCoordinateCoverage":true,"crossSourceAbstractionCheckpoint":inner});
            let trial=super::acquire_under_grant(&child,&wrapped,1,b,c);
            attempted+=1;
            match trial{
                Ok((ds,found,report))=>{
                    if report["actualSourceRoleSearchIncomplete"]==true{
                        let pending=&report["crossSourceAbstractionCheckpoint"];if pending.is_null(){return Err("E_INTEGRITY: incomplete wrapped source search cursor absent".into());}
                        inner=pending.clone();mapping=Some(current);break 'pairs;
                    }
                    inner=Value::Null;
                    for artifact in found{
                        let candidate=outer(&artifact,&proof)?;
                        if ds.iter().any(|d|artifact["body"]["frozenProgramDigest"].as_str()==Some(d.pin.as_str())){
                            qualified_now.insert(nonempty(&candidate,"digest")?);
                        }
                        if !viable.iter().any(|r|r==&candidate){viable.push(candidate);}
                    }
                    if report["actualMissingSharedOperatorOrRoleEvidence"].as_array().is_some_and(|r|!r.is_empty()){
                        let gap=json!({"actualOriginalResultRoleMapping":current,"actualWrappedSourceAcquisitionUnresolved":report["actualMissingSharedOperatorOrRoleEvidence"]});
                        if b.memory(&json!([artifacts,viable,gaps,gap])).is_ok(){gaps.push(gap);}
                        else{gaps.push(json!({"actualOriginalResultRoleMapping":current,"actualWrappedSourceAcquisitionUnresolvedDigest":digest("control.structural-source-unresolved-role",&gap)?,"actualOriginalAlternativeWitnessMemoryRenewalRequired":true}));}
                    }
                },Err(e)if e.starts_with("E_RESOURCE")=>{mapping=Some(current);break 'pairs;},Err(e)=>return Err(e)
            }
            if b.memory(&json!([artifacts,viable,gaps])).is_err(){break 'pairs;}
        }
        if viable.len()==1{
            let item=&viable[0];
            let qualified=if qualified_now.contains(&nonempty(item,"digest")?){super::donor(item)}else{reopen_lensed(item,donors,b,c)};
            match qualified{
                Ok(d)=>{completed.push(d);artifacts.push(viable.remove(0));},
                Err(e) if e.starts_with("E_RESOURCE")=>break 'pairs,
                Err(e)=>return Err(e)
            }
        }
        else if !viable.is_empty(){
            let mut gap=json!({"actualOriginalSourceImplementations":[identity(&donors[pair.a]),identity(&donors[pair.z])],
                "actualCompetingStructuralSourceAbstractionDigests":viable.iter().map(|r|r["digest"].clone()).collect::<Vec<_>>(),
                "actualCompetingOriginalResultLensMappings":viable.iter().map(|r|json!({"actualCandidateAbstractionDigest":r["digest"],"actualProgramDigest":r["body"]["frozenProgramDigest"],"actualOriginalResultRoleMapping":r["body"]["actualOriginalStructuralSourceLens"]["originalProjectionProof"]["actualOriginalResultRoleMapping"]})).collect::<Vec<_>>(),
                "actualOriginalResultRoleCorrespondenceUnresolved":true});
            if b.memory(&json!([artifacts,gaps,viable])).is_ok(){gap["actualRetainedCompetingStructuralSourceAbstractions"]=json!(viable);}
            else{gap["actualOriginalCompetingWitnessMemoryRenewalRequired"]=json!(true);}
            gaps.push(gap);
        }
        viable.clear();at+=1;cursor=OutputCursor::default();inner=Value::Null;
    }
    let incomplete=at<pairs.len();
    let pending=if incomplete{let body=json!({"schema":"asterion.control.structural-source-discovery-cursor/1","sourceRepresentationRevision":source_shapes::REVISION,"sourcePairInventoryDigest":pair_inventory,"originalSourceCorpusDigest":source_manifest,
        "nextPairIndex":at,"outputRoleCursor":cursor,"pendingOutputMapping":mapping,"pendingWrappedSearch":inner,
        "completedArtifacts":artifacts,"currentPairAlternatives":viable,"externalEffectsAuthorized":false});b.memory(&body)?;
        json!({"digest":digest("control.structural-source-discovery-cursor",&body)?,"body":body})}else{Value::Null};
    Ok((completed,artifacts,json!({"actualStructuralSourceLensCandidatePairs":pairs.len(),"actualStructuralSourceLensCompletedPairs":at,
        "actualWrappedSourceAbstractionSearchAttempts":attempted,"actualStructuralSourceLensSearchIncomplete":incomplete,
        "structuralSourceLensCheckpoint":pending,"actualStructuralSourceLensUnresolvedRoleMappings":gaps,
        "actualOriginalTargetFitOrIndependentLabelsUsed":false,"actualOriginalTargetMeaningEstablished":false,"externalEffectsAuthorized":false})))
}
