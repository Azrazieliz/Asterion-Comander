package com.asterion.control;

import android.app.Activity;
import android.content.Intent;
import android.net.Uri;
import android.os.Bundle;
import android.os.Handler;
import android.os.Looper;
import android.view.WindowManager;
import android.webkit.WebResourceRequest;
import android.webkit.WebView;
import android.webkit.WebViewClient;
import android.widget.LinearLayout;
import android.widget.TextView;
import org.json.JSONObject;

import java.util.Locale;
import java.util.regex.Pattern;

/**
 * First-party Proton WireGuard account portal. The owner authenticates with
 * Proton directly; Control creates one eligible free Android configuration
 * using the provider's displayed form, not a private API or copied session.
 * The key is returned only to this app's explicit, non-exported caller.
 * No general JavaScript interface, download file, credentials or logs.
 */
public final class VpnProviderEnrollmentActivity extends Activity {
    private static final String PORTAL="https://account.protonvpn.com/downloads";
    private static final Pattern FREE_SERVER=Pattern.compile("[A-Z]{2}-FREE#[0-9]{1,6}");
    private static boolean directoryReady;
    private WebView web;
    private TextView status;
    private final Handler ui=new Handler(Looper.getMainLooper());
    private boolean running,busy,issued,finished;
    private String directCountry="",chosen="";
    private long deadline;
    private final Runnable tick=this::step;

    private static boolean official(String url){
        try{
            Uri u=Uri.parse(url);
            String host=u.getHost();
            return "https".equals(u.getScheme())&&u.getUserInfo()==null&&
                (u.getPort()==-1||u.getPort()==443)&&
                ("account.protonvpn.com".equals(host)||"account.proton.me".equals(host));
        }catch(RuntimeException invalid){return false;}
    }
    private static boolean portal(String url){
        if(!official(url))return false;
        Uri u=Uri.parse(url);
        return "account.protonvpn.com".equals(u.getHost())&&
            u.getPath()!=null&&(u.getPath().equals("/downloads")||u.getPath().startsWith("/downloads/"));
    }

    @Override public void onCreate(Bundle saved){
        super.onCreate(saved);
        getWindow().addFlags(WindowManager.LayoutParams.FLAG_SECURE);
        // Never repeat an uncertain certificate creation after recreation.
        if(saved!=null){setResult(RESULT_CANCELED);finish();return;}
        if(!directoryReady){WebView.setDataDirectorySuffix("asterion_vpn_setup");directoryReady=true;}
        String supplied=getIntent().getStringExtra("direct_country");
        directCountry=VpnEvidencePolicy.validExitCountry(supplied)?supplied:"";
        deadline=android.os.SystemClock.elapsedRealtime()+15*60*1000L;
        LinearLayout root=new LinearLayout(this);root.setOrientation(LinearLayout.VERTICAL);
        status=new TextView(this);status.setPadding(20,16,20,16);
        status.setText("Sign in to Proton if requested. Control will select a free foreign server and generate the profile.");
        root.addView(status);
        web=new WebView(this);
        web.getSettings().setJavaScriptEnabled(true);
        web.getSettings().setDomStorageEnabled(true);
        web.getSettings().setAllowFileAccess(false);
        web.getSettings().setAllowContentAccess(false);
        web.getSettings().setJavaScriptCanOpenWindowsAutomatically(false);
        web.getSettings().setMixedContentMode(android.webkit.WebSettings.MIXED_CONTENT_NEVER_ALLOW);
        web.getSettings().setSafeBrowsingEnabled(true);
        web.setWebViewClient(new WebViewClient(){
            @Override public boolean shouldOverrideUrlLoading(WebView w,WebResourceRequest request){
                return request.isForMainFrame()&&!official(request.getUrl().toString());
            }
            @Override public void onReceivedSslError(WebView w,android.webkit.SslErrorHandler h,android.net.http.SslError error){h.cancel();}
            @Override public void onPageFinished(WebView w,String url){if(running)queue();}
        });
        root.addView(web,new LinearLayout.LayoutParams(-1,0,1));
        setContentView(root);
        web.loadUrl(PORTAL);
    }
    @Override protected void onResume(){super.onResume();running=true;queue();}
    @Override protected void onPause(){running=false;ui.removeCallbacks(tick);super.onPause();}
    @Override protected void onDestroy(){
        finished=true;ui.removeCallbacks(tick);
        if(web!=null){web.stopLoading();web.destroy();web=null;}
        super.onDestroy();
    }
    private void queue(){ui.removeCallbacks(tick);if(running&&!finished)ui.postDelayed(tick,700);}
    // The form identifiers and eligible server rows come from Proton's
    // published WebClients source. Only official top-level settings are read.
    // The user controls provider login, MFA, human verification and terms.
    private String script(){
        return """
            (function(direct,chosen,issued){
              if(location.protocol!=='https:'||location.hostname!=='account.protonvpn.com'||
                 !(/^\\/downloads(?:\\/|$)/.test(location.pathname)))return {state:'auth'};
              const visible=e=>e&&e.getClientRects().length>0;
              if(issued){
                const matches=[...document.querySelectorAll('textarea[readonly]')].filter(e=>
                  visible(e)&&e.value.startsWith('[Interface]')&&e.value.length<=16000&&
                  e.value.includes('# '+chosen+'\\n')&&e.value.includes('[Peer]'));
                if(matches.length===1)return {state:'ready',configuration:matches[0].value,server:chosen};
                return {state:'generating'};
              }
              const name=document.getElementById('certificate-device-name');
              if(!visible(name)||name.tagName!=='INPUT')return {state:'waiting'};
              const form=name.closest('form');if(!form)return {state:'waiting'};
              const free=form.querySelector('input[name="category-list"][value="Free"]');
              if(!free)return {state:'waiting'};
              if(!free.checked){free.click();return {state:'free'};}
              // The provider controls the device-name input and disables
              // creation while it is invalid. Populate the allowed field
              // through the actual native setter, then wait for the UI's
              // state transition before looking for an enabled free server.
              const desired='Asterion Control Android';
              if(name.value!==desired){
                const setter=Object.getOwnPropertyDescriptor(HTMLInputElement.prototype,'value')?.set;
                if(!setter||name.disabled)return {state:'waiting'};
                setter.call(name,desired);
                name.dispatchEvent(new Event('input',{bubbles:true}));
                name.dispatchEvent(new Event('change',{bubbles:true}));
                return {state:'name_pending'};
              }
              const eligible=[];
              for(const row of form.querySelectorAll('tr')){
                const td=row.querySelector('td');if(!visible(td))continue;
                const id=td.textContent.trim();
                if(!/^[A-Z]{2}-FREE#[0-9]{1,6}$/.test(id)||id.substring(0,2)===direct)continue;
                const buttons=[...row.querySelectorAll('button')].filter(b=>visible(b)&&!b.disabled);
                if(buttons.length===1)eligible.push({server:id,button:buttons[0]});
              }
              if(!eligible.length)return {state:'no_foreign'};
              // The provider sorts the free rows; use one visible eligible
              // foreign server. Never invoke a paid/Upgrade control.
              return {state:'candidate',server:eligible[0].server};
            })(%s,%s,%s)
            """.formatted(JSONObject.quote(directCountry),JSONObject.quote(chosen),issued);
    }
    private String createScript(String server){
        return """
            (function(id){
              if(location.protocol!=='https:'||location.hostname!=='account.protonvpn.com'||
                 !(/^\\/downloads(?:\\/|$)/.test(location.pathname)))return false;
              const name=document.getElementById('certificate-device-name');
              const form=name&&name.closest('form');
              const free=form&&form.querySelector('input[name="category-list"][value="Free"]');
              if(!free||!free.checked||name.disabled||name.value!=='Asterion Control Android')return false;
              const rows=[...form.querySelectorAll('tr')].filter(r=>r.querySelector('td')?.textContent.trim()===id);
              if(rows.length!==1)return false;
              const buttons=[...rows[0].querySelectorAll('button')].filter(b=>b.getClientRects().length&&!b.disabled);
              if(buttons.length!==1)return false;
              // React has already accepted the device name on a previous
              // observation. Do not mutate it and submit in the same event.
              buttons[0].click();return true;
            })(%s)
            """.formatted(JSONObject.quote(server));
    }
    private void step(){
        if(!running||finished||busy||web==null)return;
        if(android.os.SystemClock.elapsedRealtime()>deadline){
            status.setText("Provider setup timed out. No unverified profile was saved.");return;
        }
        if(!portal(web.getUrl())){queue();return;}
        busy=true;
        web.evaluateJavascript(script(),raw->{
            busy=false;
            if(!running||finished||web==null||!portal(web.getUrl()))return;
            try{
                JSONObject result=new JSONObject(raw==null?"{}":raw);
                String state=result.optString("state");
                if("candidate".equals(state)&&!issued){
                    String server=result.optString("server");
                    if(!FREE_SERVER.matcher(server).matches()||server.startsWith(directCountry+"-")){queue();return;}
                    chosen=server;issued=true;busy=true;
                    status.setText("Creating a free WireGuard connection through Proton…");
                    web.evaluateJavascript(createScript(chosen),ok->{
                        busy=false;
                        if(!"true".equals(ok)){status.setText("The provider form changed. Cancel and restart setup; nothing was saved.");return;}
                        queue();
                    });return;
                }
                if("ready".equals(state)&&issued&&chosen.equals(result.optString("server"))){
                    String config=result.optString("configuration");
                    String country=chosen.substring(0,2);
                    if(config.length()>=80&&config.length()<=16000&&VpnEvidencePolicy.validExitCountry(country)){
                        // Explicit internal Activity result, never a public Download.
                        finished=true;
                        setResult(RESULT_OK,new Intent().putExtra("provider_configuration",config)
                            .putExtra("provider_country",country));
                        finish();return;
                    }
                }
                if("no_foreign".equals(state))status.setText("Waiting for an eligible free foreign location…");
            }catch(Exception invalid){/* A login/loading page is not a profile. */}
            queue();
        });
    }
}
