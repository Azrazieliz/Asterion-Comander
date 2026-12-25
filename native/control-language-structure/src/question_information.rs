//! Learn what information a question requests from later independent
//! human answers. No service ontology, manually assigned question classes,
//! model weights or reply strings are built into this learner.
use std::collections::{BTreeMap,BTreeSet,HashMap};use serde::{Deserialize,Serialize};use serde_json::{json,Value};use sha2::{Sha256,Digest};
pub fn sha(data:&[u8])->String{format!("{:x}",Sha256::digest(data))}
pub(crate) fn words(text:&str)->Vec<String>{text.split(|c:char|!c.is_alphanumeric()&&c!='\''&&c!='’').filter(|w|!w.is_empty()).map(|w|{if w.chars().all(char::is_numeric){"<number>".into()}else{w.to_lowercase().replace('’',"'")}}).take(100).collect()}
pub fn normalized(text:&str)->String{words(text).join(" ")}
fn features(text:&str)->Vec<String>{
 let all=words(text);if all.is_empty(){return vec![];}let mut features=BTreeSet::from(["bias".into()]);
 for(i,w)in all.iter().enumerate(){features.insert(format!("w:{w}"));if i<4{features.insert(format!("first{i}:{w}"));}if i+3>=all.len(){features.insert(format!("end{}:{w}",all.len()-i));}
  if i>0{features.insert(format!("b:{}:{w}",all[i-1]));}if i>1{features.insert(format!("t:{}:{}:{w}",all[i-2],all[i-1]));}
  if w.chars().count()>4{let end=w.chars().rev().take(3).collect::<Vec<_>>().into_iter().rev().collect::<String>();features.insert(format!("suffix:{end}"));}
 }features.into_iter().collect()
}
#[derive(Clone,Debug)]pub struct Example{pub episode:String,pub domain:String,pub turn:usize,pub question:String,pub role:String}
#[derive(Serialize,Deserialize)]pub struct Model{pub schema:String,pub roles:Vec<String>,pub weights:BTreeMap<String,Vec<(usize,i16)>>,pub thresholds:BTreeMap<String,i32>,#[serde(default)]pub cross_domain_frames:BTreeMap<String,crate::question_frame_agreement::Witness>,pub source:Value,pub provenance:Value,pub revision:String}
struct Weight{v:i32,total:i64,last:u64}
fn train(rows:&[&Example],roles:&[String])->Result<BTreeMap<String,Vec<(usize,i16)>>,String>{
 let mut freq=BTreeMap::<String,usize>::new();let mut fs=vec![];
 for r in rows{let f=features(&r.question);for x in &f{*freq.entry(x.clone()).or_default()+=1;}fs.push(f);}
 if freq.len()>200000{return Err("E_RESOURCE: native discourse feature bound".into());}
 let names=freq.into_iter().filter(|(_,count)|*count>=2).map(|(name,_)|name).collect::<Vec<_>>();
 let index=names.iter().enumerate().map(|(i,f)|(f.as_str(),i)).collect::<HashMap<_,_>>();let ri=roles.iter().enumerate().map(|(i,f)|(f.as_str(),i)).collect::<HashMap<_,_>>();
 let data=fs.into_iter().zip(rows).map(|(f,r)|(f.iter().filter_map(|s|index.get(s.as_str()).copied()).collect::<Vec<_>>(),ri[r.role.as_str()])).collect::<Vec<_>>();
 let mut w=(0..names.len()*roles.len()).map(|_|Weight{v:0,total:0,last:0}).collect::<Vec<_>>();let mut t=0u64;let mut prng=7196881u64;let mut order=(0..rows.len()).collect::<Vec<_>>();
 for _ in 0..10{for i in(1..order.len()).rev(){prng=prng.wrapping_mul(6364136223846793005).wrapping_add(1);order.swap(i,(prng as usize)%(i+1));}
  for &i in &order{t+=1;let(f,c)=&data[i];let mut scores=vec![0i32;roles.len()];for &id in f{for (j,s)in scores.iter_mut().enumerate(){*s+=w[id*roles.len()+j].v;}}
   let predicted=(0..roles.len()).max_by_key(|j|(scores[*j],std::cmp::Reverse(*j))).unwrap();if predicted==*c{continue;}
   for &id in f{for(j,delta)in [(*c,1),(predicted,-1)]{let e=&mut w[id*roles.len()+j];e.total+=(t-e.last)as i64*e.v as i64;e.last=t;e.v+=delta;}}
  }}
 let mut out=BTreeMap::new();for(i,name)in names.into_iter().enumerate(){let mut row=vec![];for j in 0..roles.len(){let e=&w[i*roles.len()+j];let total=e.total+(t+1-e.last)as i64*e.v as i64;let avg=(total*128/(t+1)as i64).clamp(i16::MIN as i64,i16::MAX as i64)as i16;if avg!=0{row.push((j,avg));}}if !row.is_empty(){out.insert(name,row);}}Ok(out)
}
pub fn score(m:&Model,text:&str)->Option<(usize,i32,usize)>{if text.len()>4096||!text.trim_end().ends_with('?')||text.matches('?').count()!=1||m.roles.len()<2{return None;}let mut s=vec![0i32;m.roles.len()];let mut seen=0;for f in features(text){if let Some(row)=m.weights.get(&f){seen+=1;for &(j,w)in row{if j>=s.len(){return None;}s[j]+=w as i32;}}}if seen<3{return None;}let mut order=(0..s.len()).collect::<Vec<_>>();order.sort_by_key(|i|(std::cmp::Reverse(s[*i]),*i));Some((order[0],s[order[0]]-s[order[1]],seen))}
pub fn classify(m:&Model,text:&str)->Option<Value>{let(i,gap,features)=score(m,text)?;let role=&m.roles[i];let t=*m.thresholds.get(role)?;if gap<t{return None;}let evidence=crate::question_frame_agreement::evidence(&m.cross_domain_frames,text,role)?;Some(json!({"schema":"asterion.control.original-question-information/1","requestedInformationRole":role,"crossDomainFrameEvidence":evidence,"margin":gap,"sourceCalibratedMinimum":t,"activeSourceFeatures":features,"modelRevision":m.revision,"meaningFullyEstablished":false,"knowledgeOrWorldFactAsserted":false,"replyOrActionAuthorized":false,"externalModel":false}))}
fn lower(good:usize,n:usize)->f64{let n=n as f64;let p=good as f64/n;let z=1.96;(p+z*z/(2.*n)-z*(p*(1.-p)/n+z*z/(4.*n*n)).sqrt())/(1.+z*z/n)}
fn evaluate(m:&Model,rows:&[&Example],seen:&BTreeSet<String>,majority:&str)->Value{
 let mut counts=BTreeMap::<String,[usize;4]>::new();let mut total=0;let mut correct=0;let mut accepted=0;let mut supported=0;let mut unseen=0;let mut uu=0;let mut uc=0;let mut unk=0;let mut majority_correct=0;let mut witnesses=vec![];
 for r in rows{total+=1;let new=!seen.contains(&normalized(&r.question));if new{unseen+=1;}if !m.roles.contains(&r.role){unk+=1;}if majority==r.role{majority_correct+=1;}
  let hit=score(m,&r.question).is_some_and(|(i,_,_)|m.roles[i]==r.role);correct+=hit as usize;let counts=counts.entry(r.role.clone()).or_default();counts[0]+=1;counts[1]+=hit as usize;
  if let Some(q)=classify(m,&r.question){accepted+=1;counts[2]+=1;let good=q["requestedInformationRole"]==r.role;supported+=good as usize;counts[3]+=good as usize;if new{uu+=1;uc+=good as usize;}if witnesses.len()<12{witnesses.push(json!({"episode":r.episode,"questionTurn":r.turn,"questionSha256":sha(r.question.as_bytes()),"originalAnswerRole":r.role,"predicted":q["requestedInformationRole"],"unseenOriginalQuestion":new}));}}
 }
 json!({"allEligibleOriginalPairs":total,"allTop1Correct":correct,"majorityBaselineCorrect":majority_correct,"selectivelyAccepted":accepted,"correctAccepted":supported,"normalizedQuestionsAbsentFromFit":unseen,"acceptedPreviouslyUnseen":uu,"correctAcceptedPreviouslyUnseen":uc,"unseenInformationRole":unk,"perRoleTotalTop1AcceptedAcceptedCorrect":counts,"originalIdentityWitnesses":witnesses,"testUpdates":false})
}
pub fn fit(all:&[Example],provenance:Value,held_domain:&str)->Result<(Model,Value),String>{
 if all.len()<100||all.len()>200000||held_domain.is_empty(){return Err("E_SOURCE: native question-role fit bounds".into());}let mut groups=[vec![],vec![],vec![],vec![]];
 for r in all{let group=if r.domain==held_domain{3}else{match Sha256::digest(r.episode.as_bytes())[0]%10{0=>1,1=>2,_=>0}};groups[group].push(r);}
 let mut role_counts=BTreeMap::<String,usize>::new();for r in &groups[0]{*role_counts.entry(r.role.clone()).or_default()+=1;}let roles=role_counts.keys().cloned().collect::<Vec<_>>();if roles.len()<2||roles.len()>64{return Err("E_SOURCE: original information-role inventory".into());}
 let majority=role_counts.iter().max_by_key(|(_,n)|*n).unwrap().0.clone();let seen=groups[0].iter().map(|r|normalized(&r.question)).collect::<BTreeSet<_>>();
 let weights=train(&groups[0],&roles)?;let mut m=Model{schema:"asterion.control.original-spoken-question-role-model/1".into(),roles,weights,thresholds:BTreeMap::new(),cross_domain_frames:crate::question_frame_agreement::acquire(&groups[0]),source:provenance,provenance:json!({"heldoutDomain":held_domain,"originalFitPairs":groups[0].len(),"speakerChangedAtEverySourcePair":true,"sourceLabelsInducedFromFollowingAnswerSpans":true,"externalModel":false,"noSourceReplyRetrieval":true,"heldoutUpdates":false}),revision:String::new()};
 let mut cal_rows=vec![];for (i,role)in m.roles.iter().enumerate(){let mut rows=vec![];
  for r in &groups[1]{if seen.contains(&normalized(&r.question)){continue;}if let Some((j,delta,_))=score(&m,&r.question){if i==j{rows.push((delta,m.roles[i]==r.role));}}}
  rows.sort_by_key(|r|std::cmp::Reverse(r.0));let mut good=0;let mut best=None;
  for j in 0..rows.len(){good+=rows[j].1 as usize;if j+1<rows.len()&&rows[j+1].0==rows[j].0{continue;}if j+1>=18&&lower(good,j+1)>=0.80{best=Some((rows[j].0,good,j+1));}}
  if let Some((threshold,n,k))=best{m.thresholds.insert(role.clone(),threshold.max(1));cal_rows.push(json!({"role":role,"margin":threshold.max(1),"correct":n,"total":k}));}
 }
 m.revision=sha(&serde_json::to_vec(&m).map_err(|e|e.to_string())?);let eval=json!({"schema":"asterion.control.native-information-role-transfer-assessment/1","modelRevision":m.revision,"fitEpisodes":groups[0].iter().map(|r|&r.episode).collect::<BTreeSet<_>>().len(),"fitEligible":groups[0].len(),"calibrationEligible":groups[1].len(),"calibratedRoles":cal_rows,"crossDomainIdentifiableSourceFrames":m.cross_domain_frames.len(),"entireReservedDomain":held_domain,"otherOriginalHeldoutEpisodes":evaluate(&m,&groups[2],&seen,&majority),"unseenDomainOriginalEpisodes":evaluate(&m,&groups[3],&seen,&majority),"scope":"Original human assistant questions paired with separately annotated human user answers, not general question answering or conversation."});Ok((m,eval))
}
