package com.asterion.control;

import android.content.Context;
import android.view.View;
import android.webkit.*;
import android.widget.Button;
import android.widget.LinearLayout;
import android.widget.TextView;
import java.io.ByteArrayInputStream;
import java.util.concurrent.Executor;
import java.util.function.BooleanSupplier;
import java.util.function.Predicate;
import org.json.JSONObject;

/** Exact source-linked native visual answer delivery in the same foreground
 * Elysium dialogue. No independent generation, execution authority, document
 * grant, save destination or durable transcript is introduced here. */
final class ElysiumDialogueVisual {
    private ElysiumDialogueVisual(){}
    record Presentation(String originalSource,long sourceGeneration,String structured,String document){
        boolean hasVisual(){return structured!=null||document!=null;}
    }
    static Presentation capture(JSONObject result,String exactQuestion,String exactSource,long sourceGeneration){
        if(result==null||exactQuestion==null||exactQuestion.isBlank()||exactSource==null||!exactSource.matches("transient:[a-f0-9]{64}"))return null;
        String visual=null,document=null;
        try{JSONObject actual=AssistantNativeVisual.fromResult(result,exactQuestion);if(actual!=null&&exactSource.equals(actual.optString("sourceRoot")))visual=actual.toString();}
        catch(RuntimeException|OutOfMemoryError unavailable){/* optional visual representation never discards the original response */}
        try{JSONObject actual=AssistantNativeVisualDocumentPublication.fromResult(result,exactQuestion);if(actual!=null&&exactSource.equals(actual.optString("sourceRoot")))document=actual.toString();}
        catch(Exception|OutOfMemoryError unavailable){/* source draft admission is separate from prose */}
        return visual==null&&document==null?null:new Presentation(exactSource,sourceGeneration,visual,document);
    }

    /** The accepted renderer is explicitly opened. Inert data-only charts
     * need no WebView at all. The generated document renderer is the same
     * exact fixed native program independently verified by the Chat path;
     * its inline view has no file picker, bridge, download or save hook. */
    static final class Surface implements AutoCloseable{
        private final LinearLayout container;
        private final Executor worker;
        private final BooleanSupplier foreground;
        private final Predicate<Presentation> current;
        private final BooleanSupplier beforeDocumentOpen;
        private volatile Presentation bound;
        private WebView web;
        private volatile long generation;
        private volatile boolean closed;
        Surface(Context context,Executor worker,BooleanSupplier foreground,Predicate<Presentation> current,BooleanSupplier beforeDocumentOpen){
            container=DesignSystem.vertical(context);container.setVisibility(View.GONE);this.worker=worker;this.foreground=foreground;this.current=current;this.beforeDocumentOpen=beforeDocumentOpen;
        }
        View view(){return container;}
        private boolean live(Presentation expected,long token){
            try{return !closed&&bound==expected&&expected!=null&&token==generation&&foreground.getAsBoolean()&&current.test(expected);}
            catch(RuntimeException unavailable){return false;}
        }
        void bind(Presentation actual){
            clear();
            if(closed||actual==null||!actual.hasVisual())return;
            bound=actual;long token=generation;
            if(!live(actual,token)){clear();return;}
            Context c=container.getContext();
            if(actual.structured()!=null)try{
                JSONObject safe=AssistantNativeVisual.restore(new JSONObject(actual.structured()));
                if(safe!=null)container.addView(AssistantNativeVisualView.render(c,safe,DesignSystem.TEXT,DesignSystem.MUTED,DesignSystem.SURFACE,null));
            }catch(Exception|OutOfMemoryError unavailable){/* do not manufacture a visual or erase the real answer */}
            if(actual.document()!=null){
                TextView details=DesignSystem.text(c,"Native visual draft · exact local source. Open its verified renderer; no save or new source access from this foreground conversation.",12,DesignSystem.MUTED,false);
                details.setPadding(DesignSystem.dp(c,8),DesignSystem.dp(c,8),DesignSystem.dp(c,8),DesignSystem.dp(c,8));container.addView(details);
                Button open=new Button(c);open.setAllCaps(false);open.setText("Open generated visual");open.setMinHeight(DesignSystem.dp(c,48));container.addView(open);
                open.setOnClickListener(v->openDocument(actual,token,open,details));
            }
            container.setVisibility(container.getChildCount()>0?View.VISIBLE:View.GONE);
        }
        private void openDocument(Presentation exact,long token,Button open,TextView details){
            if(!live(exact,token)||web!=null)return;
            // An owner-open during continuous speech ends the current audio
            // route before any local renderer runs. No new capture auto-arms.
            try{if(beforeDocumentOpen!=null&&!beforeDocumentOpen.getAsBoolean())throw new IllegalStateException("audio closure unconfirmed");}catch(RuntimeException|LinkageError unavailable){details.setText("The existing audio route could not settle. Local rendering was not opened.");return;}
            if(!live(exact,token))return;
            open.setEnabled(false);details.setText("Verifying the exact current native visual renderer…");
            try{worker.execute(()->{
                String html=null;try{
                    if(!live(exact,token))return;
                    JSONObject publication=AssistantNativeVisualDocumentPublication.restore(new JSONObject(exact.document()));
                    if(publication==null||!exact.originalSource().equals(publication.optString("sourceRoot")))throw new SecurityException("Visual document source changed");
                    JSONObject candidate=publication.getJSONObject("candidate"),receipt=AssistantNativeVisualDocumentPublication.verifyPreview(candidate);
                    JSONObject file=AssistantNativeVisualDocumentPublication.file(candidate);
                    if(file==null||!file.getString("sha256").equals(receipt.optString("originalSourceSha256")))throw new SecurityException("Verified visual source changed");
                    html=file.getString("source");
                }catch(Exception|LinkageError|OutOfMemoryError unavailable){/* no unverified script preview */}
                String verified=html;container.post(()->{if(!live(exact,token))return;if(verified==null){details.setText("The exact local renderer is unavailable. The original conversation response is unchanged.");open.setEnabled(true);return;}showVerifiedDocument(exact,token,verified,open,details);});
            });}catch(RuntimeException unavailable){if(live(exact,token)){open.setEnabled(true);details.setText("Local renderer verification is unavailable.");}}
        }
        private void showVerifiedDocument(Presentation exact,long token,String html,Button open,TextView details){
            if(!live(exact,token))return;
            WebView candidate=null;
            try{
                candidate=new WebView(container.getContext());candidate.setSaveEnabled(false);
                WebSettings s=candidate.getSettings();s.setJavaScriptEnabled(true);s.setJavaScriptCanOpenWindowsAutomatically(false);s.setSupportMultipleWindows(false);
                s.setAllowFileAccess(false);s.setAllowContentAccess(false);s.setAllowFileAccessFromFileURLs(false);s.setAllowUniversalAccessFromFileURLs(false);s.setDomStorageEnabled(false);s.setDatabaseEnabled(false);s.setGeolocationEnabled(false);
                s.setBlockNetworkLoads(true);s.setMixedContentMode(WebSettings.MIXED_CONTENT_NEVER_ALLOW);s.setMediaPlaybackRequiresUserGesture(true);
                candidate.setWebViewClient(new WebViewClient(){
                    @Override public boolean shouldOverrideUrlLoading(WebView v,WebResourceRequest r){return true;}
                    @Override public boolean shouldOverrideUrlLoading(WebView v,String url){return true;}
                    @Override public WebResourceResponse shouldInterceptRequest(WebView v,WebResourceRequest r){
                        if(!live(exact,token))return blocked();String scheme=r.getUrl().getScheme();
                        return "blob".equals(scheme)||r.isForMainFrame()&&("data".equals(scheme)||"about".equals(scheme))?null:blocked();
                    }
                });
                candidate.setWebChromeClient(new WebChromeClient(){
                    @Override public void onPermissionRequest(PermissionRequest r){r.deny();}
                    @Override public void onGeolocationPermissionsShowPrompt(String origin,GeolocationPermissions.Callback callback){callback.invoke(origin,false,false);}
                    @Override public boolean onJsAlert(WebView v,String url,String message,JsResult r){r.cancel();return true;}
                    @Override public boolean onJsPrompt(WebView v,String url,String message,String value,JsPromptResult r){r.cancel();return true;}
                    @Override public boolean onJsConfirm(WebView v,String url,String message,JsResult r){r.cancel();return true;}
                    @Override public boolean onShowFileChooser(WebView v,ValueCallback<android.net.Uri[]> callback,FileChooserParams params){callback.onReceiveValue(null);return true;}
                });
                candidate.setDownloadListener((u,a,d,m,l)->{if(live(exact,token))details.setText("Output saving is unavailable in this transient local preview.");});
                if(!live(exact,token)){candidate.destroy();return;}
                web=candidate;container.addView(web,new LinearLayout.LayoutParams(-1,Math.max(DesignSystem.dp(container.getContext(),240),(int)(container.getResources().getDisplayMetrics().heightPixels*.48))));
                open.setVisibility(View.GONE);details.setText("Exact native local renderer opened. Its draft appearance and objective quality remain unqualified. No network, file selection or saving is enabled.");
                web.loadDataWithBaseURL(null,html,"text/html","UTF-8",null);
            }catch(RuntimeException|LinkageError|OutOfMemoryError unavailable){
                if(web==candidate)web=null;if(candidate!=null){container.removeView(candidate);candidate.destroy();}
                if(live(exact,token)){details.setText("The verified visual could not be opened locally.");open.setEnabled(true);open.setVisibility(View.VISIBLE);}
            }
        }
        private static WebResourceResponse blocked(){return new WebResourceResponse("text/plain","UTF-8",new ByteArrayInputStream(new byte[0]));}
        void refresh(){if(bound!=null&&!live(bound,generation))clear();}
        private void clear(){generation++;bound=null;WebView old=web;web=null;if(old!=null)try{old.stopLoading();container.removeView(old);old.destroy();}catch(RuntimeException|LinkageError unavailable){}container.removeAllViews();container.setVisibility(View.GONE);}
        @Override public void close(){if(closed)return;closed=true;clear();}
    }
}
