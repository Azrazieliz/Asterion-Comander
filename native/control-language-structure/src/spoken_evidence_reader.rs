//! Learn an extractive reader from original human questions + separately
//! annotated human reply spans. Runtime receives only question and candidate
//! passages, never source domain/ontology/label. Every output is sliced from
//! an exact source byte range; no generated answers or outside knowledge.
use serde::{Deserialize,Serialize};use serde_json::{json,Value};use std::collections::BTreeSet;use sha2::{Sha256,Digest};
const N:usize=65536;const WIDTH:usize=16;
fn hash(d:&[u8])->u32{let mut h=2166136261u32;for &b in d{h=(h^(b as u32)).wrapping_mul(16777619);}h}
fn f(k:u32,a:u32,b:u32)->u16{(k.wrapping_mul(2654435761)^a.rotate_left(11)^b.wrapping_mul(1597334677))as u16}
#[derive(Clone)]struct Token{s:usize,e:usize,w:u32,shape:u32,tail:u32}
fn tokens(s:&str)->Vec<Token>{let mut spans=vec![];let mut start=None;for(i,ch)in s.char_indices(){let word=ch.is_alphanumeric()||matches!(ch,'\''|'’');if word{if start.is_none(){start=Some(i);}}else{if let Some(a)=start.take(){spans.push((a,i));}if !ch.is_whitespace(){spans.push((i,i+ch.len_utf8()));}}}if let Some(a)=start{spans.push((a,s.len()));}spans.into_iter().map(|(a,b)|{let raw=&s[a..b];let w=raw.to_lowercase();let shape=if raw.chars().all(char::is_numeric){1}else if raw.chars().all(char::is_uppercase){2}else if raw.chars().next().is_some_and(char::is_uppercase){3}else if raw.chars().all(char::is_alphabetic){4}else if raw.chars().all(|c|!c.is_alphanumeric()){5}else{6};let tail=w.chars().rev().take(3).collect::<String>();Token{s:a,e:b,w:hash(w.as_bytes()),shape,tail:hash(tail.as_bytes())}}).collect()}
#[derive(Clone)]struct Passage{t:Vec<Token>,features:Vec<Vec<u16>>}
fn encode(q:&[Token],source:&str)->Option<Passage>{let t=tokens(source);if t.is_empty()||t.len()>90||q.is_empty()||q.len()>90{return None;}let qwords=q.iter().filter(|v|v.shape!=5).map(|v|v.w).collect::<BTreeSet<_>>();let mut features=vec![];
 for(i,tok)in t.iter().enumerate(){let prev=i.checked_sub(1).and_then(|j|t.get(j));let next=t.get(i+1);let pw=prev.map_or(0,|t|t.w);let nw=next.map_or(0,|t|t.w);let ps=prev.map_or(0,|t|t.shape);let ns=next.map_or(0,|t|t.shape);let mut fs=vec![f(1,0,0),f(2,tok.w,0),f(3,tok.shape,0),f(4,pw,0),f(5,nw,0),f(6,ps,tok.shape),f(7,tok.shape,ns),f(8,pw,tok.shape),f(9,tok.shape,nw),f(10,tok.tail,0),f(11,(i==0)as u32,(i+1==t.len())as u32),f(12,(i*4/t.len())as u32,0),f(13,tok.shape,qwords.contains(&tok.w)as u32)];
  for &qw in qwords.iter().take(40){fs.push(f(14,qw,tok.shape));fs.push(f(15,qw,tok.w));fs.push(f(16,qw,pw));fs.push(f(17,qw,nw));}
  fs.sort_unstable();fs.dedup();features.push(fs);
 }Some(Passage{t,features})}
#[derive(Clone,Deserialize,Serialize)]pub struct SourcePassage{pub source_id:String,pub text:String}
#[derive(Clone,Deserialize)]pub struct SourceCase{pub episode:String,pub domain:String,pub question:String,pub question_turn:usize,pub actual:SourcePassage,pub alternative:SourcePassage,pub gold_bytes:(usize,usize)}
#[derive(Clone,Copy,Debug,Eq,PartialEq)]struct Span{p:usize,a:usize,b:usize}
struct Case{pub p:Vec<Passage>,gold:Span}
fn encode_case(r:&SourceCase)->Option<Case>{let q=tokens(&r.question);let a=encode(&q,&r.actual.text)?;let b=encode(&q,&r.alternative.text)?;let first=a.t.iter().position(|t|t.s==r.gold_bytes.0)?;let last=a.t.iter().position(|t|t.e==r.gold_bytes.1)?;if last<first||last-first+1>WIDTH{return None;}let alt_first=Sha256::digest(format!("{}:{}",r.episode,r.question_turn))[0]&1==0;Some(Case{p:if alt_first{vec![b,a]}else{vec![a,b]},gold:Span{p:alt_first as usize,a:first,b:last}})}
#[derive(Clone,Copy,Default)]struct Weight{v:i32,total:i64,last:u32}
impl Weight{fn add(&mut self,delta:i32,step:u32){self.total+=(step-self.last)as i64*self.v as i64;self.last=step;self.v+=delta;}fn averaged(self,step:u32)->i16{((self.total+(step+1-self.last)as i64*self.v as i64)*64/(step as i64+1)).clamp(-32767,32767)as i16}}
#[derive(Serialize,Deserialize)]pub struct Model{pub schema:String,pub weights:Vec<[i16;3]>,pub lengths:Vec<i16>,pub answer_minimum:i32,pub source:Value,pub revision:String}
fn rank<T:Fn(usize,usize)->i32>(passages:&[Passage],w:T,lengths:&[i32])->(Option<Span>,i32,i32){let mut best:(Option<Span>,i32)=(None,0);let mut second=i32::MIN;
 for(pi,p)in passages.iter().enumerate(){let mut scores=Vec::<[i32;3]>::with_capacity(p.t.len());for fs in &p.features{let mut s=[0;3];for &id in fs{for(z,v)in s.iter_mut().enumerate(){*v+=w(id as usize,z);}}scores.push(s);}
  for a in 0..p.t.len(){let mut inside=0;for b in a..(a+WIDTH).min(p.t.len()){inside+=scores[b][1];let score=scores[a][0]+inside+scores[b][2]+lengths[b-a+1];let span=Some(Span{p:pi,a,b});if score>best.1{second=best.1.max(second);best=(span,score);}else if score>second{second=score;}}}
 }(best.0,best.1,best.1.saturating_sub(second.max(0)))}
fn update(w:&mut[[Weight;3]],l:&mut[Weight],p:&[Passage],s:Span,d:i32,t:u32){let row=&p[s.p].features;for &id in &row[s.a]{w[id as usize][0].add(d,t);}for fs in &row[s.a..=s.b]{for &id in fs{w[id as usize][1].add(d,t);}}for &id in &row[s.b]{w[id as usize][2].add(d,t);}l[s.b-s.a+1].add(d,t);}
fn native_rank(m:&Model,p:&[Passage])->(Option<Span>,i32,i32){rank(p,|id,k|m.weights[id][k]as i32,&m.lengths.iter().map(|v|*v as i32).collect::<Vec<_>>())}
fn stats(m:&Model,rows:&[(&SourceCase,Case)],gate:i32)->Value{let mut source=0;let mut exact=0;let mut admitted=0;let mut ace=0;let mut f1=0.;let mut robust=0;let mut blanks=0;let mut witnesses=vec![];
 for (r,c)in rows{let distractor=&c.p[1-c.gold.p];let(v,_,z)=native_rank(m,std::slice::from_ref(distractor));blanks+=1;if v.is_none()||z<gate{robust+=1;}
 let(s,_,gap)=native_rank(m,&c.p);let Some(s)=s else{continue;};let eq=s==c.gold;source+=(s.p==c.gold.p)as usize;exact+=eq as usize;
  if s.p==c.gold.p{let common=(s.b.min(c.gold.b)+1).saturating_sub(s.a.max(c.gold.a));f1+=2.*common as f64/((s.b-s.a+1)+(c.gold.b-c.gold.a+1))as f64;}
  if gap>=gate{admitted+=1;ace+=eq as usize;if witnesses.len()<8{witnesses.push(json!({"episode":r.episode,"questionTurn":r.question_turn,"originalGoldSpan":r.gold_bytes,"correctSource":s.p==c.gold.p,"exactOriginalSpan":eq}));}}
 }json!({"originalLinkedPairs":rows.len(),"correctSourceOutOfTwo":source,"exactSourceAndSpan":exact,"tokenF1IncludingWrongSources":if rows.is_empty(){0.}else{f1/rows.len()as f64},"accepted":admitted,"exactAmongAccepted":ace,"originalAnswerRemovedTrials":blanks,"abstentionsWhenOriginalAnswerRemoved":robust,"sourceWitnesses":witnesses})}
pub fn fit(all:&[SourceCase],source:Value,held_domain:&str)->Result<(Model,Value),String>{let mut sets:[Vec<(&SourceCase,Case)>;4]=[vec![],vec![],vec![],vec![]];let mut budget=0usize;
 for r in all{let case=match encode_case(r){Some(c)=>c,None=>continue};let bytes=case.p.iter().flat_map(|p|&p.features).map(|v|v.len()*2).sum::<usize>();budget+=bytes;if budget>384<<20{return Err("E_RESOURCE: native spoken reader encoded feature budget".into());}
 let split=if r.domain==held_domain{3}else{match Sha256::digest(r.episode.as_bytes())[0]%10{0=>1,1=>2,_=>0}};sets[split].push((r,case));}
 if sets[0].len()<100{return Err("E_SOURCE: insufficient independent source examples".into());}let mut w=vec![[Weight::default();3];N];let mut l=vec![Weight::default();WIDTH+1];let mut order=(0..sets[0].len()).collect::<Vec<_>>();let mut random=87123u64;let mut t=0u32;
 for epoch in 0..7{for i in(1..order.len()).rev(){random=random.wrapping_mul(6364136223846793005).wrapping_add(1);order.swap(i,random as usize%(i+1));}
  for &i in &order{let (_,c)=&sets[0][i];t+=1;let scores=l.iter().map(|s|s.v).collect::<Vec<_>>();let (pred,_,_)=rank(&c.p,|id,k|w[id][k].v,&scores);
   if pred!=Some(c.gold){if let Some(s)=pred{update(&mut w,&mut l,&c.p,s,-1,t);}update(&mut w,&mut l,&c.p,c.gold,1,t);}
   if (i+epoch)%3==0{let missing=std::slice::from_ref(&c.p[1-c.gold.p]);let scores=l.iter().map(|s|s.v).collect::<Vec<_>>();let (p,_,_)=rank(missing,|id,k|w[id][k].v,&scores);if let Some(s)=p{t+=1;update(&mut w,&mut l,missing,s,-1,t);}}
  }}
 let mut m=Model{schema:"asterion.control.original-spoken-extractive-reader/1".into(),weights:w.into_iter().map(|a|[a[0].averaged(t),a[1].averaged(t),a[2].averaged(t)]).collect(),lengths:l.into_iter().map(|v|v.averaged(t)).collect(),answer_minimum:i32::MAX,source,revision:String::new()};
 let mut cal=vec![];for(_,c)in &sets[1]{let(s,_,gap)=native_rank(&m,&c.p);if let Some(s)=s{cal.push((gap,s==c.gold));}let(s,_,gap)=native_rank(&m,std::slice::from_ref(&c.p[1-c.gold.p]));if s.is_some(){cal.push((gap,false));}}
 cal.sort_by_key(|r|std::cmp::Reverse(r.0));let mut good=0;let mut selected=None;for(i,(gap,ok))in cal.iter().enumerate(){good+=*ok as usize;if i+1<cal.len()&&cal[i+1].0==*gap{continue;}if i+1>=24&&good*100>=(i+1)*90{selected=Some((*gap,good,i+1));}}if let Some((gate,_,_))=selected{m.answer_minimum=gate.max(1);}
 m.revision=format!("{:x}",Sha256::digest(serde_json::to_vec(&m).map_err(|e|e.to_string())?));let e=json!({"schema":"asterion.control.spoken-source-reader-evaluation/1","modelRevision":m.revision,"encodedBytes":budget,"fit":sets[0].len(),"development":sets[1].len(),"calibratedGate":selected,"domainReservedForTransfer":held_domain,"knownDomainHeldout":stats(&m,&sets[2],m.answer_minimum),"unseenDomain":stats(&m,&sets[3],m.answer_minimum),"truthOfQuotedClaimEstablished":false,"heldoutUpdates":false});Ok((m,e))}
pub fn answer(m:&Model,question:&str,sources:&[SourcePassage],grant:u64)->Result<Value,String>{if !(1..=16).contains(&sources.len())||question.len()>2048||sources.iter().any(|s|s.text.len()>4096||s.source_id.is_empty()||s.source_id.len()>512)||grant<12<<20||m.weights.len()!=N||m.lengths.len()!=WIDTH+1{return Err("E_RESOURCE: bounded native source reader".into());}let q=tokens(question);let p=sources.iter().map(|s|encode(&q,&s.text)).collect::<Option<Vec<_>>>().ok_or("E_RESOURCE: native source token bound")?;let(s,_,margin)=native_rank(m,&p);
 let mut v=json!({"schema":"asterion.control.source-spoken-extractive-candidate/1","state":"insufficient-source-confidence","revision":m.revision,"margin":margin,"requiredMargin":m.answer_minimum,"truthOfQuotedClaimEstablished":false,"externalEffectsAuthorized":false});
 if let Some(s)=s.filter(|_|margin>=m.answer_minimum){let p=&p[s.p];let a=p.t[s.a].s;let b=p.t[s.b].e;v["state"]=json!("source-span-candidate");v["originalSourceId"]=json!(sources[s.p].source_id);v["byteSpan"]=json!([a,b]);v["exactSourceQuote"]=json!(&sources[s.p].text[a..b]);}Ok(v)}
