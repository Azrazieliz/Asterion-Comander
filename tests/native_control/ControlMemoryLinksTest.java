package com.asterion.control;

import com.asterion.control.ControlCognitionActivity.MemoryLinks;
import java.io.File;
import java.util.Arrays;
import javax.crypto.KeyGenerator;
import org.json.JSONArray;
import org.json.JSONObject;

/** Read-only projection checks. Use only a fresh directory and synthetic encrypted records. */
public final class ControlMemoryLinksTest {
    private static int cases;
    private static void check(boolean yes,String message){
        cases++;if(!yes)throw new AssertionError(message);
    }
    private static int at(JSONArray rows,String id)throws Exception{
        for(int i=0;i<rows.length();i++)if(id.equals(rows.getJSONObject(i).opt("id")))return i;
        throw new AssertionError("fixture not found: "+id);
    }
    private static JSONObject entry(JSONArray rows,String id)throws Exception{return rows.getJSONObject(at(rows,id));}
    private static JSONObject path(String id)throws Exception{
        return new JSONObject().put("source_ids",new JSONArray().put(id));
    }
    private static void put(ControlCognitiveStore store,String id,String source,String project,String scope)throws Exception{
        JSONObject row=new JSONObject().put("id",id).put("project",project).put("text","Synthetic entry "+id);
        if("join".equals(id))row.put("supports",new JSONArray().put(path("A")).put(path("a")));
        else if("derived".equals(id))row.put("record_ids",new JSONArray().put("left"));
        else row.put("source_ids",new JSONArray().put(source));
        store.apply("memory.put",row,scope);
    }
    private static void related(MemoryLinks links,JSONArray rows,String id,String... expected)throws Exception{
        int node=at(rows,id);int[] actual=links.related(node),wanted=new int[expected.length];
        for(int i=0;i<wanted.length;i++)wanted[i]=at(rows,expected[i]);
        Arrays.sort(wanted);
        check(Arrays.equals(actual,wanted)&&links.count(node)==expected.length,"wrong direct links for "+id);
    }
    private static void boundaries(JSONObject before,JSONArray rows)throws Exception{
        JSONObject state=new JSONObject(before.toString());
        JSONArray listed=new JSONArray();JSONObject records=state.getJSONObject("records");
        for(int i=0;i<MemoryLinks.LIMIT+3;i++){
            String id="bounded-"+i;
            JSONObject item=new JSONObject(entry(rows,"left").toString()).put("id",id);
            listed.put(item);records.put(id,item);
        }
        MemoryLinks capped=new MemoryLinks(state,listed,listed.length(),"*",false);
        check(capped.limited&&capped.count(0)==MemoryLinks.LIMIT-1&&capped.count(MemoryLinks.LIMIT)==0,
            "row budget exceeded or truncation concealed");
        MemoryLinks page=new MemoryLinks(state,listed,40,"*",false);
        check(!page.limited&&page.count(0)==39&&page.count(40)==0,"read entries outside the displayed page");
        int[] detached=page.related(0);detached[0]=-1;
        check(page.related(0)[0]==1,"caller could rewrite another row's navigation");
        JSONArray ids=new JSONArray();
        for(int i=0;i<MemoryLinks.REFERENCES;i++)ids.put("unavailable-"+i);
        ids.put("A");
        listed.getJSONObject(0).put("supports",new JSONArray().put(new JSONObject().put("source_ids",ids).put("record_ids",new JSONArray())));
        MemoryLinks references=new MemoryLinks(state,listed,2,"*",false);
        check(references.limited&&references.count(0)==0,"input reference budget ignored");
        JSONArray paths=new JSONArray();
        for(int i=0;i<MemoryLinks.PATHS;i++)paths.put(new JSONObject().put("record_ids",new JSONArray().put("other")));
        paths.put(path("A").put("record_ids",new JSONArray()));
        listed.getJSONObject(0).put("supports",paths);
        MemoryLinks alternatives=new MemoryLinks(state,listed,2,"*",false);
        check(alternatives.limited&&alternatives.count(0)==0,"alternative path budget ignored");
        JSONObject protectedSource=new JSONObject(){
            @Override public Object opt(String key){
                if("text".equals(key)||"uri".equals(key))throw new AssertionError("inspected private source content");
                return super.opt(key);
            }
        };
        JSONObject source=state.getJSONObject("sources").getJSONObject("A");
        for(String name:new String[]{"id","project","kind","content_identity"})protectedSource.put(name,source.opt(name));
        state.getJSONObject("sources").put("A",protectedSource);
        check(new MemoryLinks(state,rows,40,"*",false).count(at(rows,"left"))==1,"metadata-only lookup failed");
        state.put("revision","5");
        check(new MemoryLinks(state,rows,40,"*",false).count(at(rows,"left"))==0,"untyped revision accepted");
    }

    private static void positions(JSONObject before)throws Exception{
        JSONObject after=new JSONObject(before.toString()).put("tasks",new JSONArray().put(new JSONObject().put("status","running")));
        JSONArray rows=after.getJSONArray("memory");
        MemoryLinks links=new MemoryLinks(after,rows,40,"*",false);
        int[] visible=new int[rows.length()];
        for(int i=0;i<visible.length;i++)visible[i]=i;
        int n=at(rows,"left");
        MemoryLinks.Position selected=new MemoryLinks.Position(n,n,0);
        check(selected.matches(before,after,visible,links),"unrelated work update discarded a verified page");
        check(!new MemoryLinks.Position(n,n,1).matches(before,after,visible,links),"accepted an invalid page offset");
        check(!new MemoryLinks.Position(n,n,MemoryLinks.PAGE).matches(before,after,visible,links),"accepted an empty page");
        check(!new MemoryLinks.Position(-1,n,0).matches(before,after,visible,links),"negative position");
        check(!selected.matches(before,after,new int[0],links),"hidden row reopened");
        int[] shifted=visible.clone();shifted[n]++;
        check(!selected.matches(before,after,shifted,links),"row ordinal was rebound");
        for(String field:new String[]{"id","fingerprint","project","scope"}){
            JSONObject different=new JSONObject(before.toString());
            different.getJSONArray("memory").getJSONObject(n).put(field,"replaced");
            check(!selected.matches(different,after,visible,links),"old "+field+" accepted as current");
        }
        JSONObject missing=new JSONObject(before.toString());missing.remove("revision");
        check(!selected.matches(missing,after,visible,links),"missing receipt");
        missing.put("revision",Long.toString(before.getLong("revision")));
        check(!selected.matches(missing,after,visible,links),"coerced receipt");
        missing.put("revision",before.getLong("revision")-1);
        check(!selected.matches(missing,after,visible,links),"changed revision");
        after.getJSONObject("sources").getJSONObject("A").put("withheld",true);
        check(!selected.matches(before,after,visible,new MemoryLinks(after,rows,40,"*",false)),"withheld relation reopened");
    }

    private static void conversations(ControlCognitiveStore store)throws Exception{
        for(String id:new String[]{"first","second"})
            store.apply("memory.put",new JSONObject().put("id",id).put("text","Synthetic "+id),"conversation:local");
        JSONObject snapshot=store.snapshot();JSONArray rows=snapshot.getJSONArray("memory");
        related(new MemoryLinks(snapshot,rows,40,"*",false),rows,"first","second");
        JSONObject wrong=new JSONObject(snapshot.toString());
        wrong.getJSONObject("sources").getJSONObject("conversation:local").put("conversation_id","another");
        related(new MemoryLinks(wrong,rows,40,"*",false),rows,"first");
        store.deleteConversation("local");
        related(new MemoryLinks(store.snapshot(),rows,40,"*",false),rows,"first");
    }

    private static void encrypted(File location)throws Exception{
        check(location.isDirectory()&&location.list().length==0,"empty temporary store required");
        var key=KeyGenerator.getInstance("AES").generateKey();
        ControlCognitiveStore store=new ControlCognitiveStore(location,key);
        for(String source:new String[]{"A","a"}){
            store.apply("source.put",new JSONObject().put("id",source).put("kind","project").put("project","Synthetic")
                .put("text","identical synthetic content"),"project:Synthetic");
        }
        put(store,"left","A","Synthetic","project:Synthetic");
        put(store,"right","a","Synthetic","project:Synthetic");
        put(store,"join","","Synthetic","project:Synthetic");
        put(store,"derived","","Synthetic","project:Synthetic");
        put(store,"elsewhere","A","Other","project:Other");
        put(store,"different-scope","A","Synthetic","project:Separate");
        JSONObject snapshot=store.snapshot();JSONArray rows=snapshot.getJSONArray("memory");
        String before=snapshot.toString();
        MemoryLinks links=new MemoryLinks(snapshot,rows,40,"*",false);
        related(links,rows,"left","join");related(links,rows,"right","join");
        related(links,rows,"join","left","right");related(links,rows,"derived");
        related(links,rows,"elsewhere");related(links,rows,"different-scope");
        check(snapshot.toString().equals(before),"UI changed the loaded receipt");
        JSONArray scoped=new JSONArray().put(entry(rows,"join")).put(entry(rows,"left")).put(entry(rows,"right"));
        related(new MemoryLinks(snapshot,scoped,2,"Synthetic",false),scoped,"join","left");
        related(new MemoryLinks(snapshot,scoped,3,"Other",false),scoped,"join");
        JSONArray repeated=new JSONArray().put(entry(rows,"join")).put(entry(rows,"left")).put(entry(rows,"left"));
        related(new MemoryLinks(snapshot,repeated,3,"Synthetic",false),repeated,"join");
        JSONArray recall=store.recall("entry","Synthetic",100);
        MemoryLinks matches=new MemoryLinks(snapshot,recall,40,"Synthetic",true);
        related(matches,recall,"join","left","right");related(matches,recall,"derived");
        entry(recall,"left").getJSONObject("evidence").getJSONObject("A").put("content_identity","mismatch");
        related(new MemoryLinks(snapshot,recall,40,"Synthetic",true),recall,"join","right");
        for(String flag:new String[]{"redacted","hidden","withheld","deletionPending","revoked","deleted"}){
            JSONObject changed=new JSONObject(before);
            changed.getJSONObject("sources").getJSONObject("A").put(flag,true);
            related(new MemoryLinks(changed,scoped,3,"Synthetic",false),scoped,"join","right");
        }
        JSONObject missing=new JSONObject(before);missing.getJSONObject("records").remove("left");
        related(new MemoryLinks(missing,scoped,3,"Synthetic",false),scoped,"join","right");
        JSONObject inactive=new JSONObject(before);inactive.getJSONObject("records").getJSONObject("join").put("active",false);
        related(new MemoryLinks(inactive,scoped,3,"Synthetic",false),scoped,"left");
        JSONObject altered=new JSONObject(before);altered.getJSONObject("records").getJSONObject("left").put("fingerprint","other");
        related(new MemoryLinks(altered,scoped,3,"Synthetic",false),scoped,"left");
        JSONObject unavailable=new JSONObject(before);unavailable.remove("revision");
        related(new MemoryLinks(unavailable,scoped,3,"Synthetic",false),scoped,"join");
        JSONObject knowledge=new JSONObject(before);
        JSONObject document=knowledge.getJSONObject("sources").getJSONObject("A");
        document.put("kind","knowledge").put("independently_retained",true);
        related(new MemoryLinks(knowledge,scoped,3,"Synthetic",false),scoped,"join","right");
        document.put("retention_authority","synthetic-fixture-only");
        related(new MemoryLinks(knowledge,scoped,3,"Synthetic",false),scoped,"join","left","right");
        JSONArray mismatched=store.recall("entry","Synthetic",100);
        related(new MemoryLinks(knowledge,mismatched,40,"Synthetic",true),mismatched,"join","right");
        boundaries(snapshot,rows);positions(snapshot);
        ControlCognitiveStore restored=new ControlCognitiveStore(location,key);
        JSONObject reopened=restored.snapshot();
        check(snapshot.getLong("revision")==reopened.getLong("revision"),"read-only index changed store revision");
        related(new MemoryLinks(reopened,scoped,3,"Synthetic",false),scoped,"join","left","right");
        restored.deleteSource("A");JSONObject retained=restored.snapshot();
        related(new MemoryLinks(retained,scoped,3,"Synthetic",false),scoped,"join","right");
        JSONArray live=retained.getJSONArray("memory");
        related(new MemoryLinks(retained,live,40,"Synthetic",false),live,"join","right");
        check(live.length()==2,"source removal did not prune dependent fixtures");
        restored.apply("memory.forget",new JSONObject().put("id","right"),"project:Synthetic");
        related(new MemoryLinks(restored.snapshot(),live,40,"Synthetic",false),live,"join");
        conversations(restored);
    }
    public static void main(String[] args)throws Exception{
        encrypted(new File(args[0]));
        System.out.println(cases+" visible shared-source index and encrypted retention checks passed");
    }
}
