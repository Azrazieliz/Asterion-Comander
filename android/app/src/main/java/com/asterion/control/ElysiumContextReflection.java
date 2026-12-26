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
 record Proposal(String pairPin,JSONObject result){
  boolean current(JSONObject snapshot){
   try{
    JSONObject records=snapshot.getJSONObject("records");JSONArray witnesses=result.getJSONArray("witnesses");if(witnesses.length()!=2)return false;
    for(int i=0;i<2;i++){
     JSONObject w=witnesses.getJSONObject(i),row=records.getJSONObject(w.getString("id"));
     if(!visible(row)||!w.getString("digest").equals(digest(row))||!w.getString("project").equals(row.optString("project"))||!w.getString("scope").equals(row.optString("scope")))return false;
     TreeSet<String> roots=new TreeSet<>(),parents=new TreeSet<>();
     if(!collect(snapshot,row,roots,parents,new HashSet<>(),0)||roots.isEmpty()||!new JSONArray(roots).toString().equals(w.getJSONArray("sourceIds").toString()))return false;
    }
    JSONObject goal=result.optJSONObject("linkedGoal");
    if(goal!=null){
     JSONArray tasks=snapshot.optJSONArray("tasks");boolean found=false;
     for(int i=0;tasks!=null&&i<tasks.length();i++){JSONObject t=tasks.optJSONObject(i);if(t!=null&&goal.getString("id").equals(t.optString("id"))&&ElysiumInitiative.visible(t)&&goal.getString("digest").equals(digest(t))){found=true;break;}}
     if(!found)return false;
    }return true;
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
 private static boolean collect(JSONObject snapshot,JSONObject row,TreeSet<String> roots,TreeSet<String> parents,Set<String> visiting,int depth)throws Exception{
  if(!visible(row)||depth>16||roots.size()+parents.size()>64||!visiting.add(row.getString("id")))return false;
  String project=row.optString("project"),scope=row.optString("scope");JSONArray supports=row.optJSONArray("supports");boolean found=false;
  for(int i=0;supports!=null&&i<supports.length();i++){
   JSONObject support=supports.getJSONObject(i);TreeSet<String> localRoots=new TreeSet<>(),localParents=new TreeSet<>();boolean complete=true;
   JSONArray sourceIds=support.optJSONArray("source_ids"),recordIds=support.optJSONArray("record_ids");
   for(int j=0;sourceIds!=null&&j<sourceIds.length();j++){
    String id=sourceIds.getString(j);JSONObject source=snapshot.getJSONObject("sources").optJSONObject(id);
    if(!visible(source)||!project.equals(source.optString("project"))||source.has("scope")&&!scope.equals(source.optString("scope"))||scope.startsWith("conversation:")&&!scope.substring(13).equals(source.optString("conversation_id"))||!scope.startsWith("conversation:")&&!source.optString("conversation_id").isEmpty()){complete=false;break;}localRoots.add(id);
   }
   for(int j=0;complete&&recordIds!=null&&j<recordIds.length();j++){
    String id=recordIds.getString(j);JSONObject parent=snapshot.getJSONObject("records").optJSONObject(id);
    if(parent==null||!project.equals(parent.optString("project"))||!scope.equals(parent.optString("scope"))||!collect(snapshot,parent,localRoots,localParents,visiting,depth+1)){complete=false;break;}localParents.add(id);
   }
   if(complete&&!localRoots.isEmpty()){roots.addAll(localRoots);parents.addAll(localParents);found=true;}
  }visiting.remove(row.getString("id"));return found&&roots.size()+parents.size()<=64;
 }
 static Proposal select(JSONObject snapshot,JSONArray reviewed,boolean quiet,Native adapter){
  if(quiet||snapshot==null||snapshot.has("error"))return null;
  try{
   JSONObject records=snapshot.optJSONObject("records");if(records==null)return null;JSONArray descriptors=new JSONArray(),goals=new JSONArray();ArrayList<JSONObject> eligible=new ArrayList<>();
   for(var it=records.keys();it.hasNext();){JSONObject r=records.optJSONObject(it.next());if(!visible(r)||!"world".equals(r.optString("category"))||r.optString("subject").isBlank()||r.optString("predicate").isBlank())continue;Object v=r.opt("value");if(!(v instanceof String||v instanceof Number||v instanceof Boolean)||v.toString().length()>200)continue;eligible.add(r);}
   eligible.sort((a,b)->Long.compare(b.optLong("created_ms"),a.optLong("created_ms")));
   for(JSONObject r:eligible){if(descriptors.length()>=256)break;TreeSet<String> roots=new TreeSet<>(),parents=new TreeSet<>();if(!collect(snapshot,r,roots,parents,new HashSet<>(),0)||roots.isEmpty())continue;
    descriptors.put(new JSONObject().put("id",r.getString("id")).put("digest",digest(r)).put("project",r.getString("project")).put("scope",r.getString("scope")).put("subject",r.getString("subject")).put("predicate",r.getString("predicate")).put("epistemic",r.getString("epistemic")).put("observedMs",r.getLong("created_ms")).put("value",r.get("value")).put("sourceIds",new JSONArray(roots)).put("recordIds",new JSONArray(parents)));
   }
   JSONArray tasks=snapshot.optJSONArray("tasks");
   for(int i=0;tasks!=null&&i<tasks.length()&&goals.length()<64;i++){JSONObject t=tasks.optJSONObject(i);if(!ElysiumInitiative.visible(t)||!Set.of("queued","running","paused","blocked").contains(t.optString("status")))continue;JSONObject r=t.optJSONObject("request");if(r==null)continue;String conversation=r.optString("conversation_id",r.optString("conversationId",""));String text=r.optString("text",r.optString("objective",t.optString("objective","")));if(text.isBlank()||text.length()>4096)continue;
    String project=ElysiumInitiative.project(t),scope=conversation.isEmpty()?"project:"+project:"conversation:"+conversation;
    goals.put(new JSONObject().put("id",t.getString("id")).put("digest",digest(t)).put("project",project).put("scope",scope).put("priority",t.optLong("priority",0)).put("text",text));}
   if(descriptors.length()<2)return null;
   JSONObject v=adapter.reflect(new JSONObject().put("operation","cognition.presence.reflect").put("quiet",false).put("observedAtMs",snapshot.optLong("observed_at_ms",System.currentTimeMillis())).put("records",descriptors).put("goals",goals).put("reviewedPairPins",reviewed==null?new JSONArray():reviewed));
   if(v==null||!"asterion.control.shared-presence-reflection/1".equals(v.optString("schema"))||!Boolean.FALSE.equals(v.opt("externalEffectsAuthorized"))||!Boolean.FALSE.equals(v.opt("sourceFactsChanged")))return null;
   JSONObject result=v.optJSONObject("proposal");if(result==null||!Boolean.TRUE.equals(result.opt("reviewOnly")))return null;Proposal p=new Proposal(result.getString("pairPin"),result);return p.current(snapshot)?p:null;
  }catch(Exception unavailable){return null;}
 }
}
