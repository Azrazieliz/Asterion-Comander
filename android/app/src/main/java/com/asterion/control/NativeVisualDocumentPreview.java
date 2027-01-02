package com.asterion.control;

import android.app.Activity;
import android.app.AlertDialog;
import android.content.Intent;
import android.net.Uri;
import android.webkit.*;
import android.widget.LinearLayout;
import android.widget.TextView;
import android.widget.Button;
import org.json.*;
import java.io.*;
import java.util.Arrays;
import java.util.Base64;
import java.util.concurrent.ExecutorService;
import java.util.function.BooleanSupplier;
import java.util.function.Consumer;

/** Explicit, local-only view of the current native fixed renderer. Scripted
 * renderers get no Java bridge, network, OS file path, storage or ambient
 * permission. An owner-clicked native blob export is staged, never written
 * until the owner has reviewed its actual name/bytes and chosen a destination. */
final class NativeVisualDocumentPreview implements AutoCloseable {
    private static final int INPUT=0x6a11,OUTPUT=0x6a12;
    record Output(String filename,String mime,byte[] bytes,String sha256,String sourceSha256){void wipe(){Arrays.fill(bytes,(byte)0);}}
    private final Activity owner;private final ExecutorService work;private final BooleanSupplier current;private final Consumer<String> notice;private final Consumer<Output> delegatedSave;
    private final boolean allowInput,publicationPdf;private final String sourceSha;private final long grant;
    private WebView web;private AlertDialog dialog;private TextView status;private ValueCallback<Uri[]> input;private Output pending;
    private boolean closed,collecting,installed;private int pollGeneration;
    private NativeVisualDocumentPreview(Activity owner,ExecutorService work,BooleanSupplier current,Consumer<String> notice,Consumer<Output> delegatedSave,boolean allowInput,String sourceSha,boolean publicationPdf){
        this.owner=owner;this.work=work;this.current=current;this.notice=notice;this.delegatedSave=delegatedSave;this.allowInput=allowInput;this.sourceSha=sourceSha;this.publicationPdf=publicationPdf;
        grant=Math.max(0,Math.min((long)ProjectSourceText.MAX_ARRAY_BYTES/8,ProjectSourceText.availableHeap()/16));
    }
    static NativeVisualDocumentPreview show(Activity owner,ExecutorService worker,BooleanSupplier current,Consumer<String> notice,Consumer<Output> delegatedSave,boolean allowInput,JSONObject candidate,JSONObject receipt)throws Exception{
        JSONObject file=AssistantNativeVisualDocumentPublication.file(candidate);if(file==null||!file.getString("sha256").equals(receipt.opt("originalSourceSha256"))||!Boolean.TRUE.equals(receipt.opt("actualFixedRendererAndPageFramingVerified"))||!Boolean.TRUE.equals(receipt.opt("actualInertSourceJsonBoundaryVerified"))||!Boolean.FALSE.equals(receipt.opt("externalEffectsAuthorized"))||!current.getAsBoolean())throw new SecurityException("Current native visual source is no longer admitted");
        NativeVisualDocumentPreview view=new NativeVisualDocumentPreview(owner,worker,current,notice,delegatedSave,allowInput,file.getString("sha256"),"editorial-publication".equals(candidate.opt("sourceKind"))&&"editorial-publication".equals(receipt.opt("sourceKind")));view.open(file.getString("source"));return view;
    }
    private boolean live(){return !closed&&current.getAsBoolean()&&web!=null;}
    boolean pendingPicker(){return input!=null||pending!=null;}
    private void open(String source){
        web=new WebView(owner);WebSettings s=web.getSettings();s.setJavaScriptEnabled(true);s.setJavaScriptCanOpenWindowsAutomatically(false);s.setSupportMultipleWindows(false);s.setAllowFileAccess(false);s.setAllowContentAccess(false);s.setDomStorageEnabled(false);s.setDatabaseEnabled(false);s.setGeolocationEnabled(false);s.setBlockNetworkLoads(true);s.setMixedContentMode(WebSettings.MIXED_CONTENT_NEVER_ALLOW);
        web.setWebViewClient(new WebViewClient(){
            @Override public boolean shouldOverrideUrlLoading(WebView v,WebResourceRequest r){return true;}
            @Override public boolean shouldOverrideUrlLoading(WebView v,String url){return true;}
            @Override public WebResourceResponse shouldInterceptRequest(WebView v,WebResourceRequest r){String scheme=r.getUrl().getScheme();if("blob".equals(scheme)||r.isForMainFrame()&&( "data".equals(scheme)||"about".equals(scheme)))return null;return new WebResourceResponse("text/plain","UTF-8",new ByteArrayInputStream(new byte[0]));}
            @Override public void onPageFinished(WebView v,String url){if(live()&&!installed){installed=true;v.evaluateJavascript(hook(grant)+(publicationPdf?";\n"+ControlVisualPublicationPdf.hook(sourceSha):""),raw->{if(live())status.setText(!"true".equals(raw)?"The local output hook was not established. The exact visual source remains available for export.":publicationPdf?"Local publication opened. Print / save PDF prepares all current-edition pages as a raster PDF; export SVG or JSON for editable source. Choose Save local output below. No visual quality is qualified.":"Local renderer opened. Use its controls and Save/Export for an actual output, then choose Save local output below. No visual quality or original objective is qualified.");});}}
        });
        web.setWebChromeClient(new WebChromeClient(){
            @Override public void onPermissionRequest(PermissionRequest r){r.deny();}
            @Override public void onGeolocationPermissionsShowPrompt(String origin,GeolocationPermissions.Callback cb){cb.invoke(origin,false,false);}
            @Override public boolean onJsAlert(WebView v,String url,String message,JsResult r){r.cancel();return true;}
            @Override public boolean onJsConfirm(WebView v,String url,String message,JsResult r){r.cancel();return true;}
            @Override public boolean onShowFileChooser(WebView v,ValueCallback<Uri[]> cb,FileChooserParams params){
                if(!allowInput||!live()||pendingPicker()){cb.onReceiveValue(null);notice.accept("This preview does not have a new source grant. Open the editable visual in Chat to explicitly choose source files.");return true;}
                new AlertDialog.Builder(owner).setTitle("Choose local source files?").setMessage("The exact native local renderer may read only the files you select. No other document access or network retrieval is granted.")
                    .setNegativeButton("Cancel",(d,w)->cb.onReceiveValue(null)).setOnCancelListener(d->cb.onReceiveValue(null)).setPositiveButton("Choose files",(d,w)->{
                        if(!live()||pendingPicker()){cb.onReceiveValue(null);return;}input=cb;try{Intent select=new Intent(Intent.ACTION_OPEN_DOCUMENT).setType("*/*").addCategory(Intent.CATEGORY_OPENABLE).putExtra(Intent.EXTRA_LOCAL_ONLY,true).putExtra(Intent.EXTRA_ALLOW_MULTIPLE,params.getMode()==FileChooserParams.MODE_OPEN_MULTIPLE).addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION);String[] types=params.getAcceptTypes();if(types!=null&&types.length>0&&Arrays.stream(types).allMatch(t->t!=null&&t.contains("/")))select.putExtra(Intent.EXTRA_MIME_TYPES,types);owner.startActivityForResult(select,INPUT);}catch(RuntimeException invalid){finishInput(null);notice.accept("No local source picker is available.");}
                    }).show();return true;
            }
        });
        web.setDownloadListener((u,a,d,m,l)->{if(live())status.setText("Direct download blocked. Use the reviewed renderer's local Save/Export, then Save local output.");});
        LinearLayout content=DesignSystem.vertical(owner);content.setPadding(DesignSystem.dp(owner,16),DesignSystem.dp(owner,8),DesignSystem.dp(owner,16),DesignSystem.dp(owner,8));
        status=DesignSystem.text(owner,"Opening the exact compiled native visual renderer locally…",12,DesignSystem.MUTED,false);content.addView(status);
        Button save=new Button(owner);save.setText("Save local output…");save.setOnClickListener(v->chooseOutput());content.addView(save);Button clear=new Button(owner);clear.setText("Discard staged local outputs");clear.setOnClickListener(v->{if(live()&&!collecting&&!pendingPicker())new AlertDialog.Builder(owner).setTitle("Discard unsaved preview outputs?").setMessage("This removes only staged in-memory outputs, not the original visual document or saved files.").setNegativeButton("Cancel",null).setPositiveButton("Discard",(d,w)->{if(live()){web.evaluateJavascript("window.__controlLocalVisual?.clearOutputs()",null);status.setText("Staged local outputs discarded.");}}).show();});content.addView(clear);content.addView(web,new LinearLayout.LayoutParams(-1,Math.max(DesignSystem.dp(owner,180),(int)(owner.getResources().getDisplayMetrics().heightPixels*.55))));
        TextView boundary=DesignSystem.text(owner,publicationPdf?"PDF is a local raster artifact, not a physical print or editable source. Export SVG/JSON separately; automatic downloads and external links are disabled.":allowInput?"Source selection, native rendering and revision are local. Automatic downloads, printing and external links are disabled.":"This Work preview supports local rendering and its controls. New source pickers and printing are disabled here; save editable HTML or open the corresponding Chat visual for source input.",11,DesignSystem.MUTED,false);content.addView(boundary);
        dialog=new AlertDialog.Builder(owner).setTitle("Native visual document · local preview").setView(content).setPositiveButton("Close",null).create();dialog.setOnDismissListener(d->close());dialog.show();if(dialog.getWindow()!=null)dialog.getWindow().setLayout(-1,(int)(owner.getResources().getDisplayMetrics().heightPixels*.9));
        // null base URL supplies no website origin, persistent data or
        // accessible local path. Exact page CSP is part of native admission.
        web.loadDataWithBaseURL(null,source,"text/html","UTF-8",null);
    }
    /** Fixed host-only staging script. Captures actual Blob references from
     * native renderer's click, including detached a.download elements. No
     * external I/O, source instructions, Java bridge or implicit save. */
    static String hook(long budget){return """
      (()=>{if(window.__controlLocalVisual)return true;const max=%d,urls=new Map(),outputs=[];let total=0,error='',ready=null,generation=0;
      const allowed=new Set(['image/svg+xml','image/png','image/jpeg','image/webp','application/json','text/plain','text/csv','application/zip','application/pdf','application/octet-stream']);
      const make=URL.createObjectURL.bind(URL),revoke=URL.revokeObjectURL.bind(URL);URL.createObjectURL=b=>{const u=make(b);if(b instanceof Blob&&b.size<=max)urls.set(u,b);return u;};URL.revokeObjectURL=u=>{urls.delete(u);revoke(u);};
      const accept=a=>{if(!(a instanceof HTMLAnchorElement)||!a.download)return false;const b=urls.get(a.href);if(!b)return false;const name=String(a.download),mime=(b.type||'application/octet-stream').split(';')[0].toLowerCase();if(!/^[A-Za-z0-9][A-Za-z0-9 ._()-]{0,155}$/.test(name)||!allowed.has(mime)||!b.size||b.size>max-total){error='Output exceeds this local preview budget or has an unsupported file format.';return true;}outputs.push({filename:name,mime,blob:b});total+=b.size;error='';return true;};
      const click=HTMLAnchorElement.prototype.click;HTMLAnchorElement.prototype.click=function(){if(!accept(this))click.call(this);};document.addEventListener('click',e=>{const a=e.target.closest?.('a[download]');if(a&&accept(a))e.preventDefault();},true);
      window.__controlLocalVisual=Object.freeze({remaining:()=>Math.max(0,max-total),manifest:()=>({files:outputs.map((x,i)=>({index:i,filename:x.filename,mime:x.mime,bytes:x.blob.size})),error}),start:i=>{const x=outputs[i];if(!x)return false;const g=++generation;ready=null;const r=new FileReader();r.onload=()=>{if(g===generation)ready=String(r.result).split(',')[1]||'';};r.onerror=()=>{if(g===generation)ready='';};r.readAsDataURL(x.blob);return true;},length:()=>ready===null?-1:ready.length,chunk:(a,b)=>ready===null?'':ready.slice(a,b),clear:()=>{++generation;ready=null;},clearOutputs:()=>{++generation;ready=null;outputs.length=0;total=0;error='';}});return true;})()
      """.formatted(budget);}
    private static Object js(String raw)throws Exception{return new JSONTokener(raw).nextValue();}
    private void chooseOutput(){if(!live()||pendingPicker()||collecting||!installed)return;web.evaluateJavascript("window.__controlLocalVisual?.manifest()",raw->{if(!live())return;try{
        JSONObject m=(JSONObject)js(raw);JSONArray files=m.getJSONArray("files");if(files.length()==0){status.setText(m.optString("error").isBlank()?"No actual output has been selected in the renderer yet. Use its Save/Export control first.":m.getString("error"));return;}
        String[] titles=new String[files.length()];for(int i=0;i<titles.length;i++){JSONObject row=files.getJSONObject(i);titles[i]=row.getString("filename")+" · "+row.getLong("bytes")+" bytes";}
        new AlertDialog.Builder(owner).setTitle("Which actual local output?").setItems(titles,(d,w)->{if(live())collect(files.optJSONObject(w));}).setNegativeButton("Cancel",null).show();
    }catch(Exception invalid){status.setText("The local renderer did not expose a verified output listing.");}});}
    private void collect(JSONObject meta){if(!live()||collecting||pendingPicker()||meta==null)return;try{
        int index=meta.getInt("index");String name=meta.getString("filename"),mime=meta.getString("mime");long bytes=meta.getLong("bytes");if(index<0||bytes<=0||bytes>grant||bytes>Integer.MAX_VALUE||!validOutput(name,mime))throw new SecurityException("Local output extent or type");collecting=true;int generation=++pollGeneration;
        web.evaluateJavascript("window.__controlLocalVisual.start("+index+")",raw->{if(live()&&generation==pollGeneration&&"true".equals(raw))poll(meta,generation,0);else finishCollect("The selected local output is unavailable.");});
    }catch(Exception invalid){finishCollect("The exact output could not be admitted.");}}
    private void poll(JSONObject meta,int generation,int count){if(!live()||generation!=pollGeneration)return;if(count>100){finishCollect("The actual local output is not ready; try its export again.");return;}web.evaluateJavascript("window.__controlLocalVisual.length()",raw->{if(!live()||generation!=pollGeneration)return;try{
        int chars=((Number)js(raw)).intValue();long size=meta.getLong("bytes");if(chars<0){web.postDelayed(()->poll(meta,generation,count+1),100);return;}if(chars!=((size+2)/3)*4){finishCollect("The actual output extent changed.");return;}readChunks(meta,generation,0,chars,new byte[(int)size],0);
    }catch(Exception invalid){finishCollect("The actual local output is unavailable.");}});}
    private void readChunks(JSONObject meta,int generation,int start,int chars,byte[] bytes,int at){if(!live()||generation!=pollGeneration){Arrays.fill(bytes,(byte)0);return;}if(start==chars){
        if(at!=bytes.length){Arrays.fill(bytes,(byte)0);finishCollect("Actual output byte length differs.");return;}collecting=false;web.evaluateJavascript("window.__controlLocalVisual.clear()",null);try{Output out=new Output(meta.getString("filename"),meta.getString("mime"),bytes,NexusLibraryProtocol.hash(bytes),sourceSha);review(out);}catch(Exception invalid){Arrays.fill(bytes,(byte)0);finishCollect("Output identity unavailable.");}return;}
        int end=Math.min(chars,start+65536);web.evaluateJavascript("window.__controlLocalVisual.chunk("+start+","+end+")",raw->{if(!live()||generation!=pollGeneration){Arrays.fill(bytes,(byte)0);return;}try{String encoded=(String)js(raw);if(encoded.length()!=end-start)throw new SecurityException("Output slice changed");byte[] part=Base64.getDecoder().decode(encoded);try{if(at+part.length>bytes.length)throw new SecurityException("Output slice extent");System.arraycopy(part,0,bytes,at,part.length);readChunks(meta,generation,end,chars,bytes,at+part.length);}finally{Arrays.fill(part,(byte)0);}}catch(Exception invalid){Arrays.fill(bytes,(byte)0);finishCollect("Actual local output slice could not be verified.");}});
    }
    private void finishCollect(String message){collecting=false;pollGeneration++;if(live()){web.evaluateJavascript("window.__controlLocalVisual?.clear()",null);status.setText(message);}}
    static boolean validOutput(String filename,String mime){if(filename==null||!filename.matches("[A-Za-z0-9][A-Za-z0-9 ._()-]{0,155}"))return false;String ext=filename.substring(filename.lastIndexOf('.')+1).toLowerCase(java.util.Locale.ROOT);return switch(ext){case "svg"->"image/svg+xml".equals(mime);case "png"->"image/png".equals(mime);case "jpg","jpeg"->"image/jpeg".equals(mime);case "webp"->"image/webp".equals(mime);case "json"->"application/json".equals(mime);case "csv"->"text/csv".equals(mime)||"text/plain".equals(mime);case "txt"->"text/plain".equals(mime);case "zip"->"application/zip".equals(mime)||"application/octet-stream".equals(mime);case "pdf"->"application/pdf".equals(mime);default->false;};}
    private void review(Output output){if(!live()){output.wipe();return;}
        boolean[] handed={false};AlertDialog confirm=new AlertDialog.Builder(owner).setTitle("Save actual local renderer output?").setMessage(output.filename()+"\n"+output.mime()+" · "+output.bytes().length+" bytes\nSHA-256: "+output.sha256()+"\n\nOriginal visual source SHA-256: "+output.sourceSha256()+"\n\nThis is the actual byte output selected in the local renderer, not independent quality or objective qualification. Save only to a new device-local document.").setNegativeButton("Cancel",(d,w)->output.wipe()).setOnCancelListener(d->output.wipe()).setPositiveButton("Choose local destination",(d,w)->{
            if(!live()||pendingPicker()){output.wipe();return;}handed[0]=true;if(delegatedSave!=null){delegatedSave.accept(output);return;}pending=output;
            try{owner.startActivityForResult(new Intent(Intent.ACTION_CREATE_DOCUMENT).setType(output.mime()).addCategory(Intent.CATEGORY_OPENABLE).putExtra(Intent.EXTRA_LOCAL_ONLY,true).putExtra(Intent.EXTRA_TITLE,output.filename()).addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION|Intent.FLAG_GRANT_WRITE_URI_PERMISSION),OUTPUT);}catch(RuntimeException failure){pending=null;output.wipe();notice.accept("No local output destination is available.");}
        }).create();confirm.setOnDismissListener(d->{if(!handed[0])output.wipe();});confirm.show();
    }
    boolean receive(int request,int result,Intent data){if((request==INPUT&&input!=null||request==OUTPUT&&pending!=null)&&web!=null)web.onResume();if(request==INPUT&&input!=null){Uri[] selected=result==Activity.RESULT_OK?WebChromeClient.FileChooserParams.parseResult(result,data):null;
        if(selected!=null){boolean valid=live()&&data!=null&&(data.getFlags()&Intent.FLAG_GRANT_READ_URI_PERMISSION)!=0;for(Uri u:selected)valid&=u!=null&&ControlPrivateLabSkill.portableLocalDestination(u.getScheme(),u.getAuthority())&&android.provider.DocumentsContract.isDocumentUri(owner,u);if(!valid)selected=null;}finishInput(selected);return true;}
        if(request!=OUTPUT||pending==null)return false;Output out=pending;pending=null;Uri uri=data==null?null:data.getData();int flags=Intent.FLAG_GRANT_READ_URI_PERMISSION|Intent.FLAG_GRANT_WRITE_URI_PERMISSION;
        if(result!=Activity.RESULT_OK||!live()||uri==null||!ControlPrivateLabSkill.portableLocalDestination(uri.getScheme(),uri.getAuthority())||!android.provider.DocumentsContract.isDocumentUri(owner,uri)||(data.getFlags()&flags)!=flags||owner.checkUriPermission(uri,android.os.Process.myPid(),android.os.Process.myUid(),flags)!=android.content.pm.PackageManager.PERMISSION_GRANTED){out.wipe();notice.accept("Local renderer output was not saved.");return true;}
        try{work.execute(()->{String message="Actual local output was not verified. The selected file may be incomplete.";try{
            if(!current.getAsBoolean()||!out.sourceSha256().equals(sourceSha)||!out.sha256().equals(NexusLibraryProtocol.hash(out.bytes())))throw new SecurityException("Original preview changed");try(OutputStream dst=owner.getContentResolver().openOutputStream(uri,"wt")){if(dst==null)throw new IOException("Destination unavailable");dst.write(out.bytes());dst.flush();}
            try(InputStream src=owner.getContentResolver().openInputStream(uri)){if(src==null)throw new IOException("Destination unavailable");NexusVerifiedStream.verify(src,out.bytes().length,out.sha256(),()->{if(!current.getAsBoolean())throw new SecurityException("Original preview changed");});}if(!current.getAsBoolean())throw new SecurityException("Original preview changed");message="Actual local renderer output saved and reopened with exact bytes; quality unqualified.";
        }catch(Exception invalid){/* actual output may be partial; never claim verification */}finally{out.wipe();}String shown=message;owner.runOnUiThread(()->notice.accept(shown));});}catch(RuntimeException failure){out.wipe();notice.accept("Local output export unavailable.");}return true;
    }
    private void finishInput(Uri[] selected){ValueCallback<Uri[]> cb=input;input=null;if(cb!=null)cb.onReceiveValue(selected);}
    void suspend(){if(!pendingPicker())close();else if(web!=null)web.onPause();}
    @Override public void close(){if(closed)return;closed=true;pollGeneration++;finishInput(null);if(pending!=null){pending.wipe();pending=null;}if(web!=null){web.stopLoading();web.destroy();web=null;}if(dialog!=null){AlertDialog d=dialog;dialog=null;d.dismiss();}}
}
