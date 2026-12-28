//! Exact source-byte pair vocabulary acquisition. Each selected merge updates
//! only its real adjacent occurrence neighborhoods, not the entire corpus.
//! Deterministic left-to-right nonoverlap and tie ordering match scan BPE.
use super::{Example,Result,AtomicBool,cancelled,BASE};
use std::collections::{BTreeMap,BTreeSet};
use std::cmp::Reverse;
const NONE:u32=u32::MAX;
type Pair=(usize,usize);
struct Node{token:u32,previous:u32,next:u32,alive:bool}
#[derive(Default)]struct Index{nodes:Vec<Node>,positions:BTreeMap<Pair,BTreeSet<u32>>,ranking:BTreeSet<(usize,Reverse<Pair>)>}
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
    if !entries.is_empty(){self.ranking.remove(&(entries.len(),Reverse(pair)));}entries.insert(left);
    self.ranking.insert((entries.len(),Reverse(pair)));
 }
 fn remove(&mut self,left:u32,pieces:&[Vec<u8>]){
    let Some(pair)=self.pair(left,pieces)else{return;};
    let Some(entries)=self.positions.get_mut(&pair)else{return;};
    self.ranking.remove(&(entries.len(),Reverse(pair)));entries.remove(&left);
    if entries.is_empty(){self.positions.remove(&pair);}else{self.ranking.insert((entries.len(),Reverse(pair)));}
 }
 fn build(rows:&[Example],pieces:&[Vec<u8>],cancel:&AtomicBool)->Result<Self>{
    let mut index=Self::default();
    for row in rows{
      cancelled(cancel)?;
      let start=index.nodes.len();for b in row.prefix.bytes().chain(row.text.bytes()){
        let i=index.nodes.len();if i>=u32::MAX as usize{return Err("E_RESOURCE: source byte position index extent".into());}
        let previous=if i==start{NONE}else{(i-1)as u32};index.nodes.push(Node{token:b as u32,previous,next:NONE,alive:true});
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
/// Return None when current physical memory or initial work grant favours the
/// portable corpus-scan path. No partially constructed merge is retained.
pub(super) fn acquire(rows:&[Example],limit:usize,work:&mut u64,memory:u64,cancel:&AtomicBool)->Result<Option<(Vec<Vec<u8>>,Vec<Pair>)>>{
 let bytes=rows.iter().map(|r|r.prefix.len().saturating_add(r.text.len())as u64).fold(0u64,u64::saturating_add);
 // Conservative bound for native position nodes, B-tree postings, ranking,
 // and selected occurrence copy; avoid index admission on a memory-tight
 // device, even though no model weights exist yet during vocabulary fit.
 if bytes>=u32::MAX as u64||bytes.saturating_mul(128)>memory/2||bytes.saturating_mul(8)>*work{return Ok(None);}
 let mut pieces=(0..256).map(|i|vec![i as u8]).chain([vec![],vec![]]).collect::<Vec<_>>();
 let mut merges=vec![];*work-=bytes*8;let mut index=Index::build(rows,&pieces,cancel)?;
 while pieces.len()<limit{
    cancelled(cancel)?;
    let Some(&(count,Reverse(pair)))=index.ranking.last()else{break;};
    if count<2{break;}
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
