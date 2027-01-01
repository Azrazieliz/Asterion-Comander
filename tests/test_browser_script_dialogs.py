"""Run actual browser script-dialog ownership and anti-spam behavior offline."""
from pathlib import Path
import tempfile,shutil,subprocess,unittest

SRC=Path(__file__).resolve().parents[1]/"android/app/src/main/java/com/asterion/control"

class BrowserScriptDialogTest(unittest.TestCase):
    def test_actual_dialog_admission_mute_restore_and_stale_results(self):
        java,javac=shutil.which("java"),shutil.which("javac")
        if not java or not javac:self.skipTest("JDK required")
        s=(SRC/"BrowserActivity.java").read_text()
        actual=s[s.index("    private static final class ScriptDialogRequest {"):s.index("    private static final class FileUploadRequest {")]
        fixture=r'''
package com.asterion.control;
import java.util.*;
import java.util.concurrent.atomic.*;
class BrowserActivity {
 static BrowserActivity activeBrowser;static boolean normalWebsiteDataClearing;
 static class WebView {Object parent;String url;Object getParent(){return parent;}String getUrl(){return url;}}
 static class BrowserTab {
  WebView web=new WebView();String privateProfile,pageUrl="https://example.test/form";long navigationEpoch;
  BrowserScriptDialogGate scriptDialogs=new BrowserScriptDialogGate();AtomicInteger scriptDialogBlocks=new AtomicInteger();
 }
 static class BrowserNavigationPolicy {
  static boolean isWeb(String url){return url!=null&&(url.startsWith("https://")||url.startsWith("http://"));}
  static boolean sameDocument(String a,String b){return a!=null&&a.equals(b);}
 }
 static class Uri {
  static Uri parse(String url){return new Uri();}String getScheme(){return "https";}String getHost(){return "example.test";}int getPort(){return -1;}
 }
 static class Protection {
  boolean enabled=true,allowed=false;boolean isEnabled(){return enabled;}boolean isAllowedSite(String u){return allowed;}
 }
 static class View {static final int IMPORTANT_FOR_AUTOFILL_NO=2;}
 static class InputType {static final int TYPE_CLASS_TEXT=1,TYPE_TEXT_FLAG_NO_SUGGESTIONS=2;}
 static class EditText {
  String text;EditText(BrowserActivity owner){}void setSingleLine(boolean b){}void setText(String s){text=s;}
  String getText(){return text;}void setInputType(int n){}void setSaveEnabled(boolean b){}void setImportantForAutofill(int n){}
 }
 static class AlertDialog {
  interface Click{void click(AlertDialog dialog,int which);}interface Close{void close(AlertDialog dialog);}
  static AlertDialog shown;Click positive,negative,neutral;Close cancel,dismiss;boolean visible;
  static class Window{void addFlags(int flags){}}
  Window getWindow(){return new Window();}
  void setOnDismissListener(Close c){dismiss=c;}
  void show(){visible=true;shown=this;}
  boolean isShowing(){return visible;}
  void dismiss(){visible=false;if(dismiss!=null)dismiss.close(this);}
  static class Builder {
   AlertDialog d=new AlertDialog();Builder(BrowserActivity a){}
   Builder setTitle(String s){return this;}Builder setMessage(String s){return this;}
   Builder setPositiveButton(String label,Click c){d.positive=c;return this;}
   Builder setNegativeButton(String label,Click c){d.negative=c;return this;}
   Builder setNeutralButton(String label,Click c){d.neutral=c;return this;}
   Builder setOnCancelListener(Close c){d.cancel=c;return this;}
   Builder setView(EditText t){return this;}
   Builder setSingleChoiceItems(String[] choices,int i,Click c){return this;}
   AlertDialog create(){return d;}void show(){d.show();}
  }
 }
 Object viewport=new Object();BrowserTab tab=new BrowserTab();List<BrowserTab> tabs=new ArrayList<>(List.of(tab));
 ScriptDialogRequest pendingScriptDialog;boolean browserResumed=true,focused=true;
 String document="https://example.test/form";Protection protection=new Protection();int notices;
 BrowserTab current(){return tab;}boolean isFinishing(){return false;}boolean isDestroyed(){return false;}
 boolean hasWindowFocus(){return focused;}String currentCommittedPageLink(){return document;}
 void notice(String x){notices++;}void showProtectionDetails(){}
''' + actual + r'''
 static void check(boolean b){if(!b)throw new AssertionError();}
 android.webkit.JsResult alert(String text){
  var result=new android.webkit.JsResult();check(reviewScriptDialog(tab,tab.web,tab.pageUrl,text,null,result,0));return result;
 }
 void approve(){var d=AlertDialog.shown;d.positive.click(d,0);d.dismiss();}
 public static void main(String[] args){
  BrowserActivity a=new BrowserActivity();activeBrowser=a;a.tab.web.parent=a.viewport;a.tab.web.url=a.document;
  for(int i=0;i<3;i++){var r=a.alert("dialog "+i);check(r.cancels==0);a.approve();check(r.confirms==1);}
  var spam=a.alert("different text");check(spam.cancels==1&&a.noticeCount()==1&&a.pendingScriptDialog==null);
  var more=a.alert("still more");check(more.cancels==1&&a.noticeCount()==1);
  a.tab.scriptDialogs.userInteraction();var once=a.alert("owner interaction");check(once.cancels==0);
  var d=AlertDialog.shown;d.neutral.click(d,0);check(once.cancels==1);
  a.tab.scriptDialogs.userInteraction();check(a.alert("muted still").cancels==1);
  a.tab.scriptDialogs.setMode(BrowserScriptDialogGate.Mode.ALLOW_PAGE);
  for(int i=0;i<5;i++){var r=a.alert("owner allowed chain");a.approve();check(r.confirms==1);}
  a.tab.scriptDialogs.newDocument();var current=a.alert("new document");
  var concurrent=a.alert("concurrent");check(concurrent.cancels==1&&current.cancels==0);
  a.tab.navigationEpoch++;a.approve();check(current.confirms==0&&current.cancels==1);
  a.tab.scriptDialogs.userInteraction();var prompt=new android.webkit.JsPromptResult();
  check(a.reviewScriptDialog(a.tab,a.tab.web,a.document,"input","original",prompt,2));
  a.pendingScriptDialog.prompt.setText("replacement");a.approve();check("replacement".equals(prompt.value)&&prompt.confirms==1);
  a.focused=false;check(a.alert("hidden").cancels==1);a.focused=true;
  a.tab.scriptDialogs.newDocument();a.document=null;
  var provisional=a.alert("page load");check(provisional.cancels==0);a.approve();check(provisional.confirms==1);
 }
 int noticeCount(){return notices;}
}
'''
        doubles={
            "android/webkit/JsResult.java":"package android.webkit;public class JsResult{public int confirms,cancels;public void confirm(){confirms++;}public void cancel(){cancels++;}}",
            "android/webkit/JsPromptResult.java":"package android.webkit;public class JsPromptResult extends JsResult{public String value;public void confirm(String s){value=s;confirm();}}",
            "android/util/Log.java":"package android.util;public class Log{public static void w(String a,String b){}}",
            "android/view/WindowManager.java":"package android.view;public class WindowManager{public static class LayoutParams{public static final int FLAG_SECURE=1;}}",
        }
        with tempfile.TemporaryDirectory() as work:
            root=Path(work);files=[]
            for name,data in doubles.items():
                target=root/name;target.parent.mkdir(parents=True,exist_ok=True);target.write_text(data);files.append(target)
            runner=root/"BrowserActivity.java";runner.write_text(fixture)
            subprocess.run([javac,"-d",work,runner,*files,SRC/"BrowserScriptDialogGate.java"],check=True,timeout=30)
            subprocess.run([java,"-cp",work,"com.asterion.control.BrowserActivity"],check=True,timeout=15)

    def test_native_webview_hooks_and_owner_override(self):
        s=(SRC/"BrowserActivity.java").read_text()
        for callback in ("onJsAlert(","onJsConfirm(","onJsPrompt("):
            self.assertIn(callback,s)
        self.assertIn("event.getActionMasked()==android.view.MotionEvent.ACTION_DOWN",s)
        self.assertIn("tab.scriptDialogs.userInteraction()",s)
        self.assertIn("cancelScriptDialogFor(tab);tab.scriptDialogs.newDocument()",s)
        self.assertIn("tab.scriptDialogBlocks.incrementAndGet()",s)
        self.assertIn('page.row("shield","Page dialogs"',s)
        self.assertIn("request.tab.navigationEpoch==request.epoch",s)
        self.assertIn("request.prompt.setText(\"\")",s)
        self.assertIn("pendingScriptDialog=null;boolean accepted",s)
        self.assertNotIn("onJsBeforeUnload(",s)  # preserve platform unsaved-work warning

if __name__=="__main__":unittest.main()
