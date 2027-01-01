"""Run the shipping profile worker broker with real origin-binding logic and Android boundary doubles."""
from pathlib import Path
import tempfile,subprocess,unittest,shutil
SRC=Path(__file__).resolve().parents[1]/"android/app/src/main/java/com/asterion/control"
STUBS={
"android.util.Log":"public class Log{public static void w(String tag,String message){}}",
"android.webkit.WebView":"public class WebView { public String profile; public WebView(String p){profile=p;} }",
"android.webkit.WebResourceRequest":"""public record WebResourceRequest(String target,java.util.Map<String,String> headers){
public java.net.URI getUrl(){return java.net.URI.create(target);} public java.util.Map<String,String> getRequestHeaders(){return headers;}}""",
"android.webkit.WebResourceResponse":"""public record WebResourceResponse(String mime,String encoding,int code,String reason,
java.util.Map<String,String> headers,java.io.InputStream body){}""",
"android.webkit.ServiceWorkerClient":"""public abstract class ServiceWorkerClient{
public abstract WebResourceResponse shouldInterceptRequest(WebResourceRequest r);}""",
"android.webkit.ServiceWorkerController":"""public class ServiceWorkerController{
public static final ServiceWorkerController DEFAULT=new ServiceWorkerController();
public ServiceWorkerClient client;public static ServiceWorkerController getInstance(){return DEFAULT;}
public void setServiceWorkerClient(ServiceWorkerClient c){client=c;}}""",
"androidx.webkit.Profile":"""public record Profile(String name,android.webkit.ServiceWorkerController controller){
public String getName(){return name;}public android.webkit.ServiceWorkerController getServiceWorkerController(){return controller;}}""",
"androidx.webkit.WebViewFeature":"""public class WebViewFeature{public static final String MULTI_PROFILE="profile";
public static boolean isFeatureSupported(String feature){return true;}}""",
"androidx.webkit.WebViewCompat":"""public class WebViewCompat{
static final java.util.Map<String,Profile> profiles=new java.util.HashMap<>();
public static Profile getProfile(android.webkit.WebView v){return profiles.computeIfAbsent(v.profile,p->new Profile(p,
"Default".equals(p)?android.webkit.ServiceWorkerController.DEFAULT:new android.webkit.ServiceWorkerController()));}}""",
"com.asterion.control.BrowserActivity":"""public class BrowserActivity{static volatile boolean clearing;
static boolean normalWebsiteDataClearPending(){return clearing;}}""",
"com.asterion.control.BrowserProtection":"""import android.webkit.*;
class BrowserProtection{
 boolean barrier,block;
 WebResourceResponse interceptWorker(WebResourceRequest r,String page){
 if(barrier)BrowserActivity.clearing=true;
 return block?new WebResourceResponse("text/plain","UTF-8",403,"ad",java.util.Map.of(),null):null;
 }}"""
}
RUN="""
package com.asterion.control;
import android.webkit.*;
import androidx.webkit.*;
import java.util.Map;
class WorkerClearProof{
 static void check(boolean yes){if(!yes)throw new AssertionError();}
 static int code(WebResourceResponse result){return result==null?0:result.code();}
 public static void main(String[] args){
  BrowserProtection policy=new BrowserProtection();
  BrowserWorkerShield shield=new BrowserWorkerShield(policy);
  WebView normal=new WebView("Default"),privateTab=new WebView("private-test");
  String page="https://example.test/article";
  int[] count={0};shield.attach(normal,null,()->page,()->count[0]++);
  shield.attach(privateTab,"private-test",()->page,()->{});
  ServiceWorkerController ordinary=ServiceWorkerController.DEFAULT;
  ServiceWorkerController privateController=WebViewCompat.getProfile(privateTab).getServiceWorkerController();
  WebResourceRequest unknown=new WebResourceRequest("https://cdn.test/item",Map.of());
  WebResourceRequest bound=new WebResourceRequest("https://cdn.test/item",Map.of("Referer",page));
  check(code(ordinary.client.shouldInterceptRequest(unknown))==0);
  BrowserActivity.clearing=true;
  check(code(ordinary.client.shouldInterceptRequest(unknown))==503);
  check(code(ordinary.client.shouldInterceptRequest(bound))==503);
  check(code(privateController.client.shouldInterceptRequest(unknown))==0);
  BrowserActivity.clearing=false;policy.barrier=true;policy.block=true;
  check(code(ordinary.client.shouldInterceptRequest(bound))==503&&count[0]==0);
  policy.barrier=false;policy.block=false;
  shield.detach(normal,null);
  check(code(ordinary.client.shouldInterceptRequest(unknown))==503);
  BrowserActivity.clearing=false;
  check(code(ordinary.client.shouldInterceptRequest(unknown))==0);
  check(code(ordinary.client.shouldInterceptRequest(new WebResourceRequest("http://abc.onion/item",Map.of())))==403);
  shield.detach(privateTab,"private-test");
  check(code(privateController.client.shouldInterceptRequest(unknown))==410);
  BrowserActivity.clearing=true;
  check(code(privateController.client.shouldInterceptRequest(unknown))==410);
  System.out.println("10 worker clear/retirement/ordinary isolation paths passed");
 }
}
"""
class WorkerScopeTest(unittest.TestCase):
 def test_production_worker_fence(self):
  with tempfile.TemporaryDirectory() as work:
   files=[]
   for name,body in STUBS.items():
    path=Path(work)/(name.replace(".","/")+".java");path.parent.mkdir(parents=True,exist_ok=True)
    path.write_text("package "+name.rsplit(".",1)[0]+";\n"+body);files.append(path)
   runner=Path(work)/"WorkerClearProof.java";runner.write_text(RUN)
   subprocess.run(["javac","-d",work,*map(str,files),str(runner),*map(str,[SRC/(n+".java") for n in ("BrowserWorkerShield","BrowserNavigationPolicy","TorAddressPolicy","TorRoutePolicy")])],check=True)
   subprocess.run(["java","-cp",work,"com.asterion.control.WorkerClearProof"],check=True)
if __name__=="__main__":unittest.main()
