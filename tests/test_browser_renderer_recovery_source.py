"""Source and offline callback contracts for renderer recovery; emulator behavior is separate."""
from pathlib import Path


SOURCE = (Path(__file__).resolve().parents[1] /
          "android/app/src/main/java/com/asterion/control/BrowserActivity.java").read_text()


def section(begin, end):
    return SOURCE.split(begin, 1)[1].split(end, 1)[0]


def test_renderer_death_retires_only_the_callback_view_and_does_not_dispatch():
    gone = section("private boolean retireFailedRenderer(", "private View createRendererRecovery(")
    assert "return retireFailedRenderer(tab,web,detail);" in SOURCE
    assert "if(index<0||web!=tab.web)return true;" in gone
    assert "tab.committedUrl=null;" in gone
    assert "workerShield.detach(web,tab.privateProfile)" in gone
    assert "finally{releasePrivate(tab);}" in gone
    assert "tab.privateProfile==null" in gone
    assert "restoreTab(tab.completedRestoreUrl,true)" in gone
    assert "loadUrl(" not in gone and ".reload(" not in gone and "stopLoading(" not in gone
    assert gone.index("tabs.remove(index)") < gone.index("web.destroy()")
    assert gone.index("web.destroy()") < gone.index("new Handler(Looper.getMainLooper()).post(")


def test_durable_recovery_flag_prevents_implicit_reload_after_recreation():
    restore = section("private BrowserTab restoreTab(", "private void addTab(String url,boolean")
    assert "!rendererRecovery&&!START.equals(url)" in restore
    selection = section("private void showTab(", "private boolean rendererRefreshQueued")
    assert selection.index("if(selected.rendererRecovery)") < selection.index("if(selected.restorePending)")
    recovery = section("private void reopenAfterRendererFailure(", "private void closeTab(")
    assert "current()!=tab||!tab.rendererRecovery" in recovery
    assert "navigateResolved(tab.completedRestoreUrl)" in recovery
    persist = section("private void persistTabs()", "private int normalActiveIndex()")
    assert "tab.manualCheckpoint=rendererRecovery;" in restore
    assert "tab.privateProfile==null" in persist and "recovery.put(tab.manualCheckpoint)" in persist
    assert "recovery.add(tab.manualCheckpoint?1:0)" in SOURCE
    assert '.putString("renderer_recovery",recovery.toString())' in persist
    assert 'getIntegerArrayList("renderer_recovery")' in SOURCE
    assert 'putIntegerArrayList("renderer_recovery",recovery)' in SOURCE


def test_switcher_never_opens_a_replacement_or_revives_a_dismissed_sheet(tmp_path):
    import shutil
    import subprocess
    import pytest

    compiler, runtime = shutil.which("javac"), shutil.which("java")
    if not compiler or not runtime:
        pytest.skip("JDK required")
    switcher = section("private void showTabSwitcher(boolean privateMode)", "private void showSiteInfo()")
    tap = switcher[switcher.index("Runnable open="):switcher.index("preview.setOnClickListener(")]
    grid = switcher[switcher.index("ScrollView scroll="):switcher.index("LinearLayout grid=")]
    close = switcher[switcher.index('TextView close=control("×"'):switcher.index("close.setTextSize(")]
    program = """
import java.util.*;
class CardTap {
    List<Object> tabs=new ArrayList<>();
    boolean visible=true,finishOnClose,finished;
    int opened=-1,refreshes,notices;
    boolean isFinishing(){return finished;}
    boolean isDestroyed(){return false;}
    boolean isShowing(){return visible;}
    void dismiss(){visible=false;}
    void notice(String text){notices++;}
    void showTab(int index){opened=index;}
    void showTabSwitcher(boolean isolated){if(isolated)throw new AssertionError();refreshes++;}
    int nextPosition=-1;
    void showTabSwitcher(boolean mode,int y){showTabSwitcher(mode);nextPosition=y;}
    void closeTab(int index){tabs.remove(index);finished=finishOnClose;}
    record TextView(Runnable tap){}
    TextView control(String name,Runnable tap){return new TextView(tap);}
    static class ScrollView {
        int position,max;
        ScrollView(CardTap owner){}
        int getScrollY(){return position;}
        void scrollTo(int x,int y){position=Math.min(y,max);}
        protected void onLayout(boolean c,int l,int t,int r,int b){max=Math.max(0,800-(b-t));}
    }
    ScrollView list;
    Runnable bindClose(Object item,int returnY){
        CardTap dialog=this;
        boolean privateMode=false;
""" + grid + close + """
        list=scroll;
        return close.tap();
    }
    void checkGrid(){
        Object item=new Object();tabs.add(item);
        Runnable close=bindClose(item,0);
        list.onLayout(true,0,0,360,400);list.scrollTo(0,320);
        close.run();close.run();
        if(visible||!tabs.isEmpty()||refreshes!=1||nextPosition!=320)
            throw new AssertionError("Closing a card lost the grid position or dispatched twice");
        bindClose(new Object(),nextPosition);
        list.onLayout(true,0,0,360,0);
        list.onLayout(true,0,0,360,520);
        if(list.position!=280)throw new AssertionError("Shortened grid did not restore and clamp");
        list.scrollTo(0,60);list.onLayout(true,0,0,360,520);
        if(list.position!=60)throw new AssertionError("Restored twice over a new scroll");
    }
    Runnable bind(Object item){
        CardTap dialog=this;
        boolean privateMode=false;
""" + tap + """
        return open;
    }
    void check(boolean replaced,boolean closed){
        Object item=new Object();tabs.add(item);
        Runnable tap=bind(item);
        if(replaced)tabs.set(0,new Object());
        if(closed)dismiss();
        tap.run();
        if(visible||opened!=(closed||replaced?-1:0)||refreshes!=(replaced&&!closed?1:0)||notices!=refreshes)
            throw new AssertionError("Wrong result after replacement="+replaced+", dismissed="+closed);
    }
    public static void main(String[] args){
        new CardTap().checkGrid();
        CardTap retiring=new CardTap();
        Object last=new Object();retiring.tabs.add(last);retiring.finishOnClose=true;
        retiring.bindClose(last,0).run();
        if(!retiring.finished||retiring.visible||retiring.refreshes!=0)
            throw new AssertionError("Opened a tab grid after Browser finished");
        for(boolean replaced:new boolean[]{true,false})for(boolean closed:new boolean[]{true,false})
            new CardTap().check(replaced,closed);
    }
}
"""
    fixture = tmp_path / "CardTap.java"
    fixture.write_text(program, encoding="utf-8")
    subprocess.run([compiler, "-d", tmp_path, fixture], check=True, timeout=30)
    subprocess.run([runtime, "-cp", tmp_path, "CardTap"], check=True, timeout=15)
    assert 'item.rendererRecovery?"Stopped tab"' in switcher
    assert 'item.rendererRecovery?"View recovery options"' in switcher
    assert '"No saved page"' in switcher
    assert "!item.rendererRecovery" in switcher
    capture = section("private void captureTabPreview(", "private void invalidateHomePreviews()")
    assert capture.index("tab.rendererRecovery") < capture.index("viewport.draw(")


def test_contextual_reload_matches_the_selected_tab_and_never_acts_during_refresh(tmp_path):
    import shutil
    import subprocess
    import pytest

    compiler, runtime = shutil.which("javac"), shutil.which("java")
    if not compiler or not runtime:
        pytest.skip("JDK required")
    toolbar = section("private void refreshToolbar()", "private void openEmbeddedTor(")
    assert "refreshReloadAction(tab);" in toolbar
    assert 'reload=iconButton("reload","Reload current page",this::reloadCurrentPage)' in SOURCE

    def method(start, end):
        pos = SOURCE.index(start)
        return SOURCE[pos:SOURCE.index(end, pos)]

    program = """
class ToolbarRecovery {
    static final String START="about:blank",PAGE="https://reader.example.test/book?page=3";
    static class BrowserNavigationPolicy {
        static class NavigationFailure {String url=PAGE;boolean retryable;}
    }
    class BrowserTab {
        boolean rendererRecovery;
        String pageUrl=PAGE,completedRestoreUrl=START;
        BrowserNavigationPolicy.NavigationFailure failure;
        long navigationEpoch;
        ToolbarRecovery web=ToolbarRecovery.this,failures=ToolbarRecovery.this;
    }
    BrowserTab active;
    ToolbarRecovery reload=this;
    boolean enabled=true;
    float alpha=1;
    String label,action;
    BrowserTab current(){return active;}
    void setContentDescription(String text){label=text;}
    void setEnabled(boolean value){enabled=value;}
    void setAlpha(float value){alpha=value;}
    void prepare(){}
    void leaveAddressEdit(){}
    void focusSearch(){action="focus";}
    void reload(){action="reload";}
    void navigateResolved(String url){action=url;}
""" + method("private void reloadCurrentPage()", "private void traverseHistory(") + method(
        "private void reopenAfterRendererFailure(", "private void closeTab(") + method(
        "private void actOnNavigationFailure()", "private void showNavigationFailure(") + """
    void check(BrowserTab tab,String name,String expected){
        active=tab;action=null;refreshReloadAction(tab);
        if(action!=null||enabled!=(expected!=null)||!name.equals(label)||(enabled?alpha!=1:alpha>=1))
            throw new AssertionError("Wrong button state: "+name);
        if(enabled)reloadCurrentPage();
        if(!java.util.Objects.equals(action,expected))throw new AssertionError("Wrong action: "+name);
    }
    void run(){
        BrowserTab stopped=new BrowserTab(),regular=new BrowserTab(),home=new BrowserTab(),failed=new BrowserTab();
        stopped.rendererRecovery=true;stopped.pageUrl=START;
        check(stopped,"No saved page to reopen",null);
        check(regular,"Reload current page","reload");
        stopped.pageUrl=stopped.completedRestoreUrl=PAGE;
        check(stopped,"Reopen saved page",PAGE);
        home.pageUrl=START;check(home,"Search or enter an address","focus");
        failed.failure=new BrowserNavigationPolicy.NavigationFailure();
        check(failed,"Edit address","focus");
        failed.failure.retryable=true;check(failed,"Retry page",PAGE);
        check(regular,"Reload current page","reload");
    }
    public static void main(String[] args){new ToolbarRecovery().run();}
}
"""
    fixture = tmp_path / "ToolbarRecovery.java"
    fixture.write_text(program, encoding="utf-8")
    subprocess.run([compiler, "-d", tmp_path, fixture], check=True, timeout=30)
    subprocess.run([runtime, "-cp", tmp_path, "ToolbarRecovery"], check=True, timeout=15)


def test_both_regular_session_sources_use_the_typed_recovery_gate_before_restore():
    state = section("ArrayList<String> restoredUrls=", "loadHomeWallpaper();")
    assert 'saved.containsKey("renderer_recovery")' in state
    assert "if(!restoreInitialTab(url,BrowserNavigationPolicy.bundleRecovery(hasRecovery,restoredUrls.size(),recovery,index)))return;" in state
    disk = section("private void restorePersistedTabs()", "private String currentCommittedPageLink()")
    assert 'browserPrefs.contains("renderer_recovery")' in disk
    assert "if(!restoreInitialTab(stored.optString(i,START),BrowserNavigationPolicy.diskRecovery(hasRecovery,stored.length()," in disk
    assert "recovery.length()" in disk and "recovery.opt(i)" in disk
    assert "recovery.optBoolean" not in disk


def test_recovery_stays_with_its_checkpoint_until_the_next_page_completes(tmp_path):
    """Run actual navigation and both saved-state projections without a WebView or device."""
    import shutil
    import subprocess
    import pytest

    compiler, runtime = shutil.which("javac"), shutil.which("java")
    if not compiler or not runtime:
        pytest.skip("JDK required")

    def method(start, end):
        pos = SOURCE.index(start)
        return SOURCE[pos:SOURCE.index(end, pos)]

    disk = section("private void persistTabs(){", "browserPrefs.edit()")
    rotation = section("super.onSaveInstanceState(out);", "out.putStringArrayList(")
    program = """
package com.asterion.control;
import java.util.*;
import java.util.concurrent.atomic.AtomicInteger;
class RecoveryCheckpoint {
    static final String START="about:blank",A="https://reader.example.test/book?page=1",
        B="https://reader.example.test/book?page=2";
    static class JSONArray extends ArrayList<Object> {void put(Object x){add(x);}}
    static class android {
        static class graphics {static class Bitmap {}}
        static class view {static class ViewGroup {
            void removeView(WebView web){}
            void removeAllViews(){}
            void addView(WebView web,Object p){web.parent=this;}
        }}
    }
    static class FrameLayout {record LayoutParams(int width,int height){}}
    static class WebView {
        Object parent;
        String url;
        WebView getSettings(){return this;}
        String getUserAgentString(){return "";}
        Object getParent(){return parent;}
        String getUrl(){return url;}
        void loadUrl(String value){url=value;}
        void stopLoading(){}
        void onResume(){}
    }
    static class BrowserScriptDialogGate {}
""" + method("private static final class BrowserTab {", "\n}") + """
    List<BrowserTab> tabs=new ArrayList<>();
    boolean interruptedRestore,normalWebsiteDataClearing;
    android.view.ViewGroup viewport=new android.view.ViewGroup();
    int active;
    static class SiteRequest {BrowserTab tab;}
    SiteRequest pendingSiteRequest;
    void finishSiteRequest(boolean grant){throw new AssertionError();}
    void cancelFileUploadFor(Object owner){}
    void cancelScriptDialogFor(Object owner){}
    void cancelOfflineCaptureFor(Object owner){}
    void finishSiteRequest(SiteRequest q,boolean grant){throw new AssertionError();}
    void applyViewportMode(BrowserTab tab){}
    void attachAddressToPage(){}
    void leaveAddressEdit(){}
    void refreshToolbar(){}
    void refreshBackAction(BrowserTab tab){throw new AssertionError("A different route was treated as the same address");}
    void showTab(int i){}
    void persistTabs(){}
    void notice(String x){throw new AssertionError(x);}
    List<String> visits=new ArrayList<>();
    String rememberPage(String url,String label){visits.add(url);return "fixture";}
    RecoveryCheckpoint protection=this;
    void applyCosmetic(WebView web,String url){}
    String currentHistoryUrl(WebView web){return web.getUrl();}
    BrowserTab current(){return tabs.get(0);}
    void addTab(String url,boolean load,String profile){
        if(load||profile!=null)throw new AssertionError("Unexpected restore action");
        BrowserTab item=new BrowserTab(new WebView(),null);item.pageUrl=url;tabs.add(item);
    }
""" + method("private BrowserTab restoreTab(", "private void addTab(String url,boolean") + method(
        "private void navigateResolved(", "private static final class SiteRequest") + method(
        "private boolean commitHistoryNavigation(", "private static BrowserNavigationPolicy.FailureKind") + method(
        "private void applyNavigationFailure(", "private void actOnNavigationFailure()") + method(
        "private void rememberCommittedPage(", "private void updateExistingVisitTitle(") + method(
        "private static String safeSessionUrl(", "private void persistTabs(") + """
    void expect(String url,boolean manual){
        {
""" + disk + """
            if(!saved.equals(List.of(url))||!recovery.equals(List.of(manual)))
                throw new AssertionError("Durable restore point diverged: "+saved+" "+recovery);
        }
        {
""" + rotation + """
            if(!urls.equals(List.of(url))||!recovery.equals(List.of(manual?1:0)))
                throw new AssertionError("Rotation restore point diverged: "+urls+" "+recovery);
        }
    }
    void run(boolean manual){
        BrowserTab t=restoreTab(A,manual);expect(A,manual);
        navigateResolved(B);
        if(t.rendererRecovery||!B.equals(t.web.url))throw new AssertionError("New page not shown");
        expect(A,manual);
        commitNewBrowserLocation(t,B);expect(A,manual);
        applyNavigationFailure(t,BrowserNavigationPolicy.mainFrameFailure(B,B,"GET",
            BrowserNavigationPolicy.FailureKind.TIMEOUT,0));
        expect(A,manual);
        navigateResolved(B);commitNewBrowserLocation(t,B);rememberCommittedPage(t);expect(B,false);
        applyNavigationFailure(t,BrowserNavigationPolicy.mainFrameFailure(B,B,"GET",
            BrowserNavigationPolicy.FailureKind.NETWORK,0));
        expect(A,manual);
        navigateResolved(START);expect(START,false);
    }
    void routeChange(boolean manual){
        BrowserTab t=restoreTab(A,manual);
        navigateResolved(B);commitNewBrowserLocation(t,B);
        for(String route:List.of(B+"#notes",B+"#chapter")){
            t.web.url=route;
            if(!commitHistoryNavigation(t,t.web,route)||!route.equals(t.pageUrl))
                throw new AssertionError("Current address not updated");
            expect(A,manual);
            if(!visits.isEmpty()||!t.visitPending)throw new AssertionError("Page not finished yet");
        }
        // The user can leave a partly painted page and capture a preview
        // before onPageFinished arrives in the background.
        t.preview=new android.graphics.Bitmap();t.previewUrl=t.pageUrl;
        rememberCommittedPage(t);expect(B+"#chapter",false);
        if(t.preview!=null||t.previewUrl!=null)throw new AssertionError("Loading preview outlived completion");
        android.graphics.Bitmap finished=new android.graphics.Bitmap();
        t.preview=finished;t.previewUrl=t.pageUrl;
        rememberCommittedPage(t);
        if(t.preview!=finished||!t.pageUrl.equals(t.previewUrl))
            throw new AssertionError("A duplicate finish discarded a completed preview");
        if(!visits.equals(List.of(B+"#chapter")))throw new AssertionError("Exact completion missing");
        t.web.url=B+"#notes";
        if(!commitHistoryNavigation(t,t.web,t.web.url))throw new AssertionError("Route rejected");
        expect(t.web.url,false);
        if(!visits.equals(List.of(B+"#chapter",B+"#notes"))||t.visitPending)
            throw new AssertionError("Finished page should not need a second load");
    }
    public static void main(String[] args){
        for(boolean manual:new boolean[]{false,true}){
            new RecoveryCheckpoint().run(manual);
            new RecoveryCheckpoint().routeChange(manual);
        }
    }
}
"""
    fixture = tmp_path / "RecoveryCheckpoint.java"
    fixture.write_text(program, encoding="utf-8")
    src = Path(__file__).resolve().parents[1] / "android/app/src/main/java/com/asterion/control"
    subprocess.run([compiler, "-encoding", "UTF-8", "-d", tmp_path, fixture,
                    src / "BrowserNavigationPolicy.java", src / "TorRoutePolicy.java",
                    src / "TorAddressPolicy.java"], check=True, timeout=30)
    subprocess.run([runtime, "-cp", tmp_path, "com.asterion.control.RecoveryCheckpoint"],
                   check=True, timeout=15)


def test_recovery_checkpoint_is_not_the_provisional_or_failed_location():
    commit = section("private void commitNewBrowserLocation(", "private static BrowserNavigationPolicy.FailureKind")
    assert "tab.priorCompletedRestoreUrl=tab.completedRestoreUrl;" in commit
    assert "tab.completedRestoreUrl=" not in commit
    complete = section("private void rememberCommittedPage(", "private void updateExistingVisitTitle(")
    assert "!tab.visitPending||tab.failure!=null" in complete
    assert "tab.completedRestoreUrl=safeSessionUrl(tab.committedUrl);" in complete
    fail = section("private void applyNavigationFailure(", "private void actOnNavigationFailure(")
    assert "evidence.url.equals(tab.committedUrl)&&evidence.url.equals(tab.completedRestoreUrl)" in fail
    assert "tab.completedRestoreUrl=tab.priorCompletedRestoreUrl;" in fail
