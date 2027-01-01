"""Normal-profile cookie preference is enforced through actual per-WebView policy."""
from pathlib import Path
import tempfile,shutil,subprocess,unittest

SRC=Path(__file__).resolve().parents[1]/"android/app/src/main/java/com/asterion/control"

class ThirdPartyCookieTest(unittest.TestCase):
    def test_actual_view_apply_persistence_and_rollback(self):
        java,javac=shutil.which("java"),shutil.which("javac")
        if not java or not javac:self.skipTest("JDK required")
        doubles={
            "android/webkit/WebView.java":'''package android.webkit;public class WebView{
                public boolean allow,unavailable,failAllow,failBlock;public int changes;
            }''',
            "android/webkit/CookieManager.java":'''package android.webkit;public class CookieManager{
                static CookieManager manager=new CookieManager();
                public static CookieManager getInstance(){return manager;}
                public boolean acceptThirdPartyCookies(WebView view){
                    if(view.unavailable)throw new IllegalStateException();return view.allow;
                }
                public void setAcceptThirdPartyCookies(WebView view,boolean allow){
                    if(view.unavailable||allow&&view.failAllow||!allow&&view.failBlock)throw new IllegalStateException();
                    view.allow=allow;view.changes++;
                }
            }''',
            "android/content/SharedPreferences.java":'''package android.content;public interface SharedPreferences{
                boolean contains(String key);boolean getBoolean(String key,boolean fallback);Editor edit();
                interface Editor{Editor putBoolean(String key,boolean v);Editor remove(String key);boolean commit();}
            }''',
        }
        fixture='''package com.asterion.control;
import android.content.SharedPreferences;import android.webkit.WebView;import java.util.*;
class CookieProof{
 static class Prefs implements SharedPreferences{
  Boolean value;int failures,commits;
  public boolean contains(String key){return value!=null;}
  public boolean getBoolean(String key,boolean fallback){return value==null?fallback:value;}
  public Editor edit(){return new Editor(){Boolean next=value;
    public Editor putBoolean(String key,boolean b){next=b;return this;}
    public Editor remove(String key){next=null;return this;}
    public boolean commit(){commits++;value=next;if(failures>0){failures--;return false;}return true;}
  };}
 }
 static void check(boolean value){if(!value)throw new AssertionError();}
 public static void main(String[] args){
  Prefs prefs=new Prefs();WebView one=new WebView(),two=new WebView(),privateTab=new WebView();
  check(!BrowserThirdPartyCookies.requested(prefs)&&BrowserThirdPartyCookies.apply(one,false));
  var changed=BrowserThirdPartyCookies.configure(prefs,List.of(one,two),true);
  check(changed.saved()&&one.allow&&two.allow&&prefs.value&&!privateTab.allow&&privateTab.changes==0);
  WebView restored=new WebView();check(BrowserThirdPartyCookies.apply(restored,BrowserThirdPartyCookies.requested(prefs))&&restored.allow);
  changed=BrowserThirdPartyCookies.configure(prefs,List.of(one,two,restored),false);
  check(changed.saved()&&!one.allow&&!two.allow&&!restored.allow&&!prefs.value&&privateTab.changes==0);
  two.failAllow=true;int before=prefs.commits;
  changed=BrowserThirdPartyCookies.configure(prefs,List.of(one,two),true);
  check(!changed.saved()&&changed.restored()&&!one.allow&&!two.allow&&!prefs.value&&prefs.commits==before);
  two.failAllow=false;prefs.failures=1;
  changed=BrowserThirdPartyCookies.configure(prefs,List.of(one,two),true);
  check(!changed.saved()&&changed.restored()&&!one.allow&&!two.allow&&!prefs.value);
  prefs.value=null;prefs.failures=1;
  changed=BrowserThirdPartyCookies.configure(prefs,List.of(one,two),true);
  check(!changed.saved()&&changed.restored()&&!one.allow&&!two.allow&&prefs.value==null);
  two.unavailable=true;before=prefs.commits;
  changed=BrowserThirdPartyCookies.configure(prefs,List.of(one,two),true);
  check(!changed.saved()&&!one.allow&&prefs.commits==before);
 }
}
'''
        with tempfile.TemporaryDirectory() as work:
            root=Path(work);files=[]
            for name,data in doubles.items():
                target=root/name;target.parent.mkdir(parents=True,exist_ok=True);target.write_text(data);files.append(target)
            runner=root/"CookieProof.java";runner.write_text(fixture)
            subprocess.run([javac,"-d",work,runner,*files,SRC/"BrowserThirdPartyCookies.java"],check=True,timeout=30)
            subprocess.run([java,"-cp",work,"com.asterion.control.CookieProof"],check=True,timeout=15)

    def test_production_install_and_preference_never_touch_private_profiles_or_cookies(self):
        s=(SRC/"BrowserActivity.java").read_text()
        api=(SRC/"BrowserThirdPartyCookies.java").read_text()
        install=s[s.index("private void installTab("):s.index("private static android.webkit.WebHistoryItem currentHistoryItem(")]
        self.assertIn("if(privateProfile!=null)",install)
        self.assertIn("else if(!BrowserThirdPartyCookies.apply(view,BrowserThirdPartyCookies.requested(browserPrefs)))",install)
        self.assertLess(install.index("BrowserThirdPartyCookies.apply(view"),install.index("if(load)view.loadUrl(url)"))
        self.assertIn('if(!privateTab)run("shield","Third-party cookies"',s)
        method=s[s.index("private void applyNormalCookiePreference("):s.index("private void showLocationPrivacy(")]
        self.assertIn("if(!permissionCenterActive()",method)
        self.assertIn("if(tab.privateProfile==null)regularViews.add(tab.web)",method)
        self.assertIn("BrowserThirdPartyCookies.configure(browserPrefs,regularViews,allow)",method)
        self.assertNotIn(".reload(",method)
        self.assertIn("setAcceptThirdPartyCookies(view,allow)",api)
        self.assertIn("acceptThirdPartyCookies(view)",api)
        self.assertNotIn("removeAllCookies",api)
        self.assertNotIn("getCookie(",api)
        self.assertNotIn("setAcceptCookie(",api)

if __name__=="__main__":unittest.main()
