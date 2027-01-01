"""Focused production inbound admission and exact busy receipt checks."""
from pathlib import Path
import asyncio
import os
import shutil
import subprocess
from types import SimpleNamespace
from fastapi import HTTPException

ROOT=Path(__file__).resolve().parents[1]
DIRECT=(ROOT/"android/app/src/main/java/com/asterion/control/PhoneDirectMcp.java").read_text()


def test_single_admitted_tool_does_not_hold_wire_reader_or_queue_successor(tmp_path):
    jdk=os.environ.get("CONTROL_JDK")
    java=str(Path(jdk)/"bin/java") if jdk else shutil.which("java")
    javac=str(Path(jdk)/"bin/javac") if jdk else shutil.which("javac")
    if not java or not javac:
        import pytest
        pytest.skip("JDK required")
    slot=DIRECT[DIRECT.index("  private static final class InboundCommandSlot"):DIRECT.index("  private static final java.util.concurrent.ScheduledThreadPoolExecutor RESPONSE_DEADLINES")]
    session=DIRECT[DIRECT.index("  private static void session("):]
    assert session.index("reverse.receive(event)")<session.index("INBOUND.submit(")
    assert 'if("ping".equals(rpc.optString("method","")))' in session
    assert "if(!admittedSession(manager,witness))return;" in session
    assert "if(!accepted)replyInbound(manager,witness,out,id,rpc,inboundBusy(rpc));" in session
    assert "private static boolean dialCurrent(" in DIRECT and "requestedOwner==owner&&owner.authenticatedSessionActive(pairing)" in DIRECT
    source=tmp_path/"DirectDuplex.java"
    source.write_text(r'''
import java.util.concurrent.*;
import java.util.concurrent.atomic.*;
class DirectDuplex {
''' + slot + r'''
 static void require(boolean value){if(!value)throw new AssertionError();}
 public static void main(String[] args)throws Exception{
    InboundCommandSlot slot=new InboundCommandSlot();
    CountDownLatch commandStarted=new CountDownLatch(1),reverseReceipt=new CountDownLatch(1),completed=new CountDownLatch(1);
    AtomicInteger admitted=new AtomicInteger();
    require(slot.submit(()->{admitted.incrementAndGet();commandStarted.countDown();
      try{if(!reverseReceipt.await(3,TimeUnit.SECONDS))throw new AssertionError("Reader could not deliver reverse receipt");}
      catch(InterruptedException e){throw new AssertionError(e);}finally{completed.countDown();}}));
    require(commandStarted.await(1,TimeUnit.SECONDS));
    // Same exact process may accept a successor socket while the original
    // RPC's outcome is uncertain; no delayed successor tool is queued.
    require(!slot.submit(()->{admitted.addAndGet(100);}));
    reverseReceipt.countDown();
    require(completed.await(1,TimeUnit.SECONDS));
    CountDownLatch fresh=new CountDownLatch(1);
    long deadline=System.nanoTime()+TimeUnit.SECONDS.toNanos(2);
    boolean accepted=false;
    while(System.nanoTime()<deadline&&!accepted){accepted=slot.submit(()->{admitted.incrementAndGet();fresh.countDown();});if(!accepted)Thread.sleep(2);}
    require(accepted&&fresh.await(1,TimeUnit.SECONDS)&&admitted.get()==2);
    System.out.println("One active tool, independent reverse receipt, no queued successor, fresh tool after completion passed");
 }
}
''',encoding="utf-8")
    subprocess.run([javac,"-d",str(tmp_path),str(source)],check=True,timeout=30)
    subprocess.run([java,"-cp",str(tmp_path),"DirectDuplex"],check=True,timeout=15)


def test_native_busy_receipt_is_not_replayed_or_mistaken_for_tool_failure():
    from asterion_remote import native_phone_rpc as rpc
    token="native-duplex-fixture-"+"a"*32
    request=SimpleNamespace(client=SimpleNamespace(host="127.0.0.1"),headers={"authorization":"Bearer "+token})
    called=[]
    busy={"code":-32052,"message":"Native phone command busy before admission","data":{"effect_dispatched":False}}
    original=(rpc.load_registered_phone,rpc.connected,rpc.invoke)
    rpc.load_registered_phone=lambda:{"token":token}
    rpc.connected=lambda:True
    try:
        def run(error):
            async def invoke(query,timeout):called.append(query);return {"error":error}
            rpc.invoke=invoke
            try:asyncio.run(rpc.local_phone_rpc(rpc.LocalPhoneRequest(path="/input",method="POST",payload={"action":"home"}),request))
            except HTTPException as seen:return seen
            raise AssertionError("Refusal incorrectly accepted")
        seen=run(busy)
        assert seen.status_code==503 and seen.detail=={"state":"phone_command_busy","dispatched":True,"effect_dispatched":False}
        for error in ({**busy,"code":-32052.0},{**busy,"data":{"effect_dispatched":0}},{**busy,"data":{"effect_dispatched":True}},{**busy,"message":"Denied"}):
            assert run(error).status_code==424
        assert len(called)==5
    finally:
        rpc.load_registered_phone,rpc.connected,rpc.invoke=original
