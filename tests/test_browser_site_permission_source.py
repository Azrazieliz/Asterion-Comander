"""Owner site device permission source paths; Android qualification is separate."""
from pathlib import Path

SOURCE = (Path(__file__).resolve().parents[1] /
          "android/app/src/main/java/com/asterion/control/BrowserActivity.java").read_text()


def section(begin, end):
    return SOURCE.split(begin, 1)[1].split(end, 1)[0]


def test_exact_reviewed_document_and_platform_result_gate_allow_once():
    request = section("private static final class SiteRequest", "private static String siteDeviceOrigin")
    assert "document=t.committedUrl;epoch=t.navigationEpoch;" in request
    allow = section("private boolean visibleSite(", "private void requestMediaPermission(")
    assert "!siteDeviceBlocked(request.scope)" in allow
    assert "samePermissionDocument(request.document,currentCommittedPageLink()" in allow
    assert "request.epoch,tab.navigationEpoch" in allow
    assert "canRequestBrowserPermission(request.origin,verifiedActiveHttpsOrigin()" in allow
    result = section("@Override public void onRequestPermissionsResult(", "private void showSitePermissions(")
    assert "pendingSiteRequest==completed" in result
    assert "permissionResultAllows(completed.androidPermissions," in result
    assert "permissions,results," in result
    finish = section("private boolean clearSitePrompt(", "@Override public void onRequestPermissionsResult(")
    assert "pendingSiteRequest!=request" in finish and "grant&&visibleSite(request)&&androidAllows(request)" in finish


def test_blocking_persists_first_then_denies_and_retires_only_reviewed_origin_holders():
    holders = section("private static java.util.Map<BrowserActivity", "private void confirmSiteDeviceBlock")
    assert "new ArrayList<>(openBrowsers)" in holders
    assert "tab.privateProfile==null&&tab.grantedDeviceOrigins.containsKey(origin)" in holders
    block = section("private void confirmSiteDeviceBlock(", "private boolean retireSiteGrantTabs(")
    assert "!reviewed.equals(siteGrantHolders(origin))" in block
    durable = 'putBoolean("site_device_block:"+origin,true).commit()'
    assert block.index(durable) < block.index("origin.equals(pending.scope)") < block.index("retireSiteGrantTabs")
    close = section("private boolean retireSiteGrantTabs(", "private void addBrowserPermission(")
    assert "removeTabView(granted)" in close and "loadUrl(" not in close and "showTab(" not in close
    panel = section("private void showSitePermissions(", "private boolean sameSiteReview(")
    assert "tab.privateProfile==null&&origin!=null" in panel
    assert "Previously approved here, not a usage indicator" in panel
    assert "No device access was granted." in panel
