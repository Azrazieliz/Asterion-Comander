"""Use real encrypted synthetic memory and the Activity's scope, paging and search bindings."""
import os
from pathlib import Path
import shutil
import subprocess

import pytest

SRC = Path(__file__).resolve().parents[2] / "android/app/src/main/java/com/asterion/control"


def test_scope_and_paging_follow_the_current_memory_query(tmp_path):
    java, javac = shutil.which("java"), shutil.which("javac")
    jar = os.environ.get("CONTROL_JSON_JAR") or os.environ.get("ASTERION_JSON_JAR")
    if not java or not javac or not jar or not Path(jar).is_file():
        pytest.skip("JDK and CONTROL_JSON_JAR required")
    code = (SRC / "ControlCognitionActivity.java").read_text()

    def block(start, end):
        begin = code.index(start)
        return code[begin:code.index(end, begin)]

    host = tmp_path / "ScopeHost.java"
    host.write_text(r"""package com.asterion.control;
import org.json.*;
import java.util.*;
import java.io.File;
import javax.crypto.KeyGenerator;

final class ScopeHost {
    String[] choices;
    java.util.function.BiConsumer<Object,Integer> pick;
    JSONObject state;JSONArray memoryMatches;
    String memoryProject="*",tab="Memory",draft="new term";
    int memoryVisible=440,memoryLimit=1100,reads,redraws;
    boolean alive=true,started=true,memorySearchPending,memoryUnavailable;
    long memoryPageEpoch;
    ScopeHost memoryResults=this;
    Runnable more;
    Runnable button(String title,Runnable run){return run;}
    void addView(Runnable run){more=run;}
    MemoryInput memoryInput=new MemoryInput("basalt",draft);
    ScopeHost memoryQuery=this,runtime=this;
    CharSequence getText(){return draft;}
    void clearFocus(){}
    void renderMemoryRows(){}
    void renderBody(){redraws++;}
    void refresh(boolean searchOnly){reads++;}
    void showNotice(String s){throw new AssertionError();}
    void track(AlertDialog dialog){}
    static class AlertDialog{
        static class Builder{
            final ScopeHost owner;
            Builder(ScopeHost o){owner=o;}
            Builder setTitle(String s){return this;}
            Builder setItems(String[] choices,java.util.function.BiConsumer<Object,Integer> action){
                owner.choices=choices;owner.pick=action;return this;
            }
            Builder setNegativeButton(String s,Object action){return this;}
            AlertDialog create(){return new AlertDialog();}
        }
    }
    static class MemoryLinks {
        static final int LIMIT=160;
""" + block("        private static boolean disclosed(", "        private static boolean current(JSONObject row)") + "    }\n"
        + block("    record MemoryInput(", "    private void select(")
        + block("    static final class MemoryPage {", "    private void memoryDetails(")
        + block("    private void searchMemory(", "    private static JSONArray memoryRows(") + r"""
    static void check(boolean ok,String message){if(!ok)throw new AssertionError(message);}
    static JSONObject snapshot(ControlCognitiveStore store)throws Exception{
        JSONObject state=store.snapshot();
        return state.put("world",new JSONObject().put("records",state.getJSONArray("world")));
    }
    MemoryPage page(){
        return new MemoryPage(state.optJSONArray("memory"),MemoryPage.observations(state),
            memoryMatches,memoryProject,memoryVisible);
    }
    public static void main(String[] args)throws Exception{
        var key=KeyGenerator.getInstance("AES").generateKey();
        var store=new ControlCognitiveStore(new File(args[0]),key);
        for(String project:new String[]{"Observations","Notes","General","observations","All projects"}){
            String scope="project:"+project;
            store.apply("source.put",new JSONObject().put("id",project).put("project",project)
                .put("kind","project").put("text","basalt"),scope);
            store.apply(project.equals("Notes")?"memory.put":"world.observe",
                new JSONObject().put("id",project+"01").put("project",project)
                    .put("source_ids",new JSONArray().put(project)).put("text","basalt details "+project),scope);
        }
        store=new ControlCognitiveStore(new File(args[0]),key);
        ScopeHost host=new ScopeHost();host.state=snapshot(store);
        String before=host.state.toString();
        host.memoryMatches=store.recall("basalt","*",100);
        host.chooseMemoryProject();
        List<String> options=Arrays.asList(host.choices);
        check(options.size()==6&&new HashSet<>(options).size()==6&&options.get(0).equals("All projects"),
            "missing or ambiguous project choice");
        int selected=options.indexOf("Project · Observations");
        check(selected>0,"observation-only scope missing");
        host.pick.accept(null,selected);
        check(host.memoryProject.equals("Observations")&&host.memoryLimit==100&&host.memoryVisible==40
            &&host.memoryMatches==null&&host.reads==1,"project switch reused old search");
        check(host.memoryInput.submitted().equals("basalt")&&host.memoryInput.draft().equals("new term"),
            "project switch submitted or replaced draft");
        host.memoryMatches=store.recall("basalt",host.memoryProject,host.memoryLimit);
        check(host.memoryMatches.length()==2&&host.page().total==2,"recall widened to unrelated observations");
        host.memoryMatches=new JSONArray();
        check(host.page().total==0,"empty search fell through to browse rows");
        host.memoryMatches=null;
        var scoped=host.page();
        check(scoped.total==2&&scoped.positions[0]==-1&&scoped.positions[1]==-1,"incorrect scoped browse");
        for(int i=0;i<scoped.rows.length();i++)
            check(Set.of("General","Observations").contains(scoped.rows.getJSONObject(i).getString("project")),
                "cross-project browse result");
        host.memoryVisible=440;host.memoryLimit=1100;host.searchMemory(true);
        check(host.memoryInput.submitted().equals("new term")&&host.memoryVisible==40&&host.memoryLimit==100,
            "new query inherited old pages");
        host.memoryVisible=140;host.memoryLimit=200;host.searchMemory(false);
        check(host.memoryVisible==140&&host.memoryLimit==200,"continuing a page unexpectedly reset it");
        host.memoryInput=new MemoryInput("","not submitted");
        host.chooseMemoryProject();host.pick.accept(null,0);
        check(host.memoryProject.equals("*")&&host.redraws==1&&!host.memorySearchPending&&host.memoryLimit==100
            &&host.page().total==5&&host.page().positions[0]==0,"clear scope or note anchoring failed");
        check(before.equals(host.state.toString()),"mutated the loaded snapshot");
        host.started=false;host.pick.accept(null,selected);
        check(host.memoryProject.equals("*"),"stopped screen accepted stale selection");
        JSONObject observed=MemoryPage.observations(host.state).getJSONObject(0);
        for(String flag:new String[]{"withheld","deletionPending","revoked","hidden","redacted","deleted"}){
            MemoryPage.observations(host.state).put(new JSONObject(observed.toString()).put("project",flag).put(flag,true));
        }
        MemoryPage.observations(host.state).put(new JSONObject(observed.toString()).put("project","old").put("active",false));
        MemoryPage.observations(host.state).put(new JSONObject(observed.toString()).put("project","*"));
        MemoryPage.observations(host.state).put(new JSONObject(observed.toString()).put("project","other").put("category","experience"));
        check(MemoryPage.projects(host.state).size()==6&&host.page().total==5,"ineligible project or observation visible");
        host.state.put("memory",new JSONArray());
        check(host.page().total==4,"world-only store treated as empty");
        JSONArray repeated=new JSONArray();
        for(int i=0;i<100;i++)repeated.put(observed);
        for(int limit:new int[]{40,80,100}){
            MemoryPage page=new MemoryPage(null,repeated,null,"*",limit);
            check(page.total==100&&page.rows.length()==limit&&page.next()==Math.min(limit+40,100),
                "page retained off-screen rows or advanced past the batch");
        }
        ScopeHost pager=new ScopeHost();pager.state=host.state;pager.resetMemoryPage();
        pager.memoryMatches=repeated;pager.bindMemoryPager(pager.page());
        Runnable first=pager.more;first.run();first.run();
        check(pager.memoryVisible==80&&pager.redraws==1&&pager.reads==0,"old local page action repeated");
        pager.bindMemoryPager(pager.page());pager.more.run();
        check(pager.memoryVisible==100&&pager.reads==0,"skipped the partial page");
        pager.bindMemoryPager(pager.page());
        Runnable retrieve=pager.more;retrieve.run();retrieve.run();
        check(pager.reads==1&&pager.memoryLimit==200&&pager.memoryVisible==140
            &&pager.memorySearchPending,"second tap requested an extra batch");
        pager.memorySearchPending=false;pager.resetMemoryPage();pager.memoryMatches=repeated;
        pager.memoryProject="General";pager.memoryVisible=100;
        retrieve.run();first.run();
        check(pager.reads==1&&pager.redraws==2&&pager.memoryLimit==100&&pager.memoryVisible==100,
            "detached click affected the project that replaced it");
        pager.bindMemoryPager(pager.page());pager.started=false;pager.more.run();
        check(pager.reads==1&&pager.memoryLimit==100,"stopped screen requested more matches");
        store.deleteSource("Observations");
        check(!MemoryPage.projects(snapshot(store)).contains("Observations"),"removed project still selectable");
    }
}
""", encoding="utf-8")
    subprocess.run([javac, "-encoding", "UTF-8", "-cp", jar, "-d", str(tmp_path),
                    str(SRC / "ControlCognitiveStore.java"), str(SRC / "ControlAcceptedMechanisms.java"), str(SRC / "ControlAffect.java"),
                    str(host)], check=True, timeout=60)
    subprocess.run([java, "-cp", str(tmp_path) + os.pathsep + jar, "com.asterion.control.ScopeHost",
                    str(tmp_path / "synthetic")], check=True, timeout=60)
