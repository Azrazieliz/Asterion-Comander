"""Browser file input: actual consent/selection lifecycle, separate Android doubles."""
from pathlib import Path
import tempfile,shutil,subprocess,unittest

SRC=Path(__file__).resolve().parents[1]/"android/app/src/main/java/com/asterion/control"

class BrowserFileUploadTest(unittest.TestCase):
    def test_accept_types_and_extension_alternatives(self):
        java,javac=shutil.which("java"),shutil.which("javac")
        if not java or not javac:self.skipTest("JDK required")
        with tempfile.TemporaryDirectory() as work:
            runner=Path(work)/"AcceptProof.java"
            runner.write_text('''
package com.asterion.control;
import java.util.*;import java.util.function.Function;
class AcceptProof{
 static void check(boolean b){if(!b)throw new AssertionError();}
 static Function<String,String> types=x->Map.of("jpg","image/jpeg","png","image/png","pdf","application/pdf").get(x);
 public static void main(String[] args){
  var rules=BrowserUploadAccept.parse(new String[]{"image/*, .PDF","application/zip"});
  check(rules.accepts("image/jpeg",null,types));
  check(rules.accepts("application/octet-stream","notes.PDF",types));
  check(rules.accepts("application/zip","archive.zip",types));
  check(!rules.accepts("text/plain","notes.txt",types));
  check(rules.picker(types).baseType().equals("*/*"));
  check(new HashSet<>(rules.picker(types).extraTypes()).equals(Set.of("image/*","application/pdf","application/zip")));
  var custom=BrowserUploadAccept.parse(new String[]{".my_format,.tar.gz"});
  check(custom.picker(types).baseType().equals("*/*")&&custom.picker(types).extraTypes().isEmpty());
  check(custom.accepts(null,"data.my_format",types)&&custom.accepts(null,"data.tar.gz",types));
  check(!custom.accepts("application/pdf","data.pdf",types));
  var inferred=BrowserUploadAccept.parse(new String[]{"image/png"});
  check(inferred.accepts("application/octet-stream","frame.PNG",types)&&!inferred.accepts("text/plain","frame.PNG",types));
  check(!inferred.accepts(null,null,types));
  check(BrowserUploadAccept.parse(new String[]{"bad",""}).unrestricted());
  check(BrowserUploadAccept.parse(new String[]{"*/*","image/png"}).unrestricted());
 }
}
''')
            subprocess.run([javac,"-d",work,runner,SRC/"BrowserUploadAccept.java"],check=True,timeout=30)
            subprocess.run([java,"-cp",work,"com.asterion.control.AcceptProof"],check=True,timeout=15)

    def test_actual_review_and_stale_result_binding(self):
        java,javac=shutil.which("java"),shutil.which("javac")
        if not java or not javac:self.skipTest("JDK required")
        source=(SRC/"BrowserActivity.java").read_text()
        actual=source[source.index("    private static final class FileUploadRequest {"):source.index("    private boolean selectedDownloadStillCurrent(")]
        fixture=r'''
package com.asterion.control;
import java.util.*;
import android.webkit.ValueCallback;
import android.webkit.WebChromeClient;
class BrowserActivity {
 static final int RESULT_OK=-1,FILE_UPLOAD_FIRST_CODE=0x5000,FILE_UPLOAD_LAST_CODE=0x7fff;
 static int nextFileUploadCode=FILE_UPLOAD_FIRST_CODE;
 static boolean normalWebsiteDataClearing;
 static BrowserActivity activeBrowser;
 static class Viewport {}
 final Viewport viewport=new Viewport();
 static class WebView {Object parent;Object getParent(){return parent;}}
 static class BrowserTab {long navigationEpoch;String privateProfile;WebView web=new WebView();}
 BrowserTab tab=new BrowserTab();List<BrowserTab> tabs=new ArrayList<>(List.of(tab));
 FileUploadRequest pendingFileUpload,filePickerInFlight;
 boolean browserResumed=true,focused=true;
 String document="https://example.test/submit";String last="";
 boolean isFinishing(){return false;}boolean isDestroyed(){return false;}
 boolean hasWindowFocus(){return focused;}BrowserTab current(){return tab;}
 String currentCommittedPageLink(){return document;}
 void notice(String x){last=x;}
 static class Uri {
  String value;Uri(String v){value=v;}static Uri parse(String v){return new Uri(v);}
  String getScheme(){return "https";}String getHost(){return "example.test";}int getPort(){return -1;}
 }
 static class Intent {Uri[] selected;Intent(Uri[] s){selected=s;}}
 static class BrowserFileUpload {
  static boolean accepted=true;
  static Intent picker(BrowserUploadAccept accept,boolean multiple){return new Intent(null);}
  static Uri[] selection(Intent result,boolean multiple){return result==null?null:result.selected;}
  static boolean readableAndAccepted(BrowserActivity c,Uri[] result,BrowserUploadAccept accept){return accepted;}
 }
 static class Executor {void execute(Runnable r){r.run();}}
 Executor filePickerMetadataIo=new Executor();
 int launched;
 void startActivityForResult(Intent i,int code){launched=code;}
 void runOnUiThread(Runnable r){r.run();}
 static class AlertDialog{
  interface Click{void click(Object d,int w);}interface Close{void close(Object d);}
  static AlertDialog shown;
  Click yes,no;Close cancellation,dismissal;boolean visible;
  void setOnDismissListener(Close c){dismissal=c;}
  void show(){visible=true;shown=this;}
  boolean isShowing(){return visible;}
  void dismiss(){visible=false;if(dismissal!=null)dismissal.close(this);}
  static class Builder{
   AlertDialog d=new AlertDialog();Builder(BrowserActivity a){}
   Builder setTitle(String x){return this;}Builder setMessage(String x){return this;}
   Builder setPositiveButton(String label,Click c){d.yes=c;return this;}
   Builder setNegativeButton(String label,Click c){d.no=c;return this;}
   Builder setOnCancelListener(Close c){d.cancellation=c;return this;}
   AlertDialog create(){return d;}
  }
 }
 static class Counter implements ValueCallback<Uri[]> {
  int calls;Uri[] result;public void onReceiveValue(Uri[] v){calls++;result=v;}
 }
''' + actual + r'''
 static void check(boolean b){if(!b)throw new AssertionError();}
 Counter open(){
  Counter c=new Counter();
  check(reviewFileUpload(tab,tab.web,c,new WebChromeClient.FileChooserParams()));
  return c;
 }
 int choose(){var d=AlertDialog.shown;d.yes.click(d,0);d.dismiss();return launched;}
 public static void main(String[] args){
  BrowserActivity a=new BrowserActivity();activeBrowser=a;a.tab.web.parent=a.viewport;
  Counter rejected=a.open();check(rejected.calls==0);AlertDialog.shown.no.click(null,0);check(rejected.calls==1&&rejected.result==null);
  Counter old=a.open();int oldCode=a.choose();check(old.calls==0);
  a.cancelFileUploadFor(a.tab);check(old.calls==1&&old.result==null);
  Counter blocked=a.open();check(blocked.calls==1&&blocked.result==null);
  a.receiveFileUploadResult(oldCode,RESULT_OK,new Intent(new Uri[]{new Uri("old")}));
  check(old.calls==1);
  Counter current=a.open();int code=a.choose();check(code!=oldCode);
  a.receiveFileUploadResult(oldCode,RESULT_OK,new Intent(new Uri[]{new Uri("stale")}));
  check(current.calls==0&&a.filePickerInFlight!=null);
  a.browserResumed=false;a.focused=false;
  Uri[] chosen=new Uri[]{new Uri("chosen")};
  a.receiveFileUploadResult(code,RESULT_OK,new Intent(chosen));check(current.calls==0);
  a.browserResumed=true;a.deliverFileUploadIfReady();check(current.calls==0);
  a.focused=true;a.deliverFileUploadIfReady();check(current.calls==1&&current.result==chosen);
  a.deliverFileUploadIfReady();check(current.calls==1);
  Counter changed=a.open();int changedCode=a.choose();a.tab.navigationEpoch++;
  a.receiveFileUploadResult(changedCode,RESULT_OK,new Intent(chosen));check(changed.calls==1&&changed.result==null);
  Counter invalid=a.open();int invalidCode=a.choose();BrowserFileUpload.accepted=false;
  a.receiveFileUploadResult(invalidCode,RESULT_OK,new Intent(chosen));check(invalid.calls==1&&invalid.result==null);
  normalWebsiteDataClearing=true;Counter clearing=a.open();check(clearing.calls==1&&clearing.result==null);
 }
}
'''
        doubles={
            "android/webkit/ValueCallback.java":"package android.webkit;public interface ValueCallback<T>{void onReceiveValue(T v);}",
            "android/webkit/WebChromeClient.java":'''package android.webkit;public class WebChromeClient{
                public static class FileChooserParams{
                    public static final int MODE_OPEN=0,MODE_OPEN_MULTIPLE=1;
                    public int getMode(){return MODE_OPEN;}public String[] getAcceptTypes(){return new String[0];}
                    public boolean isCaptureEnabled(){return false;}
                }}''',
            "android/util/Log.java":"package android.util;public class Log{public static void w(String a,String b){}}",
        }
        with tempfile.TemporaryDirectory() as work:
            root=Path(work);files=[]
            for name,data in doubles.items():
                target=root/name;target.parent.mkdir(parents=True,exist_ok=True);target.write_text(data);files.append(target)
            runner=root/"BrowserActivity.java";runner.write_text(fixture)
            subprocess.run([javac,"-d",work,runner,*files,SRC/"BrowserUploadAccept.java"],check=True,timeout=30)
            subprocess.run([java,"-cp",work,"com.asterion.control.BrowserActivity"],check=True,timeout=15)

    def test_saf_read_only_content_and_single_callback_production(self):
        api=(SRC/"BrowserFileUpload.java").read_text()
        s=(SRC/"BrowserActivity.java").read_text()
        self.assertIn("Intent.ACTION_OPEN_DOCUMENT",api)
        self.assertIn("Intent.CATEGORY_OPENABLE",api)
        self.assertIn("Intent.FLAG_GRANT_READ_URI_PERMISSION",api)
        self.assertIn("checkUriPermission(uri",api)
        self.assertNotIn("takePersistableUriPermission",api)
        self.assertNotIn("FLAG_GRANT_WRITE_URI_PERMISSION",api)
        self.assertNotIn("openInputStream",api)
        self.assertIn('!"content".equals(uri.getScheme())',api)
        self.assertIn("view.setWebChromeClient",s)
        self.assertIn("return reviewFileUpload(tab,web,callback,parameters)",s)
        self.assertIn("request.document.equals(currentCommittedPageLink())",s)
        self.assertIn("request.tab.navigationEpoch==request.epoch",s)
        self.assertIn("request.requestCode!=requestCode",s)
        self.assertIn("!browserResumed||activeBrowser!=this||!hasWindowFocus()",s)
        self.assertIn("cancelFileUploadFor(removed);",s)

if __name__=="__main__":unittest.main()
