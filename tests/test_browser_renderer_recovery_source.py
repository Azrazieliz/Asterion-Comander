"""Source and offline callback contracts for renderer recovery; emulator behavior is separate."""
from pathlib import Path


SOURCE = (Path(__file__).resolve().parents[1] /
          "android/app/src/main/java/com/asterion/control/BrowserActivity.java").read_text()


def section(begin, end):
    return SOURCE.split(begin, 1)[1].split(end, 1)[0]


def test_renderer_death_retires_only_the_callback_view_and_does_not_dispatch():
    gone = section("private boolean retireFailedRenderer(", "private View createRendererRecovery(")
    assert "return retireFailedRenderer(tab,web);" in SOURCE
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
    assert "tab.privateProfile==null" in persist and "recovery.put(tab.rendererRecovery)" in persist
    assert '.putString("renderer_recovery",recovery.toString())' in persist
    assert 'getIntegerArrayList("renderer_recovery")' in SOURCE
    assert 'putIntegerArrayList("renderer_recovery",recovery)' in SOURCE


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
    assert "restoreTab(url,BrowserNavigationPolicy.bundleRecovery(hasRecovery,restoredUrls.size(),recovery,index))" in state
    disk = section("private void restorePersistedTabs()", "private String currentCommittedPageLink()")
    assert 'browserPrefs.contains("renderer_recovery")' in disk
    assert "BrowserNavigationPolicy.diskRecovery(hasRecovery,stored.length()," in disk
    assert "recovery.length()" in disk and "recovery.opt(i)" in disk
    assert "recovery.optBoolean" not in disk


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
