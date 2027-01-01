"""B09 central view must use existing exceptions and exact live grant holders."""
from pathlib import Path
import shutil
import subprocess
import tempfile
import unittest

SRC=Path(__file__).resolve().parents[1]/"android/app/src/main/java/com/asterion/control"

class BrowserPermissionCenter(unittest.TestCase):
    def test_existing_exception_inventory(self):
        javac,java=shutil.which("javac"),shutil.which("java")
        if not javac or not java:self.skipTest("JDK required")
        with tempfile.TemporaryDirectory() as work:
            runner=Path(work)/"PermissionIndexProof.java"
            runner.write_text('''
package com.asterion.control;
import java.util.*;
class PermissionIndexProof {
    public static void main(String[] args){
        Map<String,Object> settings=new HashMap<>();
        settings.put("site_device_block:https://a.example",true);
        settings.put("site_device_block:https://b.example:8443",true);
        settings.put("site_device_block:https://c.example",false);
        settings.put("site_device_block:https://damaged.example","wrong type");
        settings.put("site_device_block:https://bad.example/private_path",true);
        settings.put("site_device_block:http://not-secure.example",true);
        settings.put("site_device_block:https://null.example",null);
        settings.put("tabs","private paths are not permission records");
        var expected=new TreeSet<>(List.of("https://a.example","https://b.example:8443","https://damaged.example"));
        if(!BrowserSitePermissionIndex.blockedOrigins(settings,origin->
                origin.matches("https://[a-z.]+(?::[0-9]+)?")).equals(expected))throw new AssertionError("Wrong block inventory");
        settings.remove("site_device_block:https://b.example:8443");
        expected.remove("https://b.example:8443");
        if(!BrowserSitePermissionIndex.blockedOrigins(settings,origin->
                origin.matches("https://[a-z.]+(?::[0-9]+)?")).equals(expected))throw new AssertionError("Owner reset not reflected");
    }
}
''')
            subprocess.run([javac,"-d",work,runner,SRC/"BrowserSitePermissionIndex.java"],check=True,timeout=30)
            subprocess.run([java,"-cp",work,"com.asterion.control.PermissionIndexProof"],check=True,timeout=15)

    def test_center_uses_existing_policy_and_rechecks_before_retirement(self):
        s=(SRC/"BrowserActivity.java").read_text()
        center=s[s.index("private java.util.SortedSet<String> permissionCenterOrigins("):
                 s.index("private boolean sameSiteReview(")]
        self.assertIn("BrowserSitePermissionIndex.blockedOrigins(browserPrefs.getAll()",center)
        self.assertIn("if(tab.privateProfile!=null)continue;",center)
        self.assertIn("tab.grantedDeviceOrigins.keySet()",center)
        self.assertIn("siteGrantHolders(origin)",center)
        self.assertIn("browserPrefs.edit().remove(\"site_device_block:\"+origin).commit()",center)
        self.assertIn("ControlSecurityPolicy.browserPermissionGranted",center)
        self.assertNotIn(".grant(",center)
        self.assertNotIn("requestPermissions(",center)
        self.assertNotIn(".putBoolean(",center)
        revoke=center[center.index("private void confirmSiteGrantRetirement("):]
        self.assertLess(revoke.index("!reviewed.equals(siteGrantHolders(origin))"),revoke.index(".retireSiteGrantTabs(holder.getValue())"))
        self.assertIn("this::showSitePermissionCenter",center)
        self.assertIn('if(!privateTab)run("shield","All site permissions"',s)
        block=s[s.index("private void confirmSiteDeviceBlock("):s.index("private boolean retireSiteGrantTabs(")]
        self.assertLess(block.index('putBoolean("site_device_block:"+origin,true).commit()'),block.index("retireSiteGrantTabs(holder.getValue())"))
        self.assertIn("!stillReviewed.getAsBoolean()||!reviewed.equals",block)

if __name__=="__main__":unittest.main()
