"""Actual local file-type interpretation; deliberately not malware detection."""
from pathlib import Path
import tempfile,subprocess,unittest
ROOT=Path(__file__).resolve().parents[1]
SRC=ROOT/"android/app/src/main/java/com/asterion/control"
JAVA=r'''
package com.asterion.control;
import static com.asterion.control.BrowserDownloadRisk.*;
import java.nio.charset.StandardCharsets;
class DownloadRiskProof{
    static void check(boolean yes){if(!yes)throw new AssertionError();}
    public static void main(String[] args){
        check(!offered("photos.apk","image/jpeg").isEmpty());
        check(!offered("file.bin","application/x-executable; charset=binary").isEmpty());
        check(offered("holiday.png","image/png").isEmpty());
        byte[] pe=new byte[128];pe[0]=77;pe[1]=90;pe[60]=80;pe[80]=80;pe[81]=69;
        check(kind(pe)==Kind.PE&&active(kind(pe)));
        check(observed("invoice.pdf","application/pdf",kind(pe)).contains("not apparent"));
        check(kind(new byte[]{127,69,76,70})==Kind.ELF);
        check(kind(new byte[]{-49,-6,-19,-2})==Kind.MACH);
        check(kind("#!/bin/sh\n".getBytes(StandardCharsets.UTF_8))==Kind.SCRIPT);
        check(kind("<!doctype html><html>".getBytes(StandardCharsets.UTF_8))==Kind.HTML);
        check(kind("<?xml version='1.0'?><svg xmlns='x'>".getBytes(StandardCharsets.UTF_8))==Kind.SVG);
        check(kind(new byte[]{80,75,3,4})==Kind.ZIP);
        check(observed("photo.png","image/png",Kind.ZIP).contains("does not match"));
        check(observed("photo.jpg","image/jpeg",Kind.JPEG).isEmpty());
        check(observed("unknown","application/octet-stream",Kind.OTHER).isEmpty());
        System.out.println("14 local file type observations passed");
    }
}
'''
class DownloadRiskTest(unittest.TestCase):
    def test_native_risk_observations(self):
        with tempfile.TemporaryDirectory() as d:
            h=Path(d)/"DownloadRiskProof.java";h.write_text(JAVA)
            subprocess.run(["javac","-d",d,str(h),str(SRC/"BrowserDownloadRisk.java")],check=True)
            subprocess.run(["java","-cp",d,"com.asterion.control.DownloadRiskProof"],check=True)
    def test_production_review_checks_actual_file_before_handoff(self):
        browser=(SRC/"BrowserActivity.java").read_text()
        review=(SRC/"BrowserSavedFileReview.java").read_text()
        self.assertIn("BrowserDownloadRisk.offered(filename,mime)",browser)
        self.assertIn("BrowserDownloadRisk.observed(filename,result.identity().mime(),result.kind())",browser)
        self.assertIn("prefix=in.readNBytes(4096)",review)
        self.assertIn("if(!BrowserDownloadRisk.active(kind)",review)
        self.assertIn("if(headerKind(file,cancelled)!=reviewed.kind())",review)
        self.assertIn("no malware scan was performed",browser)
if __name__=="__main__":unittest.main()
