//! Original sentence-boundary supervision for multi-turn-sized objectives.
//! Trains on published source sentence annotations and within-sentence
//! punctuation; no external model or task phrase rules.
use super::*;
const SCHEMA:&str="asterion.control.discourse-boundary/1";
#[derive(Clone,Debug,Serialize,Deserialize)]
#[serde(rename_all="camelCase")]
pub struct BoundaryModel{schema:String,pub revision:String,pub predecessor_source_commit:String,weights:SparseWeights,pub training:Value}
#[derive(Clone,Copy)]
struct Candidate{start:usize,end:usize}
fn candidates(text:&str)->Vec<Candidate>{
    let chars=text.char_indices().collect::<Vec<_>>();let mut result=vec![];let mut i=0;
    while i<chars.len(){let(ch_start,ch)=chars[i];if !matches!(ch,'.'|'?'|'!'|'。'|'？'|'！'){i+=1;continue;}
        i+=1;while i<chars.len()&&matches!(chars[i].1,'.'|'?'|'!'|'。'|'？'|'！'){i+=1;}
        while i<chars.len()&&matches!(chars[i].1,'"'|'\''|'”'|'’'|')'|']'|'}'|'」'|'』'){i+=1;}
        result.push(Candidate{start:ch_start,end:chars.get(i).map_or(text.len(),|r|r.0)});
    }result
}
fn boundary_features(text:&str,c:Candidate)->Vec<u64>{
    let mut out=vec![];let left=&text[..c.start];let right=&text[c.end..];let mark=&text[c.start..c.end];
    f(&mut out,&["boundary","bias"]);f(&mut out,&["boundary","punctuation",mark]);
    if left.chars().last().is_some_and(char::is_whitespace){f(&mut out,&["boundary","left-gap"]);}
    if right.chars().next().is_some_and(char::is_whitespace){f(&mut out,&["boundary","right-gap"]);}else if !right.is_empty(){f(&mut out,&["boundary","adjacent-right"]);}
    if let Some(ch)=left.chars().last(){f(&mut out,&["boundary","left-class",if ch.is_ascii_digit(){"number"}else if ch.is_alphabetic(){"letter"}else{"other"}]);}
    if let Some(ch)=right.trim_start().chars().next(){f(&mut out,&["boundary","right-class",if ch.is_uppercase(){"upper"}else if ch.is_lowercase(){"lower"}else if ch.is_numeric(){"number"}else{"other"}]);}else{f(&mut out,&["boundary","end-of-document"]);}
    let previous=left.split_whitespace().rev().take(2).collect::<Vec<_>>();let following=right.split_whitespace().take(2).collect::<Vec<_>>();
    for(i,word)in previous.iter().enumerate(){let token=Token::new(word,0,word.len(),4);token_features(&mut out,if i==0{"boundary-prev"}else{"boundary-prev2"},Some(&token),"");
        if word.contains('.') {f(&mut out,&["boundary","previous-has-dot"]);}}
    for(i,word)in following.iter().enumerate(){let token=Token::new(word,0,word.len(),4);token_features(&mut out,if i==0{"boundary-next"}else{"boundary-next2"},Some(&token),"");}
    if let(Some(previous),Some(following))=(previous.first(),following.first()){f(&mut out,&["boundary","context",&previous.to_lowercase(),mark,&following.to_lowercase()]);}
    unique(&mut out);out
}
struct Original{document:String,id:String,text:String}
fn originals(input:&str,c:&AtomicBool)->Result<Vec<Original>>{
    let mut doc=String::new();let mut id=String::new();let mut out=vec![];
    for line in input.lines(){cancelled(c)?;
        if let Some(v)=line.strip_prefix("# newdoc id = "){doc=v.to_owned();}
        else if let Some(v)=line.strip_prefix("# sent_id = "){id=v.to_owned();}
        else if let Some(v)=line.strip_prefix("# text = "){if id.is_empty()||doc.is_empty(){return Err("E_BOUNDARY: original source identities".into());}out.push(Original{document:doc.clone(),id:id.clone(),text:v.trim_end().into()});}
    }
    if out.is_empty()||out.iter().map(|r|&r.id).collect::<BTreeSet<_>>().len()!=out.len(){return Err("E_BOUNDARY: original source sentence scope".into());}Ok(out)
}
#[derive(Clone)]
struct Example{features:Vec<u64>,target:usize}
fn examples(rows:&[Original],c:&AtomicBool)->Result<(Vec<Example>,u64)>{
    let mut out=vec![];let mut no_terminal=0;
    for(i,row)in rows.iter().enumerate(){cancelled(c)?;
        let mut sample=row.text.clone();if let Some(next)=rows.get(i+1).filter(|r|r.document==row.document){sample.push(' ');sample.push_str(&next.text);}
        let mut terminal=false;for p in candidates(&sample).into_iter().filter(|p|p.start<row.text.len()){
            let positive=p.end==row.text.len();terminal|=positive;
            out.push(Example{features:boundary_features(&sample,p),target:usize::from(positive)});
        }if !terminal{no_terminal+=1;}
    }Ok((out,no_terminal))
}
#[derive(Default)]
struct Counts{tp:u64,fp:u64,fn_:u64,tn:u64}
impl Counts{
    fn summary(&self)->Value{json!({"trueBoundary":self.tp,"falseBoundary":self.fp,"missedBoundary":self.fn_,"trueInternalPunctuation":self.tn})}
    fn f1(&self)->f64{2.*self.tp as f64/(2*self.tp+self.fp+self.fn_).max(1)as f64}
}
fn evaluate(rows:&[Example],weights:&SparseWeights,c:&AtomicBool)->Result<Counts>{
    let mut result=Counts::default();for row in rows{cancelled(c)?;let predicted=best(&weights.scores(&row.features),|_|true).ok_or("E_BOUNDARY: class")?.0;
        match(row.target,predicted){(1,1)=>result.tp+=1,(0,1)=>result.fp+=1,(1,0)=>result.fn_+=1,(0,0)=>result.tn+=1,_=>return Err("E_BOUNDARY: unexpected class".into())}}
    Ok(result)
}
fn identity(model:&BoundaryModel)->Result<String>{let mut borrowed=model.clone();borrowed.revision.clear();Ok(hash(&serde_json::to_vec(&borrowed).map_err(|e|e.to_string())?))}
pub fn validate(model:&BoundaryModel)->Result<()>{
    if model.schema!=SCHEMA||model.weights.classes!=2||!model.weights.valid()||model.revision!=identity(model)?{return Err("E_BOUNDARY: learned component identity".into());}Ok(())
}
pub fn fit(fit:&str,dev:&str,source_commit:&str,epochs:usize,c:&AtomicBool)->Result<BoundaryModel>{
    let train=originals(fit,c)?;let development=originals(dev,c)?;
    let ids=train.iter().map(|r|&r.id).collect::<BTreeSet<_>>();if development.iter().any(|r|ids.contains(&r.id))||epochs==0{return Err("E_SCOPE: original boundary development partition overlaps".into());}
    let fit_sha=hash(fit.as_bytes());let dev_sha=hash(dev.as_bytes());let train_n=train.len();let dev_n=development.len();let(train,no_train)=examples(&train,c)?;let(dev,no_dev)=examples(&development,c)?;
    let mut weights=TrainWeights::new(2);let mut incumbent=None;let mut best_f1=-1.;let mut history=vec![];
    let mut order=(0..train.len()).collect::<Vec<_>>();let mut random=0x9e3779b97f4a7c15u64;
    for epoch in 0..epochs{for i in(1..order.len()).rev(){random^=random<<13;random^=random>>7;random^=random<<17;order.swap(i,random as usize%(i+1));}
        for &i in &order{cancelled(c)?;let row=&train[i];let predicted=best(&weights.scores(&row.features),|_|true).unwrap().0;weights.update(&row.features,row.target,predicted)?;}
        let frozen=weights.freeze();let counts=evaluate(&dev,&frozen,c)?;history.push(json!({"epoch":epoch+1,"developmentCounts":counts.summary()}));
        if counts.f1()>best_f1{best_f1=counts.f1();incumbent=Some(frozen);}
    }
    let mut weights=incumbent.ok_or("E_BOUNDARY: fitted model")?;weights.pack();weights.narrow();weights.shrink();
    let mut model=BoundaryModel{schema:SCHEMA.into(),revision:String::new(),predecessor_source_commit:source_commit.into(),weights,
        training:json!({"fitSha256":fit_sha,"developmentSha256":dev_sha,"fitSentences":train_n,"developmentSentences":dev_n,"fitPunctuationCandidates":train.len(),"fitWithoutTerminalPunctuation":no_train,"developmentWithoutTerminalPunctuation":no_dev,"developmentHistory":history,"withinDocumentAdjacentOriginalSentencesReconstructed":true,"externalModelUsed":false})};
    model.revision=identity(&model)?;Ok(model)
}
pub fn assess(model:&BoundaryModel,fit:&str,dev:&str,held:&str,c:&AtomicBool)->Result<Value>{
    validate(model)?;if model.training["fitSha256"]!=hash(fit.as_bytes())||model.training["developmentSha256"]!=hash(dev.as_bytes()){return Err("E_SCOPE: boundary original fit changed".into());}
    let known=originals(fit,c)?.into_iter().chain(originals(dev,c)?).map(|r|r.id).collect::<BTreeSet<_>>();
    let rows=originals(held,c)?;if rows.iter().any(|r|known.contains(&r.id)){return Err("E_SCOPE: held boundary source overlaps".into());}
    let count=rows.len();let(rows,missing)=examples(&rows,c)?;let result=evaluate(&rows,&model.weights,c)?;
    Ok(json!({"modelRevision":model.revision,"heldSha256":hash(held.as_bytes()),"heldSentences":count,"heldWithoutTerminalPunctuation":missing,"heldPunctuationCandidates":rows.len(),"counts":result.summary(),"punctuationBoundaryF1":result.f1(),"heldParametersUpdated":false,"generalUnderstandingQualified":false}))
}
pub fn write_gzip(model:&BoundaryModel,out:impl Write)->Result<()>{validate(model)?;let mut writer=flate2::write::GzEncoder::new(out,flate2::Compression::best());serde_json::to_writer(&mut writer,model).map_err(|e|e.to_string())?;writer.finish().map_err(|e|e.to_string())?;Ok(())}
pub fn read_gzip(input:impl Read,maximum:u64)->Result<BoundaryModel>{let mut limited=std::io::BufReader::with_capacity(crate::DECODE_STREAM_BUFFER_BYTES,flate2::read::GzDecoder::new(input).take(maximum.saturating_add(1)));let mut model:BoundaryModel=serde_json::from_reader(&mut limited).map_err(|e|e.to_string())?;
    if limited.get_ref().limit()==0{return Err("E_RESOURCE: native boundary component admission".into());}validate(&model)?;model.weights.shrink();Ok(model)}
pub fn resident_bytes(model:&BoundaryModel)->u64{model.weights.resident()+65536}
/// Preserve every byte of the original request. Learned punctuation
/// boundaries and explicit blank lines are candidate sentence divisions;
/// fenced code is one opaque source segment, never mistaken for a request.
pub fn segments(model:&BoundaryModel,text:&str,c:&AtomicBool)->Result<Vec<Value>>{
    let mut spans=vec![];let mut start=0;let mut fences=vec![];let mut open=None;
    // Fences are a document structure, not an instruction or language rule.
    let mut line_start=0;for line in text.split_inclusive('\n'){cancelled(c)?;
        if line.trim_start().starts_with("```"){if let Some(begin)=open.take(){fences.push((begin,line_start+line.len()));}else{open=Some(line_start);}}line_start+=line.len();
    }if let Some(begin)=open{fences.push((begin,text.len()));}
    let mut divisions=BTreeSet::new();for marker in candidates(text){cancelled(c)?;if fences.iter().any(|(a,b)|*a<=marker.start&&marker.start<*b){continue;}
        let decision=best(&model.weights.scores(&boundary_features(text,marker)),|_|true).ok_or("E_BOUNDARY: candidate decision")?;
        if decision.0==1{divisions.insert(marker.end);}
    }
    for (offset,_) in text.match_indices("\n\n"){if !fences.iter().any(|(a,b)|*a<=offset&&offset<*b){divisions.insert(offset+2);}}
    for (a,b)in &fences{divisions.insert(*a);divisions.insert(*b);}
    divisions.insert(text.len());
    for end in divisions{if end<=start{continue;}let literal=&text[start..end];let opaque=fences.iter().any(|(a,b)|*a<=start&&end<=*b);
        let kind=if opaque{"literal-code-block"}else if literal.trim().is_empty(){"whitespace"}else{"sentence-hypothesis"};
        spans.push(json!({"byteSpan":[start,end],"kind":kind,"originalText":literal}));start=end;
    }
    Ok(spans)
}

impl BoundaryModel{pub fn coefficient_count(&self)->usize{self.weights.coefficient_count()}}
