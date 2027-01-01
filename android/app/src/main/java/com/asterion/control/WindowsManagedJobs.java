package com.asterion.control;

import android.app.Activity;
import android.app.AlertDialog;
import android.os.Handler;
import android.os.Looper;
import android.widget.Button;
import android.widget.LinearLayout;
import android.widget.ScrollView;
import android.widget.TextView;
import org.json.JSONArray;
import org.json.JSONObject;
import java.util.ArrayList;
import java.util.Set;
import java.util.HashSet;
import java.util.concurrent.Executor;
import java.util.function.BooleanSupplier;

/** Contextual progress and explicit cancellation for the already authorized
 * Windows durable worker. Deliberately no shell, arbitrary PID control,
 * new job submission, or replay. */
final class WindowsManagedJobs {
  private static final String API="/api/v1/phone/managed-jobs";
  private static final Set<String> PHASES=Set.of("waiting","claimed","recording","running","finished","failed","cancelled","outcome_unknown");
  private static final Set<String> ACTIVE=Set.of("waiting","claimed","recording","running");
  interface Rpc { JSONObject request(String method,String path,JSONObject body)throws Exception; }
  private record Job(String id,String fingerprint,String phase,boolean stopped){}
  private final Activity owner;
  private final Executor worker;
  private final BooleanSupplier current,canReadOutput,canStop;
  private final Rpc rpc;
  private final Handler ui=new Handler(Looper.getMainLooper());
  private final LinearLayout body,rows;
  private final TextView message;
  private final Button active,history,more,back,refresh,output,stop;
  private final HashSet<String> cancelClaims=new HashSet<>();
  private AlertDialog dialog;
  private String scope="active",next;
  private Job selected;
  private boolean busy,reviewed;
  private volatile boolean closed;
  private int generation;
  private final Runnable poll=()->review(false);
  private WindowsManagedJobs(Activity owner,Executor worker,BooleanSupplier current,BooleanSupplier canReadOutput,
                             BooleanSupplier canStop,Rpc rpc){
    this.owner=owner;this.worker=worker;this.current=current;this.canReadOutput=canReadOutput;this.canStop=canStop;this.rpc=rpc;
    body=DesignSystem.vertical(owner);body.setPadding(dp(18),dp(10),dp(18),dp(8));
    message=DesignSystem.text(owner,"Reading Control-owned Windows jobs…",13,DesignSystem.TEXT,false);
    message.setTextIsSelectable(true);body.addView(message);
    LinearLayout nav=new LinearLayout(owner);
    active=button("Active",()->list("active",null));history=button("History",()->list("history",null));
    more=button("More",()->{if(next!=null)list(scope,next);});
    nav.addView(active,new LinearLayout.LayoutParams(0,-2,1));nav.addView(history,new LinearLayout.LayoutParams(0,-2,1));nav.addView(more,new LinearLayout.LayoutParams(0,-2,1));
    body.addView(nav);
    back=button("Back to jobs",()->list(scope,null));body.addView(back);
    refresh=button("Check status",()->{if(selected==null)list(scope,null);else review(false);});body.addView(refresh);
    output=button("Read retained output tail",()->review(true));body.addView(output);
    stop=button("Request stop",this::confirmStop);body.addView(stop);
    ScrollView scroll=new ScrollView(owner);rows=DesignSystem.vertical(owner);scroll.addView(rows);body.addView(scroll,new LinearLayout.LayoutParams(-1,dp(300)));
  }
  static void show(Activity owner,Executor worker,BooleanSupplier current,BooleanSupplier canReadOutput,
                   BooleanSupplier canStop,Rpc rpc){
    if(!current.getAsBoolean())return;
    new WindowsManagedJobs(owner,worker,current,canReadOutput,canStop,rpc).open();
  }
  private int dp(int value){return DesignSystem.dp(owner,value);}
  private Button button(String text,Runnable run){
    Button b=new Button(owner);b.setAllCaps(false);b.setText(text);b.setOnClickListener(v->run.run());return b;
  }
  private boolean valid(){return !closed&&!owner.isFinishing()&&!owner.isDestroyed()&&current.getAsBoolean();}
  private void open(){
    dialog=new AlertDialog.Builder(owner).setTitle("Windows work in progress").setView(body)
      .setNegativeButton("Close",null).create();
    dialog.setOnDismissListener(ignored->{closed=true;generation++;ui.removeCallbacks(poll);});
    dialog.show();list("active",null);
  }
  private void controls(){
    boolean reviewing=selected!=null;
    active.setVisibility(reviewing?android.view.View.GONE:android.view.View.VISIBLE);
    history.setVisibility(reviewing?android.view.View.GONE:android.view.View.VISIBLE);
    more.setVisibility(reviewing?android.view.View.GONE:android.view.View.VISIBLE);
    back.setVisibility(reviewing?android.view.View.VISIBLE:android.view.View.GONE);
    output.setVisibility(reviewing?android.view.View.VISIBLE:android.view.View.GONE);
    stop.setVisibility(reviewing?android.view.View.VISIBLE:android.view.View.GONE);
    active.setEnabled(!busy);history.setEnabled(!busy);more.setEnabled(!busy&&next!=null);
    back.setEnabled(!busy);refresh.setEnabled(!busy);
    output.setEnabled(!busy&&reviewing&&canReadOutput.getAsBoolean());
    stop.setEnabled(!busy&&reviewing&&reviewed&&ACTIVE.contains(selected.phase)&&!selected.stopped&&
      !cancelClaims.contains(selected.id)&&canStop.getAsBoolean());
  }
  private static Job receipt(JSONObject row)throws Exception{
    String id=row.getString("id"),pin=row.getString("request_fingerprint"),phase=row.getString("phase");
    if(!id.matches("[a-f0-9]{32}")||!pin.matches("[a-f0-9]{64}")||!PHASES.contains(phase)||
       !Integer.valueOf(1).equals(row.get("durable_contract"))||!(row.get("stop_requested") instanceof Boolean))
      throw new IllegalStateException("Invalid Windows job receipt");
    return new Job(id,pin,phase,row.getBoolean("stop_requested"));
  }
  private static String label(Job job){return job.id.substring(0,8)+" · "+job.phase.replace('_',' ');}
  private void list(String requested,String before){
    if(!valid()||busy)return;
    scope=requested;selected=null;reviewed=false;rows.removeAllViews();
    String path=API+"?scope="+scope+(before==null?"":"&before="+before);
    request("GET",path,null,row->{
      if(!scope.equals(row.getString("scope"))||!Integer.valueOf(1).equals(row.get("durable_contract")))
        throw new IllegalStateException("Wrong job inventory");
      JSONArray items=row.getJSONArray("items");
      if(items.length()>24)throw new IllegalStateException("Windows job page exceeds capacity");
      ArrayList<Job> jobs=new ArrayList<>();
      HashSet<String> ids=new HashSet<>();
      for(int i=0;i<items.length();i++){Job job=receipt(items.getJSONObject(i));if(!ids.add(job.id))throw new IllegalStateException("Duplicate job");jobs.add(job);}
      next=row.isNull("next_before")?null:row.getString("next_before");
      if(next!=null&&(!next.matches("[a-f0-9]{32}")||jobs.isEmpty()||!jobs.get(jobs.size()-1).id.equals(next)))
        throw new IllegalStateException("Invalid jobs cursor");
      message.setText("Only Control-started durable Windows jobs are shown. No system or unrelated process changes.");
      for(Job job:jobs)rows.addView(button(label(job),()->{selected=job;reviewed=false;review(false);}));
      if(jobs.isEmpty())rows.addView(DesignSystem.text(owner,"No matching jobs.",13,DesignSystem.MUTED,false));
    });
  }
  private interface Receive { void accept(JSONObject data)throws Exception; }
  private void request(String method,String path,JSONObject body,Receive result){
    if(!valid()||busy)return;
    busy=true;controls();ui.removeCallbacks(poll);int ticket=++generation;
    try{worker.execute(()->{
      try{
        if(!current.getAsBoolean()||(path.endsWith("?output=1")&&!canReadOutput.getAsBoolean())||
            ("POST".equals(method)&&!canStop.getAsBoolean()))
          throw new SecurityException("Original Windows authority expired");
        JSONObject data=rpc.request(method,path,body);
        owner.runOnUiThread(()->{
          if(!valid()||ticket!=generation)return;
          busy=false;
          try{result.accept(data);}catch(Exception invalid){reviewed=false;message.setText("Windows receipt unavailable or inconsistent. No action was repeated.");}
          controls();
        });
      }catch(Exception e){owner.runOnUiThread(()->{
        if(valid()&&ticket==generation){busy=false;reviewed=false;message.setText("Windows operation unconfirmed. Check the original receipt; nothing is replayed.");controls();}
      });}
    });}catch(Exception e){busy=false;reviewed=false;message.setText("Windows worker unavailable.");controls();}
  }
  private void review(boolean includeOutput){
    if(!valid()||busy||selected==null||includeOutput&&!canReadOutput.getAsBoolean())return;
    Job original=selected;
    request("GET",API+"/"+original.id+(includeOutput?"?output=1":""),null,row->{
      Job actual=receipt(row);
      if(!actual.id.equals(original.id)||!actual.fingerprint.equals(original.fingerprint))
        throw new IllegalStateException("Original Windows job changed");
      selected=actual;reviewed=true;rows.removeAllViews();
      String detail="Job "+actual.id+"\n"+actual.phase.replace('_',' ');
      Object exit=row.opt("exit_code");
      if(exit instanceof Integer||exit instanceof Long)detail+=" · exit "+exit;
      if(actual.stopped)detail+=" · stop requested";
      if(!row.isNull("error"))detail+="\n"+row.getString("error");
      message.setText(detail);
      if(includeOutput&&canReadOutput.getAsBoolean()){
        String retained=row.optString("output","");
        if(row.optBoolean("output_unavailable",false))retained="Output unavailable.";
        else if(retained.isEmpty())retained="No retained output.";
        else retained="Retained output tail:\n"+retained;
        TextView log=DesignSystem.text(owner,retained,12,DesignSystem.TEXT,false);log.setTextIsSelectable(true);rows.addView(log);
      }
      if(ACTIVE.contains(actual.phase)&&!includeOutput)ui.postDelayed(poll,1800);
    });
  }
  private void confirmStop(){
    if(!valid()||busy||selected==null||!reviewed||!ACTIVE.contains(selected.phase)||selected.stopped||
       cancelClaims.contains(selected.id)||!canStop.getAsBoolean())return;
    Job exact=selected;
    new AlertDialog.Builder(owner).setTitle("Stop this Control job?")
      .setMessage("Job "+exact.id+". Only this exact locally tracked Windows job is affected. Its terminal outcome may require a status check.")
      .setPositiveButton("Request stop",(d,w)->{
        if(!valid()||busy||selected==null||!reviewed||!selected.equals(exact)||!canStop.getAsBoolean()||!cancelClaims.add(exact.id))return;
        try{
          request("POST",API+"/"+exact.id+"/stop",new JSONObject().put("request_fingerprint",exact.fingerprint),row->{
            Job actual=receipt(row);
            if(!actual.id.equals(exact.id)||!actual.fingerprint.equals(exact.fingerprint))
              throw new IllegalStateException("Different stop receipt");
            selected=actual;message.setText("Stop receipt: "+label(actual)+". Check status for exact terminal outcome.");
            ui.post(poll);
          });
        }catch(Exception error){message.setText("Stop request unconfirmed. Check the original receipt.");controls();}
      }).setNegativeButton("Keep job",null).show();
  }
}
