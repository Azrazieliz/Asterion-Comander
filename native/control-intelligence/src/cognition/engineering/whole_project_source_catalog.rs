//! Renewable source intake for a whole original engineering objective.
//! A local unsupported interpreter or source-indexing resource failure is
//! an unresolved mechanism, not a reason to erase independent source roles
//! or other goal strategies. Source closure identities still come only from
//! the native source linker and exact original repository bytes.
use super::*;

const SCHEMA:&str="asterion.control.whole-project-source-catalog-cursor/2";
const LEGACY_SCHEMA:&str="asterion.control.whole-project-source-catalog-cursor/1";
const DOMAIN:&str="control.whole-project-source-catalog.cursor";

struct Source<'a>{root:String,snapshot:&'a Value,pin:String}
struct Pending<'a>{source:Source<'a>,declarations:std::collections::VecDeque<source_port_inventory::Declaration>}
#[derive(Clone,Default)]struct RoleProgress{completed:BTreeMap<String,Value>,deferred:BTreeSet<String>,preferred:BTreeSet<String>,index:Option<Value>,has_uninvestigated:bool,requires_reopen:bool}
fn pin(v:&Value)->bool{v.as_str().is_some_and(|s|s.len()==64&&s.bytes().all(|b|b.is_ascii_hexdigit()))}
fn valid_role_id(s:&str)->bool{s.len()==64&&s.bytes().all(|b|b.is_ascii_hexdigit())}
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
pub(super) fn is_cursor(value:&Value)->bool{value["body"]["schema"]==SCHEMA||value["body"]["schema"]==LEGACY_SCHEMA}
pub(super) fn pending(value:&Value)->bool{if !is_cursor(value){return false;}if value["body"]["schema"]==LEGACY_SCHEMA{return value["body"]["pendingOriginalSourceIndexes"].as_array().is_some_and(|r|!r.is_empty());}value["body"]["actualProductiveSourceRoleAcquisitionPending"]==true}
fn prior_state(q:&Value,identity:&str,rows:&[Source<'_>])->Result<(BTreeMap<String,Value>,BTreeMap<String,RoleProgress>),String>{
 let cursor=&q["nativeWholeProjectSourceCatalogContinuation"];if cursor.is_null(){return Ok((BTreeMap::new(),BTreeMap::new()));}let body=&cursor["body"];
 if !is_cursor(cursor)||cursor["digest"]!=digest(DOMAIN,body)?||body["originalSourceAcquisitionScope"]!=identity||body["externalEffectsAuthorized"]!=false||body["sourcePublicationAuthorized"]!=false{return Err("E_PROVENANCE: original whole project source acquisition identity changed".into());}
 let mut indices=BTreeMap::new();for row in body["pendingOriginalSourceIndexes"].as_array().ok_or("E_SCOPE: original pending source index inventory")?{let root=nonempty(row,"sourceRoot")?;let cp=&row["indexCheckpoint"];if cp.is_null()||indices.insert(root,row.clone()).is_some(){return Err("E_INTEGRITY: duplicate or absent original source index checkpoint".into());}}
 let mut progress=BTreeMap::new();if body["schema"]==SCHEMA{for row in body["actualOriginalSourceRolePages"].as_array().ok_or("E_SCOPE: original source role acquisition page inventory")?{let root=nonempty(row,"sourceRoot")?;let actual=rows.iter().find(|r|r.root==root).ok_or("E_PROVENANCE: original source role page owner missing")?;if row["exactSourceManifestDigest"]!=actual.pin{return Err("E_REVISION: original source role page source manifest changed".into());}
  let completed=row["actualCompletedSourceRoleIdentities"].as_object().ok_or("E_SCOPE: original completed source role identities")?.iter().map(|(k,r)|{if !valid_role_id(k)||!matches!(r["state"].as_str(),Some("linked"|"unsupported"))||r["state"]=="linked"&&!pin(&r["programDigest"])||r["state"]=="unsupported"&&!pin(&r["reasonDigest"]){return Err("E_INTEGRITY: invalid retained original source role source-only receipt".to_owned());}Ok((k.clone(),r.clone()))}).collect::<Result<BTreeMap<_,_>,String>>()?;
  let deferred=row["actualResourceDeferredSourceRoleIdentities"].as_array().ok_or("E_SCOPE: original deferred source role identities")?.iter().map(|r|r.as_str().filter(|s|valid_role_id(s)).map(str::to_owned).ok_or("E_INTEGRITY: invalid retained resource-deferred declaration identity")).collect::<Result<BTreeSet<_>,_>>()?;
  let preferred=row["actualPreferredSourceRoleReopenIdentities"].as_array().ok_or("E_SCOPE: original preferred source role anchors")?.iter().map(|r|r.as_str().filter(|s|valid_role_id(s)).map(str::to_owned).ok_or("E_INTEGRITY: invalid retained original source role anchor")).collect::<Result<BTreeSet<_>,_>>()?;
  if deferred.iter().any(|id|completed.contains_key(id))||preferred.iter().any(|id|completed.get(id).is_none_or(|r|r["state"]!="linked")){return Err("E_INTEGRITY: original role page progress namespaces overlap or source anchor missing".into());}
  let index=row["retainedCompletedSourceIndex"].as_object().map(|_|row["retainedCompletedSourceIndex"].clone());if let Some(index)=&index{if index["state"]!="indexed"{return Err("E_INTEGRITY: retained source index is not completed".into());}}
  let p=RoleProgress{completed,deferred,preferred,index,has_uninvestigated:row["actualOriginalUninvestigatedSourceRolesRemain"]==true,requires_reopen:row["actualSourceLinkReopenNeedsRenewal"]==true};if progress.insert(root,p).is_some(){return Err("E_INTEGRITY: duplicate original source role progress owner".into());}
 }}
 Ok((indices,progress))
}
fn cursor(identity:&str,pending:Vec<Value>,progress:&BTreeMap<String,RoleProgress>,pins:&BTreeMap<String,String>,memory:u64)->Result<Value,String>{
 let productive=!pending.is_empty()||progress.values().any(|p|p.has_uninvestigated||!p.deferred.is_empty()||p.requires_reopen);if progress.is_empty()&&pending.is_empty(){return Ok(Value::Null);}
 let mut remaining_index_memory=memory/8;let mut rows=vec![];for(root,p)in progress{let mut index=Value::Null;if let Some(actual)=&p.index{let cost=super::super::resident_bytes(actual)?.saturating_mul(2);if cost<=remaining_index_memory{remaining_index_memory=remaining_index_memory.saturating_sub(cost);index=actual.clone();}}
  rows.push(json!({"sourceRoot":root,"exactSourceManifestDigest":pins.get(root),"actualCompletedSourceRoleIdentities":p.completed,"actualResourceDeferredSourceRoleIdentities":p.deferred,"actualPreferredSourceRoleReopenIdentities":p.preferred,"retainedCompletedSourceIndex":index,"actualOriginalUninvestigatedSourceRolesRemain":p.has_uninvestigated,"actualSourceLinkReopenNeedsRenewal":p.requires_reopen}));}
 let body=json!({"schema":SCHEMA,"originalSourceAcquisitionScope":identity,"pendingOriginalSourceIndexes":pending,"actualOriginalSourceRolePages":rows,"sourcePublicationAuthorized":false,"externalEffectsAuthorized":false,"cachedSourceProgramsAcceptedWithoutOriginalRelinking":false,"actualRenewableRoleAcquisitionNoFixedTotalRoleCeiling":true,"actualProductiveSourceRoleAcquisitionPending":productive});Ok(json!({"body":body,"digest":digest(DOMAIN,&body)?}))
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
    let rows=sources(q)?;let identity=scope(q,&rows)?;let exact_page=q["nativeWholeProjectExactSourceRolePage"].as_array();let mut exact=BTreeMap::<(String,String),(usize,String)>::new();if let Some(page)=exact_page{for(i,row)in page.iter().enumerate(){let root=nonempty(row,"sourceRoot")?;let id=nonempty(row,"declarationIdentity")?;let program=nonempty(row,"programDigest")?;if !valid_role_id(&id)||!valid_role_id(&program)||!rows.iter().any(|r|r.root==root)||exact.insert((root,id),(i,program)).is_some(){return Err("E_INTEGRITY: exact previous source role page scope changed".into());}}}let (prior,mut progress)=prior_state(q,&identity,&rows)?;let pins=rows.iter().map(|s|(s.root.clone(),s.pin.clone())).collect::<BTreeMap<_,_>>();
    if prior.keys().any(|root|!rows.iter().any(|s|&s.root==root)){return Err("E_REVISION: original source catalog continuation owner missing".into());}
    if rows.is_empty(){return Ok((vec![],vec![],Value::Null));}
    let mut catalog=vec![];let mut unsupported=vec![];let mut index_pending=vec![];let mut work=vec![];
    let mut acquisition=match b.investigation_slice(3){Ok(v)=>v,Err(e)=>return Ok((catalog,vec![json!({"actualOriginalCatalogAcquisitionDeferred":e,"actualOriginalSourceIdentities":rows.iter().map(|s|json!([s.root,s.pin])).collect::<Vec<_>>()})],q["nativeWholeProjectSourceCatalogContinuation"].clone()))};
    let total=rows.len();
    for (i,source) in rows.into_iter().enumerate(){
        if c.load(Ordering::Acquire){return Err("E_CANCELLED: original whole-project source acquisition".into());}
        let continuation=prior.get(&source.root);let state=progress.entry(source.root.clone()).or_default();state.requires_reopen=false;
        let mut role_query=q.clone();if exact_page.is_some(){let mut selected=exact.iter().filter(|((root,_),_)|root==&source.root).map(|((_,id),(i,_))|(*i,id.clone())).collect::<Vec<_>>();selected.sort_by_key(|r|r.0);if selected.is_empty(){continue;}role_query["nativeSourceRoleDiscoveryExactPage"]=json!(selected.into_iter().map(|(_,id)|id).collect::<Vec<_>>());}role_query["nativeSourceRoleDiscoveryCompletedEntries"]=json!(state.completed);role_query["nativeSourceRoleDiscoveryDeferredEntries"]=json!(state.deferred);role_query["nativeSourceRoleDiscoveryPreferredReopenEntries"]=json!(state.preferred);if let Some(index)=&state.index{role_query["nativeSourceRoleDiscoveryCompletedIndex"]=index.clone();}
        if continuation.is_some_and(|r|r["exactSourceManifestDigest"]!=source.pin){return Err("E_REVISION: source indexing continuation original manifest changed".into());}
        // Independent source-index acquisition cannot consume the entire
        // remaining source grant before other repositories receive a turn.
        let slice=acquisition.investigation_slice((total.saturating_sub(i)as u64).saturating_mul(2).max(2));
        let index_checkpoint=continuation.map(|r|&r["indexCheckpoint"]).or_else(||if q["sourceRoot"]==source.root&&q["architectureIndexCheckpoint"].is_object(){Some(&q["architectureIndexCheckpoint"])}else{None});
        let actual=match slice{Ok(mut child)=>{let r=ranked_declarations(source.snapshot,&role_query,&mut child,c,index_checkpoint);acquisition.settle_investigation(&child)?;r},Err(e)=>Err(e)};
        match actual{
            Ok((declarations,mut report))=>{
                state.has_uninvestigated=report["actualOriginalUninvestigatedRoleCountTotal"].as_u64().unwrap_or(0)>0;
                if report["retainedCompletedSourceIndex"].is_object(){state.index=report.as_object_mut().unwrap().remove("retainedCompletedSourceIndex");report["actualCompletedSourceIndexRetainedForExactReopen"]=json!(true);}
                if report["indexCheckpoint"].is_object(){let cp=report.as_object_mut().unwrap().remove("indexCheckpoint").unwrap();report["actualOriginalSourceIndexCheckpointDigest"]=cp["digest"].clone();index_pending.push(json!({"sourceRoot":source.root,"exactSourceManifestDigest":source.pin,"indexCheckpoint":cp}));}
                unsupported.push(json!({"sourceRoot":source.root,"exactSourceManifestDigest":source.pin,"sourceInventoryCoverage":report}));
                work.push(Pending{source,declarations:declarations.into()});
            },
            Err(e) if fatal(&e)=>return Err(e),
            Err(e)=>{
                state.has_uninvestigated=true;
                if let Some(cp)=index_checkpoint{index_pending.push(json!({"sourceRoot":source.root,"exactSourceManifestDigest":source.pin,"indexCheckpoint":cp}));}
                unsupported.push(json!({"sourceRoot":source.root,"exactSourceManifestDigest":source.pin,"actualOriginalSourceInventoryUnresolved":e,"actualOtherSourceRootsRemainAdmissible":true}));
            },
        }
    }
    let memory=q["grant"]["memoryBytes"].as_u64().unwrap_or(192<<20);let retained_limit=memory/3;
    let total_limit=if exact_page.is_some(){exact.len()as u64}else{q["grant"]["maxRelevantSourceRolesTotal"].as_u64().unwrap_or_else(||(memory/(2*1024*1024)).max(4))};
    let mut retained=0u64;let mut stopped=false;
    loop{
        let mut progressed=false;
        for item in &mut work{
            let Some(declaration)=item.declarations.pop_front()else{continue;};progressed=true;
            let id=source_requirement_role_discovery::role_identity(&declaration)?;let state=progress.get_mut(&item.source.root).ok_or("E_INTEGRITY: original source role page owner")?;let prior_role=state.completed.get(&id).cloned();let reopening=prior_role.as_ref().is_some_and(|r|r["state"]=="linked");let retry=state.deferred.contains(&id);
            if c.load(Ordering::Acquire){return Err("E_CANCELLED: original source role linking".into());}
            if catalog.len()as u64>=total_limit||retained>=retained_limit||acquisition.remaining_steps()==0||acquisition.remaining_primitive()==0{
                state.has_uninvestigated|=!reopening&&!retry;state.requires_reopen|=reopening;item.declarations.push_front(declaration);stopped=true;break;
            }
            // Every callable receives its own source-only investigation
            // quantum. A failure in its lowering does not invalidate either
            // the other linked ports or the exact role inventory.
            let mut child=match acquisition.investigation_slice(if retry&&item.declarations.is_empty(){1}else{2}){Ok(v)=>v,Err(_)=>{state.has_uninvestigated|=!reopening&&!retry;state.requires_reopen|=reopening;item.declarations.push_front(declaration);stopped=true;break;}};
            let linked=source_port_inventory::link(item.source.snapshot,&declaration,&q["grant"],&mut child,c);
            acquisition.settle_investigation(&child)?;
            match linked{
                Ok(port)=>{let cost=memory_cost(&port)?;let digest=port.program_digest.clone();if exact_page.is_some()&&exact.get(&(item.source.root.clone(),id.clone())).is_none_or(|(_,pin)|pin!=&digest){return Err("E_REVISION: exact retained original graph source program identity changed on relink".into());}let prior_pin=prior_role.as_ref().and_then(|r|r["programDigest"].as_str());if prior_pin.is_some_and(|p|p!=digest){unsupported.push(json!({"sourceRoot":item.source.root,"actualOriginalDeclaration":declaration.entry,"actualOriginalPreviouslyLinkedProgramDigest":prior_pin,"actualCurrentOriginalRelinkedProgramDigest":digest,"actualDifferentSourceLoweringNeedsIndependentBehaviorEvidence":true,"cachedProgramNotUsed":true}));}
                    state.deferred.remove(&id);let mut receipt=json!({"state":"linked","programDigest":digest,"reopenCount":prior_role.as_ref().and_then(|r|r["reopenCount"].as_u64()).unwrap_or(0).saturating_add(u64::from(reopening))});if let Some(old)=prior_pin.filter(|p|*p!=digest){receipt["previousProgramDigest"]=json!(old);}state.completed.insert(id.clone(),receipt);
                    if retained.saturating_add(cost)<=retained_limit{retained=retained.saturating_add(cost);state.preferred.insert(id);catalog.push(Owned{root:item.source.root.clone(),port});}else{state.requires_reopen=true;unsupported.push(json!({"sourceRoot":item.source.root,"actualOriginalDeclaration":declaration.entry,"actualOriginalProgramDigest":digest,"actualOriginalSourceRoleDeferredForMemory":true,"actualOriginalNativeRoleRetainedAsExecutable":false}));}},
                Err(e)if fatal(&e)=>return Err(e),
                Err(e)=>{let resource=e.starts_with("E_RESOURCE");if exact_page.is_some()&&!resource{return Err(format!("E_REVISION: previous original graph source declaration no longer links: {e}"));}if resource&&!reopening{state.deferred.insert(id.clone());}else if resource&&reopening{state.requires_reopen=true;}else{state.deferred.remove(&id);state.preferred.remove(&id);let mut receipt=json!({"state":"unsupported","reasonDigest":digest("control.whole-project-source-role-link-limitation",&json!(e))?});if let Some(previous)=prior_role.as_ref().and_then(|r|r["programDigest"].as_str()){receipt["previousProgramDigest"]=json!(previous);receipt["actualPreviouslyLinkedSourceNoLongerReopens"]=json!(true);}state.completed.insert(id.clone(),receipt);}
                    let interface=static_interface(item.source.snapshot,&declaration,q,&mut acquisition,c)?;unsupported.push(json!({"sourceRoot":item.source.root,"entry":declaration.entry,"actualOriginalDeclarationProgressIdentity":id,"unresolved":e,"actualOriginalTypeOnlySourceInterface":interface,"actualOriginalNativeSourceExecutionNotRequiredForDeclaration":true,"actualOriginalBodyBehaviorEstablished":false,"actualOriginalSourceRoleRetryRequiresRenewedGrant":resource,"actualPreviousSourceRoleProgramNotReusedWithoutRelink":reopening}));},
            }
        }
        if !progressed||stopped{break;}
    }
    for item in work{if !item.declarations.is_empty(){let state=progress.get_mut(&item.source.root).ok_or("E_INTEGRITY: original pending declaration source page owner")?;state.has_uninvestigated=true;unsupported.push(json!({"sourceRoot":item.source.root,"exactSourceManifestDigest":item.source.pin,"actualDeferredSourceDeclarationCount":item.declarations.len(),"actualDeferredOriginalSourceDeclarations":item.declarations.iter().map(|d|&d.entry).collect::<Vec<_>>(),"actualIndependentSourceMechanismsAlreadyRetained":true,"actualSourceRoleInventoryExhausted":false}));}}
    b.settle_investigation(&acquisition)?;
    // Keep only recent attested anchors as preferred; all older completed
    // identities remain available for typed cross-page reopening.
    for (root,state) in &mut progress{let admitted=catalog.iter().filter(|o|&o.root==root).map(|o|source_requirement_role_discovery::role_identity(&o.port.declaration)).collect::<Result<BTreeSet<_>,_>>()?;let linked=state.completed.iter().filter(|(_,r)|r["state"]=="linked").collect::<Vec<_>>();let absent=linked.iter().filter(|(id,_)|!admitted.contains(*id)).count();let needs_rotation=absent>0&&linked.iter().any(|(id,row)|!admitted.contains(*id)&&row["reopenCount"].as_u64().unwrap_or(0)==0);state.requires_reopen|=needs_rotation;if absent>0{unsupported.push(json!({"sourceRoot":root,"actualPreviouslyLinkedSourceRolesOutsideCurrentResidentCatalog":absent,"actualPriorSourceRolesRemainReopenableFromExactOriginalSource":true,"actualUnobservedPriorSourceRoleReopenRotationPending":needs_rotation,"actualWiderResidentCatalogGrantMayBeRequiredForJointArchitecture":true}));}if !admitted.is_empty(){state.preferred=admitted;}}
    if exact_page.is_some(){if catalog.len()!=exact.len(){return Err("E_RESOURCE: exact previous whole-project graph source role page needs renewed acquisition grant".into());}catalog.sort_by_key(|o|source_requirement_role_discovery::role_identity(&o.port.declaration).ok().and_then(|id|exact.get(&(o.root.clone(),id)).map(|r|r.0)).unwrap_or(usize::MAX));for p in progress.values_mut(){p.has_uninvestigated=false;p.requires_reopen=false;}let continuation=cursor(&identity,index_pending,&progress,&pins,memory)?;return Ok((catalog,unsupported,continuation));}
    let continuation=cursor(&identity,index_pending,&progress,&pins,memory)?;
    Ok((catalog,unsupported,continuation))
}
