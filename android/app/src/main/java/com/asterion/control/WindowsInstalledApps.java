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

/** Actual Windows application registrations, no custom command/path/arguments.
 * A fresh worker review freezes the selected registration and executable;
 * only a separately confirmed one-use activation may be submitted. */
final class WindowsInstalledApps {
    static final String OBSERVE="/api/v1/phone/windows-apps/observe",
        REVIEW="/api/v1/phone/windows-apps/review",ACTIVATE="/api/v1/phone/windows-apps/activate";
    private static final String SOURCE="windows_installed_app_registrations";
    private record Entry(String ticket,String name,String kind,String registration){}
    interface Rpc{JSONObject request(String method,String path,JSONObject body)throws Exception;}
    private final Activity owner;
    private final Executor worker;
    private final BooleanSupplier read,activate;
    private final WindowsTransientObservation.Scope scope;
    private final Rpc rpc;
    private final LinearLayout body,rows;
    private final TextView message;
    private final Button refresh,more;
    private AlertDialog dialog,activeReview;
    private volatile boolean closed;
    private boolean busy;
    private long generation;
    private String after;
    private WindowsInstalledApps(Activity owner,Executor worker,BooleanSupplier read,BooleanSupplier activate,WindowsTransientObservation.Scope scope,Rpc rpc){
        this.owner=owner;this.worker=worker;this.read=read;this.activate=activate;this.scope=scope;this.rpc=rpc;
        body=DesignSystem.vertical(owner);body.setPadding(dp(18),dp(10),dp(18),dp(8));
        message=DesignSystem.text(owner,"Reading registered Windows apps…",14,DesignSystem.TEXT,false);body.addView(message);
        LinearLayout nav=new LinearLayout(owner);
        refresh=button("Refresh",()->observe(null));more=button("More",()->observe(after));
        nav.addView(refresh,new LinearLayout.LayoutParams(0,-2,1));nav.addView(more,new LinearLayout.LayoutParams(0,-2,1));body.addView(nav);
        ScrollView scroll=new ScrollView(owner);rows=DesignSystem.vertical(owner);scroll.addView(rows);body.addView(scroll,new LinearLayout.LayoutParams(-1,dp(360)));
    }
    static void show(Activity owner,Executor worker,BooleanSupplier read,BooleanSupplier activate,WindowsTransientObservation.Scope scope,Rpc rpc){
        if(!read.getAsBoolean()){scope.close();return;}
        new WindowsInstalledApps(owner,worker,read,activate,scope,rpc).open();
    }
    private int dp(int n){return DesignSystem.dp(owner,n);}
    private Button button(String text,Runnable run){Button button=new Button(owner);button.setAllCaps(false);button.setText(text);button.setOnClickListener(v->run.run());return button;}
    private boolean valid(){return !closed&&!owner.isFinishing()&&!owner.isDestroyed()&&read.getAsBoolean();}
    private void secure(AlertDialog d){if(d.getWindow()!=null)d.getWindow().addFlags(WindowManager.LayoutParams.FLAG_SECURE);}
    private void open(){
        dialog=new AlertDialog.Builder(owner).setTitle("Open a Windows app").setView(body).setNegativeButton("Close",null).create();
        dialog.setOnDismissListener(ignored->{closed=true;generation++;if(activeReview!=null)activeReview.dismiss();rows.removeAllViews();scope.close();});
        dialog.show();secure(dialog);
        scope.onRetire(()->owner.runOnUiThread(()->{if(!closed&&dialog.isShowing())dialog.dismiss();}));
        observe(null);
    }
    private void controls(){
        refresh.setEnabled(!busy);more.setEnabled(!busy&&after!=null);
        for(int i=0;i<rows.getChildCount();i++)rows.getChildAt(i).setEnabled(!busy&&activate.getAsBoolean());
    }
    static boolean validRequest(String method,String path,JSONObject body){
        if(!"POST".equals(method)||body==null)return false;
        if(OBSERVE.equals(path))return body.length()==0||body.length()==1&&body.opt("after") instanceof String cursor&&cursor.matches("[a-f0-9]{32}");
        return (REVIEW.equals(path)||ACTIVATE.equals(path))&&body.length()==1&&body.opt("ticket") instanceof String ticket&&ticket.matches("[a-f0-9]{32}");
    }
    private static boolean flag(JSONObject result,String field)throws Exception{
        if(!(result.get(field) instanceof Boolean value))throw new IllegalStateException("Invalid Windows app receipt");
        return value;
    }
    private static String text(JSONObject row,String field,int limit)throws Exception{
        String value=row.getString(field);if(value.isBlank()||value.length()>limit||value.indexOf(0)>=0)throw new IllegalStateException("Invalid Windows app field");
        return value;
    }
    private static void source(JSONObject result)throws Exception{
        if(!Boolean.TRUE.equals(result.opt("ok"))||!SOURCE.equals(result.opt("source")))throw new IllegalStateException("Different Windows app receipt");
    }
    private static Entry decode(JSONObject row)throws Exception{
        String ticket=text(row,"ticket",32),name=text(row,"name",2048),kind=text(row,"kind",16),registration=text(row,"registration",8192);
        if(!ticket.matches("[a-f0-9]{32}")||!("packaged".equals(kind)||"classic".equals(kind)))throw new IllegalStateException("Invalid app selection");
        return new Entry(ticket,name,kind,registration);
    }
    private interface Accept{void result(JSONObject json)throws Exception;}
    private void send(String path,JSONObject body,Accept accepted){
        boolean mutation=ACTIVATE.equals(path);
        if(!valid()||busy||mutation&&!activate.getAsBoolean()||!validRequest("POST",path,body))return;
        busy=true;controls();long issued=++generation;
        try{worker.execute(()->{
            try{
                if(!valid()||mutation&&!activate.getAsBoolean())throw new SecurityException("Original app review withdrawn");
                JSONObject result=rpc.request("POST",path,body);
                owner.runOnUiThread(()->{
                    if(!valid()||generation!=issued)return;
                    busy=false;try{accepted.result(result);}catch(Exception invalid){unknown(path);}controls();
                });
            }catch(Exception unavailable){owner.runOnUiThread(()->{if(valid()&&generation==issued)unknown(path);});}
        });}catch(Exception unavailable){unknown(path);}
    }
    private void unknown(String path){
        busy=false;after=null;rows.removeAllViews();
        message.setText(ACTIVATE.equals(path)?"Windows activation outcome unconfirmed. Inspect Windows tasks; no replay.":
            REVIEW.equals(path)?"Exact application registration unavailable or not supported. Only packaged apps and direct local no-argument Start-menu shortcuts can be reviewed. Refresh to choose again.":"Installed Windows registrations unavailable. Refresh.");
        controls();
    }
    private void observe(String cursor){
        if(!valid()||busy)return;
        try{
            JSONObject request=new JSONObject();if(cursor!=null)request.put("after",cursor);
            send(OBSERVE,request,result->{
                source(result);JSONArray list=result.getJSONArray("apps");if(list.length()>24)throw new IllegalStateException("Invalid app page");
                boolean packaged=flag(result,"packaged_available"),classic=flag(result,"classic_available");
                ArrayList<Entry> entries=new ArrayList<>();HashSet<String> unique=new HashSet<>();
                for(int i=0;i<list.length();i++){Entry e=decode(list.getJSONObject(i));if(!unique.add(e.ticket))throw new IllegalStateException("Duplicate selection");entries.add(e);}
                Object next=result.get("next_after");if(next!=JSONObject.NULL&&(!(next instanceof String s)||!s.matches("[a-f0-9]{32}")||entries.isEmpty()))throw new IllegalStateException("Invalid app page cursor");
                after=next==JSONObject.NULL?null:(String)next;rows.removeAllViews();long observed=generation;
                for(Entry entry:entries)rows.addView(button(entry.name+"\n"+entry.registration+" · "+("packaged".equals(entry.kind)?"Windows package":"Start-menu shortcut"),()->review(entry,observed)));
                message.setText((entries.isEmpty()?"No eligible registrations observed.":"Choose an app to verify its exact installed registration.")+
                    (!packaged?"\nPackaged-app inventory unavailable or incomplete.":"")+(!classic?"\nClassic Start-menu inventory unavailable or incomplete.":"")+
                    "\nShortcuts containing arguments, nonlocal targets and unsupported desktop registrations cannot be launched here.");
            });
        }catch(Exception unavailable){unknown(OBSERVE);}
    }
    private void review(Entry entry,long observed){
        if(!valid()||busy||!activate.getAsBoolean()||observed!=generation)return;
        try{rows.removeAllViews();after=null;message.setText("Verifying exact installed app registration…");
            send(REVIEW,new JSONObject().put("ticket",entry.ticket),result->{
                source(result);String ticket=text(result,"ticket",32),name=text(result,"name",2048),kind=text(result,"kind",16),registration=text(result,"registration",8192);
                if(!ticket.matches("[a-f0-9]{32}")||ticket.equals(entry.ticket)||!entry.name.equals(name)||!entry.kind.equals(kind)||
                    flag(result,"arguments")||flag(result,"activation_authorized"))throw new IllegalStateException("Invalid exact app review");
                String review;
                if("packaged".equals(kind)){
                    if(!entry.registration.equals(registration)||!result.isNull("target")||!result.isNull("working_directory")||!result.isNull("executable_sha256"))throw new IllegalStateException("Package changed");
                    review="Installed Windows package: "+registration+"\nWindows will activate its exact registered application.";
                }else{
                    int split=Math.max(registration.lastIndexOf('\\'),registration.lastIndexOf('/'));
                    String target=text(result,"target",8192),folder=text(result,"working_directory",8192),sha=text(result,"executable_sha256",64);
                    if(!entry.registration.equals(registration.substring(split+1))||!sha.matches("[a-f0-9]{64}"))throw new IllegalStateException("Start-menu target changed");
                    review="Installed shortcut: "+registration+"\nExact executable: "+target+"\nWorking directory: "+folder+"\nSHA-256: "+sha;
                }
                long reviewed=generation;
                message.setText("Exact registration reviewed. Launch requires your confirmation.");
                activeReview=new AlertDialog.Builder(owner).setTitle("Open "+name+"?").setMessage(review+"\n\nNo custom arguments, command shell, or automatic follow-up. Windows activation may not produce a visible window.")
                    .setNegativeButton("Cancel",null).setPositiveButton("Open app",(d,w)->launch(ticket,reviewed)).create();
                activeReview.setOnDismissListener(ignored->{activeReview=null;});
                activeReview.show();secure(activeReview);
            });
        }catch(Exception unavailable){unknown(REVIEW);}
    }
    private void launch(String ticket,long reviewed){
        if(!valid()||busy||!activate.getAsBoolean()||generation!=reviewed)return;
        try{
            message.setText("Waiting for Windows activation receipt…");
            send(ACTIVATE,new JSONObject().put("ticket",ticket),result->{
                source(result);if(!Boolean.FALSE.equals(result.opt("replay_allowed")))throw new IllegalStateException("Invalid activation receipt");
                boolean submitted=flag(result,"submitted"),observed=flag(result,"matching_window_observed");
                String outcome=text(result,"observation",128);
                if(observed&&!submitted||observed&&!"matching_window_observed".equals(outcome)||
                    submitted&&!observed&&!"activation_accepted_window_unverified".equals(outcome)||
                    !submitted&&!"activation_refused".equals(outcome))throw new IllegalStateException("Unproved application effect");
                message.setText(observed?"Windows accepted activation and a matching process-owned window was observed.":submitted?
                    "Activation accepted. No matching window verified; inspect Windows tasks.":"Windows refused activation. No automatic replay.");
            });
        }catch(Exception unavailable){unknown(ACTIVATE);}
    }
}
