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
    assert back.index("tab.addressDraft.clear()") < back.index("tab.web.canGoBack()")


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
