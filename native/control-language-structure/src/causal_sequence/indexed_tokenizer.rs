//! Exact ranked byte-pair encoding. A merge consumes two linked tokens,
//! invalidates their local edges, and queues only the newly adjacent edges.
//! Rank and source-position order reproduce the existing sequential merges.
use super::{merge_row,BASE};
use std::cmp::Reverse;
use std::collections::{BTreeMap,BinaryHeap};

const NONE:usize=usize::MAX;
#[derive(Clone,Copy)]struct Token{id:usize,left:usize,right:usize,live:bool}
pub(super) struct Encoder<'a>{
    merges:&'a [(usize,usize)],
    ranks:Option<BTreeMap<(usize,usize),usize>>,
    max_bytes:usize,
}
impl<'a> Encoder<'a>{
    pub(super) fn estimate(merges:usize,bytes:usize)->u64{
        // Ordered index nodes, linked tokens, worst-case heap (initial and
        // two new edges per consumed token), and output. No unbounded cache.
        (merges as u64).saturating_mul(96).saturating_add((bytes as u64).saturating_mul(160))
    }
    pub(super) fn new(merges:&'a [(usize,usize)],max_bytes:usize,allow_index:bool)->Self{
        let ranks=if allow_index&&merges.len()>=64{
            let mut ranks=BTreeMap::new();
            for(i,&pair)in merges.iter().enumerate(){ranks.entry(pair).or_insert(i);}
            Some(ranks)
        }else{None};
        Self{merges,ranks,max_bytes}
    }
    /// Conservative primitive work extent of the actually selected encoder.
    /// A sparse heap index visits only real adjacency changes, at most a
    /// bounded number per source byte. Do not charge a full merge scan when
    /// the exact indexed mechanism is used.
    pub(super) fn work_extent(&self,bytes:usize)->u64{
        if self.ranks.is_some()&&bytes>=32&&bytes<=self.max_bytes{let h=(bytes.max(2) as u64).ilog2()as u64+1;let r=(self.merges.len().max(2)as u64).ilog2()as u64+1;(bytes as u64).saturating_mul(32+12*h+8*r)}else{(bytes as u64).saturating_mul(self.merges.len()as u64+1)}
    }
    fn scan(&self,text:&str)->Vec<usize>{
        let mut row=text.bytes().map(usize::from).collect();
        for(i,&(a,b))in self.merges.iter().enumerate(){merge_row(&mut row,a,b,BASE+i);}
        row
    }
    pub(super) fn encode(&self,text:&str)->Vec<usize>{
        let Some(ranks)=&self.ranks else{return self.scan(text);};
        // Very short strings are cheaper to scan and cannot amortize heap
        // operations, while a longer-than-admitted row keeps the old path.
        if text.len()<32||text.len()>self.max_bytes{return self.scan(text);}
        let mut nodes:Vec<Token>=text.bytes().enumerate().map(|(i,b)|Token{id:b as usize,left:if i==0{NONE}else{i-1},right:if i+1==text.len(){NONE}else{i+1},live:true}).collect();
        let mut queue=BinaryHeap::<Reverse<(usize,usize)>>::new();
        let add=|nodes:&[Token],q:&mut BinaryHeap<Reverse<(usize,usize)>>,i:usize|{
            if i==NONE||!nodes[i].live||nodes[i].right==NONE{return;}
            let j=nodes[i].right;
            if let Some(&rank)=ranks.get(&(nodes[i].id,nodes[j].id)){q.push(Reverse((rank,i)));}
        };
        for i in 0..nodes.len(){add(&nodes,&mut queue,i);}
        while let Some(Reverse((rank,i)))=queue.pop(){
            if !nodes[i].live||nodes[i].right==NONE{continue;}
            let j=nodes[i].right;
            if !nodes[j].live||ranks.get(&(nodes[i].id,nodes[j].id))!=Some(&rank){continue;}
            let l=nodes[i].left;let r=nodes[j].right;
            nodes[i].id=BASE+rank;nodes[i].right=r;nodes[j].live=false;
            if r!=NONE{nodes[r].left=i;}
            add(&nodes,&mut queue,l);add(&nodes,&mut queue,i);
        }
        nodes.into_iter().filter(|n|n.live).map(|n|n.id).collect()
    }
}
