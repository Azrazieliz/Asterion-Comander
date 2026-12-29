//! Renewable source intake for a whole original engineering objective.
//! A local unsupported interpreter or source-indexing resource failure is
//! an unresolved mechanism, not a reason to erase independent source roles
//! or other goal strategies. Source closure identities still come only from
//! the native source linker and exact original repository bytes.
use super::*;

const SCHEMA:&str="asterion.control.whole-project-source-catalog-cursor/1";
const DOMAIN:&str="control.whole-project-source-catalog.cursor";

struct Source<'a>{root:String,snapshot:&'a Value,pin:String}
struct Pending<'a>{source:Source<'a>,declarations:std::collections::VecDeque<source_port_inventory::Declaration>}
fn manifest_pin(snapshot:&Value)->Result<String,String>{
    let manifest=source_port_inventory::manifest(snapshot)?;
    digest("control.whole-project-source-acquisition-identity",&json!({"repositoryId":snapshot["repositoryId"],"revision":snapshot["revision"],"sourceManifest":manifest,"exactSnapshotMetadataAndBytesDigest":digest("control.whole-project-original-source-snapshot",snapshot)?}))
}
fn sources(q:&Value)->Result<Vec<Source<'_>>,String>{
    let mut result=vec![];let mut seen=BTreeSet::new();
    for row in q["reviewedSourceRepositories"].as_array().into_iter().flatten(){
        let root=nonempty(row,"sourceRoot")?;if !seen.insert(root.clone()){return Err("E_PROVENANCE: duplicate whole-project source identity".into());}
        let snapshot=&row["snapshot"];result.push(Source{root,snapshot,pin:manifest_pin(snapshot)?});
    }
    if q["snapshot"]["files"].as_array().is_some_and(|x|!x.is_empty()){
        let root=nonempty(q,"sourceRoot")?;if !seen.insert(root.clone()){return Err("E_PROVENANCE: duplicate whole-project target source identity".into());}
        let snapshot=&q["snapshot"];result.push(Source{root,snapshot,pin:manifest_pin(snapshot)?});
    }
    Ok(result)
}
fn scope(q:&Value,rows:&[Source<'_>])->Result<String,String>{
    digest("control.whole-project-source-catalog-scope",&json!({"sourceRoot":q["sourceRoot"],"originalObjective":q["objective"],"exactOriginalSources":rows.iter().map(|s|json!([s.root,s.pin])).collect::<Vec<_>>(),"originalRequirementGraphDigest":q["nativeOriginalRequirementGraph"]["digest"],"binaryFailureEvidenceDigest":q["actualBinarySourceRepairBasis"]["digest"]}))
}
pub(super) fn is_cursor(value:&Value)->bool{value["body"]["schema"]==SCHEMA}
fn prior_indices(q:&Value,identity:&str)->Result<BTreeMap<String,Value>,String>{
    let cursor=&q["nativeWholeProjectSourceCatalogContinuation"];
    if cursor.is_null(){return Ok(BTreeMap::new());}
    let body=&cursor["body"];
    if body["schema"]!=SCHEMA||cursor["digest"]!=digest(DOMAIN,body)?||body["originalSourceAcquisitionScope"]!=identity||body["externalEffectsAuthorized"]!=false||body["sourcePublicationAuthorized"]!=false{
        return Err("E_PROVENANCE: original whole project source acquisition identity changed".into());
    }
    let mut out=BTreeMap::new();for row in body["pendingOriginalSourceIndexes"].as_array().ok_or("E_SCOPE: original pending source index inventory")?{
        let root=nonempty(row,"sourceRoot")?;let cp=&row["indexCheckpoint"];
        if cp.is_null()||out.insert(root,row.clone()).is_some(){return Err("E_INTEGRITY: duplicate or absent original source index checkpoint".into());}
    }
    Ok(out)
}
fn cursor(identity:&str,pending:Vec<Value>)->Result<Value,String>{
    if pending.is_empty(){return Ok(Value::Null);}
    let body=json!({"schema":SCHEMA,"originalSourceAcquisitionScope":identity,"pendingOriginalSourceIndexes":pending,"sourcePublicationAuthorized":false,"externalEffectsAuthorized":false,"cachedSourceProgramsAcceptedWithoutOriginalRelinking":false});
    Ok(json!({"body":body,"digest":digest(DOMAIN,&body)?}))
}
fn fatal(e:&str)->bool{["E_CANCELLED","E_INTEGRITY","E_REVISION","E_PROVENANCE"].iter().any(|p|e.starts_with(*p))}
fn memory_cost(port:&source_port_inventory::Port)->Result<u64,String>{
    let mut bytes=0u64;for value in [&port.declaration.entry,&port.declaration.indexed,&port.signature,&port.program,&port.actual_source_binding]{bytes=bytes.saturating_add(super::super::resident_bytes(value)?.saturating_mul(2));}
    Ok(bytes.saturating_add((port.declaration.name.len()+port.declaration.language.len()+port.program_digest.len())as u64))
}
fn static_interface(snapshot:&Value,declaration:&source_port_inventory::Declaration,q:&Value,b:&mut Budget,c:&AtomicBool)->Result<Value,String>{
    if let Some(signature)=source_port_inventory::declared(declaration){return Ok(signature);}
    let Ok(mut child)=b.investigation_slice(4)else{return Ok(Value::Null);};
    let parsed=source_port_inventory::declared_from_source(snapshot,declaration,&q["grant"],&mut child,c);b.settle_investigation(&child)?;
    match parsed{Ok(v)=>Ok(v.unwrap_or(Value::Null)),Err(e)if fatal(&e)=>Err(e),Err(e)=>Ok(json!({"actualOriginalTypeOnlyAcquisitionUnresolved":e}))}
}

/// Fairly discover and link source roles from each source root. The remaining
/// whole-project computation grant is deliberately protected. A source
/// linkage failure retains its actual declaration and, where available,
/// independently acquired type-only source interface. Such rows are never
/// supplied as executable source mechanisms.
pub(super) fn acquire(q:&Value,b:&mut Budget,c:&AtomicBool)->Result<(Vec<Owned>,Vec<Value>,Value),String>{
    let rows=sources(q)?;let identity=scope(q,&rows)?;let prior=prior_indices(q,&identity)?;
    if prior.keys().any(|root|!rows.iter().any(|s|&s.root==root)){return Err("E_REVISION: original source catalog continuation owner missing".into());}
    if rows.is_empty(){return Ok((vec![],vec![],Value::Null));}
    let mut catalog=vec![];let mut unsupported=vec![];let mut index_pending=vec![];let mut work=vec![];
    let mut acquisition=match b.investigation_slice(3){Ok(v)=>v,Err(e)=>return Ok((catalog,vec![json!({"actualOriginalCatalogAcquisitionDeferred":e,"actualOriginalSourceIdentities":rows.iter().map(|s|json!([s.root,s.pin])).collect::<Vec<_>>()})],q["nativeWholeProjectSourceCatalogContinuation"].clone()))};
    let total=rows.len();
    for (i,source) in rows.into_iter().enumerate(){
        if c.load(Ordering::Acquire){return Err("E_CANCELLED: original whole-project source acquisition".into());}
        let continuation=prior.get(&source.root);
        if continuation.is_some_and(|r|r["exactSourceManifestDigest"]!=source.pin){return Err("E_REVISION: source indexing continuation original manifest changed".into());}
        // Independent source-index acquisition cannot consume the entire
        // remaining source grant before other repositories receive a turn.
        let slice=acquisition.investigation_slice((total.saturating_sub(i)as u64).saturating_mul(2).max(2));
        let index_checkpoint=continuation.map(|r|&r["indexCheckpoint"]).or_else(||if q["sourceRoot"]==source.root&&q["architectureIndexCheckpoint"].is_object(){Some(&q["architectureIndexCheckpoint"])}else{None});
        let actual=match slice{Ok(mut child)=>{let r=ranked_declarations(source.snapshot,q,&mut child,c,index_checkpoint);acquisition.settle_investigation(&child)?;r},Err(e)=>Err(e)};
        match actual{
            Ok((declarations,mut report))=>{
                if report["indexCheckpoint"].is_object(){let cp=report.as_object_mut().unwrap().remove("indexCheckpoint").unwrap();report["actualOriginalSourceIndexCheckpointDigest"]=cp["digest"].clone();index_pending.push(json!({"sourceRoot":source.root,"exactSourceManifestDigest":source.pin,"indexCheckpoint":cp}));}
                unsupported.push(json!({"sourceRoot":source.root,"exactSourceManifestDigest":source.pin,"sourceInventoryCoverage":report}));
                work.push(Pending{source,declarations:declarations.into()});
            },
            Err(e) if fatal(&e)=>return Err(e),
            Err(e)=>{
                if let Some(cp)=index_checkpoint{index_pending.push(json!({"sourceRoot":source.root,"exactSourceManifestDigest":source.pin,"indexCheckpoint":cp}));}
                unsupported.push(json!({"sourceRoot":source.root,"exactSourceManifestDigest":source.pin,"actualOriginalSourceInventoryUnresolved":e,"actualOtherSourceRootsRemainAdmissible":true}));
            },
        }
    }
    let memory=q["grant"]["memoryBytes"].as_u64().unwrap_or(192<<20);let retained_limit=memory/3;
    let total_limit=q["grant"]["maxRelevantSourceRolesTotal"].as_u64().unwrap_or_else(||(memory/(2*1024*1024)).max(4));
    let mut retained=0u64;let mut stopped=false;
    loop{
        let mut progressed=false;
        for item in &mut work{
            let Some(declaration)=item.declarations.pop_front()else{continue;};progressed=true;
            if c.load(Ordering::Acquire){return Err("E_CANCELLED: original source role linking".into());}
            if catalog.len()as u64>=total_limit||retained>=retained_limit||acquisition.remaining_steps()==0||acquisition.remaining_primitive()==0{
                item.declarations.push_front(declaration);stopped=true;break;
            }
            // Every callable receives its own source-only investigation
            // quantum. A failure in its lowering does not invalidate either
            // the other linked ports or the exact role inventory.
            let mut child=match acquisition.investigation_slice(2){Ok(v)=>v,Err(_)=>{item.declarations.push_front(declaration);stopped=true;break;}};
            let linked=source_port_inventory::link(item.source.snapshot,&declaration,&q["grant"],&mut child,c);
            acquisition.settle_investigation(&child)?;
            match linked{
                Ok(port)=>{let cost=memory_cost(&port)?;if retained.saturating_add(cost)<=retained_limit{retained=retained.saturating_add(cost);catalog.push(Owned{root:item.source.root.clone(),port});}else{unsupported.push(json!({"sourceRoot":item.source.root,"actualOriginalDeclaration":declaration.entry,"actualOriginalProgramDigest":port.program_digest,"actualOriginalSourceRoleDeferredForMemory":true,"actualOriginalNativeRoleRetainedAsExecutable":false}));}},
                Err(e)if fatal(&e)=>return Err(e),
                Err(e)=>{let interface=static_interface(item.source.snapshot,&declaration,q,&mut acquisition,c)?;unsupported.push(json!({"sourceRoot":item.source.root,"entry":declaration.entry,"unresolved":e,"actualOriginalTypeOnlySourceInterface":interface,"actualOriginalNativeSourceExecutionNotRequiredForDeclaration":true,"actualOriginalBodyBehaviorEstablished":false}));},
            }
        }
        if !progressed||stopped{break;}
    }
    for item in work{if !item.declarations.is_empty(){unsupported.push(json!({"sourceRoot":item.source.root,"exactSourceManifestDigest":item.source.pin,"actualDeferredSourceDeclarationCount":item.declarations.len(),"actualDeferredOriginalSourceDeclarations":item.declarations.iter().map(|d|&d.entry).collect::<Vec<_>>(),"actualIndependentSourceMechanismsAlreadyRetained":true,"actualSourceRoleInventoryExhausted":false}));}}
    b.settle_investigation(&acquisition)?;
    let continuation=cursor(&identity,index_pending)?;
    Ok((catalog,unsupported,continuation))
}
