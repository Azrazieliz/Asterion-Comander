//! Incremental inverse chart over acquired WP09 synchronous productions.
//! Every agenda cursor and ambiguity survives a physical resource suspension.
//! The initial inverse profile supports continuous yields; discontinuous WP09
//! rules remain available to generation and are explicitly reported here.
use super::*;
use std::collections::{BTreeSet, VecDeque};

#[derive(Clone, Debug, Serialize, Deserialize)]
struct Item {
    rule: usize,
    origin: usize,
    position: usize,
    dot: usize,
    bindings: Features,
    children: BTreeMap<String, usize>,
    lexeme: Option<String>,
    form: Option<String>,
    lexical_meaning: Option<Value>,
    evidence: Vec<String>,
    cost: u64,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
struct Node {
    category: String,
    start: usize,
    end: usize,
    features: Features,
    meaning: Value,
    rule: usize,
    recipe: usize,
    children: BTreeMap<String, usize>,
    lexeme: Option<String>,
    form: Option<String>,
    lexical_meaning: Option<Value>,
    evidence: Vec<String>,
    cost: u64,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
enum Task {
    Seed { category: String, position: usize, cursor: usize },
    Item(Item),
    Lexical { item: Item, cursor: usize },
    Children { item: Item, cursor: usize, extent: usize },
    Wake { node: usize, cursor: usize, extent: usize },
    Bind { item: Item, variable: String, values: Vec<String>, cursor: usize },
    Finish { item: Item, cursor: usize },
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all="camelCase")]
struct Checkpoint {
    schema: String,
    input_digest: String,
    model_revision: String,
    agenda: VecDeque<Task>,
    seen_items: BTreeSet<String>,
    seeded: BTreeSet<String>,
    nodes: Vec<Node>,
    node_keys: BTreeSet<String>,
    waiters: Vec<Item>,
    total_work: u64,
    state_digest: String,
}

struct LexicalChoice {
    category: String, language: String, lexeme: String, form: String,
    text: String, features: Features, meaning: Value, evidence: Vec<String>, cost: u64,
}

struct Chart<'a> {
    model: &'a LanguageModel,
    rules: &'a [Value],
    input: &'a str,
    language: Option<&'a str>,
    requested_features: Features,
    roots: Vec<String>,
    lexicon: Vec<LexicalChoice>,
    unsupported: Vec<String>,
}

#[derive(Default)]
struct Effects {
    tasks: Vec<Task>,
    seen: Vec<String>,
    seeds: Vec<String>,
    node: Option<(String,Node)>,
    waiter: Option<Item>,
}

fn item_key(item:&Item)->Result<String,String>{
    digest("control-language-chart-item",&serde_json::to_value(item).map_err(|e|e.to_string())?)
}

fn seed_key(category:&str,position:usize)->String { format!("{}:{position}:{category}",category.len()) }

fn enqueue(effects:&mut Effects,state:&Checkpoint,item:Item)->Result<(),String>{
    let key=item_key(&item)?;
    if !state.seen_items.contains(&key)&&!effects.seen.contains(&key){effects.seen.push(key);effects.tasks.push(Task::Item(item));}
    Ok(())
}

fn atoms(rule:&Value)->Result<Option<&Vec<Value>>,String>{
    let segments=array(rule,"segments")?;
    if segments.len()!=1 {return Ok(None);}
    let atoms=segments[0].as_array().ok_or("E_LANGUAGE_MODEL: yield segment")?;
    if atoms.iter().any(|a|a.get("child").is_some() && a["segment"]!=0){return Ok(None);}
    Ok(Some(atoms))
}

fn lexical_choices(model:&LanguageModel,request:&Value,cancel:&AtomicBool)->Result<Vec<LexicalChoice>,String>{
    let mut result=Vec::new();
    for lexical in array(&model.grammar,"lexemes")? {
        cancelled(cancel)?;
        let id=text(lexical,"id")?;
        let Some(meanings)=model.lexical_meanings.get(id)else{continue;};
        let mut forms=array(lexical,"forms")?.clone();
        if model.grammar["morphology"]["schema"]=="asterion.morphology/1" {
            let mut used=BTreeSet::new();
            for rule in array(&model.grammar["morphology"],"rules")? {
                if rule["category"]!=lexical["category"]||rule["language"]!=lexical["language"]{continue;}
                let key=digest("language-morphological-features",&rule["features"])?;
                if !used.insert(key)||forms.iter().any(|f|f["features"]==rule["features"]){continue;}
                let derivation=native("text.apply-morphology",json!({"morphology":model.grammar["morphology"],"request":{
                    "lemma":lexical["lemma"],"category":lexical["category"],"language":lexical["language"],"features":rule["features"]}}),request,cancel)?;
                for alternative in array(&derivation,"alternatives")? {
                    forms.push(json!({"id":digest("control-productive-parse-form",alternative)?,"features":rule["features"],"text":alternative["text"],"cost":0}));
                }
            }
        }
        for form in forms {
            let surface=text(&form,"text")?;
            for meaning in meanings {
                result.push(LexicalChoice{category:text(lexical,"category")?.into(),language:text(lexical,"language")?.into(),
                    lexeme:id.into(),form:text(&form,"id")?.into(),text:surface.into(),features:feature_values(&form["features"])?,
                    meaning:meaning.value.clone(),evidence:meaning.sources.clone(),cost:form["cost"].as_u64().ok_or("E_LANGUAGE_MODEL: lexical cost")?});
            }
        }
    }
    Ok(result)
}

fn validate_inverse(rules:&[Value])->Result<Vec<String>,String>{
    // A nonconsuming unary cycle has infinitely many semantic derivations at
    // the same input span. Report it as an actual grammar blocker rather than
    // dropping interpretations at an arbitrary depth.
    let mut unary=BTreeMap::<String,Vec<String>>::new();let mut unsupported=Vec::new();
    for rule in rules {
        let Some(atoms)=atoms(rule)? else {unsupported.push(text(rule,"id")?.into());continue;};
        let consuming=atoms.iter().any(|a|a["lexical"]==true||a["text"].as_str().is_some_and(|s|!s.is_empty()));
        let children=array(rule,"children")?;
        if !consuming && children.is_empty(){return Err("E_LANGUAGE_GRAMMAR: empty ungrounded production has no finite inverse evidence".into());}
        if !consuming&&children.len()==1 {
            unary.entry(text(rule,"category")?.into()).or_default().push(text(&children[0],"category")?.into());
        }
    }
    for start in unary.keys(){
        let mut pending=unary[start].clone();let mut seen=BTreeSet::new();
        while let Some(node)=pending.pop(){
            if &node==start{return Err("E_LANGUAGE_GRAMMAR: nonconsuming recursive semantic cycle; revise acquired grammar or provide disambiguating evidence".into());}
            if seen.insert(node.clone()){if let Some(next)=unary.get(&node){pending.extend(next.iter().cloned());}}
        }
    }
    Ok(unsupported)
}

fn advance_child(chart:&Chart<'_>,state:&Checkpoint,item:&Item,node:&Node,index:usize)->Result<Option<Item>,String>{
    let rule=&chart.rules[item.rule];let Some(atom)=atoms(rule)?.and_then(|a|a.get(item.dot))else{return Ok(None);};
    let Some(role)=atom["child"].as_str()else{return Ok(None);};
    let requirement=array(rule,"children")?.iter().find(|r|r["role"]==role).ok_or("E_LANGUAGE_MODEL: undeclared semantic role")?;
    if node.start!=item.position||node.end<=node.start||requirement["category"]!=node.category{return Ok(None);}
    if node.end>chart.input.len(){return Err("E_LANGUAGE_CHECKPOINT: child span outside original input".into());}
    let mut next=item.clone();
    if !unify_features(&requirement["features"],&node.features,&mut next.bindings)?{return Ok(None);}
    if next.children.insert(role.into(),index).is_some(){return Err("E_LANGUAGE_MODEL: duplicate child role in continuous production".into());}
    next.position=node.end;next.dot+=1;
    next.cost=next.cost.checked_add(node.cost).ok_or("E_LANGUAGE_RESOURCE: exact derivation cost overflow")?;
    next.evidence.extend(node.evidence.iter().cloned());next.evidence.sort();next.evidence.dedup();
    let _=state;
    Ok(Some(next))
}

fn missing_variable(rule:&Value,bindings:&Features,grammar:&Value)->Result<Option<(String,Vec<String>)>,String>{
    let mut allowed=BTreeMap::<String,BTreeSet<String>>::new();
    for pattern in [&rule["requires"],&rule["exports"]] {
        for (feature,value) in pattern.as_object().ok_or("E_LANGUAGE_MODEL: feature map")? {
            let Some(var)=value.as_str().and_then(|s|s.strip_prefix('$'))else{continue;};
            if bindings.contains_key(var){continue;}
            let domain=array(&grammar["featureDomains"],feature)?.iter().map(|v|v.as_str().map(str::to_owned).ok_or("E_LANGUAGE_MODEL: feature domain".into())).collect::<Result<BTreeSet<String>,String>>()?;
            allowed.entry(var.into()).and_modify(|values|*values=values.intersection(&domain).cloned().collect()).or_insert(domain);
        }
    }
    Ok(allowed.into_iter().next().map(|(var,values)|(var,values.into_iter().collect())))
}

fn step(chart:&Chart<'_>,state:&Checkpoint,task:&Task)->Result<Effects,String>{
    let mut out=Effects::default();
    match task {
        Task::Seed{category,position,cursor}=>{
            if *cursor>=chart.rules.len(){return Ok(out);}
            out.tasks.push(Task::Seed{category:category.clone(),position:*position,cursor:cursor+1});
            let rule=&chart.rules[*cursor];
            if rule["category"]!=*category||atoms(rule)?.is_none()||!chart.model.rule_meanings.contains_key(text(rule,"id")?){return Ok(out);}
            let mut bindings=Features::new();
            for pattern in [&rule["requires"],&rule["exports"]] {
                for(key,wanted)in &chart.requested_features{
                    if let Some(value)=pattern.get(key).and_then(Value::as_str){
                        if let Some(variable)=value.strip_prefix('$'){
                            if bindings.get(variable).is_some_and(|old|old!=wanted){return Ok(out);}bindings.insert(variable.into(),wanted.clone());
                        }else if value!=wanted{return Ok(out);}
                    }
                }
            }
            enqueue(&mut out,state,Item{rule:*cursor,origin:*position,position:*position,dot:0,bindings,children:BTreeMap::new(),
                lexeme:None,form:None,lexical_meaning:None,evidence:Vec::new(),cost:rule["cost"].as_u64().ok_or("E_LANGUAGE_MODEL: grammar cost")?})?;
        },
        Task::Item(item)=>{
            let rule=chart.rules.get(item.rule).ok_or("E_LANGUAGE_CHECKPOINT: grammar rule index")?;
            let atoms=atoms(rule)?.ok_or("E_LANGUAGE_CHECKPOINT: unsupported rule in inverse chart")?;
            if item.dot==atoms.len(){
                if item.position<=item.origin{return Ok(out);}
                if let Some((variable,values))=missing_variable(rule,&item.bindings,&chart.model.grammar)?{
                    out.tasks.push(Task::Bind{item:item.clone(),variable,values,cursor:0});
                }else{out.tasks.push(Task::Finish{item:item.clone(),cursor:0});}
            }else{
                let atom=atoms.get(item.dot).ok_or("E_LANGUAGE_CHECKPOINT: production cursor")?;
                if let Some(literal)=atom["text"].as_str(){
                    if chart.input.get(item.position..).is_some_and(|s|s.starts_with(literal)){
                        let mut next=item.clone();next.position+=literal.len();next.dot+=1;enqueue(&mut out,state,next)?;
                    }
                }else if atom["lexical"]==true{
                    if item.lexeme.is_some(){return Err("E_LANGUAGE_MODEL: repeated lexical anchor".into());}
                    out.tasks.push(Task::Lexical{item:item.clone(),cursor:0});
                }else if let Some(role)=atom["child"].as_str(){
                    let requirement=array(rule,"children")?.iter().find(|r|r["role"]==role).ok_or("E_LANGUAGE_MODEL: child role")?;
                    let category=text(requirement,"category")?;let key=seed_key(category,item.position);
                    if !state.seeded.contains(&key){out.seeds.push(key);out.tasks.push(Task::Seed{category:category.into(),position:item.position,cursor:0});}
                    out.waiter=Some(item.clone());out.tasks.push(Task::Children{item:item.clone(),cursor:0,extent:state.nodes.len()});
                }else{return Err("E_LANGUAGE_MODEL: unknown yield atom".into());}
            }
        },
        Task::Lexical{item,cursor}=>{
            let Some(choice)=chart.lexicon.get(*cursor)else{return Ok(out);};
            out.tasks.push(Task::Lexical{item:item.clone(),cursor:cursor+1});
            let rule=&chart.rules[item.rule];
            if rule["category"]!=choice.category || chart.language.is_some_and(|l|l!=choice.language)||
                !chart.input.get(item.position..).is_some_and(|s|s.starts_with(&choice.text)){return Ok(out);}
            let mut next=item.clone();
            if !unify_features(&rule["lexicalFeatures"],&choice.features,&mut next.bindings)?{return Ok(out);}
            next.position+=choice.text.len();next.dot+=1;next.lexeme=Some(choice.lexeme.clone());next.form=Some(choice.form.clone());
            next.lexical_meaning=Some(choice.meaning.clone());next.evidence.extend(choice.evidence.iter().cloned());
            next.cost=next.cost.checked_add(choice.cost).ok_or("E_LANGUAGE_RESOURCE: lexical derivation cost overflow")?;
            enqueue(&mut out,state,next)?;
        },
        Task::Children{item,cursor,extent}=>{
            if *cursor>=*extent{return Ok(out);}
            let node=state.nodes.get(*cursor).ok_or("E_LANGUAGE_CHECKPOINT: completion cursor")?;
            out.tasks.push(Task::Children{item:item.clone(),cursor:cursor+1,extent:*extent});
            if let Some(next)=advance_child(chart,state,item,node,*cursor)?{enqueue(&mut out,state,next)?;}
        },
        Task::Wake{node,cursor,extent}=>{
            if *cursor>=*extent{return Ok(out);}
            let item=state.waiters.get(*cursor).ok_or("E_LANGUAGE_CHECKPOINT: waiter cursor")?;
            let value=state.nodes.get(*node).ok_or("E_LANGUAGE_CHECKPOINT: completion identity")?;
            out.tasks.push(Task::Wake{node:*node,cursor:cursor+1,extent:*extent});
            if let Some(next)=advance_child(chart,state,item,value,*node)?{enqueue(&mut out,state,next)?;}
        },
        Task::Bind{item,variable,values,cursor}=>{
            if let Some(value)=values.get(*cursor){
                out.tasks.push(Task::Bind{item:item.clone(),variable:variable.clone(),values:values.clone(),cursor:cursor+1});
                let mut next=item.clone();next.bindings.insert(variable.clone(),value.clone());enqueue(&mut out,state,next)?;
            }
        },
        Task::Finish{item,cursor}=>{
            let rule=&chart.rules[item.rule];let id=text(rule,"id")?;
            let correspondences=chart.model.rule_meanings.get(id).ok_or("E_LANGUAGE_MODEL: acquired semantic rule")?;
            let Some(correspondence)=correspondences.get(*cursor)else{return Ok(out);};
            out.tasks.push(Task::Finish{item:item.clone(),cursor:cursor+1});
            let features=resolve_features(&rule["exports"],&item.bindings)?.ok_or("E_LANGUAGE_CHECKPOINT: unbound completed features")?;
            if correspondence.features.iter().any(|(key,value)|features.get(key)!=Some(value)){return Ok(out);}
            let Some(required)=resolve_features(&rule["requires"],&item.bindings)?else{return Ok(out);};
            if required.iter().any(|(key,value)|features.get(key).is_some_and(|v|v!=value)){return Ok(out);}
            if chart.requested_features.iter().any(|(key,value)|features.get(key).is_some_and(|v|v!=value)){return Ok(out);}
            if array(rule,"children")?.len()!=item.children.len(){return Ok(out);}
            let child_meanings=item.children.iter().map(|(role,index)|{
                Ok((role.clone(),state.nodes.get(*index).ok_or("E_LANGUAGE_CHECKPOINT: meaning dependency")?.meaning.clone()))
            }).collect::<Result<BTreeMap<_,_>,String>>()?;
            let meaning=instantiate(&correspondence.value,&child_meanings,item.lexical_meaning.as_ref())?;
            let key=digest("control-language-chart-node",&json!({"category":rule["category"],"start":item.origin,"end":item.position,"features":features,"meaning":meaning}))?;
            if state.node_keys.contains(&key){return Ok(out);}
            let mut evidence=item.evidence.clone();evidence.extend(correspondence.sources.iter().cloned());evidence.sort();evidence.dedup();
            let node=Node{category:text(rule,"category")?.into(),start:item.origin,end:item.position,features,meaning,rule:item.rule,recipe:*cursor,
                children:item.children.clone(),lexeme:item.lexeme.clone(),form:item.form.clone(),lexical_meaning:item.lexical_meaning.clone(),evidence,cost:item.cost};
            out.tasks.push(Task::Wake{node:state.nodes.len(),cursor:0,extent:state.waiters.len()});out.node=Some((key,node));
        },
    }
    Ok(out)
}

fn bytes<T:Serialize>(value:&T)->Result<u64,String>{
    Ok((serde_json::to_vec(value).map_err(|e|e.to_string())?.len() as u64).saturating_mul(4).saturating_add(256))
}

fn seal(state:&mut Checkpoint)->Result<(),String>{
    state.state_digest.clear();state.state_digest=digest("control-language-parse-checkpoint",&serde_json::to_value(&*state).map_err(|e|e.to_string())?)?;Ok(())
}

fn checkpoint(request:&Value,input_digest:&str,model:&LanguageModel,roots:&[String])->Result<Checkpoint,String>{
    if let Some(value)=request.get("checkpoint"){
        let mut state:Checkpoint=serde_json::from_value(value.clone()).map_err(|e|format!("E_LANGUAGE_CHECKPOINT: {e}"))?;
        if state.schema!="asterion.control.language.parse/1"||state.model_revision!=model.revision||state.input_digest!=input_digest{return Err("E_LANGUAGE_CHECKPOINT: changed input, grammar, language or semantic revision".into());}
        let expected=state.state_digest.clone();seal(&mut state)?;
        if expected!=state.state_digest{return Err("E_LANGUAGE_CHECKPOINT: corrupted serialized computation".into());}
        return Ok(state);
    }
    let mut agenda=VecDeque::new();let mut seeded=BTreeSet::new();
    for category in roots{seeded.insert(seed_key(category,0));agenda.push_back(Task::Seed{category:category.clone(),position:0,cursor:0});}
    Ok(Checkpoint{schema:"asterion.control.language.parse/1".into(),input_digest:input_digest.into(),model_revision:model.revision.clone(),agenda,
        seen_items:BTreeSet::new(),seeded,nodes:Vec::new(),node_keys:BTreeSet::new(),waiters:Vec::new(),total_work:0,state_digest:String::new()})
}

fn reconstruct(model:&LanguageModel,nodes:&[Node],index:usize,out:&mut Vec<Value>,visiting:&mut BTreeSet<usize>)->Result<(String,Value),String>{
    if !visiting.insert(index){return Err("E_LANGUAGE_CHECKPOINT: cyclic parse derivation".into());}
    let node=nodes.get(index).ok_or("E_LANGUAGE_CHECKPOINT: parse identity")?;
    let rule=array(&model.grammar,"rules")?.get(node.rule).ok_or("E_LANGUAGE_CHECKPOINT: parse rule")?;
    let correspondence=model.rule_meanings.get(text(rule,"id")?).and_then(|c|c.get(node.recipe)).ok_or("E_LANGUAGE_CHECKPOINT: semantic correspondence")?;
    let mut edges=Vec::new();let mut meanings=BTreeMap::new();
    for(role,child)in &node.children{
        if *child>=index{return Err("E_LANGUAGE_CHECKPOINT: parse dependency must precede its parent".into());}
        let(id,meaning)=reconstruct(model,nodes,*child,out,visiting)?;edges.push(json!({"role":role,"id":id}));meanings.insert(role.clone(),meaning);
    }
    if let Some(lexeme)=&node.lexeme{
        if !model.lexical_meanings.get(lexeme).is_some_and(|rows|rows.iter().any(|r|Some(&r.value)==node.lexical_meaning.as_ref())){
            return Err("E_LANGUAGE_CHECKPOINT: invented lexical meaning".into());
        }
    }
    let meaning=instantiate(&correspondence.value,&meanings,node.lexical_meaning.as_ref())?;
    if meaning!=node.meaning{return Err("E_LANGUAGE_CHECKPOINT: semantic replay mismatch".into());}
    let id=format!("node-{}",out.len());
    let mut features=node.features.clone();features.insert(SEMANTIC_CORRESPONDENCE.into(),text(rule,"id")?.into());
    out.push(json!({"id":id,"category":node.category,"features":features,"children":edges,"lexeme":node.lexeme,"event":null}));
    visiting.remove(&index);Ok((id,meaning))
}

pub(super) fn parse(request:&Value,cancel:&AtomicBool)->Result<Value,String>{
    let model=read_model(request)?;let input=text(request,"text")?;
    let language=request.get("language").and_then(Value::as_str);
    let rules=array(&model.grammar,"rules")?;
    let roots=if let Some(values)=request.get("rootCategories"){
        values.as_array().ok_or("E_LANGUAGE_INPUT: rootCategories")?.iter().map(|v|v.as_str().map(str::to_owned).ok_or("E_LANGUAGE_INPUT: root category".into())).collect::<Result<Vec<_>,String>>()?
    }else{model.root_categories.clone()};
    if roots.is_empty(){return Err("E_LANGUAGE_MODEL: no acquired root categories".into());}
    let mut requested_features=request.get("features").map(feature_values).transpose()?.unwrap_or_default();
    if let Some(language)=language{
        if model.grammar["featureDomains"].get("language").is_some(){requested_features.insert("language".into(),language.into());}
    }
    let input_digest=digest("control-language-input",&json!({"model":model.revision,"text":input,"language":language,"roots":roots,"features":requested_features}))?;
    let unsupported=validate_inverse(rules)?;
    let chart=Chart{model:&model,rules,input,language,requested_features,roots,lexicon:lexical_choices(&model,request,cancel)?,unsupported};
    let mut state=checkpoint(request,&input_digest,&model,&chart.roots)?;
    let work=request["grant"]["work"].as_u64().unwrap_or(100000);
    let memory=request["grant"]["memoryBytes"].as_u64().unwrap_or(64<<20);
    let mut resident=bytes(&state)?.checked_add(bytes(&model)?).and_then(|v|v.checked_add(input.len()as u64*4+65536)).ok_or("E_LANGUAGE_RESOURCE: resident extent")?;
    let mut consumed=0u64;let mut suspension=None;
    if resident>memory{suspension=Some("memory");}
    while suspension.is_none()&&!state.agenda.is_empty(){
        if cancel.load(Ordering::Acquire){suspension=Some("cancelled");break;}
        if consumed>=work{suspension=Some("work");break;}
        let task=state.agenda.front().unwrap();
        let effects=step(&chart,&state,task)?;
        let mut added=0u64;
        for task in &effects.tasks{added=added.saturating_add(bytes(task)?);}
        for key in effects.seen.iter().chain(&effects.seeds){added=added.saturating_add(bytes(key)?);}
        if let Some(node)=&effects.node{added=added.saturating_add(bytes(node)?);}
        if let Some(waiter)=&effects.waiter{added=added.saturating_add(bytes(waiter)?);}
        let next=resident.saturating_sub(bytes(task)?).saturating_add(added);
        if next>memory{suspension=Some("memory");break;}
        state.agenda.pop_front();state.agenda.extend(effects.tasks);state.seen_items.extend(effects.seen);state.seeded.extend(effects.seeds);
        if let Some((key,node))=effects.node{state.node_keys.insert(key);state.nodes.push(node);}
        if let Some(waiter)=effects.waiter{state.waiters.push(waiter);}
        state.total_work=state.total_work.checked_add(1).ok_or("E_LANGUAGE_RESOURCE: progress counter overflow")?;consumed+=1;resident=next;
    }
    let complete=state.agenda.is_empty();
    let mut interpretations=BTreeMap::<String,Value>::new();
    if complete{
        for(index,node)in state.nodes.iter().enumerate(){
            if node.start!=0||node.end!=input.len()||!chart.roots.contains(&node.category){continue;}
            let mut tree_nodes=Vec::new();let(root,meaning)=reconstruct(&model,&state.nodes,index,&mut tree_nodes,&mut BTreeSet::new())?;
            let tree=json!({"root":root,"nodes":tree_nodes});
            // Separate WP09 forward execution checks the entire inverse
            // derivation against the exact original input before reporting it.
            let replay=native_realize(&model,tree.clone(),request,cancel)?;
            if replay["state"]!="realized"||replay["text"]!=input{continue;}
            let key=digest("control-language-meaning",&meaning)?;
            let result=json!({"meaning":meaning,"tree":tree,"evidence":node.evidence,"cost":node.cost,
                "surfaceReplayed":true,"grammarRevision":model.grammar["revision"],"epistemic":"interpreted-source-assertion-not-world-fact"});
            if interpretations.get(&key).is_none_or(|old|old["cost"].as_u64().unwrap_or(u64::MAX)>node.cost){interpretations.insert(key,result);}
        }
    }
    let count=interpretations.len();
    let status=if !complete{"suspended"}else if !chart.unsupported.is_empty(){"incomplete-profile"}else{match count{0=>"unresolved",1=>"understood",_=>"ambiguous"}};
    let checkpoint_value=if !complete{seal(&mut state)?;serde_json::to_value(&state).map_err(|e|e.to_string())?}else{Value::Null};
    Ok(json!({"state":status,"interpretations":interpretations.into_values().collect::<Vec<_>>(),"checkpoint":checkpoint_value,
        "suspension":suspension,"completeSearch":complete&&chart.unsupported.is_empty(),"unsupportedDiscontinuousRules":chart.unsupported,
        "progress":{"grantWork":consumed,"totalWork":state.total_work,"chartEntries":state.nodes.len(),"pendingTransitions":state.agenda.len(),"residentEstimateBytes":resident},
        "inputDigest":input_digest,"modelRevision":model.revision,"generalLanguageQualified":false,"worldFactsAsserted":false,
        "checkpointAuthority":"host-owned durable cognition; digest detects corruption, not an authorization signature"}))
}
