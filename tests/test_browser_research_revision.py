"""Exact retained text revision differences, including large/repetitive regions."""
from pathlib import Path
import tempfile
import subprocess
import unittest

ROOT=Path(__file__).resolve().parents[1]
SRC=ROOT/"android/app/src/main/java/com/asterion/control"

class ResearchRevisionTest(unittest.TestCase):
    def test_exact_revision_ranges_reconstruct_later_text(self):
        with tempfile.TemporaryDirectory() as output:
            source=Path(output)/"RevisionProof.java"
            source.write_text(r"""package com.asterion.control;
import java.util.concurrent.CancellationException;
class RevisionProof {
  static int checks;
  static void check(boolean ok){if(!ok)throw new AssertionError(checks);checks++;}
  static BrowserResearchRevision.Capture cap(String id,String body,long stamp)throws Exception{
    String capture=BrowserResearchText.capture("https://example.test/a?query=x","Capture",body,stamp);
    return BrowserResearchRevision.capture(id,BrowserResearchText.sha(capture),capture);
  }
  static void reconstruct(BrowserResearchRevision.Comparison diff){
    var a=diff.earlier();var b=diff.later();
    StringBuilder rebuilt=new StringBuilder();int previous=0,previousAfter=0;
    for(var change:diff.changes()){
      // Exact ranges and unchanged intervals are independently tested,
      // not merely inferred from the producer's change labels.
      int start=change.beforeStart()-a.bodyStart(),end=change.beforeEnd()-a.bodyStart();
      int startAfter=change.afterStart()-b.bodyStart(),endAfter=change.afterEnd()-b.bodyStart();
      check(start>=previous&&startAfter>=previousAfter);
      check(a.text().substring(start,end).equals(change.before()));
      check(b.text().substring(startAfter,endAfter).equals(change.after()));
      check(a.text().substring(previous,start).equals(b.text().substring(previousAfter,startAfter)));
      rebuilt.append(a.text(),previous,start).append(change.after());
      previous=end;previousAfter=endAfter;
    }
    rebuilt.append(a.text().substring(previous));
    check(rebuilt.toString().equals(b.text()));
  }
  public static void main(String[] args)throws Exception{
    var a=cap("a","One old item. Same text 🐈. End.",1);
    var b=cap("b","One new item. Same text 🐈. Extra. End.",2);
    var ordinary=BrowserResearchRevision.compare(a,b,()->false);
    check(ordinary.changes().size()>=2);
    reconstruct(ordinary);
    check(a.provenance().contains(a.digest())&&!a.provenance().contains("query=x"));
    var equal=BrowserResearchRevision.compare(a,cap("c",a.text(),3),()->false);
    check(equal.changes().isEmpty());reconstruct(equal);
    var removed=BrowserResearchRevision.compare(cap("d","A remove B",1),cap("e","A B",2),()->false);
    reconstruct(removed);check(removed.changes().stream().anyMatch(c->c.type().equals("Removed")));
    var unicode=BrowserResearchRevision.compare(cap("f","Déjà vu 🌿",1),cap("g","Déjà vu 🌲",2),()->false);
    reconstruct(unicode);
    var repetitive=BrowserResearchRevision.compare(cap("h","a ".repeat(6000),1),cap("i","b ".repeat(6000),2),()->false);
    check(repetitive.groupedAmbiguity());reconstruct(repetitive);
    var anchored=BrowserResearchRevision.compare(cap("j","old ".repeat(1000)+"ANCHOR "+"gone ".repeat(1000),1),
        cap("k","new ".repeat(1000)+"ANCHOR "+"fresh ".repeat(1000),2),()->false);
    check(anchored.changes().size()>=2);reconstruct(anchored);
    try{BrowserResearchRevision.compare(b,a,()->false);throw new AssertionError("Reversed chronological order accepted");}
    catch(IllegalArgumentException expected){checks++;}
    try{BrowserResearchRevision.compare(a,b,()->true);throw new AssertionError("Cancellation ignored");}
    catch(CancellationException expected){checks++;}
    try{BrowserResearchRevision.capture("z","0".repeat(64),"invalid");throw new AssertionError("Wrong digest");}
    catch(IllegalArgumentException expected){checks++;}
    System.out.println(checks+" revision evidence checks passed");
  }
}""")
            subprocess.run(["javac","-d",output,str(source),
                str(SRC/"BrowserResearchText.java"),str(SRC/"BrowserResearchRevision.java")],check=True)
            subprocess.run(["java","-cp",output,"com.asterion.control.RevisionProof"],check=True)

if __name__=="__main__":
    unittest.main()
