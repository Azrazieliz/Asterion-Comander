package com.asterion.control;

import org.json.JSONArray;
import org.json.JSONObject;
import java.nio.charset.StandardCharsets;
import java.security.MessageDigest;
import java.util.ArrayList;
import java.util.HashSet;
import java.util.LinkedHashMap;
import java.util.Map;
import java.util.Set;
import java.util.TreeMap;

/** Reuse exact retained, conditional native document claims inside ordinary
 * project conversation. Original documents stay in the source store. Claims
 * never become observed facts, external commands or cross-project access. */
final class ControlProjectKnowledge{
    static final String PREDICATE="native_document_claims";
    static final String SCHEMA="asterion.control.retained-conditional-document/1";
    record Admission(JSONArray evidence,JSONArray pins,JSONArray recordIds,Set<String> roots){}
    private ControlProjectKnowledge(){}
    private static String hash(String content)throws Exception{
        byte[] bytes=MessageDigest.getInstance("SHA-256").digest(content.getBytes(StandardCharsets.UTF_8));
        char[] result=new char[bytes.length*2],digits="0123456789abcdef".toCharArray();
        for(int i=0;i<bytes.length;i++){int b=bytes[i]&255;result[i*2]=digits[b>>>4];result[i*2+1]=digits[b&15];}
        return new String(result);
    }
    // Only immutable validation digests, never source text/claims, may
    // survive a request. Revocation and exact content identity are still
    // checked in the authenticated current snapshot on each invocation.
    private static final LinkedHashMap<String,Boolean> VALIDATED_CLAIMS=new LinkedHashMap<>(64,.75f,true);

    private static boolean supports(JSONObject record,String root){
        JSONArray paths=record.optJSONArray("supports");
        for(int i=0;paths!=null&&i<paths.length();i++){
            JSONArray ids=paths.optJSONObject(i).optJSONArray("source_ids");
            for(int j=0;ids!=null&&j<ids.length();j++)if(root.equals(ids.opt(j)))return true;
        }
        return false;
    }
    private static JSONObject verifyRecord(JSONObject snapshot,JSONObject row,String project,String modelRevision)throws Exception{
        if(row==null||!row.optBoolean("active",true)||!PREDICATE.equals(row.opt("predicate"))||
            !"hypothesis".equals(row.opt("epistemic"))||!project.equals(row.opt("project"))||
            !("project:"+project).equals(row.opt("scope")))throw new SecurityException("project_knowledge_record_scope_changed");
        JSONObject value=row.getJSONObject("value");String root=value.getString("sourceRoot");
        if(!SCHEMA.equals(value.opt("schema"))||!modelRevision.equals(value.opt("modelRevision"))||!root.equals(row.opt("subject"))||
            !Boolean.FALSE.equals(value.opt("sourceTruthIndependentlyEstablished"))||!Boolean.FALSE.equals(value.opt("externalEffectsAuthorized"))||
            !supports(row,root))throw new SecurityException("project_knowledge_claim_attribution_changed");
        // Legacy host-created conditional records used this exact content
        // identity before the explicit native-origin marker was introduced.
        String recordDigest=ControlCognitiveTasks.requestSha256(value);
        String expected="document-claims:"+hash(root+"\n"+modelRevision+"\n"+recordDigest);
        if(!expected.equals(row.opt("id"))||(row.has("native_origin")&&!SCHEMA.equals(row.opt("native_origin"))))
            throw new SecurityException("project_knowledge_claim_identity_changed");
        JSONObject source=snapshot.getJSONObject("sources").optJSONObject(root);
        if(source==null||!"project".equals(source.opt("kind"))||!project.equals(source.opt("project"))||
            !source.optString("conversation_id","").isEmpty()||!root.equals(source.opt("id"))||
            !value.getString("sourceRevision").equals(source.opt("revision"))||!value.getString("sourceSha256").equals(source.opt("sha256")))
            throw new SecurityException("project_knowledge_original_revision_revoked");
        JSONObject pin=new JSONObject().put("recordId",expected).put("sourceRoot",root).put("sourceRevision",value.getString("sourceRevision"))
            .put("sourceSha256",value.getString("sourceSha256")).put("recordDigest",recordDigest).put("modelRevision",modelRevision);
        if(value.has("modelTaskId"))for(String field:new String[]{"modelTaskId","modelResultDigest","modelDigest"})pin.put(field,value.getString(field));
        return pin;
    }
    private static boolean modelScope(JSONObject value,String modelTaskId,String resultDigest,String modelDigest){
        return !value.has("modelTaskId")||!modelTaskId.isEmpty()&&modelTaskId.equals(value.opt("modelTaskId"))&&
            resultDigest.equals(value.opt("modelResultDigest"))&&modelDigest.equals(value.opt("modelDigest"));
    }
    static Set<String> validatePins(JSONObject snapshot,JSONArray pins,String project,String modelRevision)throws Exception{
        return validateReviewedPins(snapshot,pins,project,modelRevision,"","","");
    }
    static Set<String> validateReviewedPins(JSONObject snapshot,JSONArray pins,String project,String modelRevision,String modelTaskId,String resultDigest,String modelDigest)throws Exception{
        return validateReviewedPins(snapshot,pins,project,modelRevision,modelTaskId,resultDigest,modelDigest,null);
    }
    private static Set<String> validateReviewedPins(JSONObject snapshot,JSONArray pins,String project,String modelRevision,String modelTaskId,String resultDigest,String modelDigest,Map<String,JSONObject> verified)throws Exception{
        Set<String> roots=new HashSet<>();JSONObject records=snapshot.getJSONObject("records");
        for(int i=0;pins!=null&&i<pins.length();i++){
            JSONObject pin=pins.getJSONObject(i);
            JSONObject actual=verifyRecord(snapshot,records.optJSONObject(pin.getString("recordId")),project,modelRevision);
            if(!modelScope(actual,modelTaskId,resultDigest,modelDigest)||!ControlCognitiveTasks.requestSha256(pin).equals(ControlCognitiveTasks.requestSha256(actual))||!roots.add(pin.getString("sourceRoot")))
                throw new SecurityException("project_knowledge_pin_revoked_or_changed");
            if(verified!=null)verified.put(pin.getString("recordId"),actual);
        }
        return roots;
    }
    static JSONArray combinePins(JSONArray prior,JSONArray incoming)throws Exception{
        TreeMap<String,JSONObject> byRoot=new TreeMap<>();
        for(JSONArray values:new JSONArray[]{prior,incoming})for(int i=0;values!=null&&i<values.length();i++){
            JSONObject pin=values.getJSONObject(i);String root=pin.getString("sourceRoot");
            JSONObject old=byRoot.putIfAbsent(root,pin);
            if(old!=null&&!ControlCognitiveTasks.requestSha256(old).equals(ControlCognitiveTasks.requestSha256(pin)))
                throw new SecurityException("conflicting_project_claim_revisions");
        }
        return new JSONArray(byRoot.values());
    }
    static JSONArray recordIds(JSONArray pins)throws Exception{
        JSONArray ids=new JSONArray();
        for(int i=0;pins!=null&&i<pins.length();i++)ids.put(pins.getJSONObject(i).getString("recordId"));
        return ids;
    }
    private static void validateClaims(JSONArray claims,String root,Set<String> grammar)throws Exception{
        for(int i=0;i<claims.length();i++){
            JSONObject claim=claims.getJSONObject(i);
            if(!"hypothesis".equals(claim.opt("epistemic")))throw new SecurityException("project_claim_epistemic_boundary");
            JSONArray sources=claim.getJSONArray("sources");boolean original=false;
            for(int j=0;j<sources.length();j++){
                String id=sources.getString(j);if(root.equals(id))original=true;
                else if(!grammar.contains(id))throw new SecurityException("project_claim_unknown_grammar_evidence");
            }
            if(!original)throw new SecurityException("project_claim_missing_original_source");
        }
    }
    static Admission prepare(JSONObject snapshot,String project,String modelRevision,Set<String> grammar,JSONArray prior)throws Exception{
        return prepareReviewed(snapshot,project,modelRevision,grammar,prior,"","","");
    }
    static Admission prepareReviewed(JSONObject snapshot,String project,String modelRevision,Set<String> grammar,JSONArray prior,
                                     String modelTaskId,String resultDigest,String modelDigest)throws Exception{
        return prepareScoped(snapshot,project,modelRevision,grammar,prior,modelTaskId,resultDigest,modelDigest,true);
    }
    static Admission priorReviewed(JSONObject snapshot,String project,String modelRevision,Set<String> grammar,JSONArray prior,
                                   String modelTaskId,String resultDigest,String modelDigest)throws Exception{
        return prepareScoped(snapshot,project,modelRevision,grammar,prior,modelTaskId,resultDigest,modelDigest,false);
    }
    private static Admission prepareScoped(JSONObject snapshot,String project,String modelRevision,Set<String> grammar,JSONArray prior,
                                           String modelTaskId,String resultDigest,String modelDigest,boolean admitNew)throws Exception{
        Map<String,JSONObject> verifiedPrior=new TreeMap<>();
        Set<String> roots=validateReviewedPins(snapshot,prior,project,modelRevision,modelTaskId,resultDigest,modelDigest,verifiedPrior);
        String grammarPin=ControlCognitiveTasks.requestSha256(new JSONObject().put("grammar",new JSONArray(new java.util.TreeSet<>(grammar))));
        JSONArray newPins=new JSONArray(),evidence=new JSONArray();
        JSONObject records=snapshot.getJSONObject("records");
        Set<String> priorRecords=new HashSet<>();
        for(int i=0;prior!=null&&i<prior.length();i++)priorRecords.add(prior.getJSONObject(i).getString("recordId"));
        ArrayList<String> ids=new ArrayList<>();
        if(admitNew)records.keys().forEachRemaining(ids::add);else ids.addAll(priorRecords);
        ids.sort(String::compareTo);
        for(String id:ids){
            JSONObject row=records.optJSONObject(id),value=row==null?null:row.optJSONObject("value");
            if(row==null||value==null||!row.optBoolean("active",true)||!PREDICATE.equals(row.opt("predicate"))||
                !project.equals(row.opt("project"))||!modelRevision.equals(value.opt("modelRevision"))||
                !("project:"+project).equals(row.opt("scope"))||!modelScope(value,modelTaskId,resultDigest,modelDigest))continue;
            JSONObject pin=verifiedPrior.get(id);if(pin==null)pin=verifyRecord(snapshot,row,project,modelRevision);String root=pin.getString("sourceRoot");
            boolean alreadyPinned=priorRecords.contains(id);
            if(alreadyPinned?!roots.contains(root):!roots.add(root))throw new SecurityException("conflicting_project_claim_revisions");
            // Refresh exact conditional witnesses from the validated prior
            // record as well as newly selected records. Native identity checks
            // deduplicate facts; a follow-up retains attribution instead of
            // mistaking its already-known source claims for internal guesses.
            JSONArray facts=value.getJSONArray("facts"),rules=value.getJSONArray("rules");
            String validationKey=hash(pin.getString("recordDigest")+"\n"+root+"\n"+pin.getString("sourceRevision")+"\n"+modelRevision+"\n"+grammarPin);
            boolean alreadyValidated;synchronized(VALIDATED_CLAIMS){alreadyValidated=VALIDATED_CLAIMS.containsKey(validationKey);if(alreadyValidated)VALIDATED_CLAIMS.get(validationKey);}
            if(!alreadyValidated){
                validateClaims(facts,root,grammar);validateClaims(rules,root,grammar);
                synchronized(VALIDATED_CLAIMS){VALIDATED_CLAIMS.put(validationKey,true);while(VALIDATED_CLAIMS.size()>128){var it=VALIDATED_CLAIMS.keySet().iterator();it.next();it.remove();}}
            }
            String descriptor="Retained conditional document claim record "+id+" at "+pin.getString("recordDigest");
            evidence.put(new JSONObject().put("sourceRoot",root).put("sourceRevision",pin.getString("sourceRevision"))
                .put("sourceSha256",hash(descriptor)).put("kind","retained-conditional-document").put("text",descriptor)
                .put("grammarSources",new JSONArray(grammar)).put("facts",facts).put("rules",rules)
                .put("unresolvedSpans",value.optInt("unresolvedSegments",0)));
            if(!alreadyPinned)newPins.put(pin);
        }
        JSONArray pins=combinePins(prior,newPins);
        return new Admission(evidence,pins,recordIds(pins),Set.copyOf(roots));
    }
}
