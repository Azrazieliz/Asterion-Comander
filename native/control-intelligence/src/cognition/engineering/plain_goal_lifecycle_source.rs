//! Translate ordinary product objectives into a source-owned relational
//! architecture. Original words identify entities and actions; generalized
//! ownership, event, unique-active-edge and temporal semantics derive ordinary
//! application-specific SQLite DDL and Python function bodies. No preexisting
//! entity/operation engine is embedded in the resulting project.
use super::{digest,nonempty,transfer_learning::Budget};
use serde_json::{json,Value};
use std::{collections::{BTreeMap,BTreeSet},sync::atomic::{AtomicBool,Ordering}};
use super::natural_requirement_frames::{self as frames,Word,Clause,singular,tokens};
#[path="plain_lifecycle_scenarios.rs"] mod scenario_derivation;
#[path="plain_lifecycle_android_source.rs"] mod android_source;
#[derive(Clone)]struct Entity{name:String,source:(usize,usize),create:String,concepts:BTreeSet<String>}
#[derive(Clone)]struct Edge{action:String,subject:String,participant:String,source:(usize,usize),end:Option<(String,(usize,usize))>,unique:Option<(usize,usize)>,due:Option<(usize,usize)>}
fn sha(s:&str)->String{asterion_store::persistence::hash(s.as_bytes())}
fn creation(w:&str)->bool{matches!(w,"register"|"create"|"add"|"enroll"|"record"|"define"|"registration"|"log"|"track"|"catalog")}
fn start(w:&str)->bool{matches!(w,"assign"|"allocate"|"reserve"|"checkout"|"check"|"lend"|"loan"|"borrow"|"issue"|"rent"|"attach"|"associate"|"link"|"book"|"claim"|"acquire")}
fn end(w:&str)->bool{matches!(w,"return"|"returns"|"release"|"unassign"|"deallocate"|"cancel"|"detach"|"unlink"|"revoke"|"close"|"checkin"|"check"|"relinquish")}
fn guard(w:&str)->bool{matches!(w,"reject"|"rejection"|"prevent"|"prevention"|"disallow"|"forbid"|"avoid"|"never"|"ensure"|"require")}
fn query(w:&str)->bool{matches!(w,"show"|"list"|"display"|"view"|"report"|"find"|"summarize"|"overview"|"search"|"provide")}
fn durable(w:&str)->bool{matches!(w,"persist"|"persistent"|"persistence"|"save"|"durable"|"restart"|"reopen"|"database"|"store"|"retain")}
fn temporal(w:&str)->bool{matches!(w,"overdue"|"expired"|"expiration"|"deadline"|"due")}
fn action(w:&str)->bool{creation(w)||start(w)||end(w)||guard(w)||query(w)||durable(w)}
fn identifier(s:&str)->bool{!s.is_empty()&&s.len()<=48&&s.bytes().next().is_some_and(|b|b.is_ascii_alphabetic())&&s.bytes().all(|b|b.is_ascii_alphanumeric()||b==b'_')&&!matches!(s,"class"|"def"|"async"|"await"|"if"|"else"|"return"|"from"|"import"|"while"|"for"|"with"|"as"|"None"|"True"|"False"|"raise"|"try"|"except"|"in"|"is"|"and"|"or"|"not"|"pass"|"continue"|"break"|"global"|"nonlocal"|"del"|"lambda"|"assert"|"yield")}
fn phrase(xs:&[Word])->Option<String>{let filtered=xs.iter().filter(|w|!matches!(w.word.as_str(),"a"|"an"|"the"|"new"|"existing"|"all"|"each"|"individual"|"unique"|"their"|"then"|"also"|"and"|"records"|"record")).map(|x|x.word.clone()).collect::<Vec<_>>();if filtered.is_empty()||filtered.len()>3{return None;}let last=filtered.len()-1;let name=filtered.iter().enumerate().map(|(i,w)|if i==last{singular(w)}else{w.clone()}).collect::<Vec<_>>().join("_");identifier(&name).then_some(name)}
fn mention(c:&Clause,entities:&BTreeMap<String,Entity>)->Vec<(usize,String)>{let mut found=vec![];for i in 0..c.words.len(){for n in entities.keys(){let parts=n.split('_').collect::<Vec<_>>();if i+parts.len()>c.words.len(){continue;}if parts.iter().enumerate().all(|(j,p)|if j+1==parts.len(){singular(&c.words[i+j].word)==*p}else{c.words[i+j].word==*p})&&!found.iter().any(|(_,v)|v==n){found.push((i,n.clone()));}}}found.sort();found}
fn canonical_event(w:&str)->Option<String>{let s=singular(w);let mut options=vec![s.clone()];if let Some(base)=s.strip_suffix("ation"){options.push(format!("{base}ate"));options.push(format!("{base}e"));}if let Some(base)=s.strip_suffix("ing"){options.push(base.into());options.push(format!("{base}e"));}if let Some(base)=s.strip_suffix("ment"){options.push(base.into());}let matches=options.into_iter().filter(|x|start(x)||end(x)).collect::<BTreeSet<_>>();if matches.len()==1{matches.into_iter().next()}else{None}}
fn first_action(c:&Clause)->Option<(usize,String)>{for(i,w)in c.words.iter().enumerate(){if action(&w.word){
 let next=c.words.get(i+1).map(|w|w.word.as_str());if w.word=="check"{if next==Some("out"){return Some((i,"check_out".into()));}if next==Some("in"){return Some((i,"check_in".into()));}continue;}
 // A light verb introducing an action nominal describes an event,
 // not another registered object. This applies to any admitted event
 // family and preserves the exact original lexical spans.
 if matches!(w.word.as_str(),"record"|"log"|"track"|"catalog"){let at=(i+1..c.words.len()).find(|j|!matches!(c.words[*j].word.as_str(),"the"|"a"|"an"|"all"|"each"));if let Some(at)=at{let nominal=&c.words[at].word;if nominal=="check"{if c.words.get(at+1).is_some_and(|x|x.word=="in"){return Some((at,"check_in".into()));}if c.words.get(at+1).is_some_and(|x|x.word=="out"){return Some((at,"check_out".into()));}}if let Some(v)=canonical_event(nominal){return Some((at,v));}}}
 return Some((i,w.word.clone()));}}None}

fn source(c:&Clause,objective:&str)->Value{json!({"span":[c.a,c.z],"exactText":&objective[c.a..c.z]})}
fn py_string(s:&str)->String{serde_json::to_string(s).unwrap()}
fn add_file(out:&mut Vec<Value>,path:&str,s:String){out.push(json!({"path":path,"sha256":sha(&s),"source":s}));}
fn analyze(objective:&str,obligations:&Value)->Result<Option<(BTreeMap<String,Entity>,Vec<Edge>,Vec<Value>,Vec<Value>)>,String>{
 let ws=tokens(objective);if !ws.iter().any(|w|matches!(w.word.as_str(),"application"|"app"|"system"|"software"|"manager"|"tracker"|"program"|"cli"|"tool"))||!ws.iter().any(|w|durable(&w.word)){return Ok(None);}
 let cs=frames::segment(objective,&ws,obligations,action);let mut entities=BTreeMap::<String,Entity>::new();let mut used=BTreeSet::<usize>::new();let mut requirements=vec![];
 // Extract independently named objects from clauses, not a catalog of
 // domain entities. Parser source roles are retained as corroboration.
 for c in &cs{let Some((at,verb))=first_action(c)else{continue;};if !creation(&verb){continue;}
 let mut tail=&c.words[at+1..];if tail.iter().any(|w|matches!(w.word.as_str(),"application"|"app"|"system"|"software"|"manager"|"tracker"|"program"|"cli")){continue;}
 if let Some(stop)=tail.iter().position(|w|matches!(w.word.as_str(),"with"|"using"|"by"|"from"|"to"|"where"|"that"|"including"|"when"|"for")){tail=&tail[..stop];}
 let mut count=0;for part in frames::nominal_groups(objective,tail){if let Some(n)=phrase(part){if let (Some(a),Some(z))=(part.first(),part.last()){entities.entry(n.clone()).or_insert(Entity{name:n.clone(),source:(a.a,z.z),create:verb.clone(),concepts:frames::role_profile(obligations,a.a,z.z)});count+=1;}}}
 if count>0{used.insert(c.a);requirements.push(json!({"source":source(c,objective),"derived":"independent named entity registration","inferredEntityCount":count,"originalActorPrefix":if at>0{Some(json!({"span":[c.words[0].a,c.words[at-1].z],"sourceText":&objective[c.words[0].a..c.words[at-1].z],"learnedRoleEvidence":frames::evidence(obligations,c.words[0].a,c.words[at-1].z).raw}))}else{None}}));}}
 if entities.len()<2||entities.len()>12{return Ok(None);}
 let mut edges=vec![];let profiles=entities.iter().map(|(k,e)|(k.clone(),(e.source,e.concepts.clone()))).collect::<BTreeMap<_,_>>();
 for c in &cs{let Some((at,verb))=first_action(c)else{continue;};if !start(&verb)&&verb!="check_out"{continue;}let mut tail=&c.words[at+1..];while tail.first().is_some_and(|w|matches!(w.word.as_str(),"out"|"in")){tail=&tail[1..];}let separator=tail.iter().position(|w|matches!(w.word.as_str(),"to"|"for"|"by"|"with"|"from"|"under"));let primary=&tail[..separator.unwrap_or(tail.len())];
 let Some((subject,subject_evidence))=frames::resolve(primary,obligations,&profiles)else{continue;};
 let (participant,preposition,participant_evidence)=if let Some(j)=separator{let Some((p,evidence))=frames::resolve(&tail[j+1..],obligations,&profiles)else{continue;};(p,tail[j].word.clone(),evidence)}
 else{let choices=entities.values().filter(|e|e.name!=subject).collect::<Vec<_>>();let selected=if choices.len()==1{Some(choices[0])}else{let agent_roles=choices.iter().filter(|e|e.concepts.iter().any(|k|matches!(k.as_str(),"n.PERSON"|"n.GROUP"))).copied().collect::<Vec<_>>();if agent_roles.len()==1{Some(agent_roles[0])}else{None}};let Some(other)=selected else{continue;};
 (other.name.clone(),"inferred-companion-role".into(),json!({"basis":"unique complementary declared role hypothesis","originalEntitySpan":[other.source.0,other.source.1],"originalLearnedConcepts":other.concepts,"participantNotExplicitlyNamedInActionClause":true,"mustBeIndependentlyAssessed":true}))};if subject==participant{continue;}

 if edges.iter().any(|e:&Edge|e.subject==subject&&e.participant==participant){continue;}
 edges.push(Edge{action:verb.clone(),subject,participant,source:(c.a,c.z),end:None,unique:None,due:None});used.insert(c.a);
 requirements.push(json!({"source":source(c,objective),"derived":"resource-to-participant active temporal relation","originalPreposition":preposition,"resourceRoleEvidence":subject_evidence,"participantRoleEvidence":participant_evidence,"roleOrientationIsArchitectureHypothesis":true}));}
 if edges.is_empty()||edges.len()>8{return Ok(None);}
 for c in &cs{let Some((_,verb))=first_action(c)else{continue;};let mut named=mention(c,&entities);if named.is_empty(){if let Some((n,_))=frames::resolve(&c.words,obligations,&profiles){named.push((0,n));}}let candidates=edges.iter_mut().filter(|e|named.iter().any(|(_,n)|n==&e.subject)||edges_len_hint(&requirements)==1).collect::<Vec<_>>();
 if candidates.len()!=1{continue;}let e=candidates.into_iter().next().unwrap();
 if end(&verb)||verb=="check_in"{if e.end.is_none(){e.end=Some((verb,(c.a,c.z)));used.insert(c.a);requirements.push(json!({"source":source(c,objective),"derived":"terminate existing active relation while retaining history"}));}}
 else if guard(&verb)&&c.words.iter().any(|w|matches!(w.word.as_str(),"duplicate"|"double"|"already"|"multiple"|"twice"|"concurrent"|"simultaneous")){e.unique=Some((c.a,c.z));used.insert(c.a);requirements.push(json!({"source":source(c,objective),"derived":"reject competing active relation for same resource identity"}));}
 else if query(&verb)&&c.words.iter().any(|w|temporal(&w.word)){e.due=Some((c.a,c.z));used.insert(c.a);requirements.push(json!({"source":source(c,objective),"derived":"temporal due-date relation query","deadlineRepresentationIsProposal":true}));}}
 // Do not infer uniqueness, inverse actions or deadlines merely because
 // such features are common. The original source has to mention them.
 if !edges.iter().any(|e|e.end.is_some()||e.unique.is_some()||e.due.is_some()){return Ok(None);}
 for c in &cs{if c.words.iter().any(|w|durable(&w.word))&&c.words.iter().any(|w|matches!(w.word.as_str(),"persist"|"save"|"store"|"retain"|"restart"|"reopen"|"durable")){used.insert(c.a);requirements.push(json!({"source":source(c,objective),"derived":"durable state and event history","actualRestartBehaviorRequiresIndependentExecution":true}));}
 if c.words.iter().any(|w|matches!(w.word.as_str(),"cli"|"interface"|"command"|"errors")){requirements.push(json!({"source":source(c,objective),"derived":"explicit original interaction/error presentation requirement","candidateInterfaceAndErrorHandlingRemainUnqualified":true}));}}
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
 registrations.push_str(&format!("def {action}(db: str, id: str, label: str = '') -> dict:\n    if not isinstance(id, str) or not id.strip() or not isinstance(label, str):\n        raise ValueError('invalid identifier or label')\n    with transaction(db) as tx:\n        if tx.execute('SELECT 1 FROM entity_{name} WHERE id=?', (id,)).fetchone() is not None:\n            raise ValueError('{name} identifier already registered')\n        tx.execute('INSERT INTO entity_{name}(id,label) VALUES (?,?)', (id,label))\n    return {{'id': id, 'label': label}}\n\n"));
 dispatch.push_str(&format!("    '{}': registration.{action},\n",action.replace('_',"-")));
 architecture.push(json!({"name":name,"sourceEntitySpan": [e.source.0,e.source.1],"originalLearnedEntityConcepts":e.concepts,"sourceTable":format!("entity_{name}"),"identityType":"nonempty unique string","identityAndLabelAreProposedArchitecture":true}));ports.push(json!({"module":"registration","symbol":action,"publicCommand":action.replace('_',"-"),"required":["id"],"optional":["label"]}));
 }
 for e in edges{let subject=&e.subject;let participant=&e.participant;let name=format!("{}_{}_{}",e.action,subject,participant);let table=format!("relation_{name}");let action=format!("{}_{}",e.action,subject);if !names.insert(action.clone()){return Err("E_SCOPE: original active relation operation identity collision".into());}
 let subj=format!("{subject}_id");let part=format!("{participant}_id");
 ddl.push_str(&format!("CREATE TABLE IF NOT EXISTS {table} (event_id INTEGER PRIMARY KEY AUTOINCREMENT, {subj} TEXT NOT NULL REFERENCES entity_{subject}(id), {part} TEXT NOT NULL REFERENCES entity_{participant}(id), opened_at TEXT NOT NULL, closed_at TEXT, due_at TEXT, CHECK(closed_at IS NULL OR closed_at >= opened_at), CHECK(due_at IS NULL OR due_at >= opened_at));\n"));
 if e.unique.is_some(){ddl.push_str(&format!("CREATE UNIQUE INDEX IF NOT EXISTS {table}_active_resource ON {table}({subj}) WHERE closed_at IS NULL;\n"));}
 let due=e.due.is_some();let due_arg=if due{", due_at: str"}else{""};let parsed_due=if due{"    due = timestamp(due_at)\n    if due < opened:\n        raise ValueError('deadline precedes activation')\n"}else{"    due = None\n"};let uniqueness=if e.unique.is_some(){format!("        if tx.execute('SELECT 1 FROM {table} WHERE {subj}=? AND closed_at IS NULL', ({subj},)).fetchone() is not None:\n            raise ValueError('{subject} already has an active relation')\n")}else{String::new()};
 workflows.push_str(&format!("def {action}(db: str, {subj}: str, {part}: str{due_arg}, opened_at: str | None = None) -> dict:\n    opened = timestamp(opened_at)\n{parsed_due}    with transaction(db) as tx:\n        if tx.execute('SELECT 1 FROM entity_{subject} WHERE id=?', ({subj},)).fetchone() is None:\n            raise ValueError('unknown {subject} identifier')\n        if tx.execute('SELECT 1 FROM entity_{participant} WHERE id=?', ({part},)).fetchone() is None:\n            raise ValueError('unknown {participant} identifier')\n{uniqueness}        cursor = tx.execute('INSERT INTO {table}({subj},{part},opened_at,due_at) VALUES (?,?,?,?)', ({subj},{part},opened,due))\n        row = tx.execute('SELECT * FROM {table} WHERE event_id=?', (cursor.lastrowid,)).fetchone()\n    return dict(row)\n\n"));
 dispatch.push_str(&format!("    '{}': workflows.{action},\n",action.replace('_',"-")));
 let mut required=vec![subj.clone(),part.clone()];if due{required.push("due_at".into());}ports.push(json!({"module":"workflows","symbol":action,"publicCommand":action.replace('_',"-"),"required":required,"optional":["opened_at"]}));
 if let Some((verb,_))=&e.end{let inverse=format!("{verb}_{subject}");if !names.insert(inverse.clone()){return Err("E_SCOPE: original relation termination operation collision".into());}
 workflows.push_str(&format!("def {inverse}(db: str, {subj}: str, closed_at: str | None = None) -> dict:\n    closed = timestamp(closed_at)\n    with transaction(db) as tx:\n        rows = tx.execute('SELECT * FROM {table} WHERE {subj}=? AND closed_at IS NULL', ({subj},)).fetchall()\n        if len(rows) != 1:\n            raise ValueError('exactly one active {subject} relation required')\n        event_id = rows[0]['event_id']\n        tx.execute('UPDATE {table} SET closed_at=? WHERE event_id=?', (closed,event_id))\n        row = tx.execute('SELECT * FROM {table} WHERE event_id=?', (event_id,)).fetchone()\n    return dict(row)\n\n"));
 dispatch.push_str(&format!("    '{}': workflows.{inverse},\n",inverse.replace('_',"-")));ports.push(json!({"module":"workflows","symbol":inverse,"publicCommand":inverse.replace('_',"-"),"required":[subj],"optional":["closed_at"]}));}
 if due{let query=format!("overdue_{subject}");if !names.insert(query.clone()){return Err("E_SCOPE: original temporal query identity collision".into());}
 queries.push_str(&format!("def {query}(db: str, as_of: str | None = None) -> list[dict]:\n    instant = timestamp(as_of)\n    with connection(db) as tx:\n        rows = tx.execute('SELECT r.*, a.label AS {subject}_label, b.label AS {participant}_label FROM {table} r JOIN entity_{subject} a ON a.id=r.{subj} JOIN entity_{participant} b ON b.id=r.{part} WHERE r.closed_at IS NULL AND r.due_at < ? ORDER BY r.due_at,r.event_id', (instant,)).fetchall()\n        return [dict(row) for row in rows]\n\n"));dispatch.push_str(&format!("    '{}': queries.{query},\n",query.replace('_',"-")));ports.push(json!({"module":"queries","symbol":query,"publicCommand":query.replace('_',"-"),"required":[],"optional":["as_of"]}));}
 let history=format!("history_{name}");queries.push_str(&format!("def {history}(db: str) -> list[dict]:\n    with connection(db) as tx:\n        return [dict(row) for row in tx.execute('SELECT r.*, a.label AS {subject}_label, b.label AS {participant}_label FROM {table} r JOIN entity_{subject} a ON a.id=r.{subj} JOIN entity_{participant} b ON b.id=r.{part} ORDER BY r.event_id')]\n\n"));dispatch.push_str(&format!("    '{}': queries.{history},\n",history.replace('_',"-")));ports.push(json!({"module":"queries","symbol":history,"publicCommand":history.replace('_',"-"),"required":[],"optional":[],"inferredSupportInterfaceNotOriginalRequirement":true}));
 architecture.push(json!({"originalAction":e.action,"originalActionSpan":[e.source.0,e.source.1],"sourceRelationTable":table,"resource":subject,"participant":participant,"cardinality":"many historical events; active cardinality depends on original constraint","activeUniqueConstraintSource":e.unique.map(|(a,z)|[a,z]),"terminationSource":e.end.as_ref().map(|(_, (a,z))|[*a,*z]),"temporalQuerySource":e.due.map(|(a,z)|[a,z]),"atomicSourceMutation":true,"foreignKeyIntegrity":true,"originalRoleInterpretationIsProposed":true}));
 }
 dispatch.push_str("}\n");
 let db=format!("{}\nSCHEMA = {}\n{}",include_str!("plain_goal_database_prefix.py"),py_string(&ddl),include_str!("plain_goal_database_suffix.py"));
 let date=include_str!("plain_goal_timestamp.py");
 add_file(&mut files,"control_app/__init__.py","\"\"\"Original goal lifecycle candidate source.\"\"\"\n".into());add_file(&mut files,"control_app/database.py",db);add_file(&mut files,"control_app/registration.py",registrations);add_file(&mut files,"control_app/workflows.py",format!("{workflows}\n{date}"));add_file(&mut files,"control_app/queries.py",format!("{queries}\n{date}"));add_file(&mut files,"control_app/operations.py",dispatch);add_file(&mut files,"control_app/__main__.py",include_str!("plain_goal_cli.py").into());
 add_file(&mut files,"pyproject.toml","[project]\nname = \"control-derived-lifecycle\"\nversion = \"0.1.0\"\nrequires-python = \">=3.10\"\ndependencies = []\n[project.scripts]\ncontrol-derived = \"control_app.__main__:main\"\n".into());
 add_file(&mut files,"README.md",format!("Generated candidate from original requirements. Run with installed Python: python -m control_app --database FILE COMMAND --help for named operation-specific arguments; --data JSON is also supported. This is a proposed source system; owner-independent original behavior and actual execution are not yet established.\n\nPublic source interface:\n{}\n",serde_json::to_string_pretty(&ports).map_err(|e|e.to_string())?));
 Ok((files,architecture,ports))
}
pub(super) fn run(q:&Value,objective:&str,obligations:&Value,b:&mut Budget,c:&AtomicBool)->Result<Option<Value>,String>{
 if q["snapshot"]["files"].as_array().is_some_and(|x|!x.is_empty()){return Ok(None);}
 if c.load(Ordering::Acquire){return Err("E_CANCELLED: plain original source architecture".into());}
 let ws=tokens(objective);let android=q["targetPlatform"]=="android"||q["platform"]=="android"||matches!(q["targetLanguage"].as_str(),Some("android"|"android-java"))||ws.iter().any(|w|w.word=="android");
 if android{if q["targetLanguage"].as_str().is_some_and(|l|!matches!(l,"android"|"android-java"|"java"))||ws.iter().any(|w|w.word=="kotlin"){return Ok(None);}}
 else{if q["targetLanguage"].as_str().is_some_and(|l|l!="python")||ws.iter().any(|w|matches!(w.word.as_str(),"ios"|"java"|"kotlin"|"rust"|"typescript"|"javascript"|"web")){return Ok(None);}}
 let Some((entities,edges,requirements,unresolved))=analyze(objective,obligations)?else{return Ok(None);};
 if android{return android_source::generate(q,objective,obligations,&entities,&edges,&requirements,&unresolved,c).map(Some);}
 let(mut files,architecture,ports)=generate(&entities,&edges)?;
 let scenarios=scenario_derivation::derive(objective,&entities,&edges);
 add_file(&mut files,"control_app/derived_scenarios.json",serde_json::to_string_pretty(&scenarios).map_err(|e|e.to_string())?);
 add_file(&mut files,"control_app/self_assessment.py",include_str!("plain_lifecycle_scenario_runner.py").into());
 let memory=q["grant"]["memoryBytes"].as_u64().unwrap_or(192<<20);
 for f in &files{if f["path"].as_str().is_some_and(|p|p.ends_with(".py"))&&!f["source"].as_str().unwrap_or("").is_empty(){super::python_syntax::module(f["source"].as_str().unwrap(),memory/8)?;}}
 let pin=digest("control.plain-goal.lifecycle-source",&json!({"objective":sha(objective),"architecture":architecture,"files":files}))?;
 let mut assessment=vec![];
 for row in &ports{assessment.push(json!({"publicSourceEntry":{"module":format!("control_app.{}",row["module"].as_str().unwrap()),"symbol":row["symbol"]},"requiredOriginalInputFields":row["required"],"optionalInputFields":row["optional"],"expectedOutcomeMustBeSuppliedIndependently":true}));}
 for e in &edges{assessment.push(json!({"originalAction":e.action,"resource":e.subject,"participant":e.participant,"independentWorkflowQualificationNeeded":["new registration identities","unknown foreign-key identities","complete valid relation opening","restart persistence","actual original requested termination semantics"],"originalGuardEvidence":e.unique,"originalTemporalEvidence":e.due,"exactExpectedBehaviorNotInferredFromGeneratedCode":true}));}
 let mut result=json!({"schema":"asterion.control.plain-original-lifecycle-source-project/1","sourceRoot":nonempty(q,"sourceRoot")?,"originalObjective":objective,"originalObligationContract":obligations,"originalSourceClausesAndDerivedRequirements":requirements,"unresolvedOriginalClauses":unresolved,"independentlyDerivedCandidateArchitecture":architecture,"sourcePublicInterfaces":ports,"generatedFiles":files,"targetLanguage":"python","frozenCandidateDigest":pin,"actualSourceSyntaxParsed":true,"domainSpecificGeneratorUsed":false,"generalRelationalLifecycleArchitectureFamilyUsed":true,"actualOriginalSemanticComprehensionEstablished":false,"actualHostCompilationEstablished":false,"actualWholeOriginalObjectiveFulfillmentEstablished":false,"productionActivationAuthorized":false,"externalEffectsAuthorized":false,"publicationAuthorized":false,"state":"native-plain-original-goal-ordinary-source-candidate-unverified"});
 result["nativeDerivedIndependentAssessmentRequests"]=json!(assessment);result["sourceDerivedExecutableSelfAssessment"]=scenarios;result["candidateSelfAssessmentPublicModule"]=json!("control_app.self_assessment");result["receipt"]=b.receipt();Ok(Some(result))
}
