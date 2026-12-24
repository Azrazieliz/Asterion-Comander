use control_intelligence::cognition::language_pair_learning::{LexicalBank,SourcePair,LABELS,features,label_index};
use serde_json::json;
use sha2::{Digest,Sha256};
use std::{fs,io::{BufRead,BufReader,Write},sync::atomic::AtomicBool};
fn sha(b:&[u8])->String{format!("{:x}",Sha256::digest(b))}
fn main(){
 let args=std::env::args().collect::<Vec<_>>();let cancel=AtomicBool::new(false);
 match args[1].as_str(){
  "acquire"=>{
   let source=fs::read(&args[2]).unwrap();let mut bank=LexicalBank::new(sha(&source),args[4].parse().unwrap()).unwrap();
   bank.compositional=args.get(6).is_some_and(|x|matches!(x.as_str(),"compositional"|"distributional"));
   bank.distributional=args.get(6).is_some_and(|x|x=="distributional");
   let memory=args[5].parse().unwrap();for (i,line) in BufReader::new(source.as_slice()).lines().enumerate(){
    let row:SourcePair=serde_json::from_str(&line.unwrap()).unwrap();bank.observe(&row,memory,&cancel).unwrap();
    if (i+1)%20000==0{eprintln!("actual native lexical source acquisition {}",i+1);}
   }bank.freeze().unwrap();let raw=serde_json::to_vec(&bank).unwrap();fs::write(&args[3],&raw).unwrap();
   println!("{}",json!({"actualNativeLexicalAcquisition":true,"originalSourceRows":bank.source_rows,"editIdentities":bank.edit.len(),"hypothesisTokenIdentities":bank.hypothesis.len(),"orderedSpanIdentities":bank.spans.len(),"contextIdentities":bank.context.len(),"compositional":bank.compositional,"distributional":bank.distributional,"distributionalWordIdentities":bank.distributional_words.len(),"bankSha256":sha(&raw),"sourceDigest":bank.source_digest,"externalModel":false}));
  }
  "features"=>{
   let bank_bytes=fs::read(&args[2]).unwrap();let bank:LexicalBank=serde_json::from_slice(&bank_bytes).unwrap();assert!(bank.valid());
   let source=fs::read(&args[3]).unwrap();let profile=&args[4];let output=&args[5];let memory=args[6].parse().unwrap();
   let mut x=Vec::new();let mut y=Vec::new();let mut ids=Vec::new();let mut width=0;
   for line in BufReader::new(source.as_slice()).lines(){let r:SourcePair=serde_json::from_str(&line.unwrap()).unwrap();
    let f=features(&bank,&r.premise,&r.hypothesis,profile,memory,&cancel).unwrap();if width==0{width=f.len();}assert_eq!(f.len(),width);
    for v in f{x.extend(v.to_le_bytes());}
    let k=label_index(&r.label).unwrap();for i in 0..LABELS.len(){y.push(if i==k{1u8}else{0u8});}ids.push(r.id);
   }
   x.extend(y);let pin=sha(&x);let mut file=fs::File::create(format!("{output}.bin")).unwrap();file.write_all(&x).unwrap();
   let meta=json!({"schema":"asterion.control.original-packed-feature-source/1","sourceRoot":format!("original-sentence-pair-source:{}",sha(&source)),"featureIdentity":format!("asterion.owned.sentence-pair-lexical:{}:{profile}",sha(&bank_bytes)),"featureCount":width,"labels":LABELS,"groupIds":ids,"packedSha256":pin,"unknownLabelValue":-1,"labelScope":"explicit original sentence relation annotation category, not world truth"});
   fs::write(format!("{output}.json"),serde_json::to_vec_pretty(&meta).unwrap()).unwrap();
   println!("{}",json!({"actualNativeFeatureExtraction":true,"sourceRows":ids.len(),"featureCount":width,"profile":profile,"featureSha256":pin,"externalModel":false}));
  }
  _=>panic!("expected acquire or features"),
 }
}
