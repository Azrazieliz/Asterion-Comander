//! Semantic goal-directed tree construction. Rules and lexical correspondences
//! are acquired evidence. An explicit dependency agenda composes new trees;
//! WP09 alone performs the final grammatical surface realization.
use super::*;
use std::collections::{BTreeSet, VecDeque};

#[derive(Clone,Debug,Serialize,Deserialize)]
struct Choice{lexeme:String,features:Features,meaning:Value,evidence:Vec<String>,cost:u64,
    #[serde(default,skip_serializing_if="Option::is_none")] surface:Option<String>}
#[derive(Clone,Debug,Serialize,Deserialize)]
struct Derivation{tree:Value,features:Features,evidence:Vec<String>,cost:u64,nodes:usize,
    #[serde(default,skip_serializing_if="Option::is_none")] segments:Option<Vec<String>>}
#[derive(Clone,Debug,Serialize,Deserialize)]
struct Goal{category:String,meaning:Value,best:BTreeMap<String,usize>,derivations:Vec<Derivation>,dependents:Vec<usize>}
#[derive(Clone,Debug,Serialize,Deserialize)]
struct Plan{goal:usize,rule:usize,recipe:usize,children:Vec<(String,usize)>,lexical:Option<Choice>}
#[derive(Clone,Debug,Serialize,Deserialize)]
enum Task{
    Expand{goal:usize,rule:usize,recipe:usize},
    Plan{goal:usize,rule:usize,recipe:usize,children:BTreeMap<String,Value>,lexical:Option<Value>,cursor:usize},
    Product{plan:usize,options:Vec<Vec<usize>>,cursor:Vec<usize>},
    Compose{plan:usize,choices:Vec<usize>,bindings:Features},
    Bind{plan:usize,choices:Vec<usize>,bindings:Features,variable:String,values:Vec<String>,cursor:usize},
    Changed{goal:usize,derivation:usize,cursor:usize,extent:usize},
}
#[derive(Clone,Debug,Serialize,Deserialize)]
#[serde(rename_all="camelCase")]
struct State{schema:String,input_digest:String,model_revision:String,goals:Vec<Goal>,goal_keys:BTreeMap<String,usize>,plans:Vec<Plan>,
    agenda:VecDeque<Task>,tested:BTreeSet<String>,roots:Vec<usize>,total_work:u64,realization_cursor:usize,realized:Vec<Value>,state_digest:String}

fn match_recipe(recipe:&Value,meaning:&Value,children:&mut BTreeMap<String,Value>,lexical:&mut Option<Value>)->Result<bool,String>{
    if let Some(object)=recipe.as_object(){
        if object.len()==1{
            if let Some(role)=object.get("$child"){
                let role=role.as_str().ok_or("E_SEMANTIC_RECIPE: child role")?;
                if let Some(previous)=children.get(role){return Ok(previous==meaning);}children.insert(role.into(),meaning.clone());return Ok(true);
            }
            if object.get("$lexical")==Some(&Value::Bool(true)){
                if let Some(previous)=lexical{return Ok(previous==meaning);}*lexical=Some(meaning.clone());return Ok(true);
            }
            if let Some(extension)=object.get("$extend"){
                let mut base=meaning.clone();let path=extension["path"].as_str().ok_or("E_SEMANTIC_RECIPE: extension path")?;
                let key=text(extension,"key")?;
                let Some(target)=base.pointer_mut(path).and_then(Value::as_object_mut)else{return Ok(false);};
                let Some(value)=target.remove(key)else{return Ok(false);};
                if !match_recipe(&extension["value"],&value,children,lexical)?{return Ok(false);}
                return match_recipe(&json!({"$child":text(extension,"base")?}),&base,children,lexical);
            }
            if let Some(value)=object.get("$literal"){return Ok(value==meaning);}
        }
        let Some(actual)=meaning.as_object()else{return Ok(false);};
        if object.len()!=actual.len(){return Ok(false);}
        for(key,part)in object{let Some(value)=actual.get(key)else{return Ok(false);};if !match_recipe(part,value,children,lexical)?{return Ok(false);}}
        return Ok(true);
    }
    if let Some(parts)=recipe.as_array(){
        let Some(values)=meaning.as_array()else{return Ok(false);};if parts.len()!=values.len(){return Ok(false);}
        for(part,value)in parts.iter().zip(values){if !match_recipe(part,value,children,lexical)?{return Ok(false);}}return Ok(true);
    }
    Ok(recipe==meaning)
}

fn choices(model:&LanguageModel,request:&Value,cancel:&AtomicBool)->Result<Vec<Choice>,String>{
    let language=request.get("language").and_then(Value::as_str);let mut out=Vec::new();
    let mut morphology=BTreeMap::<(&str,&str),Vec<&Value>>::new();
    if model.grammar["morphology"]["schema"]=="asterion.morphology/1"{
        for rule in array(&model.grammar["morphology"],"rules")?{
            cancelled(cancel)?;
            morphology.entry((text(rule,"category")?,text(rule,"language")?)).or_default().push(rule);
        }
    }
    for lexical in array(&model.grammar,"lexemes")?{
        cancelled(cancel)?;
        if language.is_some_and(|l|lexical["language"]!=l){continue;}
        let id=text(lexical,"id")?;let Some(meanings)=model.lexical_meanings.get(id)else{continue;};
        let mut forms=array(lexical,"forms")?.clone();
        if model.grammar["morphology"]["schema"]=="asterion.morphology/1"{
            let mut used=BTreeSet::new();
            for &rule in morphology.get(&(text(lexical,"category")?,text(lexical,"language")?)).into_iter().flatten(){
                let key=digest("generation-morphology-features",&rule["features"])?;
                if !used.insert(key)||forms.iter().any(|f|f["features"]==rule["features"]){continue;}
                let applied=native("text.apply-morphology",json!({"morphology":model.grammar["morphology"],"request":{
                    "lemma":lexical["lemma"],"category":lexical["category"],"language":lexical["language"],"features":rule["features"]}}),request,cancel)?;
                if applied["state"]=="realized"{forms.push(json!({"features":rule["features"],"text":applied["text"],"cost":0}));}
            }
        }
        for form in forms{for meaning in meanings{
            out.push(Choice{lexeme:id.into(),features:feature_values(&form["features"])?,meaning:meaning.value.clone(),evidence:meaning.sources.clone(),cost:form["cost"].as_u64().ok_or("E_LANGUAGE_MODEL: lexical cost")?,surface:form["text"].as_str().map(str::to_owned)});
        }}
    }
    Ok(out)
}

fn goal_key(category:&str,meaning:&Value)->Result<String,String>{digest("control-language-generation-goal",&json!({"category":category,"meaning":meaning}))}
fn add_goal(state:&mut State,category:&str,meaning:&Value)->Result<usize,String>{
    let key=goal_key(category,meaning)?;if let Some(index)=state.goal_keys.get(&key){return Ok(*index);}
    let index=state.goals.len();state.goals.push(Goal{category:category.into(),meaning:meaning.clone(),best:BTreeMap::new(),derivations:Vec::new(),dependents:Vec::new()});
    state.goal_keys.insert(key,index);state.agenda.push_back(Task::Expand{goal:index,rule:0,recipe:0});Ok(index)
}
fn product(state:&mut State,plan:usize,pivot:Option<(usize,usize)>){
    let mut options=Vec::new();
    for(index,(_,goal))in state.plans[plan].children.iter().enumerate(){
        let values=if let Some((at,value))=pivot.filter(|(at,_)|*at==index){let _=at;vec![value]}else{state.goals[*goal].best.values().copied().collect()};
        if values.is_empty(){return;}options.push(values);
    }
    state.agenda.push_back(Task::Product{plan,cursor:vec![0;options.len()],options});
}
fn next_product(cursor:&mut [usize],options:&[Vec<usize>])->bool{
    for i in (0..cursor.len()).rev(){cursor[i]+=1;if cursor[i]<options[i].len(){return true;}cursor[i]=0;}false
}
fn missing(rule:&Value,bindings:&Features,grammar:&Value)->Result<Option<(String,Vec<String>)>,String>{
    let mut available=BTreeMap::<String,BTreeSet<String>>::new();
    for pattern in [&rule["requires"],&rule["exports"]]{for(key,value)in pattern.as_object().ok_or("E_LANGUAGE_MODEL: feature map")?{
        let Some(var)=value.as_str().and_then(|v|v.strip_prefix('$'))else{continue;};if bindings.contains_key(var){continue;}
        let values=array(&grammar["featureDomains"],key)?.iter().map(|v|v.as_str().map(str::to_owned).ok_or("E_LANGUAGE_MODEL: feature domain".into())).collect::<Result<BTreeSet<String>,String>>()?;
        available.entry(var.into()).and_modify(|old|*old=old.intersection(&values).cloned().collect()).or_insert(values);
    }}
    Ok(available.into_iter().next().map(|(key,values)|(key,values.into_iter().collect())))
}

fn assemble(state:&State,plan:&Plan,selection:&[usize],features:Features,rule:&Value,correspondence:&Correspondence)->Result<Derivation,String>{
    let mut nodes=Vec::<Value>::new();let mut children=Vec::new();let mut evidence=correspondence.sources.clone();
    let mut cost=rule["cost"].as_u64().ok_or("E_LANGUAGE_MODEL: grammar cost")?;
    for((role,goal),choice)in plan.children.iter().zip(selection){
        let child=state.goals[*goal].derivations.get(*choice).ok_or("E_LANGUAGE_CHECKPOINT: generation choice")?;
        let mut renamed=BTreeMap::<String,String>::new();
        for node in array(&child.tree,"nodes")?{
            let id=format!("node-{}",nodes.len());let old=text(node,"id")?;renamed.insert(old.into(),id.clone());
            let mut node=node.clone();node["id"]=json!(id);
            for edge in node["children"].as_array_mut().ok_or("E_LANGUAGE_MODEL: tree children")?{
                edge["id"]=json!(renamed.get(text(edge,"id")?).ok_or("E_LANGUAGE_MODEL: child tree topology")?);
            }
            nodes.push(node);
        }
        let root=renamed.get(text(&child.tree,"root")?).ok_or("E_LANGUAGE_MODEL: child tree root")?;
        children.push(json!({"role":role,"id":root}));evidence.extend(child.evidence.iter().cloned());
        cost=cost.checked_add(child.cost).ok_or("E_LANGUAGE_RESOURCE: generation cost overflow")?;
    }
    if let Some(lexical)=&plan.lexical{cost=cost.checked_add(lexical.cost).ok_or("E_LANGUAGE_RESOURCE: generation cost overflow")?;evidence.extend(lexical.evidence.iter().cloned());}
    let root=format!("node-{}",nodes.len());
    let mut pinned_features=features.clone();pinned_features.insert(SEMANTIC_CORRESPONDENCE.into(),text(rule,"id")?.into());
    nodes.push(json!({"id":root,"category":rule["category"],"features":pinned_features,"children":children,"lexeme":plan.lexical.as_ref().map(|l|&l.lexeme),"event":null,
        "controlRecipe":plan.recipe,"controlLexicalMeaning":plan.lexical.as_ref().map(|l|&l.meaning)}));
    evidence.sort();evidence.dedup();let count=nodes.len();
    let segments=preview_segments(state,plan,selection,rule)?;
    Ok(Derivation{tree:json!({"root":root,"nodes":nodes}),features,evidence,cost,nodes:count,segments})
}

/// A lexical/synchronous yield is available before final WP09 verification.
/// Keep its arity in the frontier and use the exact learned yield to break an
/// equal-cost/equal-node tie, rather than whichever agenda branch ran first.
/// Old checkpoints without previews remain admissible and receive ordinary
/// independent WP09 verification; no invented surface is substituted for them.
fn preview_segments(state:&State,plan:&Plan,selection:&[usize],rule:&Value)->Result<Option<Vec<String>>,String>{
    let mut children=BTreeMap::<String,&Vec<String>>::new();
    for((role,goal),index)in plan.children.iter().zip(selection){
        let Some(segments)=state.goals[*goal].derivations[*index].segments.as_ref()else{return Ok(None);};
        children.insert(role.clone(),segments);
    }
    let mut result=Vec::new();
    for segment in array(rule,"segments")?{
        let mut output=String::new();
        for atom in segment.as_array().ok_or("E_LANGUAGE_MODEL: generation yield")?{
            if let Some(literal)=atom["text"].as_str(){output.push_str(literal);}
            else if let Some(role)=atom["child"].as_str(){
                let index=atom["segment"].as_u64().ok_or("E_LANGUAGE_MODEL: generation child segment")? as usize;
                let Some(value)=children.get(role).and_then(|parts|parts.get(index))else{return Ok(None);};output.push_str(value);
            }else if atom["lexical"]==true{
                let Some(surface)=plan.lexical.as_ref().and_then(|choice|choice.surface.as_deref())else{return Ok(None);};output.push_str(surface);
            }else{return Err("E_LANGUAGE_MODEL: generation yield atom".into());}
        }
        result.push(output);
    }
    Ok(Some(result))
}

/// A candidate with an omitted child segment is not a competing surface. It
/// cannot be allowed to displace a complete derivation before WP09 rejects it.
/// Old checkpoints without yield previews still receive independent replay.
fn complete_child_yields(state:&State,plan:&Plan,selection:&[usize],rule:&Value)->Result<bool,String>{
    for((role,goal),index)in plan.children.iter().zip(selection){
        let Some(parts)=state.goals[*goal].derivations[*index].segments.as_ref()else{continue;};
        let mut used=BTreeSet::new();
        for segment in array(rule,"segments")?{
            for atom in segment.as_array().ok_or("E_LANGUAGE_MODEL: generation yield")?{
                if atom["child"]!=*role{continue;}
                let index=atom["segment"].as_u64().ok_or("E_LANGUAGE_MODEL: generation child segment")? as usize;
                if index>=parts.len()||!used.insert(index){return Ok(false);}
            }
        }
        if used.len()!=parts.len(){return Ok(false);}
    }
    Ok(true)
}

/// Reconstructible per-grant index; no learned private text is cached across
/// requests and no cursor format changes. Bucket values are original global
/// ordinals, not new local indexes, so earlier resumable work remains valid.
struct GenerationIndex{
    rules:BTreeMap<String,Vec<usize>>,
    choices:BTreeMap<String,BTreeMap<String,Vec<usize>>>,
}
impl GenerationIndex{
    fn build(model:&LanguageModel,lexicon:&[Choice],cancel:&AtomicBool)->Result<Self,String>{
        let mut rules=BTreeMap::<String,Vec<usize>>::new();
        for (i,rule) in array(&model.grammar,"rules")?.iter().enumerate(){
            cancelled(cancel)?;
            // A rule without semantic correspondence cannot expand any
            // goal. Preserve original ordering among all productive rules.
            if model.rule_meanings.get(text(rule,"id")?).is_some_and(|values|!values.is_empty()){
                rules.entry(text(rule,"category")?.to_owned()).or_default().push(i);
            }
        }
        let mut categories=BTreeMap::<&str,&str>::new();
        for entry in array(&model.grammar,"lexemes")?{
            cancelled(cancel)?;categories.insert(text(entry,"id")?,text(entry,"category")?);
        }
        let mut choices=BTreeMap::<String,BTreeMap<String,Vec<usize>>>::new();
        for (i,choice) in lexicon.iter().enumerate(){
            cancelled(cancel)?;
            let category=*categories.get(choice.lexeme.as_str()).ok_or("E_LANGUAGE_MODEL: lexical entry")?;
            let key=digest("control-generation-choice-meaning",&choice.meaning)?;
            choices.entry(category.into()).or_default().entry(key).or_default().push(i);
        }
        Ok(Self{rules,choices})
    }
    fn bytes(&self)->Result<u64,String>{Ok(resident_bytes(&self.rules)?.saturating_add(resident_bytes(&self.choices)?))}
    fn at_or_after(bucket:Option<&Vec<usize>>,cursor:usize)->Option<usize>{
        let values=bucket?;values.get(values.partition_point(|&v|v<cursor)).copied()
    }
    fn rule(&self,category:&str,cursor:usize)->Option<usize>{Self::at_or_after(self.rules.get(category),cursor)}
    fn choice(&self,category:&str,meaning:&Value,cursor:usize)->Result<Option<usize>,String>{
        let key=digest("control-generation-choice-meaning",meaning)?;
        Ok(Self::at_or_after(self.choices.get(category).and_then(|values|values.get(&key)),cursor))
    }
}
fn step(state:&mut State,task:Task,model:&LanguageModel,lexicon:&[Choice],requested:&Features,index:Option<&GenerationIndex>)->Result<(),String>{
    let rules=array(&model.grammar,"rules")?;
    match task{
        Task::Expand{goal,rule,recipe}=>{
            let (rule,recipe)=if let Some(index)=index{
                let Some(next)=index.rule(&state.goals[goal].category,rule)else{return Ok(());};
                (next,if next==rule{recipe}else{0})
            }else{(rule,recipe)};
            let Some(production)=rules.get(rule)else{return Ok(());};
            if production["category"]!=state.goals[goal].category{state.agenda.push_back(Task::Expand{goal,rule:rule+1,recipe:0});return Ok(());}
            let Some(recipes)=model.rule_meanings.get(text(production,"id")?)else{state.agenda.push_back(Task::Expand{goal,rule:rule+1,recipe:0});return Ok(());};
            let Some(correspondence)=recipes.get(recipe)else{state.agenda.push_back(Task::Expand{goal,rule:rule+1,recipe:0});return Ok(());};
            state.agenda.push_back(Task::Expand{goal,rule,recipe:recipe+1});
            let mut children=BTreeMap::new();let mut lexical=None;
            if !match_recipe(&correspondence.value,&state.goals[goal].meaning,&mut children,&mut lexical)?{return Ok(());}
            if array(production,"children")?.iter().any(|c|!children.contains_key(c["role"].as_str().unwrap_or(""))){return Ok(());}
            state.agenda.push_back(Task::Plan{goal,rule,recipe,children,lexical,cursor:0});
        },
        Task::Plan{goal,rule,recipe,children,lexical,cursor}=>{
            let production=&rules[rule];
            let has_lexical=array(production,"segments")?.iter().any(|s|s.as_array().is_some_and(|a|a.iter().any(|a|a["lexical"]==true)));
            let selected=if has_lexical{
                let cursor=if let Some(index)=index{
                    let Some(next)=index.choice(text(production,"category")?,lexical.as_ref().unwrap_or(&Value::Null),cursor)?else{return Ok(());};next
                }else{cursor};
                let Some(choice)=lexicon.get(cursor)else{return Ok(());};
                state.agenda.push_back(Task::Plan{goal,rule,recipe,children:children.clone(),lexical:lexical.clone(),cursor:cursor+1});
                // Even an index hit must match the complete original meaning.
                if lexical.as_ref().is_some_and(|value|value!=&choice.meaning)||lexical.is_none()&&!choice.meaning.is_null(){return Ok(());}
                if index.is_none(){
                    let entry=array(&model.grammar,"lexemes")?.iter().find(|e|e["id"]==choice.lexeme).ok_or("E_LANGUAGE_MODEL: lexical entry")?;
                    if entry["category"]!=production["category"]{return Ok(());}
                }
                Some(choice.clone())
            }else{if cursor>0||lexical.is_some(){return Ok(());}None};
            let mut dependencies=Vec::new();
            for child in array(production,"children")?{
                let role=text(child,"role")?;let category=text(child,"category")?;
                let meaning=children.get(role).ok_or("E_LANGUAGE_MODEL: semantic child missing")?;
                dependencies.push((role.to_owned(),add_goal(state,category,meaning)?));
            }
            let index=state.plans.len();state.plans.push(Plan{goal,rule,recipe,children:dependencies.clone(),lexical:selected});
            for(_,dependency)in dependencies{if !state.goals[dependency].dependents.contains(&index){state.goals[dependency].dependents.push(index);}}
            product(state,index,None);
        },
        Task::Product{plan,options,mut cursor}=>{
            let selection=options.iter().zip(&cursor).map(|(values,index)|values.get(*index).copied().ok_or("E_LANGUAGE_CHECKPOINT: generation product cursor".into())).collect::<Result<Vec<_>,String>>()?;
            if next_product(&mut cursor,&options){state.agenda.push_back(Task::Product{plan,options,cursor});}
            let key=digest("control-language-generation-product",&json!({"plan":plan,"choices":selection}))?;
            if !state.tested.insert(key){return Ok(());}
            let construction=&state.plans[plan];let rule=&rules[construction.rule];let mut bindings=Features::new();
            let correspondence=&model.rule_meanings[text(rule,"id")?][construction.recipe];
            if !unify_features(&rule["requires"],&correspondence.features,&mut bindings)?{return Ok(());}
            for pattern in [&rule["requires"],&rule["exports"]]{for(key,wanted)in requested{
                if let Some(value)=pattern.get(key).and_then(Value::as_str){
                    if let Some(variable)=value.strip_prefix('$'){if bindings.get(variable).is_some_and(|old|old!=wanted){return Ok(());}bindings.insert(variable.into(),wanted.clone());}
                    else if value!=wanted{return Ok(());}
                }
            }}
            if let Some(choice)=&construction.lexical{if !unify_features(&rule["lexicalFeatures"],&choice.features,&mut bindings)?{return Ok(());}}
            for((role,goal),choice)in construction.children.iter().zip(&selection){
                let features=&state.goals[*goal].derivations[*choice].features;
                let requirement=array(rule,"children")?.iter().find(|r|r["role"]==*role).ok_or("E_LANGUAGE_MODEL: child role")?;
                if !unify_features(&requirement["features"],features,&mut bindings)?{return Ok(());}
            }
            state.agenda.push_back(Task::Compose{plan,choices:selection,bindings});
        },
        Task::Compose{plan,choices,bindings}=>{
            let construction=&state.plans[plan];let rule=&rules[construction.rule];
            if let Some((variable,values))=missing(rule,&bindings,&model.grammar)?{
                state.agenda.push_back(Task::Bind{plan,choices,bindings,variable,values,cursor:0});return Ok(());
            }
            let features=resolve_features(&rule["exports"],&bindings)?.ok_or("E_LANGUAGE_MODEL: unbound generation features")?;
            if requested.iter().any(|(key,value)|features.get(key).is_some_and(|v|v!=value)){return Ok(());}
            let correspondence=&model.rule_meanings[text(rule,"id")?][construction.recipe];
            // A broad syntactic rule may match a fit node with additional
            // semantic feature conditions. Reject an unlicensed branch here,
            // before it can replace a valid derivation or abort final replay.
            if correspondence.features.iter().any(|(key,value)|features.get(key)!=Some(value)){return Ok(());}
            if !lexical_recipe_allows(model,text(rule,"id")?,construction.recipe,&features,construction.lexical.as_ref().map(|c|c.lexeme.as_str()),construction.lexical.as_ref().map(|c|&c.meaning)){return Ok(());}
            let meanings=construction.children.iter().map(|(role,goal)|(role.clone(),state.goals[*goal].meaning.clone())).collect::<BTreeMap<_,_>>();
            if !ordering::allows(model,text(rule,"category")?,&features,&correspondence.value,&meanings){return Ok(());}
            if !complete_child_yields(state,construction,&choices,rule)?{return Ok(());}
            let derivation=assemble(state,construction,&choices,features.clone(),rule,correspondence)?;
            let key=digest("control-language-generation-features",&json!({"features":features,"yieldArity":derivation.segments.as_ref().map(Vec::len)}))?;let goal=construction.goal;
            if let Some(previous)=state.goals[goal].best.get(&key){
                let previous=&state.goals[goal].derivations[*previous];
                let old=(previous.cost,previous.nodes,&previous.segments);
                let new=(derivation.cost,derivation.nodes,&derivation.segments);
                if old<new{return Ok(());}
                if old==new{
                    // Equal acquired surfaces are not selected by how many
                    // unrelated candidates happened to precede a viable one.
                    // Stable evidence and native tree identity settle the tie.
                    if previous.evidence<derivation.evidence{return Ok(());}
                    if previous.evidence==derivation.evidence&&
                        digest("control-language-generation-tree-tie",&previous.tree)?<=digest("control-language-generation-tree-tie",&derivation.tree)?{return Ok(());}
                }
            }
            let index=state.goals[goal].derivations.len();state.goals[goal].derivations.push(derivation);state.goals[goal].best.insert(key,index);
            state.agenda.push_back(Task::Changed{goal,derivation:index,cursor:0,extent:state.goals[goal].dependents.len()});
        },
        Task::Bind{plan,choices,bindings,variable,values,cursor}=>{
            if let Some(value)=values.get(cursor){
                let mut next=bindings.clone();next.insert(variable.clone(),value.clone());
                state.agenda.push_back(Task::Compose{plan,choices:choices.clone(),bindings:next});
                state.agenda.push_back(Task::Bind{plan,choices,bindings,variable,values,cursor:cursor+1});
            }
        },
        Task::Changed{goal,derivation,cursor,extent}=>{
            if cursor>=extent{return Ok(());}
            let plan=state.goals[goal].dependents[cursor];state.agenda.push_back(Task::Changed{goal,derivation,cursor:cursor+1,extent});
            let roles=state.plans[plan].children.iter().enumerate().filter(|(_,(_,g))|*g==goal).map(|(index,_)|index).collect::<Vec<_>>();
            for index in roles{product(state,plan,Some((index,derivation)));}
        },
    }
    Ok(())
}

fn seal(state:&mut State)->Result<(),String>{state.state_digest.clear();state.state_digest=digest("control-language-generation-checkpoint",&serde_json::to_value(&*state).map_err(|e|e.to_string())?)?;Ok(())}

fn resident_bytes<T:Serialize>(value:&T)->Result<u64,String>{Ok((serde_json::to_vec(value).map_err(|e|e.to_string())?.len()as u64).saturating_mul(4).saturating_add(128))}

/// A transition journal copies only the goals that this transition can mutate.
/// Unchanged goals, completed derivations, agenda entries and evidence are never
/// cloned or replayed as the search grows. Rejected admission restores the exact
/// pre-transition cursor and all earlier valid results.
struct Journal{goals:usize,plans:usize,agenda:usize,changed:BTreeMap<usize,Goal>,new_test:Option<String>}
impl Journal{
    fn before(state:&State,task:&Task,model:&LanguageModel)->Result<Self,String>{
        let mut changed=BTreeMap::new();let mut new_test=None;
        match task{
            Task::Plan{rule,children,..}=>{
                let production=&array(&model.grammar,"rules")?[*rule];
                for child in array(production,"children")?{
                    let role=text(child,"role")?;let category=text(child,"category")?;
                    if let Some(meaning)=children.get(role){let key=goal_key(category,meaning)?;if let Some(index)=state.goal_keys.get(&key){changed.insert(*index,state.goals[*index].clone());}}
                }
            },
            Task::Compose{plan,..}=>{let goal=state.plans[*plan].goal;changed.insert(goal,state.goals[goal].clone());},
            Task::Product{plan,options,cursor}=>{
                let selection=options.iter().zip(cursor).map(|(values,index)|values.get(*index).copied().ok_or("E_LANGUAGE_CHECKPOINT: product cursor".into())).collect::<Result<Vec<_>,String>>()?;
                let key=digest("control-language-generation-product",&json!({"plan":plan,"choices":selection}))?;
                if !state.tested.contains(&key){new_test=Some(key);}
            },_=>{}
        }
        Ok(Self{goals:state.goals.len(),plans:state.plans.len(),agenda:state.agenda.len(),changed,new_test})
    }
    fn delta(&self,state:&State)->Result<i128,String>{
        let mut delta=0i128;
        for task in state.agenda.iter().skip(self.agenda){delta+=resident_bytes(task)? as i128;}
        for goal in state.goals.iter().skip(self.goals){delta+=resident_bytes(goal)? as i128+256;}
        for plan in state.plans.iter().skip(self.plans){delta+=resident_bytes(plan)? as i128;}
        for(index,old)in &self.changed{delta+=resident_bytes(&state.goals[*index])? as i128-resident_bytes(old)? as i128;}
        if self.new_test.as_ref().is_some_and(|key|state.tested.contains(key)){delta+=384;}
        Ok(delta)
    }
    fn rollback(self,state:&mut State){
        state.goals.truncate(self.goals);state.plans.truncate(self.plans);state.agenda.truncate(self.agenda);
        state.goal_keys.retain(|_,index|*index<self.goals);
        for(index,goal)in self.changed{state.goals[index]=goal;}
        if let Some(key)=self.new_test{state.tested.remove(&key);}
    }
}

pub(super) fn realize(request:&Value,cancel:&AtomicBool)->Result<Value,String>{realize_indexed(request,cancel,true)}
fn realize_indexed(request:&Value,cancel:&AtomicBool,allow_index:bool)->Result<Value,String>{
    let model=read_model(request)?;let meaning=request.get("meaning").ok_or("E_LANGUAGE_INPUT: grounded meaning")?;
    let mut requested=request.get("features").map(feature_values).transpose()?.unwrap_or_default();
    if let Some(language)=request["language"].as_str(){if model.grammar["featureDomains"].get("language").is_some(){requested.insert("language".into(),language.into());}}
    let roots=if let Some(rows)=request.get("rootCategories"){rows.as_array().ok_or("E_LANGUAGE_INPUT: root categories")?.iter().map(|v|v.as_str().map(str::to_owned).ok_or("E_LANGUAGE_INPUT: root category".into())).collect::<Result<Vec<_>,String>>()?}else{model.root_categories.clone()};
    let input_digest=digest("control-language-generation-input",&json!({"model":model.revision,"meaning":meaning,"language":request["language"],"features":requested,"roots":roots}))?;
    let mut state=if let Some(checkpoint)=request.get("generationCheckpoint"){
        let mut state:State=serde_json::from_value(checkpoint.clone()).map_err(|e|format!("E_LANGUAGE_CHECKPOINT: {e}"))?;
        if state.schema!="asterion.control.language.generate/1"||state.model_revision!=model.revision||state.input_digest!=input_digest{return Err("E_LANGUAGE_CHECKPOINT: changed generation meaning or model".into());}
        let old=state.state_digest.clone();seal(&mut state)?;if old!=state.state_digest{return Err("E_LANGUAGE_CHECKPOINT: corrupted generation state".into());}state
    }else{
        let mut state=State{schema:"asterion.control.language.generate/1".into(),input_digest:input_digest.clone(),model_revision:model.revision.clone(),goals:Vec::new(),goal_keys:BTreeMap::new(),plans:Vec::new(),agenda:VecDeque::new(),tested:BTreeSet::new(),roots:Vec::new(),total_work:0,realization_cursor:0,realized:Vec::new(),state_digest:String::new()};
        for category in roots{let index=add_goal(&mut state,&category,meaning)?;state.roots.push(index);}state
    };
    let lexicon=choices(&model,request,cancel)?;
    let work=request["grant"]["work"].as_u64().unwrap_or(100000);let memory=request["grant"]["memoryBytes"].as_u64().unwrap_or(64<<20);
    let mut consumed=0u64;let mut suspended=None;
    let mut resident=resident_bytes(&state)?.saturating_add(resident_bytes(&model)?).saturating_add(resident_bytes(&lexicon)?);
    // Only build the optional index when the physical grant has room. The
    // old streaming cursor remains available with a smaller resident budget.
    let estimate=(array(&model.grammar,"rules")?.len()as u64).saturating_mul(384)
        .saturating_add((lexicon.len()as u64).saturating_mul(640)).saturating_add(4096);
    let mut index=None;
    if allow_index&&!state.agenda.is_empty()&&resident.saturating_add(estimate)<=memory{
        let prepared=GenerationIndex::build(&model,&lexicon,cancel)?;
        let bytes=prepared.bytes()?;
        if resident.saturating_add(bytes)<=memory{resident=resident.saturating_add(bytes);index=Some(prepared);}
    }
    // Admission before every growth transition. A candidate transition is
    // staged separately and committed only when the granted resident memory
    // can retain it; the original continuation survives a rejected admission.
    while !state.agenda.is_empty(){
        if cancel.load(Ordering::Acquire){suspended=Some("cancelled");break;}
        if consumed>=work{suspended=Some("work");break;}
        let task=state.agenda.front().unwrap().clone();
        let mut staging=resident_bytes(&task)?.saturating_mul(4).saturating_add(4096);
        if let Task::Compose{plan,choices,..}=&task{
            let plan=&state.plans[*plan];staging=staging.saturating_add(resident_bytes(&state.goals[plan.goal])?);
            for((_,goal),choice)in plan.children.iter().zip(choices){staging=staging.saturating_add(resident_bytes(&state.goals[*goal].derivations[*choice])?.saturating_mul(2));}
        }
        if resident.saturating_add(staging)>memory{suspended=Some("memory");break;}
        state.agenda.pop_front();let journal=Journal::before(&state,&task,&model)?;
        step(&mut state,task.clone(),&model,&lexicon,&requested,index.as_ref())?;
        let next=resident as i128-resident_bytes(&task)? as i128+journal.delta(&state)?;
        if next<0||next>memory as i128{journal.rollback(&mut state);state.agenda.push_front(task);suspended=Some("memory");break;}
        resident=next as u64;state.total_work=state.total_work.checked_add(1).ok_or("E_LANGUAGE_RESOURCE: generation progress counter")?;consumed+=1;
    }
    let mut verification_error=None;
    let candidate_refs=state.roots.iter().flat_map(|root|state.goals[*root].best.values().map(move|index|(*root,*index))).collect::<Vec<_>>();
    if state.agenda.is_empty()&&suspended.is_none(){
        while state.realization_cursor<candidate_refs.len(){
            if cancel.load(Ordering::Acquire){suspended=Some("cancelled");break;}
            if consumed>=work{suspended=Some("work");break;}
            let(root,index)=candidate_refs[state.realization_cursor];let derivation=&state.goals[root].derivations[index];
            let result=match native_realize(&model,derivation.tree.clone(),request,cancel,resident,memory){
                Ok(result)=>result,
                Err(error) if ["E_RESOURCE","E_BUDGET","E_LIMIT","E_CANCELLED"].iter().any(|prefix|error.starts_with(prefix))=>{
                    suspended=Some("native-realization-resource");verification_error=Some(error);break;
                },Err(error)=>return Err(error),
            };
            if result["state"]=="realized"&&result["meaning"]==*meaning{
                let candidate=json!({"text":result["text"],"meaning":meaning,"tree":derivation.tree,"evidence":derivation.evidence,"cost":derivation.cost,"nativeRealization":result});
                let extra=resident_bytes(&candidate)?;
                if resident.saturating_add(extra)>memory{suspended=Some("memory");break;}
                resident=resident.saturating_add(extra);state.realized.push(candidate);
            }
            state.realization_cursor+=1;consumed+=1;state.total_work+=1;
        }
    }
    let complete=state.agenda.is_empty()&&state.realization_cursor>=candidate_refs.len();
    let mut candidates=state.realized.clone();
    candidates.sort_by_key(|c|(c["cost"].as_u64().unwrap_or(u64::MAX),c["text"].as_str().unwrap_or("").to_owned()));
    let selected=candidates.first().cloned().unwrap_or(Value::Null);
    let checkpoint=if !complete{seal(&mut state)?;serde_json::to_value(&state).map_err(|e|e.to_string())?}else{Value::Null};
    Ok(json!({"state":if !complete{"suspended"}else if candidates.is_empty(){"unresolved"}else{"realized"},"text":selected["text"],"meaning":meaning,
        "selected":selected,"alternatives":candidates,"generationCheckpoint":checkpoint,"suspension":suspended,"verificationDiagnostic":verification_error,"policyBoundary":policy_boundary(verification_error.as_deref()),
        "progress":{"grantWork":consumed,"totalWork":state.total_work,"ordinalIndexUsed":index.is_some(),"semanticGoals":state.goals.len(),"candidatePlans":state.plans.len(),"pendingTransitions":state.agenda.len(),"realizationCursor":state.realization_cursor},
        "modelRevision":model.revision,"generalLanguageQualified":false,"worldFactsAsserted":false,
        "derivationSelection":"cost, finite tree node count, exact acquired yield, stable evidence and tree identity; segment arities remain distinct",
        "checkpointAuthority":"host-owned durable cognition; digest detects corruption, not an authorization signature"}))
}

#[cfg(test)]
mod indexed_tests{
    use super::*;
    #[test]
    fn exact_generation_index_preserves_surface_and_resumes_global_ordinals(){
        let cancel=AtomicBool::new(false);
        let model=super::super::execute_cancelable(&json!({"operation":"cognition.language.bootstrap"}),&cancel).unwrap()["model"].clone();
        let parsed=super::super::parse(&json!({"model":model,"text":"Control uses Knowledge.","language":"en","grant":{"work":100000,"memoryBytes":268435456u64}}),&cancel).unwrap();
        assert_eq!(parsed["state"],"understood");
        let meaning=parsed["interpretations"][0]["meaning"].clone();
        let mut request=json!({"model":model,"meaning":meaning,"language":"en","grant":{"work":100000,"memoryBytes":268435456u64}});
        let baseline=realize_indexed(&request,&cancel,false).unwrap();
        let indexed=realize_indexed(&request,&cancel,true).unwrap();
        assert_eq!(baseline["state"],"realized");assert_eq!(indexed["state"],"realized");
        assert_eq!(indexed["text"],baseline["text"]);assert_eq!(indexed["meaning"],baseline["meaning"]);
        assert_eq!(indexed["selected"]["evidence"],baseline["selected"]["evidence"]);
        assert_eq!(indexed["selected"]["tree"],baseline["selected"]["tree"]);
        assert_eq!(indexed["progress"]["ordinalIndexUsed"],true);
        assert!(indexed["progress"]["totalWork"].as_u64().unwrap()<baseline["progress"]["totalWork"].as_u64().unwrap());
        request["grant"]["work"]=json!(7);
        let pending=realize_indexed(&request,&cancel,false).unwrap();assert_eq!(pending["state"],"suspended");
        request["generationCheckpoint"]=pending["generationCheckpoint"].clone();request["grant"]["work"]=json!(100000);
        let resumed=realize_indexed(&request,&cancel,true).unwrap();
        assert_eq!(resumed["state"],"realized");assert_eq!(resumed["text"],indexed["text"]);
        assert_eq!(resumed["meaning"],indexed["meaning"]);
        eprintln!("generation transitions baseline={} indexed={}",baseline["progress"]["totalWork"],indexed["progress"]["totalWork"]);
    }
}
