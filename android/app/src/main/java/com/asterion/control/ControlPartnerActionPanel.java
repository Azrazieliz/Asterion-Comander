package com.asterion.control;

import android.app.Activity;
import android.app.AlertDialog;
import android.widget.EditText;
import org.json.JSONArray;
import org.json.JSONObject;
import java.nio.charset.StandardCharsets;
import java.util.ArrayList;
import java.util.HashSet;
import java.util.Set;
import java.util.UUID;
import java.util.concurrent.Executor;
import java.util.concurrent.atomic.AtomicBoolean;
import java.util.function.BooleanSupplier;
import java.util.function.Consumer;

/** Direct owner-directed use of one currently signed typed observation
 * capability. Reuses the existing exact partner dispatch/receipt journal.
 * No general action grant, automatic follow-up or independent truth claim. */
final class ControlPartnerActionPanel {
    private final Activity owner;private final Executor work;private final BooleanSupplier active;private final Consumer<String> notice;
    private ControlPartnerActionPanel(Activity owner,Executor work,BooleanSupplier active,Consumer<String> notice){this.owner=owner;this.work=work;this.active=active;this.notice=notice;}
    static boolean eligible(JSONObject pack,JSONObject row){
        try{
            String pkg=pack.getString("package"),action=row.getString("name");JSONObject typed=row.getJSONObject("typed_contract");
            // Dedicated Nexus/Downloader/preferences and Rounder grant routes
            // remain with their explicit original owner-scope controls. This
            // surface only admits scoped observation declarations.
            return !"com.asterion.nexus".equals(pkg)&&!(RounderInventoryContract.PACKAGE.equals(pkg)&&Set.of(RounderInventoryContract.META,RounderInventoryContract.PAGE).contains(action))
                &&!NexusPreferenceWire.reviewed(pkg,action)&&!PartnerDispatchPolicy.nexusDownloader(pkg,action)&&pack.optBoolean("ok")&&pack.optBoolean("owner_approved")&&pack.optBoolean("capabilities_available")&&NexusLibraryProtocol.sha(pack.optString("authority_revision"))
                &&AppBridge.uniqueAction(pack.getJSONArray("actions"),action)&&"observation".equals(PartnerTypedContract.sanitize(typed).opt("effect_class"));
        }catch(Exception unsupported){return false;}
    }
    private record Scope(String pkg,String action,String revision,JSONObject contract,JSONObject payload,String payloadSha){}
    private boolean current(){return active.getAsBoolean()&&!owner.isFinishing()&&!owner.isDestroyed();}
    private static JSONObject inputShape(JSONObject schema)throws Exception{
        String type=schema.getString("type");if("object".equals(type)){
            JSONObject fields=schema.getJSONObject("properties"),out=new JSONObject();JSONArray required=schema.getJSONArray("required");Set<String> needed=new HashSet<>();for(int i=0;i<required.length();i++)needed.add(required.getString(i));
            for(var keys=fields.keys();keys.hasNext();){String k=keys.next();JSONObject member=inputShape(fields.getJSONObject(k));if(!needed.contains(k))member.put("optional",true);out.put(k,member);}
            return new JSONObject().put("kind","record").put("fields",out);
        }
        if("array".equals(type))return new JSONObject().put("kind","array").put("item",inputShape(schema.getJSONObject("items")));
        if(!Set.of("integer","number","boolean","string","null").contains(type))throw new SecurityException("Unsupported signed input type");return new JSONObject().put("kind",type);
    }
    static void show(Activity owner,Executor work,BooleanSupplier active,Consumer<String> notice,JSONObject pack,JSONObject row){
        var panel=new ControlPartnerActionPanel(owner,work,active,notice);try{if(!panel.current()||!eligible(pack,row))throw new SecurityException("No eligible signed original observation");panel.inputs(pack,row);}catch(Exception unavailable){notice.accept("The exact signed typed observation is no longer available.");}
    }
    private void inputs(JSONObject pack,JSONObject row)throws Exception{
        String pkg=pack.getString("package"),action=row.getString("name"),revision=pack.getString("authority_revision");JSONObject typed=PartnerTypedContract.sanitize(row.getJSONObject("typed_contract"));ControlSkillInputForm form=new ControlSkillInputForm(owner,inputShape(typed.getJSONObject("input")));
        AlertDialog dialog=new AlertDialog.Builder(owner).setTitle("Prepare "+action).setMessage(pkg+" · provider-declared observation. Only explicitly entered values are sent. The signed input bounds and allowed values are checked before review.\n"+typed.getJSONObject("input").toString(2)).setView(form.view()).setNegativeButton("Cancel",null).setPositiveButton("Review exact request",null).create();
        dialog.show();dialog.getButton(AlertDialog.BUTTON_POSITIVE).setOnClickListener(v->{try{
            if(!current())return;JSONObject payload=form.reviewedInputs();if(!PartnerTypedContract.accepts(typed.getJSONObject("input"),payload)||!NexusPreferenceWire.payloadFits(pkg,action,payload.toString()))throw new SecurityException("Input does not meet the signed contract");
            Scope scope=new Scope(pkg,action,revision,typed,new JSONObject(payload.toString()),NexusLibraryProtocol.hash(payload.toString().getBytes(StandardCharsets.UTF_8)));dialog.dismiss();review(scope);
        }catch(Exception invalid){notice.accept("Enter exact values matching the signed input bounds and allowed values.");}});
    }
    private void review(Scope scope){
        AtomicBoolean once=new AtomicBoolean();
        new AlertDialog.Builder(owner).setTitle("Authorize this one partner observation?").setMessage(scope.pkg()+" / "+scope.action()+"\nExact signed authority: "+scope.revision()+"\nDeclared effect: observation (provider declaration, not independent proof).\n\nExact data to send:\n"+scope.payload()+"\n\nThe installed owning app receives this one request locally. It determines its actual result. No further operation or public transmission is authorized by Control.")
            .setNegativeButton("Cancel",null).setPositiveButton("Authorize once",(d,w)->{if(current()&&once.compareAndSet(false,true))invoke(scope);}).show();
    }
    private void validate(Scope scope)throws Exception{
        if(!current())throw new SecurityException("Partner review retired");
        JSONObject fresh=AppBridge.capabilities(owner,scope.pkg());JSONArray actions=fresh.getJSONArray("actions");JSONObject action=null;
        if(!scope.revision().equals(fresh.opt("authority_revision")))throw new SecurityException("Signed partner authority changed");
        for(int i=0;i<actions.length();i++){JSONObject row=actions.getJSONObject(i);if(scope.action().equals(row.opt("name")))action=row;}
        if(action==null||!eligible(fresh,action)||!ControlCognitiveTasks.requestSha256(scope.contract()).equals(ControlCognitiveTasks.requestSha256(action.getJSONObject("typed_contract")))||!PartnerTypedContract.accepts(scope.contract().getJSONObject("input"),scope.payload())||!scope.payloadSha().equals(NexusLibraryProtocol.hash(scope.payload().toString().getBytes(StandardCharsets.UTF_8))))throw new SecurityException("Exact signed payload or declaration changed");
    }
    private void invoke(Scope scope){String id="registry-"+UUID.randomUUID();work.execute(()->{
        JSONObject receipt=null;boolean attempted=false;try{validate(scope);if(!current())throw new SecurityException("Review retired");JSONObject request=new JSONObject().put("package",scope.pkg()).put("action",scope.action()).put("request_id",id).put("expected_authority_revision",scope.revision()).put("payload",scope.payload());attempted=true;receipt=AppBridge.invokePinned(owner,request);}catch(Exception unavailable){}
        JSONObject observed=receipt;boolean dispatched=attempted;owner.runOnUiThread(()->{if(!current())return;if(!dispatched){notice.accept("The current signed review changed; nothing was submitted.");return;}showReceipt(scope,id,observed);});
    });}
    private boolean exactEnvelope(Scope scope,String id,JSONObject receipt){return receipt!=null&&scope.pkg().equals(receipt.opt("package"))&&id.equals(receipt.opt("request_id"));}
    private JSONObject typedOutcome(Scope scope,String id,JSONObject receipt)throws Exception{
        if(!exactEnvelope(scope,id,receipt))return null;JSONObject out=receipt.optJSONObject("typed_outcome");if(out==null)return null;
        if(!"asterion.control.typed-partner-observation/1".equals(out.opt("schema"))||!scope.pkg().equals(out.opt("package"))||!scope.action().equals(out.opt("action"))||!id.equals(out.opt("requestId"))||!scope.revision().equals(out.opt("authorityRevision"))||!scope.payloadSha().equals(out.opt("originalPayloadSha256"))||!ControlCognitiveTasks.requestSha256(scope.contract()).equals(out.opt("typedContractHostPin"))||!ControlCognitiveTasks.requestSha256(scope.contract()).equals(ControlCognitiveTasks.requestSha256(out.getJSONObject("typedContract")))||!NexusLibraryProtocol.sha(out.optString("providerReceiptSha256"))||!NexusLibraryProtocol.hash(out.getString("typedResultJson").getBytes(StandardCharsets.UTF_8)).equals(out.opt("typedResultSha256"))||!Boolean.TRUE.equals(out.opt("providerReportedOnly"))||!Boolean.FALSE.equals(out.opt("independentOutcomeEvidenceEstablished"))||!Boolean.FALSE.equals(out.opt("externalEffectsAuthorized")))throw new SecurityException("Exact original typed result changed");
        return out;
    }
    private void showReceipt(Scope scope,String id,JSONObject receipt){
        if(!current())return;boolean exact=exactEnvelope(scope,id,receipt);String status=exact?receipt.optString("status","outcome_unknown"):"outcome_unknown";JSONObject typed=null;try{typed=typedOutcome(scope,id,receipt);}catch(Exception changed){}
        String text=scope.pkg()+" / "+scope.action()+"\nRequest ID: "+id+"\nProvider status: "+status+"\n"+(typed==null?"No verified typed original result is available.":"Actual typed provider result is available for separate field selection.")+"\nProvider-reported status is not independently verified world truth. An uncertain submission is never replayed.";
        AlertDialog.Builder dialog=new AlertDialog.Builder(owner).setTitle("Original partner receipt").setMessage(text).setNegativeButton("Done",null).setNeutralButton("Recheck exact status",(d,w)->recheck(scope,id));
        if(typed!=null)dialog.setPositiveButton("Review result fields",(d,w)->reviewFields(scope,id));
        dialog.show();
    }
    private void recheck(Scope scope,String id){if(!current())return;work.execute(()->{JSONObject receipt=null;try{validate(scope);receipt=AppBridge.operation(owner,scope.pkg(),id,false);}catch(Exception unavailable){}JSONObject result=receipt;owner.runOnUiThread(()->showReceipt(scope,id,result));});}
    private JSONObject observedTyped(Scope scope,String id)throws Exception{validate(scope);JSONObject receipt=AppBridge.operation(owner,scope.pkg(),id,false),out=typedOutcome(scope,id,receipt);if(out==null)throw new SecurityException("Exact original typed result not currently available");return out;}
    private void reviewFields(Scope scope,String id){if(!current())return;work.execute(()->{try{
        JSONObject outcome=observedTyped(scope,id);ControlCognitionRuntime runtime=ControlCognitionRuntime.get(owner);JSONObject preview=ControlTypedToolEvidence.preview(outcome,runtime::execute);
        if(!"review-typed-partner-result-fields".equals(preview.opt("state"))||!Boolean.TRUE.equals(preview.opt("providerReportedOnly"))||!Boolean.FALSE.equals(preview.opt("externalEffectsAuthorized"))||!NexusLibraryProtocol.sha(preview.optString("scopeDigest")))throw new SecurityException("Exact native typed field review unavailable");JSONArray choices=preview.getJSONArray("choices");
        String[] labels=new String[choices.length()];boolean[] checked=new boolean[labels.length];for(int i=0;i<labels.length;i++){JSONObject c=choices.getJSONObject(i);labels[i]=c.getString("originalPointer")+" · "+c.getJSONObject("declaredShape").optString("type");}
        owner.runOnUiThread(()->{if(!current())return;if(labels.length==0){notice.accept("No actual typed result fields are available.");return;}new AlertDialog.Builder(owner).setTitle("Select exact provider-reported fields").setMultiChoiceItems(labels,checked,(d,i,on)->checked[i]=on).setNegativeButton("Cancel",null).setPositiveButton("Ask about selected",(d,w)->{JSONArray pins=new JSONArray();for(int i=0;i<checked.length;i++)if(checked[i])pins.put(choices.optJSONObject(i).optString("fieldDigest"));if(pins.length()>0)question(scope,id,outcome,preview.optString("scopeDigest"),pins);}).show();});
    }catch(Exception unavailable){owner.runOnUiThread(()->{if(current())notice.accept("The exact typed provider result is not currently available.");});}});}
    private void question(Scope scope,String id,JSONObject original,String fieldScope,JSONArray pins){
        if(!current())return;EditText input=new EditText(owner);input.setHint("Ask about the selected fields");new AlertDialog.Builder(owner).setTitle("Ask locally about the original receipt").setMessage("Only the selected actual provider-reported fields will enter a transient native conversation. Current original receipt identity is rechecked; no operation is repeated or new action authorized.").setView(input).setNegativeButton("Cancel",null).setPositiveButton("Ask",(d,w)->{String question=input.getText().toString().strip();if(!question.isBlank()&&current())ask(scope,id,original,fieldScope,pins,question);}).show();
    }
    private void ask(Scope scope,String id,JSONObject original,String fieldScope,JSONArray pins,String question){work.execute(()->{try{
        JSONObject outcome=observedTyped(scope,id);String originalPin=ControlCognitiveTasks.requestSha256(original);if(!originalPin.equals(ControlCognitiveTasks.requestSha256(outcome)))throw new SecurityException("Original observation changed before reasoning");
        ControlCognitionRuntime runtime=ControlCognitionRuntime.get(owner);JSONObject projection=runtime.execute(new JSONObject().put("operation","cognition.integration.typed_partner.project_outcome").put("typedOutcome",outcome).put("scopeDigest",fieldScope).put("selectedFieldDigests",pins));
        String raw=projection.getString("selectedProjectionJson"),root=projection.getString("sourceRoot"),revision=outcome.getString("typedResultSha256");
        if(!"selected-typed-partner-outcome-projection".equals(projection.opt("state"))||!fieldScope.equals(projection.opt("scopeDigest"))||!id.equals(projection.opt("requestId"))||!scope.pkg().equals(projection.opt("package"))||!scope.revision().equals(projection.opt("authorityRevision"))||!revision.equals(projection.opt("originalTypedResultSha256"))||!ControlCognitiveTasks.requestSha256(new JSONObject().put("pins",pins)).equals(ControlCognitiveTasks.requestSha256(new JSONObject().put("pins",projection.getJSONArray("selectedFieldDigests"))))||!root.matches("reviewed-typed-partner:[a-f0-9]{64}")||!NexusLibraryProtocol.hash(raw.getBytes(StandardCharsets.UTF_8)).equals(projection.opt("selectedProjectionSha256"))||!Boolean.TRUE.equals(projection.opt("providerReportedOnly"))||!Boolean.FALSE.equals(projection.opt("independentOutcomeEvidenceEstablished"))||!Boolean.FALSE.equals(projection.opt("newRetentionAuthorityGranted"))||!Boolean.FALSE.equals(projection.opt("externalEffectsAuthorized")))throw new SecurityException("Exact reviewed native provider field projection unavailable");
        String text="Actual selected typed provider-reported fields, not independent world truth. No action authorization. Original request "+id+", partner "+scope.pkg()+", exact result SHA-256 "+revision+".\n"+raw;String sha=NexusLibraryProtocol.hash(text.getBytes(StandardCharsets.UTF_8));JSONObject source=new JSONObject().put("kind","document").put("sourceRoot",root).put("sourceRevision",revision).put("sourceSha256",sha).put("text",text);String invocation="registry-receipt-"+UUID.randomUUID();
        JSONObject answer=runtime.answerTextJob(new JSONObject().put("operation","cognition.interact").put("text",question).put("language","auto").put("project","Control").put("conversation_id",invocation).put("objectiveId",invocation).put("requestId",invocation).put("reviewedSources",new JSONArray().put(source)),()->!current());
        if(!originalPin.equals(ControlCognitiveTasks.requestSha256(observedTyped(scope,id))))throw new SecurityException("Original observation changed during reasoning");
        JSONObject evidence=answer.getJSONObject("reviewedEvidence"),grounding=answer.getJSONObject("grounding");JSONArray receipts=evidence.getJSONArray("sourceReceipts");JSONObject receipt=receipts.length()==1?receipts.getJSONObject(0):null;if(!"volatile-history-disabled".equals(answer.opt("retention"))||evidence.optInt("sourcesIntegrated")!=1||receipt==null||!root.equals(receipt.opt("sourceRoot"))||!revision.equals(receipt.opt("sourceRevision"))||!sha.equals(receipt.opt("sourceSha256"))||!Boolean.FALSE.equals(grounding.opt("worldEffectsExecuted")))throw new SecurityException("Actual transient selected provider evidence not integrated");
        String display=ControlCognitivePresentation.interaction(answer).text();owner.runOnUiThread(()->{if(current())new AlertDialog.Builder(owner).setTitle("Answer from original typed provider fields").setMessage(display+"\n\nOriginal request: "+id+"\nSelected result projection SHA-256: "+projection.optString("selectedProjectionSha256")+"\nProvider-reported evidence only; no action repeated or new authority established.").setPositiveButton("Done",null).show();});
    }catch(Exception unavailable){owner.runOnUiThread(()->{if(current())notice.accept("The exact original provider evidence or local native answer could not be established. No action was repeated.");});}});}
}
