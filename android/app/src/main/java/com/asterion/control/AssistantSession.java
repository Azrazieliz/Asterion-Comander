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
    final ExecutorService work=Executors.newSingleThreadExecutor();
    private final Handler main=new Handler(Looper.getMainLooper());
    final CopyOnWriteArrayList<Runnable> listeners=new CopyOnWriteArrayList<>();
    AssistantConversation conversation=new AssistantConversation();
    String status="",persistenceIssue="";
    private InferenceGate.Request activeRequest;
    private boolean actionBusy;
    private InferenceGate.Request modelImportRequest;
    AssistantArtifact pendingArtifact;
    boolean importingModel(){return modelImportRequest!=null;}
    boolean busy(){return actionBusy||conversation.running()||importingModel();}
    private long lastNotification;
    void changed(){for(Runnable listener:listeners)listener.run();}
    void save(Context c){
        try{ControlAssistantMemory.saveConversation(c,conversation);persistenceIssue="";}
        catch(Exception failure){persistenceIssue="History could not be saved. Keep this conversation open.";}
    }
    void send(Context context,String prompt){send(context,prompt,"",null);}
    void sendVoice(Context context,String prompt,String locale){send(context,prompt,VoiceReplyPolicy.canonicalLocale(locale),null);}
    void sendImage(Context context,String prompt,android.net.Uri uri){
        if(uri==null||!"content".equals(uri.getScheme()))throw new IllegalArgumentException("document_provider_required");
        send(context,prompt,"",uri);
    }
    private void send(Context context,String prompt,String responseLocale,android.net.Uri image){
        if(busy())return;
        Context app=context.getApplicationContext();
        final AssistantConversation target=conversation;
        long generation=target.begin(prompt);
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
                OnDeviceLlm.VisualAnswer visual=image==null?null:OnDeviceLlm.generateImage(app,image,prompt,listener,request);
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
                        reason!=null&&reason.startsWith("selected_research_source")?"A selected research capture is missing or changed. Reopen the research board to review the selection.":
                        "The local model could not finish. Your message is retained; you can retry.";
                    save(app);changed();
                });
            }
        });
    }
    private boolean canOperate(AssistantConversation owner,AssistantConversation.Message message){
        return !busy()&&conversation==owner&&owner.messages.contains(message)&&message.role.equals("assistant")&&message.state.equals("completed")&&!message.visual;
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
        boolean windows=WindowsMaintenance.TARGET.equals(initial.appPackage);
        actionBusy=true;owner.revision++;status=windows?"Checking Windows storage operation":"Checking signed capability";changed();
        work.execute(()->{
            AssistantActionRecord observed=initial;
            boolean invoking=false;
            try{
                AssistantCapabilities.validate(app,proposal);
                if(windows){
                    invoking=true;
                    JSONObject evidence=WindowsMaintenance.execute(app,initial.action,proposal.getJSONObject("payload"));
                    String data=WindowsMaintenance.evidence(initial.action,evidence);
                    observed=initial.submitted("dispatched").observed(evidence.getBoolean("ok")?"completed":"partial")
                        .withData(data);
                    finishAction(app,owner,message,observed);
                    return;
                }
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
                else if(windows&&failure instanceof WindowsControlClient.WindowsRequestFailure){
                    WindowsControlClient.WindowsRequestFailure refused=(WindowsControlClient.WindowsRequestFailure)failure;
                    if(refused.status>=400&&refused.status<500)
                        observed=initial.submitted("dispatched").observed("refused").withData(refused.getMessage());
                }
            }
            finishAction(app,owner,message,observed);
        });
    }
    void recheck(Context context,AssistantConversation owner,AssistantConversation.Message message){
        if(!canOperate(owner,message)||message.actionRecord==null)return;
        Context app=context.getApplicationContext();AssistantActionRecord initial=message.actionRecord;
        if(WindowsMaintenance.TARGET.equals(initial.appPackage))return;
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
            status=WindowsMaintenance.TARGET.equals(observed.appPackage)?
                ("outcome_unknown".equals(observed.observation)?"Windows outcome uncertain. Inspect again before cleanup.":
                    "Windows operation "+observed.observation.replace('_',' ')):
                "Provider observation: "+observed.observation+". Output verification remains separate.";
            save(app);changed();
        });
    }
    void importPdf(Context context,android.net.Uri uri,String project,int first,int last){
        if(busy()||!project.equals(conversation.project))return;
        Context app=context.getApplicationContext();
        actionBusy=true;status="Extracting selected PDF pages locally";changed();
        work.execute(()->{
            String outcome;
            try{
                ProjectSourceText source=AssistantPdfImport.extract(app,uri,first,last);
                ControlAssistantMemory.importProjectSource(app,project,source);
                outcome="Encrypted PDF text available: "+source.name+
                    ". Only extracted text is searchable; images and diagrams have not been analyzed.";
            }catch(Exception failure){
                String reason=failure.getMessage();
                if("no_extractable_text".equals(reason))outcome="No extractable text on the selected pages. Image-only pages require a vision or OCR engine.";
                else if("pdf_text_budget".equals(reason))outcome="Selected text exceeds the import budget. Choose a smaller page range.";
                else outcome="PDF not imported. Check document size, encryption, page range and local storage.";
            }
            String report=outcome;
            main.post(()->{actionBusy=false;status=report;changed();});
        });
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
