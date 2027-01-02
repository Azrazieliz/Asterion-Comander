"""Drive Browser's shipping confirmation and Nexus chooser callbacks on the host.

Only Android UI, download/provider boundaries, and task dispatch are doubled.
There is no network, APK, device, or signed-partner acceptance claim here.
"""
from pathlib import Path
import shutil
import subprocess
import tempfile
import unittest

SRC = Path(__file__).resolve().parents[1] / "android/app/src/main/java/com/asterion/control"

def method(filename, start, end):
    s = (SRC / filename).read_text()
    i = s.index(start)
    return s[i:s.index(end,i)]

DOUBLES = r"""
import java.util.*;
import java.util.function.*;
class OfferProof {
  static int checks, android, signed, nexus, discoveries, protectedPublic, privateProtected, protectionReviews;
  static void check(boolean yes){checks++;if(!yes)throw new AssertionError("case "+checks);}
  static final class Uri {static Uri parse(String s){return new Uri();}String getHost(){return "example.test";}}
  static final class Environment {static final String DIRECTORY_DOWNLOADS="Downloads";}
  static final class DownloadManager {
    static final class Request {
      static int VISIBILITY_VISIBLE_NOTIFY_COMPLETED=1; Request(Uri u){}
      void setTitle(String s){} void setDestinationInExternalPublicDir(String d,String n){}
      void setNotificationVisibility(int v){} void setMimeType(String t){} void addRequestHeader(String k,String v){}
    }
    long enqueue(Request r){return ++android;}
  }
  static final class BrowserDownloadRouteClient{
    record Review(String token){boolean protectedRoute(){return !token.equals("ordinary");}}
    static Review read(OfferProof owner){return owner.route;}
    static boolean matches(OfferProof owner,Review reviewed){return reviewed!=null&&reviewed.equals(owner.route);}
  }
  static final class BrowserDownloadRisk{static String offered(String filename,String mime){return "";}}
  static final class BrowserNavigationPolicy{static boolean isWeb(String url){return true;}}
  static final class BrowserDownloadContract{
    static String httpsOriginOf(String s){return "https://example.test";}
    static boolean supportedUrl(String s){return true;}static String transferIssue(String s){return s;}
  }
  static final class Bundle {}
  static final class JSONArray {
    int length(){return 1;}JSONObject optJSONObject(int i){return new JSONObject();}
    String optString(int i){return "receiver";}
  }
  static final class JSONObject {
    JSONArray optJSONArray(String k){return new JSONArray();}
    String optString(String k){return k;} String optString(String k,String d){return d;}
  }
  static final class BrowserTab {long navigationEpoch=1;View web=new View();}
  static final class View {Object parent;Object getParent(){return parent;}}
  static final class AlertDialog{
    interface Click{void hit(Object d,int w);}interface Close{void hit(Object d);}
    static Builder shown;static final class Builder{
      Click positive,neutral,negative,item;Close dismiss;
      Builder(Object owner){}Builder setTitle(String t){return this;}Builder setMessage(String t){return this;}
      Builder setPositiveButton(String t,Click c){positive=c;return this;}
      Builder setNeutralButton(String t,Click c){neutral=c;return this;}
      Builder setNegativeButton(String t,Click c){negative=c;return this;}
      Builder setItems(String[] v,Click c){item=c;return this;}
      Builder setOnDismissListener(Close c){dismiss=c;return this;}void show(){shown=this;}
    }
  }
  static final class BrowserDownloadPanel{
    OfferProof owner; BrowserDownloadPanel(OfferProof a){owner=a;}
    boolean alive(){return !owner.isDestroyed()&&!owner.isFinishing();}void notice(String s){}
    JSONObject call(String m,Bundle b){discoveries++;return new JSONObject();}
    void submit(String url,JSONObject item,String receiver){check("receiver".equals(receiver));nexus++;}
    static ConsumerQueue IO=new ConsumerQueue();static class ConsumerQueue{void execute(Runnable r){r.run();}}
"""
ACTIVITY = r"""
  }
  static OfferProof activeBrowser;
  BrowserTab tab=new BrowserTab();Object viewport=new Object();boolean cookies,destroyed,finishing;
  String origin="https://example.test"; Runnable display;
  BrowserDownloadRouteClient.Review route=new BrowserDownloadRouteClient.Review("ordinary");
  boolean changeRouteAtEnqueue;
  BrowserTab current(){return tab;}String verifiedActiveHttpsOrigin(){return origin;}
  boolean isDestroyed(){return destroyed;}boolean isFinishing(){return finishing;}
  void notice(String t){}String browserDownloadName(String a,String b,String c){return "file";}
  boolean hasBrowserDownloadSession(String s){return cookies;}
  void saveVerifiedBrowserDownload(String a,String b,String c,String d,String e,BrowserDownloadRouteClient.Review reviewed,boolean priv){
    check(reviewed.equals(route));
    if(b.isEmpty()){protectedPublic++;if(priv)privateProtected++;}else signed++;
  }
  void reviewDownloadProtection(){protectionReviews++;}
  boolean rememberDownload(long id,String host){return true;}
  int DOWNLOAD_SERVICE=1;Object getSystemService(int service){
    if(changeRouteAtEnqueue)route=new BrowserDownloadRouteClient.Review("protected:changed");
    return new DownloadManager();
  }
  void runOnUiThread(Runnable r){display=r;}
  AlertDialog.Builder offer(boolean loggedIn,boolean priv){return offer(loggedIn,priv,new BrowserDownloadRouteClient.Review("ordinary"));}
  AlertDialog.Builder offer(boolean loggedIn,boolean priv,BrowserDownloadRouteClient.Review offeredRoute){
    route=offeredRoute;changeRouteAtEnqueue=false;
    activeBrowser=this;cookies=loggedIn;destroyed=finishing=false;tab=new BrowserTab();
    tab.web.parent=viewport;display=null;origin="https://example.test";
    android=signed=nexus=discoveries=protectedPublic=privateProtected=protectionReviews=0;
    confirmDownload("https://example.test/file","Agent","","application/octet-stream",12,priv);
    return AlertDialog.shown;
  }
"""
CASES = r"""
  public static void main(String[] args){
    var a=new OfferProof();
    for(boolean signedIn:new boolean[]{false,true}){
      for(String state:new String[]{"current","replaced","epoch","detached","hidden","finished","destroyed","dismissed","cancelled","other-origin"}){
        var b=a.offer(signedIn,false);
        switch(state){
          case "replaced" -> a.tab=new BrowserTab();
          case "epoch" -> a.tab.navigationEpoch++;
          case "detached" -> a.tab.web.parent=null;
          case "hidden" -> activeBrowser=null;
          case "finished" -> a.finishing=true;
          case "destroyed" -> a.destroyed=true;
          case "dismissed" -> b.dismiss.hit(null);
          case "cancelled" -> b.negative.hit(null,0);
          case "other-origin" -> a.origin="https://other.test";
        }
        b.positive.hit(null,0);b.positive.hit(null,0);b.neutral.hit(null,0);
        boolean admitted=state.equals("current")||!signedIn&&state.equals("other-origin");
        check(signed==(admitted&&signedIn?1:0)&&android==(admitted&&!signedIn?1:0)&&discoveries==0);
      }
    }
    var priv=a.offer(true,true);check(priv.neutral==null);priv.positive.hit(null,0);check(android==1&&signed==0);
    for(String state:new String[]{"current","before-discovery","before-display","before-submit","chooser-cancel","chooser-dismiss","before-receiver","receiver-cancel","receiver-dismiss"}){
      var b=a.offer(false,false);
      if(state.equals("before-discovery"))a.tab.navigationEpoch++;
      b.neutral.hit(null,0);b.positive.hit(null,0);b.neutral.hit(null,0);
      check(android==0&&signed==0);
      if(state.equals("before-discovery")){check(discoveries==0);continue;}
      check(discoveries==1&&a.display!=null);
      if(state.equals("before-display"))a.tab.navigationEpoch++;
      a.display.run();var chooser=AlertDialog.shown;
      if(state.equals("before-display")){check(chooser==b&&nexus==0);continue;}
      if(state.equals("before-submit"))a.tab.navigationEpoch++;
      if(state.equals("chooser-cancel"))chooser.negative.hit(null,0);
      if(state.equals("chooser-dismiss"))chooser.dismiss.hit(null);
      chooser.item.hit(null,0);chooser.item.hit(null,0);
      var receiver=AlertDialog.shown;
      if(receiver!=chooser){
        if(state.equals("before-receiver"))a.tab.navigationEpoch++;
        if(state.equals("receiver-cancel"))receiver.negative.hit(null,0);
        if(state.equals("receiver-dismiss"))receiver.dismiss.hit(null);
        receiver.item.hit(null,0);receiver.item.hit(null,0);
      }
      check(nexus==(state.equals("current")?1:0));
    }
    // A verified local route is not permission to hand a protected save to
    // an ordinary unbound Android queue, even when Nexus is unavailable.
    var protectedRoute=new BrowserDownloadRouteClient.Review("protected:one");
    var protectedOffer=a.offer(false,false,protectedRoute);protectedOffer.positive.hit(null,0);
    check(android==0&&protectedPublic==1&&signed==0);
    protectedOffer=a.offer(true,false,protectedRoute);protectedOffer.positive.hit(null,0);
    check(android==0&&protectedPublic==0&&signed==1);
    protectedOffer=a.offer(true,true,protectedRoute);check(protectedOffer.neutral==null);
    protectedOffer.positive.hit(null,0);check(android==0&&protectedPublic==1&&privateProtected==1&&signed==0);
    var unavailable=a.offer(false,false,null);unavailable.positive.hit(null,0);
    check(android==0&&protectedPublic==0&&protectionReviews==1);
    for(boolean signedIn:new boolean[]{false,true}){
      var changed=a.offer(signedIn,false,protectedRoute);
      a.route=new BrowserDownloadRouteClient.Review("protected:two");changed.positive.hit(null,0);
      check(android==0&&protectedPublic==0&&signed==0);
      changed=a.offer(signedIn,false,protectedRoute);a.route=new BrowserDownloadRouteClient.Review("ordinary");
      changed.positive.hit(null,0);check(android==0&&protectedPublic==0&&signed==0);
      changed=a.offer(signedIn,false);a.route=protectedRoute;changed.positive.hit(null,0);
      check(android==0&&protectedPublic==0&&signed==0);
    }
    var changedAtQueue=a.offer(false,false);a.changeRouteAtEnqueue=true;changedAtQueue.positive.hit(null,0);
    check(android==0&&protectedPublic==0);
    System.out.println("Browser download offers: "+checks+" assertions");
  }
}
"""

class DownloadOfferTest(unittest.TestCase):
    def test_owner_confirmations_are_one_shot_and_stay_bound_to_the_reviewed_tab(self):
        java=shutil.which("java")
        if not java:
            self.skipTest("JDK required")
        javac=shutil.which("javac")
        compiler=[javac] if javac else [java,"-m","jdk.compiler/com.sun.tools.javac.Main"]
        if not javac and subprocess.run([*compiler,"-version"],capture_output=True).returncode:
            self.skipTest("JDK compiler required")
        chooser=method("BrowserDownloadPanel.java","    void choose(","    private JSONArray records()")
        receiver=method("BrowserDownloadPanel.java","    private void chooseReceivingModule(","    private void submit(")
        confirm=method("BrowserActivity.java","    private void confirmDownload(","    private void reviewDownloadProtection(")
        with tempfile.TemporaryDirectory() as work:
            runner=Path(work)/"OfferProof.java"
            runner.write_text(DOUBLES+chooser+receiver+ACTIVITY+confirm+CASES)
            subprocess.run([*compiler,"-d",work,str(runner)],check=True)
            subprocess.run([java,"-cp",work,"OfferProof"],check=True)

if __name__=="__main__":
    unittest.main()
