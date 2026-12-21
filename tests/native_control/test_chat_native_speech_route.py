"""Execute the Chat voice entry point with inert dialog and service doubles."""
import os, shutil, subprocess
from pathlib import Path
import pytest
def test_chat_speech_explicit_entry_and_retirement(tmp_path):
    home=os.environ.get("ASTERION_JAVA_HOME",os.environ.get("JAVA_HOME",""))
    java=str(Path(home)/"bin/java") if home else shutil.which("java")
    javac=str(Path(home)/"bin/javac") if home else shutil.which("javac")
    if not java or not javac:pytest.skip("JDK required")
    root=Path(__file__).resolve().parents[2]/"android/app/src/main/java/com/asterion/control"
    src=(root/"AssistantActivity.java").read_text()
    assert 'iconControl("mic","Native conversation",this::openNativeConversation)' in src
    assert "closeNativeConversation();" in src.split("@Override protected void onPause(){",1)[1].split("super.onPause()",1)[0]
    panel=(root/"NativeVoiceTurnPanel.java").read_text()
    grant=panel.split("grant.setOnClickListener(v->{",1)[1].split("});",1)[0]
    assert "binding==null" in grant and grant.index("close();")<grant.index("owner.requestPermissions(")
    assert "start();" not in grant and "beginInput(" not in grant
    handlers=src[src.index("    private void closeNativeConversation(){"):src.index("    @Override protected void onPause(){")]
    host="""class ChatEntry {
        boolean alive=true,idle=true,dictationPermissionPending;int stopped,notices;
        NativeVoiceTurnPanel nativeVoicePanel;
        static class VoiceDialogueService {static Object active;}
        static class NativeVoiceTurnPanel{int closes;NativeVoiceTurnPanel(ChatEntry ignored){}void close(){closes++;}}
        static class Dictation{Object value;Object active(){return value;}}
        Dictation dictationAttempt=new Dictation();boolean idle(){return idle;}
        void stopAnswerSpeech(){stopped++;}void notice(String value){notices++;}
    """+handlers+"""
        static void check(boolean yes){if(!yes)throw new AssertionError();}
        public static void main(String[] args){
          ChatEntry c=new ChatEntry();
          c.alive=false;c.openNativeConversation();c.alive=true;c.idle=false;c.openNativeConversation();
          c.idle=true;c.dictationPermissionPending=true;c.openNativeConversation();c.dictationPermissionPending=false;
          c.dictationAttempt.value=new Object();c.openNativeConversation();c.dictationAttempt.value=null;
          VoiceDialogueService.active=new Object();c.openNativeConversation();VoiceDialogueService.active=null;
          check(c.notices==3&&c.nativeVoicePanel==null&&c.stopped==0);
          c.openNativeConversation();NativeVoiceTurnPanel first=c.nativeVoicePanel;
          check(first!=null&&c.stopped==1);c.openNativeConversation();
          check(first.closes==1&&c.nativeVoicePanel!=null&&c.nativeVoicePanel!=first&&c.stopped==2);
          NativeVoiceTurnPanel second=c.nativeVoicePanel;c.closeNativeConversation();c.closeNativeConversation();
          check(second.closes==1&&c.nativeVoicePanel==null);
        }
    }"""
    f=tmp_path/"ChatEntry.java";f.write_text(host);subprocess.run([javac,"-d",str(tmp_path),str(f)],check=True)
    subprocess.run([java,"-cp",str(tmp_path),"ChatEntry"],check=True)
