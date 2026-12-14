package com.asterion.control;

import android.app.AlertDialog;
import android.content.Context;
import android.os.Handler;
import android.os.Looper;
import android.view.Gravity;
import android.widget.EditText;
import android.widget.HorizontalScrollView;
import android.widget.LinearLayout;
import android.widget.ScrollView;
import android.widget.TableLayout;
import android.widget.TableRow;
import android.widget.TextView;
import org.json.JSONArray;
import org.json.JSONObject;
import java.util.LinkedHashMap;
import java.util.Map;
import java.util.concurrent.ArrayBlockingQueue;
import java.util.concurrent.ThreadPoolExecutor;
import java.util.concurrent.TimeUnit;
import java.util.function.Consumer;

/** Explicit editor of native-decoded, inert CSV strings. Paged presentation
 * does not truncate the source table. No formula evaluation, file selection,
 * partner authority or export occurs merely by opening this editor. */
final class AssistantCsvEditor {
    private static final int PAGE_ROWS=12,PAGE_COLUMNS=6;
    private static final ThreadPoolExecutor WORK=new ThreadPoolExecutor(1,1,30,TimeUnit.SECONDS,
        new ArrayBlockingQueue<>(2),r->{Thread thread=new Thread(r,"Control CSV artifact");thread.setDaemon(true);return thread;});
    static {WORK.allowCoreThreadTimeOut(true);}
    private record Cell(int row,int column){}
    private final Context context;
    private final AssistantArtifact source;
    private final Consumer<AssistantArtifact> export;
    private final int text,muted,panel;
    private final Handler ui=new Handler(Looper.getMainLooper());
    private final LinearLayout body;
    private final TextView notice;
    private final AlertDialog dialog;
    private final Map<Cell,String> edits=new LinkedHashMap<>();
    private JSONArray rows;
    private int rowPage,columnPage,columnCount;
    private boolean closed,busy;

    static void open(Context context,AssistantArtifact source,Consumer<AssistantArtifact> export,int text,int muted,int panel){
        new AssistantCsvEditor(context,source,export,text,muted,panel).load();
    }
    private AssistantCsvEditor(Context context,AssistantArtifact source,Consumer<AssistantArtifact> export,int text,int muted,int panel){
        this.context=context;this.source=source;this.export=export;this.text=text;this.muted=muted;this.panel=panel;
        LinearLayout outer=DesignSystem.vertical(context);
        outer.setPadding(dp(16),dp(10),dp(16),dp(12));
        notice=DesignSystem.text(context,"Decoding exact CSV bytes…",14,muted,false);
        notice.setAccessibilityLiveRegion(android.view.View.ACCESSIBILITY_LIVE_REGION_POLITE);
        outer.addView(notice);body=DesignSystem.vertical(context);
        ScrollView scroll=new ScrollView(context);scroll.addView(body);outer.addView(scroll,new LinearLayout.LayoutParams(-1,-2));
        dialog=new AlertDialog.Builder(context).setTitle("Editable CSV").setView(outer)
            .setNegativeButton("Close",null).setPositiveButton("Save edited file",null).create();
        dialog.setOnDismissListener(d->{closed=true;edits.clear();rows=null;});
        dialog.show();dialog.getButton(AlertDialog.BUTTON_POSITIVE).setEnabled(false);
        dialog.getButton(AlertDialog.BUTTON_POSITIVE).setOnClickListener(v->save());
    }
    private int dp(int n){return DesignSystem.dp(context,n);}
    private JSONObject request(String operation)throws Exception{
        JSONArray raw=new JSONArray();byte[] bytes=source.data();
        try{for(byte b:bytes)raw.put(b&255);}
        finally{java.util.Arrays.fill(bytes,(byte)0);}
        return new JSONObject().put("schema","asterion.control.artifact-request/1").put("operation",operation)
            .put("sourceId","assistant-answer-csv").put("expectedSha256",source.sha256).put("csv",raw);
    }
    private void check(JSONObject result,String operation)throws Exception{
        JSONObject pin=result.getJSONObject("source");
        if(!"asterion.control.csv-result/1".equals(result.getString("schema"))||
            !operation.equals(result.getString("operation"))||!source.sha256.equals(pin.getString("sha256"))||
            !Boolean.FALSE.equals(pin.opt("authorityGranted"))||!Boolean.TRUE.equals(result.opt("complete"))||
            !Boolean.TRUE.equals(result.opt("cellsAreText"))||!Boolean.FALSE.equals(result.opt("executesFormulas")))
            throw new SecurityException("CSV result does not match the source");
    }
    private void load(){
        busy=true;
        try{WORK.execute(()->{
            try{
                JSONObject result=NativeControlKernel.callArtifactHost(request("artifact.csv.decode"));check(result,"artifact.csv.decode");
                JSONArray decoded=result.getJSONArray("rows");
                int columns=result.getInt("columnCount"),count=result.getInt("rowCount"),cells=0,actualColumns=0;
                if(count<=0||count!=decoded.length()||columns<=0||columns>65536)throw new IllegalStateException();
                for(int r=0;r<count;r++){
                    JSONArray row=decoded.getJSONArray(r);
                    if(row.length()==0||row.length()>columns)throw new IllegalStateException();
                    cells=Math.addExact(cells,row.length());actualColumns=Math.max(actualColumns,row.length());
                    if(cells>65536)throw new IllegalStateException();
                    for(int c=0;c<row.length();c++)if(!(row.get(c) instanceof String))throw new IllegalStateException();
                }
                if(actualColumns!=columns)throw new IllegalStateException();
                ui.post(()->{if(closed)return;rows=decoded;columnCount=columns;busy=false;render();});
            }catch(Exception|LinkageError failure){ui.post(()->failed("CSV could not be decoded by the native artifact engine. Original export remains available."));}
        });}catch(RuntimeException rejected){failed("Artifact computation is busy. Close and reopen the editor.");}
    }
    private void failed(String reason){if(closed)return;busy=false;notice.setText(reason);updateSave();}
    private void updateSave(){dialog.getButton(AlertDialog.BUTTON_POSITIVE).setEnabled(!busy&&!edits.isEmpty());}
    private TextView button(String label,Runnable action,boolean enabled){
        TextView item=DesignSystem.text(context,label,13,text,true);
        item.setGravity(Gravity.CENTER);item.setMinHeight(dp(44));item.setPadding(dp(8),0,dp(8),0);
        DesignSystem.clickable(item,context,panel,muted,9);item.setEnabled(enabled);item.setAlpha(enabled?1f:.45f);
        item.setOnClickListener(v->{if(!busy&&enabled)action.run();});return item;
    }
    private TextView cell(String value,boolean heading){
        TextView item=DesignSystem.text(context,value,14,text,heading);
        item.setMinWidth(dp(112));item.setMaxWidth(dp(180));item.setMinHeight(dp(46));item.setMaxLines(3);
        item.setEllipsize(android.text.TextUtils.TruncateAt.END);item.setPadding(dp(8),dp(8),dp(8),dp(8));
        item.setBackground(DesignSystem.shape(context,panel,muted,0));return item;
    }
    private void render(){
        if(closed||rows==null)return;
        body.removeAllViews();
        int rs=rowPage*PAGE_ROWS,cs=columnPage*PAGE_COLUMNS;
        int re=Math.min(rows.length(),rs+PAGE_ROWS),ce=Math.min(columnCount,cs+PAGE_COLUMNS);
        notice.setText(rows.length()+" rows · "+columnCount+" maximum columns · "+edits.size()+" edits. Tap any existing cell to edit its text. External spreadsheets may interpret formula-like values.");
        LinearLayout paging=DesignSystem.horizontal(context);
        paging.addView(button("Rows ←",()->{rowPage--;render();},rs>0),new LinearLayout.LayoutParams(0,-2,1));
        paging.addView(button("Rows →",()->{rowPage++;render();},re<rows.length()),new LinearLayout.LayoutParams(0,-2,1));
        paging.addView(button("Cols ←",()->{columnPage--;render();},cs>0),new LinearLayout.LayoutParams(0,-2,1));
        paging.addView(button("Cols →",()->{columnPage++;render();},ce<columnCount),new LinearLayout.LayoutParams(0,-2,1));body.addView(paging);
        body.addView(DesignSystem.text(context,"Rows "+(rs+1)+"–"+re+" · columns "+(cs+1)+"–"+ce,12,muted,false));
        TableLayout table=new TableLayout(context);
        TableRow headers=new TableRow(context);headers.addView(cell("#",true));
        for(int c=cs;c<ce;c++)headers.addView(cell(Integer.toString(c+1),true));table.addView(headers);
        for(int r=rs;r<re;r++){
            JSONArray row=rows.optJSONArray(r);TableRow line=new TableRow(context);line.addView(cell(Integer.toString(r+1),true));
            for(int c=cs;c<ce;c++){
                if(c>=row.length()){TextView missing=cell("—",false);missing.setContentDescription("No cell in this record");line.addView(missing);continue;}
                Cell key=new Cell(r,c);String original=row.optString(c);
                String value=edits.getOrDefault(key,original);
                TextView item=cell(value,false);
                item.setContentDescription("Row "+(r+1)+", column "+(c+1)+": "+value);
                item.setOnClickListener(v->{if(!busy)edit(key,original);});line.addView(item);
            }table.addView(line);
        }
        HorizontalScrollView horizontal=new HorizontalScrollView(context);horizontal.addView(table);body.addView(horizontal);updateSave();
    }
    private void edit(Cell key,String original){
        EditText input=new EditText(context);input.setText(edits.getOrDefault(key,original));
        input.setInputType(android.text.InputType.TYPE_CLASS_TEXT|android.text.InputType.TYPE_TEXT_FLAG_MULTI_LINE);
        new AlertDialog.Builder(context).setTitle("Row "+(key.row()+1)+" · Column "+(key.column()+1))
            .setView(input).setNegativeButton("Cancel",null).setPositiveButton("Apply",(d,w)->{
                if(closed||busy)return;
                String value=input.getText().toString();
                if(!java.nio.charset.StandardCharsets.UTF_8.newEncoder().canEncode(value)||
                    value.indexOf(0)>=0||value.getBytes(java.nio.charset.StandardCharsets.UTF_8).length>1024*1024){
                    notice.setText("Cell cannot be represented within the UTF-8 artifact extent.");return;}
                if(original.equals(value))edits.remove(key);else edits.put(key,value);render();
            }).show();
    }
    private void save(){
        if(closed||busy||edits.isEmpty())return;
        JSONArray changes=new JSONArray();
        try{
            for(Map.Entry<Cell,String> entry:edits.entrySet()){
                Cell key=entry.getKey();
                changes.put(new JSONObject().put("row",key.row()).put("column",key.column())
                    .put("expected",rows.getJSONArray(key.row()).getString(key.column())).put("text",entry.getValue()));
            }
        }catch(Exception invalid){failed("Edited cells no longer match the source.");return;}
        busy=true;updateSave();notice.setText("Encoding and checking the edited CSV revision…");
        try{WORK.execute(()->{
            try{
                JSONObject result=NativeControlKernel.callArtifactHost(request("artifact.csv.edit").put("edits",changes));
                check(result,"artifact.csv.edit");
                if(result.getInt("changedCells")!=changes.length())throw new SecurityException("Edited cell count changed");
                JSONArray raw=result.getJSONArray("csv");
                if(raw.length()<=0||raw.length()>1024*1024)throw new IllegalStateException("Edited artifact extent");
                byte[] bytes=new byte[raw.length()];
                try{
                    for(int i=0;i<bytes.length;i++){
                        Object n=raw.get(i);
                        if(!(n instanceof Integer)||((Integer)n)<0||((Integer)n)>255)throw new SecurityException("Invalid CSV byte");
                        bytes[i]=(byte)(int)(Integer)n;
                    }
                    AssistantArtifact artifact=AssistantArtifact.editedCsv(source,bytes,result.getString("csvSha256"));
                    ui.post(()->{if(closed)return;dialog.dismiss();export.accept(artifact);});
                }finally{java.util.Arrays.fill(bytes,(byte)0);}
            }catch(Exception|LinkageError invalid){ui.post(()->failed("Edited CSV could not be verified. No file was written."));}
        });}catch(RuntimeException rejected){failed("Artifact computation is busy. Try again.");}
    }
}
