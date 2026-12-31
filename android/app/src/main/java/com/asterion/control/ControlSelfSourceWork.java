package com.asterion.control;

import android.content.Context;
import org.json.JSONArray;
import org.json.JSONObject;

/** Actual original-source improvement objective against Control's own local
 * build archive. No caller-picked entry/function or source bytes. The existing
 * native repository reasoner independently locates declarations and authored
 * behavior; all proposals remain isolated exact source transactions. */
final class ControlSelfSourceWork {
    static final String OP="cognition.integration.self_source_objective.work",AUTH="asterion.control.owner-reviewed-built-source-objective/1";
    private static String pin(JSONObject v)throws Exception{return ControlCognitiveTasks.requestSha256(v);}
    private static JSONArray unique(JSONArray rows)throws Exception{java.util.LinkedHashSet<String> seen=new java.util.LinkedHashSet<>();for(int i=0;i<rows.length();i++)seen.add(rows.getString(i));return new JSONArray(seen);}
    /** Additions are ordinary owned source modules, not build/assessment
     * authority. The isolated worker additionally proves absence from the
     * complete original Git tree, including files outside the built archive. */
    static String additionalLanguage(String path)throws Exception{
        if(path==null||path.length()>512||!path.matches("[A-Za-z0-9_./-]+")||path.startsWith("/")||path.contains("//")||java.util.Arrays.stream(path.split("/")).anyMatch(x->x.equals(".")||x.equals("..")||x.equalsIgnoreCase(".git")||x.equals("tests")||x.equals("test")||x.equals("androidTest")))
            throw new SecurityException("Invalid new owned intelligence source path.");
        if(path.startsWith("native/control-")&&path.contains("/src/")&&path.endsWith(".rs")&&!path.endsWith("/independent_intelligence_suite.rs"))return "rust";
        if(path.startsWith("android/app/src/main/")&&path.endsWith(".java"))return "java";
        if(path.startsWith("android/app/src/main/")&&path.endsWith(".kt"))return "kotlin";
        if(path.startsWith("android/app/src/main/")&&path.endsWith(".xml"))return "xml";
        throw new SecurityException("New source module outside owned implementation surface.");
    }

    static JSONObject review(Context app,String objective,boolean authoredEvidence)throws Exception{
        if(objective==null||objective.isBlank())throw new IllegalArgumentException("Original self-improvement objective required.");JSONObject archive=ControlSelfSource.scope(app);long bytes=archive.getLong("selectedPrimarySourceBytes");
        // Initial physical reservation follows the actual admitted source
        // image, including source entry overhead, rather than a blanket
        // 192 MiB floor and a permanent twelvefold native allocation.
        // Larger actual native index/graph needs use renewable Work grants.
        long files=archive.getLong("selectedPrimarySourceCount");
        long initial=Math.addExact(Math.multiplyExact(bytes,8L),Math.multiplyExact(files,2048L));
        long memory=Math.max(64L<<20,initial),indexQuantum=Math.max(64L,files);
        JSONObject budget=new JSONObject().put("memoryBytes",memory).put("work",indexQuantum).put("steps",4000000).put("primitiveWork",150000000);
        JSONObject scope=new JSONObject().put("schema",AUTH).put("originalObjective",objective).put("archive",archive).put("repairFromOriginalAuthoredEvidence",authoredEvidence).put("nativeCompetenceRetrievalProfile",2).put("localBudget",budget)
            .put("originalBuiltSourceChangeAuthorized",false).put("productionActivationAuthorized",false).put("publicationAuthorized",false).put("externalEffectsAuthorized",false);
        return scope.put("reviewDigest",pin(scope));
    }
    static JSONObject reviewRevision(Context app,JSONObject proposal)throws Exception{
        JSONObject basis=proposal.getJSONObject("upgradeRevisionBasis"),scope=review(app,proposal.getJSONObject("body").getString("revisionObjective"),false);scope.remove("reviewDigest");scope.put("upgradeRevisionBasis",basis);return scope.put("reviewDigest",pin(scope));
    }
    /** Only previously owner-retained, currently revalidated Control native
     * computation capsules may inform owned-source invention. No method
     * capability or independent target oracle is imported into construction. */
    private static JSONObject retainedNativeCatalog(ControlCognitiveTasks tasks,ControlCognitiveStore store,JSONObject scope,ControlNativeCognition.Kernel call)throws Exception{
        long memory=scope.getJSONObject("localBudget").getLong("memoryBytes");
        // Source evolution uses pure owned computations, not reviewed
        // document/service methods. Select them before reserving bytes;
        // previously those unused methods could consume the whole grant.
        // Old in-flight reviewed Work retains its exact catalog contract.
        int profile=scope.optInt("nativeCompetenceRetrievalProfile",1);
        if(profile!=1&&profile!=2)throw new SecurityException("Unknown reviewed pure competence retrieval profile.");
        JSONObject all=profile==2?ControlProjectCompetence.pureNativeCatalog(tasks,store,"Control",scope.getString("originalObjective"),memory/8L,call):ControlProjectCompetence.catalog(tasks,store,"Control",scope.getString("originalObjective"),32,memory/8L,call);
        if(profile==2)ControlProjectCompetence.requirePureNativeCatalog("Control",all);
        JSONObject capsules=all.getJSONObject("capsules");JSONArray pins=all.getJSONArray("capsulePins"),descriptors=new JSONArray();java.util.LinkedHashSet<String> roots=new java.util.LinkedHashSet<>(),ids=new java.util.LinkedHashSet<>();
        for(int i=0;i<pins.length();i++){JSONObject p=pins.getJSONObject(i);ids.add(p.getString("artifactDigest"));JSONArray support=p.getJSONArray("sourceDependencies");for(int j=0;j<support.length();j++)roots.add(support.getString(j));}
        JSONArray allDescriptors=all.getJSONArray("descriptors");for(int i=0;i<allDescriptors.length();i++){JSONObject d=allDescriptors.getJSONObject(i);if(ids.contains(d.getJSONObject("sourceWorkIdentity").getString("artifactDigest")))descriptors.put(d);}
        JSONObject retained=new JSONObject().put("schema","asterion.control.transient-qualified-project-competence-catalog/1").put("project","Control").put("capsules",capsules).put("capsulePins",pins).put("methods",new JSONObject()).put("methodPins",new JSONArray()).put("descriptors",descriptors).put("sourceDependencies",new JSONArray(roots)).put("historicalValuesAreNotInvocationDefaults",true).put("externalEffectsAuthorized",false);
        ControlProjectCompetence.validateCatalog(tasks,store,"Control",retained,call);return retained;
    }
    static JSONObject admit(Context app,ControlCognitiveTasks tasks,ControlCognitiveStore store,JSONObject scope,ControlNativeCognition.Kernel call)throws Exception{
        return admitWithCatalog(app,tasks,store,scope,retainedNativeCatalog(tasks,store,scope,call),call);
    }
    private static JSONObject admitWithCatalog(Context app,ControlCognitiveTasks tasks,ControlCognitiveStore store,JSONObject scope,JSONObject retained,ControlNativeCognition.Kernel call)throws Exception{
        JSONObject fresh=review(app,scope.getString("originalObjective"),scope.getBoolean("repairFromOriginalAuthoredEvidence"));
        if(!scope.has("nativeCompetenceRetrievalProfile")){fresh.remove("reviewDigest");fresh.remove("nativeCompetenceRetrievalProfile");fresh.put("reviewDigest",pin(fresh));}
        JSONObject basis=scope.optJSONObject("failureBasis"),upgrade=scope.optJSONObject("upgradeRevisionBasis");if(basis!=null&&upgrade!=null)throw new SecurityException("Distinct original revision bases required.");JSONArray sourceDeps=new JSONArray(),workDeps=new JSONArray();
        if(basis!=null){
            // Only exact native diagnosis receipts can originate this scope.
            // Each quantum revalidates the live original, not the expensive
            // whole-source diagnosis and never copies its message bodies.
            ControlCognitionFailureDiscovery.revalidateFailureBasis(app,tasks,store,basis,scope.getString("originalObjective"),call);
            fresh.remove("reviewDigest");fresh.put("failureBasis",basis);fresh.put("reviewDigest",pin(fresh));
            JSONArray selected=basis.getJSONArray("reviewedSourceScopes");for(int i=0;i<selected.length();i++)sourceDeps.put(selected.getJSONObject(i).getString("sourceRoot"));String related=basis.getJSONObject("selection").optString("selectedWorkId","");if(!related.isBlank())workDeps.put(related);
            JSONArray deficiencyRoots=basis.optJSONArray("originalUnifiedExperienceSourceDependencies");
            for(int i=0;deficiencyRoots!=null&&i<deficiencyRoots.length();i++)sourceDeps.put(deficiencyRoots.getString(i));
            JSONArray additional=basis.getJSONObject("selection").optJSONArray("selectedAdditionalFailureScopes");
            if(additional!=null)for(int i=0;i<additional.length();i++){String work=additional.getJSONObject(i).getJSONObject("selection").optString("selectedWorkId","");if(!work.isBlank())workDeps.put(work);}
        }
        if(upgrade!=null){
            ControlSelfUpgradeFailureDiscovery.current(app,tasks,upgrade,scope.getString("originalObjective"));fresh.remove("reviewDigest");fresh.put("upgradeRevisionBasis",upgrade);fresh.put("reviewDigest",pin(fresh));
            String assessment=upgrade.getString("assessmentTaskId"),candidate=upgrade.getString("originalCandidateTaskId");workDeps.put(assessment).put(candidate);
            JSONObject prior=tasks.task(candidate).getJSONObject("request");JSONArray old=prior.optJSONArray("sourceDependencies");for(int i=0;old!=null&&i<old.length();i++)sourceDeps.put(old.getString(i));
        }
        // The already retained native source competence identity (not source
        // demonstration values) is pinned into the exact Work request.
        JSONArray retainedRoots=retained.getJSONArray("sourceDependencies");for(int i=0;i<retainedRoots.length();i++)sourceDeps.put(retainedRoots.getString(i));
        JSONArray retainedPins=retained.getJSONArray("capsulePins");for(int i=0;i<retainedPins.length();i++)workDeps.put(retainedPins.getJSONObject(i).getString("originTaskId"));
        if(!pin(fresh).equals(pin(scope)))throw new SecurityException("Exact built intelligence source review changed.");
        JSONObject request=new JSONObject().put("operation",OP).put("project","Control").put("hostSelfSourceObjectiveAuthority",AUTH).put("reviewedSelfSourceObjective",fresh)
            .put("memory_bytes",Math.multiplyExact(fresh.getJSONObject("localBudget").getLong("memoryBytes"),4L)).put("sourceDependencies",unique(sourceDeps)).put("hostSelfSourceRetainedNativeCompetencePin",pin(retained));
        if(workDeps.length()>0)request.put("hostEvidenceTaskDependencies",unique(workDeps));return request;
    }
    /** Reconstruct reversible complete changed-file bytes from the actual
     * native candidate and the exact installed original source preimages.
     * This is a ready isolated worker handoff, never a build or installation. */
    private static JSONObject reversibleCandidate(JSONObject result,JSONObject snapshot,JSONObject currentSnapshot)throws Exception{
        JSONArray edits=null;JSONObject transaction=result.optJSONObject("actualSourceTransaction"),artifact=result.optJSONObject("editableCandidateArtifact"),candidate=result.optJSONObject("candidate");
        if(transaction==null)transaction=result.optJSONObject("isolatedSourceTransaction");if(transaction!=null)edits=transaction.optJSONArray("sourceEdits");if(edits==null&&artifact!=null)edits=artifact.optJSONArray("sourceEdits");if(edits==null&&candidate!=null){edits=candidate.optJSONArray("sourceEdits");if(edits==null&&candidate.has("sourcePath")&&candidate.has("replacementSource")&&candidate.has("beforeSha256")&&candidate.has("afterSha256"))edits=new JSONArray().put(new JSONObject().put("path",candidate.getString("sourcePath")).put("replacementSource",candidate.getString("replacementSource")).put("beforeSha256",candidate.getString("beforeSha256")).put("afterSha256",candidate.getString("afterSha256")));}
        if(edits==null||edits.length()==0)return null;
        java.util.HashMap<String,JSONObject> byPath=new java.util.HashMap<>(),currentByPath=new java.util.HashMap<>();JSONArray original=snapshot.getJSONArray("files"),current=currentSnapshot.getJSONArray("files");
        for(int i=0;i<original.length();i++){JSONObject row=original.getJSONObject(i);byPath.put(row.getString("path"),row);}
        for(int i=0;i<current.length();i++){JSONObject row=current.getJSONObject(i);currentByPath.put(row.getString("path"),row);}
        if(!currentByPath.keySet().containsAll(byPath.keySet()))throw new SecurityException("Previous candidate removed original built source.");
        java.util.TreeMap<String,String> allPins=new java.util.TreeMap<>(),changedPins=new java.util.TreeMap<>(),finalSources=new java.util.TreeMap<>();
        for(var entry:byPath.entrySet()){String path=entry.getKey(),originalPin=entry.getValue().getString("sha256");allPins.put(path,originalPin);JSONObject row=currentByPath.get(path);if(!originalPin.equals(row.getString("sha256")))finalSources.put(path,row.getString("source"));}
        for(var entry:currentByPath.entrySet())if(!byPath.containsKey(entry.getKey())){
            additionalLanguage(entry.getKey());JSONObject added=entry.getValue();String content=added.getString("source");
            if(!NexusLibraryProtocol.hash(content.getBytes(java.nio.charset.StandardCharsets.UTF_8)).equals(added.getString("sha256")))throw new SecurityException("Previous additional source module changed.");
            finalSources.put(entry.getKey(),content);
        }
        java.util.HashSet<String> seen=new java.util.HashSet<>();
        for(int i=0;i<edits.length();i++){
            JSONObject row=edits.getJSONObject(i);String path=row.getString("path"),after=row.getString("afterSha256"),replacement=row.has("afterSource")?row.getString("afterSource"):row.getString("replacementSource");JSONObject old=currentByPath.get(path);
            Object before=row.opt("beforeSha256");
            if(!seen.add(path)||!NexusLibraryProtocol.hash(replacement.getBytes(java.nio.charset.StandardCharsets.UTF_8)).equals(after))throw new SecurityException("Self-evolution proposed source bytes changed.");
            if(old==null){
                additionalLanguage(path);
                if(!row.has("beforeSha256")||before!=JSONObject.NULL||row.has("beforeSource")&&!row.isNull("beforeSource"))throw new SecurityException("Explicit original source absence required for a new module.");
            }else if(!old.getString("sha256").equals(before)||after.equals(before)||row.has("beforeSource")&&!old.getString("source").equals(row.opt("beforeSource")))
                throw new SecurityException("Self-evolution source transaction does not match exact actual candidate preimage.");
            finalSources.put(path,replacement);
        }
        JSONArray forward=new JSONArray();java.util.TreeSet<String> targets=new java.util.TreeSet<>();
        for(var e:finalSources.entrySet()){
            String path=e.getKey(),replacement=e.getValue(),before=allPins.get(path),after=NexusLibraryProtocol.hash(replacement.getBytes(java.nio.charset.StandardCharsets.UTF_8));
            JSONObject baseRow=byPath.get(path);String base=baseRow==null?null:baseRow.getString("source");
            if(baseRow==null){additionalLanguage(path);if(before!=null)throw new SecurityException("Original source absence changed.");}
            else if(!NexusLibraryProtocol.hash(base.getBytes(java.nio.charset.StandardCharsets.UTF_8)).equals(before))throw new SecurityException("Original source preimage changed.");
            if(after.equals(before))continue;
            forward.put(new JSONObject().put("path",path).put("beforeSha256",before==null?JSONObject.NULL:before).put("afterSha256",after).put("beforeSource",base==null?JSONObject.NULL:base).put("afterSource",replacement));changedPins.put(path,after);
            if(path.startsWith("native/")){String[] parts=path.split("/",3);if(parts.length>=2)targets.add(parts[0]+"/"+parts[1]);}else if(path.startsWith("android/"))targets.add("android");
        }
        if(forward.length()==0)return null;
        StringBuilder transport=new StringBuilder("control-self-upgrade-transport/1\n").append(snapshot.getString("revision")).append('\n');
        for(var e:allPins.entrySet())transport.append("o ").append(NexusLibraryProtocol.hash(e.getKey().getBytes(java.nio.charset.StandardCharsets.UTF_8))).append(' ').append(e.getValue()).append('\n');
        for(var e:changedPins.entrySet())transport.append("c ").append(NexusLibraryProtocol.hash(e.getKey().getBytes(java.nio.charset.StandardCharsets.UTF_8))).append(' ').append(allPins.getOrDefault(e.getKey(),"absent")).append(' ').append(e.getValue()).append('\n');
        JSONObject body=new JSONObject().put("schema","asterion.control.reversible-built-intelligence-source-candidate/1").put("actualBaseBuiltSourceIdentity",snapshot.getString("revision")).put("actualBaseBuiltAssetInventorySha256",snapshot.optString("actualBuiltAssetInventorySha256")).put("exactChangedFileTransaction",forward)
            .put("originalBuiltSourcePins",new JSONObject(allPins)).put("transportBindingSha256",NexusLibraryProtocol.hash(transport.toString().getBytes(java.nio.charset.StandardCharsets.UTF_8))).put("actualSourceAssessmentState",result.optString("state")).put("actualOwnedSourceConstructionRoute",result.optString("actualOwnedSourceConstructionRoute","")).put("priorCandidateTransport",currentSnapshot.optString("priorCandidateTransport","")).put("revisionRecomposedFromExactOriginalBaseline",currentSnapshot!=snapshot)
            .put("actualSourcePreimagesRevalidated",true).put("additionalSourcePathsRequireOriginalTreeAbsenceVerification",true).put("exactReversibleSourceImagesRetained",true).put("affectedBuildTargets",new JSONArray(targets)).put("originalLocalSourceModified",false)
            .put("candidateWholeBuildEstablished",false).put("independentWholeIntelligenceBehaviorEstablished",false).put("productionActivationAuthorized",false).put("externalEffectsAuthorized",false);
        if(java.util.Set.of("joint-historical-source-mechanism-transplantation","novel-source-defined-qualified-operator-composition").contains(result.optString("actualOwnedSourceConstructionRoute"))){
            JSONObject migration=result.getJSONObject("actualSourceMechanismMigration"),evaluation=result.getJSONObject("actualIndependentEvaluationPlan"),predecessor=result.getJSONObject("actualExactRecoverablePredecessor");
            if(!Boolean.TRUE.equals(migration.opt("actualExistingExternalSignaturesPreserved"))||!Boolean.TRUE.equals(migration.opt("actualFreshCompilerAndIndependentConnectionQualificationRequired"))||
                !Boolean.TRUE.equals(evaluation.opt("actualSeparatelyAuthoredFreshObjectiveCasesRequired"))||!Boolean.TRUE.equals(evaluation.opt("actualIndependentlyObservedMechanismReplacementStillUnqualified"))||
                !snapshot.getString("revision").equals(predecessor.opt("actualBuiltSourceIdentity"))||!currentSnapshot.optString("priorCandidateTransport").equals(predecessor.opt("actualPriorCandidateTransport")))
                throw new SecurityException("Original mechanism migration or independent candidate evaluation prerequisite changed.");
            body.put("actualSourceMechanismMigration",migration).put("actualIndependentEvaluationPlan",evaluation).put("actualExactRecoverablePredecessor",predecessor);
        }
        return new JSONObject().put("body",body).put("digest",pin(body));
    }
    static JSONObject quantum(Context app,ControlCognitiveTasks tasks,ControlCognitiveStore store,JSONObject request,ControlCognitiveTasks.Execution execution,ControlNativeCognition.Kernel call)throws Exception{
        if(!OP.equals(request.opt("operation"))||!AUTH.equals(request.opt("hostSelfSourceObjectiveAuthority")))throw new SecurityException("Reviewed built source objective required.");
        JSONObject scope=request.getJSONObject("reviewedSelfSourceObjective"),retained=retainedNativeCatalog(tasks,store,scope,call),fresh=admitWithCatalog(app,tasks,store,scope,retained,call);JSONObject stable=new JSONObject(request.toString());for(String key:new String[]{"requestId","grant","memoryBytes","memory_bytes","checkpoint"})stable.remove(key);
        // Resource renewal alters neither the original source scope nor the
        // evidence/competence identity. The scheduler separately verifies
        // its physical reservation and positive renewable resource fields.
        fresh.remove("memory_bytes");
        if(!pin(fresh).equals(pin(stable)))throw new SecurityException("Original self source improvement scope changed.");
        execution.checkCancelled();String identity=scope.getJSONObject("archive").getString("archiveIdentity");JSONObject snapshot=ControlSelfSource.snapshot(app,identity,()->{try{execution.checkCancelled();return false;}catch(Exception stopped){return true;}});
        JSONObject actualBase=snapshot;JSONObject upgrade=scope.optJSONObject("upgradeRevisionBasis");if(upgrade!=null){JSONObject prior=ControlSelfUpgradeFailureDiscovery.current(app,tasks,upgrade,scope.getString("originalObjective"));actualBase=ControlSelfUpgradeFailureDiscovery.candidateSnapshot(snapshot,prior);}
        JSONObject initial=scope.getJSONObject("localBudget"),host=request.getJSONObject("grant"),grant=new JSONObject(initial.toString());
        long reserved=request.getLong("memory_bytes"),admittedMemory=host.getLong("memoryBytes");
        if(reserved<=0||admittedMemory<=0||admittedMemory>reserved/4)throw new SecurityException("Native source work requires admitted physical resources.");
        // All of these fields limit local computation only. An actual
        // resource renewal can enlarge them without changing reviewed
        // original source, purpose, or any activation/publication scope.
        grant.put("memoryBytes",admittedMemory);
        for(String key:new String[]{"steps","primitiveWork","work"}){long sent=host.optLong(key,initial.getLong(key));if(sent<=0)throw new IllegalArgumentException("positive_native_resource_required");grant.put(key,sent);}
        JSONObject q=new JSONObject().put("operation","cognition.engineering.self.source_upgrade.propose").put("probeObjective",scope.getString("originalObjective")).put("snapshot",actualBase).put("grant",grant)
            .put("repairFromOriginalAuthoredEvidence",scope.getBoolean("repairFromOriginalAuthoredEvidence")).put("requestId",request.getString("requestId")).put("liveProjectCompetenceCatalog",retained);if(request.has("checkpoint"))q.put("checkpoint",request.getJSONObject("checkpoint"));
        if(upgrade!=null){q.put("actualOwnedSourceConstructionHistory",ControlSelfUpgradeFailureDiscovery.constructionHistory(tasks,upgrade));
            JSONObject compiler=ControlSelfUpgradeFailureDiscovery.compilerObservation(tasks,upgrade);if(compiler!=null)q.put("actualOwnedCompilerFailureObservation",compiler);
        }
        JSONArray originalSourceIdentities=new JSONArray();JSONObject failure=scope.optJSONObject("failureBasis");
        if(failure!=null){JSONArray reviewed=failure.optJSONArray("reviewedSourceScopes");for(int i=0;reviewed!=null&&i<reviewed.length();i++){JSONObject previous=reviewed.getJSONObject(i),row=new JSONObject();for(String key:new String[]{"sourceRoot","sourceId","sourceSha256","sha256","sourceScopeDigest","originalSourceContentPins"})if(previous.has(key))row.put(key,previous.get(key));originalSourceIdentities.put(row);}}
        q.put("sourceObservations",originalSourceIdentities);if(failure!=null&&failure.optJSONArray("actualNativeFailureComponentWitnesses")!=null)q.put("actualNativeFailureComponentWitnesses",failure.getJSONArray("actualNativeFailureComponentWitnesses"));
        if(failure!=null&&failure.has("actualUnifiedExperienceDeficiencyReview")){
            JSONObject actualFailure=ControlCognitionFailureDiscovery.capture(app,tasks,failure.getString("project"),failure.getString("conversation"),failure.getJSONObject("selection"),call);
            JSONObject actual=ControlUnifiedExperienceEvolution.current(store,failure.getString("project"),failure.getString("conversation"),actualFailure,failure.getJSONObject("actualUnifiedExperienceDeficiencyReview"));
            q.put("actualUnifiedExperienceDeficiency",actual.getJSONObject("gapRecord")).put("hostOriginalUnifiedExperienceDeficiencyRevalidated",true);JSONObject identityOnly=new JSONObject();JSONObject gap=actual.getJSONObject("gapRecord").getJSONObject("body");JSONArray independentPins=gap.optJSONArray("originalIndependentSourcePins");if(independentPins!=null)identityOnly.put("originalSourceContentPins",independentPins);JSONArray sourceRoots=gap.optJSONArray("sourceDependencies");if(sourceRoots!=null)identityOnly.put("sourceDependencies",sourceRoots);originalSourceIdentities.put(identityOnly);
        }
        JSONObject result=call.call(q);execution.checkCancelled();ControlProjectCompetence.validateCatalog(tasks,store,"Control",retained,call);admitWithCatalog(app,tasks,store,scope,retained,call);
        if(!"suspended".equals(result.optString("state"))&&(!Boolean.FALSE.equals(result.opt("publicationAuthorized"))||!Boolean.FALSE.equals(result.opt("externalEffectsAuthorized"))))throw new SecurityException("Unexpected source-improvement effect authority.");
        if(!"suspended".equals(result.optString("state"))){JSONObject candidate=reversibleCandidate(result,snapshot,actualBase);if(candidate!=null){
            if(upgrade!=null&&ControlSelfUpgradeFailureDiscovery.repeatsFailedTransport(tasks,upgrade,candidate.getJSONObject("body").getString("transportBindingSha256"))){
                result.put("state","native-self-evolution-repeated-previous-failed-source").put("repeatedFailedSourceTransport",candidate.getJSONObject("body").getString("transportBindingSha256")).put("newArchitecturalApproachRequired",true).put("objectiveComplete",false).put("selfSourceEvolutionTransaction",JSONObject.NULL);
            }else result.put("selfSourceEvolutionTransaction",candidate);
        }}
        if(upgrade!=null)result.put("actualWorkerUpgradeRevisionBasis",upgrade).put("previousCandidateSourceUsedAsActualRevisionBase",true);
        if(scope.optJSONObject("failureBasis")!=null)result.put("actualOriginalFailureBasis",scope.getJSONObject("failureBasis")).put("originalFailureSourceStillCurrent",true);
        return result.put("actualControlBuiltSourceIdentity",identity).put("actualControlBuiltSourceScope",scope.getJSONObject("archive")).put("originalControlSourceObjective",scope.getString("originalObjective"))
            .put("actualOriginalBuiltSourceRevalidated",true).put("ownerSuppliedEntryPoints",false).put("originalBuiltSourceModified",false).put("productionKernelActivated",false).put("actualWholeControlUpgradeCompiled",false);
    }
}
