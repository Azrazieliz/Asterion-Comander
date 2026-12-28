package com.asterion.control;

import org.json.JSONObject;

import java.util.ArrayList;
import java.util.List;
import java.util.UUID;

/** Conversation state independent of Activity lifetime and native inference. */
final class AssistantConversation {
    static final class Message {
        final String id,role;
        String text,state;
        // Volatile exact-source provisional presentation; never serialized or reused as a final answer.
        String nativeProvisionalText="";
        String displayText(){return "running".equals(state)&&!nativeProvisionalText.isEmpty()?nativeProvisionalText:text;}
        String sourceId="",sourceName="",sourceProject="";
        // An immutable owner objective identity, not copies of task results.
        String reviewedLocalWorkRoot="";
        AssistantProjectSelection reviewedSources;
        String nativeTaskId="";
        String nativeResponseLanguage=""; // live exact canonical native answer only
        int omittedContextMessages=0,omittedReferenceBlocks=0;
        AssistantActionRecord actionRecord;
        AssistantInterfaceState interfaceState;
        boolean visual,captureComparison,reviewedEvidence;
        String visualEvidence="";
        JSONObject nativePublication; // exact source-bound native publication export
        JSONObject nativeVisual; // bounded, data-only visual from an actual delivered native answer
        JSONObject nativeWholeProjectProposal; // current process exact native source proposal, never restored from text
        JSONObject nativeOutcomePresentation; // delivered display accounting only; no action authority
        String nativeActionProposalDigest=""; // live exact signed proposal receipt; never inferred from displayed prose
        void associateNativeOutcome(ControlCognitivePresentation.Reply reply,String displayed){
            nativeOutcomePresentation=ControlObjectiveOutcome.presentationSummary(reply.outcome(),displayed);
        }
        String nativeOutcomeLabel(){return ControlObjectiveOutcome.presentationLabel(nativeOutcomePresentation,text);}
        boolean nativeMeaningful(){return nativeOutcomePresentation!=null&&Boolean.TRUE.equals(nativeOutcomePresentation.opt("meaningfulAnswerDelivered"));}

        // A reviewed-source research proposal is actionable only with its
        // live native source lease. Never restore this from message text.
        String reviewedResearchQuery="",reviewedResearchQuestionSha256="";
        Message(String id,String role,String text,String state){
            if(!role.equals("user")&&!role.equals("assistant"))throw new IllegalArgumentException("invalid_role");
            this.id=id;this.role=role;this.text=text;this.state=state;
        }
    }
    /** Locate the exact original owner wording in this conversation. The
     * digest is owned by the source-reviewed native record, not display text.
     * Legacy direct questions retain their prior adjacent-message behavior.
     */
    String researchOriginalQuestion(String replyId,String questionSha256){
        int n=messages.size();if(n<2||!replyId.equals(messages.get(n-1).id)||!"user".equals(messages.get(n-2).role))return null;
        if(questionSha256.isEmpty())return messages.get(n-2).text;
        if(!questionSha256.matches("[0-9a-f]{64}"))return null;
        try{
            for(int i=n-2;i>=0;i--){
                Message message=messages.get(i);
                if("user".equals(message.role)){
                    String pin=java.util.HexFormat.of().formatHex(java.security.MessageDigest.getInstance("SHA-256").digest(
                        message.text.strip().getBytes(java.nio.charset.StandardCharsets.UTF_8)));
                    if(questionSha256.equals(pin))return message.text;
                }
            }
        }catch(Exception invalid){return null;}
        return null;
    }
    final String id;
    String title="New conversation",project="General";
    boolean titleCustomized;
    /** Exact in-memory state observed by a management or draft-discard dialog. */
    record Review(AssistantConversation owner,long revision,long draftVersion) {
        boolean matches(AssistantConversation current) {
            return owner==current&&revision==current.revision&&draftVersion==current.draftVersion();
        }
    }
    Review review(){return new Review(this,revision,draftVersion);}
    String pendingSourceId="",pendingSourceName="";
    AssistantResearchSelection researchSelection;
    AssistantProjectSelection pendingReviewedSources;
    // Explicit owner pin for subsequent turns. Only exact source identities
    // are serialized; every turn reacquires its own live source leases.
    AssistantProjectSelection pinnedReviewedSources;
    void pinReviewedSources(){
        if(running())throw new IllegalStateException("conversation_busy");
        AssistantProjectSelection merged=AssistantProjectSelection.combine(pinnedReviewedSources,pendingReviewedSources);
        if(merged==null||!project.equals(merged.project)||merged.withoutNativeModel()==null)throw new IllegalArgumentException("reviewed_source_pin_required");
        pinnedReviewedSources=merged.withoutNativeModel();
    }
    // Durable choice is an exact Work identity, never copied model bytes.
    // Every use re-enters the reviewed, revocable, no-action conversation lane.
    AssistantProjectSelection.WorkRef selectedNativeModel;
    // The encrypted history owner saves the sealed record with its delivered
    // message. Forks, detached scopes and history-off turns do not adopt it.
    JSONObject savedReviewedContinuation;
    JSONObject reviewedContinuation(){
        if(savedReviewedContinuation==null)return null;
        JSONObject body=savedReviewedContinuation.optJSONObject("body");if(body==null)return null;
        if(!project.equals(body.opt("project"))||!id.equals(body.opt("conversation")))return null;
        for(int i=messages.size()-1;i>=0;i--){
            Message message=messages.get(i);
            if(!"assistant".equals(message.role))continue;
            if(java.util.Set.of("running","interrupted","cancelled","failed").contains(message.state))continue;
            return message.reviewedEvidence&&message.id.equals(body.opt("replyId"))?savedReviewedContinuation:null;
        }
        return null;
    }
    void selectNativeModel(AssistantProjectSelection.WorkRef selected){
        if(running())throw new IllegalStateException("conversation_busy");
        if(selected!=null){
            if(!selected.modelSelected())throw new IllegalArgumentException("reviewed_native_model_required");
            new AssistantProjectSelection(project,java.util.List.of(),java.util.List.of(),java.util.List.of(selected));
        }
        if(!java.util.Objects.equals(selectedNativeModel,selected))savedReviewedContinuation=null;
        selectedNativeModel=selected;revision++;
    }
    private AssistantProjectSelection sourcesForQuestion(){
        AssistantProjectSelection selection=AssistantProjectSelection.combine(pinnedReviewedSources,pendingReviewedSources);
        if(selectedNativeModel==null||selection!=null&&selection.work.stream().anyMatch(AssistantProjectSelection.WorkRef::modelSelected))return selection;
        java.util.ArrayList<AssistantProjectSelection.WorkRef> work=new java.util.ArrayList<>(selection==null?java.util.List.of():selection.work);
        for(var ref:work)if(ref.taskId().equals(selectedNativeModel.taskId())&&!ref.resultDigest().equals(selectedNativeModel.resultDigest()))throw new SecurityException("pinned_work_revision_conflict");
        work.removeIf(ref->ref.taskId().equals(selectedNativeModel.taskId()));
        work.add(selectedNativeModel);
        return new AssistantProjectSelection(project,selection==null?java.util.List.of():selection.refs,selection==null?java.util.List.of():selection.repositories,work,selection==null?java.util.List.of():selection.captures);
    }
    void selectSource(String id,String name){
        if(running())throw new IllegalStateException("conversation_busy");
        if(!java.util.Objects.equals(pendingSourceId,id)||pendingReviewedSources!=null)savedReviewedContinuation=null;
        pendingSourceId=id;pendingSourceName=name;pendingReviewedSources=null;revision++;
    }
    void selectReviewedSources(AssistantProjectSelection selected){
        if(running())throw new IllegalStateException("conversation_busy");
        if(selected!=null&&!project.equals(selected.project))throw new SecurityException("selected_document_scope");
        // This is the explicit attachment replacement path. Browser research
        // handoff instead merges into the still-current objective directly.
        savedReviewedContinuation=null;
        pendingReviewedSources=selected;pendingSourceId="";pendingSourceName="";revision++;
    }
    static final int MAX_DRAFT_CHARS=Integer.MAX_VALUE; // Java string indexing boundary.
    private String draft="";
    // A prepared research replay is not a new unrelated draft. Keep its exact
    // previous reply anchor until sent or deliberately edited by the owner.
    String preparedResearchReply="";
    boolean prepareResearchDraft(String replyId,String questionSha256){
        String original=researchOriginalQuestion(replyId,questionSha256);
        if(original==null||!draft.isBlank())return false;
        replaceDraft(original);preparedResearchReply=replyId;return true;
    }
    Message preparedResearchMessage(){
        if(preparedResearchReply.isEmpty()||messages.isEmpty())return null;
        Message reply=messages.get(messages.size()-1);
        if(!reply.id.equals(preparedResearchReply)||reply.reviewedEvidence&&reply.reviewedResearchQuery.isBlank())return null;
        String original=researchOriginalQuestion(reply.id,reply.reviewedEvidence?reply.reviewedResearchQuestionSha256:"");
        return original!=null&&original.equals(draft)?reply:null;
    }
    private long draftVersion=0;
    private boolean draftDirty=false;
    String draft(){return draft;}
    long draftVersion(){return draftVersion;}
    boolean unsavedDraftChange(){return draftDirty;}
    boolean recoverable(){return titleCustomized||!"General".equals(project)||!messages.isEmpty()||!pendingSourceId.isEmpty()||!draft.isEmpty()||researchSelection!=null||pendingReviewedSources!=null||pinnedReviewedSources!=null||selectedNativeModel!=null;}
    void replaceDraft(String value){
        if(value==null)throw new IllegalArgumentException("draft_size");
        if(!value.equals(draft)){draft=value;preparedResearchReply="";draftVersion++;draftDirty=true;}
    }
    void restoreDraft(String value){replaceDraft(value);draftDirty=false;}
    void markDraftSaved(long persistedVersion){if(draftVersion==persistedVersion)draftDirty=false;}
    boolean stillEmptyForRestore(long observedRevision,long observedDraftVersion){
        return revision==observedRevision&&draftVersion==observedDraftVersion&&!recoverable();
    }
    private void restoreSource(Message message){
        if(!message.sourceId.isEmpty()&&!project.equals(message.sourceProject))throw new IllegalStateException("selected_document_scope");
        if(message.reviewedSources!=null){
            selectReviewedSources(message.reviewedSources);
            if(!message.sourceId.isEmpty()){pendingSourceId=message.sourceId;pendingSourceName=message.sourceName;}
        }else selectSource(message.sourceId,message.sourceName);
    }
    final List<Message> messages=new ArrayList<>();
    long revision=0;
    AssistantConversation(){this(UUID.randomUUID().toString());}
    AssistantConversation(String id){this.id=id;}
    long begin(String text){
        if(text==null||text.isBlank())throw new IllegalArgumentException("empty_message");
        if(running())throw new IllegalStateException("conversation_busy");
        AssistantProjectSelection reviewed=sourcesForQuestion(); // Validate exact pins before mutating the draft or history.
        if(messages.isEmpty()&&!titleCustomized)title=text.strip().replace('\n',' ').substring(0,Math.min(64,text.strip().replace('\n',' ').length()));
        Message question=new Message(UUID.randomUUID().toString(),"user",text,"completed");
        question.sourceId=pendingSourceId;question.sourceName=pendingSourceName;
        question.sourceProject=pendingSourceId.isEmpty()?"":project;
        question.reviewedSources=reviewed;
        pendingSourceId="";pendingSourceName="";pendingReviewedSources=null;
        messages.add(question);
        messages.add(new Message(UUID.randomUUID().toString(),"assistant","","running"));
        return ++revision;
    }
    long beginDraft(String exact){
        if(!draft.equals(exact)||exact.trim().isEmpty())return -1;
        long generation=begin(exact.trim());
        replaceDraft("");
        return generation;
    }
    AssistantConversation fork(){
        AssistantConversation copy=new AssistantConversation();
        copy.pendingSourceId=pendingSourceId;copy.pendingSourceName=pendingSourceName;copy.pendingReviewedSources=pendingReviewedSources;copy.pinnedReviewedSources=pinnedReviewedSources;copy.selectedNativeModel=selectedNativeModel;
        copy.title=title+" · revision";copy.project=project;copy.researchSelection=researchSelection;
        for(Message m:messages){Message cloned=new Message(m.id,m.role,m.text,m.state);
            cloned.sourceId=m.sourceId;cloned.sourceName=m.sourceName;cloned.sourceProject=m.sourceProject;cloned.reviewedSources=m.reviewedSources;
            cloned.omittedContextMessages=m.omittedContextMessages;cloned.omittedReferenceBlocks=m.omittedReferenceBlocks;cloned.actionRecord=m.actionRecord;cloned.interfaceState=m.interfaceState;cloned.captureComparison=m.captureComparison;cloned.reviewedEvidence=m.reviewedEvidence;cloned.visual=m.visual;cloned.visualEvidence=m.visualEvidence;cloned.nativeVisual=AssistantNativeVisual.restore(m.nativeVisual);cloned.nativePublication=AssistantNativePublication.restore(m.nativePublication);cloned.nativeOutcomePresentation=ControlObjectiveOutcome.restorePresentationSummary(m.nativeOutcomePresentation,m.text);copy.messages.add(cloned);}
        return copy;
    }
    boolean running(){return !messages.isEmpty()&&messages.get(messages.size()-1).state.equals("running");}
    boolean update(long generation,String text,String state){
        if(generation!=revision||!running())return false;
        Message last=messages.get(messages.size()-1);
        last.text=text;last.nativeProvisionalText="";last.nativeOutcomePresentation=null;last.nativeActionProposalDigest="";last.state=state;return true;
    }
    void recover(){
        for(Message m:messages)if(m.state.equals("running")){m.state="interrupted";m.nativeProvisionalText="";}
        revision++;
    }
    void editFrom(int index,String text){
        if(running()||index<0||index>=messages.size()||!messages.get(index).role.equals("user"))
            throw new IllegalStateException("invalid_edit");
        restoreSource(messages.get(index));
        messages.subList(index,messages.size()).clear();
        revision++;
    }
    String retry(){
        if(running()||messages.size()<2)throw new IllegalStateException("invalid_retry");
        int at=messages.size()-2;
        if(!messages.get(at).role.equals("user"))throw new IllegalStateException("invalid_retry");
        restoreSource(messages.get(at));
        String prompt=messages.get(at).text;
        messages.subList(at,messages.size()).clear();revision++;
        return prompt;
    }
    List<Message> modelMessages(){
        ArrayList<Message> out=new ArrayList<>();
        for(int i=0;i<messages.size();i++){
            Message m=messages.get(i);
            if(m.role.equals("user")){
                if(i==messages.size()-2&&running()){out.add(m);break;}
                if(i+1<messages.size()&&messages.get(i+1).role.equals("assistant")&&
                    (messages.get(i+1).state.equals("completed")||messages.get(i+1).state.equals("truncated"))){
                    // A local comparison embeds untrusted excerpts. Neither the capture
                    // prompt nor the excerpts become ordinary conversation memory.
                    if(messages.get(i+1).captureComparison){i++;continue;}
                    out.add(m);
                    Message answer=messages.get(++i);
                    if(answer.reviewedEvidence){
                        // This historic answer is not a current retrieval or
                        // authorization; the native reviewed-context lease
                        // separately checks original sources before reuse.
                        String observed=answer.text.replace("<","\\u003c").replace(">","\\u003e");
                        out.add(new Message(answer.id,answer.role,"Historical reviewed-source response (not currently retrieved evidence):\n"+observed,answer.state));
                    }else if(answer.visual){
                        // This is a historical observation, never pixels,
                        // executable structured data or authorization.
                        String evidence=answer.visualEvidence.replace("<","\\u003c").replace(">","\\u003e");
                        String observed=answer.text.replace("<","\\u003c").replace(">","\\u003e");
                        String label=answer.visualEvidence.startsWith("Local pixel measurements · ")?
                            "Historical local pixel measurements (image no longer attached)":
                            "Historical local visual model observation (unverified interpretation)";
                        out.add(new Message(answer.id,answer.role,label+"\n"+
                            evidence+"\n"+observed,answer.state));
                    }else if(!m.sourceId.isEmpty()){
                        // The document itself was supplied only for that turn.
                        // Preserve conversational continuity, but do not elevate
                        // a prior generated interpretation into current evidence.
                        String observed=answer.text.replace("<","\\u003c").replace(">","\\u003e");
                        out.add(new Message(answer.id,answer.role,
                            "Historical document-bound model answer (not a retrieved source; use only if relevant):\n"+
                            observed,answer.state));
                    }else out.add(answer);
                }
            }
        }
        return out;
    }
}
