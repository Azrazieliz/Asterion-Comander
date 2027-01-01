"""Owner-selected inline image and link targets reuse the Browser download path."""
from pathlib import Path
import shutil
import subprocess
import tempfile
import unittest

SRC = Path(__file__).resolve().parents[1] / "android/app/src/main/java/com/asterion/control"

class SelectedDownloadTests(unittest.TestCase):
    def test_native_target_resolution(self):
        javac, java = shutil.which("javac"), shutil.which("java")
        if not javac or not java:
            self.skipTest("JDK required")
        with tempfile.TemporaryDirectory() as td:
            fixture = Path(td)/"SelectedDownloadProof.java"
            fixture.write_text('''
package com.asterion.control;
import java.util.*;
class SelectedDownloadProof {
    static final String LINK="https://files.example.test/archive.zip?token=short-lived";
    static final String IMG="https://cdn.example.test/photo.png";
    static void same(Object actual,Object expected){
        if(!Objects.equals(actual,expected))throw new AssertionError(actual+" != "+expected);
    }
    public static void main(String[] args){
        var link=new BrowserPageDownloadTarget.Item(LINK,false);
        var image=new BrowserPageDownloadTarget.Item(IMG,true);
        same(BrowserPageDownloadTarget.direct(LINK,false),List.of(link));
        same(BrowserPageDownloadTarget.direct(IMG,true),List.of(image));
        same(BrowserPageDownloadTarget.linkedImage(IMG,LINK,IMG),List.of(image,link));
        same(BrowserPageDownloadTarget.linkedImage(LINK,LINK,IMG),List.of(image,link));
        same(BrowserPageDownloadTarget.linkedImage(IMG,IMG,IMG),List.of(image));
        same(BrowserPageDownloadTarget.linkedImage("https://elsewhere.test/",LINK,IMG),List.of());
        same(BrowserPageDownloadTarget.linkedImage(IMG,"javascript:alert(1)",IMG),List.of(image));
        same(BrowserPageDownloadTarget.linkedImage(LINK,LINK,"data:image/png;base64,abc"),List.of(link));
        for(String invalid:List.of("file:///private.txt","content://provider/secret","blob:https://example.test/123",
                "https://user:pass@example.test/file","http://example.onion/file","javascript:alert(1)","https://bad\\\\host/file"))
            same(BrowserPageDownloadTarget.direct(invalid,false),List.of());
    }
}
''', encoding="utf-8")
            subprocess.run([javac,"-d",td,fixture,*[SRC/name for name in
                ("BrowserPageDownloadTarget.java","BrowserNavigationPolicy.java","TorRoutePolicy.java","TorAddressPolicy.java")]],check=True,timeout=30)
            subprocess.run([java,"-cp",td,"com.asterion.control.SelectedDownloadProof"],check=True,timeout=15)

    def test_production_download_selection_keeps_native_review_and_profile(self):
        source=(SRC/"BrowserActivity.java").read_text(encoding="utf-8")
        self.assertIn("view.setOnLongClickListener(ignored->offerSelectedPageDownload(tab))",source)
        self.assertIn("view.setDownloadListener(",source)
        review=source[source.index("private boolean selectedDownloadStillCurrent("):source.index("private static String browserDownloadName(")]
        self.assertIn("tab.navigationEpoch==epoch&&tab.downloadSelection==selection",review)
        self.assertIn("document.equals(currentCommittedPageLink())",review)
        self.assertIn("tab.web.requestFocusNodeHref(response.obtainMessage())",review)
        self.assertIn('pressed,node.getString("url"),node.getString("src")',review)
        self.assertIn("confirmDownload(item.url()",review)
        self.assertIn("tab.privateProfile!=null",review)
        self.assertNotIn(".enqueue(",review)
        self.assertNotIn("evaluateJavascript(",review)

if __name__=="__main__":
    unittest.main()
