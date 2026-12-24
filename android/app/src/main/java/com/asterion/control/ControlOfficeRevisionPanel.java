package com.asterion.control;
import android.app.Activity;
import android.app.AlertDialog;
import android.content.Intent;
import android.net.Uri;
import android.os.CancellationSignal;
import android.provider.DocumentsContract;
import android.widget.EditText;
import org.json.JSONArray;
import org.json.JSONObject;
import java.io.InputStream;
import java.io.OutputStream;
import java.util.Arrays;
import java.util.UUID;
import java.util.concurrent.Executor;
import java.util.function.BooleanSupplier;
import java.util.function.Consumer;
import java.util.function.IntSupplier;

/** One explicit Office original selection and natural revision objective:
 * native source-derived plan -> owner review -> isolated candidate -> owner
 * selects a NEW output document. No scheduler, original overwrite or
 * formula/macro/link execution. Original bytes are volatile only. */
final class ControlOfficeRevisionPanel implements AutoCloseable{
    private final Activity owner;private final Executor work;private final IntSupplier allocate;private final BooleanSupplier active;private final Consumer<String> notice;private final ControlCognitionRuntime runtime;
    private int pending=-1;private String mode,mime,sha,objective,root;private Uri originalUri;private byte[] original,candidate;private JSONObject plan;private CancellationSignal stop;private boolean busy;
    ControlOfficeRevisionPanel(Activity owner,Executor work,IntSupplier allocate,BooleanSupplier active,Consumer<String> notice,ControlCognitionRuntime runtime){this.owner=owner;this.work=work;this.allocate=allocate;this.active=active;this.notice=notice;this.runtime=runtime;}
    boolean pending(){return busy||pending>=0;}
    void start(){if(pending())return;try{mode="select";pending=allocate.getAsInt();Intent intent=new Intent(Intent.ACTION_OPEN_DOCUMENT).setType("*/*").addCategory(Intent.CATEGORY_OPENABLE).addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION).putExtra(Intent.EXTRA_MIME_TYPES,new String[]{ControlOfficeSourceProjection.XLSX,ControlOfficeSourceProjection.PPTX});owner.startActivityForResult(intent,pending);}catch(RuntimeException unavailable){retire();notice.accept("No Office original picker is available.");}}
    boolean receive(int request,int result,Intent data){if(request!=pending)return false;pending=-1;String selected=mode;mode=null;if(result!=Activity.RESULT_OK||data==null||data.getData()==null){retire();return true;}Uri uri=data.getData();
        if("select".equals(selected)){if(!"content".equals(uri.getScheme())||(data.getFlags()&Intent.FLAG_GRANT_READ_URI_PERMISSION)==0){retire();notice.accept("No exact original Office source was granted.");return true;}load(uri);}
        else if("save".equals(selected)){if(!"content".equals(uri.getScheme())||(data.getFlags()&Intent.FLAG_GRANT_WRITE_URI_PERMISSION)==0||sameDocument(originalUri,uri)){retire();notice.accept("Choose a new output document, not the original.");return true;}save(uri);}
        return true;
    }
    private static boolean sameDocument(Uri a,Uri b){if(a==null||b==null)return true;if(a.equals(b))return true;if(!java.util.Objects.equals(a.getAuthority(),b.getAuthority()))return false;try{return DocumentsContract.getDocumentId(a).equals(DocumentsContract.getDocumentId(b));}catch(RuntimeException unavailable){return true;/* cannot establish distinct output on same provider */}}
    private void load(Uri uri){busy=true;stop=new CancellationSignal();CancellationSignal cancel=stop;work.execute(()->{try{
        String type=owner.getContentResolver().getType(uri);if(!ControlOfficeSourceProjection.supports(type))throw new SecurityException("ordinary XLSX or PPTX required");
        byte[] raw;try(InputStream input=owner.getContentResolver().openInputStream(uri)){if(input==null)throw new java.io.IOException("no original stream");raw=ProjectSourceText.read(input);}cancel.throwIfCanceled();
        originalUri=uri;original=raw;mime=type;sha=NexusLibraryProtocol.hash(raw);root="owner-reviewed-office:"+sha;
        owner.runOnUiThread(()->{busy=false;if(!active.getAsBoolean()||cancel.isCanceled()){retire();return;}EditText input=new EditText(owner);input.setHint("Describe the change using the original table or slide text");
            new AlertDialog.Builder(owner).setTitle("Analyze or revise the selected Office original").setMessage("Ask about actual original workbook records, or describe a change. Native Control derives exact source targets before any candidate is constructed.").setView(input).setNegativeButton("Cancel",(d,w)->retire()).setOnCancelListener(d->retire()).setNeutralButton("Analyze original",(d,w)->{String text=input.getText().toString().trim();if(text.isEmpty()){retire();return;}objective=text;analyze();}).setPositiveButton("Prepare revision plan",(d,w)->{String text=input.getText().toString().trim();if(text.isEmpty()){retire();return;}objective=text;prepare();}).show();});
    }catch(Exception invalid){failed("The selected original Office package could not be read.");}});}
    private JSONObject request(String operation,byte[] raw,CancellationSignal cancel)throws Exception{
        cancel.throwIfCanceled();long grant=ProjectSourceText.availableHeap()/3,required=Math.multiplyExact((long)raw.length,32L);if(grant<required)throw new ProjectSourceText.ResourceLimit("original_office_revision_resources");
        JSONArray bytes=new JSONArray();for(int i=0;i<raw.length;i++){if((i&4095)==0)cancel.throwIfCanceled();bytes.put(raw[i]&255);}
        return new JSONObject().put("operation",operation).put("sourceRoot",root).put("sha256",sha).put("mime",mime).put("bytes",bytes).put("objective",objective)
            .put("grant",new JSONObject().put("memoryBytes",grant).put("work",Math.max(20_000_000L,Math.multiplyExact((long)raw.length,2048L))));
    }
    private void analyze(){busy=true;stop=new CancellationSignal();CancellationSignal cancel=stop;byte[] raw=original;work.execute(()->{try{
        JSONObject observed=ControlOfficeSourceProjection.XLSX.equals(mime)?ControlOfficeSourceProjection.analyzeSpreadsheet(root,raw,objective,runtime::execute,()->cancel.isCanceled()):null;
        String answer;
        if(observed!=null)answer=observed.getString("answer")+"\n\nExact original SHA-256: "+sha+". "+observed.getJSONArray("observationWitnesses").length()+" original source witnesses; no formula execution.";
        else{var projection=ControlOfficeSourceProjection.observe(root,mime,raw,runtime::execute,()->cancel.isCanceled());String id="reviewed-office-analysis:"+UUID.randomUUID();JSONObject source=new JSONObject().put("sourceRoot",root).put("sourceRevision",sha).put("sourceSha256",projection.textSha256()).put("kind","document").put("text",projection.text()).put("label","Owner-selected Office structural projection");
            JSONObject result=runtime.answerTextJob(new JSONObject().put("text",objective).put("language","auto").put("objectiveId",id).put("requestId",id).put("conversation_id",id).put("project","Control").put("reviewedSources",new JSONArray().put(source)),()->cancel.isCanceled());JSONObject grounding=result.optJSONObject("grounding"),reviewed=result.optJSONObject("reviewedEvidence");JSONArray receipts=reviewed==null?null:reviewed.optJSONArray("sourceReceipts");JSONObject receipt=receipts==null||receipts.length()!=1?null:receipts.optJSONObject(0);
            if(!"volatile-history-disabled".equals(result.opt("retention"))||receipt==null||!root.equals(receipt.opt("sourceRoot"))||!sha.equals(receipt.opt("sourceRevision"))||!projection.textSha256().equals(receipt.opt("sourceSha256"))||grounding==null||!Boolean.FALSE.equals(grounding.opt("worldEffectsExecuted")))throw new SecurityException("exact Office source interpretation unavailable");answer=ControlCognitivePresentation.interaction(result).text()+"\n\nExact original SHA-256: "+sha+". Structural projection only.";}
        String display=answer;owner.runOnUiThread(()->{busy=false;if(active.getAsBoolean()&&!cancel.isCanceled())new AlertDialog.Builder(owner).setTitle("Original Office analysis").setMessage(display).setPositiveButton("Done",null).show();retire();});
    }catch(Exception invalid){failed("The exact original Office analysis could not be completed. No source was modified.");}});}
    private void prepare(){busy=true;stop=new CancellationSignal();CancellationSignal cancel=stop;byte[] raw=original;work.execute(()->{try{
        JSONObject result=runtime.execute(request("cognition.integration.office.plan",raw,cancel));cancel.throwIfCanceled();JSONObject body=result.getJSONObject("body");String state=result.optString("state");
        if(!"asterion.control.office-owner-review-plan/1".equals(result.opt("schema"))||!sha.equals(body.opt("originalSha256"))||!root.equals(body.opt("sourceRoot"))||!objective.equals(body.opt("originalObjective"))||!mime.equals(body.opt("mime"))||!Boolean.TRUE.equals(result.opt("ownerReviewRequired"))||!Boolean.FALSE.equals(result.opt("candidateProduced"))||!Boolean.FALSE.equals(result.opt("externalEffectsAuthorized"))||!NexusLibraryProtocol.sha(result.optString("planSha256")))throw new SecurityException("native revised source plan not established");
        if(!"review-required".equals(state)){StringBuilder unresolved=new StringBuilder();JSONArray issues=body.optJSONArray("unresolvedObjectives");if(issues!=null)for(int i=0;i<issues.length();i++)unresolved.append(issues.getJSONObject(i).optString("reason")).append('\n');failed("Control could not identify an unambiguous original target. "+unresolved);return;}
        JSONArray edits=body.getJSONArray("edits");if(edits.length()==0)throw new SecurityException("empty revision plan");
        StringBuilder preview=new StringBuilder("Exact original SHA-256: "+sha+"\n\n");
        for(int i=0;i<edits.length();i++){JSONObject edit=edits.getJSONObject(i);if(edit.has("cell"))preview.append(edit.getString("sheet")).append(" / ").append(edit.getString("cell")).append(": ").append(edit.get("expectedValue")).append(" → ").append(edit.get("replacement"));else preview.append("Slide ").append(edit.getString("slideId")).append(" / shape ").append(edit.getString("shapeId")).append(": ").append(edit.getString("expectedText")).append(" → ").append(edit.getString("replacementText"));preview.append('\n');}
        plan=result;owner.runOnUiThread(()->{busy=false;if(!active.getAsBoolean()||cancel.isCanceled()){retire();return;}new AlertDialog.Builder(owner).setTitle("Review the exact isolated Office revision").setMessage(preview+"\nOriginal remains unchanged. No external operation or formula execution.").setNegativeButton("Cancel",(d,w)->retire()).setOnCancelListener(d->retire()).setPositiveButton("Construct candidate",(d,w)->construct()).show();});
    }catch(Exception invalid){failed("The native Office revision plan could not be established.");}});}
    private void construct(){busy=true;stop=new CancellationSignal();CancellationSignal cancel=stop;byte[] raw=original;JSONObject reviewed=plan;work.execute(()->{try{
        byte[] current;try(InputStream input=owner.getContentResolver().openInputStream(originalUri)){if(input==null)throw new java.io.IOException("source retired");current=ProjectSourceText.read(input);}try{if(!sha.equals(NexusLibraryProtocol.hash(current))||!Arrays.equals(raw,current))throw new SecurityException("original Office source changed");}finally{Arrays.fill(current,(byte)0);}
        JSONObject result=runtime.execute(request("cognition.integration.office.revise",raw,cancel).put("reviewedPlan",reviewed).put("edits",reviewed.getJSONObject("body").getJSONArray("edits")));cancel.throwIfCanceled();
        if(!"asterion.control.conventional-office-revision/1".equals(result.opt("schema"))||!"isolated-revision-created".equals(result.opt("state"))||!sha.equals(result.opt("originalSha256"))||!root.equals(result.opt("originalSource"))||!mime.equals(result.opt("mime"))||!Boolean.FALSE.equals(result.opt("originalModified"))||!Boolean.FALSE.equals(result.opt("formulaExecuted"))||!Boolean.FALSE.equals(result.opt("externalEffectsAuthorized"))||!Boolean.FALSE.equals(result.opt("publicationAuthorized")))throw new SecurityException("native isolated Office candidate not established");
        JSONArray bytes=result.getJSONArray("candidateBytes");if(bytes.length()>ProjectSourceText.availableHeap()/4)throw new ProjectSourceText.ResourceLimit("office_candidate_resource_not_admitted");byte[] artifact=new byte[bytes.length()];for(int i=0;i<artifact.length;i++){if((i&4095)==0)cancel.throwIfCanceled();int b=bytes.getInt(i);if(b<0||b>255)throw new SecurityException("invalid candidate byte");artifact[i]=(byte)b;}
        if(!NexusLibraryProtocol.hash(artifact).equals(result.opt("candidateSha256")))throw new SecurityException("candidate hash changed");candidate=artifact;
        owner.runOnUiThread(()->{busy=false;if(!active.getAsBoolean()||cancel.isCanceled()){retire();return;}String extension=ControlOfficeSourceProjection.XLSX.equals(mime)?".xlsx":".pptx";try{mode="save";pending=allocate.getAsInt();owner.startActivityForResult(new Intent(Intent.ACTION_CREATE_DOCUMENT).setType(mime).addCategory(Intent.CATEGORY_OPENABLE).addFlags(Intent.FLAG_GRANT_WRITE_URI_PERMISSION|Intent.FLAG_GRANT_READ_URI_PERMISSION).putExtra(Intent.EXTRA_TITLE,"Control-revised-"+sha.substring(0,8)+extension),pending);}catch(RuntimeException unavailable){retire();notice.accept("No new Office output location was selected.");}});
    }catch(Exception invalid){failed("An exact isolated native revision could not be constructed. The original was not changed.");}});}
    private void save(Uri output){busy=true;stop=new CancellationSignal();CancellationSignal cancel=stop;byte[] artifact=candidate;work.execute(()->{try{cancel.throwIfCanceled();if(sameDocument(originalUri,output))throw new SecurityException("original overwrite forbidden");
        try(OutputStream stream=owner.getContentResolver().openOutputStream(output,"wt")){if(stream==null)throw new java.io.IOException("output unavailable");for(int offset=0;offset<artifact.length;){cancel.throwIfCanceled();int n=Math.min(65536,artifact.length-offset);stream.write(artifact,offset,n);offset+=n;}stream.flush();}
        boolean reopened=false;try(InputStream stream=owner.getContentResolver().openInputStream(output)){if(stream!=null){NexusVerifiedStream.verify(stream,artifact.length,NexusLibraryProtocol.hash(artifact),cancel::throwIfCanceled);reopened=true;}}catch(Exception notObserved){}
        boolean verified=reopened;owner.runOnUiThread(()->{if(active.getAsBoolean())notice.accept(verified?"Revised Office document saved and reopened with exact bytes. Original unchanged.":"New Office document written. Provider byte reopening was unavailable; original unchanged.");retire();});
    }catch(Exception invalid){failed("New output could not be verified. No original Office file was overwritten.");}});}
    private void failed(String text){owner.runOnUiThread(()->{if(active.getAsBoolean())notice.accept(text);retire();});}
    void suspendActive(){if(pending<0){if(busy&&stop!=null)stop.cancel();else retire();}}
    private void retire(){if(stop!=null)stop.cancel();stop=null;busy=false;pending=-1;mode=null;if(original!=null)Arrays.fill(original,(byte)0);if(candidate!=null)Arrays.fill(candidate,(byte)0);original=null;candidate=null;plan=null;sha=null;root=null;objective=null;mime=null;originalUri=null;}
    @Override public void close(){retire();}
}
