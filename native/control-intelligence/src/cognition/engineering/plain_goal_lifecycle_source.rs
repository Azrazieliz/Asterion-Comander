//! Translate ordinary product objectives into a source-owned relational
//! architecture. Original words identify entities and actions; generalized
//! ownership, event, unique-active-edge and temporal semantics derive ordinary
//! application-specific SQLite DDL and Python function bodies. No preexisting
//! entity/operation engine is embedded in the resulting project.
use super::{digest,nonempty,transfer_learning::Budget};
use serde_json::{json,Value};
use std::{collections::{BTreeMap,BTreeSet},sync::atomic::{AtomicBool,Ordering}};
#[derive(Clone,Debug)]struct Word{word:String,a:usize,z:usize}
#[derive(Clone,Debug)]struct Clause{words:Vec<Word>,a:usize,z:usize}
#[derive(Clone)]struct Entity{name:String,source:(usize,usize),create:String}
#[derive(Clone)]struct Edge{action:String,subject:String,participant:String,source:(usize,usize),end:Option<(String,(usize,usize))>,unique:Option<(usize,usize)>,due:Option<(usize,usize)>}
fn sha(s:&str)->String{asterion_store::persistence::hash(s.as_bytes())}
fn singular(w:&str)->String{if let Some(s)=w.strip_suffix("ies"){format!("{s}y")}else if w.ends_with("ss")||w.ends_with("us")||w.ends_with("is"){w.into()}else if w.ends_with("ches")||w.ends_with("shes")||w.ends_with("xes")||w.ends_with("sses"){w[..w.len()-2].into()}else if w.len()>3{w.strip_suffix('s').unwrap_or(w).into()}else{w.into()}}
fn tokens(s:&str)->Vec<Word>{let mut out=vec![];let mut start=None;for(i,c)in s.char_indices(){if c.is_alphanumeric()||c=='_'{if start.is_none(){start=Some(i);}}else if let Some(a)=start.take(){out.push(Word{word:s[a..i].to_lowercase(),a,z:i});}}if let Some(a)=start{out.push(Word{word:s[a..].to_lowercase(),a,z:s.len()});}out}
fn creation(w:&str)->bool{matches!(w,"register"|"create"|"add"|"enroll"|"record"|"define"|"registration")}
fn start(w:&str)->bool{matches!(w,"assign"|"allocate"|"reserve"|"checkout"|"check"|"lend"|"loan"|"borrow"|"issue"|"rent"|"attach"|"associate"|"link"|"book"|"claim"|"acquire")}
fn end(w:&str)->bool{matches!(w,"return"|"returns"|"release"|"unassign"|"deallocate"|"cancel"|"detach"|"unlink"|"revoke"|"close"|"checkin"|"check"|"relinquish")}
fn guard(w:&str)->bool{matches!(w,"reject"|"rejection"|"prevent"|"prevention"|"disallow"|"forbid"|"avoid"|"never"|"ensure"|"require")}
fn query(w:&str)->bool{matches!(w,"show"|"list"|"display"|"view"|"report"|"find"|"summarize"|"overview"|"search")}
fn durable(w:&str)->bool{matches!(w,"persist"|"persistent"|"persistence"|"save"|"durable"|"restart"|"reopen"|"database")}
fn temporal(w:&str)->bool{matches!(w,"overdue"|"expired"|"expiration"|"deadline"|"due")}
fn action(w:&str)->bool{creation(w)||start(w)||end(w)||guard(w)||query(w)||durable(w)}
fn identifier(s:&str)->bool{!s.is_empty()&&s.len()<=48&&s.bytes().next().is_some_and(|b|b.is_ascii_alphabetic())&&s.bytes().all(|b|b.is_ascii_alphanumeric()||b==b'_')&&!matches!(s,"class"|"def"|"async"|"await"|"if"|"else"|"return"|"from"|"import"|"while"|"for"|"with"|"as"|"None"|"True"|"False"|"raise"|"try"|"except"|"in"|"is"|"and"|"or"|"not"|"pass"|"continue"|"break"|"global"|"nonlocal"|"del"|"lambda"|"assert"|"yield")}
fn clauses(s:&str,words:&[Word])->Vec<Clause>{let mut rows=vec![];let mut part=vec![];for (i,w)in words.iter().enumerate(){let punctuation=i>0&&s[words[i-1].z..w.a].chars().any(|c|matches!(c,'.'|';'|','|'\n'));let conjunction=i>0&&matches!(words[i-1].word.as_str(),"and"|"then"|"also"|"must"|"should"|"can"|"to"|"that"|"where")&&action(&w.word);
 if (punctuation||conjunction)&&!part.is_empty(){let p:Vec<Word>=std::mem::take(&mut part);rows.push(Clause{a:p[0].a,z:p.last().unwrap().z,words:p});}part.push(w.clone());}if !part.is_empty(){rows.push(Clause{a:part[0].a,z:part.last().unwrap().z,words:part});}rows}
fn phrase(xs:&[Word])->Option<String>{let filtered=xs.iter().filter(|w|!matches!(w.word.as_str(),"a"|"an"|"the"|"new"|"existing"|"all"|"each"|"individual"|"unique"|"their"|"then"|"also"|"and"|"records"|"record")).map(|x|x.word.clone()).collect::<Vec<_>>();if filtered.is_empty()||filtered.len()>3{return None;}let last=filtered.len()-1;let name=filtered.iter().enumerate().map(|(i,w)|if i==last{singular(w)}else{w.clone()}).collect::<Vec<_>>().join("_");identifier(&name).then_some(name)}
fn mention(c:&Clause,entities:&BTreeMap<String,Entity>)->Vec<(usize,String)>{let mut found=vec![];for i in 0..c.words.len(){for n in entities.keys(){let parts=n.split('_').collect::<Vec<_>>();if i+parts.len()>c.words.len(){continue;}if parts.iter().enumerate().all(|(j,p)|if j+1==parts.len(){singular(&c.words[i+j].word)==*p}else{c.words[i+j].word==*p})&&!found.iter().any(|(_,v)|v==n){found.push((i,n.clone()));}}}found.sort();found}
fn first_action(c:&Clause)->Option<(usize,String)>{for(i,w)in c.words.iter().enumerate(){if action(&w.word){let next=c.words.get(i+1).map(|w|w.word.as_str());if w.word=="check"{if next==Some("out"){return Some((i,"check_out".into()));}if next==Some("in"){return Some((i,"check_in".into()));}continue;}return Some((i,w.word.clone()));}}None}
fn source(c:&Clause,objective:&str)->Value{json!({"span":[c.a,c.z],"exactText":&objective[c.a..c.z]})}
fn py_string(s:&str)->String{serde_json::to_string(s).unwrap()}
fn add_file(out:&mut Vec<Value>,path:&str,s:String){out.push(json!({"path":path,"sha256":sha(&s),"source":s}));}
fn analyze(objective:&str,obligations:&Value)->Result<Option<(BTreeMap<String,Entity>,Vec<Edge>,Vec<Value>,Vec<Value>)>,String>{
 let ws=tokens(objective);if !ws.iter().any(|w|matches!(w.word.as_str(),"application"|"app"|"system"|"software"|"manager"|"tracker"|"program"|"cli"|"tool"))||!ws.iter().any(|w|durable(&w.word)){return Ok(None);}
 let cs=clauses(objective,&ws);let mut entities=BTreeMap::<String,Entity>::new();let mut used=BTreeSet::<usize>::new();let mut requirements=vec![];
 // Extract independently named objects from clauses, not a catalog of
 // domain entities. Parser source roles are retained as corroboration.
 for c in &cs{let Some((at,verb))=first_action(c)else{continue;};if !creation(&verb){continue;}
 let mut tail=&c.words[at+1..];if tail.iter().any(|w|matches!(w.word.as_str(),"application"|"app"|"system"|"software"|"manager"|"tracker"|"program"|"cli")){continue;}
 if let Some(stop)=tail.iter().position(|w|matches!(w.word.as_str(),"with"|"using"|"by"|"from"|"to"|"where"|"that"|"including"|"when"|"for")){tail=&tail[..stop];}
 let mut count=0;for part in tail.split(|w|matches!(w.word.as_str(),"and"|"or")){if let Some(n)=phrase(part){if let (Some(a),Some(z))=(part.first(),part.last()){entities.entry(n.clone()).or_insert(Entity{name:n.clone(),source:(a.a,z.z),create:verb.clone()});count+=1;}}}
 if count>0{used.insert(c.a);requirements.push(json!({"source":source(c,objective),"derived":"independent named entity registration","inferredEntityCount":count}));}}
 if entities.len()<2||entities.len()>12{return Ok(None);}
 let mut edges=vec![];
 for c in &cs{let Some((at,verb))=first_action(c)else{continue;};if !start(&verb)&&verb!="check_out"{continue;}let named=mention(c,&entities);let refs=named.iter().filter(|(i,_)|*i>at).collect::<Vec<_>>();
 let (subject,participant,preposition)=if refs.len()==2{let first=refs[0];let second=refs[1];let between=&c.words[first.0..second.0];let Some(sep)=between.iter().find(|w|matches!(w.word.as_str(),"to"|"for"|"by"|"with"|"from"|"under"))else{continue;};(first.1.clone(),second.1.clone(),sep.word.clone())}
 else if refs.len()==1{let subject=refs[0].1.clone();let alternatives=entities.keys().filter(|n|*n!=&subject).collect::<Vec<_>>();if alternatives.len()!=1{continue;}(subject,alternatives[0].clone(),"only-other-declared-role-hypothesis".into())}
 else{continue;};if subject==participant{continue;}

 if edges.iter().any(|e:&Edge|e.subject==subject&&e.participant==participant){continue;}
 edges.push(Edge{action:verb.clone(),subject,participant,source:(c.a,c.z),end:None,unique:None,due:None});used.insert(c.a);
 requirements.push(json!({"source":source(c,objective),"derived":"resource-to-participant active temporal relation","originalPreposition":preposition,"roleOrientationIsArchitectureHypothesis":true}));}
 if edges.is_empty()||edges.len()>8{return Ok(None);}
 for c in &cs{let Some((_,verb))=first_action(c)else{continue;};let named=mention(c,&entities);let candidates=edges.iter_mut().filter(|e|named.iter().any(|(_,n)|n==&e.subject)||named.is_empty()&&edges_len_hint(&requirements)==1).collect::<Vec<_>>();
 if candidates.len()!=1{continue;}let e=candidates.into_iter().next().unwrap();
 if end(&verb)||verb=="check_in"{if e.end.is_none(){e.end=Some((verb,(c.a,c.z)));used.insert(c.a);requirements.push(json!({"source":source(c,objective),"derived":"terminate existing active relation while retaining history"}));}}
 else if guard(&verb)&&c.words.iter().any(|w|matches!(w.word.as_str(),"duplicate"|"double"|"already"|"multiple"|"twice"|"concurrent"|"simultaneous")){e.unique=Some((c.a,c.z));used.insert(c.a);requirements.push(json!({"source":source(c,objective),"derived":"reject competing active relation for same resource identity"}));}
 else if query(&verb)&&c.words.iter().any(|w|temporal(&w.word)){e.due=Some((c.a,c.z));used.insert(c.a);requirements.push(json!({"source":source(c,objective),"derived":"temporal due-date relation query","deadlineRepresentationIsProposal":true}));}}
 // Do not infer uniqueness, inverse actions or deadlines merely because
 // such features are common. The original source has to mention them.
 if !edges.iter().any(|e|e.end.is_some()||e.unique.is_some()||e.due.is_some()){return Ok(None);}
 let unresolved=cs.iter().filter(|c|!used.contains(&c.a)).map(|c|source(c,objective)).collect::<Vec<_>>();
 requirements.push(json!({"sourceObligationGraphRevision":obligations["sourceStructureRevision"],"actualOriginalGraphConsulted":true,"originalPredicateAndRoleObligationsPreserved":true}));
 Ok(Some((entities,edges,requirements,unresolved)))
}
fn edges_len_hint(rows:&[Value])->usize{rows.iter().filter(|r|r["derived"]=="resource-to-participant active temporal relation").count()}
fn generate(entities:&BTreeMap<String,Entity>,edges:&[Edge])->Result<(Vec<Value>,Vec<Value>,Vec<Value>),String>{
 let mut files=vec![];let mut architecture=vec![];let mut ports=vec![];let mut ddl=String::new();
 let mut registrations=String::from("from .database import transaction\n\n");
 let mut workflows=String::from("from datetime import datetime, timezone\nfrom .database import transaction, connection\n\n");
 let mut queries=String::from("from datetime import datetime, timezone\nfrom .database import connection\n\n");
 let mut dispatch=String::from("from . import registration, workflows, queries\n\nOPERATIONS = {\n");
 let mut names=BTreeSet::new();
 for e in entities.values(){let name=&e.name;let action=format!("{}_{}",e.create,name);if !names.insert(action.clone()){return Err("E_SCOPE: original direct source CLI operation collision".into());}
 ddl.push_str(&format!("CREATE TABLE IF NOT EXISTS entity_{name} (id TEXT PRIMARY KEY NOT NULL CHECK(length(trim(id)) > 0), label TEXT NOT NULL);\n"));
 registrations.push_str(&format!("def {action}(db: str, id: str, label: str = '') -> dict:\n    if not isinstance(id, str) or not id.strip() or not isinstance(label, str):\n        raise ValueError('invalid identifier or label')\n    with transaction(db) as tx:\n        tx.execute('INSERT INTO entity_{name}(id,label) VALUES (?,?)', (id,label))\n    return {{'id': id, 'label': label}}\n\n"));
 dispatch.push_str(&format!("    '{}': registration.{action},\n",action.replace('_',"-")));
 architecture.push(json!({"name":name,"sourceEntitySpan": [e.source.0,e.source.1],"sourceTable":format!("entity_{name}"),"identityType":"nonempty unique string","identityAndLabelAreProposedArchitecture":true}));ports.push(json!({"module":"registration","symbol":action,"publicCommand":action.replace('_',"-"),"required":["id"],"optional":["label"]}));
 }
 for e in edges{let subject=&e.subject;let participant=&e.participant;let name=format!("{}_{}_{}",e.action,subject,participant);let table=format!("relation_{name}");let action=format!("{}_{}",e.action,subject);if !names.insert(action.clone()){return Err("E_SCOPE: original active relation operation identity collision".into());}
 let subj=format!("{subject}_id");let part=format!("{participant}_id");
 ddl.push_str(&format!("CREATE TABLE IF NOT EXISTS {table} (event_id INTEGER PRIMARY KEY AUTOINCREMENT, {subj} TEXT NOT NULL REFERENCES entity_{subject}(id), {part} TEXT NOT NULL REFERENCES entity_{participant}(id), opened_at TEXT NOT NULL, closed_at TEXT, due_at TEXT, CHECK(closed_at IS NULL OR closed_at >= opened_at), CHECK(due_at IS NULL OR due_at >= opened_at));\n"));
 if e.unique.is_some(){ddl.push_str(&format!("CREATE UNIQUE INDEX IF NOT EXISTS {table}_active_resource ON {table}({subj}) WHERE closed_at IS NULL;\n"));}
 let due=e.due.is_some();let due_arg=if due{", due_at: str"}else{""};let parsed_due=if due{"    due = timestamp(due_at)\n    if due < opened:\n        raise ValueError('deadline precedes activation')\n"}else{"    due = None\n"};
 workflows.push_str(&format!("def {action}(db: str, {subj}: str, {part}: str{due_arg}, opened_at: str | None = None) -> dict:\n    opened = timestamp(opened_at)\n{parsed_due}    with transaction(db) as tx:\n        cursor = tx.execute('INSERT INTO {table}({subj},{part},opened_at,due_at) VALUES (?,?,?,?)', ({subj},{part},opened,due))\n        row = tx.execute('SELECT * FROM {table} WHERE event_id=?', (cursor.lastrowid,)).fetchone()\n    return dict(row)\n\n"));
 dispatch.push_str(&format!("    '{}': workflows.{action},\n",action.replace('_',"-")));
 let mut required=vec![subj.clone(),part.clone()];if due{required.push("due_at".into());}ports.push(json!({"module":"workflows","symbol":action,"publicCommand":action.replace('_',"-"),"required":required,"optional":["opened_at"]}));
 if let Some((verb,_))=&e.end{let inverse=format!("{verb}_{subject}");if !names.insert(inverse.clone()){return Err("E_SCOPE: original relation termination operation collision".into());}
 workflows.push_str(&format!("def {inverse}(db: str, {subj}: str, closed_at: str | None = None) -> dict:\n    closed = timestamp(closed_at)\n    with transaction(db) as tx:\n        rows = tx.execute('SELECT * FROM {table} WHERE {subj}=? AND closed_at IS NULL', ({subj},)).fetchall()\n        if len(rows) != 1:\n            raise ValueError('exactly one active relation required')\n        event_id = rows[0]['event_id']\n        tx.execute('UPDATE {table} SET closed_at=? WHERE event_id=?', (closed,event_id))\n        row = tx.execute('SELECT * FROM {table} WHERE event_id=?', (event_id,)).fetchone()\n    return dict(row)\n\n"));
 dispatch.push_str(&format!("    '{}': workflows.{inverse},\n",inverse.replace('_',"-")));ports.push(json!({"module":"workflows","symbol":inverse,"publicCommand":inverse.replace('_',"-"),"required":[subj],"optional":["closed_at"]}));}
 if due{let query=format!("overdue_{subject}");if !names.insert(query.clone()){return Err("E_SCOPE: original temporal query identity collision".into());}
 queries.push_str(&format!("def {query}(db: str, as_of: str | None = None) -> list[dict]:\n    instant = timestamp(as_of)\n    with connection(db) as tx:\n        rows = tx.execute('SELECT * FROM {table} WHERE closed_at IS NULL AND due_at < ? ORDER BY due_at,event_id', (instant,)).fetchall()\n        return [dict(row) for row in rows]\n\n"));dispatch.push_str(&format!("    '{}': queries.{query},\n",query.replace('_',"-")));ports.push(json!({"module":"queries","symbol":query,"publicCommand":query.replace('_',"-"),"required":[],"optional":["as_of"]}));}
 let history=format!("history_{name}");queries.push_str(&format!("def {history}(db: str) -> list[dict]:\n    with connection(db) as tx:\n        return [dict(row) for row in tx.execute('SELECT * FROM {table} ORDER BY event_id')]\n\n"));dispatch.push_str(&format!("    '{}': queries.{history},\n",history.replace('_',"-")));ports.push(json!({"module":"queries","symbol":history,"publicCommand":history.replace('_',"-"),"required":[],"optional":[],"inferredSupportInterfaceNotOriginalRequirement":true}));
 architecture.push(json!({"originalAction":e.action,"originalActionSpan":[e.source.0,e.source.1],"sourceRelationTable":table,"resource":subject,"participant":participant,"cardinality":"many historical events; active cardinality depends on original constraint","activeUniqueConstraintSource":e.unique.map(|(a,z)|[a,z]),"terminationSource":e.end.as_ref().map(|(_, (a,z))|[*a,*z]),"temporalQuerySource":e.due.map(|(a,z)|[a,z]),"atomicSourceMutation":true,"foreignKeyIntegrity":true,"originalRoleInterpretationIsProposed":true}));
 }
 dispatch.push_str("}\n");
 let db=format!("{}\nSCHEMA = {}\n{}",include_str!("plain_goal_database_prefix.py"),py_string(&ddl),include_str!("plain_goal_database_suffix.py"));
 let date=include_str!("plain_goal_timestamp.py");
 add_file(&mut files,"control_app/__init__.py","\"\"\"Original goal lifecycle candidate source.\"\"\"\n".into());add_file(&mut files,"control_app/database.py",db);add_file(&mut files,"control_app/registration.py",registrations);add_file(&mut files,"control_app/workflows.py",format!("{workflows}\n{date}"));add_file(&mut files,"control_app/queries.py",format!("{queries}\n{date}"));add_file(&mut files,"control_app/operations.py",dispatch);add_file(&mut files,"control_app/__main__.py",include_str!("plain_goal_cli.py").into());
 add_file(&mut files,"pyproject.toml","[project]\nname = \"control-derived-lifecycle\"\nversion = \"0.1.0\"\nrequires-python = \">=3.10\"\ndependencies = []\n[project.scripts]\ncontrol-derived = \"control_app.__main__:main\"\n".into());
 add_file(&mut files,"README.md",format!("Generated candidate from original requirements. Run with installed Python: python -m control_app --database FILE COMMAND --data JSON. This is a proposed source system; owner-independent original behavior and actual execution are not yet established.\n\nPublic source interface:\n{}\n",serde_json::to_string_pretty(&ports).map_err(|e|e.to_string())?));
 Ok((files,architecture,ports))
}
pub(super) fn run(q:&Value,objective:&str,obligations:&Value,b:&mut Budget,c:&AtomicBool)->Result<Option<Value>,String>{
 if q["snapshot"]["files"].as_array().is_some_and(|x|!x.is_empty()){return Ok(None);}
 if c.load(Ordering::Acquire){return Err("E_CANCELLED: plain original source architecture".into());}
 if q["targetLanguage"].as_str().is_some_and(|l|l!="python"){return Ok(None);}
 let ws=tokens(objective);if ws.iter().any(|w|matches!(w.word.as_str(),"android"|"ios"|"java"|"kotlin"|"rust"|"typescript"|"javascript"|"web")){return Ok(None);}
 let Some((entities,edges,requirements,unresolved))=analyze(objective,obligations)?else{return Ok(None);};
 let(files,architecture,ports)=generate(&entities,&edges)?;
 let memory=q["grant"]["memoryBytes"].as_u64().unwrap_or(192<<20);
 for f in &files{if f["path"].as_str().is_some_and(|p|p.ends_with(".py"))&&!f["source"].as_str().unwrap_or("").is_empty(){super::python_syntax::module(f["source"].as_str().unwrap(),memory/8)?;}}
 let pin=digest("control.plain-goal.lifecycle-source",&json!({"objective":sha(objective),"architecture":architecture,"files":files}))?;
 let mut assessment=vec![];
 for row in &ports{assessment.push(json!({"publicSourceEntry":{"module":format!("control_app.{}",row["module"].as_str().unwrap()),"symbol":row["symbol"]},"requiredOriginalInputFields":row["required"],"optionalInputFields":row["optional"],"expectedOutcomeMustBeSuppliedIndependently":true}));}
 for e in &edges{assessment.push(json!({"originalAction":e.action,"resource":e.subject,"participant":e.participant,"independentWorkflowQualificationNeeded":["new registration identities","unknown foreign-key identities","complete valid relation opening","restart persistence","actual original requested termination semantics"],"originalGuardEvidence":e.unique,"originalTemporalEvidence":e.due,"exactExpectedBehaviorNotInferredFromGeneratedCode":true}));}
 let mut result=json!({"schema":"asterion.control.plain-original-lifecycle-source-project/1","sourceRoot":nonempty(q,"sourceRoot")?,"originalObjective":objective,"originalObligationContract":obligations,"originalSourceClausesAndDerivedRequirements":requirements,"unresolvedOriginalClauses":unresolved,"independentlyDerivedCandidateArchitecture":architecture,"sourcePublicInterfaces":ports,"generatedFiles":files,"targetLanguage":"python","frozenCandidateDigest":pin,"actualSourceSyntaxParsed":true,"domainSpecificGeneratorUsed":false,"generalRelationalLifecycleArchitectureFamilyUsed":true,"actualOriginalSemanticComprehensionEstablished":false,"actualHostCompilationEstablished":false,"actualWholeOriginalObjectiveFulfillmentEstablished":false,"productionActivationAuthorized":false,"externalEffectsAuthorized":false,"publicationAuthorized":false,"state":"native-plain-original-goal-ordinary-source-candidate-unverified"});
 result["nativeDerivedIndependentAssessmentRequests"]=json!(assessment);result["receipt"]=b.receipt();Ok(Some(result))
}
