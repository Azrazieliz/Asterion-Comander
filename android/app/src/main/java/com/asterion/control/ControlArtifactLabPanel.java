package com.asterion.control;
import android.app.Activity;
import android.app.AlertDialog;
import android.widget.EditText;
import android.widget.LinearLayout;
import android.os.CancellationSignal;
import org.json.JSONArray;
import org.json.JSONObject;
import java.util.UUID;
import java.util.concurrent.Executor;
import java.util.function.BooleanSupplier;
import java.util.function.Consumer;
/** Optional actual static source-free laboratory on existing paired worker.
 * Explicit owner path + SHA and intended ordinary artifact objective; no
 * generic command/path browser, binary execution, source reconstruction or
 * behavioral compatibility certification. Existing worker owner roots apply. */
final class ControlArtifactLabPanel implements AutoCloseable{
    private final Activity owner;private final Executor work;private final BooleanSupplier active;private final Consumer<String> notice;private final ControlCognitionRuntime runtime;
    private CancellationSignal stop;private boolean busy;
    ControlArtifactLabPanel(Activity owner,Executor work,BooleanSupplier active,Consumer<String> notice,ControlCognitionRuntime runtime){this.owner=owner;this.work=work;this.active=active;this.notice=notice;this.runtime=runtime;}
    void open(){if(busy)return;new AlertDialog.Builder(owner).setTitle("Read-only paired artifact laboratory").setItems(new String[]{"Analyze an exact ordinary PE/ELF artifact","Compare two exact ordinary PE/ELF artifacts"},(d,w)->entry(w==1)).setNegativeButton("Cancel",null).show();}
    private EditText field(LinearLayout content,String hint){EditText field=new EditText(owner);field.setHint(hint);content.addView(field);return field;}
    private void entry(boolean pair){LinearLayout fields=new LinearLayout(owner);fields.setOrientation(LinearLayout.VERTICAL);fields.setPadding(24,12,24,12);
        EditText path=field(fields,"Owner-authorized paired worker artifact path"),sha=field(fields,"Exact SHA-256"),second=pair?field(fields,"Second owner-authorized artifact path"):null,secondSha=pair?field(fields,"Exact second SHA-256"):null,objective=field(fields,pair?"What interface compatibility question?":"Natural objective, or name an observed exported function");
        new AlertDialog.Builder(owner).setTitle(pair?"Review exact artifact comparison":"Review exact static artifact objective").setMessage("Select only legitimate ordinary artifacts you own or are authorized to inspect. The paired worker's existing allowed roots and exact SHA checks apply. No binary will execute; source code or behavioral compatibility cannot be guaranteed.").setView(fields).setNegativeButton("Cancel",null).setPositiveButton("Read exact artifact evidence",(d,w)->{
            try{JSONObject first=pin(path.getText().toString(),sha.getText().toString());String goal=objective.getText().toString().trim();if(goal.isEmpty())throw new IllegalArgumentException("original objective");JSONObject right=pair?pin(second.getText().toString(),secondSha.getText().toString()):null;run(first,right,goal);}catch(Exception invalid){notice.accept("Provide exact authorized artifact path, SHA-256 and analysis objective.");}
        }).show();}
    private JSONObject pin(String path,String sha)throws Exception{path=path.trim();sha=sha.trim().toLowerCase(java.util.Locale.ROOT);if(path.isEmpty()||path.length()>2048||!NexusLibraryProtocol.sha(sha))throw new SecurityException("exact owner artifact pin required");return new JSONObject().put("path",path).put("expected_sha256",sha);}
    private void check(String paired,CancellationSignal cancel)throws Exception{cancel.throwIfCanceled();if(!paired.equals(ControlIntegrationServices.pairedScope(owner)))throw new SecurityException("paired artifact scope changed");}
    private void run(JSONObject first,JSONObject right,String objective){busy=true;stop=new CancellationSignal();CancellationSignal cancel=stop;work.execute(()->{try{
        String paired=ControlIntegrationServices.pairedScope(owner),root="reviewed-paired-artifact:"+UUID.randomUUID();check(paired,cancel);JSONObject observation;
        if(right!=null){
            JSONObject report=ControlIntegrationServices.artifactCompatibility(owner,new JSONObject().put("left",first).put("right",right));check(paired,cancel);
            observation=runtime.execute(new JSONObject().put("operation","cognition.integration.artifact.observe").put("sourceRoot",root).put("leftSha256",first.getString("expected_sha256")).put("rightSha256",right.getString("expected_sha256")).put("workerReport",report));
        }else{
            JSONObject structure=ControlIntegrationServices.artifactInspect(owner,first);check(paired,cancel);
            JSONObject plan=runtime.execute(new JSONObject().put("operation","cognition.integration.artifact.plan").put("expectedSha256",first.getString("expected_sha256")).put("objective",objective).put("workerReport",structure));check(paired,cancel);
            if(!"planned-exact-static-window".equals(plan.opt("state"))){failed("The exact source structure did not establish one bounded executable window. "+plan.optString("reason"));return;}
            if(!first.getString("expected_sha256").equals(plan.opt("originalArtifactSha256"))||!Boolean.FALSE.equals(plan.opt("targetExecutionAuthorized"))||!Boolean.FALSE.equals(plan.opt("externalEffectsAuthorized")))throw new SecurityException("exact artifact window authority changed");
            JSONObject request=plan.getJSONObject("workerRequest");if(!first.getString("expected_sha256").equals(request.opt("expectedSha256")))throw new SecurityException("artifact planned identity changed");JSONObject exact=new JSONObject().put("path",first.getString("path")).put("expected_sha256",first.getString("expected_sha256")).put("section",request.getInt("section")).put("offset",request.getLong("offset")).put("length",request.getInt("length")).put("entry_addresses",request.getJSONArray("entry_addresses"));
            JSONObject report=ControlIntegrationServices.artifactGraph(owner,exact);check(paired,cancel);
            observation=runtime.execute(new JSONObject().put("operation","cognition.integration.artifact.observe").put("expectedSha256",first.getString("expected_sha256")).put("sourceRoot",root).put("workerReport",report));
        }
        check(paired,cancel);JSONObject source=observation.getJSONObject("reviewedSource");
        if(!"asterion.control.native-artifact-evidence/1".equals(observation.opt("schema"))||!"observed".equals(observation.opt("state"))||!root.equals(source.opt("sourceRoot"))||!NexusLibraryProtocol.sha(source.optString("sourceRevision"))||!NexusLibraryProtocol.hash(source.getString("text").getBytes(java.nio.charset.StandardCharsets.UTF_8)).equals(source.opt("sourceSha256"))||!Boolean.FALSE.equals(observation.opt("targetExecuted"))||!Boolean.FALSE.equals(observation.opt("sourceRecovered"))||!Boolean.FALSE.equals(observation.opt("compatibilityCertified"))||!Boolean.FALSE.equals(observation.opt("externalEffectsAuthorized")))throw new SecurityException("verified native static artifact evidence required");
        String id="paired-artifact-observation:"+UUID.randomUUID();JSONObject result=runtime.answerTextJob(new JSONObject().put("text",objective).put("language","auto").put("objectiveId",id).put("requestId",id).put("conversation_id",id).put("project","Control").put("reviewedSources",new JSONArray().put(source)),()->{try{check(paired,cancel);return false;}catch(Exception revoked){return true;}});
        check(paired,cancel);JSONObject ground=result.optJSONObject("grounding"),reviewed=result.optJSONObject("reviewedEvidence");JSONArray receipts=reviewed==null?null:reviewed.optJSONArray("sourceReceipts");JSONObject receipt=receipts==null||receipts.length()!=1?null:receipts.optJSONObject(0);
        String rendered;if("volatile-history-disabled".equals(result.opt("retention"))&&receipt!=null&&root.equals(receipt.opt("sourceRoot"))&&source.getString("sourceRevision").equals(receipt.opt("sourceRevision"))&&source.getString("sourceSha256").equals(receipt.opt("sourceSha256"))&&ground!=null&&Boolean.FALSE.equals(ground.opt("worldEffectsExecuted")))rendered=ControlCognitivePresentation.interaction(result).text();else rendered="Natural interpretation was not established; exact structural findings below.";
        String evidence=source.getString("text"),output=rendered+"\n\n"+evidence.split("\\n",2)[0]+"\nNo original source or dynamic compatibility was established.";
        owner.runOnUiThread(()->{busy=false;if(active.getAsBoolean()&&!cancel.isCanceled())new AlertDialog.Builder(owner).setTitle("Exact bounded static artifact evidence").setMessage(output).setNeutralButton("Exact evidence",(d,w)->{if(active.getAsBoolean()&&!cancel.isCanceled())new AlertDialog.Builder(owner).setTitle("Original structural evidence").setMessage(evidence).setPositiveButton("Done",null).show();}).setPositiveButton("Done",null).show();});
    }catch(Exception invalid){failed("Exact paired static artifact evidence could not be established. No binary was executed.");}});}
    private void failed(String text){owner.runOnUiThread(()->{busy=false;if(active.getAsBoolean())notice.accept(text);});}
    void suspendActive(){if(stop!=null)stop.cancel();}
    @Override public void close(){suspendActive();busy=false;stop=null;}
}
