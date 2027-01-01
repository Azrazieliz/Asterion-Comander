"""Exercise the actual reviewed Browser normal-profile deletion path offline."""
from pathlib import Path
import tempfile,shutil,subprocess,unittest

SRC=Path(__file__).resolve().parents[1]/"android/app/src/main/java/com/asterion/control"

class WebsiteDataClearTest(unittest.TestCase):
    def test_owner_review_and_exact_normal_tab_retirement(self):
        java,javac=shutil.which("java"),shutil.which("javac")
        if not java or not javac:self.skipTest("JDK required")
        source=(SRC/"BrowserActivity.java").read_text()
        actual=source[source.index("    private static java.util.Map<BrowserActivity,java.util.List<BrowserTab>> regularWebsiteDataTabs("):
                      source.index("    private boolean sameSiteReview(")]
        fixture=r'''
import java.util.*;
import java.util.concurrent.atomic.*;
class BrowserActivity {
    static boolean normalWebsiteDataClearing;
    static long normalWebsiteDataClearSequence;
    static BrowserActivity activeBrowser;
    static List<BrowserActivity> openBrowsers=new ArrayList<>();
    static class BrowserTab { String privateProfile;BrowserTab(String p){privateProfile=p;} }
    final AtomicBoolean downloadReadbackInFlight=new AtomicBoolean();
    final List<BrowserTab> tabs=new ArrayList<>();
    boolean failRetire,owner=true;
    int retired;
    boolean permissionCenterActive(){return owner;}
    boolean isDestroyed(){return false;}
    String last="";
    void notice(String notice){last=notice;}
    boolean retireSiteGrantTabs(List<BrowserTab> items){
        if(failRetire)return false;
        for(BrowserTab tab:items){
            if(tab.privateProfile!=null||!tabs.remove(tab))throw new AssertionError("Wrong tab retirement");
            retired++;
        }
        return true;
    }
    static class BrowserDownloadReceipts {static final AtomicBoolean ACTIVE=new AtomicBoolean();}
    static class BrowserWebsiteDataClear {
        static boolean supported=true;
        static int starts;static Runnable complete;
        static boolean supported(){return supported;}
        static void clearDefaultProfile(Runnable callback){starts++;complete=callback;}
    }
    static class AlertDialog {
        interface Click {void run(Object dialog,int which);}
        static Builder shown;
        static class Builder {
            Click positive;
            Builder(BrowserActivity owner){}
            Builder setTitle(String value){return this;}
            Builder setMessage(String value){return this;}
            Builder setPositiveButton(String label,Click click){positive=click;return this;}
            Builder setNegativeButton(String label,Click click){return this;}
            void show(){shown=this;}
        }
    }
''' + actual + r'''
    static void require(boolean value){if(!value)throw new AssertionError();}
    public static void main(String[] args){
        BrowserActivity a=new BrowserActivity(),b=new BrowserActivity();
        a.tabs.add(new BrowserTab(null));a.tabs.add(new BrowserTab("private-a"));
        b.tabs.add(new BrowserTab(null));b.tabs.add(new BrowserTab("private-b"));
        openBrowsers.add(a);openBrowsers.add(b);activeBrowser=a;
        BrowserWebsiteDataClear.supported=false;a.confirmClearNormalWebsiteData();
        require(AlertDialog.shown==null&&a.retired==0&&BrowserWebsiteDataClear.starts==0);
        BrowserWebsiteDataClear.supported=true;
        b.downloadReadbackInFlight.set(true);a.confirmClearNormalWebsiteData();
        require(AlertDialog.shown==null&&a.retired==0);
        b.downloadReadbackInFlight.set(false);
        a.confirmClearNormalWebsiteData();require(AlertDialog.shown!=null);
        // A newly opened normal tab changes the exact reviewed set.
        BrowserTab added=new BrowserTab(null);b.tabs.add(added);
        AlertDialog.shown.positive.run(null,0);
        require(a.retired==0&&b.retired==0&&BrowserWebsiteDataClear.starts==0);
        b.tabs.remove(added);
        a.confirmClearNormalWebsiteData();
        a.confirmClearNormalWebsiteData(); // a second review cannot duplicate the clear
        AlertDialog.Builder offer=AlertDialog.shown;
        offer.positive.run(null,0);
        require(a.retired==1&&b.retired==1&&a.tabs.size()==1&&b.tabs.size()==1);
        require(a.tabs.get(0).privateProfile!=null&&b.tabs.get(0).privateProfile!=null);
        require(normalWebsiteDataClearing&&BrowserWebsiteDataClear.starts==1);
        offer.positive.run(null,0);require(BrowserWebsiteDataClear.starts==1);
        BrowserWebsiteDataClear.complete.run();
        require(!normalWebsiteDataClearing&&a.last.startsWith("WebView completed"));
        BrowserTab remaining=new BrowserTab(null);a.tabs.add(remaining);
        a.failRetire=true;a.confirmClearNormalWebsiteData();AlertDialog.shown.positive.run(null,0);
        require(!normalWebsiteDataClearing&&a.tabs.contains(remaining)&&BrowserWebsiteDataClear.starts==1);
    }
}
'''
        with tempfile.TemporaryDirectory() as work:
            runner=Path(work)/"BrowserActivity.java";runner.write_text(fixture)
            subprocess.run([javac,"-d",work,runner],check=True,timeout=30)
            subprocess.run([java,"-cp",work,"BrowserActivity"],check=True,timeout=15)

    def test_default_profile_api_and_pending_navigation_boundary(self):
        s=(SRC/"BrowserActivity.java").read_text()
        api=(SRC/"BrowserWebsiteDataClear.java").read_text()
        self.assertIn("WebViewFeature.DELETE_BROWSING_DATA",api)
        self.assertIn("WebStorageCompat.deleteBrowsingData(WebStorage.getInstance(),complete)",api)
        self.assertNotIn("CookieManager",api)
        self.assertIn("tab.privateProfile==null&&normalWebsiteDataClearing",s)
        self.assertIn("normalWebsiteDataClearing&&target.privateProfile==null",s)
        self.assertIn("normalWebsiteDataClearing&&current().privateProfile==null",s)
        clear=s[s.index("private void confirmClearNormalWebsiteData("):s.index("private boolean sameSiteReview(")]
        self.assertIn("!reviewed.equals(regularWebsiteDataTabs())",clear)
        self.assertLess(clear.index("retireSiteGrantTabs(holder.getValue())"),clear.index("BrowserWebsiteDataClear.clearDefaultProfile("))
        self.assertIn("operation!=normalWebsiteDataClearSequence",clear)
        self.assertNotIn("browserPrefs.edit()",clear)
        self.assertNotIn("ControlPasswordVault",clear)

if __name__=="__main__":unittest.main()
