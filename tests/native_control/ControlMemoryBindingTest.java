package com.asterion.control;

import com.asterion.control.ControlCognitionActivity.MemoryInput;
import com.asterion.control.ControlCognitionActivity.MemoryRead;
import com.asterion.control.ControlCognitionActivity.MemoryRead.Binding;
import com.asterion.control.ControlCognitionActivity.MemoryRead.Rows;
import java.io.File;
import javax.crypto.KeyGenerator;
import org.json.JSONArray;
import org.json.JSONObject;

/**
 * JVM test against the compiled Activity's binding decisions and the real
 * encrypted store. Supply an empty temporary directory, never an app store.
 */
public final class ControlMemoryBindingTest {
    private static int cases;

    private static void check(boolean value,String name) {
        cases++;
        if(!value)throw new AssertionError(name);
    }

    private static void drafts(){
        MemoryInput legacy=new MemoryInput("submitted",null);
        check(legacy.draft().equals("submitted"),"restore legacy submitted query");
        StringBuilder text=new StringBuilder("draft");
        MemoryInput edited=legacy.edit(text);
        text.append(" changed");
        check(edited.draft().equals("draft")&&edited.submitted().equals("submitted"),"freeze unsubmitted draft separately");
        MemoryInput restored=new MemoryInput(edited.submitted(),edited.draft());
        check(restored.equals(edited),"restore both editor and result context");
        MemoryInput submitted=restored.submit();
        check(submitted.submitted().equals("draft")&&submitted.draft().equals("draft"),"submit explicitly");
        MemoryInput cleared=submitted.edit("");
        check(cleared.submitted().equals("draft")&&cleared.draft().isEmpty(),"deleting input is not a blank search");
        check(new MemoryInput(cleared.submitted(),cleared.draft()).draft().isEmpty(),"do not refill cleared draft");
        check(cleared.submit().submitted().isEmpty(),"explicit blank search");
        check(cleared.submit().edit("later").submitted().isEmpty(),"new editor text cannot start a background search");
    }

    private static void reads() throws Exception {
        MemoryRead read=new MemoryRead(3,"term","A",100,false);
        JSONObject request=read.request();
        check(request.getString("operation").equals("memory.recall")
            &&request.getString("query").equals("term")
            &&request.getString("project").equals("A")
            &&request.getInt("limit")==100,"freeze all request inputs");
        request.put("project","B");
        check(read.request().getString("project").equals("A"),"request alias escaped");
        check(read.lookup(),"reapply nonblank search after observer notification");
        MemoryRead blank=new MemoryRead(3,"","A",100,false);
        MemoryRead manual=new MemoryRead(3,"","A",100,true);
        check(!blank.lookup()&&manual.lookup(),"explicit blank search survives coalescing");
        check(manual.binding(manual,true,true,false)==Binding.ROWS,"preserve a new draft during manual search");
        check(read.binding(read,false,false,true)==Binding.HIDDEN,"stopped activity must not bind");
        check(read.binding(read,true,false,true)==Binding.WORKSPACE,"ordinary active redraw");
        check(read.binding(read,true,true,false)==Binding.UNCHANGED,"do not interrupt typing for unrelated work");
        check(read.binding(read,true,true,true)==Binding.ROWS,"invalidate rows without rebuilding editor");
        for(MemoryRead current:new MemoryRead[]{
            new MemoryRead(4,"term","A",100,false),blank,
            new MemoryRead(3,"term","B",100,false),
            new MemoryRead(3,"term","A",200,false),
            new MemoryRead(3,"term","A",100,true)}) {
            check(read.binding(current,true,false,true)==Binding.RETRY,"obsolete read or failure must not bind");
        }
    }

    private static void rowReceipts() throws Exception {
        MemoryRead all=new MemoryRead(1,"","*",100,false);
        MemoryRead query=new MemoryRead(2,"term","*",100,false);
        MemoryRead pending=new MemoryRead(3,"term","A",100,true);
        MemoryRead clear=new MemoryRead(4,"","A",100,true);
        MemoryRead scope=new MemoryRead(5,"","A",100,false);
        JSONArray empty=new JSONArray(),rows=new JSONArray().put(new JSONObject().put("id","fixture"));
        check(all.rows(true,false,null,null)==Rows.LOADING,"unread store is not empty");
        check(all.rows(false,false,null,null)==Rows.UNAVAILABLE,"missing runtime");
        check(all.rows(true,true,rows,empty)==Rows.UNAVAILABLE,"failed read with fallback arrays");
        check(all.rows(true,false,empty,null)==Rows.EMPTY,"verified empty");
        check(all.rows(true,false,rows,null)==Rows.READY,"fresh snapshot");
        check(scope.rows(true,false,empty,null)==Rows.OUT_OF_SCOPE,"project is not the whole store");
        check(scope.rows(true,false,rows,empty)==Rows.OUT_OF_SCOPE,"restricted blank recall");
        check(query.rows(true,false,rows,null)==Rows.SEARCHING,"must not bind unfiltered snapshot");
        check(query.rows(true,false,rows,empty)==Rows.NO_MATCH,"empty query result");
        check(query.rows(true,false,empty,rows)==Rows.READY,"verified matches");
        check(query.rows(true,true,rows,empty)==Rows.UNAVAILABLE,"failed query is not empty");
        check(pending.rows(true,false,rows,null)==Rows.SEARCHING,"pending submitted query");
        check(clear.rows(true,true,rows,null)==Rows.SEARCHING,"explicit blank retry");
        check(clear.rows(false,true,rows,null)==Rows.UNAVAILABLE,"teardown during search");
    }

    private static void keyChanges() throws Exception {
        for(String kind:new String[]{"sources","records","tombstones"}){
            JSONObject prior=new JSONObject().put(kind,new JSONObject().put("a",true));
            JSONObject next=new JSONObject().put(kind,new JSONObject().put("b",true));
            check(MemoryRead.evidenceRemoved(prior,next),"missed equal-size "+kind+" replacement");
            check(!MemoryRead.evidenceRemoved(prior,new JSONObject(prior.toString())),"unchanged "+kind);
            boolean tombstones="tombstones".equals(kind);
            check(MemoryRead.evidenceRemoved(prior,new JSONObject())!=tombstones,"missing "+kind);
            check(MemoryRead.evidenceRemoved(new JSONObject(),next)==tombstones,"new "+kind);
        }
    }

    private static void deletion(File directory) throws Exception {
        String[] files=directory.list();
        check(files!=null&&files.length==0,"empty fixture directory required");
        ControlCognitiveStore store=new ControlCognitiveStore(directory,KeyGenerator.getInstance("AES").generateKey());
        for(String operation:new String[]{"memory.forget","source.delete","conversation.delete"}){
            String scope="conversation:"+operation;
            String source="source-"+operation,record="row-"+operation;
            store.apply("source.put",new JSONObject().put("id",source).put("kind","conversation")
                .put("text","Synthetic source "+operation),scope);
            store.apply("memory.put",new JSONObject().put("id",record).put("text","Synthetic note "+operation)
                .put("source_ids",new JSONArray().put(source)),scope);
            JSONObject before=store.snapshot();
            check(store.recall("synthetic","*",100).length()==1,"missing fixture record");
            String id=switch(operation){
                case "memory.forget" -> record;
                case "source.delete" -> source;
                default -> operation;
            };
            store.apply(operation,new JSONObject().put("id",id),scope);
            JSONObject after=store.snapshot();
            check(MemoryRead.evidenceRemoved(before,after),"missing UI invalidation for "+operation);
            check(after.getJSONArray("memory").length()==0&&store.recall("synthetic","*",100).length()==0,
                "deleted fixture could be rebound");
            check(after.getJSONObject("sources").has(source)==operation.equals("memory.forget"),
                "forgetting a derived record must not delete its source");
        }
        // A surviving record must no longer expose an erased corroborating source.
        JSONArray supports=new JSONArray();
        for(String id:new String[]{"rev-a","rev-b"}){
            store.apply("source.put",new JSONObject().put("id",id).put("kind","project")
                .put("project","Synthetic").put("text","Fixture revision "+id),"project:Synthetic");
            supports.put(new JSONObject().put("source_ids",new JSONArray().put(id)));
        }
        store.apply("memory.put",new JSONObject().put("id","survivor").put("project","Synthetic")
            .put("text","Supported independently").put("supports",supports),"project:Synthetic");
        JSONObject prior=store.snapshot();
        check(store.recall("supported","Synthetic",100).getJSONObject(0)
            .getJSONObject("evidence").length()==2,"both initial evidence branches");
        store.deleteSource("rev-a");
        JSONObject after=store.snapshot();
        check(MemoryRead.evidenceRemoved(prior,after)&&after.getJSONArray("memory").length()==1,
            "refresh surviving rows after evidence loss");
        JSONObject surviving=store.recall("supported","Synthetic",100).getJSONObject(0).getJSONObject("evidence");
        check(surviving.length()==1&&surviving.has("rev-b"),"only independently grounded evidence survives");
    }

    public static void main(String[] args) throws Exception {
        drafts();reads();rowReceipts();keyChanges();deletion(new File(args[0]));
        System.out.println(cases+" memory UI binding assertions passed");
    }
}
