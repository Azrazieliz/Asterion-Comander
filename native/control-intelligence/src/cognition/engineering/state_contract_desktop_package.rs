//! Compile original source-derived interaction graph into actual native JVM
//! desktop route classes. The plan is pinned together with the dispatcher
//! contract; no platform or domain-specific route template defines the goal.
use super::*;
pub(super) fn package(objective:&str,graph:&Value,architecture:&Value,b:&mut Budget,c:&AtomicBool)->Result<(Value,Value,Vec<Value>),String>{
 let(mut plan,mut acceptance,_)=super::super::interaction_architecture::derive(objective,graph,architecture,b,c)?;
 let mut files=vec![];let mut manifest=vec![];let mut registry=String::new();
 for row in plan["body"]["actualSpecificNestedRoutes"].as_array().ok_or("E_SCOPE: original desktop routes")?{
  let id=nonempty(row,"id")?;let kind=nonempty(row,"kind")?;
  if !id.bytes().all(|v|v.is_ascii_alphanumeric()||v==b'_'){return Err("E_INTEGRITY: original desktop route identity".into());}
  let method=match kind.as_str(){"overview"=>"overview","workflow-group"=>"workflowGroup","task-flow"=>"taskFlow","role-workspace"=>"roleWorkspace","record-detail"=>"recordDetail","record-collection"|"value-collection"=>"collection","value-inspection"=>"valueInspection","command"=>"command","history"=>"history",_=>return Err("E_SCOPE: original desktop renderer unresolved".into())};
  let class=format!("DesktopView_{id}");let path=format!("{class}.java");let source=format!("import java.util.Map;\nfinal class {class} extends StateContractDesktop.RouteComponent {{\n String id(){{return \"{id}\";}}\n void render(StateContractDesktop host,Map<String,Object> route)throws Exception{{host.{method}(route);}}\n}}\n");
  registry.push_str(&format!("case \"{id}\": return new {class}();\n"));
  manifest.push(json!({"routeId":id,"path":path,"sha256":hash(&source),"originalRouteKind":kind,"actualNativeDesktopClass":class,"actualTargetRenderBinding":method}));files.push(file(&path,source));
 }
 plan["body"]["actualSourceGeneratedComponentManifest"]=json!(manifest);plan["body"]["actualNativeDesktopInteractionRenderer"]=json!(true);
 plan["digest"]=json!(digest("control.state-contract-interaction-architecture",&plan["body"])?);
 acceptance["originalInteractionPlanDigest"]=plan["digest"].clone();acceptance["actualDesktopNativeRenderInspectionRequired"]=json!(true);
 if let Some(rows)=acceptance["actualOriginalRouteInspectionObligations"].as_array_mut(){for row in rows{let m=manifest.iter().find(|m|m["routeId"]==row["actualOriginalRoute"]).ok_or("E_INTEGRITY: original desktop route assessment identity")?;row["sourceComponentPath"]=m["path"].clone();row["sourceComponentSha256"]=m["sha256"].clone();row["actualNativeDesktopComponentClass"]=m["actualNativeDesktopClass"].clone();}}
 files.push(file("GeneratedDesktopRoutes.java",format!("final class GeneratedDesktopRoutes {{ static StateContractDesktop.RouteComponent find(String id){{switch(id){{{registry}default:return null;}}}}}}\n")));
 files.push(file("StateContractDesktop.java",include_str!("state_contract_desktop.java").to_owned()));files.push(file("StateContractDesktopEditors.java",include_str!("state_contract_desktop_editors.java").to_owned()));
 Ok((plan,acceptance,files))
}
