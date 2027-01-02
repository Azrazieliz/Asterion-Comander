"""Actual launch withdrawal and unique Recents selection, no device actions."""
from pathlib import Path
import os
import shutil
import subprocess

ROOT=Path(__file__).resolve().parents[1]
SRC=ROOT/"android/app/src/main/java/com/asterion/control"

def test_pending_launch_withdrawal_and_original_recents_identity(tmp_path):
    jdk=os.environ.get("CONTROL_JDK")
    java=str(Path(jdk)/"bin/java") if jdk else shutil.which("java")
    javac=str(Path(jdk)/"bin/javac") if jdk else shutil.which("javac")
    if not java or not javac:
        import pytest
        pytest.skip("JDK required")
    access=(SRC/"ControlAccessibilityService.java").read_text()
    recents=access[access.index("  private boolean verifiedRecents("):access.index("  JSONObject sendChatMessage(")]
    app=(SRC/"AppCatalog.java").read_text()
    agent=(SRC/"AgentService.java").read_text()
    assert app.index("admission.claim(exact)")<app.index("foreground.startActivity(intent)")
    assert "component.equals(observed.getComponent())" in app and "original.equals(installed(context,pkg))" in app
    assert "PartnerRemoteAuthority.capture(context)" in app
    assert "partnerHttp(s,out,auth,method,path,()->AppCatalog.requestLaunch" in agent
    assert access.index("admission.claim(current)")<access.index("boolean clicked=card.performAction")
    source=tmp_path/"CrossAppHost.java"
    source.write_text(r'''
package com.asterion.control;
import java.util.*;
import java.util.concurrent.*;
import java.util.concurrent.atomic.*;
class AccessibilityNodeInfo {
 final String pkg,text;final boolean click;AccessibilityNodeInfo parent;
 final List<AccessibilityNodeInfo> children=new ArrayList<>();
 AccessibilityNodeInfo(String pkg,String text,boolean click){this.pkg=pkg;this.text=text;this.click=click;}
 AccessibilityNodeInfo add(AccessibilityNodeInfo child){children.add(child);child.parent=this;return this;}
 CharSequence getPackageName(){return pkg;}CharSequence getText(){return text;}CharSequence getContentDescription(){return null;}
 int getChildCount(){return children.size();}AccessibilityNodeInfo getChild(int i){return children.get(i);}
 boolean isVisibleToUser(){return true;}boolean isEnabled(){return true;}boolean isClickable(){return click;}
 AccessibilityNodeInfo getParent(){return parent;}
}
public class CrossAppHost{
''' + recents + r'''
 static void require(boolean valid){if(!valid)throw new AssertionError();}
 static AccessibilityNodeInfo recents(String pkg){return new AccessibilityNodeInfo(pkg,"Close all",false);}
 static AccessibilityNodeInfo card(String pkg){return new AccessibilityNodeInfo(pkg,"",true).add(new AccessibilityNodeInfo(pkg,"ChatGPT",false));}
 public static void main(String[] args)throws Exception{
    AppLaunchAdmission queued=new AppLaunchAdmission();
    CountDownLatch checking=new CountDownLatch(1),release=new CountDownLatch(1);
    AtomicBoolean claimed=new AtomicBoolean(true);
    Thread main=new Thread(()->claimed.set(queued.claim(()->{
       checking.countDown();try{release.await();}catch(InterruptedException e){Thread.currentThread().interrupt();}return true;
    })));
    main.start();require(checking.await(1,TimeUnit.SECONDS));
    require(!queued.withdraw());release.countDown();main.join(2000);
    require(!main.isAlive()&&!claimed.get()&&!queued.attempted());
    AppLaunchAdmission alreadyAdmitted=new AppLaunchAdmission();
    require(alreadyAdmitted.claim(()->true)&&alreadyAdmitted.withdraw());
    require(!alreadyAdmitted.claim(()->true)); // delayed Recents click withdrawn
    AppLaunchAdmission revoked=new AppLaunchAdmission();
    require(!revoked.claim(()->false)&&!revoked.claim(()->true));
    AppLaunchAdmission completed=new AppLaunchAdmission();
    require(completed.claim(()->true));completed.finish();require(!completed.claim(()->true));
    CrossAppHost host=new CrossAppHost();
    String launcher="com.sec.android.app.launcher";
    AccessibilityNodeInfo original=card(launcher),root=recents(launcher).add(original);
    require(host.verifiedRecents(root)&&host.findChatRecentCard(root)==original);
    // Duplicate labels on the same accessible card are not distinct tasks.
    original.add(new AccessibilityNodeInfo(launcher,"ChatGPT",false));
    require(host.findChatRecentCard(root)==original);
    root.add(card(launcher));require(host.findChatRecentCard(root)==null);
    require(!host.verifiedRecents(recents("com.example.impostor").add(card("com.example.impostor"))));
    AccessibilityNodeInfo truncated=recents(launcher).add(card(launcher));
    for(int i=0;i<405;i++)truncated.add(new AccessibilityNodeInfo(launcher,"other",false));
    require(host.findChatRecentCard(truncated)==null);
    System.out.println("Pending/blocked guard withdrawal, admitted uncertainty, delayed step fence, unique actual Recents root and duplicate/truncated rejection passed");
 }
}
''',encoding="utf-8")
    subprocess.run([javac,"-d",str(tmp_path),str(SRC/"AppLaunchAdmission.java"),str(source)],check=True,timeout=30)
    subprocess.run([java,"-cp",str(tmp_path),"com.asterion.control.CrossAppHost"],check=True,timeout=15)
