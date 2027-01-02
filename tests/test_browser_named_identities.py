"""Actual named identity lifecycle against inert WebView/prefs doubles."""
from pathlib import Path
import shutil
import subprocess
import tempfile
import unittest

SRC=Path(__file__).resolve().parents[1]/"android/app/src/main/java/com/asterion/control"
STUBS={
"android.content.SharedPreferences":"""public interface SharedPreferences{
 java.util.Map<String,?> getAll();boolean contains(String k);String getString(String k,String d);boolean getBoolean(String k,boolean d);Editor edit();
 interface Editor{Editor putString(String k,String v);Editor putBoolean(String k,boolean v);Editor remove(String k);Editor clear();boolean commit();}
}""",
"android.content.Context":"""public class Context{
 public static final int MODE_PRIVATE=0;private final java.util.Map<String,Prefs> all=new java.util.HashMap<>();
 public SharedPreferences getSharedPreferences(String name,int mode){return all.computeIfAbsent(name,x->new Prefs());}
 public static class Prefs implements SharedPreferences{
  final java.util.Map<String,Object> data=new java.util.HashMap<>();
  public java.util.Map<String,?> getAll(){return new java.util.HashMap<>(data);}
  public boolean contains(String k){return data.containsKey(k);}
  public String getString(String k,String d){return data.containsKey(k)?(String)data.get(k):d;}
  public boolean getBoolean(String k,boolean d){return data.containsKey(k)?(Boolean)data.get(k):d;}
  public Editor edit(){return new Editor(){
   final java.util.Map<String,Object> next=new java.util.HashMap<>(data);
   public Editor putString(String k,String v){next.put(k,v);return this;}
   public Editor putBoolean(String k,boolean v){next.put(k,v);return this;}
   public Editor remove(String k){next.remove(k);return this;}
   public Editor clear(){next.clear();return this;}
   public boolean commit(){data.clear();data.putAll(next);return true;}
  };}
 }
}""",
"android.webkit.WebView":"public class WebView{public String profile;}",
"android.webkit.CookieManager":"""public class CookieManager{
 public final String owner;public int flushes;public boolean retainedLogin;
 private final java.util.Map<WebView,Boolean> policy=new java.util.HashMap<>();
 public CookieManager(String owner){this.owner=owner;}
 public void flush(){flushes++;}
 public void setAcceptThirdPartyCookies(WebView view,boolean allow){if(!owner.equals(view.profile))throw new SecurityException();policy.put(view,allow);}
 public boolean acceptThirdPartyCookies(WebView view){if(!owner.equals(view.profile))throw new SecurityException();return policy.getOrDefault(view,false);}
}""",
"android.webkit.WebStorage":"public class WebStorage{public final String owner;public int wipes;public WebStorage(String name){owner=name;}}",
"androidx.webkit.Profile":"""public class Profile{final String name;public final android.webkit.CookieManager cookies;public final android.webkit.WebStorage storage;
 public Profile(String n){name=n;cookies=new android.webkit.CookieManager(n);storage=new android.webkit.WebStorage(n);}
 public String getName(){return name;}public android.webkit.CookieManager getCookieManager(){return cookies;}
 public android.webkit.WebStorage getWebStorage(){return storage;}
}""",
"androidx.webkit.ProfileStore":"""public class ProfileStore{
 public static final ProfileStore STORE=new ProfileStore();public final java.util.Map<String,Profile> profiles=new java.util.HashMap<>();
 public boolean refuseDelete;public static ProfileStore getInstance(){return STORE;}
 public java.util.List<String> getAllProfileNames(){return new java.util.ArrayList<>(profiles.keySet());}
 public boolean deleteProfile(String n){if(refuseDelete)return false;return profiles.remove(n)!=null;}
}""",
"androidx.webkit.WebViewCompat":"""public class WebViewCompat{
 public static boolean wrongAttachment;
 public static void setProfile(android.webkit.WebView v,String n){
   v.profile=wrongAttachment?"Default":n;ProfileStore.STORE.profiles.computeIfAbsent(v.profile,Profile::new);
 }
 public static Profile getProfile(android.webkit.WebView v){return ProfileStore.STORE.profiles.get(v.profile);}
}""",
"androidx.webkit.WebViewFeature":"""public class WebViewFeature{public static final String MULTI_PROFILE="profile";public static boolean available=true;
 public static boolean isFeatureSupported(String feature){return available;}}""",
"androidx.webkit.WebStorageCompat":"""public class WebStorageCompat{
 public static void deleteBrowsingData(android.webkit.WebStorage storage,Runnable done){
    storage.wipes++;ProfileStore.STORE.profiles.get(storage.owner).cookies.retainedLogin=false;done.run();
 }
}""",
"com.asterion.control.BrowserPrivateProfiles":"final class BrowserPrivateProfiles{static boolean supported(){return androidx.webkit.WebViewFeature.available;}}",
}
RUN=r"""package com.asterion.control;
import android.content.*;import android.webkit.*;import androidx.webkit.*;
class IdentityProof{
 static int checks;static void check(boolean value){if(!value)throw new AssertionError(checks);checks++;}
 public static void main(String[] args)throws Exception{
    Context app=new Context();SharedPreferences prefs=app.getSharedPreferences("browser",0);
    var a=BrowserIdentityProfiles.create(prefs,"School");var b=BrowserIdentityProfiles.create(prefs,"Personal");
    check(BrowserIdentityProfiles.list(prefs).size()==2&&BrowserIdentityProfiles.named(a.name())&&!a.name().equals(b.name()));
    check(!a.name().startsWith("asterion-private-"));
    try{BrowserIdentityProfiles.create(prefs,"school");throw new AssertionError("Same identity label accepted");}catch(IllegalArgumentException expected){checks++;}
    WebView va=new WebView(),vb=new WebView(),va2=new WebView();
    BrowserIdentityProfiles.attach(va,prefs,a.name());BrowserIdentityProfiles.attach(vb,prefs,b.name());
    var pa=WebViewCompat.getProfile(va);var pb=WebViewCompat.getProfile(vb);
    check(pa!=pb&&pa.cookies!=pb.cookies&&pa.storage!=pb.storage);
    pa.cookies.retainedLogin=true;pb.cookies.retainedLogin=true;
    check(BrowserIdentityProfiles.applyThirdPartyCookies(va,a.name(),true));
    check(BrowserIdentityProfiles.thirdPartyCookies(va,a.name())&&!BrowserIdentityProfiles.thirdPartyCookies(vb,b.name()));
    check(!BrowserIdentityProfiles.applyThirdPartyCookies(vb,a.name(),true));
    BrowserIdentityProfiles.permissions(app,a.name()).edit().putBoolean("site block",true).commit();
    check(!BrowserIdentityProfiles.permissions(app,b.name()).contains("site block"));
    BrowserIdentityProfiles.released(a.name());check(pa.cookies.retainedLogin&&pa.cookies.flushes==1&&pa.storage.wipes==0);
    BrowserIdentityProfiles.attach(va2,prefs,a.name());check(WebViewCompat.getProfile(va2)==pa&&pa.cookies.retainedLogin);
    check(!BrowserIdentityProfiles.applyThirdPartyCookies(va2,b.name(),true));
    check(!BrowserIdentityProfiles.retire(prefs,new BrowserIdentityProfiles.Identity(a.name(),"Different")));
    check(BrowserIdentityProfiles.retire(prefs,a)&&BrowserIdentityProfiles.retired(a.name())&&BrowserIdentityProfiles.current(prefs,a.name())==null);
    try{BrowserIdentityProfiles.attach(new WebView(),prefs,a.name());throw new AssertionError("Retired identity reopened");}catch(IllegalStateException expected){checks++;}
    int[] purged={0};BrowserIdentityProfiles.purge(app,prefs,a.name(),()->purged[0]++);
    check(pa.storage.wipes==0&&purged[0]==0); // refuse wipe with attached view
    BrowserIdentityProfiles.released(a.name());BrowserIdentityProfiles.purge(app,prefs,a.name(),()->purged[0]++);
    check(pa.storage.wipes==1&&!pa.cookies.retainedLogin&&pb.storage.wipes==0&&pb.cookies.retainedLogin&&purged[0]==1);
    check(BrowserIdentityProfiles.pendingCount(prefs)==1); // loaded profile cannot yet be deleted
    var field=BrowserIdentityProfiles.class.getDeclaredField("loaded");field.setAccessible(true);((java.util.Map<?,?>)field.get(null)).clear(); // inert next process
    ProfileStore.STORE.refuseDelete=true;BrowserIdentityProfiles.cleanPending(app,prefs);check(BrowserIdentityProfiles.pendingCount(prefs)==1);
    ProfileStore.STORE.refuseDelete=false;BrowserIdentityProfiles.cleanPending(app,prefs);
    check(BrowserIdentityProfiles.pendingCount(prefs)==0&&!ProfileStore.STORE.profiles.containsKey(a.name())&&ProfileStore.STORE.profiles.containsKey(b.name()));
    check(!BrowserIdentityProfiles.permissions(app,a.name()).contains("site block"));
    check(BrowserIdentityProfiles.current(prefs,b.name()).equals(b));
    WebViewFeature.available=false;
    try{BrowserIdentityProfiles.attach(new WebView(),prefs,b.name());throw new AssertionError("Unsupported provider fallback");}catch(IllegalStateException expected){checks++;}
    WebViewFeature.available=true;WebViewCompat.wrongAttachment=true;
    try{BrowserIdentityProfiles.attach(new WebView(),prefs,b.name());throw new AssertionError("Default profile disguised as identity");}catch(SecurityException expected){checks++;}
    System.out.println(checks+" actual identity lifecycle, policy and deletion checks passed");
 }
}
"""

class NamedIdentityTest(unittest.TestCase):
 def test_actual_identity_lifecycle_policy_and_retirement(self):
  compiler,runtime=shutil.which("javac"),shutil.which("java")
  if not compiler or not runtime:self.skipTest("JDK required")
  with tempfile.TemporaryDirectory() as work:
   files=[]
   for name,body in STUBS.items():
    p=Path(work)/(name.replace(".","/")+".java");p.parent.mkdir(parents=True,exist_ok=True)
    p.write_text("package "+name.rsplit(".",1)[0]+";\n"+body);files.append(p)
   runner=Path(work)/"IdentityProof.java";runner.write_text(RUN)
   subprocess.run([compiler,"-d",work,*map(str,files),str(SRC/"BrowserIdentityProfiles.java"),str(runner)],check=True,timeout=30)
   subprocess.run([runtime,"-cp",work,"com.asterion.control.IdentityProof"],check=True,timeout=15)

 def test_shipping_identity_keeps_default_vault_and_disposable_profile_separate(self):
  browser=(SRC/"BrowserActivity.java").read_text()
  create=browser[browser.index("private void addTab(String url,boolean"):browser.index("private void installTab(")]
  self.assertIn("BrowserIdentityProfiles.attach(view,browserPrefs,privateProfile)",create)
  self.assertIn("BrowserPrivateProfiles.attach(view,privateProfile)",create)
  credential=browser[browser.index("static String verifiedActiveHttpsOrigin()"):browser.index("private ",browser.index("static String verifiedActiveHttpsOrigin()"))]
  self.assertIn("tab.privateProfile!=null",credential)
  self.assertIn("namedIdentityHttpsOrigin(tab)",browser)
  self.assertIn("BrowserIdentityProfiles.permissions(this,tab.privateProfile)",browser)
  self.assertIn("profile.equals(pending.tab.privateProfile)",browser)
  self.assertIn("BrowserIdentityProfiles.released(tab.privateProfile)",browser)
  self.assertIn("BrowserPrivateProfiles.released(tab.privateProfile",browser)
  self.assertIn("BrowserIdentityProfiles.retire(browserPrefs,identity)",browser)
  self.assertIn("BrowserIdentityProfiles.cleanPending(this,browserPrefs)",browser)
  identity=(SRC/"BrowserIdentityProfiles.java").read_text()
  self.assertNotIn(".getCookie(",identity)
  self.assertNotIn("CookieManager.getInstance()",identity)
  self.assertIn("name.equals(actual.getName())",identity)

if __name__=="__main__":unittest.main()
