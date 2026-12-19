//! Hash-pinned original CoNLL-U annotations become WP09 aligned observations.
//! Dependency interpretation is linguistic evidence, never a world fact.
use super::*;
use std::collections::BTreeSet;
#[derive(Clone)]
struct Token{id:usize,lemma:String,category:String,features:Features,head:usize,relation:String,start:usize,end:usize}
fn node(index:usize,tokens:&[Token],children:&[Vec<usize>],language:&str,nodes:&mut Vec<Value>,visiting:&mut BTreeSet<usize>)->Result<(String,Value,BTreeSet<usize>),String>{
    if !visiting.insert(index){return Err("cyclic-dependency-annotation".into());}
    let token=&tokens[index];let mut edges=Vec::new();let mut relations=serde_json::Map::new();let mut covered=BTreeSet::from([index]);let mut counts=BTreeMap::<String,usize>::new();let mut alignment=json!({"/head":"$lexical"});
    for child in &children[index]{let count=counts.entry(tokens[*child].relation.clone()).or_default();let role=format!("{}#{}",tokens[*child].relation,count);*count+=1;
        let(id,meaning,descendants)=node(*child,tokens,children,language,nodes,visiting)?;edges.push(json!({"role":role,"id":id}));relations.insert(role.clone(),meaning);covered.extend(descendants);alignment[format!("/relations/{}",role.replace('~',"~0").replace('/',"~1"))]=json!(role);
    }
    let mut spans=Vec::<Value>::new();let mut start:Option<usize>=None;let mut previous=0;
    for covered in &covered{if start.is_some()&&*covered!=previous+1{spans.push(json!([tokens[start.unwrap()].start,tokens[previous].end]));start=None;}if start.is_none(){start=Some(*covered);}previous=*covered;}
    if let Some(start)=start{spans.push(json!([tokens[start].start,tokens[previous].end]));}
    let meaning=json!({"head":token.lemma,"relations":relations});let id=format!("token-{}",token.id);
    nodes.push(json!({"id":id,"category":token.category,"features":token.features,"children":edges,"lexeme":format!("{language}:{}:{}",token.category,token.lemma),"lemma":token.lemma,"language":language,"lexicalFeatures":token.features,"lexicalSpan":[token.start,token.end],"spans":spans,"meaning":meaning,"lexicalMeaning":token.lemma,"semanticAlignment":alignment}));
    visiting.remove(&index);Ok((id,meaning,covered))
}
fn sentence_original(block:&str,document:&Value,ordinal:usize)->Result<Value,String>{
    let language=text(document,"language")?;let mut original=None;let mut identifier=None;let mut rows=Vec::new();
    for line in block.lines(){if let Some(value)=line.strip_prefix("# text = "){original=Some(value);}else if let Some(value)=line.strip_prefix("# sent_id = "){identifier=Some(value);}else if !line.starts_with('#')&&!line.trim().is_empty(){rows.push(line.split('\t').collect::<Vec<_>>());}}
    let original=original.ok_or("missing-exact-original-sentence-text")?;let identifier=identifier.map(str::to_owned).unwrap_or_else(||format!("sentence-{ordinal}"));let mut tokens=Vec::new();let mut byte_cursor=0usize;
    let mut multiword:Option<(usize,usize)>=None;let mut literal_multiword_groups=0usize;
    for fields in rows{if fields.len()!=10{return Err("invalid-conllu-column-extent".into());}
        if let Some((first,last))=fields[0].split_once('-'){
            let first=first.parse::<usize>().map_err(|_|"invalid-multiword-token-range")?;let last=last.parse::<usize>().map_err(|_|"invalid-multiword-token-range")?;
            if multiword.is_some()||first!=tokens.len()+1||last<=first{return Err("invalid-or-overlapping-multiword-token-range".into());}
            let tail=original.get(byte_cursor..).ok_or("invalid-original-character-boundary")?;
            let offset=tail.find(fields[1]).ok_or("multiword-surface-not-present-in-original-text")?;
            if !tail[..offset].chars().all(char::is_whitespace){return Err("unannotated-original-content-before-multiword-token".into());}
            multiword=Some((last,byte_cursor+offset+fields[1].len()));continue;
        }
        if fields[0].contains('.'){return Err("empty-node-has-no-literal-original-yield".into());}
        let id=fields[0].parse::<usize>().map_err(|_|"invalid-token-identity")?;if id!=tokens.len()+1||fields[2]=="_"||fields[3]=="_"{return Err("missing-or-noncontiguous-lexical-annotation".into());}
        let tail=original.get(byte_cursor..).ok_or("invalid-original-character-boundary")?;let offset=tail.find(fields[1]).ok_or("annotated-form-not-present-in-original-text")?;if !tail[..offset].chars().all(char::is_whitespace){return Err("unannotated-original-content-between-tokens".into());}
        let start=byte_cursor+offset;let end=start+fields[1].len();if end==start{return Err("empty-annotated-token".into());}let mut features=Features::from([("language".into(),language.into())]);
        if fields[5]!="_"{for feature in fields[5].split('|'){let(key,value)=feature.split_once('=').ok_or("invalid-morphological-feature")?;if features.insert(key.into(),value.into()).is_some(){return Err("duplicate-morphological-feature".into());}}}
        if let Some((last,extent))=multiword{
            if id>last||end>extent||id==last&&end!=extent{return Err("multiword-token-needs-acquired-character-segmentation".into());}
            if id==last{multiword=None;literal_multiword_groups+=1;}
        }
        tokens.push(Token{id,lemma:fields[2].into(),category:fields[3].into(),features,head:fields[6].parse().map_err(|_|"invalid-dependency-head")?,relation:fields[7].into(),start:original[..start].chars().count(),end:original[..end].chars().count()});byte_cursor=end;
    }
    if multiword.is_some(){return Err("incomplete-multiword-token-components".into());}
    if !original[byte_cursor..].chars().all(char::is_whitespace){return Err("unannotated-original-sentence-tail".into());}if tokens.is_empty(){return Err("empty-original-sentence".into());}
    let mut roots=Vec::new();let mut children=vec![Vec::new();tokens.len()];for(index,token)in tokens.iter().enumerate(){if token.head==0{roots.push(index);}else{if token.head>tokens.len()||token.head==token.id{return Err("invalid-dependency-topology".into());}children[token.head-1].push(index);}}
    if roots.len()!=1{return Err("dependency-annotation-needs-one-root".into());}let mut nodes=Vec::new();let(root,meaning,covered)=node(roots[0],&tokens,&children,language,&mut nodes,&mut BTreeSet::new())?;if covered.len()!=tokens.len(){return Err("disconnected-dependency-annotation".into());}
    let total=original.chars().count();if nodes.last().is_none_or(|n|n["spans"]!=json!([[0,total]])){return Err("source-root-yield-does-not-cover-exact-sentence".into());}
    let interpretation=json!({"kind":"linguistic-dependency-interpretation","language":language,"content":meaning});nodes.push(json!({"id":"utterance","category":"utterance","features":{"language":language},"children":[{"role":"content","id":root}],"lexeme":null,"spans":[[0,total]],"meaning":interpretation}));
    Ok(json!({"id":format!("{}:{identifier}",text(document,"id")?),"sourceWork":text(document,"sourceWork")?,"sourceRoots":document["sourceRoots"],"partition":document["partition"],"language":language,"text":original,"events":[],"tree":{"root":"utterance","nodes":nodes},"sourceDocumentSha256":document["sourceSha256"],"originalSentenceId":identifier,"literalMultiwordTokenGroups":literal_multiword_groups,"annotationAuthority":"external-source-dependency-annotations; world semantics unqualified"}))
}
pub(super) fn sentence(block:&str,document:&Value,ordinal:usize)->Result<Value,String>{
    let row=sentence_original(block,document,ordinal)?;
    match document["constructionProfile"].as_str(){
        None|Some("source-tree-v1")=>Ok(row),
        Some("relational-attachments-v1")=>factorization::factor(&row),
        _=>Err("E_LANGUAGE_INPUT: unsupported corpus construction profile".into()),
    }
}
pub(super) fn import(request:&Value,cancel:&AtomicBool)->Result<Value,String>{
    let mut observations=Vec::new();let mut rejected=Vec::new();let mut documents=Vec::new();
    for document in array(request,"documents")?{cancelled(cancel)?;let original=text(document,"text")?;let hash=asterion_store::persistence::hash(original.as_bytes());if text(document,"sourceSha256")?!=hash{return Err("E_LANGUAGE_EVIDENCE: original corpus bytes differ from pinned source digest".into());}if !matches!(text(document,"partition")?,"fit"|"selection"){return Err("E_LANGUAGE_EVIDENCE: original corpus partition".into());}
        let before=observations.len();let rejected_before=rejected.len();for(ordinal,block)in original.split("\n\n").filter(|s|!s.trim().is_empty()).enumerate(){cancelled(cancel)?;match sentence(block,document,ordinal){Ok(observation)=>observations.push(observation),Err(reason)=>rejected.push(json!({"document":document["id"],"sentenceOrdinal":ordinal,"reason":reason,"originalBlockSha256":asterion_store::persistence::hash(block.as_bytes()),"retainedSourceSha256":hash}))}}
        documents.push(json!({"id":document["id"],"sourceSha256":hash,"sourceWork":document["sourceWork"],"partition":document["partition"],"acceptedSentences":observations.len()-before,"rejectedSentences":rejected.len()-rejected_before}));
    }
    Ok(json!({"state":"imported","observations":observations,"documents":documents,"unresolvedAlignments":rejected,"rawTextUnderstood":false,"worldFactsAsserted":false,"semantics":"compositional source dependency structures; grounded world interpretation requires additional evidence"}))
}
pub(super) fn acquire(request:&Value,cancel:&AtomicBool)->Result<Value,String>{
    let mut imported=import(request,cancel)?;
    // The pinned originals have already been checked. The fitter consumes
    // aligned observations, not a second copy of the input document bodies.
    let mut fitting=serde_json::Map::new();
    for (key,value) in request.as_object().ok_or("E_LANGUAGE_INPUT: corpus request")?{
        if key!="documents"&&key!="observations"{fitting.insert(key.clone(),value.clone());}
    }
    fitting.insert("observations".into(),imported["observations"].take());
    let acquired=super::acquire(&Value::Object(fitting),cancel)?;
    Ok(json!({"state":acquired["state"],"model":acquired["model"],"acquisition":acquired,
        "corpusDocuments":imported["documents"],"unresolvedAlignments":imported["unresolvedAlignments"],
        "rawTextUnderstood":false,"worldFactsAsserted":false,"generalLanguageQualified":false}))
}

pub(super) fn morphology(request:&Value,cancel:&AtomicBool)->Result<Value,String>{
    let mut imported=import(request,cancel)?;let mut observations=Vec::new();
    let sentences=imported["observations"].take();
    let Value::Array(sentences)=sentences else{return Err("E_LANGUAGE_ALIGNMENT: corpus observations".into());};
    for sentence in sentences{
        cancelled(cancel)?;
        let chars=text(&sentence,"text")?.chars().collect::<Vec<_>>();
        for node in array(&sentence["tree"],"nodes")?{
            if node["lexeme"].is_null(){continue;}let span=node["lexicalSpan"].as_array().ok_or("E_LANGUAGE_ALIGNMENT: corpus lexical span")?;
            let start=span[0].as_u64().ok_or("E_LANGUAGE_ALIGNMENT: corpus lexical start")? as usize;let end=span[1].as_u64().ok_or("E_LANGUAGE_ALIGNMENT: corpus lexical end")? as usize;
            let surface=chars.get(start..end).ok_or("E_LANGUAGE_ALIGNMENT: corpus lexical extent")?.iter().collect::<String>();
            observations.push(json!({"id":format!("{}:{}",text(&sentence,"id")?,text(node,"id")?),"sourceWork":sentence["sourceWork"],"sourceRoots":sentence["sourceRoots"],"partition":sentence["partition"],
                "lemma":node["lemma"],"surface":surface,"language":sentence["language"],"category":node["category"],"features":node["lexicalFeatures"]}));
        }
    }
    let result=native("text.acquire-morphology",json!({"observations":observations,"policy":request["policy"]}),request,cancel)?;
    Ok(json!({"state":result["state"],"morphology":result["morphology"],"selection":result["selection"],"exactFraction":result["exactFraction"],
        "lexicalObservationCount":observations.len(),"corpusDocuments":imported["documents"],"unresolvedAlignments":imported["unresolvedAlignments"],
        "selectionUsedToFit":false,"generalLanguageQualified":false,"worldFactsAsserted":false}))
}
