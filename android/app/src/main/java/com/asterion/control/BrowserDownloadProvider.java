package com.asterion.control;

import android.content.ContentProvider;
import android.content.ContentValues;
import android.content.Context;
import android.database.Cursor;
import android.net.Uri;
import android.os.Binder;
import android.os.Bundle;
import android.os.Process;
import org.json.JSONArray;
import org.json.JSONObject;

/**
 * Internal same-UID adapter to the ORIGINAL AppBridge in its owning main process.
 * Browser's isolated WebView process must not cache or independently mutate the
 * main-process approval/idempotency preferences. No exported or network endpoint.
 */
public final class BrowserDownloadProvider extends ContentProvider {
    static Uri uri(Context context){return Uri.parse("content://"+context.getPackageName()+".browser.download.internal");}
    @Override public boolean onCreate(){return true;}
    @Override public Bundle call(String method,String arg,Bundle extras){
        if(Binder.getCallingUid()!=Process.myUid())throw new SecurityException("Same application only");
        try{
            Context c=getContext();
            if(c==null)throw new IllegalStateException("Control context unavailable");
            JSONObject result;
            if("local_route".equals(method))result=ControlNexusRoutePublisher.localBrowserRouteReceipt(c);
            else if("discover".equals(method))result=discover(c);
            else{
                if(extras==null)throw new IllegalArgumentException("Missing request");
                String pkg=extras.getString("package","");
                String id=extras.getString("request_id","");
                if(!BrowserDownloadContract.canReadReceipt(pkg)||!BrowserDownloadContract.requestId(id))
                    throw new IllegalArgumentException("Not a Browser download operation");
                if("submit".equals(method)){
                    String url=extras.getString("url","");
                    String action=extras.getString("action","");
                    if(!BrowserDownloadContract.canDispatch(pkg,"download",url,id))
                        throw new IllegalArgumentException("Invalid download request");
                    // The chooser only selects an offer. Recheck its exact revision, module,
                    // intent and version in AppBridge's fresh pre-dispatch discovery.
                    String revision=extras.getString("expected_authority_revision","");
                    String module=extras.getString("module","");
                    int version=extras.getInt("pack_version",0);
                    if(!revision.matches("[a-f0-9]{64}")||version<1)
                        throw new SecurityException("Missing signed transfer selection");
                    String receiver=extras.getString("receiving_module", "");
                    JSONObject payload=new JSONObject().put("url",url);
                    if(!receiver.isBlank())payload.put("module",receiver);
                    String routeReview=extras.getString("browser_route_review","");
                    if(!ControlNexusRoutePublisher.matchesBrowserDownloadRoute(c,routeReview))
                        result=new JSONObject().put("ok",false).put("package",pkg).put("request_id",id)
                            .put("status","not_dispatched").put("reason","browser_download_protection_changed")
                            .put("dispatch_attempted",false).put("retry_safe",false);
                    else result=AppBridge.invokeBrowserDownload(c,new JSONObject().put("package",pkg).put("action",action)
                        .put("expected_authority_revision",revision).put("request_id",id)
                        .put("payload",payload),module,version,routeReview);
                }else if("status".equals(method)||"cancel".equals(method)){
                    result=AppBridge.operation(c,pkg,id,"cancel".equals(method));
                    // Local write-ahead evidence, never a claim from the remote provider.
                    result.put("control_cancel_claim",AppBridge.cancellationClaimed(c,id));
                }else throw new IllegalArgumentException("Unknown internal method");
            }
            return reply(result);
        }catch(Exception e){
            JSONObject error=new JSONObject();
            try{error.put("ok",false).put("status","unavailable").put("reason",e.getClass().getSimpleName());}
            catch(Exception ignored){}
            return reply(error);
        }
    }
    private static JSONObject discover(Context c)throws Exception{
        String routeReview=ControlNexusRoutePublisher.browserDownloadRouteReview(c);
        if(routeReview.isEmpty())return new JSONObject().put("ok",true).put("choices",new JSONArray())
            .put("unavailable",new JSONArray().put(new JSONObject().put("package",BrowserDownloadContract.NEXUS)
                .put("reason","browser_download_protection_unverified")));
        JSONObject inventory=AppBridge.list(c);
        JSONArray installed=inventory.getJSONArray("apps");
        JSONArray choices=new JSONArray(),unavailable=new JSONArray();
        String reason=inventory.optBoolean("truncated")?"bridge_inventory_truncated":"nexus_bridge_not_visible";
        for(int i=0;i<installed.length();i++){
            JSONObject app=installed.optJSONObject(i);if(app==null)continue;
            String pkg=app.optString("package");
            if(!BrowserDownloadContract.NEXUS.equals(pkg))continue;
            if(!app.optBoolean("approved")){reason="owner_approval_required";break;}
            try{
                JSONObject pack=AppBridge.capabilities(c,pkg);
                if(!pack.optBoolean("ok")||!pack.optBoolean("owner_approved")||!pack.optBoolean("capabilities_available")){
                    reason=pack.optString("reason","capability_unavailable");break;
                }
                JSONArray actions=pack.getJSONArray("actions");
                reason="signed_download_not_advertised";
                for(int j=0;j<actions.length();j++){
                    JSONObject row=actions.getJSONObject(j);
                    if(!"download".equals(row.optString("intent")))continue;
                    if(!AppBridge.uniqueAction(actions,row.getString("name"))){
                        reason="ambiguous_partner_action_name";continue;
                    }
                    choices.put(new JSONObject().put("package",pkg).put("name",app.optString("name",pkg))
                        .put("action",row.getString("name")).put("module",row.optString("module",""))
                        .put("pack_version",pack.getInt("pack_version"))
                        .put("authority_revision",pack.getString("authority_revision"))
                        .put("receiving_modules",row.optJSONArray("receiving_modules"))
                        .put("browser_route_review",routeReview));
                }
            }catch(Exception e){reason="capability_unavailable";}
            break;
        }
        if(!ControlNexusRoutePublisher.matchesBrowserDownloadRoute(c,routeReview)){
            choices=new JSONArray();reason="browser_download_protection_changed";
        }
        if(choices.length()==0)unavailable.put(new JSONObject()
            .put("package",BrowserDownloadContract.NEXUS).put("reason",reason));
        return new JSONObject().put("ok",true).put("choices",choices).put("unavailable",unavailable);
    }
    private static Bundle reply(JSONObject data){Bundle out=new Bundle();out.putString("result_json",data.toString());return out;}
    @Override public Cursor query(Uri u,String[] p,String s,String[] a,String sort){return null;}
    @Override public String getType(Uri u){return null;}
    @Override public Uri insert(Uri u,ContentValues values){throw new UnsupportedOperationException();}
    @Override public int delete(Uri u,String s,String[] a){throw new UnsupportedOperationException();}
    @Override public int update(Uri u,ContentValues values,String s,String[] a){throw new UnsupportedOperationException();}
}
