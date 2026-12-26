package com.asterion.control;

import android.app.Activity;
import android.app.AlertDialog;
import android.content.Intent;
import android.net.Uri;
import org.json.JSONObject;
import org.json.JSONArray;
import java.io.InputStream;
import java.util.Arrays;
import java.util.UUID;
import java.util.concurrent.ExecutorService;
import java.util.function.BooleanSupplier;
import java.util.function.Consumer;
import java.util.function.IntSupplier;

/** Transient static inspection of owner-selected originals. No file or code execution. */
final class ControlBinaryInspectionPanel {
    interface Result{void show(String title,JSONObject report,String preview);}
    private static final int MAX_BYTES=32<<20;
    private final Activity owner;
    private final ExecutorService work;
    private final IntSupplier allocate;
    private final BooleanSupplier active;
    private final Consumer<String> notice;
    private final Result result;
    private int pending=-1;
    private boolean compare,busy;
    private Uri baseline;
    private String originalObjective="";
    private volatile boolean cancelled;
    private volatile String requestId;
    ControlBinaryInspectionPanel(Activity owner,ExecutorService work,IntSupplier allocate,BooleanSupplier active,Consumer<String> notice,Result result){
        this.owner=owner;this.work=work;this.allocate=allocate;this.active=active;this.notice=notice;this.result=result;
    }
    boolean pending(){return pending>=0||busy;}
    void start(){
        if(pending())return;
        if(!NativeControlKernel.available()){notice.accept("The native analysis engine is unavailable.");return;}
        android.widget.EditText objective=new android.widget.EditText(owner);objective.setHint("What do you want to understand? (optional)");
        new AlertDialog.Builder(owner).setTitle("Inspect software").setMessage("Read and compare software you choose: ELF, Windows PE, DEX or APK/ZIP. Static evidence only; files remain unchanged.").setView(objective)
            .setNegativeButton("Cancel",null).setNeutralButton("Compare two files",(d,w)->{originalObjective=objective.getText().toString();compare=true;baseline=null;pick();})
            .setPositiveButton("Inspect one file",(d,w)->{originalObjective=objective.getText().toString();compare=false;baseline=null;pick();}).show();
    }
    private void pick(){
        try{
            pending=allocate.getAsInt();
            owner.startActivityForResult(new Intent(Intent.ACTION_OPEN_DOCUMENT).setType("*/*").addCategory(Intent.CATEGORY_OPENABLE)
                  .addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION),pending);
        }catch(RuntimeException e){retire();notice.accept("No document picker is available.");}
    }
    boolean receive(int code,int status,Intent data){
        if(pending<0||code!=pending)return false;
        pending=-1;
        Uri uri=data==null?null:data.getData();
        if(status!=Activity.RESULT_OK||uri==null){retire();return true;}
        if(compare&&baseline==null){baseline=uri;notice.accept("Select the second file to compare.");pick();return true;}
        Uri first=compare?baseline:uri;Uri second=compare?uri:null;baseline=null;
        inspect(first,second);return true;
    }
    private byte[] read(Uri uri,int limit)throws Exception{
        if(cancelled||Thread.currentThread().isInterrupted())throw new InterruptedException();
        try(InputStream input=owner.getContentResolver().openInputStream(uri)){
            if(input==null)throw new IllegalStateException("File unavailable.");
            byte[] raw=input.readNBytes(limit+1);
            if(raw.length==0||raw.length>limit){Arrays.fill(raw,(byte)0);throw new IllegalStateException("The selected file exceeds this device's available static-analysis memory budget (maximum 32 MiB per file).");}
            return raw;
        }
    }
    private void inspect(Uri first,Uri second){
        busy=true;cancelled=false;String goal=originalObjective;originalObjective="";
        notice.accept("Inspecting original software bytes…");
        try{work.execute(()->{
            byte[] a=null,b=null;String id="binary-"+UUID.randomUUID();
            try{
                long heap=ProjectSourceText.availableHeap();
                int limit=(int)Math.min(MAX_BYTES,Math.max(0,(heap-(32L<<20))/(second==null?6:12)));
                if(limit<1)throw new IllegalStateException("Not enough available memory for binary analysis.");
                a=read(first,limit);if(second!=null)b=read(second,limit);
                String ap=NexusLibraryProtocol.hash(a),bp=b==null?"":NexusLibraryProtocol.hash(b);
                NativeControlKernel.call(new JSONObject().put("operation","foundation.prepare").put("requestId",id));
                requestId=id;
                if(cancelled||Thread.currentThread().isInterrupted())throw new InterruptedException();
                JSONObject report=NativeControlKernel.callArtifactHost(a,ap,b,bp,goal,id);
                if(cancelled||!ap.equals(report.opt("originalSha256"))||b!=null&&!bp.equals(report.opt("candidateSha256"))
                    ||!Boolean.FALSE.equals(report.opt("executed"))||!Boolean.FALSE.equals(report.opt("externalEffectsAuthorized")))
                    throw new IllegalStateException("Exact original analysis was not established.");
                boolean comparison=b!=null;String preview=preview(report,comparison);
                owner.runOnUiThread(()->{busy=false;if(active.getAsBoolean()&&!cancelled){notice.accept("");result.show(comparison?"Software comparison":"Software inspection",report,preview);}});
            }catch(Exception|LinkageError failure){
                String message=failure instanceof InterruptedException?"Inspection stopped.":failure.getMessage();
                owner.runOnUiThread(()->{busy=false;if(active.getAsBoolean()&&!cancelled)notice.accept(message==null?"Static inspection unavailable.":message);});
            }finally{
                requestId=null;
                try{NativeControlKernel.call(new JSONObject().put("operation","foundation.release").put("requestId",id));}catch(Exception ignored){}
                if(a!=null)Arrays.fill(a,(byte)0);if(b!=null)Arrays.fill(b,(byte)0);
            }
        });}catch(java.util.concurrent.RejectedExecutionException e){retire();}
    }
    private static String preview(JSONObject report,boolean compare){
        JSONObject original=report.optJSONObject(compare?"original":"analysis");
        StringBuilder text=new StringBuilder("Observed from exact original bytes. No program executed.\n\n");
        describe(text,original);
        JSONObject reconstruction=report.optJSONObject("sourceEquivalentCandidate");if(reconstruction!=null){text.append("\nSource-equivalent scalar candidate\n").append(reconstruction.optString("originalSymbol","Exact function selection required")).append(" · ").append(reconstruction.optString("state")).append('\n');JSONArray files=reconstruction.optJSONArray("generatedFiles");if(files!=null&&files.length()>0)text.append(files.length()).append(" generated source file(s) in full evidence. Source-language identity and actual original target execution remain unestablished.\n");else text.append(reconstruction.optString("reason","Select a uniquely observed symbol from the original report.")).append('\n');}
        if(compare){text.append("\nCandidate\n");describe(text,report.optJSONObject("candidate"));
            JSONObject delta=report.optJSONObject("observedCompatibility");
            if(delta!=null){JSONObject changes=delta.optJSONObject("observedInterfaceChanges");text.append("\nInterface changes\n");
                if(changes!=null)for(String key:new String[]{"imports","exports","linkedLibraries","sections","classes"}){
                    JSONObject row=changes.optJSONObject(key);if(row==null)continue;
                    text.append(key).append(": +").append(row.optJSONArray("addedOriginalNames").length()).append(" / −").append(row.optJSONArray("removedOriginalNames").length()).append('\n');
                }
            }
        }
        JSONObject goal=report.optJSONObject(compare?"originalGoalEvidence":"goalEvidence");
        if(goal!=null){
            text.append("\nRelevant source observations for: ").append(goal.optString("originalObjective")).append('\n');
            org.json.JSONArray candidates=goal.optJSONArray("rankedCandidates");
            if(candidates!=null)for(int i=0;i<Math.min(candidates.length(),12);i++){
                JSONObject row=candidates.optJSONObject(i);if(row==null)continue;
                text.append("• ").append(row.optString("name")).append(" · ").append(row.optString("kind")).append('\n');
            }
            org.json.JSONArray unresolved=goal.optJSONArray("unrepresentedObjectiveTerms");
            if(unresolved!=null&&unresolved.length()>0)text.append("Remaining unresolved objective terms: ").append(unresolved.toString()).append('\n');
        }
        text.append("\nStatic observations are not proof of runtime behavior or compatibility.\nOriginal SHA-256: ").append(report.optString("originalSha256"));
        if(compare)text.append("\nCandidate SHA-256: ").append(report.optString("candidateSha256"));
        return text.toString();
    }
    private static void describe(StringBuilder text,JSONObject a){
        if(a==null)return;text.append("Format: ").append(a.optString("format","Unknown")).append('\n');
        for(String key:new String[]{"sections","linkedLibraries","imports","exports","classes","methods","definedCodeItems","staticInvokeReferences","entries","boundedNestedAnalysis"}){
            org.json.JSONArray rows=a.optJSONArray(key);if(rows!=null)text.append(key).append(": ").append(rows.length()).append(" observed rows\n");
        }
        JSONObject flow=a.optJSONObject("sourceBoundControlTransferDecode");if(flow!=null)text.append("Function ranges: ").append(flow.optInt("actualFunctionSymbolRangesAnalyzed")).append('\n');
    }
    void suspendActive(){if(pending<0&&busy)stop();}
    void close(){stop();pending=-1;baseline=null;}
    private void stop(){cancelled=true;String id=requestId;if(id!=null)try{NativeControlKernel.call(new JSONObject().put("operation","foundation.cancel").put("requestId",id));}catch(Exception ignored){}}
    private void retire(){pending=-1;baseline=null;originalObjective="";busy=false;cancelled=true;}
}
