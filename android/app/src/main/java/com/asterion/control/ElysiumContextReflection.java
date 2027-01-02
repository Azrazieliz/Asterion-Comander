package com.asterion.control;
import org.json.JSONArray;
import org.json.JSONObject;
import java.util.ArrayList;
import java.util.HashSet;
import java.util.Set;
import java.util.TreeSet;
/** Local owner-visible reflection from current shared native evidence,
 * not another memory, authorization, outreach or inferred fact. */
final class ElysiumContextReflection {
 interface Native {JSONObject reflect(JSONObject request)throws Exception;}
 record Scope(String project,String conversation){
  static Scope capture(){AssistantConversation owner=AssistantSession.INSTANCE.conversation;return owner==null||owner.privateWindows()?null:new Scope(owner.project,owner.id);}
  boolean current(){AssistantConversation owner=AssistantSession.INSTANCE.conversation;return owner!=null&&!owner.privateWindows()&&project.equals(owner.project)&&conversation.equals(owner.id)&&!AssistantSession.INSTANCE.deletingConversation();}
  boolean allows(String p,String scope){return project.equals(p)&&(("project:"+project).equals(scope)||("conversation:"+conversation).equals(scope));}
  boolean allowsRecord(JSONObject row){return row!=null&&allows(row.optString("project"),row.optString("scope"));}
  boolean allowsTask(JSONObject task){JSONObject r=task==null?null:task.optJSONObject("request");if(r==null)return false;String p=ElysiumInitiative.project(task),c=r.optString("conversation_id",r.optString("conversationId",""));return allows(p,c.isEmpty()?"project:"+p:"conversation:"+c);}
 }
 record Proposal(String pairPin,JSONObject result){
  boolean current(JSONObject snapshot){
   try{
    JSONObject records=snapshot.getJSONObject("records");LineageIndex lineage=new LineageIndex(snapshot);JSONArray witnesses=result.getJSONArray("witnesses");if(witnesses.length()<2)return false;
    Set<String> uniqueWitnesses=new HashSet<>();
    for(int i=0;i<witnesses.length();i++){
     JSONObject w=witnesses.getJSONObject(i),row=records.getJSONObject(w.getString("id"));
     if(!uniqueWitnesses.add(w.getString("id"))||!visible(row)||!w.getString("digest").equals(digest(row))||!w.getString("project").equals(row.optString("project"))||!w.getString("scope").equals(row.optString("scope")))return false;
     TreeSet<String> roots=new TreeSet<>(),parents=new TreeSet<>();
     Lineage proof=lineage.forRecord(row);if(proof!=null){roots.addAll(proof.roots);parents.addAll(proof.parents);}if(proof==null||roots.isEmpty()||!new JSONArray(roots).toString().equals(w.getJSONArray("sourceIds").toString())||!new JSONArray(parents).toString().equals(w.getJSONArray("recordIds").toString()))return false;
    }
    JSONObject goal=result.optJSONObject("linkedGoal");
    if(goal!=null){
     JSONArray tasks=snapshot.optJSONArray("tasks");boolean found=false;
     for(int i=0;tasks!=null&&i<tasks.length();i++){JSONObject t=tasks.optJSONObject(i);if(t!=null&&goal.getString("id").equals(t.optString("id"))&&ElysiumInitiative.visible(t)&&goal.getString("digest").equals(digest(t))){found=true;break;}}
     if(!found)return false;
    }return true;
   }catch(Exception unavailable){return false;}
  }
  boolean scopedCurrent(JSONObject snapshot,Scope scope){
   if(scope==null||!scope.current()||!current(snapshot))return false;
   try{
    JSONArray witnesses=result.getJSONArray("witnesses");
    for(int i=0;i<witnesses.length();i++)if(!scope.allowsRecord(witnesses.getJSONObject(i)))return false;
    JSONObject goal=result.optJSONObject("linkedGoal");
    if(goal!=null){
     JSONArray tasks=snapshot.getJSONArray("tasks");int matches=0;
     for(int i=0;i<tasks.length();i++){JSONObject row=tasks.optJSONObject(i);if(row!=null&&goal.getString("id").equals(row.optString("id"))){if(!scope.allowsTask(row))return false;matches++;}}
     if(matches!=1)return false;
    }
    return true;
   }catch(Exception unavailable){return false;}
  }
  JSONObject evidence(JSONObject snapshot)throws Exception{
   if(!current(snapshot))throw new SecurityException("withdrawn_shared_context_reflection");
   JSONObject records=snapshot.getJSONObject("records");JSONArray values=new JSONArray(),witnesses=result.getJSONArray("witnesses");
   for(int i=0;i<witnesses.length();i++){JSONObject w=witnesses.getJSONObject(i),r=records.getJSONObject(w.getString("id"));
    values.put(new JSONObject().put("sourceRecord",w).put("observedAtMs",r.getLong("created_ms")).put("subject",r.getString("subject")).put("predicate",r.getString("predicate")).put("epistemic",r.getString("epistemic")).put("observedValue",r.get("value")));}
   return new JSONObject().put("kind",result.optString("kind")).put("question",result.getString("question")).put("actualReferenceConnection",result.opt("actualReferenceConnection")).put("records",values).put("linkedGoal",result.opt("linkedGoal")).put("contradictionEstablished",false).put("externalEffectsAuthorized",false);
  }
 }
 private ElysiumContextReflection(){}
 private static String digest(JSONObject row)throws Exception{return ControlCognitiveTasks.requestSha256(row);}
 private static boolean visible(JSONObject row){return row!=null&&row.optBoolean("active",true)&&ElysiumInitiative.visible(row);}
 private record Lineage(TreeSet<String> roots,TreeSet<String> parents){}
 private static boolean scopeMatches(JSONObject source,String project,String scope){
  return visible(source)&&project.equals(source.optString("project"))
   &&(!source.has("scope")||scope.equals(source.optString("scope")))
   &&(scope.startsWith("conversation:")?scope.substring(13).equals(source.optString("conversation_id")):source.optString("conversation_id").isEmpty());
 }
 private static boolean recordMatches(JSONObject row,String project,String scope){
  return visible(row)&&project.equals(row.optString("project"))&&scope.equals(row.optString("scope"));
 }
 private static final class LineageIndex{
  final JSONObject snapshot;final java.util.Map<String,java.util.Map<String,Lineage>> scoped=new java.util.HashMap<>();
  LineageIndex(JSONObject snapshot){this.snapshot=snapshot;}
  Lineage forRecord(JSONObject row)throws Exception{
   if(!visible(row))return null;
   String project=row.getString("project"),scope=row.getString("scope"),key=project.length()+":"+project+scope;
   java.util.Map<String,Lineage> known=scoped.get(key);
   if(known==null){known=compute(project,scope);scoped.put(key,known);}
   return known.get(row.getString("id"));
  }
  private java.util.Map<String,Lineage> compute(String project,String scope)throws Exception{
   JSONObject records=snapshot.getJSONObject("records"),sources=snapshot.getJSONObject("sources");
   java.util.Map<String,JSONObject> relevant=new java.util.TreeMap<>();
   for(var it=records.keys();it.hasNext();){String id=it.next();JSONObject r=records.optJSONObject(id);if(recordMatches(r,project,scope)&&id.equals(r.optString("id")))relevant.put(id,r);}
   // Dependency-indexed source-backed closure. Cycles cannot establish
   // themselves without a separately admitted original source support.
   java.util.Map<String,Set<String>> outgoing=new java.util.HashMap<>();
   for(var entry:relevant.entrySet()){
    JSONArray supports=entry.getValue().optJSONArray("supports");
    for(int i=0;supports!=null&&i<supports.length();i++){JSONArray parentIds=supports.getJSONObject(i).optJSONArray("record_ids");
     for(int j=0;parentIds!=null&&j<parentIds.length();j++)outgoing.computeIfAbsent(parentIds.getString(j),ignored->new TreeSet<>()).add(entry.getKey());}
   }
   java.util.Map<String,Lineage> known=new java.util.HashMap<>();
   java.util.ArrayDeque<String> pending=new java.util.ArrayDeque<>(relevant.keySet());Set<String> enqueued=new HashSet<>(relevant.keySet());
   Runtime runtime=Runtime.getRuntime();long budget=Math.max(0,runtime.maxMemory()-(runtime.totalMemory()-runtime.freeMemory())),retained=0;
   while(!pending.isEmpty()){
    if(Thread.currentThread().isInterrupted())throw new InterruptedException("presence lineage cancelled");
    String id=pending.remove();enqueued.remove(id);JSONObject row=relevant.get(id);JSONArray supports=row.optJSONArray("supports");
    TreeSet<String> roots=new TreeSet<>(),parents=new TreeSet<>();
    for(int i=0;supports!=null&&i<supports.length();i++){
     JSONObject support=supports.getJSONObject(i);TreeSet<String> localRoots=new TreeSet<>(),localParents=new TreeSet<>();boolean complete=true;
     JSONArray sourceIds=support.optJSONArray("source_ids"),recordIds=support.optJSONArray("record_ids");
     for(int j=0;sourceIds!=null&&j<sourceIds.length();j++){String sourceId=sourceIds.getString(j);if(!scopeMatches(sources.optJSONObject(sourceId),project,scope)){complete=false;break;}localRoots.add(sourceId);}
     for(int j=0;complete&&recordIds!=null&&j<recordIds.length();j++){
      String parentId=recordIds.getString(j);Lineage parent=known.get(parentId);
      if(parent==null||parentId.equals(id)||parent.parents.contains(id)){complete=false;break;}
      localRoots.addAll(parent.roots);localParents.add(parentId);localParents.addAll(parent.parents);
     }
     if(complete&&!localRoots.isEmpty()){roots.addAll(localRoots);parents.addAll(localParents);}
    }
    Lineage prior=known.get(id);
    if(roots.isEmpty()||prior!=null&&prior.roots.equals(roots)&&prior.parents.equals(parents))continue;
    if(prior!=null){roots.addAll(prior.roots);parents.addAll(prior.parents);if(prior.roots.equals(roots)&&prior.parents.equals(parents))continue;}
    long growth=128;for(String r:roots)if(prior==null||!prior.roots.contains(r))growth+=96L+r.length()*2L;
    for(String parent:parents)if(prior==null||!prior.parents.contains(parent))growth+=96L+parent.length()*2L;
    if(growth>budget-retained)throw new IllegalStateException("shared presence lineage exceeds available managed memory");
    retained+=growth;known.put(id,new Lineage(roots,parents));
    for(String child:outgoing.getOrDefault(id,Set.of()))if(relevant.containsKey(child)&&enqueued.add(child))pending.add(child);
   }
   return known;
  }
 }
 static Proposal select(JSONObject snapshot,JSONArray reviewed,boolean quiet,Native adapter){return select(snapshot,reviewed,quiet,adapter,null);}
 static Proposal select(JSONObject snapshot,JSONArray reviewed,boolean quiet,Native adapter,Scope scope){
  if(scope!=null&&!scope.current())return null;
  if(quiet||snapshot==null||snapshot.has("error"))return null;
  try{
   JSONObject records=snapshot.optJSONObject("records");if(records==null)return null;LineageIndex lineage=new LineageIndex(snapshot);JSONArray descriptors=new JSONArray(),goals=new JSONArray();ArrayList<JSONObject> eligible=new ArrayList<>();
   for(var it=records.keys();it.hasNext();){JSONObject r=records.optJSONObject(it.next());if(!visible(r)||scope!=null&&!scope.allowsRecord(r)||!"world".equals(r.optString("category"))||r.optString("subject").isBlank()||r.optString("predicate").isBlank())continue;Object v=r.opt("value");if(v==null||JSONObject.NULL.equals(v))continue;eligible.add(r);}
   eligible.sort((a,b)->Long.compare(b.optLong("created_ms"),a.optLong("created_ms")));
   Runtime runtime=Runtime.getRuntime();long extent=0,available=Math.max(0,runtime.maxMemory()-(runtime.totalMemory()-runtime.freeMemory()));boolean complete=true;
   for(JSONObject r:eligible){TreeSet<String> roots=new TreeSet<>(),parents=new TreeSet<>();Lineage proof=lineage.forRecord(r);if(proof==null)continue;roots.addAll(proof.roots);parents.addAll(proof.parents);if(roots.isEmpty())continue;
    long required=r.toString().length()*8L+512;for(String root:roots)required+=128L+root.length()*4L;for(String parent:parents)required+=128L+parent.length()*4L;if(required>available-extent){complete=false;continue;}extent+=required;
    descriptors.put(new JSONObject().put("id",r.getString("id")).put("digest",digest(r)).put("project",r.getString("project")).put("scope",r.getString("scope")).put("subject",r.getString("subject")).put("predicate",r.getString("predicate")).put("epistemic",r.getString("epistemic")).put("observedMs",r.getLong("created_ms")).put("value",r.get("value")).put("sourceIds",new JSONArray(roots)).put("recordIds",new JSONArray(parents)));
   }
   JSONArray tasks=snapshot.optJSONArray("tasks");
   for(int i=0;tasks!=null&&i<tasks.length();i++){JSONObject t=tasks.optJSONObject(i);if(!ElysiumInitiative.visible(t)||scope!=null&&!scope.allowsTask(t)||!Set.of("queued","running","paused","blocked").contains(t.optString("status")))continue;JSONObject r=t.optJSONObject("request");if(r==null)continue;String conversation=r.optString("conversation_id",r.optString("conversationId",""));String text=r.optString("text",r.optString("objective",t.optString("objective","")));if(text.isBlank())continue;long required=text.length()*8L+512;if(required>available-extent){complete=false;continue;}extent+=required;
    String project=ElysiumInitiative.project(t),goalScope=conversation.isEmpty()?"project:"+project:"conversation:"+conversation;
    goals.put(new JSONObject().put("id",t.getString("id")).put("digest",digest(t)).put("project",project).put("scope",goalScope).put("priority",t.optLong("priority",0)).put("text",text));}
   if(descriptors.length()<2)return null;
   JSONObject v=adapter.reflect(new JSONObject().put("operation","cognition.presence.reflect").put("quiet",false).put("observedAtMs",snapshot.optLong("observed_at_ms",System.currentTimeMillis())).put("records",descriptors).put("goals",goals).put("actualHostSourceInventoryComplete",complete).put("grant",new JSONObject().put("memoryBytes",Math.max(1,available)).put("work",Math.max(1,available/1024))).put("reviewedPairPins",reviewed==null?new JSONArray():reviewed));
   if(v==null||!"asterion.control.shared-presence-reflection/1".equals(v.optString("schema"))||!Boolean.FALSE.equals(v.opt("externalEffectsAuthorized"))||!Boolean.FALSE.equals(v.opt("sourceFactsChanged")))return null;
   JSONObject result=v.optJSONObject("proposal");if(result==null||!Boolean.TRUE.equals(result.opt("reviewOnly")))return null;Proposal p=new Proposal(result.getString("pairPin"),result);return (scope==null?p.current(snapshot):p.scopedCurrent(snapshot,scope))?p:null;
  }catch(Exception unavailable){return null;}
 }
}
