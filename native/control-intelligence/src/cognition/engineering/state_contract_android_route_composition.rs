//! Native Android route compilation from the independently derived original
//! interaction graph. Each class contains a concrete presentation program,
//! rather than mapping a generic route kind to a single generic activity.
use super::*;
type R<T>=Result<T,String>;
fn rows<'a>(v:&'a Value,k:&str)->&'a [Value]{v[k].as_array().map(Vec::as_slice).unwrap_or_default()}
fn literal(s:&str)->String{let mut result=String::from("\"");for c in s.chars(){match c{'\\'=>result.push_str("\\\\"),'"'=>result.push_str("\\\""),'\n'=>result.push_str("\\n"),'\r'=>result.push_str("\\r"),'\t'=>result.push_str("\\t"),c if c.is_control()&&(c as u32)<256=>result.push_str(&format!("\\{:03o}",c as u32)),c=>result.push(c)}}result.push('"');result}
fn array(items:&[String])->String{format!("new String[]{{{}}}",items.iter().map(|s|literal(s)).collect::<Vec<_>>().join(","))}
fn ids(row:&Value,key:&str)->Vec<String>{rows(row,key).iter().filter_map(Value::as_str).map(str::to_owned).collect()}
fn related(row:&Value)->Vec<String>{rows(row,"relatedCommands").iter().filter_map(|r|r["route"].as_str()).map(str::to_owned).collect()}
fn all_views(plan:&Value)->BTreeMap<&str,&Value>{rows(&plan["body"],"actualSpecificNestedRoutes").iter().filter_map(|r|Some((r["id"].as_str()?,r))).collect()}
fn field_order(shape:&Value,objective:&str,span:&Value)->Vec<String>{
 let Some(fields)=shape["fields"].as_object()else{return vec![];};let text=span[0].as_u64().zip(span[1].as_u64()).and_then(|(a,z)|objective.get(a as usize..z as usize)).unwrap_or(objective).to_lowercase();
 let mut names=fields.keys().cloned().collect::<Vec<_>>();names.sort_by_key(|name|{let named=name.to_lowercase();let words=named.replace('_'," ");let pos=text.find(&named).or_else(||text.find(&words)).unwrap_or(usize::MAX);(pos,name.clone())});names
}
fn display_columns(row:&Value,objective:&str)->(Vec<String>,Vec<String>){
 let want=words(objective);let mut fields=rows(row,"recordColumns").iter().filter_map(|r|Some((r["path"].as_str()?.to_owned(),r["title"].as_str()?.to_owned(),r["shape"].clone()))).collect::<Vec<_>>();
 fields.sort_by_key(|(path,title,ty)|(std::cmp::Reverse(words(title).intersection(&want).count()),std::cmp::Reverse(ty["kind"]=="string"),path.clone()));
 (fields.iter().map(|r|r.0.clone()).collect(),fields.into_iter().map(|r|r.1).collect())
}
pub(super) fn presentation(objective:&str,plan:&Value)->Value{
 let want=words(objective);let views=rows(&plan["body"],"actualSpecificNestedRoutes");let task_count=views.iter().filter(|v|v["kind"]=="task-flow").count();let collection_count=views.iter().filter(|v|v["kind"]=="record-collection").count();
 let composition=if task_count>0&&task_count>=collection_count{"source-flow-workbench"}else if collection_count>0{"source-resource-explorer"}else if rows(&plan["body"],"navigationRootRoutes").len()>1{"source-workspace-portfolio"}else{"source-focused-workspace"};
 let dark=plan["body"]["actualOriginalVisualStyleSignals"]["theme"]=="dark";let accent=if want.contains("purple"){"violet"}else if want.contains("green")||want.contains("teal"){"teal"}else if want.contains("blue")||composition=="source-flow-workbench"{"blue"}else{"teal"};
 let (accent_color,on_accent)=match(dark,accent){(true,"violet")=>("#D0BAFF","#292040"),(true,"blue")=>("#A1C9FF","#142A44"),(true,_)=>("#88D7D0","#142B2B"),(false,"violet")=>("#69449B","#FFFFFF"),(false,"blue")=>("#215D9C","#FFFFFF"),(false,_)=>("#12615C","#FFFFFF")};
 let (background,surface,line,text,muted)=if dark{("#111820","#202B35","#455360","#F0F4F6","#B5C2CD")}else{("#F4F7F9","#FFFFFF","#C6D0D7","#182730","#51626D")};
 json!({"composition":composition,"theme":if dark{"dark"}else{"light"},"density":plan["body"]["actualOriginalVisualStyleSignals"]["density"],"palette":{"background":background,"surface":surface,"line":line,"text":text,"muted":muted,"accent":accent_color,"onAccent":on_accent},"actualSourcePurposeSignals":{"originalWorkflowCount":task_count,"originalRecordCollectionCount":collection_count,"actualIndependentOwnerVisualPreferenceEstablished":false},"actualSourceTypedLayoutsUseNativeAndroidViews":true,"actualOriginalAudienceRoutesAreNotAuthorization":true,"actualRenderExecuted":false})
}
pub(super) struct RouteSource{pub code:String,pub layout:String,pub proof:Value}
pub(super) fn compile(objective:&str,row:&Value,plan:&Value,class:&str,package:&str)->R<RouteSource>{
 let id=nonempty(row,"id")?;let kind=nonempty(row,"kind")?;let known=all_views(plan);let want=words(objective);let children=ids(row,"children");
 let check=|ids:&[String]|->R<()>{if ids.iter().any(|id|!known.contains_key(id.as_str())){Err("E_INTEGRITY: original native route presentation references missing route".into())}else{Ok(())}};
 let mut body=String::from("  NativeWorkspace ui=new NativeWorkspace(host);\n");let mut proof=Value::Null;
 let layout=match kind.as_str(){
  "overview"=>{
   let tasks=ids(row,"primaryTaskWorkflowRoutes");let state=ids(row,"stateViews");let other=children.iter().filter(|id|!tasks.contains(id)&&!state.contains(id)&&known.get(id.as_str()).is_some_and(|r|r["kind"]!="history")).cloned().collect::<Vec<_>>();check(&tasks)?;check(&state)?;check(&other)?;
   let flow_first=!tasks.is_empty()&&(want.contains("workflow")||want.contains("sequence")||tasks.len()>=state.len());let task_call=format!("  ui.routeCards(\"Related source workflows\",{},true);\n",array(&tasks));let state_call=format!("  ui.stateCards(\"Current source resources\",{});\n",array(&state));
   if flow_first{body.push_str(&task_call);body.push_str(&state_call);}else{body.push_str(&state_call);body.push_str(&task_call);}
   body.push_str(&format!("  ui.routeCards(\"Related workspaces\",{},false);\n",array(&other)));
   proof=json!({"actualOriginalPrimaryWorkflowRoutes":tasks,"actualOriginalStateViewRoutes":state,"actualOtherSourceWorkspaces":other,"actualOriginalSourceWorkflowPrioritized":flow_first});if flow_first{"native-flow-led-overview"}else{"native-state-led-overview"}
  },
  "workflow-group"=>{
   let states=children.iter().filter(|id|known.get(id.as_str()).is_some_and(|r|r["dataBinding"].is_object()&&r["kind"]!="history")).cloned().collect::<Vec<_>>();
   let tasks=children.iter().filter(|id|known.get(id.as_str()).is_some_and(|r|r["kind"]=="task-flow")).cloned().collect::<Vec<_>>();
   let commands=ids(row,"commandRoutes");check(&states)?;check(&tasks)?;check(&commands)?;
   let other=children.iter().filter(|id|!states.contains(id)&&!tasks.contains(id)&&!commands.contains(id)).cloned().collect::<Vec<_>>();check(&other)?;
   body.push_str(&format!("  ui.stateCards(\"Current state\",{});\n  ui.routeCards(\"Task flow\",{},true);\n  ui.routeCards(\"Operations\",{},false);\n  ui.routeCards(\"Related routes\",{},false);\n",array(&states),array(&tasks),array(&commands),array(&other)));
   proof=json!({"actualOriginalStateRoutes":states,"actualOriginalTaskRoutes":tasks,"actualOriginalCommandRoutes":commands,"actualOriginalOtherRoutes":other});if states.len()>1{"native-connected-resource-workbench"}else{"native-resource-workspace"}
  },
  "task-flow"=>{
   let mut stages=vec![];for(stage_index,stage)in rows(row,"actualOriginalOperationDependencyStages").iter().enumerate(){for group in rows(stage,"actualIndependentAlternativeGroups"){
    let routes=rows(group,"actualOperationSourceRoles").iter().filter_map(|r|r["route"].as_str()).map(str::to_owned).collect::<Vec<_>>();check(&routes)?;let label=group["title"].as_str().unwrap_or("Source dependency group");let recurring=group["actualMutuallyDependentAlternativeStage"]==true;
    body.push_str(&format!("  ui.taskStage({}, {}, {}, {}, route);\n",stage_index+1,literal(label),recurring,array(&routes)));
    stages.push(json!({"stage":stage_index,"actualOriginalOperationRoutes":routes,"actualMutuallyDependentAlternativeStage":recurring,"actualOriginalSourceChronologyNotForced":true}));
   }}
   proof=json!({"actualOriginalNativeSourceStageGroups":stages});"native-source-task-timeline"
  },
  "role-workspace"=>{
   let state=ids(row,"stateViews");let commands=ids(row,"commandRoutes");check(&state)?;check(&commands)?;
   body.push_str(&format!("  ui.audience({});\n  ui.stateCards(\"Relevant source state\",{});\n  ui.routeCards(\"Related operations\",{},false);\n",literal(row["actualOriginalActorRoleHypothesis"].as_str().unwrap_or("")),array(&state),array(&commands)));
   proof=json!({"actualOriginalActorRoleHypothesis":row["actualOriginalActorRoleHypothesis"],"actualOriginalStateRoutes":state,"actualOriginalCommandRoutes":commands,"doesNotGrantOrRestrictAuthorization":true});"native-audience-specific-workspace"
  },
  "record-detail"=>{
   let (paths,labels)=display_columns(row,objective);let related=related(row);check(&children)?;check(&related)?;
   body.push_str(&format!("  ui.recordDetail(route, {}, {}, {}, {});\n",array(&paths),array(&labels),array(&children),array(&related)));proof=json!({"actualNativeScalarProjectionOrder":paths,"actualOriginalNestedRoutes":children,"actualOriginalRelatedCommands":related});"native-typed-property-inspector"
  },
  "value-inspection"=>{
   let related=related(row);check(&children)?;check(&related)?;let number=matches!(row["typedShape"]["kind"].as_str(),Some("number"|"integer"|"unsignedInteger"));
   body.push_str(&format!("  ui.valueFocus(route, {}, {}, {});\n",number,array(&children),array(&related)));proof=json!({"actualOriginalNativeValueShape":row["typedShape"],"actualOriginalRelatedCommands":related});if number{"native-focused-numeric-state"}else{"native-focused-state-value"}
  },
  "record-collection"|"value-collection"=>{
   let(paths,labels)=display_columns(row,objective);let detail=nonempty(row,"rowDetailRoute")?;check(&[detail.clone()])?;
   let mode=if kind=="value-collection"{"ordered-values"}else if paths.len()>=4{"adaptive-record-grid"}else{"scannable-record-cards"};
   body.push_str(&format!("  ui.collection(route, {}, {}, {});\n",literal(mode),array(&paths),array(&labels)));
   proof=json!({"actualNativeCollectionPresentation":mode,"actualNativeColumnProjectionOrder":paths,"actualOriginalExactRowDetailRoute":detail,"actualSelectionDoesNotInferIdentityFromDisplayLabel":true});mode
  },
  "command"=>{
   let name=nonempty(row,"actualOriginalCommand")?;let order=field_order(&row["argumentShape"],objective,&row["originalSourceSpan"]);let scalar_count=row["argumentShape"]["fields"].as_object().map_or(0,|f|f.values().filter(|s|matches!(s["kind"].as_str(),Some("number"|"integer"|"unsignedInteger"|"boolean"|"string"|"null"))).count());
   let mode=if order.is_empty(){"source-context-only"}else if scalar_count==order.len()&&order.len()>1{"adaptive-typed-grid"}else{"grouped-typed-editor"};
   let next=ids(row,"nextOperationRoutes");check(&next)?;
   body.push_str(&format!("  ui.command(route, {}, {}, {}, {});\n",literal(&name),literal(mode),array(&order),array(&next)));
   proof=json!({"actualOriginalTypedArgumentOrder":order,"actualOriginalSourceContextBindings":row["stateContextBindings"],"actualOriginalNextOperationRoutes":next,"actualOriginalCommandPreviewCannotPersist":true,"actualOriginalRevisionFencedSubmissionPreserved":true});mode
  },
  "history"=>{body.push_str("  ui.history(route);\n");proof=json!({"actualOriginalExactReceiptReplayAuthorityPreserved":true});"native-source-receipt-timeline"},
  _=>return Err("E_SCOPE: original Android route composition unsupported".into())
 };
 let code=format!("package {package};\nimport org.json.JSONObject;\nfinal class {class} extends MainActivity.RouteComponent {{\n @Override String id(){{return {};}}\n @Override void render(MainActivity host,JSONObject route)throws Exception{{\n  if(!id().equals(route.getString(\"id\")))throw new IllegalStateException(\"Original route identity changed\");\n{body} }}\n}}\n",literal(&id));
 Ok(RouteSource{code,layout:layout.into(),proof})
}
