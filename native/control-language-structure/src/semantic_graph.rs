//! Learned contextual semantic classes, relations and discourse constructions.
//! Uses original STREUSLE and UCxn annotations already included in the pinned
//! corpus. No external inference, synthetic targets or predefined task handlers.
use super::*;
const CHANNELS:[&str;5]=["lexicalConcept","relationScene","relationCoding","construction","constructionRole"];
const SCHEMA:&str="asterion.control.contextual-semantic-graph/1";
#[derive(Clone,Debug,Serialize,Deserialize)]
#[serde(rename_all="camelCase")]
struct Channel{labels:Vec<String>,weights:SparseWeights}
#[derive(Clone,Debug,Serialize,Deserialize)]
#[serde(rename_all="camelCase")]
pub struct SemanticGraphModel{schema:String,pub revision:String,pub predecessor_revision:String,channels:Vec<Channel>,pub training:Value}
#[derive(Clone)]
struct Example{features:Vec<u64>,targets:[Option<String>;5]}
struct Annotated{source:String,forms:Vec<String>,targets:Vec<[Option<String>;5]>}
fn canonical_labels(value:&str,role:bool)->String{
    let mut labels=value.split(',').filter_map(|s|if role{s.split_once(':').map(|(_,v)|v)}else{Some(s)})
        .map(|s|s.split_once('#').map_or_else(||s.to_owned(),|(base,suffix)|suffix.split_once('.').map_or_else(||base.to_owned(),|(_,r)|format!("{base}.{r}"))))
        .filter(|s|!s.is_empty()).collect::<Vec<_>>();
    labels.sort();labels.dedup();labels.join(",")
}
fn originals(input:&str,c:&AtomicBool)->Result<Vec<Annotated>>{
    let mut rows=vec![];let mut source=String::new();let mut forms=vec![];let mut targets=vec![];
    let finish=|rows:&mut Vec<Annotated>,source:&mut String,forms:&mut Vec<String>,targets:&mut Vec<[Option<String>;5]>|->Result<()>{
        if forms.is_empty(){source.clear();return Ok(());}
        if source.is_empty()||forms.len()!=targets.len(){return Err("E_SEMANTIC_GRAPH: incomplete source identity".into());}
        rows.push(Annotated{source:std::mem::take(source),forms:std::mem::take(forms),targets:std::mem::take(targets)});Ok(())
    };
    for line in input.lines(){cancelled(c)?;
        if line.is_empty(){finish(&mut rows,&mut source,&mut forms,&mut targets)?;continue;}
        if let Some(id)=line.strip_prefix("# sent_id = "){source=id.into();continue;}
        if line.starts_with('#'){continue;}
        let fields=line.split('\t').collect::<Vec<_>>();if fields.len()!=10{return Err("E_SEMANTIC_GRAPH: source file row".into());}
        if fields[0].contains('-')||fields[0].contains('.') {continue;}
        if fields[0].parse::<usize>()!=Ok(forms.len()+1){return Err("E_SEMANTIC_GRAPH: original token order".into());}
        let misc=fields[9].split('|').filter_map(|field|field.split_once('=')).collect::<BTreeMap<_,_>>();
        // STREUSLE is annotated only in Reviews. Other documents' absence
        // of labels is NOT a negative example for lexical semantics.
        let reviewed=source.starts_with("reviews-");
        let lexical=misc.get("Supersense").copied().unwrap_or("");
        let same_relation=if lexical.starts_with("p."){lexical}else{""};
        let scene=misc.get("Supersense[scene]").copied().unwrap_or(same_relation);
        let coding=misc.get("Supersense[coding]").copied().unwrap_or(same_relation);
        forms.push(fields[1].into());
        targets.push([reviewed.then(||lexical.into()),reviewed.then(||scene.into()),reviewed.then(||coding.into()),
            Some(canonical_labels(misc.get("Cxn").copied().unwrap_or(""),false)),Some(canonical_labels(misc.get("CxnElt").copied().unwrap_or(""),true))]);
    }
    finish(&mut rows,&mut source,&mut forms,&mut targets)?;
    let ids=rows.iter().map(|r|&r.source).collect::<BTreeSet<_>>();
    if ids.len()!=rows.len(){return Err("E_SEMANTIC_GRAPH: duplicate original sentence identity".into());}
    Ok(rows)
}
fn coarse(tag:&str)->&str{tag.split('|').next().unwrap_or(tag)}
fn graph_features(model:&StructureModel,tokens:&[Token],tags:&[usize],state:&State,children:&[Vec<usize>],id:usize)->Vec<u64>{
    let i=id-1;let mut out=tag_features(tokens,i);
    let tag=tag_at(tags,&model.tags,Some(id));let pos=coarse(tag);let word=&tokens[i].lower;
    let rel=&model.relations[state.relations[id]];let head=state.heads[id];
    let parent_tag=tag_at(tags,&model.tags,Some(head));let parent_pos=coarse(parent_tag);
    f(&mut out,&["semantic","bias"]);f(&mut out,&["semantic","tag",tag]);f(&mut out,&["semantic","relation",rel]);
    f(&mut out,&["semantic","pos-relation",pos,rel]);f(&mut out,&["semantic","parent",pos,rel,parent_pos]);
    f(&mut out,&["semantic","word-relation",word,rel]);f(&mut out,&["semantic","word-parent",word,rel,parent_pos]);
    if let Some(parent)=token_at(tokens,Some(head)){
        f(&mut out,&["semantic","parent-word",pos,rel,&parent.lower]);f(&mut out,&["semantic","word-parent-word",word,&parent.lower]);
        if let Some(grand)=token_at(tokens,Some(state.heads[head])){f(&mut out,&["semantic","grand",pos,rel,&model.relations[state.relations[head]],&grand.lower]);}
    }
    let direction=if head<id{"left"}else{"right"};
    f(&mut out,&["semantic","parent-direction",pos,rel,parent_pos,direction]);
    for &child in &children[id]{
        let child_tag=tag_at(tags,&model.tags,Some(child));let child_rel=&model.relations[state.relations[child]];
        let child_word=&tokens[child-1].lower;
        f(&mut out,&["semantic","child",pos,child_rel,coarse(child_tag)]);
        f(&mut out,&["semantic","child-word",pos,child_rel,child_word]);
        f(&mut out,&["semantic","word-child",word,child_rel,coarse(child_tag)]);
        f(&mut out,&["semantic","word-child-word",word,child_rel,child_word]);
    }
    for &sibling in children[head].iter().filter(|&&n|n!=id){
        let srel=&model.relations[state.relations[sibling]];let spos=coarse(tag_at(tags,&model.tags,Some(sibling)));
        f(&mut out,&["semantic","sibling",pos,rel,srel,spos]);f(&mut out,&["semantic","sibling-word",pos,rel,srel,&tokens[sibling-1].lower]);
    }
    for delta in [-2isize,-1,1,2]{if let Some(neighbour)=id.checked_add_signed(delta).filter(|n|*n>0&&*n<=tokens.len()){
        f(&mut out,&["semantic","adjacent-pos",&delta.to_string(),pos,coarse(tag_at(tags,&model.tags,Some(neighbour)))]);
    }}
    if let Some(semantic)=&model.semantic{
        for lemma in semantic.lemmas(word){f(&mut out,&["semantic","lemma",&lemma]);f(&mut out,&["semantic","lemma-relation",&lemma,rel]);}
        let governor=token_at(tokens,Some(head)).map(|parent|(parent.lower.as_str(),rel.as_str()));
        let dependents=children[id].iter().map(|&child|(tokens[child-1].lower.as_str(),model.relations[state.relations[child]].as_str())).collect::<Vec<_>>();
        let neighbors=[-2isize,-1,1,2].into_iter().filter_map(|delta|id.checked_add_signed(delta).filter(|n|*n>0&&*n<=tokens.len()).map(|n|(tokens[n-1].lower.as_str(),delta.unsigned_abs()))).collect::<Vec<_>>();
        if let Some(vector)=semantic.contextual_representation(word,pos,governor,&dependents,&neighbors){
            let mut dimensions=vector.iter().enumerate().collect::<Vec<_>>();dimensions.sort_by_key(|(i,v)|(std::cmp::Reverse(v.unsigned_abs()),*i));
            for (dimension,value) in dimensions.into_iter().take(8).filter(|(_,v)|**v!=0){
                let d=dimension.to_string();let sign=if *value<0{"negative"}else{"positive"};
                f(&mut out,&["semantic","concept-profile",&d,sign,pos]);f(&mut out,&["semantic","concept-profile-role",&d,sign,rel]);
            }
        }
    }
    unique(&mut out);out
}
fn features(model:&StructureModel,tokens:&[Token],c:&AtomicBool)->Result<Vec<Vec<u64>>>{
    let(tags,state,_)=parse_tokens(model,tokens,c)?;
    let mut children=vec![vec![];tokens.len()+1];for id in 1..=tokens.len(){children[state.heads[id]].push(id);}
    (1..=tokens.len()).map(|id|{cancelled(c)?;Ok(graph_features(model,tokens,&tags,&state,&children,id))}).collect()
}
fn examples(model:&StructureModel,rows:&[Annotated],c:&AtomicBool)->Result<Vec<Example>>{
    let mut result=vec![];
    for row in rows{cancelled(c)?;
        let tokens=row.forms.iter().map(|form|Token::new(form,0,form.len(),model.affix)).collect::<Vec<_>>();
        let inputs=features(model,&tokens,c)?;
        result.extend(inputs.into_iter().zip(&row.targets).map(|(features,targets)|Example{features,targets:targets.clone()}));
    }Ok(result)
}
#[derive(Default)]
struct Counts{total:u64,correct:u64,positive_gold:u64,positive_predicted:u64,matched:u64,unknown_gold:u64}
impl Counts{
    fn add(&mut self,actual:&str,guess:&str,known:bool){
        self.total+=1;self.correct+=u64::from(actual==guess);self.unknown_gold+=u64::from(!known);
        let gold=actual.split(',').filter(|v|!v.is_empty()).collect::<BTreeSet<_>>();let prediction=guess.split(',').filter(|v|!v.is_empty()).collect::<BTreeSet<_>>();
        self.positive_gold+=gold.len()as u64;self.positive_predicted+=prediction.len()as u64;self.matched+=gold.intersection(&prediction).count()as u64;
    }
    fn f1(&self)->f64{2.*self.matched as f64/(self.positive_gold+self.positive_predicted).max(1)as f64}
    fn summary(&self)->Value{json!({"annotatedTokens":self.total,"exactAccuracy":self.correct as f64/self.total.max(1)as f64,"positiveGold":self.positive_gold,"positivePredicted":self.positive_predicted,"matchedPositive":self.matched,"positivePrecision":self.matched as f64/self.positive_predicted.max(1)as f64,"positiveRecall":self.matched as f64/self.positive_gold.max(1)as f64,"positiveF1":self.f1(),"unseenGoldBundles":self.unknown_gold})}
}
fn score(channel:&Channel,index:usize,rows:&[Example],c:&AtomicBool)->Result<Counts>{
    let mut counts=Counts::default();for row in rows{cancelled(c)?;if let Some(target)=&row.targets[index]{
        let(id,_)=best(&channel.weights.scores(&row.features),|_|true).ok_or("E_SEMANTIC_GRAPH: class decision")?;
        counts.add(target,&channel.labels[id],channel.labels.binary_search(target).is_ok());
    }}Ok(counts)
}
// Keep the initial candidate's canonical map-key order while emitting one
// channel at a time; validation never needs a second complete model DOM.
struct CanonicalChannels<'a>(&'a [Channel]);
impl Serialize for CanonicalChannels<'_>{
    fn serialize<S:serde::Serializer>(&self,serializer:S)->std::result::Result<S::Ok,S::Error>{
        use serde::ser::{SerializeSeq,Error};
        let mut seq=serializer.serialize_seq(Some(self.0.len()))?;
        for channel in self.0{let value=serde_json::to_value(channel).map_err(S::Error::custom)?;seq.serialize_element(&value)?;}
        seq.end()
    }
}
#[derive(Serialize)]
struct Identity<'a>{
    channels:CanonicalChannels<'a>,
    #[serde(rename="predecessorRevision")] predecessor_revision:&'a str,
    schema:&'a str,
    training:&'a Value,
}
fn identity(model:&SemanticGraphModel)->Result<String>{let mut writer=HashWriter(Sha256::new());
    let identity=Identity{channels:CanonicalChannels(&model.channels),predecessor_revision:&model.predecessor_revision,schema:&model.schema,training:&model.training};
    serde_json::to_writer(&mut writer,&identity).map_err(|e|e.to_string())?;
    Ok(format!("{:x}",writer.0.finalize()))
}
pub fn validate(model:&SemanticGraphModel,structure:&StructureModel)->Result<()>{
    if model.schema!=SCHEMA||model.predecessor_revision!=structure.revision||model.channels.len()!=CHANNELS.len()||
        model.channels.iter().any(|ch|ch.labels.is_empty()||!ch.labels.windows(2).all(|p|p[0]<p[1])||ch.weights.classes!=ch.labels.len()||!ch.weights.valid()){
        return Err("E_SEMANTIC_GRAPH: invalid learned component or structural predecessor".into());}
    if model.revision!=identity(model)?{return Err("E_SEMANTIC_GRAPH: component digest mismatch".into());}Ok(())
}
// Receipts are descriptive decimal evidence, not trainable weights.
fn stable_receipt(value:&mut Value){match value{
    Value::Number(number) if number.is_f64()=>*value=json!(number.to_string()),
    Value::Array(values)=>for row in values{stable_receipt(row);},
    Value::Object(values)=>for row in values.values_mut(){stable_receipt(row);},_=>{}
}}
/// Fit on original sources only, select each channel using original dev F1.
/// The independent test source is not passed to this function.
pub fn fit(structure:&StructureModel,fit_text:&str,dev_text:&str,epochs:usize,c:&AtomicBool,mut report:impl FnMut(Value))->Result<SemanticGraphModel>{
    if epochs==0||structure.training["fitSha256"]!=hash(fit_text.as_bytes())||structure.training["developmentSha256"]!=hash(dev_text.as_bytes()){
        return Err("E_SEMANTIC_GRAPH: exact predecessor source partition required".into());}
    let fit=originals(fit_text,c)?;let dev=originals(dev_text,c)?;
    let identity_set=fit.iter().map(|r|&r.source).collect::<BTreeSet<_>>();if dev.iter().any(|r|identity_set.contains(&r.source)){return Err("E_SCOPE: semantic development source overlap".into());}
    let fit_count=fit.len();let dev_count=dev.len();
    let fit=examples(structure,&fit,c)?;let dev=examples(structure,&dev,c)?;
    report(json!({"phase":"contextual-semantic-source-admission","fitSentences":fit_count,"fitTokens":fit.len(),"developmentSentences":dev_count,"developmentTokens":dev.len()}));
    let mut channels=vec![];let mut history=vec![];
    for (index,name)in CHANNELS.iter().enumerate(){
        let labels=fit.iter().filter_map(|r|r.targets[index].clone()).collect::<BTreeSet<_>>().into_iter().collect::<Vec<_>>();
        if labels.len()<2{return Err(format!("E_SEMANTIC_GRAPH: insufficient original classes for {name}"));}
        let lookup=labels.iter().enumerate().map(|(index,label)|(label,index)).collect::<BTreeMap<_,_>>();
        let mut weights=TrainWeights::new(labels.len());let mut ordering=fit.iter().enumerate().filter(|(_,r)|r.targets[index].is_some()).map(|(i,_)|i).collect::<Vec<_>>();
        let mut random=0x9e3779b97f4a7c15u64^(index as u64);let mut incumbent=None;let mut best_f1=-1.;
        for epoch in 0..epochs{
            for i in(1..ordering.len()).rev(){random^=random<<13;random^=random>>7;random^=random<<17;ordering.swap(i,random as usize%(i+1));}
            for &i in &ordering{cancelled(c)?;let row=&fit[i];let actual=lookup[row.targets[index].as_ref().unwrap()];
                let predicted=best(&weights.scores(&row.features),|_|true).unwrap().0;weights.update(&row.features,actual,predicted)?;}
            let frozen=Channel{labels:labels.clone(),weights:weights.freeze()};
            let assessment=score(&frozen,index,&dev,c)?;let receipt=json!({"phase":"contextual-semantic-fit","channel":name,"epoch":epoch+1,"classes":labels.len(),"fitTokens":ordering.len(),"development":assessment.summary()});
            report(receipt.clone());history.push(receipt);
            if assessment.f1()>best_f1{best_f1=assessment.f1();incumbent=Some(frozen);}
        }
        let mut chosen=incumbent.ok_or("E_SEMANTIC_GRAPH: trained channel")?;chosen.weights.pack();chosen.weights.narrow();chosen.weights.shrink();channels.push(chosen);
    }
    for row in &mut history{stable_receipt(row);}
    let mut result=SemanticGraphModel{schema:SCHEMA.into(),revision:String::new(),predecessor_revision:structure.revision.clone(),channels,
        training:json!({"fitSha256":hash(fit_text.as_bytes()),"developmentSha256":hash(dev_text.as_bytes()),"fitSentences":fit_count,"developmentSentences":dev_count,"source":structure.training["source"],"sourceCommit":structure.training["sourceCommit"],"license":structure.training["license"],"annotationFamilies":["STREUSLE","UCxn"],"history":history,"receiptDecimalEncoding":"exact decimal strings; model identity must not depend on binary floating-point deserialization","externalModelUsed":false,"heldParametersUpdated":false})};
    result.revision=identity(&result)?;Ok(result)
}
pub fn assess(model:&SemanticGraphModel,structure:&StructureModel,fit_text:&str,dev_text:&str,held_text:&str,c:&AtomicBool)->Result<Value>{
    validate(model,structure)?;
    if model.training["fitSha256"]!=hash(fit_text.as_bytes())||model.training["developmentSha256"]!=hash(dev_text.as_bytes()){return Err("E_SCOPE: semantic fit provenance changed".into());}
    let held_sha=hash(held_text.as_bytes());if model.training["fitSha256"]==held_sha||model.training["developmentSha256"]==held_sha{return Err("E_SCOPE: held semantic source overlap".into());}
    let known=originals(fit_text,c)?.into_iter().chain(originals(dev_text,c)?).map(|r|r.source).collect::<BTreeSet<_>>();
    let held=originals(held_text,c)?;if held.iter().any(|r|known.contains(&r.source)){return Err("E_SCOPE: held semantic sentence overlap".into());}
    let held_count=held.len();let rows=examples(structure,&held,c)?;let mut channels=serde_json::Map::new();
    for(index,name)in CHANNELS.iter().enumerate(){channels.insert((*name).into(),score(&model.channels[index],index,&rows,c)?.summary());}
    Ok(json!({"modelRevision":model.revision,"heldSha256":held_sha,"heldSentences":held_count,"heldTokens":rows.len(),"channels":channels,"originalTokenization":true,"predictedDependencyStructure":true,"heldParametersUpdated":false,"generalUnderstandingQualified":false}))
}
pub fn resident_bytes(model:&SemanticGraphModel)->u64{model.channels.iter().map(|ch|ch.weights.resident()+ch.labels.iter().map(|label|label.capacity()as u64+24).sum::<u64>()).sum::<u64>()+65536}
pub fn write_gzip(model:&SemanticGraphModel,out:impl Write)->Result<()>{
    let mut encoder=flate2::write::GzEncoder::new(out,flate2::Compression::best());serde_json::to_writer(&mut encoder,model).map_err(|e|e.to_string())?;encoder.finish().map_err(|e|e.to_string())?;Ok(())
}
pub fn read_gzip(input:impl Read,structure:&StructureModel,maximum:u64)->Result<SemanticGraphModel>{
    let mut decoder=std::io::BufReader::with_capacity(crate::DECODE_STREAM_BUFFER_BYTES,flate2::read::GzDecoder::new(input).take(maximum.saturating_add(1)));
    let mut value:SemanticGraphModel=serde_json::from_reader(&mut decoder).map_err(|e|e.to_string())?;
    if decoder.get_ref().limit()==0{return Err("E_RESOURCE: semantic model admission".into());}
    validate(&value,structure)?;for ch in &mut value.channels{ch.weights.shrink();}
    if resident_bytes(&value)>maximum{return Err("E_RESOURCE: semantic component resident extent".into());}Ok(value)
}
/// Annotate an original graph already produced by the pinned predecessor,
/// without repeating its dependency parse or accepting unbound source spans.
pub fn annotate_graph(model:&SemanticGraphModel,structure:&StructureModel,text:&str,graph:&Value,memory:u64,c:&AtomicBool)->Result<Value>{
    if model.predecessor_revision!=structure.revision||graph["modelRevision"]!=structure.revision||graph["originalSha256"]!=hash(text.as_bytes()){
        return Err("E_SCOPE: semantic graph source or structural predecessor changed".into());
    }
    let raw=graph["tokens"].as_array().ok_or("E_SEMANTIC_GRAPH: original dependency tokens")?;
    let extent=(raw.len()as u64).saturating_mul(8192).saturating_add((text.len()as u64).saturating_mul(16));
    if extent>memory{return Err(format!("E_RESOURCE: contextual semantic workspace needs {extent} bytes"));}
    let tag_ids=structure.tags.iter().enumerate().map(|(i,v)|(v.as_str(),i)).collect::<BTreeMap<_,_>>();
    let relation_ids=structure.relations.iter().enumerate().map(|(i,v)|(v.as_str(),i)).collect::<BTreeMap<_,_>>();
    let mut tokens=vec![];let mut tags=vec![];let mut state=State::new(raw.len());let mut children=vec![vec![];raw.len()+1];
    let mut previous_end=0;
    for(i,row)in raw.iter().enumerate(){cancelled(c)?;let id=i+1;
        let span=row["byteSpan"].as_array().filter(|v|v.len()==2).ok_or("E_SEMANTIC_GRAPH: source bytes")?;
        let a=span[0].as_u64().and_then(|v|usize::try_from(v).ok()).ok_or("E_SEMANTIC_GRAPH: source start")?;
        let b=span[1].as_u64().and_then(|v|usize::try_from(v).ok()).ok_or("E_SEMANTIC_GRAPH: source end")?;
        let surface=text.get(a..b).filter(|v|!v.is_empty()).ok_or("E_SEMANTIC_GRAPH: source span")?;
        if a<previous_end||row["id"]!=json!(id)||row["surface"]!=surface{return Err("E_SEMANTIC_GRAPH: original token changed".into());}previous_end=b;
        let head=row["head"].as_u64().and_then(|v|usize::try_from(v).ok()).filter(|v|*v<=raw.len()&&*v!=id).ok_or("E_SEMANTIC_GRAPH: original head")?;
        let tag=*tag_ids.get(row["tag"].as_str().unwrap_or("")).ok_or("E_SEMANTIC_GRAPH: predecessor tag")?;
        let relation=*relation_ids.get(row["relation"].as_str().unwrap_or("")).ok_or("E_SEMANTIC_GRAPH: predecessor relation")?;
        tokens.push(Token::new(surface,a,b,structure.affix));tags.push(tag);state.attach(head,id,relation);children[head].push(id);
    }
    let mut nodes=vec![];
    for (i,token)in tokens.iter().enumerate(){cancelled(c)?;let input=graph_features(structure,&tokens,&tags,&state,&children,i+1);let mut hypotheses=serde_json::Map::new();
        for(index,name)in CHANNELS.iter().enumerate(){let channel=&model.channels[index];let scores=channel.weights.scores(&input);
            if let Some((id,margin))=best(&scores,|_|true){if !channel.labels[id].is_empty(){let mut alternatives=(0..scores.len()).filter(|&j|j!=id&&!channel.labels[j].is_empty()).collect::<Vec<_>>();alternatives.sort_by_key(|&j|(std::cmp::Reverse(scores[j]),j));
                hypotheses.insert((*name).into(),json!({"labels":channel.labels[id].split(',').collect::<Vec<_>>(),"decisionMargin":margin,"alternative":alternatives.first().map(|&j|&channel.labels[j])}));}}
        }
        nodes.push(json!({"id":i+1,"surface":token.form,"byteSpan":[token.start,token.end],"hypotheses":hypotheses}));
    }
    let mut relations=vec![];let mut constructions=vec![];
    for node in &nodes{cancelled(c)?;let id=node["id"].as_u64().unwrap()as usize;let head=state.heads[id];
        let h=&node["hypotheses"];if !h["relationScene"].is_null()||!h["relationCoding"].is_null(){
            let dependency=&structure.relations[state.relations[id]];
            // UD case/mark nodes attach to the nominal or clause they
            // modify. Preserve a proposed semantic edge and the exact
            // grammatical witness, rather than inventing its endpoints.
            let (governor,object)=if head!=0&&matches!(dependency.split(':').next(),Some("case"|"mark")){
                (Some(state.heads[head]).filter(|v|*v!=0),Some(head))
            }else{(None,None)};
            relations.push(json!({"marker":id,"originalSpan":node["byteSpan"],"scene":h["relationScene"],"coding":h["relationCoding"],"governorCandidate":governor,"objectCandidate":object,"dependencyWitness":dependency,"semanticRelationshipEstablished":false}));
        }
        if let Some(roles)=h["constructionRole"]["labels"].as_array(){
            for role in roles.iter().filter_map(Value::as_str){let Some((family,element))=role.rsplit_once('.')else{continue;};
                let anchors=nodes.iter().filter(|possible|possible["hypotheses"]["construction"]["labels"].as_array().is_some_and(|labels|labels.iter().any(|label|label==family))).filter_map(|possible|possible["id"].as_u64()).collect::<Vec<_>>();
                constructions.push(json!({"roleToken":id,"role":element,"family":family,"candidateConstructionAnchors":anchors,"sourceSpan":node["byteSpan"],"scopeEstablished":false}));
            }
        }
    }
    Ok(json!({"schema":"asterion.control.semantic-graph-hypothesis/1","originalSha256":hash(text.as_bytes()),"modelRevision":model.revision,"semanticNodes":nodes,"relationalHypotheses":relations,"constructionRoleHypotheses":constructions,"meaningEstablished":false,"worldFactsAsserted":false,"externalEffectsAuthorized":false}))
}
/// Original spans with independently learned contextual semantic hypotheses,
/// never assertions, facts, or authorization.
pub fn interpret(model:&SemanticGraphModel,structure:&StructureModel,text:&str,memory:u64,c:&AtomicBool)->Result<Value>{
    let graph=analyze(structure,text,memory,c)?;let mut result=annotate_graph(model,structure,text,&graph,memory,c)?;
    result["structure"]=graph;Ok(result)
}

impl SemanticGraphModel{pub fn coefficient_count(&self)->usize{self.channels.iter().map(|c|c.weights.coefficient_count()).sum()}}
