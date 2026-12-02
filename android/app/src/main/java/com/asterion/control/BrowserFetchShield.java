package com.asterion.control;

import android.net.Uri;
import android.webkit.WebView;
import androidx.webkit.WebViewCompat;
import androidx.webkit.WebViewFeature;
import java.io.ByteArrayOutputStream;
import java.io.IOException;
import java.io.InputStream;
import java.nio.charset.StandardCharsets;
import java.util.Set;
import org.json.JSONException;
import org.json.JSONObject;

/** Applies the existing request policy before an opaque cross-origin Fetch. */
final class BrowserFetchShield {
    private static final String BRIDGE="__asterionWebRequestPolicy";
    private static final Set<String> ORIGINS=Set.of("*");

    private BrowserFetchShield() {}

    static void install(WebView web,BrowserProtection protection){
        if(!WebViewFeature.isFeatureSupported(WebViewFeature.WEB_MESSAGE_LISTENER)||
           !WebViewFeature.isFeatureSupported(WebViewFeature.DOCUMENT_START_SCRIPT))return;
        try(InputStream asset=web.getContext().getAssets().open("browser-fetch-shield.js")){
            ByteArrayOutputStream contents=new ByteArrayOutputStream();
            byte[] buffer=new byte[4096];
            for(int count;(count=asset.read(buffer))!=-1;)contents.write(buffer,0,count);
            String script=new String(contents.toByteArray(),StandardCharsets.UTF_8);
            // The page can ask only for a filter decision. It cannot reach
            // Control commands, browser history, credentials or file storage.
            WebViewCompat.addWebMessageListener(web,BRIDGE,ORIGINS,(view,message,origin,main,reply)->{
                if(!main||!webOrigin(origin))return;
                try{
                    String data=message.getData();
                    if(data==null||data.length()>4600)return;
                    JSONObject request=new JSONObject(data);
                    int id=request.getInt("id");
                    String target=request.getString("url");
                    if(id<=0||target.length()>4096||!webOrigin(Uri.parse(target)))return;
                    boolean blocked=protection.blocks(target,origin.toString(),"xmlhttprequest");
                    reply.postMessage(new JSONObject().put("id",id).put("blocked",blocked).toString());
                }catch(JSONException|IllegalStateException|IllegalArgumentException ignored){
                    // This is a supplemental policy. WebView's interceptor
                    // still enforces the same rules during navigation or teardown.
                }
            });
            WebViewCompat.addDocumentStartJavaScript(web,script,ORIGINS);
        }catch(IOException|RuntimeException unavailable){
            // Unsupported or changing WebView providers retain native filtering.
        }
    }

    private static boolean webOrigin(Uri uri){
        return uri!=null&&uri.getHost()!=null&&
            ("https".equalsIgnoreCase(uri.getScheme())||"http".equalsIgnoreCase(uri.getScheme()));
    }
}
