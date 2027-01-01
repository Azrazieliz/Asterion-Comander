"""Execute the current native Work project and specialist-menu bindings using inert UI boundaries."""
from pathlib import Path
import shutil
import subprocess

import pytest

ROOT = Path(__file__).resolve().parents[2] / "android/app/src/main/java/com/asterion/control"


def test_project_scope_and_grouped_tool_routes(tmp_path):
    javac, java = shutil.which("javac"), shutil.which("java")
    if not javac or not java:
        pytest.skip("JDK required")
    activity = (ROOT / "ControlCognitionActivity.java").read_text()
    initiative = (ROOT / "ElysiumInitiative.java").read_text()

    def between(s, start, end):
        return s[s.index(start):s.index(end, s.index(start))]

    helpers = between(activity, "    static boolean exactWorkProject(", "    private String currentConversationProject(")
    tools = between(activity, "    private record SpecialistTool(", "    private record RepositoryChoice(")
    visible = between(initiative, "    static boolean visible(", "    private static boolean settled(")
    fixture = tmp_path / "WorkRoutesHost.java"
    fixture.write_text(r'''
import java.util.*;
import java.util.function.BiConsumer;
class WorkRoutesHost {
    static final class JSONObject extends LinkedHashMap<String,Object>{
        JSONObject putValue(String key,Object value){put(key,value);return this;}
        Object opt(String key){return get(key);}
        boolean has(String key){return containsKey(key);}
        JSONObject optJSONObject(String key){return get(key) instanceof JSONObject j?j:null;}
        JSONArray optJSONArray(String key){return get(key) instanceof JSONArray j?j:null;}
        Iterator<String> keys(){return keySet().iterator();}
    }
    static final class JSONArray extends ArrayList<JSONObject>{
        int length(){return size();}
        JSONObject optJSONObject(int i){return i>=0&&i<size()?get(i):null;}
    }
    static final class MemoryPage{
        static List<String> projects(JSONObject input){return List.of("*","General","Memory only","");}
    }
    static final class WorkLinks{
        static boolean published(JSONObject task){return visible(task);}
    }
    boolean alive=true,started=true;Object runtime=this;
    String[] choices;String title,negative;BiConsumer<Object,Integer> click,back;
    List<String> opened=new ArrayList<>();
    static class AlertDialog{
        static class Builder{
            WorkRoutesHost owner;
            Builder(WorkRoutesHost host){owner=host;}
            Builder setTitle(String title){owner.title=title;return this;}
            Builder setItems(String[] labels,BiConsumer<Object,Integer> action){owner.choices=labels;owner.click=action;return this;}
            Builder setNegativeButton(String label,BiConsumer<Object,Integer> action){owner.negative=label;owner.back=action;return this;}
            void show(){}
        }
    }
    void showNotice(String message){opened.add("notice:"+message);}
    void importSource(){opened.add("import");}
    void pickRepositoryFolder(){opened.add("folder");}
    void repositoryTask(){opened.add("index");}
    void sourceTask(){opened.add("structure");}
    void constructMechanism(){opened.add("construct");}
    void inventMechanismTask(){opened.add("invent");}
    void inventInterfaceTask(){opened.add("interface");}
    void publicResearch(){opened.add("research");}
    void corpusTask(boolean readings){opened.add(readings?"readings":"corpus");}
    void sequenceWork(){opened.add("communication");}
    void artifactLab(){opened.add("lab");}
    void parallelObjective(){opened.add("parallel");}
    void deductionTask(){opened.add("deduction");}
    void linearTask(){opened.add("linear");}
    void selfSourceWorkspace(){opened.add("self");}
    void advancedTask(){opened.add("advanced");}
''' + helpers + tools + visible + r'''
    static void require(boolean yes){if(!yes)throw new AssertionError();}
    public static void main(String[] args){
        JSONObject sources=new JSONObject()
            .putValue("kept",new JSONObject().putValue("kind","project").putValue("project","Repository"))
            .putValue("chat",new JSONObject().putValue("kind","conversation").putValue("project","Chat archives"))
            .putValue("wild",new JSONObject().putValue("kind","project").putValue("project","*"))
            .putValue("bad",new JSONObject().putValue("kind","project").putValue("project",42))
            .putValue("not-source",new JSONObject().putValue("kind","else").putValue("project","Ignored"));
        JSONArray tasks=new JSONArray();
        tasks.add(new JSONObject().putValue("request",new JSONObject().putValue("project","Work only")));
        tasks.add(new JSONObject().putValue("project","Hidden").putValue("deleted",true));
        tasks.add(new JSONObject().putValue("project","Safe name"));
        JSONObject state=new JSONObject().putValue("sources",sources).putValue("tasks",tasks);
        require(workProjects(state,"French project").equals(List.of("French project","Chat archives","General","Memory only","Repository","Safe name","Work only")));
        require(workProjects(state,"*").equals(List.of("Chat archives","General","Memory only","Repository","Safe name","Work only")));
        require(workProjects(null,"Current").equals(List.of("Current","General")));
        require(!exactWorkProject("bad\nname")&&!exactWorkProject("")&&!exactWorkProject("*"));
        WorkRoutesHost host=new WorkRoutesHost();
        host.newWork();require(host.choices.length==6&&"Cancel".equals(host.negative));
        host.click.accept(null,0);
        for(int group=1;group<6;group++){
            host.newWork();host.click.accept(null,group);require("Back".equals(host.negative));
            int length=host.choices.length;
            for(int leaf=0;leaf<length;leaf++){
                host.newWork();host.click.accept(null,group);host.click.accept(null,leaf);
            }
        }
        require(host.opened.equals(List.of("import","folder","index","structure","construct","invent","interface",
            "research","corpus","readings","communication","lab","parallel","deduction","linear","self","advanced")));
        host.newWork();host.click.accept(null,1);host.back.accept(null,0);
        require("Specialized new work".equals(host.title)&&"Cancel".equals(host.negative));
        host.newWork();host.started=false;host.click.accept(null,0);
        require(host.opened.size()==17);
        System.out.println("Exact Work project selection and all 17 specialized routes passed");
    }
}
''', encoding="utf-8")
    subprocess.run([javac, "-d", str(tmp_path), str(fixture)], check=True)
    subprocess.run([java, "-cp", str(tmp_path), "WorkRoutesHost"], check=True)


def test_text_import_retains_exact_project_receipt_and_picker_owner(tmp_path):
    javac, java = shutil.which("javac"), shutil.which("java")
    if not javac or not java:
        pytest.skip("JDK required")
    code = (ROOT / "ControlCognitionActivity.java").read_text()
    def block(start, end):
        return code[code.index(start):code.index(end, code.index(start))]
    assert '.put("retention","project").put("project",project)' in block(
        "private SourceImport readSelectedSource(", "private void receiveSource(")
    assert 'runtime.reviewedParallelDocumentChoices(project)' in block(
        "private SourceImport readSelectedSource(", "private void receiveSource(")
    helpers = block("    static boolean confirmedImportReceipt(", "    private SourceImport readSelectedSource(")
    callbacks = block("    private void receiveSource(", "    @Override protected void onActivityResult(")
    preview = block("    static String importPreview(", "    private void showResult(")
    scope = block("    static boolean exactWorkProject(", "    static void addWorkProject(")
    fixture = tmp_path / "ImportProjectHost.java"
    fixture.write_text(r'''
import java.util.*;
class ImportProjectHost {
    static final class JSONObject extends LinkedHashMap<String,Object>{
        public JSONObject put(String key,Object value){super.put(key,value);return this;}
        Object opt(String key){return get(key);}
        boolean has(String key){return containsKey(key);}
        String optString(String key){return optString(key,"");}
        String optString(String key,String fallback){return get(key) instanceof String s?s:fallback;}
        JSONObject optJSONObject(String key){return get(key) instanceof JSONObject j?j:null;}
        JSONArray optJSONArray(String key){return get(key) instanceof JSONArray j?j:null;}
    }
    static final class JSONArray extends ArrayList<Object>{
        JSONArray put(Object value){add(value);return this;}
        int length(){return size();}
        Object opt(int i){return i>=0&&i<size()?get(i):null;}
        JSONObject optJSONObject(int i){return opt(i) instanceof JSONObject j?j:null;}
    }
    static class ControlDocumentObjectiveWork{static final String SOURCE_KIND="exact-reviewed-document";}
    static final String HASH="a".repeat(64), ID="source:fixture";
    static JSONObject receipt(String id){return new JSONObject().put("ok",true).put("committed",true).put("kind","source.put")
        .put("affected",new JSONArray().put(id));}
    static JSONObject report(){return new JSONObject().put("retention","project").put("source_id",ID).put("sha256",HASH).put("receipt",receipt(ID));}
    static JSONObject match(String id,String hash,String revision){
        return new JSONObject().put("sourceKind",ControlDocumentObjectiveWork.SOURCE_KIND)
            .put("sourceRoot",id).put("sourceSha256",hash).put("sourceRevision",revision);
    }
    static String summary(Object report,int max){return "structured analysis";}
    record SourceImport(JSONObject report,String issue){}
    static final class Uri{}
    static final class Intent{Uri getData(){return new Uri();}}
    static final int RESULT_OK=-1;
    boolean alive=true,started=true,readingImport;Object runtime=this;
    int pendingImportRequest=901,restoredImportFloor=900,nextImportRequest=902;
    String pendingImportProject="Engineering",observedProject="",notice="";
    static final class Queue{Runnable job;void execute(Runnable r){job=r;}void run(){Runnable r=job;job=null;r.run();}}
    Queue reads=new Queue();
    static final class Ui{void post(Runnable r){r.run();}}
    Ui ui=new Ui();
    void showNotice(String message){notice=message;}
    void showResult(String title,JSONObject report,Object evidence,String preview){}
    void refresh(){}
    SourceImport readSelectedSource(Uri uri,String project){observedProject=project;return new SourceImport(report(),null);}
''' + scope + helpers + callbacks + preview + r'''
    static void require(boolean yes){if(!yes)throw new AssertionError();}
    public static void main(String[] args){
        JSONObject report=report(), right=match(ID,HASH,HASH);
        require(confirmedImportReceipt(report));
        require(confirmedRetainedImport(report,new JSONArray().put(match("other",HASH,HASH)).put(right))==right);
        require(confirmedRetainedImport(report,new JSONArray().put(right).put(right))==null);
        require(confirmedRetainedImport(report,new JSONArray().put(match(ID,HASH,"b".repeat(64))))==null);
        require(confirmedRetainedImport(report,new JSONArray().put(match(ID,"b".repeat(64),HASH)))==null);
        report.put("hostRequestedProject","Engineering");
        require(importPreview(report).contains("could not be revalidated")&&!importPreview(report).contains("Text saved"));
        report.put("project","Engineering").put("hostVerifiedRetainedProject","Engineering").put("hostReviewedRetainedSource",right);
        require(importPreview(report).startsWith("Text saved in the Engineering project"));
        report.put("hostVerifiedRetainedProject","Wrong");
        require(!importPreview(report).contains("Text saved"));
        require(importPreview(report()).startsWith("Text saved in the General project"));
        ImportProjectHost host=new ImportProjectHost();
        host.receiveSource(899,RESULT_OK,new Intent());
        require(host.pendingImportRequest==901&&host.pendingImportProject.equals("Engineering")&&host.reads.job==null);
        host.receiveSource(901,RESULT_OK,new Intent());
        require(host.pendingImportRequest==-1&&host.pendingImportProject.isEmpty()&&host.readingImport);
        host.pendingImportProject="Wrong";
        host.reads.run();
        require(host.observedProject.equals("Engineering")&&!host.readingImport);
        host.pendingImportRequest=902;host.pendingImportProject="Research";host.receiveSource(902,0,null);
        require(host.pendingImportProject.isEmpty()&&host.reads.job==null&&host.notice.contains("canceled"));
        host.pendingImportRequest=903;host.pendingImportProject="*";host.receiveSource(903,RESULT_OK,new Intent());
        require(host.reads.job==null&&host.notice.contains("expired"));
        System.out.println("Exact project import receipt, duplicate rejection and async destination ownership passed");
    }
}
''', encoding="utf-8")
    subprocess.run([javac, "-d", str(tmp_path), str(fixture)], check=True)
    subprocess.run([java, "-cp", str(tmp_path), "ImportProjectHost"], check=True)
