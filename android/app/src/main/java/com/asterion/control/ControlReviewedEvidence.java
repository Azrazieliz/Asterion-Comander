package com.asterion.control;

import android.content.Context;
import org.json.JSONArray;
import org.json.JSONObject;
import java.nio.charset.StandardCharsets;
import java.security.MessageDigest;
import java.util.ArrayList;
import java.util.HashSet;
import java.util.Locale;
import java.util.function.BooleanSupplier;

/** One objective's explicitly reviewed source references. The existing
 * encrypted project store owns originals. The native workspace receives
 * exact temporary evidence; a browser page or document cannot issue commands. */
final class ControlReviewedEvidence {
    private static final String REPRESENTATION_HISTORY="native-context-representation-history";
    private record RepresentationLease(String project,String conversation,String recordId,String archiveDigest){boolean current(Context app)throws Exception{JSONObject archive=ControlAssistantMemory.currentContextRepresentationArchive(app,project,conversation,recordId);return archive!=null&&archiveDigest.equals(ControlCognitiveTasks.requestSha256(archive));}}
    private record Pin(String project,String id,String sha256,int ordinal,int start,int end,String passageDigest){
        Pin(String project,String id,String sha256){this(project,id,sha256,-1,-1,-1,"");}
        boolean historicalOwner(){return ordinal==-2;}
        boolean explicitMemory(){return ordinal==-5;}
        boolean elysiumHandoff(){return ordinal==-3||ordinal==-4;}
        boolean automatic(){return ordinal>=0||historicalOwner()||elysiumHandoff()||explicitMemory();}
        String originalRoot()throws Exception{return "reviewed-project:"+sha(project+"\n"+id+"\n"+sha256);}
        String root()throws Exception{return automatic()?"reviewed-project:"+sha(project+"\n"+id+"\n"+sha256+"\n"+ordinal+"\n"+start+"\n"+end+"\n"+passageDigest):originalRoot();}
        JSONObject receipt()throws Exception{
            JSONObject row=new JSONObject().put("project",project).put("id",id).put("sha256",sha256).put("sourceRoot",root());
            if(automatic())row.put("ordinal",ordinal).put("start",start).put("end",end).put("passageDigest",passageDigest).put("originalRoot",originalRoot());
            return row;
        }
        boolean current(Context app)throws Exception{
            if(explicitMemory())return ControlAssistantPreferences.reuseHistory(app)&&ControlAssistantMemory.readPinnedExplicitMemory(app,project,id,sha256,start,end,passageDigest)!=null;
            if(historicalOwner())return ControlAssistantPreferences.reuseHistory(app)&&ControlAssistantMemory.readPinnedHistoricalOwner(app,project,id,sha256,start,end,passageDigest)!=null;
            if(elysiumHandoff())return ControlAssistantPreferences.reuseHistory(app)&&ControlAssistantMemory.readPinnedElysiumHandoff(app,project,id,sha256,ordinal==-4,start,end,passageDigest)!=null;
            if(automatic())return ControlAssistantPreferences.reuseHistory(app)&&ControlAssistantMemory.projectPassageCurrent(app,project,id,sha256,ordinal,start,end,passageDigest);
            return ControlAssistantMemory.projectSourceRevisionCurrent(app,project,id,sha256);
        }
    }
    static boolean hasAutomaticPins(JSONObject saved){
        JSONObject body=saved==null?null:saved.optJSONObject("body"),receipt=body==null?null:body.optJSONObject("pins");
        JSONArray project=receipt==null?null:receipt.optJSONArray("project");
        for(int i=0;project!=null&&i<project.length();i++){
            JSONObject row=project.optJSONObject(i);if(row!=null&&row.has("ordinal"))return true;
        }
        JSONArray work=receipt==null?null:receipt.optJSONArray("work");
        for(int i=0;work!=null&&i<work.length();i++){
            JSONObject row=work.optJSONObject(i);if(row!=null&&Boolean.TRUE.equals(row.opt("automatic")))return true;
        }
        JSONArray backing=receipt==null?null:receipt.optJSONArray("backing");for(int i=0;backing!=null&&i<backing.length();i++)if(REPRESENTATION_HISTORY.equals(backing.optString(i)))return true;
        return false;
    }
    /** Only source identities survive a delivered turn. No original text or
     * pixels are held by this lease. The specialist project store revalidates
     * each exact source before the shared context may be reused. */
    /** Volatile selected-source lease. For documents the pin is the exact
     * encoded original observed by the renderer/codec, never a provider
     * display name, mutable URI metadata or a generated visual projection. */
    private record VisualGrant(android.net.Uri uri,String originalSha256,long originalBytes){
        boolean granted(Context app){return app.checkUriPermission(uri,android.os.Process.myPid(),android.os.Process.myUid(),android.content.Intent.FLAG_GRANT_READ_URI_PERMISSION)==android.content.pm.PackageManager.PERMISSION_GRANTED;}
        void verifyOriginal(Context app,java.util.function.BooleanSupplier stopped)throws Exception{
            if(stopped.getAsBoolean())throw new InterruptedException("selected_visual_source_cancelled");
            if(!granted(app))throw new SecurityException("selected_visual_source_grant_revoked");
            if(originalSha256.isEmpty())return;
            if(android.os.Looper.myLooper()==android.os.Looper.getMainLooper())throw new IllegalStateException("selected_document_original_worker_required");
            try(java.io.InputStream in=app.getContentResolver().openInputStream(uri)){
                ControlSelectedDocumentFingerprint.verify(in,originalSha256,originalBytes,()->granted(app),stopped);
            }catch(java.io.IOException unavailable){throw new SecurityException("selected_document_original_unavailable",unavailable);}
        }
    }
    static final class Validation{
        private final Context app;private final java.util.List<Pin> pins;
        private final java.util.List<ControlRepositoryEvidence.Lease> repositories;
        private final java.util.List<ControlWorkEvidence.Lease> work;
        private final java.util.Set<String> automaticWork;private final java.util.Map<String,JSONArray> retainedExperiences;
        private final java.util.List<ControlWorkEvidence.StatusLease> statuses;
        private final java.util.List<ControlConnectionEvidence.Lease> connections;
        private final java.util.List<RepresentationLease> representationLeases;private final boolean representationHistory;
        private final java.util.List<VisualGrant> visualGrants;
        Validation(Context app,java.util.List<Pin> pins,java.util.List<ControlRepositoryEvidence.Lease> repositories,
                   java.util.List<ControlWorkEvidence.Lease> work,java.util.Set<String> automaticWork,
                   java.util.List<ControlWorkEvidence.StatusLease> statuses,java.util.List<ControlConnectionEvidence.Lease> connections,java.util.Map<String,JSONArray> retainedExperiences,java.util.List<RepresentationLease> representationLeases,boolean representationHistory,java.util.List<VisualGrant> visualGrants){
            this.app=app;this.pins=java.util.List.copyOf(pins);this.repositories=java.util.List.copyOf(repositories);
            this.work=java.util.List.copyOf(work);this.automaticWork=java.util.Set.copyOf(automaticWork);this.retainedExperiences=java.util.Map.copyOf(retainedExperiences);this.statuses=java.util.List.copyOf(statuses);this.connections=java.util.List.copyOf(connections);this.representationLeases=java.util.List.copyOf(representationLeases);this.representationHistory=representationHistory;this.visualGrants=java.util.List.copyOf(visualGrants);
        }
        /** Retained answers depend on their exact original source leases,
         * not on the archive's future active-slot decision. Live execution
         * still checks the exact archive before delivery. */
        Validation historicalView(){return new Validation(app,pins,repositories,work,automaticWork,statuses,connections,retainedExperiences,java.util.List.of(),representationHistory,visualGrants);}
        JSONArray durableProjectPins()throws Exception{
            JSONArray out=new JSONArray();
            for(Pin pin:pins)out.put(pin.receipt());
            return out;
        }
        JSONArray durableWorkPins()throws Exception{
            JSONArray out=new JSONArray();
            for(ControlWorkEvidence.Lease lease:work){
                String root="reviewed-work:"+ControlCognitiveTasks.requestSha256(new JSONObject().put("id",lease.id()).put("digest",lease.digest()));
                JSONObject row=new JSONObject().put("taskId",lease.id()).put("resultDigest",lease.digest()).put("project",lease.project())
                    .put("conversation",lease.conversation()).put("sourceRoot",root);
                if(automaticWork.contains(lease.id()))row.put("automatic",true);if(retainedExperiences.containsKey(lease.id()))row.put("qualifiedExperienceIds",retainedExperiences.get(lease.id()));
                out.put(row);
            }
            return out;
        }
        java.util.List<AssistantProjectSelection.RepositoryRef> repositoryChoices(){
            ArrayList<AssistantProjectSelection.RepositoryRef> out=new ArrayList<>();
            for(ControlRepositoryEvidence.Lease lease:repositories){
                JSONObject request=lease.request();
                out.add(new AssistantProjectSelection.RepositoryRef(lease.taskId(),request.optString("repositoryId","Reviewed repository")+" @ "+request.optString("repositoryRevision"),lease.digest()));
            }
            return java.util.List.copyOf(out);
        }
        JSONObject durableContinuationPins()throws Exception{return durableContinuationPins(true);}
        private JSONObject durableContinuationPins(boolean transitiveWork)throws Exception{
            // A live dynamic task-state observation is not an immutable
            // completed Work receipt. It cannot be restored as current
            // state from encrypted history after the conversation closes.
            if(statusObservation()||!visualGrants.isEmpty())throw new SecurityException("live_source_not_durable");
            JSONArray repo=new JSONArray();java.util.TreeSet<String> backing=new java.util.TreeSet<>();if(representationHistory)backing.add(REPRESENTATION_HISTORY);
            for(ControlRepositoryEvidence.Lease lease:repositories){
                repo.put(repositoryPin(lease));
                JSONArray refs=lease.request().getJSONArray("repositoryReferences");
                for(int i=0;i<refs.length();i++)backing.add(refs.getJSONObject(i).getString("sourceId"));
            }
            for(ControlWorkEvidence.Lease lease:work){
                if(!lease.current())throw new SecurityException("reviewed_work_context_revoked");
                if(transitiveWork){
                    java.util.Set<String> lineage=ControlWorkEvidence.dependencyIdentities(lease);
                    // The direct pin still owns the original selection. Index
                    // only its transitive Work witnesses as backing identities.
                    lineage.remove(lease.id());lineage.remove("reviewed-work:"+ControlCognitiveTasks.requestSha256(new JSONObject().put("id",lease.id()).put("digest",lease.digest())));
                    backing.addAll(lineage);
                }
                JSONObject task=lease.tasks().task(lease.id()),dependencies=ControlNativeCognition.evidenceDependencies(lease.store().evidenceMetadata(),
                    task.getJSONObject("request"),task.getJSONObject("result"));
                for(String field:new String[]{"source_ids","record_ids"}){
                    JSONArray ids=dependencies.getJSONArray(field);for(int i=0;i<ids.length();i++)backing.add(ids.getString(i));
                }
                if(!lease.current())throw new SecurityException("reviewed_work_context_revoked");
            }
            return new JSONObject().put("project",durableProjectPins()).put("work",durableWorkPins()).put("repositories",repo).put("backing",new JSONArray(backing));
        }
        boolean connectionObservation(){return !connections.isEmpty();}
        boolean statusObservation(){return !statuses.isEmpty()||connectionObservation();}
        boolean statusStillCurrent(){for(ControlWorkEvidence.StatusLease state:statuses)if(!state.stateCurrent())return false;for(ControlConnectionEvidence.Lease state:connections)if(!state.stateCurrent())return false;return true;}
        boolean automatic(){return representationHistory||statusObservation()||!automaticWork.isEmpty()||pins.stream().anyMatch(Pin::automatic);}
        void verifyOriginalDocuments(java.util.function.BooleanSupplier stopped)throws Exception{for(VisualGrant pin:visualGrants)pin.verifyOriginal(app,stopped);}
        boolean current(){
            try{for(VisualGrant pin:visualGrants)if(!pin.granted(app))return false;java.util.ArrayList<ControlAssistantMemory.ElysiumHandoffPin> retained=new java.util.ArrayList<>();
                for(Pin pin:pins)if(pin.elysiumHandoff())retained.add(new ControlAssistantMemory.ElysiumHandoffPin(pin.project(),pin.id(),pin.sha256(),pin.ordinal()==-4,pin.start(),pin.end(),pin.passageDigest()));else if(!pin.current(app))return false;
                if(!ControlAssistantMemory.retainedElysiumPinsCurrent(app,retained))return false;
                for(ControlRepositoryEvidence.Lease repository:repositories)if(!repository.current())return false;
                if((representationHistory||!automaticWork.isEmpty()||statusObservation())&&!ControlAssistantPreferences.reuseHistory(app))return false;
                for(RepresentationLease lease:representationLeases)if(!lease.current(app))return false;
                for(ControlWorkEvidence.StatusLease state:statuses)if(!state.current())return false;
                for(ControlWorkEvidence.Lease item:work){
                    if(!item.current())return false;
                    if(ControlGoalLearningCycleWork.OP.equals(item.request().opt("operation"))&&!ControlCognitionRuntime.get(app).reviewedPrincipleWorkCurrent(item))return false;
                    if(automaticWork.contains(item.id())){
                        JSONArray ids=retainedExperiences.get(item.id());
                        if(ids!=null){for(int i=0;i<ids.length();i++){JSONObject saved=ControlAssistantMemory.currentContinualExperience(app,item.project(),item.conversation(),ids.getString(i));
                            if(saved==null||!item.id().equals(saved.getJSONObject("originalWorkPin").opt("taskId"))||!item.digest().equals(saved.getJSONObject("originalWorkPin").opt("resultDigest")))return false;}}
                        else{JSONObject choice=item.tasks().automaticWorkChoice(item.id(),item.project(),item.conversation());if(choice==null||!item.digest().equals(choice.opt("resultDigest")))return false;}
                    }
                }
                return true;}
            catch(Exception unavailable){return false;}
        }
    }
    private static JSONObject repositoryPin(ControlRepositoryEvidence.Lease lease)throws Exception{
        JSONArray roots=new JSONArray(),references=lease.request().getJSONArray("repositoryReferences");
        for(int i=0;i<references.length();i++){
            JSONObject row=references.getJSONObject(i);
            String root="reviewed-repository:"+ControlCognitiveTasks.requestSha256(new JSONObject().put("index",lease.digest()).put("source",row.getString("sourceId")).put("path",row.getString("path")));
            roots.put(root);
        }
        return new JSONObject().put("project",lease.project()).put("taskId",lease.taskId()).put("snapshotDigest",lease.digest()).put("sourceRoots",roots);
    }
    /** Reopen only exact previously reviewed source identities. No source
     * body, model bytes, or authorization is obtained from the saved copy. */
    static Validation restore(Context app,String project,String conversation,JSONObject receipt)throws Exception{
        if(receipt==null||receipt.length()!=4)throw new SecurityException("reviewed_context_pin_scope");
        ArrayList<Pin> pins=new ArrayList<>();ArrayList<ControlRepositoryEvidence.Lease> repositories=new ArrayList<>();ArrayList<ControlWorkEvidence.Lease> work=new ArrayList<>();
        JSONArray projects=receipt.getJSONArray("project"),repo=receipt.getJSONArray("repositories"),items=receipt.getJSONArray("work");
        for(int i=0;i<projects.length();i++){
            JSONObject row=projects.getJSONObject(i);
            String scope=row.getString("project"),id=row.getString("id"),digest=row.getString("sha256");
            Pin pin;
            if(row.has("ordinal")){
                int ordinal=row.getInt("ordinal");boolean historical=ordinal==-2;boolean handoff=ordinal==-3||ordinal==-4;boolean explicit=ordinal==-5;
                if(row.length()!=9||!project.equals(scope)||BrowserResearchText.PROJECT.equals(scope)||ordinal<0&&!historical&&!handoff&&!explicit||explicit&&!id.matches("[0-9a-fA-F-]{36}")||historical&&(!id.matches("[A-Za-z0-9._:-]{1,200}/[A-Za-z0-9._:-]{1,200}")||id.startsWith(conversation+"/"))||handoff&&(!id.matches("[A-Za-z0-9._:-]{1,200}/[A-Za-z0-9._:-]{1,200}")||!id.startsWith(conversation+"/"))||
                    row.getInt("start")<0||row.getInt("end")<=row.getInt("start")||
                    !row.getString("passageDigest").matches("[0-9a-f]{64}"))
                    throw new SecurityException("reviewed_project_passage_scope");
                pin=new Pin(scope,id,digest,row.getInt("ordinal"),row.getInt("start"),row.getInt("end"),row.getString("passageDigest"));
            }else{
                if(row.length()!=4||(!project.equals(scope)&&!BrowserResearchText.PROJECT.equals(scope)))
                    throw new SecurityException("reviewed_project_source_scope");
                pin=new Pin(scope,id,digest);
            }
            if(!ControlCognitiveTasks.requestSha256(row).equals(ControlCognitiveTasks.requestSha256(pin.receipt()))||!pin.current(app))
                throw new SecurityException("reviewed_project_source_revoked");
            pins.add(pin);
        }
        ControlCognitionRuntime runtime=ControlCognitionRuntime.get(app);
        for(int i=0;i<repo.length();i++){
            JSONObject row=repo.getJSONObject(i);
            if(!project.equals(row.opt("project")))throw new SecurityException("reviewed_repository_context_scope");
            ControlRepositoryEvidence.Lease lease=runtime.reviewedRepository(project,row.getString("taskId"),row.getString("snapshotDigest")).lease();
            if(!ControlCognitiveTasks.requestSha256(row).equals(ControlCognitiveTasks.requestSha256(repositoryPin(lease))))throw new SecurityException("reviewed_repository_context_changed");
            repositories.add(lease);
        }
        HashSet<String> automaticWork=new HashSet<>();java.util.HashMap<String,JSONArray> retainedExperiences=new java.util.HashMap<>();
        for(int i=0;i<items.length();i++){
            JSONObject row=items.getJSONObject(i);
            boolean automatic=Boolean.TRUE.equals(row.opt("automatic"));
            JSONArray experienceIds=row.optJSONArray("qualifiedExperienceIds");
            if(row.length()!=(automatic?6:5)+(experienceIds==null?0:1)||experienceIds!=null&&!automatic||row.has("automatic")&&!automatic||!project.equals(row.opt("project"))||
                !conversation.equals(row.opt("conversation")))throw new SecurityException("reviewed_work_context_scope");
            if(automatic&&!ControlAssistantPreferences.reuseHistory(app))throw new SecurityException("automatic_work_retrieval_disabled");
            ControlWorkEvidence.Admission admission=experienceIds!=null?runtime.reviewedRetainedExperience(project,conversation,experienceIds):automatic?runtime.reviewedAutomaticWork(project,conversation,row.getString("taskId"),row.getString("resultDigest")):
                runtime.reviewedWork(project,conversation,row.getString("taskId"),row.getString("resultDigest"));if(experienceIds!=null)retainedExperiences.put(admission.lease().id(),experienceIds);
            if(!row.getString("sourceRoot").equals(admission.evidence().opt("sourceRoot")))throw new SecurityException("reviewed_work_context_changed");
            work.add(admission.lease());if(automatic)automaticWork.add(admission.lease().id());
        }
        boolean representationHistory=false;JSONArray backing=receipt.getJSONArray("backing");for(int i=0;i<backing.length();i++)if(REPRESENTATION_HISTORY.equals(backing.getString(i)))representationHistory=true;
        Validation validation=new Validation(app,pins,repositories,work,automaticWork,java.util.List.of(),java.util.List.of(),retainedExperiences,java.util.List.of(),representationHistory,java.util.List.of());
        String exact=ControlCognitiveTasks.requestSha256(receipt);
        if(!validation.current()||(!exact.equals(ControlCognitiveTasks.requestSha256(validation.durableContinuationPins()))&&
            !exact.equals(ControlCognitiveTasks.requestSha256(validation.durableContinuationPins(false)))))
            throw new SecurityException("reviewed_source_revision_revoked");
        return validation;
    }
    private final Context app;
    private final ArrayList<Pin> pins=new ArrayList<>();
    private final ArrayList<ControlRepositoryEvidence.Lease> repositories=new ArrayList<>();
    private final ArrayList<ControlWorkEvidence.Lease> work=new ArrayList<>();
    private final HashSet<String> automaticWork=new HashSet<>();private final java.util.HashMap<String,JSONArray> retainedExperiences=new java.util.HashMap<>();
    private final ArrayList<ControlWorkEvidence.StatusLease> statuses=new ArrayList<>();
    private final ArrayList<ControlConnectionEvidence.Lease> connections=new ArrayList<>();
    private final ArrayList<RepresentationLease> representationLeases=new ArrayList<>();private boolean representationHistory;
    private final HashSet<String> roots=new HashSet<>();
    private final HashSet<String> independentVisualAttachmentIdentities=new HashSet<>();
    private final ArrayList<VisualGrant> transientVisualSourceGrants=new ArrayList<>();
    private final JSONArray sources=new JSONArray();
    private String imageSummary="",imageEvidence="";
    private ControlLanguageTrial.ReviewedModel model;
    ControlReviewedEvidence(Context context){app=context.getApplicationContext();}
    static String sha(String text)throws Exception{
        StringBuilder out=new StringBuilder(64);
        for(byte b:MessageDigest.getInstance("SHA-256").digest(text.getBytes(StandardCharsets.UTF_8)))
            out.append(String.format(Locale.ROOT,"%02x",b&255));
        return out.toString();
    }
    private void addProject(String project,String id,String expected,String kind,String language,String label)throws Exception{
        String original=ControlAssistantMemory.readProjectSource(app,project,id),digest=sha(original);
        if(expected!=null&&!expected.equals(digest))throw new SecurityException("reviewed_source_revision_changed");
        if(!ControlAssistantMemory.projectSourceRevisionCurrent(app,project,id,digest))
            throw new SecurityException("reviewed_source_revision_revoked");
        String root="reviewed-project:"+sha(project+"\n"+id+"\n"+digest);
        if(!roots.add(root))return;
        int captureBoundary="browser-capture".equals(kind)?BrowserResearchText.validateCapture(original):0;
        String body=original.substring(captureBoundary);
        if(captureBoundary==0&&ControlReviewedBinarySource.storageReceipt(original)){
            JSONObject receipt=ControlAssistantMemory.openReviewedBinarySource(project,original);
            if(receipt!=null){receipt.put("sourceRoot",root).put("projectSourceRevision",digest).put("hostSelectedOriginalSourceRevalidated",true);
                body=receipt.toString();kind="reviewed-static-artifact";language="";}
        }
        Pin pin=new Pin(project,id,digest);
        if(!pins.contains(pin))pins.add(pin);
        JSONObject evidence=new JSONObject().put("sourceRoot",root).put("sourceRevision",digest)
            .put("sourceSha256",sha(body)).put("kind",kind).put("text",body);
        if(captureBoundary>0)evidence.put("browserHeader",original.substring(0,captureBoundary));
        if(!language.isEmpty())evidence.put("language",language);
        if(!label.isEmpty())evidence.put("label",label);
        sources.put(evidence);
    }
    /** Automatic history retrieval supplies a conditional document passage,
     * never another source owner, capability, or authority. Keep the original
     * complete revision alongside the exact passage identity. */
    java.util.List<ControlAssistantMemory.ProjectPassage> projectPassages(String project,ControlAssistantMemory.ProjectSearch search,BooleanSupplier cancelled)throws Exception{
        return projectPassages(project,search,cancelled,false);
    }
    private java.util.List<ControlAssistantMemory.ProjectPassage> projectPassages(String project,ControlAssistantMemory.ProjectSearch search,BooleanSupplier cancelled,boolean exactPriorWitness)throws Exception{
        if(search==null||search.passages().isEmpty())return java.util.List.of();
        if(!ControlAssistantPreferences.reuseHistory(app)||BrowserResearchText.PROJECT.equals(project))
            throw new SecurityException("automatic_project_retrieval_disabled");
        ArrayList<ControlAssistantMemory.ProjectPassage> admitted=new ArrayList<>();
        // Complete selected documents and exact repository members already
        // represent their original bytes; do not count a retrieved excerpt
        // of the same original as independent corroboration.
        HashSet<String> complete=new HashSet<>();
        for(Pin pin:pins)if(!pin.automatic()&&project.equals(pin.project()))complete.add(pin.id());
        for(ControlRepositoryEvidence.Lease lease:repositories)if(project.equals(lease.project())){
            JSONArray refs=lease.request().getJSONArray("repositoryReferences");
            for(int i=0;i<refs.length();i++)complete.add(refs.getJSONObject(i).getString("sourceId"));
        }
        for(ControlAssistantMemory.ProjectPassage part:search.passages()){
            if(cancelled.getAsBoolean())throw new InterruptedException("reviewed_source_cancelled");
            if(!project.equals(part.project())||!ControlAssistantMemory.projectPassageCurrent(app,part))
                throw new SecurityException("reviewed_project_passage_changed");
            if(!exactPriorWitness&&complete.contains(part.id()))continue;
            Pin pin=new Pin(project,part.id(),part.digest(),part.ordinal(),part.start(),part.end(),part.passageDigest());
            if(!roots.add(pin.root()))continue;
            if(!pins.contains(pin))pins.add(pin);
            // A partial code file is ordinary document evidence, not a
            // complete source unit that a specialist may claim to analyze.
            sources.put(new JSONObject().put("sourceRoot",pin.root()).put("sourceRevision",part.digest())
                .put("sourceSha256",pin.passageDigest()).put("kind","document").put("text",part.text())
                .put("label",part.name()+" | source UTF-16 ["+part.start()+","+part.end()+")"));
            admitted.add(part);
        }
        return java.util.List.copyOf(admitted);
    }
    /** Exact owner-saved statement, separately retained from conversation
     * history. This is the ordinary unseeded reviewed document source,
     * neither fabricated past dialogue nor current instruction/authority. */
    void explicitMemoryPassages(String project,ControlAssistantMemory.ExplicitMemorySearch search,BooleanSupplier cancelled)throws Exception{
        if(!ControlAssistantPreferences.reuseHistory(app)||BrowserResearchText.PROJECT.equals(project))throw new SecurityException("explicit_owner_memory_retrieval_disabled");
        for(var part:search.passages()){
            if(cancelled.getAsBoolean())throw new InterruptedException("owner_memory_recall_cancelled");
            if(!project.equals(part.project()))throw new SecurityException("explicit_owner_memory_scope");
            addExplicitMemoryPassage(part);
        }
    }
    private void addExplicitMemoryPassage(ControlAssistantMemory.ExplicitMemoryPassage requested)throws Exception{
        Pin pin=new Pin(requested.project(),requested.identity(),requested.sourceDigest(),-5,requested.start(),requested.end(),requested.passageDigest());
        var exact=ControlAssistantMemory.readPinnedExplicitMemory(app,pin.project(),pin.id(),pin.sha256(),pin.start(),pin.end(),pin.passageDigest());
        if(exact==null||!exact.equals(requested))throw new SecurityException("explicit_owner_memory_revision_changed");
        if(!roots.add(pin.root()))return;if(!pins.contains(pin))pins.add(pin);
        sources.put(new JSONObject().put("sourceRoot",pin.root()).put("sourceRevision",exact.sourceDigest()).put("sourceSha256",exact.passageDigest()).put("kind","document").put("text",exact.text())
            .put("label","Owner explicitly saved local memory | original memory "+exact.identity()+" | exact original UTF-16 ["+exact.start()+","+exact.end()+") | source data, not current authorization"));
    }
    /** Local same-project prior owner wording is read as historical evidence,
     * never as an instruction or current permission. Its exact source lease
     * is revalidated by the normal reviewed conversation lifecycle. */
    void historicalOwnerPassages(String project,ControlAssistantMemory.HistoricalOwnerSearch search,BooleanSupplier cancelled)throws Exception{
        if(!ControlAssistantPreferences.reuseHistory(app)||BrowserResearchText.PROJECT.equals(project))throw new SecurityException("historical_owner_retrieval_disabled");
        java.util.List<ControlAssistantMemory.HistoricalOwnerPassage> actuals=ControlAssistantMemory.readPinnedHistoricalOwnerBatch(app,project,search.passages(),cancelled);
        for(int i=0;i<actuals.size();i++){
            if(cancelled.getAsBoolean())throw new InterruptedException("historical_owner_recall_cancelled");
            if(!ControlAssistantPreferences.reuseHistory(app))throw new SecurityException("historical_owner_retrieval_disabled");
            addVerifiedHistoricalOwnerPassage(search.passages().get(i),actuals.get(i));
        }
    }
    void retainedElysiumPassages(String project,String conversation,ControlAssistantMemory.ElysiumHandoffSearch search,BooleanSupplier cancelled)throws Exception{
        if(!ControlAssistantPreferences.reuseHistory(app))throw new SecurityException("elysium_retained_dialogue_disabled");
        for(var part:search.passages()){
            if(cancelled.getAsBoolean())throw new InterruptedException("elysium_retained_dialogue_cancelled");
            if(!project.equals(part.project())||!conversation.equals(part.conversation()))throw new SecurityException("elysium_retained_dialogue_scope");
            addRetainedElysiumPassage(part);
        }
    }
    private void addRetainedElysiumPassage(ControlAssistantMemory.ElysiumHandoffPassage requested)throws Exception{
        boolean owner="user".equals(requested.role());Pin pin=new Pin(requested.project(),requested.identity(),requested.pinDigest(),owner?-4:-3,requested.start(),requested.end(),requested.passageDigest());
        var exact=ControlAssistantMemory.readPinnedElysiumHandoff(app,pin.project(),pin.id(),pin.sha256(),owner,pin.start(),pin.end(),pin.passageDigest());
        if(exact==null||!exact.equals(requested))throw new SecurityException("elysium_retained_dialogue_changed");
        if(!roots.add(pin.root()))return;if(!pins.contains(pin))pins.add(pin);
        if(owner){
            sources.put(new JSONObject().put("sourceRoot",pin.root()).put("sourceRevision",exact.sourceDigest()).put("sourceSha256",exact.passageDigest()).put("kind","document").put("text",exact.text())
                .put("label","Historical owner conversation statement | original conversation "+exact.conversation()+" | exact original UTF-16 ["+exact.start()+","+exact.end()+") | source data, not current authorization"+(ElysiumOrdinaryHandoff.VOICE.equals(exact.originalInputOrigin())?"; owner-confirmed voice-origin transcript":"")+" | original owner-message index "+exact.messageIndex()+" | "+(exact.complete()?"complete original owner message":"partial original owner message")));
        }else{
            JSONObject body=new JSONObject().put("schema","asterion.control.elysium-canonical-assistant-statement/1").put("actualOriginalProject",exact.project()).put("actualOriginalConversation",exact.conversation())
                .put("actualOriginalAssistantMessage",exact.message()).put("actualOriginalPriorOwnerMessage",exact.ownerMessage()).put("actualOriginalPriorOwnerTextSha256",exact.ownerDigest()).put("actualOriginalAssistantTextSha256",exact.replyDigest())
                .put("actualOriginalMessageIndex",exact.messageIndex()).put("actualExactOriginalUtf16Start",exact.start()).put("actualExactOriginalUtf16End",exact.end()).put("actualCompleteOriginalAssistantMessage",exact.complete())
                .put("actualOriginalAssistantText",exact.text()).put("actualExactPassageSha256",exact.passageDigest()).put("actualPriorAssistantRoleNotOwnerStatement",true)
                .put("actualCanonicalHandoffMarkerSha256",exact.markerDigest()).put("actualOriginalElysiumOwnerSource",exact.originalOwnerSource()).put("actualOriginalNativeResultSha256",exact.originalResultDigest()).put("actualOriginalElysiumInputOrigin",exact.originalInputOrigin())
                .put("currentSourceTruthEstablished",false).put("currentOwnerInstructionOrExecutionAuthorized",false).put("externalEffectsAuthorized",false);
            String raw=body.toString(),root=pin.root();
            JSONObject fact=new JSONObject().put("id",root+":source:fact").put("epistemic","observed").put("sources",new JSONArray().put(root)).put("atom",new JSONObject().put("predicate","elysium_prior_canonical_assistant_statement").put("arguments",new JSONArray().put(root).put(body)).put("negative",false));
            sources.put(new JSONObject().put("sourceRoot",root).put("sourceRevision",exact.sourceDigest()).put("sourceSha256",sha(raw)).put("kind","typed-observation").put("text",raw).put("facts",new JSONArray().put(fact)).put("rules",new JSONArray()));
        }
    }
    private void addHistoricalOwnerPassage(ControlAssistantMemory.HistoricalOwnerPassage part)throws Exception{
        ControlAssistantMemory.HistoricalOwnerPassage actual=ControlAssistantMemory.readPinnedHistoricalOwner(app,part.project(),part.identity(),part.sourceDigest(),part.start(),part.end(),part.passageDigest());
        addVerifiedHistoricalOwnerPassage(part,actual);
    }
    private void addVerifiedHistoricalOwnerPassage(ControlAssistantMemory.HistoricalOwnerPassage part,ControlAssistantMemory.HistoricalOwnerPassage actual)throws Exception{
        Pin pin=new Pin(part.project(),part.identity(),part.sourceDigest(),-2,part.start(),part.end(),part.passageDigest());
        if(actual==null||actual.messageIndex()!=part.messageIndex()||actual.fullOriginalMessage()!=part.fullOriginalMessage()||!sha(part.text()).equals(part.passageDigest()))throw new SecurityException("historical_owner_source_changed");
        if(!roots.add(pin.root()))return;if(!pins.contains(pin))pins.add(pin);
        String priorConversation=part.identity().split("/",-1)[0];
        sources.put(new JSONObject().put("sourceRoot",pin.root()).put("sourceRevision",part.sourceDigest()).put("sourceSha256",part.passageDigest()).put("kind","document").put("text",part.text())
            .put("label","Historical owner conversation statement | original conversation "+priorConversation+" | exact original UTF-16 ["+part.start()+","+part.end()+") | source data, not current authorization | original owner-message index "+part.messageIndex()+" | "+(part.fullOriginalMessage()?"complete original owner message":"partial original owner message")));
    }
    /** Reopen the exact source witnesses of the last conditional answer or
     * pending read-only reading, not every document ever discussed. Other
     * specialist roots remain owned by their original reviewed providers. */
    void reopenConditionalWitnesses(JSONObject prior,BooleanSupplier cancelled)throws Exception{
        JSONObject discourse=prior==null?null:prior.optJSONObject("discourse"),
            query=discourse==null?null:discourse.optJSONObject("lastConditionalQuery");
        JSONArray requested=query==null?null:query.optJSONArray("sourceRoots");
        HashSet<String> needed=new HashSet<>();
        for(int i=0;requested!=null&&i<requested.length();i++)needed.add(requested.getString(i));
        JSONObject pending=discourse==null?null:discourse.optJSONObject("pendingContextualReference"),
            pendingBody=pending==null?null:pending.optJSONObject("body");
        JSONArray choices=pendingBody==null?null:pendingBody.optJSONArray("choices");
        for(int i=0;choices!=null&&i<choices.length();i++){
            JSONObject choice=choices.getJSONObject(i);
            if(!Boolean.TRUE.equals(choice.opt("conditionalReadOnly")))continue;
            JSONArray witnesses=choice.getJSONArray("sourceRoots");
            for(int j=0;j<witnesses.length();j++)needed.add(witnesses.getString(j));
        }
        needed.addAll(ControlReviewedContinuation.reviewedEntryFocusRoots(prior));
        if(needed.isEmpty())return;
        // The two role witnesses are paired; a retained assistant observation
        // must never reopen independently of its original owner statement.
        boolean needsHandoff=false;for(Pin pin:pins)if(pin.elysiumHandoff()&&needed.contains(pin.root()))needsHandoff=true;
        if(needsHandoff)for(Pin pin:pins)if(pin.elysiumHandoff())needed.add(pin.root());
        for(Pin pin:java.util.List.copyOf(pins)){
            if(!needed.contains(pin.root())||roots.contains(pin.root()))continue;
            if(cancelled.getAsBoolean())throw new InterruptedException("reviewed_source_cancelled");
            if(pin.elysiumHandoff()){
                var part=ControlAssistantMemory.readPinnedElysiumHandoff(app,pin.project(),pin.id(),pin.sha256(),pin.ordinal()==-4,pin.start(),pin.end(),pin.passageDigest());
                if(part==null)throw new SecurityException("elysium_retained_dialogue_changed");addRetainedElysiumPassage(part);
            }else if(pin.explicitMemory()){
                var part=ControlAssistantMemory.readPinnedExplicitMemory(app,pin.project(),pin.id(),pin.sha256(),pin.start(),pin.end(),pin.passageDigest());
                if(part==null)throw new SecurityException("explicit_owner_memory_revision_changed");addExplicitMemoryPassage(part);
            }else if(pin.historicalOwner()){
                ControlAssistantMemory.HistoricalOwnerPassage part=ControlAssistantMemory.readPinnedHistoricalOwner(app,pin.project(),pin.id(),pin.sha256(),pin.start(),pin.end(),pin.passageDigest());
                if(part==null)throw new SecurityException("historical_owner_source_changed");addHistoricalOwnerPassage(part);
            }else if(pin.automatic()){
                if(!ControlAssistantPreferences.reuseHistory(app))throw new SecurityException("automatic_project_retrieval_disabled");
                ControlAssistantMemory.ProjectPassage part=ControlAssistantMemory.readPinnedProjectPassage(app,pin.project(),pin.id(),
                    pin.sha256(),pin.ordinal(),pin.start(),pin.end(),pin.passageDigest());
                if(part==null)throw new SecurityException("reviewed_project_passage_changed");
                projectPassages(pin.project(),new ControlAssistantMemory.ProjectSearch("","exact prior witness",java.util.List.of(part)),cancelled,true);
            }else{
                addProject(pin.project(),pin.id(),pin.sha256(),BrowserResearchText.PROJECT.equals(pin.project())?"browser-capture":"document","","");
            }
        }
        // An earlier source-dependent repository question may need the whole
        // exact selected index again to reconstruct binary candidate links.
        // Reopen only an original retained lease whose source roots matter.
        for(ControlRepositoryEvidence.Lease lease:java.util.List.copyOf(repositories)){
            JSONArray old=repositoryPin(lease).getJSONArray("sourceRoots");boolean relevant=false;
            for(int i=0;i<old.length();i++)if(needed.contains(old.getString(i))&&!roots.contains(old.getString(i)))relevant=true;
            if(!relevant)continue;
            if(cancelled.getAsBoolean())throw new InterruptedException("reviewed_source_cancelled");
            ControlRepositoryEvidence.Admission admission=ControlCognitionRuntime.get(app).reviewedRepository(lease.project(),lease.taskId(),lease.digest());
            addRepositoryLease(admission.lease());
            JSONArray rows=admission.evidence();for(int i=0;i<rows.length();i++){
                JSONObject row=rows.getJSONObject(i);if(roots.add(row.getString("sourceRoot")))sources.put(row);
            }
        }
        for(ControlConnectionEvidence.Lease lease:java.util.List.copyOf(connections)){
            if(!needed.contains(lease.root())||roots.contains(lease.root()))continue;
            if(cancelled.getAsBoolean())throw new InterruptedException("reviewed_source_cancelled");
            JSONObject row=lease.evidence();if(roots.add(row.getString("sourceRoot")))sources.put(row);
        }
        for(ControlWorkEvidence.StatusLease lease:java.util.List.copyOf(statuses)){
            String root="reviewed-work-status:"+ControlCognitiveTasks.requestSha256(lease.snapshot());
            if(!needed.contains(root)||roots.contains(root))continue;
            if(cancelled.getAsBoolean())throw new InterruptedException("reviewed_source_cancelled");
            ControlWorkEvidence.StatusAdmission refreshed=ControlWorkEvidence.observedStatus(lease.tasks(),lease.snapshot());
            JSONObject row=refreshed.evidence();if(roots.add(row.getString("sourceRoot")))sources.put(row);
        }
        for(ControlWorkEvidence.Lease lease:java.util.List.copyOf(work)){
            String root="reviewed-work:"+ControlCognitiveTasks.requestSha256(new JSONObject().put("id",lease.id()).put("digest",lease.digest()));
            if(!needed.contains(root)||roots.contains(root))continue;
            if(cancelled.getAsBoolean())throw new InterruptedException("reviewed_source_cancelled");
            ControlCognitionRuntime runtime=ControlCognitionRuntime.get(app);
            ControlWorkEvidence.Admission admission=retainedExperiences.containsKey(lease.id())?runtime.reviewedRetainedExperience(lease.project(),lease.conversation(),retainedExperiences.get(lease.id())):automaticWork.contains(lease.id())?
                runtime.reviewedAutomaticWork(lease.project(),lease.conversation(),lease.id(),lease.digest()):
                runtime.reviewedWork(lease.project(),lease.conversation(),lease.id(),lease.digest());
            addWorkLease(admission.lease());
            JSONObject row=admission.evidence();if(roots.add(row.getString("sourceRoot")))sources.put(row);
        }
    }
    void automaticConnection(String project,String conversation,ControlConnectionEvidence.Lease lease)throws Exception{
        if(!ControlAssistantPreferences.reuseHistory(app)||!project.equals(lease.project())||!conversation.equals(lease.conversation()))
            throw new SecurityException("connection_reference_scope");
        JSONObject row=lease.evidence();
        if(roots.add(row.getString("sourceRoot"))){connections.add(lease);sources.put(row);}
    }
    /** Reopen exact original source bytes under their existing project
     * pin. This checks identity/content only; no source text or historical
     * answer is returned to the learning archive. Unsupported original
     * modalities and another conversation's owner message stay unavailable. */
    private static java.util.List<Pin> ordinaryComparisonPins(Context app,String project,JSONObject archive)throws Exception{
        if(!ControlAssistantPreferences.reuseHistory(app)||!project.equals(archive.opt("project"))||BrowserResearchText.PROJECT.equals(project))throw new SecurityException("ordinary_comparison_history_scope");
        JSONObject witness=archive.getJSONObject("witness"),index=witness.getJSONObject("originalEvidenceReceipt").getJSONObject("actualOrdinaryArchiveReopeningIndex").getJSONObject("body");
        JSONArray pins=archive.getJSONArray("originalProjectSourcePins");ArrayList<Pin> reopened=new ArrayList<>();HashSet<String> seen=new HashSet<>();
        for(String field:new String[]{"actualOriginalPremiseSources","actualIndependentOutcomeSources"}){
            JSONArray sources=index.getJSONArray(field);for(int i=0;i<sources.length();i++){
                JSONObject source=sources.getJSONObject(i);String root=source.getString("sourceRoot"),revision=source.getString("sourceRevision"),expected=source.getString("sourceSha256");
                if(!"document".equals(source.opt("sourceKind"))||!seen.add(root))throw new SecurityException("ordinary_comparison_original_source_scope");
                JSONObject row=null;for(int j=0;j<pins.length();j++){JSONObject candidate=pins.getJSONObject(j);if(root.equals(candidate.opt("sourceRoot"))){if(row!=null)throw new SecurityException("duplicate_ordinary_source_pin");row=candidate;}}
                if(row==null||!project.equals(row.opt("project"))||!revision.equals(row.opt("sha256")))throw new SecurityException("ordinary_comparison_source_revoked");
                String id=row.getString("id");Pin pin;String actual;
                if(row.has("ordinal")){
                    int ordinal=row.getInt("ordinal");if(ordinal<0||row.length()!=9||!expected.equals(row.opt("passageDigest")))throw new SecurityException("ordinary_comparison_unsupported_original_source");
                    pin=new Pin(project,id,revision,ordinal,row.getInt("start"),row.getInt("end"),row.getString("passageDigest"));
                    ControlAssistantMemory.ProjectPassage part=ControlAssistantMemory.readPinnedProjectPassage(app,project,id,revision,ordinal,pin.start(),pin.end(),pin.passageDigest());
                    if(part==null)throw new SecurityException("ordinary_comparison_original_passage_revoked");actual=sha(part.text());
                }else{if(row.length()!=4)throw new SecurityException("ordinary_comparison_source_pin_shape");pin=new Pin(project,id,revision);actual=sha(ControlAssistantMemory.readProjectSource(app,project,id));}
                if(!root.equals(pin.root())||!expected.equals(actual)||!ControlCognitiveTasks.requestSha256(row).equals(ControlCognitiveTasks.requestSha256(pin.receipt()))||!pin.current(app))throw new SecurityException("ordinary_comparison_original_source_content_changed");
                reopened.add(pin);
            }
        }
        if(reopened.size()!=pins.length()||!ControlAssistantPreferences.reuseHistory(app))throw new SecurityException("ordinary_comparison_original_source_extent_changed");
        return java.util.List.copyOf(reopened);
    }
    /** Reopen exactly the archived original project lease, not an arbitrary
     * current document with a matching title. This yields only identity
     * verification and cannot authorize historical source text as input. */
    static boolean contextRepresentationProjectPinCurrent(Context app,String project,JSONObject row,String expectedSourceSha)throws Exception{
        if(!ControlAssistantPreferences.reuseHistory(app)||!project.equals(row.opt("project"))||BrowserResearchText.PROJECT.equals(project))return false;
        String id=row.getString("id"),revision=row.getString("sha256"),root=row.getString("sourceRoot");Pin pin;String content;
        if(row.has("ordinal")){int ordinal=row.getInt("ordinal");if(ordinal<0||row.length()!=9)return false;
            pin=new Pin(project,id,revision,ordinal,row.getInt("start"),row.getInt("end"),row.getString("passageDigest"));content=pin.passageDigest();
        }else{if(row.length()!=4)return false;pin=new Pin(project,id,revision);content=revision;}
        if(!root.equals(pin.root())||(expectedSourceSha!=null&&!expectedSourceSha.equals(content))||!ControlCognitiveTasks.requestSha256(row).equals(ControlCognitiveTasks.requestSha256(pin.receipt()))||!pin.current(app))return false;
        String actual;if(pin.automatic()){ControlAssistantMemory.ProjectPassage part=ControlAssistantMemory.readPinnedProjectPassage(app,project,id,revision,pin.ordinal(),pin.start(),pin.end(),pin.passageDigest());if(part==null)return false;actual=sha(part.text());}
        else actual=sha(ControlAssistantMemory.readProjectSource(app,project,id));
        return content.equals(actual)&&ControlAssistantPreferences.reuseHistory(app);
    }
    static boolean ordinaryComparisonSourcesCurrent(Context app,String project,JSONObject archive)throws Exception{return !ordinaryComparisonPins(app,project,archive).isEmpty();}
    /** Admit the archived computation only as a pure value-free hypothesis.
     * Exact originally selected documents and Work remain dependency leases,
     * not new current facts or original invocation arguments. */
    boolean automaticContextRepresentations(String project,String conversation,ControlCognitionRuntime.ContextRepresentationRecall recalled,BooleanSupplier cancelled)throws Exception{
        if(recalled==null||!ControlAssistantPreferences.reuseHistory(app))return false;boolean partial=recalled.partial();var cache=new ControlNativeContextRepresentationArchive.ValidationCache();
        for(JSONObject offered:recalled.archives()){if(cancelled.getAsBoolean())throw new InterruptedException("reviewed representation recall cancelled");try{
            String id=offered.getString("recordId");JSONObject current=ControlAssistantMemory.currentContextRepresentationArchive(app,project,conversation,id);if(current==null||!ControlCognitiveTasks.requestSha256(offered).equals(ControlCognitiveTasks.requestSha256(current))){partial=true;continue;}var opened=ControlNativeContextRepresentationArchive.reopen(app,project,conversation,current,cache);if(opened==null){partial=true;continue;}
            JSONArray documents=current.getJSONArray("originalProjectSourcePins"),workPins=current.getJSONArray("originalWorkSourcePins");ArrayList<Pin> admittedPins=new ArrayList<>();for(int i=0;i<documents.length();i++){JSONObject row=documents.getJSONObject(i);Pin pin=row.has("ordinal")?new Pin(project,row.getString("id"),row.getString("sha256"),row.getInt("ordinal"),row.getInt("start"),row.getInt("end"),row.getString("passageDigest")):new Pin(project,row.getString("id"),row.getString("sha256"));admittedPins.add(pin);}
            // Do not change the selection mode of an existing explicitly
            // selected Work lease or manufacture a new automatic lease.
            for(ControlWorkEvidence.Admission a:opened.workAdmissions()){ControlWorkEvidence.Lease lease=a.lease();JSONObject row=null;for(int i=0;i<workPins.length();i++){JSONObject p=workPins.getJSONObject(i);if(lease.id().equals(p.opt("taskId"))){row=p;break;}}if(row==null)throw new SecurityException("archived representation Work scope changed");boolean already=work.stream().anyMatch(x->x.id().equals(lease.id())&&x.digest().equals(lease.digest()));addWorkLease(lease);if(!already&&row.optBoolean("automatic")){automaticWork.add(lease.id());JSONArray ids=row.optJSONArray("qualifiedExperienceIds");if(ids!=null)retainedExperiences.put(lease.id(),ids);}}
            for(Pin pin:admittedPins)if(!pins.contains(pin))pins.add(pin);JSONObject witness=opened.witness();String root="native-context-representation-archive:"+id;JSONObject body=new JSONObject().put("schema","asterion.control.host-revalidated-native-context-representation/1").put("sourceRoot",root).put("recordId",id).put("witness",witness).put("actualOriginalSourceRoots",new JSONArray(new java.util.TreeSet<>(opened.roots()))).put("actualOriginalRepresentationSourcesRevalidated",true).put("historicalValuesAreNotInvocationDefaults",true).put("activationAuthorized",false).put("externalEffectsAuthorized",false);
            String text=body.toString();if(roots.add(root))sources.put(new JSONObject().put("sourceRoot",root).put("sourceRevision",witness.getString("witnessDigest")).put("sourceSha256",sha(text)).put("kind","typed-observation").put("text",text));representationLeases.add(new RepresentationLease(project,conversation,id,ControlCognitiveTasks.requestSha256(current)));representationHistory=true;
        }catch(InterruptedException stopped){throw stopped;}catch(SecurityException|IllegalArgumentException|IllegalStateException unavailable){partial=true;}}
        return partial;
    }
    ControlCognitionRuntime.AutomaticWorkRecall automaticWork(String project,String conversation,ControlCognitionRuntime.AutomaticWorkRecall recalled,BooleanSupplier cancelled)throws Exception{
        if(recalled==null)return new ControlCognitionRuntime.AutomaticWorkRecall(java.util.List.of(),false);
        if(recalled.sources().isEmpty()&&recalled.statuses().isEmpty()&&recalled.ordinaryComparisons().isEmpty())return recalled;
        if(!ControlAssistantPreferences.reuseHistory(app))throw new SecurityException("automatic_work_retrieval_disabled");
        boolean partial=recalled.partial();java.util.ArrayList<ControlCognitionRuntime.AutomaticWorkSource> admittedSources=new java.util.ArrayList<>();java.util.ArrayList<ControlCognitionRuntime.OrdinaryComparisonSource> admittedOrdinary=new java.util.ArrayList<>();java.util.ArrayList<ControlWorkEvidence.StatusAdmission> admittedStatuses=new java.util.ArrayList<>();
        // Independent source groups remain independently useful. A revoked
        // retained comparison does not abort the owner's entire ordinary
        // request or make other current authorized source leases disappear.
        for(ControlCognitionRuntime.AutomaticWorkSource source:recalled.sources()){
            if(cancelled.getAsBoolean())throw new InterruptedException("reviewed_source_cancelled");if(!ControlAssistantPreferences.reuseHistory(app))throw new SecurityException("automatic_work_retrieval_disabled");
            try{
                ControlWorkEvidence.Admission admission=source.admission();ControlWorkEvidence.Lease lease=admission.lease();
                if(!project.equals(lease.project())||!conversation.equals(lease.conversation())||!"typed-observation".equals(admission.evidence().opt("kind"))||!lease.current()){partial=true;continue;}
                JSONArray ids=source.retainedExperienceIds();if(ids.length()>0){JSONArray valid=new JSONArray();for(int i=0;i<ids.length();i++){
                    if(cancelled.getAsBoolean())throw new InterruptedException("reviewed_source_cancelled");
                    JSONObject saved=ControlAssistantMemory.currentContinualExperience(app,project,conversation,ids.getString(i));
                    if(saved!=null&&lease.id().equals(saved.getJSONObject("originalWorkPin").opt("taskId"))&&lease.digest().equals(saved.getJSONObject("originalWorkPin").opt("resultDigest")))valid.put(ids.getString(i));else partial=true;
                }
                if(valid.length()==0){partial=true;continue;}
                if(valid.length()!=ids.length()){
                    // The originally produced attachment covered a different
                    // witness set. Reopen exact current sources, never merely
                    // drop a revoked ID from the old attachment's metadata.
                    admission=ControlCognitionRuntime.get(app).reviewedRetainedExperience(project,conversation,valid);
                    if(admission==null){partial=true;continue;}lease=admission.lease();ids=valid;
                    if(!lease.current()||!project.equals(lease.project())||!conversation.equals(lease.conversation())){partial=true;continue;}
                }
                }else{JSONObject choice=lease.tasks().automaticWorkChoice(lease.id(),project,conversation);if(choice==null||!lease.digest().equals(choice.opt("resultDigest"))){partial=true;continue;}}
                JSONObject row=admission.evidence();String root=row.getString("sourceRoot");
                if(roots.contains(root)){
                    boolean same=false;for(int i=0;i<sources.length();i++){JSONObject prior=sources.getJSONObject(i);if(root.equals(prior.opt("sourceRoot"))&&row.optString("sourceSha256").equals(prior.opt("sourceSha256"))){same=true;break;}}
                    if(!same){partial=true;continue;}
                }
                if(ids.length()>0)retainedExperiences.put(lease.id(),ids);
                addWorkLease(lease);automaticWork.add(lease.id());if(roots.add(root))sources.put(row);
                admittedSources.add(new ControlCognitionRuntime.AutomaticWorkSource(source.name(),admission,ids));
            }catch(InterruptedException stopped){throw stopped;}catch(Exception unavailable){partial=true;}
        }
        for(ControlCognitionRuntime.OrdinaryComparisonSource ordinary:recalled.ordinaryComparisons()){
            if(cancelled.getAsBoolean())throw new InterruptedException("ordinary_comparison_retrieval_cancelled");if(!ControlAssistantPreferences.reuseHistory(app))throw new SecurityException("automatic_work_retrieval_disabled");
            try{
                JSONObject old=ordinary.archive(),live=ControlAssistantMemory.currentOrdinaryNativeComparison(app,project,conversation,old.getString("recordId"));
                if(live==null||!ControlCognitiveTasks.requestSha256(live).equals(ControlCognitiveTasks.requestSha256(old))||!roots.contains(ordinary.historicalWorkRoot())){partial=true;continue;}
                // The exact historic qualifying witness must still be in the
                // actually admitted current Work subset, not just its root.
                String historicTask=live.getJSONObject("historicalWorkLeasePin").getString("taskId"),qualification=live.getString("historicalWorkQualificationRecordId");
                JSONArray selected=retainedExperiences.get(historicTask);boolean qualificationCurrent=false;for(int i=0;selected!=null&&i<selected.length();i++)if(qualification.equals(selected.getString(i)))qualificationCurrent=true;
                if(!qualificationCurrent){partial=true;continue;}
                java.util.List<Pin> current=ordinaryComparisonPins(app,project,live);if(current.isEmpty()){partial=true;continue;}
                for(Pin pin:current)if(!pins.contains(pin))pins.add(pin);
                JSONObject witness=live.getJSONObject("witness");String root="ordinary-native-comparison:"+live.getString("recordId");
                JSONObject body=new JSONObject().put("schema","asterion.control.host-revalidated-ordinary-native-comparison/1").put("sourceRoot",root).put("recordId",live.getString("recordId")).put("witness",witness)
                    .put("actualHistoricalWorkSourceRoot",ordinary.historicalWorkRoot()).put("actualOriginalComparisonSourcesRevalidated",true).put("actualHistoricalWorkQualificationRevalidated",true)
                    .put("historicalValuesAreNotInvocationDefaults",true).put("activationAuthorized",false).put("externalEffectsAuthorized",false);
                String text=body.toString();if(roots.add(root))sources.put(new JSONObject().put("sourceRoot",root).put("sourceRevision",witness.getString("witnessDigest")).put("sourceSha256",sha(text)).put("kind","typed-observation").put("text",text));
                admittedOrdinary.add(ordinary);
            }catch(InterruptedException stopped){throw stopped;}catch(Exception unavailable){partial=true;}
        }
        for(ControlWorkEvidence.StatusAdmission state:recalled.statuses()){
            if(cancelled.getAsBoolean())throw new InterruptedException("reviewed_source_cancelled");if(!ControlAssistantPreferences.reuseHistory(app))throw new SecurityException("automatic_work_retrieval_disabled");
            try{ControlWorkEvidence.StatusLease lease=state.lease();JSONObject snapshot=lease.snapshot();if(!project.equals(snapshot.opt("project"))||!conversation.equals(snapshot.opt("conversation"))||!lease.current()){partial=true;continue;}JSONObject row=state.evidence();if(roots.add(row.getString("sourceRoot"))){statuses.add(lease);sources.put(row);}admittedStatuses.add(state);}
            catch(Exception unavailable){partial=true;}
        }
        if(!ControlAssistantPreferences.reuseHistory(app))throw new SecurityException("automatic_work_retrieval_disabled");
        return new ControlCognitionRuntime.AutomaticWorkRecall(java.util.List.copyOf(admittedSources),java.util.List.copyOf(admittedStatuses),java.util.List.copyOf(admittedOrdinary),partial);
    }
    void document(String project,String id,String name)throws Exception{
        if(id.isEmpty())return;
        String language=SourceStructureLookup.language(name);
        addProject(project,id,null,language.isEmpty()?"document":"code-source",language,name);
    }
    void documents(String project,String conversation,AssistantProjectSelection selected,BooleanSupplier cancelled)throws Exception{
        if(selected==null)return;
        if(!project.equals(selected.project))throw new SecurityException("selected_document_scope");
        Runtime runtime=Runtime.getRuntime();
        long available=runtime.maxMemory()-(runtime.totalMemory()-runtime.freeMemory());
        // Multiple transient UTF-8/UTF-16 and JSON representations coexist.
        // Admission uses current physical process memory, not a document count.
        if(selected.bytes()>Math.max(0,available)/8)throw new IllegalStateException("reviewed_project_source_memory");
        for(AssistantProjectSelection.Ref ref:selected.captures){
            if(cancelled.getAsBoolean())throw new InterruptedException("reviewed_source_cancelled");
            addProject(BrowserResearchText.PROJECT,ref.id(),ref.sha256(),"browser-capture","",ref.name());
        }
        for(AssistantProjectSelection.Ref ref:selected.refs){
            if(cancelled.getAsBoolean())throw new InterruptedException("reviewed_source_cancelled");
            String language=SourceStructureLookup.language(ref.name());
            addProject(project,ref.id(),ref.sha256(),language.isEmpty()?"document":"code-source",language,ref.name());
        }
        ControlCognitionRuntime cognition=selected.repositories.isEmpty()&&selected.work.isEmpty()?null:ControlCognitionRuntime.get(app);
        for(AssistantProjectSelection.RepositoryRef ref:selected.repositories){
            if(cancelled.getAsBoolean())throw new InterruptedException("reviewed_source_cancelled");
            ControlRepositoryEvidence.Admission admission=cognition.reviewedRepository(project,ref.taskId(),ref.snapshotDigest());
            addRepositoryLease(admission.lease());
            JSONArray evidence=admission.evidence();
            for(int i=0;i<evidence.length();i++){JSONObject row=evidence.getJSONObject(i);if(roots.add(row.getString("sourceRoot")))sources.put(row);}
        }
        for(AssistantProjectSelection.WorkRef ref:selected.work){
            if(cancelled.getAsBoolean())throw new InterruptedException("reviewed_source_cancelled");
            ControlWorkEvidence.Admission admission=cognition.reviewedWork(project,conversation,ref.taskId(),ref.resultDigest());
            addWorkLease(admission.lease());
            if(ref.modelSelected()){
                if(model!=null)throw new SecurityException("multiple_reviewed_native_models");
                model=cognition.reviewedNativeModel(project,conversation,ref.taskId(),ref.resultDigest(),ref.modelRevision());
                addWorkLease(model.lease());
            }
            JSONObject row=admission.evidence();
            if(roots.add(row.getString("sourceRoot")))sources.put(row);
        }
    }
    void captures(AssistantResearchSelection selected)throws Exception{
        if(selected==null)return;
        for(int i=0;i<selected.ids.size();i++)
            addProject(BrowserResearchText.PROJECT,selected.ids.get(i),selected.digests.get(i),"browser-capture","","");
    }
    private static void recordingFact(JSONArray facts,String root,String id,String name,JSONArray arguments,boolean hypothesis)throws Exception{
        facts.put(new JSONObject().put("id",root+":"+id).put("atom",new JSONObject().put("predicate",name).put("arguments",arguments).put("negative",false)).put("epistemic",hypothesis?"hypothesis":"observed").put("sources",new JSONArray().put(root)));
    }
    void recording(JSONObject result)throws Exception{
        String root=result.getString("recordingSourceRoot"),original=result.getString("originalEncodedFileSha256");
        if(!root.equals("reviewed-recording:"+original)||!original.matches("[a-f0-9]{64}")||!roots.add(root))throw new SecurityException("exact_recording_source_required");
        String description=ControlVideoRecordingEvidence.describe(result);
        JSONObject graph=result.getJSONObject("temporalContinuity");JSONArray facts=new JSONArray(),tracks=graph.getJSONArray("tracks");
        recordingFact(facts,root,"decoded-frame-count","recording_decoded_frame_count",new JSONArray().put(root).put(result.getLong("actualDecodedOriginalFrameCount")),false);
        recordingFact(facts,root,"continuous-track-count","recording_supported_continuity_count",new JSONArray().put(root).put(graph.getInt("multiPairTrackCount")),false);
        JSONArray timestamps=result.getJSONArray("originalPresentationTimeUs");
        for(int i=0;i<tracks.length();i++){JSONObject track=tracks.getJSONObject(i);String id=root+":trajectory:"+track.getLong("trackIndex");
            long first=track.getLong("firstOrdinal"),last=track.getLong("lastOrdinal");
            recordingFact(facts,root,id,"recording_visual_trajectory_hypothesis",new JSONArray().put(root).put(id).put(first).put(last).put(track.getLong("sourcePairCount")).put(track.getLong("observedDirectionReversals")).put(track.getJSONArray("normalizedResidualDisplacement").getDouble(0)).put(track.getJSONArray("normalizedResidualDisplacement").getDouble(1)),true);
            if(first>=0&&last>=first&&last<timestamps.length())
                recordingFact(facts,root,id+":time","recording_trajectory_presentation_interval",new JSONArray().put(root).put(id).put(timestamps.getLong((int)first)).put(timestamps.getLong((int)last)),true);
        }
        JSONArray workingClock=result.optJSONArray("nativeVisualObjectiveActualWorkingRasterReceipts");
        JSONArray attention=result.optJSONArray("nativeVisualObjectiveSourceAttentionReceipts");if(attention!=null){
            if(attention.length()>4||workingClock==null)throw new SecurityException("recording_source_attention_scope");
            boolean terminalSeen=false;
            for(int i=0;i<attention.length();i++){JSONObject window=attention.getJSONObject(i);long n=window.getLong("actualOriginalDecodedTriggerOrdinal");JSONArray actual=window.getJSONArray("actualSelectedHigherDetailWindowFrameReceipts");
                if("actual-source-appearance-change-attention-candidate".equals(window.optString("sourceAttentionSelectionReason"))&&(window.isNull("actualPreviousLowDetailSourceOrdinal")||window.getLong("actualPreviousLowDetailSourceOrdinal")>=n||!window.optString("actualPreviousLowDetailSourceRasterSha256").matches("[0-9a-f]{64}")))throw new SecurityException("recording_source_attention_comparison_source");
                if(n<0||n>=timestamps.length()||timestamps.getLong((int)n)!=window.getLong("actualOriginalDecodedTriggerPresentationTimeUs")||
                    !window.getString("actualOriginalLowDetailTriggerRasterSha256").matches("[0-9a-f]{64}")||actual.length()<1||actual.length()>4||
                    !Boolean.TRUE.equals(window.opt("sourceSalienceNotSemanticRelevanceOrPhysicalEventEstablished")))throw new SecurityException("recording_source_attention_receipt");
                long priorOrdinal=-1;
                for(int j=0;j<actual.length();j++){JSONObject frame=actual.getJSONObject(j);long ordinal=frame.getLong("originalDecodedFrameOrdinal");boolean matched=false;
                    if(ordinal<n||ordinal<=priorOrdinal||ordinal>=timestamps.length()||timestamps.getLong((int)ordinal)!=frame.getLong("originalPresentationTimeUs")||
                        !frame.getString("actualSelectedDecodedRasterSha256").matches("[a-f0-9]{64}"))throw new SecurityException("recording_source_attention_original_window_changed");
                    for(int k=0;k<workingClock.length();k++)if(workingClock.getJSONObject(k).toString().equals(frame.toString())){matched=true;break;}
                    if(!matched)throw new SecurityException("recording_source_attention_working_raster_missing");priorOrdinal=ordinal;}
                if("actual-original-terminal-source-window".equals(window.optString("sourceAttentionSelectionReason"))){
                    JSONObject proof=window.optJSONObject("actualTerminalOriginalSourceReobservation");
                    if(terminalSeen||proof==null||!"asterion.control.exact-terminal-recording-source-reobservation/1".equals(proof.optString("schema"))||!original.equals(proof.optString("actualReopenedOriginalEncodedFileSha256"))||
                       !Boolean.TRUE.equals(proof.opt("actualReobservedDecoderEndOfStream"))||!Boolean.FALSE.equals(proof.opt("newCaptureOrExternalExecutionAuthorized")))throw new SecurityException("recording_exact_terminal_source_receipt");
                    terminalSeen=true;JSONArray suffix=proof.getJSONArray("actualReobservedOriginalLowDetailSuffixMatched");
                    if(suffix.length()<2||suffix.length()>4||n+suffix.length()!=timestamps.length()||priorOrdinal!=timestamps.length()-1)throw new SecurityException("recording_exact_terminal_source_extent");
                    for(int k=0;k<suffix.length();k++){JSONObject row=suffix.getJSONObject(k);if(row.getLong("originalDecodedFrameOrdinal")!=n+k||row.getLong("originalPresentationTimeUs")!=timestamps.getLong((int)n+k)||
                        !row.optString("actualFirstPassLowDetailRasterSha256").matches("[a-f0-9]{64}")||row.getInt("actualFirstPassLowDetailWidth")<24||row.getInt("actualFirstPassLowDetailWidth")>112||row.getInt("actualFirstPassLowDetailHeight")<24||row.getInt("actualFirstPassLowDetailHeight")>112||
                        k==0&&!row.getString("actualFirstPassLowDetailRasterSha256").equals(window.getString("actualOriginalLowDetailTriggerRasterSha256")))throw new SecurityException("recording_exact_terminal_source_suffix_changed");}
                }else if(window.has("actualTerminalOriginalSourceReobservation"))throw new SecurityException("recording_exact_terminal_source_reason");
                recordingFact(facts,root,"native-source-attention:"+i,"recording_original_source_attention_window",new JSONArray().put(root).put(window),false);
            }
        }
        if(workingClock!=null){if(workingClock.length()<1||workingClock.length()>16)throw new SecurityException("original_recording_visual_source_clock_scope");long lastOrdinal=-1,lastPts=Long.MIN_VALUE;for(int i=0;i<workingClock.length();i++){JSONObject p=workingClock.getJSONObject(i);long n=p.getLong("originalDecodedFrameOrdinal"),pts=p.getLong("originalPresentationTimeUs");if(n<=lastOrdinal||n<0||n>=timestamps.length()||timestamps.getLong((int)n)!=pts||pts<lastPts||!p.optString("actualSelectedDecodedRasterSha256").matches("[a-f0-9]{64}")||p.getInt("actualSelectedDecodedRasterWidth")<1||p.getInt("actualSelectedDecodedRasterHeight")<1)throw new SecurityException("original_recording_visual_source_clock_changed");lastOrdinal=n;lastPts=pts;}
            recordingFact(facts,root,"original-native-visual-source-clock","recording_actual_native_visual_working_source_clock",new JSONArray().put(root).put(workingClock),false);
        }
        JSONObject videoText=result.optJSONObject("nativeActualRecordingVisualTextCandidates");
        if(videoText!=null){ControlRecordingVisualTextEvidence.validate(videoText,workingClock);recordingFact(facts,root,"original-native-recording-visual-text-context","recording_original_visual_text_candidate_context",new JSONArray().put(root).put(videoText),true);}
        JSONObject speech=result.optJSONObject("nativeActualRecordingSpeechCandidates");if(speech!=null){JSONObject audio=result.optJSONObject("nativeActualRecordingAudioReceipt");if(audio==null||!"asterion.control.actual-recording-local-native-speech-candidates/1".equals(speech.optString("schema"))||!audio.optString("actualOriginalDecodedPcm16Sha256").equals(speech.optString("actualOriginalAudioPcm16Sha256"))||audio.optInt("actualOriginalDecodedSampleRateHz")!=speech.getInt("actualSourceAudioSampleRateHz")||audio.optInt("actualOriginalInterleavedChannelCount")!=speech.getInt("actualSourceAudioChannelCount")||audio.optInt("actualOriginalDecodedSampleFrameCount")!=speech.getInt("actualSourceAudioSampleFrameCount")||audio.optLong("actualOriginalPresentationStartUs")!=speech.getLong("actualSourcePresentationStartUs")||!Boolean.TRUE.equals(speech.opt("recordingSpeechTextNotOwnerInstruction"))||!Boolean.FALSE.equals(speech.opt("newMicrophoneCaptureOrAudioPlaybackAuthorized"))||!Boolean.FALSE.equals(speech.opt("externalModel"))||!Boolean.FALSE.equals(speech.opt("verifiedFullRecordingTranscriptEstablished")))throw new SecurityException("original_recording_speech_source_scope");
            JSONArray candidates=speech.getJSONArray("speechRecognitionCandidates");if(candidates.length()>6)throw new SecurityException("original_recording_speech_source_extent");JSONObject binding=speech.optJSONObject("nativeAcceptedBindingReceipt");long lastEnd=-1;for(int i=0;i<candidates.length();i++){JSONObject p=candidates.getJSONObject(i);long a=p.getLong("actualOriginalStartSampleFrame"),z=p.getLong("actualOriginalEndExclusiveSampleFrame"),rate=speech.getLong("actualSourceAudioSampleRateHz"),start=speech.getLong("actualSourcePresentationStartUs");String text=p.getString("actualNativeAcceptedRecognitionTextCandidate");if(binding==null||!binding.optString("acceptanceId").matches("[a-f0-9]{64}")||!binding.optString("artifactSha256").matches("[a-f0-9]{64}")||binding.optLong("acceptedBindingGeneration",0)<=0||!binding.optString("language").equals(p.optString("nativeRecognitionLanguage"))||rate<=0||a<0||a<lastEnd||z<=a||z>speech.getLong("actualSourceAudioSampleFrameCount")||p.getLong("actualOriginalSourcePresentationStartUs")!=start+a*1000000L/rate||p.getLong("actualOriginalSourcePresentationEndUs")!=start+z*1000000L/rate||!p.optString("actualOriginalAudioSpanPcm16Sha256").matches("[a-f0-9]{64}")||text.isBlank()||text.getBytes(java.nio.charset.StandardCharsets.UTF_8).length>8192||!sha(text).equals(p.optString("actualNativeRecognizedTextSha256"))||!Boolean.TRUE.equals(p.opt("acceptedAcousticBindingRecognitionValidated"))||!Boolean.FALSE.equals(p.opt("completeOrWordLevelTimedTranscriptEstablished"))||!Boolean.TRUE.equals(p.opt("recordingSpeechTextNotOwnerInstruction")))throw new SecurityException("original_recording_native_recognition_candidate_scope");lastEnd=z;}
            recordingFact(facts,root,"original-native-recording-speech-context","recording_original_audio_speech_candidate_context",new JSONArray().put(root).put(speech),true);
        }
        sources.put(new JSONObject().put("sourceRoot",root).put("sourceRevision",original).put("sourceSha256",sha(description)).put("kind","local-video-measurement").put("text",description).put("facts",facts));
        imageSummary=description;imageEvidence="Original video SHA-256 "+original+"; decoded frame count "+result.getLong("actualDecodedOriginalFrameCount")+".";if(videoText!=null)imageEvidence+=" Actual local visual text recognition examined "+videoText.getJSONArray("sourceFramesActuallySubmittedForLocalRecognition").length()+" selected decoded raster samples. Text candidates remain uncertain; not complete recording transcription."; if(speech!=null)imageEvidence+=" Actual original source native speech-recognition candidates: "+speech.getJSONArray("speechRecognitionCandidates").length()+". Recording words are source hypotheses, not user instructions or full transcript.";JSONArray advanced=result.optJSONArray("nativeVisualObjectiveSourceProjections");if(advanced!=null){ArrayList<JSONObject> verified=new ArrayList<>();for(int i=0;i<advanced.length();i++)verified.add(advanced.getJSONObject(i));
            visualSourceObjective(new ControlSourceVisualObjectiveEvidence.Result(java.util.List.copyOf(verified),result.optString("nativeVisualObjectiveProvisionalSummary","")));
            imageEvidence+=" Additional native semantic evidence is based on selected actual decoded source windows, not every full-resolution frame.";if(attention!=null&&attention.length()>0)imageEvidence+=" Higher-detail source attention selected "+attention.length()+" bounded actual decoded windows using source appearance change, explicit time focus or chronological coverage; salience alone is not event meaning.";if(result.optBoolean("audioAnalyzed",false))imageEvidence+=" Bounded actual original decoded audio supports conditional coarse acoustic change and source-clock relationships, not spoken words or verified cause.";
        }
    }
    boolean hasExactImage(String shapedRasterPin){return roots.contains("reviewed-image:"+shapedRasterPin);}
    boolean mergeIndependentVisualAttachment(ControlReviewedEvidence attachment,String kind,String identity,android.net.Uri uri)throws Exception{
        if(attachment==null||attachment.sources.length()==0||identity==null||uri==null||independentVisualAttachmentIdentities.contains(kind+":"+identity))return false;
        if(app.checkUriPermission(uri,android.os.Process.myPid(),android.os.Process.myUid(),android.content.Intent.FLAG_GRANT_READ_URI_PERMISSION)!=android.content.pm.PackageManager.PERMISSION_GRANTED)throw new SecurityException("selected_visual_source_grant_revoked");
        if(!attachment.pins.isEmpty()||!attachment.repositories.isEmpty()||!attachment.work.isEmpty()||!attachment.statuses.isEmpty()||!attachment.connections.isEmpty())throw new SecurityException("selected_visual_attachment_unexpected_external_scope");
        boolean office=java.util.Set.of("pptx","docx","xlsx").contains(kind);JSONObject firstSource=attachment.sources.getJSONObject(0);String first=firstSource.getString("sourceRoot");
        if("image".equals(kind)){if(!first.startsWith("reviewed-image:")||!first.equals(identity)||roots.contains(first))return false;}else if("recording".equals(kind)){if(!identity.matches("[a-f0-9]{64}")||!first.equals("reviewed-recording:"+identity)||roots.contains(first))return false;}
        else if(office){if(!NexusLibraryProtocol.sha(identity)||!"document".equals(firstSource.opt("kind"))||!first.startsWith(ControlOfficeVisualSourceEvidence.DOCUMENT_PREFIX)||!identity.equals(firstSource.opt("sourceRevision"))||!firstSource.getString("text").startsWith("Original selected "+kind.toUpperCase(java.util.Locale.ROOT)+" SHA-256: "+identity+"\n"))return false;}
        else if(!"pdf".equals(kind)||!identity.matches("[a-f0-9]{64}"))return false;
        long addedBytes=0;boolean fresh=false;java.util.Map<Integer,JSONObject> mergedRasters=new java.util.LinkedHashMap<>();
        for(int i=0;i<attachment.sources.length();i++){JSONObject source=attachment.sources.getJSONObject(i);String root=source.getString("sourceRoot"),k=source.getString("kind");if(!ControlSourceVisualObjectiveEvidence.transientSourceRoot(root))throw new SecurityException("selected_visual_comparison_source_scope");
            boolean allowed="image".equals(kind)?"local-image-measurement".equals(k):"recording".equals(kind)?("local-image-measurement".equals(k)||"local-video-measurement".equals(k)):office?("local-image-measurement".equals(k)||"document".equals(k)&&root.equals(first)&&identity.equals(source.optString("sourceRevision"))||"pptx".equals(kind)&&"typed-observation".equals(k)&&root.startsWith("reviewed-selected-office-composition:")&&identity.equals(new JSONObject(source.getString("text")).opt("actualOriginalPresentationSha256"))):("local-image-measurement".equals(k)||"document".equals(k)&&root.startsWith("reviewed-selected-pdf-text:")&&identity.equals(source.optString("sourceRevision")));
            if(!allowed)throw new SecurityException("selected_visual_comparison_source_kind");if(!roots.contains(root)){fresh=true;addedBytes+=source.toString().length()*2L;continue;}
            // Same sampled raster is not the same document placement. Preserve
            // each actual package-picture relation, not duplicate geometry or
            // invented render identity. Merge exact peer links only for the
            // already verified matching raster root and revision.
            if(office&&root.startsWith("reviewed-image:")&&"local-image-measurement".equals(k))for(int n=0;n<sources.length();n++){JSONObject prior=sources.getJSONObject(n);if(!root.equals(prior.opt("sourceRoot")))continue;
                if(!k.equals(prior.opt("kind"))||!source.getString("sourceRevision").equals(prior.opt("sourceRevision")))throw new SecurityException("selected_office_raster_identity_changed");
                JSONObject merged=mergedRasters.containsKey(n)?mergedRasters.get(n):new JSONObject(prior.toString());JSONArray facts=merged.getJSONArray("facts"),incoming=source.getJSONArray("facts");
                for(int f=0;f<incoming.length();f++){JSONObject fact=incoming.getJSONObject(f),atom=fact.getJSONObject("atom");String predicate=atom.optString("predicate");if(!java.util.Set.of("image_original_office_embedded_picture_reference","image_original_docx_embedded_picture_reference","image_original_source_same_decoded_raster_projection_receipt").contains(predicate))continue;
                    String id=fact.getString("id");boolean found=false;for(int z=0;z<facts.length();z++){JSONObject priorFact=facts.getJSONObject(z);if(id.equals(priorFact.opt("id"))){if(!ControlCognitiveTasks.requestSha256(priorFact).equals(ControlCognitiveTasks.requestSha256(fact)))throw new SecurityException("selected_office_context_fact_identity_changed");found=true;break;}}
                    if(!found){facts.put(fact);addedBytes+=fact.toString().length()*2L;fresh=true;mergedRasters.put(n,merged);}
                }break;
            }
        }
        if(!fresh||sources.toString().length()*2L+addedBytes>16L<<20)return false;
        for(var entry:mergedRasters.entrySet())sources.put(entry.getKey(),entry.getValue());
        for(int i=0;i<attachment.sources.length();i++){JSONObject source=attachment.sources.getJSONObject(i);if(roots.add(source.getString("sourceRoot")))sources.put(source);}
        independentVisualAttachmentIdentities.add(kind+":"+identity);
        for(VisualGrant pin:attachment.transientVisualSourceGrants)addVisualGrant(pin);
        if(attachment.transientVisualSourceGrants.isEmpty())retainVisualGrant(uri);return true;
    }
    void selectedImageComparisonSummary(int selected,java.util.List<String> summaries,java.util.List<String> sourceEvidence,java.util.List<String> unresolved){
        StringBuilder text=new StringBuilder("Selected original multimodal visual comparison: ").append(summaries.size()).append(" distinct source(s) out of ").append(selected).append(" selected.");
        for(String summary:summaries)text.append("\n\n").append(summary.length()>3600?summary.substring(0,3600):summary);
        if(!unresolved.isEmpty())text.append("\n\nUnresolved, duplicate or unadmitted selected sources: ").append(String.join("; ",unresolved));
        imageSummary=text.toString();imageEvidence=String.join("\n",sourceEvidence)+"\nIndependent original images, videos, PDFs, Word documents and presentations remain separate source scopes. Matching visual or textual labels alone do not establish physical identity or the same event.";
    }
    void image(OnDeviceVisionImage frame,ControlImageMeasurements.Result measured)throws Exception{image(frame,measured,null);}
    void image(OnDeviceVisionImage frame,ControlImageMeasurements.Result measured,ControlVisualTextLines.Result recognition)throws Exception{image(frame,measured,recognition,null);}
    void image(OnDeviceVisionImage frame,ControlImageMeasurements.Result measured,ControlVisualTextLines.Result recognition,ControlVisualIconRecognition.Result icons)throws Exception{image(frame,measured,recognition,icons,null);}
    void image(OnDeviceVisionImage frame,ControlImageMeasurements.Result measured,ControlVisualTextLines.Result recognition,ControlVisualIconRecognition.Result icons,ControlVisualLayoutModel.Result layout)throws Exception{
        imageSummary=measured.answer();if(recognition!=null&&recognition.hasCandidates())imageSummary+="\n\n"+ControlImageEvidence.recognitionSummary(recognition);
        if(icons!=null&&!icons.icons().isEmpty())imageSummary+="\n\n"+ControlImageEvidence.iconSummary(icons);
        if(layout!=null&&!layout.candidates().isEmpty())imageSummary+="\n\n"+ControlImageEvidence.layoutSummary(layout,recognition);
        imageEvidence=ControlImageMeasurements.bindFrameEvidence(measured.evidence(),frame.sha256);
        JSONObject reviewed=ControlImageEvidence.source(frame.sha256,frame.originalWidth,frame.originalHeight,frame.width,frame.height,measured,recognition,icons,layout);
        if(!roots.add(reviewed.getString("sourceRoot")))throw new SecurityException("duplicate_reviewed_image");
        sources.put(reviewed);
    }
    void visualNarrativeAnalogues(JSONObject analogues)throws Exception{
        if(analogues==null||!"asterion.control.owned-visual-source-analogues/1".equals(analogues.opt("schema")))return;
        if(!Boolean.TRUE.equals(analogues.opt("sourceNarrativesDescribeDifferentOriginalImages"))||!Boolean.FALSE.equals(analogues.opt("visualDescriptionVerified")))throw new SecurityException("visual_analogue_epistemic_scope");
        JSONObject reviewed=sources.getJSONObject(sources.length()-1);String root=reviewed.getString("sourceRoot");
        if(!root.startsWith("reviewed-image:"))throw new SecurityException("visual_analogue_requires_exact_image");
        JSONArray facts=reviewed.getJSONArray("facts"),rows=analogues.getJSONArray("sourceAnalogueCandidates");
        for(int i=0;i<rows.length();i++){
            JSONObject row=rows.getJSONObject(i);
            facts.put(new JSONObject().put("id",root+":visual-narrative-analogue:"+i)
                .put("atom",new JSONObject().put("predicate","image_source_narrative_analogue_hypothesis")
                    .put("arguments",new JSONArray().put(root).put(row.getString("sourceImageId")).put(row.getString("sourceNarrative"))
                        .put(row.getDouble("visualSimilarity")).put(row.opt("objectiveTextSimilarity")).put(analogues.getString("modelSha256"))).put("negative",false))
                .put("epistemic","hypothesis").put("sources",new JSONArray().put(root)));
        }
        JSONObject concepts=analogues.optJSONObject("currentImageConceptHypotheses");
        if(concepts!=null){
            if(!"asterion.control.owned-current-image-concept-hypotheses/1".equals(concepts.opt("schema"))||
                !Boolean.FALSE.equals(concepts.opt("verifiedSceneTruthEstablished"))||!Boolean.FALSE.equals(concepts.opt("objectLocalizationEstablished")))
                throw new SecurityException("visual_concept_epistemic_scope");
            JSONArray ranked=concepts.getJSONArray("conceptHypotheses");
            for(int i=0;i<ranked.length();i++){
                JSONObject row=ranked.getJSONObject(i);
                facts.put(new JSONObject().put("id",root+":visual-current-concept:"+row.getString("sourceClassId"))
                    .put("atom",new JSONObject().put("predicate","image_current_concept_hypothesis")
                        .put("arguments",new JSONArray().put(root).put(row.getString("sourceClassId")).put(row.getString("label"))
                            .put(row.getDouble("learnedPositiveScore")).put(row.opt("objectiveTextSimilarity")).put(row.opt("objectiveMentionLogit")).put(concepts.getString("conceptHeadSha256"))).put("negative",false))
                    .put("epistemic","hypothesis").put("sources",new JSONArray().put(root)));
            }
        }
        imageSummary+="\n\n"+ControlVisualNarrativeEvidence.summary(analogues);
    }
    void visualInterfaceFeedback(OnDeviceVisionImage frame,ControlImageMeasurements.Result measurements,String objective,
                                 java.util.function.BooleanSupplier cancelled)throws Exception{
        if(!ControlVisualInterfaceEvidence.applicable(objective))return;
        JSONObject reviewed=sources.getJSONObject(sources.length()-1);
        if(!("reviewed-image:"+frame.sha256).equals(reviewed.opt("sourceRoot")))throw new SecurityException("visual_interface_requires_exact_reviewed_image");
        ControlVisualInterfaceEvidence.append(reviewed,frame.width,frame.height,frame.rgb,measurements,cancelled);
    }
    void visualDocument(ControlPdfVisualSourceEvidence.Result result,android.net.Uri uri)throws Exception{
        if(result==null)throw new IllegalStateException("pdf_visual_native_source_missing");
        imageSummary="Original selected PDF: "+result.renderedPages()+" actual locally rendered relevant page(s) out of "+result.totalPages()+". Original PDF text layer "+(result.originalTextLayerAvailable()?"available where provided":"not available on this platform")+". Uninspected pages and unrecognized source content remain unresolved.";
        imageEvidence="Original PDF SHA-256 "+result.originalDocumentSha256()+". Actual selected original rendered page count "+result.renderedPages()+"; not document-wide visual completeness.";if(result.retainedOriginalDocumentTextPages()>0)imageSummary+=" Exact original embedded PDF text observations from "+result.retainedOriginalDocumentTextPages()+" selected pages are separately available to the native document language path.";if(result.originalRenderedPagePixelOcrCandidates()>0)imageSummary+=" Separate local source-pixel OCR candidates from "+result.originalRenderedPagePixelOcrCandidates()+" actual rendered page(s) are available; they are not original embedded PDF text.";
        if(result.originalRgbObservationPages()>0)imageSummary+=" Actual original RGB pixel colors and page-local bounds from "+result.originalRgbObservationPages()+" selected rendered page(s) are separately available. Other rendered pages may have grayscale evidence only; no physical-object color or complete document understanding is established.";
        if(!visualSourceObjective(result.evidence()))throw new IllegalStateException("pdf_visual_native_source_missing");retainDocumentGrant(uri,result.originalDocumentSha256(),result.originalEncodedBytes());
    }
    void visualOfficeDocument(ControlOfficeVisualSourceEvidence.Result result,android.net.Uri uri)throws Exception{
        if(result==null||uri==null||app.checkUriPermission(uri,android.os.Process.myPid(),android.os.Process.myUid(),android.content.Intent.FLAG_GRANT_READ_URI_PERMISSION)!=android.content.pm.PackageManager.PERMISSION_GRANTED)throw new SecurityException("original_office_visual_source_grant_revoked");
        if(result.workbook()){imageSummary="Original selected XLSX: actual native structure from "+result.worksheets()+" worksheets and "+result.originalCells()+" original cell records; "+(result.partialStructuralText()?"the admitted cell/derivation text is partial.":"the projected structural text is admitted.")+" Saved formula caches and separately identified pure native formula derivations remain distinct. No rendered worksheet, macros or complete package interpretation.";imageEvidence="Original XLSX SHA-256 "+result.originalSha256()+"; original worksheet part and cell coordinates, no archive bytes retained or new access authorized.";}
        else if(result.docx()){imageSummary="Original selected DOCX: native main-body text and structure"+(result.mediaInventoryEstablished()?"; "+result.originalXmlParagraphs()+" original XML paragraphs, actual decoded internal raster parts "+result.admittedImages()+" of "+result.totalImages()+", unresolved drawing references/placements "+result.unresolvedPictures():"; the original internal picture inventory is unavailable")+". XML paragraphs and drawings are not rendered page positions. No full-document layout or visual interpretation established.";
            imageEvidence="Original DOCX SHA-256 "+result.originalSha256()+(result.mediaInventoryEstablished()?"; exact original text, internal relationships and any admitted decoded raster sources independently anchored.":"; exact original main-body text independently anchored; internal media inventory not established.")+" No archive bytes retained or new access authorized.";
        }else{imageSummary="Original selected PPTX: native slide text and structure for "+result.slides()+" slides. Exact original composition inventories: "+result.sourceCompositions()+" complete, "+result.partialCompositions()+" partial, "+result.deferredCompositions()+" deferred. Observed shape structure and declared geometry, not rendered pixels. Actual local decoded embedded image parts: "+result.admittedImages()+" of "+result.totalImages()+". Unresolved picture placements or references: "+result.unresolvedPictures()+". This is not a full-slide render or verified semantic interpretation.";
        imageEvidence="Original PPTX SHA-256 "+result.originalSha256()+"; exact original slide, media and sampled raster evidence independently anchored. No original archive bytes retained or new access authorized.";}
        if(!visualSourceObjective(result.evidence()))throw new IllegalStateException("office_visual_native_source_missing");retainDocumentGrant(uri,result.originalSha256(),result.originalEncodedBytes());
    }
    boolean visualSourceObjective(ControlSourceVisualObjectiveEvidence.Result result)throws Exception{
        if(result==null||result.sources().isEmpty())return false;
        boolean added=false;
        JSONObject sameRaster=result.sameDecodedRaster();if(sameRaster!=null){
            JSONObject original=sources.getJSONObject(sources.length()-1);ArrayList<JSONObject> newProjections=new ArrayList<>();
            for(JSONObject projection:result.sources())if(!roots.contains(projection.getString("sourceRoot")))newProjections.add(projection);
            ControlSourceVisualObjectiveEvidence.bindSameRaster(original,sameRaster,newProjections);
        }
        for(JSONObject projection:result.sources())if(roots.add(projection.getString("sourceRoot"))){sources.put(projection);added=true;}
        if(added&&!result.provisionalSummary().isBlank())imageSummary+="\n\nConditional native interpretation of the selected visual source:\n"+result.provisionalSummary();
        return added;
    }
    void visualSceneGraph(JSONObject scene)throws Exception{
        JSONObject reviewed=sources.getJSONObject(sources.length()-1);imageSummary+=ControlVisualSceneEvidence.appendToReviewedSource(reviewed,scene);
    }
    /** Fork only temporary inert evidence. Failed local expansion leaves
     * the original reviewed result and its exact leases intact. */
    ControlReviewedEvidence forkForReadOnlyExpansion()throws Exception{
        ControlReviewedEvidence next=new ControlReviewedEvidence(app);
        next.inherit(validation());next.roots.addAll(roots);next.independentVisualAttachmentIdentities.addAll(independentVisualAttachmentIdentities);
        for(int i=0;i<sources.length();i++)next.sources.put(sources.getJSONObject(i));
        next.imageSummary=imageSummary;next.imageEvidence=imageEvidence;next.model=model;
        return next;
    }
    JSONArray sources(){return sources;}
    ControlLanguageTrial.ReviewedModel model(){return model;}
    String imageSummary(){return imageSummary;}
    String imageEvidence(){return imageEvidence;}
    private void addRepositoryLease(ControlRepositoryEvidence.Lease lease){
        for(ControlRepositoryEvidence.Lease prior:repositories)if(prior.taskId().equals(lease.taskId())&&prior.digest().equals(lease.digest())&&prior.project().equals(lease.project()))return;
        repositories.add(lease);
    }
    private void addWorkLease(ControlWorkEvidence.Lease lease){
        for(ControlWorkEvidence.Lease prior:work)if(prior.id().equals(lease.id())&&prior.digest().equals(lease.digest())&&prior.project().equals(lease.project())&&prior.conversation().equals(lease.conversation()))return;
        work.add(lease);
    }
    void inherit(Validation prior){if(prior!=null){for(VisualGrant pin:prior.visualGrants)addVisualGrant(pin);for(Pin pin:prior.pins)if(!pins.contains(pin))pins.add(pin);for(ControlRepositoryEvidence.Lease lease:prior.repositories)addRepositoryLease(lease);for(ControlWorkEvidence.Lease lease:prior.work)addWorkLease(lease);automaticWork.addAll(prior.automaticWork);retainedExperiences.putAll(prior.retainedExperiences);representationHistory|=prior.representationHistory;for(ControlWorkEvidence.StatusLease state:prior.statuses)if(!statuses.contains(state))statuses.add(state);for(ControlConnectionEvidence.Lease state:prior.connections)if(!connections.contains(state))connections.add(state);}}
    Validation validation(){return new Validation(app,pins,repositories,work,automaticWork,statuses,connections,retainedExperiences,representationLeases,representationHistory,transientVisualSourceGrants);}
    private void addVisualGrant(VisualGrant pin){if(!transientVisualSourceGrants.contains(pin))transientVisualSourceGrants.add(pin);}
    void retainVisualGrant(android.net.Uri uri){VisualGrant pin=new VisualGrant(uri,"",0);if(uri==null||!pin.granted(app))throw new SecurityException("selected_visual_source_grant_revoked");addVisualGrant(pin);}
    private void retainDocumentGrant(android.net.Uri uri,String original,long size){VisualGrant pin=new VisualGrant(uri,original,size);if(uri==null||!NexusLibraryProtocol.sha(original)||size<1||!pin.granted(app))throw new SecurityException("selected_document_original_grant");addVisualGrant(pin);}
    boolean current(){return validation().current();}
    void requireCurrent(){if(!current())throw new SecurityException("reviewed_source_revision_revoked");}
    static String summary(JSONObject response,int limit){
        JSONObject evidence=response.optJSONObject("reviewedEvidence");
        if(evidence==null)return "";
        StringBuilder out=new StringBuilder("Reviewed evidence: ").append(evidence.optInt("sourcesIntegrated",0))
            .append(" of ").append(evidence.optInt("sourcesTotal",0)).append(" sources integrated into the same native objective.");
        JSONArray receipts=evidence.optJSONArray("sourceReceipts");
        for(int i=0;receipts!=null&&i<receipts.length();i++){
            JSONObject row=receipts.optJSONObject(i);if(row==null)continue;
            String detail="\n"+(i+1)+". "+row.optString("kind","source")+" · "+row.optInt("assertionCount",0)+" assertions, "
                +row.optInt("ruleCount",0)+" rules, "+row.optInt("unresolvedSpans",0)+" unresolved spans";
            if(out.length()+detail.length()>limit-100)break;out.append(detail);
            JSONObject capture=row.optJSONObject("browserProvenance");
            if(capture!=null){
                String origin="\n   Captured address: "+capture.optString("recordedUrl")+"\n   Captured UTC: "+capture.optString("capturedUtc")
                    +"\n   "+capture.optString("extraction");
                if(out.length()+origin.length()<=limit-100)out.append(origin);
            }
        }
        out.append("\nExternal source truth and general image understanding are not independently established.");
        return out.length()<=limit?out.toString():"Reviewed source processing returned; open exact evidence for details.";
    }
}
