"""Exercise the actual service startup/recovery methods with blocked private
store and runtime fixtures; no Android device, installer or external action."""
from pathlib import Path
import asyncio
import os
import shutil
import subprocess
from types import SimpleNamespace
import pytest
from fastapi import HTTPException

ROOT=Path(__file__).resolve().parents[1]/"android/app/src/main/java/com/asterion/control"

def section(text,start,end):
    at=text.index(start);return text[at:text.index(end,at)]

def test_cold_transport_precedes_durable_work_and_stale_owner_cannot_reactivate(tmp_path):
    jdk=os.environ.get("CONTROL_JDK")
    java=str(Path(jdk)/"bin/java") if jdk else shutil.which("java")
    javac=str(Path(jdk)/"bin/javac") if jdk else shutil.which("javac")
    if not java or not javac:pytest.skip("JDK required")
    agent=(ROOT/"AgentService.java").read_text();runtime=(ROOT/"ControlCognitionRuntime.java").read_text();mcp=(ROOT/"AndroidMcp.java").read_text()
    stores=section(agent,"  // A restored journal","  private final java.util.concurrent.ScheduledExecutorService observer")
    startup=section(agent,"  @Override public synchronized int onStartCommand(","  /** Recover from a transient socket failure").replace("@Override ","")
    availability=section(runtime,"    static void serviceAvailability(","    private void availabilityChanged()")
    assert 'ensureListener();PhoneDirectMcp.start(this);' in startup
    assert startup.index('token(this)')<startup.index('ensureListener();PhoneDirectMcp.start(this);')<startup.index('scheduleDurableRecovery(0)')
    assert 'new TransferStore' not in startup and 'ControlCognitionRuntime.serviceAvailability' not in startup
    assert 'json(out,503,error("Phone service recovering authorized durable state"))' in agent
    assert 'ContinuationLedger ledger=ContinuationLedger.get(owner);' not in mcp
    assert 'catch(AgentService.SubsystemRecoveringException recovering)' in mcp and '"code",-32051' in mcp
    harness=tmp_path/"AgentColdHost.java"
    harness.write_text(r'''
import java.util.concurrent.*;
import java.util.concurrent.atomic.*;
class Context{}
class JSONObject extends java.util.HashMap<String,Object>{public JSONObject put(String k,Object v){super.put(k,v);return this;}}
class SharedPreferences{volatile boolean enabled;boolean getBoolean(String k,boolean fallback){return enabled;} Editor edit(){return new Editor();}class Editor{boolean value;Editor putBoolean(String k,boolean v){value=v;return this;}boolean commit(){enabled=value;return true;}}}
class Intent{String action;Intent(String a){action=a;}String getAction(){return action;}}
class ServiceInfo{static final int FOREGROUND_SERVICE_TYPE_CONNECTED_DEVICE=1;}
class PhoneDirectMcp{static int started;static void start(AgentColdHost owner){if(!owner.ownsAuthorizedService())throw new AssertionError();started++;}static void stop(AgentColdHost owner){}}
class PhoneDisplayRelay{static int started;PhoneDisplayRelay(AgentColdHost owner){}void start(){started++;}void close(){}}
class ControlEventJournal{static void write(Object c,String a,String b,String d,String e,long n){}}
class TransferStore{static int opened;static final CountDownLatch entering=new CountDownLatch(1),release=new CountDownLatch(1);TransferStore(Context c){opened++;entering.countDown();try{if(!release.await(5,TimeUnit.SECONDS))throw new AssertionError();}catch(InterruptedException e){throw new RuntimeException(e);}}}
class ContinuationLedger{static final ContinuationLedger shared=new ContinuationLedger();static ContinuationLedger get(Context c){return shared;}void recover(){}}
class ContinuationCycle{static final ContinuationCycle shared=new ContinuationCycle();static ContinuationCycle get(Context c){return shared;}void recover(){}}
class ControlCognitionRuntime{
 static volatile ControlCognitionRuntime instance;
 boolean serviceAvailable;int changed;
 static final CountDownLatch entering=new CountDownLatch(1),release=new CountDownLatch(1);
 static synchronized ControlCognitionRuntime get(Context c){if(instance==null){entering.countDown();try{if(!release.await(5,TimeUnit.SECONDS))throw new AssertionError();}catch(InterruptedException e){throw new RuntimeException(e);}instance=new ControlCognitionRuntime();}return instance;}
''' + availability + r'''
 void availabilityChanged(){changed++;}
}
class AgentColdHost extends Context{
 static final int MODE_PRIVATE=0,START_NOT_STICKY=2,START_STICKY=1;
 static final String PREF_REMOTE_ENABLED="remote_enabled";
 static volatile AgentColdHost listenerOwner;static volatile boolean running,listenerReady;
 static final SharedPreferences prefs=new SharedPreferences();
 volatile boolean alive;Thread acceptThread;PhoneDisplayRelay displayRelay;
 SharedPreferences getSharedPreferences(String name,int mode){return prefs;}
 Context getApplicationContext(){return this;}
 void token(AgentColdHost owner){if(!prefs.enabled)throw new AssertionError();}
 Object notification(){return null;}void startForeground(int id,Object n,int type){}void stopSelf(int id){}
 void initializeTransportInfrastructure(){transportInfrastructureStarted=true;}
 void closeRemoteSockets(){alive=false;if(acceptThread!=null)acceptThread.interrupt();}
 void serve(){listenerReady=true;while(alive){try{Thread.sleep(25);}catch(InterruptedException e){break;}}}
''' + stores + startup + r'''
 static void require(boolean value){if(!value)throw new AssertionError();}
 static void waitFor(java.util.function.BooleanSupplier check)throws Exception{long end=System.nanoTime()+TimeUnit.SECONDS.toNanos(3);while(!check.getAsBoolean()&&System.nanoTime()<end)Thread.sleep(5);require(check.getAsBoolean());}
 public static void main(String[] args)throws Exception{
  AgentColdHost first=new AgentColdHost();require(first.onStartCommand(new Intent("START"),0,1)==START_NOT_STICKY);require(PhoneDirectMcp.started==0);
  prefs.enabled=true;require(first.onStartCommand(new Intent("START"),0,2)==START_STICKY);
  require(TransferStore.entering.await(3,TimeUnit.SECONDS));waitFor(()->listenerReady);
  require(PhoneDirectMcp.started==1&&PhoneDisplayRelay.started==1&&running);
  require(Boolean.TRUE.equals(first.recoveryStatus().get("lan_listener_ready"))&&!Boolean.TRUE.equals(first.recoveryStatus().get("transfer_journal_loaded")));
  try{first.transferStore();throw new AssertionError();}catch(SubsystemRecoveringException expected){}
  try{first.continuationStore();throw new AssertionError();}catch(SubsystemRecoveringException expected){}
  TransferStore.release.countDown();require(ControlCognitionRuntime.entering.await(3,TimeUnit.SECONDS));
  require(first.transferStore()!=null&&first.continuationStore()!=null&&!first.runtimeRegistered);
  require(first.onStartCommand(new Intent("STOP"),0,3)==START_NOT_STICKY);
  ControlCognitionRuntime.release.countDown();waitFor(()->!first.recoveryScheduled.get());
  require(!first.runtimeRegistered&&!ControlCognitionRuntime.instance.serviceAvailable&&ControlCognitionRuntime.instance.changed==0);
  try{first.transferStore();throw new AssertionError();}catch(SecurityException expected){}
  first.durableRecovery.shutdownNow();
  AgentColdHost second=new AgentColdHost();prefs.enabled=true;require(second.onStartCommand(new Intent("START"),0,4)==START_STICKY);
  waitFor(()->second.runtimeRegistered);require(TransferStore.opened==1&&second.transferStore()==first.transfers&&PhoneDirectMcp.started==2);
  require(ControlCognitionRuntime.instance.serviceAvailable&&ControlCognitionRuntime.instance.changed==1);
  require(second.onStartCommand(new Intent("STOP"),0,5)==START_NOT_STICKY);second.durableRecovery.shutdownNow();
  System.out.println("Actual cold-start ordering, recovering-state admission, late-stop fence and single process transfer recovery passed");
 }
}
''',encoding="utf-8")
    log=tmp_path/"android/util/Log.java";log.parent.mkdir(parents=True);log.write_text('package android.util;public class Log{public static void w(String a,String b){}}')
    subprocess.run([javac,"-d",str(tmp_path),str(harness),str(log)],check=True)
    subprocess.run([java,"-cp",str(tmp_path),"AgentColdHost"],check=True,timeout=20)


def test_native_recovering_receipt_is_not_tool_failure_or_replay_authority(monkeypatch):
    from asterion_remote import native_phone_rpc as rpc
    token="paired-fixture-"+"a"*32
    monkeypatch.setattr(rpc,"load_registered_phone",lambda:{"token":token})
    monkeypatch.setattr(rpc,"connected",lambda:True)
    request=SimpleNamespace(client=SimpleNamespace(host="127.0.0.1"),headers={"authorization":"Bearer "+token})
    recovering={"code":-32051,"message":"Phone service recovering authorized durable state","data":{"effect_dispatched":False}}
    calls=[]
    def run(path,method,payload,error):
        async def invoke(query,timeout):calls.append(query);return {"error":error}
        monkeypatch.setattr(rpc,"invoke",invoke)
        with pytest.raises(HTTPException) as seen:asyncio.run(rpc.local_phone_rpc(rpc.LocalPhoneRequest(path=path,method=method,payload=payload),request))
        return seen.value
    observed=run("/transfer/status","POST",{"transfer_id":"a"*32},recovering)
    assert observed.status_code==503 and observed.detail=={"state":"phone_subsystem_recovering","dispatched":True,"effect_dispatched":False}
    for path,method,payload,error in [("/transfer/status","POST",{"transfer_id":"a"*32},{"code":-32000,"message":"policy denied"}),("/transfer/status","POST",{"transfer_id":"a"*32},{**recovering,"data":{"effect_dispatched":True}}),("/transfer/status","POST",{"transfer_id":"a"*32},{**recovering,"data":{"effect_dispatched":0}}),("/health","GET",None,recovering)]:
        assert run(path,method,payload,error).status_code==424
    assert len(calls)==5 # one native invocation per explicit request, never repeated by the adapter
