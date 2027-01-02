package com.asterion.control;

import android.app.Activity;
import android.app.AlertDialog;
import android.view.WindowManager;
import android.widget.ScrollView;
import android.widget.TextView;
import org.json.JSONObject;
import java.util.concurrent.Executor;
import java.util.function.BooleanSupplier;
import java.util.function.Consumer;

/** Recover exactly one prior provider receipt without re-executing the
 * operation. Local metadata is paginated before any explicit status request. */
final class ControlPartnerReceiptPanel {
    private final Activity owner;private final Executor work;private final BooleanSupplier active;private final Consumer<String> notice;
    private final String pkg,label;private volatile String peer;private long generation;private volatile boolean closed;
    private ControlPartnerReceiptPanel(Activity owner,Executor work,BooleanSupplier active,Consumer<String> notice,String pkg,String label){
        this.owner=owner;this.work=work;this.active=active;this.notice=notice;this.pkg=pkg;this.label=label;
    }
    static void show(Activity owner,Executor work,BooleanSupplier active,Consumer<String> notice,String pkg,String label){
        new ControlPartnerReceiptPanel(owner,work,active,notice,pkg,label).page(null);
    }
    private boolean current(){return !closed&&active.getAsBoolean()&&!owner.isFinishing()&&!owner.isDestroyed();}
    private void close(){closed=true;generation++;}
    private void show(AlertDialog dialog){dialog.setOnCancelListener(d->close());dialog.show();if(dialog.getWindow()!=null)dialog.getWindow().addFlags(WindowManager.LayoutParams.FLAG_SECURE);}
    private void page(String after){
        if(!current())return;long ticket=++generation;
        try{work.execute(()->{try{
            if(!current())return;String expected=peer==null?AppBridge.approvedExternalIdentity(owner,pkg):peer;
            PartnerReceiptJournal.Page page=AppBridge.localReceiptPage(owner,pkg,expected,after);
            owner.runOnUiThread(()->{
                if(!current()||ticket!=generation)return;
                try{if(!ControlSecurityPolicy.canTool(owner,"control_phone_app_invoke")||!expected.equals(AppBridge.approvedExternalIdentity(owner,pkg)))throw new SecurityException("Original approval changed");}
                catch(Exception changed){notice.accept("The original signed partner approval changed.");close();return;}
                peer=expected;
                String[] rows=page.entries().stream().map(e->e.action()+" · "+e.status()+"\n"+e.id()).toArray(String[]::new);
                AlertDialog.Builder builder=new AlertDialog.Builder(owner).setTitle(label+" · Original request journal")
                    .setNegativeButton("Close",(d,w)->close());
                if(rows.length==0)builder.setMessage("No exact receipt in the current signed approval and installed revision. Legacy, revoked or replaced authority receipts are not released.");
                else builder.setItems(rows,(d,i)->{if(current()&&ticket==generation)review(page.entries().get(i));});
                if(page.next()!=null)builder.setPositiveButton("More requests",(d,w)->page(page.next()));
                show(builder.create());
            });
        }catch(Exception changed){owner.runOnUiThread(()->{if(current()&&ticket==generation){notice.accept("The original signed partner journal is unavailable. No provider operation was contacted.");close();}});}});}
        catch(RuntimeException unavailable){notice.accept("The local journal could not be opened.");close();}
    }
    private void review(PartnerReceiptJournal.Entry selected){
        if(!current())return;long ticket=++generation;
        final PartnerReceiptJournal.Entry entry;
        try{entry=AppBridge.currentLocalReceipt(owner,pkg,peer,selected);}
        catch(Exception changed){notice.accept("Original approval or request identity changed.");close();return;}
        AlertDialog.Builder dialog=new AlertDialog.Builder(owner).setTitle("Review the original request")
            .setMessage(pkg+" / "+entry.action()+"\nRequest: "+entry.id()+"\nLast locally recorded status: "+entry.status()+
                "\nExact original payload SHA-256: "+entry.payloadSha()+"\n\nThe journal stores metadata, not request inputs or provider result text. No original operation is repeated.")
            .setNegativeButton("Back",(d,w)->page(null));
        if(entry.statusQueryable())dialog.setPositiveButton("Read its current receipt",(d,w)->{if(current()&&ticket==generation)status(entry);});
        show(dialog.create());
    }
    private void status(PartnerReceiptJournal.Entry entry){
        if(!current())return;long ticket=++generation;
        AlertDialog waiting=new AlertDialog.Builder(owner).setTitle("Reading original request status")
            .setMessage("Checking the selected existing receipt. The original operation is not repeated.")
            .setNegativeButton("Stop waiting",(d,w)->close()).create();
        show(waiting);
        try{work.execute(()->{try{
            if(!current())return;JSONObject result=AppBridge.recheckLocalReceipt(owner,pkg,peer,entry);
            owner.runOnUiThread(()->{if(waiting.isShowing())waiting.dismiss();if(current()&&ticket==generation)receipt(entry,result);});
        }catch(Exception changed){owner.runOnUiThread(()->{if(waiting.isShowing())waiting.dismiss();if(current()&&ticket==generation){notice.accept("The original receipt could not be established. No original operation was repeated.");page(null);}});}});
        }catch(RuntimeException unavailable){waiting.dismiss();notice.accept("The selected receipt read could not start.");}
    }
    private void receipt(PartnerReceiptJournal.Entry entry,JSONObject result){
        if(!current())return;
        try{AppBridge.currentLocalReceipt(owner,pkg,peer,entry);}
        catch(Exception changed){notice.accept("Original approval or request identity changed.");close();return;}
        JSONObject typed=result.optJSONObject("typedObservation");long ticket=++generation;
        AlertDialog.Builder dialog=new AlertDialog.Builder(owner).setTitle("Original provider receipt")
            .setMessage(pkg+" / "+entry.action()+"\nRequest: "+entry.id()+"\n"+(result.optBoolean("actualProviderStatusObserved")?"Observed provider-reported state: ":"No exact provider status established; local state: ")+result.optString("status","outcome_unknown")+
                "\n"+(typed==null?"No exact typed result returned.":"Exact declared typed result available for separate review.")+
                "\n\nProvider-reported status is not independently established world truth. Nothing was resent, cancelled or newly authorized.")
            .setNegativeButton("Back to journal",(d,w)->page(null));
        if(typed!=null)dialog.setPositiveButton("Review returned result",(d,w)->{
            if(current()&&ticket==generation)reveal(entry,typed);
        });
        show(dialog.create());
    }
    private void reveal(PartnerReceiptJournal.Entry entry,JSONObject typed){
        if(!current())return;long ticket=++generation;
        try{work.execute(()->{try{
            if(!current())return;AppBridge.currentLocalReceipt(owner,pkg,peer,entry);
            String raw=typed.getString("typedResultJson"),hash=typed.getString("typedResultSha256");
            if(!NexusLibraryProtocol.hash(raw.getBytes(java.nio.charset.StandardCharsets.UTF_8)).equals(hash))throw new SecurityException("Selected original receipt changed");
            owner.runOnUiThread(()->{if(!current()||ticket!=generation)return;
                try{AppBridge.currentLocalReceipt(owner,pkg,peer,entry);}
                catch(Exception changed){notice.accept("Original approval or request identity changed.");close();return;}
                TextView text=DesignSystem.text(owner,"Exact provider receipt SHA-256: "+typed.optString("providerReceiptSha256")+
                    "\nTyped result SHA-256: "+hash+"\n\n"+raw+"\n\nProvider-reported original result; no external action or new retention.",13,DesignSystem.TEXT,false);
                text.setTextIsSelectable(true);int pad=DesignSystem.dp(owner,16);text.setPadding(pad,pad,pad,pad);
                ScrollView scroll=new ScrollView(owner);scroll.addView(text);
                show(new AlertDialog.Builder(owner).setTitle(entry.action()+" · exact returned result").setView(scroll)
                    .setNegativeButton("Back to journal",(d,w)->page(null)).create());
            });
        }catch(Exception changed){owner.runOnUiThread(()->{if(current()&&ticket==generation){notice.accept("Original approval or returned result changed.");close();}});}});}
        catch(RuntimeException unavailable){notice.accept("The exact returned result could not be opened.");close();}
    }
}
