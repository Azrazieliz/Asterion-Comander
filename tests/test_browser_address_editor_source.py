"""Owner-address entry-point and isolation source fixture. No WebView run implied."""
from pathlib import Path

SOURCE = (Path(__file__).resolve().parents[1] /
          "android/app/src/main/java/com/asterion/control/BrowserActivity.java").read_text()


def section(begin, end):
    return SOURCE.split(begin, 1)[1].split(end, 1)[0]


def test_owner_edits_do_not_become_navigation_until_an_explicit_matching_submission():
    assert 'this::submitAddressEdit' in SOURCE
    initialize = section("address=new EditText(this)", "add(root,search)")
    assert "submitAddressEdit();return true;" in initialize
    assert "if(!updatingAddressText&&addressEditingTab!=null&&addressEditingTab==current()&&address.hasFocus())" in initialize
    submit = section("private void submitAddressEdit()", "private void leaveAddressEdit()")
    assert "submitted!=current()" in submit
    assert "if(direct==null){leaveAddressEdit();return;}" in submit
    assert "if(navigate(direct)){submitted.addressDraft.clear();" in submit
    back = section("@Override public void onBackPressed()", "@Override protected void onStart()")
    assert back.index("cancelAddressEdit()") < back.index("tab.web.canGoBack()")
    cancel = section("private void cancelAddressEdit()", "private void leaveAddressEdit()")
    assert "edited!=current()" in cancel and "edited.addressDraft.clear();leaveAddressEdit();" in cancel
    assert "navigate(" not in cancel
    assert 'iconButton("back","Cancel address editing",this::cancelAddressEdit)' in SOURCE
    assert "KeyEvent.KEYCODE_ESCAPE" in initialize
    visible=section("private void requestAddressVisibility(", "private void endAddressFocus()")
    assert "addressEditingTab!=tab" in visible and "requestRectangleOnScreen(" in visible
    assert "keyboard&&address!=null&&address.hasFocus()" in SOURCE


def test_only_committed_safe_route_is_shown_unfocused_and_drafts_are_memory_only():
    render = section("private void refreshToolbar()", "private void openEmbeddedTor(")
    assert "BrowserNavigationPolicy.sameDocument(tab.committedUrl,tab.web.getUrl())" in render
    assert "BrowserNavigationPolicy.compactAddress(committed?tab.committedUrl:url,committed)" in render
    assert "else if(addressEditingTab==tab&&tab.addressDraft.typed()==null)" in render
    persist = section("private void persistTabs()", "private int normalActiveIndex()")
    recreation = section("@Override protected void onSaveInstanceState(", "@Override protected void onDestroy()")
    assert "addressDraft" not in persist + recreation
    renderer = section("private boolean retireFailedRenderer(", "private View createRendererRecovery(")
    assert renderer.index("if(tab.privateProfile==null") < renderer.index("replacement.addressDraft.edit")


def test_primary_menu_groups_existing_contextual_actions_without_loss_and_shield_recovery_is_clickable():
    menu=section("private final class BrowserActions{", "private String normalCookiePreferenceStatus()")
    primary=menu.split("void main(String url){",1)[1].split("void pageActions(String url){",1)[0]
    page=menu.split("void pageActions(String url){",1)[1].split("void libraryActions(){",1)[0]
    library=menu.split("void libraryActions(){",1)[1].split("void settings(String url){",1)[0]
    settings=menu.split("void settings(String url){",1)[1].split("void research(String url){",1)[0]
    assert 'render(BrowserActionSection.PAGE)' in primary and 'render(BrowserActionSection.LIBRARY)' in primary
    for target in ("copyCurrentPageLink","bookmarkCurrent","reviewOfflineArchive","toggleDesktopSite","showSitePermissions","showVault"):
        assert target in page and target not in primary and target not in settings
    for target in ("showSavedPages","Recent history","showDownloadProgress"):
        assert target in library and target not in primary
    assert "if(privateTab)return;" in library and "if(!privateTab)" in page
    assert "showProtectionDetails" in primary and "showTorOptions" in settings
    assert "BrowserActivity.this::newPrivateTab" in primary and "traverseHistory(tab,1)" in primary
    assert "BrowserActionSection.RESEARCH" in primary and "BrowserActionSection.SETTINGS" in primary
    shield=section('status=label("",12,DesignSystem.MUTED,false);','status.setVisibility(View.GONE);')
    assert "status.setOnClickListener" in shield and "showProtectionDetails()" in shield
    assert "status.setMinHeight(dp(48))" in shield
    assert "status.setVisibility(!address.hasFocus()&&(!protection.isEnabled()" in SOURCE
    focus=section("private void beginAddressEdit(", "private void requestAddressVisibility(")
    assert "status.setVisibility(View.GONE)" in focus
    assert "if(!focused&&status!=null)refreshToolbar()" in SOURCE
