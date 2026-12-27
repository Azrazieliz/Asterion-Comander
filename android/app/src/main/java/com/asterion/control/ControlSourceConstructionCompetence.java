package com.asterion.control;

import org.json.JSONArray;
import org.json.JSONObject;
import java.util.LinkedHashSet;

/** One owner-reviewed source-construction scope may reuse already active
 * native project competencies. Keep only immutable record/source identities
 * in the Work request; reopen exact original executable evidence before
 * each quantum. A newly acquired or withdrawn unrelated skill cannot change
 * a frozen candidate inventory. No additional permission or effect grant. */
final class ControlSourceConstructionCompetence {
    private static final String FIELD="hostReviewedSourceConstructionNativeCompetence";
    private static final String SCHEMA="asterion.control.reviewed-source-construction-native-competence/1";
    private ControlSourceConstructionCompetence(){}
    private static String pin(JSONObject x)throws Exception{return ControlCognitiveTasks.requestSha256(x);}
    private static JSONArray union(JSONArray original,JSONArray addition)throws Exception{
        LinkedHashSet<String> ids=new LinkedHashSet<>();for(JSONArray a:new JSONArray[]{original,addition})if(a!=null)for(int i=0;i<a.length();i++)ids.add(a.getString(i));return new JSONArray(ids);
    }
    private static JSONObject scope(JSONObject catalog)throws Exception{
        JSONObject body=new JSONObject().put("schema",SCHEMA).put("project",catalog.getString("project"))
            .put("actualOriginalRetainedCapsulePins",catalog.getJSONArray("capsulePins"))
            .put("actualOriginalSourceDependencies",catalog.getJSONArray("sourceDependencies"))
            .put("externalEffectsAuthorized",false).put("activationAuthorized",false);
        return new JSONObject().put("body",body).put("digest",pin(body));
    }
    private static JSONObject attach(JSONObject base,JSONObject catalog)throws Exception{
        JSONArray pins=catalog.getJSONArray("capsulePins");if(pins.length()==0)return base;
        JSONArray tasks=new JSONArray();for(int i=0;i<pins.length();i++)tasks.put(pins.getJSONObject(i).getString("originTaskId"));
        return base.put(FIELD,scope(catalog))
            .put("sourceDependencies",union(base.optJSONArray("sourceDependencies"),catalog.getJSONArray("sourceDependencies")))
            .put("hostEvidenceTaskDependencies",union(base.optJSONArray("hostEvidenceTaskDependencies"),tasks));
    }
    private static LinkedHashSet<String> protectedIndependent(JSONObject base)throws Exception{
        LinkedHashSet<String> pins=new LinkedHashSet<>();JSONObject scope=null;for(String key:new String[]{"reviewedSystemInvention","reviewedWholeProjectGoal","reviewedNaturalSourceProject","reviewedIndexedSystemInvention"})if(base.optJSONObject(key)!=null){scope=base.getJSONObject(key);break;}
        if(scope==null)return pins;JSONObject documents=scope.optJSONObject("reviewedDocuments");if(documents==null)documents=scope;
        for(String key:new String[]{"independentEvaluationDocument","independentStateWorkflowDocument","independentEffectWorkflowDocument","independentMultiResourceWorkflowDocument"}){
            JSONObject doc=documents.optJSONObject(key);if(doc!=null){for(String field:new String[]{"sourceRoot","sourceId","sourceSha256","sha256"}){String p=doc.optString(field);if(!p.isBlank())pins.add(p);}}}
        String objective=scope.optString("objective",scope.optString("originalObjective"));if(!objective.isBlank())pins.add(NexusLibraryProtocol.hash(objective.getBytes(java.nio.charset.StandardCharsets.UTF_8)));return pins;
    }
    private static boolean intersectsProtected(JSONObject cap,JSONObject identity,java.util.Set<String> protectedPins)throws Exception{
        LinkedHashSet<String> historical=new LinkedHashSet<>();JSONObject body=cap.getJSONObject("body");String root=body.optString("creationSource");if(!root.isBlank())historical.add(root);
        for(String key:new String[]{"originalSourceContentPins","derivedSkillSources"}){JSONArray rows=body.optJSONArray(key);for(int i=0;rows!=null&&i<rows.length();i++)historical.add(rows.getString(i));}
        JSONArray support=identity.getJSONArray("sourceDependencies");for(int i=0;i<support.length();i++)historical.add(support.getString(i));
        JSONArray stages=body.getJSONArray("stages");for(int i=0;i<stages.length();i++){JSONObject stage=stages.getJSONObject(i);String s=stage.optString("sourceRoot");if(!s.isBlank())historical.add(s);
            JSONArray sources=stage.optJSONArray("originalEvidenceSources");for(int j=0;sources!=null&&j<sources.length();j++){JSONObject row=sources.getJSONObject(j);historical.add(row.getString("sourceId"));historical.add(row.getString("sourceSha256"));JSONArray upstream=row.optJSONArray("originalIndependentWitnessSha256s");for(int k=0;upstream!=null&&k<upstream.length();k++)historical.add(upstream.getString(k));}}
        JSONObject whole=body.optJSONObject("wholeGraphIndependentAssessmentSource");if(whole!=null){historical.add(whole.getString("sourceId"));historical.add(whole.getString("sourceSha256"));JSONArray upstream=whole.optJSONArray("originalIndependentWitnessSha256s");for(int k=0;upstream!=null&&k<upstream.length();k++)historical.add(upstream.getString(k));}
        return !java.util.Collections.disjoint(historical,protectedPins);
    }
    private static JSONObject filterCurrent(JSONObject all,java.util.Set<String> protectedPins,boolean bindAlias)throws Exception{
        JSONObject caps=all.getJSONObject("capsules"),accepted=new JSONObject();JSONArray rows=all.getJSONArray("capsulePins"),pins=new JSONArray();LinkedHashSet<String> roots=new LinkedHashSet<>();
        JSONArray descriptors=all.getJSONArray("descriptors");LinkedHashSet<String> assigned=new LinkedHashSet<>();
        for(int i=0;i<rows.length();i++){JSONObject identity=rows.getJSONObject(i);String alias=null;
            for(int j=0;j<descriptors.length();j++){JSONObject d=descriptors.getJSONObject(j);if(identity.getString("recordId").equals(d.getJSONObject("sourceWorkIdentity").getString("recordId"))){alias="project:"+d.getString("alias");break;}}
            JSONObject cap=alias==null?null:caps.optJSONObject(alias);if(cap==null||!cap.getString("digest").equals(identity.getString("artifactDigest"))||!assigned.add(alias))throw new SecurityException("Exact retained native project source identity not represented.");
            if(!intersectsProtected(cap,identity,protectedPins)){accepted.put(alias,cap);pins.put(bindAlias?new JSONObject(identity.toString()).put("nativeCatalogAlias",alias):identity);JSONArray deps=identity.getJSONArray("sourceDependencies");for(int j=0;j<deps.length();j++)roots.add(deps.getString(j));}}

        return new JSONObject().put("schema",all.getString("schema")).put("project",all.getString("project")).put("capsules",accepted).put("capsulePins",pins).put("methods",new JSONObject()).put("methodPins",new JSONArray()).put("descriptors",new JSONArray()).put("sourceDependencies",new JSONArray(roots)).put("historicalValuesAreNotInvocationDefaults",true).put("externalEffectsAuthorized",false);
    }
    private static JSONArray requiredCompositePins(JSONObject base)throws Exception{
        JSONObject scope=base.optJSONObject("reviewedSystemInvention");JSONArray rows=scope==null?null:scope.optJSONArray("reviewedCompositeAbstractionDocuments");
        java.util.LinkedHashMap<String,JSONObject> required=new java.util.LinkedHashMap<>();
        for(int i=0;rows!=null&&i<rows.length();i++){JSONArray pins=rows.getJSONObject(i).optJSONArray("requiredNativeProjectCompetencePins");for(int j=0;pins!=null&&j<pins.length();j++){JSONObject p=pins.getJSONObject(j),old=required.putIfAbsent(p.getString("recordId"),p);if(old!=null&&!pin(old).equals(pin(p)))throw new SecurityException("Prior composite retained source pin conflicts.");}}
        return new JSONArray(required.values());
    }
    private static JSONObject includeRequired(ControlCognitiveTasks tasks,ControlCognitiveStore store,JSONObject base,JSONObject ranked,ControlNativeCognition.Kernel call)throws Exception{
        JSONArray required=requiredCompositePins(base);if(required.length()==0)return ranked;
        java.util.LinkedHashMap<String,JSONObject> selected=new java.util.LinkedHashMap<>();
        for(int i=0;i<required.length();i++){JSONObject p=required.getJSONObject(i);selected.put(p.getString("recordId"),p);}
        JSONArray alternatives=ranked.getJSONArray("capsulePins");for(int i=0;i<alternatives.length()&&selected.size()<32;i++){JSONObject p=alternatives.getJSONObject(i);selected.putIfAbsent(p.getString("recordId"),p);}
        JSONObject reopened=ControlProjectCompetence.reopenPinnedNativeCatalog(tasks,store,base.getString("project"),new JSONArray(selected.values()),call);
        JSONObject safe=filterCurrent(reopened,protectedIndependent(base),false);requireIncluded(base,safe);return safe;
    }
    private static void requireIncluded(JSONObject base,JSONObject catalog)throws Exception{
        JSONArray required=requiredCompositePins(base),actual=catalog.getJSONArray("capsulePins");for(int i=0;i<required.length();i++){boolean found=false;for(int j=0;j<actual.length();j++)if(pin(required.getJSONObject(i)).equals(pin(actual.getJSONObject(j))))found=true;if(!found)throw new SecurityException("Prior composite exact active retained native source closure is unavailable or overlaps current independent evidence.");}
    }
    /** Existing reviewed project goal supplies the retrieval intent; active
     * owner-retained project skills are already authorized local evidence. */
    static JSONObject admit(ControlCognitiveTasks tasks,ControlCognitiveStore store,JSONObject base,String objective,long memory,ControlNativeCognition.Kernel call)throws Exception{
        String project=base.getString("project");JSONObject current=ControlProjectCompetence.catalog(tasks,store,project,objective,32,Math.max(0,memory/8),call);
        JSONObject nativeOnly=filterCurrent(current,protectedIndependent(base),true);return attach(base,includeRequired(tasks,store,base,nativeOnly,call));
    }
    static JSONObject reopen(ControlCognitiveTasks tasks,ControlCognitiveStore store,JSONObject request,JSONObject base,ControlNativeCognition.Kernel call)throws Exception{
        String project=base.getString("project");JSONObject reviewed=request.optJSONObject(FIELD);
        JSONArray pins=new JSONArray();
        if(reviewed!=null){JSONObject body=reviewed.getJSONObject("body");if(!SCHEMA.equals(body.optString("schema"))||!project.equals(body.optString("project"))||!pin(body).equals(reviewed.optString("digest"))||!Boolean.FALSE.equals(body.opt("externalEffectsAuthorized"))||!Boolean.FALSE.equals(body.opt("activationAuthorized")))throw new SecurityException("Exact original source construction competence scope changed.");pins=body.getJSONArray("actualOriginalRetainedCapsulePins");if(pins.length()==0)throw new SecurityException("Empty retained native source scope changed.");}
        JSONObject catalog=ControlProjectCompetence.reopenPinnedNativeCatalog(tasks,store,project,pins,call);
        JSONObject safe=filterCurrent(catalog,protectedIndependent(base),false);if(safe.getJSONArray("capsulePins").length()!=pins.length())throw new SecurityException("Prior learned source competence overlaps current independent assessment identity.");
        requireIncluded(base,catalog);JSONObject expected=attach(base,catalog);
        if(!pin(expected).equals(pin(stable(request))))throw new SecurityException("Exact reviewed source construction Work or retained native competence changed.");
        return catalog;
    }
    static JSONObject stable(JSONObject request)throws Exception{JSONObject row=new JSONObject(request.toString());for(String key:new String[]{"requestId","grant","memoryBytes","checkpoint"})row.remove(key);return row;}
    static void verifyAdmission(ControlCognitiveTasks tasks,ControlCognitiveStore store,JSONObject request,JSONObject base,ControlNativeCognition.Kernel call)throws Exception{reopen(tasks,store,request,base,call);}
    static void validateAfter(ControlCognitiveTasks tasks,ControlCognitiveStore store,JSONObject catalog,JSONObject request,JSONObject base,ControlNativeCognition.Kernel call)throws Exception{
        ControlProjectCompetence.validateCatalog(tasks,store,catalog.getString("project"),catalog,call);if(!pin(attach(base,catalog)).equals(pin(stable(request))))throw new SecurityException("Reviewed source construction dependencies changed during native execution.");
    }
}
