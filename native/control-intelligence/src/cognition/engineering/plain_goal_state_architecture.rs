//! Source-grounded event/state synthesis from ordinary product behavior.
//! State and event names, guards, state updates and topology are discovered
//! from original clauses; ordinary source is generated per actual transition,
//! not by plugging a domain into a fixed app runtime.
use super::{digest,nonempty,transfer_learning::Budget};
use serde_json::{json,Value};
use std::{collections::{BTreeMap,BTreeSet,VecDeque},sync::atomic::{AtomicBool,Ordering}};
#[derive(Clone,Debug)]struct W{text:String,a:usize,z:usize}
#[derive(Clone,Debug)]struct S{a:usize,z:usize,w:Vec<W>}
#[derive(Clone,Debug,PartialEq,Eq)]enum Scalar{Int(i64),Bool(bool)}
#[derive(Clone,Debug)]struct Field{name:String,initial:Scalar,span:(usize,usize)}
#[derive(Clone,Debug,PartialEq,Eq)]enum Cmp{Eq,Ne,Lt,Le,Gt,Ge}
#[derive(Clone,Debug)]struct Guard{field:String,cmp:Cmp,value:Scalar}
#[derive(Clone,Debug)]enum Effect{Set(String,Scalar),Add(String,i64),Reset(String)}
#[derive(Clone,Debug)]struct Transition{from:String,to:String,event:String,guards:Vec<Guard>,effects:Vec<Effect>,span:(usize,usize)}
#[derive(Clone,Debug)]struct Model{initial:String,fields:BTreeMap<String,Field>,transitions:Vec<Transition>,used:BTreeSet<usize>,notes:Vec<Value>}
fn sha(s:&str)->String{asterion_store::persistence::hash(s.as_bytes())}
fn ident(s:&str)->bool{!s.is_empty()&&s.len()<=64&&s.bytes().next().is_some_and(|b|b.is_ascii_alphabetic())&&s.bytes().all(|b|b.is_ascii_alphanumeric()||b==b'_')&&!matches!(s,"class"|"def"|"async"|"await"|"if"|"else"|"return"|"from"|"import"|"while"|"for"|"with"|"as"|"raise"|"try"|"except"|"in"|"is"|"and"|"or"|"not"|"pass"|"continue"|"break"|"global"|"nonlocal"|"del"|"lambda"|"assert"|"yield"|"state"|"revision")}
fn words(s:&str,offset:usize)->Vec<W>{let mut out=vec![];let mut pos=None;for(i,c)in s.char_indices(){if c.is_alphanumeric()||c=='_'||c=='-'&&s[i+1..].chars().next().is_some_and(|x|x.is_ascii_digit()){if pos.is_none(){pos=Some(i);}}else if let Some(a)=pos.take(){out.push(W{text:s[a..i].to_lowercase(),a:offset+a,z:offset+i});}}if let Some(a)=pos{out.push(W{text:s[a..].to_lowercase(),a:offset+a,z:offset+s.len()});}out}
fn sentences(s:&str)->Vec<S>{let mut rows=vec![];let mut a=0;for(z,c)in s.char_indices().chain(std::iter::once((s.len(),'\n'))){if matches!(c,'.'|';'|'\n'|'!'){if a<z{let w=words(&s[a..z],a);if !w.is_empty(){rows.push(S{a:w[0].a,z:w.last().unwrap().z,w});}}a=z+c.len_utf8();}}rows}
fn phrase(xs:&[W],event:bool)->Option<String>{let strip=|s:&str|matches!(s,"a"|"an"|"the"|"state"|"mode"|"status"|"step"|"screen"|"user"|"users"|"operator"|"they"|"it"|"button"|"is"|"are"|"be"|"was"|"has"|"been")||event&&matches!(s,"click"|"clicks"|"press"|"presses"|"pressed"|"select"|"selects"|"selected"|"choose"|"chooses"|"trigger"|"triggers"|"event"|"action");let v=xs.iter().filter(|w|!strip(&w.text)).map(|w|w.text.as_str()).collect::<Vec<_>>();if v.is_empty()||v.len()>5||v.iter().any(|w|matches!(*w,"to"|"from"|"when"|"then"|"if"|"and"|"or"|"provided"|"unless"|"with"|"without"|"changes"|"change"|"move"|"moves"|"switch"|"switches"|"transition"|"transitions"|"go"|"goes"|"into"|"becomes"|"become"|"enter"|"enters"|"set"|"reset"|"increment"|"decrement")){return None;}let n=v.join("_");(if event{!n.is_empty()&&n.len()<=64&&n.bytes().next().is_some_and(|b|b.is_ascii_alphabetic())&&n.bytes().all(|b|b.is_ascii_alphanumeric()||b==b'_')}else{ident(&n)}).then_some(n)}
fn find(w:&[W],from:usize,terms:&[&str])->Option<usize>{w.iter().enumerate().skip(from).find(|(_,x)|terms.contains(&x.text.as_str())).map(|(i,_)|i)}
fn scalar(w:&W)->Option<Scalar>{match w.text.as_str(){"true"|"yes"=>Some(Scalar::Bool(true)),"false"|"no"=>Some(Scalar::Bool(false)),n=>n.parse().ok().map(Scalar::Int)}}
fn raw(x:&Scalar)->Value{match x{Scalar::Int(n)=>json!(n),Scalar::Bool(b)=>json!(b)}}
fn literal(x:&Scalar)->String{match x{Scalar::Int(n)=>n.to_string(),Scalar::Bool(b)=>if *b{"True".into()}else{"False".into()}}}
fn field_decl(s:&S)->Option<Field>{let w=&s.w;let at=find(w,0,&["starts","start","initially","initial","defaults","default"])?;let mut left=&w[..at];let mut right=&w[at+1..];if at==0&&right.len()>2{let is=find(right,0,&["is","equals"])?;left=&right[..is];right=&right[is+1..];}while right.first().is_some_and(|w|matches!(w.text.as_str(),"is"|"to"|"at"|"equals"|"value"|"with")){right=&right[1..];}if right.len()!=1{return None;}let initial=scalar(&right[0])?;
 let left=left.iter().filter(|w|!matches!(w.text.as_str(),"integer"|"number"|"boolean"|"variable"|"field"|"counter"|"named")||left.len()==1).cloned().collect::<Vec<_>>();let name=phrase(&left,false)?;Some(Field{name,initial,span:(s.a,s.z)})}
fn initial(s:&S)->Option<String>{let w=&s.w;for i in 0..w.len(){let t=w[i].text.as_str();if matches!(t,"initially"|"initial")||matches!(t,"start"|"starts"|"begin"|"begins")&&w.get(i+1).is_some_and(|x|matches!(x.text.as_str(),"in"|"at"|"with")){let mut tail=&w[i+1..];while tail.first().is_some_and(|x|matches!(x.text.as_str(),"in"|"is"|"at"|"with"|"the"|"state"|"mode"|"status")){tail=&tail[1..];}if let Some(stop)=find(tail,0,&["and","then","when","if","with","where"]){tail=&tail[..stop];}if tail.iter().any(|x|scalar(x).is_some()){continue;}if let Some(n)=phrase(tail,false){return Some(n);}}}None}
fn tail_end(w:&[W],from:usize)->usize{find(w,from,&["if","provided","unless","and","then"]).unwrap_or(w.len())}
fn opener(w:&[W],at:usize)->bool{matches!(w[at].text.as_str(),"when"|"on"|"upon"|"after")}
fn movement(w:&W)->bool{matches!(w.text.as_str(),"move"|"moves"|"switch"|"switches"|"transition"|"transitions"|"change"|"changes"|"go"|"goes"|"enter"|"enters"|"become"|"becomes"|"return"|"returns")}
fn transition_parts(s:&S)->Option<(String,String,String,usize)>{
 let w=&s.w;let from=find(w,0,&["from"])?;let to=find(w,from+1,&["to","into"])?;
 let mut origin_words=&w[from+1..to];while origin_words.last().is_some_and(|x|movement(x)){origin_words=&origin_words[..origin_words.len()-1];}let origin=phrase(origin_words,false)?;let event_marker=(0..w.len()).find(|i|opener(w,*i))?;
 if event_marker>to{let dest=phrase(&w[to+1..event_marker],false)?;let e=tail_end(w,event_marker+1);let event=phrase(&w[event_marker+1..e],true)?;return Some((origin,dest,event,e));}
 let event_end=w[event_marker+1..from].iter().position(movement).map(|p|event_marker+1+p).unwrap_or(from);let e=phrase(&w[event_marker+1..event_end],true)?;
 let end=tail_end(w,to+1);let dest=phrase(&w[to+1..end],false)?;Some((origin,dest,e,end))
}
// An explicit action/event noun phrase introduces the trigger independently
// of temporal guard markers. Movement is selected by its destination
// relation, not the first verb-looking word in the event label.
fn explicit_action_transition(s:&S)->Option<(String,String,String,usize)>{
 let w=&s.w;let from=find(w,0,&["from"])?;let marker=find(w,from+1,&["action","event","trigger","command"])?;
 if marker<=from+1{return None;}let mut origin=&w[from+1..marker];while origin.last().is_some_and(|x|matches!(x.text.as_str(),"on"|"when"|"upon"|"after"|"the")){origin=&origin[..origin.len()-1];}
 let origin=phrase(origin,false)?;
 let movement_at=(marker+2..w.len()).find(|i|movement(&w[*i])&&w.get(i+1).is_some_and(|x|matches!(x.text.as_str(),"to"|"into")))?;
 let event=phrase(&w[marker+1..movement_at],true)?;
 let dest_at=movement_at+2;let end=find(w,dest_at,&["if","provided","unless","when","while","and","then"]).unwrap_or(w.len());
 let dest=phrase(&w[dest_at..end],false)?;Some((origin,dest,event,end))
}
fn alternative_transition_parts(s:&S)->Option<(String,String,String,usize)>{
 let w=&s.w;let e=(0..w.len()).find(|i|opener(w,*i))?;let in_at=find(w,e+1,&["in","within","during"])?;
 let move_at=(in_at+1..w.len()).find(|i|movement(&w[*i]))?;let mut from=&w[in_at+1..move_at];while from.last().is_some_and(|v|matches!(v.text.as_str(),"then"|"will"|"should"|"must")){from=&from[..from.len()-1];}
 let event=phrase(&w[e+1..in_at],true)?;let origin=phrase(from,false)?;let mut dest_at=move_at+1;if w.get(dest_at).is_some_and(|v|matches!(v.text.as_str(),"to"|"into")){dest_at+=1;}
 let end=tail_end(w,dest_at);let dest=phrase(&w[dest_at..end],false)?;Some((origin,dest,event,end))
}
fn guard_tokens(xs:&[W],fields:&BTreeMap<String,Field>,neg:bool)->Option<Guard>{
 let value=scalar(xs.last()?)?;let mut body=&xs[..xs.len()-1];let op_index=find(body,0,&["is","equals","equal","not","greater","less","at","below","above","exceeds","under","over"])?;
 let field=phrase(&body[..op_index],false)?;let f=fields.get(&field)?;body=&body[op_index..];let op=body.iter().map(|w|w.text.as_str()).collect::<Vec<_>>();let cmp=match op.as_slice(){["is"]|["equals"]|["is","equal","to"]|["equal","to"]=>Cmp::Eq,["is","not"]|["not","equal","to"]|["is","not","equal","to"]=>Cmp::Ne,["is","greater","than"]|["greater","than"]|["above"]|["exceeds"]|["over"]=>Cmp::Gt,["is","less","than"]|["less","than"]|["below"]|["under"]=>Cmp::Lt,["is","at","least"]|["at","least"]=>Cmp::Ge,["is","at","most"]|["at","most"]=>Cmp::Le,_=>return None};
 if std::mem::discriminant(&f.initial)!=std::mem::discriminant(&value)||matches!(value,Scalar::Bool(_))&&!matches!(cmp,Cmp::Eq|Cmp::Ne){return None;}let cmp=if neg{match cmp{Cmp::Eq=>Cmp::Ne,Cmp::Ne=>Cmp::Eq,Cmp::Gt=>Cmp::Le,Cmp::Le=>Cmp::Gt,Cmp::Lt=>Cmp::Ge,Cmp::Ge=>Cmp::Lt}}else{cmp};Some(Guard{field,cmp,value})
}
fn effect_tokens(xs:&[W],fields:&BTreeMap<String,Field>)->Option<Effect>{let verb=xs.first()?.text.as_str();let tail=&xs[1..];match verb{
 "set"|"sets"|"change"|"changes"=>{let split=find(tail,0,&["to"])?;let field=phrase(&tail[..split],false)?;let f=fields.get(&field)?;if tail.len()!=split+2{return None;}let v=scalar(&tail[split+1])?;if std::mem::discriminant(&f.initial)!=std::mem::discriminant(&v){return None;}Some(Effect::Set(field,v))},
 "increment"|"increments"|"increase"|"increases"|"decrement"|"decrements"|"decrease"|"decreases"=>{let split=find(tail,0,&["by"]);let field=phrase(&tail[..split.unwrap_or(tail.len())],false)?;if !matches!(fields.get(&field)?.initial,Scalar::Int(_)){return None;}let n=if let Some(i)=split{if tail.len()!=i+2{return None;}tail[i+1].text.parse::<i64>().ok()?}else{1};let n=if matches!(verb,"decrement"|"decrements"|"decrease"|"decreases"){n.checked_neg()?}else{n};Some(Effect::Add(field,n))},
 "reset"|"resets"=>Some(Effect::Reset(phrase(tail,false).filter(|k|fields.contains_key(k))?)),_=>None}}
fn extras(s:&S,mut at:usize,fields:&BTreeMap<String,Field>)->Option<(Vec<Guard>,Vec<Effect>)>{let w=&s.w;let mut guards=vec![];let mut effects=vec![];while at<w.len(){let marker=w[at].text.as_str();let z=find(w,at+1,&["and","then","if","provided","unless","when","while"]).unwrap_or(w.len());let mut portion=&w[at+1..z];if marker=="provided"&&portion.first().is_some_and(|x|x.text=="that"){portion=&portion[1..];}if matches!(marker,"if"|"provided"|"unless"|"when"|"while"){guards.push(guard_tokens(portion,fields,marker=="unless")?);}else if matches!(marker,"and"|"then"){if matches!(portion.first().map(|x|x.text.as_str()),Some("if"|"provided"|"unless"|"when"|"while")){at+=1;continue;}if let Some(effect)=effect_tokens(portion,fields){effects.push(effect);}else{return None;}}else{return None;}at=z;}Some((guards,effects))}
fn graph(s:&str,source:&Value)->Result<Option<Model>,String>{let ss=sentences(s);let ws=words(s,0);if !ws.iter().any(|w|matches!(w.text.as_str(),"app"|"application"|"tool"|"software"|"program"|"interface"|"system"|"workflow")){return Ok(None);}
 let mut fields=BTreeMap::new();let mut used=BTreeSet::new();let mut notes=vec![];
 for row in &ss{if let Some(f)=field_decl(row){used.insert(row.a);if fields.insert(f.name.clone(),f).is_some(){return Err("E_SCOPE: conflicting original state field declarations".into());}}}
 let initial_rows=ss.iter().filter(|s|!used.contains(&s.a)).filter_map(|s|initial(s).map(|n|(s,n))).collect::<Vec<_>>();let [(initial_row,initial)]=initial_rows.as_slice()else{return Ok(None)};used.insert(initial_row.a);
 let mut transitions=vec![];
 for row in &ss{if used.contains(&row.a){continue;}let Some((from,to,event,at))=explicit_action_transition(row).or_else(||transition_parts(row)).or_else(||alternative_transition_parts(row))else{continue;};let Some((guards,effects))=extras(row,at,&fields)else{continue;};transitions.push(Transition{from,to,event,guards,effects,span:(row.a,row.z)});used.insert(row.a);}
 if transitions.len()<2||transitions.len()>64{return Ok(None);}let mut uniqueness=BTreeSet::new();if transitions.iter().any(|t|!uniqueness.insert((t.from.clone(),t.event.clone()))){return Err("E_SCOPE: multiple simultaneous transitions for same original state/event require disambiguated guards".into());}
 if !transitions.iter().any(|t|t.from==*initial){return Ok(None);}
 notes.push(json!({"sourceStructureRevision":source["sourceStructureRevision"],"originalSemanticObligationsPreserved":true,"originalSourceActionSemanticHypothesis":true,"stateSourceSpan":[initial_row.a,initial_row.z],"initialStateDerived":initial}));
 Ok(Some(Model{initial:initial.clone(),fields,transitions,used,notes}))
}
#[derive(Clone,Debug)]struct Snapshot{state:String,revision:u64,fields:BTreeMap<String,Scalar>}
impl Snapshot{fn json(&self)->Value{json!({"state":self.state,"revision":self.revision,"fields":self.fields.iter().map(|(k,v)|(k.clone(),raw(v))).collect::<BTreeMap<_,_>>()})}}
fn initial_value(m:&Model)->Snapshot{Snapshot{state:m.initial.clone(),revision:0,fields:m.fields.iter().map(|(k,f)|(k.clone(),f.initial.clone())).collect()}}
fn compare(a:&Scalar,b:&Scalar,c:&Cmp)->bool{match c{Cmp::Eq=>a==b,Cmp::Ne=>a!=b,_=>if let(Scalar::Int(a),Scalar::Int(b))=(a,b){match c{Cmp::Lt=>a<b,Cmp::Le=>a<=b,Cmp::Gt=>a>b,Cmp::Ge=>a>=b,_=>false}}else{false}}}
fn apply(m:&Model,prior:&Snapshot,event:&str)->Result<Snapshot,&'static str>{
 let t=m.transitions.iter().find(|t|t.from==prior.state&&t.event==event).ok_or("event unavailable in current state")?;
 if !t.guards.iter().all(|g|prior.fields.get(&g.field).is_some_and(|x|compare(x,&g.value,&g.cmp))){return Err("transition guard rejected");}
 let mut next=prior.clone();for e in &t.effects{match e{Effect::Set(k,v)=>{next.fields.insert(k.clone(),v.clone());},Effect::Reset(k)=>{next.fields.insert(k.clone(),m.fields[k].initial.clone());},Effect::Add(k,n)=>{let Some(Scalar::Int(old))=next.fields.get(k)else{return Err("invalid current state field")};let x=old.checked_add(*n).ok_or("integer overflow")?;next.fields.insert(k.clone(),Scalar::Int(x));}}}next.state=t.to.clone();next.revision=next.revision.checked_add(1).ok_or("revision overflow")?;Ok(next)
}
fn topology(m:&Model,c:&AtomicBool)->Result<Value,String>{let mut first=BTreeMap::<String,Vec<String>>::new();let mut queue=VecDeque::from([(m.initial.clone(),vec![])]);while let Some((state,events))=queue.pop_front(){if c.load(Ordering::Acquire){return Err("E_CANCELLED: source state reachability".into());}if first.contains_key(&state){continue;}first.insert(state.clone(),events.clone());for t in m.transitions.iter().filter(|t|t.from==state){if !first.contains_key(&t.to){let mut seq=events.clone();seq.push(t.event.clone());queue.push_back((t.to.clone(),seq));}}}
 let states=m.transitions.iter().flat_map(|t|[t.from.clone(),t.to.clone()]).chain(std::iter::once(m.initial.clone())).collect::<BTreeSet<_>>();
 let unavailable=states.iter().filter(|s|!first.contains_key(*s)).cloned().collect::<Vec<_>>();
 // Actual native execution probes concrete guards/effects along reachable
 // histories independently of generated Python. The finite exploration cap is
 // explicit; structural reachability and semantic feasibility are different.
 let mut visited=BTreeSet::new();let mut reached=BTreeMap::<String,Vec<String>>::new();let mut rejects=vec![];let mut q=VecDeque::from([(initial_value(m),vec![])]);
 while let Some((snap,events))=q.pop_front(){if c.load(Ordering::Acquire){return Err("E_CANCELLED: source state semantic reachability".into());}let key=json!({"state":snap.state,"fields":snap.json()["fields"]}).to_string();if visited.len()>=4096{break;}if !visited.insert(key){continue;}reached.entry(snap.state.clone()).or_insert_with(||events.clone());if events.len()>=24{continue;}
 for t in m.transitions.iter().filter(|t|t.from==snap.state){match apply(m,&snap,&t.event){Ok(next)=>{let mut seq=events.clone();seq.push(t.event.clone());q.push_back((next,seq));},Err(e)=>if rejects.len()<32{rejects.push(json!({"stateBefore":snap.json(),"event":t.event,"nativeSourceModelRejection":e}));}}}}
 Ok(json!({"originalStateNames":states,"shortestStructuralEventHistories":first,"structurallyUnreachableStates":unavailable,"actualNativeSourceModelReachabilityHistories":reached,"actualGuardRejectionObservations":rejects,"finiteStateSnapshotsExplored":visited.len(),"nativeExplorationDepthLimit":24,"nativeExplorationSnapshotCap":4096,"completeUnboundedBehaviorEstablished":false,"actualGeneratedSourceExecuted":false}))
}
fn cmp_symbol(c:&Cmp)->&'static str{match c{Cmp::Eq=>"==",Cmp::Ne=>"!=",Cmp::Lt=>"<",Cmp::Le=>"<=",Cmp::Gt=>">",Cmp::Ge=>">="}}
fn py(s:&str)->String{serde_json::to_string(s).unwrap()}
fn add_file(out:&mut Vec<Value>,path:&str,s:String){out.push(json!({"path":path,"sha256":sha(&s),"source":s}));}
fn model_source(m:&Model)->Result<(String,String,Vec<Value>),String>{
 let states=m.transitions.iter().flat_map(|t|[t.from.clone(),t.to.clone()]).chain(std::iter::once(m.initial.clone())).collect::<BTreeSet<_>>();
 let mut model=String::from("from dataclasses import dataclass, replace, asdict\n\n\n@dataclass(frozen=True)\nclass State:\n");
 model.push_str(&format!("    state: str = {}\n    revision: int = 0\n",py(&m.initial)));
 for f in m.fields.values(){model.push_str(&format!("    {}: {} = {}\n",f.name,if matches!(f.initial,Scalar::Int(_)){"int"}else{"bool"},literal(&f.initial)));}
 model.push_str("\n    def to_record(self) -> dict:\n        value = asdict(self)\n        return {'state': value.pop('state'), 'revision': value.pop('revision'), 'fields': value}\n\n");
 model.push_str("    @classmethod\n    def from_record(cls, record: dict) -> 'State':\n        if not isinstance(record, dict) or set(record) != {'state','revision','fields'} or not isinstance(record['fields'], dict):\n            raise ValueError('invalid stored source state')\n");
 model.push_str(&format!("        if record['state'] not in [{}] or type(record['revision']) is not int or not 0 <= record['revision'] <= 2**64-1:\n            raise ValueError('invalid stored source state')\n",states.iter().map(|n|py(n)).collect::<Vec<_>>().join(", ")));
 let keys=m.fields.keys().map(|n|py(n)).collect::<Vec<_>>().join(", ");model.push_str(&format!("        if set(record['fields']) != set([{keys}]):\n            raise ValueError('invalid stored source fields')\n"));for f in m.fields.values(){let name=py(&f.name);if matches!(f.initial,Scalar::Int(_)){model.push_str(&format!("        if type(record['fields'][{name}]) is not int or not -(2**63) <= record['fields'][{name}] <= 2**63-1:\n            raise ValueError('invalid stored source integer')\n"));}else{model.push_str(&format!("        if type(record['fields'][{name}]) is not bool:\n            raise ValueError('invalid stored source boolean')\n"));}}
 model.push_str("        return cls(state=record['state'], revision=record['revision'], **record['fields'])\n");
 let mut src=String::from("from dataclasses import replace\nfrom .state import State\n\n");
 let mut dispatch=String::from("def transition(current: State, event: str) -> State:\n");
 let mut avail=String::from("def available_events(current: State) -> list[str]:\n    events = []\n");let mut rows=vec![];
 for(i,t)in m.transitions.iter().enumerate(){let f=format!("transition_{}_{}_{}",t.from,t.event,i);let guard=t.guards.iter().map(|g|format!("current.{} {} {}",g.field,cmp_symbol(&g.cmp),literal(&g.value))).collect::<Vec<_>>().join(" and ");
 src.push_str(&format!("def {f}(current: State) -> State:\n    if current.state != {}:\n        raise ValueError('event unavailable in current state')\n",py(&t.from)));
 if !guard.is_empty(){src.push_str(&format!("    if not ({guard}):\n        raise ValueError('transition guard rejected')\n"));}
 let mut fields=BTreeSet::new();for eff in &t.effects{let field=match eff{Effect::Set(k,_)|Effect::Reset(k)|Effect::Add(k,_)=>k};if fields.insert(field.clone()){src.push_str(&format!("    v_{field} = current.{field}\n"));}
 match eff{Effect::Set(k,v)=>src.push_str(&format!("    v_{k} = {}\n",literal(v))),Effect::Reset(k)=>src.push_str(&format!("    v_{k} = {}\n",literal(&m.fields[k].initial))),Effect::Add(k,n)=>src.push_str(&format!("    v_{k} += {n}\n    if not -(2**63) <= v_{k} <= 2**63-1:\n        raise ValueError('integer overflow')\n"))}}
 let args=fields.iter().map(|k|format!(", {k}=v_{k}")).collect::<String>();src.push_str(&format!("    if current.revision >= 2**64-1:\n        raise ValueError('revision overflow')\n    return replace(current, state={}, revision=current.revision + 1{args})\n\n",py(&t.to)));
 dispatch.push_str(&format!("    if current.state == {} and event == {}:\n        return {f}(current)\n",py(&t.from),py(&t.event)));
 avail.push_str(&format!("    if current.state == {}{}:\n        events.append({})\n",py(&t.from),if guard.is_empty(){String::new()}else{format!(" and ({guard})")},py(&t.event)));
 rows.push(json!({"sourceSpan":[t.span.0,t.span.1],"sourceFunction":f,"fromState":t.from,"toState":t.to,"event":t.event,"guards":t.guards.iter().map(|g|json!({"field":g.field,"operator":cmp_symbol(&g.cmp),"value":raw(&g.value)})).collect::<Vec<_>>(),"effects":t.effects.iter().map(|e|match e{Effect::Set(k,v)=>json!({"operation":"set","field":k,"value":raw(v)}),Effect::Add(k,n)=>json!({"operation":"add","field":k,"value":n}),Effect::Reset(k)=>json!({"operation":"reset","field":k})}).collect::<Vec<_>>() }));}
 dispatch.push_str("    raise ValueError('event unavailable in current state')\n\n");avail.push_str("    return events\n");src.push_str(&dispatch);src.push_str(&avail);Ok((model,src,rows))
}
fn evaluation(q:&Value,objective:&str,m:&Model)->Result<Value,String>{let doc=&q["independentEvaluationDocument"];if doc.is_null(){return Ok(json!({"state":"independent-original-state-history-document-not-provided","actualIndependentNativeModelEvaluation":false}));}let text=nonempty(doc,"text")?;let hash=sha(&text);if doc["sha256"]!=hash||doc["sourceRoot"]==q["sourceRoot"]||hash==sha(objective){return Err("E_PROVENANCE: separately authored original state-history assessment required".into());}
 let data:Value=serde_json::from_str(&text).map_err(|_|"E_EVIDENCE: original independently authored state history document")?;
 if data["schema"]!="asterion.control.independent-stateful-source-project-acceptance/1"||data["originalObjective"]!=objective{return Ok(json!({"state":"original-assessment-schema-not-state-history","actualIndependentNativeModelEvaluation":false}));}
 let histories=data["histories"].as_array().filter(|a|(2..=64).contains(&a.len())).ok_or("E_EVIDENCE: multiple independently authored original state histories required")?;let mut results=vec![];let mut distinct=BTreeSet::new();let mut pass=true;
 for h in histories{let events=h["steps"].as_array().filter(|a|(1..=64).contains(&a.len())).ok_or("E_EVIDENCE: actual original state history steps")?;let sequence=events.iter().map(|e|e["event"].clone()).collect::<Vec<_>>();if !distinct.insert(json!(sequence).to_string()){return Err("E_PROVENANCE: duplicate independently authored state history".into());}
 let mut current=initial_value(m);let mut steps=vec![];for e in events{let event=nonempty(e,"event")?;if e["expectedAccepted"].as_bool().is_none()||e.get("expectedState").is_none(){return Err("E_EVIDENCE: original history acceptance and resulting state required".into());}let outcome=apply(m,&current,&event);let accepted=outcome.is_ok();let error=outcome.as_ref().err().cloned();if let Ok(next)=outcome{current=next;}let actual=current.json();let matched=e["expectedAccepted"]==accepted&&e["expectedState"]==actual;pass&=matched;steps.push(json!({"event":event,"expectedAccepted":e["expectedAccepted"],"actualAccepted":accepted,"expectedState":e["expectedState"],"actualNativeSourceModelState":actual,"error":error,"matched":matched}));}results.push(json!({"steps":steps}));}
 Ok(json!({"state":if pass{"independent-original-history-native-model-match"}else{"independent-original-history-native-model-contradiction"},"actualIndependentNativeModelEvaluation":true,"independentSourceRoot":doc["sourceRoot"],"independentSourceSha256":hash,"histories":results,"actualGeneratedSourceRuntimeQualified":false}))
}
pub(super) fn run(q:&Value,objective:&str,obligations:&Value,b:&mut Budget,c:&AtomicBool)->Result<Option<Value>,String>{
 if q["snapshot"]["files"].as_array().is_some_and(|x|!x.is_empty()){return Ok(None);}
 if q["targetLanguage"].as_str().is_some_and(|x|x!="python"){return Ok(None);}let ws=words(objective,0);if ws.iter().any(|w|matches!(w.text.as_str(),"android"|"ios"|"java"|"rust"|"kotlin"|"javascript"|"typescript"|"web")){return Ok(None);}
 let Some(m)=graph(objective,obligations)?else{return Ok(None)};let topology=topology(&m,c)?;let mut files=vec![];let(state,transitions,contract)=model_source(&m)?;
 let persist=ws.iter().any(|w|matches!(w.text.as_str(),"persist"|"persistent"|"persistence"|"durable"|"restart"|"database"|"reopen"));let gui=ws.iter().any(|w|matches!(w.text.as_str(),"desktop"|"gui"|"graphical"|"window"|"windows"));
 let states=m.transitions.iter().flat_map(|t|[t.from.clone(),t.to.clone()]).chain(std::iter::once(m.initial.clone())).collect::<BTreeSet<_>>();
 let scenes=states.iter().map(|name|(name.clone(),json!({"title":name.replace('_'," "),"actions":m.transitions.iter().filter(|t|t.from==*name).map(|t|json!({"event":t.event,"label":t.event.replace('_'," "),"targetState":t.to})).collect::<Vec<_>>()}))).collect::<BTreeMap<_,_>>();
 add_file(&mut files,"control_app/__init__.py","\"\"\"Original objective state-based candidate.\"\"\"\n".into());add_file(&mut files,"control_app/state.py",state);add_file(&mut files,"control_app/transitions.py",transitions);
 let mut cli=include_str!("plain_goal_state_cli.py").to_owned();if !persist{cli=cli.replace("        if args.database is not None:\n","        if args.database is not None:\n            raise ValueError('persistent state is not part of this source candidate')\n");}add_file(&mut files,"control_app/__main__.py",cli);
 if persist{add_file(&mut files,"control_app/store.py",include_str!("plain_goal_state_store.py").into());}
 if gui{let title=ws.iter().take_while(|w|!matches!(w.text.as_str(),"that"|"where"|"which"|"with"|"starts"|"starting")).filter(|w|!matches!(w.text.as_str(),"build"|"create"|"develop"|"design"|"make"|"a"|"an"|"the")).take(8).map(|w|w.text.clone()).collect::<Vec<_>>().join(" ");let title=if title.is_empty(){"Original source application".into()}else{title};let serialized=serde_json::to_string(&scenes).map_err(|e|e.to_string())?;
 let mut source=format!("import json\nAPP_TITLE = {}\nSCENES = json.loads({})\n{}",py(&title),py(&serialized),include_str!("plain_goal_state_ui.py"));
 if !persist{source=source.replace("    if args.database:\n","    if args.database:\n        raise ValueError('persistent state is not part of this source candidate')\n");}
 add_file(&mut files,"control_app/ui.py",source);}
 add_file(&mut files,"pyproject.toml","[project]\nname=\"control-derived-interactive-state\"\nversion=\"0.1.0\"\nrequires-python=\">=3.10\"\ndependencies=[]\n[project.scripts]\ncontrol-derived-state=\"control_app.__main__:main\"\n".into());
 add_file(&mut files,"README.md",format!("Ordinary source candidate from original state and event objective.\n\nCLI: python -m control_app EVENT [EVENT...]\n{}{}\nNo actual compilation or device execution claimed.\n",if persist{"Persistent state: python -m control_app --database FILE EVENT\n"}else{""},if gui{"Desktop GUI: python -m control_app.ui\n"}else{""}));
 let memory=q["grant"]["memoryBytes"].as_u64().unwrap_or(192<<20);for f in &files{if f["path"].as_str().is_some_and(|s|s.ends_with(".py")){super::python_syntax::module(f["source"].as_str().unwrap(),memory/8)?;}}
 let initial=initial_value(&m).json();let frozen=digest("control.original-state-architecture-source",&json!({"objective":sha(objective),"initial":initial,"sourceTransitions":contract,"generatedFiles":files}))?;
 let independent=evaluation(q,objective,&m)?;let unresolved=sentences(objective).iter().filter(|s|!m.used.contains(&s.a)).map(|s|json!({"span":[s.a,s.z],"originalText":&objective[s.a..s.z],"sourceMeaningNotEstablished":true})).collect::<Vec<_>>();
 Ok(Some(json!({"schema":"asterion.control.plain-original-state-source-project/1","state":"native-original-state-architecture-source-generated-runtime-unverified","sourceRoot":nonempty(q,"sourceRoot")?,"originalObjective":objective,"originalObligationContract":obligations,"originalArchitectureHypotheses":m.notes,"unresolvedOriginalClauses":unresolved,"inferredInitialState":initial,"inferredStateFields":m.fields.values().map(|f|json!({"name":f.name,"type":if matches!(f.initial,Scalar::Int(_)){"integer"}else{"boolean"},"initial":raw(&f.initial),"sourceSpan":[f.span.0,f.span.1]})).collect::<Vec<_>>(),"inferredTransitionSourceContract":contract,"nativeOriginalMechanismReachabilityAssessment":topology,"nativeIndependentOriginalStateHistoryEvaluation":independent,"derivedStateSpecificInteractionScenes":scenes,"actualOrdinarySourceGenerated":true,"generatedFiles":files,"targetLanguage":"python","frozenCandidateDigest":frozen,"persistentStateArchitectureSelected":persist,"desktopStateInterfaceSelected":gui,"actualSourceSyntaxParsed":true,"actualOriginalSemanticComprehensionEstablished":false,"actualWholeOriginalObjectiveFulfillmentEstablished":false,"actualHostCompilationEstablished":false,"productionActivationAuthorized":false,"externalEffectsAuthorized":false,"publicationAuthorized":false,"receipt":b.receipt()})))
}

/// Shared original-purpose interface projection for visual planning. This
/// derives state-specific interaction semantics without constructing source
/// files or claiming actual runtime/display qualification.
pub(crate) fn interface_projection(objective:&str,obligations:&Value,c:&AtomicBool)->Result<Option<Value>,String>{
 let Some(m)=graph(objective,obligations)?else{return Ok(None)};let topology=topology(&m,c)?;
 let states=m.transitions.iter().flat_map(|t|[t.from.clone(),t.to.clone()]).chain(std::iter::once(m.initial.clone())).collect::<BTreeSet<_>>();
 let scenes=states.iter().map(|name|(name.clone(),json!({"title":name.replace('_'," "),"actions":m.transitions.iter().filter(|t|t.from==*name).map(|t|json!({"event":t.event,"label":t.event.replace('_'," "),"targetState":t.to,"sourceSpan":[t.span.0,t.span.1],"guardCount":t.guards.len()})).collect::<Vec<_>>()}))).collect::<BTreeMap<_,_>>();
 let transitions=m.transitions.iter().map(|t|json!({"sourceSpan":[t.span.0,t.span.1],"fromState":t.from,"toState":t.to,"event":t.event,"guards":t.guards.iter().map(|g|json!({"field":g.field,"operator":cmp_symbol(&g.cmp),"value":raw(&g.value)})).collect::<Vec<_>>(),"effects":t.effects.iter().map(|e|match e{Effect::Set(k,v)=>json!({"operation":"set","field":k,"value":raw(v)}),Effect::Add(k,n)=>json!({"operation":"add","field":k,"value":n}),Effect::Reset(k)=>json!({"operation":"reset","field":k})}).collect::<Vec<_>>() })).collect::<Vec<_>>();
 let unresolved=sentences(objective).iter().filter(|s|!m.used.contains(&s.a)).map(|s|json!({"span":[s.a,s.z],"originalText":&objective[s.a..s.z],"sourceMeaningNotEstablished":true})).collect::<Vec<_>>();
 Ok(Some(json!({"schema":"asterion.control.original-state-interaction-projection/1","originalObjective":objective,"originalObligationContract":obligations,"inferredInitialState":initial_value(&m).json(),"inferredStateFields":m.fields.values().map(|f|json!({"name":f.name,"type":if matches!(f.initial,Scalar::Int(_)){"integer"}else{"boolean"},"initial":raw(&f.initial),"sourceSpan":[f.span.0,f.span.1]})).collect::<Vec<_>>(),"inferredTransitionSourceContract":transitions,"derivedStateSpecificInteractionScenes":scenes,"nativeOriginalMechanismReachabilityAssessment":topology,"unresolvedOriginalClauses":unresolved,"actualOriginalSemanticComprehensionEstablished":false,"actualGeneratedApplicationExecuted":false,"publicationAuthorized":false,"externalEffectsAuthorized":false})))
}
