package com.asterion.control;

import android.app.Activity;
import android.app.AlertDialog;
import android.content.Intent;
import android.content.pm.PackageManager;
import android.net.Uri;
import android.os.CancellationSignal;
import android.os.Handler;
import android.os.Looper;
import android.widget.EditText;
import org.json.JSONArray;
import org.json.JSONObject;
import java.nio.charset.StandardCharsets;
import java.util.concurrent.Executor;
import java.util.function.BooleanSupplier;
import java.util.function.Consumer;
import java.util.function.IntSupplier;

/** Explicit S05 local query workflow. SQL is the owner's chosen computation,
 * not a command inferred from CSV contents or an autonomous model. */
final class ControlSqlTablePanel implements AutoCloseable {
    private final Activity host;private final Executor work;private final IntSupplier allocate;private final BooleanSupplier active;private final Consumer<String> notice;private final ControlCognitionRuntime runtime;
    private final Handler ui=new Handler(Looper.getMainLooper());
    private volatile long generation;
    private volatile boolean closed;
    private CancellationSignal stop;private AlertDialog dialog;
    private record Save(int request,JSONObject scope,byte[] bytes,String digest,String mime){}
    private Save pending;
    ControlSqlTablePanel(Activity host,Executor work,IntSupplier allocate,BooleanSupplier active,Consumer<String> notice,ControlCognitionRuntime runtime){this.host=host;this.work=work;this.allocate=allocate;this.active=active;this.notice=notice;this.runtime=runtime;}
    private boolean current(long token){return !closed&&generation==token;}
    private boolean visible(long token){return current(token)&&active.getAsBoolean();}
    private void retire(){generation++;if(stop!=null)stop.cancel();stop=null;if(dialog!=null)dialog.dismiss();dialog=null;}
    private void failure(long token,String message){if(visible(token)){retire();notice.accept(message);}}
    boolean awaitingDestination(){return pending!=null;}
    void open(String project){
        if(closed||!active.getAsBoolean()||pending!=null)return;retire();long token=generation;
        work.execute(()->{try{JSONArray sources=runtime.reviewedParallelDocumentChoices(project);String[] names=new String[sources.length()];for(int i=0;i<names.length;i++){JSONObject row=sources.getJSONObject(i);names[i]=row.getString("name")+" · "+row.getString("sourceSha256").substring(0,12);}
            host.runOnUiThread(()->{if(!visible(token))return;if(names.length==0){notice.accept("Import a UTF-8 CSV into this exact project first.");return;}
                dialog=new AlertDialog.Builder(host).setTitle("Choose an original CSV").setItems(names,(d,i)->prepare(token,project,sources.optJSONObject(i))).setNegativeButton("Cancel",null).create();dialog.show();});
        }catch(Exception changed){host.runOnUiThread(()->failure(token,"Current project source choices are unavailable."));}});
    }
    private void prepare(long token,String project,JSONObject selected){
        if(!visible(token))return;
        work.execute(()->{try{JSONObject scope=runtime.reviewOriginalSqlTable(project,selected);host.runOnUiThread(()->{if(visible(token))input(token,scope,selected.optString("name"),"SELECT * FROM data");});}
        catch(Exception changed){host.runOnUiThread(()->failure(token,"The exact retained source changed."));}});
    }
    private void input(long token,JSONObject scope,String name,String query){
        if(!visible(token))return;EditText sql=new EditText(host);sql.setSingleLine(false);sql.setMinLines(4);sql.setText(query);
        JSONObject source=scope.optJSONObject("source");
        AlertDialog form=new AlertDialog.Builder(host).setTitle("Query "+name)
            .setMessage("Source SHA-256: "+source.optString("sourceSha256")+"\nRead-only SQLite table: data. First CSV row defines columns. All original cells are TEXT; use CAST for numeric analysis. SELECT/WITH only. Results stay local.").setView(sql).setNegativeButton("Cancel",null).setPositiveButton("Review query",null).create();dialog=form;form.show();
        form.getButton(AlertDialog.BUTTON_POSITIVE).setOnClickListener(v->{if(!visible(token))return;String text=sql.getText().toString();
            try{ControlSqlTable.query(text);}catch(Exception invalid){sql.setError(invalid.getMessage());return;}form.dismiss();
            dialog=new AlertDialog.Builder(host).setTitle("Run this exact local SQL query?").setMessage(text+"\n\nOriginal source bytes: "+scope.optLong("bytes")+"\nThe imported database is temporary, query-only after import and closed on completion. No original data is changed.").setNegativeButton("Cancel",null).setPositiveButton("Run locally",(d,w)->execute(token,scope,name,text)).create();dialog.show();
        });
    }
    private void execute(long token,JSONObject scope,String name,String text){
        if(!visible(token))return;retire();long execution=generation;CancellationSignal cancel=new CancellationSignal();stop=cancel;
        dialog=new AlertDialog.Builder(host).setTitle("Running local SQLite query").setMessage("Importing exact original rows and computing the selected query. You can cancel.").setNegativeButton("Cancel",(d,w)->retire()).create();dialog.setOnCancelListener(d->retire());dialog.show();
        // Protect the interactive worker against nonterminating queries.
        // Cancellation is explicit; retry a narrower query if this work slice expires.
        Runnable deadline=cancel::cancel;ui.postDelayed(deadline,60000);
        work.execute(()->{try{JSONObject result=runtime.runOriginalSqlTable(scope,text,cancel);host.runOnUiThread(()->{
            if(!visible(execution))return;if(cancel.isCanceled()){failure(execution,"The query was canceled before delivery.");return;}
            if(dialog!=null)dialog.dismiss();dialog=null;stop=null;result(execution,scope,name,result);});
        }catch(Exception|OutOfMemoryError unavailable){host.runOnUiThread(()->{if(!visible(execution))return;if(dialog!=null)dialog.dismiss();dialog=null;stop=null;
            notice.accept(cancel.isCanceled()?"Query canceled or exceeded this local interactive work slice. A narrower query can be run again.":"SQL execution could not complete. Check the original CSV structure and SQL column names.");input(execution,scope,name,text);});}
        finally{ui.removeCallbacks(deadline);}});
    }
    private void result(long token,JSONObject scope,String name,JSONObject result){
        if(!visible(token))return;
        JSONArray columns=result.optJSONArray("columns"),rows=result.optJSONArray("rows");
        StringBuilder preview=new StringBuilder("Original rows imported: ").append(result.optLong("actualOriginalTableRows")).append("\nActual result rows returned: ").append(rows.length()).append(result.optBoolean("completeResult")?" (complete)":" (available memory reached; partial)");preview.append("\n\n").append(columns.toString());
        for(int i=0;i<rows.length()&&i<12&&preview.length()<12000;i++){String row=rows.optJSONArray(i).toString();preview.append('\n').append(row.length()>1000?row.substring(0,1000)+"…":row);}
        if(rows.length()>12||preview.length()>=12000)preview.append("\n… preview only; export contains all returned rows.");
        dialog=new AlertDialog.Builder(host).setTitle("Actual SQL result · "+name).setMessage(preview.toString())
            .setNegativeButton("Done",null).setNeutralButton("Revise query",(d,w)->input(token,scope,name,result.optString("originalQuery")))
            .setPositiveButton("Save result…",(d,w)->chooseSave(token,scope,result)).create();dialog.show();
    }
    private void chooseSave(long token,JSONObject scope,JSONObject result){
        if(!visible(token))return;dialog=new AlertDialog.Builder(host).setTitle("Choose exact local output")
            .setMessage("JSON retains query, source revision/SHA, typed cells, nulls and completeness. CSV is the returned table only; nulls are empty fields, binary cells Base64. CSV preserves raw text, including spreadsheet formula-like strings; inspect before opening in a spreadsheet. No result is published.")
            .setPositiveButton("Save typed JSON",(d,w)->save(token,scope,result,false)).setNeutralButton("Save raw CSV",(d,w)->save(token,scope,result,true)).setNegativeButton("Cancel",null).create();dialog.show();
    }
    private void save(long token,JSONObject scope,JSONObject result,boolean csv){
        if(!visible(token)||pending!=null)return;
        work.execute(()->{byte[] bytes=null;try{runtime.verifyOriginalSqlTable(scope);bytes=csv?ControlSqlTableWork.csv(result):result.toString(2).getBytes(StandardCharsets.UTF_8);String digest=ControlWorkExportVerification.digest(bytes);final byte[] output=bytes;
            host.runOnUiThread(()->{if(!visible(token)||pending!=null){java.util.Arrays.fill(output,(byte)0);return;}try{
                int request=allocate.getAsInt();String mime=csv?"text/csv":"application/json";pending=new Save(request,scope,output,digest,mime);
                host.startActivityForResult(new Intent(Intent.ACTION_CREATE_DOCUMENT).setType(mime).addCategory(Intent.CATEGORY_OPENABLE).putExtra(Intent.EXTRA_LOCAL_ONLY,true).putExtra(Intent.EXTRA_TITLE,csv?"local-sql-result.csv":"local-sql-result.json").addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION|Intent.FLAG_GRANT_WRITE_URI_PERMISSION),request);
            }catch(Exception unavailable){wipe();notice.accept("Local result destination unavailable.");}});bytes=null;
        }catch(Exception|OutOfMemoryError unavailable){host.runOnUiThread(()->failure(token,"SQL result or original source changed before export."));}
        finally{if(bytes!=null)java.util.Arrays.fill(bytes,(byte)0);}});
    }
    private void wipe(){if(pending!=null){java.util.Arrays.fill(pending.bytes(),(byte)0);pending=null;}}
    private boolean granted(Uri uri,int flag){return uri!=null&&ControlPrivateLabSkill.portableLocalDestination(uri.getScheme(),uri.getAuthority())&&android.provider.DocumentsContract.isDocumentUri(host,uri)&&host.checkUriPermission(uri,android.os.Process.myPid(),android.os.Process.myUid(),flag)==PackageManager.PERMISSION_GRANTED;}
    boolean receive(int request,int code,Intent data){
        if(pending==null||pending.request()!=request)return false;Save selected=pending;pending=null;
        if(closed||code!=Activity.RESULT_OK||data==null||data.getData()==null){java.util.Arrays.fill(selected.bytes(),(byte)0);return true;}
        Uri uri=data.getData();int grants=Intent.FLAG_GRANT_READ_URI_PERMISSION|Intent.FLAG_GRANT_WRITE_URI_PERMISSION;
        if((data.getFlags()&grants)!=grants||!granted(uri,Intent.FLAG_GRANT_READ_URI_PERMISSION)||!granted(uri,Intent.FLAG_GRANT_WRITE_URI_PERMISSION)){java.util.Arrays.fill(selected.bytes(),(byte)0);notice.accept("Choose a device-local destination with readback access. Nothing saved.");return true;}
        long token=generation;work.execute(()->{try{
            NexusVerifiedStream.Gate gate=()->{if(!current(token)||Thread.currentThread().isInterrupted()||!granted(uri,Intent.FLAG_GRANT_READ_URI_PERMISSION)||!granted(uri,Intent.FLAG_GRANT_WRITE_URI_PERMISSION))throw new SecurityException("Local export scope changed");};
            gate.check();runtime.verifyOriginalSqlTable(selected.scope());gate.check();
            try(var out=host.getContentResolver().openOutputStream(uri,"wt")){if(out==null)throw new java.io.IOException("No destination");out.write(selected.bytes());out.flush();}
            try(var input=host.getContentResolver().openInputStream(uri)){ControlWorkExportVerification.verify(input,selected.bytes().length,selected.digest(),gate);}
            runtime.verifyOriginalSqlTable(selected.scope());gate.check();host.runOnUiThread(()->{if(visible(token))notice.accept("Saved and reopened exact local SQL "+selected.mime()+"; "+selected.bytes().length+" bytes.");});
        }catch(Exception unavailable){host.runOnUiThread(()->{if(visible(token))notice.accept("Exact SQL result save could not be verified. The selected destination may contain incomplete output.");});}
        finally{java.util.Arrays.fill(selected.bytes(),(byte)0);}});return true;
    }
    void suspend(){retire();} // keep only an explicitly selected pending destination
    @Override public void close(){closed=true;retire();wipe();}
}
