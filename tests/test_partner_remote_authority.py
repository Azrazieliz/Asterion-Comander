"""Actual signed bridge Binder submission with exact incoming authority."""
from pathlib import Path
import os
import shutil
import subprocess

ROOT=Path(__file__).resolve().parents[1]
SRC=ROOT/"android/app/src/main/java/com/asterion/control"


def test_original_partner_scope_survives_discovery_without_successor_token_substitution(tmp_path):
    jdk=os.environ.get("CONTROL_JDK")
    java=str(Path(jdk)/"bin/java") if jdk else shutil.which("java")
    javac=str(Path(jdk)/"bin/javac") if jdk else shutil.which("javac")
    if not java or not javac:
        import pytest
        pytest.skip("JDK required")
    bridge=(SRC/"AppBridge.java").read_text()
    binder=bridge[bridge.index("  private static Future<Bundle> submitApproved("):bridge.index("  // A v1 partner inventory")]
    fast=(SRC/"AppIntentFastPath.java").read_text()
    agent=(SRC/"AgentService.java").read_text()
    direct=(SRC/"PhoneDirectMcp.java").read_text()
    git=(SRC/"PhoneGitBridge.java").read_text()
    assert "PartnerRemoteAuthority.with(original,()->AppBridge.capabilities(owner,pkg))" in fast
    assert "PartnerRemoteAuthority.check(original);" in fast
    assert "PartnerRemoteAuthority.incoming(this,original,operation)" in agent
    assert "PartnerRemoteAuthority.incoming(owner,()->admittedSession(manager,witness)" in direct
    assert "configured==bridgeConfiguration&&serviceRevision==owner.remoteAuthorityRevision()" in git
    assert 'guard.check();' in binder and binder.index('guard.check();')<binder.index('ctx.getContentResolver().call(')
    final_guard=binder[binder.index('guard.check();'):binder.index('ctx.getContentResolver().call(')]
    assert 'requireCurrentApproval(ctx,pkg,expected);' in final_guard
    pinned=bridge[bridge.index("static JSONObject capabilitiesPinned("):bridge.index("private static JSONObject capabilities(Context ctx,String pkg,Approval expected)")]
    assert pinned.index("peer.equals(approvalIdentity(pkg,expected))")<pinned.index("capabilities(ctx,pkg,expected)")
    dependency=(SRC/"ControlPartnerDependencyReview.java").read_text()
    panel=(SRC/"ControlPartnerDependencyPanel.java").read_text()
    receipt=(SRC/"ControlPartnerReceiptPanel.java").read_text()
    assert "AppBridge.capabilitiesPinned(owner,pkg,peer)" in dependency
    assert "AppBridge.capabilities(owner,pkg)" not in dependency
    assert "from.pack().label(),from.pack().peer()" in panel
    assert "to.pack().label(),to.pack().peer()" in panel
    assert 'expected.equals(AppBridge.approvedExternalIdentity(owner,pkg))' in receipt
    assert "AppBridge.currentLocalReceipt(owner,pkg,peer,selected)" in receipt
    assert receipt.count("AppBridge.currentLocalReceipt(owner,pkg,peer,entry)")>=3
    assert 'ControlSecurityPolicy.canTool(owner,"control_phone_app_invoke")' in receipt
    assert "Observed provider-reported state" in receipt and "Current provider-reported state" not in receipt
    assert "ControlPartnerDependencyReview.current(owner,a);if(a!=b)ControlPartnerDependencyReview.current(owner,b);" in panel
    assert "not an atomic provider snapshot" in panel
    current_receipt=bridge[bridge.index("static PartnerReceiptJournal.Entry currentLocalReceipt("):bridge.index("static JSONObject recheckLocalReceipt(")]
    assert "PartnerReceiptJournal.entry(fields,journalIdentity(pkg,cert),id)" in current_receipt
    assert "prefs(ctx).getAll()" not in current_receipt
    files={
        "android/content/Context.java":'''package android.content;
public class Context {
 public java.util.concurrent.atomic.AtomicInteger calls=new java.util.concurrent.atomic.AtomicInteger();
 public volatile Runnable onCall=()->{};
 public Resolver getContentResolver(){return new Resolver();}
 public class Resolver{public android.os.Bundle call(android.net.Uri u,String m,String a,android.os.Bundle e){
  calls.incrementAndGet();onCall.run();return new android.os.Bundle();}}
}''',
        "android/os/Bundle.java":"package android.os; public class Bundle{}",
        "android/net/Uri.java":"package android.net; public class Uri{public static Uri parse(String value){return new Uri();}}",
        "com/asterion/control/AgentService.java":'''package com.asterion.control;
class AgentService extends android.content.Context{
 volatile long revision;
 long remoteAuthorityRevision(){return revision;}
}''',
        "com/asterion/control/PartnerRemoteHost.java":r'''
package com.asterion.control;
import android.content.Context;
import android.os.Bundle;
import android.net.Uri;
import java.util.concurrent.*;
import java.util.concurrent.atomic.*;
public class PartnerRemoteHost {
 static class Approval{}
 interface BeforeDispatch{void check()throws Exception;}
 static class ControlSecurityPolicy{
  static volatile boolean allowed=true;
  static boolean canTool(Context c,String name){return allowed;}
 }
 static final ThreadPoolExecutor CALLS=(ThreadPoolExecutor)Executors.newFixedThreadPool(1);
 static final AtomicBoolean signerApprovalCurrent=new AtomicBoolean(true);
 static void requireCurrentApproval(Context c,String p,Approval a){
  if(!signerApprovalCurrent.get())throw new SecurityException("Original local signer approval revoked");
 }
 static String authority(String pkg){return pkg;}
''' + binder + r'''
 static void require(boolean valid){if(!valid)throw new AssertionError();}
 static void denied(Future<Bundle> result)throws Exception{
    try{result.get(2,TimeUnit.SECONDS);throw new AssertionError("Revoked call admitted");}
    catch(ExecutionException expected){require(expected.getCause() instanceof SecurityException);}
 }
 static Future<Bundle> submit(Context c)throws Exception{
   return submitApproved(c,"fixture",new Approval(),"invoke",null,new Bundle());
 }
 public static void main(String[] args)throws Exception{
  try {
   Context local=new Context();submit(local).get(2,TimeUnit.SECONDS);require(local.calls.get()==1);
   AgentService remote=new AgentService();
   try{submit(remote);throw new AssertionError("Missing origin admitted");}catch(SecurityException expected){}
   AtomicBoolean original=new AtomicBoolean(true);
   CountDownLatch blocked=new CountDownLatch(1),release=new CountDownLatch(1);
   CALLS.submit(()->{blocked.countDown();try{release.await();}catch(InterruptedException e){Thread.currentThread().interrupt();}});
   require(blocked.await(1,TimeUnit.SECONDS));
   Future<Bundle> queued=PartnerRemoteAuthority.incoming(remote,original::get,()->submit(remote));
   original.set(false);release.countDown();denied(queued);require(remote.calls.get()==0);
   // Discovery uses another thread. Transfer the exact witness, not a
   // successor bearer reconstructed from the service's current settings.
   AtomicReference<PartnerRemoteAuthority.Scope> captured=new AtomicReference<>();
   PartnerRemoteAuthority.incoming(remote,()->true,()->{captured.set(PartnerRemoteAuthority.capture(remote));return null;});
   ExecutorService probe=Executors.newSingleThreadExecutor();
   try {
    Future<Bundle> discovered=probe.submit(()->PartnerRemoteAuthority.with(captured.get(),()->submit(remote))).get(2,TimeUnit.SECONDS);
    discovered.get(2,TimeUnit.SECONDS);require(remote.calls.get()==1);
    require(probe.submit(()->PartnerRemoteAuthority.capture(local)==null).get(2,TimeUnit.SECONDS));
   }finally{probe.shutdownNow();}
   remote.revision++; // service stopped and re-enabled, same credential
   try{PartnerRemoteAuthority.with(captured.get(),()->submit(remote));throw new AssertionError("Old service scope revived");}
   catch(SecurityException expected){}
   AtomicBoolean duringGuard=new AtomicBoolean(true);
   Future<Bundle> beforeBinder=PartnerRemoteAuthority.incoming(remote,duringGuard::get,
      ()->submitApproved(remote,"fixture",new Approval(),"invoke",null,new Bundle(),()->duringGuard.set(false)));
   denied(beforeBinder);require(remote.calls.get()==1);
   // Independent local signer approval is revoked inside a guard while
   // remote bearer remains valid. No obsolete provider may be contacted.
   Future<Bundle> revokedInGuard=PartnerRemoteAuthority.incoming(remote,()->true,
      ()->submitApproved(remote,"fixture",new Approval(),"invoke",null,new Bundle(),()->signerApprovalCurrent.set(false)));
   denied(revokedInGuard);require(remote.calls.get()==1);signerApprovalCurrent.set(true);
   AtomicBoolean resultScope=new AtomicBoolean(true);
   remote.onCall=()->resultScope.set(false);
   Future<Bundle> afterBinder=PartnerRemoteAuthority.incoming(remote,resultScope::get,()->submit(remote));
   denied(afterBinder);require(remote.calls.get()==2);
   remote.onCall=()->{};
   PartnerRemoteAuthority.incoming(remote,()->true,()->{
      ControlSecurityPolicy.allowed=false;denied(submit(remote));ControlSecurityPolicy.allowed=true;
      try{submit(remote);throw new AssertionError("Observed revocation revived");}catch(SecurityException expected){}
      return null;
   });
   require(remote.calls.get()==2);
   System.out.println("Original scope, no missing-scope admission, queued revocation, probe propagation, service epoch, remote/local guard revocation, later receipt and local owner passed");
  }finally{CALLS.shutdownNow();}
 }
}
'''}
    paths=[]
    for name,value in files.items():
        path=tmp_path/name;path.parent.mkdir(parents=True,exist_ok=True);path.write_text(value);paths.append(str(path))
    subprocess.run([javac,"-d",str(tmp_path),str(SRC/"PartnerRemoteAuthority.java"),*paths],check=True,timeout=30)
    subprocess.run([java,"-cp",str(tmp_path),"com.asterion.control.PartnerRemoteHost"],check=True,timeout=15)
