"""Exact UTF-8 native device phrase boundary and owner foreground replay wiring.
No device, speech fidelity, heard words or acoustic quality established."""
from pathlib import Path
import os,shutil,subprocess,tempfile,unittest
SRC=Path(__file__).resolve().parents[2]/'android/app/src/main/java/com/asterion/control'
class ExactRemainder(unittest.TestCase):
    def test_exact_native_phrase_boundary(self):
        home=os.environ.get('ASTERION_JAVA_HOME') or os.environ.get('JAVA_HOME')
        javac=str(Path(home)/'bin/javac') if home else shutil.which('javac')
        java=str(Path(home)/'bin/java') if home else shutil.which('java')
        if not javac or not java:self.skipTest('JDK required')
        with tempfile.TemporaryDirectory() as output:
            d=Path(output);(d/'JSONObject.java').write_text('''package org.json;import java.util.*;public final class JSONObject {final Map<String,Object> fields=new HashMap<>();public JSONObject put(String k,Object v){fields.put(k,v);return this;}public String getString(String k){return (String)fields.get(k);}public long getLong(String k){return ((Number)fields.get(k)).longValue();}public Object opt(String k){return fields.get(k);}}''')
            (d/'Host.java').write_text('''package com.asterion.control;import java.nio.charset.StandardCharsets;import org.json.JSONObject;
              public class Host {static void require(boolean v){if(!v)throw new AssertionError();}
                static JSONObject witness(String text,String expression,long bytes,long phrases){return new JSONObject().put("actualNativeExpressionReceiptSha256",NativeSpeechResume.sha(expression)).put("actualSpeakableTextSha256",NativeSpeechResume.sha(text)).put("actualRenderedSourceByteBoundary",bytes).put("actualPlaybackFramePosition",42L).put("actualCompletePlannedPhraseFrameCount",phrases).put("heardWordsOrUnderstandingEstablished",false);}
                public static void main(String[] args){String first="Écoute, 明日。",tail=" Then we continue.",text=first+tail,expression="source-bound-expression";int bytes=first.getBytes(StandardCharsets.UTF_8).length;
                  var good=NativeSpeechResume.observed(text,expression,witness(text,expression,bytes,1));require(good!=null&&tail.equals(good.remaining(text))&&good.remaining(text+"!")==null);
                  require(NativeSpeechResume.observed(text,expression,witness(text,expression,1,1))==null); // split UTF-8 codepoint
                  require(NativeSpeechResume.observed(text,"different",witness(text,expression,bytes,1))==null);
                  require(NativeSpeechResume.observed(text,expression,witness(text,expression,bytes,0))==null);
                  require(NativeSpeechResume.observed(text,expression,witness(text,expression,bytes,1).put("heardWordsOrUnderstandingEstablished",true))==null);
                  require(NativeSpeechResume.observed(text,expression,witness(text,expression,bytes,1).put("actualPlaybackFramePosition",0))==null);
                  require(NativeSpeechResume.observed(text,expression,witness(text,expression,bytes,1).put("actualRenderedSourceByteBoundary",1.5))==null);
                  require(NativeSpeechResume.observed(text,expression,witness(text,expression,text.getBytes(StandardCharsets.UTF_8).length,2))==null);
                  var unrendered=NativeSpeechResume.observed(text,expression,witness(text,expression,0,0));require(unrendered!=null&&text.equals(unrendered.remaining(text)));
                }
              }''')
            subprocess.run([javac,'-d',output,str(d/'JSONObject.java'),str(d/'Host.java'),str(SRC/'NativeSpeechResume.java'),str(SRC/'VoiceReplyPolicy.java')],check=True,timeout=30)
            subprocess.run([java,'-cp',output,'com.asterion.control.Host'],check=True,timeout=30)
    def test_production_no_new_input_or_dialogue(self):
        panel=(SRC/'NativeVoiceTurnPanel.java').read_text();runtime=(SRC/'NativeVoiceRuntime.java').read_text()
        stop=panel[panel.index('private void stopRequested()'):panel.index('private boolean ownerVisible()')]
        self.assertIn('runtime.expressionDelivery(epoch)',stop);self.assertIn('canonicalOwner.revision!=canonicalRevisionBeforeTurn+1',stop)
        self.assertIn('NativeConversationVoiceSource.matchesSelection(canonicalOwner,pin.voice())',stop)
        self.assertIn('NativeVoiceControl.readback(owner,null,activeSynthesis,listener)',stop)
        self.assertIn('epoch=next.speak(remaining,pin.language())',stop);self.assertNotIn('beginInput(',stop);self.assertNotIn('microphone.begin(',stop)
        self.assertIn('pin.originalMessageSha256().equals(NativeSpeechResume.sha(pin.message().text))',stop)
        self.assertIn('if(replayingRemainder){\n            if(!interruptedCurrent()||!replayVisible())',panel)
        self.assertIn('closed=true;interruptedAnswer=null;',panel)
        self.assertIn('static String canonicalLanguage(String value)',runtime)
if __name__=='__main__':unittest.main()
