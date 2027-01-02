"""Actual voice-panel action visibility transitions with inert host views.
Layout hierarchy/source checks only; Android rendered geometry is unverified."""
from pathlib import Path
import os,shutil,subprocess,tempfile,unittest
SRC=Path(__file__).resolve().parents[2]/'android/app/src/main/java/com/asterion/control'
class VoiceSurface(unittest.TestCase):
    def test_primary_actions_follow_actual_runtime_state(self):
        home=os.environ.get('ASTERION_JAVA_HOME') or os.environ.get('JAVA_HOME')
        javac=str(Path(home)/'bin/javac') if home else shutil.which('javac')
        java=str(Path(home)/'bin/java') if home else shutil.which('java')
        if not javac or not java:self.skipTest('JDK required')
        text=(SRC/'NativeVoiceTurnPanel.java').read_text();fragment=text[text.index('    private void updateActionVisibility()'):text.index('    private void refreshBinding()')]
        with tempfile.TemporaryDirectory() as output:
            host=Path(output)/'Host.java';host.write_text('''package com.asterion.control;
            public class Host {
             static final class android {static final class view{static final class View{static final int VISIBLE=0,GONE=8;}}}
             static final class Control{int visibility;void setVisibility(int value){visibility=value;}}
             final Control start=new Control(),continuousStart=new Control(),finish=new Control(),stop=new Control(),resumeSpeech=new Control();
             static final class NativeVoiceRuntime{enum State{LISTENING,PROCESSING,SPEAKING,STOPPED};record Status(State state){} State state=State.LISTENING;Status status(){return new Status(state);}}
             NativeVoiceRuntime runtime;boolean replayingRemainder;static class Continuity{boolean pending;boolean waiting(){return pending;}} final Continuity continuity=new Continuity();
            '''+fragment+'''
             static void require(boolean v){if(!v)throw new AssertionError();}
             void expect(boolean idle,boolean finishVisible){updateActionVisibility();require((start.visibility==0)==idle&&(continuousStart.visibility==0)==idle&&(stop.visibility==0)!=idle&&(finish.visibility==0)==finishVisible);if(!idle)require(resumeSpeech.visibility==8);}
             public static void main(String[] args){var h=new Host();h.expect(true,false);h.runtime=new NativeVoiceRuntime();h.expect(false,true);h.runtime.state=NativeVoiceRuntime.State.PROCESSING;h.expect(false,false);h.runtime.state=NativeVoiceRuntime.State.SPEAKING;h.expect(false,false);h.runtime.state=NativeVoiceRuntime.State.STOPPED;h.continuity.pending=true;h.expect(false,false);h.continuity.pending=false;h.replayingRemainder=true;h.runtime.state=NativeVoiceRuntime.State.LISTENING;h.expect(false,false);h.runtime=null;h.expect(true,false);}
            }''')
            subprocess.run([javac,'-d',output,str(host)],check=True,timeout=30);subprocess.run([java,'-cp',output,'com.asterion.control.Host'],check=True,timeout=30)
    def test_action_deck_is_outside_settings_scroll_and_existing_authority(self):
        text=(SRC/'NativeVoiceTurnPanel.java').read_text();constructor=text[text.index('        LinearLayout content='):text.index('    private Button conversationButton(')]
        self.assertIn('content.addView(actions,new LinearLayout.LayoutParams(-1,-2))',constructor)
        self.assertIn('content.addView(scroll,new LinearLayout.LayoutParams(-1,0,1))',constructor)
        self.assertIn('scroll.addView(detail)',constructor)
        for control in ['review','resumeSpeech','continuousStart','start','finish','stop','grant']:
            self.assertIn('addAction(actions,'+control+')',constructor)
        for control in ['settingsToggle','voiceSource','wakeButton']:
            self.assertIn('addAction('+('detail' if control=='settingsToggle' else 'settingsPanel')+','+control+')',constructor)
        self.assertIn('continuousStart.setOnClickListener(v->start(null,true))',constructor);self.assertIn('start.setOnClickListener(v->start(null))',constructor)
        self.assertIn('stop.setOnClickListener(v->stopRequested())',constructor);self.assertIn('resumeSpeech.setOnClickListener(v->replayInterruptedAnswer())',constructor)
        self.assertIn('setSettingsExpanded(false)',constructor);self.assertIn('if(recover&&!recoverySettingsNeeded)setSettingsExpanded(true)',text)
        self.assertIn('button.setMinHeight(DesignSystem.dp(owner,48))',text)
        self.assertIn('}finally{updateActionVisibility();}',text)
        self.assertIn('roomSourceCurrent(NativeConversationVoiceSource.current(canonicalOwner))',text)
        self.assertIn('microphone.begin(capture,runtime,epoch,binding,this::voiceAllowed',text)
if __name__=='__main__':unittest.main()
