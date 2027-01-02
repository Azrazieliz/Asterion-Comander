package com.asterion.control;

import android.content.Context;
import android.os.Handler;
import android.os.Looper;
import org.json.JSONArray;
import org.json.JSONObject;
import java.util.UUID;
import java.util.concurrent.CopyOnWriteArrayList;
import java.util.concurrent.ExecutorService;
import java.util.concurrent.Executors;

/** One process-owned session. Rotation detaches views, never starts a second generation. */
final class AssistantSession {
    static final AssistantSession INSTANCE=new AssistantSession();
    final String processInstance=UUID.randomUUID().toString();
    final ExecutorService work=Executors.newSingleThreadExecutor();
    private final Handler main=new Handler(Looper.getMainLooper());
    final CopyOnWriteArrayList<Runnable> listeners=new CopyOnWriteArrayList<>();
    AssistantConversation conversation=new AssistantConversation();
    String status="",persistenceIssue="";
    private InferenceGate.Request activeRequest;
    private final InferenceGate nativeRequests=new InferenceGate(()->{},()->{});
    private volatile String activeNativeInvocation="";
    private boolean actionBusy;
    // Only the immediate validated edit exchange may accept supplemental
    // evidence. This review state is not a saved draft or an automatic retry.
    private PendingSourceEvidence pendingSourceEvidence;
    private record PendingSourceEvidence(AssistantConversation owner,AssistantConversation.Message reply,
                                         String project,String sourceId,String baseRevision,String requirements){
        boolean matches(AssistantConversation current){
            return owner==current&&project.equals(current.project)&&sourceId.equals(current.pendingSourceId)&&
                !current.messages.isEmpty()&&current.messages.get(current.messages.size()-1)==reply&&
                "unresolved".equals(reply.state);
        }
    }
    // Main-thread owned. The worker receives only the last delivered turn's context.
    private JSONObject transientCognition;
    private String transientConversation="";
    /** Main-thread snapshot of the exact last delivered history-off native
     * context; this is never copied into a saved conversation or Work. */
    JSONObject liveVoicePrefixContext(AssistantConversation owner){
        if(owner==null||owner!=conversation||!transientConversation.equals(owner.id+"/"+owner.project))return null;
        return transientCognition;
    }
    private JSONObject reviewedCognition;
    private ControlReviewedEvidence.Validation reviewedValidation;
    private String reviewedScope="";
    private String reviewedResearchMessageId="";
    private ReviewedAcquisitionLease reviewedAcquisition;
    private ReviewedActionLease reviewedAction;
    record ReviewedActionLease(String project,String conversation,String messageId,long conversationRevision,String actionDigest,
                               ControlReviewedEvidence.Validation validation,JSONObject nativeContext){
        boolean current(Context app,JSONObject action){
            try{return actionDigest.equals(ControlCognitiveTasks.requestSha256(action))&&validation.current()&&
                ControlCognitionRuntime.get(app).reviewedResearchContextCurrent(project,conversation,nativeContext);}
            catch(Exception unavailable){return false;}
        }
    }
    ReviewedActionLease reviewedActionLease(AssistantConversation owner,AssistantConversation.Message message,JSONObject action){
        ReviewedActionLease offer=reviewedAction;
        if(conversation!=owner||offer==null||!owner.messages.contains(message)||!message.reviewedEvidence||message.visual||
            !"assistant".equals(message.role)||!("completed".equals(message.state)||"unresolved".equals(message.state)&&!message.nativeActionProposalDigest.isEmpty())||message.actionRecord!=null||
            !offer.messageId().equals(message.id)||offer.conversationRevision()!=owner.revision||!offer.conversation().equals(owner.id)||!offer.project().equals(owner.project)||
            !reviewedScope.equals(owner.id+"/"+owner.project))return null;
        try{return offer.actionDigest().equals(ControlCognitiveTasks.requestSha256(action))?offer:null;}catch(Exception invalid){return null;}
    }
    record ReviewedAcquisitionLease(String project,String conversation,String messageId,long conversationRevision,
                                    java.util.List<AssistantProjectSelection.RepositoryRef> repositories,
                                    ControlReviewedEvidence.Validation validation,JSONObject nativeContext,JSONObject localWorkPlan){
        boolean localWork(){return localWorkPlan!=null;}
        boolean current(Context app){
            try{return validation.current()&&ControlCognitionRuntime.get(app).reviewedResearchContextCurrent(project,conversation,nativeContext);}
            catch(Exception unavailable){return false;}
        }
    }
    ReviewedAcquisitionLease reviewedAcquisitionLease(AssistantConversation owner,AssistantConversation.Message message){
        ReviewedAcquisitionLease offer=reviewedAcquisition;
        if(conversation!=owner||offer==null||!owner.messages.contains(message)||!"unresolved".equals(message.state)||
            !offer.messageId().equals(message.id)||offer.conversationRevision()!=owner.revision||!offer.conversation().equals(owner.id)||!offer.project().equals(owner.project)||
            !reviewedScope.equals(owner.id+"/"+owner.project))return null;
        return offer;
    }
    boolean beginReviewedAcquisition(AssistantConversation owner,AssistantConversation.Message reply,ReviewedAcquisitionLease lease){
        if(busy()||lease==null||lease!=reviewedAcquisitionLease(owner,reply))return false;
        actionBusy=true;status=lease.localWork()?"Preparing local engineering Work":"Preparing local source acquisition";changed();return true;
    }
    void finishReviewedAcquisition(ReviewedAcquisitionLease lease,boolean queued){
        if((queued||lease.localWork())&&reviewedAcquisition==lease)reviewedAcquisition=null;
        actionBusy=false;status=lease.localWork()?(queued?"Local engineering Work queued":"Local engineering Work not started"):
            (queued?"Source acquisition queued":"Source acquisition not started");changed();
    }
    record ReviewedResearchLease(String project,String conversation,String messageId,String query,String questionSha256,
                                  ControlReviewedEvidence.Validation validation,JSONObject nativeContext,JSONObject history){
        boolean current(Context app){
            try{
                ControlCognitionRuntime runtime=ControlCognitionRuntime.get(app);
                if(history==null)return validation!=null&&validation.current()&&runtime.reviewedResearchContextCurrent(project,conversation,nativeContext);
                String digest=history.getString("digest");
                JSONObject retained=ControlReviewedContinuation.validate(history,project,conversation,messageId);
                if(retained==null||!query.equals(retained.opt("researchQuery"))||!questionSha256.equals(retained.optString("researchQuestionSha256",""))||
                    !ControlAssistantMemory.reviewedContinuationCurrent(app,project,conversation,messageId,digest))return false;
                ControlReviewedEvidence.Validation restored=ControlReviewedEvidence.restore(app,project,conversation,retained.getJSONObject("pins"));
                return restored.current()&&runtime.reviewedResearchContextCurrent(project,conversation,retained.getJSONObject("context"))&&
                    ControlAssistantMemory.reviewedContinuationCurrent(app,project,conversation,messageId,digest);
            }catch(Exception unavailable){return false;}
        }
    }
    ReviewedResearchLease reviewedResearchLease(AssistantConversation owner,AssistantConversation.Message message){
        if(conversation!=owner||!owner.messages.contains(message)||message.reviewedResearchQuery.isEmpty()||!message.reviewedEvidence)return null;
        if(reviewedScope.equals(owner.id+"/"+owner.project)&&reviewedResearchMessageId.equals(message.id)&&reviewedValidation!=null&&reviewedCognition!=null)
            return new ReviewedResearchLease(owner.project,owner.id,message.id,message.reviewedResearchQuery,message.reviewedResearchQuestionSha256,reviewedValidation,reviewedCognition,null);
        // Keep the exact history anchor only; reopen and recheck all source
        // and model leases on the worker before any reviewed search or retry.
        JSONObject history=owner.reviewedContinuation();
        JSONObject body=history==null?null:history.optJSONObject("body");
        if(body!=null&&owner.project.equals(body.opt("project"))&&owner.id.equals(body.opt("conversation"))&&
            message.id.equals(body.opt("replyId"))&&message.reviewedResearchQuery.equals(body.opt("researchQuery"))&&
            message.reviewedResearchQuestionSha256.equals(body.optString("researchQuestionSha256","")))
            return new ReviewedResearchLease(owner.project,owner.id,message.id,message.reviewedResearchQuery,message.reviewedResearchQuestionSha256,null,null,history);
        return null;
    }
    void clearReviewedAction(AssistantConversation owner){
        if(reviewedAction!=null&&owner.id.equals(reviewedAction.conversation()))reviewedAction=null;
    }
    void clearReviewedContext(AssistantConversation owner){
        owner.savedReviewedContinuation=null;
        if(reviewedScope.startsWith(owner.id+"/")){reviewedCognition=null;reviewedValidation=null;reviewedScope="";reviewedResearchMessageId="";reviewedAcquisition=null;reviewedAction=null;}
    }

    private InferenceGate.Request modelImportRequest;
    final AssistantArtifactExport artifactExport=new AssistantArtifactExport();
    final ExecutorService artifactExportWork=Executors.newSingleThreadExecutor();
    private AssistantConversation deletingConversation;
    boolean deletingConversation(){return deletingConversation!=null;}
    /** Owner explicitly retained one exact ordinary Elysium text exchange.
     * Append only after confirming the original selected canonical object and
     * save/reuse state. Native context is not copied: exact source admission
     * on the next ordinary native turn supplies both roles. */
    boolean retainElysiumOrdinaryExchange(Context context,AssistantConversation owner,long revision,ElysiumOrdinaryHandoff.Exchange exchange){
        if(busy()||conversation!=owner||owner.privateWindows()||owner.revision!=revision||exchange==null||!ControlAssistantPreferences.reuseHistory(context)||BrowserResearchText.PROJECT.equals(owner.project))return false;
        int originalSize=owner.messages.size();String oldTitle=owner.title;
        try{
            if(!exchange.valid())return false;
            for(var prior:owner.messages)if(prior.retainedElysiumOrdinaryExchange!=null&&exchange.ownerSource().equals(prior.retainedElysiumOrdinaryExchange.optString("actualOriginalElysiumOwnerSource")))return false;
            var question=new AssistantConversation.Message(UUID.randomUUID().toString(),"user",exchange.ownerText(),"completed");
            var reply=new AssistantConversation.Message(UUID.randomUUID().toString(),"assistant",exchange.replyText(),"completed");
            reply.nativeOutcomePresentation=ControlObjectiveOutcome.restorePresentationSummary(exchange.presentation(),exchange.replyText());
            question.retainedElysiumVoiceText=exchange.voiceOrigin();reply.retainedElysiumVoiceText=exchange.voiceOrigin();
            reply.retainedElysiumOrdinaryExchange=exchange.stored(owner.project,owner.id,question.id,reply.id);
            if(originalSize==0&&!owner.titleCustomized){String title=exchange.ownerText().strip().replace('\n',' ');owner.title=title.substring(0,Math.min(64,title.length()));}
            owner.messages.add(question);owner.messages.add(reply);
            if(!ControlAssistantPreferences.reuseHistory(context))throw new SecurityException("elysium_handoff_history_revoked");
            ControlAssistantMemory.saveConversation(context,owner);
        }catch(Exception failure){owner.messages.subList(originalSize,owner.messages.size()).clear();owner.title=oldTitle;return false;}
        owner.revision++;persistenceIssue="";status="";changed();return true;
    }
    /** Persist the observed metadata as one history update, or leave all original data intact. */
    boolean updateConversationMetadata(Context context,AssistantConversation.Review review,
                                       String title,String project){
        if(busy()||!review.matches(conversation))return false;
        AssistantConversation owner=review.owner();
        String previousTitle=owner.title,previousProject=owner.project;
        String previousSource=owner.pendingSourceId,previousName=owner.pendingSourceName;
        boolean previousCustomized=owner.titleCustomized;
        AssistantResearchSelection previousSelection=owner.researchSelection;
        AssistantProjectSelection previousReviewed=owner.pendingReviewedSources;
        AssistantProjectSelection previousPinned=owner.pinnedReviewedSources;
        AssistantProjectSelection.WorkRef previousModel=owner.selectedNativeModel;
        ControlForkContinuity.Pin previousFork=owner.forkOrigin;
        if(title!=null){owner.title=title;owner.titleCustomized=true;}
        if(project!=null&&!project.equals(previousProject)){
            owner.project=project;owner.pendingSourceId="";owner.pendingSourceName="";owner.researchSelection=null;owner.pendingReviewedSources=null;owner.pinnedReviewedSources=null;owner.selectedNativeModel=null;owner.forkOrigin=null;
        }
        try{ControlAssistantMemory.saveConversation(context,owner);}
        catch(Exception failure){
            owner.title=previousTitle;owner.titleCustomized=previousCustomized;owner.project=previousProject;
            owner.pendingSourceId=previousSource;owner.pendingSourceName=previousName;owner.researchSelection=previousSelection;owner.pendingReviewedSources=previousReviewed;owner.pinnedReviewedSources=previousPinned;owner.selectedNativeModel=previousModel;owner.forkOrigin=previousFork;
            return false;
        }
        if(!previousProject.equals(owner.project))clearReviewedContext(owner);
        owner.revision++;persistenceIssue="";status="";changed();
        return true;
    }
    boolean deleteReviewedConversation(Context context,AssistantConversation.Review review){
        if(busy()||!review.matches(conversation))return false;
        Context app=context.getApplicationContext();
        AssistantConversation owner=review.owner();
        deletingConversation=owner;status="Removing this conversation…";changed();
        work.execute(()->{
            try{
                // false means the transaction found no saved row, e.g. history off.
                // Absence is success; SQL/storage exceptions are not.
                ControlCognitionRuntime.deleteConversation(app,owner.id);
                main.post(()->completeConversationDeletion(app,owner,true));
            }catch(Exception failure){main.post(()->completeConversationDeletion(app,owner,false));}
        });
        return true;
    }
    private void completeConversationDeletion(Context app,AssistantConversation owner,boolean confirmed){
        if(deletingConversation!=owner)return;
        deletingConversation=null;
        if(conversation==owner){
            if(confirmed){
                if(pendingSourceEvidence!=null&&pendingSourceEvidence.owner()==owner)pendingSourceEvidence=null;
                if(transientConversation.startsWith(owner.id+"/")){transientCognition=null;transientConversation="";}
                clearReviewedContext(owner);
                conversation=new AssistantConversation();
                android.content.SharedPreferences prefs=app.getSharedPreferences("control",Context.MODE_PRIVATE);
                if(owner.id.equals(prefs.getString("assistant_last_conversation","")))
                    prefs.edit().remove("assistant_last_conversation").apply();
                persistenceIssue="";
            }
            status=confirmed?"Conversation removed.":"Conversation could not be removed. It was kept open.";
        }
        changed();
    }
    boolean importingModel(){return modelImportRequest!=null;}
    boolean busy(){return actionBusy||deletingConversation()||conversation.running()||importingModel();}
    private long lastNotification;
    void changed(){for(Runnable listener:listeners)listener.run();}
    void save(Context c){
        if(conversation.privateWindows()||deletingConversation())return;
        try{ControlAssistantMemory.saveConversation(c,conversation);persistenceIssue="";}
        catch(Exception failure){persistenceIssue="History could not be saved. Keep this conversation open.";}
    }
    /** Explicit research-board selection for the current conversation. Copy
     * no captured bytes; the reviewed source pipeline resolves the original
     * Browser-owned revisions when the person sends their question. */
    /** An explicit project-retention choice from a completed local transfer.
     * Keep all prior draft sources and do not send a question automatically. */
    boolean importVerifiedTransfer(Context context,AssistantConversation.Review review,TransferTextPin pin){
        if(pin==null||busy()||!review.matches(conversation))return false;
        Context app=context.getApplicationContext();AssistantConversation owner=review.owner();String project=owner.project;
        actionBusy=true;status="Rechecking the verified transferred text";changed();
        try{work.execute(()->{
            AssistantProjectSelection.Ref retained=null;
            try{
                ProjectSourceText source=AgentService.reviewVerifiedTransferText(pin);
                String id=ControlAssistantMemory.importProjectSource(app,project,source);
                if(!ControlAssistantMemory.projectSourceRevisionCurrent(app,project,id,source.digest))throw new SecurityException("retained_transfer_source_changed");
                retained=new AssistantProjectSelection.Ref(id,source.name,source.digest,source.bytes);
            }catch(Exception invalid){/* A changed or unreadable local file is not an admitted source. */}
            final AssistantProjectSelection.Ref exact=retained;
            main.post(()->{
                actionBusy=false;
                if(review.matches(conversation)){
                    if(exact!=null){
                        AssistantProjectSelection prior=owner.pendingReviewedSources;
                        try{
                            owner.pendingReviewedSources=AssistantProjectSelection.combine(prior,new AssistantProjectSelection(project,java.util.List.of(exact),java.util.List.of(),java.util.List.of()));
                            owner.revision++;save(app);
                            if(!persistenceIssue.isEmpty()){owner.pendingReviewedSources=prior;owner.revision++;status="Source retained, but its Chat selection could not be saved.";}
                            else status="Verified transferred text attached to this project. Nothing sent.";
                        }catch(Exception conflict){owner.pendingReviewedSources=prior;status="Source retained. Review the current attachments before selecting it.";}
                    }else status="The transfer receipt or current text could not be verified. No source was attached.";
                }
                changed();
            });
        });}catch(java.util.concurrent.RejectedExecutionException unavailable){actionBusy=false;status="Source review could not start.";changed();return false;}
        return true;
    }
    // A direct, unsourced search proposal has no reviewed native lease.
    // It may prepare its adjacent owner question, never source prose or a
    // reviewed reply whose native lease has since been revoked.
    static boolean directResearchReply(AssistantConversation owner,AssistantConversation.Message response){
        int n=owner.messages.size();
        if(n<2||response!=owner.messages.get(n-1)||response.reviewedEvidence||response.visual||response.captureComparison||
            !java.util.Set.of("completed","unresolved").contains(response.state))return false;
        AssistantConversation.Message question=owner.messages.get(n-2);
        if(!"user".equals(question.role)||!question.sourceId.isEmpty()||question.reviewedSources!=null)return false;
        try{return AssistantResearchPlan.parse(response.text)!=null;}catch(IllegalArgumentException invalid){return false;}
    }
    boolean attachBrowserCaptures(Context context,AssistantConversation.Review review,java.util.List<AssistantProjectSelection.Ref> captures,String resumeReply){
        if(busy()||!review.matches(conversation)||captures==null||captures.isEmpty())return false;
        AssistantConversation owner=review.owner();AssistantProjectSelection previous=owner.pendingReviewedSources;String draft=owner.draft();
        String restored=null;ReviewedResearchLease replay=null;
        if(resumeReply!=null&&!resumeReply.isEmpty()){
            int n=owner.messages.size();if(n<2||!draft.isBlank())return false;
            AssistantConversation.Message response=owner.messages.get(n-1),question=owner.messages.get(n-2);
            ReviewedResearchLease research=reviewedResearchLease(owner,response);
            if(!resumeReply.equals(response.id)||!"user".equals(question.role)||research==null&&!directResearchReply(owner,response))return false;
            restored=owner.researchOriginalQuestion(response.id,research==null?"":research.questionSha256());
            if(restored==null)return false;
            replay=research;
        }
        try{
            AssistantProjectSelection selection=new AssistantProjectSelection(owner.project,java.util.List.of(),java.util.List.of(),java.util.List.of(),captures);
            owner.pendingReviewedSources=AssistantProjectSelection.combine(previous,selection);owner.revision++;
            if(restored!=null&&!owner.prepareResearchDraft(resumeReply,replay==null?"":replay.questionSha256()))throw new SecurityException("research_replay_scope_changed");
            save(context);
            if(!persistenceIssue.isEmpty()){owner.pendingReviewedSources=previous;if(restored!=null)owner.replaceDraft(draft);owner.revision++;return false;}
            clearReviewedAction(owner);
            status=restored==null?"Reviewed browser evidence attached. Nothing sent.":"Original question prepared with reviewed captures. Send when ready.";changed();return true;
        }catch(Exception invalid){owner.pendingReviewedSources=previous;if(restored!=null&&!owner.draft().equals(draft))owner.replaceDraft(draft);return false;}
    }
    boolean learnReviewedWorkflow(Context context,AssistantConversation.Review review,AssistantConversation.Message message,JSONArray rows){
        if(busy()||!review.matches(conversation)||message==null||!message.reviewedEvidence||message.reviewedLocalWorkRoot.isBlank()||rows==null)return false;
        AssistantConversation owner=review.owner();if(!owner.messages.contains(message))return false;
        JSONArray choices=new JSONArray();
        try{
            for(int i=0;i<rows.length();i++){
                JSONObject row=rows.getJSONObject(i);
                if(Boolean.TRUE.equals(row.opt("reviewable")))choices.put(new JSONObject().put("taskId",row.getString("taskId")).put("resultDigest",row.getString("resultDigest")));
            }
        }catch(Exception invalid){return false;}
        if(choices.length()<3)return false;
        String root=message.reviewedLocalWorkRoot,project=owner.project;Context app=context.getApplicationContext();
        actionBusy=true;status="Preparing source-disjoint Work learning";changed();
        work.execute(()->{
            String id="";try{id=ControlCognitionRuntime.get(app).submitReviewedWorkflowLearning(project,owner.id,root,choices);}catch(Exception unavailable){}
            final String task=id;
            main.post(()->{actionBusy=false;
                status=task.isEmpty()?"Workflow learning not admitted. Exact source-disjoint current receipts are required.":
                    "Workflow candidate learning queued in Native work. It will be assessed on a separate original result before review.";
                changed();
            });
        });return true;
    }
    boolean attachLearnedWorkflow(Context context,AssistantConversation.Review review,AssistantConversation.Message message,JSONObject candidate){
        if(busy()||!review.matches(conversation)||message==null||!message.reviewedEvidence||message.reviewedLocalWorkRoot.isBlank()||
            candidate==null||!candidate.optBoolean("reviewable"))return false;
        AssistantConversation owner=review.owner();if(!owner.messages.contains(message))return false;
        AssistantProjectSelection previous=owner.pendingReviewedSources;
        try{
            var workRef=new AssistantProjectSelection.WorkRef(candidate.getString("taskId"),candidate.getString("name"),candidate.getString("resultDigest"));
            owner.pendingReviewedSources=AssistantProjectSelection.combine(previous,new AssistantProjectSelection(owner.project,
                java.util.List.of(),java.util.List.of(),java.util.List.of(workRef)));
            owner.revision++;save(context);
            if(!persistenceIssue.isEmpty()){owner.pendingReviewedSources=previous;owner.revision++;return false;}
            clearReviewedAction(owner);status="Reviewed workflow hypothesis attached for the next objective. Nothing activated or executed.";changed();return true;
        }catch(Exception invalid){owner.pendingReviewedSources=previous;return false;}
    }
    /** Attach settled exact Work receipts to the original owner objective.
     * The next turn reopens each result through its native owner, so neither
     * historical text nor a queued-but-unfinished task becomes evidence. */
    boolean attachIsolatedDraft(Context context,AssistantConversation.Review review,AssistantConversation.Message message,JSONObject draft){
        if(busy()||!review.matches(conversation)||message==null||!message.reviewedEvidence||message.reviewedLocalWorkRoot.isBlank()||
            draft==null||!"asterion.control.reviewed-draft-progress/1".equals(draft.opt("schema"))||!Boolean.TRUE.equals(draft.opt("reviewable"))||
            !Boolean.FALSE.equals(draft.opt("publicationAuthorized"))||!message.reviewedLocalWorkRoot.equals(draft.opt("originalGoalRoot")))return false;
        AssistantConversation owner=review.owner();if(!owner.messages.contains(message))return false;
        AssistantProjectSelection previous=owner.pendingReviewedSources;
        try{
            AssistantProjectSelection added=AssistantProjectSelection.isolatedDraft(owner.project,message.reviewedLocalWorkRoot,draft);
            owner.pendingReviewedSources=AssistantProjectSelection.combine(previous,added);owner.revision++;save(context);
            if(!persistenceIssue.isEmpty()){owner.pendingReviewedSources=previous;owner.revision++;return false;}
            clearReviewedAction(owner);status="Original repository, isolated draft and assessed changes attached. Nothing published.";changed();return true;
        }catch(Exception invalid){owner.pendingReviewedSources=previous;return false;}
    }
    boolean attachLocalWorkResults(Context context,AssistantConversation.Review review,AssistantConversation.Message message,JSONArray rows){
        if(busy()||!review.matches(conversation)||message==null||!message.reviewedEvidence||message.reviewedLocalWorkRoot.isBlank()||rows==null)return false;
        AssistantConversation owner=review.owner();int index=owner.messages.indexOf(message);
        if(index<1||!"user".equals(owner.messages.get(index-1).role))return false;
        AssistantProjectSelection previous=owner.pendingReviewedSources;String draft=owner.draft();
        try{
            java.util.LinkedHashMap<String,AssistantProjectSelection.WorkRef> results=new java.util.LinkedHashMap<>();
            java.util.LinkedHashMap<String,AssistantProjectSelection.RepositoryRef> repositories=new java.util.LinkedHashMap<>();
            AssistantProjectSelection.WorkRef originalModel=null;
            for(int i=0;i<rows.length();i++){
                JSONObject row=rows.getJSONObject(i);if(!Boolean.TRUE.equals(row.opt("reviewable")))continue;
                rememberOriginalWork(results,new AssistantProjectSelection.WorkRef(row.getString("taskId"),row.getString("name"),row.getString("resultDigest")));
                if(row.optBoolean("originalReviewedModelUnavailable"))return false;
                JSONObject model=row.optJSONObject("originalReviewedModel");
                if(model!=null){
                    var ref=new AssistantProjectSelection.WorkRef(model.getString("taskId"),model.getString("name"),model.getString("resultDigest"),model.getString("revision"));
                    if(originalModel!=null&&(!originalModel.taskId().equals(ref.taskId())||!originalModel.resultDigest().equals(ref.resultDigest())||
                        !originalModel.modelRevision().equals(ref.modelRevision())))return false;
                    originalModel=ref;
                }
                JSONArray originalWork=row.optJSONArray("originalReviewedWork");
                for(int j=0;originalWork!=null&&j<originalWork.length();j++){
                    JSONObject receipt=originalWork.getJSONObject(j);
                    rememberOriginalWork(results,new AssistantProjectSelection.WorkRef(receipt.getString("taskId"),receipt.getString("name"),receipt.getString("resultDigest")));
                }
                JSONArray original=row.optJSONArray("originalSelectedRepositories");
                for(int j=0;original!=null&&j<original.length();j++){
                    JSONObject repository=original.getJSONObject(j);
                    var ref=new AssistantProjectSelection.RepositoryRef(repository.getString("taskId"),repository.getString("name"),repository.getString("snapshotDigest"));
                    var prior=repositories.putIfAbsent(ref.taskId(),ref);
                    if(prior!=null&&!prior.equals(ref))throw new SecurityException("original_repository_selection_changed");
                }
            }
            if(results.isEmpty())return false;
            if(originalModel!=null){
                var current=owner.selectedNativeModel;
                if(current!=null&&(!current.taskId().equals(originalModel.taskId())||!current.resultDigest().equals(originalModel.resultDigest())||
                    !current.modelRevision().equals(originalModel.modelRevision())))return false;
                rememberOriginalWork(results,originalModel);
            }
            AssistantProjectSelection added=new AssistantProjectSelection(owner.project,java.util.List.of(),java.util.List.copyOf(repositories.values()),java.util.List.copyOf(results.values()));
            owner.pendingReviewedSources=AssistantProjectSelection.combine(previous,added);owner.revision++;
            if(draft.isBlank())owner.replaceDraft(owner.messages.get(index-1).text);
            save(context);
            if(!persistenceIssue.isEmpty()){owner.pendingReviewedSources=previous;owner.replaceDraft(draft);owner.revision++;return false;}
            clearReviewedAction(owner);status="Reviewed local Work results attached. Send when ready.";changed();return true;
        }catch(Exception invalid){owner.pendingReviewedSources=previous;if(!owner.draft().equals(draft))owner.replaceDraft(draft);return false;}
    }
    private static void rememberOriginalWork(java.util.Map<String,AssistantProjectSelection.WorkRef> rows,AssistantProjectSelection.WorkRef ref){
        var old=rows.putIfAbsent(ref.taskId(),ref);
        if(old!=null&&!old.resultDigest().equals(ref.resultDigest()))throw new SecurityException("original_work_result_changed");
        if(ref.modelSelected())rows.put(ref.taskId(),ref);
    }
    boolean send(Context context,String prompt){return send(context,prompt,"",null,false);}
    boolean sendDraft(Context context,AssistantConversation owner,String exactDraft){
        if(busy()||conversation!=owner||!owner.draft().equals(exactDraft)||exactDraft.trim().isEmpty())return false;
        if(owner.researchSelection!=null&&!BrowserResearchText.PROJECT.equals(owner.project)){
            status="Reviewed captures belong to Browser Research. Your draft was kept.";
            changed();
            return false;
        }
        if(!owner.pendingSourceId.isEmpty()&&validationSection(exactDraft)&&
                (pendingSourceEvidence==null||!pendingSourceEvidence.matches(owner))){
            status="That edit is no longer waiting for examples. Keep the revision attached and send the full repair request with its validation examples.";
            changed();
            return false;
        }
        return send(context,exactDraft,"",null,true);
    }
    private static boolean validationSection(String text){
        String body=text.strip();int newline=body.indexOf('\n');
        return newline>=0&&body.substring(0,newline).strip().equalsIgnoreCase("Validation:")&&
            !body.substring(newline+1).isBlank();
    }
    void sendVoice(Context context,String prompt,String locale){send(context,prompt,VoiceReplyPolicy.canonicalLocale(locale),null,false);}
    void sendVoice(Context context,String prompt,String locale,NativeConversationAcousticSource.Lease acoustic){send(context,prompt,VoiceReplyPolicy.canonicalLocale(locale),null,false,false,false,null,acoustic);}
    boolean sendImage(Context context,AssistantSourceIntake.Attempt admitted,String prompt,android.net.Uri uri){
        if(uri==null||!"content".equals(uri.getScheme()))throw new IllegalArgumentException("document_provider_required");
        if(admitted==null||busy()||!admitted.takeAdmission(AssistantSourceIntake.Kind.IMAGE,conversation))return false;
        String draft=admitted.owner.draft();
        boolean consume=!draft.isBlank()&&draft.strip().equals(prompt)&&draft.trim().equals(prompt);
        return send(context,consume?draft:prompt,"",uri,consume);
    }
    boolean sendRecording(Context context,AssistantSourceIntake.Attempt admitted,String prompt,android.net.Uri uri){
        if(uri==null||!"content".equals(uri.getScheme()))throw new IllegalArgumentException("document_provider_required");
        if(admitted==null||busy()||!admitted.takeAdmission(AssistantSourceIntake.Kind.IMAGE,conversation))return false;
        String draft=admitted.owner.draft();boolean consume=!draft.isBlank()&&draft.strip().equals(prompt)&&draft.trim().equals(prompt);
        return send(context,consume?draft:prompt,"",uri,consume,true);
    }
    boolean sendMultipleVisualSources(Context context,AssistantSourceIntake.Attempt admitted,String prompt,java.util.List<android.net.Uri> images){
        if(admitted==null||busy()||images==null||images.size()<2||images.size()>8||!admitted.takeAdmission(AssistantSourceIntake.Kind.IMAGE,conversation))return false;
        java.util.List<android.net.Uri> sources=java.util.List.copyOf(images);String draft=admitted.owner.draft();boolean consume=!draft.isBlank()&&draft.strip().equals(prompt)&&draft.trim().equals(prompt);
        return send(context,consume?draft:prompt,"",sources.get(0),consume,false,false,sources);
    }
    boolean sendVisualPdf(Context context,AssistantSourceIntake.Attempt admitted,String prompt,android.net.Uri uri){
        if(admitted==null||busy()||!admitted.takeAdmission(AssistantSourceIntake.Kind.IMAGE,conversation))return false;
        String draft=admitted.owner.draft();boolean consume=!draft.isBlank()&&draft.strip().equals(prompt)&&draft.trim().equals(prompt);
        return send(context,consume?draft:prompt,"",uri,consume,false,true);
    }
    private ControlImageMeasurements.Result collectReviewedImage(Context app,android.net.Uri image,String admittedPrompt,InferenceGate.Request request,ControlReviewedEvidence evidence,ControlReviewedEvidence duplicateAgainst,java.util.List<JSONObject> previousVisualMemory,java.util.List<JSONObject> producedVisualMemory)throws Exception{
        CollectedImage collected=collectReviewedImageSource(app,image,admittedPrompt,request::isCancelled,evidence,duplicateAgainst,previousVisualMemory,producedVisualMemory);
        return collected==null?null:collected.measurement();
    }
    record CollectedImage(ControlImageMeasurements.Result measurement,String encodedSha256,String rasterSha256,int originalWidth,int originalHeight,int width,int height){}
    static CollectedImage collectReviewedImageSource(Context app,android.net.Uri image,String admittedPrompt,java.util.function.BooleanSupplier cancelled,ControlReviewedEvidence evidence,ControlReviewedEvidence duplicateAgainst,java.util.List<JSONObject> previousVisualMemory,java.util.List<JSONObject> producedVisualMemory)throws Exception{
        return collectReviewedImageSource(app,image,admittedPrompt,cancelled,evidence,duplicateAgainst,previousVisualMemory,producedVisualMemory,null);
    }
    static CollectedImage collectReviewedImageSource(Context app,android.net.Uri image,String admittedPrompt,java.util.function.BooleanSupplier cancelled,ControlReviewedEvidence evidence,ControlReviewedEvidence duplicateAgainst,java.util.List<JSONObject> previousVisualMemory,java.util.List<JSONObject> producedVisualMemory,java.util.function.Consumer<OnDeviceVisionImage> volatileRaster)throws Exception{
        ControlCameraCaptureProvider.freezeIfCaptured(app,image,cancelled);
        try(OnDeviceVisionImage frame=OnDeviceVisionImage.read(app,image,ControlImageMeasurements.MAX_SIDE,cancelled)){
            if(duplicateAgainst!=null&&duplicateAgainst.hasExactImage(frame.sha256))return null;
            ControlImageMeasurements.Result measurement=ControlImageMeasurements.inspect(admittedPrompt,frame.originalWidth,frame.originalHeight,
                frame.width,frame.height,frame.rgb,cancelled);
            ControlVisualTextLines.Result recognition;
            try{recognition=ControlImageTextRecognition.inspect(frame.width,frame.height,frame.rgb,cancelled);}
            catch(InterruptedException stopped){throw stopped;}
            catch(OutOfMemoryError unavailable){recognition=new ControlVisualTextLines.Result(java.util.List.of(),null,"",false);}
            catch(RuntimeException unavailable){recognition=null;}
            ControlVisualIconRecognition.Result icons=null;
            try{icons=ControlVisualIconAsset.inspect(app,frame.width,frame.height,frame.rgb,recognition,cancelled);}
            catch(InterruptedException stopped){throw stopped;}
            catch(OutOfMemoryError unavailable){icons=null;}
            catch(Exception unavailable){icons=null;}
            ControlVisualLayoutModel.Result layout=null;
            try{layout=ControlVisualLayoutAsset.inspect(app,frame.width,frame.height,frame.rgb,measurement,recognition,cancelled);}
            catch(InterruptedException stopped){throw stopped;}
            catch(OutOfMemoryError unavailable){layout=null;}
            catch(Exception unavailable){layout=null;}
            try{recognition=ControlImageTextRecognition.refineDiagramNodes(frame.width,frame.height,frame.rgb,layout,recognition,cancelled);}
            catch(InterruptedException stopped){throw stopped;}
            catch(OutOfMemoryError unavailable){/* Preserve original global recognition. */}
            catch(RuntimeException unavailable){/* Preserve original global recognition. */}
            try{recognition=ControlImageTextRecognition.refineTable(frame.width,frame.height,frame.rgb,recognition,admittedPrompt,cancelled);}
            catch(InterruptedException stopped){throw stopped;}catch(Exception|OutOfMemoryError unavailable){/* Preserve independent global OCR. */}
            evidence.image(frame,measurement,recognition,icons,layout);
            try{evidence.visualInterfaceFeedback(frame,measurement,admittedPrompt,cancelled);}
            catch(InterruptedException stopped){throw stopped;}catch(Exception|OutOfMemoryError unavailable){/* Preserve other exact image evidence. */}
            boolean integratedVisual=false;
            try{ControlSourceVisualObjectiveEvidence.Result actual=previousVisualMemory==null?ControlSourceVisualObjectiveEvidence.inspectStill(frame,admittedPrompt,cancelled):
                ControlSourceVisualObjectiveEvidence.inspectStillComparison(frame,admittedPrompt,previousVisualMemory,cancelled);
                integratedVisual=evidence.visualSourceObjective(actual);
                if(integratedVisual&&producedVisualMemory!=null&&actual.ephemeralMemoryCandidate()!=null)producedVisualMemory.add(actual.ephemeralMemoryCandidate());}
            catch(InterruptedException stopped){throw stopped;}catch(Exception|OutOfMemoryError unavailable){/* Preserve exact measurements and existing narrow visual observers. */}
            if(!integratedVisual)try{evidence.visualNarrativeAnalogues(ControlVisualNarrativeEvidence.inspect(frame.width,frame.height,frame.rgb,admittedPrompt,cancelled));}
            catch(InterruptedException stopped){throw stopped;}
            catch(OutOfMemoryError unavailable){/* Preserve measured evidence without learned analogue retrieval. */}
            catch(Exception unavailable){/* Unsupported or unavailable native model does not erase existing image evidence. */}
            if(!integratedVisual&&ControlVisualSceneEvidence.applicable(layout,admittedPrompt))try{evidence.visualSceneGraph(ControlVisualSceneEvidence.inspect(frame.width,frame.height,frame.rgb,cancelled));}
            catch(InterruptedException stopped){throw stopped;}
            catch(OutOfMemoryError unavailable){/* Keep verified measurements and narrower source hypotheses. */}
            catch(Exception unavailable){/* Preserve other original image evidence. */}
            if(volatileRaster!=null&&!cancelled.getAsBoolean())volatileRaster.accept(frame);
            return new CollectedImage(measurement,frame.encodedSha256,frame.sha256,frame.originalWidth,frame.originalHeight,frame.width,frame.height);
        }
    }
    private boolean send(Context context,String prompt,String responseLocale,android.net.Uri image,boolean consumeDraft){
        return send(context,prompt,responseLocale,image,consumeDraft,false);
    }
    private boolean send(Context context,String prompt,String responseLocale,android.net.Uri image,boolean consumeDraft,boolean recording){
        return send(context,prompt,responseLocale,image,consumeDraft,recording,false);
    }
    private boolean send(Context context,String prompt,String responseLocale,android.net.Uri image,boolean consumeDraft,boolean recording,boolean visualPdf){
        return send(context,prompt,responseLocale,image,consumeDraft,recording,visualPdf,null);
    }
    private boolean send(Context context,String prompt,String responseLocale,android.net.Uri image,boolean consumeDraft,boolean recording,boolean visualPdf,java.util.List<android.net.Uri> multipleImages){
        return send(context,prompt,responseLocale,image,consumeDraft,recording,visualPdf,multipleImages,null);
    }
    private AssistantConversation privateWindowsReturn;
    AssistantConversation newPrivateWindows(WindowsTransientObservation source){
        if(busy()||conversation.privateWindows()||source==null||!source.current())return null;
        AssistantConversation owner=new AssistantConversation();
        try{owner.attachPrivateWindows(source);}catch(SecurityException unavailable){source.close();return null;}
        privateWindowsReturn=conversation;
        source.onRevoked(()->main.post(()->{if(conversation==owner){if(owner.running())cancel();owner.retirePrivateWindows();status="Original Windows pairing or content permission was revoked. Private discussion discarded.";changed();}else owner.retirePrivateWindows();}));
        return owner;
    }
    void leavePrivateWindows(AssistantConversation owner){
        if(owner==null||!owner.privateWindows())return;
        if(owner==conversation&&owner.running())cancel();owner.retirePrivateWindows();privateWindowsReturn=null;
    }
    void closePrivateWindowsView(AssistantConversation owner){
        if(owner==null||!owner.privateWindows()||conversation!=owner)return;
        AssistantConversation original=privateWindowsReturn;leavePrivateWindows(owner);
        conversation=original==null?new AssistantConversation():original;status="";changed();
    }
    private boolean sendPrivateWindows(Context context,String prompt,boolean consumeDraft){
        final AssistantConversation target=conversation;final WindowsTransientObservation lease=target.windowsObservation;
        if(busy()||!target.privateWindows()||lease==null||!lease.current()||prompt==null||prompt.isBlank()){status="Original private desktop observation unavailable. Reopen it from Windows controls.";changed();return false;}
        final long generation=consumeDraft?target.beginDraft(prompt):target.begin(prompt);if(generation<0)return false;
        final Context app=context.getApplicationContext();final JSONObject prior=target.windowsPrivateContext;
        final String invocation="private-windows:"+UUID.randomUUID();final InferenceGate.Request request=new InferenceGate.Request();
        activeRequest=request;activeNativeInvocation=invocation;status="Reasoning over the original historical desktop observation · private";changed();
        try{work.execute(()->{
            String answer="Private desktop reasoning did not complete.";String state="unresolved";JSONObject next=null;
            try{
                nativeRequests.begin(request);
                JSONObject input=new JSONObject().put("operation",ControlNativeCognition.OPERATION).put("text",prompt.strip()).put("project",target.project)
                    .put("conversation_id",target.id).put("objectiveId",invocation).put("requestId",invocation);
                JSONObject result=ControlCognitionRuntime.get(app).conversePrivateWindowsObservation(input,prior,lease,request::isCancelled);
                if(!request.isCancelled()&&lease.current()){
                    ControlCognitivePresentation.Reply shown=ControlCognitiveResult.reply(ControlNativeCognition.OPERATION,result);
                    if(shown.exactActionProposal()||"awaiting-action".equals(result.opt("state"))){answer="This private historical observation can be discussed, but no action was authorized. Use the paired Windows controls for any exact action review.";state="unresolved";}
                    else{answer=shown.text();state=shown.state();next=result.optJSONObject("context");}
                }
            }catch(InterruptedException stopped){state="cancelled";answer="Private desktop reasoning stopped.";}
            catch(Exception unavailable){/* No fabricated evidence or result. */}
            finally{nativeRequests.end(request);}
            final String output=answer,settled=state;final JSONObject continuation=next;
            main.post(()->{
                if(activeRequest!=request)return;activeRequest=null;activeNativeInvocation="";
                if(conversation==target&&target.windowsObservation==lease&&lease.current()){
                    boolean stopped=request.isCancelled();
                    if(target.update(generation,stopped?"Private desktop reasoning stopped.":output,stopped?"cancelled":settled)&&!stopped)target.windowsPrivateContext=continuation;
                    status="Private historical desktop observation · no external action or retained history";
                }else{target.retirePrivateWindows();if(conversation==target)status="Original private observation unavailable; result discarded.";}
                changed();
            });
        });}catch(java.util.concurrent.RejectedExecutionException unavailable){activeRequest=null;activeNativeInvocation="";target.update(generation,"Private desktop reasoning unavailable.","unresolved");changed();}
        return true;
    }
    private boolean send(Context context,String prompt,String responseLocale,android.net.Uri image,boolean consumeDraft,boolean recording,boolean visualPdf,java.util.List<android.net.Uri> multipleImages,NativeConversationAcousticSource.Lease acoustic){
        if(conversation.privateWindows())return image==null&&multipleImages==null&&acoustic==null&&!recording&&sendPrivateWindows(context,prompt,consumeDraft);
        if(busy())return false;
        Context app=context.getApplicationContext();
        final AssistantConversation target=conversation;
        final boolean researchReplay=!target.preparedResearchReply.isEmpty();
        if(researchReplay&&!consumeDraft){status="Send or edit the prepared research question before another input.";changed();return false;}
        final AssistantResearchSelection captures=target.researchSelection;
        if(captures!=null&&!BrowserResearchText.PROJECT.equals(target.project))return false;
        String reviewedTurnScope=target.id+"/"+target.project;
        if(!reviewedTurnScope.equals(reviewedScope)){reviewedCognition=null;reviewedValidation=null;reviewedScope="";reviewedResearchMessageId="";reviewedAcquisition=null;reviewedAction=null;}
        final boolean retain=ControlAssistantPreferences.saveHistory(app);
        final boolean automaticRetrieval=ControlAssistantPreferences.reuseHistory(app);
        final ControlForkContinuity.Pin fork=target.forkOrigin;
        if(fork!=null&&!fork.current(target.id,target.project,target.forkRows(fork.prefixCount()))){
            status="The retained pre-edit conversation scope changed. Reopen its original history before sending.";changed();return false;
        }
        final java.util.Set<String> forkAncestors=fork==null?java.util.Set.of():java.util.Set.copyOf(fork.ancestors());
        if(!automaticRetrieval&&((reviewedValidation!=null&&reviewedValidation.automatic())||
            ControlReviewedEvidence.hasAutomaticPins(target.reviewedContinuation())))clearReviewedContext(target);
        // Refresh a previous live task-state observation if its underlying
        // state changed; never present the old snapshot as current.
        if(reviewedValidation!=null&&reviewedValidation.statusObservation()&&!reviewedValidation.statusStillCurrent())clearReviewedContext(target);
        final AssistantConversation.Message preparedReply=researchReplay?target.preparedResearchMessage():null;
        final ReviewedResearchLease replayLease=preparedReply!=null&&preparedReply.reviewedEvidence?reviewedResearchLease(target,preparedReply):null;
        final boolean directReplay=preparedReply!=null&&directResearchReply(target,preparedReply);
        if(researchReplay&&(replayLease==null&&!directReplay||target.pendingReviewedSources==null||target.pendingReviewedSources.captures.isEmpty())){
            status="Original research evidence is no longer available. Edit the question or review the original sources before sending.";changed();return false;
        }
        final JSONObject priorReviewed=reviewedCognition;
        final ControlReviewedEvidence.Validation priorValidation=reviewedValidation;
        final JSONObject savedReviewed=retain&&priorReviewed==null?target.reviewedContinuation():null;
        if(!retain)target.savedReviewedContinuation=null;
        // The fork's new conversation UUID has no inherited canonical native
        // context. Only an explicit, retained, reusable original prefix may
        // restore it as historical owner evidence (not old action authority).
        final boolean recallForkPrefix=retain&&automaticRetrieval&&fork!=null&&fork.prefixCount()>0&&priorReviewed==null&&savedReviewed==null&&
            !BrowserResearchText.PROJECT.equals(target.project);
        PendingSourceEvidence waiting=pendingSourceEvidence;
        PendingSourceEvidence followup=consumeDraft&&image==null&&waiting!=null&&waiting.matches(target)&&
            validationSection(prompt)?waiting:null;
        // The accepted message and empty composer are written in one
        // encrypted history row; voice and tool turns keep the draft.
        final long generation;
        try{generation=consumeDraft?target.beginDraft(prompt):target.begin(prompt);}
        catch(SecurityException conflict){status="A pinned source revision conflicts with this selection. Detach or review the pinned sources before sending.";changed();return false;}
        if(generation<0)return false;
        pendingSourceEvidence=null;reviewedAcquisition=null;reviewedAction=null;
        String admittedPrompt=consumeDraft?prompt.trim():prompt;
        AssistantConversation.Message response=target.messages.get(target.messages.size()-1);
        response.visual=image!=null;
        AssistantConversation.Message source=target.messages.get(target.messages.size()-2);
        final AssistantProjectSelection reviewedSources=source.reviewedSources;
        final boolean mixedEvidence=reviewedSources!=null||image!=null||
            (captures!=null&&(!source.sourceId.isEmpty()||!captures.prompt().equals(admittedPrompt.strip())));
        final boolean reviewedFollowup=(priorReviewed!=null||savedReviewed!=null)&&source.sourceId.isEmpty()&&image==null&&captures==null&&reviewedSources==null;
        final boolean reviewedTurn=mixedEvidence||reviewedFollowup;
        final boolean automaticLookup=automaticRetrieval&&!mixedEvidence&&source.sourceId.isEmpty()&&image==null&&captures==null&&
            !BrowserResearchText.PROJECT.equals(target.project)&&
            (!reviewedFollowup||(priorValidation!=null&&priorValidation.automatic())||ControlReviewedEvidence.hasAutomaticPins(savedReviewed));
        final boolean mixedLookupCandidate=automaticRetrieval&&!automaticLookup&&!reviewedFollowup&&
            !BrowserResearchText.PROJECT.equals(target.project)&&captures==null&&
            (image!=null||reviewedSources!=null||!source.sourceId.isEmpty())&&
            (reviewedSources==null||reviewedSources.work.isEmpty());
        final boolean imageOnly=image!=null&&captures==null&&source.sourceId.isEmpty()&&reviewedSources==null;
        response.captureComparison=captures!=null&&!reviewedTurn;
        response.reviewedEvidence=reviewedTurn;
        boolean conversationTurn=source.sourceId.isEmpty()&&image==null&&captures==null&&!reviewedTurn;
        final java.util.List<String> antecedentHistory=conversationTurn?ControlConversationAntecedents.history(target.messages,source.id):java.util.List.of();
        final boolean hasSelectedElysiumRetention=conversationTurn&&retain&&target.messages.stream().anyMatch(m->m.retainedElysiumOrdinaryExchange!=null);
        java.util.List<AssistantActionRecord> liveReceipts=new java.util.ArrayList<>();
        if(!retain)for(AssistantConversation.Message m:target.messages)if(m.actionRecord!=null)liveReceipts.add(m.actionRecord);
        if(conversationTurn&&retain)response.nativeTaskId="conversation-work:"+UUID.randomUUID();
        InferenceGate.Request request=new InferenceGate.Request();
        activeRequest=request;
        String project=target.project;
        String scope=target.id+"/"+project;
        if(retain||!scope.equals(transientConversation)){
            transientCognition=null;
            transientConversation=retain?"":scope;
        }
        final JSONObject previousContext=transientCognition;
        String invocation="chat:"+UUID.randomUUID();activeNativeInvocation=invocation;
        status="Running native computation";save(app);changed();
        work.execute(()->{
            boolean retainedCallStarted=false,reviewedPath=reviewedTurn;
            try{
                nativeRequests.begin(request);
                // A captured web source supplements, but cannot replace, the
                // exact original reviewed evidence/model behind the question.
                if(replayLease!=null&&!replayLease.current(app))throw new SecurityException("research_replay_context_revoked");
                // Resolve the very same reviewed context before optional
                // source/Work lookup and before the actual native turn.
                // A selected acquired model must not be interpreted by an
                // unrelated canonical model during retrieval.
                JSONObject admittedPrior=priorReviewed;
                ControlReviewedEvidence.Validation admittedValidation=priorValidation;
                if(admittedPrior==null&&savedReviewed!=null&&(reviewedTurn||automaticLookup||mixedLookupCandidate)){
                    try{
                        JSONObject body=savedReviewed.optJSONObject("body");
                        JSONObject restored=body==null?null:ControlReviewedContinuation.validate(savedReviewed,project,target.id,body.optString("replyId"));
                        if(restored==null)throw new SecurityException("reviewed_context_identity");
                        admittedPrior=restored.getJSONObject("context");
                        admittedValidation=ControlReviewedEvidence.restore(app,project,target.id,restored.getJSONObject("pins"));
                    }catch(Exception unavailable){
                        if(reviewedFollowup)throw new SecurityException("reviewed_source_revision_revoked",unavailable);
                        admittedPrior=null;admittedValidation=null;
                    }
                }
                boolean priorCurrent=admittedPrior!=null&&admittedValidation!=null&&admittedValidation.current();
                if(priorCurrent){
                    try{admittedValidation.verifyOriginalDocuments(request::isCancelled);priorCurrent=ControlCognitionRuntime.get(app).reviewedResearchContextCurrent(project,target.id,admittedPrior);}
                    catch(InterruptedException stopped){throw stopped;}catch(Exception unavailable){priorCurrent=false;}
                }
                if((reviewedFollowup||replayLease!=null)&&!priorCurrent)throw new SecurityException("reviewed_source_revision_revoked");
                final JSONObject retrievalContext=priorCurrent?admittedPrior:previousContext;
                final boolean retrievalUsesSavedContext=!priorCurrent&&retain;
                ControlAssistantMemory.ProjectSearch retrieved=null;
                boolean semanticHints=false;
                String mixedHint=null;
                if(mixedLookupCandidate){
                    try{mixedHint=ControlCognitionRuntime.get(app).verifiedMixedRetrievalQuery(project,target.id,admittedPrompt,
                        "auto",retrievalContext,retrievalUsesSavedContext,request::isCancelled);}
                    catch(InterruptedException stopped){throw stopped;}
                    catch(Exception unavailable){/* Explicit selection remains usable. */}
                }
                String historicalRetrievalHint=mixedHint==null?"":mixedHint;
                if(automaticLookup||mixedHint!=null){
                    try{
                        retrieved=ControlAssistantMemory.projectSourceEvidence(app,project,admittedPrompt,request);
                        // If lexical retrieval found no document hit in a
                        // project that has source passages, ask the actual
                        // acquired native model for exact semantic terms.
                        // Preserve the original user question for reasoning.
                        if(!reviewedFollowup&&retrieved.passages().isEmpty()&&"all project passages".equals(retrieved.coverage())){
                            String hint=mixedHint!=null?mixedHint:ControlCognitionRuntime.get(app).projectRetrievalQuery(project,target.id,admittedPrompt,
                                "auto",retrievalContext,retrievalUsesSavedContext,request::isCancelled);
                            if(!hint.isBlank()){
                                historicalRetrievalHint=hint;
                                ControlAssistantMemory.ProjectSearch interpreted=ControlAssistantMemory.projectSourceEvidence(app,project,hint,request);
                                if(!interpreted.passages().isEmpty()){retrieved=interpreted;semanticHints=true;}
                                else if(!"all project passages".equals(interpreted.coverage()))retrieved=interpreted;
                            }
                        }
                    }catch(InterruptedException stopped){throw stopped;}
                    catch(Exception unavailable){if(retrieved==null||retrieved.passages().isEmpty())retrieved=new ControlAssistantMemory.ProjectSearch("","unavailable",java.util.List.of());}
                }
                ControlAssistantMemory.ElysiumHandoffSearch retainedElysium=null;
                if(hasSelectedElysiumRetention&&ControlAssistantPreferences.reuseHistory(app)){
                    try{retainedElysium=ControlAssistantMemory.retainedElysiumHistory(app,project,target.id,request::isCancelled);}
                    catch(InterruptedException stopped){throw stopped;}catch(Exception unavailable){retainedElysium=new ControlAssistantMemory.ElysiumHandoffSearch(java.util.List.of(),true);}
                }
                ControlAssistantMemory.ExplicitMemorySearch savedOwnerMemory=null;
                if(automaticLookup){
                    try{savedOwnerMemory=ControlAssistantMemory.explicitMemoryEvidence(app,project,admittedPrompt+(historicalRetrievalHint.isBlank()?"":" "+historicalRetrievalHint),request);}
                    catch(InterruptedException stopped){throw stopped;}catch(Exception unavailable){savedOwnerMemory=new ControlAssistantMemory.ExplicitMemorySearch(java.util.List.of(),true);}
                }
                ControlAssistantMemory.HistoricalOwnerSearch historicalOwner=null;
                if(automaticLookup){
                    try{historicalOwner=ControlAssistantMemory.historicalOwnerEvidence(app,project,target.id,admittedPrompt+(historicalRetrievalHint.isBlank()?"":" "+historicalRetrievalHint),request,forkAncestors);}
                    catch(InterruptedException stopped){throw stopped;}catch(Exception unavailable){historicalOwner=new ControlAssistantMemory.HistoricalOwnerSearch(java.util.List.of(),true);}
                }
                boolean incompleteForkPrefix=false;
                if(recallForkPrefix){
                    try{
                        ControlAssistantMemory.HistoricalOwnerSearch earlier=ControlAssistantMemory.retainedForkOwnerEvidence(app,project,target.id,fork,request);
                        incompleteForkPrefix=earlier.partial();
                        // Automatic cross-conversation retrieval excluded
                        // every abandoned fork ancestor above. Explicit
                        // prefix evidence is the original, exact exception.
                        java.util.ArrayList<ControlAssistantMemory.HistoricalOwnerPassage> joined=new java.util.ArrayList<>(earlier.passages());
                        if(historicalOwner!=null)joined.addAll(historicalOwner.passages());
                        historicalOwner=new ControlAssistantMemory.HistoricalOwnerSearch(joined,earlier.partial()||historicalOwner!=null&&historicalOwner.partial());
                    }catch(InterruptedException stopped){throw stopped;}
                    catch(Exception unavailable){incompleteForkPrefix=true;/* Do not reopen an abandoned parent tail or manufacture a prefix. */}
                }
                final boolean forkPrefixIncomplete=incompleteForkPrefix;
                ControlCognitionRuntime.AutomaticWorkRecall workRecall=null;
                if(automaticLookup){
                    try{workRecall=ControlCognitionRuntime.get(app).automaticWorkRecall(project,target.id,admittedPrompt,
                        "auto",retrievalContext,retrievalUsesSavedContext,request::isCancelled);}
                    catch(InterruptedException stopped){throw stopped;}
                    catch(Exception unavailable){workRecall=new ControlCognitionRuntime.AutomaticWorkRecall(java.util.List.of(),true);}
                }
                ControlCognitionRuntime.ContextRepresentationRecall representationRecall=null;
                // Archived pure native competencies matter when there is a
                // current original source to interpret, including an explicit
                // document/visual selection which disables ordinary automatic
                // document retrieval. No unrelated original bodies are opened.
                if(automaticRetrieval&&!BrowserResearchText.PROJECT.equals(project)&&(reviewedTurn||!source.sourceId.isEmpty()||retrieved!=null&&!retrieved.passages().isEmpty())){
                    try{representationRecall=ControlCognitionRuntime.get(app).contextRepresentationRecall(project,target.id,admittedPrompt,request::isCancelled);}
                    catch(InterruptedException stopped){throw stopped;}catch(Exception unavailable){representationRecall=new ControlCognitionRuntime.ContextRepresentationRecall(java.util.List.of(),true);}
                }
                final ControlCognitionRuntime.ContextRepresentationRecall archivedRepresentations=representationRecall;
                final boolean hasArchivedRepresentations=archivedRepresentations!=null&&!archivedRepresentations.archives().isEmpty();
                ControlConnectionEvidence.Lease sampledConnection=null;
                if(automaticLookup&&(priorValidation==null||!priorValidation.connectionObservation())){
                    try{
                        if(ControlCognitionRuntime.get(app).admitsReadOnlyConnectionReference(project,target.id,admittedPrompt,
                            "auto",previousContext,retain,request::isCancelled))
                            sampledConnection=ControlConnectionEvidence.observe(project,target.id,()->TransportConnectivity.report(app),System.currentTimeMillis());
                    }
                    catch(InterruptedException stopped){throw stopped;}
                    catch(Exception unavailable){/* No fabricated evidence when local observation fails. */}
                }
                final ControlConnectionEvidence.Lease connection=sampledConnection;
                final JSONObject connectionSnapshot=connection==null?null:connection.snapshot();
                final ControlCognitionRuntime.AutomaticWorkRecall automaticWork=workRecall;
                final boolean hasAutomaticWork=automaticWork!=null&&(!automaticWork.sources().isEmpty()||!automaticWork.statuses().isEmpty()||!automaticWork.ordinaryComparisons().isEmpty());
                final java.util.concurrent.atomic.AtomicBoolean incompleteWorkRecall=new java.util.concurrent.atomic.AtomicBoolean(automaticWork!=null&&automaticWork.partial());
                final boolean usedSemanticHints=semanticHints;
                final ControlAssistantMemory.ProjectSearch automaticSources=retrieved;
                final boolean hasAutomaticSources=automaticSources!=null&&!automaticSources.passages().isEmpty();
                final ControlAssistantMemory.ExplicitMemorySearch originalSavedMemory=savedOwnerMemory;
                final boolean hasExplicitMemory=originalSavedMemory!=null&&!originalSavedMemory.passages().isEmpty();
                final ControlAssistantMemory.HistoricalOwnerSearch historicalOriginalOwner=historicalOwner;
                final boolean hasHistoricalOwner=historicalOriginalOwner!=null&&!historicalOriginalOwner.passages().isEmpty();
                final ControlAssistantMemory.ElysiumHandoffSearch handoff=retainedElysium;
                final boolean hasRetainedElysium=handoff!=null&&!handoff.passages().isEmpty();
                final String searchCoverage=automaticSources==null?"":automaticSources.coverage();
                final boolean incompleteRetrieval=java.util.Set.of("bounded/partial","incomplete/damaged","unavailable").contains(searchCoverage)||(originalSavedMemory!=null&&originalSavedMemory.partial())||(historicalOriginalOwner!=null&&historicalOriginalOwner.partial())||(handoff!=null&&handoff.partial());
                reviewedPath=reviewedTurn||hasAutomaticSources||hasAutomaticWork||hasArchivedRepresentations||hasHistoricalOwner||hasExplicitMemory||hasRetainedElysium||connection!=null;
                if(reviewedPath){
                    ControlReviewedEvidence evidence=new ControlReviewedEvidence(app);
                    ControlCognitionRuntime runtime=ControlCognitionRuntime.get(app);
                    if(priorCurrent)evidence.inherit(admittedValidation);
                    // A browser capture is the specialist source representation.
                    // If the same original is also in the project selection,
                    // its exact root is counted once, not as corroboration.
                    evidence.captures(captures);
                    if(!source.sourceId.isEmpty()){
                        if(!project.equals(source.sourceProject))throw new SecurityException("selected_document_scope");
                        evidence.document(project,source.sourceId,source.sourceName);
                    }
                    evidence.documents(project,target.id,reviewedSources,request::isCancelled);
                    final java.util.List<ControlAssistantMemory.ProjectPassage> initialPassages=hasAutomaticSources?
                        evidence.projectPassages(project,automaticSources,request::isCancelled):java.util.List.of();
                    if(hasExplicitMemory)evidence.explicitMemoryPassages(project,originalSavedMemory,request::isCancelled);
                    if(hasHistoricalOwner)evidence.historicalOwnerPassages(project,historicalOriginalOwner,request::isCancelled);
                    if(hasRetainedElysium)evidence.retainedElysiumPassages(project,target.id,handoff,request::isCancelled);
                    final boolean initialSpecialistImageOnly=imageOnly&&initialPassages.isEmpty()&&!hasHistoricalOwner&&!hasExplicitMemory;
                    final ControlCognitionRuntime.AutomaticWorkRecall admittedAutomaticWork=hasAutomaticWork?evidence.automaticWork(project,target.id,automaticWork,request::isCancelled):new ControlCognitionRuntime.AutomaticWorkRecall(java.util.List.of(),false);
                    if(admittedAutomaticWork.partial())incompleteWorkRecall.set(true);
                    if(hasArchivedRepresentations&&evidence.automaticContextRepresentations(project,target.id,archivedRepresentations,request::isCancelled))incompleteWorkRecall.set(true);
                    if(connection!=null)evidence.automaticConnection(project,target.id,connection);
                    if(reviewedFollowup&&priorCurrent)evidence.reopenConditionalWitnesses(admittedPrior,request::isCancelled);
                    ControlImageMeasurements.Result measurement=null;
                    if(multipleImages!=null){
                        java.util.ArrayList<String> summaries=new java.util.ArrayList<>(),pins=new java.util.ArrayList<>(),unresolved=new java.util.ArrayList<>();java.util.ArrayList<JSONObject> inSessionVisualMemory=new java.util.ArrayList<>();java.util.ArrayList<android.net.Uri> admittedImageUris=new java.util.ArrayList<>();
                        for(int i=0;i<multipleImages.size();i++){if(request.isCancelled())throw new InterruptedException("selected_visual_comparison_cancelled");android.net.Uri uri=multipleImages.get(i);String selectedName="source "+(i+1);
                            if(app.checkUriPermission(uri,android.os.Process.myPid(),android.os.Process.myUid(),android.content.Intent.FLAG_GRANT_READ_URI_PERMISSION)!=android.content.pm.PackageManager.PERMISSION_GRANTED){unresolved.add(selectedName+": original read grant revoked");continue;}
                            ControlReviewedEvidence attachment=new ControlReviewedEvidence(app);java.util.ArrayList<JSONObject> producedVisualMemory=new java.util.ArrayList<>();
                            for(android.net.Uri prior:admittedImageUris)if(app.checkUriPermission(prior,android.os.Process.myPid(),android.os.Process.myUid(),android.content.Intent.FLAG_GRANT_READ_URI_PERMISSION)!=android.content.pm.PackageManager.PERMISSION_GRANTED)throw new SecurityException("selected_comparison_previous_source_grant_revoked");
                            try{String mime=app.getContentResolver().getType(uri),kind,identity;
                                if(mime!=null&&mime.startsWith("image/")){kind="image";ControlImageMeasurements.Result observed=collectReviewedImage(app,uri,admittedPrompt,request,attachment,evidence,inSessionVisualMemory,producedVisualMemory);if(observed==null){unresolved.add(selectedName+": identical decoded source already present");continue;}identity=attachment.sources().getJSONObject(0).getString("sourceRoot");}
                                else if(mime!=null&&mime.startsWith("video/")){kind="recording";JSONObject result=ControlVideoRecordingEvidence.analyze(app,uri,admittedPrompt,request::isCancelled);identity=result.getString("originalEncodedFileSha256");attachment.recording(result);}
                                else if("application/pdf".equals(mime)){kind="pdf";var result=ControlPdfVisualSourceEvidence.inspect(app,uri,admittedPrompt,request::isCancelled);identity=result.originalDocumentSha256();attachment.visualDocument(result,uri);}
                                else if(ControlOfficeSourceProjection.ordinaryDocumentSupports(mime)){kind=ControlOfficeSourceProjection.XLSX.equals(mime)?"xlsx":ControlOfficeSourceProjection.DOCX.equals(mime)?"docx":"pptx";var result=ControlOfficeVisualSourceEvidence.inspect(app,uri,admittedPrompt,request::isCancelled);identity=result.originalSha256();attachment.visualOfficeDocument(result,uri);}
                                else{unresolved.add(selectedName+": unsupported original source type");continue;}
                                if(app.checkUriPermission(uri,android.os.Process.myPid(),android.os.Process.myUid(),android.content.Intent.FLAG_GRANT_READ_URI_PERMISSION)!=android.content.pm.PackageManager.PERMISSION_GRANTED){unresolved.add(selectedName+": original read grant changed before source admission");continue;}
                                if(evidence.mergeIndependentVisualAttachment(attachment,kind,identity,uri)){summaries.add("Original selected "+kind+" source "+(i+1)+": "+attachment.imageSummary());pins.add("Source "+(i+1)+" ("+kind+"): "+attachment.imageEvidence());admittedImageUris.add(uri);inSessionVisualMemory.addAll(producedVisualMemory);}
                                else unresolved.add(selectedName+": duplicate, unresolved or aggregate evidence resource limit");
                            }catch(InterruptedException stopped){throw stopped;}catch(Exception|OutOfMemoryError unavailable){unresolved.add(selectedName+": actual source inspection unavailable");}
                        }
                        if(summaries.isEmpty())throw new IllegalStateException("selected_visual_comparison_no_original_sources");
                        for(android.net.Uri prior:admittedImageUris)if(app.checkUriPermission(prior,android.os.Process.myPid(),android.os.Process.myUid(),android.content.Intent.FLAG_GRANT_READ_URI_PERMISSION)!=android.content.pm.PackageManager.PERMISSION_GRANTED)throw new SecurityException("selected_comparison_source_grant_revoked");
                        inSessionVisualMemory.clear();
                        evidence.selectedImageComparisonSummary(multipleImages.size(),summaries,pins,unresolved);
                    }else if(image!=null&&visualPdf){
                        if(ControlOfficeSourceProjection.ordinaryDocumentSupports(app.getContentResolver().getType(image)))evidence.visualOfficeDocument(ControlOfficeVisualSourceEvidence.inspect(app,image,admittedPrompt,request::isCancelled),image);
                        else evidence.visualDocument(ControlPdfVisualSourceEvidence.inspect(app,image,admittedPrompt,request::isCancelled),image);
                    }else if(image!=null&&recording){
                        JSONObject temporal=ControlVideoRecordingEvidence.analyze(app,image,admittedPrompt,request::isCancelled);
                        evidence.recording(temporal);evidence.retainVisualGrant(image);
                    }else if(image!=null){
                        measurement=collectReviewedImage(app,image,admittedPrompt,request,evidence,null,null,null);
                        // Camera captures are intentionally retired after the selected turn; their
                        // existing frozen volatile observation is not a reopenable picker grant.
                        if(!ControlCameraCaptureProvider.sealedReady(app,image))evidence.retainVisualGrant(image);
                    }
                    evidence.requireCurrent();
                    evidence.validation().verifyOriginalDocuments(request::isCancelled);
                    JSONObject computation=new JSONObject().put("operation",ControlNativeCognition.OPERATION)
                        .put("text",admittedPrompt.strip()).put("objectiveId",invocation)
                        .put("language","auto")
                        .put("project",project).put("conversation_id",target.id).put("requestId",invocation);
                    if(!responseLocale.isEmpty())computation.put("nativeSpeechExpressionRequested",true).put("speechSourceLanguageHint",responseLocale.split("[-_]")[0]);
                    if(acoustic!=null)acoustic.bind(computation,false);
                    long reviewedBegan=android.os.SystemClock.elapsedRealtime();
                    JSONObject result;
                    final ControlReviewedEvidence previewEvidence=evidence;
                    try{result=runtime.converseReviewedEvidence(computation,priorCurrent?admittedPrior:previousContext,
                        evidence.sources(),evidence::current,retain,request::isCancelled,evidence.model(),preview->main.post(()->{
                            if(activeRequest!=request||request.isCancelled()||conversation!=target||!project.equals(target.project)||target.revision!=generation||!target.running())return;
                            if(!previewEvidence.current()){response.nativeProvisionalText="";changed();return;}
                            if(!preview.equals(response.nativeProvisionalText)){response.nativeProvisionalText=preview;changed();}
                        }));}
                    catch(Exception unavailable){
                        // Preserve the established local measurement, even when
                        // the general reasoning engine cannot admit this turn.
                        if(!initialSpecialistImageOnly||(measurement==null&&evidence.imageSummary().isBlank())||request.isCancelled())throw unavailable;
                        result=null;
                    }
                    java.util.ArrayList<ControlAssistantMemory.ProjectPassage> combinedPassages=new java.util.ArrayList<>(initialPassages);
                    String gapQuery=ControlCognitivePresentation.nativeLocalEvidenceGapQuery(result);
                    boolean expandedLocal=false;String gapCoverage="not attempted";
                    // Search existing permitted project originals on the
                    // native result's actual unresolved reading, including
                    // contextual aliases, instead of guessing from a pronoun.
                    if(gapQuery!=null&&automaticRetrieval&&!BrowserResearchText.PROJECT.equals(project)&&
                        (automaticLookup||mixedLookupCandidate||reviewedFollowup&&priorCurrent)&&
                        (reviewedSources==null||reviewedSources.work.isEmpty())&&
                        !(initialSpecialistImageOnly&&measurement!=null&&measurement.complete())&&!request.isCancelled()){
                        try{
                            ControlAssistantMemory.ProjectSearch local=ControlAssistantMemory.projectSourceEvidence(app,project,gapQuery,request);
                            gapCoverage=local.coverage();
                            ControlReviewedEvidence expansion=evidence.forkForReadOnlyExpansion();
                            java.util.List<ControlAssistantMemory.ProjectPassage> added=expansion.projectPassages(project,local,request::isCancelled);
                            if(!added.isEmpty()){
                                expansion.requireCurrent();
                                JSONObject replay=runtime.converseReviewedEvidence(computation,priorCurrent?admittedPrior:previousContext,
                                    expansion.sources(),expansion::current,retain,request::isCancelled,expansion.model());
                                expansion.requireCurrent();
                                if(replay!=null&&!request.isCancelled()){
                                    result=replay;evidence=expansion;combinedPassages.addAll(added);expandedLocal=true;
                                }
                            }
                        }catch(InterruptedException stopped){throw stopped;}
                        catch(Exception unavailable){gapCoverage="unavailable";/* Preserve original exact result; no source or success fabricated. */}
                    }
                    evidence.validation().verifyOriginalDocuments(request::isCancelled);
                    final java.util.List<ControlAssistantMemory.ProjectPassage> admittedPassages=java.util.List.copyOf(combinedPassages);
                    final boolean localGapExpanded=expandedLocal;
                    final String localGapCoverage=gapCoverage;
                    final boolean specialistImageOnly=imageOnly&&admittedPassages.isEmpty();
                    final boolean nativeReturned=result!=null;
                    final String measurementState=measurement==null?"unresolved":measurement.complete()?"completed":"unresolved";
                    if(result==null)result=new JSONObject();
                    ControlCognitivePresentation.Reply reply=ControlCognitiveResult.reply(ControlNativeCognition.OPERATION,result);
                    final JSONObject nativeVisual=AssistantNativeVisual.fromResult(result,admittedPrompt);
                    final String nativeSpeechText=result.optString("answer","");
                    final JSONObject originalOwnerCorrectionLanguage=result.optJSONObject("actualOriginalOwnerCorrectionLanguageObservation");final JSONObject originalOwnerSourceIdentity=result.optJSONObject("actualOriginalOwnerSourceIdentity");
                    final String nativeSpeechLanguage=AssistantNativeSpeech.language(result,nativeSpeechText);
                    final String nativeSpeechExpression=AssistantNativeSpeech.expression(result,NativeReadbackText.prose(nativeSpeechText));
                    final JSONObject wholeProject=ControlCognitivePresentation.wholeProjectProposal(result,admittedPrompt);
                final JSONObject nativePublication=AssistantNativePublication.fromResult(result,admittedPrompt);
                    final String nativeSearch=ControlCognitivePresentation.nativeResearchQuery(result);
                    final String nativeQuestionSha=ControlCognitivePresentation.nativeResearchQuestionSha256(result);
                    final boolean referenceOnly=evidence.validation().automatic();
                    final JSONObject nativeAction=referenceOnly?null:ControlCognitivePresentation.reviewedOwnerAction(result);
                    final String actionDigest=nativeAction==null?"":ControlCognitiveTasks.requestSha256(nativeAction);
                    final JSONObject localWorkGoal=referenceOnly?null:ControlCognitivePresentation.nativeLocalWorkGoal(result);
                    final JSONObject localWorkPlan=localWorkGoal==null?null:localWorkGoal.optJSONObject("plan");
                    final boolean needsAcquisition=!referenceOnly&&(localWorkPlan!=null||ControlCognitivePresentation.nativeMechanismAcquisitionGoal(result)!=null);
                    String summary=ControlReviewedEvidence.summary(result,2000);
                    String measured=evidence.imageSummary(),frameEvidence=evidence.imageEvidence();
                    final boolean nativeSuspended="suspended".equals(result.opt("state"));
                    JSONObject nextContext=nativeSuspended?null:result.optJSONObject("context");
                    ControlReviewedEvidence.Validation validation=evidence.validation();
                    final String plannedSnapshot=localWorkGoal==null?"":localWorkGoal.optString("snapshotDigest","");
                    final java.util.List<AssistantProjectSelection.RepositoryRef> acquisitionRepositories=validation.repositoryChoices().stream()
                        .filter(repository->plannedSnapshot.isEmpty()||plannedSnapshot.equals(repository.snapshotDigest())).collect(java.util.stream.Collectors.toList());
                    JSONObject retainedCandidate=null;
                    if(retain&&nativeReturned&&!request.isCancelled()&&nextContext!=null&&!nativeSuspended&&validation.current()){
                        try{retainedCandidate=ControlReviewedContinuation.create(project,target.id,response.id,nextContext,validation.durableContinuationPins(),result);}
                        catch(Exception invalid){retainedCandidate=null;}
                    }
                    final JSONObject savedCandidate=retainedCandidate;
                    final JSONObject exactObservedResult=!referenceOnly&&ControlCognitivePresentation.verifiedObservedSelectedGoal(result)?result:null;
                    final long reviewedElapsed=android.os.SystemClock.elapsedRealtime()-reviewedBegan;
                    main.post(()->{
                        if(activeRequest!=request)return;activeRequest=null;activeNativeInvocation="";response.nativeProvisionalText="";
                        if(conversation!=target||!project.equals(target.project))return;
                        response.reviewedEvidence=true;response.nativeTaskId="";
                        boolean stopped=request.isCancelled(),current=validation.current();
                        if(!current){clearReviewedContext(target);target.update(generation,"A reviewed source changed. No source-grounded result was retained.","unresolved");status="Reviewed source unavailable";save(app);changed();return;}
                        ControlCognitivePresentation.Reply shown=reply.forDelivery(stopped);
                        String sourceDetails="",deliveryWarning="";
                        if(!stopped){
                            if(!summary.isEmpty()){
                                sourceDetails=summary;
                                int firstLine=summary.indexOf('\n');
                                deliveryWarning=(firstLine<0?summary:summary.substring(0,firstLine))+
                                    "\nExternal source truth and general image understanding are not independently established.";
                            }
                            if(!admittedPassages.isEmpty()){
                                sourceDetails+="\n\nProject memory: "+admittedPassages.size()+" relevant original passage(s) retrieved"+
                                    (searchCoverage.isEmpty()?"":"; initial search: "+searchCoverage)+
                                    (localGapExpanded?"; native evidence-gap search: "+localGapCoverage:"")+
                                    (usedSemanticHints?" (native semantic query hints, exact lexical selection; not complete understanding).":" (lexical selection, not complete understanding).");
                                for(ControlAssistantMemory.ProjectPassage part:admittedPassages)
                                    sourceDetails+="\n• "+part.name()+" · UTF-16 ["+part.start()+","+part.end()+") · "+part.digest().substring(0,12);
                            }
                            if(hasExplicitMemory){
                                sourceDetails+="\n\nOwner-saved local memory: "+originalSavedMemory.passages().size()+" exact retained passage(s), not current authorization or independently established facts.";
                                for(var part:originalSavedMemory.passages())sourceDetails+="\n• Memory "+part.identity()+" · UTF-16 ["+part.start()+","+part.end()+") · "+part.sourceDigest().substring(0,12);
                            }
                            if(incompleteRetrieval)deliveryWarning+="\nProject memory retrieval was incomplete this turn.";
                            if(forkPrefixIncomplete)deliveryWarning+="\nSome original pre-edit owner context could not be admitted. The earlier conversation is preserved; its abandoned later turns are excluded from automatic history recall.";
                            if(java.util.Set.of("bounded/partial","incomplete/damaged","unavailable").contains(localGapCoverage))
                                deliveryWarning+="\nAdditional local evidence retrieval was incomplete this turn.";
                            if(!admittedAutomaticWork.sources().isEmpty()){
                                sourceDetails+="\n\nRelevant settled Work references:";
                                for(ControlCognitionRuntime.AutomaticWorkSource workSource:admittedAutomaticWork.sources()){
                                    String label=workSource.name().replaceAll("\\R"," ").replace("```","\\u0060\\u0060\\u0060");
                                    if(label.codePointCount(0,label.length())>160)label=label.substring(0,label.offsetByCodePoints(0,160))+"…";
                                    String root=workSource.admission().evidence().optString("sourceRoot");
                                    String alias=root.matches("reviewed-work:[0-9a-f]{64}")?" (work-"+root.substring("reviewed-work:".length(),"reviewed-work:".length()+12)+")":"";
                                    sourceDetails+="\n• "+label+alias;
                                }
                            }
                            if(!admittedAutomaticWork.statuses().isEmpty()){
                                sourceDetails+="\n\nWork state observed at the indicated time:";
                                for(ControlWorkEvidence.StatusAdmission observed:admittedAutomaticWork.statuses()){
                                    JSONObject item=observed.lease().snapshot();
                                    String label=item.optString("objective","Native Work").replaceAll("\\R"," ").replace("```","\\u0060\\u0060\\u0060");
                                    if(label.codePointCount(0,label.length())>160)label=label.substring(0,label.offsetByCodePoints(0,160))+"…";
                                    String state=item.optString("state"),root=observed.evidence().optString("sourceRoot");
                                    String alias=root.matches("reviewed-work-status:[0-9a-f]{64}")?" (status-"+root.substring("reviewed-work-status:".length(),"reviewed-work-status:".length()+12)+")":"";
                                    boolean stillCurrent=observed.lease().stateCurrent();
                                    sourceDetails+="\n• "+label+" — "+state+alias+" · observed "+java.time.Instant.ofEpochMilli(item.optLong("observedAt")).toString()+
                                        (stillCurrent?"":" (state changed after observation)");
                                    if(!stillCurrent&&!deliveryWarning.contains("Work state changed after observation."))deliveryWarning+="\nWork state changed after observation.";
                                }
                            }
                            if(connection!=null){
                                JSONObject snapshot=connectionSnapshot,state=snapshot.optJSONObject("state");
                                boolean stillCurrent=connection.stateCurrent();
                                sourceDetails+="\n\nLocal connection observation · "+java.time.Instant.ofEpochMilli(snapshot.optLong("observedAt"))+
                                    "\nLocal phone agent: "+state.optString("local_agent_ready","unknown")+
                                    " · Authenticated gateway: "+state.optString("authenticated_gateway_connected","unknown")+
                                    " · Windows worker: not measured."+(stillCurrent?"":" (state changed after observation)");
                                if(!stillCurrent)deliveryWarning+="\nConnection state changed after observation.";
                            }
                            if(incompleteWorkRecall.get())deliveryWarning+="\nWork recall was incomplete this turn.";
                            if(!measured.isEmpty())sourceDetails+="\n\nSource-grounded visual observations and conditional interpretations:\n"+measured;
                        }
                        // Preserve the exact presentable native response. Host
                        // receipt details are visible separately and never
                        // become conversational wording or speech identity.
                        ControlReviewedDeliverySurface.Delivery projection=ControlReviewedDeliverySurface.project(shown,stopped,
                            specialistImageOnly&&"completed".equals(measurementState),measured,sourceDetails,deliveryWarning);
                        String answer=projection.text(),deliveryState=projection.state();
                        boolean delivered=target.update(generation,answer,deliveryState);
                        if(delivered&&!stopped&&!"cancelled".equals(deliveryState)){
                            response.nativeReviewedEvidenceNote=projection.sourceDetails();
                            response.nativeDeliveryWarning=projection.warning();
                            if(retain){if(originalOwnerSourceIdentity!=null)target.associateOriginalOwnerSourceIdentity(response,originalOwnerSourceIdentity);if(originalOwnerCorrectionLanguage!=null)target.associateOriginalOwnerCorrectionLanguage(response,originalOwnerCorrectionLanguage);}
                            if(!projection.directMeasurement())response.associateNativeOutcome(shown,answer);
                            if(shown.exactActionProposal()&&!actionDigest.isEmpty())response.nativeActionProposalDigest=actionDigest;
                            response.nativeVisual=nativeVisual;response.nativePublication=AssistantNativePublication.bindToMessage(nativePublication,response);response.nativeWholeProjectProposal=wholeProject;
                            boolean exactSpeech=projection.exactNativeSpeech(shown,nativeSpeechText);
                            response.nativeResponseLanguage=exactSpeech?nativeSpeechLanguage:"";response.nativeSpeechExpression=exactSpeech&&nativeSpeechExpression!=null?nativeSpeechExpression:"";
                            if(!frameEvidence.isEmpty())response.visualEvidence=frameEvidence;
                            if(!nativeSuspended&&!"suspended".equals(deliveryState)&&nextContext!=null&&nextContext.optJSONObject("knowledge")!=null&&nextContext.optJSONObject("selfModel")!=null){
                                reviewedCognition=nextContext;reviewedValidation=validation.historicalView();reviewedScope=scope;
                                target.savedReviewedContinuation=retain?savedCandidate:null;
                                response.reviewedResearchQuery=nativeSearch==null?"":nativeSearch;
                                response.reviewedResearchQuestionSha256=nativeQuestionSha;
                                reviewedResearchMessageId=response.reviewedResearchQuery.isEmpty()?"":response.id;
                                if(!response.visual&&!actionDigest.isEmpty()&&shown.exactActionProposal())
                                    reviewedAction=new ReviewedActionLease(project,target.id,response.id,target.revision,actionDigest,validation,nextContext);
                                if(localWorkGoal!=null)response.reviewedLocalWorkRoot=localWorkGoal.optString("originalGoalSource",localWorkGoal.optString("sourceRoot",""));
                                if(needsAcquisition&&!acquisitionRepositories.isEmpty()&&"unresolved".equals(deliveryState))
                                    reviewedAcquisition=new ReviewedAcquisitionLease(project,target.id,response.id,target.revision,acquisitionRepositories,validation,nextContext,localWorkPlan);
                            }else{
                                // Retire the latest turn's possible action or
                                // research offer. On suspension the earlier
                                // current context/validation and exact saved
                                // anchor remain untouched (they are rechecked
                                // on the next original turn, never replayed).
                                reviewedResearchMessageId="";
                            }
                        }
                        status=stopped?"Stopped":projection.directMeasurement()?"Image measured locally":shown.settledLabel("Reviewed sources reasoned jointly","Reviewed evidence · objective incomplete");
                        save(app);changed();
                        if(delivered&&!stopped&&retain&&savedCandidate!=null&&exactObservedResult!=null&&persistenceIssue.isEmpty()&&
                            ControlAssistantPreferences.saveHistory(app)&&"completed".equals(deliveryState)){
                            try{work.execute(()->{
                                if(!ControlAssistantPreferences.saveHistory(app))return;
                                try{runtime.recordReviewedSelectedGoalExperience(project,target.id,response.id,exactObservedResult,savedCandidate,reviewedElapsed);}
                                catch(Exception unavailable){/* No appraisal is fabricated when original evidence is withdrawn. */}
                            });}catch(java.util.concurrent.RejectedExecutionException unavailable){/* The history result remains intact. */}
                        }
                    });
                    return;
                }
                String exact=admittedPrompt.strip();
                if(captures!=null){
                    String comparison;
                    try{
                        comparison=captures.compare(id->ControlAssistantMemory.readProjectSource(app,project,id),request);
                    }catch(IllegalStateException unavailable){
                        comparison=null;
                    }
                    String report=comparison;
                    main.post(()->{
                        if(activeRequest!=request)return;
                        activeRequest=null;activeNativeInvocation="";
                        if(conversation!=target||target.researchSelection!=captures||!project.equals(target.project))return;
                        boolean stopped=request.isCancelled();
                        String message=stopped?"Comparison stopped.":report==null?
                            "One or more selected captures could not be verified. No comparison was made.":report;
                        // Wording differences alone do not establish factual conflicts.
                        if(!target.update(generation,message,stopped?"cancelled":"unresolved"))return;
                        status=stopped?"Comparison stopped":report==null?"Capture unavailable":"Wording compared · verify claims";
                        save(app);changed();
                    });
                    return;
                }
                if(!source.sourceId.isEmpty()&&followup==null&&(DocumentLookup.requested(exact)||SourceStructureLookup.requested(exact,source.sourceName))){
                    if(!project.equals(source.sourceProject))throw new SecurityException("selected_document_scope");
                    DocumentLookup.Answer answer;
                    String revisionPin="";
                    try{
                        String original=ControlAssistantMemory.readProjectSource(app,project,source.sourceId);
                        revisionPin=DocumentLookup.sourceDigest(original);
                        answer=null;
                        if(SourceStructureLookup.requested(exact,source.sourceName)){
                            try{
                                String language=SourceStructureLookup.language(source.sourceName);
                                JSONObject structure=ControlCognitionRuntime.get(app).analyzeSelectedSource(project,source.sourceId,original,language,invocation,request::isCancelled);
                                answer=SourceStructureLookup.present(original,"selected-source",language,exact,structure);
                            }catch(InterruptedException stopped){throw stopped;}
                            catch(SecurityException revoked){throw revoked;}
                            catch(Exception|LinkageError unavailable){/* Do not invent source analysis. */}
                            if(answer==null)answer=new DocumentLookup.Answer("The native structural analyzer could not verify this selected source.",false);
                        }
                        if(answer==null&&DocumentLookup.nativeQuestion(exact)){
                            try{
                                ControlCognitionRuntime reader=ControlCognitionRuntime.get(app);
                                JSONObject read=reader.answerSelectedDocument(project,source.sourceId,original,exact,invocation,request::isCancelled);
                                answer=DocumentLookup.nativeEvidence(original,source.sourceId,read);
                            }catch(InterruptedException stopped){throw stopped;}
                            catch(SecurityException revoked){throw revoked;}
                            catch(Exception|LinkageError unsupported){/* Exact extractive lookup remains available without asserting meaning. */}
                        }
                        if(answer==null){
                            if(!original.equals(ControlAssistantMemory.readProjectSource(app,project,source.sourceId)))
                                throw new SecurityException("selected_document_revision_revoked");
                            answer=DocumentLookup.read(original,exact,request::isCancelled);
                        }
                    }catch(IllegalArgumentException absent){
                        if(!"source_missing".equals(absent.getMessage()))throw absent;
                        answer=new DocumentLookup.Answer("The selected revision is no longer available.",false);
                    }
                    DocumentLookup.Answer result=answer;String pinnedRevision=revisionPin;
                    main.post(()->{
                        if(activeRequest!=request)return;
                        activeRequest=null;activeNativeInvocation="";
                        if(conversation!=target||!project.equals(target.project))return;
                        boolean stopped=request.isCancelled();boolean current=false;
                        if(!stopped&&!pinnedRevision.isEmpty())try{
                            current=ControlAssistantMemory.projectSourceRevisionCurrent(app,project,source.sourceId,pinnedRevision);
                        }catch(Exception unavailable){}
                        String shown=stopped?"Search stopped.":current?result.text():"The selected revision is no longer available.";
                        if(!target.update(generation,shown,stopped?"cancelled":current&&result.complete()?"completed":"unresolved"))return;
                        status=stopped?"Search stopped":!current?"Source unavailable":result.text().startsWith("Native source structure")?"Native source structure · lexical":
                            result.complete()?"Source match":result.text().startsWith("Native document evidence")?"Native document evidence · conditional":"Source search · review evidence";
                        save(app);changed();
                    });
                    return;
                }
                ControlCognitionRuntime runtime=ControlCognitionRuntime.get(app);runtime.recoverPendingDeletions();
                if(!source.sourceId.isEmpty()){
                    editProject(app,target,generation,source,response,exact,invocation,request,runtime,consumeDraft,followup);
                    return;
                }
                // The composer and voice submit text, including pasted JSON or code.
                // Exact typed native requests have their own explicit entry point.
                JSONObject computation=new JSONObject().put("operation",ControlNativeCognition.OPERATION)
                    .put("text",exact).put("objectiveId",retain?response.nativeTaskId:invocation)
                    .put("language","auto")
                    .put("project",project).put("conversation_id",target.id).put("requestId",invocation);
                if(!responseLocale.isEmpty())computation.put("nativeSpeechExpressionRequested",true).put("speechSourceLanguageHint",responseLocale.split("[-_]")[0]);
                if(acoustic!=null)acoustic.bind(computation,retain);
                // Submission and observation share one call. Once it starts, a thrown
                // exception is not evidence that the objective was never registered.
                retainedCallStarted=retain;
                JSONObject result=retain?runtime.converse(computation,request::isCancelled):
                    runtime.converseTransient(computation,previousContext,request::isCancelled,liveReceipts);
                JSONObject nextContext=retain?null:result.optJSONObject("context");
                ControlCognitivePresentation.Reply reply=ControlCognitiveResult.reply(ControlNativeCognition.OPERATION,result);
                final JSONObject actualAction=ControlCognitivePresentation.exactActionProposal(result);
                final String actualActionDigest=actualAction==null?"":ControlCognitiveTasks.requestSha256(actualAction);
                final JSONObject nativeVisual=AssistantNativeVisual.fromResult(result,exact);
                final String nativeSpeechText=result.optString("answer","");
                    final JSONObject originalOwnerCorrectionLanguage=result.optJSONObject("actualOriginalOwnerCorrectionLanguageObservation");final JSONObject originalOwnerSourceIdentity=result.optJSONObject("actualOriginalOwnerSourceIdentity");
                final String nativeSpeechLanguage=AssistantNativeSpeech.language(result,nativeSpeechText);
                    final String nativeSpeechExpression=AssistantNativeSpeech.expression(result,NativeReadbackText.prose(nativeSpeechText));
                final JSONObject wholeProject=ControlCognitivePresentation.wholeProjectProposal(result,exact);
                final AssistantRetainedGeneratedSource.Digests generatedPins=retain?AssistantRetainedGeneratedSource.digests(result,wholeProject,response.nativeTaskId):null;
                final JSONObject nativePublication=AssistantNativePublication.fromResult(result,exact);
                String antecedents="";
                // An available exact native conversational surface is not
                // a failed attempt at answering merely because independent
                // fulfillment is absent. Do not start a second lexical
                // interpretation or contaminate that response's wording.
                if("unresolved".equals(reply.state())&&!reply.communicative()&&!request.isCancelled()){
                    try{antecedents=ControlConversationAntecedents.possibleReferences(antecedentHistory,exact,"auto",request::isCancelled);}
                    catch(InterruptedException stopped){throw stopped;}catch(OutOfMemoryError|Exception|LinkageError unavailable){/* Preserve original unresolved reply. */}
                }
                final String priorReferenceNote=antecedents;
                request.recordFinishReason("end_of_generation");
                main.post(()->{
                    if(activeRequest!=request)return;activeRequest=null;activeNativeInvocation="";
                    ControlCognitivePresentation.Reply shown=reply.forDelivery(request.isCancelled());
                    boolean delivered=target.update(generation,shown.text(),shown.state());
                    if(delivered&&!request.isCancelled()&&conversation==target&&project.equals(target.project)){
                        response.nativeReferenceHypothesis=priorReferenceNote.strip();
                        response.nativeDeliveryWarning=((incompleteRetrieval?"Project memory retrieval was incomplete this turn.\n":"")+
                            (incompleteWorkRecall.get()?"Work recall was incomplete this turn.\n":"")+
                            (forkPrefixIncomplete?"Some original pre-edit owner context could not be admitted. The earlier conversation is preserved; its abandoned later turns are excluded from automatic history recall.":"")).strip();
                        if(retain){if(originalOwnerSourceIdentity!=null)target.associateOriginalOwnerSourceIdentity(response,originalOwnerSourceIdentity);if(originalOwnerCorrectionLanguage!=null)target.associateOriginalOwnerCorrectionLanguage(response,originalOwnerCorrectionLanguage);}response.associateNativeOutcome(shown,response.text);if(shown.exactActionProposal())response.nativeActionProposalDigest=actualActionDigest;response.nativeVisual=nativeVisual;response.nativePublication=AssistantNativePublication.bindToMessage(nativePublication,response);response.nativeWholeProjectProposal=wholeProject;if(retain)response.retainedGeneratedSource=AssistantRetainedGeneratedSource.bind(target,source,response,generatedPins);response.nativeResponseLanguage=shown.communicative()&&response.text.equals(nativeSpeechText)?nativeSpeechLanguage:"";response.nativeSpeechExpression=shown.communicative()&&response.text.equals(nativeSpeechText)&&nativeSpeechExpression!=null?nativeSpeechExpression:"";}
                    // Stop can win after native return but before this callback. Do not remember
                    // a turn that the owner never received, or discard history on a contextless reply.
                    if(delivered&&conversation==target&&project.equals(target.project)&&scope.equals(transientConversation)
                            &&!"cancelled".equals(shown.state())&&nextContext!=null
                            &&nextContext.optJSONObject("knowledge")!=null&&nextContext.optJSONObject("selfModel")!=null)
                        transientCognition=nextContext;
                    status=shown.settledLabel("Native objective fulfilled",retain?"Response incomplete":"Native response incomplete; history is disabled");
                    save(app);changed();
                });
            }catch(Exception|LinkageError failure){
                final boolean mayHaveTask=retainedCallStarted;
                final boolean unavailable=missingRetainedTurn(failure);
                final boolean terminalFailure=terminalNativeFailure(failure);
                final boolean runtimeMissing=failure instanceof LinkageError||"native_runtime_unavailable".equals(failure.getMessage());
                final boolean usedReviewedPath=reviewedPath;
                final boolean reviewedUnavailable=usedReviewedPath&&(failure instanceof SecurityException||"source_missing".equals(failure.getMessage()));
                final boolean reviewedMemory=usedReviewedPath&&"reviewed_project_source_memory".equals(failure.getMessage());
                main.post(()->{
                    if(activeRequest!=request)return;activeRequest=null;activeNativeInvocation="";
                    boolean stopped=request.isCancelled();
                    boolean recoverable=mayHaveTask&&!unavailable&&!terminalFailure&&!stopped&&ControlAssistantPreferences.saveHistory(app);
                    String state=stopped?"cancelled":recoverable?"interrupted":unavailable?"unresolved":"failed";
                    String notice=stopped?"Reply stopped.":reviewedUnavailable?"A selected source is no longer current. Review the attachments before trying again.":
                        reviewedMemory?"The selected sources exceed current phone memory. Close other work or select a smaller set. No source was silently omitted.":
                        unavailable?"This request is no longer available.":
                        runtimeMissing?"The native runtime could not load.":
                        terminalFailure?"This request ended before a reply was ready.":
                        recoverable?"I couldn’t retrieve the reply. The original request hasn't been sent again.":
                        recording?"I couldn’t finish the selected recording analysis.":image!=null?"I couldn’t interpret the image.":"I couldn’t finish this request.";
                    if(conversation!=target)return;
                    if(usedReviewedPath){response.reviewedEvidence=true;response.nativeTaskId="";}
                    if(!target.update(generation,notice,state))return;
                    if(reviewedUnavailable)clearReviewedContext(target);
                    status=notice;save(app);
                    // Reattach once by exact ID and conversation. This path never
                    // calls submit; an uncommitted or revoked task stays unresolved.
                    if(recoverable&&!runtimeMissing){recoverNativeWork(app);return;}
                    changed();
                });
            }finally{ControlCameraCaptureProvider.discard(app,image);nativeRequests.end(request);}
        });
        return true;
    }
    /** Read one immutable project revision, then send bytes and requirements
     * only to native engineering. Source text never supplies host commands. */
    private void editProject(Context app,AssistantConversation target,long generation,
                             AssistantConversation.Message source,AssistantConversation.Message response,
                             String requirement,String invocation,InferenceGate.Request request,
                             ControlCognitionRuntime runtime,boolean manualSend,PendingSourceEvidence followup)throws Exception{
        String project=source.sourceProject,selectedId=source.sourceId,name=source.sourceName;
        if(!target.project.equals(project))throw new SecurityException("selected_document_scope");
        String original;
        try{original=ControlAssistantMemory.readProjectSource(app,project,selectedId);}
        catch(IllegalArgumentException absent){
            if(!"source_missing".equals(absent.getMessage()))throw absent;
            finishProjectEdit(app,target,generation,response,request,project,selectedId,name,"",
                "The selected revision is no longer available. No edit was made.",false,null);
            return;
        }
        ProjectSourceText base=new ProjectSourceText(name,original.getBytes(java.nio.charset.StandardCharsets.UTF_8));
        String requirements=requirement;
        if(followup!=null){
            if(!base.digest.equals(followup.baseRevision())||!selectedId.equals(followup.sourceId())||
                    !project.equals(followup.project())){
                finishProjectEdit(app,target,generation,response,request,project,selectedId,name,"",
                    "This isn’t the same revision as the earlier edit. No edit was made.",false,null);
                return;
            }
            // The new section is read under the existing native validation
            // grammar. Never move an owner validation example into fitting.
            requirements=followup.requirements()+"\n"+requirement;
        }
        String revision="",report;
        boolean needsValidation=false;
        try{
            JSONObject edit=runtime.executeCancellable(new JSONObject().put("operation","cognition.engineering.edit")
                .put("source",original).put("filename",base.name).put("baseRevision",base.digest)
                .put("requirements",requirements).put("requestId",invocation).put("project",project)
                .put("conversation_id",target.id),request::isCancelled);
            if("edited".equals(edit.opt("state"))&&Boolean.TRUE.equals(edit.opt("objectiveComplete"))){
                ProjectSourceText revised=new ProjectSourceText(base.name,edit.getString("source").getBytes(java.nio.charset.StandardCharsets.UTF_8));
                if(!base.digest.equals(edit.getString("baseRevision"))||!revised.digest.equals(edit.getString("revision")))
                    throw new SecurityException("source_edit_revision_mismatch");
                revision=ControlAssistantMemory.retainEdit(app,project,selectedId,original,revised,request::isCancelled);
                report=savedEditReport(base,revised,edit);
            }else{
                RepairEvidence evidence=validationNeeded(edit,base.digest);
                needsValidation=evidence==RepairEvidence.VALIDATION;
                report=switch(evidence){
                    case VALIDATION->"No revision saved. I need separate check examples inside the range of the fitting examples.";
                    case WIDER_FIT->"No revision saved. Some fitted return paths have no unused inputs in their current range to check. More validation examples alone won’t qualify this edit.";
                    case NONE->"No revision saved. "+(edit.opt("failedRequirement") instanceof Number line?"Line "+line+" · ":"")
                        +edit.optString("detail","The requested edit is unresolved.");
                };
            }
        }catch(InterruptedException stopped){
            if(!request.isCancelled())throw stopped;
            report="Edit stopped. No revision saved.";
        }catch(IllegalArgumentException absent){
            if(!"source_missing".equals(absent.getMessage()))throw absent;
            report="The selected revision is no longer available. No new revision was verified.";
        }
        // A failed manual edit may be corrected against the exact same
        // immutable input. Never search by filename, select a different/latest
        // asset, or restore a deleted source. Do not retain successful sources
        // implicitly: the existing Edit saved revision action selects the
        // committed result by exact ID when the owner wants to keep editing.
        boolean restore=manualSend&&revision.isEmpty()&&sameEditSource(app,project,selectedId,original);
        PendingSourceEvidence next=restore&&needsValidation?
            new PendingSourceEvidence(target,response,project,selectedId,base.digest,requirements):null;
        finishProjectEdit(app,target,generation,response,request,project,selectedId,base.name,revision,report,restore,next);
    }
    private enum RepairEvidence{NONE, VALIDATION, WIDER_FIT}
    private static RepairEvidence validationNeeded(JSONObject edit,String baseRevision){
        JSONObject needed=edit.optJSONObject("repairEvidenceNeeded");
        if(!"unresolved".equals(edit.opt("state"))||!Boolean.FALSE.equals(edit.opt("objectiveComplete"))||
                !Boolean.FALSE.equals(edit.opt("codeExecuted"))||!baseRevision.equals(edit.opt("baseRevision"))||
                needed==null||!"asterion.control.source-repair-evidence-needed/1".equals(needed.opt("schema"))||
                !"validation".equals(needed.opt("phase"))||!"held-out-in-bounds".equals(needed.opt("kind"))||
                !Boolean.FALSE.equals(needed.opt("candidateConstructed"))||!Boolean.FALSE.equals(needed.opt("sourceChanged"))||
                !baseRevision.equals(needed.opt("baseRevision"))||!(needed.opt("fitObservationCount") instanceof Number count)||
                count.longValue()<=0)return RepairEvidence.NONE;
        org.json.JSONArray arms=needed.optJSONArray("returnArms");
        if(arms==null||arms.length()==0)return RepairEvidence.NONE;
        boolean wider=false;
        for(int i=0;i<arms.length();i++){
            JSONObject arm=arms.optJSONObject(i);
            if(arm==null||!(arm.opt("needsWiderFit") instanceof Boolean needsWiderFit))return RepairEvidence.NONE;
            wider|=needsWiderFit;
        }
        return wider?RepairEvidence.WIDER_FIT:RepairEvidence.VALIDATION;
    }
    private static boolean sameEditSource(Context app,String project,String id,String original){
        try{return original.equals(ControlAssistantMemory.readProjectSource(app,project,id));}
        catch(Exception unavailable){return false;}
    }
    private void finishProjectEdit(Context app,AssistantConversation target,long generation,AssistantConversation.Message response,
                                   InferenceGate.Request request,String project,String selectedId,String name,String revision,
                                   String report,boolean restore,PendingSourceEvidence next){
        main.post(()->{
            if(activeRequest!=request)return;activeRequest=null;activeNativeInvocation="";
            if(conversation!=target||!project.equals(target.project)||target.messages.isEmpty()||
                    target.messages.get(target.messages.size()-1)!=response)return;
            boolean saved=!revision.isEmpty(),stopped=request.isCancelled();
            boolean reattach=!saved&&restore&&target.pendingSourceId.isEmpty()&&target.researchSelection==null&&target.pendingReviewedSources==null;
            String detail=report;
            if(saved){
                if(stopped)detail+="\nStop did not prevent the save.";
                detail+="\nChoose Edit saved revision to keep editing this version.";
            }else if(reattach){
                if(next!=null&&!stopped)
                    detail+="\nThe same revision is still attached. Reply with Validation: on the first line and the new examples below. You don’t need to retype the original request.";
                else detail+="\nThe same revision is still attached. You can revise the request or remove the attachment.";
            }
            if(!target.update(generation,detail,saved?"completed":stopped?"cancelled":"unresolved"))return;
            if(saved){
                response.sourceId=revision;response.sourceProject=project;response.sourceName=name;
            }else if(reattach){
                target.selectSource(selectedId,name);
                if(!stopped)pendingSourceEvidence=next;
            }
            status=saved?"Project revision saved":stopped?"Edit stopped":"No new revision verified";
            save(app);changed();
        });
    }
    // Change details are presentation; the immutable revision checks and the
    // storage commit above remain mandatory even when a new native version adds
    // or omits optional display data. Never report a saved edit as failed.
    private static String savedEditReport(ProjectSourceText base,ProjectSourceText revised,JSONObject edit){
        StringBuilder details=new StringBuilder("Saved ").append(base.name).append(" as a new project revision ")
            .append(revised.digest,0,12).append(". The original remains available.");
        org.json.JSONArray changes=edit.optJSONArray("changes");
        if(changes!=null)for(int i=0;i<changes.length();i++){
            JSONObject row=changes.optJSONObject(i);
            if(row==null)continue;
            String name=row.opt("function") instanceof String n?n:"";
            switch(row.optString("change")){
                case "rename":
                    if(row.opt("from") instanceof String from&&row.opt("to") instanceof String to){
                        details.append("\nRenamed ").append(from).append(" to ").append(to);
                        if("selected-module-direct-callable-bindings".equals(row.opt("scope"))&&
                            Boolean.FALSE.equals(row.opt("crossFileReferencesChecked")))
                            details.append(" in this file. Imports and calls in other files were not checked");
                        details.append('.');
                    }
                    break;
                case "replace":
                    if(row.opt("spans") instanceof Number spans)
                        details.append("\nSource replacements: ").append(spans).append('.');
                    break;
                case "skill-reuse":
                    if(!name.isBlank()&&row.opt("skill") instanceof String skill)
                        details.append("\nImplemented ").append(name).append(" using ").append(skill).append('.');
                    break;
                case "expression-repair":
                    if(!name.isBlank())details.append("\nRepaired ").append(name).append('.');
                    break;
                case "python-selection":
                    if(!name.isBlank())details.append("\nImplemented ").append(name).append('.');
                    break;
            }
        }
        return details.append("\nSaved bytes verified. Project code was not executed.").toString();
    }
    private static boolean terminalNativeFailure(Throwable failure){
        String reason=failure.getMessage();
        return failure instanceof IllegalStateException&&reason!=null&&reason.startsWith("native_cognitive_task_failed:");
    }
    private static boolean missingRetainedTurn(Throwable failure){
        String reason=failure.getMessage();
        return (failure instanceof IllegalArgumentException&&"task_not_found".equals(reason))
            ||(failure instanceof SecurityException&&"conversation_task_scope_changed".equals(reason));
    }
    static boolean canRecoverNativeWork(AssistantConversation owner,AssistantConversation.Message response){
        int n=owner.messages.size();
        if(owner.privateWindows()||n<2||owner.messages.get(n-1)!=response||
            !"assistant".equals(response.role)||response.nativeTaskId.isEmpty()||
            !java.util.Set.of("interrupted","suspended").contains(response.state)||response.visual||response.reviewedEvidence||response.captureComparison)return false;
        AssistantConversation.Message original=owner.messages.get(n-2);
        return "user".equals(original.role)&&!original.text.isBlank()&&original.sourceId.isEmpty()&&original.reviewedSources==null;
    }
    void recoverNativeWork(Context context){
        if(busy()||activeRequest!=null||!ControlAssistantPreferences.saveHistory(context)||conversation.privateWindows()||conversation.messages.size()<2)return;
        AssistantConversation owner=conversation;
        AssistantConversation.Message response=owner.messages.get(owner.messages.size()-1),original=owner.messages.get(owner.messages.size()-2);
        if(!canRecoverNativeWork(owner,response))return;
        String exact=original.text.strip(),project=owner.project;
        Context app=context.getApplicationContext();InferenceGate.Request request=new InferenceGate.Request();activeRequest=request;
        String taskId=response.nativeTaskId,previousText=response.text;
        response.state="running";long generation=++owner.revision;status="Reopening retained native work";changed();
        work.execute(()->{try{
            ControlCognitionRuntime runtime=ControlCognitionRuntime.get(app);
            runtime.verifyRetainedConversationRequest(taskId,owner.id,project,exact);
            JSONObject result=runtime.awaitConversation(taskId,owner.id,request::isCancelled);
            if(!taskId.equals(result.opt("taskId")))throw new SecurityException("conversation_task_scope_changed");
            runtime.verifyRetainedConversationRequest(taskId,owner.id,project,exact);
            ControlCognitivePresentation.Reply reply=ControlCognitiveResult.reply(ControlNativeCognition.OPERATION,result);
            JSONObject actualAction=ControlCognitivePresentation.exactActionProposal(result);
            String actionDigest=actualAction==null?"":ControlCognitiveTasks.requestSha256(actualAction);
            final JSONObject nativeVisual=AssistantNativeVisual.fromResult(result,exact);
            final String nativeSpeechText=result.optString("answer","");
                    final JSONObject originalOwnerCorrectionLanguage=result.optJSONObject("actualOriginalOwnerCorrectionLanguageObservation");final JSONObject originalOwnerSourceIdentity=result.optJSONObject("actualOriginalOwnerSourceIdentity");
            final String nativeSpeechLanguage=AssistantNativeSpeech.language(result,nativeSpeechText);
                    final String nativeSpeechExpression=AssistantNativeSpeech.expression(result,NativeReadbackText.prose(nativeSpeechText));
                final JSONObject nativePublication=AssistantNativePublication.fromResult(result,exact);
            final JSONObject wholeProject=ControlCognitivePresentation.wholeProjectProposal(result,exact);
            final AssistantRetainedGeneratedSource.Digests generatedPins=AssistantRetainedGeneratedSource.digests(result,wholeProject,taskId);
            main.post(()->{if(activeRequest!=request)return;activeRequest=null;
                ControlCognitivePresentation.Reply shown=reply.forDelivery(request.isCancelled());
                if(conversation!=owner||!project.equals(owner.project)||!taskId.equals(response.nativeTaskId)||
                    !owner.messages.contains(original)||!exact.equals(original.text.strip())||!owner.update(generation,shown.text(),shown.state()))return;
                if(!request.isCancelled()&&ControlAssistantPreferences.saveHistory(app)){if(originalOwnerSourceIdentity!=null)owner.associateOriginalOwnerSourceIdentity(response,originalOwnerSourceIdentity);if(originalOwnerCorrectionLanguage!=null)owner.associateOriginalOwnerCorrectionLanguage(response,originalOwnerCorrectionLanguage);response.associateNativeOutcome(shown,response.text);if(shown.exactActionProposal())response.nativeActionProposalDigest=actionDigest;response.nativeVisual=nativeVisual;response.nativePublication=AssistantNativePublication.bindToMessage(nativePublication,response);response.nativeWholeProjectProposal=wholeProject;response.retainedGeneratedSource=AssistantRetainedGeneratedSource.bind(owner,original,response,generatedPins);response.nativeResponseLanguage=shown.communicative()&&response.text.equals(nativeSpeechText)?nativeSpeechLanguage:"";response.nativeSpeechExpression=shown.communicative()&&response.text.equals(nativeSpeechText)&&nativeSpeechExpression!=null?nativeSpeechExpression:"";}
                status=shown.settledLabel("Retained native objective fulfilled","Retained work remains unresolved");save(app);changed();});
        }catch(Exception|LinkageError failure){
            boolean unavailable=missingRetainedTurn(failure);
            boolean terminalFailure=terminalNativeFailure(failure);
            boolean runtimeMissing=failure instanceof LinkageError;
            main.post(()->{
                if(activeRequest!=request)return;activeRequest=null;
                boolean stopped=request.isCancelled();
                String state=stopped?"cancelled":unavailable?"unresolved":terminalFailure?"failed":"interrupted";
                String notice=stopped?"Stopped":unavailable?"The saved request can no longer be reopened.":
                    terminalFailure?"The saved request ended before a reply was ready.":
                    runtimeMissing?"The native runtime could not load.":"Couldn’t reconnect to the saved request.";
                // Loss of the saved request or a terminal failure is not a
                // temporary observation error. Preserve the message and any
                // evidence already displayed; do not retry an ended task.
                String text=stopped?"Reply stopped.":unavailable?
                    notice+" Your original message is still here. Send it again to start a new request.":
                    previousText.isBlank()?notice:terminalFailure?previousText+"\n"+notice:previousText;
                if(conversation!=owner||!owner.update(generation,text,state))return;
                status=notice;save(app);changed();
            });
        }});
    }
    private boolean canOperate(AssistantConversation owner,AssistantConversation.Message message){
        int index=owner.messages.indexOf(message);
        return !busy()&&conversation==owner&&index>0&&(owner.messages.get(index-1).sourceId.isEmpty()||
            message.reviewedEvidence&&message.actionRecord!=null)&&message.role.equals("assistant")&&
            (message.state.equals("completed")||message.state.equals("unresolved")&&(message.actionRecord!=null||!message.nativeActionProposalDigest.isEmpty()))&&!message.visual;
    }
    boolean nativeActionProposalCurrent(AssistantConversation.Message message,JSONObject proposal){
        if(message==null||proposal==null)return false;
        if(message.nativeActionProposalDigest.isEmpty())return "completed".equals(message.state)&&message.nativeOutcomePresentation==null;
        try{return ControlCognitiveTasks.requestSha256(proposal).equals(message.nativeActionProposalDigest);}
        catch(Exception invalid){return false;}
    }
    void authorize(Context context,AssistantConversation owner,AssistantConversation.Message message,JSONObject proposal){
        final ReviewedActionLease reviewed=message.reviewedEvidence?reviewedActionLease(owner,message,proposal):null;
        if(busy()||message.actionRecord!=null||!nativeActionProposalCurrent(message,proposal)||(message.reviewedEvidence?reviewed==null:!canOperate(owner,message)))return;
        Context app=context.getApplicationContext();
        AssistantActionRecord initial=new AssistantActionRecord("assistant-"+UUID.randomUUID(),
            proposal.optString("package"),proposal.optString("action"),"submission_pending","outcome_unknown");
        message.actionRecord=initial;
        save(app);
        if(ControlAssistantPreferences.saveHistory(app)&&!persistenceIssue.isEmpty()){
            message.actionRecord=null;status="Action was not submitted: history could not be saved.";changed();return;
        }
        if(reviewed!=null&&reviewedAction==reviewed)reviewedAction=null;
        actionBusy=true;owner.revision++;status="Checking signed capability";changed();
        work.execute(()->{
            AssistantActionRecord observed=initial;
            boolean invoking=false;
            try{
                if(reviewed!=null&&!reviewed.current(app,proposal))throw new SecurityException("reviewed_action_source_revoked");
                AssistantCapabilities.validate(app,proposal);
                if(reviewed!=null&&!reviewed.current(app,proposal))throw new SecurityException("reviewed_action_source_revoked");
                JSONObject request=new JSONObject(proposal.toString()).put("request_id",initial.requestId);
                invoking=true;
                boolean reviewedNexusPreference=reviewed==null&&NexusPreferenceWire.reviewed(initial.appPackage,initial.action);
                JSONObject receipt=reviewedNexusPreference?NexusPreferenceClient.submitReviewedMutation(app,request,NexusPreferenceClient.peerIdentity(app)):AppBridge.invoke(app,request);
                observed=observed.submitted(receipt.optString("status","outcome_unknown"));
                observed=observation(observed,receipt);
                // No second send on this initial review. The exact Nexus
                // outbox independently reconciles on a later wake.
                JSONObject state=AppBridge.operation(app,initial.appPackage,initial.requestId,false);
                observed=observation(observed,state);
            }catch(Exception failure){
                if(!invoking)observed=observed.submitted("not_dispatched");
            }
            finishAction(app,owner,message,observed);
        });
    }
    void recheck(Context context,AssistantConversation owner,AssistantConversation.Message message){
        if(!canOperate(owner,message)||message.actionRecord==null)return;
        Context app=context.getApplicationContext();AssistantActionRecord initial=message.actionRecord;
        actionBusy=true;status="Checking existing operation without replay";changed();
        work.execute(()->{
            AssistantActionRecord observed=initial;
            try{
                JSONObject state=NexusPreferenceWire.reviewed(initial.appPackage,initial.action)?NexusPreferenceClient.recoverReviewedMutation(app,initial.requestId):null;
                if(state==null)state=AppBridge.operation(app,initial.appPackage,initial.requestId,false);
                observed=observation(initial,state);
            }catch(Exception failure){observed=initial;}
            finishAction(app,owner,message,observed);
        });
    }
    void cancelPartner(Context context,AssistantConversation owner,AssistantConversation.Message message,String reviewedId){
        AssistantActionRecord initial=message.actionRecord;
        if(!canOperate(owner,message)||initial==null||!initial.requestId.equals(reviewedId)||
                !initial.canRequestCancellation()||AppBridge.cancellationClaimed(context,reviewedId))return;
        Context app=context.getApplicationContext();
        actionBusy=true;status="Requesting cancellation from the owning app";changed();
        work.execute(()->{
            AssistantActionRecord observed=initial;
            String notice="Cancellation was not confirmed. Check the existing receipt.";
            try{
                JSONObject receipt=AppBridge.operation(app,initial.appPackage,reviewedId,true);
                observed=observation(initial,receipt);
                if("cancel_requested".equals(observed.observation))notice="The app acknowledged the request to cancel. Completion is not confirmed.";
                else if("cancelled".equals(observed.observation))notice="The owning app reported cancellation.";
                else if("completed".equals(observed.observation))notice="The app reported the operation already completed.";
            }catch(Exception unavailable){/* No new action: retain the original binding and last observation. */}
            finishAction(app,owner,message,observed,notice);
        });
    }
    private static AssistantActionRecord observation(AssistantActionRecord prior,JSONObject envelope)throws Exception{
        if(!prior.requestId.equals(envelope.opt("request_id"))||!prior.appPackage.equals(envelope.opt("package"))||
            (envelope.has("action")&&!prior.action.equals(envelope.opt("action"))))return prior;
        String status=envelope.optString("status","outcome_unknown");
        // Local queue/permission/transport errors are not observations by
        // the partner. Never discard a terminal receipt or regress progress.
        JSONObject receipt=envelope.optJSONObject("result");
        if(receipt==null||!prior.requestId.equals(receipt.opt("request_id"))||!status.equals(receipt.opt("status"))||
            !(receipt.opt("ok") instanceof Boolean ok)||!ok.equals(envelope.opt("ok"))||
            (!ok&&!PartnerDispatchPolicy.terminal(status))||!PartnerDispatchPolicy.canObserve(prior.observation,status,prior.appPackage,prior.action))return prior;
        return prior.observed(status).withData(AssistantPartnerEvidence.capture(prior,envelope));
    }
    private static boolean publishObservation(Context app,AssistantConversation owner,AssistantConversation.Message message,
                                              AssistantActionRecord observed){
        if(message.nativeTaskId.isEmpty()||!ControlAssistantPreferences.saveHistory(app))return true;
        try{
            ControlCognitionRuntime.get(app).recordChatObservation(message.nativeTaskId,owner.id,observed);
            return true;
        }catch(Exception unavailable){return false;}
    }
    /** Refresh a pending operation by ID only. No provider submission, draft
     * mutation or disruption to a concurrent Chat response. */
    private final java.util.Set<String> polling=new java.util.HashSet<>();
    void observePending(Context context,AssistantConversation owner,AssistantConversation.Message message){
        if(!canOperate(owner,message)||message.actionRecord==null)return;
        Context app=context.getApplicationContext();AssistantActionRecord prior=message.actionRecord;
        if(!polling.add(prior.requestId))return;
        work.execute(()->{
            try{
                JSONObject envelope=ControlCognitionRuntime.get(app).execute(new JSONObject()
                    .put("operation","ecosystem.observe").put("package",prior.appPackage).put("request_id",prior.requestId));
                AssistantActionRecord observed=observation(prior,envelope);
                if(observed.observation.equals(prior.observation)&&observed.data.equals(prior.data))return;
                boolean linked=publishObservation(app,owner,message,observed);
                main.post(()->{
                    if(conversation!=owner||!owner.messages.contains(message)||message.actionRecord!=prior||busy())return;
                    message.actionRecord=observed;owner.revision++;
                    status=linked?"Plugin observation updated":"Plugin observation is waiting for task storage";
                    save(app);changed();
                });
            }catch(Exception unavailable){/* The original request remains pending. */}
            finally{main.post(()->polling.remove(prior.requestId));}
        });
    }
    private void finishAction(Context app,AssistantConversation owner,AssistantConversation.Message message,AssistantActionRecord observed){
        finishAction(app,owner,message,observed,null);
    }
    private void finishAction(Context app,AssistantConversation owner,AssistantConversation.Message message,AssistantActionRecord observed,String notice){
        boolean linked=publishObservation(app,owner,message,observed);
        main.post(()->{
            actionBusy=false;
            if(conversation!=owner||!owner.messages.contains(message)){status="Operation outcome retained by the existing bridge.";changed();return;}
            message.actionRecord=observed;owner.revision++;
            status=(notice==null?"Provider observation: "+observed.observation+". Output verification remains separate.":notice)+
                (linked?"":" Task storage unavailable. Check the receipt again to synchronize.");
            save(app);changed();
        });
    }
    boolean importProjectText(Context context,AssistantSourceIntake.Attempt admitted,android.net.Uri uri){
        return importProjectDocument(context,admitted,AssistantSourceIntake.Kind.TEXT,uri,0,0);
    }
    boolean importPdf(Context context,AssistantSourceIntake.Attempt admitted,android.net.Uri uri,int first,int last){
        return importProjectDocument(context,admitted,AssistantSourceIntake.Kind.PDF,uri,first,last);
    }
    private boolean importProjectDocument(Context context,AssistantSourceIntake.Attempt admitted,AssistantSourceIntake.Kind expected,
                                          android.net.Uri uri,int first,int last){
        if(admitted==null||uri==null||!"content".equals(uri.getScheme())||busy()||!admitted.takeAdmission(expected,conversation))return false;
        boolean pdf=expected==AssistantSourceIntake.Kind.PDF;
        Context app=context.getApplicationContext();
        AssistantConversation owner=admitted.owner;String scope=admitted.project;
        actionBusy=true;status=pdf?"Extracting selected PDF pages locally":"Importing an encrypted project source";changed();
        work.execute(()->{
            String outcome,sourceId="",sourceName="";
            try{
                ProjectSourceText source=pdf?AssistantPdfImport.extract(app,uri,first,last):readProjectText(app,uri,scope);
                sourceId=ControlAssistantMemory.importProjectSource(app,scope,source);sourceName=source.name;
                outcome=pdf?"Encrypted PDF text available: "+source.name+
                    ". Only extracted text is searchable; images and diagrams have not been analyzed.":(source.name.startsWith(ControlReviewedBinarySource.NAME_PREFIX)?"Private static software receipt available: "+source.name+". No original executable retained or run.":"Encrypted source available: "+source.name+".");
            }catch(Exception failure){
                String reason=failure.getMessage();
                if(pdf&&"no_extractable_text".equals(reason))outcome="No extractable text on the selected pages. Image-only pages require a vision or OCR engine.";
                else if(pdf&&"pdf_text_budget".equals(reason))outcome="Selected text exceeds the PDF range budget. Choose a smaller page range.";
                else if(failure instanceof ProjectSourceText.ResourceLimit)outcome="The device does not currently have enough available memory to admit this exact source. The original has not changed.";
                else outcome=pdf?"PDF not imported. Check document size, encryption, page range and local storage.":
                    "Source not imported. Check original encoding, supported DOCX contents, memory and local storage.";
            }
            String report=outcome,id=sourceId,name=sourceName;
            main.post(()->{
                actionBusy=false;
                if(admitted.belongsTo(conversation)){
                    if(!id.isEmpty()){owner.selectSource(id,name);save(app);}
                    status=report;
                }
                changed();
            });
        });
        return true;
    }
    private static ProjectSourceText readProjectText(Context app,android.net.Uri uri,String project)throws Exception{
        android.content.ContentResolver provider=app.getContentResolver();
        String name="Imported text";
        try(android.database.Cursor cursor=provider.query(uri,new String[]{android.provider.OpenableColumns.DISPLAY_NAME},null,null,null)){
            if(cursor!=null&&cursor.moveToFirst()){
                String observed=cursor.getString(0);
                if(observed!=null&&!observed.isBlank()&&observed.length()<=160&&
                   observed.codePoints().noneMatch(Character::isISOControl))name=observed;
            }
        }
        byte[] raw;
        try(java.io.InputStream in=provider.openInputStream(uri)){
            if(in==null)throw new java.io.IOException("no_source_stream");
            raw=ProjectSourceText.read(in);
        }
        try{
            String mime=provider.getType(uri);
            String officeMime=ControlOfficeSourceProjection.supports(mime)?mime:name.toLowerCase(java.util.Locale.ROOT).endsWith(".xlsx")?ControlOfficeSourceProjection.XLSX:name.toLowerCase(java.util.Locale.ROOT).endsWith(".pptx")?ControlOfficeSourceProjection.PPTX:"";
            if(ControlOfficeSourceProjection.supports(officeMime)){
                String digest=NexusLibraryProtocol.hash(raw);var projection=ControlOfficeSourceProjection.observe("document:"+digest,officeMime,raw,NativeControlKernel::call,()->Thread.currentThread().isInterrupted());
                if(!digest.equals(projection.originalSha256()))throw new SecurityException("original_office_source_identity_changed");
                String shortName=name.length()>40?name.substring(0,40):name;
                return new ProjectSourceText(shortName+" [Office structural projection, original SHA-256 "+digest+"]",projection.text().getBytes(java.nio.charset.StandardCharsets.UTF_8));
            }
            if("application/vnd.openxmlformats-officedocument.wordprocessingml.document".equals(mime)||name.toLowerCase(java.util.Locale.ROOT).endsWith(".docx")){
                long available=ProjectSourceText.availableHeap(),grant=available/3;
                long required=Math.multiplyExact((long)raw.length,32L);
                if(grant<required)throw new ProjectSourceText.ResourceLimit("source_memory_budget: original DOCX projection requires "+required+" bytes");
                StringBuilder original=new StringBuilder();for(byte b:java.security.MessageDigest.getInstance("SHA-256").digest(raw))original.append(String.format(java.util.Locale.ROOT,"%02x",b&255));
                String digest=original.toString();org.json.JSONArray bytes=new org.json.JSONArray();for(byte value:raw)bytes.put(value&255);
                JSONObject decoded=NativeControlKernel.call(new JSONObject().put("operation","cognition.integration.document.read")
                    .put("mime","application/vnd.openxmlformats-officedocument.wordprocessingml.document").put("bytes",bytes)
                    .put("sourceRoot","document:"+digest).put("sha256",digest).put("grant",new JSONObject().put("memoryBytes",grant)
                    .put("work",Math.max(10000000L,Math.multiplyExact((long)raw.length,1024L)))));
                if(!"observed".equals(decoded.opt("state"))||!digest.equals(decoded.opt("originalArtifactSha256"))||
                   !Boolean.FALSE.equals(decoded.opt("externalEffectsAuthorized")))throw new SecurityException("original_docx_source_identity_changed");
                JSONObject projection=decoded.getJSONObject("documentSource");String text=projection.getString("sourceText");
                if(!ControlReviewedEvidence.sha(text).equals(projection.opt("sourceSha256")))throw new SecurityException("docx_projection_identity_changed");
                // The encrypted source label records the original archive
                // digest separately; the searchable text hash remains that
                // of the exact native main-body projection.
                String shortName=name.length()>54?name.substring(0,54):name;
                return new ProjectSourceText(shortName+" [DOCX main body, original SHA-256 "+digest+"]",text.getBytes(java.nio.charset.StandardCharsets.UTF_8));
            }
            if(ControlReviewedBinarySource.recognized(raw))return ControlReviewedBinarySource.inspect(project,name,raw);
            return new ProjectSourceText(name,raw);
        }finally{java.util.Arrays.fill(raw,(byte)0);}
    }
    void importModel(Context context,java.util.List<android.net.Uri> documents,boolean adapter){importModel(context,documents,adapter,false,0);}
    void importModel(Context context,java.util.List<android.net.Uri> documents,boolean adapter,int tierIndex){importModel(context,documents,adapter,false,tierIndex);}
    void importVisionModel(Context context,java.util.List<android.net.Uri> documents,boolean projector){importModel(context,documents,projector,true,0);}
    private void importModel(Context context,java.util.List<android.net.Uri> documents,boolean adapter,boolean vision,int tierIndex){
        if(busy())return;
        Context app=context.getApplicationContext();
        InferenceGate.Request request=new InferenceGate.Request();
        modelImportRequest=request;status="Importing signed model file";changed();
        work.execute(()->{
            String result;
            try{
                long total;
                if(vision){
                    OnDeviceVisionProfile profile=OnDeviceVisionProfile.read(app);
                    total=(adapter?profile.projector:profile.base).bytes;
                }else{
                    OnDeviceModelProfile profile=OnDeviceModelProfile.readProfiles(app).get(tierIndex);
                    total=adapter?profile.adapterBytes:profile.bytes;
                }
                java.util.function.LongConsumer progress=received->main.post(()->{
                    if(modelImportRequest!=request||request.isCancelled())return;
                    status="Verifying "+(vision?(adapter?"projector":"visual model"):(adapter?"adapter":"model"))+" · "+(received*100/total)+"%";
                    changed();
                });
                if(vision)OnDeviceLlm.importVisionArtifact(app,documents,adapter,request,progress);
                else OnDeviceLlm.importOwnerModelArtifact(app,documents,adapter,tierIndex,request,progress);
                result=(vision?(adapter?"Visual projector":"Visual model"):(adapter?"Adapter":"Model"))+" imported and SHA-256 verified. Other required files must also be present before inference.";
            }catch(InterruptedException stopped){result="Model import cancelled; previous files retained.";}
            catch(Exception|LinkageError failure){
                result="Model import did not complete. Check the signed profile, exact file identity and available storage.";
            }
            final String report=result;
            main.post(()->{
                if(modelImportRequest!=request)return;
                modelImportRequest=null;status=report;changed();
            });
        });
    }
    void cancel(){
        if(modelImportRequest!=null){
            OnDeviceLlm.cancel(modelImportRequest);status="Cancelling model import";changed();return;
        }
        if(activeRequest!=null&&conversation.running()){
            nativeRequests.cancel(activeRequest);
            ControlCognitionRuntime runtime=ControlCognitionRuntime.existing();
            if(runtime!=null&&!activeNativeInvocation.isEmpty())runtime.cancelInvocation(activeNativeInvocation);
            status="Stop requested; waiting for native acknowledgement";changed();
        }
    }
}
