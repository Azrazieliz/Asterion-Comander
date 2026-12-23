//! Small phone-native frame learner for read-only relational questions.
//! No action selection, free-text generation, sentence table, or external model.
//! Fitting uses identity-masked subword features and role recipes. A separate
//! provenance group is needed before weights can be promoted.
use super::{digest,Atom};
use serde::{Deserialize,Serialize};
use serde_json::{json,Value};
use std::collections::{BTreeMap,BTreeSet};
use std::sync::atomic::{AtomicBool,Ordering};

const WIDTH:usize=256; // legacy signed projection; not the new feature capacity
type FeatureId=u64;
fn sparse_feature_id(namespace:u8,bytes:&[u8])->FeatureId{
    let initial=(14695981039346656037u64^u64::from(namespace)).wrapping_mul(1099511628211);
    let initial=(bytes.len()as u64).to_le_bytes().iter().fold(initial,|h,b|(h^u64::from(*b)).wrapping_mul(1099511628211));
    let code=bytes.iter().fold(initial,|h,b|(h^u64::from(*b)).wrapping_mul(1099511628211));
    (1u64<<52)|(code&((1u64<<52)-1))
}
fn legacy_features(features:&[(FeatureId,i8)])->Vec<(FeatureId,i8)>{features.iter().copied().filter(|(id,_)|*id<WIDTH as u64).collect()}
// Valid explicit mention indexes stop at 254 (shape count is a u8).
const SHARED_OBJECT:u8=u8::MAX;
const PROFILE:&str="native-context-model/1";

#[derive(Clone,Copy,Debug,Eq,Ord,PartialEq,PartialOrd,Serialize,Deserialize)]
enum Slot{Mention(u8),Prior(usize),Variable,Joined,JoinedSecond}
#[derive(Clone,Debug,Eq,Ord,PartialEq,PartialOrd,Serialize,Deserialize)]
enum Predicate{Prior,Literal(String)}
#[derive(Clone,Debug,Eq,Ord,PartialEq,PartialOrd,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
struct Clause{predicate:Predicate,arguments:Vec<Slot>,
    #[serde(default,skip_serializing_if="false_value")] negative:bool}
// Single uses the exact original object representation (no enum wrapper).
// A trained graph is one label, not a vote over independently scored atoms.
#[derive(Clone,Debug,Eq,Ord,PartialEq,PartialOrd,Serialize,Deserialize)]
#[serde(untagged)]
enum Frame{Single(Clause),Graph{graph:Vec<Clause>}}
fn zero(value:&u8)->bool{*value==0}
fn zero_usize(value:&usize)->bool{*value==0}
fn false_value(value:&bool)->bool{!*value}
fn positive_graph(mask:&[u64;4])->bool{*mask==[0;4]}
#[derive(Clone,Copy,Debug,Serialize,Deserialize)]
struct Shape{mentions:u8,prior:u8,variable:bool,negative:bool,prior_negative:bool,
    #[serde(default,skip_serializing_if="zero_usize")] prior_arity:usize,
    #[serde(default,skip_serializing_if="zero")] joins:u8,
    #[serde(default,skip_serializing_if="positive_graph")] edge_negation:[u64;4],
    #[serde(default,skip_serializing_if="false_value")] dual:bool}
impl Shape{
    fn negative_at(self,i:usize)->bool{
        if self.joins==0{return self.negative;}
        self.edge_negation.get(i/64).is_some_and(|bits|(*bits&(1u64<<(i%64)))!=0)
    }
}
impl Frame{
    fn is_graph(&self)->bool{matches!(self,Self::Graph{..})}
    fn is_dual(&self)->bool{
        self.clauses().first().is_some_and(|clause|clause.arguments==[Slot::Joined,Slot::JoinedSecond])
    }
    fn relation_combination(&self)->Option<Vec<(Predicate,bool)>>{
        if !self.is_graph(){return None;}
        let mut relations=self.clauses().iter().map(|clause|(clause.predicate.clone(),clause.negative)).collect::<Vec<_>>();
        relations.sort_unstable();
        Some(relations)
    }
    fn clauses(&self)->&[Clause]{
        match self{Self::Single(clause)=>std::slice::from_ref(clause),Self::Graph{graph}=>graph}
    }
    fn supports(&self,shape:Shape)->bool{
        let clauses=self.clauses();
        let joined=self.is_graph();
        if clauses.len()!=usize::from(shape.joins)+1||joined!=(shape.joins>0)||shape.dual!=self.is_dual(){return false;}
        let mut variables=0;
        let mut consumed=BTreeSet::new();
        for (i,clause) in clauses.iter().enumerate(){
            let negative=shape.negative_at(i);
            if clause.arguments.is_empty()||shape.dual&&clause.arguments.len()!=2{return false;}
            if clause.negative!=(joined&&negative){return false;}
            if clause.predicate==Predicate::Prior&&shape.prior&4==0{return false;}
            if !negative&&shape.prior_negative&&
                (clause.predicate==Predicate::Prior||clause.arguments.iter().any(|slot|matches!(slot,Slot::Prior(_)))){
                return false; // no inferred polarity reversal in a contextual reading
            }
            for &slot in &clause.arguments{
                match slot{
                    Slot::Mention(i) if i<shape.mentions=>{consumed.insert(i);},
                    Slot::Prior(i) if i<2&&shape.prior&(1u8<<i)!=0||i>=2&&i<shape.prior_arity=>{},
                    Slot::Variable if !joined&&!shape.dual&&shape.variable=>variables+=1,
                    Slot::Joined if (joined||shape.dual)&&shape.variable=>{},
                    Slot::JoinedSecond if shape.dual&&shape.variable=>{},
                    _=>return false,
                }
            }
        }
        variables<2&&consumed.len()==usize::from(shape.mentions)&&
            (!joined||connected(clauses.iter().map(|clause|clause.arguments.as_slice())))
    }
}
// Follow the exact same entity/variable identity through every edge. Two
// separately plausible questions must not be presented as one conjunction.
fn connected<'a,T:Ord+'a>(edges:impl Iterator<Item=&'a [T]>)->bool{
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
    features:Vec<(FeatureId,i8)>,shape:Shape,
    // Source entity occurrences mapped from this arm's naming order to the
    // whole question's scope. Neither order carries the entity's name.
    mentions:Vec<u8>,
    #[serde(default,skip_serializing_if="Option::is_none")]
    dual_subject:Option<Slot>,
}
#[derive(Clone,Copy,Debug,Eq,PartialEq,Serialize,Deserialize)]
enum RoleCue{VariableSubject,VariableObject,Grounded}
#[derive(Clone,Debug,Serialize,Deserialize)]
struct RoleEvidence{
    cue:RoleCue,features:Vec<(FeatureId,i8)>,
    // A separate learned view has no whole-word or fixed role coordinate.
    #[serde(default,skip_serializing_if="Vec::is_empty")]
    subwords:Vec<(FeatureId,i8)>,
    // Attributed soundness metadata, never added to lexical input features.
    #[serde(default,skip_serializing_if="Option::is_none")]
    verified_relation:Option<String>,
    #[serde(default,skip_serializing_if="Option::is_none")]
    prior_relation:Option<String>,
}
impl RoleEvidence{
    fn matches(&self,frame:&Frame)->bool{
        let Frame::Single(clause)=frame else{return false;};
        let arguments=match self.cue{
            RoleCue::VariableSubject=>[Slot::Variable,Slot::Mention(0)],
            RoleCue::VariableObject=>[Slot::Mention(0),Slot::Variable],
            RoleCue::Grounded=>[Slot::Mention(0),Slot::Mention(1)],
        };
        clause.arguments==arguments
    }
    fn matches_grounded(&self,frame:&Frame)->bool{
        self.cue==RoleCue::Grounded&&self.matches(frame)&&
            matches!(frame,Frame::Single(clause) if matches!(&clause.predicate,Predicate::Literal(p)
                if Some(p.as_str())==self.verified_relation.as_deref()))
    }
}
struct Prepared{
    features:Vec<(FeatureId,i8)>,shape:Shape,mentions:Vec<String>,arms:Vec<Arm>,role:Option<RoleEvidence>,
    roles:Vec<Option<String>>,predicate:Option<String>,prior_source:Option<String>,
    predicate_words:BTreeSet<String>,
}
impl Prepared{
    fn realize(&self,frame:&Frame)->Option<Vec<Atom>>{
        if !frame.supports(self.shape)||!dual_edge_bindings(frame,self.shape,&self.arms){return None;}
        let mut atoms=Vec::new();
        let mut distinct=BTreeSet::new();
        for (edge,clause) in frame.clauses().iter().enumerate(){
            let predicate=match &clause.predicate{Predicate::Prior=>self.predicate.clone()?,Predicate::Literal(p)=>p.clone()};
            let arguments=clause.arguments.iter().enumerate().map(|(i,slot)|match *slot{
                Slot::Mention(index)=>self.mentions.get(usize::from(index)).map(|value|json!(value)),
                Slot::Prior(index)=>self.roles.get(index)?.as_ref().map(|value|json!(value)),
                Slot::Variable=>Some(json!({"var":if i==0{"subject".to_owned()}else if i==1{"object".to_owned()}else{format!("argument_{}",i+1)}})),
                Slot::Joined=>Some(json!({"var":"answer"})),
                Slot::JoinedSecond=>Some(json!({"var":"answer2"})),
            }).collect::<Option<Vec<_>>>()?;
            let atom=Atom{predicate,arguments,negative:self.shape.negative_at(edge)};
            atom.validate(false).ok()?;
            if !distinct.insert(atom.key()){return None;}
            atoms.push(atom);
        }
        Some(atoms)
    }
    fn recipe(&self,atoms:&[Atom])->Option<Frame>{
        let joined=self.shape.joins>0;
        if atoms.len()!=usize::from(self.shape.joins)+1{return None;}
        let dual_names=if self.shape.dual{
            let [left,right]=atoms.first()?.arguments.as_slice() else{return None;};
            let names=[variable(left)?,variable(right)?];
            if names[0]==names[1]{return None;}
            Some(names)
        }else{None};
        let mut clauses=Vec::with_capacity(atoms.len());
        let mut graph_variable:Option<&str>=None;
        for (edge,atom) in atoms.iter().enumerate(){
            if atom.arguments.is_empty()||self.shape.dual&&atom.arguments.len()!=2||atom.negative!=self.shape.negative_at(edge){return None;}
            let mut arguments=vec![Slot::Variable;atom.arguments.len()];
            for (i,arg) in atom.arguments.iter().enumerate(){
                arguments[i]=if let Some(value)=arg.as_str(){
                    if let Some(at)=self.mentions.iter().position(|v|v==value){
                        Slot::Mention(u8::try_from(at).ok()?)
                    }else{
                        let mut matching=self.roles.iter().enumerate().filter(|(_,term)|term.as_deref()==Some(value));
                        let (at,_)=matching.next()?;
                        if matching.next().is_some(){return None;}
                        Slot::Prior(at)
                    }
                }else if let Some(variable)=variable(arg){
                    if let Some(names)=dual_names{
                        if variable==names[0]{Slot::Joined}
                        else if variable==names[1]{Slot::JoinedSecond}
                        else{return None;}
                    }else if joined{
                        // This profile expresses one answer role. A second
                        // distinct variable would need a different operator
                        // for selecting/projection; never weld it to the first.
                        if graph_variable.is_some_and(|known|known!=variable){return None;}
                        graph_variable=Some(variable);
                        Slot::Joined
                    }else{Slot::Variable}
                }else{return None;};
            }
            let predicate=if !joined&&!self.shape.dual&&self.predicate.as_deref()==Some(atom.predicate.as_str())&&
                !self.predicate_words.contains(&atom.predicate.to_lowercase()){
                Predicate::Prior
            }else{Predicate::Literal(atom.predicate.clone())};
            clauses.push(Clause{predicate,arguments,negative:joined&&atom.negative});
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
        if self.shape.joins>0{
            key.push_str(&format!("j{}|",self.shape.joins));
            if !positive_graph(&self.shape.edge_negation){
                for edge in 0..=usize::from(self.shape.joins){key.push(if self.shape.negative_at(edge){'-'}else{'+'});}
                key.push('|');
            }
        }
        if self.shape.dual{key.push_str("two|");}
        if self.shape.prior_arity>2{key.push_str(&format!("arity:{}|",self.shape.prior_arity));}
        for (index,sign) in self.features.iter().filter(|(id,_)|*id<WIDTH as u64){
            use std::fmt::Write as _;
            let _=write!(key,"{index}{sign:+};");
        }
        key
    }
    fn exact_pattern(&self)->String{
        let mut key=self.pattern();key.push_str("|expanded:");
        for (index,sign) in self.features.iter().filter(|(id,_)|*id>=WIDTH as u64){use std::fmt::Write as _;let _=write!(key,"{index}{sign:+};");}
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

// Only an explicit local object pronoun can carry the second answer role
// past its introducing clause. A missing subject may carry the first.
fn dual_edge_bindings(frame:&Frame,shape:Shape,arms:&[Arm])->bool{
    if !shape.dual||shape.joins==0{return true;}
    if frame.clauses().len()!=arms.len(){return false;}
    frame.clauses().iter().zip(arms).skip(1).all(|(clause,arm)|{
        let linked_object=arm.mentions.contains(&SHARED_OBJECT);
        clause.arguments.len()==2&&arm.dual_subject==Some(clause.arguments[0])&&clause.arguments[1]!=Slot::Joined&&
            (clause.arguments[1]==Slot::JoinedSecond)==linked_object
    })
}
fn interrogative(word:&str)->bool{
    matches!(word,"what"|"which"|"who"|"whom"|"whose"|"where"|"when"|"how")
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
fn negative_cue(word:&str)->bool{
    matches!(word,"not"|"never"|"cannot")||word.ends_with("n't")
}
fn local_referent(word:&str)->bool{
    matches!(word,"<role>"|"who"|"whom"|"what"|"which"|"it"|"they"|"he"|"she"|"i"|"we"|"you")
}
fn finite_auxiliary(word:&str)->bool{
    matches!(word.strip_suffix("n't").unwrap_or(word),
        "do"|"does"|"did"|"am"|"is"|"are"|"was"|"were"|"have"|"has"|"had"|
        "can"|"cannot"|"ca"|"could"|"will"|"wo"|"would"|"shall"|"sha"|"should"|"may"|"might"|"must")
}
fn edge_signs(masked:&[String])->Option<[u64;4]>{
    let mut bits=[0;4];
    let mut earlier_negative=false;
    for (edge,part) in masked.split(|w|w=="and").enumerate(){
        if part.is_empty(){return None;}
        let mut cues=part.iter().enumerate().filter(|(_,token)|negative_cue(token));
        let cue=cues.next();
        if cues.next().is_some(){return None;}
        let finite=part.iter().take(2).enumerate().find(|(i,word)|
            finite_auxiliary(word)&&(*i==0||local_referent(&part[0]))).map(|(i,_)|i);
        // Once negation appears, an unmarked following predicate can still
        // be under its scope. Require a new finite operator rather than
        // silently interpreting a negated whole as signed individual edges.
        if earlier_negative&&finite.is_none(){return None;}
        if let Some((at,word))=cue{
            let finite=finite?;
            let attached=at==finite&&(word=="cannot"||word.ends_with("n't"));
            let separate=word=="not"&&(at==finite+1||
                at==finite+2&&part.get(finite+1).is_some_and(|token|local_referent(token)));
            if (!attached&&!separate)||at+1>=part.len(){return None;}
            *bits.get_mut(edge/64)?|=1u64<<(edge%64);
            earlier_negative=true;
        }
    }
    Some(bits)
}
fn grounded_shape()->Shape{
    Shape{mentions:2,prior:0,variable:false,negative:false,prior_negative:false,prior_arity:0,joins:0,edge_negation:[0;4],dual:false}
}
fn role_subwords(word:&str)->Vec<(FeatureId,i8)>{
    let chars=word.char_indices().map(|(at,_)|at).chain(std::iter::once(word.len())).collect::<Vec<_>>();
    let extent=chars.len().saturating_sub(1);
    let mut bins=[0i32;WIDTH];let mut expanded=BTreeMap::<FeatureId,i8>::new();
    let mut add=|namespace:u8,token:&[u8]|{
        // Non-secret feature addressing only. Distinct scopes reduce
        // accidental aliasing between root beginnings and inner n-grams.
        let code=token.iter().fold(2166136261u32^u32::from(namespace),|h,b|
            (h^u32::from(*b)).wrapping_mul(16777619));
        let sign=if code&0x8000_0000==0{1}else{-1};
        let index=(code as usize)%WIDTH;
        bins[index]=bins[index].saturating_add(sign);expanded.insert(sparse_feature_id(namespace,token),1);
    };
    for width in 2..=4.min(extent.saturating_sub(1)){
        add(42,&word.as_bytes()[..chars[width]]);
        for span in chars.windows(width+1){
            add(43,&word.as_bytes()[span[0]..span[width]]);
        }
    }
    bins.into_iter().enumerate().filter_map(|(i,weight)|
        (weight!=0).then_some((i as FeatureId,weight.signum() as i8))).chain(expanded).collect()
}
fn role_evidence(words:&[String],shape:Shape)->Option<RoleEvidence>{
    if shape.joins!=0||shape.negative||shape.dual{return None;}
    let words=words.iter().map(String::as_str).collect::<Vec<_>>();
    // These are typed positive English interrogative profiles, not
    // sentence/answer examples. Past and modal scope are not representable
    // by this bare semantic atom, so do not strip their auxiliaries.
    let (cue,verb)=match words.as_slice(){
        ["who",verb,"<role>"]|["who","does",verb,"<role>"] if shape.mentions==1&&shape.variable
            =>(RoleCue::VariableSubject,*verb),
        ["what"|"whom","do"|"does","<role>",verb] if shape.mentions==1&&shape.variable
            =>(RoleCue::VariableObject,*verb),
        ["do"|"does","<role>",verb,"<role>"] if shape.mentions==2&&!shape.variable
            =>(RoleCue::Grounded,*verb),
        _=>return None,
    };
    if verb.is_empty()||!verb.chars().all(char::is_alphabetic)||interrogative(verb)||negative_cue(verb){
        return None;
    }
    // Only the relation surface enters this projection: no entity name,
    // answer variable, auxiliary, order, or prior-focus identity is fitted.
    let features=features(&[verb.to_owned()],grounded_shape());
    let subwords=role_subwords(verb);
    (!features.is_empty()).then_some(RoleEvidence{cue,features,subwords,verified_relation:None,prior_relation:None})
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
    let negatives=words.iter().filter(|w|negative_cue(w)).count();
    let variable=words.iter().any(|w|interrogative(w));
    let prior_source=context_id(context,"source");
    let focus=context["focus"].as_array().filter(|v|!v.is_empty()&&prior_source.is_some());
    let mut names=BTreeMap::<Vec<String>,BTreeSet<String>>::new();
    if let Some(focus)=focus{
        for atom in focus{
            let arguments=atom["arguments"].as_array()?;
            if !atom["predicate"].is_string()||arguments.is_empty()||atom["negative"].as_bool().is_none(){return None;}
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
    let prior_arity=focus.map(|rows|rows.iter().filter_map(|atom|atom["arguments"].as_array().map(Vec::len)).max().unwrap_or(0)).unwrap_or(0);
    let roles=(0..prior_arity.max(2)).map(|i|focus.and_then(|rows|distinct(rows.iter().map(|atom|atom["arguments"][i].as_str())))).collect::<Vec<_>>();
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
    let edge_negation=if joins==0{
        if span_count!=mentions.len()||negatives>1{return None;}
        [0;4]
    }else{
        // Count and scope only after masking known entity spans.
        edge_signs(&masked)?
    };
    let markers=masked.iter().filter(|w|interrogative(w)).map(String::as_str).collect::<Vec<_>>();
    let first=masked.split(|w|w=="and").next()?;
    let dual=matches!(markers.as_slice(),["who","what"])&&first.first().is_some_and(|w|w=="who")&&
        first.last().is_some_and(|w|w=="what")&&first.len()>=3&&
        !first.iter().any(|w|w=="<role>")&&negatives==0&&positive_graph(&edge_negation);
    // Do not collapse two explicit interrogatives into one answer variable.
    if markers.len()>1&&!dual{return None;}
    let shape=Shape{mentions:u8::try_from(mentions.len()).ok()?,
        prior:u8::from(roles[0].is_some())|(u8::from(roles[1].is_some())<<1)|(u8::from(predicate.is_some())<<2),
        variable,negative:joins==0&&negatives==1,prior_negative,prior_arity:if prior_arity>2{prior_arity}else{0},joins,edge_negation,dual};
    let mut arms=Vec::new();
    if joins>0{
        let mut start=0;
        let mut competing_object=false;
        for (edge,part) in masked.split(|w|w=="and").enumerate(){
            let end=start+part.len();
            let mut arm_mentions=Vec::new();
            for index in roles_at[start..end].iter().flatten().copied(){
                if !arm_mentions.contains(&index){arm_mentions.push(index);}
            }
            let mut arm_text=None;
            let mut dual_subject=None;
            if dual&&edge>0{
                // An inverted independently marked question is not a shared
                // predicate. Only an overt first-position entity or the
                // first answer role may provide this arm's subject.
                if finite_auxiliary(&part[0])&&part.get(1).is_some_and(|token|local_referent(token)){
                    return None;
                }
                dual_subject=Some(if part[0]=="<role>"{
                    Slot::Mention(roles_at[start]?)
                }else if !local_referent(&part[0])&&
                    (finite_auxiliary(&part[0])||super::dialogue::relation(&part[0]).is_some()){
                    Slot::Joined
                }else{
                    // An unrecognized lead can be an overt subject, not a
                    // predicate. Do not assign it to the shared first role.
                    return None;
                });
                // 'it' is unambiguous only as this arm's terminal object,
                // when no other explicit entity could be its antecedent.
                if part.iter().any(|w|matches!(w.as_str(),"that"|"they"|"them"|"he"|"she"|"this"|"those")){
                    return None;
                }
                let object_markers=part.iter().filter(|w|w.as_str()=="it").count();
                if object_markers>0{
                    if object_markers!=1||part.len()<2||part.last().is_none_or(|w|w!="it")||
                        competing_object||!arm_mentions.is_empty(){return None;}
                    let mut with_object=part.to_vec();
                    *with_object.last_mut()?="<role>".into();
                    arm_text=Some(with_object);
                    arm_mentions.push(SHARED_OBJECT);
                }
                competing_object|=arm_mentions.iter().any(|index|*index!=SHARED_OBJECT);
            }
            let arm_shape=Shape{mentions:u8::try_from(arm_mentions.len()).ok()?,joins:0,dual:dual&&edge==0,
                negative:shape.negative_at(edge),edge_negation:[0;4],..shape};
            arms.push(Arm{features:features(arm_text.as_deref().unwrap_or(part),arm_shape),shape:arm_shape,
                mentions:arm_mentions,dual_subject});
            start=end+1;
        }
    }
    let role=role_evidence(&masked,shape).map(|mut evidence|{evidence.prior_relation=predicate.clone();evidence});
    let predicate_words=masked.iter().cloned().collect();
    let features=features(&masked,shape);
    (!features.is_empty()).then_some(Prepared{features,shape,mentions,arms,role,roles,predicate,prior_source,predicate_words})
}
fn features(words:&[String],shape:Shape)->Vec<(FeatureId,i8)>{
    let mut bins=[0i32;WIDTH];let mut expanded=BTreeMap::<FeatureId,i8>::new();
    let mut add=|namespace:u8,bytes:&[u8]|{
        // Feature addressing, not a cryptographic identifier.
        let h=bytes.iter().fold(2166136261u32^u32::from(namespace),|h,b|(h^u32::from(*b)).wrapping_mul(16777619));
        let slot=(h as usize)%WIDTH;
        let sign=if h&0x8000_0000==0{1}else{-1};
        bins[slot]=bins[slot].saturating_add(sign);expanded.insert(sparse_feature_id(namespace,bytes),1);
    };
    add(1,&[shape.prior,shape.mentions,u8::from(shape.variable),u8::from(shape.negative)]);
    if shape.dual{add(10,b"linked-answer-roles");}
    if shape.prior_arity>2{add(11,&(shape.prior_arity as u64).to_le_bytes());}
    if shape.joins>0{
        add(7,&[shape.joins]);
        if !positive_graph(&shape.edge_negation){
            for edge in 0..=shape.joins{add(9,&[edge,u8::from(shape.negative_at(usize::from(edge)))]);}
        }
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
    bins.into_iter().enumerate().filter_map(|(i,n)|(n!=0).then_some((i as FeatureId,n.signum() as i8))).chain(expanded).collect()
}

#[derive(Clone,Copy,Debug,Eq,PartialEq,Serialize,Deserialize)]
enum Split{Fit,HeldOut}
#[derive(Clone,Debug,Serialize,Deserialize)]
struct Example{
    sources:BTreeSet<String>,shape:Shape,features:Vec<(FeatureId,i8)>,
    pattern:String,frame:Frame,split:Split,
    #[serde(default,skip_serializing_if="Vec::is_empty")]
    arms:Vec<Arm>,
    #[serde(default,skip_serializing_if="Option::is_none")]
    role:Option<RoleEvidence>,
}
#[derive(Clone,Debug,Default,Serialize,Deserialize)]
struct Weights{rows:Vec<WeightRow>}
#[derive(Clone,Copy,Debug,Default,Eq,Ord,PartialEq,PartialOrd,Serialize,Deserialize)]
struct FitMetric{failures:usize,deficit:u64}
impl FitMetric{
    fn add(&mut self,other:Self){
        self.failures=self.failures.saturating_add(other.failures);
        self.deficit=self.deficit.saturating_add(other.deficit);
    }
}
#[derive(Clone,Debug,Default,Serialize,Deserialize)]
struct BankFit{
    measured:FitMetric,
    best:Option<(FitMetric,Weights)>,
    done:bool,
}
impl BankFit{
    fn check(&mut self,weights:&Weights,frame:&Frame,features:&[(FeatureId,i8)],shape:Shape,shared:bool){
        if !self.done{self.measured.add(weights.fit_metric(frame,features,shape,shared));}
    }
    fn settle(&mut self,weights:&mut Weights)->Option<FitMetric>{
        if self.done{return Some(self.measured);}
        let now=self.measured;
        if now.failures==0{
            self.best=None;self.done=true;return Some(now);
        }
        if self.best.as_ref().is_some_and(|(earlier,_)|*earlier<=now){
            if let Some((earlier,best_weights))=self.best.take(){
                *weights=best_weights;
                self.measured=earlier;
            }
            self.done=true;return Some(self.measured);
        }
        self.best=Some((now,weights.clone()));
        self.measured=FitMetric::default();
        None
    }
}
#[derive(Clone,Debug,Default,Serialize,Deserialize)]
struct Optimizer{
    whole:BankFit,positive:BankFit,signed:BankFit,grounding:BankFit,subwords:BankFit,
}
#[derive(Clone,Debug,Serialize,Deserialize)]
struct WeightRow{frame:Frame,values:Vec<i16>,#[serde(default,skip_serializing_if="BTreeMap::is_empty")] expanded:BTreeMap<FeatureId,i16>}
impl WeightRow{
    fn weight(&self,id:FeatureId)->i16{if id<WIDTH as u64{self.values.get(id as usize).copied().unwrap_or_default()}else{self.expanded.get(&id).copied().unwrap_or_default()}}
}
impl Weights{
    fn score(row:&WeightRow,features:&[(FeatureId,i8)])->i32{
        features.iter().fold(0i32,|score,(id,sign)|score.saturating_add(i32::from(row.weight(*id))*i32::from(*sign)))
    }
    fn ranked(&self,features:&[(FeatureId,i8)],shape:Shape,skip:Option<&Frame>)->(Option<&Frame>,i32,i32){
        let mut best=None;
        let(mut score,mut second)=(0,0);
        for row in &self.rows{
            if skip==Some(&row.frame)||!row.frame.supports(shape){continue;}
            let n=Self::score(row,features);
            if n>score{second=score;score=n;best=Some(&row.frame);}else{second=second.max(n);}
        }
        (best,score,second)
    }
    fn select(&self,features:&[(FeatureId,i8)],shape:Shape)->Option<&Frame>{
        let (best,score,second)=self.ranked(features,shape,None);
        let (floor,margin)=Self::required_scores(self.feature_count(features));
        if score<floor||score.saturating_sub(second)<margin{return None;}
        best
    }
    fn required_scores(feature_count:usize)->(i32,i32){
        let width=i32::try_from(feature_count).unwrap_or(i32::MAX);
        ((width/9).max(3),(width/12).max(3))
    }
    fn feature_count(&self,features:&[(FeatureId,i8)])->usize{
        if self.rows.iter().any(|row|!row.expanded.is_empty()){features.len()}else{features.iter().filter(|(id,_)|*id<WIDTH as u64).count()}
    }
    fn fitted_row(&self,frame:&Frame)->Option<&WeightRow>{
        self.rows.get(self.rows.binary_search_by(|row|row.frame.cmp(frame)).ok()?)
    }
    fn expanded_support(row:&WeightRow,features:&[(FeatureId,i8)])->bool{
        !row.expanded.is_empty()&&features.iter().any(|(id,_)|*id>=WIDTH as u64)
    }
    fn support_count(row:Option<&WeightRow>,features:&[(FeatureId,i8)])->usize{
        let expanded=row.is_some_and(|row|Self::expanded_support(row,features));
        features.iter().filter(|(id,_)|(*id>=WIDTH as u64)==expanded).count()
    }
    fn support(row:&WeightRow,features:&[(FeatureId,i8)])->usize{
        let expanded=Self::expanded_support(row,features);
        // The compatibility bucket and expanded identity describe the same
        // observation. Do not double-count them as independent support.
        features.iter().filter(|(index,sign)|(*index>=WIDTH as u64)==expanded&&
            i32::from(row.weight(*index))*i32::from(*sign)>0).count()
    }
    fn min_shared_support(feature_count:usize)->usize{
        (feature_count.saturating_add(2)/3).max(3)
    }
    fn fit_metric(&self,frame:&Frame,features:&[(FeatureId,i8)],shape:Shape,shared:bool)->FitMetric{
        let expected=self.fitted_row(frame);
        let target=expected.map(|row|Self::score(row,features)).unwrap_or_default();
        let (_,rival,_)=self.ranked(features,shape,Some(frame));
        let (floor,margin)=Self::required_scores(self.feature_count(features));
        let mut deficit=(floor.saturating_sub(target)).max(0) as u64+(margin.saturating_sub(target.saturating_sub(rival))).max(0) as u64;
        if shared{
            let support=expected.map(|row|Self::support(row,features)).unwrap_or_default();
            deficit=deficit.saturating_add(Self::min_shared_support(Self::support_count(expected,features)).saturating_sub(support) as u64);
        }
        FitMetric{failures:(deficit!=0) as usize,deficit}
    }
    fn train(&mut self,row:&Example){
        self.train_row(&row.frame,&row.features,row.shape,false);
    }
    fn train_row(&mut self,frame:&Frame,features:&[(FeatureId,i8)],shape:Shape,shared:bool){
        if self.fit_metric(frame,features,shape,shared).failures==0{
            // A legacy frame can already satisfy its fit gate. Admit its
            // independently observed expanded coordinates without rewriting
            // the historical projection or inventing source observations.
            if self.fitted_row(frame).is_some_and(|row|row.expanded.is_empty()){
                let novel=features.iter().copied().filter(|(id,_)|*id>=WIDTH as u64).collect::<Vec<_>>();
                if !novel.is_empty(){self.write(frame,&novel,1);}
            }
            return;
        }
        let (rival,_,_)=self.ranked(features,shape,Some(frame));
        let rival=rival.cloned();
        if let Some(rival)=rival{self.write(&rival,features,-1);}
        self.write(frame,features,1);
    }
    fn train_role(&mut self,row:&Example,shared_only:bool){
        if let Some((neutral,features))=role_fit_case(row,shared_only){
            self.train_row(&neutral,features,grounded_shape(),shared_only);
        }
    }
    fn select_shared_role(&self,features:&[(FeatureId,i8)])->Option<&Frame>{
        let frame=self.select(features,grounded_shape())?;
        let row=self.fitted_row(frame)?;
        // Do not guess on a strong accidental collision. The chosen native
        // relation needs multiple independent supporting n-gram coordinates.
        (Self::support(row,features)>=Self::min_shared_support(Self::support_count(Some(row),features))).then_some(frame)
    }
    fn write(&mut self,frame:&Frame,features:&[(FeatureId,i8)],direction:i16){
        let at=match self.rows.binary_search_by(|row|row.frame.cmp(frame)){
            Ok(i)=>i,
            Err(i)=>{self.rows.insert(i,WeightRow{frame:frame.clone(),values:vec![0;WIDTH],expanded:BTreeMap::new()});i},
        };
        for &(i,sign) in features{
            let delta=i16::from(sign)*direction;
            if i<WIDTH as u64{if let Some(weight)=self.rows[at].values.get_mut(i as usize){*weight=weight.saturating_add(delta);}}
            else{let row=&mut self.rows[at];let weight=row.expanded.get(&i).copied().unwrap_or_default().saturating_add(delta);if weight==0{row.expanded.remove(&i);}else{row.expanded.insert(i,weight);}}
        }
    }
}

fn role_fit_case(row:&Example,shared_only:bool)->Option<(Frame,&[(FeatureId,i8)])>{
    let role=row.role.as_ref().filter(|role|role.cue!=RoleCue::Grounded&&role.matches(&row.frame))?;
    let features=if shared_only{role.subwords.as_slice()}else{role.features.as_slice()};
    if features.is_empty(){return None;}
    let neutral=Frame::Single(Clause{predicate:Predicate::Literal(role.verified_relation.clone()?),
        arguments:vec![Slot::Mention(0),Slot::Mention(1)],negative:false});
    Some((neutral,features))
}
fn is_factor_example(row:&Example)->bool{
    matches!(&row.frame,Frame::Single(Clause{predicate:Predicate::Literal(_),..}))
}
type Banks<'a>=(Option<&'a Weights>,Option<&'a Weights>,bool);
fn compose(banks:Banks<'_>,shape:Shape,arms:&[Arm])->Option<Frame>{
    if shape.joins==0||arms.len()!=usize::from(shape.joins)+1||shape.dual&&!banks.2{return None;}
    let mut clauses=Vec::with_capacity(arms.len());
    let mut distinct=BTreeSet::new();
    for (edge,arm) in arms.iter().enumerate(){
        let negative=shape.negative_at(edge);
        if arm.shape.negative!=negative{return None;}
        let factors=if negative{banks.1?}else{banks.0?};
        let Frame::Single(mut clause)=factors.select(&arm.features,arm.shape)?.clone()else{return None;};
        if !matches!(&clause.predicate,Predicate::Literal(_)){return None;}
        clause.negative=negative;
        for (role,slot) in clause.arguments.iter_mut().enumerate(){
            *slot=match *slot{
                Slot::Mention(i)=>{
                    let mention=*arm.mentions.get(usize::from(i))?;
                    if mention==SHARED_OBJECT{
                        if !(shape.dual&&edge>0&&role==1){return None;}
                        Slot::JoinedSecond
                    }else{Slot::Mention(mention)}
                },
                Slot::Variable if !shape.dual||edge>0&&role==0=>Slot::Joined,
                prior @ Slot::Prior(_)=>prior,
                name @ (Slot::Joined|Slot::JoinedSecond) if shape.dual&&edge==0=>name,
                _=>return None,
            };
        }
        if !distinct.insert(clause.clone()){return None;}
        clauses.push(clause);
    }
    let frame=Frame::Graph{graph:clauses};
    // This verifies the actual join: every edge must belong to one connected
    // typed graph with the same answer variable and all explicit mentions.
    (frame.supports(shape)&&dual_edge_bindings(&frame,shape,arms)).then_some(frame)
}
fn select_query(weights:&Weights,banks:Banks<'_>,features:&[(FeatureId,i8)],shape:Shape,arms:&[Arm])->Option<(Frame,bool)>{
    let direct=weights.select(features,shape).filter(|frame|dual_edge_bindings(frame,shape,arms));
    let joined=compose(banks,shape,arms);
    match (direct,joined){
        (Some(query),Some(composed)) if query!=&composed=>None,
        (Some(query),_)=>Some((query.clone(),false)),
        (None,Some(composed))=>Some((composed,true)),
        (None,None)=>None,
    }
}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
enum Route{Whole,JoinedFactors,GroundedRoles,GroundedSubwords}
type LexicalBanks<'a>=(Option<&'a Weights>,Option<&'a Weights>);
fn decision(weights:&Weights,banks:Banks<'_>,grounding:LexicalBanks<'_>,features:&[(FeatureId,i8)],shape:Shape,
            arms:&[Arm],role:Option<&RoleEvidence>)->Option<(Frame,Route)>{
    let normal=select_query(weights,banks,features,shape,arms);
    let lexical=role.filter(|e|e.cue==RoleCue::Grounded&&shape.joins==0&&!shape.negative&&
        !shape.dual&&shape.mentions==2&&!shape.variable);
    let grounded=lexical.and_then(|e|grounding.0?.select(&e.features,grounded_shape()));
    match (normal,grounded){
        (Some((known,_)),Some(transferred)) if &known!=transferred&&
            !matches!((&known,transferred), (Frame::Single(a),Frame::Single(b)) if
                a.predicate==Predicate::Prior&&a.arguments==b.arguments&&!a.negative&&!b.negative&&
                matches!(&b.predicate,Predicate::Literal(name) if role.and_then(|e|e.prior_relation.as_deref())==Some(name.as_str())))=>None,
        (Some((known,joined)),_)=>Some((known,if joined{Route::JoinedFactors}else{Route::Whole})),
        (None,Some(transferred))=>Some((transferred.clone(),Route::GroundedRoles)),
        // The subword view fills a genuinely unresolved relation only. It
        // does not pick sides in an older conflict or disturb a known answer.
        (None,None)=>lexical.and_then(|e|grounding.1?.select_shared_role(&e.subwords))
            .map(|frame|(frame.clone(),Route::GroundedSubwords)),
    }
}
#[derive(Clone,Debug,Serialize,Deserialize)]
struct Active{weights:Weights,revision:String,
    #[serde(default,skip_serializing_if="Option::is_none")]
    factors:Option<Weights>,
    #[serde(default,skip_serializing_if="Option::is_none")]
    signed_factors:Option<Weights>,
    #[serde(default,skip_serializing_if="false_value")]
    dual_factors:bool,
    #[serde(default,skip_serializing_if="Option::is_none")]
    grounding:Option<Weights>,
    #[serde(default,skip_serializing_if="Option::is_none")]
    shared_grounding:Option<Weights>,
}
impl Active{
    fn lexical(&self)->LexicalBanks<'_>{(self.grounding.as_ref(),self.shared_grounding.as_ref())}
    fn banks(&self)->Banks<'_>{(self.factors.as_ref(),self.signed_factors.as_ref(),self.dual_factors)}
}
#[derive(Clone,Copy,Debug,Eq,PartialEq,Serialize,Deserialize)]
enum Phase{IndexFit,Fit,FitFactors,FitGrounding,FitSubwords,FitCheck,CheckFactors,CheckGrounding,CheckSubwords,HeldOut}
#[derive(Clone,Debug,Default,Serialize,Deserialize)]
struct FitIndex{
    whole_graphs:BTreeSet<Vec<(Predicate,bool)>>,
    grounded_relations:BTreeSet<String>,
    relation_surfaces:BTreeSet<Vec<(FeatureId,i8)>>,
}
impl FitIndex{
    fn record(&mut self,row:&Example){
        if row.split!=Split::Fit{return;}
        if let Some(signature)=row.frame.relation_combination(){self.whole_graphs.insert(signature);}
        if let Frame::Single(clause)=&row.frame{
            if clause.arguments==[Slot::Mention(0),Slot::Mention(1)]{
                if let Predicate::Literal(relation)=&clause.predicate{self.grounded_relations.insert(relation.clone());}
            }
        }
        if let Some(role)=row.role.as_ref(){
            self.relation_surfaces.insert(role.features.clone());self.relation_surfaces.insert(legacy_features(&role.features));
            if role.cue==RoleCue::Grounded{
                if let Some(relation)=role.verified_relation.as_ref(){self.grounded_relations.insert(relation.clone());}
            }
        }
    }
}
#[derive(Clone,Debug,Serialize,Deserialize)]
struct Trial{
    weights:Weights,cursor:usize,end:usize,phase:Phase,
    fit_failures:usize,
    // Preserve already fitted weights when migrating an older candidate;
    // new checks and their progress remain durable between exact grants.
    #[serde(default)]
    optimizer:Option<Optimizer>,
    // The pinned trial cohort is self-contained, including its negative
    // evidence about what has already been fitted. Indexing uses the grant.
    #[serde(default,skip_serializing_if="Option::is_none")]
    fit_index:Option<FitIndex>,
    #[serde(default,skip_serializing_if="Option::is_none")]
    after_index:Option<(Phase,usize)>,
    #[serde(default,skip_serializing_if="Option::is_none")]
    earlier_activation:Option<String>,
    held_before:usize,held_after:usize,held_regressions:usize,held_wrong:usize,
    #[serde(default,skip_serializing_if="BTreeSet::is_empty")]
    qualified_graphs:BTreeSet<Frame>,
    #[serde(default)]
    factors:Weights,
    #[serde(default)]
    factored_assessment:Assessment,
    #[serde(default)]
    novel_compositions:usize,
    #[serde(default)]
    signed_factors:Weights,
    #[serde(default)]
    signed_assessment:Assessment,
    #[serde(default)]
    novel_signed_compositions:usize,
    #[serde(default,skip_serializing_if="false_value")]
    fit_signed:bool,
    #[serde(default,skip_serializing_if="BTreeSet::is_empty")]
    qualified_dual_atoms:BTreeSet<Frame>,
    #[serde(default,skip_serializing_if="false_value")]
    fit_dual:bool,
    #[serde(default)]
    novel_dual_compositions:usize,
    #[serde(default)]
    grounding:Weights,
    #[serde(default)]
    grounding_assessment:Assessment,
    #[serde(default)]
    novel_grounded_roles:usize,
    #[serde(default,skip_serializing_if="false_value")]
    fit_grounding:bool,
    #[serde(default)]
    shared_grounding:Weights,
    #[serde(default)]
    shared_grounding_assessment:Assessment,
    #[serde(default)]
    lexical_transfers:usize,
    #[serde(default,skip_serializing_if="false_value")]
    fit_shared_grounding:bool,
}
impl Trial{
    fn restart_assessment(&mut self){
        self.held_before=0;self.held_after=0;self.held_regressions=0;self.held_wrong=0;
        self.qualified_graphs.clear();self.qualified_dual_atoms.clear();
        self.factored_assessment=Assessment::default();self.signed_assessment=Assessment::default();
        self.grounding_assessment=Assessment::default();self.shared_grounding_assessment=Assessment::default();
        self.novel_compositions=0;self.novel_signed_compositions=0;self.novel_dual_compositions=0;
        self.novel_grounded_roles=0;self.lexical_transfers=0;
    }
}

#[derive(Clone,Copy,Debug,Default,Serialize,Deserialize)]
struct Assessment{right:usize,regressions:usize,wrong:usize}
fn correct(row:&Example,outcome:Option<&(Frame,Route)>)->bool{
    outcome.is_some_and(|(frame,route)|frame==&row.frame||
        matches!(route,Route::GroundedRoles|Route::GroundedSubwords)&&
            row.role.as_ref().is_some_and(|role|role.matches_grounded(frame)))
}
impl Assessment{
    fn record(&mut self,expected:&Example,baseline:bool,proposed:Option<&(Frame,Route)>){
        let correct=correct(expected,proposed);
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
        if self.challenged.contains(&prepared.pattern())||self.challenged.contains(&prepared.exact_pattern()){return None;}
        let (frame,route)=decision(&active.weights,active.banks(),active.lexical(),
            &prepared.features,prepared.shape,&prepared.arms,prepared.role.as_ref())?;
        let atoms=prepared.realize(&frame)?;
        let atom_count=atoms.len();let argument_arities=atoms.iter().map(|atom|atom.arguments.len()).collect::<Vec<_>>();
        let scoped_negation=atom_count>1&&atoms.iter().any(|atom|atom.negative);
        Some(json!({"act":"query","atoms":atoms,"composition":PROFILE,
            "contextModel":{"revision":active.revision,"priorSource":prepared.prior_source,
                "joinedAtoms":atom_count,"argumentArities":argument_arities,"factorizedComposition":route==Route::JoinedFactors,
                "groundedRoleTransfer":matches!(route,Route::GroundedRoles|Route::GroundedSubwords),
                "groundedLexicalTransfer":route==Route::GroundedSubwords,
                "coordinatedNegation":scoped_negation,"twoAnswerRoles":prepared.shape.dual,
                "readOnly":true,"heldOutQualified":true,"independentGeneralizationQualified":false}}))
    }
    fn receipt(&self,state:&str,work:u64)->Value{
        json!({"state":state,"workThisGrant":work,"readOnly":true,"activeRevision":self.active.as_ref().map(|m|&m.revision),
            "candidateRevision":Value::Null,"independentGeneralizationQualified":false})
    }
    fn start_trial(&mut self){
        if self.pending.is_some()||self.held_frames.is_empty()||self.trained_through==self.observations.len(){return;}
        self.pending=Some(Trial{weights:self.active.as_ref().map(|m|m.weights.clone()).unwrap_or_default(),
            cursor:0,end:self.observations.len(),phase:Phase::IndexFit,fit_failures:0,optimizer:Some(Optimizer::default()),
            fit_index:Some(FitIndex::default()),after_index:None,earlier_activation:None,
            held_before:0,held_after:0,held_regressions:0,held_wrong:0,qualified_graphs:BTreeSet::new(),
            factors:self.active.as_ref().and_then(|m|m.factors.clone()).unwrap_or_default(),
            factored_assessment:Assessment::default(),novel_compositions:0,
            signed_factors:self.active.as_ref().and_then(|m|m.signed_factors.clone()).unwrap_or_default(),
            signed_assessment:Assessment::default(),novel_signed_compositions:0,
            fit_signed:self.observations.iter().any(|row|row.split==Split::HeldOut&&!positive_graph(&row.shape.edge_negation)),
            qualified_dual_atoms:BTreeSet::new(),
            fit_dual:self.observations.iter().any(|row|row.split==Split::HeldOut&&row.shape.dual&&row.shape.joins>0),
            novel_dual_compositions:0,
            grounding:self.active.as_ref().and_then(|m|m.grounding.clone()).unwrap_or_default(),
            grounding_assessment:Assessment::default(),novel_grounded_roles:0,
            fit_grounding:self.observations.iter().any(|row|row.split==Split::HeldOut&&
                row.role.as_ref().is_some_and(|role|role.cue==RoleCue::Grounded)),
            shared_grounding:self.active.as_ref().and_then(|m|m.shared_grounding.clone()).unwrap_or_default(),
            shared_grounding_assessment:Assessment::default(),lexical_transfers:0,
            fit_shared_grounding:self.observations.iter().any(|row|row.split==Split::HeldOut&&
                row.role.as_ref().is_some_and(|role|role.cue==RoleCue::Grounded&&!role.subwords.is_empty()))});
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
        if self.admitted.contains(&evidence){
            self.start_trial();
            return Ok(self.receipt(if self.pending.is_some(){"training"}else{"no-change"},0));
        }
        let prepared=prepare(utterance,context).ok_or("E_CONTEXT_EVIDENCE: cannot ground this question surface")?;
        let atoms:Vec<Atom>=serde_json::from_value(verified["atoms"].clone()).map_err(|e|format!("E_CONTEXT_EVIDENCE: {e}"))?;
        for atom in &atoms{atom.validate(false)?;}
        let frame=prepared.recipe(&atoms)
            .ok_or("E_CONTEXT_EVIDENCE: require an exact query or connected semantic graph with unambiguous roles and scoped polarity")?;
        let legacy_pattern=prepared.pattern();let pattern=prepared.exact_pattern();
        let role=prepared.role.filter(|e|e.matches(&frame)).map(|mut evidence|{
            evidence.verified_relation=atoms.first().map(|atom|atom.predicate.clone());evidence
        });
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
        let reserve_composition=last.is_none()&&frame.is_graph()&&frame.clauses().iter().enumerate().all(|(i,edge)|
            self.observations.iter().any(|known|known.split==Split::Fit&&!self.challenged.contains(&known.pattern)&&
                known.shape.negative==edge.negative&&known.shape.dual==(prepared.shape.dual&&i==0)&&
                matches!(&known.frame,Frame::Single(clause) if clause.predicate==edge.predicate)));
        let reserve_grounded=role.as_ref().filter(|e|e.cue==RoleCue::Grounded).is_some_and(|goal|
            last.is_none()&&self.observations.iter().any(|known|known.split==Split::Fit&&
                !self.challenged.contains(&known.pattern)&&known.role.as_ref().is_some_and(|row|
                    row.cue!=RoleCue::Grounded&&row.verified_relation==goal.verified_relation)));
        let split=group.first().copied().unwrap_or_else(||
            if reserve_composition||reserve_grounded||self.fit_frames.contains(&frame)&&last==Some(Split::Fit){
                Split::HeldOut
            }else{Split::Fit});
        if let Some(previous)=self.patterns.get(&pattern).or_else(||self.patterns.get(&legacy_pattern)){
            if previous!=&frame{
                if self.patterns.get(&legacy_pattern).is_some_and(|prior|prior!=&frame){self.challenged.insert(legacy_pattern.clone());}self.challenged.insert(pattern);
                // A genuine conflict invalidates the candidate, not other
                // independently authored rows that have not been processed.
                self.pending=None;
                for id in authored{self.provenance.insert(id,split);}
                if let Some(prior)=prepared.prior_source{self.consulted_context.insert(prior);}
                self.admitted.insert(evidence);
                self.start_trial();
                let mut receipt=self.receipt(if self.pending.is_some(){"training"}else{"no-change"},0);
                receipt["reason"]=json!("conflicting-role-evidence");
                return Ok(receipt);
            }
            // Entity renaming or repeated examples cannot count as transfer.
            self.start_trial();
            return Ok(self.receipt(if self.pending.is_some(){"training"}else{"no-change"},0));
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
            pattern,frame,split,arms:prepared.arms,role});
        self.start_trial();
        let mut receipt=self.receipt(if self.pending.is_some(){"training"}else{"awaiting-independent-evidence"},0);
        receipt["reservedForAssessment"]=json!(split==Split::HeldOut);
        receipt["evidenceAccepted"]=json!(true);
        Ok(receipt)
    }
    pub(super) fn advance(&mut self,work:u64,cancel:&AtomicBool)->Result<Value,String>{
        // Also recover queued examples left behind by a legacy caller.
        self.start_trial();
        let Some(mut trial)=self.pending.take()else{return Ok(self.receipt("no-change",0));};
        if trial.end==0||trial.end>self.observations.len()||trial.cursor>=trial.end{
            return Err("E_CONTEXT_STATE: invalid native frame cursor".into());
        }
        let mut optimizer=if let Some(current)=trial.optimizer.take(){current}else{
            if trial.phase!=Phase::HeldOut{
                // The old schedule cannot attest the new role-bank losses.
                // Keep all fitted parameters, but measure them on the new
                // ordered passes before held-out assessment.
                trial.phase=Phase::Fit;trial.cursor=0;trial.fit_failures=0;
            }
            Optimizer::default()
        };
        if trial.fit_index.is_none(){
            if trial.phase==Phase::IndexFit{return Err("E_CONTEXT_STATE: missing native evidence index".into());}
            if trial.phase==Phase::HeldOut{
                // Legacy checks may have read the live corpus. Retain the
                // fitted weights but restart only that unpinned assessment.
                trial.restart_assessment();
                trial.cursor=0;
            }
            trial.after_index=Some((trial.phase,trial.cursor));
            trial.phase=Phase::IndexFit;trial.cursor=0;
            trial.fit_index=Some(FitIndex::default());
        }
        let mut used=0;
        while used<work&&!cancel.load(Ordering::Acquire){
            let row=&self.observations[trial.cursor];
            if trial.phase==Phase::IndexFit{
                // A challenged observation may have fit an earlier serving
                // revision. It cannot provide fresh transfer by omission.
                trial.fit_index.as_mut().ok_or("E_CONTEXT_STATE: missing native evidence index")?.record(row);
            }else if !self.challenged.contains(&row.pattern){
                match trial.phase{
                    Phase::Fit if row.split==Split::Fit=>trial.weights.train(row),
                    Phase::FitCheck if row.split==Split::Fit=>
                        optimizer.whole.check(&trial.weights,&row.frame,&row.features,row.shape,false),
                    Phase::FitFactors|Phase::CheckFactors if row.split==Split::Fit&&is_factor_example(row)=>{
                        let positive=!row.shape.negative&&(!row.shape.dual||trial.fit_dual||
                            self.active.as_ref().is_some_and(|active|active.dual_factors));
                        let bank=if positive{Some((&mut trial.factors,&mut optimizer.positive))}
                            else if row.shape.negative&&trial.fit_signed{Some((&mut trial.signed_factors,&mut optimizer.signed))}
                            else{None};
                        if let Some((weights,progress))=bank{
                            if !progress.done{
                                if trial.phase==Phase::FitFactors{weights.train(row);}
                                else{progress.check(weights,&row.frame,&row.features,row.shape,false);}
                            }
                        }
                    },
                    Phase::FitGrounding if row.split==Split::Fit=>trial.grounding.train_role(row,false),
                    Phase::FitSubwords if row.split==Split::Fit=>trial.shared_grounding.train_role(row,true),
                    Phase::CheckGrounding|Phase::CheckSubwords if row.split==Split::Fit=>{
                        let shared=trial.phase==Phase::CheckSubwords;
                        if let Some((frame,features))=role_fit_case(row,shared){
                            let (weights,progress)=if shared{
                                (&trial.shared_grounding,&mut optimizer.subwords)
                            }else{(&trial.grounding,&mut optimizer.grounding)};
                            progress.check(weights,&frame,features,grounded_shape(),shared);
                        }
                    },
                    Phase::HeldOut if row.split==Split::HeldOut=>{
                        let fit=trial.fit_index.as_ref().ok_or("E_CONTEXT_STATE: missing native evidence index")?;
                        let baseline=self.active.as_ref().and_then(|active|
                            decision(&active.weights,active.banks(),active.lexical(),
                                &row.features,row.shape,&row.arms,row.role.as_ref()));
                        let before=correct(row,baseline.as_ref());
                        let direct=trial.weights.select(&row.features,row.shape);
                        if direct==Some(&row.frame){
                            if row.frame.is_graph(){trial.qualified_graphs.insert(row.frame.clone());}
                            else if row.frame.is_dual(){trial.qualified_dual_atoms.insert(row.frame.clone());}
                        }
                        let prior_banks=self.active.as_ref().map(Active::banks).unwrap_or((None,None,false));
                        let prior_grounding=self.active.as_ref().map(Active::lexical).unwrap_or((None,None));
                        let proposed_dual=prior_banks.2||trial.fit_dual;
                        let preserved=decision(&trial.weights,prior_banks,prior_grounding,
                            &row.features,row.shape,&row.arms,row.role.as_ref());
                        let after=correct(row,preserved.as_ref());
                        trial.held_before+=before as usize;
                        trial.held_after+=after as usize;
                        trial.held_regressions+=(before&&!after) as usize;
                        trial.held_wrong+=(preserved.is_some()&&!after) as usize;
                        let factored=decision(&trial.weights,(Some(&trial.factors),prior_banks.1,proposed_dual),
                            prior_grounding,&row.features,row.shape,&row.arms,row.role.as_ref());
                        trial.factored_assessment.record(row,before,factored.as_ref());
                        let signed_graph=!positive_graph(&row.shape.edge_negation);
                        let signed=if signed_graph&&trial.fit_signed{
                            decision(&trial.weights,(Some(&trial.factors),Some(&trial.signed_factors),proposed_dual),
                                prior_grounding,&row.features,row.shape,&row.arms,row.role.as_ref())
                        }else{factored.clone()};
                        trial.signed_assessment.record(row,before,signed.as_ref());
                        // Check transfers with the same already-active graph
                        // banks. Do not mix in an unassessed combination of
                        // updated graph and updated lexical projections.
                        let grounded=if trial.fit_grounding&&row.role.as_ref().is_some_and(|e|e.cue==RoleCue::Grounded){
                            decision(&trial.weights,prior_banks,(Some(&trial.grounding),prior_grounding.1),
                                &row.features,row.shape,&row.arms,row.role.as_ref())
                        }else{preserved.clone()};
                        trial.grounding_assessment.record(row,before,grounded.as_ref());
                        if grounded.as_ref().is_some_and(|(_,route)|*route==Route::GroundedRoles)&&correct(row,grounded.as_ref()){
                            if let Some(relation)=row.role.as_ref().and_then(|e|e.verified_relation.as_ref()){
                                if !fit.grounded_relations.contains(relation){trial.novel_grounded_roles+=1;}
                            }
                        }
                        let shared=if trial.fit_shared_grounding&&row.role.as_ref().is_some_and(|role|
                            role.cue==RoleCue::Grounded&&!role.subwords.is_empty()){
                            decision(&trial.weights,prior_banks,(prior_grounding.0,Some(&trial.shared_grounding)),
                                &row.features,row.shape,&row.arms,row.role.as_ref())
                        }else{preserved.clone()};
                        trial.shared_grounding_assessment.record(row,before,shared.as_ref());
                        if shared.as_ref().is_some_and(|(_,route)|*route==Route::GroundedSubwords)&&
                            correct(row,shared.as_ref())&&row.role.as_ref().is_some_and(|held|
                                !fit.relation_surfaces.contains(&held.features)&&!fit.relation_surfaces.contains(&legacy_features(&held.features))){
                            // A new name or argument layout is not evidence
                            // of lexical transfer if the verb form was fitted.
                            trial.lexical_transfers+=1;
                        }
                        let unseen=row.frame.relation_combination().is_some_and(|signature|
                            !fit.whole_graphs.contains(&signature));
                        if unseen{
                            // A reordered or respelled fitted conjunction is
                            // not evidence of composing a new signed graph.
                            if factored.as_ref().is_some_and(|(frame,route)|*route==Route::JoinedFactors&&frame==&row.frame){
                                trial.novel_compositions+=1;
                                if row.shape.dual{trial.novel_dual_compositions+=1;}
                            }
                            if signed_graph&&signed.as_ref().is_some_and(|(frame,route)|*route==Route::JoinedFactors&&frame==&row.frame){
                                trial.novel_signed_compositions+=1;
                            }
                        }
                    },
                    _=>{},
                }
            }
            used+=1;trial.cursor+=1;
            if trial.cursor<trial.end{continue;}
            trial.cursor=0;
            match trial.phase{
                Phase::IndexFit=>{
                    let (phase,cursor)=trial.after_index.take().unwrap_or((Phase::Fit,0));
                    if phase==Phase::IndexFit||cursor>=trial.end{
                        return Err("E_CONTEXT_STATE: invalid native evidence continuation".into());
                    }
                    trial.phase=phase;trial.cursor=cursor;
                },
                Phase::Fit=>trial.phase=Phase::FitCheck,
                Phase::FitCheck=>{
                    if let Some(loss)=optimizer.whole.settle(&mut trial.weights){
                        trial.fit_failures=loss.failures;
                        if loss.failures>0{return self.finish_trial(trial,used,&optimizer);}
                        trial.phase=Phase::FitFactors;
                    }else{trial.phase=Phase::Fit;}
                },
                Phase::FitFactors=>trial.phase=Phase::CheckFactors,
                Phase::CheckFactors=>{
                    let positive=optimizer.positive.settle(&mut trial.factors).is_some();
                    let signed=optimizer.signed.settle(&mut trial.signed_factors).is_some();
                    trial.phase=if !positive||!signed{Phase::FitFactors}
                        else if trial.fit_grounding{Phase::FitGrounding}
                        else if trial.fit_shared_grounding{Phase::FitSubwords}else{Phase::HeldOut};
                },
                Phase::FitGrounding=>trial.phase=Phase::CheckGrounding,
                Phase::CheckGrounding=>{
                    trial.phase=if optimizer.grounding.settle(&mut trial.grounding).is_none(){Phase::FitGrounding}
                        else if trial.fit_shared_grounding{Phase::FitSubwords}else{Phase::HeldOut};
                },
                Phase::FitSubwords=>trial.phase=Phase::CheckSubwords,
                Phase::CheckSubwords=>{
                    trial.phase=if optimizer.subwords.settle(&mut trial.shared_grounding).is_some(){Phase::HeldOut}
                        else{Phase::FitSubwords};
                },
                Phase::HeldOut=>return self.finish_trial(trial,used,&optimizer),
            }
        }
        trial.optimizer=Some(optimizer);
        self.pending=Some(trial);
        let mut receipt=self.receipt("training",used);
        receipt["interrupted"]=json!(cancel.load(Ordering::Acquire));
        Ok(receipt)
    }
    fn finish_trial(&mut self,trial:Trial,used:u64,optimizer:&Optimizer)->Result<Value,String>{
        self.trained_through=trial.end;
        // Improvement on a separate single question must never
        // activate an unqualified whole-graph class next to it.
        let graphs_qualified=trial.weights.rows.iter().all(|row|
            !row.frame.is_graph()||trial.qualified_graphs.contains(&row.frame));
        let dual_atoms_qualified=trial.weights.rows.iter().all(|row|
            row.frame.is_graph()||!row.frame.is_dual()||trial.qualified_dual_atoms.contains(&row.frame));
        let can_promote=trial.phase==Phase::HeldOut&&graphs_qualified&&dual_atoms_qualified;
        let had_dual_factors=self.active.as_ref().is_some_and(|active|active.dual_factors);
        let can_promote_factors=can_promote&&(!trial.fit_dual||had_dual_factors||trial.novel_dual_compositions>0);
        let positive_qualified=can_promote_factors&&trial.novel_compositions>0&&
            trial.factored_assessment.improves(trial.held_before)&&trial.factored_assessment.right>trial.held_after;
        let signed_qualified=can_promote_factors&&trial.fit_signed&&trial.novel_signed_compositions>0&&
            trial.signed_assessment.improves(trial.held_before)&&trial.signed_assessment.right>
                (if positive_qualified{trial.factored_assessment.right}else{trial.held_after});
        let best_graph_score=if signed_qualified{trial.signed_assessment.right}
            else if positive_qualified{trial.factored_assessment.right}else{trial.held_after};
        let exact_role_qualified=can_promote&&trial.fit_grounding&&trial.novel_grounded_roles>0&&
            trial.grounding_assessment.improves(trial.held_before)&&
            trial.grounding_assessment.right>best_graph_score;
        let best_established=if exact_role_qualified{trial.grounding_assessment.right}else{best_graph_score};
        let shared_qualified=can_promote&&trial.fit_shared_grounding&&trial.lexical_transfers>0&&
            trial.shared_grounding_assessment.improves(trial.held_before)&&
            trial.shared_grounding_assessment.right>=best_established;
        let grounded_qualified=exact_role_qualified&&!shared_qualified;
        let learned_role_published=grounded_qualified||shared_qualified;
        let signed_published=signed_qualified&&!learned_role_published;
        let factored_qualified=(positive_qualified||signed_qualified)&&!learned_role_published;
        let qualified=learned_role_published||factored_qualified||(can_promote&&trial.held_regressions==0&&trial.held_wrong==0&&
            trial.held_after>trial.held_before);
        let factors=if factored_qualified{Some(trial.factors)}else{
            self.active.as_ref().and_then(|active|active.factors.clone())
        };
        let signed_factors=if signed_published{Some(trial.signed_factors)}else{
            self.active.as_ref().and_then(|active|active.signed_factors.clone())
        };
        let newly_dual=factored_qualified&&!had_dual_factors&&trial.fit_dual&&trial.novel_dual_compositions>0;
        let dual_factors=had_dual_factors||newly_dual;
        let grounding=if grounded_qualified{Some(trial.grounding)}else{
            self.active.as_ref().and_then(|active|active.grounding.clone())
        };
        let shared_grounding=if shared_qualified{Some(trial.shared_grounding)}else{
            self.active.as_ref().and_then(|active|active.shared_grounding.clone())
        };
        let revision=if let Some(shared)=shared_grounding.as_ref(){
            digest("control.context-frame.factor-weights/5",&json!({"whole":trial.weights,"factors":factors,
                "signed":signed_factors,"twoAnswerRoles":dual_factors,"relationOnly":grounding,"subwords":shared}))?
        }else if let Some(role_weights)=grounding.as_ref(){
            digest("control.context-frame.factor-weights/4",&json!({"whole":trial.weights,"factors":factors,
                "signed":signed_factors,"twoAnswerRoles":dual_factors,"relationOnly":role_weights}))?
        }else if dual_factors{
            digest("control.context-frame.factor-weights/3",&json!({"whole":trial.weights,"factors":factors,
                "signed":signed_factors,"twoAnswerRoles":true}))?
        }else if let Some(signed)=signed_factors.as_ref(){
            digest("control.context-frame.factor-weights/2",&json!({"whole":trial.weights,"factors":factors,"signed":signed}))?
        }else if let Some(factors)=factors.as_ref(){
            digest("control.context-frame.factor-weights/1",&json!({"whole":trial.weights,"factors":factors}))?
        }else{
            digest("control.context-frame.weights/1",&serde_json::to_value(&trial.weights).map_err(|e|e.to_string())?)?
        };
        if qualified{
            self.previous=self.active.replace(Active{weights:trial.weights,revision:revision.clone(),
                factors,signed_factors,dual_factors,grounding,shared_grounding});
            self.rollback_ready=true;
        }
        let mut result=self.receipt(if qualified{"activated"}else{"retained-prior"},used);
        result["candidateRevision"]=json!(&revision);
        result["fitFailures"]=json!(trial.fit_failures);
        result["heldOutBefore"]=json!(trial.held_before);
        let assessed=if shared_qualified{trial.shared_grounding_assessment}
            else if grounded_qualified{trial.grounding_assessment}
            else if signed_published{trial.signed_assessment}
            else if factored_qualified{trial.factored_assessment}
            else{Assessment{right:trial.held_after,regressions:trial.held_regressions,wrong:trial.held_wrong}};
        result["heldOutAfter"]=json!(assessed.right);
        result["heldOutRegressions"]=json!(assessed.regressions);
        result["heldOutWrong"]=json!(assessed.wrong);
        result["novelSignedComposedHeldOut"]=json!(trial.novel_signed_compositions);
        result["signedCompositionActivated"]=json!(signed_published);
        result["novelGroundedRoleHeldOut"]=json!(trial.novel_grounded_roles);
        result["groundedRoleTransferActivated"]=json!(learned_role_published);
        result["newVerbFormsGroundedHeldOut"]=json!(trial.lexical_transfers);
        result["groundedLexicalTransferActivated"]=json!(shared_qualified);
        result["novelDualComposedHeldOut"]=json!(trial.novel_dual_compositions);
        result["twoRoleCompositionActivated"]=json!(newly_dual);
        result["allDualAtomicFramesQualified"]=json!(dual_atoms_qualified);
        result["novelComposedHeldOut"]=json!(trial.novel_compositions);
        result["factorizedPathActivated"]=json!(factored_qualified);
        result["completeJoinedFramesQualified"]=json!(trial.qualified_graphs.len());
        result["allJoinedFramesQualified"]=json!(graphs_qualified);
        result["fitEvidencePinnedThrough"]=json!(trial.end);
        result["fitFailuresByNativeView"]=json!({
            "whole":optimizer.whole.done.then_some(optimizer.whole.measured.failures),
            "positive":optimizer.positive.done.then_some(optimizer.positive.measured.failures),
            "signed":(trial.fit_signed&&optimizer.signed.done).then_some(optimizer.signed.measured.failures),
            "groundedRoles":optimizer.grounding.done.then_some(optimizer.grounding.measured.failures),
            "groundedSubwords":optimizer.subwords.done.then_some(optimizer.subwords.measured.failures)});
        let activation=if qualified{Some(revision)}else{trial.earlier_activation};
        if let Some(revision)=activation.as_ref(){result["activatedRevisionDuringDrain"]=json!(revision);}
        // New owner-approved examples may arrive while computation is
        // suspended. The just-finished candidate was measured only on its
        // pinned prefix. Drain the new evidence in a separate durable trial
        // rather than requiring another teaching command.
        self.start_trial();
        if let Some(followup)=self.pending.as_mut(){
            followup.earlier_activation=activation;
            result["completedCandidateState"]=result["state"].clone();
            result["state"]=json!("training");
            result["queuedEvidenceContinues"]=json!(true);
        }
        Ok(result)
    }
}

#[cfg(test)]
mod dynamic_arity_tests{
    use super::*;
    fn context(id:&str,left:&str,right:&str,object:&str)->Value{
        json!({"scope":"arity-native","language":"en","source":format!("utterance:prior/{id}"),"evidenceSource":format!("utterance:example/{id}"),
            "focus":[{"predicate":"compare_against","arguments":[left,right,object],"negative":false}],
            "labels":{(left):left,(right):right,(object):object}})
    }
    fn meaning(left:&str,right:&str)->Value{json!({"act":"query","atoms":[{"predicate":"compare_against","arguments":[left,right,{"var":"criterion"}],"negative":false}]})}
    #[test]
    fn native_context_frames_learn_and_rebind_original_nonbinary_semantic_roles(){
        let a=context("fit","control","nexus","specification");let b=context("held","files","noworld","requirements");
        let text_a="What does control compare nexus against?";let text_b="What does files compare noworld against exactly?";
        let prepared=prepare(text_a,&a).unwrap();
        let wanted:Vec<Atom>=serde_json::from_value(meaning("control","nexus")["atoms"].clone()).unwrap();
        let recipe=prepared.recipe(&wanted).unwrap();
        assert_eq!(recipe.clauses()[0].arguments.len(),3);
        assert!(same_query(&wanted,&prepared.realize(&recipe).unwrap()));
        let carry=prepare("What does control compare against?",&a).unwrap();
        let wanted_carry=vec![Atom{predicate:"compare_against".into(),arguments:vec![json!("control"),json!({"var":"target"}),json!("specification")],negative:false}];
        let carry_recipe=carry.recipe(&wanted_carry).unwrap();
        assert_eq!(carry_recipe.clauses()[0].arguments[2],Slot::Prior(2));
        assert!(same_query(&wanted_carry,&carry.realize(&carry_recipe).unwrap()));
        let mut learner=ContextModel::default();learner.learn(text_a,&a,&meaning("control","nexus"),"approval:fit").unwrap();
        learner.learn(text_b,&b,&meaning("files","noworld"),"approval:held").unwrap();
        for _ in 0..100{if learner.pending.is_none(){break;}learner.advance(4096,&AtomicBool::new(false)).unwrap();}
        assert!(learner.active.is_some(),"independent nonbinary frame did not qualify");
        let unseen=context("unseen","nexus","files","roadmap");
        let result=learner.infer("What does nexus compare files against?",&unseen).unwrap();
        let actual:Vec<Atom>=serde_json::from_value(result["atoms"].clone()).unwrap();
        let expected:Vec<Atom>=serde_json::from_value(meaning("nexus","files")["atoms"].clone()).unwrap();
        assert!(same_query(&expected,&actual));assert_eq!(result["contextModel"]["readOnly"],true);
        assert_eq!(actual[0].arguments.len(),3);
    }
}

#[cfg(test)]
mod expandable_feature_tests{
    use super::*;
    #[test]
    fn native_sparse_feature_space_keeps_distinct_roles_beyond_legacy_hash_buckets(){
        let words=(0..400).map(|i|format!("independent{i}")).collect::<Vec<_>>();
        let observed=features(&words,grounded_shape());
        assert!(observed.iter().filter(|(id,_)|*id>=WIDTH as u64).count()>WIDTH);
        assert!(observed.iter().all(|(id,_)|*id<1u64<<53));
        let a=Frame::Single(Clause{predicate:Predicate::Literal("first".into()),arguments:vec![Slot::Mention(0),Slot::Mention(1)],negative:false});
        let b=Frame::Single(Clause{predicate:Predicate::Literal("second".into()),arguments:vec![Slot::Mention(0),Slot::Mention(1)],negative:false});
        // Construct two distinct evidence bundles colliding in every legacy
        // bucket. Expanded identities preserve the separate observed roles.
        let mask=vec![(0,1),(1,1),(2,1),(3,1)];
        let mut a_features=mask.clone();let mut b_features=mask.clone();
        a_features.extend((0..8).map(|i|(sparse_feature_id(80,&[i]),1)));
        b_features.extend((0..8).map(|i|(sparse_feature_id(81,&[i]),1)));
        let mut weights=Weights::default();
        for _ in 0..8{weights.train_row(&a,&a_features,grounded_shape(),false);weights.train_row(&b,&b_features,grounded_shape(),false);}
        assert_eq!(weights.select(&a_features,grounded_shape()),Some(&a));
        assert_eq!(weights.select(&b_features,grounded_shape()),Some(&b));
        assert!(weights.rows.iter().all(|row|!row.expanded.is_empty()));
        let serialized=serde_json::to_value(&weights).unwrap();let restored:Weights=serde_json::from_value(serialized).unwrap();
        assert_eq!(restored.select(&a_features,grounded_shape()),Some(&a));
        assert_eq!(restored.select(&b_features,grounded_shape()),Some(&b));
        // A legacy active weight row has no new coordinates and continues to
        // score its old projection unchanged.
        let mut legacy_row=vec![0i16;WIDTH];for (id,_) in &mask{legacy_row[*id as usize]=2;}
        let legacy:Weights=serde_json::from_value(json!({"rows":[{"frame":a,"values":legacy_row}]})).unwrap();
        assert_eq!(legacy.select(&a_features,grounded_shape()),legacy.select(&mask,grounded_shape()));
    }
}
