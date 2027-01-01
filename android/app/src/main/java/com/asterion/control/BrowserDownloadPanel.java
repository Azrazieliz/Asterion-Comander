package com.asterion.control;

import android.app.Activity;
import android.app.AlertDialog;
import android.content.Context;
import android.content.SharedPreferences;
import android.net.Uri;
import android.os.Bundle;
import android.view.Gravity;
import android.view.View;
import android.widget.LinearLayout;
import android.widget.ScrollView;
import android.widget.TextView;
import android.widget.Toast;
import org.json.JSONArray;
import org.json.JSONObject;
import java.util.ArrayList;
import java.util.List;
import java.util.UUID;
import java.util.concurrent.ExecutorService;
import java.util.concurrent.Executors;

/** Browser UI for the original signed transfer engine; it never downloads bytes itself. */
final class BrowserDownloadPanel {
    private static final ExecutorService IO=Executors.newSingleThreadExecutor();
    private final Activity owner;
    private final SharedPreferences journal;
    BrowserDownloadPanel(Activity a){
        owner=a;journal=a.getSharedPreferences("asterion_browser_session_v1",Context.MODE_PRIVATE);
    }
    private boolean alive(){return !owner.isFinishing()&&!owner.isDestroyed();}
    private void notice(String text){if(alive())Toast.makeText(owner,text,Toast.LENGTH_SHORT).show();}
    private JSONObject call(String method,Bundle args)throws Exception{
        Bundle result=owner.getContentResolver().call(BrowserDownloadProvider.uri(owner),method,null,args);
        if(result==null)throw new IllegalStateException("No internal transfer response");
        return new JSONObject(result.getString("result_json","{}"));
    }
    private TextView button(String title,Runnable action){
        TextView v=DesignSystem.text(owner,title,14,DesignSystem.TEXT,true);
        v.setGravity(Gravity.CENTER);v.setMinHeight(DesignSystem.dp(owner,48));
        v.setPadding(DesignSystem.dp(owner,12),0,DesignSystem.dp(owner,12),0);
        DesignSystem.clickable(v,owner,DesignSystem.SURFACE2,DesignSystem.EDGE,12);
        v.setOnClickListener(w->action.run());return v;
    }
    void choose(String url,java.util.function.BooleanSupplier stillCurrent){
        if(!BrowserDownloadContract.supportedUrl(url)){notice("Nexus transfers require an HTTPS link");return;}
        notice("Checking Nexus transfers");
        IO.execute(()->{
            try{
                JSONObject result=call("discover",new Bundle());
                JSONArray choices=result.optJSONArray("choices");
                owner.runOnUiThread(()->{
                    if(!alive())return;
                    if(!stillCurrent.getAsBoolean()){notice("The page changed. Start the download again from its page.");return;}
                    if(choices==null||choices.length()==0){
                        JSONArray reasons=result.optJSONArray("unavailable");
                        JSONObject problem=reasons==null?null:reasons.optJSONObject(0);
                        String reason=problem==null?"":problem.optString("reason");
                        new AlertDialog.Builder(owner).setTitle("Nexus download unavailable")
                            .setMessage(BrowserDownloadContract.transferIssue(reason)).setPositiveButton("Close",null).show();return;
                    }
                    List<JSONObject> offered=new ArrayList<>();List<String> names=new ArrayList<>();
                    for(int i=0;i<choices.length();i++){
                        JSONObject item=choices.optJSONObject(i);
                        if(item==null)continue;offered.add(item);
                        String module=item.optString("module","");
                        String route=item.optString("browser_route_review","");
                        names.add(item.optString("name")+" · "+(module.isEmpty()?"":module+" / ")+item.optString("action")+
                            (route.startsWith("protected:")?" · Current protected route acknowledged":
                            "ordinary".equals(route)?" · No Control IP protection requested":""));
                    }
                    // One visible offer authorizes at most one transfer, even if a stale
                    // list callback arrives again after dispatch acquired a fresh job ID.
                    java.util.concurrent.atomic.AtomicBoolean selected=new java.util.concurrent.atomic.AtomicBoolean();
                    new AlertDialog.Builder(owner).setTitle("Download with Nexus")
                        .setItems(names.toArray(new String[0]),(d,n)->{
                            if(!alive()||n<0||n>=offered.size()||!selected.compareAndSet(false,true))return;
                            if(!stillCurrent.getAsBoolean()){notice("The page changed. No transfer was sent.");return;}
                            chooseReceivingModule(url,offered.get(n),stillCurrent);
                        })
                        .setNegativeButton("Cancel",(d,w)->selected.set(true))
                        .setOnDismissListener(d->selected.set(true)).show();
                });
            }catch(Exception e){owner.runOnUiThread(()->notice("Signed transfer discovery unavailable"));}
        });
    }
    private JSONArray records(){
        try{return new JSONArray(journal.getString("specialist_download_receipts","[]"));}
        catch(Exception unavailable){return null;} // Unreadable is never an empty journal.
    }
    private static boolean readable(JSONObject row){
        return row!=null&&BrowserDownloadContract.canReadReceipt(row.optString("package"))&&
            BrowserDownloadContract.requestId(row.optString("request_id"));
    }
    private JSONObject find(String pkg,String id){
        JSONArray all=records();if(all==null)return null;
        for(int i=0;i<all.length();i++){
            JSONObject row=all.optJSONObject(i);
            if(readable(row)&&pkg.equals(row.opt("package"))&&id.equals(row.opt("request_id")))return row;
        }
        return null;
    }
    private boolean store(JSONObject item){
        JSONArray old=records(),next=new JSONArray();
        if(old==null||!readable(item))return false;
        next.put(item);
        for(int i=0;i<old.length();i++){
            JSONObject row=old.optJSONObject(i);
            if(!readable(row)||!item.optString("package").equals(row.optString("package"))||
                !item.optString("request_id").equals(row.optString("request_id")))next.put(old.opt(i));
        }
        // Never evict active, uncertain or unrecognized receipts.
        String encoded=next.toString();if(encoded==null)return false;
        try{return journal.edit().putString("specialist_download_receipts",encoded).commit();}
        catch(RuntimeException unavailable){return false;}
    }
    private void chooseReceivingModule(String url,JSONObject engine,java.util.function.BooleanSupplier stillCurrent){
        JSONArray receivers=engine.optJSONArray("receiving_modules");
        if(receivers==null||receivers.length()==0){notice("Nexus does not advertise any receiving modules.");return;}
        String[] names=new String[receivers.length()];for(int i=0;i<names.length;i++)names[i]=receivers.optString(i);
        java.util.concurrent.atomic.AtomicBoolean selected=new java.util.concurrent.atomic.AtomicBoolean();
        new AlertDialog.Builder(owner).setTitle("Send to Nexus")
            .setItems(names,(d,n)->{if(!alive()||n<0||n>=names.length||!selected.compareAndSet(false,true))return;
                if(stillCurrent.getAsBoolean())submit(url,engine,names[n]);else notice("The page changed. No transfer was sent.");})
            .setNegativeButton("Cancel",(d,w)->selected.set(true)).setOnDismissListener(d->selected.set(true)).show();
    }
    private void submit(String url,JSONObject engine,String receiver){
        final String pkg=engine.optString("package"),action=engine.optString("action"),id="browser-"+UUID.randomUUID();
        if(!BrowserDownloadContract.canDispatch(pkg,"download",url,id)){notice("Invalid signed transfer");return;}
        IO.execute(()->{
            boolean attempted=false;
            try{
                JSONObject row=new JSONObject().put("request_id",id).put("package",pkg)
                    .put("host",Uri.parse(url).getHost()).put("created_ms",System.currentTimeMillis())
                    .put("receiving_module",receiver).put("status","submission_unknown");
                Bundle request=args(row);request.putString("url",url);request.putString("action",action);
                request.putString("expected_authority_revision",engine.getString("authority_revision"));
                request.putString("browser_route_review",engine.getString("browser_route_review"));
                request.putString("module",engine.getString("module"));
                request.putString("receiving_module",receiver);
                request.putInt("pack_version",engine.getInt("pack_version"));
                if(!store(row))throw new IllegalStateException("Cannot save durable transfer receipt");
                attempted=true;
                JSONObject result=call("submit",request);
                row.put("status",result.optString("status","outcome_unknown"));
                // Only a bound pre-dispatch refusal proves there is no remote
                // job. Preserve status recovery for every uncertain submission.
                boolean notSent="not_dispatched".equals(result.opt("status"))&&
                    Boolean.FALSE.equals(result.opt("dispatch_attempted"))&&
                    id.equals(result.opt("request_id"))&&pkg.equals(result.opt("package"));
                if(notSent)row.put("not_sent_detail",BrowserDownloadContract.transferIssue(
                    result.optString("capability_reason",result.optString("reason"))));
                JSONObject receipt=result.optJSONObject("result");
                boolean declined=Boolean.TRUE.equals(result.opt("dispatch_attempted"))&&
                    Boolean.FALSE.equals(result.opt("ok"))&&"not_dispatched".equals(result.opt("status"))&&
                    pkg.equals(result.opt("package"))&&id.equals(result.opt("request_id"))&&receipt!=null&&
                    Boolean.FALSE.equals(receipt.opt("ok"))&&"not_dispatched".equals(receipt.opt("status"))&&
                    id.equals(receipt.opt("request_id"));
                if(declined)row.put("status","partner_not_dispatched").put("not_sent_detail",
                    "The transfer engine confirmed it did not start a job.");
                if(!store(row))throw new IllegalStateException("Cannot update durable transfer receipt");
                String feedback=notSent||declined?"Not sent. "+row.getString("not_sent_detail"):
                    "Transfer: "+BrowserDownloadContract.transferState(row.optString("status"));
                owner.runOnUiThread(()->notice(feedback));
            }catch(Exception e){
                String feedback=attempted?"Transfer outcome unavailable; check receipts before retrying":
                    "Not sent. Control could not prepare a local transfer receipt.";
                owner.runOnUiThread(()->notice(feedback));
            }
        });
    }
    private Bundle args(JSONObject row){
        Bundle b=new Bundle();b.putString("package",row.optString("package"));b.putString("request_id",row.optString("request_id"));return b;
    }
    void show(){
        if(!alive())return;
        LinearLayout rows=DesignSystem.vertical(owner);rows.setPadding(DesignSystem.dp(owner,16),DesignSystem.dp(owner,8),DesignSystem.dp(owner,16),DesignSystem.dp(owner,8));
        ScrollView scroll=new ScrollView(owner);scroll.addView(rows);
        AlertDialog dialog=new AlertDialog.Builder(owner).setTitle("Specialist transfers").setView(scroll).setPositiveButton("Close",null).create();
        JSONArray all=records();
        if(all==null){
            rows.addView(DesignSystem.text(owner,"Transfer receipts are unavailable. Existing records were not replaced.",
                14,DesignSystem.MUTED,false));
            dialog.show();return;
        }
        if(all.length()==0)rows.addView(DesignSystem.text(owner,"No signed transfer receipts.",14,DesignSystem.MUTED,false));
        boolean unreadable=false;
        for(int i=0;i<all.length();i++){
            JSONObject row=all.optJSONObject(i);
            if(!readable(row)){unreadable=true;continue;}
            String pkg=row.optString("package"),id=row.optString("request_id"),status=row.optString("status","outcome_unknown");
            TextView label=DesignSystem.text(owner,row.optString("host","Download")+" · "+BrowserDownloadContract.transferState(status),15,DesignSystem.TEXT,true);
            label.setPadding(0,DesignSystem.dp(owner,12),0,DesignSystem.dp(owner,6));rows.addView(label);
            if(("not_dispatched".equals(status)||"partner_not_dispatched".equals(status))&&row.has("not_sent_detail")){
                rows.addView(DesignSystem.text(owner,row.optString("not_sent_detail"),14,DesignSystem.MUTED,false));
                continue;
            }
            LinearLayout actions=DesignSystem.horizontal(owner);
            actions.addView(button("Check status",()->refresh(pkg,id,false,dialog)),new LinearLayout.LayoutParams(0,-2,1));
            if(row.optBoolean("cancel_check_only")&&!BrowserDownloadContract.terminal(status))
                rows.addView(DesignSystem.text(owner,"Cancellation already requested or unconfirmed. Check status; do not resend.",
                    14,DesignSystem.MUTED,false));
            if(!row.optBoolean("cancel_check_only")&&canCancel(status))actions.addView(button("Cancel",()->
                new AlertDialog.Builder(owner).setTitle("Request cancellation?").setMessage("Only the owning transfer engine can confirm cancellation.")
                    .setPositiveButton("Request",(d,w)->refresh(pkg,id,true,dialog)).setNegativeButton("Keep transfer",null).show()),new LinearLayout.LayoutParams(0,-2,1));
            rows.addView(actions);
        }
        if(unreadable)rows.addView(DesignSystem.text(owner,
            "Some saved receipts are unreadable in this version. Their records were kept.",14,DesignSystem.MUTED,false));
        dialog.show();
    }
    private static boolean canCancel(String state){
        return !BrowserDownloadContract.terminal(state)&&!"cancel_requested".equals(state)&&
            !"partner_not_dispatched".equals(state)&&!"needs_auth".equals(state);
    }
    private String checkReceipt(JSONObject row,boolean cancel)throws Exception{
        String prior=row.optString("status","outcome_unknown");
        String last="\nLast recorded: "+BrowserDownloadContract.transferState(prior);
        if("not_dispatched".equals(prior)&&row.has("not_sent_detail"))return "Not sent. "+row.optString("not_sent_detail");
        if(cancel&&(row.optBoolean("cancel_check_only")||!canCancel(prior)))return "No new cancellation was sent."+last;
        JSONObject response=call(cancel?"cancel":"status",args(row));
        String state=response.optString("status","outcome_unknown");
        JSONObject receipt=response.optJSONObject("result");
        String id=row.getString("request_id"),pkg=row.getString("package");
        boolean bound=id.equals(response.opt("request_id"))&&pkg.equals(response.opt("package"));
        // Outer action is bound by AppBridge to its original owner-approved
        // operation. A provider cannot self-declare a different action.
        String action=response.opt("action") instanceof String exact?exact:"";
        // Retain the main-process claim independently from progress, even if the
        // remote receipt was lost. Only the original journal can clear this flag.
        if(bound&&response.opt("control_cancel_claim") instanceof Boolean claimed&&
            row.optBoolean("cancel_check_only")!=claimed){
            row.put("cancel_check_only",claimed);store(row);
        }
        // Older Browser records stored a partner-side refusal as not_dispatched.
        // Reconcile it against this exact original service journal, not a fresh call.
        if(bound&&Boolean.FALSE.equals(response.opt("ok"))&&"partner_not_dispatched".equals(state)&&
            ("not_dispatched".equals(prior)||"partner_not_dispatched".equals(prior))){
            String detail="The transfer engine confirmed it did not start a job.";
            row.put("status",state).put("not_sent_detail",detail);
            return "Not sent. "+detail+(store(row)?"":" This update could not be saved locally.");
        }
        // A failed check is not a new job state. Match the durable bridge's
        // monotonic rule, including an explicit terminal failure receipt.
        if(receipt==null||!id.equals(response.opt("request_id"))||!pkg.equals(response.opt("package"))||
            !id.equals(receipt.opt("request_id"))||!state.equals(receipt.opt("status"))||
            !(response.opt("ok") instanceof Boolean ok)||!ok.equals(receipt.opt("ok"))||
            !PartnerDispatchPolicy.validReceipt(ok,state,pkg,action)||(!ok&&!PartnerDispatchPolicy.terminal(state))||
            (BrowserDownloadContract.terminal(prior)&&!prior.equals(state))||
            !PartnerDispatchPolicy.canObserve(prior,state,pkg,action)){
            if("receipt_authority_changed".equals(state))return "The approved app changed. The transfer could not be checked."+last;
            if(bound&&"nexus_download_peer_approval_required".equals(state))
                return "Nexus did not allow Control to read this transfer. Review peer approval in Nexus."+last;
            return (cancel?"Cancellation not confirmed.":"No new status confirmed.")+last;
        }
        row.put("status",state);
        boolean saved=store(row);
        StringBuilder info=new StringBuilder(BrowserDownloadContract.transferState(state));
        JSONObject progress=receipt.optJSONObject("progress");
        if(progress==null)progress=receipt.optJSONObject("result");
        if(progress==null)progress=receipt;
        Object totalValue=progress.has("total_bytes")?progress.opt("total_bytes"):progress.opt("bytes_total");
        long received=BrowserDownloadContract.counter(progress.opt("bytes_received"));
        long total=BrowserDownloadContract.counter(totalValue);
        if(received>=0&&total>=0&&received<=total)
            info.append("\nProvider reports ").append(received).append(" / ").append(total).append(" bytes");
        else if(received>=0&&totalValue==null)
            info.append("\nProvider reports ").append(received).append(" bytes received");
        if("completed".equals(state))info.append("\nThis receipt does not verify the saved file. Open it in the owning app to check it.");
        if("awaiting_approval".equals(state)||"needs_auth".equals(state))
            info.append("\nResolve this in Nexus, then check the same receipt. Do not send the link again.");
        if(cancel&&"engine_already_running_or_terminal".equals(receipt.opt("reason")))
            info.append("\nNexus did not stop the job. Control does not resend cancellation automatically.");
        if(!saved)info.append("\nThis update could not be saved locally. Check status again.");
        return info.toString();
    }
    private void refresh(String pkg,String id,boolean cancel,AlertDialog dialog){
        IO.execute(()->{
            JSONObject row=find(pkg,id);
            String feedback;
            if(row==null)feedback="This local transfer receipt is no longer available.";
            else try{feedback=checkReceipt(row,cancel);}
            catch(Exception e){
                feedback="No new status confirmed. No replay was attempted.\nLast recorded: "+
                    row.optString("status","outcome_unknown").replace('_',' ');
            }
            final String result=feedback;
            owner.runOnUiThread(()->{if(!alive()||!dialog.isShowing())return;
                new AlertDialog.Builder(owner).setTitle("Signed transfer receipt").setMessage(result)
                    .setPositiveButton("Close",(d,w)->{dialog.dismiss();show();}).show();
            });
        });
    }
}
