package com.asterion.control;

import org.json.JSONArray;
import org.json.JSONObject;
import java.util.ArrayDeque;
import java.util.HashMap;
import java.util.HashSet;
import java.util.Map;
import java.util.Set;
import java.util.TreeMap;

/** Live projection linking native semantic reassessments to exact original
 * Work and dependent Work. No secondary memory, result rewrite, execution,
 * or guess based on matching task labels. Source retirement removes notices. */
final class ControlSemanticTaskImpact {
    private static final String SCHEMA="asterion.control.source-semantic-task-continuity/1";
    private ControlSemanticTaskImpact(){}
    private static boolean utterance(String v){return v!=null&&v.matches("utterance:[0-9a-f]{64}");}
    private static Set<String> strings(JSONArray rows){
        Set<String> out=new HashSet<>();if(rows!=null)for(int i=0;i<rows.length();i++)if(rows.opt(i) instanceof String s)out.add(s);return out;
    }
    private static boolean currentSource(JSONObject source,String project){
        return source!=null&&project.equals(source.opt("project"))&&!source.optBoolean("revoked",false);
    }
    private static boolean valid(JSONObject u,JSONObject record,Set<String> roots,JSONObject sources,String project){
        if(u==null||!SCHEMA.equals(u.opt("schema"))||!Boolean.TRUE.equals(u.opt("reassessmentRequired"))
            ||!Boolean.FALSE.equals(u.opt("originalObjectiveModified"))||!Boolean.FALSE.equals(u.opt("artifactModified"))
            ||!Boolean.FALSE.equals(u.opt("actualExecutionPerformed"))||!Boolean.FALSE.equals(u.opt("externalEffectsAuthorized")))return false;
        String old=u.optString("taskSource"),fresh=u.optString("newEvidenceSource");
        return utterance(old)&&utterance(fresh)&&!old.equals(fresh)&&old.equals(record.opt("taskSource"))&&
            u.optString("taskIdentity").equals(record.optString("taskIdentity"))&&roots.contains(old)&&roots.contains(fresh)&&
            currentSource(sources.optJSONObject(old),project)&&currentSource(sources.optJSONObject(fresh),project);
    }
    static boolean requiresReview(JSONObject task){
        JSONObject impact=task==null?null:task.optJSONObject("semanticReassessment");
        return impact!=null&&"asterion.control.live-semantic-work-impact/1".equals(impact.opt("schema"))&&Boolean.TRUE.equals(impact.opt("reassessmentRequired"))&&Boolean.TRUE.equals(impact.opt("originalResultPreserved"))&&Boolean.FALSE.equals(impact.opt("automaticallyExecuted"));
    }
    private static JSONObject ownerStatement(JSONObject original,String project,String id)throws Exception{
        if(!currentSource(original,project)||!id.equals(original.opt("id"))||!"conversation".equals(original.opt("kind"))||original.optLong("expiry_ms",Long.MAX_VALUE)<=System.currentTimeMillis()||original.optString("conversation_id").isBlank()||!(original.opt("text") instanceof String text)||text.isBlank()||!ControlReviewedEvidence.sha(text).equals(original.opt("sha256")))throw new SecurityException("Original owner statement is no longer available.");
        return new JSONObject().put("source",id).put("conversation",original.getString("conversation_id")).put("text",text).put("sha256",original.getString("sha256"));
    }
    private static Set<String> taskSources(JSONObject request){
        Set<String> roots=strings(request.optJSONArray("sourceDependencies"));
        for(String field:new String[]{"source_id","sourceId","originalProgramSource","utteranceSource"})if(utterance(request.optString(field)))roots.add(request.optString(field));
        if(ControlNativeCognition.OPERATION.equals(request.opt("operation"))||"cognition.interact".equals(request.opt("operation")))try{roots.add(ControlNativeCognition.sourceIdentity(request));}catch(Exception malformed){}
        return roots;
    }
    private static Set<String> taskParents(JSONObject row,JSONObject request){Set<String> parents=strings(row.optJSONArray("dependencies"));parents.addAll(strings(request.optJSONArray("hostEvidenceTaskDependencies")));return parents;}
    private static boolean currentTaskLink(JSONArray tasks,String taskId,String project,String original){
        Map<String,JSONObject> byId=new HashMap<>();Set<String> duplicates=new HashSet<>();
        for(int i=0;tasks!=null&&i<tasks.length();i++){JSONObject row=tasks.optJSONObject(i);if(row==null||!ControlTaskIdentity.valid(row.optString("id")))continue;String id=row.optString("id");if(byId.put(id,row)!=null)duplicates.add(id);}
        ArrayDeque<String> queue=new ArrayDeque<>();Set<String> seen=new HashSet<>();queue.add(taskId);
        while(!queue.isEmpty()){String id=queue.removeFirst();if(!seen.add(id)||duplicates.contains(id))continue;JSONObject row=byId.get(id),request=row==null?null:row.optJSONObject("request");
            if(!ElysiumInitiative.visible(row)||request==null||!project.equals(request.optString("project","General")))continue;
            if(taskSources(request).contains(original))return true;queue.addAll(taskParents(row,request));
        }return false;
    }
    /** Owner-opened explanation of the exact current native appraisal. The
     * stable task remains intact; neither a different task nor a newer
     * correction is substituted for the one that was selected. No result or
     * authority is made from the native interpretation of the correction. */
    static JSONObject review(JSONObject state,String taskId,String markerDigest)throws Exception{
        if(state==null||state.has("error")||!ControlTaskIdentity.valid(taskId)||!NexusLibraryProtocol.sha(markerDigest))throw new SecurityException("The selected Work impact is unavailable.");
        JSONArray tasks=state.optJSONArray("tasks");JSONObject task=null;
        for(int i=0;tasks!=null&&i<tasks.length();i++){JSONObject row=tasks.optJSONObject(i);if(row==null||!taskId.equals(row.opt("id")))continue;if(task!=null)throw new SecurityException("Work identity is not unique.");task=row;}
        if(task==null||!ElysiumInitiative.visible(task)||!requiresReview(task))throw new SecurityException("The original affected Work is no longer available.");
        JSONObject impact=task.getJSONObject("semanticReassessment"),request=task.getJSONObject("request");String project=request.optString("project","General");
        if(!markerDigest.equals(ControlCognitiveTasks.requestSha256(impact))||project.isBlank()||task.optLong("createdAt",0)<=0||task.optString("operation").isBlank())throw new SecurityException("The selected source correction changed.");
        JSONObject records=state.getJSONObject("records"),sources=state.getJSONObject("sources"),record=records.optJSONObject(impact.getString("contextRecord"));
        if(record==null||!record.optBoolean("active",true)||!project.equals(record.opt("project"))||!"native_semantic_context".equals(record.opt("predicate"))||!ControlNativeCognition.SCHEMA.equals(record.opt("native_origin"))||!impact.getString("contextRecord").equals(record.opt("id"))||!("conversation:"+record.optString("subject")).equals(record.opt("scope")))throw new SecurityException("The exact source context is no longer current.");
        JSONObject context=record.getJSONObject("value");Set<String> roots=strings(context.optJSONArray("sourceDependencies"));
        JSONArray entries=context.getJSONObject("discourse").getJSONArray("sourceSemanticTaskContinuity");JSONObject update=null;
        for(int i=0;i<entries.length();i++){JSONObject entry=entries.getJSONObject(i),candidate=entry.optJSONObject("lastReassessment");
            if(!valid(candidate,entry,roots,sources,project)||!impact.getString("taskSource").equals(candidate.opt("taskSource"))||!impact.getString("correctionSource").equals(candidate.opt("newEvidenceSource"))||!impact.getString("sourceUpdateDigest").equals(ControlCognitiveTasks.requestSha256(candidate)))continue;
            if(update!=null)throw new SecurityException("The native source reassessment is not unique.");update=candidate;
        }
        if(update==null)throw new SecurityException("The original native reassessment is no longer retained.");
        String old=update.getString("taskSource"),fresh=update.getString("newEvidenceSource");
        if(!currentTaskLink(tasks,taskId,project,old))throw new SecurityException("The selected Work no longer depends on the original source.");
        JSONObject result=task.optJSONObject("result");boolean hasResult=task.has("result")&&!task.isNull("result");String resultDigest=result==null?"":ControlCognitiveTasks.requestSha256(result);
        JSONObject view=new JSONObject().put("taskId",taskId).put("createdAt",task.getLong("createdAt")).put("operation",task.getString("operation")).put("project",project)
            .put("originalWorkObjective",task.optString("objective","Native Work")).put("originalRecordedStatus",task.getString("status")).put("markerDigest",markerDigest)
            .put("resultDigest",resultDigest).put("originalResultRecorded",hasResult).put("originalResultIdentity",hasResult?ControlCognitiveTasks.requestSha256(new JSONObject().put("result",task.get("result"))):"").put("workConversation",request.optString("conversation_id",""))
            .put("originalStatement",ownerStatement(sources.optJSONObject(old),project,old))
            .put("correctiveStatement",ownerStatement(sources.optJSONObject(fresh),project,fresh)).put("nativeReassessment",update)
            .put("originalResultModified",false).put("newExecutionAuthorized",false);
        return view.put("reviewDigest",ControlCognitiveTasks.requestSha256(view));
    }
    /** A literal source phrase can be presented only when the native
     * recorded UTF-8 byte extent actually matches the retained original
     * owner statement. Other native expressions stay attributed mechanisms. */
    static String exactConditionExcerpt(JSONObject change,JSONObject original){
        JSONObject scope=change.optJSONObject("actualOriginalConditionScope");
        if(scope==null||!original.optString("source").equals(scope.opt("source"))||!(scope.opt("originalText") instanceof String excerpt)||excerpt.isBlank())return "";
        JSONArray span=scope.optJSONArray("sourceSpan");if(span==null||span.length()!=2)return "";
        byte[] source=original.optString("text").getBytes(java.nio.charset.StandardCharsets.UTF_8),fragment=excerpt.getBytes(java.nio.charset.StandardCharsets.UTF_8);
        int a=span.optInt(0,-1),b=span.optInt(1,-1);
        return a>=0&&b>a&&b<=source.length&&b-a==fragment.length&&java.util.Arrays.equals(source,a,b,fragment,0,fragment.length)?excerpt:"";
    }
    private record Impact(String project,String context,String original,String correction,long observed,JSONObject update){}
    static JSONObject project(JSONObject state,JSONArray tasks)throws Exception{
        JSONObject records=state.optJSONObject("records"),sources=state.optJSONObject("sources");
        if(tasks!=null)for(int i=0;i<tasks.length();i++){JSONObject row=tasks.optJSONObject(i);if(row!=null)row.remove("semanticReassessment");}
        if(records==null||sources==null||tasks==null)return new JSONObject().put("affectedWorkCount",0);
        Map<String,Impact> bySource=new TreeMap<>();
        for(var it=records.keys();it.hasNext();){
            JSONObject row=records.optJSONObject(it.next());if(row==null||!row.optBoolean("active",true)||
                !"native_semantic_context".equals(row.opt("predicate"))||!ControlNativeCognition.SCHEMA.equals(row.opt("native_origin")))continue;
            String project=row.optString("project"),conversation=row.optString("subject");
            if(project.isBlank()||conversation.isBlank()||!("conversation:"+conversation).equals(row.opt("scope")))continue;
            JSONObject context=row.optJSONObject("value"),disc=context==null?null:context.optJSONObject("discourse");
            JSONArray entries=disc==null?null:disc.optJSONArray("sourceSemanticTaskContinuity");
            Set<String> roots=context==null?Set.of():strings(context.optJSONArray("sourceDependencies"));
            for(int i=0;entries!=null&&i<entries.length();i++){
                JSONObject entry=entries.optJSONObject(i),update=entry==null?null:entry.optJSONObject("lastReassessment");
                if(entry==null||!valid(update,entry,roots,sources,project))continue;
                String original=update.getString("taskSource"),key=project+"\n"+original;
                Impact impact=new Impact(project,row.getString("id"),original,update.getString("newEvidenceSource"),row.optLong("created_ms"),update);
                Impact prior=bySource.get(key);if(prior==null||prior.observed()<impact.observed()||
                    prior.observed()==impact.observed()&&prior.context().compareTo(impact.context())<0)bySource.put(key,impact);
            }
        }
        // Build exact original source and Work-dependency indexes once. Preserve
        // project scope; task labels and lexical resemblance confer no linkage.
        Map<String,JSONObject> byId=new HashMap<>();
        Map<String,Set<String>> sourced=new HashMap<>(),children=new HashMap<>();
        for(int i=0;i<tasks.length();i++){
            JSONObject row=tasks.optJSONObject(i),req=row==null?null:row.optJSONObject("request");
            if(row==null||req==null||row.optBoolean("deletionPending",false))continue;
            String id=row.optString("id"),project=req.optString("project","General");if(id.isBlank()||project.isBlank())continue;
            byId.put(id,row);
            for(String root:taskSources(req))sourced.computeIfAbsent(project+"\n"+root,k->new HashSet<>()).add(id);
            Set<String> parents=taskParents(row,req);
            for(String parent:parents)children.computeIfAbsent(project+"\n"+parent,k->new HashSet<>()).add(id);
        }
        Map<String,Impact> impactByTask=new HashMap<>();
        for(Impact impact:bySource.values()){
            Set<String> seen=new HashSet<>();ArrayDeque<String> queue=new ArrayDeque<>(sourced.getOrDefault(impact.project()+"\n"+impact.original(),Set.of()));
            while(!queue.isEmpty()){
                String id=queue.removeFirst();if(!seen.add(id)||!byId.containsKey(id))continue;
                Impact old=impactByTask.get(id);if(old==null||old.observed()<impact.observed())impactByTask.put(id,impact);
                queue.addAll(children.getOrDefault(impact.project()+"\n"+id,Set.of()));
            }
        }
        // This is a read-side appraisal, not a second result or a task state transition.
        for(var entry:impactByTask.entrySet()){
            Impact impact=entry.getValue();JSONObject row=byId.get(entry.getKey());
            row.put("semanticReassessment",new JSONObject().put("schema","asterion.control.live-semantic-work-impact/1")
                .put("contextRecord",impact.context()).put("taskSource",impact.original()).put("correctionSource",impact.correction())
                .put("sourceUpdateDigest",ControlCognitiveTasks.requestSha256(impact.update()))
                .put("reassessmentRequired",true).put("originalResultPreserved",true).put("automaticallyExecuted",false));
        }
        return new JSONObject().put("affectedWorkCount",impactByTask.size()).put("currentReassessmentRequired",!impactByTask.isEmpty())
            .put("sourceContextCount",bySource.size()).put("originalTasksModified",false).put("externalEffectsAuthorized",false);
    }
}
