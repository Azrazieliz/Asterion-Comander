"""Actual canonical voice-source lifecycle with mocked owner/grant; focused
source wiring across native foreground and synthesis-only readback. No audio
or recognized speaker-quality claim."""
from pathlib import Path
import os, shutil, subprocess, tempfile, unittest
SRC=Path(__file__).resolve().parents[2]/"android/app/src/main/java/com/asterion/control"

class CanonicalCharacterVoiceContinuity(unittest.TestCase):
    def test_exact_conversation_source_requires_explicit_review_after_revocation(self):
        home=os.environ.get("ASTERION_JAVA_HOME") or os.environ.get("JAVA_HOME")
        javac=str(Path(home)/"bin/javac") if home else shutil.which("javac")
        java=str(Path(home)/"bin/java") if home else shutil.which("java")
        if not javac or not java:self.skipTest("JDK required")
        with tempfile.TemporaryDirectory() as output:
            host=Path(output)/"Host.java"
            host.write_text("""package com.asterion.control;
                import java.util.*;
                final class AssistantConversation {String project="p", id="chat";}
                final class AssistantSession{
                    static final AssistantSession INSTANCE=new AssistantSession();
                    AssistantConversation conversation=new AssistantConversation();
                    List<Runnable> listeners=new ArrayList<>();boolean deleting;
                    boolean deletingConversation(){return deleting;}
                }
                final class ElysiumVoiceCandidate{
                    boolean valid=true,closed;boolean current(){return valid&&!closed;}
                    void close(){closed=true;}
                    static ElysiumVoiceCandidate combine(ElysiumVoiceCandidate a,ElysiumVoiceCandidate b){return new ElysiumVoiceCandidate();}
                }
                public class Host{
                    static void require(boolean value){if(!value)throw new AssertionError();}
                    public static void main(String[] args){
                        var owner=AssistantSession.INSTANCE.conversation;
                        require(NativeConversationVoiceSource.matchesSelection(owner,null));
                        var selected=new ElysiumVoiceCandidate();require(NativeConversationVoiceSource.select(owner,selected,false));
                        require(NativeConversationVoiceSource.current(owner)==selected&&NativeConversationVoiceSource.matchesSelection(owner,selected));
                        require(!NativeConversationVoiceSource.matchesSelection(owner,null));
                        selected.valid=false;
                        require(NativeConversationVoiceSource.current(owner)==null&&selected.closed&&NativeConversationVoiceSource.requiresReview(owner));
                        require(!NativeConversationVoiceSource.matchesSelection(owner,null));
                        require(NativeConversationVoiceSource.clear(owner)&&NativeConversationVoiceSource.matchesSelection(owner,null));
                        var restored=new ElysiumVoiceCandidate();require(NativeConversationVoiceSource.select(owner,restored,false));
                        owner.project="other";require(NativeConversationVoiceSource.current(owner)==null&&restored.closed&&!NativeConversationVoiceSource.matchesSelection(owner,restored));
                        var replacement=new ElysiumVoiceCandidate();require(NativeConversationVoiceSource.select(owner,replacement,false));
                        AssistantSession.INSTANCE.conversation=new AssistantConversation();
                        require(NativeConversationVoiceSource.current(owner)==null&&replacement.closed);
                    }
                }""")
            subprocess.run([javac,"-d",output,str(host),str(SRC/"NativeConversationVoiceSource.java")],check=True,timeout=30)
            subprocess.run([java,"-cp",output,"com.asterion.control.Host"],check=True,timeout=30)
    def test_remembered_character_source_used_by_actual_native_paths(self):
        overlay=(SRC/"ElysiumOverlayService.java").read_text()
        self.assertIn("reviewedReadbackCharacter()",overlay)
        self.assertIn("service.floating.reviewPresentation()",overlay)
        self.assertIn("shown.current().getAsBoolean()",overlay)
        panel=(SRC/"NativeVoiceTurnPanel.java").read_text()
        self.assertIn("ElysiumCharacterVoiceReference.reopen(owner,displayed,retired)",panel)
        self.assertIn("NativeConversationVoiceSource.select(canonicalOwner,exact,false)",panel)
        self.assertIn("NativeConversationVoiceSource.matchesSelection(canonicalOwner,activeSynthesis)",panel)
        self.assertIn("!activeSynthesisCurrent()",panel)
        self.assertIn("ownerVisible()&&activeSynthesisCurrent()&&microphone.canBegin()",panel)
        self.assertIn("NativeConversationVoiceSource.requiresReview(canonicalOwner)",panel)
        voice=(SRC/"NativeVoiceControl.java").read_text()
        section=voice[voice.index("static NativeVoiceRuntime readback(Context"):voice.index("    /** Call on permission result")]
        self.assertIn("if(selected!=null)engine.withExplicitSynthesisCandidate(selected)",section)
        self.assertIn("epoch->{},",section)
        chat=(SRC/"AssistantActivity.java").read_text()
        self.assertIn("NativeVoiceControl.readback(this,readingPin,approvedSource",chat)
        self.assertIn('created.selectVoice(approvedSource==null?"asterion.experimental.formant":approvedSource.voice(),true)',chat)
        self.assertIn("!NativeConversationVoiceSource.matchesSelection(owner,approvedSource)",chat)
        self.assertIn("nativeReadbackSourceCheck=new Runnable()",chat)
if __name__=="__main__":unittest.main()
