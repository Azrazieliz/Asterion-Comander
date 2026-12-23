//! Serializable induction over the existing WP09 aligned-tree mechanism.
//! Each transition commits one node, rule or independent comparison. Physical
//! grant exhaustion preserves all earlier source and induced structures.
use super::*;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all="camelCase")]
pub struct GrammarFit {
    schema:String, input_digest:String,
    #[serde(default,skip_serializing_if="is_false")]
    source_aligned_replay:bool,
    pub phase:String, pub source_cursor:usize, pub node_cursor:usize,
    pub selection_cursor:usize, pub total_steps:u64,
    fit:Vec<usize>, selection:Vec<usize>, evidence:BTreeSet<String>,
    rules:BTreeMap<String,(Value,u64,BTreeSet<String>)>, lexemes:BTreeMap<String,Value>,
    domains:BTreeMap<String,BTreeSet<String>>, categories:BTreeSet<String>,
    rule_total:BTreeMap<String,u64>, identities:BTreeSet<String>, parents:BTreeMap<String,usize>,
    acquired:Vec<Value>, pub grammar:Option<Value>, comparisons:Vec<Value>, matched:usize,
}
fn is_false(value:&bool)->bool{!*value}
fn identity(rows:&Value,policy:&Value)->Result<String>{
    let mut criteria=policy.clone();object(&criteria)?;
    criteria.as_object_mut().unwrap().retain(|key,_|!key.starts_with("maximum")&&key!="grammarLimits");
    crate::operative::digest_borrowed_object("linguistic-fitting-input",&[("observations",rows),("criteria",&criteria)])
}
/// Replaying a held original sentence is not a request for the most
/// probable canonical expression. A lower-cost acquired lexical alternative
/// or yield order can win ordinary generation while the original is fully
/// representable. Pin only existing fit-acquired rules and exact forms that
/// the held source actually witnesses, in a temporary grammar view.
fn source_replay(grammar:&Value,row:&Value,budget:&mut Budget,c:&AtomicBool)->Result<Option<Value>>{
    let literal=text(&row["text"])?;let characters=literal.chars().collect::<Vec<_>>();
    let nodes=array(&row["tree"]["nodes"])?;
    if nodes.is_empty()||row["tree"]["root"]!=nodes.last().unwrap()["id"]||spans(nodes.last().unwrap(),characters.len())?!=vec![(0,characters.len())]{return Ok(None);}
    let rule_domain=object(&grammar["featureDomains"])?;
    let mut feature="native-source-replay-rule".to_owned();
    while rule_domain.contains_key(&feature){budget.charge(1,c)?;feature.push('_');}
    let original_rules=array(&grammar["rules"])?;let original_lexemes=array(&grammar["lexemes"])?;
    let mut anchors=Vec::new();let mut selected_rules=BTreeSet::new();let mut fixed_lexemes=BTreeMap::<String,Value>::new();
    for (index,node) in nodes.iter().enumerate(){
        budget.charge(1,c)?;
        let lexical_features=if node["lexeme"].is_null(){json!({})}else{node["lexicalFeatures"].clone()};
        let(requires,children,lexical_features)=signatures(nodes,index,&lexical_features)?;
        let shape=json!({"category":node["category"],"requires":requires,"children":children,"lexicalFeatures":lexical_features,"exports":requires,"segments":yield_rule(nodes,index,&characters,budget,c)?});
        let id=crate::operative::digest("induced-synchronous-rule",&shape)?;
        if !original_rules.iter().any(|rule|rule["id"]==id){return Ok(None);}
        selected_rules.insert(id.clone());
        let mut anchor=json!({"node":node["id"],"rule":id});
        if !node["lexeme"].is_null(){
            let lexeme=name(&node["lexeme"])?;
            let Some(original)=original_lexemes.iter().find(|row|row["id"]==lexeme)else{return Ok(None);};
            let(a,z)=interval(&node["lexicalSpan"],characters.len())?;let observed=characters[a..z].iter().collect::<String>();
            let Some(form)=array(&original["forms"])?.iter().filter(|form|form["text"]==observed&&form["features"]==node["lexicalFeatures"]).min_by(|a,b|a["id"].as_str().cmp(&b["id"].as_str()))else{return Ok(None);};
            let alias=format!("source-replay:{}",crate::operative::digest("native-selection-form",&json!({"lexeme":lexeme,"form":form}))?);
            if original_lexemes.iter().any(|entry|entry["id"]==alias){return Err("E_IDENTITY: source replay alias collision".into());}
            let mut fixed=original.clone();fixed["id"]=json!(alias);fixed["lemma"]=Value::Null;fixed["forms"]=json!([form]);
            fixed_lexemes.entry(alias.clone()).or_insert(fixed);
            anchor["lexeme"]=json!(lexeme);anchor["form"]=form["id"].clone();anchor["surface"]=json!(observed);anchor["alias"]=json!(alias);
        }
        measure(&anchor,budget)?;anchors.push(anchor);
    }
    let mut view=grammar.clone();let mut tree=row["tree"].clone();
    view["featureDomains"][&feature]=json!(selected_rules);
    let rules=view["rules"].as_array_mut().ok_or("E_TYPE: replay grammar rules")?;
    rules.retain(|rule|rule["id"].as_str().is_some_and(|id|selected_rules.contains(id)));
    for rule in rules{let id=rule["id"].clone();rule["requires"][&feature]=id.clone();rule["exports"][&feature]=id;}
    view["lexemes"]=json!(fixed_lexemes.into_values().collect::<Vec<_>>());
    for (node,anchor) in tree["nodes"].as_array_mut().ok_or("E_TYPE: replay tree")?.iter_mut().zip(&anchors){
        node["features"][&feature]=anchor["rule"].clone();if anchor["alias"].is_string(){node["lexeme"]=anchor["alias"].clone();}
    }
    view["revision"]=json!(crate::operative::digest("native-original-selection-replay-view",&view)?);
    measure(&view,budget)?;measure(&tree,budget)?;
    let mut result=super::super::grammar::realize(&view,&tree,&row["events"],budget,c)?;
    result["originalFittedGrammarRevision"]=grammar["revision"].clone();
    result["sourceReplayView"]=json!({"scope":"exact-original-annotated-witnesses-in-existing-fit-grammar","rulesAndForms":anchors,"heldoutParametersUpdated":false,"canonicalWrite":false});
    Ok(Some(result))
}
impl GrammarFit {
    pub fn start(rows:&Value,policy:&Value,budget:&mut Budget,c:&AtomicBool)->Result<Self>{
        Self::start_mode(rows,policy,budget,c,false)
    }
    /// Only for a trusted caller that derives exact aligned witnesses from
    /// independently identified original source readings.
    pub fn start_source_aligned(rows:&Value,policy:&Value,budget:&mut Budget,c:&AtomicBool)->Result<Self>{
        Self::start_mode(rows,policy,budget,c,true)
    }
    fn start_mode(rows:&Value,policy:&Value,budget:&mut Budget,c:&AtomicBool,source_aligned_replay:bool)->Result<Self>{
        let input_digest=identity(rows,policy)?;
        let(fit,selection,evidence)=source_scope(array(rows)?,policy,budget,c)?;
        for value in [&policy["grammarLimits"]["maximumNodes"],&policy["maximumRules"],
            &policy["maximumLexemes"],&policy["grammarLimits"]["maximumTextBytes"],&policy["costScale"]]{
            if size(value)?==0{return Err("E_RANGE: positive linguistic acquisition profile".into());}
        }
        Ok(Self{schema:"asterion.linguistic-fitting/1".into(),input_digest,source_aligned_replay,phase:"induction".into(),
            source_cursor:0,node_cursor:0,selection_cursor:0,total_steps:0,fit,selection,evidence,
            rules:BTreeMap::new(),lexemes:BTreeMap::new(),domains:BTreeMap::new(),categories:BTreeSet::new(),
            rule_total:BTreeMap::new(),identities:BTreeSet::new(),parents:BTreeMap::new(),acquired:Vec::new(),
            grammar:None,comparisons:Vec::new(),matched:0})
    }
    pub fn advance(&mut self,rows:&Value,policy:&Value,steps:u64,budget:&mut Budget,c:&AtomicBool)->Result<u64>{
        if self.schema!="asterion.linguistic-fitting/1"||self.input_digest!=identity(rows,policy)?{
            return Err("E_INTEGRITY: changed original linguistic observations or fit criteria".into());
        }
        let rows=array(rows)?;
        if rows.len()>size(&policy["maximumObservations"])?{return Err("E_LIMIT: admitted linguistic observation count".into());}
        let retained_rules=self.grammar.as_ref().and_then(|v|v["rules"].as_array()).map_or(self.rules.len()+self.acquired.len(),Vec::len);
        let retained_lexemes=self.grammar.as_ref().and_then(|v|v["lexemes"].as_array()).map_or(self.lexemes.len(),Vec::len);
        if retained_rules>size(&policy["maximumRules"])?{return Err("E_LIMIT: acquired grammar extent".into());}
        if retained_lexemes>size(&policy["maximumLexemes"])?{return Err("E_LIMIT: acquired lexicon extent".into());}
        let start=self.total_steps;
        while self.phase!="done"&&self.total_steps-start<steps{
            match self.phase.as_str(){
                "induction"=>self.induce(rows,policy,budget,c)?, "costs"=>self.cost(policy,budget,c)?,
                "grammar"=>self.materialize(policy,budget,c)?, "selection"=>self.select(rows,budget,c)?,
                _=>return Err("E_INTEGRITY: unknown linguistic fitting phase".into()),
            }
            self.total_steps=self.total_steps.checked_add(1).ok_or("E_LIMIT: linguistic transition count")?;
        }
        Ok(self.total_steps-start)
    }
    fn induce(&mut self,rows:&[Value],policy:&Value,budget:&mut Budget,c:&AtomicBool)->Result<()>{
        let Some(&source)=self.fit.get(self.source_cursor) else{
            budget.charge(1,c)?;self.phase="costs".into();return Ok(());
        };
        let row=rows.get(source).ok_or("E_INTEGRITY: fitting source cursor")?;let literal=text(&row["text"])?;
        if literal.is_empty()||literal.len()>size(&policy["grammarLimits"]["maximumTextBytes"])?{
            return Err("E_LIMIT: actual linguistic source text".into());
        }
        let nodes=array(&row["tree"]["nodes"])?;
        if nodes.is_empty()||nodes.len()>size(&policy["grammarLimits"]["maximumNodes"])?{
            return Err("E_LIMIT: complete aligned linguistic tree".into());
        }
        let Some(node)=nodes.get(self.node_cursor) else{
            let root=nodes.last().ok_or("E_TYPE: aligned tree")?;
            if row["tree"]["root"]!=root["id"]||self.parents.len()+1!=nodes.len()
                ||spans(root,literal.chars().count())?!=vec![(0,literal.chars().count())]{
                return Err("E_SCOPE: complete connected original linguistic tree".into());
            }
            budget.charge(1,c)?;self.source_cursor+=1;self.node_cursor=0;self.identities.clear();self.parents.clear();return Ok(());
        };
        let id=name(&node["id"])?;let category=name(&node["category"])?;
        if self.identities.contains(id){return Err("E_IDENTITY: duplicate aligned linguistic node".into());}
        let mut children=BTreeSet::new();
        for edge in array(&node["children"])?{
            let child=name(&edge["id"])?;
            if !self.identities.contains(child)||child==id||self.parents.contains_key(child)||!children.insert(child.to_owned()){
                return Err("E_SCOPE: actual rooted semantic/syntactic tree".into());
            }
        }
        let lexical_features=if node["lexeme"].is_null(){json!({})}else{node["lexicalFeatures"].clone()};
        let mut domains=BTreeMap::new();
        let (lexical,rule_id,shape)=budget.with_live_scope(|b|{
            b.charge(1,c)?;b.reserve(literal.len()as u64*4+65536)?;
            let characters=literal.chars().collect::<Vec<_>>();features(&node["features"],&mut domains,b,c)?;
            let lexical=if node["lexeme"].is_null(){None}else{
                features(&lexical_features,&mut domains,b,c)?;let lexeme=name(&node["lexeme"])?;
                let(a,z)=interval(&node["lexicalSpan"],characters.len())?;
                let surface=characters[a..z].iter().collect::<String>();
                let form_shape=json!({"features":lexical_features,"text":surface});
                let form_id=crate::operative::digest("induced-lexical-form",&form_shape)?;
                let mut entry=self.lexemes.get(lexeme).cloned().unwrap_or_else(||json!({"id":lexeme,"lemma":node["lemma"],"language":node["language"],"category":category,"forms":[]}));
                if entry["lemma"]!=node["lemma"]||entry["language"]!=node["language"]||entry["category"]!=category{
                    return Err("E_IDENTITY: lexical identity changed lemma, language or category".into());
                }
                let forms=entry["forms"].as_array_mut().ok_or("E_TYPE: induced lexical forms")?;
                if !forms.iter().any(|f|f["id"]==form_id){forms.push(json!({"id":form_id,"features":lexical_features,"text":surface,"cost":0}));}
                if self.lexemes.len()+usize::from(!self.lexemes.contains_key(lexeme))>size(&policy["maximumLexemes"])?{
                    return Err("E_LIMIT: acquired lexicon extent".into());
                }
                Some((lexeme.to_owned(),entry))
            };
            let(requires,children,lexical_features)=signatures(nodes,self.node_cursor,&lexical_features)?;
            let shape=json!({"category":category,"requires":requires,"children":children,"lexicalFeatures":lexical_features,
                "exports":requires,"segments":yield_rule(nodes,self.node_cursor,&characters,b,c)?});
            let rule_id=crate::operative::digest("induced-synchronous-rule",&shape)?;
            if self.rules.len()+usize::from(!self.rules.contains_key(&rule_id))>size(&policy["maximumRules"])?{
                return Err("E_LIMIT: acquired grammar extent".into());
            }
            Ok((lexical,rule_id,shape))
        })?;
        let work=name(&row["sourceWork"])?;
        let novel=self.rules.get(&rule_id).is_none_or(|(_,_,works)|!works.contains(work));
        let old_count=self.rules.get(&rule_id).map_or(0,|(_,n,_)|*n);
        let count=old_count.checked_add(u64::from(novel)).ok_or("E_LIMIT: linguistic evidence count")?;
        let total=self.rule_total.get(category).copied().unwrap_or(0).checked_add(u64::from(novel)).ok_or("E_LIMIT: linguistic category count")?;
        // Validate and admit the complete delta before committing any bytes.
        let delta=json!({"lexical":lexical,"shape":shape,"domains":domains,"node":id,"children":children});measure(&delta,budget)?;
        if let Some((id,entry))=lexical{self.lexemes.insert(id,entry);}
        for(key,values)in domains{self.domains.entry(key).or_default().extend(values);}
        let(_,stored,works)=self.rules.entry(rule_id).or_insert_with(||(shape,0,BTreeSet::new()));
        *stored=count;works.insert(work.to_owned());self.rule_total.insert(category.to_owned(),total);
        self.categories.insert(category.to_owned());self.identities.insert(id.to_owned());
        for child in children{self.parents.insert(child,self.node_cursor);}
        self.node_cursor+=1;Ok(())
    }
    fn cost(&mut self,policy:&Value,budget:&mut Budget,c:&AtomicBool)->Result<()>{
        let Some((id,(source,count,works)))=self.rules.first_key_value() else{
            budget.charge(1,c)?;self.phase="grammar".into();return Ok(());
        };
        let total=*self.rule_total.get(name(&source["category"])?).ok_or("E_INVARIANT: acquired linguistic category mass")?;
        let cost=(-(*count as f64/total as f64).ln()*size(&policy["costScale"])? as f64).round();
        if !cost.is_finite()||cost<0.||cost>u64::MAX as f64{return Err("E_NUMERIC: exact grammar cost quantization".into());}
        let mut rule=source.clone();rule["id"]=json!(id);rule["cost"]=json!(cost as u64);rule["sourceWorks"]=json!(works);rule["sourceCount"]=json!(count);
        budget.charge(1,c)?;measure(&rule,budget)?;
        self.rules.pop_first();self.acquired.push(rule);Ok(())
    }
    fn materialize(&mut self,policy:&Value,budget:&mut Budget,c:&AtomicBool)->Result<()>{
        let mut grammar=json!({"schema":"asterion.synchronous-grammar/1","limits":policy["grammarLimits"],"featureDomains":self.domains,"categories":self.categories,
            "lexemes":self.lexemes.values().collect::<Vec<_>>(),"rules":self.acquired,"evidence":self.evidence,
            "source":"native-aligned-tree-induction","independentlyAccepted":false});
        grammar["revision"]=json!(crate::operative::digest("acquired-synchronous-grammar",&grammar)?);
        budget.charge(1,c)?;measure(&grammar,budget)?;
        self.grammar=Some(grammar);self.acquired.clear();self.lexemes.clear();self.domains.clear();self.rule_total.clear();self.phase="selection".into();Ok(())
    }
    fn select(&mut self,rows:&[Value],budget:&mut Budget,c:&AtomicBool)->Result<()>{
        let Some(&index)=self.selection.get(self.selection_cursor) else{
            budget.charge(1,c)?;self.phase="done".into();return Ok(());
        };
        let row=rows.get(index).ok_or("E_INTEGRITY: linguistic selection cursor")?;
        let grammar=self.grammar.as_ref().ok_or("E_INVARIANT: missing fitted grammar")?;
        let mut result=match budget.with_live_scope(|b|super::super::grammar::realize(grammar,&row["tree"],&row["events"],b,c)){
            Ok(result)=>result,
            Err(error)=>{
                let diagnostic=error.to_string();
                let unknown_category=diagnostic=="E_SCOPE: unique semantic tree identity/category"&&
                    array(&row["tree"]["nodes"])?.iter().any(|node|!self.categories.contains(node["category"].as_str().unwrap_or("")));
                if unknown_category||matches!(diagnostic.as_str(),"E_SCOPE: unknown acquired lexical paradigm"|"E_SCOPE: undeclared grammatical feature"|"E_SCOPE: value outside owned grammatical feature domain"){
                    json!({"state":"unresolved","reason":"unacquired-linguistic-evidence","diagnostic":diagnostic,"selectionEvidenceFitted":false,"canonicalWrite":false})
                }else{return Err(error);}
            }
        };
        if self.source_aligned_replay&&(result["state"]!="realized"||result["text"]!=row["text"]){
            if let Some(mut replayed)=budget.with_live_scope(|b|source_replay(grammar,row,b,c))?{
                replayed["canonicalAlternative"]=json!({"state":result["state"],"text":result["text"]});result=replayed;
            }
        }
        let exact=result["state"]=="realized"&&result["text"]==row["text"];
        let comparison=json!({"observation":row["id"],"sourceWork":row["sourceWork"],"exactSurface":exact,"result":result});
        measure(&comparison,budget)?;
        self.comparisons.push(comparison);self.matched+=usize::from(exact);self.selection_cursor+=1;Ok(())
    }
    pub fn result(&self,policy:&Value)->Result<Value>{
        if self.phase!="done"{return Err("E_STATE: linguistic fitting has retained unfinished work".into());}
        let minimum=policy["minimumSelectionExactFraction"].as_f64().filter(|x|x.is_finite()&&*x>=0.&&*x<=1.).ok_or("E_RANGE: independent linguistic selection fraction")?;
        let fraction=self.matched as f64/self.comparisons.len()as f64;
        Ok(json!({"state":if fraction>=minimum{"fitted"}else{"unresolved"},"grammar":self.grammar,"selection":self.comparisons,"exactFraction":fraction,
            "heldoutParametersUpdated":false,"independentSemanticAndEditorialAcceptance":"required","canonicalWrite":false}))
    }
}
