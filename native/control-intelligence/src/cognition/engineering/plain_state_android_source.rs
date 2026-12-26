//! Lower an independently inferred original state workflow to ordinary
//! Android Java engine/activity sources. Domain states/events/guard/effect
//! bodies and screen methods are emitted per original source contract. The
//! reusable widget layer provides Android rendering, not a domain interpreter.
use super::{digest,nonempty,resident_bytes};
use serde_json::{json,Value};
use std::{collections::{BTreeMap,BTreeSet,VecDeque},fmt::Write,sync::atomic::{AtomicBool,Ordering}};
#[derive(Clone)]struct Field{name:String,member:String,kind:&'static str,initial:Value,source:Value}
#[derive(Clone)]struct Transition{id:usize,from:String,to:String,event:String,guards:Vec<Value>,effects:Vec<Value>,span:Value,source:String}
fn halt(c:&AtomicBool)->Result<(),String>{if c.load(Ordering::Acquire){Err("E_CANCELLED: native Android original state interface generation".into())}else{Ok(())}}
fn txt<'a>(v:&'a Value,k:&str)->Result<&'a str,String>{v[k].as_str().filter(|s|!s.is_empty()).ok_or_else(||format!("E_UI: original source member {k} missing"))}
fn ident(x:&str)->bool{!x.is_empty()&&x.len()<=64&&x.bytes().next().is_some_and(|b|b.is_ascii_alphabetic())&&x.bytes().all(|b|b.is_ascii_alphanumeric()||b==b'_')}
fn js(x:&str)->String{serde_json::to_string(x).unwrap()}
fn xml(x:&str)->String{x.replace('&',"&amp;").replace('<',"&lt;").replace('>',"&gt;").replace('"',"&quot;").replace('\'',"&apos;")}
fn label(s:&str)->String{let t=s.replace('_'," ");let mut chars=t.chars();let Some(c)=chars.next()else{return String::new();};c.to_uppercase().collect::<String>()+chars.as_str()}
fn field_literal(field:&Field,value:&Value)->Result<String,String>{if field.kind=="boolean"{value.as_bool().map(|b|b.to_string()).ok_or("E_UI: original Boolean literal changed".into())}else{let n=value.as_i64().ok_or("E_UI: original integer value changed")?;Ok(if n==i64::MIN{"Long.MIN_VALUE".into()}else{format!("{n}L")})}}
fn java_list(x:impl IntoIterator<Item=String>)->String{format!("new String[]{{{}}}",x.into_iter().map(|s|js(&s)).collect::<Vec<_>>().join(","))}
fn fget<'a>(fields:&'a BTreeMap<String,Field>,v:&Value)->Result<&'a Field,String>{fields.get(txt(v,"field")?).ok_or("E_UI: original transition field not declared".into())}
fn file(path:String,source:String,kind:&str)->Value{let hash=asterion_store::persistence::hash(source.as_bytes());json!({"path":path,"source":source,"sha256":hash,"language":kind})}
fn original_span<'a>(o:&'a str,v:&Value)->Result<&'a str,String>{let x=v.as_array().filter(|a|a.len()==2).ok_or("E_UI: original source span invalid")?;let a=x[0].as_u64().ok_or("E_UI: original source start")? as usize;let z=x[1].as_u64().ok_or("E_UI: original source end")? as usize;o.get(a..z).filter(|s|!s.trim().is_empty()).ok_or("E_UI: original source span outside input".into())}
fn words(v:&str)->Vec<String>{v.to_lowercase().split(|c:char|!c.is_alphanumeric()).filter(|v|!v.is_empty()).map(str::to_owned).collect()}
fn parse_contract(p:&Value,o:&str,c:&AtomicBool)->Result<(String,BTreeMap<String,Field>,Vec<Transition>,BTreeSet<String>),String>{
 if p["schema"]!="asterion.control.original-state-interaction-projection/1"||p["originalObjective"]!=o||p["actualGeneratedApplicationExecuted"]!=false||p["externalEffectsAuthorized"]!=false{return Err("E_UI: original native workflow projection changed".into());}
 let mut fields=BTreeMap::new();
 for (i,f) in p["inferredStateFields"].as_array().ok_or("E_UI: original fields")?.iter().enumerate(){halt(c)?;let name=txt(f,"name")?;let kind=match txt(f,"type")?{"integer"=>"long","boolean"=>"boolean",_=>return Err("E_UI: original field type unsupported".into())};
  if !ident(name)||fields.contains_key(name){return Err("E_UI: original field identity ambiguous".into());}
  original_span(o,&f["sourceSpan"])?;
  let field=Field{name:name.into(),member:format!("f{i}"),kind,initial:f["initial"].clone(),source:f["sourceSpan"].clone()};field_literal(&field,&field.initial)?;fields.insert(name.into(),field);
 }
 let init=&p["inferredInitialState"];let initial=txt(init,"state")?.to_owned();if !ident(&initial)||init["revision"]!=0||init["fields"].as_object().is_none_or(|a|a.len()!=fields.len())||fields.values().any(|f|init["fields"][f.name.as_str()]!=f.initial){return Err("E_UI: original initial state inconsistent".into());}
 let mut transitions=vec![];let mut states=BTreeSet::from([initial.clone()]);let mut unique=BTreeSet::new();
 for(i,t)in p["inferredTransitionSourceContract"].as_array().filter(|x|(2..=64).contains(&x.len())).ok_or("E_UI: original transitions")?.iter().enumerate(){
  halt(c)?;let from=txt(t,"fromState")?.to_owned();let to=txt(t,"toState")?.to_owned();let event=txt(t,"event")?.to_owned();
  if !ident(&from)||!ident(&to)||!ident(&event)||!unique.insert((from.clone(),event.clone())){return Err("E_UI: ambiguous original state/event".into());}
  let source=original_span(o,&t["sourceSpan"])?.to_owned();let guards=t["guards"].as_array().ok_or("E_UI: original guards")?.clone();let effects=t["effects"].as_array().ok_or("E_UI: original effects")?.clone();
  for g in &guards{let f=fget(&fields,g)?;let op=txt(g,"operator")?;if !matches!(op,"=="|"!="|"<"|"<="|">"|">=")||f.kind=="boolean"&&!matches!(op,"=="|"!="){return Err("E_UI: original guard comparator unresolved".into());}field_literal(f,&g["value"])?;}
  for e in &effects{let f=fget(&fields,e)?;match txt(e,"operation")?{"set"=>{field_literal(f,&e["value"])?;},"add" if f.kind=="long"=>{field_literal(f,&e["value"])?;},"reset"=>{},_=>return Err("E_UI: original effect unsupported".into())}}
  states.insert(from.clone());states.insert(to.clone());transitions.push(Transition{id:i,from,to,event,guards,effects,span:t["sourceSpan"].clone(),source});
 }
 Ok((initial,fields,transitions,states))
}
fn reachable(from:&str,edges:&[Transition])->BTreeMap<String,usize>{let mut out=BTreeMap::from([(from.to_owned(),0usize)]);let mut queue=VecDeque::from([from.to_owned()]);while let Some(v)=queue.pop_front(){let d=out[&v];for e in edges.iter().filter(|e|e.from==v){if !out.contains_key(&e.to){out.insert(e.to.clone(),d+1);queue.push_back(e.to.clone());}}}out}
fn derive_scenes(initial:&str,fields:&BTreeMap<String,Field>,edges:&[Transition],states:&BTreeSet<String>)->Vec<Value>{
 let from_initial=reachable(initial,edges);states.iter().enumerate().map(|(i,state)|{let outgoing=edges.iter().filter(|e|e.from==*state).collect::<Vec<_>>();let looping=outgoing.iter().any(|e|reachable(&e.to,edges).contains_key(state));let guarded=outgoing.iter().filter(|e|!e.guards.is_empty()).count();let has_effects=outgoing.iter().any(|e|!e.effects.is_empty());
 let layout=if outgoing.is_empty(){"terminal"}else if outgoing.len()>=3||guarded>=2{"decision"}else if looping&&has_effects{"monitor"}else if outgoing.len()==1{"focused"}else{"decision"};
 let mut roles=fields.values().filter_map(|f|{let guard=outgoing.iter().filter(|e|e.guards.iter().any(|g|g["field"]==f.name)).count();let effect=outgoing.iter().filter(|e|e.effects.iter().any(|g|g["field"]==f.name)).count();if guard+effect==0&&!outgoing.is_empty(){return None;}Some((guard*3+effect*2,json!({"field":f.name,"generatedMember":f.member,"originalFieldSpan":f.source,"role":if guard>0&&effect>0{"decision condition and outcome"}else if guard>0{"decision condition"}else if effect>0{"event outcome"}else{"retained local result"},"sourceGuardCount":guard,"sourceEffectCount":effect}))) }).collect::<Vec<_>>();roles.sort_by(|a,b|b.0.cmp(&a.0));
 json!({"state":state,"generatedSceneMethod":format!("scene{i}"),"layout":layout,"label":label(state),"sourceGraphReachable":from_initial.contains_key(state),"sourceGraphDepth":from_initial.get(state),"fieldHierarchy":roles.into_iter().map(|(_,v)|v).collect::<Vec<_>>(),"sourceEventActions":outgoing.iter().map(|e|json!({"event":e.event,"toState":e.to,"originalSourceSpan":e.span,"sourceTransitionIndex":e.id,"originalExactClause":e.source,"guardCount":e.guards.len(),"effectCount":e.effects.len()})).collect::<Vec<_>>(),"arbitraryStateNavigationAllowed":false})}).collect()
}
pub(super) fn title(objective:&str)->String{let mut out=vec![];for w in objective.split_whitespace().take(18){let x=w.trim_matches(|c:char|!c.is_alphanumeric()&&c!='-');let low=x.to_lowercase();if matches!(low.as_str(),"that"|"which"|"where"|"starts"|"starting"|"begins"|"initially"|"with"){break;}if !x.is_empty()&&!matches!(low.as_str(),"build"|"create"|"develop"|"design"|"make"|"a"|"an"|"the"|"android"|"mobile"){out.push(x.chars().filter(|c|c.is_alphanumeric()||*c=='-').collect::<String>());}if out.len()>=6{break;}}
 let text=out.join(" ");if text.len()<3{"Original workflow".into()}else{label(&text)}
}
fn rgb(h:f64,s:f64,l:f64)->u32{let f=|n:f64|{let k=(n+h/30.).rem_euclid(12.);let a=s*l.min(1.-l);((l-a*(-1f64).max((k-3.).min(9.-k).min(1.)))*255.).round().clamp(0.,255.)as u32};0xff000000|(f(0.)<<16)|(f(8.)<<8)|f(4.)}
fn lum(x:u32)->f64{[(x>>16)&255,(x>>8)&255,x&255].iter().zip([0.2126,0.7152,0.0722]).map(|(v,w)|{let x=*v as f64/255.;w*if x<=0.04045{x/12.92}else{((x+0.055)/1.055).powf(2.4)}}).sum()}
fn ratio(a:u32,b:u32)->f64{let a=lum(a);let b=lum(b);(a.max(b)+0.05)/(a.min(b)+0.05)}
pub(super) fn palette(o:&str,pin:&str)->([u32;7],Value){let words=words(o);let has=|p:&str|words.iter().any(|w|w==p);let negated=|p:&str|words.windows(2).any(|w|matches!(w[0].as_str(),"no"|"not"|"without"|"avoid")&&w[1]==p);
 let dark=has("dark")&&!negated("dark")&&!has("light");let hues=[("red",4.),("orange",28.),("amber",43.),("green",138.),("teal",171.),("cyan",190.),("blue",218.),("purple",279.),("rose",335.)];
 let explicit=hues.iter().filter(|(k,_)|has(k)&&!negated(k)).collect::<Vec<_>>();let seed=u32::from_str_radix(&pin[..8],16).unwrap_or(120);let hue=if explicit.len()==1{explicit[0].1}else if has("warm")&&!negated("warm"){20.+(seed%42)as f64}else{150.+(seed%105)as f64};
 let bg=rgb(hue,0.10,if dark{0.10}else{0.965});let surface=rgb(hue,0.065,if dark{0.15}else{1.});let ink=rgb(hue,0.12,if dark{0.94}else{0.12});let muted=rgb(hue,0.08,if dark{0.72}else{0.37});let line=rgb(hue,0.12,if dark{0.35}else{0.81});let mut light=if dark{0.67}else{0.34};
 let mut accent=rgb(hue,0.55,light);for _ in 0..15{if ratio(accent,bg)>=4.5&&ratio(accent,surface)>=4.5{break;}light=(if dark{light+0.015}else{light-0.015}).clamp(0.10,0.90);accent=rgb(hue,0.55,light);}
 let on=if ratio(accent,0xffffffff)>=ratio(accent,0xff11181b){0xffffffff}else{0xff11181b};
 let colors=[bg,surface,ink,muted,accent,on,line];let evidence=json!({"darkOriginalStyleCandidate":dark,"explicitOriginalHueAlternatives":explicit.iter().map(|(k,_)|*k).collect::<Vec<_>>(),"derivedHueDegrees":hue,"actualMathematicalPaletteContrast":{"primaryText":ratio(ink,surface),"buttonLabel":ratio(on,accent),"accentToSurface":ratio(accent,surface)},"sourceStyleConflictsUnresolved":explicit.len()>1||has("dark")&&has("light"),"professionalQualityEstablished":false});
 (colors,evidence)
}
fn engine(namespace:&str,initial:&str,fields:&BTreeMap<String,Field>,edges:&[Transition],states:&BTreeSet<String>)->Result<String,String>{
 let mut out=format!("package {namespace};\nimport org.json.JSONObject;\nimport org.json.JSONException;\nfinal class GeneratedFlowEngine {{\n static final class Snapshot {{ final String state; final long revision;\n");
 for f in fields.values(){writeln!(out," final {} {};",f.kind,f.member).unwrap();}
 let params=fields.values().map(|f|format!(", {} {}",f.kind,f.member)).collect::<String>();
 writeln!(out," Snapshot(String state,long revision{params}) {{ this.state=state; this.revision=revision;").unwrap();for f in fields.values(){writeln!(out," this.{}={};",f.member,f.member).unwrap();}out.push_str(" }\n JSONObject json() { JSONObject j=new JSONObject(); FlowUi.put(j,\"state\",state); FlowUi.put(j,\"revision\",revision); JSONObject f=new JSONObject();\n");
 for f in fields.values(){writeln!(out," FlowUi.put(f,{},{});",js(&f.name),f.member).unwrap();}out.push_str(" FlowUi.put(j,\"fields\",f); return j; } }\n");
 let init=fields.values().map(|f|field_literal(f,&f.initial).map(|s|format!(",{s}"))).collect::<Result<Vec<_>,_>>()?.join("");
 writeln!(out," static Snapshot initial() {{return new Snapshot({},0L{init});}}",js(initial)).unwrap();
 out.push_str(" static long exactLong(Object v) throws JSONException { if(v instanceof Integer || v instanceof Long) return ((Number)v).longValue(); throw new JSONException(\"Original integer field is not an exact signed integer\"); }\n static boolean exactBoolean(Object v) throws JSONException { if(v instanceof Boolean) return ((Boolean)v).booleanValue(); throw new JSONException(\"Original Boolean field changed\"); }\n static Snapshot read(String text) throws JSONException { JSONObject j=new JSONObject(text); String state=j.getString(\"state\"); long revision=exactLong(j.get(\"revision\")); JSONObject f=j.getJSONObject(\"fields\"); if(revision<0) throw new JSONException(\"Invalid local revision\");\n");
 let validity=states.iter().map(|v|format!("state.equals({})",js(v))).collect::<Vec<_>>().join(" || ");writeln!(out," if(!({validity}) || f.length()!={}) throw new JSONException(\"Original state schema changed\");",fields.len()).unwrap();
 let decoded=fields.values().map(|f|format!(",{}(f.get({}))",if f.kind=="long"{"exactLong"}else{"exactBoolean"},js(&f.name))).collect::<String>();writeln!(out," return new Snapshot(state,revision{decoded}); }}").unwrap();
 out.push_str(" static final class Result { final boolean accepted; final Snapshot after; final String reason; Result(boolean accepted,Snapshot after,String reason){this.accepted=accepted;this.after=after;this.reason=reason;} }\n static Result reject(Snapshot s,String reason){return new Result(false,s,reason);}\n static Result attempt(Snapshot before,String event){ if(before==null||event==null) throw new IllegalArgumentException(\"Original state/event required\"); switch(before.state){\n");
 for state in states{writeln!(out," case {}: switch(event) {{",js(state)).unwrap();for e in edges.iter().filter(|e|e.from==*state){writeln!(out," case {}: return transition{}(before);",js(&e.event),e.id).unwrap();}out.push_str(" default: break;} break;\n");}out.push_str(" default: break; } return reject(before,\"Action is unavailable in this original state.\"); }\n");
 for e in edges{writeln!(out," private static Result transition{}(Snapshot before) {{",e.id).unwrap();for g in &e.guards{let f=fget(fields,g)?;let op=txt(g,"operator")?;let lit=field_literal(f,&g["value"])?;let msg=format!("Original condition not met: {} {op} {}",label(&f.name),g["value"]);writeln!(out," if(!(before.{} {op} {lit})) return reject(before,{});",f.member,js(&msg)).unwrap();}
  out.push_str(" try {\n");for f in fields.values(){writeln!(out," {} {}=before.{};",f.kind,f.member,f.member).unwrap();}for a in &e.effects{let f=fget(fields,a)?;match txt(a,"operation")?{"set"=>writeln!(out," {}={};",f.member,field_literal(f,&a["value"])?).unwrap(),"reset"=>writeln!(out," {}={};",f.member,field_literal(f,&f.initial)?).unwrap(),"add"=>writeln!(out," {}=Math.addExact({},{});",f.member,f.member,field_literal(f,&a["value"])?).unwrap(),_=>unreachable!()}}
  let args=fields.values().map(|f|format!(",{}",f.member)).collect::<String>();writeln!(out," return new Result(true,new Snapshot({},Math.incrementExact(before.revision){args}),\"\"); }} catch(ArithmeticException e) {{return reject(before,\"Original signed integer range exceeded.\");}} }}",js(&e.to)).unwrap();
 }
 out.push_str(" private GeneratedFlowEngine(){}\n}\n");Ok(out)
}
fn activity(namespace:&str,title:&str,fields:&BTreeMap<String,Field>,edges:&[Transition],scenes:&[Value],colors:[u32;7],persist:bool)->Result<String,String>{
 let palette=colors.iter().map(|x|format!("0x{x:08x}")).collect::<Vec<_>>().join(",");
 let mut out=format!("package {namespace};\nimport android.app.Activity;\nimport android.app.AlertDialog;\nimport android.os.Bundle;\nimport android.content.SharedPreferences;\nimport android.view.View;\nimport android.widget.LinearLayout;\nimport android.widget.TextView;\nimport org.json.JSONObject;\npublic final class MainActivity extends Activity {{\n static final String PRODUCT={};\n static final boolean PERSIST={persist};\n static final FlowUi.Palette PALETTE=new FlowUi.Palette({palette});\n GeneratedFlowEngine.Snapshot current; String receipt=\"\"; JSONObject measured=new JSONObject(); boolean storageReady=true; FlowUi.Screen screen;\n",js(title));
 out.push_str(r#"
 @Override public void onCreate(Bundle saved) {
   super.onCreate(saved);
   current=GeneratedFlowEngine.initial();
   getWindow().setStatusBarColor(PALETTE.bg);getWindow().setNavigationBarColor(PALETTE.bg);
   if(android.os.Build.VERSION.SDK_INT>=23) {
     int color=android.graphics.Color.red(PALETTE.bg)+android.graphics.Color.green(PALETTE.bg)+android.graphics.Color.blue(PALETTE.bg);
     getWindow().getDecorView().setSystemUiVisibility(color>390?(View.SYSTEM_UI_FLAG_LIGHT_STATUS_BAR|View.SYSTEM_UI_FLAG_LIGHT_NAVIGATION_BAR):0);
   }
   try{
      String restored=PERSIST?storage().getString("original_workflow",null):saved!=null?saved.getString("original_workflow"):null;
      if(restored!=null) current=GeneratedFlowEngine.read(restored);
   }catch(Exception e){storageReady=false;receipt="Original local workflow could not be restored. Stored state has not been overwritten.";}
   render();
 }
 private SharedPreferences storage(){return getSharedPreferences("generated_original_state",MODE_PRIVATE);}
 @Override protected void onSaveInstanceState(Bundle out){super.onSaveInstanceState(out);if(storageReady)out.putString("original_workflow",current.json().toString());}
 private static String value(boolean x){return x?"Yes":"No";}
 private static String value(long x){return Long.toString(x);}
 private void invokeOriginal(String event){
   if(!storageReady)return;
   GeneratedFlowEngine.Snapshot before=current;GeneratedFlowEngine.Result result=GeneratedFlowEngine.attempt(before,event);
   if(!result.accepted){receipt=result.reason;render();return;}
   if(PERSIST&&!storage().edit().putString("original_workflow",result.after.json().toString()).commit()){
      receipt="Local state was not saved; original transition was not applied.";render();return;
   }
   current=result.after;receipt="Completed "+event.replace('_',' ')+" · "+before.state.replace('_',' ')+" → "+current.state.replace('_',' ');render();
 }
 private void showWorkflowMap(){
   String graph=SOURCE_GRAPH;
   String evidence=measured.optBoolean("actualAndroidRenderObserved",false)?"\n\nActual current screen measurement:\n"+measured.toString():"\n\nCurrent layout not yet measured.";
   new AlertDialog.Builder(this).setTitle("Original workflow structure").setMessage(graph+evidence).setPositiveButton("Close",null).show();
 }
 private void render(){
   if(!storageReady){LinearLayout root=new LinearLayout(this);root.setOrientation(LinearLayout.VERTICAL);root.setPadding(FlowUi.dp(this,20),FlowUi.dp(this,24),FlowUi.dp(this,20),FlowUi.dp(this,20));root.setBackgroundColor(PALETTE.bg);root.addView(FlowUi.text(this,PRODUCT,24,PALETTE.ink,true));root.addView(FlowUi.text(this,receipt,16,PALETTE.muted,false));setContentView(root);return;}
   switch(current.state){
"#);
 for scene in scenes{writeln!(out," case {}: {}(current); break;",js(txt(scene,"state")?),txt(scene,"generatedSceneMethod")?).unwrap();}
 out.push_str(" default: throw new IllegalStateException(\"Original source state not represented\"); }\n }\n");
 let graph=edges.iter().map(|e|format!("{} — {} → {}",label(&e.from),label(&e.event),label(&e.to))).collect::<Vec<_>>().join("\n");
 writeln!(out," private static final String SOURCE_GRAPH={};",js(&graph)).unwrap();
 for scene in scenes{
  let state=txt(scene,"state")?;let method=txt(scene,"generatedSceneMethod")?;let layout=txt(scene,"layout")?;let caption=match layout{"terminal"=>"The original workflow defines no further event from this state.","monitor"=>"Inspect the current source-bound values and choose an available event.","decision"=>"Choose an original action. Its current conditions determine availability.",_=>"Continue through the original available action."};
  writeln!(out," private void {method}(GeneratedFlowEngine.Snapshot s) {{\n FlowUi.Screen view=new FlowUi.Screen(this,PALETTE,PRODUCT,{}, {}, {}, {},receipt,this::showWorkflowMap);",js(state),js(&label(state)),js(layout),js(caption)).unwrap();
  let scene_fields=scene["fieldHierarchy"].as_array().ok_or("E_UI: generated field hierarchy missing")?;
  for row in scene_fields{let f=fields.get(txt(row,"field")?).ok_or("E_UI: original field missing in generated scene")?;writeln!(out," view.field({},{},{},value(s.{}));",js(&f.name),js(&label(&f.name)),js(txt(row,"role")?),f.member).unwrap();}
  let outgoing=edges.iter().filter(|e|e.from==state).collect::<Vec<_>>();
  if outgoing.is_empty(){out.push_str(" view.terminal(\"No further action was defined by the original workflow. The current local result is retained.\");\n");}
  for edge in &outgoing{
   let p=format!("preview{}",edge.id);writeln!(out," GeneratedFlowEngine.Result {p}=GeneratedFlowEngine.attempt(s,{});",js(&edge.event)).unwrap();
   let mut conditions=vec![];for g in &edge.guards{let f=fget(fields,g)?;let msg=format!("{} {} {} · current ",label(&f.name),txt(g,"operator")?,g["value"]);conditions.push(format!("{}+value(s.{})",js(&msg),f.member));}
   let mut effects=vec![];let changed=edge.effects.iter().map(|e|txt(e,"field")).collect::<Result<BTreeSet<_>,_>>()?;
   for name in changed{let f=fields.get(name).ok_or("E_UI: original outcome field missing")?;effects.push(format!("{}+value(s.{})+\" → \"+value({p}.after.{})",js(&format!("{}: ",label(&f.name))),f.member,f.member));}
   let conditions=format!("new String[]{{{}}}",conditions.join(","));let effects=format!("({p}.accepted?new String[]{{{}}}:new String[0])",effects.join(","));
   writeln!(out," view.action({},{},{},{conditions},{effects},{p}.accepted,{p}.reason,()->invokeOriginal({}));",js(&edge.event),js(&label(&edge.event)),js(&label(&edge.to)),js(&edge.event)).unwrap();
  }
  let expected_events=java_list(outgoing.iter().map(|e|e.event.clone()));let expected_fields=java_list(scene_fields.iter().filter_map(|r|r["field"].as_str().map(str::to_owned)));
  writeln!(out," screen=view; view.attach(); view.root.post(()->{{if(screen==view)measured=view.inspect({expected_events},{expected_fields});}});\n }}").unwrap();
 }
 out.push_str("}\n");Ok(out)
}
pub(super) fn run(q:&Value,objective:&str,obligations:&Value,c:&AtomicBool)->Result<Option<Value>,String>{
 halt(c)?;if q["snapshot"]["files"].as_array().is_some_and(|x|!x.is_empty()){return Ok(None);}
 let ws=words(objective);let requested=q["targetPlatform"].as_str().or_else(||q["platform"].as_str());let language=q["targetLanguage"].as_str();
 if !(requested==Some("android")||matches!(language,Some("android"|"android-java"|"android-kotlin"))||ws.iter().any(|w|w=="android")){return Ok(None);}
 // This backend emits Java Android source; never claim it fulfilled an
 // explicitly requested Kotlin-only implementation.
 if matches!(language,Some("kotlin"|"android-kotlin"))||ws.iter().any(|w|w=="kotlin"){return Ok(None);}
 let Some(p)=super::plain_goal_state_architecture::interface_projection(objective,obligations,c)?else{return Ok(None);};
 let(initial,fields,edges,states)=parse_contract(&p,objective,c)?;let scenes=derive_scenes(&initial,&fields,&edges,&states);
 let pin=digest("control.original-state.android-source-design",&json!({"objective":objective,"initial":initial,"projection":p,"scenes":scenes}))?;
 let namespace=format!("com.asterion.generated.workflow{}",&pin[..12]);let prefix=format!("app/src/main/java/{}/",namespace.replace('.',"/"));let title=title(objective);
 let durable_terms=["persist","persistent","persistence","durable","database","restart","reopen","retain"];
 let persist=ws.iter().any(|w|durable_terms.contains(&w.as_str()))&&!ws.windows(2).any(|p|matches!(p[0].as_str(),"no"|"without"|"not")&&durable_terms.contains(&p[1].as_str()));
 let(colors,palette_evidence)=palette(objective,&pin);let mut files=vec![];
 files.push(file(format!("{prefix}GeneratedFlowEngine.java"),engine(&namespace,&initial,&fields,&edges,&states)?,"java"));
 files.push(file(format!("{prefix}MainActivity.java"),activity(&namespace,&title,&fields,&edges,&scenes,colors,persist)?,"java"));
 files.push(file(format!("{prefix}FlowUi.java"),include_str!("plain_state_android_ui.java").replace("__PACKAGE__",&namespace),"java"));
 files.push(file("app/src/main/AndroidManifest.xml".into(),format!("<manifest xmlns:android=\"http://schemas.android.com/apk/res/android\"><application android:allowBackup=\"false\" android:label=\"@string/app_name\" android:theme=\"@style/AppTheme\"><activity android:name=\".MainActivity\" android:exported=\"true\"><intent-filter><action android:name=\"android.intent.action.MAIN\"/><category android:name=\"android.intent.category.LAUNCHER\"/></intent-filter></activity></application></manifest>\n"),"xml"));
 files.push(file("app/src/main/res/values/strings.xml".into(),format!("<resources><string name=\"app_name\">{}</string></resources>\n",xml(&title)),"xml"));
 let theme_parent=if palette_evidence["darkOriginalStyleCandidate"]==true{"android:style/Theme.Material.NoActionBar"}else{"android:style/Theme.Material.Light.NoActionBar"};files.push(file("app/src/main/res/values/styles.xml".into(),format!("<resources><style name=\"AppTheme\" parent=\"{theme_parent}\"><item name=\"android:fontFamily\">sans</item><item name=\"android:windowActionModeOverlay\">true</item></style></resources>\n"),"xml"));
 files.push(file("app/build.gradle".into(),format!("plugins {{ id 'com.android.application' }}\nandroid {{ namespace '{namespace}'\n compileSdk 35\n defaultConfig {{ applicationId '{namespace}'\n minSdk 26\n targetSdk 35\n versionCode 1\n versionName '1.0' }}\n compileOptions {{ sourceCompatibility JavaVersion.VERSION_17; targetCompatibility JavaVersion.VERSION_17 }} }}\n"),"gradle"));
 files.push(file("build.gradle".into(),"plugins { id 'com.android.application' version '8.7.3' apply false }\n".into(),"gradle"));
 files.push(file("settings.gradle".into(),"pluginManagement { repositories { google(); mavenCentral(); gradlePluginPortal() } }\ndependencyResolutionManagement { repositoriesMode.set(RepositoriesMode.FAIL_ON_PROJECT_REPOS); repositories { google(); mavenCentral() } }\nrootProject.name = 'OriginalStateWorkflow'\ninclude ':app'\n".into(),"gradle"));
 files.push(file("gradle.properties".into(),"org.gradle.jvmargs=-Xmx2048m -Dfile.encoding=UTF-8\n".into(),"properties"));
 let design=json!({"schema":"asterion.control.original-state-android-interface-plan/1","originalObjective":objective,"nativeOriginalStateProjection":p,"generatedScenePrograms":scenes,"sourceTitle":title,"generatedPalette":colors.iter().map(|c|format!("#{c:08x}")).collect::<Vec<_>>(),"sourcePaletteEvidence":palette_evidence,"persistentLocalStateSelected":persist,"actualOriginalStateTransitionMethodsGenerated":edges.len(),"actualDistinctSourceStateScreenMethodsGenerated":states.len(),"actualSourceSpecificFieldsGenerated":fields.len(),"sourceActionNavigationOnly":true,"deviceRenderAssessmentSourceIncluded":true,"originalSourceObjectiveFulfillmentEstablished":false,"actualAndroidRenderObserved":false,"professionalQualityEstablished":false,"externalEffectsAuthorized":false});
 files.push(file("app/src/main/assets/original-workflow-design.json".into(),serde_json::to_string_pretty(&design).map_err(|e|e.to_string())?,"json"));
 files.push(file("README.md".into(),format!("# {title}\n\nOriginal objective:\n{objective}\n\nGenerated Android Java source. Each original state has its own generated Activity scene method; transitions use individually emitted guard/effect code. {}\n\nAndroid compilation, device interaction and professional quality have not been independently observed.\n",if persist{"The requested local durability uses an app-private atomic SharedPreferences commit before transition publication."}else{"Local state is retained across Activity recreation; no durable store was inferred."}),"markdown"));
 let frozen=digest("control.original-state.android-source-package",&json!({"design":design,"files":files}))?;
 let result=json!({"schema":"asterion.control.plain-original-state-android-source-project/1","state":"native-original-state-android-project-source-generated-runtime-unverified","sourceRoot":nonempty(q,"sourceRoot")?,"originalObjective":objective,"originalObligationContract":obligations,"targetPlatform":"android","targetLanguage":"java","generatedFiles":files,"frozenCandidateDigest":frozen,"namespace":namespace,"sourceInterfacePlan":design,"unresolvedOriginalClauses":p["unresolvedOriginalClauses"],"actualOriginalStateSourceMethodsGenerated":edges.len(),"actualOriginalStateSpecificUiMethodsGenerated":states.len(),"nativeOriginalMechanismReachabilityAssessment":p["nativeOriginalMechanismReachabilityAssessment"],"actualCompleteAndroidSourcePackageGenerated":true,"actualOriginalSemanticComprehensionEstablished":false,"actualHostCompilationEstablished":false,"actualAndroidDeviceExecutionEstablished":false,"actualAndroidRenderingObserved":false,"actualWholeOriginalObjectiveFulfillmentEstablished":false,"professionalQualityEstablished":false,"productionActivationAuthorized":false,"externalEffectsAuthorized":false,"publicationAuthorized":false});
 let need=resident_bytes(&result)?.saturating_mul(2);let memory=q["grant"]["memoryBytes"].as_u64().unwrap_or(64<<20);if need>memory{return Ok(Some(json!({"state":"suspended","complete":false,"blocker":{"kind":"memory","minimumMemoryBytes":need},"externalEffectsAuthorized":false,"publicationAuthorized":false})));}
 Ok(Some(result))
}
