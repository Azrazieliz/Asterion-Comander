package com.asterion.control;

import org.json.JSONObject;
import org.json.JSONArray;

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
        // Host observations stay outside the actual conversational wording,
        // native speech expression, source promotion and later context.
        String nativeDeliveryWarning="",nativeReferenceHypothesis="",nativeReviewedEvidenceNote="";
        String displayText(){return "running".equals(state)&&!nativeProvisionalText.isEmpty()?nativeProvisionalText:text;}
        String sourceId="",sourceName="",sourceProject="";
        // An immutable owner objective identity, not copies of task results.
        String reviewedLocalWorkRoot="";
        AssistantProjectSelection reviewedSources;
        String nativeTaskId="";
        String nativeResponseLanguage=""; // live exact canonical native answer only
        String nativeSpeechExpression=""; // exact current spoken answer only; never saved or copied into another turn
        int omittedContextMessages=0,omittedReferenceBlocks=0;
        AssistantActionRecord actionRecord;
        AssistantInterfaceState interfaceState;
        boolean visual,captureComparison,reviewedEvidence;
        String visualEvidence="";
        JSONObject nativePublication; // exact source-bound native publication export
        JSONObject nativeVisual; // bounded, data-only visual from an actual delivered native answer
        JSONObject nativeWholeProjectProposal; // current process exact native source proposal, never restored from text
        JSONObject retainedGeneratedSource; // exact task and portfolio pins, never source text or authority
        JSONObject nativeOutcomePresentation; // delivered display accounting only; no action authority
        JSONObject retainedElysiumOrdinaryExchange; // exact owner-approved original exchange; never copied in a fork
        boolean retainedElysiumVoiceText; // text provenance only, never raw acoustic or identity evidence
        JSONObject nativeOriginalOwnerSourceIdentity; // exact current native input source identity, never correctness
        JSONObject nativeOriginalOwnerCorrectionLanguage; // exact current original owner wording; not an assistant correctness receipt
        JSONArray explicitOwnerReplyOutcomeReviews; // owner-selected original reply + later exact original review turn

        String nativeActionProposalDigest=""; // live exact signed proposal receipt; never inferred from displayed prose
        void associateNativeOutcome(ControlCognitivePresentation.Reply reply,String displayed){
            nativeOutcomePresentation=ControlObjectiveOutcome.presentationSummary(reply.outcome(),displayed);
        }
        String nativeOutcomeLabel(){return ControlObjectiveOutcome.presentationLabel(nativeOutcomePresentation,text);}
        boolean nativeMeaningful(){return nativeOutcomePresentation!=null&&Boolean.TRUE.equals(nativeOutcomePresentation.opt("meaningfulAnswerDelivered"));}
        boolean nativeCommunicative(){return "assistant".equals(role)&&"unresolved".equals(state)&&nativeActionProposalDigest.isEmpty()&&
            ControlObjectiveOutcome.presentationCommunicative(nativeOutcomePresentation,text);}
        boolean readableResponse(){return "assistant".equals(role)&&!text.isBlank()&&("completed".equals(state)||nativeCommunicative());}

        // A reviewed-source research proposal is actionable only with its
        // live native source lease. Never restore this from message text.
        String reviewedResearchQuery="",reviewedResearchQuestionSha256="";
        Message(String id,String role,String text,String state){
            if(!role.equals("user")&&!role.equals("assistant"))throw new IllegalArgumentException("invalid_role");
            this.id=id;this.role=role;this.text=text;this.state=state;
        }
    }
    static String exactLanguageTextSha(String text)throws Exception{return NexusLibraryProtocol.hash(text.getBytes(java.nio.charset.StandardCharsets.UTF_8));}
    static JSONObject currentOwnerCorrectionLanguage(JSONObject receipt,String text){
        try{if(receipt==null||!"asterion.control.native-original-owner-correction-language-observation/1".equals(receipt.opt("schema"))||!exactLanguageTextSha(text).equals(receipt.opt("actualCurrentOriginalOwnerTextSha256"))||!receipt.optString("actualCurrentOriginalOwnerSource").startsWith("utterance:")||!receipt.optBoolean("actualExplicitOwnerCorrectionMeaningRetained")||receipt.optBoolean("assistantResponseCorrectnessEstablished",true)||receipt.optBoolean("independentCommunicationCompetencyEstablished",true)||receipt.optBoolean("externalEffectsAuthorized",true))return null;
            JSONArray rows=receipt.getJSONArray("actualOriginalOwnerCorrectionObservations");if(rows.length()==0)return null;byte[] bytes=text.getBytes(java.nio.charset.StandardCharsets.UTF_8);JSONObject copy=new JSONObject(receipt.toString());for(int i=0;i<rows.length();i++){JSONObject row=rows.getJSONObject(i);JSONArray span=row.getJSONArray("actualOriginalCorrectionLocalByteSpan");int a=span.getInt(0),b=span.getInt(1);if(a<0||b<=a||b>bytes.length||!NexusLibraryProtocol.hash(java.util.Arrays.copyOfRange(bytes,a,b)).equals(row.optString("actualCorrectionSourceSha256"))||!row.optString("actualRetainedCorrectionRevisionDigest").matches("[a-f0-9]{64}")||!row.optString("actualOriginalCorrectionLanguage").matches("[a-z]{2,3}"))return null;}
            return copy;
        }catch(Exception invalid){return null;}
    }
    static JSONObject currentOriginalOwnerSourceIdentity(JSONObject receipt,String text){try{if(receipt==null||!"asterion.control.native-original-owner-source-identity/1".equals(receipt.opt("schema"))||!receipt.optString("actualOriginalOwnerSource").matches("utterance:[a-f0-9]{64}")||!exactLanguageTextSha(text).equals(receipt.opt("actualOriginalOwnerTextSha256"))||!receipt.optBoolean("originalIdentityOnly")||receipt.optBoolean("meaningOrAnswerCorrectnessEstablished",true)||receipt.optBoolean("externalEffectsAuthorized",true))return null;return new JSONObject(receipt.toString());}catch(Exception invalid){return null;}}
    void associateOriginalOwnerSourceIdentity(Message reply,JSONObject receipt){int index=messages.indexOf(reply);if(index>=1&&"assistant".equals(reply.role)&&"user".equals(messages.get(index-1).role)){Message owner=messages.get(index-1);JSONObject identity=currentOriginalOwnerSourceIdentity(receipt,owner.text);if(identity!=null)owner.nativeOriginalOwnerSourceIdentity=identity;}}
    void associateOriginalOwnerCorrectionLanguage(Message reply,JSONObject receipt){
        int index=messages.indexOf(reply);if(index<1||!"assistant".equals(reply.role)||!"user".equals(messages.get(index-1).role))return;Message owner=messages.get(index-1);JSONObject observation=currentOwnerCorrectionLanguage(receipt,owner.text);if(observation==null)return;
        // Prior source references are only joined to one unique exact earlier
        // owner turn in this same saved conversation. Never import another
        // conversation's text or reinterpret a model answer as corroboration.
        try{JSONArray rows=observation.getJSONArray("actualOriginalOwnerCorrectionObservations"),matched=new JSONArray();for(int i=0;i<rows.length();i++){JSONArray prior=rows.getJSONObject(i).optJSONArray("actualPriorOriginalOwnerSourcePins");for(int j=0;prior!=null&&j<prior.length();j++){JSONObject pin=prior.getJSONObject(j);Message found=null;boolean ambiguous=false;for(int n=0;n<index-1;n++){Message earlier=messages.get(n);if("user".equals(earlier.role)&&earlier.nativeOriginalOwnerSourceIdentity!=null&&pin.optString("originalOwnerSource").equals(earlier.nativeOriginalOwnerSourceIdentity.optString("actualOriginalOwnerSource"))&&exactLanguageTextSha(earlier.text).equals(pin.optString("originalOwnerSourceSha256"))&&currentOriginalOwnerSourceIdentity(earlier.nativeOriginalOwnerSourceIdentity,earlier.text)!=null){if(found!=null){ambiguous=true;break;}found=earlier;}}if(found!=null&&!ambiguous)matched.put(new JSONObject().put("priorOriginalOwnerTurnId",found.id).put("priorOriginalOwnerTextSha256",exactLanguageTextSha(found.text)).put("originalNativeOwnerSource",pin.optString("originalOwnerSource")));}}// Only exact matched same-conversation references are retained with the owner turn.
            for(int i=0;i<rows.length();i++)rows.getJSONObject(i).remove("actualPriorOriginalOwnerSourcePins");observation.put("actualSameConversationOriginalOwnerTurnPins",matched);owner.nativeOriginalOwnerCorrectionLanguage=observation;}catch(Exception invalid){/* original text remains ordinary source language evidence */}
    }
    void retainExplicitReplyCorrection(Message reply,Message correction)throws Exception{
        int before=messages.indexOf(reply),after=messages.indexOf(correction);if(before<0||after<=before||!"assistant".equals(reply.role)||!"user".equals(correction.role)||reply.text.isBlank()||correction.text.isBlank())throw new SecurityException("Original owner correction target changed.");
        JSONObject row=new JSONObject().put("targetTurnId",reply.id).put("reviewTurnId",correction.id).put("targetTextSha256",exactLanguageTextSha(reply.text)).put("reviewTextSha256",exactLanguageTextSha(correction.text)).put("disposition","corrected").put("actualExplicitOwnerSelectedOriginalFailureCorrection",true);
        JSONArray old=correction.explicitOwnerReplyOutcomeReviews,updated=new JSONArray();for(int i=0;old!=null&&i<old.length();i++){JSONObject prior=old.optJSONObject(i);if(prior!=null&&!reply.id.equals(prior.opt("targetTurnId")))updated.put(prior);}updated.put(row);correction.explicitOwnerReplyOutcomeReviews=updated;
    }
    JSONArray currentExplicitOwnerReplyReviews()throws Exception{
        JSONArray out=new JSONArray();java.util.HashMap<String,Message> byId=new java.util.HashMap<>();for(Message message:messages){if(byId.put(message.id,message)!=null)throw new SecurityException("Original conversation turn identity repeated.");}
        for(int i=0;i<messages.size();i++){Message review=messages.get(i);if(!"user".equals(review.role)||review.explicitOwnerReplyOutcomeReviews==null)continue;for(int j=0;j<review.explicitOwnerReplyOutcomeReviews.length();j++){JSONObject row=review.explicitOwnerReplyOutcomeReviews.optJSONObject(j);if(row==null||!row.optBoolean("actualExplicitOwnerSelectedOriginalFailureCorrection")||!review.id.equals(row.opt("reviewTurnId"))||!"corrected".equals(row.opt("disposition"))||!exactLanguageTextSha(review.text).equals(row.opt("reviewTextSha256")))continue;Message target=byId.get(row.optString("targetTurnId"));if(target==null||messages.indexOf(target)>=i||!"assistant".equals(target.role)||!exactLanguageTextSha(target.text).equals(row.opt("targetTextSha256")))continue;out.put(new JSONObject(row.toString()));}}
        return out;
    }
    void pruneOriginalLanguageReviewMetadata()throws Exception{
        JSONArray liveReviews=currentExplicitOwnerReplyReviews();java.util.HashMap<String,JSONArray> byReview=new java.util.HashMap<>();for(int i=0;i<liveReviews.length();i++){JSONObject row=liveReviews.getJSONObject(i);byReview.computeIfAbsent(row.getString("reviewTurnId"),ignored->new JSONArray()).put(row);}
        java.util.HashMap<String,Message> live=new java.util.HashMap<>();for(Message m:messages)live.put(m.id,m);
        for(Message m:messages){if(!"user".equals(m.role))continue;m.explicitOwnerReplyOutcomeReviews=byReview.get(m.id);m.nativeOriginalOwnerSourceIdentity=currentOriginalOwnerSourceIdentity(m.nativeOriginalOwnerSourceIdentity,m.text);JSONObject receipt=currentOwnerCorrectionLanguage(m.nativeOriginalOwnerCorrectionLanguage,m.text);if(receipt!=null){JSONArray links=receipt.optJSONArray("actualSameConversationOriginalOwnerTurnPins"),retained=new JSONArray();for(int i=0;links!=null&&i<links.length();i++){JSONObject link=links.optJSONObject(i);if(link==null)continue;Message prior=live.get(link.optString("priorOriginalOwnerTurnId"));if(prior!=null&&messages.indexOf(prior)<messages.indexOf(m)&&"user".equals(prior.role)&&exactLanguageTextSha(prior.text).equals(link.optString("priorOriginalOwnerTextSha256"))&&prior.nativeOriginalOwnerSourceIdentity!=null&&prior.nativeOriginalOwnerSourceIdentity.optString("actualOriginalOwnerSource").equals(link.optString("originalNativeOwnerSource")))retained.put(link);}receipt.put("actualSameConversationOriginalOwnerTurnPins",retained);}m.nativeOriginalOwnerCorrectionLanguage=receipt;}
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
    private boolean privateWindows;
    WindowsTransientObservation windowsObservation;
    JSONObject windowsPrivateContext;
    boolean privateWindows(){return privateWindows;}
    void attachPrivateWindows(WindowsTransientObservation observation){
        if(privateWindows||observation==null||!observation.current()||!messages.isEmpty()||!draft.isEmpty())throw new SecurityException("private_windows_scope_required");
        privateWindows=true;windowsObservation=observation;title="Private Windows discussion";
    }
    void retirePrivateWindows(){
        if(!privateWindows)return;WindowsTransientObservation source=windowsObservation;windowsObservation=null;windowsPrivateContext=null;
        if(source!=null)source.close();messages.clear();replaceDraft("");revision++;
    }
    String title="New conversation",project="General";
    boolean titleCustomized;
    /** Encrypted immutable source identity for an explicitly edited/retried copy. */
    ControlForkContinuity.Pin forkOrigin;
    java.util.List<ControlForkContinuity.Row> forkRows(){return forkRows(messages.size());}
    java.util.List<ControlForkContinuity.Row> forkRows(int count){
        java.util.ArrayList<ControlForkContinuity.Row> rows=new java.util.ArrayList<>();
        for(int i=0;i<Math.min(count,messages.size());i++){Message message=messages.get(i);rows.add(new ControlForkContinuity.Row(message.id,message.role,message.text,message.state));}
        return java.util.List.copyOf(rows);
    }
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
            // An unfinished turn neither commits a replacement context nor
            // revokes the already delivered predecessor. Explicit scope/source
            // replacement and deletion still clear its independent anchor.
            if(java.util.Set.of("running","interrupted","cancelled","failed","suspended").contains(message.state))continue;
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
    boolean recoverable(){return !privateWindows&&(titleCustomized||!"General".equals(project)||!messages.isEmpty()||!pendingSourceId.isEmpty()||!draft.isEmpty()||researchSelection!=null||pendingReviewedSources!=null||pinnedReviewedSources!=null||selectedNativeModel!=null);}
    void replaceDraft(String value){
        if(value==null)throw new IllegalArgumentException("draft_size");
        if(!value.equals(draft)){draft=value;preparedResearchReply="";draftVersion++;draftDirty=true;}
    }
    void restoreDraft(String value){replaceDraft(value);draftDirty=false;}
    void markDraftSaved(long persistedVersion){if(draftVersion==persistedVersion)draftDirty=false;}
    boolean stillEmptyForRestore(long observedRevision,long observedDraftVersion){
        return !privateWindows&&revision==observedRevision&&draftVersion==observedDraftVersion&&!recoverable();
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
        if(privateWindows)throw new SecurityException("Private desktop discussion cannot be forked");
        AssistantConversation copy=new AssistantConversation();
        copy.pendingSourceId=pendingSourceId;copy.pendingSourceName=pendingSourceName;copy.pendingReviewedSources=pendingReviewedSources;copy.pinnedReviewedSources=pinnedReviewedSources;copy.selectedNativeModel=selectedNativeModel;
        copy.title=title+" · revision";copy.project=project;copy.researchSelection=researchSelection;
        for(Message m:messages){Message cloned=new Message(m.id,m.role,m.text,m.state);
            cloned.sourceId=m.sourceId;cloned.sourceName=m.sourceName;cloned.sourceProject=m.sourceProject;cloned.reviewedSources=m.reviewedSources;
            cloned.omittedContextMessages=m.omittedContextMessages;cloned.omittedReferenceBlocks=m.omittedReferenceBlocks;cloned.actionRecord=m.actionRecord;cloned.interfaceState=m.interfaceState;cloned.captureComparison=m.captureComparison;cloned.reviewedEvidence=m.reviewedEvidence;cloned.visual=m.visual;cloned.visualEvidence=m.visualEvidence;cloned.nativeVisual=AssistantNativeVisual.restore(m.nativeVisual);cloned.nativePublication=AssistantNativePublication.restore(m.nativePublication);cloned.nativeOutcomePresentation=ControlObjectiveOutcome.restorePresentationSummary(m.nativeOutcomePresentation,m.text);cloned.nativeDeliveryWarning=m.nativeDeliveryWarning;cloned.nativeReferenceHypothesis=m.nativeReferenceHypothesis;cloned.nativeReviewedEvidenceNote=m.nativeReviewedEvidenceNote;cloned.retainedElysiumVoiceText=m.retainedElysiumVoiceText;copy.messages.add(cloned);}
        copy.forkOrigin=ControlForkContinuity.fork(project,id,copy.id,forkOrigin,copy.forkRows());
        return copy;
    }
    boolean running(){return !messages.isEmpty()&&messages.get(messages.size()-1).state.equals("running");}
    boolean update(long generation,String text,String state){
        if(generation!=revision||!running())return false;
        Message last=messages.get(messages.size()-1);
        last.text=text;last.nativeProvisionalText="";last.nativeDeliveryWarning="";last.nativeReferenceHypothesis="";last.nativeReviewedEvidenceNote="";last.nativeOutcomePresentation=null;last.nativeActionProposalDigest="";last.nativeSpeechExpression="";last.nativeResponseLanguage="";last.state=state;return true;
    }
    void recover(){
        for(Message m:messages)if(m.state.equals("running")){m.state="interrupted";m.nativeProvisionalText="";}
        revision++;
    }
    void editFrom(int index,String text){
        if(running()||index<0||index>=messages.size()||!messages.get(index).role.equals("user"))
            throw new IllegalStateException("invalid_edit");
        if(forkOrigin!=null&&!forkOrigin.current(id,project,forkRows(forkOrigin.prefixCount())))throw new SecurityException("retained_fork_prefix_changed");
        restoreSource(messages.get(index));
        messages.subList(index,messages.size()).clear();
        forkOrigin=ControlForkContinuity.truncate(forkOrigin,id,project,forkRows());
        revision++;
    }
    String retry(){
        if(running()||messages.size()<2)throw new IllegalStateException("invalid_retry");
        int at=messages.size()-2;
        if(!messages.get(at).role.equals("user"))throw new IllegalStateException("invalid_retry");
        if(forkOrigin!=null&&!forkOrigin.current(id,project,forkRows(forkOrigin.prefixCount())))throw new SecurityException("retained_fork_prefix_changed");
        restoreSource(messages.get(at));
        String prompt=messages.get(at).text;
        messages.subList(at,messages.size()).clear();
        forkOrigin=ControlForkContinuity.truncate(forkOrigin,id,project,forkRows());
        revision++;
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
