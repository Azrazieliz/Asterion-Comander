"""Actual signed app identity with synthetic Android package boundary; no credentials or device access."""
from pathlib import Path
import tempfile,subprocess,unittest,shutil
ROOT=Path(__file__).resolve().parents[1]
SRC=ROOT/"android/app/src/main/java/com/asterion/control"
STUBS={
"android.content.Context":"""public class Context{
 public String getPackageName(){return "com.asterion.control";}
 public final android.content.pm.PackageManager pm=new android.content.pm.PackageManager();
 public android.content.pm.PackageManager getPackageManager(){return pm;}
}""",
"android.content.pm.PackageManager":"""public class PackageManager{
 public static final int GET_SIGNING_CERTIFICATES=1;
 public PackageInfo current;
 public PackageInfo getPackageInfo(String pkg,int flags)throws Exception{
 if(flags!=GET_SIGNING_CERTIFICATES||current==null||!pkg.equals(current.packageName))throw new SecurityException();
 return current;}}""",
"android.content.pm.PackageInfo":"""public class PackageInfo{
 public String packageName;public SigningInfo signingInfo;
 public PackageInfo(String p,SigningInfo s){packageName=p;signingInfo=s;}
}""",
"android.content.pm.SigningInfo":"""public class SigningInfo{
 public Signature[] certs;public SigningInfo(Signature... s){certs=s;}
 public Signature[] getApkContentsSigners(){return certs;}
}""",
"android.content.pm.Signature":"""public record Signature(byte[] value){
 public byte[] toByteArray(){return value.clone();}
}"""
}
JAVA="""
package com.asterion.control;
import android.content.Context;
import android.content.pm.*;
class AppIdentityProof{
 static void check(boolean yes){if(!yes)throw new AssertionError();}
 public static void main(String[] args)throws Exception{
  var context=new Context();String pkg="com.example.application";
  Signature first=new Signature(new byte[]{1,2,3}),second=new Signature(new byte[]{4,5,6}),replacement=new Signature(new byte[]{7,8,9});
  context.pm.current=new PackageInfo(pkg,new SigningInfo(first,second));
  var original=ControlAppCredentialIdentity.installed(context,pkg);
  check(original.packageName().equals(pkg));check(original.key().startsWith("app://"+pkg+"/"));
  check(original.equals(ControlAppCredentialIdentity.parse(original.key())));
  check(ControlAppCredentialIdentity.parse("https://"+pkg)==null);
  check(ControlAppCredentialIdentity.parse(original.key().toUpperCase(java.util.Locale.ROOT))==null);
  check(ControlAppCredentialIdentity.current(context,original));
  context.pm.current.signingInfo=new SigningInfo(second,first);
  check(ControlAppCredentialIdentity.current(context,original));
  context.pm.current.signingInfo=new SigningInfo(first,replacement);
  check(!ControlAppCredentialIdentity.current(context,original));
  check(!original.key().equals(ControlAppCredentialIdentity.installed(context,pkg).key()));
  context.pm.current.signingInfo=new SigningInfo(first,first);
  check(!ControlAppCredentialIdentity.current(context,original));
  context.pm.current=new PackageInfo("com.other.application",new SigningInfo(first,second));
  check(!ControlAppCredentialIdentity.current(context,original));
  check(ControlAppCredentialIdentity.parse("app://"+pkg+"/invalid")==null);
  check(ControlAppCredentialIdentity.parse("app://"+pkg+"/"+"a".repeat(64)+"/other")==null);
  try{ControlAppCredentialIdentity.installed(context,"com.asterion.control");throw new AssertionError();}
  catch(SecurityException expected){}
  check(ControlAppCredentialIdentity.label(original.key()).contains("signed Android app"));
  System.out.println("15 exact app package, signer-set and namespace identity checks passed");
 }
}
"""
class AppIdentityTest(unittest.TestCase):
 def test_actual_signer_scope(self):
  java=shutil.which("java");javac=shutil.which("javac")
  if not java:self.skipTest("JVM required")
  compiler=[javac] if javac else [java,"-m","jdk.compiler/com.sun.tools.javac.Main"]
  with tempfile.TemporaryDirectory() as work:
   work=Path(work);files=[]
   for name,body in STUBS.items():
    path=work/(name.replace(".","/")+".java");path.parent.mkdir(parents=True,exist_ok=True)
    path.write_text("package "+name.rsplit(".",1)[0]+";\n"+body);files.append(path)
   h=work/"AppIdentityProof.java";h.write_text(JAVA)
   subprocess.run([*compiler,"-source","17","-target","17","-d",str(work),*map(str,files),str(h),str(SRC/"ControlAppCredentialIdentity.java")],check=True)
   subprocess.run([java,"-cp",str(work),"com.asterion.control.AppIdentityProof"],check=True)
 def test_vault_autofill_and_owner_review_boundaries(self):
  vault=(SRC/"ControlPasswordVault.java").read_text()
  service=(SRC/"ControlAutofillService.java").read_text()
  ui=(SRC/"BrowserActivity.java").read_text()
  self.assertIn("saveIdentity(context,exactOrigin(url)",vault)
  self.assertIn("accountsForIdentity(context,exactOrigin(url))",vault)
  self.assertIn("accountsForIdentity(context,app.key())",vault)
  self.assertIn("ControlAppCredentialIdentity.current(c,app)",vault)
  self.assertIn('prefs.getBoolean(key,false)',vault)
  self.assertIn('change.putBoolean(approval,true)',vault)
  self.assertIn("replacement==null&&app!=null&&!hasOtherIdentity",vault)
  self.assertIn("if(revoke)editor.remove(approval)",vault)
  self.assertIn('includesApps?"asterion.control.vault-portable/2":"asterion.control.vault-portable/1"',vault)
  self.assertIn('includesApps?storedIdentity(item.getString("origin")):exactOrigin',vault)
  imported=vault[vault.index("static int[] importEncrypted"):];self.assertNotIn("putBoolean(",imported)
  native=service[service.index("void observeNative("):service.index("String exactOrigin(")]
  self.assertIn("view.getHtmlInfo()!=null",native)
  self.assertIn('className.endsWith(".WebView")',native)
  self.assertIn("ControlAppCredentialIdentity.installed(this,source.getPackageName())",service)
  self.assertIn("if(!ControlPasswordVault.appAutofillAllowed(this,inventory.app))return null",service)
  self.assertIn("if(form.app!=null&&nativeEntries.isEmpty())",service)
  self.assertIn("if(!verified(form)||!ControlPasswordVault.canAccess(this))",service)
  self.assertIn("ControlPasswordVault.saveApp(this,form.app",service)
  self.assertIn("ControlPasswordVault.updateAppIfCurrent(this,form.app",service)
  self.assertIn("optIn.setChecked(false)",ui)
  self.assertIn("ControlAppCredentialIdentity.current(this,app)",ui)
  self.assertIn("ControlPasswordVault.setAppAutofill(this,app,!approved)",ui)
if __name__=="__main__":unittest.main()
