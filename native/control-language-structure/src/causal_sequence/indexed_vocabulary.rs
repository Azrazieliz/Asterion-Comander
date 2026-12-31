//! Exact source-byte pair vocabulary acquisition. Each selected merge updates
//! only its real adjacent occurrence neighborhoods, not the entire corpus.
//! Deterministic left-to-right nonoverlap and tie ordering match scan BPE.
use super::{Example,Result,AtomicBool,cancelled,BASE};
use std::collections::{BTreeMap,BTreeSet};
use std::cmp::Reverse;
const NONE:u32=u32::MAX;
type Pair=(usize,usize);
struct Node{token:u32,previous:u32,next:u32,alive:bool,weight:u64}
#[derive(Default)]struct Index{nodes:Vec<Node>,positions:BTreeMap<Pair,BTreeSet<u32>>,ranking:BTreeSet<(u128,Reverse<Pair>)>,scores:BTreeMap<Pair,u128>}
impl Index{
 fn pair(&self,left:u32,pieces:&[Vec<u8>])->Option<Pair>{
    if left==NONE{return None;}
    let n=self.nodes.get(left as usize)?;if !n.alive||n.next==NONE{return None;}
    let next=self.nodes.get(n.next as usize)?;if !next.alive{return None;}
    let pair=(n.token as usize,next.token as usize);
    if pieces.get(pair.0)?.len()+pieces.get(pair.1)?.len()>32{return None;}
    Some(pair)
 }
 fn add(&mut self,left:u32,pieces:&[Vec<u8>]){
    let Some(pair)=self.pair(left,pieces)else{return;};
    let entries=self.positions.entry(pair).or_default();
    let score=self.scores.entry(pair).or_default();if entries.len()>=2{self.ranking.remove(&(*score,Reverse(pair)));}if entries.insert(left){*score+=self.nodes[left as usize].weight as u128;}if entries.len()>=2{self.ranking.insert((*score,Reverse(pair)));}
 }
 fn remove(&mut self,left:u32,pieces:&[Vec<u8>]){
    let Some(pair)=self.pair(left,pieces)else{return;};
    let Some(entries)=self.positions.get_mut(&pair)else{return;};
    let Some(score)=self.scores.get_mut(&pair)else{return;};if entries.len()>=2{self.ranking.remove(&(*score,Reverse(pair)));}if entries.remove(&left){*score-=self.nodes[left as usize].weight as u128;}if entries.is_empty(){self.positions.remove(&pair);self.scores.remove(&pair);}else if entries.len()>=2{self.ranking.insert((*score,Reverse(pair)));}
 }
 fn build(rows:&[Example],pieces:&[Vec<u8>],merges:&[Pair],cancel:&AtomicBool)->Result<Self>{
    let mut index=Self::default();let weights=language_weights(rows);let encoder=super::indexed_tokenizer::Encoder::new(merges,rows.iter().map(|r|r.text.len()).max().unwrap_or(0),true);
    for row in rows{
      cancelled(cancel)?;
      let start=index.nodes.len();for b in encoder.encode(&row.text){
        let i=index.nodes.len();if i>=u32::MAX as usize{return Err("E_RESOURCE: source byte position index extent".into());}
        let previous=if i==start{NONE}else{(i-1)as u32};index.nodes.push(Node{token:b as u32,previous,next:NONE,alive:true,weight:weights[&row.language]});
        if previous!=NONE{index.nodes[previous as usize].next=i as u32;}
      }
      for i in start..index.nodes.len(){index.add(i as u32,pieces);}
    }Ok(index)
 }
 fn merge(&mut self,pair:Pair,id:u32,pieces:&[Vec<u8>],cancel:&AtomicBool)->Result<()>{
    let positions=self.positions.get(&pair).map(|p|p.iter().copied().collect::<Vec<_>>()).unwrap_or_default();
    for left in positions{
      cancelled(cancel)?;
      if self.pair(left,pieces)!=Some(pair){continue;} // overlapping occurrence already consumed
      let right=self.nodes[left as usize].next;
      let previous=self.nodes[left as usize].previous;
      let next=self.nodes[right as usize].next;
      // Remove only real adjacency records before modifying the linked list.
      self.remove(previous,pieces);self.remove(left,pieces);self.remove(right,pieces);
      self.nodes[left as usize].token=id;self.nodes[left as usize].next=next;
      self.nodes[right as usize].alive=false;self.nodes[right as usize].next=NONE;self.nodes[right as usize].previous=NONE;
      if next!=NONE{self.nodes[next as usize].previous=left;}
      self.add(previous,pieces);self.add(left,pieces);
    }Ok(())
 }
}
/// Equalize original UTF-8 target exposure per admitted language without
/// synthetic duplication. Integer weights provide identical exact ranking
/// in the indexed and portable acquisitions, with raw support >= 2.
/// Prefix is context only: it is encoded separately by the native model,
/// need not be repeated in lexical statistics, and cannot create a piece
/// crossing the runtime causal boundary. Every byte remains representable.
pub(super) fn language_weights(rows:&[Example])->BTreeMap<String,u64>{
 let mut bytes=BTreeMap::<String,u64>::new();for row in rows{let count=bytes.entry(row.language.clone()).or_default();*count=count.saturating_add(row.text.len()as u64);}
 let max=bytes.values().copied().max().unwrap_or(1).max(1);bytes.into_iter().map(|(lang,n)|{let scaled=((max as u128)<<24)/(n.max(1)as u128);(lang,scaled.min(u64::MAX as u128)as u64)}).collect()
}
/// Return None when current physical memory or initial work grant favours the
/// portable corpus-scan path. No partially constructed merge is retained.
pub(super) fn acquire(rows:&[Example],limit:usize,work:&mut u64,memory:u64,cancel:&AtomicBool)->Result<Option<(Vec<Vec<u8>>,Vec<Pair>)>>{
 let bytes=rows.iter().map(|r|r.text.len()as u64).fold(0u64,u64::saturating_add);
 // Conservative bound for native position nodes, B-tree postings, ranking,
 // and selected occurrence copy; avoid index admission on a memory-tight
 // device, even though no model weights exist yet during vocabulary fit.
 if bytes>=u32::MAX as u64||bytes.saturating_mul(160)>memory/2||bytes.saturating_mul(8)>*work{return Ok(None);}
 let mut pieces=(0..256).map(|i|vec![i as u8]).chain([vec![],vec![]]).collect::<Vec<_>>();
 let mut merges=vec![];*work-=bytes*8;let mut index=Index::build(rows,&pieces,&merges,cancel)?;
 while pieces.len()<limit{
    cancelled(cancel)?;
    let Some(&(_,Reverse(pair)))=index.ranking.last()else{break;};
    let count=index.positions[&pair].len();
    // Conservative grant for all postings and their exact neighboring
    // removals/additions, including tree operations. Finish an entire merge
    // or leave the previous acquired vocabulary intact.
    let charge=(count as u64).saturating_mul(64).saturating_add(32);
    if charge>*work{return Err(format!("E_RESOURCE: complete original indexed vocabulary acquisition requires {} total source work; partial vocabulary not frozen",bytes.saturating_mul(136).saturating_add((limit.saturating_sub(BASE)as u64).saturating_mul(32))));}*work-=charge;
    let id=BASE+merges.len();let mut piece=pieces[pair.0].clone();piece.extend_from_slice(&pieces[pair.1]);
    pieces.push(piece);merges.push(pair);index.merge(pair,id as u32,&pieces,cancel)?;
 }
 Ok(Some((pieces,merges)))
}

/// Continue BPE from the exact predecessor's original token IDs and ranks.
/// Source exposure is the admitted fresh fitting corpus; no evaluation text
/// or generated strings can define a newly acquired byte piece.
pub(super) fn extend(rows:&[Example],old_pieces:&[Vec<u8>],old_merges:&[Pair],limit:usize,work:&mut u64,memory:u64,cancel:&AtomicBool)->Result<(Vec<Vec<u8>>,Vec<Pair>)>{
 let bytes=rows.iter().map(|r|r.text.len()as u64).fold(0u64,u64::saturating_add);
 let max=rows.iter().map(|r|r.text.len()).max().unwrap_or(0);
 let encoder=super::indexed_tokenizer::Encoder::new(old_merges,max,true);
 let cost=rows.iter().map(|r|encoder.work_extent(r.text.len())).fold(0u64,u64::saturating_add);
 let physical=bytes.saturating_mul(160).saturating_add(super::indexed_tokenizer::Encoder::estimate(old_merges.len(),max));
 if bytes>=u32::MAX as u64||physical>memory{return Err("E_RESOURCE: original source vocabulary continuation needs a larger renewable indexed workspace".into());}
 super::take_work(work,cost.saturating_add(bytes.saturating_mul(8)))?;
 let mut pieces=old_pieces.to_vec();let mut merges=old_merges.to_vec();
 let mut index=Index::build(rows,&pieces,&merges,cancel)?;
 while pieces.len()<limit{
  cancelled(cancel)?;let Some(&(_,Reverse(pair)))=index.ranking.last()else{break;};
  let count=index.positions[&pair].len();let charge=(count as u64).saturating_mul(64).saturating_add(32);
  super::take_work(work,charge)?;
  let id=u32::try_from(pieces.len()).map_err(|_|"E_RESOURCE: native token identity extent")?;
  let mut piece=pieces[pair.0].clone();piece.extend_from_slice(&pieces[pair.1]);
  pieces.push(piece);merges.push(pair);index.merge(pair,id,&pieces,cancel)?;
 }
 Ok((pieces,merges))
}
