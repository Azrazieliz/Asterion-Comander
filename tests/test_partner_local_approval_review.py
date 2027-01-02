"""Exact owner-reviewed provider grants and stale/unavailable pin revocation."""
from pathlib import Path
import tempfile
import subprocess
import unittest

SRC=Path(__file__).resolve().parents[1]/"android/app/src/main/java/com/asterion/control"
class LocalApprovalReview(unittest.TestCase):
    def test_exact_review_and_stale_pin_revocation(self):
        with tempfile.TemporaryDirectory() as output:
            source=Path(output)/"ApprovalProof.java"
            source.write_text(r"""package com.asterion.control;
import static com.asterion.control.PartnerApprovalReview.*;
class ApprovalProof {
  static int checks;
  static void check(boolean yes){if(!yes)throw new AssertionError(checks);checks++;}
  public static void main(String[] args){
    String pkg="com.example.app",signer="a".repeat(64),other="b".repeat(64);
    var initial=new Installed(pkg,pkg+".asterion.bridge","OldProvider",signer,4,50);
    var empty=new Retained(pkg,"","legacy");
    var reviewed=new Review(initial,empty);
    check(canAuthorize(reviewed,reviewed));
    check(!canAuthorize(reviewed,new Review(new Installed(pkg,initial.authority(),initial.component(),other,4,50),empty)));
    check(!canAuthorize(reviewed,new Review(new Installed(pkg,initial.authority(),initial.component(),signer,5,50),empty)));
    check(!canAuthorize(reviewed,new Review(new Installed(pkg,initial.authority(),initial.component(),signer,4,51),empty)));
    check(!canAuthorize(reviewed,new Review(new Installed(pkg,initial.authority(),"NewProvider",signer,4,50),empty)));
    check(!canAuthorize(reviewed,new Review(new Installed(pkg,"different",initial.component(),signer,4,50),empty)));
    check(!canAuthorize(reviewed,new Review(initial,new Retained(pkg,"","replaced"))));
    check(!canAuthorize(reviewed,new Review(initial,new Retained(pkg,other,"legacy"))));
    var approved=new Retained(pkg,signer,"epoch1");
    var already=new Review(initial,approved);
    check(already.approved()&&!canAuthorize(already,already));
    var mismatched=new Review(initial,new Retained(pkg,other,"epoch2"));
    check(!mismatched.approved()&&canAuthorize(mismatched,mismatched));
    check(canRevoke(approved,approved)); // no installed identity necessary
    check(!new Review(null,approved).approved());
    check(!canRevoke(approved,new Retained(pkg,signer,"epoch3")));
    check(!canRevoke(approved,new Retained(pkg,other,"epoch1")));
    check(!canRevoke(approved,new Retained("com.example.other",signer,"epoch1")));
    check(!canRevoke(empty,empty));
    check(validPin(signer+"+"+other)&&!validPin("unknown"));
    System.out.println(checks+" exact review identity and revocation checks passed");
  }
}""")
            subprocess.run(["javac","-d",output,str(source),str(SRC/"PartnerApprovalReview.java")],check=True)
            subprocess.run(["java","-cp",output,"com.asterion.control.ApprovalProof"],check=True)

    def test_production_exact_local_confirmation_and_unavailable_revocation(self):
        bridge=(SRC/"AppBridge.java").read_text()
        approve=bridge[bridge.index("static JSONObject approveLocally("):bridge.index("static JSONObject revokeLocally(")]
        revoke=bridge[bridge.index("static JSONObject revokeLocally("):bridge.index("static JSONObject invokePinned(")]
        self.assertIn("PartnerApprovalReview.canAuthorize(reviewed,actual)",approve)
        self.assertIn("writeReviewedApproval(ctx,reviewed.retained(),reviewed.installed().signer())",approve)
        self.assertIn("PartnerApprovalReview.canRevoke(reviewed,retainedApprovalReview(ctx,pkg))",revoke)
        self.assertNotIn("provider(ctx,pkg)",revoke)
        self.assertNotIn("installedApprovalReview(ctx,pkg)",revoke)
        self.assertIn('if("com.asterion.nexus".equals(pkg))ControlNexusRoutePublisher.changed()',revoke)
        self.assertIn("MainActivity.foregroundActivity()!=ctx",bridge)
        self.assertNotIn("approveLocally(Context ctx,String pkg",bridge)
        ui=(SRC/"MainActivity.java").read_text()
        self.assertIn("AppBridge.reviewLocalApproval(this,pkg)",ui)
        self.assertIn("AppBridge.approveLocally(this,review)",ui)
        self.assertIn("AppBridge.revokeLocally(this,retained)",ui)
        self.assertIn("Retained approvals",ui)
        self.assertIn("Installed provider unavailable",ui)

if __name__=="__main__":unittest.main()
