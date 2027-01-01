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
    private byte[] pendingSourceZip;
    private AlertDialog choiceDialog;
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
        if(pendingSourceZip!=null){receiveSourceExport(status,data);return true;}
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
                owner.runOnUiThread(()->{busy=false;if(active.getAsBoolean()&&!cancelled){notice.accept("");if(comparison)result.show("Software comparison",report,preview);else offerReconstruction(first,report,preview);}});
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
    private void offerReconstruction(Uri original,JSONObject report,String preview){
        try{
            java.util.List<ControlBinaryReconstruction.Selection> choices=ControlBinaryReconstruction.selections(report);
            if(choices.isEmpty()){result.show("Software inspection",report,preview);return;}
            choiceDialog=new AlertDialog.Builder(owner).setTitle("Software inspection")
                .setMessage(preview+"\n\n"+choices.size()+" uniquely observed function or method choices available for static source reconstruction. No original program will run.")
                .setNegativeButton("Close",null).setNeutralButton("Exact report",(d,w)->result.show("Software inspection",report,preview))
                .setPositiveButton("Reconstruct source…",(d,w)->chooseFunction(original,choices)).create();choiceDialog.show();
        }catch(Exception invalid){result.show("Software inspection",report,preview);}
    }
    private void chooseFunction(Uri original,java.util.List<ControlBinaryReconstruction.Selection> choices){
        if(!active.getAsBoolean()||pending())return;
        android.widget.LinearLayout layout=new android.widget.LinearLayout(owner);layout.setOrientation(android.widget.LinearLayout.VERTICAL);
        android.widget.EditText query=new android.widget.EditText(owner);query.setSingleLine(true);query.setHint("Find observed function or method");layout.addView(query);
        android.widget.ListView list=new android.widget.ListView(owner);layout.addView(list,new android.widget.LinearLayout.LayoutParams(-1,0,1));
        // ListView recycles its rows; filtering uses exact observed identities,
        // never a guessed symbol or index derived from user-typed text.
        java.util.ArrayList<ControlBinaryReconstruction.Selection> visible=new java.util.ArrayList<>(choices);
        android.widget.ArrayAdapter<String> adapter=new android.widget.ArrayAdapter<>(owner,android.R.layout.simple_list_item_1);
        for(var s:visible)adapter.add(s.label());list.setAdapter(adapter);
        query.addTextChangedListener(new android.text.TextWatcher(){public void beforeTextChanged(CharSequence s,int st,int c,int a){}public void onTextChanged(CharSequence s,int st,int before,int count){
            String term=s.toString().toLowerCase(java.util.Locale.ROOT);visible.clear();adapter.setNotifyOnChange(false);adapter.clear();for(var candidate:choices)if(candidate.label().toLowerCase(java.util.Locale.ROOT).contains(term)){visible.add(candidate);adapter.add(candidate.label());}adapter.notifyDataSetChanged();
        }public void afterTextChanged(android.text.Editable e){}});
        AlertDialog picker=new AlertDialog.Builder(owner).setTitle("Select an observed original")
            .setView(layout).setNegativeButton("Cancel",null).create();choiceDialog=picker;
        list.setOnItemClickListener((parent,view,position,id)->{if(position<0||position>=visible.size())return;var selected=visible.get(position);picker.dismiss();
            choiceDialog=new AlertDialog.Builder(owner).setTitle("Review static source reconstruction")
                .setMessage(selected.label()+"\n\nOriginal SHA-256: "+selected.root()+"\n\nControl will reopen and verify these exact original bytes, then attempt a native-derived editable source candidate. No original or generated program is launched. The candidate is not the recovered original source or independently qualified behavior.")
                .setNegativeButton("Cancel",null).setPositiveButton("Reconstruct",(d,w)->reconstruct(original,selected)).create();choiceDialog.show();});
        picker.show();if(picker.getWindow()!=null)picker.getWindow().setLayout(-1,(int)(owner.getResources().getDisplayMetrics().heightPixels*.75));
    }
    private void reconstruct(Uri original,ControlBinaryReconstruction.Selection selected){
        if(!active.getAsBoolean()||pending())return;busy=true;cancelled=false;notice.accept("Reconstructing from the reviewed original bytes…");
        try{work.execute(()->{byte[] raw=null;String id="binary-reconstruct-"+UUID.randomUUID();
            try{
                long heap=ProjectSourceText.availableHeap();int limit=(int)Math.min(MAX_BYTES,Math.max(0,(heap-(64L<<20))/16));
                if(limit<1)throw new IllegalStateException("Not enough memory for exact original source reconstruction.");raw=read(original,limit);
                JSONObject query=ControlBinaryReconstruction.request(selected,raw,id);
                NativeControlKernel.call(new JSONObject().put("operation","foundation.prepare").put("requestId",id));requestId=id;
                if(cancelled||Thread.currentThread().isInterrupted())throw new InterruptedException();
                JSONObject report=NativeControlKernel.call(query);java.util.List<GeneratedWorkFiles.Entry> files=ControlBinaryReconstruction.validatedFiles(selected,report);
                owner.runOnUiThread(()->{busy=false;if(active.getAsBoolean()&&!cancelled){notice.accept("");showReconstruction(selected,report,files);}});
            }catch(Exception|LinkageError failure){owner.runOnUiThread(()->{busy=false;if(active.getAsBoolean()&&!cancelled)notice.accept(failure.getMessage()==null?"Original reconstruction unavailable.":failure.getMessage());});}
            finally{requestId=null;try{NativeControlKernel.call(new JSONObject().put("operation","foundation.release").put("requestId",id));}catch(Exception ignored){}if(raw!=null)Arrays.fill(raw,(byte)0);}
        });}catch(java.util.concurrent.RejectedExecutionException e){retire();}
    }
    private void showReconstruction(ControlBinaryReconstruction.Selection selected,JSONObject report,java.util.List<GeneratedWorkFiles.Entry> files){
        StringBuilder preview=new StringBuilder(selected.label()).append("\n\nNative outcome: ").append(report.optString("state")).append("\nOriginal SHA-256: ").append(selected.root());
        for(String key:new String[]{"reason","actualSourceLoweringBlocker","actualOriginalClosedTailGraphBlocker","actualLoopPreservingSourceLiftBlocker"})if(!report.isNull(key))preview.append("\n").append(report.optString(key));
        preview.append("\n\nOriginal source was not recovered. Original runtime behavior and independent equivalence remain unestablished. No original binary launched.");
        if(files.isEmpty()){preview.append("\nNo verified editable source files were produced.");result.show("Source reconstruction",report,preview.toString());return;}
        for(var file:files)preview.append("\n• ").append(file.label());
        choiceDialog=new AlertDialog.Builder(owner).setTitle("Native reconstructed source candidate").setMessage(preview)
            .setNegativeButton("Close",null).setNeutralButton("Exact report",(d,w)->result.show("Source reconstruction",report,preview.toString()))
            .setPositiveButton("Save editable source ZIP…",(d,w)->prepareSourceExport(selected,report)).create();choiceDialog.show();
    }
    private void prepareSourceExport(ControlBinaryReconstruction.Selection selected,JSONObject report){
        if(pending()||!active.getAsBoolean())return;busy=true;cancelled=false;
        try{work.execute(()->{byte[] payload=null;
            try{var files=ControlBinaryReconstruction.validatedFiles(selected,report);if(files.isEmpty())throw new SecurityException("No verified editable source files");
                java.io.ByteArrayOutputStream buffer=new java.io.ByteArrayOutputStream();try(java.util.zip.ZipOutputStream zip=new java.util.zip.ZipOutputStream(buffer)){
                    for(var file:files){java.util.zip.ZipEntry entry=new java.util.zip.ZipEntry(file.path());entry.setTime(0L);zip.putNextEntry(entry);zip.write(GeneratedWorkFiles.checkedBytes(file));zip.closeEntry();}}
                payload=buffer.toByteArray();byte[] exact=payload;owner.runOnUiThread(()->{busy=false;if(!active.getAsBoolean()||cancelled){Arrays.fill(exact,(byte)0);return;}
                    try{pendingSourceZip=exact;pending=allocate.getAsInt();owner.startActivityForResult(new Intent(Intent.ACTION_CREATE_DOCUMENT).setType("application/zip").addCategory(Intent.CATEGORY_OPENABLE)
                        .addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION|Intent.FLAG_GRANT_WRITE_URI_PERMISSION).putExtra(Intent.EXTRA_LOCAL_ONLY,true).putExtra(Intent.EXTRA_TITLE,"reconstructed-source-"+selected.root().substring(0,12)+".zip"),pending);}
                    catch(RuntimeException failure){retire();notice.accept("No source export destination available.");}});
            }catch(Exception failure){if(payload!=null)Arrays.fill(payload,(byte)0);owner.runOnUiThread(()->{busy=false;if(active.getAsBoolean()&&!cancelled)notice.accept("The exact source candidate is no longer available.");});}
        });}catch(java.util.concurrent.RejectedExecutionException e){retire();}
    }
    private void receiveSourceExport(int status,Intent data){
        byte[] exact=pendingSourceZip;pendingSourceZip=null;Uri uri=data==null?null:data.getData();
        if(status!=Activity.RESULT_OK||uri==null){Arrays.fill(exact,(byte)0);return;}
        int flags=Intent.FLAG_GRANT_READ_URI_PERMISSION|Intent.FLAG_GRANT_WRITE_URI_PERMISSION;
        if(!ControlPrivateLabSkill.portableLocalDestination(uri.getScheme(),uri.getAuthority())||!android.provider.DocumentsContract.isDocumentUri(owner,uri)||(data.getFlags()&flags)!=flags){Arrays.fill(exact,(byte)0);notice.accept("Choose a device-local Internal storage or Downloads document. Nothing was written.");return;}
        busy=true;cancelled=false;try{work.execute(()->{String message;
            try{if(cancelled||Thread.currentThread().isInterrupted())throw new InterruptedException();String digest=NexusLibraryProtocol.hash(exact);
                try(java.io.OutputStream out=owner.getContentResolver().openOutputStream(uri,"wt")){if(out==null)throw new IllegalStateException("Source export unavailable");out.write(exact);}
                try(InputStream in=owner.getContentResolver().openInputStream(uri)){if(in==null)throw new IllegalStateException("Saved source readback unavailable");byte[] read=in.readNBytes(exact.length+1);try{if(!digest.equals(NexusLibraryProtocol.hash(read)))throw new SecurityException("Saved source ZIP differs");}finally{Arrays.fill(read,(byte)0);}}
                message="Editable candidate source ZIP saved and verified. Not independently qualified.";
            }catch(Exception failure){message="Source export was not verified. The selected destination may contain incomplete data.";}finally{Arrays.fill(exact,(byte)0);}
            String shown=message;owner.runOnUiThread(()->{busy=false;if(active.getAsBoolean()&&!cancelled)notice.accept(shown);});
        });}catch(java.util.concurrent.RejectedExecutionException e){Arrays.fill(exact,(byte)0);retire();}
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
    void close(){stop();pending=-1;baseline=null;if(choiceDialog!=null){choiceDialog.dismiss();choiceDialog=null;}wipePendingSource();}
    private void stop(){cancelled=true;String id=requestId;if(id!=null)try{NativeControlKernel.call(new JSONObject().put("operation","foundation.cancel").put("requestId",id));}catch(Exception ignored){}}
    private void wipePendingSource(){if(pendingSourceZip!=null){Arrays.fill(pendingSourceZip,(byte)0);pendingSourceZip=null;}}
    private void retire(){pending=-1;baseline=null;originalObjective="";busy=false;cancelled=true;wipePendingSource();}
}
