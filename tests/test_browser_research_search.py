"""Exact captured-body search and stable evidence citation, without Android or live pages."""
from pathlib import Path
import tempfile
import subprocess
import unittest

ROOT=Path(__file__).resolve().parents[1]
SRC=ROOT/"android/app/src/main/java/com/asterion/control"

class ResearchSearchTest(unittest.TestCase):
    def test_exact_capture_and_utf16_evidence(self):
        with tempfile.TemporaryDirectory() as output:
            source=Path(output)/"ResearchProof.java"
            source.write_text(r"""package com.asterion.control;
import java.util.List;
class ResearchProof {
  static int checks;
  static void check(boolean ok){if(!ok)throw new AssertionError(checks);checks++;}
  interface Attempt{void run()throws Exception;}
  static void refused(Attempt a)throws Exception {
    try{a.run();throw new AssertionError("Unexpected success");}catch(IllegalArgumentException expected){checks++;}
  }
  static BrowserResearchSearch.Hit hit(String capture,String id,String term)throws Exception {
    return BrowserResearchSearch.find(id,BrowserResearchText.sha(capture),capture,term);
  }
  public static void main(String[] args)throws Exception {
    String address="https://example.test/Needle?q=other#secret";
    long time=1798848000000L;
    String metadataOnly=BrowserResearchText.capture(address,"NEEDLE","A source about a forest.",time);
    check(hit(metadataOnly,"a","needle")==null);
    String body="🌲"+"x".repeat(119)+" Énergie et ÉNERGIE 🌿"+"q".repeat(125);
    String one=BrowserResearchText.capture(address,"A report",body,time);
    var actual=hit(one,"b","énergie");
    check(actual.count()==2);
    check(one.substring(actual.firstMatch(),actual.matchEnd()).equals("Énergie"));
    check(one.substring(actual.excerptStart(),actual.excerptEnd()).equals(actual.excerpt()));
    check(!Character.isLowSurrogate(actual.excerpt().charAt(0)));
    check(!Character.isHighSurrogate(actual.excerpt().charAt(actual.excerpt().length()-1)));
    check(actual.address().equals("https://example.test/Needle")&&!actual.citation().contains("secret"));
    check(actual.citation().contains(actual.digest())&&actual.citation().contains("Exact record UTF-16"));
    check(actual.stableLabel().equals(actual.digest().substring(0,12)));
    check(hit(one,"b","x{3}")==null); // literal, not regex
    String other=BrowserResearchText.capture("https://else.example/a","Other source","énergie",time+100);
    String newest=BrowserResearchText.capture("https://else.example/a","Later source","énergie",time+200);
    var ranked=BrowserResearchSearch.ranked(List.of(hit(other,"c","énergie"),actual,hit(newest,"d","énergie")));
    check(ranked.get(0).equals(actual)&&ranked.get(1).id().equals("d")&&ranked.get(2).id().equals("c"));
    refused(()->BrowserResearchSearch.find("b","0".repeat(64),one,"énergie"));
    String tampered=one.replace("Énergie","Énergii");
    refused(()->hit(tampered,"b","énergie"));
    refused(()->hit(one,"b","\n"));
    check(hit(one,"b","ÉNERGIE").equals(actual));
    String huge="mot "+ "x".repeat(31996);
    String truncated=BrowserResearchText.capture("https://example.test/docs","Truncated",huge,40000L,time);
    check(hit(truncated,"e","mot").coverage().contains("truncated prefix"));
    System.out.println(checks+" capture-search/citation checks passed");
  }
}""")
            subprocess.run(["javac","-d",output,str(source),
                str(SRC/"BrowserResearchText.java"),str(SRC/"BrowserResearchSearch.java")],check=True)
            subprocess.run(["java","-cp",output,"com.asterion.control.ResearchProof"],check=True)

if __name__=="__main__":
    unittest.main()
