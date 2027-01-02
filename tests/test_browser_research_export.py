"""Portable exact Browser Research evidence, independently reopen the ZIP."""
from pathlib import Path
import csv
import hashlib
import io
import shutil
import subprocess
import tempfile
import unittest
import zipfile

ROOT=Path(__file__).resolve().parents[1]
SRC=ROOT/"android/app/src/main/java/com/asterion/control"

class ResearchExportTest(unittest.TestCase):
    def test_exact_selected_originals_and_manifest(self):
        compiler,runtime=shutil.which("javac"),shutil.which("java")
        if not compiler or not runtime:
            self.skipTest("JDK required")
        with tempfile.TemporaryDirectory() as work:
            folder=Path(work)
            harness=folder/"ExportProof.java"
            harness.write_text(r"""package com.asterion.control;
import java.io.*;
import java.util.*;
import java.nio.charset.StandardCharsets;
import java.nio.file.*;
class ExportProof{
    static void require(boolean condition){if(!condition)throw new AssertionError();}
    public static void main(String[] args)throws Exception{
        Path out=Path.of(args[0]);
        String first=BrowserResearchText.capture("https://example.test/one?q=do-not-export#fragment","Déjà vu 🌿","Original one. 🐈",1);
        String second=BrowserResearchText.capture("https://example.test/two?secret=hidden","A second title","A".repeat(BrowserResearchText.LIMIT),50000,2);
        String third=BrowserResearchText.capture("https://example.test/three","Not selected","Unselected private record.",3);
        Map<String,String> originals=new HashMap<>(Map.of("first",first,"second",second,"third",third));
        boolean[] current={true};int[] calls={0};
        BrowserResearchExport.Sources sources=new BrowserResearchExport.Sources(){
            public String read(BrowserResearchExport.Ref ref){calls[0]++;return originals.get(ref.id());}
            public boolean current(BrowserResearchExport.Ref ref){return current[0];}
        };
        var a=new BrowserResearchExport.Ref("first",BrowserResearchText.sha(first),"malicious/../name");
        var b=new BrowserResearchExport.Ref("second",BrowserResearchText.sha(second),"not original title");
        try(OutputStream stream=Files.newOutputStream(out.resolve("bundle.zip"))){BrowserResearchExport.writeBundle(stream,List.of(a,b),sources,()->false);}
        require(calls[0]==2);
        Files.writeString(out.resolve("original1.txt"),first,StandardCharsets.UTF_8);
        Files.writeString(out.resolve("original2.txt"),second,StandardCharsets.UTF_8);
        current[0]=false;
        try{BrowserResearchExport.writeBundle(new ByteArrayOutputStream(),List.of(a),sources,()->false);throw new AssertionError("Stale original accepted");}catch(SecurityException expected){}
        current[0]=true;originals.put("first",third);
        try{BrowserResearchExport.writeBundle(new ByteArrayOutputStream(),List.of(a),sources,()->false);throw new AssertionError("Changed original accepted");}catch(SecurityException expected){}
        originals.put("first",first);
        try{BrowserResearchExport.writeBundle(new ByteArrayOutputStream(),List.of(a,a),sources,()->false);throw new AssertionError("Duplicate selected original accepted");}catch(SecurityException expected){}
        try{BrowserResearchExport.writeBundle(new ByteArrayOutputStream(),List.of(a),sources,()->true);throw new AssertionError("Cancellation ignored");}catch(java.util.concurrent.CancellationException expected){}
        System.out.println("Selected portable originals and cancellation checked");
    }
}
""",encoding="utf-8")
            subprocess.run([compiler,"-d",work,str(SRC/"BrowserResearchText.java"),str(SRC/"BrowserResearchExport.java"),str(harness)],check=True,timeout=30)
            subprocess.run([runtime,"-cp",work,"com.asterion.control.ExportProof",work],check=True,timeout=20)
            with zipfile.ZipFile(folder/"bundle.zip") as bundle:
                self.assertEqual(set(bundle.namelist()),{"captures/source-0001.txt","captures/source-0002.txt","manifest.tsv","README.txt"})
                rows=list(csv.DictReader(io.StringIO(bundle.read("manifest.tsv").decode()),delimiter="\t"))
                self.assertEqual(len(rows),2)
                for i,row in enumerate(rows,1):
                    original=bundle.read(row["entry"])
                    self.assertEqual(original,(folder/f"original{i}.txt").read_bytes())
                    self.assertEqual(row["record_sha256"],hashlib.sha256(original).hexdigest())
                    self.assertEqual(int(row["utf8_bytes"]),len(original))
                    self.assertEqual(row["visible_text_sha256"],hashlib.sha256(original.split(b"\n\n",1)[1]).hexdigest())
                    self.assertNotIn("?",row["recorded_url_query_fragment_removed"])
                self.assertEqual(rows[0]["title"],"Déjà vu 🌿")
                self.assertEqual(rows[1]["title"],"A second title")
                self.assertIn("retained 32000 of 50000",rows[1]["extraction_scope"])
                self.assertIn("not verified independent truth",bundle.read("README.txt").decode())

    def test_existing_owner_review_and_saf_readback_are_used(self):
        source=(SRC/"BrowserResearchActivity.java").read_text()
        export=source[source.index("private void chooseCaptureExport()"):source.index("private boolean searchCurrent(")]
        self.assertIn("Review portable source evidence",export)
        self.assertIn("Intent.ACTION_CREATE_DOCUMENT",export)
        self.assertIn("Intent.EXTRA_LOCAL_ONLY,true",export)
        self.assertIn("projectSourceRevisionCurrent",export)
        self.assertIn("BrowserDownloadContract.verifyCopy",export)
        self.assertIn("BrowserResearchExport.discard(stage)",export)
        self.assertNotIn("ACTION_SEND",export)
        self.assertNotIn("AppBridge",export)

if __name__=="__main__":unittest.main()
