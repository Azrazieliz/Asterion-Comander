"""Host-only saved-source list transitions. Generated metadata, no file or database access."""
from pathlib import Path
import shutil
import subprocess

import pytest


def test_research_refresh_failure_retires_stale_rows_without_repeating_the_operation(tmp_path):
    compiler, runtime = shutil.which("javac"), shutil.which("java")
    if not compiler or not runtime:
        pytest.skip("JDK required")
    source = (Path(__file__).resolve().parents[1] /
              "android/app/src/main/java/com/asterion/control/BrowserResearchActivity.java").read_text(encoding="utf-8")
    toolbar = source[source.index("LinearLayout bar=DesignSystem.horizontal(this);"):source.index('bar.addView(action("Back"')]
    refresh = source[source.index("private void refresh("):source.index("private void show(JSONObject")]
    program = r"""
import java.util.*;
class BoardRefresh {
    static final List<String> failed=new ArrayList<>();
    static class BrowserResearchText {static final String PROJECT="Browser Research";}
    record JSONObject(int slot){
        String optString(String key){return key.equals("name")?"Generated "+slot:"a".repeat(64);}
        long optLong(String key){return 100;}
    }
    static class JSONArray {
        final int count;
        JSONArray(){this(0);}
        JSONArray(int n){count=n;}
        int length(){return count;}
        JSONObject optJSONObject(int slot){return new JSONObject(slot);}
    }
    static class ControlAssistantMemory {
        static JSONArray projectSources(BoardRefresh app,String project)throws Exception{
            if(!project.equals(BrowserResearchText.PROJECT))throw new AssertionError("Wrong project");
            app.reads++;
            if(app.next==null)throw new java.io.IOException("Fixture list unavailable");
            return app.next;
        }
    }
    static class TextView {
        String text;Runnable click;boolean enabled=true;
        void setEnabled(boolean value){enabled=value;}
        void setText(String value){text=value;}
    }
    static class LinearLayout {
        static class LayoutParams {int topMargin;LayoutParams(int... sizes){}}
        List<Object> children=new ArrayList<>();
        void removeAllViews(){children.clear();}
        void addView(Object v,Object... args){children.add(v);}
        void setPadding(int a,int b,int c,int d){}
        void setBackground(Object value){}
    }
    static class DesignSystem {
        static final int TEXT=1,MUTED=2,SURFACE=3,EDGE=4;
        static LinearLayout horizontal(BoardRefresh a){return new LinearLayout();}
        static LinearLayout vertical(BoardRefresh a){return new LinearLayout();}
        static Object shape(BoardRefresh a,int b,int c,int d){return null;}
    }
    static class Worker extends ArrayDeque<Runnable> {
        boolean isShutdown(){return false;}
        void execute(Runnable job){add(job);}
    }
    Worker io=new Worker();
    void runOnUiThread(Runnable job){job.run();}
    boolean alive=true;
    boolean isFinishing(){return !alive;}
    int dp(int x){return x;}
    LinearLayout body=new LinearLayout();
    TextView status=new TextView(),compareButton;
    TextView action(String name,Runnable task){
        TextView item=new TextView();item.text=name;item.click=task;
        if(name.equals("Compare sources"))compareButton=item;
        return item;
    }
    TextView label(String name,int size,int color,boolean bold){return action(name,null);}
    void show(JSONObject row,String label){throw new AssertionError("Unexpected view");}
    void compare(){throw new AssertionError("Unexpected comparison");}
    JSONArray sources=new JSONArray(),next;
    int reads;
    BoardRefresh(){
""" + toolbar + "\n    }\n" + refresh + r"""
    void check(String mode){
        int expected=0;
        if(!mode.equals("start")){
            next=new JSONArray(2);refresh("");io.remove().run();expected++;
            if(body.children.size()!=2||sources!=next||!compareButton.enabled)throw new AssertionError("Initial list");
        }
        next=null;
        String result=switch(mode){case "delete"->"Source deleted.";case "pin"->"Source pinned.";default->"";};
        refresh(result);
        if(mode.equals("destroyed"))alive=false;
        io.remove().run();expected++;
        if(mode.equals("destroyed")){
            if(body.children.size()!=2||!io.isEmpty())throw new AssertionError("Updated retired board");
            return;
        }
        int retries=mode.equals("repeat")?2:1;
        for(int i=1;i<=retries;i++){
            if(!io.isEmpty()||reads!=expected||sources.length()!=0||compareButton.enabled||
               body.children.size()!=1||!(body.children.get(0) instanceof TextView retry)||retry.click==null||
               !status.text.contains(result)||!status.text.contains("unavailable")){
                failed.add(mode+": old cards="+body.children.size()+" rows="+sources.length()+" compare="+compareButton.enabled);
                return;
            }
            if(i==retries)next=new JSONArray(mode.equals("delete")?1:3);
            retry.click.run();
            if(io.size()!=1)throw new AssertionError("Retry must enqueue one listing only");
            io.remove().run();expected++;
        }
        if(!io.isEmpty()||reads!=expected||sources!=next||!compareButton.enabled||
           body.children.size()!=next.length()||!status.text.contains(result)||status.text.contains("unavailable"))
            throw new AssertionError(mode+" did not recover");
    }
    public static void main(String[] args){
        for(String mode:List.of("delete","pin","start","repeat","destroyed"))new BoardRefresh().check(mode);
        if(!failed.isEmpty())throw new AssertionError(failed);
    }
}
"""
    fixture = tmp_path / "BoardRefresh.java"
    fixture.write_text(program, encoding="utf-8")
    subprocess.run([compiler, "-encoding", "UTF-8", "-d", tmp_path, fixture], check=True, timeout=30)
    subprocess.run([runtime, "-cp", tmp_path, "BoardRefresh"], check=True, timeout=15)
