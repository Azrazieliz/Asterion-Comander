"""Bind Memory actions to real synthetic rows, without a device or a live runtime."""
import os
from pathlib import Path
import shutil
import subprocess

import pytest

SRC = Path(__file__).resolve().parents[2] / "android/app/src/main/java/com/asterion/control"


def test_memory_action_names_follow_the_visible_entry(tmp_path):
    java, javac = shutil.which("java"), shutil.which("javac")
    jar = os.environ.get("CONTROL_JSON_JAR") or os.environ.get("ASTERION_JSON_JAR")
    if not java or not javac or not jar or not Path(jar).is_file():
        pytest.skip("JDK and CONTROL_JSON_JAR required")
    code = (SRC / "ControlCognitionActivity.java").read_text()

    def block(start, end):
        begin = code.index(start)
        return code[begin:code.index(end, begin)]

    host = tmp_path / "CardHost.java"
    host.write_text(r"""package com.asterion.control;
import org.json.*;
import java.util.*;
import java.io.File;
import javax.crypto.KeyGenerator;

final class CardHost {
    static class Gravity {static final int CENTER=1;}
    static class View {
        interface OnClickListener {void onClick(View view);}
        CharSequence description;
        void setContentDescription(CharSequence text){description=text;}
        CharSequence getContentDescription(){return description;}
    }
    static class TextView extends View {
        String label;View.OnClickListener click;
        void setOnClickListener(View.OnClickListener listener){click=listener;}
        void setMinWidth(int i){}void setMinHeight(int i){}void setGravity(int i){}
        void setFocusable(boolean b){}void setPadding(int a,int b,int c,int d){}
    }
    static class LinearLayout extends View {
        static class LayoutParams {int rightMargin;}
        ArrayList<View> children=new ArrayList<>();
        void addView(View child){children.add(child);}
        void addView(View child,LayoutParams params){addView(child);}
        View getChildAt(int i){return children.get(i);}
        int getChildCount(){return children.size();}
        void setTag(Object tag){}
        void removeAllViews(){children.clear();}
    }
    static class HorizontalScrollView extends LinearLayout {HorizontalScrollView(Object owner){}}
    static class DesignSystem {
        static final int MUTED=1,WARNING=2,PURPLE=3,SURFACE2=4;
        static void clickable(View view,Object owner,int a,int b,int c){}
        static LinearLayout horizontal(Object owner){return new LinearLayout();}
        static TextView pill(Object owner,String title,int style){return new TextView();}
    }
    static class AlertDialog {
        static class Builder {
            Builder(Object owner){}
            Builder setTitle(String s){return this;}
            Builder setMessage(String s){return this;}
            Builder setNegativeButton(String s,Object action){return this;}
            Builder setPositiveButton(String s,java.util.function.BiConsumer<Object,Integer> action){return this;}
            void show(){throw new AssertionError();}
        }
    }
    LinearLayout.LayoutParams lp(int a,int b){return new LinearLayout.LayoutParams();}
    int dp(int n){return n;}
    void gap(Object parent,int size){}
    TextView text(String title,int size,int style,boolean bold){TextView v=new TextView();v.label=title;return v;}
    void card(LinearLayout parent,LinearLayout item){parent.addView(item);}
    LinearLayout card(String title,String description){LinearLayout c=new LinearLayout();c.setContentDescription(title);return c;}
    static String summary(Object o,int n){throw new AssertionError();}
    void bindMemoryPager(MemoryPage page){}
    void useMechanism(JSONObject invocation){throw new AssertionError();}
    void memoryDetails(String title,JSONObject row){opened=row;}
    void toast(String message){throw new AssertionError();}
    void refresh(){throw new AssertionError();}
    final CardHost runtime=this;
    JSONObject execute(JSONObject request){throw new AssertionError();}
    void perform(java.util.concurrent.Callable<JSONObject> f,java.util.function.Consumer<JSONObject> g){throw new AssertionError();}
    LinearLayout memoryResults=new LinearLayout();
    JSONObject state,opened;
    JSONArray memoryMatches;
    int memoryVisible=40;
    long memoryPageEpoch;
    boolean memorySearchPending;
    String memoryProject="*";
    MemoryInput memoryInput=new MemoryInput("","");
    MemoryRead memoryRead(){return new MemoryRead(0,memoryInput.submitted(),memoryProject,100,memorySearchPending);}
    String[] relatedTitles;
""" + block("    record MemoryInput(", "    private void rememberMemoryDraft(")
        + block("    record MemoryRead(", "    private MemoryRead memoryRead(")
        + block("    private boolean memoryUnavailable;", "    enum NativeStatus")
        + block("    private TextView button(", "    private void gap(")
        + block("    private void addAction(", "    private void taskAction(")
        + block("    private void renderMemoryRows(JSONObject", "        boolean current(int index)") + r"""
        void open(int index,int offset,MemoryLinks.Reveal reveal){throw new AssertionError();}
        void open(int index,int offset){relatedTitles=titles;}
    }
""" + block("    static String memoryPreview(", "    private void resetMemoryPage(")
        + block("    record MemoryHeading(", "    // The full snapshot")
        + block("    private static String trim(", "    private static String human(")
        + block("    private static String human(", "\n") + r"""
    static void check(boolean yes,String message){if(!yes)throw new AssertionError(message);}
    void verify(JSONArray rows,boolean recall)throws Exception{
        memoryMatches=recall?rows:null;
        String before=rows.toString();
        renderMemoryRows(null,null);
        Set<String> names=new HashSet<>();
        List<String> problems=new ArrayList<>();
        check(memoryResults.getChildCount()==rows.length(),"missing cards");
        for(int i=0;i<rows.length();i++){
            JSONObject row=rows.getJSONObject(i);
            MemoryHeading heading=MemoryHeading.from(row);
            String shortTitle=heading.title().length()>80?"é".repeat(79)+"…":heading.title();
            String entry="Entry "+(i+1)+" · "+shortTitle;
            LinearLayout c=(LinearLayout)memoryResults.getChildAt(i);
            check(heading.title().equals(c.description),"wrong visible card title");
            LinearLayout actions=(LinearLayout)((LinearLayout)c.getChildAt(c.getChildCount()-1)).getChildAt(0);
            check(actions.getChildCount()==3,"missing actions");
            for(View view:actions.children){
                TextView action=(TextView)view;
                String name=action.description.toString();
                if(!names.add(name)||!name.startsWith(action.label)||!name.contains(heading.project())
                    ||!name.contains(entry)||name.contains(row.getString("text"))||name.contains("synthetic-"))
                    problems.add("ambiguous action: "+name);
                if(action.label.equals("Sources & details")){
                    action.click.onClick(action);check(opened==row,"opened another entry");
                }else if(action.label.startsWith("Shared source")){
                    action.click.onClick(action);
                    if(!relatedTitles[i].equals(entry))
                        problems.add("lost shared-source name: "+relatedTitles[i]);
                }else check(action.label.equals("Forget"),"changed visible action");
            }
        }
        check(before.equals(rows.toString()),"mutated evidence");
        check(problems.isEmpty(),problems.toString());
    }
    void placeholder(String expected){
        renderMemoryRows(null,null);
        check(memoryResults.getChildCount()==1&&expected.equals(memoryResults.getChildAt(0).description)
            &&((LinearLayout)memoryResults.getChildAt(0)).getChildCount()==0,"stale actions: "+expected);
    }
    public static void main(String[] args)throws Exception{
        var key=KeyGenerator.getInstance("AES").generateKey();
        var store=new ControlCognitiveStore(new File(args[0]),key);
        String project="Études 日本語",scope="project:"+project;
        store.apply("source.put",new JSONObject().put("id","doc").put("project",project)
            .put("kind","project").put("text","Mémoire 🔬"),scope);
        for(int i=0;i<5;i++){
            JSONObject row=new JSONObject().put("id","synthetic-"+i).put("project",project)
                .put("text","Résumé privé "+i).put("source_ids",new JSONArray().put("doc"));
            if(i==1)row.put("title","source: Été 🔬");
            if(i==2)row.put("subject","note: 日本語");
            if(i==3)row.put("title","é".repeat(79)+"🔬 end");
            store.apply("memory.put",row,scope);
        }
        store.apply("source.put",new JSONObject().put("id","other").put("project","General")
            .put("kind","project").put("text","Autre"),"project:General");
        for(int i=0;i<2;i++)store.apply("memory.put",new JSONObject().put("id","other-"+i)
            .put("text","Résumé privé "+i).put("source_ids",new JSONArray().put("other")),"project:General");
        CardHost host=new CardHost();host.state=new JSONObject();host.placeholder("Loading memory");
        host.state=new ControlCognitiveStore(new File(args[0]),key).snapshot();
        host.verify(host.state.getJSONArray("memory"),false);
        host.memorySearchPending=true;host.placeholder("Searching memory");
        host.memorySearchPending=false;host.memoryUnavailable=true;host.placeholder("Memory unavailable");
        host.memoryUnavailable=false;host.verify(store.recall("Résumé",project,20),true);
    }
}
""", encoding="utf-8")
    subprocess.run([javac, "-encoding", "UTF-8", "-cp", jar, "-d", str(tmp_path),
                    str(SRC / "ControlCognitiveStore.java"), str(SRC / "ControlAcceptedMechanisms.java"), str(SRC / "ControlAffect.java"),
                    str(host)], check=True, timeout=60)
    subprocess.run([java, "-cp", str(tmp_path) + os.pathsep + jar, "com.asterion.control.CardHost",
                    str(tmp_path / "synthetic")], check=True, timeout=60)
