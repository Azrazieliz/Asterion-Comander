//! Typed source concept relations, independent of contextual lexical rank.
//! Original direction and source SHA remain intact. Only taxonomic ancestry
//! has a transitive semantics; other relations remain separately scoped.
use super::*;
use std::collections::VecDeque;
const FIELDS:&[&str]=&["hypernym","instance_hypernym","mero_part","mero_member","mero_substance","entails","causes","similar","also","attribute","domain_topic","exemplifies"];
impl Bank{
 pub fn source_concept_graph(&mut self,roots:&[String],requested:&[String],max_nodes:usize,max_depth:usize,cancel:&AtomicBool)->Result<Value>{
  if roots.is_empty()||max_nodes==0||max_depth==0{return Ok(json!({"nodes":[],"edges":[],"roots":roots,"bounded":true}));}
  let requested=requested.iter().filter(|v|FIELDS.contains(&v.as_str())).map(String::as_str).collect::<BTreeSet<_>>();
  let mut agenda=VecDeque::from(roots.iter().map(|r|(r.clone(),0usize,true)).collect::<Vec<_>>());let mut seen=BTreeSet::new();let mut nodes=vec![];let mut edges=vec![];let mut truncated=false;
  while let Some((id,depth,recurse))=agenda.pop_front(){
   cancelled(cancel)?;if seen.contains(&id){continue;}if seen.len()>=max_nodes{truncated=true;break;}seen.insert(id.clone());
   let Some(record)=self.original_concept(&id,cancel)?else{continue;};let row=&record["originalSynset"];
   nodes.push(json!({"synset":id,"originalMembers":row["members"],"sourceDefinition":row["definition"],"partOfSpeech":row["partOfSpeech"],"originalFileSha256":record["originalSynsetFileSha256"]}));
   if !recurse||depth>=max_depth{continue;}
   for field in &requested{for next in row[*field].as_array().into_iter().flatten().filter_map(Value::as_str){
    if edges.len()>=max_nodes*8{truncated=true;break;}let transitive=matches!(*field,"hypernym"|"instance_hypernym");
    edges.push(json!({"from":id,"to":next,"relation":field,"originalDirectionPreserved":true,"originalSourceFileSha256":record["originalSynsetFileSha256"],"transitiveTaxonomicTraversalAllowed":transitive,"realWorldCausalIdentificationEstablished":false}));
    agenda.push_back((next.into(),depth+1,transitive));
   }}
  }
  let live=nodes.iter().filter_map(|n|n["synset"].as_str()).collect::<BTreeSet<_>>();edges.retain(|e|e["to"].as_str().is_some_and(|id|live.contains(id)));
  Ok(json!({"schema":"asterion.control.original-concept-relation-graph/1","roots":roots,"nodes":nodes,"edges":edges,"sourceRoot":SOURCE_ROOT,"boundedTraversal":true,"truncated":truncated,"originalRelationsNotWorldObservations":true,"sourceSenseSelectionEstablished":false}))
 }
 /// Invert a specific original edge relation by scanning actual source
 /// shards. Partial scan never implies absence, and no new ontology edges
 /// are materialized as facts. Only source records with exact target ID
 /// are eligible as subtypes or instances.
 pub fn source_reverse_relations(&mut self,roots:&[String],field:&str,max_buckets:usize,max_results:usize,cancel:&AtomicBool)->Result<Value>{
  if !FIELDS.contains(&field)&&field!="instance_hypernym"{return Err("E_TYPE: original lexical edge type".into());}
  let root=roots.iter().map(String::as_str).collect::<BTreeSet<_>>();let mut matches=vec![];let mut scanned=0usize;let mut truncated=false;
  'scan:for bucket in 0..64.min(max_buckets){
   cancelled(cancel)?;let rows=self.shard_id("synsets",bucket,cancel)?;let Some(rows)=rows.as_object()else{continue;};
   for (id,row) in rows{for to in row[field].as_array().into_iter().flatten().filter_map(Value::as_str).filter(|v|root.contains(v)){
    if matches.len()>=max_results{truncated=true;break 'scan;}
    matches.push(json!({"from":id,"to":to,"originalRelation":field,"originalSourceFile":row["sourceFile"],"originalMembers":row["members"],"sourceDefinition":row["definition"],"originalDirectionPreserved":true}));
   }}scanned+=1;
  }
  Ok(json!({"schema":"asterion.control.original-concept-reverse-relations/1","roots":roots,"matches":matches,"bucketsScanned":scanned,"complete":scanned==64&&!truncated,"truncated":truncated,"sourceRoot":SOURCE_ROOT,"absenceIsNotFalse":true,"sourceSenseSelectionEstablished":false,"worldFactsAsserted":false}))
 }
}
