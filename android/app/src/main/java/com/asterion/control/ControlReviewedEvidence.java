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
    private record Pin(String project,String id,String sha256){}
    /** Only source identities survive a delivered turn. No original text or
     * pixels are held by this lease. The specialist project store revalidates
     * each exact source before the shared context may be reused. */
    static final class Validation{
        private final Context app;private final java.util.List<Pin> pins;
        private final java.util.List<ControlRepositoryEvidence.Lease> repositories;
        private final java.util.List<ControlWorkEvidence.Lease> work;
        Validation(Context app,java.util.List<Pin> pins,java.util.List<ControlRepositoryEvidence.Lease> repositories,java.util.List<ControlWorkEvidence.Lease> work){
            this.app=app;this.pins=java.util.List.copyOf(pins);this.repositories=java.util.List.copyOf(repositories);this.work=java.util.List.copyOf(work);
        }
        JSONArray durableProjectPins()throws Exception{
            JSONArray out=new JSONArray();
            for(Pin pin:pins)out.put(new JSONObject().put("project",pin.project()).put("id",pin.id()).put("sha256",pin.sha256())
                .put("sourceRoot","reviewed-project:"+sha(pin.project()+"\n"+pin.id()+"\n"+pin.sha256())));
            return out;
        }
        JSONArray durableWorkPins()throws Exception{
            JSONArray out=new JSONArray();
            for(ControlWorkEvidence.Lease lease:work){
                String root="reviewed-work:"+ControlCognitiveTasks.requestSha256(new JSONObject().put("id",lease.id()).put("digest",lease.digest()));
                out.put(new JSONObject().put("taskId",lease.id()).put("resultDigest",lease.digest()).put("project",lease.project())
                    .put("conversation",lease.conversation()).put("sourceRoot",root));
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
            JSONArray repo=new JSONArray();java.util.TreeSet<String> backing=new java.util.TreeSet<>();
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
        boolean current(){
            try{for(Pin pin:pins)if(!ControlAssistantMemory.projectSourceRevisionCurrent(app,pin.project(),pin.id(),pin.sha256()))return false;
                for(ControlRepositoryEvidence.Lease repository:repositories)if(!repository.current())return false;
                for(ControlWorkEvidence.Lease item:work)if(!item.current())return false;return true;}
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
            if(row.length()!=4||(!project.equals(scope)&&!BrowserResearchText.PROJECT.equals(scope))||
                !("reviewed-project:"+sha(scope+"\n"+id+"\n"+digest)).equals(row.opt("sourceRoot"))||
                !ControlAssistantMemory.projectSourceRevisionCurrent(app,scope,id,digest))throw new SecurityException("reviewed_project_source_revoked");
            pins.add(new Pin(scope,id,digest));
        }
        ControlCognitionRuntime runtime=ControlCognitionRuntime.get(app);
        for(int i=0;i<repo.length();i++){
            JSONObject row=repo.getJSONObject(i);
            if(!project.equals(row.opt("project")))throw new SecurityException("reviewed_repository_context_scope");
            ControlRepositoryEvidence.Lease lease=runtime.reviewedRepository(project,row.getString("taskId"),row.getString("snapshotDigest")).lease();
            if(!ControlCognitiveTasks.requestSha256(row).equals(ControlCognitiveTasks.requestSha256(repositoryPin(lease))))throw new SecurityException("reviewed_repository_context_changed");
            repositories.add(lease);
        }
        for(int i=0;i<items.length();i++){
            JSONObject row=items.getJSONObject(i);
            if(row.length()!=5||!project.equals(row.opt("project"))||!conversation.equals(row.opt("conversation")))throw new SecurityException("reviewed_work_context_scope");
            ControlWorkEvidence.Admission admission=runtime.reviewedWork(project,conversation,row.getString("taskId"),row.getString("resultDigest"));
            if(!row.getString("sourceRoot").equals(admission.evidence().opt("sourceRoot")))throw new SecurityException("reviewed_work_context_changed");
            work.add(admission.lease());
        }
        Validation validation=new Validation(app,pins,repositories,work);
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
    private final HashSet<String> roots=new HashSet<>();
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
        pins.add(new Pin(project,id,digest));
        JSONObject evidence=new JSONObject().put("sourceRoot",root).put("sourceRevision",digest)
            .put("sourceSha256",sha(body)).put("kind",kind).put("text",body);
        if(captureBoundary>0)evidence.put("browserHeader",original.substring(0,captureBoundary));
        if(!language.isEmpty())evidence.put("language",language);
        if(!label.isEmpty())evidence.put("label",label);
        sources.put(evidence);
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
    void image(OnDeviceVisionImage frame,ControlImageMeasurements.Result measured)throws Exception{
        imageSummary=measured.answer();imageEvidence=ControlImageMeasurements.bindFrameEvidence(measured.evidence(),frame.sha256);
        JSONObject reviewed=ControlImageEvidence.source(frame.sha256,frame.originalWidth,frame.originalHeight,frame.width,frame.height,measured);
        if(!roots.add(reviewed.getString("sourceRoot")))throw new SecurityException("duplicate_reviewed_image");
        sources.put(reviewed);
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
    void inherit(Validation prior){if(prior!=null){for(Pin pin:prior.pins)if(!pins.contains(pin))pins.add(pin);for(ControlRepositoryEvidence.Lease lease:prior.repositories)addRepositoryLease(lease);for(ControlWorkEvidence.Lease lease:prior.work)addWorkLease(lease);}}
    Validation validation(){return new Validation(app,pins,repositories,work);}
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
