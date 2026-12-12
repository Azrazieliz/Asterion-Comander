"""Static contracts for native renderer recovery; emulator behavior is separate."""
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
