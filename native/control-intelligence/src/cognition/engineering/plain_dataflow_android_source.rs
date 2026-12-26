//! Lower original typed processing architecture into ordinary Android Java
//! stages and stage-specific native views. Reusable file/row primitives handle
//! platform details; the generated code owns actual source fields, operators,
//! local data flow, formulas and navigation.
use super::{digest,nonempty,resident_bytes};
use serde_json::{json,Value};
use std::{collections::{BTreeMap,BTreeSet},fmt::Write,sync::atomic::{AtomicBool,Ordering}};
fn stop(c:&AtomicBool)->Result<(),String>{if c.load(Ordering::Acquire){Err("E_CANCELLED: Android original dataflow source construction".into())}else{Ok(())}}
fn txt<'a>(v:&'a Value,k:&str)->Result<&'a str,String>{v[k].as_str().filter(|s|!s.is_empty()).ok_or_else(||format!("E_UI: original dataflow member {k} missing"))}
fn js(v:&str)->String{serde_json::to_string(v).unwrap()}
fn xml(v:&str)->String{v.replace('&',"&amp;").replace('<',"&lt;").replace('>',"&gt;").replace('"',"&quot;").replace('\'',"&apos;")}
fn file(path:String,source:String,kind:&str)->Value{let hash=asterion_store::persistence::hash(source.as_bytes());json!({"path":path,"source":source,"sha256":hash,"language":kind})}
fn words(v:&str)->Vec<String>{v.to_lowercase().split(|c:char|!c.is_alphanumeric()).filter(|v|!v.is_empty()).map(str::to_owned).collect()}
fn ident(v:&str)->bool{!v.is_empty()&&v.len()<=64&&v.bytes().next().is_some_and(|b|b.is_ascii_alphabetic())&&v.bytes().all(|b|b.is_ascii_alphanumeric()||b==b'_')}
fn label(v:&str)->String{let t=v.replace(['_','-']," ");let mut chars=t.chars();let Some(c)=chars.next()else{return String::new();};c.to_uppercase().collect::<String>()+chars.as_str()}
fn original_span<'a>(o:&'a str,v:&Value)->Result<&'a str,String>{let x=v.as_array().filter(|a|a.len()==2).ok_or("E_UI: original dataflow source span invalid")?;let a=x[0].as_u64().ok_or("E_UI: source start absent")? as usize;let z=x[1].as_u64().ok_or("E_UI: source end absent")? as usize;o.get(a..z).filter(|s|!s.trim().is_empty()).ok_or("E_UI: original source span outside input".into())}
fn kinds(v:&str)->bool{matches!(v,"string"|"integer"|"number"|"boolean"|"nullable-string"|"nullable-integer"|"nullable-number"|"nullable-boolean")}
fn schema(v:&Value)->Result<BTreeMap<String,String>,String>{let o=v.as_object().filter(|v|!v.is_empty()&&v.len()<=128).ok_or("E_UI: original typed data schema missing")?;o.iter().map(|(k,v)|{let t=v.as_str().filter(|v|kinds(v)&&ident(k)).ok_or("E_UI: original typed field unsupported")?;Ok((k.clone(),t.to_owned()))}).collect()}
fn j_schema(v:&BTreeMap<String,String>)->String{format!("FlowData.schema({})",v.iter().flat_map(|(k,v)|[js(k),js(v)]).collect::<Vec<_>>().join(","))}
fn j_list(v:&Value)->Result<String,String>{Ok(format!("new String[]{{{}}}",v.as_array().ok_or("E_UI: original field key list absent")?.iter().map(|v|v.as_str().map(js).ok_or("E_UI: invalid original key".into())).collect::<Result<Vec<_>,String>>()?.join(",")))}
fn keys(v:&Value,s:&BTreeMap<String,String>,allow_empty:bool)->Result<Vec<String>,String>{let a=v.as_array().filter(|v|allow_empty||!v.is_empty()).ok_or("E_UI: original keys missing")?;let out=a.iter().map(|v|v.as_str().filter(|k|s.contains_key(*k)).map(str::to_owned).ok_or("E_UI: original typed key missing".into())).collect::<Result<Vec<_>,String>>()?;if out.iter().collect::<BTreeSet<_>>().len()!=out.len(){return Err("E_UI: duplicate original keys".into());}Ok(out)}
fn literal(v:&Value)->Result<String,String>{match v{Value::String(s)=>Ok(js(s)),Value::Bool(b)=>Ok(b.to_string()),Value::Null=>Ok("null".into()),Value::Number(n)=>{if let Some(i)=n.as_i64(){Ok(if i==i64::MIN{"Long.MIN_VALUE".into()}else{format!("{i}L")})}else if n.as_f64().is_some_and(f64::is_finite){Ok(format!("{n}d"))}else{Err("E_UI: original numeric literal outside supported extent".into())}},_=>Err("E_UI: unsupported original literal".into())}}
fn operand(v:&Value,s:&BTreeMap<String,String>,row:&str)->Result<String,String>{if let Some(k)=v["sourceField"].as_str().filter(|k|s.contains_key(*k)){Ok(format!("{row}.get({})",js(k)))}else if v.get("originalLiteral").is_some(){literal(&v["originalLiteral"])}else{Err("E_UI: original operand unresolved".into())}}
#[derive(Clone)]struct Source{id:String,format:String,fields:BTreeMap<String,String>}
#[derive(Clone)]struct Stage{id:usize,source:String,span:Value,op:Value,input:BTreeMap<String,String>,output:BTreeMap<String,String>,layout:&'static str}
fn contract(p:&Value,o:&str,c:&AtomicBool)->Result<(Vec<Source>,String,String,Vec<Stage>),String>{
 if p["schema"]!="asterion.control.original-dataflow-interaction-projection/1"||p["originalObjective"]!=o||p["actualOriginalSourceFilesRead"]!=false||p["actualOriginalOutputFilesWritten"]!=false||p["actualGeneratedApplicationExecuted"]!=false||p["externalEffectsAuthorized"]!=false{return Err("E_UI: native original typed architecture changed".into());}
 let a=&p["inferredTypedMultiModuleArchitecture"];let initial=txt(a,"initialSource")?.to_owned();let output=txt(a,"originalOutputFormat")?.to_owned();
 let formats=["json","csv","tsv"];if !formats.contains(&output.as_str()){return Err("E_UI: original output format unresolved".into());}
 let mut sources=vec![];for(k,s)in a["originalNamedSources"].as_object().filter(|o|(1..=8).contains(&o.len())).ok_or("E_UI: original named data sources")?{let format=txt(s,"format")?;if !ident(k)||!formats.contains(&format){return Err("E_UI: original data source identity or format unresolved".into());}sources.push(Source{id:k.into(),format:format.into(),fields:schema(&s["fields"])?});}
 let mut current=sources.iter().find(|s|s.id==initial).ok_or("E_UI: original initial source absent")?.fields.clone();let mut stages=vec![];
 for(i,s)in a["stages"].as_array().filter(|v|(2..=64).contains(&v.len())).ok_or("E_UI: original stages absent")?.iter().enumerate(){stop(c)?;let input=schema(&s["typedInput"])?;let output_schema=schema(&s["typedOutput"])?;let text=original_span(o,&s["originalSourceSpan"])?;if current!=input||s["exactOriginalClause"]!=text{return Err("E_UI: original dataflow stage/schema continuity changed".into());}
  let m=&s["derivedMechanism"];let op=txt(m,"operation")?;let field=|k:&str|txt(m,k).and_then(|v|if input.contains_key(v){Ok(v)}else{Err("E_UI: original stage field absent".into())});
  let layout=match op{
   "filter"=>{field("field")?;if !matches!(txt(m,"comparator")?,"eq"|"ne"|"lt"|"le"|"gt"|"ge")||!m["exclude"].is_boolean(){return Err("E_UI: original filter semantic contract invalid".into());}literal(&m["originalValue"])?;"selection-comparison"},
   "distinct"=>{keys(&m["keys"],&input,false)?;"identity-comparison"},
   "sort"=>{keys(&m["keys"],&input,false)?;if !m["descending"].is_boolean(){return Err("E_UI: original order direction unresolved".into());}"ordered-results"},
   "derive"=>{let f=txt(m,"targetField")?;if input.contains_key(f)||!output_schema.contains_key(f)||!matches!(txt(m,"operator")?,"+"|"-"|"*"|"/"){return Err("E_UI: original calculation output unresolved".into());}operand(&m["left"],&input,"r")?;operand(&m["right"],&input,"r")?;"calculation"},
   "group-and-aggregate"=>{keys(&m["keys"],&input,true)?;for ag in m["aggregates"].as_array().filter(|x|!x.is_empty()).ok_or("E_UI: original aggregates missing")?{let f=ag["inputField"].as_str();let operation=txt(ag,"operation")?;if !matches!(operation,"count"|"sum"|"mean"|"min"|"max")||f.is_some_and(|v|!input.contains_key(v))||f.is_none()&&operation!="count"||!output_schema.contains_key(txt(ag,"targetField")?){return Err("E_UI: original aggregate operation/field unresolved".into());}original_span(o,&ag["sourceSpan"])?;}"aggregate-analysis"},
   "limit"=>{m["count"].as_u64().filter(|v|*v<=10_000_000).ok_or("E_UI: original limit extent unresolved")?;"selection-comparison"},
   "project"=>{keys(&m["fields"],&input,false)?;"schema-comparison"},
   "join"=>{let right=sources.iter().find(|v|m["rightSource"]==v.id).ok_or("E_UI: original joined source absent")?;field("leftKey")?;if !right.fields.contains_key(txt(m,"rightKey")?)||m["leftJoin"].as_bool().is_none(){return Err("E_UI: original join contract unresolved".into());}"input-relationship"},
   _=>return Err("E_UI: original operation not supported by this Android dataflow source lowering".into())
  };stages.push(Stage{id:i,source:text.into(),span:s["originalSourceSpan"].clone(),op:m.clone(),input,output:output_schema.clone(),layout});current=output_schema;
 }
 Ok((sources,initial,output,stages))
}
fn group_value(ag:&Value,stage:&Stage,rows:&str)->Result<String,String>{
 let op=txt(ag,"operation")?;let output=txt(ag,"targetField")?;let field=ag["inputField"].as_str();let target_type=&stage.output[output];
 let mut code=String::new();match op{
 "count"=>{if let Some(k)=field{write!(code,"long v=0L; for(Map<String,Object> item:{rows}) if(item.get({})!=null) v++; result.put({},v);",js(k),js(output)).unwrap();}else{write!(code,"result.put({},(long){rows}.size());",js(output)).unwrap();}},
 "sum"|"mean"=>{let k=field.ok_or("E_UI: original numeric aggregation source missing")?;let numeric=if op=="mean"{"number"}else{target_type.as_str()};let initial=if numeric=="integer"{"0L"}else{"0.0d"};write!(code,"Object v={initial}; for(Map<String,Object> item:{rows}) v=FlowData.arithmetic(v,\"+\",item.get({}),{});",js(k),js(numeric)).unwrap();
 if op=="mean"{write!(code,"if({rows}.isEmpty())throw new IllegalArgumentException(\"Original mean of empty group\");v=FlowData.arithmetic(v,\"/\",(long){rows}.size(),\"number\");").unwrap();}write!(code,"result.put({},v);",js(output)).unwrap();},
 "min"|"max"=>{let k=field.ok_or("E_UI: original extremum source missing")?;let cmp=if op=="min"{"d<0"}else{"d>0"};write!(code,"if({rows}.isEmpty())throw new IllegalArgumentException(\"Original extremum of empty group\");Object v={rows}.get(0).get({});for(Map<String,Object> item:{rows}){{Object x=item.get({});Integer d=FlowData.compare(x,v);if(d==null)throw new IllegalArgumentException(\"Original extremum type mismatch\");if({cmp})v=x;}}result.put({},v);",js(k),js(k),js(output)).unwrap();},
 _=>return Err("E_UI: unknown original aggregate".into())
 }
 Ok(code)
}
fn stage_method(stage:&Stage,sources:&[Source])->Result<(String,String),String>{
 let m=&stage.op;let op=txt(m,"operation")?;let i=stage.id;let mut body=String::new();let mut verify=String::new();
 match op{
 "filter"=>{let f=js(txt(m,"field")?);let cmp=js(txt(m,"comparator")?);let v=literal(&m["originalValue"])?;let exclude=m["exclude"].as_bool().unwrap();
  writeln!(body," for(Map<String,Object> r:rows) if(FlowData.test(r.get({f}),{cmp},{v})!={exclude}) out.add(r);").unwrap();
  writeln!(verify," int at=0; for(Map<String,Object> r:before) if(FlowData.test(r.get({f}),{cmp},{v})!={exclude}){{if(at>=after.size()||!r.equals(after.get(at++)))return false;}} return at==after.size();").unwrap();},
 "distinct"=>{let k=j_list(&m["keys"])?;writeln!(body," Set<List<Object>> seen=new HashSet<>(); for(Map<String,Object> r:rows) if(seen.add(FlowData.key(r,{k})))out.add(r);").unwrap();writeln!(verify," Map<List<Object>,Map<String,Object>> first=new LinkedHashMap<>();for(Map<String,Object> r:before)first.putIfAbsent(FlowData.key(r,{k}),r);return new ArrayList<>(first.values()).equals(after);").unwrap();},
 "sort"=>{let k=j_list(&m["keys"])?;let d=m["descending"].as_bool().unwrap();writeln!(body," String[] keys={k};for(Map<String,Object> r:rows)for(String key:keys)if(r.get(key)==null)throw new IllegalArgumentException(\"Original null ordering unresolved\");out.addAll(rows);out.sort((a,b)->{{int order=FlowData.order(a,b,keys);return {d}? -order:order;}});").unwrap();
  writeln!(verify," String[] keys={k};if(!FlowData.multiplicity(before).equals(FlowData.multiplicity(after)))return false;for(int n=1;n<after.size();n++){{int order=FlowData.order(after.get(n-1),after.get(n),keys);if({d}?order<0:order>0)return false;}}Map<List<Object>,List<Map<String,Object>>> a=new LinkedHashMap<>(),b=new LinkedHashMap<>();for(Map<String,Object> r:before)a.computeIfAbsent(FlowData.key(r,keys),v->new ArrayList<>()).add(r);for(Map<String,Object> r:after)b.computeIfAbsent(FlowData.key(r,keys),v->new ArrayList<>()).add(r);return a.equals(b);").unwrap();},
 "derive"=>{let field=js(txt(m,"targetField")?);let operator=js(txt(m,"operator")?);let kind=js(&stage.output[txt(m,"targetField")?]);let a=operand(&m["left"],&stage.input,"r")?;let b=operand(&m["right"],&stage.input,"r")?;
  writeln!(body," for(Map<String,Object> r:rows){{if(r.containsKey({field}))throw new IllegalArgumentException(\"Original derived field conflicts with input\");Map<String,Object> next=FlowData.copy(r);next.put({field},FlowData.arithmetic({a},{operator},{b},{kind}));out.add(next);}}").unwrap();
  writeln!(verify," if(before.size()!=after.size())return false;for(int n=0;n<before.size();n++){{Map<String,Object> r=before.get(n),original=FlowData.copy(after.get(n));Object actual=original.remove({field});if(!original.equals(r)||!Objects.equals(actual,FlowData.arithmetic({a},{operator},{b},{kind})))return false;}}return true;").unwrap();},
 "limit"=>{let count=m["count"].as_u64().unwrap();writeln!(body," out.addAll(rows.subList(0,Math.min(rows.size(),{count})));").unwrap();writeln!(verify," return before.subList(0,Math.min(before.size(),{count})).equals(after);").unwrap();},
 "project"=>{let k=j_list(&m["fields"])?;writeln!(body," String[] fields={k};for(Map<String,Object> r:rows){{Map<String,Object> projected=FlowData.row();for(String key:fields)projected.put(key,r.get(key));out.add(projected);}}").unwrap();writeln!(verify," String[] fields={k};if(before.size()!=after.size())return false;for(int n=0;n<before.size();n++){{Map<String,Object>a=before.get(n),b=after.get(n);if(b.size()!=fields.length)return false;for(String f:fields)if(!Objects.equals(a.get(f),b.get(f)))return false;}}return true;").unwrap();},
 "group-and-aggregate"=>{let k=j_list(&m["keys"])?;let ag=m["aggregates"].as_array().unwrap();writeln!(body," String[] keys={k};Map<List<Object>,List<Map<String,Object>>> groups=new LinkedHashMap<>();for(Map<String,Object> r:rows)groups.computeIfAbsent(FlowData.key(r,keys),key->new ArrayList<>()).add(r);if(keys.length==0&&groups.isEmpty())groups.put(Collections.emptyList(),Collections.emptyList());for(Map.Entry<List<Object>,List<Map<String,Object>>> entry:groups.entrySet()){{Map<String,Object> result=FlowData.row();List<Object> k=entry.getKey();for(int x=0;x<keys.length;x++)result.put(keys[x],k.get(x));List<Map<String,Object>> group=entry.getValue();").unwrap();
  for a in ag{writeln!(body," {{ {} }}",group_value(a,stage,"group")?).unwrap();}
  body.push_str(" out.add(result);}\n");
  writeln!(verify," String[] keys={k};Map<List<Object>,List<Map<String,Object>>> expected=new HashMap<>();for(Map<String,Object> r:before)expected.computeIfAbsent(FlowData.key(r,keys),x->new ArrayList<>()).add(r);if(keys.length==0&&expected.isEmpty())expected.put(Collections.emptyList(),Collections.emptyList());if(after.size()!=expected.size())return false;Set<List<Object>> seen=new HashSet<>();for(Map<String,Object> actual:after){{List<Object> k=FlowData.key(actual,keys);List<Map<String,Object>> group=expected.get(k);if(group==null||!seen.add(k))return false;Map<String,Object> result=FlowData.row();").unwrap();
  for a in ag{writeln!(verify," {{ {} }}",group_value(a,stage,"group")?).unwrap();writeln!(verify," if(!Objects.equals(result.get({0}),actual.get({0})))return false;",js(txt(a,"targetField")?)).unwrap();}
  verify.push_str(" }return true;");
 },
 "join"=>{let right=txt(m,"rightSource")?;let left_key=txt(m,"leftKey")?;let right_key=txt(m,"rightKey")?;let left=m["leftJoin"].as_bool().unwrap();let source=sources.iter().find(|s|s.id==right).ok_or("E_UI: original joined source absent")?;
  let fields=source.fields.keys().filter(|k|*k!=right_key).map(|k|(k.clone(),if stage.input.contains_key(k){format!("{right}_{k}")}else{k.clone()})).collect::<Vec<_>>();
  writeln!(body," List<Map<String,Object>> peers=inputs.get({}).rows;Map<Object,List<Map<String,Object>>> index=new HashMap<>();for(Map<String,Object> peer:peers)index.computeIfAbsent(peer.get({}),x->new ArrayList<>()).add(peer);for(Map<String,Object> r:rows){{List<Map<String,Object>> matched=index.getOrDefault(r.get({}),Collections.emptyList());if(matched.isEmpty()&&{left})matched=Collections.singletonList(null);for(Map<String,Object> peer:matched){{Map<String,Object> next=FlowData.copy(r);",js(right),js(right_key),js(left_key)).unwrap();
  for(k,z)in &fields{writeln!(body," if(next.containsKey({}))throw new IllegalArgumentException(\"Original joined field conflict\");next.put({},peer==null?null:peer.get({}));",js(z),js(z),js(k)).unwrap();}body.push_str(" out.add(next);FlowData.admitSize(out);}}\n");
  writeln!(verify," List<Map<String,Object>> peers=inputs.get({}).rows;Map<Map<String,Object>,Integer> seen=FlowData.multiplicity(after);long total=0;for(Map<String,Object> r:before){{List<Map<String,Object>> matches=new ArrayList<>();for(Map<String,Object> peer:peers)if(FlowData.test(r.get({}),\"eq\",peer.get({})))matches.add(peer);if(matches.isEmpty()&&{left})matches.add(null);for(Map<String,Object> peer:matches){{Map<String,Object> next=FlowData.copy(r);",js(right),js(left_key),js(right_key)).unwrap();
  for(k,z)in &fields{writeln!(verify," next.put({},peer==null?null:peer.get({}));",js(z),js(k)).unwrap();}verify.push_str(" Integer count=seen.get(next);if(count==null||count==0)return false;seen.put(next,count-1);total++;}}return total==after.size()&&seen.values().stream().allMatch(v->v==0);");
 },
 _=>return Err("E_UI: original stage lowering unavailable".into())
 }
 Ok((format!(" static List<Map<String,Object>> stage{i}(List<Map<String,Object>> rows,Map<String,FlowData.Input> inputs) {{\n List<Map<String,Object>> out=new ArrayList<>();\n{body} return FlowData.normalize(out,OUTPUT_{i},false); }}\n"),format!(" static boolean check{i}(List<Map<String,Object>> before,List<Map<String,Object>> after,Map<String,FlowData.Input> inputs) {{\n{verify}\n }}\n")))
}
fn engine(namespace:&str,sources:&[Source],initial:&str,output_format:&str,stages:&[Stage],c:&AtomicBool)->Result<String,String>{
 let mut out=format!("package {namespace};\nimport java.util.*;\nfinal class GeneratedDataflow {{\n static final String INITIAL_SOURCE={};\n static final String OUTPUT_FORMAT={};\n static final Map<String,FlowData.Source> SOURCES=new LinkedHashMap<>();\n static {{\n",js(initial),js(output_format));
 for s in sources{writeln!(out," SOURCES.put({0}, new FlowData.Source({0},{1},{2}));",js(&s.id),js(&s.format),j_schema(&s.fields)).unwrap();}out.push_str(" }\n");
 for s in stages{writeln!(out," static final Map<String,String> INPUT_{}={};\n static final Map<String,String> OUTPUT_{}={};",s.id,j_schema(&s.input),s.id,j_schema(&s.output)).unwrap();}
 writeln!(out," static final Map<String,String> FINAL_OUTPUT=OUTPUT_{};",stages.last().ok_or("E_UI: original output stage missing")?.id).unwrap();
 for s in stages{stop(c)?;let(a,b)=stage_method(s,sources)?;out.push_str(&a);out.push_str(&b);}
 out.push_str(" static FlowData.Result run(Map<String,FlowData.Input> inputs) { FlowData.Result result=new FlowData.Result();if(!inputs.keySet().containsAll(SOURCES.keySet())){result.error=\"Select every original source first.\";return result;}List<Map<String,Object>> rows=inputs.get(INITIAL_SOURCE).rows;\n");
 for s in stages{let i=s.id;let op=txt(&s.op,"operation")?;
  writeln!(out," try {{ if(Thread.currentThread().isInterrupted())throw new IllegalStateException(\"Local execution interrupted\");List<Map<String,Object>> before=rows;rows=stage{i}(before,inputs);boolean pass=check{i}(before,rows,inputs);List<String> checks=new ArrayList<>();checks.add((pass?\"Matched: \":\"Unresolved: \")+{});result.stages.add(new FlowData.StageResult({i},before,rows,checks,pass));if(!pass){{result.error=\"Independent local stage check unresolved.\";result.failedStage={i};return result;}} }}catch(Exception e){{result.error=e.getMessage()==null?e.toString():e.getMessage();result.failedStage={i};return result;}}",js(&format!("original {op} behavior, typed output and source row structure"))).unwrap();
 }
 out.push_str(" result.output=rows;result.ok=true;return result; }\n private GeneratedDataflow(){}\n}\n");Ok(out)
}
fn formula(m:&Value)->Result<String,String>{
 let op=txt(m,"operation")?;
 let display_operand=|v:&Value|v["sourceField"].as_str().map(str::to_owned).unwrap_or_else(||v["originalLiteral"].to_string());
 Ok(match op{"derive"=>format!("{} = {} {} {}",txt(m,"targetField")?,display_operand(&m["left"]),txt(m,"operator")?,display_operand(&m["right"])),
 "sort"=>format!("{} · {}",m["keys"].as_array().into_iter().flatten().filter_map(Value::as_str).collect::<Vec<_>>().join(" → "),if m["descending"]==true{"descending"}else{"ascending"}),
 "join"=>format!("{} ↔ {}.{} · {}",txt(m,"leftKey")?,txt(m,"rightSource")?,txt(m,"rightKey")?,if m["leftJoin"]==true{"Retain unmatched left rows"}else{"Matched rows"}),
 _=>String::new()})
}
fn activity(namespace:&str,title:&str,sources:&[Source],stages:&[Stage],colors:[u32;7],output:&str,c:&AtomicBool)->Result<String,String>{
 let palette=colors.iter().map(|x|format!("0x{x:08x}")).collect::<Vec<_>>().join(",");
 let mut out=format!("package {namespace};\nimport android.app.Activity;\nimport android.app.AlertDialog;\nimport android.content.Intent;\nimport android.content.res.Configuration;\nimport android.database.Cursor;\nimport android.net.Uri;\nimport android.os.Bundle;\nimport android.provider.OpenableColumns;\nimport android.view.View;\nimport java.io.*;\nimport java.util.*;\nimport java.util.concurrent.*;\nimport org.json.*;\npublic final class MainActivity extends Activity {{\n static final String PRODUCT={};\n static final FlowDataUi.Palette PALETTE=new FlowDataUi.Palette({palette});\n static final String[] SOURCE_IDS=new String[]{{{}}};\n final ExecutorService worker=Executors.newSingleThreadExecutor();final Map<String,FlowData.Input> inputs=new LinkedHashMap<>();\n FlowData.Result result; int selected=0;boolean busy=false;String status=\"\";FlowDataUi.Screen screen;JSONObject measured=new JSONObject();\n",js(title),sources.iter().map(|s|js(&s.id)).collect::<Vec<_>>().join(","));
 out.push_str(r#"
 @Override public void onCreate(Bundle saved){super.onCreate(saved);getWindow().setStatusBarColor(PALETTE.bg);getWindow().setNavigationBarColor(PALETTE.bg);
   int light=android.graphics.Color.red(PALETTE.bg)+android.graphics.Color.green(PALETTE.bg)+android.graphics.Color.blue(PALETTE.bg);
   getWindow().getDecorView().setSystemUiVisibility(light>390?(View.SYSTEM_UI_FLAG_LIGHT_STATUS_BAR|View.SYSTEM_UI_FLAG_LIGHT_NAVIGATION_BAR):0);render();
 }
 @Override public void onConfigurationChanged(Configuration c){super.onConfigurationChanged(c);render();}
 @Override protected void onDestroy(){worker.shutdownNow();super.onDestroy();}
 private String fileName(Uri uri){
   try(Cursor cursor=getContentResolver().query(uri,new String[]{OpenableColumns.DISPLAY_NAME},null,null,null)){if(cursor!=null&&cursor.moveToFirst()){int i=cursor.getColumnIndex(OpenableColumns.DISPLAY_NAME);if(i>=0){String n=cursor.getString(i);if(n!=null)return n;}}}
   catch(Exception ignored){}return "Selected original local file";
 }
 private void choose(int index){if(busy)return;FlowData.Source source=GeneratedDataflow.SOURCES.get(SOURCE_IDS[index]);Intent intent=new Intent(Intent.ACTION_OPEN_DOCUMENT);intent.addCategory(Intent.CATEGORY_OPENABLE);
   intent.setType(source.format.equals("json")?"application/json":source.format.equals("csv")?"text/csv":"text/tab-separated-values");intent.putExtra(Intent.EXTRA_MIME_TYPES,new String[]{"text/plain","application/octet-stream",source.format.equals("json")?"application/json":source.format.equals("csv")?"text/csv":"text/tab-separated-values"});
   try{startActivityForResult(intent,100+index);}catch(Exception e){status="No document selection provider: "+e.getMessage();render();}
 }
 private void saveOutput(){if(busy||result==null||!result.ok)return;Intent intent=new Intent(Intent.ACTION_CREATE_DOCUMENT);intent.addCategory(Intent.CATEGORY_OPENABLE);intent.setType(GeneratedDataflow.OUTPUT_FORMAT.equals("json")?"application/json":GeneratedDataflow.OUTPUT_FORMAT.equals("csv")?"text/csv":"text/tab-separated-values");intent.putExtra(Intent.EXTRA_TITLE,"original-result."+GeneratedDataflow.OUTPUT_FORMAT);try{startActivityForResult(intent,300);}catch(Exception e){status="No output document provider: "+e.getMessage();render();}}
 @Override protected void onActivityResult(int request,int code,Intent data){super.onActivityResult(request,code,data);if(code!=RESULT_OK||data==null||data.getData()==null||busy)return;Uri uri=data.getData();
  if(request>=100&&request<100+SOURCE_IDS.length){String id=SOURCE_IDS[request-100];FlowData.Source source=GeneratedDataflow.SOURCES.get(id);busy=true;result=null;inputs.remove(id);status="Reading the explicitly selected original input…";render();
    worker.execute(()->{try(InputStream stream=getContentResolver().openInputStream(uri)){if(stream==null)throw new IOException("Selected original input stream unavailable");FlowData.Input input=FlowData.read(stream,source,fileName(uri));runOnUiThread(()->{if(isDestroyed())return;inputs.put(id,input);busy=false;status=input.name+" · "+input.rows.size()+" validated original rows";render();});}
    catch(Exception e){runOnUiThread(()->{if(isDestroyed())return;busy=false;status="Original input was not admitted: "+e.getMessage();render();});}});
  }else if(request==300&&result!=null&&result.ok){List<Map<String,Object>> chosen=result.output;busy=true;status="Writing the explicitly selected result document…";render();
    worker.execute(()->{try(OutputStream stream=getContentResolver().openOutputStream(uri,"wt")){if(stream==null)throw new IOException("Selected output stream unavailable");FlowData.write(stream,chosen,GeneratedDataflow.OUTPUT_FORMAT,GeneratedDataflow.FINAL_OUTPUT);runOnUiThread(()->{if(isDestroyed())return;busy=false;status="Actual result written to the selected document";render();});}
    catch(Exception e){runOnUiThread(()->{if(isDestroyed())return;busy=false;status="Output write not confirmed: "+e.getMessage();render();});}});
  }
 }
 private void execute(){if(busy||inputs.size()!=SOURCE_IDS.length)return;busy=true;status="Executing the original typed local stages…";render();Map<String,FlowData.Input> selectedInputs=new LinkedHashMap<>(inputs);
   worker.execute(()->{FlowData.Result r;try{r=GeneratedDataflow.run(selectedInputs);}catch(Exception e){r=new FlowData.Result();r.error=e.getMessage()==null?e.toString():e.getMessage();}
    final FlowData.Result outcome=r;runOnUiThread(()->{if(isDestroyed())return;result=outcome;busy=false;selected=outcome.ok?STAGE_COUNT-1:Math.max(0,outcome.failedStage);status=outcome.ok?"Actual local original workflow completed; output can be saved.":outcome.error;render();});});
 }
 private FlowData.StageResult observed(int i){if(result==null)return null;for(FlowData.StageResult r:result.stages)if(r.index==i)return r;return null;}
 private String subtitle(int i){FlowData.StageResult r=observed(i);return r==null?"Original stage":r.outputRows+" actual rows";}
 private String inputReceipt(String id){FlowData.Input i=inputs.get(id);return i==null?"No original data selected.":i.name+" · "+i.rows.size()+" validated rows";}
 private void evidence(){JSONObject report=new JSONObject();JSONArray sourceReceipts=new JSONArray(),stageReceipts=new JSONArray();
   for(FlowData.Input i:inputs.values()){JSONObject j=new JSONObject();FlowDataUi.put(j,"source",i.source.id);FlowDataUi.put(j,"actualOriginalFileSha256",i.sha256);FlowDataUi.put(j,"actualSourceBytes",i.bytes);FlowDataUi.put(j,"actualOriginalRows",i.rows.size());sourceReceipts.put(j);}
   if(result!=null)for(FlowData.StageResult r:result.stages){JSONObject j=new JSONObject();FlowDataUi.put(j,"originalStage",r.index);FlowDataUi.put(j,"actualInputRows",r.inputRows);FlowDataUi.put(j,"actualOutputRows",r.outputRows);FlowDataUi.put(j,"actualIndependentStageCheckMatched",r.qualified);stageReceipts.put(j);}
   FlowDataUi.put(report,"actualLocalSourceReceipts",sourceReceipts);FlowDataUi.put(report,"actualLocalStageExecutionReceipts",stageReceipts);FlowDataUi.put(report,"actualRenderedInterfaceEvidence",measured);FlowDataUi.put(report,"actualOriginalObjectiveFulfillmentEstablished",false);FlowDataUi.put(report,"professionalQualityEstablished",false);
   new AlertDialog.Builder(this).setTitle("Source and actual local evidence").setMessage(report.toString()).setPositiveButton("Close",null).show();
 }
 private void render(){
   FlowDataUi.Screen view=new FlowDataUi.Screen(this,PALETTE,PRODUCT,"stage-"+selected,status,this::execute,!busy&&inputs.size()==SOURCE_IDS.length,this::saveOutput,!busy&&result!=null&&result.ok);
"#);
 writeln!(out," // Every source and stage control is emitted from the original architecture.").unwrap();
 for(i,s)in sources.iter().enumerate(){writeln!(out," view.source({0},{1},{2},GeneratedDataflow.SOURCES.get({0}).schema,inputReceipt({0}),!busy,()->choose({i}));",js(&s.id),js(&label(&s.id)),js(&s.format)).unwrap();}
 for s in stages{let i=s.id;writeln!(out," view.step(\"stage-{i}\",{},subtitle({i}),selected=={i},()->{{selected={i};render();}});",js(&format!("{:02} · {}",i+1,label(txt(&s.op,"operation")?)))).unwrap();}
 out.push_str(" switch(selected){\n");for s in stages{writeln!(out," case {0}: showStage{0}(view);break;",s.id).unwrap();}out.push_str(" default: throw new IllegalStateException(\"Original source stage absent\");}\n view.evidence(this::evidence);screen=view;view.attach();\n");
 let mut expected=vec![js("run"),js("output")];expected.extend(sources.iter().map(|s|js(&format!("source:{}",s.id))));expected.extend(stages.iter().map(|s|js(&format!("stage:stage-{}",s.id))));
 writeln!(out," view.root.postDelayed(()->{{if(screen==view)measured=view.measure(new String[]{{{}}});}},220L);\n }}\n private static final int STAGE_COUNT={};",expected.join(","),stages.len()).unwrap();
 for s in stages{stop(c)?;let i=s.id;let m=&s.op;let op=txt(m,"operation")?;
  writeln!(out," private void showStage{i}(FlowDataUi.Screen view) {{\n view.heading({},{});FlowData.StageResult observed=observed({i});if(observed==null){{view.schema(\"Required original input fields\",GeneratedDataflow.INPUT_{i});view.schema(\"Derived output fields\",GeneratedDataflow.OUTPUT_{i});return;}}",js(&label(op)),js(&s.source)).unwrap();
  let added=s.output.keys().filter(|k|!s.input.contains_key(*k)).count();let removed=s.input.keys().filter(|k|!s.output.contains_key(*k)).count();writeln!(out," view.metrics(observed.inputRows,observed.outputRows,{added},{removed});").unwrap();
  match op{
   "derive"=>writeln!(out," view.formula(\"Original derived calculation\",{});view.table(\"after\",\"Actual calculated records\",observed.after,GeneratedDataflow.OUTPUT_{i},observed.outputRows);",js(&formula(m)?)).unwrap(),
   "sort"=>writeln!(out," view.formula(\"Original ordering\",{});view.table(\"after\",\"Actual ordered records\",observed.after,GeneratedDataflow.OUTPUT_{i},observed.outputRows);",js(&formula(m)?)).unwrap(),
   "join"=>writeln!(out," view.formula(\"Original input relationship\",{});view.table(\"after\",\"Actual joined result\",observed.after,GeneratedDataflow.OUTPUT_{i},observed.outputRows);",js(&formula(m)?)).unwrap(),
   "group-and-aggregate"=>{if let Some(ag)=m["aggregates"].as_array().into_iter().flatten().find(|ag|ag["targetField"].as_str().and_then(|k|s.output.get(k)).is_some_and(|t|matches!(t.as_str(),"integer"|"number"))){let field=txt(ag,"targetField")?;writeln!(out," view.chart({},{},{},observed.after);",js(&label(field)),js(field),j_list(&m["keys"])?).unwrap();}writeln!(out," view.table(\"after\",\"Actual aggregate output\",observed.after,GeneratedDataflow.OUTPUT_{i},observed.outputRows);").unwrap();},
   "project"=>writeln!(out," view.schema(\"Original input fields\",GeneratedDataflow.INPUT_{i});view.schema(\"Derived output fields\",GeneratedDataflow.OUTPUT_{i});view.table(\"after\",\"Actual projected records\",observed.after,GeneratedDataflow.OUTPUT_{i},observed.outputRows);").unwrap(),
   _=>writeln!(out," view.compare(\"Before this original stage\",observed.before,GeneratedDataflow.INPUT_{i},observed.inputRows,\"After this original stage\",observed.after,GeneratedDataflow.OUTPUT_{i},observed.outputRows);").unwrap()
  }
  out.push_str(" view.checks(observed.checks,observed.qualified);\n }\n");
 }
 writeln!(out," // Original requested result format: {}",output).unwrap();out.push_str("}\n");Ok(out)
}
pub(super) fn run(q:&Value,objective:&str,obligations:&Value,c:&AtomicBool)->Result<Option<Value>,String>{
 stop(c)?;if q["snapshot"]["files"].as_array().is_some_and(|x|!x.is_empty()){return Ok(None);}
 let ws=words(objective);let requested=q["targetPlatform"].as_str().or_else(||q["platform"].as_str());let language=q["targetLanguage"].as_str();
 if !(requested==Some("android")||matches!(language,Some("android"|"android-java"|"android-kotlin"))||ws.iter().any(|w|w=="android"))||matches!(language,Some("kotlin"|"android-kotlin"))||ws.iter().any(|w|w=="kotlin"){return Ok(None);}
 let Some(p)=super::plain_goal_dataflow_source::interface_projection(objective,obligations,c)?else{return Ok(None);};let(sources,initial,output,stages)=contract(&p,objective,c)?;
 let pin=digest("control.original-dataflow.android-source-design",&json!({"objective":objective,"projection":p}))?;
 let namespace=format!("com.asterion.generated.dataflow{}",&pin[..12]);let prefix=format!("app/src/main/java/{}/",namespace.replace('.',"/"));
 let title=super::plain_state_android_source::title(objective);let(colors,palette_evidence)=super::plain_state_android_source::palette(objective,&pin);let mut files=vec![];
 files.push(file(format!("{prefix}GeneratedDataflow.java"),engine(&namespace,&sources,&initial,&output,&stages,c)?,"java"));
 files.push(file(format!("{prefix}MainActivity.java"),activity(&namespace,&title,&sources,&stages,colors,&output,c)?,"java"));
 files.push(file(format!("{prefix}FlowData.java"),include_str!("plain_dataflow_android_data.java").replace("__PACKAGE__",&namespace),"java"));
 files.push(file(format!("{prefix}FlowDataUi.java"),include_str!("plain_dataflow_android_ui.java").replace("__PACKAGE__",&namespace),"java"));
 files.push(file("app/src/main/AndroidManifest.xml".into(),"<manifest xmlns:android=\"http://schemas.android.com/apk/res/android\"><application android:allowBackup=\"false\" android:label=\"@string/app_name\" android:theme=\"@style/AppTheme\"><activity android:name=\".MainActivity\" android:exported=\"true\" android:configChanges=\"orientation|screenSize|keyboardHidden\"><intent-filter><action android:name=\"android.intent.action.MAIN\"/><category android:name=\"android.intent.category.LAUNCHER\"/></intent-filter></activity></application></manifest>\n".into(),"xml"));
 files.push(file("app/src/main/res/values/strings.xml".into(),format!("<resources><string name=\"app_name\">{}</string></resources>\n",xml(&title)),"xml"));
 let theme_parent=if palette_evidence["darkOriginalStyleCandidate"]==true{"android:style/Theme.Material.NoActionBar"}else{"android:style/Theme.Material.Light.NoActionBar"};files.push(file("app/src/main/res/values/styles.xml".into(),format!("<resources><style name=\"AppTheme\" parent=\"{theme_parent}\"><item name=\"android:fontFamily\">sans</item></style></resources>\n"),"xml"));
 files.push(file("app/build.gradle".into(),format!("plugins {{ id 'com.android.application' }}\nandroid {{ namespace '{namespace}'\n compileSdk 35\n defaultConfig {{ applicationId '{namespace}'\n minSdk 26\n targetSdk 35\n versionCode 1\n versionName '1.0' }}\n compileOptions {{ sourceCompatibility JavaVersion.VERSION_17; targetCompatibility JavaVersion.VERSION_17 }} }}\n"),"gradle"));
 files.push(file("build.gradle".into(),"plugins { id 'com.android.application' version '8.7.3' apply false }\n".into(),"gradle"));
 files.push(file("settings.gradle".into(),"pluginManagement { repositories { google(); mavenCentral(); gradlePluginPortal() } }\ndependencyResolutionManagement { repositoriesMode.set(RepositoriesMode.FAIL_ON_PROJECT_REPOS); repositories { google(); mavenCentral() } }\nrootProject.name = 'OriginalTypedDataflow'\ninclude ':app'\n".into(),"gradle"));
 files.push(file("gradle.properties".into(),"org.gradle.jvmargs=-Xmx2048m -Dfile.encoding=UTF-8\n".into(),"properties"));
 let design=json!({"schema":"asterion.control.original-dataflow-android-interface-plan/1","originalObjective":objective,"nativeOriginalTypedDataflowProjection":p,"generatedSourceControls":sources.iter().map(|s|json!({"source":s.id,"inputFormat":s.format,"typedFields":s.fields,"actualAndroidDocumentSelectionSourceGenerated":true})).collect::<Vec<_>>(),"generatedStageSpecificScenes":stages.iter().map(|s|json!({"originalStageIndex":s.id,"exactOriginalClause":s.source,"originalSourceSpan":s.span,"generatedAlgorithmMethod":format!("stage{}",s.id),"generatedIndependentCheckMethod":format!("check{}",s.id),"generatedAndroidSceneMethod":format!("showStage{}",s.id),"derivedVisualLayout":s.layout,"typedInput":s.input,"typedOutput":s.output})).collect::<Vec<_>>(),"outputFormat":output,"sourcePaletteEvidence":palette_evidence,"generatedPalette":colors.iter().map(|c|format!("#{c:08x}")).collect::<Vec<_>>(),"actualAndroidDocumentImportExportSourceGenerated":true,"actualWorkerThreadSourceGenerated":true,"actualAndroidInputFilesRead":false,"actualAndroidOutputFilesWritten":false,"actualAndroidRenderingObserved":false,"professionalQualityEstablished":false,"originalObjectiveFulfillmentEstablished":false,"externalEffectsAuthorized":false});
 files.push(file("app/src/main/assets/original-dataflow-design.json".into(),serde_json::to_string_pretty(&design).map_err(|e|e.to_string())?,"json"));
 files.push(file("README.md".into(),format!("# {title}\n\nOriginal objective:\n{objective}\n\nGenerated native Android Java typed dataflow source. Actual original inputs are selected using Android Storage Access Framework. Each source-derived processing stage has an ordinary emitted Java method, a separate local source-contract check, and a distinct native stage screen. Source input/output is local and explicitly selected.\n\nDevice execution, Android compilation, whole objective fulfillment and professional visual quality remain unverified. Local source size and row counts are bounded; unresolved source clauses are preserved.\n"),"markdown"));
 let frozen=digest("control.original-dataflow.android-source-package",&json!({"design":design,"files":files}))?;
 let result=json!({"schema":"asterion.control.plain-original-dataflow-android-source-project/1","state":"native-original-dataflow-android-project-source-generated-runtime-unverified","sourceRoot":nonempty(q,"sourceRoot")?,"originalObjective":objective,"originalObligationContract":obligations,"targetPlatform":"android","targetLanguage":"java","generatedFiles":files,"frozenCandidateDigest":frozen,"namespace":namespace,"sourceInterfacePlan":design,"unresolvedOriginalRequirements":p["unresolvedOriginalRequirements"],"actualOriginalTypedStageMethodsGenerated":stages.len(),"actualOriginalAndroidStageSceneMethodsGenerated":stages.len(),"actualCompleteAndroidSourcePackageGenerated":true,"actualOriginalSemanticComprehensionEstablished":false,"actualHostCompilationEstablished":false,"actualAndroidDeviceExecutionEstablished":false,"actualAndroidRenderingObserved":false,"actualAndroidInputFilesRead":false,"actualAndroidOutputFilesWritten":false,"actualWholeOriginalObjectiveFulfillmentEstablished":false,"professionalQualityEstablished":false,"productionActivationAuthorized":false,"externalEffectsAuthorized":false,"publicationAuthorized":false});
 let need=resident_bytes(&result)?.saturating_mul(2);let memory=q["grant"]["memoryBytes"].as_u64().unwrap_or(64<<20);if need>memory{return Ok(Some(json!({"state":"suspended","complete":false,"blocker":{"kind":"memory","minimumMemoryBytes":need},"externalEffectsAuthorized":false,"publicationAuthorized":false})));}
 Ok(Some(result))
}
