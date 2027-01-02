"""Browser history/session ownership contracts; physical Android remains separate."""
from pathlib import Path


SRC = (Path(__file__).resolve().parents[1] /
       "android/app/src/main/java/com/asterion/control/BrowserActivity.java")


def area(source, start, end):
    return source.split(start, 1)[1].split(end, 1)[0]


def test_history_metadata_never_recreates_an_erased_or_other_tabs_visit():
    source = SRC.read_text(encoding="utf-8")
    title_callback = area(source, "public void onReceivedTitle(", "view.setDownloadListener")
    assert "updateExistingVisitTitle(tab,tab.title.forPage(tab.committedUrl,tab.committedUrl))" in title_callback
    assert "rememberCommittedPage" not in title_callback
    metadata = area(source, "private void updateExistingVisitTitle(", "private String rememberPage(")
    assert 'url.equals(row.optString("url"))&&visitKey.equals(row.optString("visit_key"))' in metadata
    assert 'row.put("title",title)' in metadata
    assert 'row.put("at"' not in metadata and "rememberPage(" not in metadata
    assert "new JSONObject" not in metadata and "new JSONArray" not in metadata
    visual = area(source, "public void onPageCommitVisible(", "public void onReceivedError(")
    assert "rememberCommittedPage(tab);" not in visual
    finish = area(source, "public void onPageFinished(", "view.setWebChromeClient(")
    assert "rememberCommittedPage(tab);" in finish
    same_document = area(source, "private boolean commitHistoryNavigation(", "private void commitNewBrowserLocation(")
    assert "rememberCommittedPage(tab);" in same_document
    visit = area(source, "private void rememberCommittedPage(", "private void updateExistingVisitTitle(")
    assert "!tab.visitPending||tab.failure!=null" in visit and "tab.visitPending=false;" in visit


def test_tab_and_bookmark_titles_are_bound_to_the_exact_query_not_the_last_title_callback():
    source = SRC.read_text(encoding="utf-8")
    callback = area(source, "public void onReceivedTitle(", "view.setDownloadListener")
    assert callback.index("web!=tab.web") < callback.index("location=web.getUrl()") < callback.index("live=web.getTitle()")
    assert callback.index("live=web.getTitle()") < callback.index("tab.title.observe(location,title,live)")
    assert callback.index("tab.title.observe(") < callback.index("updateExistingVisitTitle(tab,tab.title.forPage(")
    assert "tab.title.clear();" in area(source, "public void onPageStarted(", "public boolean onRenderProcessGone(")
    assert "tab.title.forPage(url,entryHost(url))" in area(source, "private void bookmarkCurrent()", "private boolean saveBookmark(")
    visit = area(source, "private void rememberCommittedPage(", "private void updateExistingVisitTitle(")
    assert "tab.title.forPage(tab.committedUrl,tab.committedUrl)" in visit and "getTitle()" not in visit
    assert "item.title.forPage(item.committedUrl,entryHost(item.pageUrl))" in source


def test_restored_selection_tracks_the_last_visible_regular_tab_not_private_tab_order():
    source = SRC.read_text(encoding="utf-8")
    selection = area(source, "private void showTab(", "private void closeTab(")
    assert "if(selected.privateProfile==null){" in selection
    assert "regularSelectionOrder.remove(selected);" in selection
    assert "regularSelectionOrder.add(selected);" in selection
    persistence = area(source, "private int normalActiveIndex()", "private void restorePersistedTabs()")
    assert "regularSelectionOrder.get(regularSelectionOrder.size()-1)" in persistence
    assert "if(tab==selected)return index;" in persistence
    assert "i<=active" not in persistence
    restore = area(source, "ArrayList<String> restoredUrls=", "@Override protected void onNewIntent(")
    assert "if(restoredUrls==null)restorePersistedTabs();" in restore
    assert "for(String url:restoredUrls)" in restore
    # Stage the prior selection without loading it behind a reviewed search.
    disk = area(source, "private void restorePersistedTabs()", "private String currentCommittedPageLink()")
    assert "regularSelectionOrder.add(" in disk and "showTab(" not in disk
    search = restore.index("if(saved==null)consumeAssistantSearch(getIntent());")
    assert restore.index("restorePersistedTabs();") < search < restore.index("if(tabs.isEmpty())")
    assert search < restore.index("if(current()==null)showTab(normalActiveIndex());")
    assert restore.index("restoreRegularSelection(") < restore.index("showTab(selected);")
    assert restore.index('restoreDesktopLayouts(saved.getIntegerArrayList("regular_desktop"))') < restore.index("showTab(selected);")
    save = area(source, "@Override protected void onSaveInstanceState(", "@Override protected void onDestroy()")
    regular = area(save, "for(BrowserTab tab:tabs)if(tab.privateProfile==null){", "}")
    assert "desktop.add(tab.desktop?1:0);" in regular
    assert 'out.putIntegerArrayList("regular_desktop",desktop)' in save
    assert "desktop" not in area(source, "private void persistTabs()", "private int normalActiveIndex()")
    save = area(source, "protected void onSaveInstanceState(", "protected void onDestroy()")
    assert 'out.putIntegerArrayList("regular_selection",order)' in save
    assert "regular_selection" not in area(source, "private void persistTabs()", "private int normalActiveIndex()")


def test_browser_action_sheet_retires_before_rendering_or_dispatching_for_a_replaced_tab():
    source = SRC.read_text(encoding="utf-8")
    menu = area(source, "private final class BrowserActions{", "private void showLocationPrivacy()")
    stale = area(menu, "boolean dismissIfTabChanged()", "void render(BrowserActionSection section)")
    assert stale.index("if(current()==tab)return false;") < stale.index("dialog.dismiss();") < stale.index("return true;")
    render = area(menu, "void render(BrowserActionSection section)", "void run(String icon,")
    guard = "if(dismissIfTabChanged())return;"
    assert render.index(guard) < render.index("currentCommittedPageLink()") < render.index("main(url)")
    dispatch = area(menu, "void run(String icon,", "void page(String icon,")
    assert dispatch.index("addAction(") < dispatch.index(guard) < dispatch.index("action.run();")
    page = area(menu, "void page(String icon,", "void main(String url)")
    assert page.index("tab.navigationEpoch!=epoch") < page.index("!url.equals(currentCommittedPageLink())") < page.index("action.run();")


def test_page_progress_follows_the_selected_live_tab_and_stops_on_failure(tmp_path):
    """Run the actual toolbar-progress and callback code against offline WebView doubles."""
    import shutil
    import subprocess
    import pytest

    compiler, runtime = shutil.which("javac"), shutil.which("java")
    if not compiler or not runtime:
        pytest.skip("JDK required")
    source = SRC.read_text(encoding="utf-8")
    start = source.index("private void showTab(")
    selection = source[start:source.index("private boolean rendererRefreshQueued", start)]
    start = source.index("private void closeTab(")
    close = source[start:source.index("private void removeTabView(", start)]
    new_tab = source[source.index("private void newTab()"):source.index("private void newPrivateTab()")]
    popup_binding = area(source, "BrowserTab child=tabs.get(tabs.size()-1);", "((WebView.WebViewTransport)")
    close_window = area(source, "public void onCloseWindow(WebView web){", "}")
    retirement = area(source, "private boolean retireFailedRenderer(", "private View createRendererRecovery(")
    queued = area(retirement, "new Handler(Looper.getMainLooper()).post(()->{", "        });")
    start = source.index("private int normalActiveIndex()")
    normal_index = source[start:source.index("private void restorePersistedTabs()", start)]
    assert selection.index("selected.web.onResume()") < selection.index("refreshToolbar();")
    failure = area(source, "private void applyNavigationFailure(", "private void actOnNavigationFailure(")
    assert failure.index("tab.failure=evidence;") < failure.index("if(current()==tab)refreshToolbar();")
    start = source.index("public void onProgressChanged(")
    callback = source[start:source.index("@Override public void onReceivedIcon(", start)]
    helper = area(source, "failureBanner.setVisibility(View.VISIBLE);", "private void showTab(").split("}", 1)[1]
    toolbar = area(source, "showNavigationFailure(tab);", "site.setText(")
    program = """
import java.util.*;
class SelectedTabProgress {
    static final String START="about:blank";
    static boolean normalWebsiteDataClearing;
    static class Fullscreen {boolean end(Object owner){return false;}}
    final Fullscreen fullscreenMedia=new Fullscreen();
    void cancelFileUploadFor(Object owner){}
    void cancelScriptDialogFor(Object owner){}
    void cancelOfflineCaptureFor(Object owner){}
    static class android {static class view {static class ViewGroup {
        WebView child;
        int getChildCount(){return child==null?0:1;}
        void addView(Object view,Object params){if(view instanceof WebView web){child=web;web.parent=this;}}
        void removeView(WebView web){web.detachments++;web.parent=null;if(child==web)child=null;}
        void removeAllViews(){if(child!=null)removeView(child);}
    }}}
    static class FrameLayout {record LayoutParams(int width,int height){}}
    android.view.ViewGroup viewport=new android.view.ViewGroup();
    static class View {static final int VISIBLE=0,GONE=8;}
    class Bar {
        int value,visibility=View.GONE;
        void setProgress(int n){value=n;}
        void setVisibility(int n){visibility=n;}
    }
    static class WebView {
        int amount=100,pauses,resumes,detachments,loads;
        String expectedLoad;
        boolean desktop,desktopAtLoad;
        Object parent;
        Object getParent(){return parent;}
        int getProgress(){return amount;}
        void onPause(){pauses++;}
        void onResume(){resumes++;}
        void loadUrl(String url){
            desktopAtLoad=desktop;
            if(!url.equals(expectedLoad)||++loads!=1)throw new AssertionError("Unexpected navigation: "+url);
        }
    }
    class BrowserTab {
        WebView web=new WebView();
        String pageUrl="https://reader.example.test/",committedUrl=pageUrl,savedUrl=pageUrl,privateProfile;
        Object failure;
        boolean rendererRecovery,restorePending,popup,desktop;
        String group="",popupLinkedDestination;
        java.lang.ref.WeakReference<BrowserTab> popupOpener;
        void emit(int n){web.amount=n;onProgressChanged(web,n);}
        BrowserTab tab=this;
""" + callback + """
    }
    Bar progress=new Bar();
    java.util.List<BrowserTab> tabs=new java.util.ArrayList<>(),regularSelectionOrder=new java.util.ArrayList<>();
    int active=-1;
    Object pendingSiteRequest;
    SelectedTabProgress protection=this;
    void finishSiteRequest(boolean grant){throw new AssertionError();}
    void captureTabPreview(BrowserTab tab){}
    void applyCosmetic(WebView web,String url){}
    void leaveAddressEdit(){}
    void attachAddressToPage(){}
    void applyViewportMode(BrowserTab tab){
        if(tab.web!=viewport.child||tab.web.loads!=0)throw new AssertionError("Wrong viewport timing");
        tab.web.desktop=tab.desktop;
    }
    Object createRendererRecovery(BrowserTab tab){return new Object();}
    Object createNativeHome(){return new Object();}
    void refreshTabs(){}
    static final int MAX_TABS=8;
    int savedIndex=-1,savedCount=-1,homeAttempts,notices;
    boolean expectHome,homeUnavailable,finished;
    void persistTabs(){savedIndex=normalActiveIndex();savedCount=tabs.size();}
    void addTab(String url){
        if(!expectHome||!tabs.isEmpty()||!START.equals(url))throw new AssertionError("Unexpected new tab");
        homeAttempts++;
        if(homeUnavailable)throw new IllegalStateException("WebView not available");
        BrowserTab home=new BrowserTab();home.pageUrl=START;tabs.add(home);
    }
    void notice(String message){notices++;}
    void finish(){finished=true;}
""" + new_tab + """
    void removeTabView(BrowserTab tab){
        if(viewport.child==tab.web)viewport.removeView(tab.web);
        tabs.remove(tab);regularSelectionOrder.remove(tab);
    }
    BrowserTab current(){return active<0?null:tabs.get(active);}
""" + helper + selection + normal_index + close + """
    void select(BrowserTab tab){
        if(!tabs.contains(tab))tabs.add(tab);
        showTab(tabs.indexOf(tab));
    }
    void refreshToolbar(){
        BrowserTab tab=current();
""" + toolbar + """
    }
    void expect(int n){
        int actual=progress.visibility==View.VISIBLE?progress.value:-1;
        if(actual!=n)throw new AssertionError("Expected "+n+" got "+actual);
    }
    void check(){
        BrowserTab first=new BrowserTab(),second=new BrowserTab(),home=new BrowserTab();
        home.pageUrl=START;
        select(first);first.emit(22);expect(22);
        first.web.amount=29;select(first);expect(29);
        if(first.web.pauses!=0||first.web.resumes!=1||first.web.detachments!=0||viewport.child!=first.web)
            throw new AssertionError("Reselecting a mounted tab interrupted the live page");
        select(second);expect(-1);
        if(first.web.pauses!=1||first.web.detachments!=1||viewport.child!=second.web)
            throw new AssertionError("A different tab with the same address must replace the first");
        first.emit(45);expect(-1);
        second.emit(17);select(first);expect(45);
        select(home);expect(-1);home.emit(12);expect(-1);
        select(second);expect(17);
        second.failure=new Object();select(second);expect(-1);second.emit(32);expect(-1);
        first.rendererRecovery=true;select(first);expect(-1);first.emit(50);expect(-1);
        first.rendererRecovery=false;first.web.parent=null;first.emit(60);expect(-1);
        select(first);expect(60);
        if(viewport.child!=first.web)throw new AssertionError("Detached page was not remounted");
        first.emit(100);expect(-1);
    }
    void checkRestoredClose(boolean reviewedSearch){
        BrowserTab reading=new BrowserTab(),deferred=new BrowserTab(),extra=new BrowserTab();
        deferred.pageUrl=deferred.savedUrl="https://reader.example.test/book?page=3#notes";
        deferred.committedUrl=null;deferred.restorePending=true;
        extra.pageUrl=reviewedSearch?"https://search.example.test/find?q=tea+house":START;
        tabs.add(reading);tabs.add(deferred);
        if(reviewedSearch){
            reading.restorePending=true;reading.committedUrl=null;
            regularSelectionOrder.add(reading);
        }else select(reading);
        select(extra);
        if(reading.web.loads!=0)throw new AssertionError("Unexpected background restore");
        if(reviewedSearch)reading.web.expectedLoad=reading.savedUrl;
        closeTab(active);
        if(reading.web.loads!=(reviewedSearch?1:0))throw new AssertionError("Prior selection not resumed");
        if(current()!=reading||savedIndex!=0||!deferred.restorePending||deferred.web.loads!=0)
            throw new AssertionError("Closing a new tab must not resume a deferred neighbor");
        deferred.web.expectedLoad=deferred.savedUrl;
        select(deferred);select(deferred);
        if(deferred.restorePending||deferred.web.loads!=1||savedIndex!=1)
            throw new AssertionError("Explicit selection should restore the saved page once");
        closeTab(0);
        if(current()!=deferred||savedIndex!=0)throw new AssertionError("Background close changed the active tab");
    }
    boolean rendererRefreshQueued,rendererVisibleSurfaceNeedsRefresh;
    int rendererRecoveryIndex;
    boolean isFinishing(){return finished;}
    boolean isDestroyed(){return false;}
    void queuedRendererRefresh(){
""" + queued + """
    }
    void checkFinalRetirement(boolean renderer,boolean isolated,boolean fail){
        BrowserTab last=new BrowserTab();
        if(isolated)last.privateProfile="isolated";
        select(last);expectHome=true;homeUnavailable=fail;
        if(renderer){
            removeTabView(last);active=-1;persistTabs();
            rendererRefreshQueued=rendererVisibleSurfaceNeedsRefresh=true;
            queuedRendererRefresh();
        }else closeTab(active);
        if(tabs.contains(last)||regularSelectionOrder.contains(last)||last.web.loads!=0||homeAttempts!=1)
            throw new AssertionError("Last tab retained or replayed");
        if(fail){
            if(!finished||notices!=1||savedCount!=0||!tabs.isEmpty()||active!=-1||viewport.child!=null)
                throw new AssertionError("Failed Home reopened a closed tab or left a blank surface");
            queuedRendererRefresh();
            if(homeAttempts!=1)throw new AssertionError("Retried Home on a finishing activity");
        }else if(finished||notices!=0||savedCount!=1||current()==null||current().privateProfile!=null||
                 !START.equals(current().pageUrl)||current().web.loads!=0)
            throw new AssertionError("Final close did not open exactly one regular Home");
    }
    void checkPartialRecovery(String mode){
        BrowserTab prior=new BrowserTab(),failed=new BrowserTab(),pending=new BrowserTab(),alternate=new BrowserTab();
        prior.rendererRecovery=mode.equals("manual");
        pending.restorePending=true;pending.committedUrl=null;
        select(prior);select(failed);tabs.add(pending);tabs.add(alternate);
        rendererRecoveryIndex=active;
        rendererRefreshQueued=rendererVisibleSurfaceNeedsRefresh=true;
        removeTabView(failed);active=-1; // replacement allocation failed
        BrowserTab expected=prior;
        if(mode.equals("reselected")){select(alternate);expected=alternate;}
        queuedRendererRefresh();
        if(current()!=expected||savedIndex!=tabs.indexOf(expected)||pending.web.loads!=0||
           !pending.restorePending||expected.web.loads!=0||rendererRefreshQueued||rendererVisibleSurfaceNeedsRefresh)
            throw new AssertionError("Wrong selection after partial renderer recovery: "+mode);
    }
    void checkPopupReturn(String mode){
        // Three regular tabs have the same address. Neither URL nor the
        // neighbor of the appended child identifies the actual opener.
        BrowserTab opener=new BrowserTab(),sibling=new BrowserTab(),other=new BrowserTab(),child=new BrowserTab();
        select(sibling);select(opener);select(other);select(opener);
        BrowserTab tab=opener;
        boolean shieldActive=true,scriptedAllowed=false;String clickedLink="https://reader.example.test/next";
        opener.group="Reading";
""" + popup_binding + """
        if(!"Reading".equals(child.group)||!clickedLink.equals(child.popupLinkedDestination))
            throw new AssertionError("Popup lost opener group or approved destination");
        select(child);
        BrowserTab expected=opener;
        if(mode.equals("shifted"))closeTab(tabs.indexOf(sibling));
        if(mode.equals("background")){select(sibling);expected=sibling;}
        if(mode.equals("gone")){closeTab(tabs.indexOf(opener));expected=other;}
        int count=tabs.size();
        tab=child;
        if(mode.equals("manual"))closeTab(tabs.indexOf(child));
        else {""" + close_window + """}
        if(current()!=expected||viewport.child!=expected.web||savedIndex!=tabs.indexOf(expected)||
           tabs.contains(child)||tabs.size()!=count-1||expected.web.loads!=0)
            throw new AssertionError("Wrong selection after closing popup: "+mode);
    }
    void checkRotation(){
        BrowserTab first=new BrowserTab(),excluded=new BrowserTab(),second=new BrowserTab(),
            deferred=new BrowserTab(),extra=new BrowserTab();
        excluded.privateProfile="excluded";extra.pageUrl=START;
        tabs.addAll(List.of(first,excluded,second,deferred,extra));
        select(second);select(first);select(extra);
        List<Integer> order=regularSelectionSlots();
        if(!order.equals(List.of(1,0,3)))throw new AssertionError("Wrong regular-only positions");
        SelectedTabProgress fresh=new SelectedTabProgress();
        for(int i=0;i<4;i++){
            BrowserTab item=fresh.new BrowserTab();
            if(i==3)item.pageUrl=START;else item.restorePending=true;
            fresh.tabs.add(item);
        }
        for(List<?> stale:List.of(List.of(0,1),List.of(2,2,3),List.of(5,3),List.of("old",3))){
            fresh.restoreRegularSelection(stale,3);
            if(!fresh.regularSelectionOrder.isEmpty())throw new AssertionError("Partial or stale selection");
        }
        for(List<?> stale:List.of(List.of(1,0),List.of(1,0,2,0),List.of(1,0,"old",0))){
            fresh.restoreDesktopLayouts(stale);
            if(fresh.tabs.stream().anyMatch(tab->tab.desktop))throw new AssertionError("Partial or stale layout");
        }
        fresh.restoreDesktopLayouts(List.of(1,0,1,0));
        fresh.restoreRegularSelection(order,3);fresh.showTab(3);
        for(int index:new int[]{0,1}){
            BrowserTab target=fresh.tabs.get(index);
            target.web.expectedLoad=target.savedUrl;
            fresh.closeTab(fresh.active);
            if(fresh.current()!=target||target.web.loads!=1)throw new AssertionError("Wrong return after rotation: "+index);
            if(target.web.desktopAtLoad!=(index==0))throw new AssertionError("Lost layout before load");
        }
        BrowserTab deferredAfterRotation=fresh.tabs.get(1);
        if(!deferredAfterRotation.restorePending||deferredAfterRotation.web.desktop)
            throw new AssertionError("Unselected tab configured or loaded");
        deferredAfterRotation.web.expectedLoad=deferredAfterRotation.savedUrl;
        fresh.showTab(1);
        if(!deferredAfterRotation.web.desktopAtLoad)throw new AssertionError("Lost deferred desktop layout");
    }
    public static void main(String[] args){
        for(boolean renderer:new boolean[]{false,true})for(boolean isolated:new boolean[]{false,true})
            for(boolean fail:new boolean[]{false,true})new SelectedTabProgress().checkFinalRetirement(renderer,isolated,fail);
        for(String mode:List.of("regular","manual","reselected"))
            new SelectedTabProgress().checkPartialRecovery(mode);
        for(String mode:List.of("active","manual","shifted","gone","background"))
            new SelectedTabProgress().checkPopupReturn(mode);
        new SelectedTabProgress().checkRotation();
        new SelectedTabProgress().check();
        new SelectedTabProgress().checkRestoredClose(false);
        new SelectedTabProgress().checkRestoredClose(true);
    }
}
"""
    fixture = tmp_path / "SelectedTabProgress.java"
    fixture.write_text(program, encoding="utf-8")
    subprocess.run([compiler, "-d", tmp_path, fixture], check=True, timeout=30)
    subprocess.run([runtime, "-cp", tmp_path, "SelectedTabProgress"], check=True, timeout=15)


def test_local_library_filter_only_returns_an_admitted_exact_url_for_row_actions():
    source = SRC.read_text(encoding="utf-8")
    rows = area(source, "private void showEntryList(", "private void confirmClearBrowserHistory(")
    assert "new BrowserNavigationPolicy.SavedPageFilter(search.getText().toString())" in rows
    assert 'String url=filter.matchingUrl(entry.optString("url",START),entry.optString("title",""));' in rows
    assert rows.index("if(START.equals(url))continue;") < rows.index("matched++;")
    assert "openSavedPage(url)" in rows and "editBookmarkFromLibrary(url,name,dialog,search,scroll,this)" in rows
    assert "confirmRemoveSavedPage(key,url,name,entry," in rows
    assert "searchPrefix()" not in rows and "navigate(" not in rows


def test_opening_a_saved_page_stays_with_the_library_tab(tmp_path):
    """Run the actual dialog binding, row action and saved navigation against inert tabs."""
    source = SRC.read_text(encoding="utf-8")
    rows = area(source, "private void showEntryList(String key,String heading){", "private void confirmClearBrowserHistory(")
    binding = rows[:rows.index("final boolean bookmarks=")]
    click = rows[rows.index("View open=browserAction("):rows.index("item.addView(open,")]
    opener = source[source.index("private void openSavedPage("):source.index("private void navigateResolved(")]
    safe = source[source.index("private static String safeSessionUrl("):source.index("private void persistTabs(")]
    run_json_fixture(tmp_path, "com.asterion.control.LibraryTab", """
package com.asterion.control;
import java.util.*;
class LibraryTab {
    static final String START="about:blank",PAGE="https://reader.example.test/book?page=3#notes";
    static final List<String> failures=new ArrayList<>();
    static class BrowserTab {String privateProfile,pageUrl=START;}
    BrowserTab initial=new BrowserTab(),selected=initial;
    BrowserTab current(){return selected;}
    boolean finishing,destroyed,replaceOnDismiss;
    boolean isFinishing(){return finishing;}
    boolean isDestroyed(){return destroyed;}
    int opens,notices;
    void notice(String text){notices++;}
    void navigateResolved(String exact){
        if(current()==null)return;
        if(!PAGE.equals(exact))throw new AssertionError("Changed destination");
        opens++;
    }
    class AlertDialog {
        boolean visible=true;
        boolean isShowing(){return visible;}
        void dismiss(){visible=false;if(replaceOnDismiss)selected=new BrowserTab();}
    }
    AlertDialog dialog=new AlertDialog();
    interface View {void click();}
    View row;
    View browserAction(String icon,String name,String detail,Runnable action){return action::run;}
    String entrySubtitle(Object entry,String url,String key){return url;}
""" + opener + safe + """
    void bind(String key){
""" + binding + """
        String name="Reader",url=new BrowserNavigationPolicy.SavedPageFilter("Reader").matchingUrl(PAGE,name);
        Object entry=new Object();
""" + click + """
        row=open;
    }
    void check(String key,String mode){
        if(mode.equals("empty"))selected=null;
        bind(key);
        if(mode.equals("empty")){
            if(row!=null)failures.add(key+" missing tab");
            return;
        }
        switch(mode){
            case "replacement"->selected=new BrowserTab(); // same Home, a different tab
            case "search"->{selected=new BrowserTab();selected.pageUrl="https://search.example.test/find?q=tea";}
            case "retired"->selected=null;
            case "dismissed"->dialog.dismiss();
            case "dismissal"->replaceOnDismiss=true;
            case "finishing"->finishing=true;
            case "destroyed"->destroyed=true;
        }
        row.click();
        if(mode.equals("repeated"))row.click();
        boolean live=mode.equals("same")||mode.equals("repeated");
        boolean changed=List.of("replacement","search","retired","dismissal").contains(mode);
        if(opens!=(live?1:0)||notices!=(changed?1:0)||(live||changed)&&dialog.visible)
            failures.add(key+" "+mode+" opened="+opens+" notices="+notices);
    }
    public static void main(String[] args){
        for(String key:List.of("bookmarks","history"))for(String mode:List.of("same","empty","repeated","replacement",
            "search","retired","dismissed","dismissal","finishing","destroyed"))new LibraryTab().check(key,mode);
        if(!failures.isEmpty())throw new AssertionError(failures);
    }
}
""", SRC.with_name("BrowserNavigationPolicy.java"), SRC.with_name("TorAddressPolicy.java"),
        SRC.with_name("TorRoutePolicy.java"))


def test_remove_history_confirms_the_exact_route_and_returns_to_the_existing_filtered_dialog():
    source = SRC.read_text(encoding="utf-8")
    rows = area(source, "private void showEntryList(", "private void confirmClearBrowserHistory(")
    assert "search.setSaveEnabled(false)" in rows
    manage = area(rows, 'TextView manage=control(bookmarks?', "manage.setContentDescription(")
    assert "if(bookmarks)editBookmarkFromLibrary(url,name,dialog,search,scroll,this);" in manage
    assert "dialog.dismiss()" not in manage.split("else confirmRemoveSavedPage", 1)[0]
    assert "else confirmRemoveSavedPage(key,url,name,entry," in manage
    assert "if(!dialog.isShowing())return;" in manage and "else run();" in manage
    remove = area(source, "private void confirmRemoveSavedPage(", "private static int selectedHistoryVisit(")
    assert '.setMessage(name+"\\n"+url)' in remove and "showEntryList(" not in remove
    assert "history?selectedHistoryVisit(old,reviewed,url):selectedBookmark(old,url,name)" in remove
    assert remove.index("selectedHistoryVisit(old,reviewed,url)") < remove.index("if(selected<0)")
    assert remove.index("if(selected<0)") < remove.index("if(i!=selected)next.put(old.opt(i));") < remove.index("browserPrefs.edit()")
    assert "finally{refresh.run();}" in remove


def run_json_fixture(tmp_path, name, program, *sources):
    """Compile the selected local Browser code with an Android-compatible JSON jar."""
    import os
    import shutil
    import subprocess
    import pytest

    jar = os.environ.get("CONTROL_JSON_JAR")
    compiler, runtime = shutil.which("javac"), shutil.which("java")
    if not compiler or not runtime or not jar or not Path(jar).is_file():
        pytest.skip("JDK and CONTROL_JSON_JAR required")
    fixture = tmp_path / (name.rpartition(".")[2] + ".java")
    fixture.write_text(program, encoding="utf-8")
    subprocess.run([compiler, "-encoding", "UTF-8", "-d", tmp_path, "-cp", jar, fixture, *sources],
                   check=True, timeout=30)
    subprocess.run([runtime, "-cp", os.pathsep.join([str(tmp_path), jar]), name],
                   check=True, timeout=15)


def test_interrupted_tab_restore_never_replaces_the_prior_session_with_a_prefix(tmp_path):
    source = SRC.read_text(encoding="utf-8")
    policy = SRC.with_name("BrowserNavigationPolicy.java").read_text(encoding="utf-8")
    gates = policy[policy.index("static boolean bundleRecovery("):policy.index("static boolean allowPopup(")]
    restore = source[source.index("ArrayList<String> restoredUrls="):source.index("loadHomeWallpaper();")]
    methods = source[source.index("private void persistTabs()"):source.index("private String currentCommittedPageLink()")]
    search = source[source.index("private void consumeAssistantSearch("):source.index("private String safeAddress(")]
    new_tab = source[source.index("private BrowserTab current()"):source.index("private void newPrivateTab()")]
    start = area(source, "super.onStart();", "@Override protected void onStop()")
    save = area(source, "super.onSaveInstanceState(out);", "ArrayList<String> urls=")
    groups = tmp_path / "BrowserTabGroups.java"
    groups.write_text(SRC.with_name("BrowserTabGroups.java").read_text(encoding="utf-8").replace("package com.asterion.control;", ""), encoding="utf-8")
    run_json_fixture(tmp_path, "PartialSession", """
import java.util.*;
import org.json.*;
class PartialSession {
    static boolean normalWebsiteDataClearing;
    static final int MAX_TABS=8;
    static final String START="about:blank";
    static class BrowserNavigationPolicy {
        static boolean isWeb(String url){return url.startsWith("https://search.example.test/find?q=");}
""" + gates + """
    }
    static class AssistantResearchPlan {static String query(String value){return value;}}
    static class Intent {
        String raw;
        String getStringExtra(String key){return raw;}
        void removeExtra(String key){raw=null;}
    }
    class BrowserTab {String privateProfile,completedRestoreUrl,group="";boolean manualCheckpoint,desktop,rendererIncidentPending;}
    static class BrowserRendererEvidence{static boolean restorePending(boolean manual,int expected,int actual,Object marker,boolean bundle){return false;}}
    List<BrowserTab> tabs=new ArrayList<>(),regularSelectionOrder=new ArrayList<>();
    int failAt,actions;
    boolean finished,reported;
    PartialSession activeBrowser,browserPrefs=this;
    ArrayList<String> routes=new ArrayList<>(List.of("https://reader.example.test/a","https://reader.example.test/b",START));
    ArrayList<String> getStringArrayList(String key){return routes;}
    ArrayList<Integer> getIntegerArrayList(String key){return new ArrayList<>(List.of(0,1,0));}
    boolean containsKey(String key){return key.equals("renderer_recovery");}
    boolean contains(String key){return containsKey(key);}
    String getString(String key,String fallback){return key.equals("tabs")?new JSONArray(routes).toString():"[false,true,false]";}
    int getInt(String key,int fallback){return 1;}
    String safeSessionUrl(String url){return url;}
    PartialSession edit(){throw new AssertionError("Overwrote previous session");}
    PartialSession putString(String key,String value){return this;}
    PartialSession putInt(String key,int value){return this;}
    void apply(){}
    void finish(){finished=true;}
    String expected;
    Intent incoming=new Intent();
    int active=-1,attempts;
    String availability;
    void notice(String x){
        if(x.contains("terms were invalid"))throw new AssertionError("WebView failure reported as bad search");
        reported=true;
    }
    Intent getIntent(){return incoming;}
    String searchPrefix(){return "https://search.example.test/find?q=";}
    void showTab(int i){active=i;actions++;}
    void addTab(String url){
        if(++attempts!=1||!url.equals(expected))throw new AssertionError("Unexpected fallback: "+url);
        if(availability.equals("argument"))throw new IllegalArgumentException("WebView not ready");
        if(availability.equals("unavailable"))throw new IllegalStateException("View unavailable");
        BrowserTab item=new BrowserTab();item.completedRestoreUrl=START;tabs.add(item);
    }
""" + search + new_tab + """
    void restoreTab(String address,boolean manual){
        if(tabs.size()==failAt)throw new IllegalStateException("View unavailable");
        BrowserTab item=new BrowserTab();item.completedRestoreUrl=address;item.manualCheckpoint=manual;tabs.add(item);
    }
    void open(PartialSession saved){
""" + restore + """
    }
    void start(){
""" + start + """
    void save(){
""" + save + """
        throw new AssertionError("Saved an incomplete rotation");
    }
""" + methods + """
    void check(int slot,boolean rotation){
        failAt=slot;
        open(rotation?this:null);
        start();persistTabs();save();
        if(!finished||!reported||activeBrowser!=null||actions!=0||tabs.size()!=slot)
            throw new AssertionError("Partial session exposed or resumed");
    }
    void cold(boolean search,boolean deferred,String mode){
        failAt=-1;availability=mode;
        if(!deferred)routes.clear();
        incoming.raw=search?"iced tea":null;
        expected=search?searchPrefix()+"iced+tea":START;
        open(null);start();
        if(mode.equals("ready")){
            if(finished||reported||activeBrowser!=this||actions!=1||attempts!=1||
               tabs.size()!=routes.size()+1||active!=routes.size()||incoming.raw!=null)
                throw new AssertionError("Healthy first surface lost its initial selection");
            return;
        }
        persistTabs();save();
        if(!finished||!reported||activeBrowser!=null||actions!=0||attempts!=1||
           tabs.size()!=routes.size()||incoming.raw!=null)
            throw new AssertionError("Failed initial surface selected another page or retried");
    }
    public static void main(String[] args){
        for(String mode:List.of("ready","unavailable","argument")){
            new PartialSession().cold(false,false,mode);
            new PartialSession().cold(true,false,mode);
            new PartialSession().cold(true,true,mode);
        }
        for(int i=0;i<3;i++)for(boolean rotation:new boolean[]{false,true})new PartialSession().check(i,rotation);
    }
}
""", groups)


def test_completed_tab_keeps_its_history_and_restore_point_if_cookie_flush_fails(tmp_path):
    """Run the full finish callback, accepted history and checkpoint logic without loading a page."""
    source = SRC.read_text(encoding="utf-8")
    visited = source[source.index("public void doUpdateVisitedHistory("):source.index("@Override public void onPageCommitVisible(")]
    back_state = area(source, 'site.setContentDescription("Site information and protection");', '        if(url!=null) {')
    finish = source[source.index("public void onPageFinished("):source.index("        });\n        view.setWebChromeClient(")]
    tabs = source[source.index("private static final class BrowserTab {"):source.rindex("}")]
    visual = source[source.index("public void onPageCommitVisible("):source.index("@Override public void onReceivedError(")]
    title = source[source.index("public void onReceivedTitle("):source.index("        });\n        view.setDownloadListener(")]
    commit = source[source.index("private static android.webkit.WebHistoryItem currentHistoryItem("):
                    source.index("private static BrowserNavigationPolicy.FailureKind webFailureKind")]
    failure = source[source.index("private void applyNavigationFailure("):source.index("private void actOnNavigationFailure()")]
    session = source[source.index("private JSONArray storedPages("):source.index("// Activity recreation only.")]
    history = source[source.index("private void rememberCommittedPage("):source.index("private void addHomeBookmark()")]
    start = source.index("private static void flushRegularCookies()")
    flushing = source[start:source.index("@Override protected void onSaveInstanceState(",start)]
    run_json_fixture(tmp_path, "com.asterion.control.PageFinish", """
package com.asterion.control;
import org.json.*;
import java.util.*;
import java.util.concurrent.atomic.AtomicInteger;
class PageFinish {
    static class ControlEventJournal{static void write(PageFinish owner,String kind,String stage,String state,String reason,long duration){}}
    static final String START="about:blank",PAGE="https://reader.example.test/chapter",PRIOR="https://reader.example.test/contents";
    static class android {
        static class webkit {
            record WebBackForwardList(String mode){
                WebHistoryItem getCurrentItem(){
                    if(mode.equals("cursor"))throw new IllegalStateException("History cursor unavailable");
                    return mode.equals("absent")?null:new WebHistoryItem(mode);
                }
            }
            record WebHistoryItem(String mode){
                String getUrl(){
                    if(mode.equals("address"))throw new IllegalStateException("History URL unavailable");
                    return mode.equals("mismatch")?PRIOR:PAGE;
                }
                String getTitle(){
                    if(mode.equals("title"))throw new IllegalStateException("History title unavailable");
                    return "Chapter";
                }
            }
        }
        static class graphics {static class Bitmap {}}
        static class util {static class Log {static void w(String tag,String message){}}}
        static class os {static class SystemClock {static long elapsedRealtime(){return 100;}}}
    }
    static class WebView {
        WebView getSettings(){return this;}
        String getUserAgentString(){return "fixture";}
        String mode="normal",title="Chapter";
        boolean earlier;
        boolean canGoBack(){
            if(mode.equals("backUnavailable"))throw new IllegalStateException("Back state unavailable");
            return earlier;
        }
        void post(Runnable action){action.run();}
        int snapshots,urlReads;
        String getUrl(){
            urlReads++;
            if(mode.equals("liveUrl")||mode.equals("recheck")&&urlReads==2)
                throw new IllegalStateException("Current location unavailable");
            return PAGE;
        }
        String getTitle(){
            if(mode.equals("liveTitle"))throw new IllegalStateException("Page title unavailable");
            return title;
        }
        android.webkit.WebBackForwardList copyBackForwardList(){
            snapshots++;
            if(mode.equals("snapshot"))throw new IllegalStateException("History snapshot unavailable");
            return mode.equals("empty")?null:new android.webkit.WebBackForwardList(mode);
        }
    }
    static class CookieManager {
        static int attempts;
        static String mode;
        static CookieManager getInstance(){
            attempts++;
            if(mode.equals("provider"))throw new IllegalStateException("Cookie service unavailable");
            return new CookieManager();
        }
        void flush(){if(mode.equals("flush"))throw new IllegalStateException("Cannot flush yet");}
    }
    SiteRequest pendingSiteRequest;
    static class SiteRequest {BrowserTab tab;}
    void finishSiteRequest(SiteRequest request,boolean allowed){throw new AssertionError();}
    final Map<String,String> prefs=new HashMap<>();
    final PageFinish browserPrefs=this,protection=this;
    PageFinish edit(){return this;}
    PageFinish putString(String k,String v){prefs.put(k,v);return this;}
    PageFinish putInt(String k,int v){return putString(k,Integer.toString(v));}
    String getString(String k,String fallback){return prefs.getOrDefault(k,fallback);}
    void apply(){}
    List<BrowserTab> tabs=new ArrayList<>(),regularSelectionOrder=new ArrayList<>();
    BrowserTab tab,current;
    BrowserTab current(){return current;}
    boolean interruptedRestore;
    int strip,toolbar,icons;
    void applyCosmetic(WebView web,String url){}
    void refreshTabs(){strip++;}
    static class Back {
        int draws;boolean enabled;float alpha;
        void setEnabled(boolean value){enabled=value;draws++;}
        void setAlpha(float value){alpha=value;}
    }
    final Back back=new Back();
    void refreshToolbar(){toolbar++;BrowserTab tab=current();
""" + back_state + """
    }
    void rememberBookmarkIcon(BrowserTab ignored){icons++;}
""" + tabs + commit + failure + session + history + flushing + visited + visual + title + finish + """
    void checkSameAddressHistory(boolean earlier){
        tab=current=new BrowserTab(new WebView(),null);tabs.add(tab);
        tab.committedUrl=tab.pageUrl=tab.savedUrl=tab.completedRestoreUrl=PAGE;
        tab.historyVisitKey="reviewed";tab.navigationEpoch=11;
        tab.web.earlier=!earlier;refreshToolbar();
        // Distinct entries can have the same location and no second page finish.
        tab.web.earlier=earlier;doUpdateVisitedHistory(tab.web,PAGE,false);
        if(back.enabled!=earlier||back.alpha!=(earlier?1f:0.4f))
            throw new AssertionError("Back stayed "+(back.enabled?"enabled":"disabled")+" after same-address history change");
        int draws=back.draws;tab.web.earlier=!earlier;
        doUpdateVisitedHistory(tab.web,PAGE,true);
        doUpdateVisitedHistory(new WebView(),PAGE,false);
        tab.web.mode="mismatch";doUpdateVisitedHistory(tab.web,PAGE,false);
        tab.web.mode="normal";current=new BrowserTab(new WebView(),null);tabs.add(current);
        doUpdateVisitedHistory(tab.web,PAGE,false);
        if(draws!=back.draws||back.enabled!=earlier)throw new AssertionError("Inactive callback changed Back");
        current=tab;tab.web.mode="backUnavailable";doUpdateVisitedHistory(tab.web,PAGE,false);
        if(back.enabled||back.alpha!=0.4f)throw new AssertionError("Unavailable history left Back enabled");
        tab.web.mode="normal";tab.web.earlier=true;doUpdateVisitedHistory(tab.web,PAGE,false);
        if(!back.enabled||back.alpha!=1f)throw new AssertionError("Fresh confirmed history did not restore Back");
        if(tab.navigationEpoch!=11||!"reviewed".equals(tab.historyVisitKey)||!PAGE.equals(tab.completedRestoreUrl)
            ||tab.visitPending||!prefs.isEmpty())throw new AssertionError("Same address created another visit or checkpoint");
    }
    void checkLateTitle(String mode,String scenario)throws Exception{
        CookieManager.mode="normal";
        tab=current=new BrowserTab(new WebView(),null);tabs.add(tab);
        onPageCommitVisible(tab.web,PAGE);onPageFinished(tab.web,PAGE);
        String key=tab.historyVisitKey;
        if(key==null||!"Chapter".equals(tab.title.forPage(PAGE,null)))throw new AssertionError("initial visit missing");
        // Another visit is newer. A title callback must not reorder the list,
        // rewrite its timestamp or resurrect an erased/other tab's entry.
        if(scenario.equals("erased"))prefs.put("history","[]");
        if(scenario.equals("replaced"))rememberPage(PAGE,"A later visit");
        rememberPage(PRIOR,"Contents");
        Map<String,String> before=Map.copyOf(prefs);
        tab.web.mode=mode;tab.web.urlReads=0;
        tab.web.title=scenario.equals("clear")?null:"Revised chapter";
        onReceivedTitle(tab.web,mode.equals("mismatch")?"Older caption":tab.web.title);
        if(!prefs.equals(before)||!key.equals(tab.historyVisitKey))
            throw new AssertionError("unverified title changed saved evidence");
        // The tab itself can use a matching live observation. The persisted
        // item still requires its own document recheck and exact visit key.
        String visible=mode.equals("recheck")?tab.web.title:"Chapter";
        if(!Objects.equals(visible,tab.title.forPage(PAGE,null)))
            throw new AssertionError("incorrect live title after unavailable saved metadata");
        tab.web.mode="normal";
        onReceivedTitle(tab.web,tab.web.title);
        JSONArray expected=new JSONArray(before.get("history"));
        if(scenario.equals("update")||scenario.equals("clear"))
            expected.getJSONObject(1).put("title",tab.web.title==null?PAGE:tab.web.title);
        if(!expected.toString().equals(getString("history",""))||!key.equals(tab.historyVisitKey))
            throw new AssertionError("late title changed the wrong visit");
    }
    void checkHistoryMove(String mode){
        tab=current=new BrowserTab(new WebView(),null);tabs.add(tab);
        tab.pageUrl=tab.committedUrl=tab.completedRestoreUrl=PRIOR;
        tab.web.mode=mode;
        if(commitHistoryNavigation(tab,tab.web,PAGE)||!PRIOR.equals(tab.committedUrl)||!prefs.isEmpty())
            throw new AssertionError("unconfirmed history navigation replaced a completed page");
    }
    void checkHistory(String mode,String scenario)throws Exception{
        CookieManager.mode="normal";CookieManager.attempts=0;
        boolean hidden=scenario.startsWith("private"),cached=scenario.endsWith("cache");
        boolean named=scenario.equals("named");
        boolean exact=mode.equals("title")||mode.equals("liveTitle");
        tab=new BrowserTab(new WebView(),hidden?"private":null);
        tabs.add(tab);current=tab;tab.pageUrl=PAGE;tab.completedRestoreUrl=PRIOR;tab.manualCheckpoint=true;
        if(!cached)onPageCommitVisible(tab.web,PAGE);
        if(named)onReceivedTitle(tab.web,"Chapter");
        tab.web.mode=mode;
        onPageFinished(tab.web,PAGE);
        JSONArray saved=storedPages("tabs"),visits=storedPages("history");
        if(hidden){
            if(saved.length()!=0||visits.length()!=0||CookieManager.attempts!=0||(!cached&&tab.web.snapshots!=0))
                throw new AssertionError("private completion touched regular state");
            if(cached&&!exact&&tab.committedUrl!=null)throw new AssertionError("unconfirmed private location");
            return;
        }
        if(cached&&!exact){
            if(tab.committedUrl!=null||!PRIOR.equals(saved.getString(0))||!tab.manualCheckpoint||visits.length()!=0)
                throw new AssertionError("cache finish promoted an unconfirmed location");
            // A later matching observation can establish a new visit. The
            // unavailable snapshot itself must neither retry nor navigate.
            if(tab.web.snapshots!=1)throw new AssertionError("unexpected retries");
            tab.web.mode="normal";onPageFinished(tab.web,PAGE);
            saved=storedPages("tabs");visits=storedPages("history");
        }
        String expected=named||cached&&!exact?"Chapter":PAGE;
        if(!PAGE.equals(saved.getString(0))||tab.manualCheckpoint||visits.length()!=1||
           !PAGE.equals(visits.getJSONObject(0).getString("url"))||!expected.equals(visits.getJSONObject(0).getString("title")))
            throw new AssertionError("lost committed location or invented a title");
    }
    void check(String mode,String scenario)throws Exception{
        CookieManager.mode=mode;CookieManager.attempts=0;
        boolean hidden=scenario.equals("private"),failed=scenario.equals("failed"),background=scenario.equals("background");
        tab=new BrowserTab(new WebView(),hidden?"private":null);
        tabs.add(tab);current=tab;tab.pageUrl=PAGE;tab.completedRestoreUrl=PRIOR;tab.manualCheckpoint=true;
        if(!scenario.equals("cached"))commitNewBrowserLocation(tab,PAGE);
        if(failed)tab.failures.response(PAGE,PAGE,"GET",BrowserNavigationPolicy.FailureKind.NETWORK,0,100);
        if(background){current=new BrowserTab(new WebView(),null);tabs.add(current);}
        if(scenario.equals("closed"))tabs.clear();
        onPageFinished(tab.web,scenario.equals("stale")?PRIOR:PAGE);
        if(tabs.isEmpty()||scenario.equals("stale")){
            if(!prefs.isEmpty()||CookieManager.attempts!=0||strip!=0||toolbar!=0)throw new AssertionError("retired callback");
            return;
        }
        if(strip!=1||toolbar!=(background?0:failed?2:1)||icons!=(hidden?0:1)||CookieManager.attempts!=(hidden?0:1))
            throw new AssertionError("unrefreshed tab or wrong cookie scope");
        JSONArray saved=storedPages("tabs"),visits=storedPages("history");
        if(hidden){
            if(saved.length()!=0||visits.length()!=0)throw new AssertionError("private entry retained");
            return;
        }
        if(failed){
            if(!PRIOR.equals(saved.getString(0))||!tab.manualCheckpoint||visits.length()!=0)
                throw new AssertionError("failed page overwrote recovery");
            return;
        }
        if(!PAGE.equals(saved.getString(0))||tab.manualCheckpoint||tab.visitPending||visits.length()!=1||
           !PAGE.equals(visits.getJSONObject(0).getString("url"))||!"Chapter".equals(visits.getJSONObject(0).getString("title")))
            throw new AssertionError("finish lost the page, title or restore point");
        String visit=tab.historyVisitKey;
        onPageFinished(tab.web,PAGE);
        if(visit==null||!visit.equals(tab.historyVisitKey)||!visits.toString().equals(getString("history","")))
            throw new AssertionError("new visit for a repeated finish");
    }
    public static void main(String[] args)throws Exception{
        List<String> failures=new ArrayList<>();
        for(boolean earlier:List.of(true,false))
            try{new PageFinish().checkSameAddressHistory(earlier);}
            catch(AssertionError problem){failures.add(problem.getMessage());}
        for(String mode:List.of("liveUrl","liveTitle","recheck","mismatch"))
            for(String scenario:List.of("update","clear","erased","replaced"))
                try{new PageFinish().checkLateTitle(mode,scenario);}
                catch(IllegalStateException|AssertionError problem){failures.add(mode+" "+scenario+": "+problem.getMessage());}
        for(String mode:List.of("snapshot","cursor","address","empty","absent","mismatch"))
            try{new PageFinish().checkHistoryMove(mode);}
            catch(IllegalStateException|AssertionError problem){failures.add(mode+" history: "+problem.getMessage());}
        for(String mode:List.of("snapshot","cursor","address","title","liveTitle","empty","absent","mismatch"))
            for(String scenario:List.of("visual","named","cache","private","private-cache"))
                try{new PageFinish().checkHistory(mode,scenario);}
                catch(IllegalStateException|AssertionError problem){failures.add(mode+" "+scenario+": "+problem.getMessage());}
        for(String mode:List.of("normal","provider","flush"))
            for(String scenario:List.of("active","cached","background","private","failed","closed","stale"))
                try{new PageFinish().check(mode,scenario);}
                catch(IllegalStateException|AssertionError problem){failures.add(mode+" "+scenario+": "+problem.getMessage());}
        if(!failures.isEmpty())throw new AssertionError(failures.toString());
    }
}
""", *(SRC.with_name(name+".java") for name in ("BrowserNavigationPolicy", "TorAddressPolicy", "TorRoutePolicy", "BrowserScriptDialogGate", "BrowserRendererEvidence")))


def test_browser_shutdown_retires_each_view_even_when_the_provider_stops(tmp_path):
    source = SRC.read_text(encoding="utf-8")
    stop = source[source.index("@Override protected void onStop()"):source.index("@Override protected void onResume()")]
    stop += source[source.index("private static void flushRegularCookies()"):source.index("@Override protected void onSaveInstanceState(")]
    destroy = source[source.index("@Override protected void onDestroy()"):source.index("private void releasePrivate(")]
    close = area(source, "public void onCloseWindow(WebView web){", "}")
    run_json_fixture(tmp_path, "BrowserShutdown", """
import java.util.*;
class Host {
    int stops,destroys;
    protected void onStop(){stops++;}
    protected void onDestroy(){destroys++;}
}
class BrowserShutdown extends Host {
    static class android {
        static class util {static class Log {static void w(String tag,String message){}}}
        static class view {static class ViewGroup {
            void removeView(WebView web){web.parent=null;}
        }}
    }
    static String mode;
    static class CookieManager {
        static int attempts;
        static CookieManager getInstance(){
            attempts++;
            if(mode.equals("provider"))throw new IllegalStateException("Provider stopped");
            return new CookieManager();
        }
        void flush(){if(mode.equals("flush"))throw new IllegalStateException("Flush unavailable");}
    }
    class WebView {
        android.view.ViewGroup parent=new android.view.ViewGroup();
        int stops,destroys,detached;
        boolean first;
        Object getParent(){return parent;}
        void stopLoading(){
            stops++;
            if(first&&mode.equals("closeCallback")){
                BrowserTab tab=firstTab;
""" + close + """
            }
            if(first&&mode.equals("stop"))throw new IllegalStateException("View already stopped");
        }
        void destroy(){destroys++;if(first&&mode.equals("destroy"))throw new IllegalStateException("View already gone");}
    }
    class BrowserTab {
        WebView web=new WebView();
        String privateProfile;
        int releases;
        boolean popup=true;
    }
    static class Pool {
        int ends;
        void shutdown(){ends++;}
        void shutdownNow(){ends++;}
    }
    List<BrowserShutdown> openBrowsers=new ArrayList<>(List.of(this));
    List<BrowserTab> tabs=new ArrayList<>(),regularSelectionOrder=new ArrayList<>();
    BrowserShutdown activeBrowser=this,protection=this,workerShield=this;
    BrowserTab firstTab=new BrowserTab(),sibling=new BrowserTab();
    Object shieldObserver,pendingArchive=new Object(),pendingSavedCopy=new Object(),homeWallpaper=new Object();
    Pool vaultArchiveIo=new Pool(),appearanceIo=new Pool(),downloadReadbackIo=new Pool(),filePickerMetadataIo=new Pool();
    Object pendingScriptDialog,pendingFileUpload,filePickerInFlight,pendingOfflineArchive;
    void finishOfflineArchive(Object request){}
    void finishScriptDialog(Object request,boolean approve){}
    void finishFileUpload(Object request,Object files){}
    static class Fullscreen {boolean end(){return false;}}
    final Fullscreen fullscreenMedia=new Fullscreen();
    int active=0,closures,saves;
    void finishSiteRequest(boolean grant){if(grant)throw new AssertionError();}
    void removeObserver(Object o){}
    void detach(WebView web,String profile){web.detached++;}
    void invalidateCosmetic(WebView web){}
    void persistTabs(){if(tabs.size()!=2)throw new AssertionError("Wrong saved session");saves++;}
    void closeTab(int i){closures++;}
    void releasePrivate(BrowserTab tab){tab.releases++;}
""" + stop + destroy + """
    void check(String failure){
        mode=failure;CookieManager.attempts=0;
        firstTab.privateProfile="synthetic";firstTab.web.first=true;
        tabs.add(firstTab);tabs.add(sibling);regularSelectionOrder.add(sibling);
        onStop();onDestroy();
        if(stops!=1||destroys!=1||saves!=1||CookieManager.attempts!=1||closures!=0||activeBrowser!=null||
           !openBrowsers.isEmpty()||!tabs.isEmpty()||!regularSelectionOrder.isEmpty()||
           pendingArchive!=null||pendingSavedCopy!=null||
           vaultArchiveIo.ends!=1||appearanceIo.ends!=1||downloadReadbackIo.ends!=1||filePickerMetadataIo.ends!=1)
            throw new AssertionError("Incomplete shutdown");
        for(BrowserTab tab:List.of(firstTab,sibling)){
            WebView web=tab.web;
            if(web.parent!=null||web.stops!=1||web.destroys!=1||web.detached!=1||tab.releases!=1)
                throw new AssertionError("Incomplete or repeated view cleanup");
        }
    }
    public static void main(String[] args){
        List<String> failed=new ArrayList<>();
        for(String mode:List.of("normal","provider","flush","stop","destroy","closeCallback")){
            try{new BrowserShutdown().check(mode);}
            catch(IllegalStateException|AssertionError failure){failed.add(mode+": "+failure.getMessage());}
        }
        if(!failed.isEmpty())throw new AssertionError(failed.toString());
    }
}
""")


def test_clear_history_confirms_over_the_same_filtered_library(tmp_path):
    source = SRC.read_text(encoding="utf-8")
    rows = area(source, "private void showEntryList(", "private void confirmClearBrowserHistory(")
    assert 'builder.setPositiveButton("Clear history",null)' in rows
    assert rows.index("dialog.show();") < rows.index("if(!bookmarks)dialog.getButton(AlertDialog.BUTTON_POSITIVE)") < rows.index("confirmClearBrowserHistory(dialog,render)")
    start = source.index("private void confirmClearBrowserHistory(")
    confirm = source[start:source.index("private void confirmRemoveSavedPage(", start)]
    assert "showEntryList(" not in confirm and "outside the current filter" in confirm
    run_json_fixture(tmp_path, "HistoryPrompt", """
class HistoryPrompt {
    static final String START="about:blank";
    interface Click { void run(Object d,int w); }
    interface Dismiss { void run(Object d); }
    static class AlertDialog {
        boolean visible=true;
        boolean isShowing(){return visible;}
        void dismiss(){visible=false;}
        static class Builder {
            HistoryPrompt owner;
            Builder(HistoryPrompt app){owner=app;}
            Builder setTitle(String text){return this;}
            Builder setMessage(String text){return this;}
            Builder setPositiveButton(String label,Click yes){owner.approve=yes;return this;}
            Builder setNegativeButton(String label,Click no){owner.cancel=no;return this;}
            Builder setOnDismissListener(Dismiss listener){owner.dismissed=listener;return this;}
            void show(){}
        }
    }
    class BrowserTab {String privateProfile,pageUrl="https://reader.example.test/";}
    BrowserTab tab=new BrowserTab();
    BrowserTab current(){return tab;}
    int active,writes,redraws;
    boolean success=true;
    String result;
    Click approve,cancel;
    Dismiss dismissed;
    HistoryPrompt browserPrefs=this;
    HistoryPrompt edit(){return this;}
    HistoryPrompt remove(String key){
        if(!"history".equals(key))throw new AssertionError("Wrong store");
        return this;
    }
    boolean commit(){writes++;return success;}
    void notice(String text){result=text;}
    void showTab(int i){throw new AssertionError("Unexpected navigation");}
""" + confirm + """
    void check(String mode){
        AlertDialog library=new AlertDialog();
        confirmClearBrowserHistory(library,()->redraws++);
        if(!library.visible||writes!=0||approve==null)throw new AssertionError("Prompt dismissed library");
        if(mode.equals("closed"))library.dismiss();
        if(mode.endsWith("private"))tab.privateProfile="isolated";
        if(mode.endsWith("retired"))tab=null;
        if(mode.equals("failed"))success=false;
        if(mode.startsWith("cancel")){if(cancel!=null)cancel.run(null,0);}
        else if(!mode.startsWith("back"))approve.run(null,0);
        if(dismissed!=null)dismissed.run(null);
        boolean clear=mode.equals("clear"),failed=mode.equals("failed");
        boolean detached=mode.equals("closed")||mode.endsWith("retired")||mode.endsWith("private");
        if(writes!=(clear||failed?1:0)||redraws!=(clear?1:0)||library.visible==detached||
            "History cleared".equals(result)!=clear)throw new AssertionError(mode);
    }
    public static void main(String[] args){
        for(String mode:new String[]{"clear","failed","cancel","back","closed","retired","private","cancel-retired","back-private"})
            new HistoryPrompt().check(mode);
    }
}
""")


def test_history_visit_selector_uses_the_reviewed_visit_not_just_the_address(tmp_path):
    source = SRC.read_text(encoding="utf-8")
    start = source.index("private static int selectedHistoryVisit(")
    selector = source[start:source.index("private void editBookmark(", start)]
    run_json_fixture(tmp_path, "HistorySelection", """
import org.json.*;
class HistorySelection {
""" + selector + """
    static final String URL="https://reader.example.test/search?q=olive+oil";
    static JSONObject row(String key,long at)throws Exception{
        JSONObject item=new JSONObject().put("url",URL).put("at",at);
        if(key!=null)item.put("visit_key",key);
        return item;
    }
    static void expect(int expected,JSONObject selected,JSONObject... rows)throws Exception{
        int actual=selectedHistoryVisit(new JSONArray(java.util.Arrays.asList(rows)),selected,URL);
        if(actual!=expected)throw new AssertionError("Expected "+expected+"; got "+actual);
    }
    public static void main(String[] args)throws Exception{
        JSONObject selected=row("visit",10), newer=row("next",20), legacy=row(null,1);
        JSONObject other=row("visit",10).put("url",URL+"&page=2");
        expect(0,selected,row("visit",10).put("title","Updated"));
        expect(1,selected,newer,selected,other);
        expect(-1,selected,newer,other);
        expect(-1,selected,selected,selected);
        expect(-1,selected);
        expect(0,legacy,row(null,1));
        expect(-1,legacy,row(null,2));
        expect(-1,legacy,row("next",1));
    }
}
""")


def test_home_appearance_completions_preserve_editing_then_refresh_only_the_same_home(tmp_path):
    """Only UI callbacks run: opaque tokens stand for finished work, no files or images."""
    source = SRC.read_text(encoding="utf-8")
    def callback(start, end):
        return area(area(source, start, end), "runOnUiThread(()->{", "});")

    load = callback("private void loadHomeWallpaper()", "private void showHomeAppearance()")
    reset = callback("private void showHomeAppearance()", "private void importHomeWallpaper(")
    imported = callback("private void importHomeWallpaper(", "private String entryHost(")
    focus = area(source, "address.setOnFocusChangeListener((view,focused)->{", "});")
    end = source[source.index("private void endAddressFocus()"):source.index("private void setAddressText(")]
    invalidate = source[source.index("private void invalidateHomePreviews()"):source.index("private void showTabSwitcher()")]
    apply = source[source.index("private void setHomeWallpaper("):source.index("private void loadHomeWallpaper()")]
    run_json_fixture(tmp_path, "HomeAppearance", """
import java.util.*;
class HomeAppearance {
    static final String START="about:blank";
    static class android {static class graphics {static class Bitmap {}}}
    static class View {static final int VISIBLE=0,GONE=8;}
    static class BrowserTab {
        String pageUrl=START,privateProfile,previewUrl=START;
        Object preview=new Object();
        boolean rendererRecovery;
        BrowserTab addressDraft=this;
        int anchor,extent;
        void selection(int a,int b){anchor=a;extent=b;}
    }
    HomeAppearance address=this,root=this,go=this,reload=this,status=this;
    BrowserTab home=new BrowserTab(),sibling=new BrowserTab(),addressEditingTab;
    BrowserTab[] tabs={home,sibling};
    int active,rebuilds;
    boolean editing,homePreviewNeedsRebuild,finishing,destroyed;
    android.graphics.Bitmap homeWallpaper=new android.graphics.Bitmap(),mounted=homeWallpaper;
    ArrayList<Runnable> posted=new ArrayList<>();
    void post(Runnable action){posted.add(action);}
    void drain(){for(Runnable action:List.copyOf(posted))action.run();posted.clear();}
    boolean isFinishing(){return finishing;}
    boolean isDestroyed(){return destroyed;}
    boolean hasFocus(){return editing;}
    BrowserTab current(){return tabs[active];}
    int getSelectionStart(){return 2;}
    int getSelectionEnd(){return 6;}
    void setVisibility(int v){}
    void refreshToolbar(){}
    void notice(String text){}
    void beginAddressEdit(BrowserTab tab){addressEditingTab=tab;}
    void showTab(int index){
        if(editing||current()!=home||index!=0||home.privateProfile!=null||home.rendererRecovery||
           !START.equals(home.pageUrl)||finishing||destroyed)throw new AssertionError("interrupted or unrelated surface");
        mounted=homeWallpaper;homePreviewNeedsRebuild=false;rebuilds++;
    }
""" + end + invalidate + apply + """
    void focus(boolean focused){editing=focused;
""" + focus + """
    }
    void complete(String action,android.graphics.Bitmap selected){
        if(action.equals("load")){
""" + load + """
        }else if(action.equals("reset")){
""" + reset + """
        }else{
""" + imported + """
        }
    }
    void check(String action,String scenario){
        if(scenario.equals("private"))home.privateProfile="synthetic";
        if(scenario.equals("stopped"))home.rendererRecovery=true;
        boolean edit=!List.of("idle","private","stopped").contains(scenario);
        if(edit)focus(true);
        android.graphics.Bitmap selected=action.equals("reset")?null:new android.graphics.Bitmap();
        complete(action,selected);
        if(homeWallpaper!=selected||home.preview!=null||sibling.preview!=null)throw new AssertionError("stale appearance");
        if(edit){
            if(rebuilds!=0||addressEditingTab!=home)throw new AssertionError("editor lost");
            focus(false);
            if(home.anchor!=2||home.extent!=6||addressEditingTab!=null)throw new AssertionError("selection lost");
            if(scenario.equals("switch"))active=1;
            if(scenario.equals("navigate"))home.pageUrl="https://reader.example.test/";
            if(scenario.equals("finish"))finishing=true;
            if(scenario.equals("destroy"))destroyed=true;
            if(scenario.equals("refocus")){focus(true);drain();focus(false);}
        }
        drain();
        boolean expected=List.of("idle","blur","refocus").contains(scenario);
        if(rebuilds!=(expected?1:0)||expected&&mounted!=selected)throw new AssertionError("wrong deferred refresh");
    }
    public static void main(String[] args){
        List<String> failures=new ArrayList<>();
        for(String action:List.of("load","reset","import"))
            for(String scenario:List.of("idle","blur","refocus","switch","navigate","finish","destroy","private","stopped"))
                try{new HomeAppearance().check(action,scenario);}
                catch(AssertionError e){failures.add(action+" "+scenario+": "+e.getMessage());}
        if(!failures.isEmpty())throw new AssertionError(failures.toString());
    }
}
""")


def test_home_thumbnails_expire_on_visible_content_changes_not_on_a_failed_save(tmp_path):
    source = SRC.read_text(encoding="utf-8")
    capture = area(source, "private void captureTabPreview(", "private void invalidateHomePreviews()")
    gate = capture[capture.index("boolean home="):capture.index("if(!home&&(")]
    start = source.index("private void invalidateHomePreviews()")
    invalidate = source[start:source.index("private void showTabSwitcher()", start)]
    start = source.index("private boolean saveBookmark(")
    save = source[start:source.index("private void showSavedPages()", start)]
    home = area(source, "private View createNativeHome()", "private void addShortcutGrid(")
    assert home.index("addShortcutGrid(body,wallpaper)") < home.index("if(!privateHome)homePreviewNeedsRebuild=false;")
    assert "invalidateHomePreviews();" in area(source, "private void rememberBookmarkIcon(", "private android.util.AtomicFile wallpaperFile()")
    assert "invalidateHomePreviews();" in area(source, "private void setHomeWallpaper(", "private void loadHomeWallpaper()")
    assert "invalidateHomePreviews();" in area(source, "private void chooseSearchProvider()", "private LinearLayout browserActionPanel()")
    remove = area(source, "private void confirmRemoveSavedPage(", "private static int selectedHistoryVisit(")
    assert remove.index(".commit()") < remove.index("if(!history)invalidateHomePreviews();")
    edit = area(source, "private void editBookmark(", "private void editBookmarkFromLibrary(")
    assert edit.index(".commit()") < edit.index("invalidateHomePreviews();")
    run_json_fixture(tmp_path, "HomeThumbnails", """
import org.json.*;
class HomeThumbnails {
    static final String START="about:blank", URL="https://reader.example.test/";
    class BrowserTab {
        String pageUrl,previewUrl,committedUrl,preview="old";
        BrowserTab(String url){pageUrl=previewUrl=committedUrl=url;}
    }
    BrowserTab home=new BrowserTab(START),sibling=new BrowserTab(START),web=new BrowserTab(URL);
    BrowserTab[] tabs={home,sibling,web};
    boolean homePreviewNeedsRebuild,accepted;
    HomeThumbnails browserPrefs=this,address=this;
    BrowserTab current(){return web;}
    boolean hasFocus(){return false;}
    String getString(String key,String fallback){return fallback;}
    HomeThumbnails edit(){return this;}
    HomeThumbnails putString(String key,String text){return this;}
    boolean commit(){return accepted;}
    void notice(String text){}
    String currentBookmarkIcon(BrowserTab tab,String url){return "";}
    String safeSessionUrl(String url){return url;}
""" + invalidate + save + """
    void capture(BrowserTab tab){
""" + gate + """
        tab.preview="fresh";tab.previewUrl=tab.pageUrl;
    }
    void check(){
        if(saveBookmark(URL,"Book")||home.preview==null||sibling.preview==null||homePreviewNeedsRebuild)
            throw new AssertionError("Rejected save discarded current previews");
        accepted=true;
        if(!saveBookmark(URL,"Book"))throw new AssertionError("Save failed");
        capture(home);
        if(home.preview!=null||home.previewUrl!=null||sibling.preview!=null||sibling.previewUrl!=null)
            throw new AssertionError("Stale shortcuts remain visible or were recaptured");
        if(!"old".equals(web.preview)||!URL.equals(web.previewUrl))
            throw new AssertionError("Unrelated web preview changed");
        homePreviewNeedsRebuild=false;capture(home);
        if(!"fresh".equals(home.preview)||!START.equals(home.previewUrl))
            throw new AssertionError("Rebuilt Home no longer captures a preview");
    }
    public static void main(String[] args){new HomeThumbnails().check();}
}
""")


def test_save_bookmark_never_evicts_or_overwrites_an_existing_shortcut(tmp_path):
    source = SRC.read_text(encoding="utf-8")
    start = source.index("private boolean saveBookmark(")
    save = source[start:source.index("private void showSavedPages()", start)]
    run_json_fixture(tmp_path, "BookmarkSave", """
import org.json.*;
class BookmarkSave {
    static final String START="about:blank", BASE="https://reader.example.test/book?page=";
    BookmarkSave browserPrefs=this;
    String saved,message;
    int writes,invalidations,icons;
    String getString(String key,String fallback){return saved;}
    BookmarkSave edit(){return this;}
    BookmarkSave putString(String key,String text){saved=text;return this;}
    boolean commit(){writes++;return true;}
    String safeSessionUrl(String url){return url;}
    Object current(){return this;}
    String currentBookmarkIcon(Object tab,String url){icons++;return "new";}
    void invalidateHomePreviews(){invalidations++;}
    void notice(String text){message=text;}
""" + save + """
    void check(JSONArray rows,int page,boolean accept)throws Exception{
        String before=saved=rows.toString();
        if(saveBookmark(BASE+page,"Generated title")!=accept||writes!=(accept?1:0)||
           icons!=writes||invalidations!=writes||message==null||"Bookmark saved".equals(message)!=accept)
            throw new AssertionError("Unexpected save result at "+rows.length()+" entries, page "+page);
        if(!accept){
            if(!saved.equals(before))throw new AssertionError("Changed an existing entry");
            return;
        }
        JSONArray result=new JSONArray(saved),tail=new JSONArray();
        for(int i=1;i<result.length();i++)tail.put(result.opt(i));
        if(!(BASE+page).equals(result.getJSONObject(0).getString("url"))||!tail.toString().equals(before))
            throw new AssertionError("Existing entries lost or reordered");
    }
    public static void main(String[] args)throws Exception{
        JSONArray rows=new JSONArray();
        for(int i=0;i<99;i++)rows.put(new JSONObject().put("url",BASE+i).put("title","Custom "+i).put("icon_png","old"));
        new BookmarkSave().check(rows,99,true);
        new BookmarkSave().check(rows,98,false);
        rows.put(new JSONObject().put("url",BASE+99));
        new BookmarkSave().check(rows,100,false);
        new BookmarkSave().check(rows,99,false);
        new BookmarkSave().check(rows.put("legacy"),101,false);
        new BookmarkSave().check(new JSONArray().put(JSONObject.NULL).put("legacy"),1,true);
    }
}
""")


def test_bookmark_remove_confirmation_requires_one_unchanged_reviewed_destination(tmp_path):
    source = SRC.read_text(encoding="utf-8")
    start = source.index("private void confirmRemoveSavedPage(")
    remove = source[start:source.index("private void editBookmark(", start)]
    start = source.index("private String entryTitle(")
    title = source[start:source.index("private String entrySubtitle(", start)]
    run_json_fixture(tmp_path, "BookmarkRemoval", """
import org.json.*;
class BookmarkRemoval {
    static final String A="https://reader.example.test/book?page=1",
        B="https://reader.example.test/book?page=2",START="about:blank";
    String pageUrl=B,privateProfile,saved,feedback;
    int active,writes,invalidated,refreshed;
    interface Click { void run(Object d,int w); }
    Click approve;
    static class AlertDialog {
        static class Builder {
            BookmarkRemoval owner;
            Builder(BookmarkRemoval owner){this.owner=owner;}
            Builder setTitle(String text){return this;}
            Builder setMessage(String text){return this;}
            Builder setPositiveButton(String label,Click yes){owner.approve=yes;return this;}
            Builder setNegativeButton(String label,Click no){return this;}
            void show(){}
        }
    }
    BookmarkRemoval browserPrefs=this;
    BookmarkRemoval current(){return this;}
    BookmarkRemoval edit(){return this;}
    BookmarkRemoval putString(String key,String text){saved=text;return this;}
    boolean commit(){writes++;return true;}
    void invalidateHomePreviews(){invalidated++;}
    void showTab(int i){throw new AssertionError("Unexpected navigation");}
    void notice(String text){feedback=text;}
    String entryHost(String url){return "reader.example.test";}
    JSONArray storedPages(String key)throws Exception{return new JSONArray(saved);}
""" + title + remove + """
    void check(JSONArray rows,boolean accepted)throws Exception{
        JSONObject selected=new JSONObject().put("url",A).put("title","One");
        saved=new JSONArray().put(selected).toString();
        confirmRemoveSavedPage("bookmarks",A,"One",null,()->refreshed++);
        String before=rows.toString();saved=before;
        approve.run(null,0);
        if(writes!=(accepted?1:0)||invalidated!=writes||refreshed!=1||accepted!="Page removed".equals(feedback))
            throw new AssertionError("Incorrect confirmation outcome for "+before);
        if(!accepted&&!before.equals(saved))throw new AssertionError("Replaced a changed bookmark");
        if(accepted&&!saved.equals(new JSONArray().put(rows.getJSONObject(0)).toString()))
            throw new AssertionError("Wrong bookmark removed");
    }
    public static void main(String[] args)throws Exception{
        JSONObject first=new JSONObject().put("url",A).put("title","One");
        JSONObject other=new JSONObject().put("url",B).put("title","One").put("icon_png","kept");
        JSONObject renamed=new JSONObject().put("url",A).put("title","Different");
        new BookmarkRemoval().check(new JSONArray().put(other).put(first.put("icon_png","updated")),true);
        new BookmarkRemoval().check(new JSONArray().put(other),false);
        new BookmarkRemoval().check(new JSONArray().put(renamed).put(other),false);
        new BookmarkRemoval().check(new JSONArray().put(first).put(other).put(first),false);
        new BookmarkRemoval().check(new JSONArray().put(first).put(other).put(renamed),false);
        new BookmarkRemoval().check(new JSONArray().put(renamed).put(other).put(first),false);
    }
}
""")


def test_bookmark_edit_does_not_replace_another_saved_destination(tmp_path):
    source = SRC.read_text(encoding="utf-8")
    edit = area(source, "private void editBookmark(", "private void refreshOpenTabShields()")
    start = edit.index('JSONArray entries=storedPages("bookmarks");')
    assert edit.index("current().privateProfile!=null", edit.index("setOnShowListener")) < start
    assert edit.index("String url=safeSessionUrl(raw)") < start
    save = edit[start:edit.index('dialog.dismiss();notice("Bookmark updated")', start)]
    run_json_fixture(tmp_path, "BookmarkSelection", """
import org.json.*;
class BookmarkSelection {
    static final String A="https://reader.example.test/book?page=1",
        B="https://reader.example.test/book?page=2", C="https://reader.example.test/book?page=3";
    String saved, error;
    int writes;
    BookmarkSelection link=this, title=this, browserPrefs=this;
    void setError(String text){error=text;}
    void notice(String text){error=text;}
    String getText(){return "Revised";}
    String entryHost(String url){return "reader.example.test";}
    String entryTitle(JSONObject row,String url){return row.optString("title");}
    JSONArray storedPages(String key)throws Exception{return new JSONArray(saved);}
    BookmarkSelection edit(){return this;}
    BookmarkSelection putString(String key,String text){saved=text;return this;}
    boolean commit(){writes++;return true;}
    void save(String url)throws Exception{
        String original=A, name="One";
""" + save + """
    }
    void check(JSONArray rows,String destination,boolean accepted)throws Exception{
        String before=rows.toString();saved=before;error=null;writes=0;
        save(destination);
        if(!accepted){
            if(writes!=0||error==null||!before.equals(saved))throw new AssertionError("Unexpected overwrite");
            return;
        }
        JSONArray result=new JSONArray(saved);
        JSONObject edited=result.getJSONObject(0);
        if(writes!=1||error!=null||result.length()!=rows.length()||
           !destination.equals(edited.getString("url"))||!"Revised".equals(edited.getString("title"))||
           !rows.getJSONObject(1).toString().equals(result.getJSONObject(1).toString()))
            throw new AssertionError("Edited a different row");
        if(destination.equals(A)?edited.optInt("url_format")!=1||!edited.has("icon_png"):
            edited.optInt("url_format")!=2||edited.has("icon_png"))throw new AssertionError("Wrong link metadata");
    }
    public static void main(String[] args)throws Exception{
        BookmarkSelection edit=new BookmarkSelection();
        JSONObject first=new JSONObject().put("url",A).put("title","One").put("url_format",1).put("icon_png","icon");
        JSONObject other=new JSONObject().put("url",B).put("title","Two");
        JSONArray both=new JSONArray().put(first).put(other);
        edit.check(both,B,false);
        edit.check(new JSONArray().put(other).put(first),B,false);
        edit.check(both,C,true);
        edit.check(both,A,true);
        edit.check(new JSONArray().put(other),C,false);
        edit.check(new JSONArray().put(first).put(first),C,false);
        first.put("title","Updated elsewhere");
        edit.check(both,C,false);
    }
}
""")


def test_edit_returns_focus_and_position_only_to_the_live_unchanged_bookmarks_filter(tmp_path):
    source = SRC.read_text(encoding="utf-8")
    editor = area(source, "private void editBookmark(", "private void editBookmarkFromLibrary(")
    assert 'editBookmark(original,name,null);' in editor
    assert 'resumeList==null?()->showEntryList("bookmarks","Saved bookmarks"):resumeList' in editor
    assert 'setNegativeButton("Cancel",(d,w)->refresh.run())' in editor
    assert 'dialog.setOnCancelListener(ignored->resumeList.run())' in editor
    assert '"bookmarks",original,name,null,refresh)' in editor
    assert "refresh.run();" in editor.split('notice("Bookmark updated");', 1)[1]
    rows = area(source, "private void showEntryList(", "private void confirmClearBrowserHistory(")
    assert 'builder.setPositiveButton("Add link",null)' in rows
    button = "else dialog.getButton(AlertDialog.BUTTON_POSITIVE).setOnClickListener(v->"
    assert rows.index("dialog.show();") < rows.index(button)
    add_action = area(rows, button, ");").strip()
    assert add_action.startswith("addHomeBookmark(dialog,")
    add = area(source, "private void addHomeBookmark(", "private void bookmarkCurrent()")
    assert add.index("library!=null&&!library.isShowing()") < add.index("if(saveBookmark(url,title))")
    assert "if(saveBookmark(url,title)){dialog.dismiss();showTab(active);onSaved.run();}" in add
    start = source.index("private void editBookmarkFromLibrary(")
    resume = source[start:source.index("/** Policy changes", start)]
    assert "browserPrefs" not in resume and "showEntryList(" not in resume
    run_json_fixture(tmp_path, "BookmarkFocus", """
class BookmarkFocus {
    Runnable resume,queued;
    int redraws=0;
    String privateProfile;
    BookmarkFocus current(){return this;}
    void editBookmark(String url,String title,Runnable done){resume=done;}
    void addHomeBookmark(AlertDialog library,Runnable done){resume=done;}
    class AlertDialog {
        boolean visible=true;
        boolean isShowing(){return visible;}
        void dismiss(){visible=false;}
    }
    class EditText {
        String text="reader book";
        boolean active;
        int a=2,b=7;
        String getText(){return text;}
        boolean hasFocus(){return active;}
        void requestFocus(){active=true;}
        int getSelectionStart(){return a;}
        int getSelectionEnd(){return b;}
        int length(){return text.length();}
        void setSelection(int start,int end){a=start;b=end;}
    }
    class ScrollView {
        int y=240;
        int getScrollY(){return y;}
        void post(Runnable action){queued=action;}
        void scrollTo(int x,int value){y=value;}
    }
""" + resume + """
    void check(String mode,boolean adding){
        AlertDialog dialog=new AlertDialog();EditText search=new EditText();ScrollView scroll=new ScrollView();
        boolean focused=!mode.equals("passive");search.active=focused;
        Runnable render=()->redraws++;
        if(adding)""" + add_action + """;
        else editBookmarkFromLibrary("https://reader.example.test/book","Book",dialog,search,scroll,render);
        search.active=false;search.a=search.b=scroll.y=0;
        if(mode.equals("closed"))dialog.dismiss();
        if(mode.equals("private"))privateProfile="private";
        resume.run();
        if(mode.equals("retyped"))search.text="new";
        if(mode.equals("later"))dialog.dismiss();
        if(queued!=null)queued.run();
        boolean restore=mode.equals("focused")||mode.equals("passive");
        boolean detached=mode.equals("private")||mode.equals("closed");
        if(redraws!=(detached?0:1)||search.active!=(restore&&focused)||search.a!=(restore?2:0)||
           search.b!=(restore?7:0)||scroll.y!=(restore?240:0)||detached&&dialog.visible)
            throw new AssertionError((adding?"add ":"edit ")+mode);
    }
    public static void main(String[] args){
        for(String mode:new String[]{"focused","passive","closed","private","retyped","later"}){
            new BookmarkFocus().check(mode,false);
            new BookmarkFocus().check(mode,true);
        }
    }
}
""")


def test_save_page_in_bookmarks_is_bound_to_the_reviewed_page_and_can_only_save_public_pages():
    source = SRC.read_text(encoding="utf-8")
    actions = area(source, 'setTitle("Browsing library")', "AlertDialog dialog=builder.create();")
    assert "BrowserTab reviewed=current();" in actions and "String page=currentCommittedPageLink();" in actions
    assert "reviewed.privateProfile==null&&!START.equals(safeSessionUrl(page))" in actions
    assert actions.index("long epoch=reviewed.navigationEpoch;") < actions.index('setNeutralButton("Save page"')
    guard = "current()!=reviewed||reviewed.navigationEpoch!=epoch||!page.equals(currentCommittedPageLink())"
    assert actions.index(guard) < actions.index("return;") < actions.index("bookmarkCurrent();")


def test_failed_navigation_preserves_the_previous_safe_checkpoint():
    source = SRC.read_text(encoding="utf-8")
    commit = area(source, "private void commitNewBrowserLocation(", "private static BrowserNavigationPolicy.FailureKind")
    assert "tab.priorSavedUrl=tab.savedUrl;" in commit
    failure = area(source, "private void applyNavigationFailure(", "private void actOnNavigationFailure()")
    assert "if(evidence.url.equals(tab.committedUrl))tab.savedUrl=tab.priorSavedUrl;" in failure
    assert "tab.committedUrl=null;" in failure and "persistTabs();" in failure
    assert "tab.savedUrl=START" not in failure and "tab.savedUrl=evidence.url" not in failure
