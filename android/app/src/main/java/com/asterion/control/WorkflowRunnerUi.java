package com.asterion.control;

import android.app.Activity;
import android.app.AlertDialog;
import android.content.Context;
import android.content.SharedPreferences;
import android.os.Handler;
import android.os.Looper;
import android.view.View;
import android.widget.LinearLayout;
import android.widget.ScrollView;
import android.widget.TextView;
import java.io.ByteArrayOutputStream;
import java.io.IOException;
import java.io.InputStream;
import java.net.HttpURLConnection;
import java.net.URL;
import java.nio.ByteBuffer;
import java.nio.charset.CodingErrorAction;
import java.nio.charset.StandardCharsets;
import java.security.MessageDigest;
import java.util.UUID;
import java.util.concurrent.ExecutorService;
import java.util.concurrent.Executors;
import org.json.JSONArray;
import org.json.JSONObject;

/** Native Android execution workbench for already owner-approved deterministic
 * Windows-hosted workflows. No model, approval secret, new transport, or
 * implicit run. The desktop authoring/approval contract remains authoritative. */
final class WorkflowRunnerUi {
    private static final String CONTRACT="exact_version_approval_v1";
    private static final String STORE="control_workflow_runner_v1";
    private static final Object RECEIPT_LOCK=new Object();
    private final Activity owner;
    private final Context app;
    private final SharedPreferences pairing,receipts;
    private final String origin,key,binding;
    private final ExecutorService worker=Executors.newSingleThreadExecutor();
    private final Handler main=new Handler(Looper.getMainLooper());
    private LinearLayout panel;
    private android.app.Dialog dialog;
    private ScrollView scroll;
    private TextView statusLine;
    private boolean closed,busy;
    private String selected="",notice="",receiptSnapshot;
    private JSONObject inspected;
    private long retryDelay=1800;
    private String renderedKey=null;
    private JSONObject library,definition,history,pending,session;
    private boolean pendingMatched,receiptUnreadable;
    private final Runnable poll=()->work(()->{readRetainedReceipt();notice="";});

    static void show(Activity owner){show(owner,null);}
    /** Voice supplies a review candidate only. Existing exact details, approval,
     * retained receipt and explicit Execute once controls remain authoritative. */
    static void show(Activity owner,VoiceWorkflowIntent intent){
        try{
            WorkflowRunnerUi ui=new WorkflowRunnerUi(owner);
            if(intent!=null)ui.selected=intent.workflowId();
            ui.open();
        }
        catch(Exception unavailable){new AlertDialog.Builder(owner).setTitle("Workflow execution")
            .setMessage("Existing Windows pairing is unavailable. Restore the authorized connection first.")
            .setPositiveButton("Close",null).show();}
    }
    private WorkflowRunnerUi(Activity owner)throws Exception{
        this.owner=owner;app=owner.getApplicationContext();
        pairing=app.getSharedPreferences("control",Context.MODE_PRIVATE);
        receipts=app.getSharedPreferences(STORE,Context.MODE_PRIVATE);
        origin=pairing.getString("url","").replaceAll("/+$","");
        key=pairing.getString("token","");
        if(origin.isEmpty()||key.length()<32)throw new IOException("Pairing unavailable");
        byte[] digest=MessageDigest.getInstance("SHA-256").digest((origin+"\n"+key).getBytes(StandardCharsets.UTF_8));
        StringBuilder text=new StringBuilder(64);
        for(byte b:digest)text.append(Character.forDigit((b&255)>>>4,16)).append(Character.forDigit(b&15,16));
        binding=text.toString();
    }
    private boolean currentPairing(){
        return origin.equals(pairing.getString("url","").replaceAll("/+$",""))&&key.equals(pairing.getString("token",""));
    }
    private boolean visible(){return !closed&&!owner.isFinishing()&&!owner.isDestroyed();}
    private static boolean skillId(String value){return VoiceWorkflowIntent.validId(value);}
    private static boolean nativeId(String value){return value!=null&&value.matches("[a-f0-9]{32}");}
    private static boolean terminal(String value){
        return java.util.Set.of("completed","failed","cancelled","timed_out","outcome_unknown").contains(value);
    }
    private static long integer(JSONObject value,String name){
        Object raw=value.opt(name);
        return raw instanceof Integer||raw instanceof Long?((Number)raw).longValue():-1;
    }
    private static boolean complete(JSONObject value){
        long total=integer(value,"steps_total");
        return "completed".equals(value.optString("state"))&&total>0&&total<=80&&
            integer(value,"completed_steps")==total&&integer(value,"failed_steps")==0;
    }
    static boolean matchesRun(JSONObject expected,JSONObject actual){
        return expected!=null&&actual!=null&&
            expected.optString("request_id").matches("phone-workflow-[a-f0-9]{32}")&&
            expected.optString("request_id").equals(actual.optString("request_id"))&&
            expected.optString("sha256").matches("[a-f0-9]{64}")&&
            expected.optString("sha256").equals(actual.optString("sha256"))&&
            integer(expected,"version")>0&&integer(expected,"version")==integer(actual,"version")&&
            integer(expected,"approval_ms")>0&&integer(expected,"approval_ms")==integer(actual,"approval_ms");
    }
    static boolean verifiedTerminal(JSONObject value){
        return value!=null&&terminal(value.optString("state"))&&
            (!"completed".equals(value.optString("state"))||complete(value));
    }
    private JSONObject readPending()throws Exception{
        synchronized(RECEIPT_LOCK){
            String raw=receipts.getString("pending",null);
            if(raw==null)return null;
            if(raw.length()>4096)throw new IOException("Local receipt oversized");
            JSONObject value=new JSONObject(raw);
            if(!skillId(value.optString("skill"))||!matchesRun(value,value)||
               !value.optString("pairing").matches("[a-f0-9]{64}"))throw new IOException("Local receipt invalid");
            return value;
        }
    }
    private boolean usesPairedRelay(){
        try{
            String network=TransportConnectivity.report(app).optString("network","");
            return "cellular".equals(network)||ControlPrivateVpn.requiresNativeWindowsRoute()||
                !ControlPrivateVpn.pairedLanStillValid(app);
        }catch(Exception unavailable){return true;}
    }
    private JSONObject request(String path,JSONObject body)throws Exception{
        if(!currentPairing())throw new IOException("Pairing changed");
        if(usesPairedRelay()){
            JSONObject receipt=WindowsReverseRpc.requestWindows(app,body==null?"GET":"POST","/api/v1"+path,key,body);
            if(!currentPairing())throw new IOException("Pairing changed");
            int code=receipt.getInt("status");
            if(code!=200)throw new IOException("Windows returned HTTP "+code);
            return receipt.getJSONObject("body");
        }
        // Every caller constructs one of the explicit existing workflow/session
        // routes below. No user-supplied URL, command or filesystem path.
        HttpURLConnection conn=ControlPrivateVpn.openPairedPc(app,new URL(origin+"/api/v1"+path));
        try{
            conn.setInstanceFollowRedirects(false);
            conn.setConnectTimeout(4000);conn.setReadTimeout(10000);
            conn.setRequestProperty("Authorization","Bearer "+key);
            if(body!=null){
                if(!currentPairing())throw new IOException("Pairing changed");
                byte[] bytes=body.toString().getBytes(StandardCharsets.UTF_8);
                conn.setRequestMethod("POST");conn.setDoOutput(true);
                conn.setRequestProperty("Content-Type","application/json");
                conn.setFixedLengthStreamingMode(bytes.length);
                try(java.io.OutputStream output=conn.getOutputStream()){output.write(bytes);}
            }
            int code=conn.getResponseCode();
            if(code!=200)throw new IOException("Windows HTTP "+code);
            byte[] raw;
            try(InputStream input=conn.getInputStream();ByteArrayOutputStream out=new ByteArrayOutputStream()){
                byte[] chunk=new byte[8192];int count;
                while((count=input.read(chunk))!=-1){
                    if(out.size()+count>262144)throw new IOException("Workflow receipt exceeds response budget");
                    out.write(chunk,0,count);
                }
                raw=out.toByteArray();
            }
            if(!currentPairing())throw new IOException("Pairing changed");
            String decoded=StandardCharsets.UTF_8.newDecoder().onMalformedInput(CodingErrorAction.REPORT)
                .onUnmappableCharacter(CodingErrorAction.REPORT).decode(ByteBuffer.wrap(raw)).toString();
            return new JSONObject(decoded);
        }finally{conn.disconnect();}
    }
    private JSONObject details(String id)throws Exception{
        if(!skillId(id))throw new IOException("Invalid workflow identity");
        JSONObject row=request("/v2/skills/"+id,null);
        if(!row.optBoolean("ok")||!id.equals(row.optString("id"))||
            !row.optString("sha256").matches("[a-f0-9]{64}")||row.optInt("version",0)<1||
            row.optJSONObject("definition")==null)throw new IOException("Workflow definition receipt invalid");
        JSONArray steps=row.getJSONObject("definition").optJSONArray("steps");
        if(steps==null||steps.length()<1||steps.length()>80)throw new IOException("Workflow steps invalid");
        return row;
    }
    private JSONObject runs(String id)throws Exception{return runs(id,null);}
    private JSONObject runs(String id,String requestId)throws Exception{
        if(!skillId(id))throw new IOException("Invalid workflow identity");
        if(requestId!=null&&!requestId.matches("phone-workflow-[a-f0-9]{32}"))
            throw new IOException("Invalid retained request identity");
        JSONObject row=request("/v2/skills/"+id+"/runs?limit=100"+
            (requestId==null?"":"&request_id="+requestId),null);
        if(!row.optBoolean("ok")||!row.optString("id").equals(id)||row.optJSONArray("items")==null)
            throw new IOException("Workflow history unavailable");
        return row;
    }
    private JSONObject findReceipt(JSONObject retained,JSONObject records)throws Exception{
        JSONArray items=records.getJSONArray("items");
        for(int i=0;i<items.length();i++){
            JSONObject row=items.getJSONObject(i);
            if(!retained.optString("request_id").equals(row.optString("request_id")))continue;
            if(!matchesRun(retained,row))throw new IOException("Retained workflow identity mismatch");
            JSONObject observed=row.optJSONObject("session");
            if(observed==null)throw new IOException("Native session receipt unavailable");
            return observed;
        }
        return null;
    }
    private void readRetainedReceipt()throws Exception{
        receiptSnapshot=receipts.getString("pending",null);
        pending=null;session=null;pendingMatched=false;receiptUnreadable=false;
        try{
            pending=readPending();
            if(pending!=null&&!binding.equals(pending.optString("pairing")))
                throw new IOException("Retained receipt belongs to earlier pairing");
        }catch(Exception invalid){
            receiptUnreadable=true;
            return;
        }
        if(pending==null)return;
        // A temporary network error is not an invalid local receipt.
        // Leave the exact pending ID visible and allow read-only retries.
        JSONObject records=runs(pending.optString("skill"),pending.optString("request_id"));
        session=findReceipt(pending,records);
        pendingMatched=session!=null;
    }
    private void readAll(String id)throws Exception{
        Exception failure=null;
        try{readRetainedReceipt();}catch(Exception unavailable){failure=unavailable;}
        if(!currentPairing()){
            library=null;definition=null;history=null;inspected=null;
            throw new IOException("Pairing changed");
        }
        try{
            JSONObject index=request("/v2/skills?limit=100",null);
            if(!index.optBoolean("ok")||index.optJSONArray("items")==null)throw new IOException("Workflow library unavailable");
            library=index;
        }catch(Exception unavailable){if(failure==null)failure=unavailable;}
        if(id.isEmpty()){definition=null;history=null;}
        else try{
            definition=details(id);history=runs(id);
        }catch(Exception unavailable){
            definition=null;history=null;
            if(failure==null)failure=unavailable;
        }
        if(failure!=null)throw failure;
    }
    private interface Work{void execute()throws Exception;}
    private void work(Work action){
        if(!visible()||busy)return;
        busy=true;main.removeCallbacks(poll);render();
        worker.execute(()->{
            String error="";
            try{action.execute();}
            catch(Exception unavailable){error="Operation not confirmed: "+unavailable.getClass().getSimpleName()+
                ". Review the retained receipt; no request is replayed.";}
            final String result=error;
            main.post(()->{
                if(!visible())return;
                busy=false;if(!result.isEmpty())notice=result;
                retryDelay=result.isEmpty()?1800:Math.min(30000,retryDelay*2);
                render();
                if(pending!=null&&!receiptUnreadable&&(!pendingMatched||session!=null&&!terminal(session.optString("state"))))
                    main.postDelayed(poll,retryDelay);
            });
        });
    }
    private void refresh(){
        final String id=selected;work(()->{readAll(id);notice="";});
    }
    private boolean canAdmit(){
        if(receiptUnreadable||!currentPairing())return false;
        if(pending==null)return true;
        return pendingMatched&&verifiedTerminal(session)&&!"outcome_unknown".equals(session.optString("state"));
    }
    private void start(JSONObject review){
        String id=review.optString("id");
        new AlertDialog.Builder(owner).setTitle("Execute exact approved workflow?")
            .setMessage(id+" · version "+review.optInt("version")+"\nTarget: "+review.optJSONObject("definition").optString("device")+
                "\nSHA-256: "+review.optString("sha256")+
                "\n\nExecute the reviewed steps once. A lost reply will be reconciled, never replayed.")
            .setNegativeButton("Cancel",null).setPositiveButton("Execute once",(d,w)->work(()->{
                JSONObject current=details(id);
                if(!CONTRACT.equals(current.optString("manual_execution_contract"))||
                    !"approved".equals(current.optString("state"))||current.optInt("version")!=review.optInt("version")||
                    !current.optString("sha256").equals(review.optString("sha256"))||
                    current.optLong("approved_ms")!=review.optLong("approved_ms")||current.optLong("approved_ms")<=0)
                    throw new IOException("Approved definition changed; review again");
                JSONObject admitted;
                synchronized(RECEIPT_LOCK){
                    JSONObject previous=readPending();
                    if(previous!=null){
                        if(!binding.equals(previous.optString("pairing")))throw new IOException("Previous pairing receipt");
                        JSONObject prior=findReceipt(previous,runs(previous.optString("skill"),previous.optString("request_id")));
                        if(!verifiedTerminal(prior)||"outcome_unknown".equals(prior.optString("state")))
                            throw new IOException("Previous execution still unresolved");
                    }
                    admitted=new JSONObject().put("skill",id).put("version",current.getInt("version"))
                        .put("sha256",current.getString("sha256")).put("approval_ms",current.getLong("approved_ms"))
                        .put("request_id","phone-workflow-"+UUID.randomUUID().toString().replace("-","")).put("pairing",binding);
                    if(!receipts.edit().putString("pending",admitted.toString()).commit())throw new IOException("Cannot retain admission");
                }
                pending=admitted;receiptSnapshot=admitted.toString();session=null;pendingMatched=false;receiptUnreadable=false;
                JSONObject payload=new JSONObject().put("version",admitted.getInt("version")).put("sha256",admitted.getString("sha256"))
                    .put("approval_ms",admitted.getLong("approval_ms")).put("request_id",admitted.getString("request_id"));
                try{
                    JSONObject result=request("/v2/skills/"+id+"/run",payload);
                    if(!result.optBoolean("ok")||!id.equals(result.optString("skill"))||!matchesRun(admitted,result))
                        throw new IOException("Admission identity mismatch");
                    notice="Admission received. Inspect the durable execution result.";
                }finally{
                    // The initial POST is never repeated. This is read-only
                    // reconciliation even if the response was lost.
                    try{readAll(id);}catch(Exception unavailable){}
                }
            })).show();
    }
    private void cancelCurrent(){
        if(pending==null||!pendingMatched||session==null||terminal(session.optString("state"))||
            !nativeId(session.optString("id")))return;
        final JSONObject retained=pending;final String id=session.optString("id");
        new AlertDialog.Builder(owner).setTitle("Cancel active workflow?")
            .setMessage("Request cancellation of this exact native session. Executed steps cannot be undone.")
            .setNegativeButton("Keep running",null).setPositiveButton("Cancel session",(d,w)->work(()->{
                JSONObject observed=findReceipt(retained,runs(retained.optString("skill"),retained.optString("request_id")));
                if(observed==null||!id.equals(observed.optString("id")))throw new IOException("Session identity changed");
                if(!terminal(observed.optString("state"))){
                    if(usesPairedRelay()){
                        JSONObject stop=request("/v2/skills/"+retained.getString("skill")+
                            "/runs/"+retained.getString("request_id")+"/cancel",new JSONObject()
                            .put("version",retained.getInt("version")).put("sha256",retained.getString("sha256"))
                            .put("approval_ms",retained.getLong("approval_ms")).put("session_id",id));
                        if(!stop.optBoolean("ok")||!matchesRun(retained,stop)||!id.equals(stop.optString("session_id"))||
                            !retained.optString("skill").equals(stop.optString("skill"))||stop.optJSONObject("cancellation")==null)
                            throw new IOException("Cancellation receipt identity mismatch");
                    }else request("/sessions/"+id+"/cancel",new JSONObject());
                }
                readAll(selected);
            })).show();
    }
    private void clearUncertain(){
        final String expected=receiptSnapshot;
        new AlertDialog.Builder(owner).setTitle("Dismiss unresolved local receipt?")
            .setMessage("Inspect the Windows execution history first. This only removes the phone's local reference, not the native operation or its history. Work may already have executed. Nothing is replayed.")
            .setNegativeButton("Keep receipt",null).setPositiveButton("Dismiss local reference",(d,w)->work(()->{
                synchronized(RECEIPT_LOCK){
                    if(!java.util.Objects.equals(expected,receipts.getString("pending",null)))
                        throw new IOException("Local receipt changed; refresh");
                    if(!receipts.edit().remove("pending").commit())throw new IOException("Local receipt retained");
                }
                readAll(selected);
            })).show();
    }
    private void inspect(String ident){
        if(!nativeId(ident))return;
        work(()->{
            JSONObject observed=request("/sessions/"+ident,null);
            if(!ident.equals(observed.optString("id")))throw new IOException("Session identity mismatch");
            inspected=observed;notice="";
        });
    }
    private static boolean exactPartnerReference(String session,JSONObject row){
        if(!nativeId(session)||row==null)return false;
        long index=integer(row,"step_index");
        String pkg=row.optString("package","");
        return index>=0&&index<80&&pkg.length()<=180&&pkg.matches("[A-Za-z][A-Za-z0-9_]*(?:\\.[A-Za-z][A-Za-z0-9_]*){1,12}")&&
            row.optString("request_id").equals("ctl-"+session+"-"+(index+1));
    }
    private void inspectPartner(String ident,JSONObject reference){
        if(!exactPartnerReference(ident,reference))return;
        work(()->{
            long step=integer(reference,"step_index");
            JSONObject observed=request("/sessions/"+ident+"/partner-status/"+step,new JSONObject());
            if(!exactPartnerReference(ident,observed)||integer(observed,"step_index")!=step||
                !reference.optString("package").equals(observed.optString("package"))||
                !Boolean.FALSE.equals(observed.opt("workflow_resumed"))||
                !Boolean.FALSE.equals(observed.opt("replay_allowed")))
                throw new IOException("App receipt did not match the retained operation");
            JSONObject refreshed=request("/sessions/"+ident,null);
            if(!ident.equals(refreshed.optString("id")))throw new IOException("Session identity mismatch");
            inspected=refreshed;
            String verification=observed.optString("verification","");
            notice="exact_partner_observation".equals(verification)?
                "App reported: "+phaseLabel(observed.optString("last_retained_state"))+". No action was repeated.":
                "conflicting_partner_terminal_receipt".equals(verification)?
                    "The app returned a conflicting result. The original receipt was preserved.":
                    "No new verified app result. No action was repeated.";
        });
    }
    private void partnerResults(JSONObject receipt){
        String id=receipt.optString("id");
        JSONArray appRuns=receipt.optJSONArray("partner_operations");
        if(!nativeId(id)||appRuns==null||appRuns.length()>80)return;
        boolean heading=false;
        for(int i=0;i<appRuns.length();i++){
            JSONObject row=appRuns.optJSONObject(i);
            if(!exactPartnerReference(id,row))continue;
            if(!heading){text("App operation receipts",true);heading=true;}
            String phase=row.optString("state","");
            text("Step "+(integer(row,"step_index")+1)+" · "+row.optString("package")+" · "+phaseLabel(phase),false);
            if(!java.util.Set.of("completed","failed","rejected","cancelled","not_dispatched").contains(phase))
                button("Check app result",!busy,()->inspectPartner(id,row));
        }
    }
    private void open(){
        OwnerWorkspace page=new OwnerWorkspace(owner,"Approved workflows");
        dialog=page.dialog;scroll=page.scroll;
        statusLine=page.text("",13,DesignSystem.MUTED,false);
        statusLine.setAccessibilityLiveRegion(View.ACCESSIBILITY_LIVE_REGION_POLITE);
        page.add(page.body,statusLine);
        panel=DesignSystem.vertical(owner);page.add(page.body,panel);
        page.bottomAction("Refresh",this::refresh);
        dialog.setOnDismissListener(d->{closed=true;main.removeCallbacks(poll);worker.shutdown();});
        try{
            receiptSnapshot=receipts.getString("pending",null);pending=readPending();
            if(pending!=null&&!binding.equals(pending.optString("pairing")))receiptUnreadable=true;
        }catch(Exception invalid){receiptUnreadable=true;}
        page.show();refresh();
    }
    private void text(String value,boolean title){
        TextView view=DesignSystem.text(owner,value,title?15:13,title?DesignSystem.TEXT:DesignSystem.MUTED,title);
        view.setPadding(0,DesignSystem.dp(owner,6),0,DesignSystem.dp(owner,5));panel.addView(view);
    }
    private void button(String value,boolean enabled,Runnable action){
        TextView view=DesignSystem.text(owner,value,14,enabled?DesignSystem.TEXT:DesignSystem.MUTED,true);
        view.setPadding(DesignSystem.dp(owner,12),DesignSystem.dp(owner,12),DesignSystem.dp(owner,12),DesignSystem.dp(owner,12));
        DesignSystem.clickable(view,owner,DesignSystem.SURFACE2,DesignSystem.EDGE,12);
        view.setMinHeight(DesignSystem.dp(owner,48));view.setFocusable(true);
        view.setEnabled(enabled);view.setOnClickListener(v->{if(enabled&&!busy)action.run();});panel.addView(view);
    }
    private static String phaseLabel(String state){
        return switch(state){
            case "queued"->"Waiting to start";
            case "running"->"Running";
            case "cancelling"->"Stopping";
            case "completed"->"Completed";
            case "cancelled"->"Stopped";
            case "failed"->"Failed";
            case "timed_out"->"Timed out";
            case "outcome_unknown","reserved"->"Outcome not confirmed";
            case "rejected","not_dispatched"->"Not started";
            case "accepted","ready"->"Accepted by app";
            case "in_progress"->"Running";
            case "cancel_requested"->"Stop requested";
            case "paused"->"Paused";
            case "approved"->"Approved";
            case "draft"->"Draft";
            case "revoked"->"Approval revoked";
            default->"Status unavailable";
        };
    }
    private static String targetLabel(String target){
        return switch(target){case "pc"->"Windows";case "phone"->"Phone";
            case "mixed"->"Windows and phone";default->"Unspecified device";};
    }
    private static String operationLabel(String kind){
        return switch(kind){
            case "health"->"Check connection";
            case "capture"->"Read screen";
            case "input"->"Send approved input";
            case "wait"->"Wait";
            case "assert_text"->"Check visible text";
            case "window"->"Read active Windows window";
            case "assert_window"->"Check active Windows window";
            case "assert_package","await_package"->"Check foreground app";
            case "assert_view"->"Check a visible app control";
            case "assert_partner_capability"->"Verify approved app capability";
            case "partner_invoke"->"Request approved app action";
            case "await_partner_operation"->"Check app action result";
            default->"Unknown operation";
        };
    }
    private void render(){
        if(!visible())return;
        String status=busy?"Checking Windows…":notice;
        statusLine.setVisibility(status.isEmpty()?View.GONE:View.VISIBLE);
        if(!status.contentEquals(statusLine.getText()))statusLine.setText(status);
        // Keep the focused receipt and scroll position while an unchanged
        // poll reads the host; do not rebuild its controls every 1.8 s.
        if(busy)return;
        boolean relay=usesPairedRelay();
        String key=currentPairing()+"\n"+relay+"\n"+selected+"\n"+receiptUnreadable+"\n"+pendingMatched+"\n"+
            String.valueOf(library)+"\n"+String.valueOf(definition)+"\n"+String.valueOf(history)+"\n"+
            String.valueOf(pending)+"\n"+String.valueOf(session)+"\n"+String.valueOf(inspected);
        if(key.equals(renderedKey))return;
        renderedKey=key;
        int previousY=scroll.getScrollY();
        panel.removeAllViews();
        scroll.post(()->{if(visible()&&key.equals(renderedKey))scroll.scrollTo(0,previousY);});
        if(relay)text("Connected over the secure relay. A run uses its existing Windows approval.",false);
        if(receiptUnreadable||pending!=null){
            text("Retained execution",true);
            if(pending!=null)text(pending.optString("skill")+" · v"+pending.optInt("version")+" · On this phone",false);
            if(receiptUnreadable||!pendingMatched)text("Admission or receipt unavailable. Do not repeat the operation.",false);
            else if(session!=null){
                String phase=session.optString("state","unknown");
                text("completed".equals(phase)?complete(session)?"Completed · all steps verified":"Completion evidence inconsistent":phaseLabel(phase),false);
                text("Verified steps: "+session.optInt("completed_steps",0)+" / "+session.optInt("steps_total",0)+
                    " · Failed: "+session.optInt("failed_steps",0),false);
                if(nativeId(session.optString("id")))button("View step results",!busy,()->inspect(session.optString("id")));
                if(!terminal(phase)&&nativeId(session.optString("id")))button("Stop this run",!busy,this::cancelCurrent);
            }
            if(receiptUnreadable||!pendingMatched||session!=null&&terminal(session.optString("state"))&&
                (!verifiedTerminal(session)||"outcome_unknown".equals(session.optString("state"))))
                button("Review and dismiss unresolved local reference",!busy,this::clearUncertain);
        }
        if(inspected!=null){
            text("Step results",true);
            text(phaseLabel(inspected.optString("state"))+" · Step "+inspected.optInt("current_step",0)+
                " / "+inspected.optInt("steps_total",0),false);
            JSONArray results=inspected.optJSONArray("results");
            if(results==null)text("Only the durable receipt survives host restart. Private live observations are not retained.",false);
            else for(int i=0;i<results.length();i++){
                JSONObject result=results.optJSONObject(i);if(result==null)continue;
                text("Step "+(result.optInt("index",i)+1)+" · "+operationLabel(result.optString("kind"))+" · "+
                    (result.optBoolean("ok")?"verified":result.optBoolean("skipped")?"skipped":"failed"),true);
                JSONObject observation=result.optJSONObject("observation");
                if(observation!=null){
                    if(observation.has("status"))text("App result: "+phaseLabel(observation.optString("status")),false);
                    if(observation.has("package"))text("App: "+observation.optString("package"),false);
                    if(observation.has("title"))text("Window: "+observation.optString("title"),false);
                    if(observation.optBoolean("completion_verified"))text("App completion verified.",false);
                }
                if(result.has("error"))text(result.optString("error"),false);
            }
            partnerResults(inspected);
            button("Close session evidence",!busy,()->{inspected=null;render();});
        }
        JSONObject reviewed=definition;
        if(selected.isEmpty()||reviewed==null||!selected.equals(reviewed.optString("id"))){
            text("Saved workflows",true);
            JSONArray items=library==null?null:library.optJSONArray("items");
            if(items==null||items.length()==0)text(library==null?"Could not read the Windows workflow library.":"No saved workflows.",false);
            else for(int i=0;i<items.length();i++){
                JSONObject row=items.optJSONObject(i);if(row==null||!skillId(row.optString("id")))continue;
                String id=row.optString("id");
                button(id+" · v"+row.optInt("version")+" · "+phaseLabel(row.optString("state")),!busy,()->{selected=id;inspected=null;refresh();});
            }
            return;
        }
        button("Choose another workflow",!busy,()->{selected="";inspected=null;refresh();});
        JSONObject def=reviewed.optJSONObject("definition");
        text(reviewed.optString("id")+" · version "+reviewed.optInt("version"),true);
        text(def.optString("description")+" · Target: "+targetLabel(def.optString("device"))+" · Timeout "+def.optInt("timeout_s")+" seconds",false);
        text(phaseLabel(reviewed.optString("state")),false);
        JSONArray steps=def.optJSONArray("steps");
        if(steps!=null)for(int i=0;i<steps.length();i++){
            JSONObject step=steps.optJSONObject(i);if(step==null)continue;
            text((i+1)+". "+operationLabel(step.optString("kind"))+" · "+targetLabel(step.optString("device",def.optString("device"))),true);
            if(step.has("text"))text("Expected: "+step.optString("text"),false);
            if(step.optInt("wait_ms")>0)text("Wait: "+step.optInt("wait_ms")+" ms",false);
            JSONArray dependencies=step.optJSONArray("depends_on");
            if(dependencies!=null&&dependencies.length()>0){
                java.util.List<String> preceding=new java.util.ArrayList<>();
                for(int d=0;d<dependencies.length();d++)preceding.add(Integer.toString(dependencies.optInt(d)+1));
                text("After steps "+String.join(", ",preceding),false);
            }
            JSONObject payload=step.optJSONObject("payload");
            if(payload!=null&&payload.length()>0){
                java.util.Iterator<String> names=payload.keys();
                while(names.hasNext()){String name=names.next();text(name+": "+payload.optString(name),false);}
            }
        }
        boolean contract=CONTRACT.equals(reviewed.optString("manual_execution_contract"));
        if(!contract)text("The installed Windows host does not support exact approval-bound execution. Coordinated update required.",false);
        button("Review and execute approved version",!busy&&contract&&"approved".equals(reviewed.optString("state"))&&
            reviewed.optLong("approved_ms")>0&&canAdmit(),()->start(reviewed));
        text("Retained execution history",true);
        JSONArray runs=history==null?null:history.optJSONArray("items");
        if(runs==null||runs.length()==0)text("No retained runs.",false);
        else for(int i=0;i<runs.length();i++){
            JSONObject row=runs.optJSONObject(i);if(row==null)continue;JSONObject observed=row.optJSONObject("session");
            if(observed==null)continue;
            String phase=observed.optString("state","unknown");
            text("v"+row.optInt("version")+" · "+("completed".equals(phase)&&!complete(observed)?"completion unverified":phaseLabel(phase)),false);
            String ident=observed.optString("id");
            if(nativeId(ident))button("Inspect this execution",!busy,()->inspect(ident));
        }
    }
}
