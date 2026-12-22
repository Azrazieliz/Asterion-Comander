"""Offline owner input and correction flow. No captured source or Android service is opened."""
from pathlib import Path
import shutil
import subprocess

import pytest


def test_research_comparison_keeps_checks_and_term_until_valid(tmp_path):
    compiler, runtime = shutil.which("javac"), shutil.which("java")
    if not compiler or not runtime:
        pytest.skip("JDK required")
    java = Path(__file__).resolve().parents[1] / "android/app/src/main/java/com/asterion/control"
    source = (java / "BrowserResearchActivity.java").read_text(encoding="utf-8")
    # Compile through the real validation boundary. Replace source I/O with an identity receipt.
    dialogs = source[source.index("private void compare(){"):source.index('status.setText("Reading exact captured evidence')]
    program = r"""
import java.util.*;
class ResearchInput {
    record JSONObject(int slot){ String optString(String k){return "Sample "+slot;} }
    static class JSONArray {
        final List<JSONObject> rows=new ArrayList<>();
        int length(){return rows.size();}
        JSONObject optJSONObject(int i){return rows.get(i);}
    }
    static class EditText {
        String text="",error;
        boolean saved=true;
        EditText(ResearchInput app){}
        void setSingleLine(boolean b){}
        void setHint(String h){}
        void setSaveEnabled(boolean b){saved=b;}
        String getText(){return text;}
        void setError(String e){error=e;}
        void requestFocus(){}
    }
    interface Click {void run(AlertDialog d,int which);}
    interface Choice {void run(AlertDialog d,int index,boolean checked);}
    static class AlertDialog {
        static final int BUTTON_POSITIVE=-1;
        boolean visible=true;
        String title;
        Click positive;
        Choice check;
        EditText term;
        java.util.function.Consumer<Object> custom;
        boolean isShowing(){return visible;}
        void dismiss(){visible=false;}
        void setTitle(String s){title=s;}
        AlertDialog getButton(int ignored){return this;}
        void setOnClickListener(java.util.function.Consumer<Object> listener){custom=listener;}
        void press(){
            if(!visible)throw new AssertionError("Dialog already closed");
            // Builder's standard button closes after the listener, even if it returned early.
            if(custom!=null)custom.accept(this);
            else {if(positive!=null)positive.run(this,BUTTON_POSITIVE);dismiss();}
        }
        static class Builder {
            ResearchInput app;AlertDialog next=new AlertDialog();
            Builder(ResearchInput app){this.app=app;}
            Builder setTitle(String s){next.title=s;return this;}
            Builder setMultiChoiceItems(String[] labels,boolean[] checked,Choice listener){next.check=listener;return this;}
            Builder setPositiveButton(String label,Click listener){next.positive=listener;return this;}
            Builder setNegativeButton(String label,Click listener){return this;}
            Builder setView(EditText term){next.term=term;return this;}
            AlertDialog show(){app.current=next;return next;}
        }
    }
    static final List<String> failed=new ArrayList<>();
    AlertDialog current;
    ResearchInput status=this;
    JSONArray sources=new JSONArray();
    boolean alive=true;
    boolean isFinishing(){return !alive;}
    void setText(String message){}
    String receipt;
""" + dialogs + r"""
        if(receipt!=null)throw new AssertionError("Duplicate comparison");
        for(int i=0;i<selected.size();i++)if(!citations.get(i).equals("S"+selected.get(i).slot()))
            throw new AssertionError("Selection order changed");
        receipt=String.join(",",citations)+":"+term;
    }
    void check(String mode){
        for(int i=1;i<=5;i++)sources.rows.add(new JSONObject(i));
        compare();AlertDialog picker=current;
        picker.check.run(picker,1,true);
        if(mode.equals("one")||mode.equals("five")){
            if(mode.equals("five"))for(int i=0;i<5;i++)picker.check.run(picker,i,true);
            picker.press();
            if(!picker.visible||picker!=current||receipt!=null){failed.add(mode+" lost selection");return;}
            if(mode.equals("five"))for(int i:new int[]{0,2,4})picker.check.run(picker,i,false);
        }
        picker.check.run(picker,3,true);
        if(mode.equals("four"))for(int i:new int[]{0,4})picker.check.run(picker,i,true);
        picker.press();AlertDialog editor=current;
        if(picker.visible||editor==picker||editor.term.saved||receipt!=null)throw new AssertionError(mode+" handoff");
        String invalid=switch(mode){
            case "blank"->"   ";
            case "long"->"a".repeat(121);
            case "control"->"two\twords";
            default->null;
        };
        if(invalid!=null){
            editor.term.text=invalid;editor.press();
            if(!editor.visible||editor!=current||!invalid.equals(editor.term.text)||editor.term.error==null||receipt!=null){
                failed.add(mode+" lost comparison");return;
            }
        }
        if(mode.equals("cancel")){editor.dismiss();if(receipt!=null)throw new AssertionError(mode);return;}
        String value=mode.equals("limit")?"b".repeat(120):"reader";
        editor.term.text="  "+value+"  ";editor.press();
        String expected=(mode.equals("four")?"S1,S2,S4,S5":"S2,S4")+":"+value;
        if(editor.visible||!expected.equals(receipt))throw new AssertionError(mode+" "+receipt);
    }
    public static void main(String[] args){
        for(String mode:List.of("one","five","blank","long","control","limit","four","cancel","plain"))
            new ResearchInput().check(mode);
        if(!failed.isEmpty())throw new AssertionError(failed);
    }
}
"""
    fixture = tmp_path / "ResearchInput.java"
    fixture.write_text(program, encoding="utf-8")
    subprocess.run([compiler, "-encoding", "UTF-8", "-d", tmp_path, fixture], check=True, timeout=30)
    subprocess.run([runtime, "-cp", tmp_path, "ResearchInput"], check=True, timeout=15)


def test_comparison_preview_maps_original_board_positions_without_relabeling_evidence(tmp_path):
    """Run the actual comparison, digest checks, preview and review handoff on generated records."""
    compiler, runtime = shutil.which("javac"), shutil.which("java")
    if not compiler or not runtime:
        pytest.skip("JDK required")
    java = Path(__file__).resolve().parents[1] / "android/app/src/main/java/com/asterion/control"
    source = (java / "BrowserResearchActivity.java").read_text(encoding="utf-8")
    comparison = source[source.index("private void compareSelected("):source.index("@Override public void onDestroy()")]
    program = r"""
package com.asterion.control;
import java.util.*;
class BoardLabels {
    record JSONObject(String id,String sha) {
        String getString(String key){return switch(key){case "id"->id;case "sha256"->sha;default->throw new AssertionError();};}
    }
    static class ControlAssistantMemory {
        static String readProjectSource(BoardLabels owner,String project,String id){
            if(!project.equals(BrowserResearchText.PROJECT))throw new AssertionError("Wrong project");
            owner.reads.add(id);return owner.records.get(id);
        }
    }
    static class AssistantActivity {}
    static class Intent extends HashMap<String,Object> {
        Intent(BoardLabels owner,Class<?> activity){if(activity!=AssistantActivity.class)throw new AssertionError();}
        Intent putExtra(String key,String text){put(key,text);return this;}
        Intent putStringArrayListExtra(String key,ArrayList<String> entries){put(key,entries);return this;}
    }
    interface Click {void run(Object dialog,int which);}
    static class AlertDialog {
        static class Builder {
            BoardLabels owner;
            Builder(BoardLabels owner){this.owner=owner;}
            Builder setTitle(String title){return this;}
            Builder setMessage(String message){owner.preview=message;return this;}
            Builder setPositiveButton(String label,Click click){return this;}
            Builder setNeutralButton(String label,Click click){owner.review=click;return this;}
            void show(){}
        }
    }
    Map<String,String> records=new HashMap<>();
    List<String> reads=new ArrayList<>();
    java.util.concurrent.Executor io=Runnable::run;
    BoardLabels status=this;
    boolean alive=true;
    String preview;
    Click review;
    Intent sent;
    void setText(String message){}
    void runOnUiThread(Runnable task){task.run();}
    void startActivity(Intent request){if(sent!=null)throw new AssertionError();sent=request;}
""" + comparison + r"""
    static final List<String> failed=new ArrayList<>();
    void check(boolean changed,int... slots)throws Exception{
        ArrayList<JSONObject> selected=new ArrayList<>();
        ArrayList<String> board=new ArrayList<>(),ids=new ArrayList<>(),digests=new ArrayList<>();
        for(int n:slots){
            String id=new UUID(0,n).toString();
            String text=BrowserResearchText.capture("https://reader.example.test/"+n,"Fixture","Chapter "+n,1);
            String digest=BrowserResearchText.sha(text);
            records.put(id,text);ids.add(id);digests.add(digest);
            selected.add(new JSONObject(id,digest));board.add("S"+n);
        }
        String exact=new AssistantResearchSelection("Chapter",ids,digests).resolve(records::get,null).preview;
        if(changed)records.put(ids.get(1),"different fixture");
        compareSelected(selected,board,"Chapter");
        if(!reads.equals(ids)||sent!=null)throw new AssertionError("Unexpected source reads or handoff");
        if(changed){
            if(preview!=null||review!=null)throw new AssertionError("Changed source shown");
            return;
        }
        if(!preview.endsWith(exact))throw new AssertionError("Verified preview changed");
        List<String> mapping=new ArrayList<>();boolean shifted=false;
        for(int i=0;i<slots.length;i++){
            shifted|=slots[i]!=i+1;
            mapping.add("S"+(i+1)+" → board S"+slots[i]);
        }
        String legend=preview.substring(0,preview.length()-exact.length());
        if(shifted?!legend.contains(String.join("\n",mapping)):!legend.isEmpty())failed.add(board.toString());
        review.run(null,0);
        if(!sent.equals(Map.of("research_term","Chapter","research_ids",ids,"research_digests",digests)))
            throw new AssertionError("Assistant handoff changed");
    }
    public static void main(String[] args)throws Exception{
        new BoardLabels().check(false,1,2);
        new BoardLabels().check(false,2,4);
        new BoardLabels().check(false,1,3,5);
        new BoardLabels().check(false,2,3,5,6);
        new BoardLabels().check(true,2,4);
        if(!failed.isEmpty())throw new AssertionError("Board label mapping lost: "+failed);
    }
}
"""
    fixture = tmp_path / "BoardLabels.java"
    fixture.write_text(program, encoding="utf-8")
    subprocess.run([compiler, "-encoding", "UTF-8", "-d", tmp_path, fixture,
                    java / "BrowserResearchText.java", java / "AssistantResearchSelection.java",
                    java / "InferenceGate.java"], check=True, timeout=30)
    subprocess.run([runtime, "-cp", tmp_path, "com.asterion.control.BoardLabels"], check=True, timeout=15)


def test_recorded_pin_address_omits_page_and_anchor_but_still_checks_exact_page(tmp_path):
    """Run only the pin review callback with an ordinary generated page. There is no WebView."""
    compiler, runtime = shutil.which("javac"), shutil.which("java")
    if not compiler or not runtime:
        pytest.skip("JDK required")
    java = Path(__file__).resolve().parents[1] / "android/app/src/main/java/com/asterion/control"
    source = (java / "BrowserActivity.java").read_text(encoding="utf-8")
    start = source.index("private void captureVisiblePage(")
    # The unpinned copy actions are intentionally outside this fixture.
    pin = source[start:source.index("byte[] digest=MessageDigest", start)]
    pin += source[source.index("}catch(Exception err){", start):source.index("/** Persist tab paths", start)]
    reload = source[source.index("private void reloadCurrentPage("):source.index("private void refreshReloadAction(")]
    assert reload.index("tab.navigationEpoch++") < reload.index("tab.web.reload()")
    program = r"""
package com.asterion.control;
import java.util.*;
class ReviewPin {
    static final String BASE="https://reader.example.test/chapters",BODY="Generated example.";
    static final List<String> failed=new ArrayList<>();
    static class BrowserResearchActivity {}
    static class Intent extends HashMap<String,String> {
        Intent(ReviewPin app,Class<?> target){if(target!=BrowserResearchActivity.class)throw new AssertionError();}
        Intent putExtra(String key,String text){put(key,text);return this;}
    }
    interface Click {void run(Object dialog,int which);}
    static class AlertDialog {static class Builder {
        ReviewPin app;
        Builder(ReviewPin app){this.app=app;}
        Builder setTitle(String title){return this;}
        Builder setMessage(String message){app.review=message;return this;}
        Builder setPositiveButton(String label,Click fn){app.accept=fn;return this;}
        Builder setNegativeButton(String label,Click fn){return this;}
        void show(){}
    }}
    class BrowserTab {
        ReviewPin web=ReviewPin.this;
        String committedUrl,privateProfile;
        long navigationEpoch;
    }
    BrowserTab tab=new BrowserTab();
    BrowserTab current(){return tab;}
    java.util.function.Consumer<String> ready;
    String captured,generatedTitle="Example",generatedBody=BODY;
    long generatedExtent=-1;
    void evaluateJavascript(String ignored,java.util.function.Consumer<String> result){
        captured=tab.committedUrl;ready=result;
    }
    record JSONArray(String value){String getString(int index){return value;}}
    class JSONObject {
        JSONObject(String ignored){}
        String optString(String key){return captured;}
        String optString(String key,String fallback){return key.equals("title")?generatedTitle:generatedBody;}
        Object opt(String key){return key.equals("original_utf16_length")?Long.valueOf(generatedExtent<0?generatedBody.length():generatedExtent):null;}
    }
    boolean isFinishing(){return false;}
    boolean isDestroyed(){return false;}
    void notice(String message){notices++;}
    int notices;
    Click accept;
    Intent sent;
    void startActivity(Intent intent){sent=intent;}
    String review;
    String getUrl(){return tab.committedUrl;}
""" + pin + r"""
    void check(String suffix,String mode)throws Exception{
        String full=tab.committedUrl=BASE+suffix;
        if(!BrowserNavigationPolicy.sessionUrl(full).equals(full))throw new AssertionError("Session changed");
        captureVisiblePage(true);
        if(mode.equals("reloaded before review"))tab.navigationEpoch++;
        ready.accept("generated");
        if(mode.equals("reloaded before review")){
            if(accept!=null||sent!=null||notices!=1){failed.add(mode+suffix);return;}
            // A new explicit review of the latest document is still allowed.
            captureVisiblePage(true);ready.accept("generated");
        }
        if(accept==null||sent!=null)throw new AssertionError("Missing confirmation");
        if(mode.equals("other page"))tab.committedUrl=BASE+"?page=8";
        if(mode.equals("reloaded during review"))tab.navigationEpoch++;
        accept.run(null,0);
        if(mode.equals("other page")||mode.equals("reloaded during review")){
            if(sent!=null||notices!=1)failed.add(mode+suffix);
            return;
        }
        String capture=sent.get("capture");
        if(!capture.endsWith("\n\n"+BODY)||!capture.contains(BrowserResearchText.sha(BODY))||
            !"Example".equals(sent.get("source_name")))throw new AssertionError("Source evidence changed");
        String recorded="URL (query/fragment removed): "+BASE+"\n";
        if(!review.contains(BASE+"\n\n"+BODY)||!capture.contains(recorded)||
            !BrowserResearchText.capture(full,"Example",BODY,1).contains(recorded))failed.add(suffix);
    }
    void checkUnicode(int limit,boolean fits)throws Exception{
        tab.committedUrl=BASE;
        String before="a".repeat(limit-(fits?2:1));
        String sample=before+"🌟.";
        String retained=before+(fits?"🌟":"");
        String title=limit==120?retained:"Example";
        String body=limit==32000?retained:limit==500?sample:BODY;
        String preview=limit==500?retained:limit==32000?"a".repeat(500):BODY;
        if(limit==120)generatedTitle=sample;
        if(limit==500)generatedBody=sample;
        // Match the existing DOM slice in UTF-16 units. No extra text is requested.
        if(limit==32000){generatedBody=sample.substring(0,32000);generatedExtent=sample.length();}
        captureVisiblePage(true);ready.accept("generated");accept.run(null,0);
        String report=sent.get("capture");
        ProjectSourceText saved=new ProjectSourceText(sent.get("source_name"),
            report.getBytes(java.nio.charset.StandardCharsets.UTF_8));
        if(!saved.text.equals(report)||!saved.name.equals(title)||!saved.text.contains("\nTitle: "+title+"\n")||
           !saved.text.endsWith("\n\n"+body)||!saved.text.contains("Visible text SHA-256: "+BrowserResearchText.sha(body))||
           !review.contains(BASE+"\n\n"+preview+"\n\n")||
           (limit==32000&&(!saved.text.contains("retained "+body.length()+" of "+sample.length()+" observed UTF-16 characters; truncated prefix")||
                              !review.contains("Captured prefix: "+body.length()+" of "+sample.length()))))failed.add("UTF-16 "+limit+" fits="+fits);
    }
    public static void main(String[] args)throws Exception{
        for(int limit:new int[]{120,500,32000})for(boolean fits:new boolean[]{false,true})
            new ReviewPin().checkUnicode(limit,fits);
        for(String suffix:List.of("","?page=2","#notes","?page=2#notes"))
            for(String mode:List.of("same","other page","reloaded before review","reloaded during review"))
                new ReviewPin().check(suffix,mode);
        if(!failed.isEmpty())throw new AssertionError("Pin review no longer matches the document: "+failed);
    }
}
"""
    fixture = tmp_path / "ReviewPin.java"
    fixture.write_text(program, encoding="utf-8")
    subprocess.run([compiler, "-encoding", "UTF-8", "-d", tmp_path, fixture,
                    java / "BrowserResearchText.java", java / "BrowserNavigationPolicy.java", java / "ProjectSourceText.java",
                    java / "TorAddressPolicy.java", java / "TorRoutePolicy.java"], check=True, timeout=30)
    subprocess.run([runtime, "-cp", tmp_path, "com.asterion.control.ReviewPin"], check=True, timeout=15)
