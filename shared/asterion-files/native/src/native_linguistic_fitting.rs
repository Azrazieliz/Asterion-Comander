//! Serializable induction over the existing WP09 aligned-tree mechanism.
//! Each transition commits one node, rule or independent comparison. Physical
//! grant exhaustion preserves all earlier source and induced structures.
use super::*;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all="camelCase")]
pub struct GrammarFit {
    schema:String, input_digest:String,
    pub phase:String, pub source_cursor:usize, pub node_cursor:usize,
    pub selection_cursor:usize, pub total_steps:u64,
    fit:Vec<usize>, selection:Vec<usize>, evidence:BTreeSet<String>,
    rules:BTreeMap<String,(Value,u64,BTreeSet<String>)>, lexemes:BTreeMap<String,Value>,
    domains:BTreeMap<String,BTreeSet<String>>, categories:BTreeSet<String>,
    rule_total:BTreeMap<String,u64>, identities:BTreeSet<String>, parents:BTreeMap<String,usize>,
    acquired:Vec<Value>, pub grammar:Option<Value>, comparisons:Vec<Value>, matched:usize,
}
fn identity(rows:&Value,policy:&Value)->Result<String>{
    let mut criteria=policy.clone();object(&criteria)?;
    criteria.as_object_mut().unwrap().retain(|key,_|!key.starts_with("maximum")&&key!="grammarLimits");
    crate::operative::digest_borrowed_object("linguistic-fitting-input",&[("observations",rows),("criteria",&criteria)])
}
impl GrammarFit {
    pub fn start(rows:&Value,policy:&Value,budget:&mut Budget,c:&AtomicBool)->Result<Self>{
        let input_digest=identity(rows,policy)?;
        let(fit,selection,evidence)=source_scope(array(rows)?,policy,budget,c)?;
        for value in [&policy["grammarLimits"]["maximumNodes"],&policy["maximumRules"],
            &policy["maximumLexemes"],&policy["grammarLimits"]["maximumTextBytes"],&policy["costScale"]]{
            if size(value)?==0{return Err("E_RANGE: positive linguistic acquisition profile".into());}
        }
        Ok(Self{schema:"asterion.linguistic-fitting/1".into(),input_digest,phase:"induction".into(),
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
        let result=match budget.with_live_scope(|b|super::super::grammar::realize(grammar,&row["tree"],&row["events"],b,c)){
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
