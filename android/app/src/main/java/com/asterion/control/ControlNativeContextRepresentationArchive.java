package com.asterion.control;

import android.content.Context;
import java.util.*;
import org.json.*;

/** A value-free independently observed native representation is not a Work
 * result. Preserve its exact original qualification and owner-selected source
 * leases under the existing encrypted conversation memory, without pretending
 * that a prior Work procedure independently tested this invented candidate. */
final class ControlNativeContextRepresentationArchive {
    static final String SCHEMA="asterion.control.durable-native-context-representation/1";
    static final String STATE="asterion.control.native-representation-evolution-state/1";
    static final String ACTIVE="activeQualifiedCandidateDigest",PREDECESSOR="recoverablePredecessorCandidateDigest";
    static final String KIND="native-context-representation-evolution";
    private ControlNativeContextRepresentationArchive(){}
    record Slot(String rule,String role,JSONObject state,JSONObject witness){}
    record Opened(JSONObject witness,Set<String> roots,Set<String> workIds,List<ControlWorkEvidence.Admission> workAdmissions){}
    static final class ValidationCache { final Map<String,Boolean> projectPins=new HashMap<>();final Map<String,ControlWorkEvidence.Admission> workPins=new HashMap<>(); }
    static boolean digest(String s){return s!=null&&s.matches("[a-f0-9]{64}");}
    static Set<String> strings(JSONArray rows)throws JSONException{
        TreeSet<String> values=new TreeSet<>();for(int i=0;rows!=null&&i<rows.length();i++)values.add(rows.getString(i));return values;
    }
    static JSONObject qualification(JSONObject w){JSONObject e=w==null?null:w.optJSONObject("originalEvidenceReceipt");return e==null?null:e.optJSONObject("actualOriginalRepresentationQualification");}
    static boolean eligible(JSONObject w){JSONObject e=w==null?null:w.optJSONObject("originalEvidenceReceipt"),q=qualification(w);return q!=null&&KIND.equals(w.opt("kind"))&&"independently-qualified-conditional-context-representation".equals(w.opt("epistemicState"))&&
        Boolean.TRUE.equals(w.opt("independentQualificationEstablished"))&&Boolean.FALSE.equals(w.opt("historicalValuesRetained"))&&Boolean.FALSE.equals(w.opt("externalEffectsAuthorized"))&&
        Set.of(ACTIVE,PREDECESSOR).contains(e.optString("actualRetentionRole"))&&Boolean.TRUE.equals(q.opt("qualified"))&&Boolean.FALSE.equals(q.opt("activationAuthorized"))&&Boolean.FALSE.equals(q.opt("externalEffectsAuthorized"))&&
        digest(w.optString("artifactIdentity"))&&w.optString("artifactIdentity").equals(q.opt("candidateDigest"))&&digest(q.optString("recoverablePredecessorRuleDigest"))&&digest(q.optString("actualFrozenRepresentationDigest"))&&
        q.optJSONArray("actualPortableContextComputationInputPins")!=null&&q.optJSONArray("actualPortableOriginalSourceEvidence")!=null&&q.optLong("actualOriginalBaseCoordinateCount",0)>0;
    }
    private static boolean containsOriginalReceipts(JSONArray rows,JSONArray required)throws JSONException{
        if(rows==null||required==null||required.length()==0)return false;HashSet<String> actual=new HashSet<>();for(int i=0;i<rows.length();i++)actual.add(rows.getJSONObject(i).getString("digest"));for(int i=0;i<required.length();i++)if(!actual.contains(required.getString(i)))return false;return true;
    }
    /** A slot with no admissible witness is still meaningful: the delivered
     * native state may now revoke a previous candidate after counterevidence.
     * Absence of the entire state from an unrelated turn is not revocation. */
    static List<Slot> slots(JSONObject context)throws JSONException{
        ArrayList<Slot> result=new ArrayList<>();JSONObject discourse=context==null?null:context.optJSONObject("discourse"),memory=discourse==null?null:discourse.optJSONObject("sourceUnifiedContinualExperience"),mb=memory==null?null:memory.optJSONObject("body");
        JSONArray witnesses=mb==null?null:mb.optJSONArray("witnesses"),states=discourse==null?null:discourse.optJSONArray("sourceRelationalPrincipleCredibility");if(states==null)return result;
        Set<String> allowed=strings(context.optJSONArray("sourceDependencies"));Map<String,Integer> counts=new HashMap<>();for(int i=0;i<states.length();i++){JSONObject state=states.optJSONObject(i),b=state==null?null:state.optJSONObject("body");if(b!=null&&STATE.equals(b.opt("schema")))counts.merge(b.optString("predecessorRuleDigest"),1,Integer::sum);}Set<String> families=new HashSet<>();for(int i=0;i<states.length();i++){JSONObject state=states.optJSONObject(i),b=state==null?null:state.optJSONObject("body");if(b==null||!STATE.equals(b.opt("schema")))continue;
            String rule=b.optString("predecessorRuleDigest");if(!digest(rule)||!digest(state.optString("digest"))||!families.add(rule))continue;
            for(String role:new String[]{ACTIVE,PREDECESSOR}){String artifact=b.optString(role);JSONObject selected=null;boolean ambiguous=false;
                if(digest(artifact)&&counts.getOrDefault(rule,0)==1)for(int j=0;witnesses!=null&&j<witnesses.length();j++){JSONObject w=witnesses.optJSONObject(j);if(!eligible(w))continue;JSONObject e=w.getJSONObject("originalEvidenceReceipt"),q=qualification(w);
                    if(!artifact.equals(w.opt("artifactIdentity"))||!rule.equals(q.opt("recoverablePredecessorRuleDigest"))||!role.equals(e.opt("actualRetentionRole"))||!state.optString("digest").equals(e.opt("actualRetainedRepresentationStateDigest")))continue;
                    Set<String> roots=strings(w.optJSONArray("sourceDependencies"));if(roots.isEmpty()||!allowed.containsAll(roots)||!roots.equals(strings(q.optJSONArray("sourceDependencies"))))continue;
                    JSONArray frozen=b.optJSONArray("frozenRepresentations");boolean found=false,contrary=false;for(int k=0;frozen!=null&&k<frozen.length();k++){JSONObject row=frozen.getJSONObject(k);if(q.optString("actualFrozenRepresentationDigest").equals(row.opt("digest"))&&artifact.equals(row.getJSONObject("body").opt("candidateDigest")))found=true;}
                    JSONArray held=b.optJSONArray("heldObservations");for(int k=0;held!=null&&k<held.length();k++){JSONObject row=held.getJSONObject(k).getJSONObject("body");if(artifact.equals(row.opt("candidateDigest"))&&"counterexample".equals(row.opt("actualIndependentObservedRepresentationOutcome")))contrary=true;}
                    if(!found||contrary||!containsOriginalReceipts(b.optJSONArray("fitObservations"),q.optJSONArray("fitOutcomeWitnessDigests"))||!containsOriginalReceipts(held,q.optJSONArray("independentHeldOutcomeWitnessDigests")))continue;
                    if(selected!=null&&!selected.optString("witnessDigest").equals(w.opt("witnessDigest"))){ambiguous=true;break;}selected=w;
                }
                result.add(new Slot(rule,role,counts.getOrDefault(rule,0)==1?b:new JSONObject(),ambiguous?null:selected));
            }
        }return result;
    }
    /** A previous slot remains recoverable if this turn merely omitted its
     * compact index and the exact original qualification still exists in the
     * current state. Never preserve a contradicted or superseded artifact. */
    static boolean preserves(Slot slot,JSONObject saved)throws JSONException{
        if(saved==null)return false;JSONObject w=saved.optJSONObject("witness"),q=qualification(w),state=slot.state();if(!eligible(w)||!slot.rule().equals(q.opt("recoverablePredecessorRuleDigest"))||!slot.role().equals(saved.opt("retentionRole"))||!w.optString("artifactIdentity").equals(state.opt(slot.role())))return false;
        JSONArray held=state.optJSONArray("heldObservations"),frozen=state.optJSONArray("frozenRepresentations");boolean found=false;
        for(int i=0;frozen!=null&&i<frozen.length();i++)if(q.optString("actualFrozenRepresentationDigest").equals(frozen.getJSONObject(i).opt("digest")))found=true;
        for(int i=0;held!=null&&i<held.length();i++){JSONObject row=held.getJSONObject(i).getJSONObject("body");if(w.optString("artifactIdentity").equals(row.opt("candidateDigest"))&&"counterexample".equals(row.opt("actualIndependentObservedRepresentationOutcome")))return false;}
        return found&&containsOriginalReceipts(state.optJSONArray("fitObservations"),q.optJSONArray("fitOutcomeWitnessDigests"))&&containsOriginalReceipts(held,q.optJSONArray("independentHeldOutcomeWitnessDigests"));
    }
    private static JSONObject exactPin(JSONArray pins,String root)throws JSONException{JSONObject matched=null;for(int i=0;pins!=null&&i<pins.length();i++){JSONObject p=pins.getJSONObject(i);if(root.equals(p.opt("sourceRoot"))){if(matched!=null)return null;matched=p;}}return matched;}
    private static Map<String,String> observedSources(JSONObject witness)throws JSONException{Map<String,String> result=new TreeMap<>();JSONArray rows=qualification(witness).getJSONArray("actualPortableOriginalSourceEvidence");for(int i=0;i<rows.length();i++){JSONObject row=rows.getJSONObject(i);String root=row.getString("sourceId"),sha=row.getString("sourceSha256");if(!digest(sha)||!digest(row.optString("sourceScopeDigest"))||result.putIfAbsent(root,sha)!=null)throw new JSONException("ambiguous original representation source identity");}return result;}
    /** Freeze owner-approved source leases only; unsupported volatile
     * modalities or absent source roots are not turned into durable evidence. */
    static JSONObject prepare(String project,String conversation,JSONObject continuation,Slot slot)throws Exception{
        JSONObject w=slot.witness();if(!eligible(w)||BrowserResearchText.PROJECT.equals(project))return null;JSONObject pins=continuation.getJSONObject("pins");JSONArray docs=pins.getJSONArray("project"),works=pins.getJSONArray("work"),selectedDocs=new JSONArray(),selectedWorks=new JSONArray();
        Set<String> roots=strings(w.getJSONArray("sourceDependencies"));Map<String,String> original=observedSources(w);if(!roots.containsAll(original.keySet()))return null;
        TreeSet<String> dependencies=new TreeSet<>(roots);String reply=continuation.optString("replyId");if(!reply.isBlank())dependencies.add(reply);
        for(String root:roots){String expected=original.get(root);if(root.startsWith("reviewed-project:")){JSONObject p=exactPin(docs,root);if(p==null||!project.equals(p.opt("project"))||!digest(p.optString("sha256"))||p.has("ordinal")&&p.optInt("ordinal",-1)<0)return null;
                String content=p.has("ordinal")?p.optString("passageDigest"):p.optString("sha256");if(!digest(content)||expected!=null&&!expected.equals(content))return null;selectedDocs.put(p);dependencies.add(p.getString("id"));String ancestor=p.optString("originalRoot");if(!ancestor.isBlank())dependencies.add(ancestor);
            }else if(root.startsWith("reviewed-work:")){JSONObject p=exactPin(works,root);if(p==null||!project.equals(p.opt("project"))||!conversation.equals(p.opt("conversation"))||!digest(p.optString("resultDigest")))return null;selectedWorks.put(p);dependencies.add(p.getString("taskId"));dependencies.addAll(strings(p.optJSONArray("qualifiedExperienceIds")));
            }else{return null;}}
        return new JSONObject().put("schema",SCHEMA).put("project",project).put("conversation",conversation).put("representationRuleDigest",slot.rule()).put("retentionRole",slot.role()).put("witness",w).put("originalProjectSourcePins",selectedDocs).put("originalWorkSourcePins",selectedWorks).put("sourceDependencies",new JSONArray(dependencies)).put("originalNativeQualificationIsNotAWorkResult",true).put("externalEffectsAuthorized",false);
    }
    /** Reopen exact original byte identities and independently authorized Work
     * leases. Previous known outcomes are not exposed as execution arguments. */
    static Opened reopen(Context app,String project,String conversation,JSONObject archive,ValidationCache cache)throws Exception{
        if(!ControlAssistantPreferences.reuseHistory(app)||!SCHEMA.equals(archive.opt("schema"))||!project.equals(archive.opt("project"))||!conversation.equals(archive.opt("conversation"))||!Boolean.FALSE.equals(archive.opt("externalEffectsAuthorized"))||BrowserResearchText.PROJECT.equals(project))return null;
        JSONObject w=archive.optJSONObject("witness");if(!eligible(w)||!archive.optString("representationRuleDigest").equals(qualification(w).opt("recoverablePredecessorRuleDigest"))||!archive.optString("retentionRole").equals(w.getJSONObject("originalEvidenceReceipt").opt("actualRetentionRole")))return null;
        Set<String> roots=strings(w.getJSONArray("sourceDependencies")),seen=new TreeSet<>(),workIds=new TreeSet<>();ArrayList<ControlWorkEvidence.Admission> admissions=new ArrayList<>();Map<String,String> original=observedSources(w);if(!roots.containsAll(original.keySet()))return null;
        JSONArray docs=archive.getJSONArray("originalProjectSourcePins"),works=archive.getJSONArray("originalWorkSourcePins");for(int i=0;i<docs.length();i++){JSONObject pin=docs.getJSONObject(i);String root=pin.getString("sourceRoot");if(!roots.contains(root)||!seen.add(root))return null;String identity=ControlCognitiveTasks.requestSha256(pin)+":"+Objects.toString(original.get(root),"");Boolean valid=cache.projectPins.get(identity);if(valid==null){valid=ControlReviewedEvidence.contextRepresentationProjectPinCurrent(app,project,pin,original.get(root));cache.projectPins.put(identity,valid);}if(!valid)return null;}
        ControlCognitionRuntime runtime=ControlCognitionRuntime.get(app);for(int i=0;i<works.length();i++){JSONObject pin=works.getJSONObject(i);String root=pin.getString("sourceRoot"),task=pin.getString("taskId"),digest=pin.getString("resultDigest");if(!roots.contains(root)||!seen.add(root)||!project.equals(pin.opt("project"))||!conversation.equals(pin.opt("conversation")))return null;
            JSONArray ids=pin.optJSONArray("qualifiedExperienceIds");String identity=ControlCognitiveTasks.requestSha256(pin);ControlWorkEvidence.Admission admission=cache.workPins.get(identity);if(admission==null){admission=ids!=null?runtime.reviewedRetainedExperience(project,conversation,ids):pin.optBoolean("automatic")?runtime.reviewedAutomaticWork(project,conversation,task,digest):runtime.reviewedWork(project,conversation,task,digest);if(admission!=null)cache.workPins.put(identity,admission);}
            if(admission==null||!admission.lease().current()||!task.equals(admission.lease().id())||!digest.equals(admission.lease().digest())||!root.equals(admission.evidence().opt("sourceRoot")))return null;String expected=original.get(root);if(expected!=null&&!expected.equals(admission.evidence().opt("sourceSha256")))return null;workIds.add(task);admissions.add(admission);
        }
        return seen.equals(roots)&&ControlAssistantPreferences.reuseHistory(app)?new Opened(w,Set.copyOf(roots),Set.copyOf(workIds),List.copyOf(admissions)):null;
    }
}
