//! Small phone-native frame learner for read-only relational questions.
//! No action selection, free-text generation, sentence table, or external model.
//! Fitting uses identity-masked subword features and role recipes. A separate
//! provenance group is needed before weights can be promoted.
use super::{digest,Atom};
use serde::{Deserialize,Serialize};
use serde_json::{json,Value};
use std::collections::{BTreeMap,BTreeSet};
use std::sync::atomic::{AtomicBool,Ordering};

const WIDTH:usize=256;
const PROFILE:&str="native-context-model/1";

#[derive(Clone,Copy,Debug,Eq,Ord,PartialEq,PartialOrd,Serialize,Deserialize)]
enum Slot{Mention(u8),Prior(u8),Variable,Joined}
#[derive(Clone,Debug,Eq,Ord,PartialEq,PartialOrd,Serialize,Deserialize)]
enum Predicate{Prior,Literal(String)}
#[derive(Clone,Debug,Eq,Ord,PartialEq,PartialOrd,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
struct Clause{predicate:Predicate,arguments:[Slot;2]}
// Single uses the exact original object representation (no enum wrapper).
// A trained graph is one label, not a vote over independently scored atoms.
#[derive(Clone,Debug,Eq,Ord,PartialEq,PartialOrd,Serialize,Deserialize)]
#[serde(untagged)]
enum Frame{Single(Clause),Graph{graph:Vec<Clause>}}
fn zero(value:&u8)->bool{*value==0}
#[derive(Clone,Copy,Debug,Serialize,Deserialize)]
struct Shape{mentions:u8,prior:u8,variable:bool,negative:bool,prior_negative:bool,
    #[serde(default,skip_serializing_if="zero")] joins:u8}
impl Frame{
    fn is_graph(&self)->bool{matches!(self,Self::Graph{..})}
    fn relation_combination(&self)->Option<Vec<Predicate>>{
        if !self.is_graph(){return None;}
        let mut relations=self.clauses().iter().map(|clause|clause.predicate.clone()).collect::<Vec<_>>();
        relations.sort_unstable();
        Some(relations)
    }
    fn clauses(&self)->&[Clause]{
        match self{Self::Single(clause)=>std::slice::from_ref(clause),Self::Graph{graph}=>graph}
    }
    fn supports(&self,shape:Shape)->bool{
        let clauses=self.clauses();
        let joined=self.is_graph();
        if clauses.len()!=usize::from(shape.joins)+1||joined!=(shape.joins>0)||joined&&shape.negative{return false;}
        let mut variables=0;
        let mut consumed=BTreeSet::new();
        for clause in clauses{
            if clause.predicate==Predicate::Prior&&shape.prior&4==0{return false;}
            if !shape.negative&&shape.prior_negative&&
                (clause.predicate==Predicate::Prior||clause.arguments.iter().any(|slot|matches!(slot,Slot::Prior(_)))){
                return false; // no inferred polarity reversal in a contextual reading
            }
            for slot in clause.arguments{
                match slot{
                    Slot::Mention(i) if i<shape.mentions=>{consumed.insert(i);},
                    Slot::Prior(i) if i<2&&shape.prior&(1u8<<i)!=0=>{},
                    Slot::Variable if !joined&&shape.variable=>variables+=1,
                    Slot::Joined if joined&&shape.variable=>{},
                    _=>return false,
                }
            }
        }
        variables<2&&consumed.len()==usize::from(shape.mentions)&&
            (!joined||connected(clauses.iter().map(|clause|&clause.arguments)))
    }
}
// Follow the exact same entity/variable identity through every edge. Two
// separately plausible questions must not be presented as one conjunction.
fn connected<'a,T:Ord+'a>(edges:impl Iterator<Item=&'a [T;2]>)->bool{
    let mut pending=edges.collect::<Vec<_>>();
    let Some(first)=pending.pop()else{return false;};
    let mut visited=first.iter().collect::<BTreeSet<_>>();
    while !pending.is_empty(){
        let before=pending.len();
        pending.retain(|edge|{
            let edge=*edge;
            if edge.iter().any(|term|visited.contains(&term)){
                visited.extend(edge.iter());false
            }else{true}
        });
        if pending.len()==before{return false;}
    }
    true
}

#[derive(Clone,Debug,Serialize,Deserialize)]
struct Arm{
    features:Vec<(u16,i8)>,shape:Shape,
    // Source entity occurrences mapped from this arm's naming order to the
    // whole question's scope. Neither order carries the entity's name.
    mentions:Vec<u8>,
}
struct Prepared{
    features:Vec<(u16,i8)>,shape:Shape,mentions:Vec<String>,arms:Vec<Arm>,
    roles:[Option<String>;2],predicate:Option<String>,prior_source:Option<String>,
    predicate_words:BTreeSet<String>,
}
impl Prepared{
    fn realize(&self,frame:&Frame)->Option<Vec<Atom>>{
        if !frame.supports(self.shape){return None;}
        let mut atoms=Vec::new();
        let mut distinct=BTreeSet::new();
        for clause in frame.clauses(){
            let predicate=match &clause.predicate{Predicate::Prior=>self.predicate.clone()?,Predicate::Literal(p)=>p.clone()};
            let arguments=clause.arguments.iter().enumerate().map(|(i,slot)|match *slot{
                Slot::Mention(index)=>self.mentions.get(usize::from(index)).map(|value|json!(value)),
                Slot::Prior(index)=>self.roles.get(usize::from(index))?.as_ref().map(|value|json!(value)),
                Slot::Variable=>Some(json!({"var":if i==0{"subject"}else{"object"}})),
                Slot::Joined=>Some(json!({"var":"answer"})),
            }).collect::<Option<Vec<_>>>()?;
            let atom=Atom{predicate,arguments,negative:self.shape.negative};
            atom.validate(false).ok()?;
            if !distinct.insert(atom.key()){return None;}
            atoms.push(atom);
        }
        Some(atoms)
    }
    fn recipe(&self,atoms:&[Atom])->Option<Frame>{
        let joined=self.shape.joins>0;
        if atoms.len()!=usize::from(self.shape.joins)+1{return None;}
        let mut clauses=Vec::with_capacity(atoms.len());
        let mut graph_variable:Option<&str>=None;
        for atom in atoms{
            if atom.arguments.len()!=2||atom.negative!=self.shape.negative{return None;}
            let mut arguments=[Slot::Variable;2];
            for (i,arg) in atom.arguments.iter().enumerate(){
                arguments[i]=if let Some(value)=arg.as_str(){
                    if let Some(at)=self.mentions.iter().position(|v|v==value){
                        Slot::Mention(u8::try_from(at).ok()?)
                    }else{
                        let mut matching=self.roles.iter().enumerate().filter(|(_,term)|term.as_deref()==Some(value));
                        let (at,_)=matching.next()?;
                        if matching.next().is_some(){return None;}
                        Slot::Prior(u8::try_from(at).ok()?)
                    }
                }else if let Some(variable)=variable(arg){
                    if joined{
                        // This profile expresses one answer role. A second
                        // distinct variable would need a different operator
                        // for selecting/projection; never weld it to the first.
                        if graph_variable.is_some_and(|known|known!=variable){return None;}
                        graph_variable=Some(variable);
                        Slot::Joined
                    }else{Slot::Variable}
                }else{return None;};
            }
            let predicate=if !joined&&self.predicate.as_deref()==Some(atom.predicate.as_str())&&
                !self.predicate_words.contains(&atom.predicate.to_lowercase()){
                Predicate::Prior
            }else{Predicate::Literal(atom.predicate.clone())};
            clauses.push(Clause{predicate,arguments});
        }
        let frame=if joined{Frame::Graph{graph:clauses}}else{Frame::Single(clauses.pop()?)};
        let replay=self.realize(&frame)?;
        same_query(atoms,&replay).then_some(frame)
    }
    fn pattern(&self)->String{
        // Sparse coordinates and grounding capabilities only. No raw phrases
        // or name strings are retained in the learner.
        let mut key=format!("{}:{}:{}:{}:{}|",self.shape.mentions,self.shape.prior,
            self.shape.variable,self.shape.negative,self.shape.prior_negative);
        if self.shape.joins>0{key.push_str(&format!("j{}|",self.shape.joins));}
        for (index,sign) in &self.features{
            use std::fmt::Write as _;
            let _=write!(key,"{index}{sign:+};");
        }
        key
    }
}
fn variable(arg:&Value)->Option<&str>{
    arg.as_object().filter(|obj|obj.len()==1)?.get("var")?.as_str().filter(|name|!name.is_empty())
}
fn same_query(expected:&[Atom],actual:&[Atom])->bool{
    if expected.len()!=actual.len(){return false;}
    let mut renamed=BTreeMap::new();
    let mut inverse=BTreeMap::new();
    for (a,b) in expected.iter().zip(actual){
        if a.predicate!=b.predicate||a.negative!=b.negative||a.arguments.len()!=b.arguments.len(){return false;}
        for (left,right) in a.arguments.iter().zip(&b.arguments){
            match (variable(left),variable(right)){
                (Some(l),Some(r))=>{
                    if *renamed.entry(l).or_insert(r)!=r||*inverse.entry(r).or_insert(l)!=l{return false;}
                },
                (None,None) if left==right=>{},
                _=>return false,
            }
        }
    }
    true
}

fn strings(text:&str)->Option<Vec<String>>{
    if !text.chars().all(|c|c.is_alphanumeric()||c.is_whitespace()||matches!(c,'-'|'_'|'\''|'’')){
        return None;
    }
    let tokens=text.split_whitespace().map(|w|w.replace('’',"'").to_lowercase()).collect::<Vec<_>>();
    (!tokens.is_empty()&&tokens.iter().all(|w|w.chars().any(char::is_alphanumeric))).then_some(tokens)
}
fn distinct<'a>(mut values:impl Iterator<Item=Option<&'a str>>)->Option<String>{
    let first=values.next()??;
    values.all(|other|other==Some(first)).then(||first.to_owned())
}
fn context_id(context:&Value,key:&str)->Option<String>{
    context[key].as_str().filter(|s|!s.trim().is_empty()).map(str::to_owned)
}
fn prepare(text:&str,context:&Value)->Option<Prepared>{
    if context["language"].as_str().is_some_and(|language|!matches!(language,"en"|"auto")){return None;}
    let text=text.trim().strip_suffix('?')?.trim_end();
    let words=strings(text)?;
    if words.iter().any(|w|matches!(w.as_str(),"or"|"nor"|"but"|"if"|"unless"|"except"|"only"|"without"|"then"|"either")){
        return None;
    }
    // Cues are conservative grammar boundaries, not sentence matching. In
    // particular output polarity is never selected by a classifier.
    if words.iter().any(|w|matches!(w.as_str(),"no"|"neither"|"none"|"nobody"|"nothing"|"hardly"|"barely"|"scarcely"|
        "cant"|"dont"|"doesnt"|"didnt"|"wont"|"isnt"|"arent"|"wasnt"|"werent")){return None;}
    let negatives=words.iter().filter(|w|matches!(w.as_str(),"not"|"never"|"cannot")||w.ends_with("n't")).count();
    if negatives>1{return None;}
    let negative=negatives==1;
    let variable=words.iter().any(|w|matches!(w.as_str(),"what"|"which"|"who"|"whom"|"whose"|"where"|"when"|"how"));
    let prior_source=context_id(context,"source");
    let focus=context["focus"].as_array().filter(|v|!v.is_empty()&&prior_source.is_some());
    let mut names=BTreeMap::<Vec<String>,BTreeSet<String>>::new();
    if let Some(focus)=focus{
        for atom in focus{
            let arguments=atom["arguments"].as_array()?;
            if !atom["predicate"].is_string()||arguments.len()!=2||atom["negative"].as_bool().is_none(){return None;}
            for value in arguments.iter().filter_map(Value::as_str){
                if let Some(tokens)=strings(value){names.entry(tokens).or_default().insert(value.to_owned());}
                if let Some(alias)=context["labels"].get(value).and_then(Value::as_str).and_then(strings){
                    names.entry(alias).or_default().insert(value.to_owned());
                }
            }
        }
    }
    // Authoritative labels supplement proof-backed focus for explicit
    // bindings only; never use them to guess a prior referent.
    if let Some(labels)=context["labels"].as_object().filter(|_|prior_source.is_some()){
        for (canonical,label) in labels{
            let Some(alias)=label.as_str().and_then(strings)else{continue;};
            if let Some(tokens)=strings(canonical){names.entry(tokens).or_default().insert(canonical.clone());}
            names.entry(alias).or_default().insert(canonical.clone());
        }
    }
    let mut spans=Vec::<(usize,usize,String)>::new();
    for (tokens,values) in names{
        for (at,slice) in words.windows(tokens.len()).enumerate(){
            if slice!=tokens.as_slice(){continue;}
            if values.len()!=1{return None;}
            spans.push((at,at+tokens.len(),values.first()?.clone()));
        }
    }
    spans.sort_unstable();
    spans.dedup();
    if spans.windows(2).any(|w|w[0].1>w[1].0){return None;}
    let span_count=spans.len();
    let mut mentions=Vec::new();
    for (_,_,value) in &spans{if !mentions.contains(value){mentions.push(value.clone());}}
    let roles=std::array::from_fn(|i|focus.and_then(|rows|distinct(rows.iter().map(|atom|atom["arguments"][i].as_str()))));
    let predicate=focus.and_then(|rows|distinct(rows.iter().map(|atom|atom["predicate"].as_str())));
    let prior_negative=focus.is_some_and(|rows|rows.iter().any(|a|a["negative"]==true));
    let mut masked=Vec::<String>::new();
    let mut roles_at=Vec::<Option<u8>>::new();
    let mut at=0;
    for (start,end,name) in spans{
        masked.extend_from_slice(&words[at..start]);
        roles_at.resize(masked.len(),None);
        masked.push("<role>".into());
        roles_at.push(Some(u8::try_from(mentions.iter().position(|term|term==&name)?).ok()?));
        at=end;
    }
    masked.extend_from_slice(&words[at..]);
    roles_at.resize(masked.len(),None);
    let joins=u8::try_from(masked.iter().filter(|w|w.as_str()=="and").count()).ok()?;
    if joins==0{
        if span_count>2||span_count!=mentions.len(){return None;}
    }else{
        // A named entity can contain "and" without opening an edge. Count
        // only after grounding/masking, then reject elliptical empty arms,
        // polarity scope, and any join that is not the whole typed graph.
        if negative||masked.split(|w|w.as_str()=="and").any(|part|part.is_empty()){return None;}
    }
    let shape=Shape{mentions:u8::try_from(mentions.len()).ok()?,
        prior:u8::from(roles[0].is_some())|(u8::from(roles[1].is_some())<<1)|(u8::from(predicate.is_some())<<2),
        variable,negative,prior_negative,joins};
    let mut arms=Vec::new();
    if joins>0{
        let mut start=0;
        for part in masked.split(|w|w=="and"){
            let end=start+part.len();
            let mut arm_mentions=Vec::new();
            for index in roles_at[start..end].iter().flatten().copied(){
                if !arm_mentions.contains(&index){arm_mentions.push(index);}
            }
            let arm_shape=Shape{mentions:u8::try_from(arm_mentions.len()).ok()?,joins:0,..shape};
            arms.push(Arm{features:features(part,arm_shape),shape:arm_shape,mentions:arm_mentions});
            start=end+1;
        }
    }
    let predicate_words=masked.iter().cloned().collect();
    let features=features(&masked,shape);
    (!features.is_empty()).then_some(Prepared{features,shape,mentions,arms,roles,predicate,prior_source,predicate_words})
}
fn features(words:&[String],shape:Shape)->Vec<(u16,i8)>{
    let mut bins=[0i32;WIDTH];
    let mut add=|namespace:u8,bytes:&[u8]|{
        // Feature addressing, not a cryptographic identifier.
        let h=bytes.iter().fold(2166136261u32^u32::from(namespace),|h,b|(h^u32::from(*b)).wrapping_mul(16777619));
        let slot=(h as usize)%WIDTH;
        let sign=if h&0x8000_0000==0{1}else{-1};
        bins[slot]=bins[slot].saturating_add(sign);
    };
    add(1,&[shape.prior,shape.mentions,u8::from(shape.variable),u8::from(shape.negative)]);
    if shape.joins>0{
        add(7,&[shape.joins]);
        let mut edge=0u8;
        for word in words{
            if word=="and"{edge=edge.saturating_add(1);continue;}
            let mut contextual=vec![edge,0];
            contextual.extend_from_slice(word.as_bytes());
            add(8,&contextual);
        }
    }
    for (i,word) in words.iter().enumerate(){
        add(2,word.as_bytes());
        if i==0{add(3,word.as_bytes());}
        if i+1==words.len(){add(4,word.as_bytes());}
        if word=="<role>"{continue;}
        // Character boundaries, not raw UTF-8 fragments.
        let chars=word.char_indices().map(|(at,_)|at).chain(std::iter::once(word.len())).collect::<Vec<_>>();
        for size in 2..=3{
            for chunk in chars.windows(size+1){add(5,&word.as_bytes()[chunk[0]..chunk[size]]);}
        }
    }
    for pair in words.windows(2){add(6,format!("{}\x1f{}",pair[0],pair[1]).as_bytes());}
    bins.into_iter().enumerate().filter_map(|(i,n)|(n!=0).then_some((i as u16,n.signum() as i8))).collect()
}

#[derive(Clone,Copy,Debug,Eq,PartialEq,Serialize,Deserialize)]
enum Split{Fit,HeldOut}
#[derive(Clone,Debug,Serialize,Deserialize)]
struct Example{
    sources:BTreeSet<String>,shape:Shape,features:Vec<(u16,i8)>,
    pattern:String,frame:Frame,split:Split,
    #[serde(default,skip_serializing_if="Vec::is_empty")]
    arms:Vec<Arm>,
}
#[derive(Clone,Debug,Default,Serialize,Deserialize)]
struct Weights{rows:Vec<WeightRow>}
#[derive(Clone,Debug,Serialize,Deserialize)]
struct WeightRow{frame:Frame,values:Vec<i16>}
impl Weights{
    fn score(row:&WeightRow,features:&[(u16,i8)])->i32{
        features.iter().map(|(i,sign)|i32::from(row.values.get(usize::from(*i)).copied().unwrap_or_default())*i32::from(*sign)).sum()
    }
    fn ranked(&self,features:&[(u16,i8)],shape:Shape,skip:Option<&Frame>)->(Option<&Frame>,i32,i32){
        let mut best=None;
        let(mut score,mut second)=(0,0);
        for row in &self.rows{
            if skip==Some(&row.frame)||!row.frame.supports(shape){continue;}
            let n=Self::score(row,features);
            if n>score{second=score;score=n;best=Some(&row.frame);}else{second=second.max(n);}
        }
        (best,score,second)
    }
    fn select(&self,features:&[(u16,i8)],shape:Shape)->Option<&Frame>{
        let (best,score,second)=self.ranked(features,shape,None);
        let width=i32::try_from(features.len()).ok()?;
        if score<(width/9).max(3)||score-second<(width/12).max(3){return None;}
        best
    }
    fn train(&mut self,row:&Example){
        let (rival,_,_)=self.ranked(&row.features,row.shape,Some(&row.frame));
        let rival=rival.cloned();
        if self.select(&row.features,row.shape)==Some(&row.frame){return;}
        if let Some(rival)=rival{self.write(&rival,&row.features,-1);}
        self.write(&row.frame,&row.features,1);
    }
    fn write(&mut self,frame:&Frame,features:&[(u16,i8)],direction:i16){
        let at=match self.rows.binary_search_by(|row|row.frame.cmp(frame)){
            Ok(i)=>i,
            Err(i)=>{self.rows.insert(i,WeightRow{frame:frame.clone(),values:vec![0;WIDTH]});i},
        };
        for &(i,sign) in features{
            if let Some(weight)=self.rows[at].values.get_mut(usize::from(i)){
                *weight=weight.saturating_add(i16::from(sign)*direction);
            }
        }
    }
}

fn is_factor_example(row:&Example)->bool{
    !row.shape.negative&&matches!(&row.frame,Frame::Single(Clause{predicate:Predicate::Literal(_),..}))
}
fn compose(factors:&Weights,shape:Shape,arms:&[Arm])->Option<Frame>{
    if shape.joins==0||shape.negative||arms.len()!=usize::from(shape.joins)+1{return None;}
    let mut clauses=Vec::with_capacity(arms.len());
    let mut distinct=BTreeSet::new();
    for arm in arms{
        let Frame::Single(mut clause)=factors.select(&arm.features,arm.shape)?.clone()else{return None;};
        if !matches!(&clause.predicate,Predicate::Literal(_)){return None;}
        for slot in &mut clause.arguments{
            *slot=match *slot{
                Slot::Mention(i)=>Slot::Mention(*arm.mentions.get(usize::from(i))?),
                Slot::Variable=>Slot::Joined,
                prior @ Slot::Prior(_)=>prior,
                Slot::Joined=>return None,
            };
        }
        if !distinct.insert(clause.clone()){return None;}
        clauses.push(clause);
    }
    let frame=Frame::Graph{graph:clauses};
    // This verifies the actual join: every edge must belong to one connected
    // typed graph with the same answer variable and all explicit mentions.
    frame.supports(shape).then_some(frame)
}
fn select_query(weights:&Weights,factors:Option<&Weights>,features:&[(u16,i8)],shape:Shape,arms:&[Arm])->Option<(Frame,bool)>{
    let direct=weights.select(features,shape);
    let joined=factors.and_then(|rows|compose(rows,shape,arms));
    match (direct,joined){
        (Some(query),Some(composed)) if query!=&composed=>None,
        (Some(query),_)=>Some((query.clone(),false)),
        (None,Some(composed))=>Some((composed,true)),
        (None,None)=>None,
    }
}
#[derive(Clone,Debug,Serialize,Deserialize)]
struct Active{weights:Weights,revision:String,
    #[serde(default,skip_serializing_if="Option::is_none")]
    factors:Option<Weights>,
}
#[derive(Clone,Copy,Debug,Eq,PartialEq,Serialize,Deserialize)]
enum Phase{Fit,FitFactors,FitCheck,HeldOut}
#[derive(Clone,Debug,Serialize,Deserialize)]
struct Trial{
    weights:Weights,cursor:usize,end:usize,phase:Phase,
    prior_failures:Option<usize>,fit_failures:usize,
    held_before:usize,held_after:usize,held_regressions:usize,held_wrong:usize,
    #[serde(default,skip_serializing_if="BTreeSet::is_empty")]
    qualified_graphs:BTreeSet<Frame>,
    #[serde(default)]
    factors:Weights,
    #[serde(default)]
    factored_assessment:Assessment,
    #[serde(default)]
    novel_compositions:usize,
}

#[derive(Clone,Copy,Debug,Default,Serialize,Deserialize)]
struct Assessment{right:usize,regressions:usize,wrong:usize}
impl Assessment{
    fn record(&mut self,expected:&Frame,baseline:bool,proposed:Option<&Frame>){
        let correct=proposed==Some(expected);
        self.right+=correct as usize;
        self.regressions+=(baseline&&!correct) as usize;
        self.wrong+=(proposed.is_some()&&!correct) as usize;
    }
    fn improves(self,before:usize)->bool{
        self.regressions==0&&self.wrong==0&&self.right>before
    }
}
#[derive(Clone,Debug,Default,Serialize,Deserialize)]
pub(super) struct ContextModel{
    scope:Option<String>,
    observations:Vec<Example>,
    provenance:BTreeMap<String,Split>,
    consulted_context:BTreeSet<String>,
    admitted:BTreeSet<String>,
    challenged:BTreeSet<String>,
    patterns:BTreeMap<String,Frame>,
    fit_frames:BTreeSet<Frame>,
    held_frames:BTreeSet<Frame>,
    last_split:Vec<(Frame,Split)>,
    trained_through:usize,
    active:Option<Active>,
    previous:Option<Active>,
    rollback_ready:bool,
    pending:Option<Trial>,
}
impl ContextModel{
    pub(super) fn is_empty(&self)->bool{self.observations.is_empty()&&self.challenged.is_empty()&&self.active.is_none()}
    pub(super) fn sources(&self)->impl Iterator<Item=String>+'_ {
        self.provenance.keys().chain(self.consulted_context.iter().filter(|id|!self.provenance.contains_key(*id))).cloned()
    }
    fn scope_of(context:&Value)->Option<String>{
        ["scope","conversation","conversationId"].iter().find_map(|k|context_id(context,k))
    }
    fn same_scope(&self,context:&Value)->bool{
        self.scope.as_ref().is_none_or(|scope|Self::scope_of(context).as_ref()==Some(scope))
    }
    pub(super) fn rollback(&mut self)->bool{
        if !self.rollback_ready{return false;}
        self.active=self.previous.take();
        self.rollback_ready=false;
        self.pending=None;
        self.trained_through=self.observations.len();
        true
    }
    pub(super) fn infer(&self,utterance:&str,context:&Value)->Option<Value>{
        if !self.same_scope(context){return None;}
        let active=self.active.as_ref()?;
        let prepared=prepare(utterance,context)?;
        if self.challenged.contains(&prepared.pattern()){return None;}
        let (frame,factored)=select_query(&active.weights,active.factors.as_ref(),&prepared.features,prepared.shape,&prepared.arms)?;
        let atoms=prepared.realize(&frame)?;
        let atom_count=atoms.len();
        Some(json!({"act":"query","atoms":atoms,"composition":PROFILE,
            "contextModel":{"revision":active.revision,"priorSource":prepared.prior_source,
                "joinedAtoms":atom_count,"factorizedComposition":factored,
                "readOnly":true,"heldOutQualified":true,"independentGeneralizationQualified":false}}))
    }
    fn receipt(&self,state:&str,work:u64)->Value{
        json!({"state":state,"workThisGrant":work,"readOnly":true,"activeRevision":self.active.as_ref().map(|m|&m.revision),
            "candidateRevision":Value::Null,"independentGeneralizationQualified":false})
    }
    fn start_trial(&mut self){
        if self.pending.is_some()||self.held_frames.is_empty()||self.trained_through==self.observations.len(){return;}
        self.pending=Some(Trial{weights:self.active.as_ref().map(|m|m.weights.clone()).unwrap_or_default(),
            cursor:0,end:self.observations.len(),phase:Phase::Fit,prior_failures:None,fit_failures:0,
            held_before:0,held_after:0,held_regressions:0,held_wrong:0,qualified_graphs:BTreeSet::new(),
            factors:self.active.as_ref().and_then(|m|m.factors.clone()).unwrap_or_default(),
            factored_assessment:Assessment::default(),novel_compositions:0});
    }
    /// Caller supplies explicit user approval for a separately proof-backed
    /// interpretation. Learning is never inferred from ordinary conversation.
    pub(super) fn learn(&mut self,utterance:&str,context:&Value,verified:&Value,source:&str)->Result<Value,String>{
        if !self.same_scope(context){return Err("E_CONTEXT_SCOPE: retained frame model belongs to another conversation".into());}
        let evidence=context_id(context,"evidenceSource").ok_or("E_CONTEXT_EVIDENCE: missing verified utterance attribution")?;
        if source.trim().is_empty()||source==evidence.as_str()||verified["act"]!="query"||
            verified.get("premises").is_some()||verified.get("condition").is_some()||
            verified.get("contextModel").is_some()||verified["composition"]==PROFILE{
            return Err("E_CONTEXT_EVIDENCE: require separately approved independent read-only meaning".into());
        }
        if self.admitted.contains(&evidence){return Ok(self.receipt("no-change",0));}
        let prepared=prepare(utterance,context).ok_or("E_CONTEXT_EVIDENCE: cannot ground this question surface")?;
        let atoms:Vec<Atom>=serde_json::from_value(verified["atoms"].clone()).map_err(|e|format!("E_CONTEXT_EVIDENCE: {e}"))?;
        for atom in &atoms{atom.validate(false)?;}
        let frame=prepared.recipe(&atoms)
            .ok_or("E_CONTEXT_EVIDENCE: require an exact binary query or connected positive join with unambiguous roles")?;
        let pattern=prepared.pattern();
        // Group the authored utterance and its explicit approval. A prior
        // proof is a consulted input, not a second answer label. It remains
        // revocable provenance but does not collapse successive questions
        // on the same permitted subject into one ineligible data split.
        let mut authored=BTreeSet::from([evidence.clone(),source.to_owned()]);
        if let Some(verification)=context_id(context,"verificationSource"){
            if !authored.insert(verification){
                return Err("E_CONTEXT_EVIDENCE: rephrasing verification must have a separate source".into());
            }
        }
        let group=authored.iter().filter_map(|id|self.provenance.get(id).copied()).collect::<Vec<_>>();
        if group.windows(2).any(|w|w[0]!=w[1]){return Err("E_CONTEXT_EVIDENCE: example crosses fitting and held-out provenance".into());}
        let last=self.last_split.iter().find(|(known,_)|known==&frame).map(|(_,split)|*split);
        let reserve_composition=last.is_none()&&frame.is_graph()&&frame.clauses().iter().all(|edge|
            self.fit_frames.iter().any(|known|matches!(known,Frame::Single(clause) if clause.predicate==edge.predicate)));
        let split=group.first().copied().unwrap_or_else(||
            if reserve_composition||self.fit_frames.contains(&frame)&&last==Some(Split::Fit){Split::HeldOut}else{Split::Fit});
        if let Some(previous)=self.patterns.get(&pattern){
            if previous!=&frame{
                self.challenged.insert(pattern);
                self.pending=None;
                self.trained_through=self.observations.len();
                for id in authored{self.provenance.insert(id,split);}
                if let Some(prior)=prepared.prior_source{self.consulted_context.insert(prior);}
                self.admitted.insert(evidence);
                let mut receipt=self.receipt("no-change",0);
                receipt["reason"]=json!("conflicting-role-evidence");
                return Ok(receipt);
            }
            // Entity renaming or repeated examples cannot count as transfer.
            return Ok(self.receipt("no-change",0));
        }
        // The caller already isolates each conversation. Do not retag an
        // existing unpinned corpus under a new caller-supplied identifier.
        if self.admitted.is_empty(){self.scope=Self::scope_of(context);}
        for id in &authored{self.provenance.insert(id.clone(),split);}
        let mut sources=authored;
        if let Some(prior)=prepared.prior_source{
            self.consulted_context.insert(prior.clone());
            sources.insert(prior);
        }
        self.admitted.insert(evidence);
        self.patterns.insert(pattern.clone(),frame.clone());
        match split{
            Split::Fit=>{self.fit_frames.insert(frame.clone());},
            Split::HeldOut=>{self.held_frames.insert(frame.clone());},
        }
        if let Some(at)=self.last_split.iter().position(|(known,_)|known==&frame){self.last_split[at].1=split;}
        else{self.last_split.push((frame.clone(),split));}
        self.observations.push(Example{sources,shape:prepared.shape,features:prepared.features,
            pattern,frame,split,arms:prepared.arms});
        self.start_trial();
        let mut receipt=self.receipt(if self.pending.is_some(){"training"}else{"awaiting-independent-evidence"},0);
        receipt["reservedForAssessment"]=json!(split==Split::HeldOut);
        receipt["evidenceAccepted"]=json!(true);
        Ok(receipt)
    }
    pub(super) fn advance(&mut self,work:u64,cancel:&AtomicBool)->Result<Value,String>{
        let Some(mut trial)=self.pending.take()else{return Ok(self.receipt("no-change",0));};
        if trial.end==0||trial.end>self.observations.len()||trial.cursor>=trial.end{
            return Err("E_CONTEXT_STATE: invalid native frame cursor".into());
        }
        let mut used=0;
        while used<work&&!cancel.load(Ordering::Acquire){
            let row=&self.observations[trial.cursor];
            if !self.challenged.contains(&row.pattern){
                match trial.phase{
                    Phase::Fit if row.split==Split::Fit=>trial.weights.train(row),
                    Phase::FitFactors if row.split==Split::Fit&&is_factor_example(row)=>trial.factors.train(row),
                    Phase::FitCheck if row.split==Split::Fit=>{
                        trial.fit_failures+=(trial.weights.select(&row.features,row.shape)!=Some(&row.frame)) as usize;
                    },
                    Phase::HeldOut if row.split==Split::HeldOut=>{
                        let baseline=self.active.as_ref().and_then(|active|
                            select_query(&active.weights,active.factors.as_ref(),&row.features,row.shape,&row.arms));
                        let before=baseline.as_ref().is_some_and(|(frame,_)|frame==&row.frame);
                        let direct=trial.weights.select(&row.features,row.shape);
                        if direct==Some(&row.frame)&&row.frame.is_graph(){trial.qualified_graphs.insert(row.frame.clone());}
                        let prior_factors=self.active.as_ref().and_then(|active|active.factors.as_ref());
                        let preserved=select_query(&trial.weights,prior_factors,&row.features,row.shape,&row.arms);
                        let after=preserved.as_ref().is_some_and(|(frame,_)|frame==&row.frame);
                        trial.held_before+=before as usize;
                        trial.held_after+=after as usize;
                        trial.held_regressions+=(before&&!after) as usize;
                        trial.held_wrong+=(preserved.is_some()&&!after) as usize;
                        let factored=select_query(&trial.weights,Some(&trial.factors),&row.features,row.shape,&row.arms);
                        trial.factored_assessment.record(&row.frame,before,factored.as_ref().map(|(frame,_)|frame));
                        if factored.as_ref().is_some_and(|(frame,composed)|*composed&&frame==&row.frame)&&
                            row.frame.relation_combination().is_some_and(|signature|
                                !self.fit_frames.iter().any(|frame|frame.relation_combination().as_ref()==Some(&signature))){
                            // A reordered or respelled fitted conjunction is
                            // not evidence of composing a new relationship.
                            trial.novel_compositions+=1;
                        }
                    },
                    _=>{},
                }
            }
            used+=1;trial.cursor+=1;
            if trial.cursor<trial.end{continue;}
            trial.cursor=0;
            match trial.phase{
                Phase::Fit=>trial.phase=Phase::FitFactors,
                Phase::FitFactors=>trial.phase=Phase::FitCheck,
                Phase::FitCheck if trial.fit_failures==0=>trial.phase=Phase::HeldOut,
                Phase::FitCheck if trial.prior_failures.is_none_or(|n|trial.fit_failures<n)=>{
                    trial.prior_failures=Some(trial.fit_failures);
                    trial.fit_failures=0;
                    trial.phase=Phase::Fit;
                },
                Phase::FitCheck|Phase::HeldOut=>{
                    self.trained_through=trial.end;
                    // Improvement on a separate single question must never
                    // activate an unqualified whole-graph class next to it.
                    let graphs_qualified=trial.weights.rows.iter().all(|row|
                        !row.frame.is_graph()||trial.qualified_graphs.contains(&row.frame));
                    let can_promote=trial.phase==Phase::HeldOut&&graphs_qualified;
                    let factored_qualified=can_promote&&trial.novel_compositions>0&&
                        trial.factored_assessment.improves(trial.held_before)&&trial.factored_assessment.right>trial.held_after;
                    let qualified=factored_qualified||(can_promote&&trial.held_regressions==0&&trial.held_wrong==0&&
                        trial.held_after>trial.held_before);
                    let factors=if factored_qualified{Some(trial.factors)}else{
                        self.active.as_ref().and_then(|active|active.factors.clone())
                    };
                    let revision=if let Some(factors)=factors.as_ref(){
                        digest("control.context-frame.factor-weights/1",&json!({"whole":trial.weights,"factors":factors}))?
                    }else{
                        digest("control.context-frame.weights/1",&serde_json::to_value(&trial.weights).map_err(|e|e.to_string())?)?
                    };
                    if qualified{
                        self.previous=self.active.replace(Active{weights:trial.weights,revision:revision.clone(),factors});
                        self.rollback_ready=true;
                    }
                    let mut result=self.receipt(if qualified{"activated"}else{"retained-prior"},used);
                    result["candidateRevision"]=json!(revision);
                    result["fitFailures"]=json!(trial.fit_failures);
                    result["heldOutBefore"]=json!(trial.held_before);
                    result["heldOutAfter"]=json!(if factored_qualified{trial.factored_assessment.right}else{trial.held_after});
                    result["heldOutRegressions"]=json!(if factored_qualified{trial.factored_assessment.regressions}else{trial.held_regressions});
                    result["heldOutWrong"]=json!(if factored_qualified{trial.factored_assessment.wrong}else{trial.held_wrong});
                    result["novelComposedHeldOut"]=json!(trial.novel_compositions);
                    result["factorizedPathActivated"]=json!(factored_qualified);
                    result["completeJoinedFramesQualified"]=json!(trial.qualified_graphs.len());
                    result["allJoinedFramesQualified"]=json!(graphs_qualified);
                    return Ok(result);
                },
            }
        }
        self.pending=Some(trial);
        let mut receipt=self.receipt("training",used);
        receipt["interrupted"]=json!(cancel.load(Ordering::Acquire));
        Ok(receipt)
    }
}
