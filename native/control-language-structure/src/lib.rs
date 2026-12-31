#![recursion_limit = "512"]
//! General source-trained dependency analysis for Asterion's native language system.
//! No predefined sentence repertoire, external model, or fixed semantic task list.
//! Original corpus annotations train dynamic POS/morphology and dependency actions;
//! source-bound structure provides hypotheses, never world facts or tool authority.
use serde::{Deserialize,Serialize};
use serde_json::{json,Value};
use sha2::{Digest,Sha256};
use std::{collections::{BTreeMap,BTreeSet,HashMap,VecDeque},io::{Read,Write},sync::atomic::{AtomicBool,Ordering}};

pub mod semantic;
pub mod objective;
pub mod operation_grounding;
pub mod source_quantification;
pub mod embedded;
pub mod multilingual_pack;
pub mod multilingual_surface;
pub mod source_morphosyntax;
pub mod discourse_function_inventory;
pub mod source_segmentation;
pub mod parallel_role_acquisition;
pub mod parallel_distributional;
pub mod parallel_lexical_bank;
pub mod semantic_graph;
pub mod embedded_semantic;
pub mod source_retrieval;
pub mod meaning;
pub mod embedded_meaning;
pub mod boundary;
pub mod discourse;
pub mod embedded_boundary;
pub mod morphology;
pub mod lexical_knowledge;
mod shared_source_shard_cache;
/// Actual immutable bundled-reference lookup work on this native thread.
/// Order: decoded asset hits/misses, original record hits/misses, verified
/// raw index hits/misses, actual decoded original bytes. No user data retained.
pub fn original_reference_cache_metrics()->[u64;7]{shared_source_shard_cache::metrics()}
/// Reserve already-accounted immutable lexical index memory for a complete
/// native interaction instead of repeatedly evicting it inside child grants.
pub use shared_source_shard_cache::OriginalReferenceCacheScope;
pub fn original_reference_working_set(reserved:u64)->OriginalReferenceCacheScope{shared_source_shard_cache::working_set_scope(reserved)}

pub mod contextual_sense;
pub mod neural_pair;
pub mod causal_sequence;
pub mod sequence_corpus;
mod sequence_annotated_source;
pub mod structural_pair;
pub mod proposition_pair;
pub mod lexical_entailment;
pub mod neural_alignment;
pub mod neural_channel_alignment;
pub mod expert_arbitration;
pub mod phrase_boundary;
pub mod joint_structure;
pub mod conceptual_roles;
pub mod role_normalization;
mod phrase_sense;
pub type Result<T>=std::result::Result<T,String>;
const SCHEMA:&str="asterion.control.general-structure/1";
const ROOT_TAG:&str="ROOT";
const EMPTY_TAG:&str="EMPTY";
fn hash(bytes:&[u8])->String{format!("{:x}",Sha256::digest(bytes))}
fn cancelled(c:&AtomicBool)->Result<()> {if c.load(Ordering::Acquire){Err("E_CANCELLED: native structure".into())}else{Ok(())}}
fn feature(parts:&[&str])->u64{
    let mut h=14695981039346656037u64;
    for p in parts {for b in (p.len() as u64).to_le_bytes().iter().chain(p.as_bytes()){h=(h^*b as u64).wrapping_mul(1099511628211);}}
    h
}
fn f(out:&mut Vec<u64>,parts:&[&str]){out.push(feature(parts));}
fn unique(out:&mut Vec<u64>){out.sort_unstable();out.dedup();}
#[derive(Clone,Debug,Serialize,Deserialize)]
pub struct Word{pub form:String,pub lemma:String,pub tag:String,pub head:usize,pub relation:String}
#[derive(Clone,Debug,Serialize,Deserialize)]
pub struct Sentence{pub source:String,pub text:String,pub words:Vec<Word>}
#[derive(Clone,Debug,Default)]
pub struct Corpus{pub sentences:Vec<Sentence>,pub splits:BTreeMap<String,Vec<String>>,pub split_counts:BTreeMap<String,BTreeMap<Vec<String>,u64>>,pub malformed:usize}
fn morph(upos:&str,features:&str)->String{
    let fields=features.split('|').filter(|v|v.starts_with("Mood=")||v.starts_with("VerbForm=")||v.starts_with("Polarity=")||v.starts_with("PronType=")).collect::<Vec<_>>();
    if fields.is_empty(){upos.to_owned()}else{format!("{}|{}",upos,fields.join("|"))}
}
/// Original basic dependencies are retained. Empty and multiword range rows
/// are represented by their actual component words, not invented arcs.
pub fn read_conllu(text:&str,c:&AtomicBool)->Result<Corpus>{
    let mut corpus=Corpus::default();let mut source=String::new();let mut sentence=String::new();let mut words=vec![];let mut ranges=vec![];let mut bad=false;
    let finish=|corpus:&mut Corpus,source:&mut String,sentence:&mut String,words:&mut Vec<Word>,ranges:&mut Vec<(usize,usize,String)>,bad:&mut bool|{
        if words.is_empty()&&source.is_empty(){return;}
        let n=words.len();let roots=words.iter().filter(|w|w.head==0).count();
        let valid=!*bad&&n>0&&roots==1&&!source.is_empty()&&words.iter().enumerate().all(|(i,w)|w.head<=n&&w.head!=i+1&&!w.form.is_empty()&&!w.relation.is_empty());
        if valid{
            for(a,b,surface)in ranges.drain(..){
                if a>0&&a<=b&&b<=n{let forms=words[a-1..b].iter().map(|w|w.form.clone()).collect::<Vec<_>>();
                    if forms.concat()==surface{let key=surface.to_lowercase();let parts=forms.iter().map(|s|s.to_lowercase()).collect::<Vec<_>>();corpus.splits.entry(key.clone()).or_insert_with(||parts.clone());let count=corpus.split_counts.entry(key).or_default().entry(parts).or_default();*count=count.saturating_add(1);}}
            }
            corpus.sentences.push(Sentence{source:std::mem::take(source),text:std::mem::take(sentence),words:std::mem::take(words)});
        }else{corpus.malformed+=1;source.clear();sentence.clear();words.clear();ranges.clear();}
        *bad=false;
    };
    for line in text.lines(){cancelled(c)?;
        if line.is_empty(){finish(&mut corpus,&mut source,&mut sentence,&mut words,&mut ranges,&mut bad);continue;}
        if let Some(id)=line.strip_prefix("# sent_id = "){source=id.to_owned();continue;}
        if let Some(t)=line.strip_prefix("# text = "){sentence=t.to_owned();continue;}
        if line.starts_with('#'){continue;}
        let fields=line.split('\t').collect::<Vec<_>>();if fields.len()!=10{bad=true;continue;}
        if let Some((a,b))=fields[0].split_once('-'){if let(Ok(a),Ok(b))=(a.parse::<usize>(),b.parse::<usize>()){ranges.push((a,b,fields[1].to_owned()));}continue;}
        if fields[0].contains('.') {continue;}
        let(Ok(id),Ok(head))=(fields[0].parse::<usize>(),fields[6].parse::<usize>())else{bad=true;continue;};
        if id!=words.len()+1{bad=true;continue;}
        words.push(Word{form:fields[1].to_owned(),lemma:fields[2].to_owned(),tag:morph(fields[3],fields[5]),head,relation:fields[7].to_owned()});
    }
    finish(&mut corpus,&mut source,&mut sentence,&mut words,&mut ranges,&mut bad);Ok(corpus)
}
#[derive(Clone,Debug)]
struct Token{form:String,lower:String,shape:String,prefix:Vec<String>,suffix:Vec<String>,start:usize,end:usize}
impl Token{
    fn new(form:&str,start:usize,end:usize,affix:usize)->Self{
        let lower=form.to_lowercase();let chars=lower.chars().collect::<Vec<_>>();let mut shape=String::new();let mut previous='\0';
        for ch in form.chars(){let class=if ch.is_uppercase(){'A'}else if ch.is_lowercase(){'a'}else if ch.is_numeric(){'d'}else if ch.is_alphabetic(){'l'}else{ch};if previous!=class{shape.push(class);previous=class;}}
        let prefix=(1..=chars.len().min(affix)).map(|n|chars[..n].iter().collect()).collect();
        let suffix=(1..=chars.len().min(affix)).map(|n|chars[chars.len()-n..].iter().collect()).collect();
        Self{form:form.into(),lower,shape,prefix,suffix,start,end}
    }
}
fn token_features(out:&mut Vec<u64>,slot:&str,token:Option<&Token>,tag:&str){
    if let Some(t)=token{
        f(out,&[slot,"word",&t.lower]);f(out,&[slot,"shape",&t.shape]);
        f(out,&[slot,"pos",tag]);f(out,&[slot,"coarse-pos",tag.split('|').next().unwrap_or(tag)]);
        for x in &t.prefix{f(out,&[slot,"prefix",x]);}for x in &t.suffix{f(out,&[slot,"suffix",x]);}
        if t.form!=t.lower{f(out,&[slot,"capitalized"]);}
    }else{f(out,&[slot,"boundary",tag]);}
}
fn tag_features(tokens:&[Token],i:usize)->Vec<u64>{
    let mut out=Vec::with_capacity(36);
    for (delta,role) in [(-2isize,"p2"),(-1,"p1"),(0,"p0"),(1,"n1"),(2,"n2")]{
        let token=i.checked_add_signed(delta).and_then(|n|tokens.get(n));
        if delta==0{token_features(&mut out,role,token,"");}else if let Some(t)=token{f(&mut out,&[role,"word",&t.lower]);f(&mut out,&[role,"shape",&t.shape]);for s in &t.suffix{f(&mut out,&[role,"suffix",s]);}}else{f(&mut out,&[role,"boundary"]);}
    }
    if let Some(left)=i.checked_sub(1).and_then(|p|tokens.get(p)){f(&mut out,&["left-current",&left.lower,&tokens[i].lower]);}
    if let Some(right)=tokens.get(i+1){f(&mut out,&["current-right",&tokens[i].lower,&right.lower]);}
    unique(&mut out);out
}
#[derive(Clone,Debug,Serialize,Deserialize)]
pub struct SparseWeights{pub classes:usize,#[serde(default,skip_serializing_if="BTreeMap::is_empty")]pub values:BTreeMap<u64,Vec<(u32,i32)>>,
    #[serde(default,skip_serializing_if="Vec::is_empty")]pub keys:Vec<u64>,#[serde(default,skip_serializing_if="Vec::is_empty")]pub offsets:Vec<u64>,
    #[serde(default,skip_serializing_if="Vec::is_empty")]pub labels:Vec<u32>,#[serde(default,skip_serializing_if="Vec::is_empty")]pub weights:Vec<i32>,
    #[serde(default,skip_serializing_if="Vec::is_empty")]pub narrow_offsets:Vec<u32>,#[serde(default,skip_serializing_if="Vec::is_empty")]pub narrow_labels:Vec<u16>,#[serde(default,skip_serializing_if="Vec::is_empty")]pub narrow_weights:Vec<i16>}
impl SparseWeights{
    pub fn coefficient_count(&self)->usize{self.weights.len()+self.narrow_weights.len()+self.values.values().map(Vec::len).sum::<usize>()}
    fn empty(classes:usize)->Self{Self{classes,values:BTreeMap::new(),keys:vec![],offsets:vec![],labels:vec![],weights:vec![],narrow_offsets:vec![],narrow_labels:vec![],narrow_weights:vec![]}}
    fn accumulate_packed_row(&self,i:usize,scores:&mut[i64]){
        if !self.narrow_offsets.is_empty(){let a=self.narrow_offsets[i]as usize;let b=self.narrow_offsets[i+1]as usize;for index in a..b{let label=self.narrow_labels[index]as usize;if let Some(score)=scores.get_mut(label){*score=(*score).saturating_add(i64::from(self.narrow_weights[index]));}}}
        else{let a=self.offsets[i]as usize;let b=self.offsets[i+1]as usize;for index in a..b{let label=self.labels[index]as usize;if let Some(score)=scores.get_mut(label){*score=(*score).saturating_add(i64::from(self.weights[index]));}}}
    }
    fn scores(&self,features:&[u64])->Vec<i64>{let mut scores=vec![0i64;self.classes];for id in features{
        if !self.keys.is_empty(){if let Ok(i)=self.keys.binary_search(id){self.accumulate_packed_row(i,&mut scores);}}
        else if let Some(row)=self.values.get(id){for &(label,weight)in row{if let Some(score)=scores.get_mut(label as usize){*score=(*score).saturating_add(i64::from(weight));}}}
    }scores}
    fn pack(&mut self){if !self.keys.is_empty(){return;}self.offsets.push(0);for(id,row)in std::mem::take(&mut self.values){self.keys.push(id);for(label,weight)in row{self.labels.push(label);self.weights.push(weight);}self.offsets.push(self.labels.len()as u64);}}
    fn narrow(&mut self){if self.keys.is_empty()||!self.narrow_offsets.is_empty(){return;}
        if self.offsets.iter().all(|&v|u32::try_from(v).is_ok())&&self.labels.iter().all(|&v|u16::try_from(v).is_ok())&&self.weights.iter().all(|&v|i16::try_from(v).is_ok()){
            self.narrow_offsets=std::mem::take(&mut self.offsets).into_iter().map(|v|v as u32).collect();self.narrow_labels=std::mem::take(&mut self.labels).into_iter().map(|v|v as u16).collect();self.narrow_weights=std::mem::take(&mut self.weights).into_iter().map(|v|v as i16).collect();
        }}
    fn shrink(&mut self){self.keys.shrink_to_fit();self.offsets.shrink_to_fit();self.labels.shrink_to_fit();self.weights.shrink_to_fit();self.narrow_offsets.shrink_to_fit();self.narrow_labels.shrink_to_fit();self.narrow_weights.shrink_to_fit();}
    fn valid(&self)->bool{if self.keys.is_empty(){return self.offsets.is_empty()&&self.labels.is_empty()&&self.weights.is_empty()&&self.narrow_offsets.is_empty()&&self.narrow_labels.is_empty()&&self.narrow_weights.is_empty()&&self.values.values().all(|row|row.iter().all(|(label,_)|(*label as usize)<self.classes));}
        if !self.values.is_empty()||!self.keys.windows(2).all(|p|p[0]<p[1]){return false;}
        if !self.narrow_offsets.is_empty(){self.offsets.is_empty()&&self.labels.is_empty()&&self.weights.is_empty()&&self.narrow_offsets.len()==self.keys.len()+1&&self.narrow_offsets.first()==Some(&0)&&self.narrow_offsets.last().is_some_and(|&n|n as usize==self.narrow_labels.len())&&self.narrow_offsets.windows(2).all(|p|p[0]<=p[1])&&self.narrow_labels.len()==self.narrow_weights.len()&&self.narrow_labels.iter().all(|label|(*label as usize)<self.classes)}else{self.narrow_labels.is_empty()&&self.narrow_weights.is_empty()&&self.offsets.len()==self.keys.len()+1&&self.offsets.first()==Some(&0)&&self.offsets.last()==Some(&(self.labels.len()as u64))&&self.offsets.windows(2).all(|p|p[0]<=p[1])&&self.labels.len()==self.weights.len()&&self.labels.iter().all(|label|(*label as usize)<self.classes)}}
    fn resident(&self)->u64{(self.keys.capacity()as u64)*8+(self.offsets.capacity()as u64)*8+(self.labels.capacity()as u64)*4+(self.weights.capacity()as u64)*4+(self.narrow_offsets.capacity()as u64)*4+(self.narrow_labels.capacity()as u64)*2+(self.narrow_weights.capacity()as u64)*2+(self.values.len()as u64)*48+self.values.values().map(|row|row.capacity()as u64*8).sum::<u64>()}
}
#[derive(Clone,Debug,Default)]
struct Average{label:u32,weight:i32,total:i64,last:u64}
#[derive(Clone,Debug)]
struct TrainWeights{classes:usize,step:u64,values:HashMap<u64,Vec<Average>>}
impl TrainWeights{
    fn new(classes:usize)->Self{Self{classes,step:0,values:HashMap::new()}}
    fn scores(&self,features:&[u64])->Vec<i64>{let mut out=vec![0;self.classes];for id in features{if let Some(row)=self.values.get(id){for r in row{out[r.label as usize]+=i64::from(r.weight);}}}out}
    fn update(&mut self,features:&[u64],actual:usize,predicted:usize)->Result<()> {
        self.step=self.step.checked_add(1).ok_or("E_RESOURCE: native update counter")?;
        if actual==predicted{return Ok(());}
        for id in features{let row=self.values.entry(*id).or_default();for (class,change) in [(actual,1i32),(predicted,-1i32)]{
            let label=u32::try_from(class).map_err(|_|"E_RESOURCE: class identity")?;let index=if let Some(i)=row.iter().position(|r|r.label==label){i}else{row.push(Average{label,..Average::default()});row.len()-1};
            let r=&mut row[index];r.total=r.total.checked_add((self.step-r.last) as i64*i64::from(r.weight)).ok_or("E_RESOURCE: averaged weight")?;r.last=self.step;r.weight=r.weight.checked_add(change).ok_or("E_RESOURCE: weight magnitude")?;
        }}Ok(())
    }
    fn freeze(&self)->SparseWeights{
        let mut values=BTreeMap::new();for(id,row)in &self.values{let mut frozen=row.iter().filter_map(|r|{let total=r.total.saturating_add((self.step+1-r.last) as i64*i64::from(r.weight));let value=((total as f64/(self.step+1)as f64)*128.).round() as i32;(value!=0).then_some((r.label,value))}).collect::<Vec<_>>();frozen.sort_unstable_by_key(|r|r.0);if !frozen.is_empty(){values.insert(*id,frozen);}}SparseWeights{values,..SparseWeights::empty(self.classes)}
    }
}
fn best(scores:&[i64],allowed:impl Fn(usize)->bool)->Option<(usize,i64)>{
    let mut top=None::<(usize,i64)>;let mut second=i64::MIN;
    for(i,&score)in scores.iter().enumerate(){if !allowed(i){continue;}if top.is_none_or(|(_,old)|score>old){if let Some((_,v))=top{second=second.max(v);}top=Some((i,score));}else{second=second.max(score);}}
    top.map(|(i,v)|(i,if second==i64::MIN{0}else{v.saturating_sub(second)}))
}
#[derive(Clone,Copy,Debug)]
enum Action{Shift,Swap,Left(usize),Right(usize)}
fn action(id:usize)->Action{match id{0=>Action::Shift,1=>Action::Swap,n if n%2==0=>Action::Left((n-2)/2),n=>Action::Right((n-3)/2)}}
fn identity(a:Action)->usize{match a{Action::Shift=>0,Action::Swap=>1,Action::Left(r)=>2+2*r,Action::Right(r)=>3+2*r}}
#[derive(Clone)]
struct State{stack:Vec<usize>,buffer:VecDeque<usize>,heads:Vec<usize>,relations:Vec<usize>,left:Vec<usize>,right:Vec<usize>}
impl State{
    fn new(n:usize)->Self{Self{stack:vec![0],buffer:(1..=n).collect(),heads:vec![usize::MAX;n+1],relations:vec![usize::MAX;n+1],left:vec![usize::MAX;n+1],right:vec![usize::MAX;n+1]}}
    fn done(&self)->bool{self.buffer.is_empty()&&self.stack.len()==1}
    fn legal(&self,a:Action,root:usize)->bool{let len=self.stack.len();match a{
        Action::Shift=>!self.buffer.is_empty(),
        Action::Swap=>len>=2&&self.stack[len-2]>0&&self.stack[len-2]<self.stack[len-1],
        Action::Left(r)=>len>=2&&self.stack[len-2]!=0&&r!=root,
        Action::Right(r)=>len>=2&&((self.stack[len-2]==0&&self.buffer.is_empty()&&len==2&&r==root)||(self.stack[len-2]!=0&&r!=root)),}}
    fn attach(&mut self,head:usize,child:usize,relation:usize){self.heads[child]=head;self.relations[child]=relation;if child<head{self.left[head]=self.left[head].min(child);}else{self.right[head]=if self.right[head]==usize::MAX{child}else{self.right[head].max(child)};}}
    fn step(&mut self,a:Action)->Option<(usize,usize)>{let n=self.stack.len();match a{
        Action::Shift=>{self.stack.push(self.buffer.pop_front().unwrap());None},
        Action::Swap=>{let token=self.stack.remove(n-2);self.buffer.push_front(token);None},
        Action::Left(r)=>{let head=self.stack[n-1];let child=self.stack.remove(n-2);self.attach(head,child,r);Some((head,child))},
        Action::Right(r)=>{let head=self.stack[n-2];let child=self.stack.pop().unwrap();self.attach(head,child,r);Some((head,child))},}}
}
fn tag_at<'a>(tags:&'a[usize],labels:&'a[String],id:Option<usize>)->&'a str{match id{Some(0)=>ROOT_TAG,Some(n)=>labels.get(tags[n-1]).map(String::as_str).unwrap_or(EMPTY_TAG),None=>EMPTY_TAG}}
fn token_at(tokens:&[Token],id:Option<usize>)->Option<&Token>{id.filter(|&i|i>0).and_then(|i|tokens.get(i-1))}
fn state_features(state:&State,tokens:&[Token],tags:&[usize],labels:&[String],relations:&[String])->Vec<u64>{
    let mut out=Vec::with_capacity(110);let s0=state.stack.last().copied();let s1=state.stack.len().checked_sub(2).and_then(|i|state.stack.get(i)).copied();let s2=state.stack.len().checked_sub(3).and_then(|i|state.stack.get(i)).copied();let b0=state.buffer.front().copied();let b1=state.buffer.get(1).copied();let b2=state.buffer.get(2).copied();
    for (slot,id) in [("s0",s0),("s1",s1),("s2",s2),("b0",b0),("b1",b1),("b2",b2)]{
        token_features(&mut out,slot,token_at(tokens,id),tag_at(tags,labels,id));
        if let Some(n)=id{for (role,child) in [("left",state.left[n]),("right",state.right[n])]{if child!=usize::MAX{f(&mut out,&[slot,role,tag_at(tags,labels,Some(child)),&relations[state.relations[child]]]);}}}
    }
    for (role,a,b) in [("s1-s0",s1,s0),("s0-b0",s0,b0),("s1-b0",s1,b0),("b0-b1",b0,b1)]{
        let ta=tag_at(tags,labels,a);let tb=tag_at(tags,labels,b);f(&mut out,&[role,"pos-pair",ta,tb]);
        if let (Some(a),Some(b))=(a,b){let distance=a.abs_diff(b);let bin=match distance{0=>"0",1=>"1",2=>"2",3..=4=>"3-4",5..=8=>"5-8",_=>"far"};f(&mut out,&[role,"distance",if a<b{"right"}else{"left"},bin,ta,tb]);}
        if let Some(t)=token_at(tokens,a){f(&mut out,&[role,"left-word-pos",&t.lower,tb]);}
        if let Some(t)=token_at(tokens,b){f(&mut out,&[role,"right-word-pos",ta,&t.lower]);}
        if let(Some(a),Some(b))=(token_at(tokens,a),token_at(tokens,b)){f(&mut out,&[role,"word-pair",&a.lower,&b.lower]);}
    }
    f(&mut out,&["triple",tag_at(tags,labels,s1),tag_at(tags,labels,s0),tag_at(tags,labels,b0)]);
    f(&mut out,&["buffer-pos",tag_at(tags,labels,b0),tag_at(tags,labels,b1),tag_at(tags,labels,b2)]);
    unique(&mut out);out
}
fn gold_order(words:&[Word])->Option<Vec<usize>>{
    let n=words.len();let mut children=vec![vec![];n+1];for(i,w)in words.iter().enumerate(){children.get_mut(w.head)?.push(i+1);}
    let mut ranks=vec![usize::MAX;n+1];let mut visited=BTreeSet::new();let mut todo=vec![(0,false)];let mut order=0;
    while let Some((node,mark))=todo.pop(){if mark{ranks[node]=order;order+=1;continue;}if !visited.insert(node){return None;}
        for &child in children[node].iter().rev().filter(|&&v|v>node){todo.push((child,false));}todo.push((node,true));for &child in children[node].iter().rev().filter(|&&v|v<node){todo.push((child,false));}}
    (order==n+1).then_some(ranks)
}
fn oracle(state:&State,words:&[Word],relations:&BTreeMap<String,usize>,remaining:&[usize],ranks:&[usize],root:usize)->Option<Action>{
    let len=state.stack.len();if len>=2{let a=state.stack[len-2];let b=state.stack[len-1];
        if a>0&&words[a-1].head==b&&remaining[a]==0{let action=Action::Left(*relations.get(&words[a-1].relation)?);if state.legal(action,root){return Some(action);}}
        if b>0&&words[b-1].head==a&&remaining[b]==0{let action=Action::Right(*relations.get(&words[b-1].relation)?);if state.legal(action,root){return Some(action);}}
        if ranks[a]>ranks[b]&&state.legal(Action::Swap,root){return Some(Action::Swap);}
    }
    (!state.buffer.is_empty()).then_some(Action::Shift)
}
#[derive(Clone,Debug,Serialize,Deserialize)]
#[serde(rename_all="camelCase")]
pub struct StructureModel{pub schema:String,pub revision:String,pub language:String,pub tags:Vec<String>,pub relations:Vec<String>,pub tagger:SparseWeights,pub parser:SparseWeights,pub splits:BTreeMap<String,Vec<String>>,pub affix:usize,pub training:Value,#[serde(default,skip_serializing_if="Option::is_none")] pub semantic:Option<semantic::SemanticSpace>}
#[derive(Clone,Debug,Serialize,Deserialize,Default)]
#[serde(rename_all="camelCase")]
pub struct Metrics{pub sentences:u64,pub words:u64,pub tag_correct:u64,pub head_correct:u64,pub labeled_correct:u64,pub exact_sentences:u64,pub roots_correct:u64,pub incomplete:u64}
impl Metrics{pub fn summary(&self)->Value{let n=self.words.max(1)as f64;json!({"sentences":self.sentences,"words":self.words,"tagAccuracy":self.tag_correct as f64/n,"uas":self.head_correct as f64/n,"las":self.labeled_correct as f64/n,"exactSentenceFraction":self.exact_sentences as f64/self.sentences.max(1)as f64,"rootAccuracy":self.roots_correct as f64/self.sentences.max(1)as f64,"incomplete":self.incomplete})}}
fn tags_for(model:&StructureModel,tokens:&[Token])->Vec<usize>{(0..tokens.len()).map(|i|best(&model.tagger.scores(&tag_features(tokens,i)),|_|true).map_or(0,|(id,_)|id)).collect()}
fn max_steps(n:usize)->Result<usize>{n.checked_mul(n.saturating_add(2)).and_then(|x|x.checked_add(1)).ok_or("E_RESOURCE: dependency transition extent".into())}
fn parse_tokens(model:&StructureModel,tokens:&[Token],c:&AtomicBool)->Result<(Vec<usize>,State,Vec<i64>)>{
    let tags=tags_for(model,tokens);let root=model.relations.iter().position(|r|r=="root").ok_or("E_MODEL: dependency root relation")?;
    let mut state=State::new(tokens.len());let mut margins=vec![0;tokens.len()+1];let mut steps=0;let limit=max_steps(tokens.len())?;
    while !state.done(){cancelled(c)?;steps+=1;if steps>limit{return Err("E_INVARIANT: dependency transition termination".into());}
        let features=state_features(&state,tokens,&tags,&model.tags,&model.relations);let scores=model.parser.scores(&features);
        let(i,margin)=best(&scores,|i|state.legal(action(i),root)).ok_or("E_MODEL: no legal dependency action")?;
        if let Some((_,child))=state.step(action(i)){margins[child]=margin;}
    }Ok((tags,state,margins))
}
fn corpus_tokens(s:&Sentence,affix:usize)->Vec<Token>{s.words.iter().map(|w|Token::new(&w.form,0,0,affix)).collect()}
pub fn evaluate(model:&StructureModel,corpus:&Corpus,c:&AtomicBool)->Result<Metrics>{let mut metrics=Metrics::default();
    for s in &corpus.sentences{cancelled(c)?;metrics.sentences+=1;metrics.words+=s.words.len() as u64;let tokens=corpus_tokens(s,model.affix);
        let Ok((tags,state,_))=parse_tokens(model,&tokens,c)else{if c.load(Ordering::Acquire){return Err("E_CANCELLED".into());}metrics.incomplete+=1;continue;};
        let mut exact=true;for(i,w)in s.words.iter().enumerate(){if model.tags[tags[i]]==w.tag{metrics.tag_correct+=1;}let same=state.heads[i+1]==w.head;if same{metrics.head_correct+=1;if w.head==0{metrics.roots_correct+=1;}}let labeled=same&&model.relations[state.relations[i+1]]==w.relation;if labeled{metrics.labeled_correct+=1;}else{exact=false;}}
        if exact{metrics.exact_sentences+=1;}
    }Ok(metrics)
}
pub fn train(fit:&Corpus,dev:&Corpus,language:&str,tag_epochs:usize,parse_epochs:usize,affix:usize,provenance:Value,c:&AtomicBool,mut report:impl FnMut(Value))->Result<StructureModel>{
    if fit.sentences.is_empty()||dev.sentences.is_empty()||tag_epochs==0||parse_epochs==0||affix==0{return Err("E_STRUCTURE: original source-separated fit and assessment required".into());}
    let fit_ids=fit.sentences.iter().map(|s|s.source.as_str()).collect::<BTreeSet<_>>();if dev.sentences.iter().any(|s|fit_ids.contains(s.source.as_str())){return Err("E_SCOPE: independent structural sources overlap".into());}
    let tags=fit.sentences.iter().flat_map(|s|s.words.iter().map(|w|w.tag.clone())).collect::<BTreeSet<_>>().into_iter().collect::<Vec<_>>();
    let relations=fit.sentences.iter().flat_map(|s|s.words.iter().map(|w|w.relation.clone())).collect::<BTreeSet<_>>().into_iter().collect::<Vec<_>>();
    let tag_ids=tags.iter().enumerate().map(|(i,s)|(s.clone(),i)).collect::<BTreeMap<_,_>>();let relation_ids=relations.iter().enumerate().map(|(i,s)|(s.clone(),i)).collect::<BTreeMap<_,_>>();let root=*relation_ids.get("root").ok_or("E_SOURCE: root relation")?;
    let mut tagger=TrainWeights::new(tags.len());let mut order=(0..fit.sentences.len()).collect::<Vec<_>>();
    let mut random=0x9e3779b97f4a7c15u64;
    let shuffle=|order:&mut[usize],state:&mut u64|{for i in(1..order.len()).rev(){*state^=*state<<13;*state^=*state>>7;*state^=*state<<17;order.swap(i,*state as usize%(i+1));}};
    let mut best_tagger=None;let mut best_tag_correct=0u64;
    for epoch in 0..tag_epochs{shuffle(&mut order,&mut random);for &index in &order{cancelled(c)?;let s=&fit.sentences[index];let tokens=corpus_tokens(s,affix);for (i,w)in s.words.iter().enumerate(){let features=tag_features(&tokens,i);let predicted=best(&tagger.scores(&features),|_|true).unwrap().0;tagger.update(&features,tag_ids[&w.tag],predicted)?;}}
        let frozen=tagger.freeze();let mut correct=0u64;let mut total=0u64;for s in &dev.sentences{let tokens=corpus_tokens(s,affix);for(i,w)in s.words.iter().enumerate(){total+=1;let p=best(&frozen.scores(&tag_features(&tokens,i)),|_|true).unwrap().0;if tags[p]==w.tag{correct+=1;}}}
        report(json!({"phase":"contextual-tag-fitting","epoch":epoch+1,"selectionAccuracy":correct as f64/total.max(1)as f64,"features":frozen.values.len()}));
        if best_tagger.is_none()||correct>best_tag_correct{best_tag_correct=correct;best_tagger=Some(frozen);}
    }
    let frozen=best_tagger.ok_or("E_STRUCTURE: tag fitting")?;let mut model=StructureModel{schema:SCHEMA.into(),revision:String::new(),language:language.into(),tags,relations,tagger:frozen,parser:SparseWeights::empty(2+2*relation_ids.len()),splits:fit.splits.clone(),affix,training:provenance,semantic:None};
    // New fitting retains the exact split support instead of reducing every
    // observed multiword boundary to a deterministic dictionary entry.
    model.training["sourceMultiwordBoundaryCounts"]=json!(fit.split_counts.iter().map(|(surface,variants)|(surface.clone(),variants.iter().map(|(parts,count)|json!({"parts":parts,"count":count})).collect::<Vec<_>>())).collect::<BTreeMap<_,_>>());
    let cached=fit.sentences.iter().map(|s|{let tokens=corpus_tokens(s,affix);let tags=tags_for(&model,&tokens);let ranks=gold_order(&s.words);(tokens,tags,ranks)}).collect::<Vec<_>>();
    let mut parser=TrainWeights::new(model.parser.classes);let mut best_parser=None;let mut best_las=0u64;let mut history=vec![];
    for epoch in 0..parse_epochs{shuffle(&mut order,&mut random);let mut skipped=0u64;let mut transitions=0u64;
        for &index in &order{cancelled(c)?;let s=&fit.sentences[index];let(tokens,tags,ranks)=&cached[index];let Some(ranks)=ranks else{skipped+=1;continue;};let mut state=State::new(tokens.len());let mut remaining=vec![0usize;tokens.len()+1];for w in &s.words{remaining[w.head]+=1;}
            let mut steps=0;let limit=max_steps(tokens.len())?;
            while !state.done(){steps+=1;if steps>limit{skipped+=1;break;}let Some(gold)=oracle(&state,&s.words,&relation_ids,&remaining,ranks,root)else{skipped+=1;break;};let features=state_features(&state,tokens,tags,&model.tags,&model.relations);let scores=parser.scores(&features);let predicted=best(&scores,|i|state.legal(action(i),root)).ok_or("E_STRUCTURE: no valid action in fit")?.0;parser.update(&features,identity(gold),predicted)?;if let Some((head,_))=state.step(gold){remaining[head]=remaining[head].saturating_sub(1);}transitions+=1;}
        }
        model.parser=parser.freeze();let metrics=evaluate(&model,dev,c)?;let mut note=metrics.summary();note["phase"]=json!("dependency-graph-fitting");note["epoch"]=json!(epoch+1);note["fitTransitionCount"]=json!(transitions);note["fitOracleFailures"]=json!(skipped);note["features"]=json!(model.parser.values.len());report(note.clone());history.push(note);
        if best_parser.is_none()||metrics.labeled_correct>best_las{best_las=metrics.labeled_correct;best_parser=Some(model.parser.clone());}
    }
    model.parser=best_parser.ok_or("E_STRUCTURE: parser fitting")?;model.training["fitSentences"]=json!(fit.sentences.len());model.training["selectionSentences"]=json!(dev.sentences.len());model.training["fitMalformed"]=json!(fit.malformed);model.training["selection"]=evaluate(&model,dev,c)?.summary();model.training["epochs"]=json!(history);model.training["selectionParametersUpdated"]=json!(false);model.training["rawUserMeaningQualified"]=json!(false);
    model.revision=model_identity(&model)?;Ok(model)
}
/// Transfer an independently acquired grammatical elision to a new
/// following lexical form. The training source often observed the two
/// tokens separately, so a table of exact fused spellings cannot generalize.
/// Never split a whole lexeme that was itself attested. Preserve every
/// original byte and use the resident source tagger to distinguish a
/// productive function word from an arbitrary apostrophe in a name.
fn acquired_elision(model:&StructureModel,raw:&str,start:usize,end:usize)->Option<(Token,Token)>{
 let space=model.semantic.as_ref()?;
 let normalized=raw.to_lowercase().replace('’',"'");
 if space.forms.contains_key(&normalized)||space.lexemes.contains_key(&normalized){return None;}
 let (at,mark)=raw.char_indices().find(|(_,c)|matches!(c,'\''|'’'))?;
 let cut=at+mark.len_utf8();
 if at==0||cut>=raw.len()||!raw[..at].chars().all(char::is_alphabetic)||!raw[cut..].chars().next().is_some_and(char::is_alphabetic){return None;}
 let original_prefix=&raw[..cut];let original_suffix=&raw[cut..];
 let prefix_key=original_prefix.to_lowercase().replace('’',"'");
 let forms=space.forms.get(&prefix_key)?;
 if !forms.iter().any(|(lemma,count)|*count>0&&lemma!=&prefix_key&&!lemma.contains(['\'','’'])){return None;}
 // Canonicalize only the internal feature form of a source-attested
 // orthographic apostrophe variant. Rendered surface and byte span stay exact.
 let mut prefix=Token::new(&original_prefix.replace('’',"'"),start,start+cut,model.affix);
 prefix.form=original_prefix.to_owned();
 let suffix=Token::new(original_suffix,start+cut,end,model.affix);
 let probe=[prefix,suffix];let (tag,_)=best(&model.tagger.scores(&tag_features(&probe,0)),|_|true)?;
 let category=model.tags.get(tag)?.split('|').next()?;
 if !matches!(category,"DET"|"PRON"|"ADP"|"SCONJ"|"CCONJ"|"PART"|"AUX"|"ADV"){return None;}
 let [prefix,suffix]=probe;Some((prefix,suffix))
}
// A legacy split inventory records existence, not dominance. If the
// independently retained exact same fitting source attests a whole word,
// the least frequent component (adjusted for multiplicity) is an upper
// bound on how many occurrences could have produced the recorded split.
// This projects source observations without training or changing the model.
fn original_boundary_support(model:&StructureModel,form:&str,parts:&[String])->(bool,bool,Value){
 let raw=form.to_lowercase();let Some(space)=model.semantic.as_ref()else{return(false,false,Value::Null);};
 let fit=model.training["fitSha256"].as_str();let source=&space.provenance["originalSource"];
 let same_source=fit.is_some_and(|fit|source["sha256"].as_str().or_else(||source["fitSha256"].as_str())==Some(fit));
 if !same_source{return(false,false,Value::Null);}
 let surface_count=|key:&str|space.forms.get(key).map(|rows|rows.iter().map(|(_,n)|u64::from(*n)).fold(0u64,u64::saturating_add)).unwrap_or(0);
 let whole=surface_count(&raw);if whole==0{return(false,false,Value::Null);}
 let mut multiplicity=BTreeMap::<&str,u64>::new();for part in parts{*multiplicity.entry(part.as_str()).or_default()+=1;}
 let upper=multiplicity.iter().map(|(key,n)|surface_count(key)/(*n)).min().unwrap_or(0);
 let exact=model.training["sourceMultiwordBoundaryCounts"][&raw].as_array().into_iter().flatten().find(|r|r["parts"]==json!(parts)).and_then(|r|r["count"].as_u64());
 // In the legacy source a recorded split did occur, even if a later
 // distributional component lacks its spelling. Do not invent counts.
 let support=exact.unwrap_or(upper.max(1));let prefer_whole=whole>support;
 let ambiguous=if let Some(exact)=exact{whole>0&&exact>0}else{whole<=support};
 (prefer_whole,ambiguous,json!({"actualOriginalWholeBoundaryCount":whole,"actualOriginalSplitCount":exact,"actualLegacySplitCountUpperBound":upper,"actualOriginalSplitComponents":parts,"actualSourceFitSha256":fit,"actualBoundaryAlternativesNotSemanticTruth":true}))
}
struct BoundaryAlternative{start:usize,end:usize,replacement:Vec<Token>,evidence:Value}
fn source_tokenization(text:&str,model:&StructureModel,memory:u64,cancel:&AtomicBool)->Result<(Vec<Token>,Vec<BoundaryAlternative>,Vec<Value>)>{
    if let Some(profile)=model.training.get("sourceSegmentation"){
        let paths=source_segmentation::segment_with_grant(profile,text,1,memory,cancel)?;
        return Ok((paths.first().map(|spans|spans.iter().map(|p|Token::new(&text[p.start..p.end],p.start,p.end,model.affix)).collect()).unwrap_or_default(),vec![],vec![]));
    }
    let mut raw=Vec::new();let mut alternatives=vec![];let mut evidence=vec![];let mut iter=text.char_indices().peekable();
    while let Some((start,ch))=iter.next(){cancelled(cancel)?;if ch.is_whitespace(){continue;}let mut end=start+ch.len_utf8();
        if ch.is_alphanumeric()||ch=='_'{
            while let Some(&(i,c))=iter.peek(){if c.is_alphanumeric()||c=='_'||c=='\''||c=='’'{iter.next();end=i+c.len_utf8();}else{break;}}
        }
        let form=&text[start..end];if let Some(parts)=model.splits.get(&form.to_lowercase()){
            let mut offsets=vec![];let mut pos=start;let mut valid=true;
            for part in parts{let Some(next)=pos.checked_add(part.len())else{valid=false;break;};if next>end||text.get(pos..next).is_none_or(|v|v.to_lowercase()!=*part){valid=false;break;}offsets.push((pos,next));pos=next;}
            if valid&&pos==end&&offsets.len()>1{
             let (whole,ambiguous,mut proof)=original_boundary_support(model,form,parts);
             let unsplit=vec![Token::new(form,start,end,model.affix)];let split=offsets.into_iter().map(|(a,b)|Token::new(&text[a..b],a,b,model.affix)).collect::<Vec<_>>();
             if proof.is_object(){proof["actualOriginalSpan"]=json!([start,end]);proof["actualSelectedWholeBoundary"]=json!(whole);proof["actualCompetingBoundaryRequiresSearch"]=json!(ambiguous);evidence.push(proof.clone());}
             if ambiguous{alternatives.push(BoundaryAlternative{start,end,replacement:if whole{split.clone()}else{unsplit.clone()},evidence:proof});}
             raw.extend(if whole{unsplit}else{split});continue;
            }
        }
        if let Some((prefix,suffix))=acquired_elision(model,form,start,end){raw.push(prefix);raw.push(suffix);continue;}
        raw.push(Token::new(form,start,end,model.affix));
    }Ok((raw,alternatives,evidence))
}
fn tokenize(text:&str,model:&StructureModel,memory:u64,cancel:&AtomicBool)->Result<Vec<Token>>{source_tokenization(text,model,memory,cancel).map(|v|v.0)}

fn clause_relation(label:&str)->bool{matches!(label.split(':').next().unwrap_or(label),"root"|"conj"|"ccomp"|"xcomp"|"advcl"|"acl"|"parataxis")}
fn subtree(root:usize,children:&[Vec<usize>])->Vec<usize>{let mut out=vec![];let mut stack=vec![root];while let Some(n)=stack.pop(){out.push(n);stack.extend(children[n].iter().copied());}out.sort_unstable();out}
/// Every node and role is tied to exact source offsets. This result is an
/// independently learned syntactic hypothesis, not a semantic acceptance or
/// authority to execute an inferred intent.
/// Cheap original-token morphological retrieval before dependency parsing.
/// All tags are scored by the resident native source-learned tagger. A
/// first-person candidate is only an acquisition hint, never a speaker,
/// subject or meaning admission.
pub fn source_token_tag_evidence(model:&StructureModel,text:&str,memory:u64,c:&AtomicBool)->Result<Value>{
    let tokens=tokenize(text,model,memory,c)?;
    let required=(tokens.len()as u64).saturating_mul(1024).saturating_add((model.tags.len()as u64).saturating_mul(16)).saturating_add(text.len()as u64*4);
    if required>memory{return Err(format!("E_RESOURCE: native token morphology retrieval needs {required} bytes"));}
    let mut rows=Vec::new();for(i,t)in tokens.iter().enumerate(){cancelled(c)?;let scores=model.tagger.scores(&tag_features(&tokens,i));let Some((winner,margin))=best(&scores,|_|true)else{continue;};
        let primary=&model.tags[winner];let first=best(&scores,|j|{let v=&model.tags[j];v.starts_with("PRON")&&v.contains("Person=1")&&!v.contains("Number=Plur")});
        let candidate=first.map(|(j,_)|json!({"actualSourceTag":model.tags[j],"actualNativeScore":scores[j],"actualScoreBelowPrimary":scores[winner].saturating_sub(scores[j]),"actualCandidateSharesPrimaryPartOfSpeech":primary.starts_with("PRON"),"actualCandidateTiedPrimary":scores[j]==scores[winner]}));
        rows.push(json!({"surface":t.form,"byteSpan":[t.start,t.end],"actualPrimarySourceTag":primary,"actualSourceTagMargin":margin,"actualFirstPersonSingularCandidate":candidate,"actualTokenMorphologyNotDependencyOrSpeakerIdentity":true}));
    }
    Ok(json!({"actualOriginalSourceSha256":format!("{:x}",Sha256::digest(text.as_bytes())),"actualSourceStructureRevision":model.revision,"actualSourceLanguage":model.language,"actualSourceTokenTagEvidence":rows,"dependencyStructureNotAcquired":true,"speakerIdentityNotEstablished":true}))
}
pub fn analyze(model:&StructureModel,text:&str,memory:u64,c:&AtomicBool)->Result<Value>{
    joint_structure::cached_greedy(model,text,memory,c,||{
    if text.trim().is_empty(){return Err("E_STRUCTURE: original nonempty utterance required".into());}
    let tokens=tokenize(text,model,memory,c)?;if tokens.is_empty(){return Err("E_STRUCTURE: no original token spans".into());}
    let structural=(text.len()as u64).saturating_mul(8).saturating_add((tokens.len()as u64).saturating_mul(2048)).saturating_add((model.parser.classes as u64).saturating_mul(16));
    if structural>memory{return Err(format!("E_RESOURCE: native dependency workspace needs {structural} bytes"));}
    joint_structure::reserve_syntax_workspace(memory,structural);
    let(tags,state,margins)=parse_tokens(model,&tokens,c)?;
    Ok((render_structure(model,text,&tokens,&tags,&state,&margins,c)?,structural))
    })
}
fn render_structure(model:&StructureModel,text:&str,tokens:&[Token],tags:&[usize],state:&State,margins:&[i64],c:&AtomicBool)->Result<Value>{
    let mut children=vec![vec![];tokens.len()+1];for id in 1..=tokens.len(){children[state.heads[id]].push(id);}
    let nodes=tokens.iter().enumerate().map(|(i,t)|json!({"id":i+1,"surface":t.form,"byteSpan":[t.start,t.end],"tag":model.tags[tags[i]],"partOfSpeech":model.tags[tags[i]].split('|').next().unwrap_or(""),"head":state.heads[i+1],"relation":model.relations[state.relations[i+1]],"decisionMargin":margins[i+1]})).collect::<Vec<_>>();
    let mut frames=vec![];
    for i in 1..=tokens.len(){cancelled(c)?;let relation=&model.relations[state.relations[i]];let pos=model.tags[tags[i-1]].split('|').next().unwrap_or("");
        if state.heads[i]!=0&&!(clause_relation(relation)&&matches!(pos,"VERB"|"AUX"|"ADJ"|"NOUN"|"PROPN")){continue;}
        let arguments=children[i].iter().map(|&child|{let ids=subtree(child,&children);json!({"relation":model.relations[state.relations[child]],"head":child,"tokens":ids,"sourceSpans":ids.iter().map(|&id|[tokens[id-1].start,tokens[id-1].end]).collect::<Vec<_>>()})}).collect::<Vec<_>>();
        let ids=subtree(i,&children);let directive=model.tags[tags[i-1]].split('|').any(|feature|feature=="Mood=Imp");
        frames.push(json!({"head":i,"parent":state.heads[i],"parentRelation":relation,"predicate":tokens[i-1].form,"predicateSpan":[tokens[i-1].start,tokens[i-1].end],"directiveMorphology":directive,
            "arguments":arguments,"sourceSpans":ids.iter().map(|&id|[tokens[id-1].start,tokens[id-1].end]).collect::<Vec<_>>() ,"semanticMeaningEstablished":false}));
    }
    let root=(1..=tokens.len()).find(|&id|state.heads[id]==0).ok_or("E_STRUCTURE: complete dependency root")?;
    Ok(json!({"schema":"asterion.control.general-structure-analysis/1","modelRevision":model.revision,"language":model.language,"originalSha256":hash(text.as_bytes()),"originalByteCount":text.len(),"tokens":nodes,"root":root,"frames":frames,"questionPunctuation":text.trim_end().ends_with('?'),
        "structuralHypothesisComplete":true,"semanticMeaningEstablished":false,"worldFactsAsserted":false,"externalEffectsAuthorized":false,"independentBroadLanguageQualified":false}))
}
#[derive(Serialize)]
#[serde(rename_all="camelCase")]
struct Identity<'a>{schema:&'a str,revision:&'a str,language:&'a str,tags:&'a[String],relations:&'a[String],tagger:&'a SparseWeights,parser:&'a SparseWeights,splits:&'a BTreeMap<String,Vec<String>>,affix:usize,training:&'a Value,#[serde(skip_serializing_if="Option::is_none")]semantic:Option<&'a semantic::SemanticSpace>}
struct HashWriter(Sha256);
impl Write for HashWriter{fn write(&mut self,bytes:&[u8])->std::io::Result<usize>{self.0.update(bytes);Ok(bytes.len())}fn flush(&mut self)->std::io::Result<()>{Ok(())}}
fn model_identity(model:&StructureModel)->Result<String>{let identity=Identity{schema:&model.schema,revision:"",language:&model.language,tags:&model.tags,relations:&model.relations,tagger:&model.tagger,parser:&model.parser,splits:&model.splits,affix:model.affix,training:&model.training,semantic:model.semantic.as_ref()};let mut writer=std::io::BufWriter::with_capacity(DECODE_STREAM_BUFFER_BYTES,HashWriter(Sha256::new()));serde_json::to_writer(&mut writer,&identity).map_err(|e|e.to_string())?;let writer=writer.into_inner().map_err(|e|e.error().to_string())?;Ok(format!("{:x}",writer.0.finalize()))}
pub fn validate(model:&StructureModel)->Result<()> {
    if model.schema!=SCHEMA||model.tags.is_empty()||model.relations.is_empty()||model.affix==0||model.tagger.classes!=model.tags.len()||model.parser.classes!=2+2*model.relations.len()||
        !model.relations.iter().any(|r|r=="root")||!model.tagger.valid()||!model.parser.valid(){return Err("E_MODEL: general structure shape".into());}
    if model_identity(model)?!=model.revision{return Err("E_MODEL: general structure digest".into());}Ok(())
}
/// Exact representation change only: binary-searchable feature tables with
/// one contiguous allocation for labels and weights, not a heap tree per row.
pub fn compact(model:&mut StructureModel)->Result<()> {validate(model)?;model.training["unpackedPredecessorRevision"]=json!(model.revision);model.tagger.pack();model.parser.pack();model.tagger.narrow();model.parser.narrow();model.tagger.shrink();model.parser.shrink();model.training["exactPackedWeights"]=json!(true);model.revision=model_identity(model)?;Ok(())}
pub fn resident_bytes(model:&StructureModel)->u64{
    let lexical=model.semantic.as_ref().map_or(0,|m|m.lexemes.iter().map(|(key,v)|key.capacity()as u64+64+v.capacity()as u64*2).sum::<u64>()+m.subwords.values().map(|v|64+v.capacity()as u64*2).sum::<u64>()+m.forms.iter().map(|(key,rows)|key.capacity()as u64+64+rows.iter().map(|(word,_)|word.capacity()as u64+32).sum::<u64>()).sum::<u64>());
    model.tagger.resident().saturating_add(model.parser.resident()).saturating_add(lexical).saturating_add(model.training.get("sourceSegmentation").map(source_segmentation::resident_bytes).unwrap_or(0)).saturating_add(model.training.get("sourceMultiwordBoundaryCounts").map(|v|serde_json::to_vec(v).map_or(0,|v|v.len()as u64*8)).unwrap_or(0)).saturating_add((model.tags.len()+model.relations.len())as u64*128).saturating_add(model.splits.len()as u64*128).saturating_add(65536)
}
pub fn write_gzip(model:&StructureModel,mut out:impl Write)->Result<()> {validate(model)?;let mut encoder=flate2::write::GzEncoder::new(&mut out,flate2::Compression::best());serde_json::to_writer(&mut encoder,model).map_err(|e|e.to_string())?;encoder.finish().map_err(|e|e.to_string())?;Ok(())}
// Source-trained JSON is large. serde_json's streaming reader requests
// individual bytes; buffer *decoded* data, not only compressed input.
// Retain the original decoded-byte ceiling and complete revision checks.
pub const DECODE_STREAM_BUFFER_BYTES:usize=256<<10;
/// Decode the same immutable compressed representation through either a
/// bounded streaming parser or a contiguous parser, only when the caller
/// has reserved the complete additional decoded buffer. No learnt parameter,
/// canonical serialization, or integrity check differs between these paths.
/// The extra buffer is released before model verification and compaction.
pub(crate) fn decode_model_json<T:serde::de::DeserializeOwned>(input:impl Read,maximum:u64,extra_memory:u64)->Result<T>{
    let limit=maximum.checked_add(1).ok_or("E_RESOURCE: model decoded extent overflow")?;
    let mut decoder=flate2::read::GzDecoder::new(input).take(limit);
    if extra_memory>=limit.saturating_add(DECODE_STREAM_BUFFER_BYTES as u64){
        if let Ok(capacity)=usize::try_from(limit){
            let mut bytes=Vec::new();
            if bytes.try_reserve_exact(capacity).is_ok(){
                let mut chunk=vec![0u8;DECODE_STREAM_BUFFER_BYTES];
                loop{let n=decoder.read(&mut chunk).map_err(|e|e.to_string())?;if n==0{break;}
                    if bytes.len().saturating_add(n)>capacity{return Err("E_RESOURCE: model decoded extent".into());}
                    bytes.extend_from_slice(&chunk[..n]);}
                if decoder.limit()==0{return Err("E_RESOURCE: model decoded extent".into());}
                return serde_json::from_slice(&bytes).map_err(|e|e.to_string());
            }
        }
    }
    let mut buffered=std::io::BufReader::with_capacity(DECODE_STREAM_BUFFER_BYTES,decoder);
    let value=serde_json::from_reader(&mut buffered).map_err(|e|e.to_string())?;
    if buffered.get_ref().limit()==0{return Err("E_RESOURCE: model decoded extent".into());}Ok(value)
}
pub fn read_gzip(input:impl Read,maximum:u64)->Result<StructureModel>{read_gzip_with_extra_memory(input,maximum,0)}
pub(crate) fn read_gzip_with_extra_memory(input:impl Read,maximum:u64,extra_memory:u64)->Result<StructureModel>{
    let mut model:StructureModel=decode_model_json(input,maximum,extra_memory)?;
    validate(&model)?;model.tagger.shrink();model.parser.shrink();
    if resident_bytes(&model)>maximum{return Err("E_RESOURCE: learned structure resident model admission".into());}Ok(model)
}
/// Adds only a separately learned representation from the same original fit
/// corpus. The already measured structural parser parameters are unchanged.
pub fn attach_semantic_space(model:&mut StructureModel,space:semantic::SemanticSpace)->Result<()> {validate(model)?;model.training["structuralPredecessorRevision"]=json!(model.revision);model.semantic=Some(space);model.revision=model_identity(model)?;Ok(())}

/// Adds a separately source-trained spelling segmenter while retaining the
/// original parser parameters and their previous exact revision.
pub fn attach_source_segmentation(model:&mut StructureModel,profile:Value,receipt:Value)->Result<()> {validate(model)?;if profile["schema"]!="asterion.control.source-spelling-segmentation/1"||profile["forms"].as_object().is_none(){return Err("E_MODEL: source segmentation shape".into());}model.training["segmentationPredecessorRevision"]=json!(model.revision);model.training["sourceSegmentation"]=profile;model.training["sourceSegmentationReceipt"]=receipt;model.revision=model_identity(model)?;Ok(())}

pub mod narrative_lexical_plan;
pub mod narrative_surface;
pub mod narrative_story;

pub mod discourse_surface_acquisition;
pub mod relational_surface_synthesis;
pub mod compositional_surface;

pub mod interlingual_source_acquisition;
pub mod interlingual_bank;

pub mod language_id_acquisition;
pub mod language_id_runtime;
pub mod case_role_acquisition;
pub mod case_role_runtime;

pub mod jmdict_source_acquisition;
pub mod jmdict_source_index;
pub mod jmdict_interrogative_acquisition;
pub mod jmdict_interrogative_runtime;
pub mod jmdict_paged_records;
pub mod contrastive_inquiry;
pub mod jmdict_asset_lookup;
pub mod question_information;
pub mod question_frame_agreement;
pub mod spoken_evidence_reader;

pub mod parallel_argument_acquisition;
pub mod parallel_argument_runtime;

pub mod source_role_segmentation;

pub mod discourse_antecedent_learning;

pub mod discourse_antecedent_runtime;

pub mod source_morphology_bridge;

// Original proof-grounded content composition.
pub mod proof_discourse;

pub mod nary_discourse;

pub mod orthographic_clause;

pub fn structure_coefficient_count(model:&StructureModel)->usize{model.tagger.coefficient_count()+model.parser.coefficient_count()+model.semantic.as_ref().map(|s|s.lexemes.values().map(Vec::len).sum::<usize>()+s.subwords.values().map(Vec::len).sum::<usize>()).unwrap_or(0)}

pub mod lexical_scope_semantics;
