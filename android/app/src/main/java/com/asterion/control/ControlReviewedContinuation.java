package com.asterion.control;

import org.json.JSONArray;
import org.json.JSONObject;

/** Exact source-grounded Chat context, stored only by the encrypted history
 * owner after a delivered history-enabled turn. The original model and
 * specialist source bodies are not duplicated. Temporary image permissions
 * cannot be revived by a saved context. */
final class ControlReviewedContinuation {
    private static final String SCHEMA="asterion.control.reviewed-continuation/1";
    private ControlReviewedContinuation(){}
    /** One successful observed entry query may keep its exact source focus
     * for the next turn. The receipt is an inert re-admission index, not a new
     * world fact, a plan, or permission to operate on the repository. */
    static JSONObject entryFocusFromResult(JSONObject result){
        try{
            JSONObject context=result.optJSONObject("context"),answers=result.optJSONObject("answers");
            if(context==null||answers==null||!"supported".equals(answers.opt("status"))||
                !Boolean.FALSE.equals(result.opt("externalEffectsAuthorized"))||
                !Boolean.TRUE.equals(answers.opt("closureComplete")))return null;
            JSONArray solutions=answers.optJSONArray("solutions"),bases=context.getJSONObject("knowledge").getJSONArray("bases");
            JSONObject chosen=null;
            for(int i=0;solutions!=null&&i<solutions.length();i++){
                JSONArray evidence=solutions.getJSONObject(i).getJSONArray("evidence");
                for(int j=0;j<evidence.length();j++){
                    JSONObject witness=evidence.getJSONObject(j),atom=witness.optJSONObject("atom");JSONArray sources=witness.optJSONArray("sources");
                    if(atom==null||!"entry_selector".equals(atom.opt("predicate"))||!Boolean.FALSE.equals(atom.opt("negative"))||
                        !"observed".equals(witness.opt("epistemic"))||!Boolean.TRUE.equals(witness.opt("supportsRequestedPolarity"))||
                        sources==null||sources.length()!=1||!sources.getString(0).matches("reviewed-repository:[0-9a-f]{64}"))continue;
                    JSONArray args=atom.getJSONArray("arguments");String root=sources.getString(0);
                    if(args.length()!=2||!(args.opt(0) instanceof String entity)||!entity.startsWith(root+":entry:")||args.optJSONObject(1)==null)continue;
                    String atomDigest=ControlCognitiveTasks.requestSha256(atom);
                    for(int k=0;k<bases.length();k++){
                        JSONObject fact=bases.getJSONObject(k);JSONArray fs=fact.optJSONArray("sources");
                        if(!"observed".equals(fact.opt("epistemic"))||fs==null||fs.length()!=1||!root.equals(fs.opt(0))||
                            !atomDigest.equals(ControlCognitiveTasks.requestSha256(fact.getJSONObject("atom"))))continue;
                        JSONObject current=new JSONObject().put("schema","asterion.control.reviewed-entry-focus/1").put("sourceRoot",root)
                            .put("entryEntity",entity).put("selectorDigest",ControlCognitiveTasks.requestSha256(args.getJSONObject(1)))
                            .put("witnessFactId",fact.getString("id"));
                        if(chosen!=null&&!ControlCognitiveTasks.requestSha256(chosen).equals(ControlCognitiveTasks.requestSha256(current)))return null;
                        chosen=current;
                    }
                }
            }
            return chosen;
        }catch(Exception unavailable){return null;}
    }
    static java.util.Set<String> reviewedEntryFocusRoots(JSONObject context){
        try{
            JSONObject focus=context==null?null:context.optJSONObject("reviewedEntryFocus");
            if(focus==null||!"asterion.control.reviewed-entry-focus/1".equals(focus.opt("schema")))return java.util.Set.of();
            String root=focus.getString("sourceRoot"),entity=focus.getString("entryEntity");
            if(!root.matches("reviewed-repository:[0-9a-f]{64}")||!entity.startsWith(root+":entry:"))return java.util.Set.of();
            JSONArray dependencies=context.getJSONArray("sourceDependencies");boolean admitted=false;
            for(int i=0;i<dependencies.length();i++)admitted|=root.equals(dependencies.opt(i));
            if(!admitted)return java.util.Set.of();
            JSONArray bases=context.getJSONObject("knowledge").getJSONArray("bases");
            for(int i=0;i<bases.length();i++){
                JSONObject fact=bases.getJSONObject(i),atom=fact.getJSONObject("atom");
                JSONArray sources=fact.optJSONArray("sources"),args=atom.optJSONArray("arguments");
                if(focus.getString("witnessFactId").equals(fact.opt("id"))&&"observed".equals(fact.opt("epistemic"))&&
                    "entry_selector".equals(atom.opt("predicate"))&&Boolean.FALSE.equals(atom.opt("negative"))&&sources!=null&&
                    sources.length()==1&&root.equals(sources.opt(0))&&args!=null&&args.length()==2&&entity.equals(args.opt(0))&&
                    args.optJSONObject(1)!=null&&focus.getString("selectorDigest").equals(ControlCognitiveTasks.requestSha256(args.getJSONObject(1))))
                    return java.util.Set.of(root);
            }
        }catch(Exception unavailable){/* No stale or fabricated focus is reopened. */}
        return java.util.Set.of();
    }
    private static boolean covered(JSONObject context,JSONObject pins){
        JSONArray dependencies=context.optJSONArray("sourceDependencies");
        if(dependencies==null||pins.length()!=4||pins.optJSONArray("backing")==null)return false;
        java.util.HashSet<String> roots=new java.util.HashSet<>();
        for(String field:new String[]{"project","work","repositories"}){
            JSONArray rows=pins.optJSONArray(field);if(rows==null)return false;
            for(int i=0;i<rows.length();i++){
                JSONObject row=rows.optJSONObject(i);if(row==null)return false;
                if("repositories".equals(field)){
                    JSONArray repoRoots=row.optJSONArray("sourceRoots");if(repoRoots==null)return false;
                    for(int j=0;j<repoRoots.length();j++)if(repoRoots.opt(j) instanceof String root)roots.add(root);else return false;
                }else if(row.opt("sourceRoot") instanceof String root)roots.add(root);else return false;
            }
        }
        // These backing roots are recomputed by the original selected Work
        // owner on restore, never interpreted as extra selected source content.
        JSONArray backing=pins.optJSONArray("backing");
        for(int i=0;i<backing.length();i++){
            if(!(backing.opt(i) instanceof String root)||root.isBlank())return false;
            if(root.startsWith("reviewed-work:")&&pins.optJSONArray("work").length()>0)roots.add(root);
        }
        for(int i=0;i<dependencies.length();i++){
            if(!(dependencies.opt(i) instanceof String source)||source.isBlank())return false;
            // Captured image facts remain live only for the existing volatile
            // turn. There is no durable original-frame permission to reopen.
            if(ControlSourceVisualObjectiveEvidence.transientSourceRoot(source)||source.startsWith("reviewed-work-status:")||source.startsWith("reviewed-connection-status:"))return false;
            if((source.startsWith("reviewed-project:")||source.startsWith("reviewed-repository:")||source.startsWith("reviewed-work:"))&&!roots.contains(source))return false;
        }
        return true;
    }
    static JSONObject create(String project,String conversation,String reply,JSONObject context,JSONObject pins)throws Exception{
        return create(project,conversation,reply,context,pins,null);
    }
    /** The optional search proposal is a verified native consequence of the
     * exact delivered context, not a parsed quotation or execution grant. */
    static JSONObject create(String project,String conversation,String reply,JSONObject context,JSONObject pins,JSONObject nativeResult)throws Exception{
        if(context==null||pins==null||project==null||project.isBlank()||conversation==null||conversation.isBlank()||reply==null||reply.isBlank()||
            context.optJSONObject("knowledge")==null||context.optJSONObject("selfModel")==null||context.optString("modelRevision").isBlank()||!covered(context,pins))return null;
        JSONObject retained=new JSONObject(context.toString());
        // Retained model and Work references are resolved by the original owner.
        retained.remove("model");
        JSONObject body=new JSONObject().put("schema",SCHEMA).put("project",project).put("conversation",conversation).put("replyId",reply)
            .put("context",retained).put("pins",new JSONObject(pins.toString()));
        if(nativeResult!=null){
            String research=ControlCognitivePresentation.nativeResearchQuery(nativeResult);
            JSONObject actual=nativeResult.optJSONObject("context");
            if(research!=null&&actual!=null&&ControlCognitiveTasks.requestSha256(context).equals(ControlCognitiveTasks.requestSha256(actual))){
                body.put("researchQuery",AssistantResearchPlan.query(research));
                String question=ControlCognitivePresentation.nativeResearchQuestionSha256(nativeResult);
                if(!question.isEmpty())body.put("researchQuestionSha256",question);
            }
        }
        return new JSONObject().put("body",body).put("digest",ControlCognitiveTasks.requestSha256(body));
    }
    /** The encrypted context's reverse-dependency index uses only opaque
     * hashes of actual immutable source/task/record identities. */
    static java.util.Set<String> dependencies(JSONObject record)throws Exception{
        JSONObject body=record.getJSONObject("body"),context=body.getJSONObject("context"),pins=body.getJSONObject("pins");
        java.util.TreeSet<String> ids=new java.util.TreeSet<>();
        JSONArray sources=context.getJSONArray("sourceDependencies");
        for(int i=0;i<sources.length();i++)ids.add(sources.getString(i));
        for(String field:new String[]{"reviewedCanonicalRecord","reviewedNativeModelTaskId","retainedLanguageModelSource"}){
            String id=context.optString(field,"");if(!id.isBlank())ids.add(id);
        }
        for(String field:new String[]{"reviewedProjectClaimPins","projectKnowledgePins"}){
            JSONArray claims=context.optJSONArray(field);
            for(int i=0;claims!=null&&i<claims.length();i++){
                JSONObject claim=claims.getJSONObject(i);
                for(String key:new String[]{"recordId","sourceRoot","sourceId"}){String id=claim.optString(key,"");if(!id.isBlank())ids.add(id);}
            }
        }
        JSONObject discourse=context.optJSONObject("discourse");JSONArray records=discourse==null?null:discourse.optJSONArray("record_ids");
        for(int i=0;records!=null&&i<records.length();i++)ids.add(records.getString(i));
        for(String field:new String[]{"project","work","repositories"}){
            JSONArray rows=pins.getJSONArray(field);
            for(int i=0;i<rows.length();i++){
                JSONObject row=rows.getJSONObject(i);
                for(String key:new String[]{"taskId","sourceRoot","originalRoot"}){String id=row.optString(key,"");if(!id.isBlank())ids.add(id);}
                JSONArray roots=row.optJSONArray("sourceRoots");for(int j=0;roots!=null&&j<roots.length();j++)ids.add(roots.getString(j));
                JSONArray qualifications=row.optJSONArray("qualifiedExperienceIds");for(int j=0;qualifications!=null&&j<qualifications.length();j++)ids.add(qualifications.getString(j));
            }
        }
        JSONArray backing=pins.getJSONArray("backing");for(int i=0;i<backing.length();i++)ids.add(backing.getString(i));
        return ids;
    }
    static JSONObject validate(JSONObject record,String project,String conversation,String reply)throws Exception{
        if(record==null||record.length()!=2)return null;
        JSONObject body=record.optJSONObject("body");
        if(body==null||body.length()!=6+(body.has("researchQuery")?1:0)+(body.has("researchQuestionSha256")?1:0)||
            body.has("researchQuestionSha256")&&(!body.has("researchQuery")||!body.optString("researchQuestionSha256").matches("[0-9a-f]{64}"))||
            !SCHEMA.equals(body.opt("schema"))||!project.equals(body.opt("project"))||
            !conversation.equals(body.opt("conversation"))||!reply.equals(body.opt("replyId"))||
            !(record.opt("digest") instanceof String digest)||!digest.equals(ControlCognitiveTasks.requestSha256(body)))return null;
        if(body.has("researchQuery"))try{
            if(!(body.opt("researchQuery") instanceof String search)||!search.equals(AssistantResearchPlan.query(search)))return null;
        }catch(IllegalArgumentException invalid){return null;}
        JSONObject context=body.optJSONObject("context"),pins=body.optJSONObject("pins");
        if(context==null||context.has("model")||pins==null||context.optJSONObject("knowledge")==null||
            context.optJSONObject("selfModel")==null||context.optString("modelRevision").isBlank()||!covered(context,pins))return null;
        return new JSONObject(body.toString());
    }
}
