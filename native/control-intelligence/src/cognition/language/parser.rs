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
    // Only exports participate in the parent's unification. Local rule
    // requirements must nevertheless be attached to the exact replay node.
    features: Features,
    #[serde(default,skip_serializing_if="BTreeMap::is_empty")]
    replay_requirements: Features,
    meaning: Value,
    rule: usize,
    recipe: usize,
    // Alternate exact evidence for a full-input root with the same chart
    // state. Do not feed it back into chart joins.
    #[serde(default,skip_serializing_if="is_false")]
    root_witness_only:bool,
    children: BTreeMap<String, usize>,
    lexeme: Option<String>,
    form: Option<String>,
    lexical_meaning: Option<Value>,
    evidence: Vec<String>,
    cost: u64,
    #[serde(default,skip_serializing_if="Vec::is_empty")]
    segments: Vec<(usize,usize)>,
}

fn is_false(value:&bool)->bool{!*value}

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
struct PreparedForm {
    id:String,
    surface:String,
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
    // Absolute arena IDs, in append order. Missing means legacy or
    // memory-pressure linear verification, never an empty proof frontier.
    #[serde(default,skip_serializing_if="Option::is_none")]
    verification_roots: Option<Vec<usize>>,
    // Older slices may already have discarded root alternatives. Keep
    // their established arena and equivalence policy instead of restarting.
    #[serde(default,skip_serializing_if="is_false")]
    distinct_root_witnesses:bool,
    verified: BTreeMap<String,Value>,
    // Optional evidence-preparation cache, pinned by model/input revision and
    // checkpoint digest. Meaning/evidence are never read from these rows.
    #[serde(default,skip_serializing_if="BTreeMap::is_empty")]
    prepared_forms: BTreeMap<String,Vec<PreparedForm>>,
    // Do not refill and evict on every retry at the same physical grant.
    #[serde(default,skip_serializing_if="Option::is_none")]
    preparation_evicted_at: Option<u64>,
    state_digest: String,
}

struct LexicalChoice {
    category: String, language: String, lexeme: String, form: String,
    text: String, features: Features, meaning: Value, evidence: Vec<String>, cost: u64,
}

// Bucket entries are absolute append-only arena IDs. Cursors and snapshot
// extents remain authoritative, so rebuilds do not depend on hash iteration,
// remap saved cursors or wake waiters that were not yet present.
#[derive(Default)]
struct JoinIndex(BTreeMap<String,BTreeMap<usize,BTreeSet<usize>>>);
impl JoinIndex{
    fn candidate(&self,category:&str,position:usize,cursor:usize,extent:usize)->Option<usize>{
        if cursor>=extent{return None;}
        self.0.get(category)?.get(&position)?.range(cursor..extent).next().copied()
    }
    fn admission(&self,category:&str,position:usize)->u64{
        // Conservative allowance for ordered-tree entries and their buckets.
        64+match self.0.get(category){
            None=>512+category.len() as u64,
            Some(positions) if !positions.contains_key(&position)=>256,
            _=>0,
        }
    }
    fn append(&mut self,category:&str,position:usize,id:usize){
        if let Some(positions)=self.0.get_mut(category){positions.entry(position).or_default().insert(id);}
        else{self.0.insert(category.into(),BTreeMap::from([(position,BTreeSet::from([id]))]));}
    }
}
fn completion_start(node:&Node)->usize{
    node.segments.first().map_or(node.start,|(start,_)|*start)
}
fn waiting_category<'a>(rules:&'a [Value],item:&Item)->Result<&'a str,String>{
    let rule=rules.get(item.rule).ok_or("E_LANGUAGE_CHECKPOINT: waiting production")?;
    let role=atoms(rule,item)?.get(item.dot).and_then(|a|a["child"].as_str())
        .ok_or("E_LANGUAGE_CHECKPOINT: waiting child cursor")?;
    let requirement=array(rule,"children")?.iter().find(|r|r["role"]==role)
        .ok_or("E_LANGUAGE_MODEL: undeclared semantic role")?;
    text(requirement,"category")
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
    active_rules:Vec<usize>,
    lexical_categories:BTreeSet<String>,
    rule_index:BTreeMap<String,Vec<usize>>,
    lexical_index:BTreeMap<(String,u8),Vec<usize>>,
    indexed_scans:bool,
    indexed_join:bool,
    completions:JoinIndex,
    waiting:JoinIndex,
}

#[derive(Default)]
struct Effects {
    tasks: Vec<Task>,
    seen: Vec<String>,
    seeds: Vec<String>,
    node: Option<(String,Option<String>,Node)>,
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

// Keep original rule arrival order within each language/category. A saved
// lexical cursor must see the same acquired forms, even when work is renewed.
fn morphology_plan<'a>(morphology:&'a Value,cancel:&AtomicBool)->Result<BTreeMap<(&'a str,&'a str),Vec<(usize,&'a Value)>>,String>{
    let mut plan=BTreeMap::<_,Vec<_>>::new();
    if morphology["schema"]!="asterion.morphology/1"{return Ok(plan);}
    let mut seen=BTreeSet::new();
    for(index,rule)in array(morphology,"rules")?.iter().enumerate(){
        cancelled(cancel)?;
        let (Some(category),Some(language))=(rule["category"].as_str(),rule["language"].as_str())else{continue;};
        let features=&rule["features"];
        let key=digest("language-morphological-features",features)?;
        if seen.insert((category,language,key)){plan.entry((category,language)).or_default().push((index,features));}
    }
    Ok(plan)
}

struct LexicalPreparation<'a>{
    rows:&'a mut BTreeMap<String,Vec<PreparedForm>>,
    room:u64,
    added:u64,
    work:u64,
    persisted_work:u64,
}

fn lexical_choices(model:&LanguageModel,request:&Value,cancel:&AtomicBool,model_resident:u64,prepared:&mut LexicalPreparation<'_>)->Result<Vec<LexicalChoice>,String>{
    let mut result=Vec::<LexicalChoice>::new();
    let morphology=&model.grammar["morphology"];
    let plan=morphology_plan(morphology,cancel)?;
    // A native morphology request is uniquely identified by this model and
    // (category, language, lemma, feature bundle). Cache only offsets into
    // the already retained choices, not a second copy of native outputs.
    let mut memo=BTreeMap::<(&str,&str,&str,usize),(usize,usize,usize)>::new();
    let memory=request["grant"]["memoryBytes"].as_u64().unwrap_or(64<<20);
    let mut memo_room=memory.saturating_sub(model_resident).saturating_sub(65536);
    let memo_entry=256u64; // conservative ordered-map key and range allowance
    let lexemes=array(&model.grammar,"lexemes")?;
    let mut shared=BTreeSet::new();
    if !plan.is_empty()&&(lexemes.len() as u64).saturating_mul(memo_entry)<=memo_room{
        let mut seen=BTreeSet::new();
        for lexical in lexemes{
            cancelled(cancel)?;
            let (Some(category),Some(language),Some(lemma),Some(id))=(lexical["category"].as_str(),
                lexical["language"].as_str(),lexical["lemma"].as_str(),lexical["id"].as_str())else{continue;};
            if plan.contains_key(&(category,language))&&model.lexical_meanings.get(id).is_some_and(|meanings|!meanings.is_empty()){
                let key=(category,language,lemma);
                if !seen.insert(key){shared.insert(key);}
            }
        }
        memo_room=memo_room.saturating_sub((shared.len() as u64).saturating_mul(memo_entry));
    }
    let mut memo_bytes=0u64;
    for (lexical_index,lexical) in lexemes.iter().enumerate(){
        cancelled(cancel)?;
        let id=text(lexical,"id")?;
        let Some(meanings)=model.lexical_meanings.get(id)else{continue;};
        if meanings.is_empty(){continue;}
        let category=text(lexical,"category")?;
        let language=text(lexical,"language")?;
        let forms=array(lexical,"forms")?;
        let append_form=|result:&mut Vec<LexicalChoice>,form:&str,surface:&str,features:&Features,cost:u64|{
            for meaning in meanings{
                result.push(LexicalChoice{category:category.into(),language:language.into(),
                    lexeme:id.into(),form:form.into(),text:surface.into(),features:features.clone(),
                    meaning:meaning.value.clone(),evidence:meaning.sources.clone(),cost});
            }
        };
        for form in forms{
            append_form(&mut result,text(form,"id")?,text(form,"text")?,&feature_values(&form["features"])?,
                form["cost"].as_u64().ok_or("E_LANGUAGE_MODEL: lexical cost")?);
        }
        let Some(bundles)=plan.get(&(category,language))else{continue;};
        for &(bundle,features) in bundles{
            cancelled(cancel)?;
            // Attested and exceptional forms continue to override productive
            // forms for this full feature bundle in this exact paradigm.
            if forms.iter().any(|form|&form["features"]==features){continue;}
            let key=lexical["lemma"].as_str().filter(|lemma|shared.contains(&(category,language,*lemma)))
                .map(|lemma|(category,language,lemma,bundle));
            if let Some((start,end,stride))=key.and_then(|key|memo.get(&key)).copied(){
                for index in (start..end).step_by(stride){
                    let template=result.get(index).ok_or("E_LANGUAGE_INVARIANT: productive form reuse cursor")?;
                    let (form,surface,features)=(template.form.clone(),template.text.clone(),template.features.clone());
                    append_form(&mut result,&form,&surface,&features,0);
                }
                continue;
            }
            let start=result.len();
            let prepared_key=format!("{lexical_index}:{bundle}");
            let local=if prepared.rows.contains_key(&prepared_key){None}else{
                if prepared.persisted_work>=prepared.work{return Err("E_LANGUAGE_LEXICAL_SLICE: resume prepared forms".into());}
                let derivation=native("text.apply-morphology",json!({"morphology":morphology,"request":{
                    "lemma":lexical["lemma"],"category":lexical["category"],"language":lexical["language"],"features":features}}),request,cancel)?;
                let forms=array(&derivation,"alternatives")?.iter().map(|alternative|Ok(PreparedForm{
                    id:digest("control-productive-parse-form",alternative)?,surface:text(alternative,"text")?.into(),
                })).collect::<Result<Vec<_>,String>>()?;
                let added=bytes(&(&prepared_key,&forms))?;
                if prepared.added.saturating_add(added)<=prepared.room{
                    prepared.added=prepared.added.saturating_add(added);
                    prepared.persisted_work+=1;
                    prepared.rows.insert(prepared_key.clone(),forms);
                    None
                }else{Some(forms)}
            };
            let alternatives=local.as_ref().or_else(||prepared.rows.get(&prepared_key))
                .ok_or("E_LANGUAGE_INVARIANT: productive form preparation")?;
            if !alternatives.is_empty(){
                let features=feature_values(features)?;
                for alternative in alternatives{
                    append_form(&mut result,&alternative.id,&alternative.surface,&features,0);
                }
            }
            if let Some(key)=key{
                let next=memo_bytes.saturating_add(memo_entry);
                if next<=memo_room{memo.insert(key,(start,result.len(),meanings.len()));memo_bytes=next;}
            }
        }
    }
    Ok(result)
}
fn seed_bindings(rule:&Value,requested:&Features)->Option<Features>{
    let mut bindings=Features::new();
    for pattern in [&rule["requires"],&rule["exports"]]{
        for(key,wanted)in requested{
            if let Some(value)=pattern.get(key).and_then(Value::as_str){
                if let Some(variable)=value.strip_prefix('$'){
                    if bindings.get(variable).is_some_and(|old|old!=wanted){return None;}
                    bindings.insert(variable.into(),wanted.clone());
                }else if value!=wanted{return None;}
            }
        }
    }
    Some(bindings)
}

struct RootProfile {
    by_category:BTreeMap<String,Vec<usize>>,
    active_rules:Vec<usize>,
    lexical_categories:BTreeSet<String>,
}
fn root_profile(model:&LanguageModel,rules:&[Value],roots:&[String],requested:&Features)->Result<RootProfile,String>{
    let mut by_category=BTreeMap::<String,Vec<usize>>::new();
    for(index,rule)in rules.iter().enumerate(){
        if model.rule_meanings.get(text(rule,"id")?).is_some_and(|recipes|!recipes.is_empty())&&seed_bindings(rule,requested).is_some(){
            by_category.entry(text(rule,"category")?.into()).or_default().push(index);
        }
    }
    // Static overapproximation: feature-compatible productions reachable
    // through declared child categories. Keep unsupported reachable rules
    // here so an incomplete inverse still cannot claim complete search.
    let mut entered=BTreeSet::<String>::new();
    let mut pending=roots.to_vec();let mut active_rules=Vec::new();let mut lexical_categories=BTreeSet::new();
    while let Some(category)=pending.pop(){
        if !entered.insert(category.clone()){continue;}
        let Some(indices)=by_category.get(&category)else{continue;};
        let mut has_lexical=false;
        for &index in indices{
            active_rules.push(index);
            let rule=&rules[index];
            for child in array(rule,"children")?{pending.push(text(child,"category")?.into());}
            has_lexical|=array(rule,"segments")?.iter().filter_map(Value::as_array).flatten().any(|a|a["lexical"]==true);
        }
        if has_lexical{lexical_categories.insert(category);}
    }
    by_category.retain(|category,_|entered.contains(category));
    active_rules.sort_unstable();
    Ok(RootProfile{by_category,active_rules,lexical_categories})
}

fn validate_inverse(rules:&[Value],active:&[usize])->Result<Vec<String>,String>{
    // Only a cycle reachable under this request can block its inverse.
    let mut unary=BTreeMap::<&str,Vec<&str>>::new();let mut indegree=BTreeMap::<&str,usize>::new();
    let mut unsupported=Vec::new();
    for &index in active {
        let rule=&rules[index];
        if !inverse_supported(rule)?{unsupported.push(text(rule,"id")?.into());continue;}
        let consuming=array(rule,"segments")?.iter().filter_map(Value::as_array).flatten().any(|a|a["lexical"]==true||a["text"].as_str().is_some_and(|s|!s.is_empty()));
        let children=array(rule,"children")?;
        if !consuming && children.is_empty(){return Err("E_LANGUAGE_GRAMMAR: empty ungrounded production has no finite inverse evidence".into());}
        if !consuming&&children.len()==1 {
            let category=text(rule,"category")?;let child=text(&children[0],"category")?;
            unary.entry(category).or_default().push(child);
            indegree.entry(category).or_insert(0);
            *indegree.entry(child).or_default()+=1;
        }
    }
    let mut ready=indegree.iter().filter_map(|(&category,&incoming)|(incoming==0).then_some(category)).collect::<Vec<_>>();
    let mut visited=0;
    while let Some(category)=ready.pop(){
        visited+=1;
        if let Some(children)=unary.get(category){
            for &child in children{
                let incoming=indegree.get_mut(child).ok_or("E_LANGUAGE_INVARIANT: unary dependency")?;
                *incoming-=1;if *incoming==0{ready.push(child);}
            }
        }
    }
    if visited!=indegree.len(){
        return Err("E_LANGUAGE_GRAMMAR: nonconsuming recursive semantic cycle; revise acquired grammar or provide disambiguating evidence".into());
    }
    Ok(unsupported)
}

fn advance_child(chart:&Chart<'_>,state:&Checkpoint,item:&Item,node:&Node,index:usize)->Result<Option<Item>,String>{
    let rule=&chart.rules[item.rule];let Some(atom)=atoms(rule,item)?.get(item.dot)else{return Ok(None);};
    let Some(role)=atom["child"].as_str()else{return Ok(None);};
    let requirement=array(rule,"children")?.iter().find(|r|r["role"]==role).ok_or("E_LANGUAGE_MODEL: undeclared semantic role")?;
    let segment=atom["segment"].as_u64().ok_or("E_LANGUAGE_MODEL: exact child segment")? as usize;
    let Some((start,end))=node_segment(node,segment)else{return Ok(None);};
    if node.root_witness_only||start!=item.position||end<=start||requirement["category"]!=node.category{return Ok(None);}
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
            if rule["category"]!=category||!inverse_supported(rule)?||
                chart.model.rule_meanings.get(text(rule,"id")?).is_none_or(|recipes|recipes.is_empty()){return Ok(());}
            let Some(bindings)=seed_bindings(rule,&chart.requested_features)else{return Ok(());};
            enqueue(out,state,Item{rule:index,origin:position,position,dot:0,bindings,children:BTreeMap::new(),segments:Vec::new(),segment_origin:None,
                lexeme:None,form:None,lexical_meaning:None,evidence:Vec::new(),cost:rule["cost"].as_u64().ok_or("E_LANGUAGE_MODEL: grammar cost")?})
}

// Return (viable next segment start, next absolute gap cursor). Skip only
// positions which the very first consuming atom is guaranteed to reject.
// A saved linear gap cursor has the same meaning after switching strategies.
fn gap_choice(chart:&Chart<'_>,state:&Checkpoint,item:&Item,cursor:usize)->Result<(Option<usize>,Option<usize>),String>{
    let tail=chart.input.get(cursor..).ok_or("E_LANGUAGE_CHECKPOINT: segmented source character boundary")?;
    let Some(first)=tail.chars().next() else{return Ok((None,None));};
    if chart.indexed_scans{
        let rule=chart.rules.get(item.rule).ok_or("E_LANGUAGE_CHECKPOINT: gap production")?;
        let next=array(rule,"segments")?.get(item.segments.len()+1).and_then(Value::as_array)
            .ok_or("E_LANGUAGE_CHECKPOINT: gap yield segment")?;
        if let Some(atom)=next.iter().find(|atom|atom["text"].as_str()!=Some("")){
            if let Some(literal)=atom["text"].as_str(){
                if literal.len()>tail.len(){return Ok((None,None));}
                // Finish at most this many source starts per transition; retain
                // the trailing overlap so a literal crossing the window is found.
                let mut limit=tail.len().min(4096);
                while !tail.is_char_boundary(limit){limit-=1;}
                let mut end=limit.saturating_add(literal.len()-1).min(tail.len());
                while !tail.is_char_boundary(end){end-=1;}
                if let Some(offset)=tail[..end].find(literal).filter(|at|*at<limit){
                    let at=cursor+offset;
                    let width=literal.chars().next().ok_or("E_LANGUAGE_MODEL: empty gap anchor")?.len_utf8();
                    return Ok((Some(at),Some(at+width).filter(|next|*next<chart.input.len())));
                }
                return Ok((None,(limit<tail.len()).then_some(cursor+limit)));
            }
            if let Some(&child)=atom["child"].as_str().and_then(|role|item.children.get(role)){
                let node=state.nodes.get(child).ok_or("E_LANGUAGE_CHECKPOINT: selected segmented child")?;
                let segment=atom["segment"].as_u64().ok_or("E_LANGUAGE_MODEL: exact child segment")? as usize;
                let start=node_segment(node,segment).filter(|&(start,end)|start>=cursor&&end>start&&end<=chart.input.len())
                    .map(|(start,_)|start);
                return Ok((start,None));
            }
        }
    }
    Ok((Some(cursor),Some(cursor+first.len_utf8())))
}

fn step(chart:&Chart<'_>,state:&Checkpoint,task:&Task)->Result<Effects,String>{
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
                    out.waiter=Some(item.clone());out.tasks.push(Task::Children{item:item.clone(),cursor:0,extent:state.nodes.len()});
                }else{return Err("E_LANGUAGE_MODEL: unknown yield atom".into());}
            }
        },
        Task::Gap{item,cursor}=>{
            if *cursor>=chart.input.len(){return Ok(out);}
            let (start,following)=gap_choice(chart,state,item,*cursor)?;
            if let Some(next)=following{out.tasks.push(Task::Gap{item:item.clone(),cursor:next});}
            if let Some(start)=start{
                let mut next=item.clone();next.segments.push((item.segment_origin.unwrap_or(item.origin),item.position));
                next.position=start;next.segment_origin=Some(start);next.dot=0;enqueue(&mut out,state,next)?;
            }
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
            next.lexical_meaning=Some(choice.meaning.clone());next.evidence.extend(choice.evidence.iter().cloned());
            next.cost=next.cost.checked_add(choice.cost).ok_or("E_LANGUAGE_RESOURCE: lexical derivation cost overflow")?;
            enqueue(&mut out,state,next)?;
        },
        Task::Children{item,cursor,extent}=>{
            if *cursor>=*extent{return Ok(out);}
            // Waiting items have not selected a child. advance_child accepts
            // only segment zero for that first match, even for gapped nodes.
            let selected=if chart.indexed_join{
                chart.completions.candidate(waiting_category(chart.rules,item)?,item.position,*cursor,*extent)
            }else{Some(*cursor)};
            let Some(selected)=selected else{return Ok(out);};
            let node=state.nodes.get(selected).ok_or("E_LANGUAGE_CHECKPOINT: completion cursor")?;
            out.tasks.push(Task::Children{item:item.clone(),cursor:selected+1,extent:*extent});
            if let Some(next)=advance_child(chart,state,item,node,selected)?{enqueue(&mut out,state,next)?;}
        },
        Task::Wake{node,cursor,extent}=>{
            if *cursor>=*extent{return Ok(out);}
            let value=state.nodes.get(*node).ok_or("E_LANGUAGE_CHECKPOINT: completion identity")?;
            let selected=if chart.indexed_join{
                chart.waiting.candidate(&value.category,completion_start(value),*cursor,*extent)
            }else{Some(*cursor)};
            let Some(selected)=selected else{return Ok(out);};
            let item=state.waiters.get(selected).ok_or("E_LANGUAGE_CHECKPOINT: waiter cursor")?;
            out.tasks.push(Task::Wake{node:*node,cursor:selected+1,extent:*extent});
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
            let Some(mut replay_requirements)=resolve_features(&rule["requires"],&item.bindings)?else{return Ok(out);};
            if replay_requirements.iter().any(|(key,value)|features.get(key).is_some_and(|v|v!=value)){return Ok(out);}
            replay_requirements.retain(|key,_|!features.contains_key(key));
            if replay_requirements.iter().any(|(key,value)|!chart.model.grammar["featureDomains"].get(key)
                .and_then(Value::as_array).is_some_and(|domain|domain.iter().any(|candidate|candidate==value.as_str()))){return Ok(out);}
            let complete_features=(!replay_requirements.is_empty()).then(||{
                let mut complete=features.clone();complete.extend(replay_requirements.clone());complete
            });
            let proof_features=complete_features.as_ref().unwrap_or(&features);
            if correspondence.features.iter().any(|(key,value)|proof_features.get(key)!=Some(value)){return Ok(out);}
            if chart.requested_features.iter().any(|(key,value)|proof_features.get(key).is_some_and(|v|v!=value)){return Ok(out);}
            if array(rule,"children")?.len()!=item.children.len(){return Ok(out);}
            for(role,index)in &item.children{
                let child=state.nodes.get(*index).ok_or("E_LANGUAGE_CHECKPOINT: segmented meaning dependency")?;
                let referenced=array(rule,"segments")?.iter().filter_map(Value::as_array).flatten().filter(|atom|atom["child"]==*role).count();
                if referenced!=child.segments.len().max(1){return Ok(out);}
            }
            let child_meanings=item.children.iter().map(|(role,index)|{
                Ok((role.clone(),state.nodes.get(*index).ok_or("E_LANGUAGE_CHECKPOINT: meaning dependency")?.meaning.clone()))
            }).collect::<Result<BTreeMap<_,_>,String>>()?;
            if !ordering::allows(chart.model,text(rule,"category")?,proof_features,&correspondence.value,&child_meanings){return Ok(out);}
            let meaning=instantiate(&correspondence.value,&child_meanings,item.lexical_meaning.as_ref())?;
            let mut segments=item.segments.clone();if !segments.is_empty(){segments.push((item.segment_origin.unwrap_or(item.origin),item.position));}
            let mut identity=json!({"category":rule["category"],"start":item.origin,"end":item.position,"features":features,"meaning":meaning});
            if !segments.is_empty(){identity["segments"]=json!(segments);}
            let key=digest("control-language-chart-node",&identity)?;
            let represented=state.node_keys.contains(&key);
            let root=state.distinct_root_witnesses&&segments.is_empty()&&item.origin==0
                &&item.position==chart.input.len()&&chart.roots.iter().any(|category|rule["category"]==category.as_str());
            if represented&&!root{return Ok(out);}
            let mut evidence=item.evidence.clone();evidence.extend(correspondence.sources.iter().cloned());evidence.sort();evidence.dedup();
            let witness=if root{
                // Semantic identity is sufficient for chart joins, not for
                // independent native replay or choosing the cheaper proof.
                // Keep one copy of each concrete root witness in arrival order.
                let mut identity=json!({
                    "state":key,"rule":item.rule,"recipe":cursor,"children":item.children,"lexeme":item.lexeme,
                    "form":item.form,"lexicalMeaning":item.lexical_meaning,"evidence":evidence,"cost":item.cost,
                });
                if !replay_requirements.is_empty(){identity["requires"]=json!(replay_requirements);}
                let witness=digest("control-language-chart-root-witness",&identity)?;
                if state.node_keys.contains(&witness){return Ok(out);}
                Some(witness)
            }else{None};
            let node=Node{category:text(rule,"category")?.into(),start:item.origin,end:item.position,features,replay_requirements,meaning,rule:item.rule,recipe:*cursor,
                root_witness_only:represented,children:item.children.clone(),lexeme:item.lexeme.clone(),form:item.form.clone(),
                lexical_meaning:item.lexical_meaning.clone(),evidence,cost:item.cost,segments};
            if !represented{out.tasks.push(Task::Wake{node:state.nodes.len(),cursor:0,extent:state.waiters.len()});}
            out.node=Some((key,witness,node));
        },
    }
    Ok(out)
}

fn restore_join(chart:&mut Chart<'_>,state:&Checkpoint,available:u64,cancel:&AtomicBool)->Result<u64,String>{
    let mut admitted=0u64;
    let mut completions=JoinIndex::default();
    let mut waiting=JoinIndex::default();
    for(id,node)in state.nodes.iter().enumerate(){
        if cancel.load(Ordering::Acquire){return Ok(0);}
        if node.root_witness_only{continue;}
        let start=completion_start(node);
        admitted=admitted.saturating_add(completions.admission(&node.category,start));
        if admitted>available{return Ok(0);}
        completions.append(&node.category,start,id);
    }
    for(id,item)in state.waiters.iter().enumerate(){
        if cancel.load(Ordering::Acquire){return Ok(0);}
        let category=waiting_category(chart.rules,item)?;
        admitted=admitted.saturating_add(waiting.admission(category,item.position));
        if admitted>available{return Ok(0);}
        waiting.append(category,item.position,id);
    }
    chart.completions=completions;chart.waiting=waiting;chart.indexed_join=true;
    Ok(admitted)
}

fn bytes<T:Serialize>(value:&T)->Result<u64,String>{
    Ok((serde_json::to_vec(value).map_err(|e|e.to_string())?.len() as u64).saturating_mul(4).saturating_add(256))
}

// An exact terminal prefix trie avoids scanning the full surface catalogue
// for each input offset. Zero links denote absence; node zero is the root.
#[derive(Default)]
struct TerminalPrefix{
    first_child:usize,
    sibling:usize,
    byte:u8,
    terminal:bool,
}
fn terminal_child(trie:&[TerminalPrefix],parent:usize,byte:u8)->usize{
    let mut child=trie[parent].first_child;
    while child!=0&&trie[child].byte!=byte{child=trie[child].sibling;}
    child
}
fn add_terminal(trie:&mut Vec<TerminalPrefix>,surface:&str,limit:usize)->bool{
    if surface.is_empty(){return true;}
    let mut parent=0;
    for byte in surface.bytes(){
        let mut child=terminal_child(trie,parent,byte);
        if child==0{
            if trie.len()>=limit{return false;}
            child=trie.len();
            let sibling=trie[parent].first_child;
            trie.push(TerminalPrefix{byte,sibling,first_child:0,terminal:false});
            trie[parent].first_child=child;
        }
        parent=child;
    }
    trie[parent].terminal=true;
    true
}

/// Exact byte tiling is necessary but is not grammatical or semantic
/// coverage. Keep the union for gap diagnostics, but never let overlapping
/// hits supply evidence for reaching a byte that no concatenation reaches.
fn terminal_impossibility(chart:&Chart,available:u64,cancel:&AtomicBool)->Result<Option<(Value,u64)>,String>{
    let input=chart.input;
    // Allow room for the reachability map, doubled gap-vector capacity, and
    // small working allocations. Admit trie storage before adding each node.
    let scratch=(input.len() as u64).saturating_mul(1+2*std::mem::size_of::<(usize,usize)>() as u64)
        .saturating_add(1024);
    let per_node=2*std::mem::size_of::<TerminalPrefix>() as u64;
    let limit=(available.saturating_sub(scratch)/per_node).min(usize::MAX as u64) as usize;
    if limit==0{return Ok(None);}
    let mut trie=vec![TerminalPrefix::default()];
    for choice in &chart.lexicon{
        if cancel.load(Ordering::Acquire){return Ok(None);}
        if chart.lexical_categories.contains(&choice.category)&&!chart.language.is_some_and(|language|choice.language!=language)&&
            !add_terminal(&mut trie,&choice.text,limit){return Ok(None);}
    }
    for &index in &chart.active_rules{
        let rule=&chart.rules[index];
        if cancel.load(Ordering::Acquire){return Ok(None);}
        for segment in array(rule,"segments")?{
            for atom in segment.as_array().ok_or("E_LANGUAGE_MODEL: terminal yield")?{
                if let Some(literal)=atom["text"].as_str(){
                    if !add_terminal(&mut trie,literal,limit){return Ok(None);}
                }
            }
        }
    }
    let mut reachable=vec![false;input.len()+1];reachable[0]=true;
    let mut farthest=0usize;
    let mut covered_until=0usize;
    let mut gaps=Vec::new();
    let mut gap_start=None;
    for(offset,character)in input.char_indices(){
        if cancel.load(Ordering::Acquire){return Ok(None);}
        let mut node=0;
        for(relative,&byte)in input.as_bytes()[offset..].iter().enumerate(){
            node=terminal_child(&trie,node,byte);
            if node==0{break;}
            if trie[node].terminal{
                let end=offset+relative+1;
                covered_until=covered_until.max(end);
                if reachable[offset]{
                    reachable[end]=true;
                    farthest=farthest.max(end);
                }
            }
        }
        if reachable[input.len()]{return Ok(None);}
        if offset>=covered_until&&!character.is_whitespace(){
            if gap_start.is_none(){gap_start=Some(offset);}
        }else if let Some(start)=gap_start.take(){gaps.push((start,offset));}
    }
    if reachable[input.len()]{return Ok(None);}
    if let Some(start)=gap_start{gaps.push((start,input.len()));}
    let proof=if gaps.is_empty(){
        json!({"kind":"no-complete-acquired-terminal-tiling","matchedPrefixBytes":farthest,
            "unmatchedSuffix":[farthest,input.len()],"expectedMeaningAccessed":false,"coverageScope":"requested-root-reachable-productions",
            "reason":"overlapping terminal occurrences do not form an exact, nonoverlapping path through the input"})
    }else{
        json!({"kind":"uncovered-acquired-terminal-bytes","byteSpans":gaps,"matchedPrefixBytes":farthest,
            "expectedMeaningAccessed":false,"coverageScope":"requested-root-reachable-productions","reason":"every complete acquired derivation is composed of exact literal and lexical terminal yields"})
    };
    Ok(Some((proof,scratch.saturating_add((trie.len() as u64).saturating_mul(per_node)))))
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
        verification_cursor:0,verification_roots:(request["referenceLinearScans"]!=true).then(Vec::new),
        distinct_root_witnesses:true,verified:BTreeMap::new(),prepared_forms:BTreeMap::new(),preparation_evicted_at:None,state_digest:String::new()})
}

fn reconstruct(model:&LanguageModel,lexicon:&[LexicalChoice],nodes:&[Node],index:usize,out:&mut Vec<Value>,visiting:&mut BTreeSet<usize>)->Result<(String,Value),String>{
    if !visiting.insert(index){return Err("E_LANGUAGE_CHECKPOINT: cyclic parse derivation".into());}
    let node=nodes.get(index).ok_or("E_LANGUAGE_CHECKPOINT: parse identity")?;
    let rule=array(&model.grammar,"rules")?.get(node.rule).ok_or("E_LANGUAGE_CHECKPOINT: parse rule")?;
    let correspondence=model.rule_meanings.get(text(rule,"id")?).and_then(|c|c.get(node.recipe)).ok_or("E_LANGUAGE_CHECKPOINT: semantic correspondence")?;
    let mut edges=Vec::new();let mut meanings=BTreeMap::new();
    for(role,child)in &node.children{
        if *child>=index{return Err("E_LANGUAGE_CHECKPOINT: parse dependency must precede its parent".into());}
        let(id,meaning)=reconstruct(model,lexicon,nodes,*child,out,visiting)?;edges.push(json!({"role":role,"id":id}));meanings.insert(role.clone(),meaning);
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
            json!({"id":choice.form,"features":choice.features,"text":choice.text})
        },
        (None,None)=>Value::Null,
        _=>return Err("E_LANGUAGE_CHECKPOINT: lexical identity and selected form must agree".into()),
    };
    let meaning=instantiate(&correspondence.value,&meanings,node.lexical_meaning.as_ref())?;
    if meaning!=node.meaning{return Err("E_LANGUAGE_CHECKPOINT: semantic replay mismatch".into());}
    let id=format!("node-{}",out.len());
    let mut features=node.features.clone();
    for(key,value)in &node.replay_requirements{
        if !rule["requires"].get(key).and_then(Value::as_str).is_some_and(|pattern|pattern.starts_with('
    out.push(json!({"id":id,"category":node.category,"features":features,"children":edges,"lexeme":node.lexeme,"event":null,
        "controlRecipe":node.recipe,"controlLexicalMeaning":node.lexical_meaning,"controlLexicalForm":selected_form}));
    visiting.remove(&index);Ok((id,meaning))
}

fn replay_root(node:&Node,input_len:usize,roots:&[String])->bool{
    node.start==0&&node.end==input_len&&node.segments.is_empty()&&roots.contains(&node.category)
}
fn drop_verification_index(state:&mut Checkpoint,resident:&mut u64,index_bytes:&mut u64)->bool{
    if *index_bytes==0{return false;}
    state.verification_roots=None;
    *resident=resident.saturating_sub(*index_bytes);*index_bytes=0;
    true
}
fn drop_preparation(state:&mut Checkpoint,resident:&mut u64,cache_bytes:&mut u64,memory:u64)->bool{
    if state.prepared_forms.is_empty(){return false;}
    state.prepared_forms.clear();
    *resident=resident.saturating_sub(*cache_bytes);*cache_bytes=0;
    if state.preparation_evicted_at.is_none(){*resident=resident.saturating_add(128);}
    state.preparation_evicted_at=Some(state.preparation_evicted_at.map_or(memory,|previous|previous.max(memory)));
    true
}
fn discard_preparation_if_needed(state:&mut Checkpoint,resident:&mut u64,cache_bytes:&mut u64,memory:u64){
    if *resident>memory{drop_preparation(state,resident,cache_bytes,memory);}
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
    let RootProfile{by_category:rule_index,active_rules,lexical_categories}=root_profile(&model,rules,&roots,&requested_features)?;
    let unsupported=validate_inverse(rules,&active_rules)?;
    let scope_bytes=(active_rules.capacity() as u64).saturating_mul(8)
        .saturating_add(lexical_categories.iter().map(|name|name.len() as u64+128).sum::<u64>())
        .saturating_add(rule_index.iter().map(|(name,indices)|name.len() as u64+indices.capacity() as u64*8+128).sum::<u64>());
    let model_resident=bytes(&model)?;
    let mut state=checkpoint(request,&input_digest,&model,&roots)?;
    let work=request["grant"]["work"].as_u64().unwrap_or(100000);
    let memory=request["grant"]["memoryBytes"].as_u64().unwrap_or(64<<20);
    let mut cache_bytes=if state.prepared_forms.is_empty(){0}else{bytes(&state.prepared_forms)?.saturating_sub(bytes(&json!({}))?)};
    let mut verification_index_bytes=state.verification_roots.as_ref().map(bytes).transpose()?.unwrap_or(0)
        .saturating_sub(bytes(&Vec::<usize>::new())?);
    let mut resident=bytes(&state)?.checked_add(model_resident).and_then(|v|v.checked_add(input.len()as u64*4+65536+scope_bytes))
        .ok_or("E_LANGUAGE_RESOURCE: resident extent")?;
    discard_preparation_if_needed(&mut state,&mut resident,&mut cache_bytes,memory);
    if resident>memory{drop_verification_index(&mut state,&mut resident,&mut verification_index_bytes);}
    let mut consumed=0u64;let mut suspension=None;let mut verification_error=None;
    let pending=!state.agenda.is_empty()||state.verification_cursor<state.nodes.len();
    let chart_untouched=state.nodes.is_empty()&&state.seen_items.is_empty();
    let mut lexicon=Vec::new();
    if pending{
        if resident>memory{suspension=Some("memory");}
        else if cancel.load(Ordering::Acquire){suspension=Some("cancelled");}
        else if work==0{suspension=Some("work");}
        else{
            let room=if state.preparation_evicted_at.is_some_and(|previous|memory<=previous){0}else{memory.saturating_sub(resident)};
            let mut prepared=LexicalPreparation{rows:&mut state.prepared_forms,room,added:0,work,persisted_work:0};
            let result=lexical_choices(&model,request,cancel,model_resident,&mut prepared);
            resident=resident.saturating_add(prepared.added);
            cache_bytes=cache_bytes.saturating_add(prepared.added);
            consumed=prepared.persisted_work;
            state.total_work=state.total_work.checked_add(consumed).ok_or("E_LANGUAGE_RESOURCE: progress counter overflow")?;
            match result{
                Ok(choices)=>lexicon=choices,
                Err(error) if error.starts_with("E_LANGUAGE_LEXICAL_SLICE")=>{suspension=Some("work");},
                Err(error) if ["E_RESOURCE","E_BUDGET","E_LIMIT","E_CANCELLED"].iter().any(|prefix|error.starts_with(prefix))=>{
                    suspension=Some(if error.starts_with("E_CANCELLED"){"cancelled"}else{"native-lexical-preparation-resource"});
                    verification_error=Some(error);
                },
                Err(error)=>return Err(error),
            }
        }
    }
    let mut lexical_index=BTreeMap::<(String,u8),Vec<usize>>::new();
    if !state.agenda.is_empty()&&suspension.is_none(){
        for(index,choice)in lexicon.iter().enumerate(){if lexical_categories.contains(&choice.category)&&!language.is_some_and(|lang|lang!=choice.language){
            if let Some(first)=choice.text.as_bytes().first(){lexical_index.entry((choice.category.clone(),*first)).or_default().push(index);}
        }}
    }
    let index_bytes=lexical_index.values().map(|v|v.capacity()as u64*8+160).sum::<u64>();
    resident=resident.saturating_add(index_bytes);
    discard_preparation_if_needed(&mut state,&mut resident,&mut cache_bytes,memory);
    if resident>memory{drop_verification_index(&mut state,&mut resident,&mut verification_index_bytes);}
    if pending&&suspension.is_none()&&resident>memory{suspension=Some("memory");}
    let mut chart=Chart{model:&model,rules,input,language,requested_features,roots,lexicon,unsupported,active_rules,lexical_categories,rule_index,lexical_index,
        indexed_scans:request["referenceLinearScans"]!=true,indexed_join:false,completions:JoinIndex::default(),waiting:JoinIndex::default()};
    // The acquired model and input digest are pinned across resumes. Once
    // chart work has started, repeating this necessary check cannot help it.
    if pending&&suspension.is_none()&&consumed<work&&chart_untouched{
        if let Some((proof,scratch))=terminal_impossibility(&chart,memory.saturating_sub(resident),cancel)?{
            if !state.verified.is_empty(){return Err("E_LANGUAGE_INVARIANT: verified surface has no acquired terminal tiling".into());}
            return Ok(json!({"state":if chart.unsupported.is_empty(){"unresolved"}else{"incomplete-profile"},"interpretations":[],"checkpoint":null,"suspension":null,
                "verificationDiagnostic":null,"policyBoundary":null,"completeSearch":chart.unsupported.is_empty(),"unsupportedDiscontinuousRules":chart.unsupported,
                "completionProof":proof,
                "progress":{"grantWork":consumed.saturating_add(1),"totalWork":state.total_work.saturating_add(1),"chartEntries":state.nodes.len(),"pendingTransitions":0,
                    "verificationCursor":state.verification_cursor,"residentEstimateBytes":resident.saturating_add(scratch)},
                "inputDigest":input_digest,"modelRevision":model.revision,"generalLanguageQualified":false,"worldFactsAsserted":false,
                "scanStrategy":if chart.indexed_scans{"exact-category-and-surface-index"}else{"linear-reference"},
                "checkpointAuthority":"host-owned durable cognition; digest detects corruption, not an authorization signature"}));
        }
    }
    let mut join_bytes=0;
    if chart.indexed_scans&&suspension.is_none()&&consumed<work&&!state.agenda.is_empty(){
        join_bytes=restore_join(&mut chart,&state,memory.saturating_sub(resident),cancel)?;
        resident=resident.saturating_add(join_bytes);
    }
    let started_with_join=chart.indexed_join;
    while suspension.is_none()&&!state.agenda.is_empty(){
        if cancel.load(Ordering::Acquire){suspension=Some("cancelled");break;}
        if consumed>=work{suspension=Some("work");break;}
        let task=state.agenda.front().unwrap();
        let effects=step(&chart,&state,task)?;
        let mut added=0u64;
        for task in &effects.tasks{added=added.saturating_add(bytes(task)?);}
        for key in effects.seen.iter().chain(&effects.seeds){added=added.saturating_add(bytes(key)?);}
        if let Some(node)=&effects.node{
            // The tuple includes the optional digest string; reserve the
            // additional ordered-set entry that will retain it.
            added=added.saturating_add(bytes(node)?);
            if node.1.is_some(){added=added.saturating_add(128);}
        }
        if let Some(waiter)=&effects.waiter{added=added.saturating_add(bytes(waiter)?);}
        let new_replay_root=state.verification_roots.is_some()&&effects.node.as_ref()
            .is_some_and(|(_,_,node)|replay_root(node,input.len(),&chart.roots));
        // Reserve capacity and serialized decimal ID overhead before append.
        let verification_added=if new_replay_root{128}else{0};
        added=added.saturating_add(verification_added);
        let waiter_category=if chart.indexed_join{
            effects.waiter.as_ref().map(|waiter|waiting_category(chart.rules,waiter)).transpose()?
        }else{None};
        let mut join_added=0u64;
        if chart.indexed_join{
            if let Some((_,_,node))=&effects.node{
                if !node.root_witness_only{
                    join_added=join_added.saturating_add(chart.completions.admission(&node.category,completion_start(node)));
                }
            }
            if let (Some(waiter),Some(category))=(&effects.waiter,waiter_category){
                join_added=join_added.saturating_add(chart.waiting.admission(category,waiter.position));
            }
        }
        let next=resident.saturating_sub(bytes(task)?).saturating_add(added).saturating_add(join_added);
        if next>memory{
            if chart.indexed_join{
                // Cache pressure must not suspend an otherwise admissible task.
                chart.indexed_join=false;chart.completions=JoinIndex::default();chart.waiting=JoinIndex::default();
                resident=resident.saturating_sub(join_bytes);join_bytes=0;continue;
            }
            if drop_preparation(&mut state,&mut resident,&mut cache_bytes,memory){continue;}
            if drop_verification_index(&mut state,&mut resident,&mut verification_index_bytes)||new_replay_root{
                // An initially empty optional index also need not block the first root.
                state.verification_roots=None;continue;
            }
            suspension=Some("memory");break;
        }
        state.agenda.pop_front();state.agenda.extend(effects.tasks);state.seen_items.extend(effects.seen);state.seeded.extend(effects.seeds);
        if let Some((key,witness,node))=effects.node{
            let id=state.nodes.len();
            if chart.indexed_join&&!node.root_witness_only{chart.completions.append(&node.category,completion_start(&node),id);}
            if new_replay_root{
                state.verification_roots.as_mut().ok_or("E_LANGUAGE_INVARIANT: root index admission")?.push(id);
                verification_index_bytes=verification_index_bytes.saturating_add(verification_added);
            }
            state.node_keys.insert(key);
            if let Some(witness)=witness{state.node_keys.insert(witness);}
            state.nodes.push(node);
        }
        if let Some(waiter)=effects.waiter{
            if let Some(category)=waiter_category{chart.waiting.append(category,waiter.position,state.waiters.len());}
            state.waiters.push(waiter);
        }
        join_bytes=join_bytes.saturating_add(join_added);
        state.total_work=state.total_work.checked_add(1).ok_or("E_LANGUAGE_RESOURCE: progress counter overflow")?;consumed+=1;resident=next;
    }
    let completion_strategy=match (started_with_join,chart.indexed_join){
        (true,true)=>"arrival-ordered-category-offset-buckets",
        (true,false)=>"indexed-then-linear",
        _=>"linear-reference",
    };
    // Replay needs the chart's arenas, not the transient search indexes.
    chart.completions=JoinIndex::default();chart.waiting=JoinIndex::default();
    resident=resident.saturating_sub(join_bytes);
    if state.agenda.is_empty() && suspension.is_none(){
        // Search-only structures are not needed by native proof replay.
        chart.rule_index.clear();chart.lexical_index.clear();chart.active_rules=Vec::new();chart.lexical_categories.clear();
        resident=resident.saturating_sub(scope_bytes.saturating_add(index_bytes));
        while state.verification_cursor<state.nodes.len(){
            if cancel.load(Ordering::Acquire){suspension=Some("cancelled");break;}
            if let Some(roots)=state.verification_roots.as_ref().filter(|_|chart.indexed_scans){
                let next=roots.partition_point(|id|*id<state.verification_cursor);
                if let Some(&id)=roots.get(next){
                    if !state.nodes.get(id).is_some_and(|node|replay_root(node,input.len(),&chart.roots)){
                        return Err("E_LANGUAGE_CHECKPOINT: invalid verification root".into());
                    }
                    state.verification_cursor=id;
                }else{state.verification_cursor=state.nodes.len();break;}
            }
            if consumed>=work{suspension=Some("work");break;}
            let index=state.verification_cursor;let node=&state.nodes[index];
            if !replay_root(node,input.len(),&chart.roots){
                state.verification_cursor+=1;consumed+=1;state.total_work+=1;continue;
            }
            let mut tree_nodes=Vec::new();let(root,meaning)=reconstruct(&model,&chart.lexicon,&state.nodes,index,&mut tree_nodes,&mut BTreeSet::new())?;
            // Reconstruction above independently checks the exact resolved
            // meaning against this derivation. An already replayed equal or
            // cheaper proof of that very meaning cannot be improved by this
            // root, and cannot hide a separate interpretation.
            let key=digest("control-language-meaning",&meaning)?;
            if state.verified.get(&key).is_some_and(|proof|
                proof["meaning"]==meaning&&proof["surfaceReplayed"]==true&&proof["grammarRevision"]==model.grammar["revision"]&&
                proof["cost"].as_u64().is_some_and(|cost|cost<=node.cost)){
                state.verification_cursor+=1;consumed+=1;state.total_work+=1;continue;
            }
            let tree=json!({"root":root,"nodes":tree_nodes});
            let replay=match native_realize(&model,tree.clone(),request,cancel,resident,memory){
                Ok(replay)=>replay,
                Err(error) if ["E_RESOURCE","E_BUDGET","E_LIMIT","E_CANCELLED"].iter().any(|prefix|error.starts_with(prefix))=>{
                    if !error.starts_with("E_CANCELLED"){
                        let released=drop_preparation(&mut state,&mut resident,&mut cache_bytes,memory);
                        if drop_verification_index(&mut state,&mut resident,&mut verification_index_bytes)||released{continue;}
                    }
                    suspension=Some("native-verification-resource");verification_error=Some(error);break;
                },Err(error)=>return Err(error),
            };
            if replay["state"]!="realized"||replay["text"]!=input||replay["meaning"]!=meaning{
                state.verification_cursor+=1;consumed+=1;state.total_work+=1;continue;
            }
            let result=json!({"meaning":meaning,"tree":tree,"evidence":node.evidence,"cost":node.cost,
                "surfaceReplayed":true,"grammarRevision":model.grammar["revision"],"lexicalFormReplay":replay["lexicalFormReplay"],"proofGrammarView":replay["proofGrammarView"],"nativeAdmission":replay["controlPhysicalAdmission"],"epistemic":"interpreted-source-assertion-not-world-fact"});
            if state.verified.get(&key).is_none_or(|old|old["cost"].as_u64().unwrap_or(u64::MAX)>node.cost){
                let replacement=bytes(&result)?;let previous=state.verified.get(&key).map(bytes).transpose()?.unwrap_or(0);
                if resident.saturating_sub(previous).saturating_add(replacement)>memory{
                    drop_preparation(&mut state,&mut resident,&mut cache_bytes,memory);
                    drop_verification_index(&mut state,&mut resident,&mut verification_index_bytes);
                    if resident.saturating_sub(previous).saturating_add(replacement)>memory{suspension=Some("memory");break;}
                }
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
        "inverseProfile":"ordered-linear-multisegment; discontinuous child identity retained","scanStrategy":if chart.indexed_scans{"exact-category-and-surface-index"}else{"linear-reference"},
        "completionScanStrategy":completion_strategy,
        "progress":{"grantWork":consumed,"totalWork":state.total_work,"chartEntries":state.nodes.len(),"pendingTransitions":state.agenda.len(),"verificationCursor":state.verification_cursor,"residentEstimateBytes":resident},
        "inputDigest":input_digest,"modelRevision":model.revision,"generalLanguageQualified":false,"worldFactsAsserted":false,
        "checkpointAuthority":"host-owned durable cognition; digest detects corruption, not an authorization signature"}))
}
)||pattern==value.as_str())
            ||features.get(key).is_some_and(|existing|existing!=value){
            return Err("E_LANGUAGE_CHECKPOINT: local feature contradicts the selected production".into());
        }
        features.insert(key.clone(),value.clone());
    }
    features.insert(SEMANTIC_CORRESPONDENCE.into(),text(rule,"id")?.into());
    out.push(json!({"id":id,"category":node.category,"features":features,"children":edges,"lexeme":node.lexeme,"event":null,
        "controlRecipe":node.recipe,"controlLexicalMeaning":node.lexical_meaning,"controlLexicalForm":selected_form}));
    visiting.remove(&index);Ok((id,meaning))
}

fn replay_root(node:&Node,input_len:usize,roots:&[String])->bool{
    node.start==0&&node.end==input_len&&node.segments.is_empty()&&roots.contains(&node.category)
}
fn drop_verification_index(state:&mut Checkpoint,resident:&mut u64,index_bytes:&mut u64)->bool{
    if *index_bytes==0{return false;}
    state.verification_roots=None;
    *resident=resident.saturating_sub(*index_bytes);*index_bytes=0;
    true
}
fn drop_preparation(state:&mut Checkpoint,resident:&mut u64,cache_bytes:&mut u64,memory:u64)->bool{
    if state.prepared_forms.is_empty(){return false;}
    state.prepared_forms.clear();
    *resident=resident.saturating_sub(*cache_bytes);*cache_bytes=0;
    if state.preparation_evicted_at.is_none(){*resident=resident.saturating_add(128);}
    state.preparation_evicted_at=Some(state.preparation_evicted_at.map_or(memory,|previous|previous.max(memory)));
    true
}
fn discard_preparation_if_needed(state:&mut Checkpoint,resident:&mut u64,cache_bytes:&mut u64,memory:u64){
    if *resident>memory{drop_preparation(state,resident,cache_bytes,memory);}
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
    let RootProfile{by_category:rule_index,active_rules,lexical_categories}=root_profile(&model,rules,&roots,&requested_features)?;
    let unsupported=validate_inverse(rules,&active_rules)?;
    let scope_bytes=(active_rules.capacity() as u64).saturating_mul(8)
        .saturating_add(lexical_categories.iter().map(|name|name.len() as u64+128).sum::<u64>())
        .saturating_add(rule_index.iter().map(|(name,indices)|name.len() as u64+indices.capacity() as u64*8+128).sum::<u64>());
    let model_resident=bytes(&model)?;
    let mut state=checkpoint(request,&input_digest,&model,&roots)?;
    let work=request["grant"]["work"].as_u64().unwrap_or(100000);
    let memory=request["grant"]["memoryBytes"].as_u64().unwrap_or(64<<20);
    let mut cache_bytes=if state.prepared_forms.is_empty(){0}else{bytes(&state.prepared_forms)?.saturating_sub(bytes(&json!({}))?)};
    let mut verification_index_bytes=state.verification_roots.as_ref().map(bytes).transpose()?.unwrap_or(0)
        .saturating_sub(bytes(&Vec::<usize>::new())?);
    let mut resident=bytes(&state)?.checked_add(model_resident).and_then(|v|v.checked_add(input.len()as u64*4+65536+scope_bytes))
        .ok_or("E_LANGUAGE_RESOURCE: resident extent")?;
    discard_preparation_if_needed(&mut state,&mut resident,&mut cache_bytes,memory);
    if resident>memory{drop_verification_index(&mut state,&mut resident,&mut verification_index_bytes);}
    let mut consumed=0u64;let mut suspension=None;let mut verification_error=None;
    let pending=!state.agenda.is_empty()||state.verification_cursor<state.nodes.len();
    let chart_untouched=state.nodes.is_empty()&&state.seen_items.is_empty();
    let mut lexicon=Vec::new();
    if pending{
        if resident>memory{suspension=Some("memory");}
        else if cancel.load(Ordering::Acquire){suspension=Some("cancelled");}
        else if work==0{suspension=Some("work");}
        else{
            let room=if state.preparation_evicted_at.is_some_and(|previous|memory<=previous){0}else{memory.saturating_sub(resident)};
            let mut prepared=LexicalPreparation{rows:&mut state.prepared_forms,room,added:0,work,persisted_work:0};
            let result=lexical_choices(&model,request,cancel,model_resident,&mut prepared);
            resident=resident.saturating_add(prepared.added);
            cache_bytes=cache_bytes.saturating_add(prepared.added);
            consumed=prepared.persisted_work;
            state.total_work=state.total_work.checked_add(consumed).ok_or("E_LANGUAGE_RESOURCE: progress counter overflow")?;
            match result{
                Ok(choices)=>lexicon=choices,
                Err(error) if error.starts_with("E_LANGUAGE_LEXICAL_SLICE")=>{suspension=Some("work");},
                Err(error) if ["E_RESOURCE","E_BUDGET","E_LIMIT","E_CANCELLED"].iter().any(|prefix|error.starts_with(prefix))=>{
                    suspension=Some(if error.starts_with("E_CANCELLED"){"cancelled"}else{"native-lexical-preparation-resource"});
                    verification_error=Some(error);
                },
                Err(error)=>return Err(error),
            }
        }
    }
    let mut lexical_index=BTreeMap::<(String,u8),Vec<usize>>::new();
    if !state.agenda.is_empty()&&suspension.is_none(){
        for(index,choice)in lexicon.iter().enumerate(){if lexical_categories.contains(&choice.category)&&!language.is_some_and(|lang|lang!=choice.language){
            if let Some(first)=choice.text.as_bytes().first(){lexical_index.entry((choice.category.clone(),*first)).or_default().push(index);}
        }}
    }
    let index_bytes=lexical_index.values().map(|v|v.capacity()as u64*8+160).sum::<u64>();
    resident=resident.saturating_add(index_bytes);
    discard_preparation_if_needed(&mut state,&mut resident,&mut cache_bytes,memory);
    if resident>memory{drop_verification_index(&mut state,&mut resident,&mut verification_index_bytes);}
    if pending&&suspension.is_none()&&resident>memory{suspension=Some("memory");}
    let mut chart=Chart{model:&model,rules,input,language,requested_features,roots,lexicon,unsupported,active_rules,lexical_categories,rule_index,lexical_index,
        indexed_scans:request["referenceLinearScans"]!=true,indexed_join:false,completions:JoinIndex::default(),waiting:JoinIndex::default()};
    // The acquired model and input digest are pinned across resumes. Once
    // chart work has started, repeating this necessary check cannot help it.
    if pending&&suspension.is_none()&&consumed<work&&chart_untouched{
        if let Some((proof,scratch))=terminal_impossibility(&chart,memory.saturating_sub(resident),cancel)?{
            if !state.verified.is_empty(){return Err("E_LANGUAGE_INVARIANT: verified surface has no acquired terminal tiling".into());}
            return Ok(json!({"state":if chart.unsupported.is_empty(){"unresolved"}else{"incomplete-profile"},"interpretations":[],"checkpoint":null,"suspension":null,
                "verificationDiagnostic":null,"policyBoundary":null,"completeSearch":chart.unsupported.is_empty(),"unsupportedDiscontinuousRules":chart.unsupported,
                "completionProof":proof,
                "progress":{"grantWork":consumed.saturating_add(1),"totalWork":state.total_work.saturating_add(1),"chartEntries":state.nodes.len(),"pendingTransitions":0,
                    "verificationCursor":state.verification_cursor,"residentEstimateBytes":resident.saturating_add(scratch)},
                "inputDigest":input_digest,"modelRevision":model.revision,"generalLanguageQualified":false,"worldFactsAsserted":false,
                "scanStrategy":if chart.indexed_scans{"exact-category-and-surface-index"}else{"linear-reference"},
                "checkpointAuthority":"host-owned durable cognition; digest detects corruption, not an authorization signature"}));
        }
    }
    let mut join_bytes=0;
    if chart.indexed_scans&&suspension.is_none()&&consumed<work&&!state.agenda.is_empty(){
        join_bytes=restore_join(&mut chart,&state,memory.saturating_sub(resident),cancel)?;
        resident=resident.saturating_add(join_bytes);
    }
    let started_with_join=chart.indexed_join;
    while suspension.is_none()&&!state.agenda.is_empty(){
        if cancel.load(Ordering::Acquire){suspension=Some("cancelled");break;}
        if consumed>=work{suspension=Some("work");break;}
        let task=state.agenda.front().unwrap();
        let effects=step(&chart,&state,task)?;
        let mut added=0u64;
        for task in &effects.tasks{added=added.saturating_add(bytes(task)?);}
        for key in effects.seen.iter().chain(&effects.seeds){added=added.saturating_add(bytes(key)?);}
        if let Some(node)=&effects.node{
            // The tuple includes the optional digest string; reserve the
            // additional ordered-set entry that will retain it.
            added=added.saturating_add(bytes(node)?);
            if node.1.is_some(){added=added.saturating_add(128);}
        }
        if let Some(waiter)=&effects.waiter{added=added.saturating_add(bytes(waiter)?);}
        let new_replay_root=state.verification_roots.is_some()&&effects.node.as_ref()
            .is_some_and(|(_,_,node)|replay_root(node,input.len(),&chart.roots));
        // Reserve capacity and serialized decimal ID overhead before append.
        let verification_added=if new_replay_root{128}else{0};
        added=added.saturating_add(verification_added);
        let waiter_category=if chart.indexed_join{
            effects.waiter.as_ref().map(|waiter|waiting_category(chart.rules,waiter)).transpose()?
        }else{None};
        let mut join_added=0u64;
        if chart.indexed_join{
            if let Some((_,_,node))=&effects.node{
                if !node.root_witness_only{
                    join_added=join_added.saturating_add(chart.completions.admission(&node.category,completion_start(node)));
                }
            }
            if let (Some(waiter),Some(category))=(&effects.waiter,waiter_category){
                join_added=join_added.saturating_add(chart.waiting.admission(category,waiter.position));
            }
        }
        let next=resident.saturating_sub(bytes(task)?).saturating_add(added).saturating_add(join_added);
        if next>memory{
            if chart.indexed_join{
                // Cache pressure must not suspend an otherwise admissible task.
                chart.indexed_join=false;chart.completions=JoinIndex::default();chart.waiting=JoinIndex::default();
                resident=resident.saturating_sub(join_bytes);join_bytes=0;continue;
            }
            if drop_preparation(&mut state,&mut resident,&mut cache_bytes,memory){continue;}
            if drop_verification_index(&mut state,&mut resident,&mut verification_index_bytes)||new_replay_root{
                // An initially empty optional index also need not block the first root.
                state.verification_roots=None;continue;
            }
            suspension=Some("memory");break;
        }
        state.agenda.pop_front();state.agenda.extend(effects.tasks);state.seen_items.extend(effects.seen);state.seeded.extend(effects.seeds);
        if let Some((key,witness,node))=effects.node{
            let id=state.nodes.len();
            if chart.indexed_join&&!node.root_witness_only{chart.completions.append(&node.category,completion_start(&node),id);}
            if new_replay_root{
                state.verification_roots.as_mut().ok_or("E_LANGUAGE_INVARIANT: root index admission")?.push(id);
                verification_index_bytes=verification_index_bytes.saturating_add(verification_added);
            }
            state.node_keys.insert(key);
            if let Some(witness)=witness{state.node_keys.insert(witness);}
            state.nodes.push(node);
        }
        if let Some(waiter)=effects.waiter{
            if let Some(category)=waiter_category{chart.waiting.append(category,waiter.position,state.waiters.len());}
            state.waiters.push(waiter);
        }
        join_bytes=join_bytes.saturating_add(join_added);
        state.total_work=state.total_work.checked_add(1).ok_or("E_LANGUAGE_RESOURCE: progress counter overflow")?;consumed+=1;resident=next;
    }
    let completion_strategy=match (started_with_join,chart.indexed_join){
        (true,true)=>"arrival-ordered-category-offset-buckets",
        (true,false)=>"indexed-then-linear",
        _=>"linear-reference",
    };
    // Replay needs the chart's arenas, not the transient search indexes.
    chart.completions=JoinIndex::default();chart.waiting=JoinIndex::default();
    resident=resident.saturating_sub(join_bytes);
    if state.agenda.is_empty() && suspension.is_none(){
        // Search-only structures are not needed by native proof replay.
        chart.rule_index.clear();chart.lexical_index.clear();chart.active_rules=Vec::new();chart.lexical_categories.clear();
        resident=resident.saturating_sub(scope_bytes.saturating_add(index_bytes));
        while state.verification_cursor<state.nodes.len(){
            if cancel.load(Ordering::Acquire){suspension=Some("cancelled");break;}
            if let Some(roots)=state.verification_roots.as_ref().filter(|_|chart.indexed_scans){
                let next=roots.partition_point(|id|*id<state.verification_cursor);
                if let Some(&id)=roots.get(next){
                    if !state.nodes.get(id).is_some_and(|node|replay_root(node,input.len(),&chart.roots)){
                        return Err("E_LANGUAGE_CHECKPOINT: invalid verification root".into());
                    }
                    state.verification_cursor=id;
                }else{state.verification_cursor=state.nodes.len();break;}
            }
            if consumed>=work{suspension=Some("work");break;}
            let index=state.verification_cursor;let node=&state.nodes[index];
            if !replay_root(node,input.len(),&chart.roots){
                state.verification_cursor+=1;consumed+=1;state.total_work+=1;continue;
            }
            let mut tree_nodes=Vec::new();let(root,meaning)=reconstruct(&model,&chart.lexicon,&state.nodes,index,&mut tree_nodes,&mut BTreeSet::new())?;
            // Reconstruction above independently checks the exact resolved
            // meaning against this derivation. An already replayed equal or
            // cheaper proof of that very meaning cannot be improved by this
            // root, and cannot hide a separate interpretation.
            let key=digest("control-language-meaning",&meaning)?;
            if state.verified.get(&key).is_some_and(|proof|
                proof["meaning"]==meaning&&proof["surfaceReplayed"]==true&&proof["grammarRevision"]==model.grammar["revision"]&&
                proof["cost"].as_u64().is_some_and(|cost|cost<=node.cost)){
                state.verification_cursor+=1;consumed+=1;state.total_work+=1;continue;
            }
            let tree=json!({"root":root,"nodes":tree_nodes});
            let replay=match native_realize(&model,tree.clone(),request,cancel,resident,memory){
                Ok(replay)=>replay,
                Err(error) if ["E_RESOURCE","E_BUDGET","E_LIMIT","E_CANCELLED"].iter().any(|prefix|error.starts_with(prefix))=>{
                    if !error.starts_with("E_CANCELLED"){
                        let released=drop_preparation(&mut state,&mut resident,&mut cache_bytes,memory);
                        if drop_verification_index(&mut state,&mut resident,&mut verification_index_bytes)||released{continue;}
                    }
                    suspension=Some("native-verification-resource");verification_error=Some(error);break;
                },Err(error)=>return Err(error),
            };
            if replay["state"]!="realized"||replay["text"]!=input||replay["meaning"]!=meaning{
                state.verification_cursor+=1;consumed+=1;state.total_work+=1;continue;
            }
            let result=json!({"meaning":meaning,"tree":tree,"evidence":node.evidence,"cost":node.cost,
                "surfaceReplayed":true,"grammarRevision":model.grammar["revision"],"lexicalFormReplay":replay["lexicalFormReplay"],"proofGrammarView":replay["proofGrammarView"],"nativeAdmission":replay["controlPhysicalAdmission"],"epistemic":"interpreted-source-assertion-not-world-fact"});
            if state.verified.get(&key).is_none_or(|old|old["cost"].as_u64().unwrap_or(u64::MAX)>node.cost){
                let replacement=bytes(&result)?;let previous=state.verified.get(&key).map(bytes).transpose()?.unwrap_or(0);
                if resident.saturating_sub(previous).saturating_add(replacement)>memory{
                    drop_preparation(&mut state,&mut resident,&mut cache_bytes,memory);
                    drop_verification_index(&mut state,&mut resident,&mut verification_index_bytes);
                    if resident.saturating_sub(previous).saturating_add(replacement)>memory{suspension=Some("memory");break;}
                }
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
        "inverseProfile":"ordered-linear-multisegment; discontinuous child identity retained","scanStrategy":if chart.indexed_scans{"exact-category-and-surface-index"}else{"linear-reference"},
        "completionScanStrategy":completion_strategy,
        "progress":{"grantWork":consumed,"totalWork":state.total_work,"chartEntries":state.nodes.len(),"pendingTransitions":state.agenda.len(),"verificationCursor":state.verification_cursor,"residentEstimateBytes":resident},
        "inputDigest":input_digest,"modelRevision":model.revision,"generalLanguageQualified":false,"worldFactsAsserted":false,
        "checkpointAuthority":"host-owned durable cognition; digest detects corruption, not an authorization signature"}))
}
