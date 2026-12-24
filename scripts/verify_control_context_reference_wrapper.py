#!/usr/bin/env python3
"""Compile the production native-reference chat adapter with a minimal local
conversation-history record stub. Run against exact original held dialogue
reference examples, not a simulated native kernel."""
import argparse,pathlib,tempfile,subprocess
def main():
 p=argparse.ArgumentParser();p.add_argument('held',type=pathlib.Path);p.add_argument('--library',type=pathlib.Path,required=True);p.add_argument('--javac',required=True);p.add_argument('--java',required=True);p.add_argument('--json-jar',required=True);a=p.parse_args()
 root=pathlib.Path(__file__).resolve().parents[1]
 production=root/'android/app/src/main/java/com/asterion/control';fixture=root/'tests/native_control/context_reference_wrapper'
 with tempfile.TemporaryDirectory(prefix='actual-context-reference-wrapper-')as tmp:
  subprocess.run([a.javac,'-cp',a.json_jar,'-d',tmp,str(production/'NativeControlKernel.java'),str(production/'ControlConversationAntecedents.java'),str(fixture/'AssistantConversation.java'),str(fixture/'ControlConversationAntecedentsJniTest.java')],check=True)
  subprocess.run([a.java,'--enable-native-access=ALL-UNNAMED','-Djava.library.path='+str(a.library.resolve().parent),'-cp',tmp+':'+a.json_jar,'com.asterion.control.ControlConversationAntecedentsJniTest',str(a.held)],check=True)
if __name__=='__main__':main()
