"""Drive normal Chat startup and composer admission, without Android or fake answers."""
from pathlib import Path
import shutil
import subprocess

import pytest

JAVA = Path(__file__).resolve().parents[2] / "android/app/src/main/java/com/asterion/control"
ACTIVITY = (JAVA / "AssistantActivity.java").read_text()


def section(start, end):
    return ACTIVITY[ACTIVITY.index(start):ACTIVITY.index(end, ACTIVITY.index(start))]


def test_normal_chat_lifecycle_uses_background_bootstrap_and_real_jni():
    adapter = section("private final AssistantChatStartup<", "private void bindChatStartup()")
    assert 'CHAT_STARTUP_IO,audioUi::post' in adapter
    assert 'ControlCognitionRuntime.get(getApplicationContext())' in adapter
    assert 'NativeControlKernel.call(' in adapter and '"foundation.inspect"' in adapter
    assert 'report.opt("schema")' in adapter
    assert 'chatStartup.start();' in section("protected void onStart()", "private final java.util.Set<String> watchingPartners")
    assert 'chatStartup.stop();' in section("protected void onStop()", "private void restoreSavedConversation")
    assert 'chatStartup.stop();' in section("protected void onDestroy()", "private void submit()")
    assert 'if(chatStartup.ready())session.recoverNativeWork(this);' in section(
        "private void showConversation(", "private void syncComposer(")
    assert 'if(chatStartup.ready())session.recoverNativeWork(this);' in section(
        "private void bindChatStartup()", "private void openNativeWork()")
    retry = section("private void openNativeWork()", "private void showChatWorkspace()")
    assert 'AssistantChatStartup.State.STORAGE_UNAVAILABLE' in retry
    assert 'AssistantChatStartup.State.NATIVE_UNAVAILABLE' in retry
    assert 'chatStartup.start();' in retry and 'startActivity(' not in retry
    assert 'startup.notice' in section("private void render()", "boolean atBottom=")


def test_edit_and_retry_preserve_original_and_use_ordinary_composer_admission():
    edit = section("private void edit(int index)", "private void retry()")
    retry = section("private void retry()", "private void history()")
    for route, prompt in ((edit, "value"), (retry, "prompt")):
        assert route.count("readyForConversationTurn()") == 2
        assert route.index("preserveBeforeSwitch()") < route.index("original.fork()")
        assert route.index("revised.replaceDraft(" + prompt + ")") < route.index("showConversation(revised)")
        assert "showConversation(revised);submit();" in route
        assert "session.send(" not in route


HARNESS = """
package com.asterion.control;
import java.util.ArrayDeque;
import java.util.concurrent.Executor;
class ChatFirstUseProof {
    static int checks;
    static void check(boolean value){checks++;if(!value)throw new AssertionError("case "+checks);}
    static class Queue implements Executor{
        final ArrayDeque<Runnable> jobs=new ArrayDeque<>();
        public void execute(Runnable job){jobs.add(job);}
        void run(){jobs.remove().run();}
    }
    static class Host implements AssistantChatStartup.Host<String>{
        int opens,probes,attaches,detaches;
        boolean opened=true,linked=true;
        boolean missingSymbol;
        Runnable duringOpen=()->{},duringAttach=()->{};
        public String open(){opens++;duringOpen.run();if(!opened)throw new IllegalStateException();return "runtime";}
        public boolean nativeLoaded(){probes++;if(missingSymbol)throw new UnsatisfiedLinkError();return linked;}
        public void attach(String runtime){attaches++;duringAttach.run();}
        public void detach(String runtime){detaches++;}
    }
    Queue io=new Queue(),ui=new Queue();Host host=new Host();
    int changes;
    AssistantChatStartup<String> chatStartup=new AssistantChatStartup<>(io,ui,host,()->changes++);
    static final class AssistantConversation{
        boolean running;
        boolean running(){return running;}
    }
    final AssistantConversation composerOwner=new AssistantConversation();
    final class Session{
        int sent;boolean busy,importing;
        AssistantConversation conversation=composerOwner;
        boolean busy(){return busy;}
        boolean importingModel(){return importing;}
        boolean sendDraft(Object target,AssistantConversation owner,String draft){sent++;return true;}
    }
    Session session=new Session();
    static final class Text{
        String value="Keep my exact draft";
        boolean enabled;String description;
        void setEnabled(boolean v){enabled=v;}
        void setAlpha(float v){}
        void setContentDescription(String d){description=d;}
        String getText(){return value;}
        void setText(String s){value=s;}
    }
    Text composer=new Text(),send=new Text();
    static final class Attachment{boolean pending(){return false;}}
    static final class Dictation{String active(){return null;}}
    Attachment textAttachment=new Attachment();Dictation dictationAttempt=new Dictation();
    void notice(String notice){}
    boolean idle(){return !session.busy();}
""" + section("    private void refreshSendAction()", "    private void updateStatus(") + section(
    "    private void submit()", "    private void render()") + """
    void cannotSend(){
        refreshSendAction();submit();
        check(!send.enabled&&session.sent==0&&composer.value.equals("Keep my exact draft"));
    }
    void testFirstUse(){
        cannotSend();
        chatStartup.start();chatStartup.start();
        check(changes==1&&host.opens==0&&io.jobs.size()==1);
        cannotSend();io.run();cannotSend();
        check(host.opens==1&&host.probes==1&&host.attaches==1&&ui.jobs.size()==1);
        ui.run();
        refreshSendAction();check(send.enabled);
        submit();check(session.sent==1&&composer.value.isEmpty());
        chatStartup.stop();chatStartup.stop();
        check(!chatStartup.ready()&&!chatStartup.attached()&&io.jobs.size()==1);
        io.run();check(host.detaches==1);
    }
    void testFailure(){
        host.opened=false;chatStartup.start();io.run();ui.run();
        check(chatStartup.state()==AssistantChatStartup.State.STORAGE_UNAVAILABLE&&host.attaches==0);
        cannotSend();
        host.opened=true;
        chatStartup.start();io.run();ui.run();
        check(chatStartup.ready()&&host.opens==2);
    }
    void testNativeFailure(boolean throwsLinkage){
        host.linked=false;host.missingSymbol=throwsLinkage;
        chatStartup.start();io.run();ui.run();
        check(chatStartup.state()==AssistantChatStartup.State.NATIVE_UNAVAILABLE&&host.attaches==0);
        cannotSend();
        session.conversation.running=true;
        refreshSendAction();check(send.enabled&&send.description.equals("Stop response"));
        session.conversation.running=false;
        host.linked=true;host.missingSymbol=false;
        chatStartup.start();io.run();ui.run();
        check(chatStartup.ready()&&host.opens==2&&host.attaches==1);
        refreshSendAction();check(send.enabled);
        submit();check(session.sent==1&&composer.value.isEmpty());
    }
    void testStopWhileOpening(){
        host.duringOpen=chatStartup::stop;
        chatStartup.start();io.run();
        check(host.attaches==0&&host.detaches==0&&ui.jobs.isEmpty());
    }
    void testStopAfterAttaching(){
        host.duringAttach=chatStartup::stop;
        chatStartup.start();io.run();
        check(host.attaches==1&&host.detaches==1&&ui.jobs.isEmpty()&&!chatStartup.attached());
        cannotSend();
    }
    void testOutOfOrderCallbacks(){
        chatStartup.start();io.run();chatStartup.stop();
        chatStartup.start();io.run();
        check(ui.jobs.size()==2&&host.attaches==2);
        ui.run();
        check(!chatStartup.ready()&&!chatStartup.attached()&&io.jobs.size()==1);
        io.run();check(host.detaches==1);
        ui.run();check(chatStartup.ready()&&chatStartup.attached());
        chatStartup.stop();io.run();check(host.detaches==2);
    }
    public static void main(String[] args){
        new ChatFirstUseProof().testFirstUse();
        new ChatFirstUseProof().testFailure();
        new ChatFirstUseProof().testNativeFailure(false);
        new ChatFirstUseProof().testNativeFailure(true);
        new ChatFirstUseProof().testStopWhileOpening();
        new ChatFirstUseProof().testStopAfterAttaching();
        new ChatFirstUseProof().testOutOfOrderCallbacks();
        System.out.println("Chat first-use readiness: "+checks+" assertions");
    }
}
"""


def test_cold_open_failure_and_stale_activity_never_send_or_consume_the_draft(tmp_path):
    javac, java = shutil.which("javac"), shutil.which("java")
    if not javac or not java:
        pytest.skip("JDK required")
    fixture = tmp_path / "ChatFirstUseProof.java"
    fixture.write_text(HARNESS)
    subprocess.run([javac, "-d", str(tmp_path), str(JAVA / "AssistantChatStartup.java"),
                    str(fixture)], check=True)
    subprocess.run([java, "-cp", str(tmp_path), "com.asterion.control.ChatFirstUseProof"], check=True)
