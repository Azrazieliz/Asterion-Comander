//! Explicit developer linguistic annotations grounded in pinned owner sources.
//! They acquire a bootstrap, not world facts or unrestricted language competence.
use super::*;
use std::sync::OnceLock;
const OWNER:&str=include_str!("../../../../../docs/control-native-intelligence/OWNER_REQUIREMENTS.md");
const DESIGN:&str=include_str!("../../../../../docs/control-native-intelligence/DESIGN_CLARIFICATIONS.md");
const OWNER_SHA:&str="1b42141701c5a743718dcf22e13f5e618595bedbb391df0ece01e8b6c55b02f6";
const DESIGN_SHA:&str="b06117c50163ca65fcb9948f7e79817e4698ebbc183a6556b4797c48667e75ff";
static MODEL:OnceLock<Value>=OnceLock::new();
fn row(id:&str,lang:&str,act:&str,subject:(&str,&str),verb:(&str,&str),object:(&str,&str),kind:&str,partition:&str)->Value{
    let variable=kind=="object-query";let imperative=kind=="goal";
    let parts:Vec<(&str,&str)>=match(lang,kind){
        ("en","object-query")=>vec![("","What does "),("subject",subject.0),(""," "),("verb",verb.0),("","?")],
        ("fr","object-query")=>vec![("","Quels objets "),("verb",verb.0),(""," "),("subject",subject.0),(""," ?")],
        ("en","query")=>vec![("","Does "),("subject",subject.0),(""," "),("verb",verb.0),(""," "),("object",object.0),("","?")],
        ("fr","query")=>vec![("","Est-ce que "),("subject",subject.0),(""," "),("verb",verb.0),(""," "),("object",object.0),(""," ?")],
        (_,"goal")=>vec![("verb",verb.0),(""," "),("object",object.0),("",".")],
        ("en","negative")=>vec![("subject",subject.0),(""," does not "),("verb",verb.0),(""," "),("object",object.0),("",".")],
        ("fr","negative")=>vec![("subject",subject.0),("",if verb.0.starts_with('u'){" n'"}else{" ne "}),("verb",verb.0),(""," pas "),("object",object.0),("",".")],
        _=>vec![("subject",subject.0),(""," "),("verb",verb.0),(""," "),("object",object.0),("",".")],
    };
    let mut literal=String::new();let mut ranges=BTreeMap::new();
    for(key,value)in parts{let start=literal.chars().count();literal.push_str(value);if !key.is_empty(){ranges.insert(key,(start,literal.chars().count()));}}
    let ef=json!({"language":lang});let f=json!({"language":lang,"construction":kind,"onset":if verb.0.to_lowercase().starts_with(['a','e','i','o','u']){"vowel"}else{"consonant"}});let mut nodes=Vec::new();let mut children=Vec::new();
    for(role,lexical)in[("subject",subject),("object",object)]{if let Some((a,z))=ranges.get(role){
        nodes.push(json!({"id":role,"category":"entity","features":ef,"children":[],"lexeme":format!("{lang}:entity:{}",lexical.1),"lemma":lexical.0,"language":lang,"lexicalFeatures":ef,"lexicalSpan":[a,z],"spans":[[a,z]],"meaning":lexical.1,"lexicalMeaning":lexical.1}));children.push(json!({"role":role,"id":role}));}}
    let arguments=vec![json!(if imperative{"control"}else{subject.1}),if variable{json!({"var":"object"})}else{json!(object.1)}];
    let meaning=json!({"act":act,"atoms":[{"predicate":verb.1,"arguments":arguments,"negative":kind=="negative"}]});
    let(a,z)=ranges["verb"];let mut alignment=json!({"/atoms/0/predicate":"$lexical"});
    if !imperative{alignment["/atoms/0/arguments/0"]=json!("subject");}if !variable{alignment["/atoms/0/arguments/1"]=json!("object");}
    nodes.push(json!({"id":"utterance","category":"utterance","features":f,"children":children,"lexeme":format!("{lang}:predicate:{}",verb.1),"lemma":verb.1,"language":lang,"lexicalFeatures":f,"lexicalSpan":[a,z],"spans":[[0,literal.chars().count()]],"meaning":meaning,"lexicalMeaning":verb.1,"semanticAlignment":alignment}));
    let source=if partition=="fit"{format!("control-linguistic-bootstrap:{lang}:developer-annotations/1")}else{format!("control-linguistic-bootstrap:{id}:withheld-composition/1")};
    let roots=if partition=="fit"{json!([OWNER_SHA,DESIGN_SHA])}else{json!([asterion_store::persistence::hash(format!("{id}:{literal}:{meaning}").as_bytes())])};
    json!({"id":id,"sourceWork":source,"sourceRoots":roots,"partition":partition,"language":lang,"text":literal,"events":[],"tree":{"root":"utterance","nodes":nodes},"annotationAuthority":"external-development-session: explicit semantic bootstrap annotation","surfaceProvenance":if lang=="fr"{"developer-authored-French-translation-or-linguistic-example"}else{"developer-authored-linguistic-example-grounded-in-owner-project-vocabulary"}})
}
fn observations()->Result<Vec<Value>,String>{
    if asterion_store::persistence::hash(OWNER.as_bytes())!=OWNER_SHA||asterion_store::persistence::hash(DESIGN.as_bytes())!=DESIGN_SHA{return Err("E_LANGUAGE_EVIDENCE: bootstrap owner source changed; re-anchor annotations".into());}
    let mut rows=Vec::new();
    for(id,subject,object,quote)in[
        ("original-control-authority",("Control","control"),("personal and task cognition","personal-task-cognition"),"Control owns personal and task cognition."),
        ("original-nexus-authority",("Nexus","nexus"),("media/storage/provider operations and the shared Library","media-storage-library"),"Nexus owns media/storage/provider operations and the shared Library")]{
        let at=OWNER.find(quote).ok_or("E_LANGUAGE_EVIDENCE: owner quote missing")?;
        let mut r=row(id,"en","assert",subject,("owns","own"),object,"assert","fit");r["sourceWork"]=json!("Azrazieliz/Asterion-Comander:OWNER_REQUIREMENTS.md@12a39f23599886aac90057ddeb67ca71d9558f3d");r["sourceRoots"]=json!([OWNER_SHA]);r["exactOriginalExcerpt"]=json!(quote);r["sourceScalarSpan"]=json!([OWNER[..at].chars().count(),OWNER[..at].chars().count()+quote.chars().count()]);r["surfaceProvenance"]=json!(if r["text"]==quote{"exact-original-excerpt"}else{"exact-original-clause-with-developer-added-terminal-period"});rows.push(r);
    }
    let nouns=[("Control","control"),("Nexus","nexus"),("Astra","astra"),("Elysium","elysium"),("Knowledge","knowledge"),("Executables","executables"),("memory","memory"),("source","source")];
    let verbs=[("use","uses","use","utilise"),("read","reads","read","lit"),("store","stores","store","conserve"),("preserve","preserves","preserve","préserve")];
    for lang in ["en","fr"]{for(i,(meaning,assertion,base,french))in verbs.iter().enumerate(){
        let subject=nouns[i];let object=nouns[i+4];let normal=if lang=="en"{*assertion}else{*french};let plain=if lang=="en"{*base}else{*french};
        for(kind,act,surface)in[("assert","assert",normal),("query","query",plain),("object-query","query",plain),("negative","assert",plain)]{rows.push(row(&format!("bootstrap-{lang}-{i}-{kind}"),lang,act,subject,(surface,meaning),object,kind,"fit"));}
        let capitalized=plain.chars().next().unwrap().to_uppercase().collect::<String>()+&plain[plain.chars().next().unwrap().len_utf8()..];rows.push(row(&format!("bootstrap-{lang}-{i}-goal"),lang,"goal",subject,(&capitalized,meaning),object,"goal","fit"));
    }}
    rows.push(row("selection-en-unseen","en","assert",("Nexus","nexus"),("uses","use"),("source","source"),"assert","selection"));
    rows.push(row("selection-fr-unseen","fr","assert",("Control","control"),("préserve","preserve"),("Executables","executables"),"assert","selection"));Ok(rows)
}
fn acquisition_request()->Result<Value,String>{Ok(json!({"observations":observations()?,"policy":{"maximumObservations":256,"minimumFitWorks":2,"minimumSelectionWorks":1,"maximumRules":512,"maximumLexemes":512,"costScale":1000,"minimumSelectionExactFraction":1.,"grammarLimits":{"maximumNodes":512,"maximumStatesPerNode":1024,"maximumCombinations":1000000,"maximumSegments":8,"maximumTextBytes":65536}},"limits":{"work":20000000,"read_bytes":67108864,"output_bytes":33554432,"memory_bytes":268435456,"depth":128,"branches":1000000},"parseGrant":{"work":200000,"memoryBytes":134217728}}))}
pub(super) fn model(cancel:&AtomicBool)->Result<Value,String>{
    if let Some(model)=MODEL.get(){return Ok(model.clone());}let acquired=super::acquire(&acquisition_request()?,cancel)?;let model=acquired["model"].clone();let _=MODEL.set(model.clone());Ok(model)
}
pub(super) fn bootstrap(request:&Value,cancel:&AtomicBool)->Result<Value,String>{
    let mut result=json!({"state":"acquired-bootstrap","model":model(cancel)?,"sourceRevision":"12a39f23599886aac90057ddeb67ca71d9558f3d","originalSources":[{"path":"docs/control-native-intelligence/OWNER_REQUIREMENTS.md","sha256":OWNER_SHA},{"path":"docs/control-native-intelligence/DESIGN_CLARIFICATIONS.md","sha256":DESIGN_SHA}],"annotationProducer":"external development session","FrenchSource":"developer translations and linguistic examples, not original French owner prose","scope":"initial acquired project vocabulary, assertions, questions, object variables, negation and goals; further syntax and vocabulary require evidence","generalLanguageQualified":false,"worldFactsAsserted":false,"independentBroadQualification":false});
    if request["includeObservations"]==true{result["observations"]=json!(observations()?);}Ok(result)
}
