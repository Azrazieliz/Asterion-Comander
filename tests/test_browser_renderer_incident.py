"""Actual renderer provenance and recovery classification; no device crash or browsing."""
from pathlib import Path
import tempfile,subprocess,unittest
SRC=Path(__file__).resolve().parents[1]/"android/app/src/main/java/com/asterion/control"
JAVA="""
package com.asterion.control;
class RendererIncidentProof{
 static void check(boolean yes){if(!yes)throw new AssertionError();}
 public static void main(String[] args){
  check(BrowserRendererEvidence.exitReason(true).equals("renderer_reported_crash"));
  check(BrowserRendererEvidence.exitReason(false).equals("renderer_terminated"));
  check(BrowserRendererEvidence.exitReason(null).equals("renderer_exit_unspecified"));
  check(BrowserRendererEvidence.restorePending(true,3,3,true,false));
  check(!BrowserRendererEvidence.restorePending(true,3,2,true,false));
  check(!BrowserRendererEvidence.restorePending(false,3,3,true,false));
  check(!BrowserRendererEvidence.restorePending(true,3,3,"true",false));
  check(BrowserRendererEvidence.restorePending(true,3,3,1,true));
  check(!BrowserRendererEvidence.restorePending(true,3,3,true,true));
  check(!BrowserRendererEvidence.restorePending(true,3,3,null,true));
  String saved="https://example.test/reader?q=one#chapter",other="https://example.test/reader?q=two#chapter";
  check(BrowserRendererEvidence.completedReason(true,saved,saved).equals("saved_location_reopened"));
  check(BrowserRendererEvidence.completedReason(true,saved,other).equals("different_location_completed"));
  check(BrowserRendererEvidence.completedReason(false,saved,saved).isEmpty());
  check(BrowserRendererEvidence.completedReason(true,saved,"about:blank").isEmpty());
  check(BrowserRendererEvidence.detail("browser_renderer_view_failure","webview_renderer","renderer_terminated","failed").contains("does not establish a low-memory cause"));
  check(BrowserRendererEvidence.detail("browser_renderer_recovery","webview_renderer","saved_location_reopened","completed").contains("not restored"));
  System.out.println("16 renderer callback and exact recovery evidence paths passed");
 }
}
"""
class RendererIncidentTest(unittest.TestCase):
 def test_production_classifier(self):
  with tempfile.TemporaryDirectory() as work:
   h=Path(work)/"RendererIncidentProof.java";h.write_text(JAVA)
   subprocess.run(["javac","-d",work,str(h),*map(str,[SRC/(n+".java") for n in ("BrowserRendererEvidence","BrowserNavigationPolicy","TorAddressPolicy","TorRoutePolicy")])],check=True)
   subprocess.run(["java","-cp",work,"com.asterion.control.RendererIncidentProof"],check=True)
 def test_ordinary_only_and_actual_page_finish(self):
  browser=(SRC/"BrowserActivity.java").read_text()
  death=browser[browser.index("private boolean retireFailedRenderer("):browser.index("private View createRendererRecovery(")]
  self.assertIn("detail.didCrash()",death)
  self.assertIn('if(tab.privateProfile==null)ControlEventJournal.write(this,"browser_renderer_view_failure"',death)
  self.assertIn("replacement.rendererIncidentPending=true",death)
  self.assertNotIn("loadUrl(",death)
  completed=browser[browser.index("private void rememberCommittedPage("):browser.index("private void updateExistingVisitTitle(")]
  self.assertIn("tab.privateProfile!=null||!tab.visitPending||tab.failure!=null",completed)
  self.assertIn("BrowserNavigationPolicy.sameDocument(tab.committedUrl,tab.web.getUrl())",completed)
  self.assertIn("tab.rendererIncidentPending&&tab.manualCheckpoint",completed)
  self.assertIn('ControlEventJournal.write(this,"browser_renderer_recovery"',completed)
  self.assertIn("tab.manualCheckpoint&&tab.rendererIncidentPending",browser)
  self.assertIn('ControlEventJournal.write(this,"browser_renderer_recovery_failure"',browser)
if __name__=="__main__":unittest.main()
