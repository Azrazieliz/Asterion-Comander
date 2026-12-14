//! Incremental inverse chart over acquired WP09 synchronous productions.
//! Every agenda cursor and ambiguity survives a physical resource suspension.
//! Ordered discontinuous yields retain every segment and shared child identity.
//! Gap choices are renewable agenda work, never an arbitrary distance cutoff.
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
    #[serde(default,skip_serializing_if="Option::is_none")]
    lexical_span:Option<(usize,usize)>,
    evidence: Vec<String>,
    cost: u64,
    #[serde(default,skip_serializing_if="Vec::is_empty")]
    segments: Vec<(usize,usize)>,
    #[serde(default,skip_serializing_if="Option::is_none")]
    segment_origin: Option<usize>,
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
    #[serde(default,skip_serializing_if="Option::is_none")]
    lexical_span:Option<(usize,usize)>,
    evidence: Vec<String>,
    cost: u64,
    #[serde(default,skip_serializing_if="Vec::is_empty")]
    segments: Vec<(usize,usize)>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
enum Task {
    Seed { category: String, position: usize, cursor: usize },
    SeedSpecific { category: String, position: usize, rule: usize },
    Upgrade { after: Option<String>, current: Option<String>, rule: usize },
    Item(Item),
    Gap { item: Item, cursor: usize },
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
    verification_cursor: usize,
    verified: BTreeMap<String,Value>,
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
    rule_index:BTreeMap<String,Vec<usize>>,
    lexical_index:BTreeMap<(String,u8),Vec<usize>>,
    indexed_scans:bool,
}

/// Completion joins use only necessary category, source position and segment
/// equalities. Original vector ordinals remain the durable cursors, so a saved
/// linear scan can resume through the index without losing or replaying a pair.
#[derive(Default)]
struct CompletionIndex{
    nodes:BTreeMap<(String,usize,usize),Vec<usize>>,
    waiters:BTreeMap<(String,usize,usize),Vec<usize>>,
    entries:u64,
}
fn waiting_key(chart:&Chart<'_>,item:&Item)->Result<Option<(String,usize,usize)>,String>{
    let rule=chart.rules.get(item.rule).ok_or("E_LANGUAGE_CHECKPOINT: waiting production")?;
    let Some(atom)=atoms(rule,item)?.get(item.dot)else{return Ok(None);};
    let Some(role)=atom["child"].as_str()else{return Ok(None);};
    let requirement=array(rule,"children")?.iter().find(|r|r["role"]==role).ok_or("E_LANGUAGE_CHECKPOINT: waiting role")?;
    let segment=atom["segment"].as_u64().ok_or("E_LANGUAGE_CHECKPOINT: waiting segment")? as usize;
    Ok(Some((text(requirement,"category")?.into(),item.position,segment)))
}
impl CompletionIndex{
    fn add_node(&mut self,node:&Node,index:usize){
        for segment in 0..node.segments.len().max(1){
            if let Some((start,_))=node_segment(node,segment){self.nodes.entry((node.category.clone(),start,segment)).or_default().push(index);self.entries=self.entries.saturating_add(1);}
        }
    }
    fn add_waiter(&mut self,chart:&Chart<'_>,item:&Item,index:usize)->Result<(),String>{
        if let Some(key)=waiting_key(chart,item)?{self.waiters.entry(key).or_default().push(index);self.entries=self.entries.saturating_add(1);}Ok(())
    }
    fn from_state(chart:&Chart<'_>,state:&Checkpoint,cancel:&AtomicBool)->Result<Self,String>{
        let mut result=Self::default();
        for(index,node)in state.nodes.iter().enumerate(){cancelled(cancel)?;result.add_node(node,index);}
        for(index,item)in state.waiters.iter().enumerate(){cancelled(cancel)?;result.add_waiter(chart,item,index)?;}Ok(result)
    }
    fn next(indices:Option<&Vec<usize>>,cursor:usize,extent:usize)->Option<usize>{
        indices.and_then(|rows|rows.get(rows.partition_point(|i|*i<cursor))).copied().filter(|i|*i<extent)
    }
    fn wake(&self,value:&Node,cursor:usize,extent:usize)->Option<usize>{
        (0..value.segments.len().max(1)).filter_map(|segment|node_segment(value,segment)
            .and_then(|(start,_)|Self::next(self.waiters.get(&(value.category.clone(),start,segment)),cursor,extent))).min()
    }
    fn bytes(&self)->u64{
        self.nodes.iter().chain(&self.waiters).map(|((category,_,_),indices)|category.capacity()as u64+(indices.capacity()as u64)*8+160).sum()
    }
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

fn atoms<'a>(rule:&'a Value,item:&Item)->Result<&'a Vec<Value>,String>{
    array(rule,"segments")?.get(item.segments.len()).and_then(Value::as_array).ok_or("E_LANGUAGE_MODEL: current yield segment".into())
}

fn inverse_supported(rule:&Value)->Result<bool,String>{
    let segments=array(rule,"segments")?;if segments.is_empty(){return Ok(false);}
    let mut next=BTreeMap::<String,u64>::new();
    for segment in segments{
        let atoms=segment.as_array().ok_or("E_LANGUAGE_MODEL: yield segment")?;if atoms.is_empty(){return Ok(false);}
        for atom in atoms{if let Some(role)=atom["child"].as_str(){
            let expected=next.entry(role.into()).or_default();
            if atom["segment"].as_u64()!=Some(*expected){return Ok(false);}*expected+=1;
        }}
    }
    Ok(true)
}

fn predecessor_unsupported(rule:&Value)->Result<bool,String>{
    let segments=array(rule,"segments")?;
    Ok(segments.len()!=1||segments.iter().filter_map(Value::as_array).flatten().any(|a|a.get("child").is_some()&&a["segment"]!=0))
}

fn decode_seed(key:&str)->Result<(usize,&str),String>{
    let mut fields=key.splitn(3,':');let length=fields.next().and_then(|v|v.parse::<usize>().ok()).ok_or("E_LANGUAGE_CHECKPOINT: seed category extent")?;
    let position=fields.next().and_then(|v|v.parse::<usize>().ok()).ok_or("E_LANGUAGE_CHECKPOINT: seed source position")?;
    let category=fields.next().filter(|v|v.len()==length).ok_or("E_LANGUAGE_CHECKPOINT: seed category identity")?;Ok((position,category))
}

fn node_segment(node:&Node,index:usize)->Option<(usize,usize)>{
    if node.segments.is_empty(){(index==0).then_some((node.start,node.end))}else{node.segments.get(index).copied()}
}

fn lexical_choices(model:&LanguageModel,request:&Value,cancel:&AtomicBool)->Result<Vec<LexicalChoice>,String>{
    let mut result=Vec::new();
    for lexical in array(&model.grammar,"lexemes")? {
        cancelled(cancel)?;
        let id=text(lexical,"id")?;
        let Some(meanings)=model.lexical_meanings.get(id)else{continue;};
        let forms=forms::licensed(lexical,model,request,cancel)?;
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
        if !inverse_supported(rule)?{unsupported.push(text(rule,"id")?.into());continue;}
        let consuming=array(rule,"segments")?.iter().filter_map(Value::as_array).flatten().any(|a|a["lexical"]==true||a["text"].as_str().is_some_and(|s|!s.is_empty()));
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
    let rule=&chart.rules[item.rule];let Some(atom)=atoms(rule,item)?.get(item.dot)else{return Ok(None);};
    let Some(role)=atom["child"].as_str()else{return Ok(None);};
    let requirement=array(rule,"children")?.iter().find(|r|r["role"]==role).ok_or("E_LANGUAGE_MODEL: undeclared semantic role")?;
    let segment=atom["segment"].as_u64().ok_or("E_LANGUAGE_MODEL: exact child segment")? as usize;
    let Some((start,end))=node_segment(node,segment)else{return Ok(None);};
    if start!=item.position||end<=start||requirement["category"]!=node.category{return Ok(None);}
    if end>chart.input.len(){return Err("E_LANGUAGE_CHECKPOINT: child span outside original input".into());}
    if item.children.get(role).is_some_and(|previous|*previous!=index){return Ok(None);}
    let mut next=item.clone();
    if !item.children.contains_key(role){
        if segment!=0||!unify_features(&requirement["features"],&node.features,&mut next.bindings)?{return Ok(None);}
        next.children.insert(role.into(),index);
        next.cost=next.cost.checked_add(node.cost).ok_or("E_LANGUAGE_RESOURCE: exact derivation cost overflow")?;
        next.evidence.extend(node.evidence.iter().cloned());next.evidence.sort();next.evidence.dedup();
    }
    next.position=end;next.dot+=1;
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

fn seed_rule(chart:&Chart<'_>,state:&Checkpoint,out:&mut Effects,category:&str,position:usize,index:usize)->Result<(),String>{
            let rule=chart.rules.get(index).ok_or("E_LANGUAGE_CHECKPOINT: seed rule")?;
            if rule["category"]!=category||!inverse_supported(rule)?||!chart.model.rule_meanings.contains_key(text(rule,"id")?){return Ok(());}
            let mut bindings=Features::new();
            for pattern in [&rule["requires"],&rule["exports"]] {
                for(key,wanted)in &chart.requested_features{
                    if let Some(value)=pattern.get(key).and_then(Value::as_str){
                        if let Some(variable)=value.strip_prefix('$'){
                            if bindings.get(variable).is_some_and(|old|old!=wanted){return Ok(());}bindings.insert(variable.into(),wanted.clone());
                        }else if value!=wanted{return Ok(());}
                    }
                }
            }
            enqueue(out,state,Item{rule:index,origin:position,position,dot:0,bindings,children:BTreeMap::new(),segments:Vec::new(),segment_origin:None,
                lexeme:None,form:None,lexical_meaning:None,lexical_span:None,evidence:Vec::new(),cost:rule["cost"].as_u64().ok_or("E_LANGUAGE_MODEL: grammar cost")?})
}

fn step(chart:&Chart<'_>,state:&Checkpoint,indexes:&CompletionIndex,task:&Task)->Result<Effects,String>{
    let mut out=Effects::default();
    match task {
        Task::Upgrade{after,current,rule}=>{
            if let Some(key)=current{
                if *rule>=chart.rules.len(){out.tasks.push(Task::Upgrade{after:Some(key.clone()),current:None,rule:0});}
                else{
                    out.tasks.push(Task::Upgrade{after:after.clone(),current:current.clone(),rule:rule+1});
                    let production=&chart.rules[*rule];let(position,category)=decode_seed(key)?;
                    if production["category"]==category&&predecessor_unsupported(production)?&&inverse_supported(production)?{
                        out.tasks.push(Task::SeedSpecific{category:category.into(),position,rule:*rule});
                    }
                }
            }else{
                let next=if let Some(after)=after{state.seeded.range::<String,_>((std::ops::Bound::Excluded(after),std::ops::Bound::Unbounded)).next()}
                    else{state.seeded.iter().next()};
                if let Some(key)=next{out.tasks.push(Task::Upgrade{after:after.clone(),current:Some(key.clone()),rule:0});}
            }
        },
        Task::Seed{category,position,cursor}=>{
            let selected=if chart.indexed_scans{
                chart.rule_index.get(category).and_then(|indices|indices.get(indices.partition_point(|index|index<cursor))).copied()
            }else{(*cursor<chart.rules.len()).then_some(*cursor)};
            let Some(selected)=selected else{return Ok(out);};
            out.tasks.push(Task::Seed{category:category.clone(),position:*position,cursor:selected+1});
            seed_rule(chart,state,&mut out,category,*position,selected)?;
        },
        Task::SeedSpecific{category,position,rule}=>seed_rule(chart,state,&mut out,category,*position,*rule)?,
        Task::Item(item)=>{
            let rule=chart.rules.get(item.rule).ok_or("E_LANGUAGE_CHECKPOINT: grammar rule index")?;
            let atoms=atoms(rule,item)?;
            if item.dot==atoms.len(){
                if item.position<=item.segment_origin.unwrap_or(item.origin){return Ok(out);}
                if item.segments.len()+1<array(rule,"segments")?.len(){
                    out.tasks.push(Task::Gap{item:item.clone(),cursor:item.position});
                }else if let Some((variable,values))=missing_variable(rule,&item.bindings,&chart.model.grammar)?{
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
                    if let Some(index)=item.children.get(role){
                        let node=state.nodes.get(*index).ok_or("E_LANGUAGE_CHECKPOINT: selected segmented child")?;
                        if let Some(next)=advance_child(chart,state,item,node,*index)?{enqueue(&mut out,state,next)?;}
                        return Ok(out);
                    }
                    let requirement=array(rule,"children")?.iter().find(|r|r["role"]==role).ok_or("E_LANGUAGE_MODEL: child role")?;
                    let category=text(requirement,"category")?;let key=seed_key(category,item.position);
                    if !state.seeded.contains(&key){out.seeds.push(key);out.tasks.push(Task::Seed{category:category.into(),position:item.position,cursor:0});}
                    out.waiter=Some(item.clone());
                    // The extent is frozen. Later arrivals wake this waiter
                    // separately, so a proved empty scan needs no agenda item.
                    if !chart.indexed_scans||waiting_key(chart,item)?.is_some_and(|k|indexes.nodes.contains_key(&k)){
                        out.tasks.push(Task::Children{item:item.clone(),cursor:0,extent:state.nodes.len()});
                    }
                }else{return Err("E_LANGUAGE_MODEL: unknown yield atom".into());}
            }
        },
        Task::Gap{item,cursor}=>{
            if *cursor>=chart.input.len(){return Ok(out);}
            let following=chart.input.get(*cursor..).and_then(|tail|tail.chars().next()).ok_or("E_LANGUAGE_CHECKPOINT: segmented source character boundary")?;
            out.tasks.push(Task::Gap{item:item.clone(),cursor:*cursor+following.len_utf8()});
            let mut next=item.clone();next.segments.push((item.segment_origin.unwrap_or(item.origin),item.position));
            next.position=*cursor;next.segment_origin=Some(*cursor);next.dot=0;enqueue(&mut out,state,next)?;
        },
        Task::Lexical{item,cursor}=>{
            let rule=&chart.rules[item.rule];
            let selected=if chart.indexed_scans{
                chart.input.as_bytes().get(item.position).and_then(|first|chart.lexical_index.get(&(rule["category"].as_str().unwrap_or("").to_owned(),*first)))
                    .and_then(|indices|indices.iter().skip(indices.partition_point(|index|index<cursor)).find(|&&index|chart.input.get(item.position..).is_some_and(|tail|tail.starts_with(&chart.lexicon[index].text)))).copied()
            }else{(*cursor<chart.lexicon.len()).then_some(*cursor)};
            let Some(selected)=selected else{return Ok(out);};
            let choice=&chart.lexicon[selected];
            out.tasks.push(Task::Lexical{item:item.clone(),cursor:selected+1});
            if rule["category"]!=choice.category || chart.language.is_some_and(|l|l!=choice.language)||
                !chart.input.get(item.position..).is_some_and(|s|s.starts_with(&choice.text)){return Ok(out);}
            let mut next=item.clone();
            if !unify_features(&rule["lexicalFeatures"],&choice.features,&mut next.bindings)?{return Ok(out);}
            next.position+=choice.text.len();next.dot+=1;next.lexeme=Some(choice.lexeme.clone());next.form=Some(choice.form.clone());
            next.lexical_span=Some((item.position,next.position));next.lexical_meaning=Some(choice.meaning.clone());next.evidence.extend(choice.evidence.iter().cloned());
            next.cost=next.cost.checked_add(choice.cost).ok_or("E_LANGUAGE_RESOURCE: lexical derivation cost overflow")?;
            enqueue(&mut out,state,next)?;
        },
        Task::Children{item,cursor,extent}=>{
            let selected=if chart.indexed_scans{
                waiting_key(chart,item)?.and_then(|key|CompletionIndex::next(indexes.nodes.get(&key),*cursor,*extent))
            }else{(*cursor<*extent).then_some(*cursor)};
            let Some(selected)=selected else{return Ok(out);};
            let node=state.nodes.get(selected).ok_or("E_LANGUAGE_CHECKPOINT: completion cursor")?;
            if !chart.indexed_scans||waiting_key(chart,item)?.and_then(|k|CompletionIndex::next(indexes.nodes.get(&k),selected+1,*extent)).is_some(){
                out.tasks.push(Task::Children{item:item.clone(),cursor:selected+1,extent:*extent});
            }
            if let Some(next)=advance_child(chart,state,item,node,selected)?{enqueue(&mut out,state,next)?;}
        },
        Task::Wake{node,cursor,extent}=>{
            let value=state.nodes.get(*node).ok_or("E_LANGUAGE_CHECKPOINT: completion identity")?;
            let selected=if chart.indexed_scans{
                indexes.wake(value,*cursor,*extent)
            }else{(*cursor<*extent).then_some(*cursor)};
            let Some(selected)=selected else{return Ok(out);};
            let item=state.waiters.get(selected).ok_or("E_LANGUAGE_CHECKPOINT: waiter cursor")?;
            if !chart.indexed_scans||indexes.wake(value,selected+1,*extent).is_some(){
                out.tasks.push(Task::Wake{node:*node,cursor:selected+1,extent:*extent});
            }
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
            for(role,index)in &item.children{
                let child=state.nodes.get(*index).ok_or("E_LANGUAGE_CHECKPOINT: segmented meaning dependency")?;
                let referenced=array(rule,"segments")?.iter().filter_map(Value::as_array).flatten().filter(|atom|atom["child"]==*role).count();
                if referenced!=child.segments.len().max(1){return Ok(out);}
            }
            let child_meanings=item.children.iter().map(|(role,index)|{
                Ok((role.clone(),state.nodes.get(*index).ok_or("E_LANGUAGE_CHECKPOINT: meaning dependency")?.meaning.clone()))
            }).collect::<Result<BTreeMap<_,_>,String>>()?;
            if !ordering::allows(chart.model,text(rule,"category")?,&features,&correspondence.value,&child_meanings){return Ok(out);}
            let meaning=instantiate(&correspondence.value,&child_meanings,item.lexical_meaning.as_ref())?;
            let mut segments=item.segments.clone();if !segments.is_empty(){segments.push((item.segment_origin.unwrap_or(item.origin),item.position));}
            let mut identity=json!({"category":rule["category"],"start":item.origin,"end":item.position,"features":features,"meaning":meaning});
            if !segments.is_empty(){identity["segments"]=json!(segments);}
            let key=digest("control-language-chart-node",&identity)?;
            if state.node_keys.contains(&key){return Ok(out);}
            let mut evidence=item.evidence.clone();evidence.extend(correspondence.sources.iter().cloned());evidence.sort();evidence.dedup();
            let node=Node{category:text(rule,"category")?.into(),start:item.origin,end:item.position,features,meaning,rule:item.rule,recipe:*cursor,
                children:item.children.clone(),lexeme:item.lexeme.clone(),form:item.form.clone(),lexical_meaning:item.lexical_meaning.clone(),lexical_span:item.lexical_span,evidence,cost:item.cost,segments};
            if !chart.indexed_scans||indexes.wake(&node,0,state.waiters.len()).is_some(){
                out.tasks.push(Task::Wake{node:state.nodes.len(),cursor:0,extent:state.waiters.len()});
            }
            out.node=Some((key,node));
        },
    }
    Ok(out)
}

fn bytes<T:Serialize>(value:&T)->Result<u64,String>{
    Ok((serde_json::to_vec(value).map_err(|e|e.to_string())?.len() as u64).saturating_mul(4).saturating_add(256))
}

/// A successful derivation can contain only acquired lexical forms and rule
/// literals. A byte absent from every such terminal proves impossibility before
/// exploring a large ambiguous prefix. Overlapping matches are essential: a
/// later occurrence can be the one selected by a valid composition.
/// For a cover proof the longest matched terminal at a given byte is
/// sufficient. This trie is never used to prune parser alternatives. Fall
/// back to the original exhaustive scan when temporary storage is tight.
fn terminal_gaps(chart:&Chart,cancel:&AtomicBool,budget:u64)->Result<Vec<(usize,usize)>,String>{
    let mut trie=BTreeMap::<(usize,u8),usize>::new();
    let mut accepting=BTreeSet::new();
    let mut insert=|surface:&str|->Result<bool,String>{
        let mut node=0usize;
        for (i,b) in surface.bytes().enumerate(){
            if i%1024==0{cancelled(cancel)?;}
            let next=trie.len()+1;
            if (next as u64).saturating_mul(256)>budget{return Ok(false);}
            node=*trie.entry((node,b)).or_insert(next);
        }
        if node!=0{accepting.insert(node);}
        Ok(true)
    };
    let mut fits=chart.indexed_scans;
    if fits{
        for choice in &chart.lexicon{
            cancelled(cancel)?;
            if !chart.language.is_some_and(|language|choice.language!=language)&&!insert(&choice.text)?{fits=false;break;}
        }
    }
    if fits{
        'scan:for rule in chart.rules{
            cancelled(cancel)?;
            for segment in array(rule,"segments")?{
                for atom in segment.as_array().ok_or("E_LANGUAGE_MODEL: terminal yield")?{
                    if let Some(literal)=atom["text"].as_str(){
                        if !insert(literal)?{fits=false;break 'scan;}
                    }
                }
            }
        }
    }
    drop(insert);
    if !fits{
        drop(trie);drop(accepting);
        return linear_terminal_gaps(chart,cancel);
    }
    let mut covered_until=0;let mut gaps=Vec::new();let mut start=None;
    for (offset,ch) in chart.input.char_indices(){
        cancelled(cancel)?;
        let mut node=0usize;
        for (i,&b) in chart.input.as_bytes()[offset..].iter().enumerate(){
            if i%1024==0{cancelled(cancel)?;}
            let Some(&next)=trie.get(&(node,b))else{break;};
            node=next;
            if accepting.contains(&node){covered_until=covered_until.max(offset+i+1);}
        }
        if offset>=covered_until&&!ch.is_whitespace(){if start.is_none(){start=Some(offset);}}
        else if let Some(first)=start.take(){gaps.push((first,offset));}
    }
    if let Some(first)=start{gaps.push((first,chart.input.len()));}
    Ok(gaps)
}
fn linear_terminal_gaps(chart:&Chart,cancel:&AtomicBool)->Result<Vec<(usize,usize)>,String>{
    let mut covered=vec![false;chart.input.len()];
    let mut mark=|surface:&str|{
        if surface.is_empty(){return;}
        let mut origin=0;
        while origin<chart.input.len(){
            let Some(relative)=chart.input[origin..].find(surface)else{break;};let start=origin+relative;
            covered[start..start+surface.len()].fill(true);
            origin=start+chart.input[start..].chars().next().unwrap().len_utf8();
        }
    };
    for choice in &chart.lexicon{cancelled(cancel)?;if !chart.language.is_some_and(|language|choice.language!=language){mark(&choice.text);}}
    for rule in chart.rules{cancelled(cancel)?;for segment in array(rule,"segments")?{for atom in segment.as_array().ok_or("E_LANGUAGE_MODEL: terminal yield")?{
        if let Some(literal)=atom["text"].as_str(){mark(literal);}
    }}}
    let mut gaps=Vec::new();let mut start=None;
    for(index,character)in chart.input.char_indices(){
        if !covered[index]&&!character.is_whitespace(){if start.is_none(){start=Some(index);}}
        else if let Some(first)=start.take(){gaps.push((first,index));}
    }
    if let Some(first)=start{gaps.push((first,chart.input.len()));}Ok(gaps)
}

fn seal(state:&mut Checkpoint)->Result<(),String>{
    state.state_digest.clear();state.state_digest=digest("control-language-parse-checkpoint",&serde_json::to_value(&*state).map_err(|e|e.to_string())?)?;Ok(())
}

fn checkpoint(request:&Value,input_digest:&str,model:&LanguageModel,roots:&[String])->Result<Checkpoint,String>{
    if let Some(value)=request.get("checkpoint"){
        let mut state:Checkpoint=serde_json::from_value(value.clone()).map_err(|e|format!("E_LANGUAGE_CHECKPOINT: {e}"))?;
        if !matches!(state.schema.as_str(),"asterion.control.language.parse/1"|"asterion.control.language.parse/2")||state.model_revision!=model.revision||state.input_digest!=input_digest{return Err("E_LANGUAGE_CHECKPOINT: changed input, grammar, language or semantic revision".into());}
        let expected=state.state_digest.clone();seal(&mut state)?;
        if expected!=state.state_digest{return Err("E_LANGUAGE_CHECKPOINT: corrupted serialized computation".into());}
        if state.schema=="asterion.control.language.parse/1"{
            // Old continuous work remains valid. Schedule only the previously
            // unsupported productions at already-discovered category/positions.
            // Default fields serialize identically, preserving old seen keys.
            let mut needs_upgrade=false;for rule in array(&model.grammar,"rules")?{if predecessor_unsupported(rule)?{needs_upgrade=true;break;}}
            if needs_upgrade{
                state.agenda.push_back(Task::Upgrade{after:None,current:None,rule:0});
            }
            state.schema="asterion.control.language.parse/2".into();
        }
        return Ok(state);
    }
    let mut agenda=VecDeque::new();let mut seeded=BTreeSet::new();
    for category in roots{seeded.insert(seed_key(category,0));agenda.push_back(Task::Seed{category:category.clone(),position:0,cursor:0});}
    Ok(Checkpoint{schema:"asterion.control.language.parse/2".into(),input_digest:input_digest.into(),model_revision:model.revision.clone(),agenda,
        seen_items:BTreeSet::new(),seeded,nodes:Vec::new(),node_keys:BTreeSet::new(),waiters:Vec::new(),total_work:0,
        verification_cursor:0,verified:BTreeMap::new(),state_digest:String::new()})
}

fn reconstruct(input:&str,model:&LanguageModel,lexicon:&[LexicalChoice],nodes:&[Node],index:usize,out:&mut Vec<Value>,visiting:&mut BTreeSet<usize>)->Result<(String,Value),String>{
    if !visiting.insert(index){return Err("E_LANGUAGE_CHECKPOINT: cyclic parse derivation".into());}
    let node=nodes.get(index).ok_or("E_LANGUAGE_CHECKPOINT: parse identity")?;
    let rule=array(&model.grammar,"rules")?.get(node.rule).ok_or("E_LANGUAGE_CHECKPOINT: parse rule")?;
    let correspondence=model.rule_meanings.get(text(rule,"id")?).and_then(|c|c.get(node.recipe)).ok_or("E_LANGUAGE_CHECKPOINT: semantic correspondence")?;
    let mut edges=Vec::new();let mut meanings=BTreeMap::new();
    for(role,child)in &node.children{
        if *child>=index{return Err("E_LANGUAGE_CHECKPOINT: parse dependency must precede its parent".into());}
        let(id,meaning)=reconstruct(input,model,lexicon,nodes,*child,out,visiting)?;edges.push(json!({"role":role,"id":id}));meanings.insert(role.clone(),meaning);
    }
    if let Some(lexeme)=&node.lexeme{
        if !model.lexical_meanings.get(lexeme).is_some_and(|rows|rows.iter().any(|r|Some(&r.value)==node.lexical_meaning.as_ref())){
            return Err("E_LANGUAGE_CHECKPOINT: invented lexical meaning".into());
        }
    }
    let selected_form=match(&node.lexeme,&node.form){
        (Some(lexeme),Some(form))=>{
            let choice=lexicon.iter().find(|choice|choice.lexeme==*lexeme&&choice.form==*form&&Some(&choice.meaning)==node.lexical_meaning.as_ref())
                .ok_or("E_LANGUAGE_CHECKPOINT: selected lexical form has no acquired evidence")?;
            if let Some((start,end))=node.lexical_span{
                if start<node.start||end>node.end||input.get(start..end)!=Some(choice.text.as_str()){
                    return Err("E_LANGUAGE_CHECKPOINT: selected lexical span differs from exact source form".into());
                }
            }
            json!({"id":choice.form,"features":choice.features,"text":choice.text})
        },
        (None,None)=>Value::Null,
        _=>return Err("E_LANGUAGE_CHECKPOINT: lexical identity and selected form must agree".into()),
    };
    let meaning=instantiate(&correspondence.value,&meanings,node.lexical_meaning.as_ref())?;
    if meaning!=node.meaning{return Err("E_LANGUAGE_CHECKPOINT: semantic replay mismatch".into());}
    let id=format!("node-{}",out.len());
    let mut features=node.features.clone();features.insert(SEMANTIC_CORRESPONDENCE.into(),text(rule,"id")?.into());
    out.push(json!({"id":id,"category":node.category,"features":features,"children":edges,"lexeme":node.lexeme,"event":null,
        "controlRecipe":node.recipe,"controlLexicalMeaning":node.lexical_meaning,"controlLexicalForm":selected_form,"controlLexicalByteSpan":node.lexical_span}));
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
    let lexicon=lexical_choices(&model,request,cancel)?;
    let mut rule_index=BTreeMap::<String,Vec<usize>>::new();let mut lexical_index=BTreeMap::<(String,u8),Vec<usize>>::new();
    for(index,rule)in rules.iter().enumerate(){rule_index.entry(text(rule,"category")?.into()).or_default().push(index);}
    for(index,choice)in lexicon.iter().enumerate(){if !language.is_some_and(|lang|lang!=choice.language){
        if let Some(first)=choice.text.as_bytes().first(){lexical_index.entry((choice.category.clone(),*first)).or_default().push(index);}
    }}
    let index_bytes=rule_index.values().map(|v|v.capacity()as u64*8+128).sum::<u64>()+lexical_index.values().map(|v|v.capacity()as u64*8+160).sum::<u64>();
    let chart=Chart{model:&model,rules,input,language,requested_features,roots,lexicon,unsupported,rule_index,lexical_index,
        indexed_scans:request["referenceLinearScans"]!=true};
    let mut state=checkpoint(request,&input_digest,&model,&chart.roots)?;
    let mut completion_indexes=if chart.indexed_scans{CompletionIndex::from_state(&chart,&state,cancel)?}else{CompletionIndex::default()};
    let reconstructed_index_entries=completion_indexes.entries;
    let work=request["grant"]["work"].as_u64().unwrap_or(100000);
    let memory=request["grant"]["memoryBytes"].as_u64().unwrap_or(64<<20);
    let mut resident=bytes(&state)?.checked_add(bytes(&model)?).and_then(|v|v.checked_add(input.len()as u64*4+65536+index_bytes+completion_indexes.bytes())).ok_or("E_LANGUAGE_RESOURCE: resident extent")?;
    let mut consumed=0u64;let mut suspension=None;
    if resident>memory{suspension=Some("memory");}
    if suspension.is_none()&&work>0&&resident.saturating_add(input.len()as u64)<=memory{
        let gaps=terminal_gaps(&chart,cancel,memory.saturating_sub(resident).saturating_sub(input.len()as u64))?;
        if !gaps.is_empty(){
            if !state.verified.is_empty(){return Err("E_LANGUAGE_INVARIANT: verified surface contains no acquired terminal cover".into());}
            return Ok(json!({"state":if chart.unsupported.is_empty(){"unresolved"}else{"incomplete-profile"},"interpretations":[],"checkpoint":null,"suspension":null,
                "verificationDiagnostic":null,"policyBoundary":null,"completeSearch":chart.unsupported.is_empty(),"unsupportedDiscontinuousRules":chart.unsupported,
                "completionProof":{"kind":"uncovered-acquired-terminal-bytes","byteSpans":gaps,"expectedMeaningAccessed":false,
                    "reason":"every possible acquired derivation is a composition of these same literal and lexical terminal yields"},
                "progress":{"grantWork":1,"totalWork":state.total_work.saturating_add(1),"chartEntries":state.nodes.len(),"pendingTransitions":0,
                    "verificationCursor":state.verification_cursor,"residentEstimateBytes":resident.saturating_add(input.len()as u64)},
                "completionIndex":{"entries":completion_indexes.entries,"reconstructedEntries":reconstructed_index_entries,"estimatedBytes":completion_indexes.bytes(),"cursorSemantics":"original vector ordinals"},
        "inputDigest":input_digest,"modelRevision":model.revision,"generalLanguageQualified":false,"worldFactsAsserted":false,
                "scanStrategy":if chart.indexed_scans{"exact-category-surface-and-completion-index"}else{"linear-reference"},
                "checkpointAuthority":"host-owned durable cognition; digest detects corruption, not an authorization signature"}));
        }
    }
    while suspension.is_none()&&!state.agenda.is_empty(){
        if cancel.load(Ordering::Acquire){suspension=Some("cancelled");break;}
        if consumed>=work{suspension=Some("work");break;}
        let task=state.agenda.front().unwrap();
        let effects=step(&chart,&state,&completion_indexes,task)?;
        let mut added=0u64;
        for task in &effects.tasks{added=added.saturating_add(bytes(task)?);}
        for key in effects.seen.iter().chain(&effects.seeds){added=added.saturating_add(bytes(key)?);}
        if let Some(node)=&effects.node{added=added.saturating_add(bytes(node)?);if chart.indexed_scans{added=added.saturating_add((node.1.segments.len().max(1)as u64)*(node.1.category.len()as u64+192));}}
        if let Some(waiter)=&effects.waiter{added=added.saturating_add(bytes(waiter)?);if chart.indexed_scans{added=added.saturating_add(waiting_key(&chart,waiter)?.map_or(0,|(category,_,_)|category.len()as u64+192));}}
        let next=resident.saturating_sub(bytes(task)?).saturating_add(added);
        if next>memory{suspension=Some("memory");break;}
        state.agenda.pop_front();state.agenda.extend(effects.tasks);state.seen_items.extend(effects.seen);state.seeded.extend(effects.seeds);
        if let Some((key,node))=effects.node{if chart.indexed_scans{completion_indexes.add_node(&node,state.nodes.len());}state.node_keys.insert(key);state.nodes.push(node);}
        if let Some(waiter)=effects.waiter{if chart.indexed_scans{completion_indexes.add_waiter(&chart,&waiter,state.waiters.len())?;}state.waiters.push(waiter);}
        state.total_work=state.total_work.checked_add(1).ok_or("E_LANGUAGE_RESOURCE: progress counter overflow")?;consumed+=1;resident=next;
    }
    let mut verification_error=None;
    if state.agenda.is_empty() && suspension.is_none(){
        while state.verification_cursor<state.nodes.len(){
            if cancel.load(Ordering::Acquire){suspension=Some("cancelled");break;}
            if consumed>=work{suspension=Some("work");break;}
            let index=state.verification_cursor;let node=&state.nodes[index];
            if node.start!=0||node.end!=input.len()||!node.segments.is_empty()||!chart.roots.contains(&node.category){
                state.verification_cursor+=1;consumed+=1;state.total_work+=1;continue;
            }
            let mut tree_nodes=Vec::new();let(root,meaning)=reconstruct(input,&model,&chart.lexicon,&state.nodes,index,&mut tree_nodes,&mut BTreeSet::new())?;
            let tree=json!({"root":root,"nodes":tree_nodes});
            let replay=match native_realize(&model,tree.clone(),request,cancel,resident,memory){
                Ok(replay)=>replay,
                Err(error) if ["E_RESOURCE","E_BUDGET","E_LIMIT","E_CANCELLED"].iter().any(|prefix|error.starts_with(prefix))=>{
                    suspension=Some("native-verification-resource");verification_error=Some(error);break;
                },Err(error)=>return Err(error),
            };
            if replay["state"]!="realized"||replay["text"]!=input||replay["meaning"]!=meaning{
                state.verification_cursor+=1;consumed+=1;state.total_work+=1;continue;
            }
            let key=digest("control-language-meaning",&meaning)?;
            let result=json!({"meaning":meaning,"tree":tree,"evidence":node.evidence,"cost":node.cost,
                "surfaceReplayed":true,"grammarRevision":model.grammar["revision"],"lexicalFormReplay":replay["lexicalFormReplay"],"proofGrammarView":replay["proofGrammarView"],"nativeAdmission":replay["controlPhysicalAdmission"],"epistemic":"interpreted-source-assertion-not-world-fact"});
            if state.verified.get(&key).is_none_or(|old|old["cost"].as_u64().unwrap_or(u64::MAX)>node.cost){
                let replacement=bytes(&result)?;let previous=state.verified.get(&key).map(bytes).transpose()?.unwrap_or(0);
                if resident.saturating_sub(previous).saturating_add(replacement)>memory{suspension=Some("memory");break;}
                resident=resident.saturating_sub(previous).saturating_add(replacement);state.verified.insert(key,result);
            }
            state.verification_cursor+=1;consumed+=1;state.total_work+=1;
        }
    }
    let complete=state.agenda.is_empty()&&state.verification_cursor>=state.nodes.len();
    let count=state.verified.len();
    let status=if !complete{"suspended"}else if !chart.unsupported.is_empty(){"incomplete-profile"}else{match count{0=>"unresolved",1=>"understood",_=>"ambiguous"}};
    let checkpoint_value=if !complete{seal(&mut state)?;serde_json::to_value(&state).map_err(|e|e.to_string())?}else{Value::Null};
    Ok(json!({"state":status,"interpretations":state.verified.values().collect::<Vec<_>>(),"checkpoint":checkpoint_value,
        "suspension":suspension,"verificationDiagnostic":verification_error,"policyBoundary":policy_boundary(verification_error.as_deref()),"completeSearch":complete&&chart.unsupported.is_empty(),"unsupportedDiscontinuousRules":chart.unsupported,
        "inverseProfile":"ordered-linear-multisegment; discontinuous child identity retained","scanStrategy":if chart.indexed_scans{"exact-category-surface-and-completion-index"}else{"linear-reference"},
        "progress":{"grantWork":consumed,"totalWork":state.total_work,"chartEntries":state.nodes.len(),"pendingTransitions":state.agenda.len(),"verificationCursor":state.verification_cursor,"residentEstimateBytes":resident},
        "completionIndex":{"entries":completion_indexes.entries,"reconstructedEntries":reconstructed_index_entries,"estimatedBytes":completion_indexes.bytes(),"cursorSemantics":"original vector ordinals"},
        "inputDigest":input_digest,"modelRevision":model.revision,"generalLanguageQualified":false,"worldFactsAsserted":false,
        "checkpointAuthority":"host-owned durable cognition; digest detects corruption, not an authorization signature"}))
}
