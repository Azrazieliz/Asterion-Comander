package com.asterion.control;

import android.content.Context;
import android.os.Handler;
import android.os.Looper;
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
    private boolean actionBusy;
    private InferenceGate.Request modelImportRequest;
    final AssistantArtifactExport artifactExport=new AssistantArtifactExport();
    final ExecutorService artifactExportWork=Executors.newSingleThreadExecutor();
    private AssistantConversation deletingConversation;
    boolean deletingConversation(){return deletingConversation!=null;}
    /** Persist the observed metadata as one history update, or leave all original data intact. */
    boolean updateConversationMetadata(Context context,AssistantConversation.Review review,
                                       String title,String project){
        if(busy()||!review.matches(conversation))return false;
        AssistantConversation owner=review.owner();
        String previousTitle=owner.title,previousProject=owner.project;
        String previousSource=owner.pendingSourceId,previousName=owner.pendingSourceName;
        boolean previousCustomized=owner.titleCustomized;
        AssistantResearchSelection previousSelection=owner.researchSelection;
        if(title!=null){owner.title=title;owner.titleCustomized=true;}
        if(project!=null&&!project.equals(previousProject)){
            owner.project=project;owner.pendingSourceId="";owner.pendingSourceName="";owner.researchSelection=null;
        }
        try{ControlAssistantMemory.saveConversation(context,owner);}
        catch(Exception failure){
            owner.title=previousTitle;owner.titleCustomized=previousCustomized;owner.project=previousProject;
            owner.pendingSourceId=previousSource;owner.pendingSourceName=previousName;owner.researchSelection=previousSelection;
            return false;
        }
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
                ControlAssistantMemory.deleteConversation(app,owner.id);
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
        if(deletingConversation())return;
        try{ControlAssistantMemory.saveConversation(c,conversation);persistenceIssue="";}
        catch(Exception failure){persistenceIssue="History could not be saved. Keep this conversation open.";}
    }
    boolean send(Context context,String prompt){return send(context,prompt,"",null,false);}
    boolean sendDraft(Context context,AssistantConversation owner,String exactDraft){
        if(conversation!=owner||!owner.draft().equals(exactDraft))return false;
        return send(context,exactDraft,"",null,true);
    }
    void sendVoice(Context context,String prompt,String locale){send(context,prompt,VoiceReplyPolicy.canonicalLocale(locale),null,false);}
    boolean sendImage(Context context,AssistantSourceIntake.Attempt admitted,String prompt,android.net.Uri uri){
        if(uri==null||!"content".equals(uri.getScheme()))throw new IllegalArgumentException("document_provider_required");
        if(admitted==null||busy()||conversation.researchSelection!=null||!conversation.pendingSourceId.isEmpty()||
           !admitted.takeAdmission(AssistantSourceIntake.Kind.IMAGE,conversation))return false;
        String draft=admitted.owner.draft();
        boolean consume=!draft.isBlank()&&draft.strip().equals(prompt)&&draft.trim().equals(prompt);
        return send(context,consume?draft:prompt,"",uri,consume);
    }
    private boolean send(Context context,String prompt,String responseLocale,android.net.Uri image,boolean consumeDraft){
        if(busy())return false;
        Context app=context.getApplicationContext();
        final AssistantConversation target=conversation;
        // The accepted message and empty composer are written in one
        // encrypted history row; voice and tool turns keep the draft.
        long generation=consumeDraft?target.beginDraft(prompt):target.begin(prompt);
        if(generation<0)return false;
        String admittedPrompt=consumeDraft?prompt.trim():prompt;
        AssistantConversation.Message response=target.messages.get(target.messages.size()-1);
        response.visual=image!=null;
        InferenceGate.Request request=new InferenceGate.Request();
        activeRequest=request;
        String project=target.project;
        AssistantResearchSelection research=target.researchSelection;
        java.util.List<AssistantConversation.Message> messages=target.modelMessages();
        status=image==null?"Preparing local model":"Preparing local visual model";save(app);changed();
        work.execute(()->{
            String[] finalText={""};
            try{
                OnDeviceLlm.Stream listener=new OnDeviceLlm.Stream(){
                    public void context(int tokens,int omitted,int dropped){main.post(()->{
                        if(activeRequest!=request || !target.running() || target.revision!=generation)return;
                        target.messages.get(target.messages.size()-1).omittedContextMessages=omitted;
                        target.messages.get(target.messages.size()-1).omittedReferenceBlocks=dropped;
                        status="Generating on this phone"+(omitted==0?"":" · "+omitted+" earlier messages outside active context")+(dropped==0?"":" · "+dropped+" reference blocks omitted");changed();});}
                    public void tool(String name){main.post(()->{
                        if(activeRequest==request&&target.running()){status=name;changed();}
                    });}
                    public void text(String text){
                        finalText[0]=text;
                        long now=android.os.SystemClock.elapsedRealtime();
                        if(now-lastNotification<70)return;lastNotification=now;
                        main.post(()->{if(target.update(generation,text,"running"))changed();});
                    }
                };
                OnDeviceLlm.VisualAnswer visual=image==null?null:OnDeviceLlm.generateImage(app,image,admittedPrompt,listener,request);
                String answer=image==null?OnDeviceLlm.generate(app,project,messages,listener,request,research,responseLocale):visual.text;
                main.post(()->{
                    if(activeRequest!=request)return;
                    activeRequest=null;
                    String reason=request.finishReason();
                    String terminal=request.isCancelled()?"cancelled":
                        "end_of_generation".equals(reason)?"completed":"truncated";
                    if(visual!=null)response.visualEvidence=visual.evidence;
                    target.update(generation,answer,terminal);
                    status=request.isCancelled()?"Stopped":image!=null&&!"completed".equals(terminal)?
                        "Visual answer incomplete. Reattach the image to analyze it again.":"length_limit".equals(reason)?
                        "Output limit reached. Continue to extend the retained answer.":
                        "unknown".equals(reason)?"Answer end was not confirmed. Continue or retry.":"";
                    save(app);changed();
                });
            }catch(Exception|LinkageError failure){
                main.post(()->{
                    if(activeRequest!=request)return;
                    activeRequest=null;
                    target.update(generation,finalText[0],request.isCancelled()?"cancelled":"failed");
                    String reason=failure.getMessage();
                    status=request.isCancelled()?"Stopped":
                        "android_memory_pressure".equals(reason)?"Stopped because Android reported memory pressure. Partial response retained.":
                        "android_thermal_pressure".equals(reason)?"Stopped because Android reported severe thermal pressure. Partial response retained.":
                        image!=null?"Image analysis did not complete. Check signed visual files, image size and available memory; reattach the image to retry.":
                        reason!=null&&reason.startsWith("selected_document")?"The selected passages could not be used. Reopen Project sources to check the file or select a smaller page range.":
                        reason!=null&&reason.startsWith("selected_research_source")?"A selected research capture is missing or changed. Reopen the research board to review the selection.":
                        "The local model could not finish. Your message is retained; you can retry.";
                    save(app);changed();
                });
            }
        });
        return true;
    }
    private boolean canOperate(AssistantConversation owner,AssistantConversation.Message message){
        int index=owner.messages.indexOf(message);
        return !busy()&&conversation==owner&&index>0&&owner.messages.get(index-1).sourceId.isEmpty()&&
            message.role.equals("assistant")&&message.state.equals("completed")&&!message.visual;
    }
    void authorize(Context context,AssistantConversation owner,AssistantConversation.Message message,JSONObject proposal){
        if(!canOperate(owner,message)||message.actionRecord!=null)return;
        Context app=context.getApplicationContext();
        AssistantActionRecord initial=new AssistantActionRecord("assistant-"+UUID.randomUUID(),
            proposal.optString("package"),proposal.optString("action"),"submission_pending","outcome_unknown");
        message.actionRecord=initial;
        save(app);
        if(ControlAssistantPreferences.saveHistory(app)&&!persistenceIssue.isEmpty()){
            message.actionRecord=null;status="Action was not submitted: history could not be saved.";changed();return;
        }
        actionBusy=true;owner.revision++;status="Checking signed capability";changed();
        work.execute(()->{
            AssistantActionRecord observed=initial;
            boolean invoking=false;
            try{
                AssistantCapabilities.validate(app,proposal);
                JSONObject request=new JSONObject(proposal.toString()).put("request_id",initial.requestId);
                invoking=true;
                JSONObject receipt=AppBridge.invoke(app,request);
                observed=observed.submitted(receipt.optString("status","outcome_unknown"));
                observed=observed.withData(AssistantPartnerEvidence.capture(observed,receipt));
                JSONObject state=AppBridge.operation(app,initial.appPackage,initial.requestId,false);
                observed=observed.observed(state.optString("status","outcome_unknown"));
                observed=observed.withData(AssistantPartnerEvidence.capture(observed,state));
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
                JSONObject state=AppBridge.operation(app,initial.appPackage,initial.requestId,false);
                observed=initial.observed(state.optString("status","outcome_unknown"));
                observed=observed.withData(AssistantPartnerEvidence.capture(observed,state));
            }catch(Exception failure){observed=initial.observed("outcome_unknown");}
            finishAction(app,owner,message,observed);
        });
    }
    private void finishAction(Context app,AssistantConversation owner,AssistantConversation.Message message,AssistantActionRecord observed){
        main.post(()->{
            actionBusy=false;
            if(conversation!=owner||!owner.messages.contains(message)){status="Operation outcome retained by the existing bridge.";changed();return;}
            message.actionRecord=observed;owner.revision++;
            status="Provider observation: "+observed.observation+". Output verification remains separate.";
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
                ProjectSourceText source=pdf?AssistantPdfImport.extract(app,uri,first,last):readProjectText(app,uri);
                sourceId=ControlAssistantMemory.importProjectSource(app,scope,source);sourceName=source.name;
                outcome=pdf?"Encrypted PDF text available: "+source.name+
                    ". Only extracted text is searchable; images and diagrams have not been analyzed.":"Encrypted source available: "+source.name+".";
            }catch(Exception failure){
                String reason=failure.getMessage();
                if(pdf&&"no_extractable_text".equals(reason))outcome="No extractable text on the selected pages. Image-only pages require a vision or OCR engine.";
                else if(pdf&&"pdf_text_budget".equals(reason))outcome="Selected text exceeds the import budget. Choose a smaller page range.";
                else outcome=pdf?"PDF not imported. Check document size, encryption, page range and local storage.":
                    "Source not imported. Check UTF-8 encoding, size and local storage.";
            }
            String report=outcome,id=sourceId,name=sourceName;
            main.post(()->{
                actionBusy=false;
                if(admitted.belongsTo(conversation)){
                    if(!id.isEmpty()&&owner.researchSelection==null){owner.selectSource(id,name);save(app);}
                    status=report;
                }
                changed();
            });
        });
        return true;
    }
    private static ProjectSourceText readProjectText(Context app,android.net.Uri uri)throws Exception{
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
            raw=in.readNBytes(ProjectSourceText.MAX_BYTES+1);
        }
        try{return new ProjectSourceText(name,raw);}
        finally{java.util.Arrays.fill(raw,(byte)0);}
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
            OnDeviceLlm.cancel(activeRequest);
            status="Stopping";changed();
        }
    }
}
