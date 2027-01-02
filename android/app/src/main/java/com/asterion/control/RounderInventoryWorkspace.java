package com.asterion.control;

import android.app.Activity;
import android.app.AlertDialog;
import android.view.WindowManager;
import android.widget.Button;
import android.widget.LinearLayout;
import android.widget.ScrollView;
import android.widget.TextView;
import org.json.JSONObject;
import java.util.UUID;
import java.util.concurrent.Executor;

/** Owner-selected native view of an existing Rounder folder inventory grant.
 * Only one page stays in this dialog; its paths are not persisted, exported,
 * attached to Chat, written to diagnostics or sent to another provider. */
final class RounderInventoryWorkspace {
    private final Activity owner;
    private final Executor worker;
    private final String revision;
    private final LinearLayout body,rows;
    private final TextView message;
    private final Button read,next,reconcile;
    private volatile boolean closed;
    private boolean busy,more,blocked;
    private String identity="",pending="",pendingAction="",cursor="";
    private RounderInventoryContract.Scope scope;
    private long seen,pages;
    private AlertDialog dialog;
    private RounderInventoryWorkspace(Activity owner,Executor worker,String revision){
        this.owner=owner;this.worker=worker;this.revision=revision;
        body=DesignSystem.vertical(owner);body.setPadding(dp(18),dp(10),dp(18),dp(10));
        message=DesignSystem.text(owner,"Rounder reads its own selected metadata index. A separate, active folder grant is required in Rounder. No files or media are opened.",14,DesignSystem.TEXT,false);
        body.addView(message);
        read=button("Read granted folder inventory",()->start(RounderInventoryContract.META));
        next=button("Read next page",()->start(RounderInventoryContract.PAGE));
        reconcile=button("Check the same request",()->dispatch(true));
        rows=DesignSystem.vertical(owner);body.addView(rows);
    }
    static boolean supports(JSONObject pack){return RounderInventoryContract.supports(pack);}
    static void show(Activity owner,Executor worker,JSONObject reviewedPack){
        if(!supports(reviewedPack)||owner.isFinishing()||owner.isDestroyed())return;
        new RounderInventoryWorkspace(owner,worker,reviewedPack.optString("authority_revision")).open();
    }
    private int dp(int value){return DesignSystem.dp(owner,value);}
    private Button button(String text,Runnable action){
        Button b=new Button(owner);b.setAllCaps(false);b.setText(text);b.setOnClickListener(v->action.run());body.addView(b);return b;
    }
    private void open(){
        ScrollView scroll=new ScrollView(owner);scroll.addView(body);
        dialog=new AlertDialog.Builder(owner).setTitle("Rounder · Granted folder inventory").setView(scroll).setNegativeButton("Close",null).create();
        dialog.setOnDismissListener(ignored->{closed=true;rows.removeAllViews();scope=null;identity="";pending="";pendingAction="";cursor="";});
        if(dialog.getWindow()!=null)dialog.getWindow().addFlags(WindowManager.LayoutParams.FLAG_SECURE);
        dialog.show();
        if(dialog.getWindow()!=null)dialog.getWindow().addFlags(WindowManager.LayoutParams.FLAG_SECURE);
        refresh();
    }
    private boolean viewCurrent(){return !closed&&!owner.isFinishing()&&!owner.isDestroyed();}
    private void refresh(){
        boolean ready=viewCurrent()&&!busy&&!blocked;
        read.setEnabled(ready&&pending.isEmpty()&&scope==null);
        next.setEnabled(ready&&pending.isEmpty()&&scope!=null&&more);
        reconcile.setEnabled(ready&&!pending.isEmpty());
    }
    private void start(String action){
        if(!viewCurrent()||busy||blocked||!pending.isEmpty())return;
        if(RounderInventoryContract.META.equals(action)&&scope!=null||
            RounderInventoryContract.PAGE.equals(action)&&(scope==null||!more))return;
        // An unknown receipt is never replaced with a fresh request ID.
        pending="rounder-inventory-"+UUID.randomUUID().toString().replace("-","");
        pendingAction=action;
        dispatch(false);
    }
    private void dispatch(boolean statusOnly){
        if(!viewCurrent()||busy||blocked||pending.isEmpty())return;
        busy=true;refresh();
        message.setText(statusOnly?"Checking the retained request. No new read is dispatched.":"Reading exact authorized Rounder metadata…");
        final String request=pending,action=pendingAction,originalIdentity=identity,after=cursor;
        final RounderInventoryContract.Scope originalScope=scope;
        final long priorSeen=seen;
        try{
            worker.execute(()->{
                try{
                    if(!viewCurrent())return;
                    String peer=AppBridge.approvedExternalIdentity(owner,RounderInventoryContract.PACKAGE);
                    if(!originalIdentity.isEmpty()&&!originalIdentity.equals(peer))throw new SecurityException("Original installed partner approval changed");
                    JSONObject observation;
                    if(statusOnly){
                        JSONObject currentPack=AppBridge.capabilities(owner,RounderInventoryContract.PACKAGE);
                        if(!supports(currentPack)||!revision.equals(currentPack.optString("authority_revision")))
                            throw new SecurityException("Original signed inventory capability changed");
                        if(!viewCurrent())return;
                        if(!peer.equals(AppBridge.approvedExternalIdentity(owner,RounderInventoryContract.PACKAGE)))throw new SecurityException("Original installed partner approval changed");
                        observation=AppBridge.operation(owner,RounderInventoryContract.PACKAGE,request,false);
                    }else{
                        JSONObject intent=RounderInventoryContract.invocation(revision,action,request,originalScope,after);
                        if(!viewCurrent())return;
                        if(!peer.equals(AppBridge.approvedExternalIdentity(owner,RounderInventoryContract.PACKAGE)))throw new SecurityException("Original installed partner approval changed");
                        observation=AppBridge.invokePinned(owner,intent);
                    }
                    if(!viewCurrent())return;
                    if(!peer.equals(AppBridge.approvedExternalIdentity(owner,RounderInventoryContract.PACKAGE)))
                        throw new SecurityException("Original installed partner approval changed");
                    RounderInventoryContract.Observation result=RounderInventoryContract.observe(observation,request,action);
                    RounderInventoryContract.Scope newScope=null;
                    RounderInventoryContract.Page page=null;
                    if("completed".equals(result.state())){
                        if(RounderInventoryContract.META.equals(action))newScope=RounderInventoryContract.scope(result.body());
                        else page=RounderInventoryContract.page(originalScope,after,priorSeen,result.body());
                    }
                    RounderInventoryContract.Scope metadata=newScope;RounderInventoryContract.Page outcome=page;
                    owner.runOnUiThread(()->deliver(request,peer,result.state(),metadata,outcome));
                }catch(SecurityException changed){
                    owner.runOnUiThread(()->fail(request,true));
                }catch(Exception unavailable){
                    owner.runOnUiThread(()->fail(request,false));
                }
            });
        }catch(java.util.concurrent.RejectedExecutionException unavailable){fail(request,false);}
    }
    private void fail(String request,boolean changed){
        if(!viewCurrent()||!request.equals(pending))return;
        busy=false;
        if(changed){
            blocked=true;rows.removeAllViews();scope=null;cursor="";
            message.setText("The original signed partner, grant or inventory identity changed. This review is closed; no replacement request was sent.");
        }else message.setText("No verified inventory receipt. Check this same request before making further reads.");
        refresh();
    }
    private void deliver(String request,String peer,String state,RounderInventoryContract.Scope metadata,RounderInventoryContract.Page page){
        if(!viewCurrent()||!request.equals(pending))return;
        try{
            if(!peer.equals(AppBridge.approvedExternalIdentity(owner,RounderInventoryContract.PACKAGE))){fail(request,true);return;}
        }catch(Exception changed){fail(request,true);return;}
        identity=peer;busy=false;
        switch(state){
            case "pending" -> message.setText("Rounder has not completed this inventory request. Check the same request when its index is ready.");
            case "unknown" -> message.setText("The original request outcome is unknown. Check the same request; no new read has been sent.");
            case "index_failed","unavailable" -> {
                rows.removeAllViews();scope=null;blocked=true;
                message.setText("Rounder did not establish the authorized inventory. Check the separate folder grant or index in Rounder and reopen this review.");
            }
            case "completed" -> {
                pending="";pendingAction="";
                rows.removeAllViews();
                if(metadata!=null){
                    scope=metadata;more=metadata.entries()>0;
                    message.setText("Verified provider-reported complete index\n"+display(metadata.root())+"\n"+metadata.entries()+" entries · "+(more?"Read the first page.":"No descendant entries."));
                }else if(page!=null){
                    pages++;seen=page.seen();cursor=page.next();more=page.more();
                    message.setText("Granted folder · "+display(scope.root())+"\nPage "+pages+" · "+seen+" / "+scope.entries()+" entries observed"+(more?"":" · Complete"));
                    for(RounderInventoryContract.Row row:page.rows()){
                        String detail=row.folder()?"Folder":display(row.type())+(row.bytes()==null||row.bytes()<0?"":" · "+row.bytes()+" bytes");
                        TextView text=DesignSystem.text(owner,display(row.path())+"\n"+detail,13,DesignSystem.TEXT,false);
                        text.setPadding(0,dp(9),0,dp(9));rows.addView(text);
                    }
                }else{blocked=true;message.setText("No verified inventory data.");}
            }
            default -> {blocked=true;rows.removeAllViews();message.setText("Inventory receipt unavailable.");}
        }
        refresh();
    }
    /** Keep unusual filename characters visible without turning them into
     * UI separators or directional instructions. Original paths remain exact
     * in the private cursor, never through this display projection. */
    private static String display(String value){
        StringBuilder text=new StringBuilder();value.codePoints().forEach(cp->{
            if(Character.isISOControl(cp)||Character.getType(cp)==Character.FORMAT)
                text.append(String.format(java.util.Locale.ROOT,"\\u%04x",cp));
            else text.appendCodePoint(cp);
        });return text.toString();
    }
}
