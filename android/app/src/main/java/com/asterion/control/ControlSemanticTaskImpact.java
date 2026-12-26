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
            Set<String> roots=strings(req.optJSONArray("sourceDependencies"));
            for(String field:new String[]{"source_id","sourceId","originalProgramSource","utteranceSource"})
                if(utterance(req.optString(field)))roots.add(req.getString(field));
            if(ControlNativeCognition.OPERATION.equals(req.opt("operation"))||"cognition.interact".equals(req.opt("operation")))
                try{roots.add(ControlNativeCognition.sourceIdentity(req));}catch(Exception malformed){}
            for(String root:roots)sourced.computeIfAbsent(project+"\n"+root,k->new HashSet<>()).add(id);
            Set<String> parents=strings(row.optJSONArray("dependencies"));parents.addAll(strings(req.optJSONArray("hostEvidenceTaskDependencies")));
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
