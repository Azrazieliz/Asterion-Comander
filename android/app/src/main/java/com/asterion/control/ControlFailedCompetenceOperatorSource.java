package com.asterion.control;
import org.json.*;
import java.util.*;
import java.nio.charset.StandardCharsets;
/** A selected actual failed native Work contributes only original program
 * structure and typed interface to abstraction discovery, never old cases,
 * expected outputs, provider claims or execution authority. */
final class ControlFailedCompetenceOperatorSource {
    static final String KIND="failed-competence-construction";
    private ControlFailedCompetenceOperatorSource(){}
    private static String pin(JSONObject x)throws Exception{return ControlCognitiveTasks.requestSha256(x);}
    private static String sha(String x)throws Exception{return NexusLibraryProtocol.hash(x.getBytes(StandardCharsets.UTF_8));}
    private static void add(Set<String> pins,Object p){if(p instanceof String&&NexusLibraryProtocol.sha((String)p))pins.add((String)p);}
    private static void upstream(Set<String> pins,JSONObject row){if(row==null)return;add(pins,row.opt("sourceSha256"));JSONArray a=row.optJSONArray("originalIndependentWitnessSha256s");for(int i=0;a!=null&&i<a.length();i++)add(pins,a.opt(i));}
    private static void types(JSONObject out,JSONObject shape,String path)throws Exception{if(shape==null)return;String k=shape.optString("kind");if("record".equals(k))k="object";if(Set.of("integer","number","boolean","string","object","array").contains(k))out.put(path,k);JSONObject fields=shape.optJSONObject("fields");if(fields!=null)for(var keys=fields.keys();keys.hasNext();){String key=keys.next();JSONObject field=fields.optJSONObject(key);if(field!=null&&!field.optBoolean("nullable")&&!field.optBoolean("optional"))types(out,field,path+"/"+key.replace("~","~0").replace("/","~1"));}}
    static boolean supports(JSONObject full){return ControlCompetenceAcquisitionWork.supportsRevision(full);}
    static JSONObject select(ControlCognitiveTasks tasks,String project,String conversation,String id,String resultPin)throws Exception{
        ControlCompetenceAcquisitionWork.PriorFailure failure=ControlCompetenceAcquisitionWork.priorFailure(tasks,project,conversation,new JSONObject().put("taskId",id).put("resultPin",resultPin));
        JSONObject task=tasks.task(id),full=task.getJSONObject("result"),r=full.optJSONObject("nativeContinuationResult");if(r==null)r=full;
        if("original-goal-study-component-acquisition-unqualified".equals(r.optString("state")))r=r.getJSONObject("nextOriginalStudyRequirement");
        JSONObject b=failure.receipt().getJSONObject("body"),program=b.getJSONObject("failedExecutable").getJSONObject("program"),mapping=r.getJSONObject("selectedMapping");
        JSONObject originalScope=b.getJSONObject("failedExecutable").getJSONObject("exactOriginalConstructionScope").getJSONObject("body");
        if(!"asterion.control.failed-native-program-original-construction-scope/1".equals(originalScope.optString("schema"))||!originalScope.optBoolean("allOriginalConstructionAndOperatorSourcesPinned")||!Boolean.FALSE.equals(originalScope.opt("priorIndependentOutcomeValuesIncluded")))throw new SecurityException("The selected failed executable lacks original construction scope.");
        TreeSet<String> witnesses=new TreeSet<>(),held=new TreeSet<>();JSONArray original=originalScope.getJSONArray("originalConstructionContentPins");for(int i=0;i<original.length();i++)add(witnesses,original.opt(i));
        for(String key:new String[]{"previousFitTable","previousEvaluationTable"})upstream(witnesses,b.optJSONObject(key));
        for(String key:new String[]{"previousFitTables","previousEvaluationTables"}){JSONArray rows=b.optJSONArray(key);for(int i=0;rows!=null&&i<rows.length();i++)upstream(witnesses,rows.getJSONObject(i));}
        upstream(held,b.optJSONObject("previousEvaluationTable"));JSONArray eval=b.optJSONArray("previousEvaluationTables");for(int i=0;eval!=null&&i<eval.length();i++)upstream(held,eval.getJSONObject(i));if(witnesses.isEmpty()||held.isEmpty())throw new SecurityException("Original construction and held sources must remain distinct and pinned.");
        JSONObject inputTypes=new JSONObject();JSONArray roles=mapping.getJSONArray("inputRoles");for(int i=0;i<roles.length();i++){JSONObject role=roles.getJSONObject(i);types(inputTypes,role.optJSONObject("shape"),"/"+role.getString("role").replace("~","~0").replace("/","~1"));}
        JSONObject source=new JSONObject().put("schema","asterion.control.failed-competence-original-program-abstraction-source/1").put("program",program)
            .put("inputTypes",inputTypes).put("originalGoalDomainIdentity",sha(b.getString("originalObjective")))
            .put("originalFailedProgramDigest",b.getJSONObject("failedExecutable").getString("programDigest"))
            .put("originalFailureLearningReceiptDigest",failure.receipt().getString("digest")).put("originalHeldSourceWitnessPins",new JSONArray(held))
            .put("historicalBehaviorLabelsIncluded",false).put("abstractCandidateOnly",true).put("externalEffectsAuthorized",false);
        String text=source.toString(),scope=pin(new JSONObject().put("taskId",id).put("resultPin",resultPin).put("projectionSha256",sha(text)).put("originalIndependentWitnessSha256s",new JSONArray(witnesses)));
        return new JSONObject().put("sourceId","failed-competence-operator:"+id+":"+scope).put("sourceKind","reviewed-failed-competence-construction")
            .put("scopeDigest",scope).put("name","Original failed native computation structure").put("sourceJson",text)
            .put("originalIndependentWitnessSha256s",new JSONArray(witnesses)).put("sourceDependencies",failure.sourceDependencies()).put("hostEvidenceTaskDependencies",failure.taskDependencies());
    }
}
