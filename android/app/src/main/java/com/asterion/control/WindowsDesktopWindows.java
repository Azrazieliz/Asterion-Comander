package com.asterion.control;

import android.app.Activity;
import android.app.AlertDialog;
import android.view.WindowManager;
import android.widget.Button;
import android.widget.LinearLayout;
import android.widget.ScrollView;
import android.widget.TextView;
import org.json.JSONArray;
import org.json.JSONObject;
import java.util.ArrayList;
import java.util.HashSet;
import java.util.concurrent.Executor;
import java.util.function.BooleanSupplier;

/** Actual top-level Windows tasks with explicit one-window owner review.
 * Labels and selection tickets are transient. No shell, PID termination,
 * background action, save-dialog handling or automatic replay. */
final class WindowsDesktopWindows {
    private static final String OBSERVE="/api/v1/phone/windows-tasks/observe";
    private static final String ACTION="/api/v1/phone/windows-tasks/action";
    interface Rpc {JSONObject request(String method,String path,JSONObject body)throws Exception;}
    private record Row(String ticket,String title,String program,boolean minimized,boolean foreground,boolean actionable){}
    private final Activity owner;
    private final Executor worker;
    private final BooleanSupplier currentRead,canAct;
    private final WindowsTransientObservation.Scope scope;
    private final Rpc rpc;
    private final Runnable openApps;
    private final LinearLayout body,rows;
    private final TextView message;
    private final Button refresh,more;
    private AlertDialog dialog;
    private volatile boolean closed;
    private boolean busy;
    private String after;
    private long generation;

    private WindowsDesktopWindows(Activity owner,Executor worker,BooleanSupplier currentRead,BooleanSupplier canAct,WindowsTransientObservation.Scope scope,Runnable openApps,Rpc rpc){
        this.owner=owner;this.worker=worker;this.currentRead=currentRead;this.canAct=canAct;this.scope=scope;this.openApps=openApps;this.rpc=rpc;
        body=DesignSystem.vertical(owner);body.setPadding(dp(18),dp(10),dp(18),dp(8));
        message=DesignSystem.text(owner,"Reading actual Windows tasks…",14,DesignSystem.TEXT,false);body.addView(message);
        LinearLayout nav=new LinearLayout(owner);
        refresh=button("Refresh",()->observe(null));more=button("More",()->observe(after));
        nav.addView(refresh,new LinearLayout.LayoutParams(0,-2,1));nav.addView(more,new LinearLayout.LayoutParams(0,-2,1));body.addView(nav);
        body.addView(button("Open installed app",()->{if(valid()&&!busy){dialog.dismiss();openApps.run();}}));
        ScrollView scroll=new ScrollView(owner);rows=DesignSystem.vertical(owner);scroll.addView(rows);body.addView(scroll,new LinearLayout.LayoutParams(-1,dp(360)));
    }
    static void show(Activity owner,Executor worker,BooleanSupplier currentRead,BooleanSupplier canAct,WindowsTransientObservation.Scope scope,Runnable openApps,Rpc rpc){
        if(!currentRead.getAsBoolean()){try{scope.close();}catch(Exception ignored){}return;}
        new WindowsDesktopWindows(owner,worker,currentRead,canAct,scope,openApps,rpc).open();
    }
    private int dp(int value){return DesignSystem.dp(owner,value);}
    private Button button(String text,Runnable run){Button b=new Button(owner);b.setAllCaps(false);b.setText(text);b.setOnClickListener(v->run.run());return b;}
    private boolean valid(){return !closed&&!owner.isFinishing()&&!owner.isDestroyed()&&currentRead.getAsBoolean();}
    private void open(){
        dialog=new AlertDialog.Builder(owner).setTitle("Windows tasks").setView(body).setNegativeButton("Close",null).create();
        dialog.setOnDismissListener(ignored->{closed=true;generation++;rows.removeAllViews();try{scope.close();}catch(Exception unavailable){}});
        dialog.show();if(dialog.getWindow()!=null)dialog.getWindow().addFlags(WindowManager.LayoutParams.FLAG_SECURE);
        scope.onRetire(()->owner.runOnUiThread(()->{if(!closed&&dialog.isShowing())dialog.dismiss();}));
        observe(null);
    }
    private void controls(){
        refresh.setEnabled(!busy);more.setEnabled(!busy&&after!=null);
        for(int i=0;i<rows.getChildCount();i++){android.view.View view=rows.getChildAt(i);if(view instanceof Button button)button.setEnabled(!busy&&canAct.getAsBoolean());}
    }
    static boolean validRequest(String method,String path,JSONObject body){
        if(!"POST".equals(method)||body==null)return false;
        if(OBSERVE.equals(path))return body.length()==0||body.length()==1&&body.opt("after") instanceof String cursor&&cursor.matches("[a-f0-9]{32}");
        return ACTION.equals(path)&&body.length()==2&&body.opt("ticket") instanceof String ticket&&ticket.matches("[a-f0-9]{32}")&&
            body.opt("action") instanceof String action&&("focus".equals(action)||"request_close".equals(action));
    }
    private static boolean requiredFlag(JSONObject row,String field)throws Exception{
        if(!(row.get(field) instanceof Boolean value))throw new IllegalStateException("Invalid Windows task flag");
        return value;
    }
    private static Row decode(JSONObject row)throws Exception{
        String title=row.getString("title"),program=row.getString("program");
        if(title.isBlank()||title.length()>4096||program.isBlank()||program.length()>1024)throw new IllegalStateException("Invalid Windows task label");
        JSONArray supported=row.getJSONArray("actions");
        Object opaque=row.get("ticket");
        boolean actionable=supported.length()==2&&"focus".equals(supported.get(0))&&"request_close".equals(supported.get(1))&&opaque instanceof String ticket&&ticket.matches("[a-f0-9]{32}");
        if(!actionable&&(supported.length()!=0||opaque!=JSONObject.NULL))throw new IllegalStateException("Invalid Windows task selection");
        return new Row(actionable?(String)opaque:null,title,program,requiredFlag(row,"minimized"),requiredFlag(row,"foreground"),actionable);
    }
    private interface Receive{void accept(JSONObject result)throws Exception;}
    private void send(String path,JSONObject request,boolean mutation,Receive accepted){
        if(!valid()||busy||mutation&&!canAct.getAsBoolean())return;
        if(!validRequest("POST",path,request))return;
        busy=true;controls();long issued=++generation;
        try{worker.execute(()->{
            try{
                if(!valid()||mutation&&!canAct.getAsBoolean())throw new SecurityException("Original task review withdrawn");
                JSONObject result=rpc.request("POST",path,request);
                owner.runOnUiThread(()->{
                    if(!valid()||issued!=generation)return;
                    busy=false;
                    try{accepted.accept(result);}catch(Exception invalid){unknown(mutation);}
                    controls();
                });
            }catch(Exception unavailable){owner.runOnUiThread(()->{if(valid()&&issued==generation)unknown(mutation);});}
        });}catch(Exception unavailable){unknown(mutation);}
    }
    private void unknown(boolean mutation){
        busy=false;after=null;rows.removeAllViews();
        message.setText(mutation?"Windows action outcome unconfirmed. Refresh and inspect the actual task. No replay.":"Windows tasks unavailable. Refresh to try a new observation.");
        controls();
    }
    private void observe(String cursor){
        if(!valid()||busy)return;
        try{
            JSONObject request=new JSONObject();if(cursor!=null)request.put("after",cursor);
            send(OBSERVE,request,false,result->{
                if(!Boolean.TRUE.equals(result.opt("ok"))||!"windows_top_level_windows".equals(result.opt("source")))throw new IllegalStateException("Different observation");
                JSONArray entries=result.getJSONArray("windows");
                if(entries.length()>24)throw new IllegalStateException("Invalid task page");
                ArrayList<Row> decoded=new ArrayList<>();HashSet<String> unique=new HashSet<>();
                for(int i=0;i<entries.length();i++){Row row=decode(entries.getJSONObject(i));if(row.actionable&&!unique.add(row.ticket))throw new IllegalStateException("Duplicate selection");decoded.add(row);}
                Object next=result.get("next_after");if(next!=JSONObject.NULL&&(!(next instanceof String token)||!token.matches("[a-f0-9]{32}")||decoded.isEmpty()))throw new IllegalStateException("Invalid task cursor");
                after=next==JSONObject.NULL?null:(String)next;
                rows.removeAllViews();long pageGeneration=generation;
                for(Row row:decoded){
                    String label=row.title+"\n"+row.program+(row.minimized?" · minimized":row.foreground?" · foreground when observed":"");
                    if(row.actionable)rows.addView(button(label,()->review(row,pageGeneration)));
                    else rows.addView(DesignSystem.text(owner,label+" · observe only",14,DesignSystem.MUTED,false));
                }
                message.setText(decoded.isEmpty()?"No eligible visible Windows tasks were observed.":"Choose a task to review an exact focus or graceful close request.");
            });
        }catch(Exception unavailable){unknown(false);}
    }
    private void review(Row row,long observed){
        if(!valid()||busy||!canAct.getAsBoolean()||observed!=generation||!row.actionable)return;
        AlertDialog confirm=new AlertDialog.Builder(owner).setTitle(row.title)
            .setMessage(row.program+"\n\nFocus brings this exact task forward where Windows permits it. Request close asks this application to close normally; the application keeps control of any unsaved-work prompt. Nothing is forced.")
            .setPositiveButton("Focus",(d,w)->dispatch(row,"focus",observed))
            .setNeutralButton("Request close",(d,w)->dispatch(row,"request_close",observed))
            .setNegativeButton("Cancel",null).create();
        confirm.show();if(confirm.getWindow()!=null)confirm.getWindow().addFlags(WindowManager.LayoutParams.FLAG_SECURE);
    }
    private void dispatch(Row row,String action,long observed){
        if(!valid()||busy||!canAct.getAsBoolean()||observed!=generation)return;
        try{
            JSONObject request=new JSONObject().put("ticket",row.ticket).put("action",action);
            rows.removeAllViews();after=null;message.setText("Waiting for the exact Windows task receipt…");
            send(ACTION,request,true,result->{
                if(!Boolean.TRUE.equals(result.opt("ok"))||!Boolean.FALSE.equals(result.opt("replay_allowed"))||
                    !"windows_top_level_windows".equals(result.opt("source")))throw new IllegalStateException("Different Windows action receipt");
                boolean submitted=requiredFlag(result,"submitted"),verified=requiredFlag(result,"effect_verified");
                String observation=result.getString("observation");
                if(verified&&!submitted&&(!"focus".equals(action)||!"already_foreground".equals(observation)))throw new IllegalStateException("Unsupported effect");
                if(verified&&submitted&&!("focus".equals(action)?"foreground_observed".equals(observation):"window_disappeared".equals(observation)))throw new IllegalStateException("Unsupported effect");
                message.setText(verified?("focus".equals(action)?"Selected task observed in the foreground.":"The selected window was observed gone."):
                    submitted?("request_close".equals(action)?"Close requested; the window may be waiting for an application prompt. No close confirmed.":"Focus/restore requested; foreground not observed."):
                    "Windows did not confirm dispatch. Refresh the actual task list.");
            });
        }catch(Exception unavailable){unknown(true);}
    }
}
