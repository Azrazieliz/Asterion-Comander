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
const ENGLISH_RELATIONAL_PROFILE:&str="english-relational-attachments-v2";
const RELATIONAL_ADJACENT_PROFILE:&str="relational-adjacent-attachments-v2";

pub(super) fn construction_profile(document:&Value,english_default:bool)->&str{
    document["constructionProfile"].as_str().unwrap_or_else(||{
        if english_default&&document["language"]=="en"&&document["constructionProfile"].is_null(){
            ENGLISH_RELATIONAL_PROFILE
        }else{"source-tree-v1"}
    })
}

/// Keep original input slices, including their line endings. Old renewable
/// imports keep the delimiter convention their saved offsets were built on.
pub(super) fn source_block<'a>(remaining:&'a str,document:&Value,english_default:bool)->(&'a str,usize){
    if (english_default&&document["language"]=="en"&&construction_profile(document,true)==ENGLISH_RELATIONAL_PROFILE)
        ||construction_profile(document,english_default)==RELATIONAL_ADJACENT_PROFILE{
        let mut end=0;
        for line in remaining.split_inclusive('\n'){
            if line.trim().is_empty(){return (&remaining[..end],end+line.len());}
            end+=line.len();
        }
        return (remaining,remaining.len());
    }
    let delimiter=remaining.find("\n\n");
    let end=delimiter.unwrap_or(remaining.len());
    (&remaining[..end],end+if delimiter.is_some(){2}else{0})
}

fn sentence_original(block:&str,document:&Value,ordinal:usize,basic_tree_only:bool)->Result<Value,String>{
    let language=text(document,"language")?;let mut original=None;let mut identifier=None;let mut rows=Vec::new();
    for line in block.lines(){if let Some(value)=line.strip_prefix("# text = "){original=Some(value);}else if let Some(value)=line.strip_prefix("# sent_id = "){identifier=Some(value);}else if !line.starts_with('#')&&!line.trim().is_empty(){rows.push(line.split('\t').collect::<Vec<_>>());}}
    let original=original.ok_or("missing-exact-original-sentence-text")?;let identifier=identifier.map(str::to_owned).unwrap_or_else(||format!("sentence-{ordinal}"));let mut tokens=Vec::new();let mut byte_cursor=0usize;
    let mut multiword:Option<(usize,usize)>=None;let mut literal_multiword_groups=0usize;let mut enhanced_excluded=0usize;
    for fields in rows{if fields.len()!=10{return Err("invalid-conllu-column-extent".into());}
        if let Some((first,last))=fields[0].split_once('-'){
            let first=first.parse::<usize>().map_err(|_|"invalid-multiword-token-range")?;let last=last.parse::<usize>().map_err(|_|"invalid-multiword-token-range")?;
            if multiword.is_some()||first!=tokens.len()+1||last<=first{return Err("invalid-or-overlapping-multiword-token-range".into());}
            let tail=original.get(byte_cursor..).ok_or("invalid-original-character-boundary")?;
            let offset=tail.find(fields[1]).ok_or("multiword-surface-not-present-in-original-text")?;
            if !tail[..offset].chars().all(char::is_whitespace){return Err("unannotated-original-content-before-multiword-token".into());}
            multiword=Some((last,byte_cursor+offset+fields[1].len()));continue;
        }
        if let Some((major,minor))=fields[0].split_once('.'){
            // Enhanced decimal annotations have no original surface and
            // cannot be fit as grammar nodes. Their valid presence need not
            // invalidate the independently aligned integer-ID basic tree.
            if basic_tree_only&&major.parse::<usize>().ok()==Some(tokens.len())&&
                minor.parse::<usize>().is_ok_and(|value|value>0)&&fields[6]=="_"&&fields[7]=="_"{
                enhanced_excluded+=1;continue;
            }
            return Err("empty-node-has-no-literal-original-yield".into());
        }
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
    let mut row=json!({"id":format!("{}:{identifier}",text(document,"id")?),"sourceWork":text(document,"sourceWork")?,"sourceRoots":document["sourceRoots"],"partition":document["partition"],"language":language,"text":original,"events":[],"tree":{"root":"utterance","nodes":nodes},"sourceDocumentSha256":document["sourceSha256"],"originalSentenceId":identifier,"literalMultiwordTokenGroups":literal_multiword_groups,"annotationAuthority":"external-source-dependency-annotations; world semantics unqualified"});
    if enhanced_excluded>0{row["surfaceFreeEnhancedAnnotationsExcluded"]=json!(enhanced_excluded);}
    Ok(row)
}
pub(super) fn sentence(block:&str,document:&Value,ordinal:usize,english_default:bool)->Result<Value,String>{
    let profile=construction_profile(document,english_default);
    let english_adjacent=profile==ENGLISH_RELATIONAL_PROFILE&&document["language"]=="en";
    let mut row=sentence_original(block,document,ordinal,english_adjacent||profile==RELATIONAL_ADJACENT_PROFILE)?;
    match profile{
        "source-tree-v1"=>Ok(row),
        "relational-attachments-v1"=>factorization::factor(&row),
        RELATIONAL_ADJACENT_PROFILE=>factorization::relational_adjacent(&row),
        ENGLISH_RELATIONAL_PROFILE if english_adjacent=>match factorization::english_adjacent(&row){
            // A default is not an instruction to throw away usable source
            // evidence if the exact basic tree cannot be relationally factored.
            Err(reason) if english_default&&document["constructionProfile"].is_null()=>{
                row["constructionProfile"]=json!("source-tree-v1");
                row["constructionFallback"]=json!(reason);
                Ok(row)
            },
            result=>result,
        },
        _=>Err("E_LANGUAGE_INPUT: unsupported corpus construction profile".into()),
    }
}
pub(super) fn import(request:&Value,cancel:&AtomicBool)->Result<Value,String>{
    let mut observations=Vec::new();let mut rejected=Vec::new();let mut documents=Vec::new();
    for document in array(request,"documents")?{cancelled(cancel)?;let original=text(document,"text")?;let hash=asterion_store::persistence::hash(original.as_bytes());if text(document,"sourceSha256")?!=hash{return Err("E_LANGUAGE_EVIDENCE: original corpus bytes differ from pinned source digest".into());}if !matches!(text(document,"partition")?,"fit"|"selection"){return Err("E_LANGUAGE_EVIDENCE: original corpus partition".into());}
        let before=observations.len();let rejected_before=rejected.len();
        let mut remaining=original;let mut ordinal=0;
        while !remaining.is_empty(){
            cancelled(cancel)?;
            let (block,consumed)=source_block(remaining,document,true);
            remaining=&remaining[consumed..];
            if block.trim().is_empty(){continue;}
            match sentence(block,document,ordinal,true){
                Ok(observation)=>observations.push(observation),
                Err(reason)=>rejected.push(json!({"document":document["id"],"sentenceOrdinal":ordinal,"reason":reason,
                    "originalBlockSha256":asterion_store::persistence::hash(block.as_bytes()),"retainedSourceSha256":hash})),
            }
            ordinal+=1;
        }
        documents.push(json!({"id":document["id"],"sourceSha256":hash,"sourceWork":document["sourceWork"],"partition":document["partition"],
            "constructionProfile":construction_profile(document,true),"acceptedSentences":observations.len()-before,"rejectedSentences":rejected.len()-rejected_before}));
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

// Morphological evidence does not require the entire dependency tree to be
// licensed. Preserve the exact pinned surface and withhold anything that
// cannot be placed on it, without discarding other words in that sentence.
fn observed_prefix(source:&str,offset:usize,form:&str)->Option<(usize,usize)>{
    if form.is_empty()||form=="_"{return None;}
    let tail=source.get(offset..)?;
    let body=tail.trim_start();
    body.strip_prefix(form)?;
    let start=source.len()-body.len();
    Some((start,start+form.len()))
}

fn licensed_token_end(source:&str,end:usize,misc:&str)->bool{
    source.get(end..).is_some_and(|tail|tail.is_empty()||tail.chars().next().is_some_and(char::is_whitespace)
        ||misc.split('|').any(|entry|entry=="SpaceAfter=No"))
}

fn original_lexical_observation(output:&mut Vec<Value>,limit:usize,document:&Value,sentence:&str,roots:&[Value],
                       fields:&[&str],span:(usize,usize),readings:bool)->Result<bool,String>{
    // Only the documented first UniDic field (lexeme reading) is used.
    // The pinned corpus export contains more MISC subfields than its README
    // describes; never infer a surface-pronunciation column from its spelling.
    // Admit exact base forms of content words only, so a lexical reading is
    // not substituted for an inflected or contextual surface pronunciation.
    let reading=if readings{
        if fields[1]!=fields[2]||!matches!(fields[3],"NOUN"|"PROPN"|"VERB"|"ADJ")
            ||!crate::voice::pronunciation::contains_kanji(fields[1]){return Ok(true);}
        let mut annotations=fields[9].split('|').filter_map(|field|
            field.strip_prefix("UnidicInfo=").or_else(||field.strip_prefix("UniDicInfo=")));
        let Some(annotation)=annotations.next()else{return Ok(true);};
        if annotations.next().is_some(){return Ok(false);}
        let Some(reading)=annotation.split(',').next().filter(|value|
            crate::voice::pronunciation::supports_kana_reading(value))else{return Ok(true);};
        Some(reading)
    }else{None};
    let observation=(||->Option<Value>{
    if fields[2].is_empty()||fields[2]=="_"||fields[3].is_empty()||fields[3]=="_"{return None;}
    let language=document["language"].as_str()?;
    let mut features=Features::from([("language".into(),language.into())]);
    if fields[5]!="_"{
        for feature in fields[5].split('|'){
            let (key,value)=feature.split_once('=')?;
            if key.is_empty()||value.is_empty()||features.insert(key.into(),value.into()).is_some(){return None;}
        }
    }
    Some(json!({"id":format!("{}:{sentence}:token-{}",document["id"].as_str()?,fields[0]),
        "sourceWork":document["sourceWork"],"sourceRoots":roots,"partition":document["partition"],
        "lemma":fields[2],"surface":fields[1],"language":language,"category":fields[3],"features":features,
        "originalSentenceId":sentence,"sourceByteSpan":span,"sourceDocumentSha256":document["sourceSha256"]}))
    })();
    let Some(mut observation)=observation else{return Ok(false);};
    if let Some(reading)=reading{
        observation["originalLexemeReading"]=json!(reading);
        observation["readingAuthority"]=json!("documented-UniDic-lForm-exact-annotated-base-form");
    }
    if output.len()>=limit{return Err("E_LIMIT: admitted linguistic observation count".into());}
    output.push(observation);
    Ok(true)
}

fn original_lexical_block(block:&str,document:&Value,ordinal:usize,roots:&[Value],output:&mut Vec<Value>,limit:usize,
                 cancel:&AtomicBool,readings:bool)->Result<Vec<&'static str>,String>{
    let mut source=None;let mut identifier=None;let mut rows=Vec::new();
    for line in block.lines(){
        cancelled(cancel)?;
        if let Some(value)=line.strip_prefix("# text = "){source=Some(value);}
        else if let Some(value)=line.strip_prefix("# sent_id = "){identifier=Some(value);}
        else if !line.starts_with('#')&&!line.trim().is_empty(){rows.push(line.split('\t').collect::<Vec<_>>());}
    }
    let Some(source)=source else{return Ok(vec!["missing-exact-original-sentence-text"]);};
    let generated=format!("sentence-{ordinal}");
    let identifier=identifier.unwrap_or(&generated);
    let mut cursor=0;let mut index=0;let mut expected=1usize;let mut withheld=Vec::new();
    while let Some(fields)=rows.get(index){
        cancelled(cancel)?;
        if fields.len()!=10{withheld.push("invalid-conllu-column-extent");break;}
        if fields[0].contains('.') {index+=1;continue;}
        if let Some((first,last))=fields[0].split_once('-'){
            let (Ok(first),Ok(last))=(first.parse::<usize>(),last.parse::<usize>())else{
                withheld.push("invalid-multiword-token-range");break;
            };
            let Some(after)=last.checked_add(1).filter(|_|first==expected&&last>first) else{
                withheld.push("invalid-multiword-token-range");break;
            };
            let Some((start,end))=observed_prefix(source,cursor,fields[1])else{
                withheld.push("multiword-surface-not-present-at-exact-cursor");break;
            };
            if !licensed_token_end(source,end,fields[9]){
                withheld.push("unlicensed-original-token-boundary");break;
            }
            let mut candidates=Vec::new();let mut offset=start;let mut exact=true;
            index+=1;
            for token in first..after{
                cancelled(cancel)?;
                while rows.get(index).is_some_and(|row|row.len()==10&&row[0].contains('.')){index+=1;}
                let Some(row)=rows.get(index).filter(|row|row.len()==10&&row[0].parse::<usize>().ok()==Some(token)) else{
                    withheld.push("invalid-multiword-component-identity");return Ok(withheld);
                };
                if exact{
                    let form=row[1];
                    if !form.is_empty()&&form!="_"&&source.get(offset..end).is_some_and(|rest|rest.starts_with(form)){
                        candidates.push((row,(offset,offset+form.len())));offset+=form.len();
                    }else{exact=false;}
                }
                index+=1;
            }
            if exact&&offset==end{
                for(row,span)in candidates{
                    if !original_lexical_observation(output,limit,document,identifier,roots,row,span,readings)?{
                        withheld.push("missing-or-invalid-original-lexical-features");
                    }
                }
            }else{withheld.push("multiword-component-forms-do-not-replay-original-token");}
            // The whole token is exactly placed even without a defensible
            // split. Continue obtaining evidence after it.
            expected=after;cursor=end;continue;
        }
        if fields[0].parse::<usize>().ok()!=Some(expected){withheld.push("invalid-token-identity");break;}
        let Some(span)=observed_prefix(source,cursor,fields[1])else{
            withheld.push("annotated-form-not-present-at-exact-cursor");break;
        };
        if !licensed_token_end(source,span.1,fields[9]){
            withheld.push("unlicensed-original-token-boundary");break;
        }
        if !original_lexical_observation(output,limit,document,identifier,roots,fields,span,readings)?{
            withheld.push("missing-or-invalid-original-lexical-features");
        }
        cursor=span.1;index+=1;expected+=1;
    }
    if !source.get(cursor..).is_some_and(|tail|tail.trim().is_empty()){
        withheld.push("unannotated-original-sentence-tail");
    }
    withheld.sort_unstable();withheld.dedup();
    Ok(withheld)
}

fn original_morphology_sources(documents:&[Value],limit:usize,cancel:&AtomicBool,readings:bool)
    ->Result<(Vec<Value>,Value,Value),String>{
    let mut observations=Vec::new();let mut receipts=Vec::new();let mut issues=Vec::new();
    for document in documents{
        cancelled(cancel)?;
        let original=text(document,"text")?;
        let hash=asterion_store::persistence::hash(original.as_bytes());
        if text(document,"sourceSha256")?!=hash{return Err("E_LANGUAGE_EVIDENCE: original corpus bytes differ from pinned source digest".into());}
        if !matches!(text(document,"partition")?,"fit"|"selection"){return Err("E_LANGUAGE_EVIDENCE: original corpus partition".into());}
        text(document,"id")?;text(document,"sourceWork")?;text(document,"language")?;
        let mut roots=array(document,"sourceRoots")?.clone();
        if roots.is_empty(){return Err("E_LANGUAGE_EVIDENCE: missing original corpus roots".into());}
        if !roots.iter().any(|root|root==hash.as_str()){roots.push(json!(hash));}
        let before=observations.len();let mut accepted=0usize;let mut rejected=0usize;let mut partial=0usize;
        // Track offsets into the original for both LF and CRLF documents.
        // The final synthetic separator is never included in an evidence span.
        let mut start=0;let mut offset=0;let mut ordinal=0;
        for line in original.split_inclusive('\n').chain(std::iter::once("\n")){
            cancelled(cancel)?;
            let end=offset;offset+=line.len();
            if !line.trim().is_empty(){continue;}
            let block=original.get(start..end).ok_or("E_LANGUAGE_ALIGNMENT: corpus block boundary")?;
            start=offset;if block.trim().is_empty(){continue;}
            let previous=observations.len();
            let withheld=original_lexical_block(block,document,ordinal,&roots,&mut observations,limit,cancel,readings)?;
            ordinal+=1;
            if observations.len()==previous{rejected+=1;}else{accepted+=1;if !withheld.is_empty(){partial+=1;}}
            if !withheld.is_empty(){
                issues.push(json!({"document":document["id"],"sentenceOrdinal":ordinal,"retainedLexicalObservations":observations.len()-previous,
                    "withheldReasons":withheld,"originalBlockSha256":asterion_store::persistence::hash(block.as_bytes()),"retainedSourceSha256":hash}));
            }
        }
        receipts.push(json!({"id":document["id"],"sourceSha256":hash,"sourceWork":document["sourceWork"],"partition":document["partition"],
            "acceptedSentences":accepted,"rejectedSentences":rejected,"partiallyAlignedSentences":partial,"lexicalObservations":observations.len()-before}));
    }
    Ok((observations,json!(receipts),json!(issues)))
}

fn same_morphology_family(left:&Value,right:&Value)->bool{
    left["language"]==right["language"]&&left["category"]==right["category"]&&left["features"]==right["features"]
}

/// A native affix rule applies only to a lemma with its required prefix and
/// suffix. Conflicting affixes prove disjointness; unknown or overlapping
/// domains are not evidence that an existing reading can be preserved.
fn separate_stem_classes(left:&Value,right:&Value)->bool{
    let l=&left["transform"];let r=&right["transform"];
    let (Some(lp),Some(ls),Some(rp),Some(rs))=(l["removePrefix"].as_str(),l["removeSuffix"].as_str(),
        r["removePrefix"].as_str(),r["removeSuffix"].as_str())else{return false;};
    (!lp.starts_with(rp)&&!rp.starts_with(lp))||(!ls.ends_with(rs)&&!rs.ends_with(ls))
}

fn morphology_covers_lemma(rule:&Value,lemma:&str)->bool{
    let change=&rule["transform"];
    let (Some(prefix),Some(suffix),Some(minimum))=(change["removePrefix"].as_str(),change["removeSuffix"].as_str(),
        change["minimumStemCharacters"].as_u64())else{return true;};
    lemma.strip_prefix(prefix).and_then(|part|part.strip_suffix(suffix))
        .is_some_and(|stem|(stem.chars().count() as u64)>=minimum)
}

#[derive(Default)]
struct FormAttestation{
    surface:String,
    features:Value,
    fit_works:BTreeSet<String>,
    fit_documents:BTreeSet<String>,
    fit_roots:BTreeSet<String>,
    mixed:bool,
    held_out_exact:bool,
    held_out_contrary:bool,
}

// Learn an attested spelling for a known, unambiguous lemma, not a new
// lexical sense or an affix rule. Independent originals must agree even
// when productive morphology cannot explain the spelling.
fn retain_corroborated_english_forms(model:&mut LanguageModel,observations:&[Value],rules:&[Value],cancel:&AtomicBool)
    ->Result<(usize,BTreeSet<String>),String>{
    let lexemes=array(&model.grammar,"lexemes")?;
    let mut locators=BTreeMap::<(&str,&str),Option<usize>>::new();
    for (index,lexeme) in lexemes.iter().enumerate(){
        if lexeme["language"]!="en"{continue;}
        let (Some(category),Some(lemma))=(lexeme["category"].as_str(),lexeme["lemma"].as_str())else{continue;};
        locators.entry((category,lemma)).and_modify(|candidate|*candidate=None).or_insert(Some(index));
    }
    let mut evidence=BTreeMap::<(usize,String),FormAttestation>::new();
    for fit in [true,false]{
        for row in observations.iter().filter(|row|(row["partition"]=="fit")==fit){
            cancelled(cancel)?;
            let (category,lemma,surface)=(text(row,"category")?,text(row,"lemma")?,text(row,"surface")?);
            let Some(index)=locators.get(&(category,lemma)).copied().flatten()else{continue;};
            let lexeme=&lexemes[index];let lexical_id=text(lexeme,"id")?;
            if !model.lexical_meanings.get(lexical_id).is_some_and(|meanings|meanings.len()==1){continue;}
            let key=(index,serde_json::to_string(&row["features"]).map_err(|error|error.to_string())?);
            if fit{
                let declared=row["features"].as_object().is_some_and(|features|features.iter().all(|(name,value)|
                    model.grammar["featureDomains"].get(name).and_then(Value::as_array).is_some_and(|values|values.contains(value))));
                if !declared||array(lexeme,"forms")?.iter().any(|form|form["features"]==row["features"])||
                    rules.iter().any(|rule|same_morphology_family(rule,row)&&morphology_covers_lemma(rule,lemma)){continue;}
                let attestation=evidence.entry(key).or_insert_with(||FormAttestation{
                    surface:surface.into(),features:row["features"].clone(),..FormAttestation::default()
                });
                if attestation.surface!=surface{attestation.mixed=true;continue;}
                attestation.fit_works.insert(text(row,"sourceWork")?.to_owned());
                attestation.fit_documents.insert(text(row,"sourceDocumentSha256")?.to_owned());
                for root in array(row,"sourceRoots")?{
                    attestation.fit_roots.insert(root.as_str().ok_or("E_LANGUAGE_EVIDENCE: attested form root")?.to_owned());
                }
            }else if let Some(attestation)=evidence.get_mut(&key){
                // The native source scope already checks partition isolation.
                // Recheck the corroboration itself before using the verdict.
                if attestation.fit_works.contains(text(row,"sourceWork")?)||
                    attestation.fit_documents.contains(text(row,"sourceDocumentSha256")?){continue;}
                if surface==attestation.surface{attestation.held_out_exact=true;}
                else{attestation.held_out_contrary=true;}
            }
        }
    }
    drop(locators);
    let lexemes=model.grammar["lexemes"].as_array_mut().ok_or("E_LANGUAGE_MODEL: mutable lexeme catalogue")?;
    let mut roots=BTreeSet::new();let mut added=0;
    for ((index,_),attestation) in evidence{
        cancelled(cancel)?;
        if attestation.mixed||attestation.fit_works.len()<2||attestation.fit_documents.len()<2||
            !attestation.held_out_exact||attestation.held_out_contrary{continue;}
        let lexeme=lexemes.get_mut(index).ok_or("E_LANGUAGE_MODEL: attested lexeme identity")?;
        let id=digest("control-corroborated-english-form",&json!({
            "lexeme":lexeme["id"],"surface":attestation.surface,"features":attestation.features,"sourceRoots":attestation.fit_roots,
        }))?;
        let form=json!({"id":id,"text":attestation.surface,"features":attestation.features,"cost":0,
            "sourceRoots":attestation.fit_roots,"evidenceKind":"exact-original-form-with-disjoint-corroboration"});
        lexeme["forms"].as_array_mut().ok_or("E_LANGUAGE_MODEL: attested forms")?.push(form);
        roots.extend(attestation.fit_roots);added+=1;
    }
    Ok((added,roots))
}

// A qualified English fit is additive to the supplied model. Do not
// replace any existing language or feature-family behavior with a newer fit.
fn attach_english_morphology(request:&Value,reply:&mut Value,documents:&[Value],observations:&[Value],cancel:&AtomicBool)->Result<(),String>{
    if request.get("model").is_none(){return Ok(());}
    let mut model=read_model(request)?;
    reply["predecessorRevision"]=json!(model.revision);
    reply["candidateModelChanged"]=json!(false);
    reply["addedEnglishRules"]=json!(0);
    reply["addedAttestedEnglishForms"]=json!(0);
    if reply["state"]!="fitted"{reply["model"]=json!(model);return Ok(());}
    let learned=&reply["morphology"];
    let current=&model.grammar["morphology"];
    if !current.is_null()&&current["schema"]!="asterion.morphology/1"{
        return Err("E_LANGUAGE_MODEL: cannot merge an unsupported morphology schema".into());
    }
    let previous=if current.is_null(){Vec::new()}else{array(current,"rules")?.clone()};
    let categories=array(&model.grammar,"categories")?;
    let domains=&model.grammar["featureDomains"];
    let mut additions=Vec::new();
    for rule in array(learned,"rules")?{
        cancelled(cancel)?;
        if rule["language"]!="en"||!categories.contains(&rule["category"]){continue;}
        let declared=rule["features"].as_object().is_some_and(|features|features.iter().all(|(key,value)|
            domains.get(key).and_then(Value::as_array).is_some_and(|values|values.contains(value))));
        if !declared||previous.iter().any(|old|same_morphology_family(old,rule)&&!separate_stem_classes(old,rule)){continue;}
        additions.push(rule.clone());
    }
    let added=additions.len();
    let mut rules=previous;rules.extend(additions);
    let mut roots=BTreeSet::<String>::new();
    let merged=if added>0{
        let inherited=current.get("evidence").and_then(Value::as_array).into_iter().flatten();
        for root in inherited.chain(array(learned,"evidence")?){
            roots.insert(root.as_str().ok_or("E_LANGUAGE_EVIDENCE: morphology source identity")?.to_owned());
        }
        let mut merged=json!({"schema":"asterion.morphology/1","rules":rules,"evidence":roots,"independentlyAccepted":false});
        merged["revision"]=json!(digest("acquired-morphology",&merged)?);
        Some(merged)
    }else{None};
    let (forms,form_roots)=retain_corroborated_english_forms(&mut model,observations,&rules,cancel)?;
    if added==0&&forms==0{reply["model"]=json!(model);return Ok(());}
    if let Some(merged)=merged{model.grammar["morphology"]=merged;}
    roots.extend(form_roots);
    let mut grammar=model.grammar.clone();grammar.as_object_mut().ok_or("E_LANGUAGE_MODEL: grammar object")?.remove("revision");
    model.grammar["revision"]=json!(digest("control-WP09-grammar-with-morphology",&grammar)?);
    model.evidence.extend(roots);model.evidence.sort();model.evidence.dedup();
    for document in documents{model.source_works.push(text(document,"sourceWork")?.to_owned());}
    model.source_works.sort();model.source_works.dedup();
    reply["model"]=json!(seal_model(model)?);
    reply["candidateModelChanged"]=json!(true);
    reply["addedEnglishRules"]=json!(added);
    reply["addedAttestedEnglishForms"]=json!(forms);
    Ok(())
}

// Inspect exact lexical evidence without fitting any parameters. This is
// the same alignment pass consumed by morphology, so independent scorers
// need not reconstruct token identities from only complete dependency trees.
pub(super) fn import_lexical(request:&Value,cancel:&AtomicBool)->Result<Value,String>{
    let documents=array(request,"documents")?;
    let limit=request["policy"]["maximumObservations"].as_u64().and_then(|value|usize::try_from(value).ok())
        .ok_or("E_LANGUAGE_INPUT: morphology observation admission")?;
    let (observations,receipts,issues)=original_morphology_sources(documents,limit,cancel,false)?;
    Ok(json!({"state":"imported","observations":observations,"corpusDocuments":receipts,"unresolvedAlignments":issues,
        "alignmentScope":"exact-original-token-spans-independent-of-dependency-replay","selectionUsedToFit":false,
        "canonicalWrite":false,"generalLanguageQualified":false,"worldFactsAsserted":false}))
}

/// Learn an unaccepted reading candidate from explicitly fit-only source
/// documents. The independent language-selection partition is never opened.
pub(super) fn acquire_readings(request:&Value,cancel:&AtomicBool)->Result<Value,String>{
    let documents=array(request,"documents")?;
    if documents.is_empty()||documents.iter().any(|d|d["partition"]!="fit"||d["language"]!="ja"){
        return Err("E_LANGUAGE_EVIDENCE: Japanese original fit documents only; selection is not reading evidence".into());
    }
    let(mut ids,mut works,mut hashes)=(BTreeSet::new(),BTreeSet::new(),BTreeSet::new());
    for doc in documents{
        if !ids.insert(text(doc,"id")?)||!works.insert(text(doc,"sourceWork")?)||!hashes.insert(text(doc,"sourceSha256")?){
            return Err("E_LANGUAGE_EVIDENCE: duplicate original reading source".into());
        }
    }
    let limit=request["policy"]["maximumObservations"].as_u64().and_then(|v|usize::try_from(v).ok()).filter(|v|*v>0)
        .ok_or("E_LANGUAGE_INPUT: explicit reading observation admission")?;
    let (observations,receipts,issues)=original_morphology_sources(documents,limit,cancel,true)?;
    let count=observations.len();
    let model=crate::voice::pronunciation::acquire_reading_candidate(observations,receipts.clone(),cancel)?;
    let entries=model["entries"].as_object().ok_or("E_INTEGRITY: reading candidate entries")?;
    let unique=entries.values().filter(|v|v.as_array().is_some_and(|a|a.len()==1)).count();
    let ambiguous=entries.len()-unique;
    Ok(json!({"state":"fitted_unaccepted","readingModel":model,"readingObservationCount":count,
        "uniqueReadingSurfaceCount":unique,"ambiguousReadingSurfaceCount":ambiguous,
        "readingScope":"documented-lexeme-reading-for-original-content-word-base-forms; no inferred surface pronunciation",
        "corpusDocuments":receipts,"unresolvedAlignments":issues,"selectionUsedToFit":false,
        "canonicalWrite":false,"generalLanguageQualified":false,"worldFactsAsserted":false,"activationAuthorized":false}))
}

pub(super) fn evaluate_readings(request:&Value,cancel:&AtomicBool)->Result<Value,String>{
    let documents=array(request,"documents")?;
    let candidate=request.get("readingModel").ok_or("E_PRONUNCIATION_EVALUATION: original fit candidate required")?;
    let model=crate::voice::pronunciation::ReadingModel::parse(candidate)?;
    // Reject overlapping source metadata before the selection text is opened.
    model.validate_selection_documents(documents)?;
    let limit=request["policy"]["maximumObservations"].as_u64().and_then(|v|usize::try_from(v).ok()).filter(|v|*v>0)
        .ok_or("E_LANGUAGE_INPUT: explicit reading selection admission")?;
    let (observations,receipts,issues)=original_morphology_sources(documents,limit,cancel,true)?;
    let measurement=model.evaluate(&observations,cancel)?;
    Ok(json!({"state":"measured_unaccepted","readingSelection":measurement,"corpusDocuments":receipts,
        "unresolvedAlignments":issues,"selectionUsedToFit":false,"canonicalWrite":false,"generalLanguageQualified":false,
        "worldFactsAsserted":false,"activationAuthorized":false}))
}

pub(super) fn morphology(request:&Value,cancel:&AtomicBool)->Result<Value,String>{
    let documents=array(request,"documents")?;
    let limit=request["policy"]["maximumObservations"].as_u64().and_then(|value|usize::try_from(value).ok())
        .ok_or("E_LANGUAGE_INPUT: morphology observation admission")?;
    let english=!documents.is_empty()&&documents.iter().all(|document|document["language"]=="en");
    // Literal lexical evidence is independent of whether the whole
    // dependency tree can replay. This matters for fused German tokens,
    // language-specific segmentation, and partially annotated originals.
    // The existing independently qualified English-only model attachment
    // remains separate; no other language is implicitly installed.
    let (observations,receipts,issues)=original_morphology_sources(documents,limit,cancel,false)?;
    let count=observations.len();
    let result=native("text.acquire-morphology",json!({"observations":observations,"policy":request["policy"]}),request,cancel)?;
    let alignment=if english{"exact-english-token-spans-independent-of-dependency-replay"}else{"exact-original-token-spans-independent-of-dependency-replay"};
    let mut reply=json!({"state":result["state"],"morphology":result["morphology"],"selection":result["selection"],"exactFraction":result["exactFraction"],
        "lexicalObservationCount":count,"corpusDocuments":receipts,"unresolvedAlignments":issues,
        "alignmentScope":alignment,"selectionUsedToFit":false,"canonicalWrite":false,"generalLanguageQualified":false,"worldFactsAsserted":false});
    if english{attach_english_morphology(request,&mut reply,documents,&observations,cancel)?;}
    Ok(reply)
}

#[cfg(test)]
mod original_lexical_tests{
    use super::*;
    #[test]
    fn language_neutral_relational_adjacency_preserves_unspaced_original_meaning(){
        let text="# sent_id = fit-ja\n# text = 猫が魚を食べる。\n1\t猫\t猫\tNOUN\t_\t_\t5\tnsubj\t_\tSpaceAfter=No\n2\tが\tが\tADP\t_\t_\t1\tcase\t_\tSpaceAfter=No\n3\t魚\t魚\tNOUN\t_\t_\t5\tobj\t_\tSpaceAfter=No\n4\tを\tを\tADP\t_\t_\t3\tcase\t_\tSpaceAfter=No\n5\t食べる\t食べる\tVERB\t_\t_\t0\troot\t_\tSpaceAfter=No\n6\t。\t。\tPUNCT\t_\t_\t5\tpunct\t_\t_";
        let hash=asterion_store::persistence::hash(text.as_bytes());
        let mut document=json!({"id":"fit-original-ja","sourceWork":"fit-ja-work","sourceSha256":hash,
            "sourceRoots":[hash],"partition":"fit","language":"ja","constructionProfile":"source-tree-v1"});
        let direct=sentence(text,&document,0,true).unwrap();
        document["constructionProfile"]=json!(RELATIONAL_ADJACENT_PROFILE);
        let factored=sentence(text,&document,0,true).unwrap();
        let before=direct["tree"]["nodes"].as_array().unwrap().last().unwrap();
        let after=factored["tree"]["nodes"].as_array().unwrap().last().unwrap();
        assert_eq!(before["meaning"],after["meaning"]);assert_eq!(before["spans"],after["spans"]);
        assert_eq!(factored["text"],"猫が魚を食べる。");
        assert_eq!(factored["constructionProfile"],RELATIONAL_ADJACENT_PROFILE);
        assert!(factored["tree"]["nodes"].as_array().unwrap().iter().all(|node|node["children"].as_array().unwrap().len()<=2));
        assert_eq!(factored["sourceDependencyMeaningPreserved"],true);
    }
    #[test]
    fn fused_original_keeps_surrounding_literal_forms_without_inventing_components(){
        let text="# sent_id = fit-1\n# text = Wir warten im Garten.\n1\tWir\twir\tPRON\t_\t_\t2\tnsubj\t_\t_\n2\twarten\twarten\tVERB\t_\t_\t0\troot\t_\t_\n3-4\tim\t_\t_\t_\t_\t_\t_\t_\t_\n3\tin\tin\tADP\t_\t_\t5\tcase\t_\t_\n4\tdem\tder\tDET\t_\tCase=Dat\t5\tdet\t_\t_\n5\tGarten\tGarten\tNOUN\t_\t_\t2\tobl\t_\tSpaceAfter=No\n6\t.\t.\tPUNCT\t_\t_\t2\tpunct\t_\t_\n\n";
        let hash=asterion_store::persistence::hash(text.as_bytes());
        let source=json!({"id":"fit-original","sourceWork":"fit-work","sourceSha256":hash,"sourceRoots":[hash],"partition":"fit","language":"de","text":text});
        let (rows,receipts,issues)=original_morphology_sources(&[source],16,&AtomicBool::new(false),false).unwrap();
        let actual=rows.iter().map(|row|row["surface"].as_str().unwrap()).collect::<Vec<_>>();
        assert_eq!(actual,["Wir","warten","Garten","."]);
        assert!(rows.iter().all(|row|row["language"]=="de"&&row["features"]["language"]=="de"&&row["partition"]=="fit"));
        assert_eq!(receipts[0]["partiallyAlignedSentences"],1);
        assert!(issues[0]["withheldReasons"].as_array().unwrap().iter().any(|reason|reason=="multiword-component-forms-do-not-replay-original-token"));
        for row in rows{
            let a=row["sourceByteSpan"][0].as_u64().unwrap() as usize;
            let z=row["sourceByteSpan"][1].as_u64().unwrap() as usize;
            assert_eq!(&"Wir warten im Garten."[a..z],row["surface"].as_str().unwrap());
        }
    }
}
