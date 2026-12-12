"""Browser history/session ownership contracts; physical Android remains separate."""
from pathlib import Path


SRC = (Path(__file__).resolve().parents[1] /
       "android/app/src/main/java/com/asterion/control/BrowserActivity.java")


def area(source, start, end):
    return source.split(start, 1)[1].split(end, 1)[0]


def test_history_metadata_never_recreates_an_erased_or_other_tabs_visit():
    source = SRC.read_text(encoding="utf-8")
    title_callback = area(source, "public void onReceivedTitle(", "view.setDownloadListener")
    assert "updateExistingVisitTitle(tab,title)" in title_callback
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
    assert callback.index("web!=tab.web") < callback.index("tab.title.observe(web.getUrl(),title,web.getTitle())")
    assert callback.index("tab.title.observe(") < callback.index("updateExistingVisitTitle(tab,title)")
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
    restore = area(source, "ArrayList<String> restoredUrls=", "loadHomeWallpaper();")
    assert "if(restoredUrls==null)restorePersistedTabs();" in restore
    assert "for(String url:restoredUrls)" in restore


def test_page_progress_follows_the_selected_live_tab_and_stops_on_failure(tmp_path):
    """Run the actual toolbar-progress and callback code against offline WebView doubles."""
    import shutil
    import subprocess
    import pytest

    compiler, runtime = shutil.which("javac"), shutil.which("java")
    if not compiler or not runtime:
        pytest.skip("JDK required")
    source = SRC.read_text(encoding="utf-8")
    selection = area(source, "private void showTab(", "private boolean rendererRefreshQueued")
    assert selection.index("selected.web.onResume()") < selection.index("refreshToolbar();")
    failure = area(source, "private void applyNavigationFailure(", "private void actOnNavigationFailure(")
    assert failure.index("tab.failure=evidence;") < failure.index("if(current()==tab)refreshToolbar();")
    start = source.index("public void onProgressChanged(")
    callback = source[start:source.index("@Override public void onReceivedIcon(", start)]
    helper = area(source, "failureBanner.setVisibility(View.VISIBLE);", "private void showTab(").split("}", 1)[1]
    toolbar = area(source, "showNavigationFailure(tab);", "site.setText(")
    program = """
class SelectedTabProgress {
    static final String START="about:blank";
    Object viewport=new Object();
    static class View {static final int VISIBLE=0,GONE=8;}
    class Bar {
        int value,visibility=View.GONE;
        void setProgress(int n){value=n;}
        void setVisibility(int n){visibility=n;}
    }
    class WebView {
        int amount=100;
        Object parent=viewport;
        Object getParent(){return parent;}
        int getProgress(){return amount;}
    }
    class BrowserTab {
        WebView web=new WebView();
        String pageUrl="https://reader.example.test/";
        Object failure;
        boolean rendererRecovery;
        void emit(int n){web.amount=n;onProgressChanged(web,n);}
        BrowserTab tab=this;
""" + callback + """
    }
    Bar progress=new Bar();
    BrowserTab selected;
    BrowserTab current(){return selected;}
""" + helper + """
    void select(BrowserTab tab){
        selected=tab;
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
        select(second);expect(-1);
        first.emit(45);expect(-1);
        second.emit(17);select(first);expect(45);
        select(home);expect(-1);home.emit(12);expect(-1);
        select(second);expect(17);
        second.failure=new Object();select(second);expect(-1);second.emit(32);expect(-1);
        first.rendererRecovery=true;select(first);expect(-1);first.emit(50);expect(-1);
        first.rendererRecovery=false;first.web.parent=null;first.emit(60);expect(-1);
        first.web.parent=viewport;select(first);expect(60);first.emit(100);expect(-1);
    }
    public static void main(String[] args){new SelectedTabProgress().check();}
}
"""
    fixture = tmp_path / "SelectedTabProgress.java"
    fixture.write_text(program, encoding="utf-8")
    subprocess.run([compiler, "-d", tmp_path, fixture], check=True, timeout=30)
    subprocess.run([runtime, "-cp", tmp_path, "SelectedTabProgress"], check=True, timeout=15)


def test_local_library_filter_only_returns_an_admitted_exact_url_for_row_actions():
    source = SRC.read_text(encoding="utf-8")
    rows = area(source, "private void showEntryList(", "private void confirmClearBrowserHistory()")
    assert "new BrowserNavigationPolicy.SavedPageFilter(search.getText().toString())" in rows
    assert 'String url=filter.matchingUrl(entry.optString("url",START),entry.optString("title",""));' in rows
    assert rows.index("if(START.equals(url))continue;") < rows.index("matched++;")
    assert "openSavedPage(url)" in rows and "editBookmarkFromLibrary(url,name,dialog,search,scroll,this)" in rows
    assert "confirmRemoveSavedPage(key,url,name,entry," in rows
    assert "searchPrefix()" not in rows and "navigate(" not in rows


def test_remove_history_confirms_the_exact_route_and_returns_to_the_existing_filtered_dialog():
    source = SRC.read_text(encoding="utf-8")
    rows = area(source, "private void showEntryList(", "private void confirmClearBrowserHistory()")
    assert "search.setSaveEnabled(false)" in rows
    manage = area(rows, 'TextView manage=control(bookmarks?', "manage.setContentDescription(")
    assert "if(bookmarks)editBookmarkFromLibrary(url,name,dialog,search,scroll,this);" in manage
    assert "dialog.dismiss()" not in manage.split("else confirmRemoveSavedPage", 1)[0]
    assert "else confirmRemoveSavedPage(key,url,name,entry," in manage
    assert "if(!dialog.isShowing())return;" in manage and "else run();" in manage
    remove = area(source, "private void confirmRemoveSavedPage(", "private static int selectedHistoryVisit(")
    assert '.setMessage(name+"\\n"+url)' in remove and "showEntryList(" not in remove
    assert remove.index("selectedHistoryVisit(old,reviewed,url)") < remove.index("if(history&&visit<0)")
    assert remove.index("if(history&&visit<0)") < remove.index("browserPrefs.edit()")
    assert "if(!selected)next.put(old.opt(i));" in remove and "finally{refresh.run();}" in remove


def run_json_fixture(tmp_path, name, program):
    """Compile the selected local Browser code with an Android-compatible JSON jar."""
    import os
    import shutil
    import subprocess
    import pytest

    jar = os.environ.get("CONTROL_JSON_JAR")
    compiler, runtime = shutil.which("javac"), shutil.which("java")
    if not compiler or not runtime or not jar or not Path(jar).is_file():
        pytest.skip("JDK and CONTROL_JSON_JAR required")
    fixture = tmp_path / (name + ".java")
    fixture.write_text(program, encoding="utf-8")
    subprocess.run([compiler, "-encoding", "UTF-8", "-d", tmp_path, "-cp", jar, fixture],
                   check=True, timeout=30)
    subprocess.run([runtime, "-cp", os.pathsep.join([str(tmp_path), jar]), name],
                   check=True, timeout=15)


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
    void check(String mode){
        AlertDialog dialog=new AlertDialog();EditText input=new EditText();ScrollView scroll=new ScrollView();
        boolean focused=!mode.equals("passive");input.active=focused;
        editBookmarkFromLibrary("https://reader.example.test/book","Book",dialog,input,scroll,()->redraws++);
        input.active=false;input.a=input.b=scroll.y=0;
        if(mode.equals("closed"))dialog.dismiss();
        if(mode.equals("private"))privateProfile="private";
        resume.run();
        if(mode.equals("retyped"))input.text="new";
        if(mode.equals("later"))dialog.dismiss();
        if(queued!=null)queued.run();
        boolean restore=mode.equals("focused")||mode.equals("passive");
        boolean detached=mode.equals("private")||mode.equals("closed");
        if(redraws!=(detached?0:1)||input.active!=(restore&&focused)||input.a!=(restore?2:0)||
           input.b!=(restore?7:0)||scroll.y!=(restore?240:0)||detached&&dialog.visible)
            throw new AssertionError(mode);
    }
    public static void main(String[] args){
        for(String mode:new String[]{"focused","passive","closed","private","retyped","later"})
            new BookmarkFocus().check(mode);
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
