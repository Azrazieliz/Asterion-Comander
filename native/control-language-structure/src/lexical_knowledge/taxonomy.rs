//! Corpus-grounded conceptual hierarchy acquisition. For an original noun,
//! traverse the exact original synset hypernym graph for every lexical
//! sense. Only common reachable ancestor synsets are returned with the
//! original source paths, distinguishing a complete lexical entailment
//! from an incomplete search or a merely context-ranked hypothesis.
use super::*;
use std::collections::VecDeque;
impl Bank{
 pub fn common_noun_ancestors(&mut self,lemma:&str,max_depth:usize,max_nodes:usize,max_results:usize,cancel:&AtomicBool)->Result<Value>{
  if max_depth==0||max_nodes==0||max_results==0{return Err("E_RESOURCE: positive lexical ancestry bounds required".into());}
  let source=self.original_candidates(lemma,"n",cancel)?.keys().cloned().collect::<Vec<_>>();
  if source.is_empty(){return Ok(json!({"schema":"asterion.control.original-concept-ancestry/1","sourceLemma":lemma,"sourceSenseCount":0,"ancestors":[],"sourceRoot":SOURCE_ROOT,"complete":true,"externalModel":false}));}
  let mut graphs=vec![];let mut total=0usize;let mut complete=true;
  for root in &source{
   let mut seen=BTreeMap::<String,(Option<String>,usize)>::from([(root.clone(),(None,0))]);
   let mut queue=VecDeque::from([root.clone()]);
   while let Some(current)=queue.pop_front(){
    cancelled(cancel)?;let depth=seen[&current].1;
    if total>=max_nodes{complete=false;break;}total+=1;
    if depth>=max_depth{complete=false;continue;}
    let row=self.concept(&current,cancel)?;
    if row["partOfSpeech"]!="n"{continue;}
    for edge in ["hypernym","instance_hypernym"]{
     for next in row[edge].as_array().into_iter().flatten().filter_map(Value::as_str){
      if !seen.contains_key(next){seen.insert(next.into(),(Some(current.clone()),depth+1));queue.push_back(next.into());}
     }
    }
   }
   graphs.push(seen);
  }
  let common=graphs.first().map(|g|g.keys().filter(|id|graphs.iter().all(|other|other.contains_key(*id))).cloned().collect::<Vec<_>>()).unwrap_or_default();
  let mut ranked=common.into_iter().map(|id|{
   let distance=graphs.iter().map(|g|g[&id].1).max().unwrap_or(0);(id,distance)
  }).collect::<Vec<_>>();
  ranked.sort_by(|a,b|a.1.cmp(&b.1).then(a.0.cmp(&b.0)));
  let omitted=ranked.len().saturating_sub(max_results);let mut rows=vec![];
  for (id,distance) in ranked.into_iter().take(max_results){
   cancelled(cancel)?;let row=self.concept(&id,cancel)?;if row["partOfSpeech"]!="n"{continue;}
   let members=row["members"].as_array().into_iter().flatten().filter_map(Value::as_str).map(norm).collect::<BTreeSet<_>>();
   let mut paths=vec![];
   for (root,graph) in source.iter().zip(&graphs){
    let mut at=id.clone();let mut path=vec![at.clone()];while let Some((Some(parent),_))=graph.get(&at){at=parent.clone();path.push(at.clone());}path.reverse();
    if path.first()!=Some(root){return Err("E_INTEGRITY: original lexical ancestry path".into());}paths.push(path);
   }
   rows.push(json!({"synset":id,"members":members,"originalSourcePaths":paths,"maximumDistance":distance,"allOriginalSensesCovered":true,"originalSourceSenseCount":source.len()}));
  }
  Ok(json!({"schema":"asterion.control.original-concept-ancestry/1","sourceLemma":lemma,"sourceSenseCount":source.len(),"sourceSynsets":source,"ancestors":rows,"nodesTraversed":total,"omittedAncestors":omitted,"depthBound":max_depth,"nodeBound":max_nodes,"complete":complete&&omitted==0,"sourceRoot":SOURCE_ROOT,"originalArchiveSha256":ORIGINAL_SHA256,"worldFactsAsserted":false,"externalModel":false}))
 }
}
