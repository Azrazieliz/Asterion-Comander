"""Source contracts; WebView profile deletion and clipboard UI remain Android qualification."""
from pathlib import Path


SRC = (Path(__file__).resolve().parents[1] /
       "android/app/src/main/java/com/asterion/control")


def area(source, start, end):
    return source.split(start, 1)[1].split(end, 1)[0]


def test_worker_client_is_shared_by_profile_and_only_retirement_blocks_all():
    worker = (SRC / "BrowserWorkerShield.java").read_text(encoding="utf-8")
    assert "private static final Map<String,Scope> scopes" in worker
    attach = area(worker, "void attach(", "void detach(")
    assert "profile.equals(attached.getName())" in attach
    assert "existing.pages.put(view,new Page(protection,page,blocked))" in attach
    match = area(worker, "private static WebResourceResponse intercept(", "void attach(")
    assert "policyOwner.policy!=page.policy" in match
    assert "policyOwner.policy.interceptWorker(request,document)" in match
    assert "guardedWorkerResult(scope," in match
    assert "if(scope.privateProfile)return scope.retired?closedPrivateProfile():result;" in worker
    detach = worker.split("void detach(", 1)[1]
    assert detach.index("if(!existing.pages.isEmpty())return;") < detach.index("existing.retired=true;")
    assert "existing.privateProfile?RETIRED_PRIVATE_CLIENT:ORDINARY_GUARD" in detach


def test_private_profiles_are_not_reopened_and_keep_pending_local_cleanup():
    lifecycle = (SRC / "BrowserPrivateProfiles.java").read_text(encoding="utf-8")
    attach = area(lifecycle, "static void attach(", "static void released(")
    assert "session==null&&!reserved.remove(name)" in attach
    assert "name.equals(actual.getName())" in attach
    release = area(lifecycle, "static void released(", "private static void purge(")
    assert "--session.views>0" in release
    assert release.index("retired.put(name,session);") < release.index("purge(name,session);")
    purge = lifecycle.split("private static void purge(", 1)[1]
    assert purge.index("WebStorageCompat.deleteBrowsingData(session.profile.getWebStorage()") < purge.index("retired.remove(name);")
    assert "session.clearing=false;" in purge
    assert "CookieManager.getInstance()" not in lifecycle
    browser = (SRC / "BrowserActivity.java").read_text(encoding="utf-8")
    creation = area(browser, "private void addTab(String url,boolean", "private void installTab(")
    assert "BrowserPrivateProfiles.attach(view,privateProfile)" in creation
    assert "workerShield.detach(view,privateProfile)" in creation
    assert "BrowserPrivateProfiles.released(privateProfile" in creation


def test_requested_private_link_and_page_copies_hide_system_previews():
    browser = (SRC / "BrowserActivity.java").read_text(encoding="utf-8")
    link = area(browser, "private void copyCurrentPageLink()", "private void rememberCommittedPage(")
    assert "tab.privateProfile!=null||START.equals(safeSessionUrl(url))" in link
    assert 'writeClipboard("Current page",url,sensitive)' in link
    assert 'copy("Page text",text,tab.privateProfile!=null)' in browser
    clipboard = area(browser, "private boolean writeClipboard(", "@Override public void onBackPressed()")
    assert 'extras.putBoolean("android.content.extra.IS_SENSITIVE",true)' in clipboard
    assert clipboard.index("clip.getDescription().setExtras(extras);") < clipboard.index("cb.setPrimaryClip(clip);")
