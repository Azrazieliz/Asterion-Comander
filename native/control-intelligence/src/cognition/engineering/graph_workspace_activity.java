package __PACKAGE__;

import android.app.Activity;
import android.os.Bundle;
import android.webkit.WebResourceRequest;
import android.webkit.WebResourceResponse;
import android.webkit.WebView;
import android.webkit.WebViewClient;
import android.net.Uri;
import java.io.ByteArrayInputStream;
import java.io.IOException;
import java.util.Map;
import java.util.HashMap;
import java.util.Collections;

/** An isolated, offline origin for the exact generated workspace assets. */
public final class GraphActivity extends Activity {
    private static final String ORIGIN = "https://graph.control.invalid/";
    private static final Map<String,String> ASSETS;
    static {
        Map<String,String> files=new HashMap<>();
        files.put("/graph_workspace.html","text/html");files.put("/graph_workspace.css","text/css");
        files.put("/graph_workspace.js","application/javascript");files.put("/graph_workspace_worker.js","application/javascript");
        files.put("/graph_contract.js","application/javascript");
        ASSETS=Collections.unmodifiableMap(files);
    }
    private WebView view;
    @Override public void onCreate(Bundle state) {
        super.onCreate(state);
        view = new WebView(this);
        view.getSettings().setJavaScriptEnabled(true);
        view.getSettings().setDomStorageEnabled(true);
        view.getSettings().setAllowFileAccess(false);
        view.getSettings().setAllowContentAccess(false);
        view.getSettings().setMixedContentMode(android.webkit.WebSettings.MIXED_CONTENT_NEVER_ALLOW);
        view.setWebViewClient(new WebViewClient() {
            @Override public boolean shouldOverrideUrlLoading(WebView w, WebResourceRequest r) {
                return !local(r.getUrl());
            }
            @Override public WebResourceResponse shouldInterceptRequest(WebView w, WebResourceRequest r) {
                Uri u=r.getUrl();
                String mime=local(u) && "GET".equals(r.getMethod()) ? ASSETS.get(u.getPath()) : null;
                if(mime!=null) try {
                    return new WebResourceResponse(mime,"UTF-8",getAssets().open(u.getPath().substring(1)));
                } catch(IOException ignored) { }
                return new WebResourceResponse("text/plain","UTF-8",404,"Not Found",Collections.emptyMap(),
                    new ByteArrayInputStream(new byte[0]));
            }
        });
        setContentView(view);
        view.loadUrl(ORIGIN+"graph_workspace.html");
    }
    private static boolean local(Uri u) {
        return "https".equals(u.getScheme()) && "graph.control.invalid".equals(u.getHost()) &&
            u.getPort()==-1 && u.getUserInfo()==null;
    }
    @Override protected void onDestroy() { if(view!=null){view.destroy();view=null;} super.onDestroy(); }
}
