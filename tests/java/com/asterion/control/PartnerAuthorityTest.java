package com.asterion.control;

import android.app.Activity;
import android.app.AlertDialog;
import java.util.concurrent.TimeUnit;
import android.os.Bundle;
import java.util.ArrayList;
import java.util.List;
import java.util.UUID;
import org.json.JSONArray;
import org.json.JSONObject;

/** Real discovery, proposal, routing, persistence and capture, with a scripted OS boundary. */
public final class PartnerAuthorityTest {
    private static final String PKG="com.asterion.nexus", ACTION="download.enqueue";
    private static final String PIN="expected_authority_revision";
    private static final String ROUTE="{\"name\":\"download.enqueue\",\"intent\":\"download\",\"module\":\"downloader\"}";
    private static final String PACK="{\"pack_version\":1,\"actions\":["+ROUTE+"]}";
    private static final String MOVED=PACK.replace("downloader","other");
    private static final String AMBIGUOUS=PACK.replace("]}",","+ROUTE.replace("downloader","other")+"]}");
    private static final String CHANGED=PACK.replace("]}",",{\"name\":\"status\",\"intent\":\"status\"}]}");
    private static final List<String> failures=new ArrayList<>();
    private static int assertions;
    private static void check(boolean valid,String label){
        assertions++;
        if(!valid)failures.add(label);
    }
    static class Host extends Activity {
        int discoveries,invocations,statusChecks,cancellations;
        String pack=PACK,second,operationState;
        boolean omitEcho;
        Host() throws Exception {
            BrowserDownloadProvider provider=new BrowserDownloadProvider();provider.context=this;
            resolver=(uri,method,arg,extras)->{
                if(uri.equals(BrowserDownloadProvider.uri(this)))return provider.call(method,arg,extras);
                if(!("content://"+PKG+".asterion.bridge").equals(uri.value()))throw new AssertionError(uri);
                Bundle response=new Bundle();
                if(method.equals("asterion.v1.capabilities")){
                    discoveries++;
                    response.putString("result_json",discoveries==1||second==null?pack:second);
                }else if(method.equals("asterion.v1.invoke")){
                    invocations++;
                    if(!ACTION.equals(extras.getString("action","")))throw new AssertionError("Unexpected action");
                    if(omitEcho)response.putString("result_json","{\"ok\":true,\"status\":\"accepted\"}");
                    else response.putString("result_json","{\"ok\":true,\"status\":\"accepted\",\"request_id\":\""+
                        extras.getString("request_id","")+"\"}");
                }else if(method.equals("asterion.v1.status")||method.equals("asterion.v1.cancel")){
                    if(method.equals("asterion.v1.status"))statusChecks++;else cancellations++;
                    if(operationState==null)return null;
                    boolean success=!List.of("unavailable","failed","busy").contains(operationState);
                    response.putString("result_json","{\"ok\":"+success+",\"status\":\""+operationState+"\",\"request_id\":\""+
                        extras.getString("request_id","")+"\"}");
                }else throw new AssertionError(method);
                return response;
            };
            getSharedPreferences("app_bridge_v1",0).edit().putString("approved:"+PKG,AppBridge.signer(this,PKG))
                .putString("approval_epoch:"+PKG,"owner-approval-1").commit();
        }
    }
    private static JSONObject request() throws Exception {
        return new JSONObject().put("package",PKG).put("action",ACTION).put("payload",new JSONObject())
            .put("request_id","assistant-"+UUID.randomUUID());
    }
    private static void discovery()throws Exception{
        Host host=new Host();
        JSONObject list=AppBridge.list(host).getJSONArray("apps").getJSONObject(0);
        check(list.getBoolean("approved")&&host.discoveries==0,"listing requires no capability call");
        JSONObject pack=AppBridge.capabilities(host,PKG);
        check(pack.getBoolean("ok")&&pack.getInt("actions_count")==1,"legacy v1 pack still accepted");
        for(JSONObject observed:new JSONObject[]{list,pack}){
            JSONObject scope=observed.optJSONObject("nexus_library_access");
            check(scope!=null&&"asterion.nexus-corpus/1".equals(scope.optString("contract"))&&
                Boolean.FALSE.equals(scope.opt("read_granted_by_bridge"))&&
                Boolean.FALSE.equals(scope.opt("write_granted_by_bridge")),"v1 discovery is not a Library grant");
        }
        check(!pack.toString().contains("owner-approval-1")&&!pack.toString().contains(AppBridge.signer(host,PKG)),
              "no approval or signer leak");
        host.pack=new JSONObject(PACK).put("ok",true).put("owner_approved",true).put("capabilities_available",true)
            .put("requires_local_approval",false).put("package",PKG)
            .put("nexus_library_access",new JSONObject().put("read_granted_by_bridge",true)).toString();
        JSONObject positive=AppBridge.capabilities(host,PKG);
        check(positive.getBoolean("ok")&&!positive.getJSONObject("nexus_library_access").getBoolean("read_granted_by_bridge"),
              "provider cannot supply a Library grant through a declaration");
        for(String invalid:new String[]{"\"ok\":false","\"ok\":\"true\"","\"owner_approved\":false","\"requires_local_approval\":true",
                "\"capabilities_available\":false","\"package\":\"com.asterion.nexus.other\"","\"package\":null"}){
            Host denied=new Host();
            denied.pack="{"+invalid+","+PACK.substring(1);
            JSONObject observation=AppBridge.capabilities(denied,PKG);
            check(!observation.optBoolean("ok")&&!observation.has("actions")&&!observation.has("authority_revision"),
                  "denied pack accepted: "+invalid);
            JSONObject result=AppBridge.invoke(denied,request());
            check("not_dispatched".equals(result.optString("status"))&&denied.invocations==0,
                  "denied pack invoked: "+invalid);
        }
        for(String bad:new String[]{"null","{}",ROUTE.replace("\"downloader\"","false")}){
            Host partial=new Host();
            partial.pack=PACK.replace("]}",","+bad+"]}");
            JSONObject direct=AppBridge.invoke(partial,request());
            check("incomplete_partner_action_inventory".equals(direct.optString("capability_reason"))&&
                  !direct.optBoolean("dispatch_attempted")&&partial.invocations==0,"partial inventory accepted");
            JSONObject route=AppIntentFastPath.route(partial,request().put("intent","download"));
            check("signed_specialist_discovery_incomplete".equals(route.optString("status"))&&
                  !route.optBoolean("routed")&&partial.invocations==0,"partial inventory routed");
        }
        Host revoked=new Host();
        revoked.getSharedPreferences("app_bridge_v1",0).edit().putString("approved:"+PKG,"").commit();
        check(!AppBridge.capabilities(revoked,PKG).getBoolean("ok")&&revoked.discoveries==0,"revocation before discovery");
    }
    private static void assistant()throws Exception{
        for(String change:new String[]{"stable","approval","update","module","inventory"}){
            Host host=new Host();
            JSONObject action=request();
            AssistantCapabilities.validate(host,action);
            check(action.optString(PIN).matches("[a-f0-9]{64}"),"missing pin: "+change);
            switch(change){
                case "approval"->host.getSharedPreferences("app_bridge_v1",0).edit()
                        .putString("approval_epoch:"+PKG,"owner-approval-2").commit();
                case "update"->host.getPackageManager().installed.lastUpdateTime++;
                case "module"->host.pack=MOVED;
                case "inventory"->host.pack=CHANGED;
            }
            JSONObject reply=AppBridge.invoke(host,action);
            if(change.equals("stable")){
                check(host.invocations==1&&"accepted".equals(reply.optString("status")),"stable action not submitted");
                check(AppBridge.invoke(host,action).optBoolean("duplicate")&&host.invocations==1,"duplicate replay");
            }else check(host.invocations==0&&"not_dispatched".equals(reply.optString("status"))&&
                        "signed_partner_contract_changed".equals(reply.optString("reason")),"stale proposal: "+change);
        }
        for(boolean ambiguous:new boolean[]{true,false}){
            Host host=new Host();
            JSONObject action=request();
            if(ambiguous)host.pack=AMBIGUOUS; else action.put(PIN,"0".repeat(64));
            boolean rejected=false;
            try{AssistantCapabilities.validate(host,action);}catch(SecurityException expected){rejected=true;}
            check(rejected&&host.invocations==0,ambiguous?"ambiguous advertised action":"overwrote a prior pin");
        }
    }
    private static void intent()throws Exception{
        for(boolean changed:new boolean[]{false,true}){
            Host host=new Host();
            if(changed)host.second=CHANGED;
            JSONObject input=request().put("intent","download").put("module","downloader");
            JSONObject result=AppIntentFastPath.route(host,input);
            check(changed?!result.optBoolean("routed")&&host.invocations==0:
                  result.optBoolean("routed")&&host.invocations==1,"intent selection revision: "+changed);
        }
    }
    private static void browser()throws Exception{
        for(String change:new String[]{"stable","legacy","missing","approval","changed","ambiguous","module","version"}){
            Host host=new Host();
            if(change.equals("ambiguous"))host.pack=AMBIGUOUS;
            if(change.equals("legacy"))host.pack=PACK.replace(",\"module\":\"downloader\"","");
            BrowserDownloadProvider provider=new BrowserDownloadProvider();provider.context=host;
            JSONArray choices=new JSONObject(provider.call("discover",null,new Bundle()).getString("result_json",""))
                .getJSONArray("choices");
            if(change.equals("ambiguous")){
                check(choices.length()==0,"ambiguous download advertised");
                continue;
            }
            JSONObject selected=choices.getJSONObject(0);
            String revision=selected.optString("authority_revision","");
            check(revision.matches("[0-9a-f]{64}"),"browser choice lacks exact revision");
            Bundle args=new Bundle();
            args.putString("package",PKG);args.putString("action",ACTION);
            args.putString("request_id","browser-"+UUID.randomUUID());args.putString("url","https://example.org/a");
            if(!change.equals("missing"))args.putString(PIN,revision);
            args.putString("browser_route_review",selected.getString("browser_route_review"));
            args.putString("module",change.equals("module")?"other":selected.getString("module"));
            args.putInt("pack_version",change.equals("version")?7:selected.getInt("pack_version"));
            if(change.equals("approval"))host.getSharedPreferences("app_bridge_v1",0).edit()
                .putString("approval_epoch:"+PKG,"owner-approval-2").commit();
            if(change.equals("changed"))host.pack=MOVED;
            JSONObject result=new JSONObject(provider.call("submit",null,args).getString("result_json",""));
            boolean stable=change.equals("stable")||change.equals("legacy");
            check(stable?host.invocations==1&&result.optBoolean("ok"):
                  host.invocations==0&&!result.optBoolean("ok"),"browser selection revision: "+change);
            check(host.discoveries==(change.equals("missing")?1:2),"one discovery plus at most one recheck: "+change);
        }
    }
    private static AlertDialog choose(Host host,BrowserDownloadPanel browser)throws Exception{
        browser.choose("https://example.org/fixture",()->true);
        AlertDialog dialog=host.dialogs.poll(4,TimeUnit.SECONDS);
        if(dialog==null)throw new AssertionError("Missing browser result: "+host.notices);
        host.notices.clear();
        return dialog;
    }
    private static boolean libraryNotice(String text){
        return text.contains("Nexus Library")&&text.contains("through this bridge")
            &&text.contains("read originals")&&text.contains("write to project collections");
    }
    private static void ownerPresentation()throws Exception{
        String local="Open Assistant for local files",registry="Live capabilities & knowledge";
        for(int state=0;state<3;state++){
            boolean approved=state==2;
            OwnerPanel panel=new OwnerPanel(PKG,state!=0,approved);
            String text=String.join(" ",panel.labels);
            check(libraryNotice(text),"outbound approval mistaken for Library access: "+state);
            check(text.contains("+ New work")&&text.contains("Import a text source")&&text.contains("UTF-8")
                &&text.contains("Export result")&&text.contains("JSON"),"manual document routes: "+state);
            check(panel.rows.containsKey(registry)==approved,"registry action approval: "+state);
            check(panel.discoveries==0&&panel.invocations==0&&panel.localOpens==0,"opening partner panel dispatched");
            Runnable open=panel.rows.get(local);if(open!=null)open.run();
            check(panel.localOpens==1&&panel.discoveries==0&&panel.invocations==0,"manual route missing or attempted a partner call");
        }
        OwnerPanel pending=new OwnerPanel(PKG,true,false);pending.dialogs.clear();
        pending.rows.get("Authorize native bridge").run();
        String review=pending.dialogs.remove().message;
        check(libraryNotice(review)&&review.contains("download request")&&!review.contains("read-only actions")
            &&pending.discoveries==0&&pending.invocations==0,"approval review omits Library boundary");
        for(boolean available:new boolean[]{true,false}){
            OwnerPanel panel=new OwnerPanel(PKG,true,true);panel.labels.clear();panel.dialogs.clear();
            panel.pack=available?new JSONObject(PACK).put("nexus_library_access",new JSONObject()
                .put("read_granted_by_bridge",true).put("write_granted_by_bridge",true)).toString():"{}";
            panel.rows.get(registry).run();
            AlertDialog dialog=panel.dialogs.remove();
            String shown=String.join(" ",panel.labels)+dialog.message;
            check(libraryNotice(shown)&&shown.contains(ACTION)==available,"signed registry scope: "+available);
            check(panel.discoveries==1&&panel.invocations==0&&panel.localOpens==0,"registry made an extra request");
        }
        // A read-only registry must agree with the name-only v1 selector.
        // Identical declarations are deduplicated by AppBridge before display.
        for(String shape:List.of("empty","single","moved","copy","module","intent","mixed")){
            OwnerPanel panel=new OwnerPanel(PKG,true,true);panel.labels.clear();panel.dialogs.clear();
            JSONObject pack=new JSONObject(switch(shape){
                case "module","mixed"->AMBIGUOUS;
                case "moved"->MOVED;
                default->PACK;
            });
            JSONArray actions=pack.getJSONArray("actions");
            if(shape.equals("empty"))pack.put("actions",new JSONArray());
            if(shape.equals("copy"))actions.put(new JSONObject(ROUTE));
            if(shape.equals("intent"))actions.put(new JSONObject(ROUTE).put("intent","other"));
            if(shape.equals("mixed"))actions.put(new JSONObject().put("name","status").put("intent","status"));
            panel.pack=pack.put("knowledge",new JSONArray().put(new JSONObject().put("category","limit")
                .put("id","example").put("description","Example limit."))).toString();
            panel.rows.get(registry).run();
            String shown=String.join(" ",panel.labels);
            boolean conflict=List.of("module","intent","mixed").contains(shape);
            boolean single=List.of("single","moved","copy").contains(shape),mixed=shape.equals("mixed");
            String module=shape.equals("moved")?"other":"downloader";
            check(shown.contains(ACTION)==single,"registry exposed or dropped an action: "+shape);
            if(single)check(java.util.Collections.frequency(panel.labels,ACTION+" · download · "+module)==1,
                "registry did not identify the exact advertised module: "+shape);
            check(panel.labels.contains("Advertised actions · "+(single||mixed?1:0))&&
                panel.labels.contains("status · status")==mixed,"wrong registry inventory: "+shape);
            check(shown.contains("same action name")==conflict,"wrong ambiguity notice: "+shape);
            check(libraryNotice(shown)&&shown.contains("Example limit.")&&panel.discoveries==1&&
                panel.invocations==0&&panel.localOpens==0&&panel.statusChecks==0&&panel.cancellations==0,
                "registry changed scope, dropped knowledge or made an extra request: "+shape);
        }
        // An old or incomplete observation cannot establish an affordance.
        JSONObject scope=new JSONObject().put("contract",AppBridge.NEXUS_LIBRARY_CONTRACT)
            .put("read_granted_by_bridge",false).put("write_granted_by_bridge",false);
        JSONObject report=new JSONObject().put("package",PKG).put("nexus_library_access",scope);
        check(libraryNotice(pending.observedNotice(report)),"explicit negative scope discarded");
        for(String field:new String[]{"contract","read_granted_by_bridge","write_granted_by_bridge"}){
            JSONObject partial=new JSONObject(scope.toString());partial.remove(field);
            check(pending.observedNotice(report.put("nexus_library_access",partial)).contains("no read or write access verified"),
                "unverified report shown as current scope: "+field);
        }
        check(pending.observedNotice(report.put("nexus_library_access",scope).put("package","com.example.other"))
            .contains("no read or write access verified"),"unrelated scope accepted");
        OwnerPanel other=new OwnerPanel("com.example.other",true,true);
        check(!String.join(" ",other.labels).contains("Nexus Library")&&!other.rows.containsKey(local),
            "unrelated app shown Nexus controls");
    }
    private static void browserPresentation()throws Exception{
        Host inventory=new Host();
        String summary=AssistantCapabilities.inventory(inventory);
        check(summary.contains("Nexus Library")&&inventory.discoveries==0,"library scope absent from local inventory");
        for(String reason:new String[]{"owner_approval_required","signed_partner_local_approval_required"}){
            String issue=BrowserDownloadContract.transferIssue(reason);
            check(issue.contains("Tools → Manage applications → Nexus")&&issue.contains("Authorize native bridge")
                &&issue.contains("Nexus Library"),"transfer review route missing: "+reason);
        }
        for(String scenario:new String[]{"invisible","approval","denial","missing","ambiguous","invalid","oversized","malformed"}){
            Host host=new Host();
            String hint=switch(scenario){
                case "invisible"->{host.getPackageManager().visible=false;yield "cannot see";}
                case "approval"->{host.getSharedPreferences("app_bridge_v1",0).edit().putString("approved:"+PKG,"").commit();
                    yield "Tools → Manage applications → Nexus";}
                case "denial"->{host.pack=new JSONObject(PACK).put("ok",false).put("reason","private-contents").toString();
                    yield "did not confirm";}
                case "missing"->{host.pack=PACK.replace("\"intent\":\"download\"","\"intent\":\"status\"");yield "no download action";}
                case "ambiguous"->{host.pack=AMBIGUOUS;yield "more than one";}
                case "invalid"->{host.pack="{}";yield "unsupported";}
                case "oversized"->{host.pack=PACK+" ".repeat(8192);yield "unsupported";}
                default->{host.pack=PACK.replace("]}",",{\"name\":\"download.enqueue\"}]}");yield "incomplete";}
            };
            AlertDialog dialog=choose(host,new BrowserDownloadPanel(host));
            check(dialog.items.length==0&&dialog.message.contains(hint)&&!dialog.message.contains("private-contents"),
                  "unavailable explanation: "+scenario);
            check(host.invocations==0&&host.discoveries==(scenario.equals("invisible")||scenario.equals("approval")?0:1),
                  "unexpected call during discovery: "+scenario);
        }
        for(String scenario:new String[]{"accepted","stale","declined","unknown"}){
            Host host=new Host();
            BrowserDownloadPanel panel=new BrowserDownloadPanel(host);
            AlertDialog dialog=choose(host,panel);
            check(dialog.items.length==1&&dialog.items[0].contains("downloader"),"selected module not shown");
            if(scenario.equals("stale"))host.pack=MOVED;
            if(scenario.equals("declined"))host.pack=new JSONObject(PACK).put("ok",false).toString();
            if(scenario.equals("unknown"))host.omitEcho=true;
            dialog.select.select(dialog,0);
            String notice=host.notices.poll(4,TimeUnit.SECONDS);
            if(notice==null)throw new AssertionError("No transfer receipt");
            panel.show();
            String labels=String.join(" ",host.labels);
            if(scenario.equals("stale")||scenario.equals("declined")){
                String hint=scenario.equals("declined")?"did not confirm":"changed";
                check(host.invocations==0&&notice.contains(hint)&&labels.contains(hint),
                      "stale offer lacks recovery explanation");
                check(!host.labels.contains("Check status")&&!host.labels.contains("Cancel"),
                      "unsubmitted receipt offered remote controls");
            }else{
                check(host.invocations==1&&host.labels.contains("Check status")&&host.labels.contains("Cancel"),
                      "lost recovery controls: "+scenario);
                check(labels.contains(scenario.equals("accepted")?"accepted":"outcome unknown"),
                      "wrong observed status: "+scenario);
            }
        }
    }
    private static AlertDialog transferDialog(Host host)throws Exception{
        AlertDialog result=host.dialogs.poll(4,TimeUnit.SECONDS);
        if(result==null)throw new AssertionError("Missing transfer dialog");
        return result;
    }
    private static void renderTransfers(Host host,BrowserDownloadPanel panel)throws Exception{
        host.labels.clear();host.buttons.clear();panel.show();
        check("Specialist transfers".equals(transferDialog(host).title),"missing transfer list");
    }
    private static String checkTransfer(Host host,boolean cancel)throws Exception{
        host.buttons.get(cancel?"Cancel":"Check status").performClick();
        if(cancel){
            AlertDialog question=transferDialog(host);
            check("Request cancellation?".equals(question.title),"no cancellation confirmation");
            question.positive.select(question,0);
        }
        AlertDialog reply=transferDialog(host);
        check("Signed transfer receipt".equals(reply.title),"missing status feedback");
        return reply.message;
    }
    private static void receiptContinuity()throws Exception{
        for(String confirmed:List.of("completed","failed","running","cancel_requested","cancelled")){
            Host host=new Host();
            BrowserDownloadPanel panel=new BrowserDownloadPanel(host);
            AlertDialog offered=choose(host,panel);offered.select.select(offered,0);
            if(host.notices.poll(4,TimeUnit.SECONDS)==null)throw new AssertionError("Missing accepted transfer");
            renderTransfers(host,panel);
            android.widget.TextView oldCancel=host.buttons.get("Cancel");
            host.operationState=confirmed;
            boolean cancel=confirmed.startsWith("cancel");
            checkTransfer(host,cancel);
            renderTransfers(host,panel);
            String expected=confirmed.replace('_',' ');
            boolean cancellable="running".equals(confirmed);
            check(String.join(" ",host.labels).contains(expected),"missing initial receipt: "+confirmed);
            check(host.buttons.containsKey("Cancel")==cancellable,"unexpected cancellation button: "+confirmed);
            for(String transientState:new String[]{"unavailable",null}){
                host.operationState=transientState;
                String message=checkTransfer(host,false);
                check(message.contains("Last recorded: "+expected),"refresh discarded last state: "+confirmed);
                renderTransfers(host,panel);
                check(String.join(" ",host.labels).contains(expected),"transient check replaced state: "+confirmed);
                check(host.buttons.containsKey("Cancel")==cancellable,"refresh changed actions: "+confirmed);
            }
            if(!cancellable){
                oldCancel.performClick();
                AlertDialog question=transferDialog(host);question.positive.select(question,0);
                check(transferDialog(host).message.contains("No new cancellation was sent."),
                    "old confirmation attempted cancellation again: "+confirmed);
            }
            check(host.invocations==1&&host.statusChecks==(cancel?2:3)&&host.cancellations==(cancel?1:0),
                "operation replayed or switched: "+confirmed);
        }
    }
    private static void pendingCancellation()throws Exception{
        Host host=new Host();
        BrowserDownloadPanel panel=new BrowserDownloadPanel(host);
        AlertDialog offered=choose(host,panel);offered.select.select(offered,0);
        if(host.notices.poll(4,TimeUnit.SECONDS)==null)throw new AssertionError("Missing accepted transfer");
        renderTransfers(host,panel);
        host.operationState="busy";
        check(checkTransfer(host,true).contains("Cancellation not confirmed."),"busy treated as cancellation");
        renderTransfers(host,panel);
        check(host.buttons.containsKey("Cancel")&&String.join(" ",host.labels).contains("accepted"),
            "lost recovery after a busy cancellation check");
        host.operationState="cancel_requested";checkTransfer(host,true);renderTransfers(host,panel);
        check(!host.buttons.containsKey("Cancel")&&host.buttons.containsKey("Check status"),
            "requested cancellation must be checked, not repeated");
        host.operationState="cancelled";checkTransfer(host,false);renderTransfers(host,panel);
        check(!host.buttons.containsKey("Cancel")&&String.join(" ",host.labels).contains("cancelled"),
            "final cancellation was not observed");
        check(host.invocations==1&&host.statusChecks==1&&host.cancellations==2,"extra transfer or cancellation call");

        Host interrupted=new Host();
        BrowserDownloadPanel again=new BrowserDownloadPanel(interrupted);
        AlertDialog once=choose(interrupted,again);once.select.select(once,0);once.select.select(once,0);
        if(interrupted.notices.poll(4,TimeUnit.SECONDS)==null)throw new AssertionError("Missing submit acknowledgement");
        renderTransfers(interrupted,again);
        android.widget.TextView stale=interrupted.buttons.get("Cancel");
        check(checkTransfer(interrupted,true).contains("Cancellation not confirmed"),"missing receipt is not cancellation");
        again=new BrowserDownloadPanel(interrupted);renderTransfers(interrupted,again);
        check(!interrupted.buttons.containsKey("Cancel")&&interrupted.buttons.containsKey("Check status"),
              "recreated receipt offered another cancel after lost response");
        interrupted.operationState="running";checkTransfer(interrupted,false);renderTransfers(interrupted,again);
        check(!interrupted.buttons.containsKey("Cancel")&&String.join(" ",interrupted.labels).contains("do not resend"),
              "ordinary progress rearmed uncertain cancellation");
        stale.performClick();AlertDialog confirm=transferDialog(interrupted);confirm.positive.select(confirm,0);
        check(transferDialog(interrupted).message.contains("No new cancellation was sent")&&interrupted.cancellations==1,
              "stale dialog replayed the cancellation");
        check(interrupted.invocations==1&&interrupted.statusChecks==1,"reused chooser started an extra download");

        Host declined=new Host();
        var original=declined.resolver;
        declined.resolver=(u,m,arg,extras)->{
            if(!"asterion.v1.invoke".equals(m))return original.call(u,m,arg,extras);
            declined.invocations++;
            Bundle refusal=new Bundle();
            refusal.putString("result_json","{\"ok\":false,\"status\":\"not_dispatched\",\"request_id\":\""+
                extras.getString("request_id","")+"\"}");
            return refusal;
        };
        BrowserDownloadPanel refusalPanel=new BrowserDownloadPanel(declined);
        AlertDialog selection=choose(declined,refusalPanel);selection.select.select(selection,0);
        String refusal=declined.notices.poll(4,TimeUnit.SECONDS);
        renderTransfers(declined,refusalPanel);
        check(refusal!=null&&refusal.contains("did not start")&&!declined.buttons.containsKey("Cancel")&&
            !declined.buttons.containsKey("Check status")&&declined.invocations==1,
            "partner confirmed no job but UI still offers remote actions");
        var local=declined.getSharedPreferences("asterion_browser_session_v1",0);
        String key="specialist_download_receipts";
        JSONArray history=new JSONArray(local.getString(key,"[]"));
        history.getJSONObject(0).put("status","not_dispatched").remove("not_sent_detail");
        local.edit().putString(key,history.toString()).commit();
        renderTransfers(declined,refusalPanel);
        check(checkTransfer(declined,false).contains("did not start a job"),"old refusal receipt did not reconcile");
        renderTransfers(declined,refusalPanel);
        check(declined.statusChecks==0&&!declined.buttons.containsKey("Cancel")&&
            !declined.buttons.containsKey("Check status"),"legacy refusal retried the partner");
    }
    private static void nexusDownloaderWaits()throws Exception{
        Host host=new Host();
        host.pack=PACK.replace("\"pack_version\":1","\"pack_version\":2");
        BrowserDownloadPanel panel=new BrowserDownloadPanel(host);
        AlertDialog offer=choose(host,panel);offer.select.select(offer,0);
        if(host.notices.poll(4,TimeUnit.SECONDS)==null)throw new AssertionError("Missing submit acknowledgement");
        var original=host.resolver;
        var state=new java.util.concurrent.atomic.AtomicReference<>("running");
        host.resolver=(u,m,arg,extras)->{
            if(!"asterion.v1.status".equals(m))return original.call(u,m,arg,extras);
            host.statusChecks++;
            boolean rejected="rejected".equals(state.get());
            try{
                JSONObject receipt=new JSONObject().put("ok",!rejected).put("status",state.get())
                    .put("request_id",extras.getString("request_id",""))
                    .put("reason",rejected?"nexus_download_peer_approval_required":"not-for-Browser-users")
                    .put("bytes_received","99").put("total_bytes",101);
                Bundle out=new Bundle();out.putString("result_json",receipt.toString());return out;
            }catch(org.json.JSONException impossible){throw new AssertionError(impossible);}
        };
        renderTransfers(host,panel);
        check(checkTransfer(host,false).contains("running"),"initial owner action state");
        for(String awaiting:new String[]{"needs_auth","awaiting_approval"}){
            state.set(awaiting);renderTransfers(host,panel);
            String report=checkTransfer(host,false);
            check(report.contains("Resolve this in Nexus")&&report.contains("same receipt")&&
                !report.contains("99 / 101")&&!report.contains("not-for-Browser-users"),"provider gate or unverified progress: "+report);
            renderTransfers(host,panel);
            check(host.labels.stream().anyMatch(x->x.contains(BrowserDownloadContract.transferState(awaiting))),
                "awaiting state did not survive reopening Browser receipts");
        }
        state.set("rejected");renderTransfers(host,panel);
        check(checkTransfer(host,false).contains("Review peer approval in Nexus"),"temporary rejection not explained");
        state.set("running");renderTransfers(host,panel);
        check(checkTransfer(host,false).contains("running"),"temporary rejection became terminal");
        state.set("completed");renderTransfers(host,panel);
        check(checkTransfer(host,false).contains("receipt does not verify the saved file"),"mistook provider completion for verified download");
        state.set("needs_auth");renderTransfers(host,panel);
        check(checkTransfer(host,false).contains("Last recorded: completed"),"terminal receipt regressed to sign-in");
        check(host.invocations==1&&host.statusChecks==7&&host.cancellations==0,"checking owner action replayed a transfer");
        check(!PartnerDispatchPolicy.validReceipt(true,"needs_auth",PKG,"diagnostics.summary")&&
            !PartnerDispatchPolicy.validReceipt(true,"awaiting_approval","com.other",ACTION)&&
            !PartnerDispatchPolicy.validReceipt(false,"needs_auth",PKG,ACTION),
            "specialized status widened to another action/package or error envelope");
    }
    private static void chatDownloaderWaits()throws Exception{
        Host host=new Host();
        JSONObject invocation=request();
        String id=invocation.getString("request_id");
        check(AppBridge.invoke(host,invocation).getBoolean("ok"),"Chat transfer not admitted");
        AssistantActionRecord saved=new AssistantActionRecord(id,PKG,ACTION,"accepted","accepted");
        for(String state:List.of("running","needs_auth","awaiting_approval","running","completed")){
            host.operationState=state;
            JSONObject receipt=AppBridge.operation(host,PKG,id,false);
            check(PartnerReceiptView.fresh(saved,receipt),"Chat interpretation dropped signed "+state);
            AssistantActionRecord previous=saved;
            saved=ChatPanel.status(saved,receipt);
            check(PartnerReceiptView.recovered(previous,saved).observation.equals(state),"Chat restored stale record for "+state);
            check(state.equals(saved.observation),"Chat action card did not retain "+state);
            if(state.equals("needs_auth")||state.equals("awaiting_approval")){
                check(saved.shouldCheckAgain()&&saved.evidence().contains("in Nexus"),"no owner recovery in Chat for "+state);
                check(saved.canRequestCancellation()==state.equals("awaiting_approval"),"wrong cancel affordance during "+state);
                AssistantActionRecord unrelated=new AssistantActionRecord(id,PKG,"diagnostics.summary","accepted","running");
                JSONObject other=new JSONObject(receipt.toString()).put("action",unrelated.action);
                other.getJSONObject("result").put("action",unrelated.action);
                check(!PartnerReceiptView.fresh(unrelated,other)&&ChatPanel.status(unrelated,other)==unrelated,
                    "Downloader gate widened to unrelated Chat receipt");
            }
        }
        check(PartnerReceiptView.recovered(saved,saved.observed("needs_auth")).observation.equals("completed"),
            "stale cached owner gate regressed a completed Chat request");
        check(!saved.shouldCheckAgain()&&host.invocations==1&&host.statusChecks==5&&host.cancellations==0,
            "following owner action in Chat replayed/cancelled or lost the request");
    }
    private static void chatCancellation()throws Exception{
        ChatPanel host=new ChatPanel();
        JSONObject invocation=request();
        String id=invocation.getString("request_id");
        check(AppBridge.invoke(host,invocation).getBoolean("ok"),"Chat fixture was not admitted");
        ChatPanel.AssistantConversation c=host.session.conversation;
        ChatPanel.AssistantConversation.Message message=new ChatPanel.AssistantConversation.Message();
        c.messages.add(new ChatPanel.AssistantConversation.Message());c.messages.add(message);
        message.actionRecord=new AssistantActionRecord(id,PKG,ACTION,"accepted","accepted");
        host.click(c,message);AlertDialog stale=transferDialog(host);
        check(stale.message.contains(id)&&stale.message.contains(PKG)&&host.cancellations==0,"unreviewed or unbound Chat cancellation");
        host.session.conversation=new ChatPanel.AssistantConversation();stale.positive.select(stale,0);
        check(host.cancellations==0,"stale conversation confirmed a cancellation");
        host.session.conversation=c;host.click(c,message);AlertDialog fresh=transferDialog(host);
        host.operationState="cancel_requested";fresh.positive.select(fresh,0);
        check(host.cancellations==1&&host.invocations==1&&message.actionRecord.shouldCheckAgain()&&
              !message.actionRecord.canRequestCancellation()&&"cancel_requested".equals(message.actionRecord.observation),
              "Chat failed to distinguish a cancellation request from completion");
        fresh.positive.select(fresh,0);host.click(c,message);
        check(host.cancellations==1&&host.dialogs.isEmpty(),"duplicate Chat confirmation sent");
    }
    private static void durablePartnerResults()throws Exception{
        for(String scenario:List.of("no-output","projected","external","no-echo")){
            DurablePartnerHost host=new DurablePartnerHost();
            String action=scenario.equals("external")?ACTION:"status";
            host.pack=PACK.replace(ACTION,action);
            android.content.ContentResolver original=host.resolver;
            host.resolver=(uri,method,arg,extras)->{
                if(method.equals("asterion.v1.capabilities"))return original.call(uri,method,arg,extras);
                boolean status=method.equals("asterion.v1.status");
                if(status)host.statusChecks++;else if(method.equals("asterion.v1.invoke"))host.invocations++;
                else throw new AssertionError(method);
                try{
                    JSONObject receipt=new JSONObject().put("ok",true).put("status",status?"completed":"accepted")
                        .put("private_note","raw-provider-value-must-not-be-retained");
                    if(!status||!scenario.equals("no-echo"))receipt.put("request_id",extras.getString("request_id",""));
                    if(status&&scenario.equals("projected"))receipt.put("evidence",new JSONObject().put("package",PKG)
                        .put("version_code",12).put("private_value","not-for-checkpoint"));
                    Bundle response=new Bundle();response.putString("result_json",receipt.toString());return response;
                }catch(Exception invalid){throw new AssertionError(invalid);}
            };
            var execution=new DurablePartnerHost.ControlCognitiveTasks.Execution();
            JSONObject proposal=request().put("action",action);
            JSONObject result=host.run(proposal,execution);
            boolean metadata=scenario.equals("projected"),confirmed=!scenario.equals("no-echo");
            check(result.optBoolean("objectiveComplete",!metadata)==metadata&&result.optBoolean("blocked",metadata)!=metadata,
                  "durable task claimed completion without useful signed output: "+scenario);
            check(result.optBoolean("provider_completed",!confirmed)==confirmed&&
                  Boolean.FALSE.equals(result.opt("postconditions_independently_verified")),"provider vs postcondition: "+scenario);
            check(!result.toString().contains("raw-provider-value")&&!execution.saved.toString().contains("raw-provider-value")&&
                  !execution.saved.toString().contains("not-for-checkpoint"),"raw provider text persisted: "+scenario);
            if(metadata)check(result.toString().contains("version_code"),"useful verified metadata was lost");
            host.run(proposal,execution);
            check(host.invocations==1&&host.statusChecks==2,"recovered durable task replayed provider invoke");
        }
    }
    private static void synchronousPartnerResults()throws Exception{
        for(String scenario:List.of("inline","late-output","status-refusal","effect","declined","malformed","conflicting-terminal","conflicting-progress")){
            DurablePartnerHost host=new DurablePartnerHost();
            boolean external="effect".equals(scenario),late="late-output".equals(scenario),declined="declined".equals(scenario);
            boolean conflicting=scenario.startsWith("conflicting-");
            String action=external?ACTION:"diagnostics.summary";
            host.pack=PACK.replace(ACTION,action);
            android.content.ContentResolver original=host.resolver;
            host.resolver=(uri,method,arg,extras)->{
                if(method.equals("asterion.v1.capabilities"))return original.call(uri,method,arg,extras);
                boolean status=method.equals("asterion.v1.status");
                if(status)host.statusChecks++;else if(method.equals("asterion.v1.invoke"))host.invocations++;
                else throw new AssertionError(method);
                try{
                    if(status&&!late&&!scenario.equals("status-refusal")&&!conflicting)return null;
                    boolean refused=status&&scenario.equals("status-refusal");
                    JSONObject receipt=new JSONObject().put("ok",!declined&&!refused&&!(status&&scenario.equals("conflicting-terminal")))
                        .put("status",declined?"rejected":refused?"unavailable":status&&conflicting?
                            (scenario.equals("conflicting-terminal")?"failed":"running"):"completed")
                        .put("request_id",extras.getString("request_id",""));
                    if(late==status&&!refused&&!scenario.equals("status-refusal")&&!conflicting)
                        receipt.put("evidence",new JSONObject().put("package",PKG)
                            .put("version_code",scenario.equals("malformed")?Boolean.TRUE:17)
                            .put("private_note","must-never-enter-the-report"));
                    Bundle response=new Bundle();response.putString("result_json",receipt.toString());return response;
                }catch(Exception invalid){throw new AssertionError(invalid);}
            };
            var execution=new DurablePartnerHost.ControlCognitiveTasks.Execution();
            JSONObject proposal=request().put("action",action);
            JSONObject result=host.run(proposal,execution);
            boolean usable=scenario.equals("inline")||late;
            check(result.getBoolean("objectiveComplete")==usable&&result.getBoolean("blocked")!=usable,
                    "synchronous objective outcome: "+scenario);
            check(result.getBoolean("provider_completed")==(!declined&&!conflicting)&&Boolean.FALSE.equals(result.opt("postconditions_independently_verified")),
                    "synchronous receipt misrepresented as effect: "+scenario);
            check(result.optBoolean("ok")==(!declined&&!conflicting)&&!result.toString().contains("must-never-enter")&&
                    !execution.saved.toString().contains("must-never-enter"),"synchronous privacy/refusal: "+scenario);
            check(host.invocations==1&&host.statusChecks==((scenario.equals("inline")||declined)?0:1),"wrong initial Binder calls: "+scenario);
            if(conflicting){
                check("conflicting_partner_observations".equals(result.opt("blockKind"))&&
                    "conflicting_partner_observations".equals(execution.saved.opt("stage")),"conflicting observations not preserved: "+scenario);
                var reopened=new DurablePartnerHost.ControlCognitiveTasks.Execution();
                reopened.saved=new JSONObject(execution.saved.toString());
                int checks=host.statusChecks;
                JSONObject afterCrash=host.run(proposal,reopened);
                check(afterCrash.getBoolean("blocked")&&"conflicting_partner_observations".equals(afterCrash.opt("blockKind"))&&
                    !afterCrash.has("observation")&&host.invocations==1&&host.statusChecks==checks,"restart erased conflict: "+scenario);
            }
            host.getSharedPreferences("app_bridge_v1",0).edit().putString("approval_epoch:"+PKG,"different").commit();
            JSONObject recovered=host.run(proposal,execution);
            check(recovered.getBoolean("blocked")&&(conflicting?"conflicting_partner_observations":"awaiting_partner_authority").equals(recovered.opt("blockKind"))
                    &&!recovered.has("observation")&&host.invocations==1,"recovered stale authority: "+scenario);
        }
    }
    private static void unacknowledgedCancellation()throws Exception{
        Host host=new Host();
        JSONObject invocation=request();
        String id=invocation.getString("request_id");
        check(AppBridge.invoke(host,invocation).getBoolean("ok"),"test operation not admitted");
        // OS accepted the call; partner returned no receipt. A later caller
        // sharing the durable journal must observe, never send a second cancel.
        JSONObject uncertain=AppBridge.operation(host,PKG,id,true);
        check(!uncertain.getBoolean("ok")&&"outcome_unknown".equals(uncertain.optString("status")),"uncertain cancel called success");
        host.operationState="running";
        check("running".equals(AppBridge.operation(host,PKG,id,false).optString("status")),"read-only status unavailable");
        JSONObject repeat=AppBridge.operation(host,PKG,id,true);
        check(!repeat.optBoolean("dispatch_attempted",true)&&host.cancellations==1,"lost cancel receipt caused a second dispatch");
        host.operationState="cancelled";
        check("cancelled".equals(AppBridge.operation(host,PKG,id,false).optString("status")),"reconciled terminal result missing");
        check(host.invocations==1&&host.statusChecks==2,"reconciliation replayed the action");
    }
    private static void journalAvailability()throws Exception{
        String key="specialist_download_receipts";
        Host host=new Host();
        BrowserDownloadPanel panel=new BrowserDownloadPanel(host);
        AlertDialog offered=choose(host,panel);
        android.content.SharedPreferences journal=host.getSharedPreferences("asterion_browser_session_v1",0);
        // An interrupted local write is not a new, empty transfer history.
        String incomplete="[";
        journal.edit().putString(key,incomplete).commit();
        renderTransfers(host,panel);
        check(String.join(" ",host.labels).contains("unavailable"),"unreadable journal appeared empty");
        offered.select.select(offered,0);
        String note=host.notices.poll(4,TimeUnit.SECONDS);
        check(note!=null&&note.startsWith("Not sent.")&&host.invocations==0,"submission without a durable journal");
        check(incomplete.equals(journal.getString(key,"")),"unreadable journal overwritten");

        Host migrated=new Host();
        BrowserDownloadPanel recovered=new BrowserDownloadPanel(migrated);
        android.content.SharedPreferences history=migrated.getSharedPreferences("asterion_browser_session_v1",0);
        history.edit().putString(key,new JSONArray().put(JSONObject.NULL).toString()).commit();
        AlertDialog available=choose(migrated,recovered);available.select.select(available,0);
        if(migrated.notices.poll(4,TimeUnit.SECONDS)==null)throw new AssertionError("Missing new receipt");
        JSONArray kept=new JSONArray(history.getString(key,"[]"));
        check(kept.length()==2&&kept.isNull(1)&&migrated.invocations==1,"unrecognized local entry discarded");
        renderTransfers(migrated,recovered);
        check(migrated.buttons.containsKey("Check status")&&String.join(" ",migrated.labels).contains("unreadable"),
            "partial journal did not distinguish available from unavailable entries");
    }
    private static void versionReadback()throws Exception{
        for(String scenario:List.of("match","mismatch","untyped","other-action","other-package","stale")){
            Host host=new Host();
            String action=scenario.equals("other-action")?"download.enqueue":"status";
            host.pack=PACK.replace(ACTION,action);
            android.content.ContentResolver original=host.resolver;
            host.resolver=(uri,method,arg,extras)->{
                if(method.equals("asterion.v1.capabilities"))return original.call(uri,method,arg,extras);
                if(method.equals("asterion.v1.invoke"))host.invocations++;
                else if(method.equals("asterion.v1.status"))host.statusChecks++;
                else throw new AssertionError(method);
                try{
                    JSONObject evidence=new JSONObject().put("package",scenario.equals("other-package")?"com.other":PKG)
                        .put("version_code",scenario.equals("untyped")?"7":scenario.equals("mismatch")?8:7)
                        .put("engine_queue_state_verified",false).put("control_installed_version_code",1234567);
                    JSONObject receipt=new JSONObject().put("ok",true).put("status","completed")
                        .put("request_id",extras.getString("request_id","")).put("evidence",evidence)
                        .put("control_installed_version_code",1234567);
                    if(scenario.equals("stale"))host.getPackageManager().installed.lastUpdateTime++;
                    Bundle response=new Bundle();response.putString("result_json",receipt.toString());return response;
                }catch(Exception invalid){throw new AssertionError(invalid);}
            };
            JSONObject proposal=request().put("action",action);
            String id=proposal.getString("request_id");
            AssistantActionRecord r=new AssistantActionRecord(id,PKG,action,"accepted","completed");
            boolean eligible=scenario.equals("match")||scenario.equals("mismatch");
            JSONObject first=AppBridge.invoke(host,proposal);
            JSONObject second=AppBridge.operation(host,PKG,id,false);
            for(JSONObject observed:List.of(first,second)){
                check(observed.has("control_installed_version_code")==eligible,"unexpected independent evidence: "+scenario);
                String data=AssistantPartnerEvidence.capture(r,observed);
                JSONObject view=PartnerReceiptView.read(r.withData(data),false);
                check(view.has("installationCheck")==eligible&&!view.getBoolean("outputIndependentlyVerified")&&
                    !data.contains("1234567"),"provider fabricated OS or effect evidence: "+scenario);
                if(eligible){
                    JSONObject os=view.getJSONObject("installationCheck");
                    check(os.getLong("installedVersionCode")==7&&"android_package_manager".equals(os.getString("source"))&&
                            os.getBoolean("matchesProvider")==scenario.equals("match"),"version provenance: "+scenario);
                    check(!PartnerReceiptView.read(r.withData(data),true).has("installationCheck"),"revoked receipt exposed OS version");
                }
            }
            check(host.invocations==1&&host.statusChecks==(scenario.equals("stale")?0:1),"extra calls for version corroboration");
        }
    }
    private static void evidence()throws Exception{
        versionReadback();
        String id="assistant-"+UUID.randomUUID();
        AssistantActionRecord r=new AssistantActionRecord(id,PKG,"status","accepted","completed");
        JSONObject receipt=new JSONObject().put("ok",true).put("status","completed").put("request_id",id)
            .put("evidence",new JSONObject().put("package",PKG).put("version_code",12).put("private_value","not for history"));
        JSONObject response=new JSONObject().put("ok",true).put("status","completed").put("package",PKG)
            .put("request_id",id).put("result",receipt);
        String data=AssistantPartnerEvidence.capture(r,response);
        check(data.contains("provider_reported_metadata_only")&&!data.contains("private_value"),"provider-only scalar evidence");
        JSONObject source=receipt.getJSONObject("evidence");
        source.put("process_response_verified",1).put("version_code",true).put("android_sdk",2.4)
            .put("process_pss_kb",-1).put("engine_queue_state_verified",false).put("process_heap_used_bytes",0)
            .put("workmanager",new JSONObject().put("counts",new JSONObject().put("running",true).put("queued",1)));
        JSONObject fields=new JSONObject(AssistantPartnerEvidence.capture(r,response)).getJSONObject("values");
        check(!fields.has("process_response_verified")&&!fields.has("version_code")&&!fields.has("android_sdk")&&
            !fields.has("process_pss_kb")&&Boolean.FALSE.equals(fields.opt("engine_queue_state_verified"))&&
            fields.getLong("process_heap_used_bytes")==0&&fields.getJSONObject("workmanager").getJSONObject("counts").length()==1,
            "typed metadata projection preserves false and zero, never coerces malformed evidence");
        response.put("action","models.status");
        check(AssistantPartnerEvidence.capture(r,response).isEmpty(),"conflicting envelope action");
        response.remove("action");response.put("ok",false);
        check(AssistantPartnerEvidence.capture(r,response).isEmpty(),"failed outer envelope");
        response.put("ok",true);receipt.put("package","com.other");
        check(AssistantPartnerEvidence.capture(r,response).isEmpty(),"receipt from another package");
        receipt.put("package",PKG).put("ok","true");
        check(AssistantPartnerEvidence.capture(r,response).isEmpty(),"coercible rather than boolean evidence");
        receipt.put("ok",true);receipt.remove("request_id");
        check(AssistantPartnerEvidence.capture(r,response).isEmpty(),"unbound receipt");
    }
    public static void main(String[] args)throws Exception{
        int exit=1;
        try{
            discovery();assistant();intent();browser();ownerPresentation();browserPresentation();receiptContinuity();pendingCancellation();nexusDownloaderWaits();chatDownloaderWaits();chatCancellation();durablePartnerResults();synchronousPartnerResults();unacknowledgedCancellation();journalAvailability();evidence();
            if(!failures.isEmpty())throw new AssertionError(failures.size()+"/"+assertions+": "+failures);
            System.out.println("Partner authority checks passed: "+assertions);
            exit=0;
        }catch(Throwable failure){failure.printStackTrace();}
        // AppBridge's Android process pools deliberately outlive requests.
        System.exit(exit);
    }
}
