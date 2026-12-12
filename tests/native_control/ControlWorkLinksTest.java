package com.asterion.control;

import com.asterion.control.ControlCognitionActivity.WorkLinks;
import com.asterion.control.ControlCognitionActivity.WorkEvidence;
import org.json.JSONArray;
import org.json.JSONObject;

/** Detached task snapshots only. No workers, UI, app storage or runtime. */
public final class ControlWorkLinksTest {
    private static int cases;
    private static void check(boolean ok,String detail){
        cases++;
        if(!ok)throw new AssertionError(detail);
    }
    private static JSONObject row(String id,Object... inputs)throws Exception{
        JSONArray dependencies=new JSONArray();
        for(Object input:inputs)dependencies.put(input);
        return new JSONObject().put("id",id).put("dependencies",dependencies);
    }
    private static WorkLinks read(JSONArray rows){
        String original=rows.toString();
        WorkLinks links=new WorkLinks();
        links.collect(rows);
        for(int i=0;i<rows.length();i++)links.locate(i,rows.optJSONObject(i));
        check(original.equals(rows.toString()),"read mutated task evidence");
        return links;
    }
    private static void ordinary()throws Exception{
        JSONArray rows=new JSONArray().put(row("a")).put(row("b")).put(row("join","a","b"))
            .put(row("next","join")).put(row("other"));
        WorkLinks links=read(rows);
        WorkLinks.Node node=links.resolved("join");
        check(node.row==2&&node.inputs.size()==2&&node.outputs.size()==1,"direct relationship count");
        check(node.at(0).row==0&&node.at(1).row==1&&node.at(2).row==3,"prerequisites before dependents");
        check(links.resolved("a").outputs.get(0)==node,"reverse edge");
        check(links.resolved("next").inputs.get(0)==node,"forward edge");
        check(links.resolved("other")==null&&!links.limited,"isolated tasks are not relationships");
        JSONArray shuffled=new JSONArray().put(rows.get(2)).put(JSONObject.NULL).put(rows.get(1)).put(rows.get(0));
        WorkLinks after=read(shuffled);
        check(after.resolved("join").row==0&&after.resolved("join").at(0).row==3,"re-resolve across sparse reorder");
        check(after.resolved("join").size()==2&&after.resolved("next")==null,"retired edge remained visible");
        check(node.row==2&&node.size()==3,"new projection mutated previous snapshot");
    }
    private static void absent()throws Exception{
        JSONArray rows=new JSONArray().put(row("source")).put(row("source"))
            .put(row("hidden").put("deletionPending",true))
            .put(row("cancelled").put("operation","revoked"))
            .put(row("masked").put("withheld",true))
            .put(row("subject","source","missing","hidden","cancelled","masked",JSONObject.NULL,"subject",42,"x".repeat(201)))
            .put(row("retained").put("retainedInputs",new JSONArray().put(new JSONObject().put("id","subject"))));
        WorkLinks links=read(rows);
        WorkLinks.Node subject=links.resolved("subject");
        check(subject.inputs.size()==9&&subject.outputs.isEmpty(),"declared inputs only");
        for(WorkLinks.Node input:subject.inputs)check(input.row<0,"ambiguous or unavailable input navigable");
        for(String id:new String[]{"source","hidden","cancelled","missing","masked","retained",null})
            check(links.resolved(id)==null,"withheld task resolved");
        JSONObject masked=new JSONObject(){
            @Override public JSONArray optJSONArray(String key){throw new AssertionError("inspected hidden inputs");}
        }.put("id","private").put("redacted",true);
        WorkLinks privateLinks=read(new JSONArray().put(masked).put(row("a","private","unknown-flag"))
            .put(row("unknown-flag").put("deletionPending",JSONObject.NULL)));
        check(privateLinks.resolved("private")==null&&privateLinks.resolved("unknown-flag")==null,
            "redaction or unknown disclosure state ignored");
        WorkLinks repeated=read(new JSONArray().put(row("a")).put(row("b","a","a")));
        check(repeated.resolved("b").size()==1&&repeated.resolved("a").size()==1,"duplicated relationship");
        WorkLinks cycle=read(new JSONArray().put(row("a","b")).put(row("b","a")));
        check(cycle.resolved("a").at(0).at(0)==cycle.resolved("a"),"local navigation lost a cyclic edge");
    }
    private static JSONObject snapshot(JSONObject task)throws Exception{
        return new JSONObject().put("tasks",new JSONArray().put(task)).put("work",new JSONObject().put("revision",7L));
    }
    private static JSONObject report()throws Exception{
        return row("s").put("operation","synthetic").put("createdAt",99L).put("result",new JSONObject());
    }
    private static void evidence()throws Exception{
        WorkEvidence open=new WorkEvidence(0);
        JSONObject before=snapshot(report());
        JSONObject next=snapshot(report().put("createdAt",99).put("status","completed"));
        next.getJSONObject("work").put("revision",8);
        check(open.current(before,next),"ordinary task progress closed evidence");
        WorkEvidence preview=open.resultPreview();
        JSONObject pending=snapshot(report().put("status","blocked").put("reason","reconciliation_required"));
        JSONObject reviewed=snapshot(report().put("status","blocked").put("reason","reconciled_objective_incomplete"));
        check(!preview.current(pending,reviewed)&&open.current(pending,reviewed),"A stale result survived a changed review");
        check(!preview.current(reviewed,next)&&open.current(reviewed,next),"An old result still described the new outcome");
        JSONObject same=new JSONObject(reviewed.toString());
        same.getJSONObject("work").put("revision",9);
        check(preview.current(reviewed,same),"Unrelated task progress closed the current preview");
        same.getJSONArray("tasks").getJSONObject(0).put("objectiveComplete",false);
        check(!preview.current(reviewed,same),"Changed objective receipt left a stale preview");
        check(!preview.current(reviewed,snapshot(report().put("status","blocked").put("reason","reconciled_objective_incomplete")
            .put("withheld",true))),"Result preview survived a withdrawal");
        check(!new WorkEvidence(1).current(before,next),"missing ordinal accepted");
        check(!new WorkEvidence(-1).current(before,next),"negative ordinal accepted");
        for(String flag:new String[]{"withheld","deletionPending","redacted","hidden","deleted","revoked"}){
            check(!open.current(before,snapshot(report().put(flag,true))),"withdrawn marker accepted: "+flag);
            check(!open.current(before,snapshot(report().put(flag,"false"))),"coerced marker accepted: "+flag);
            check(open.current(before,snapshot(report().put(flag,false))),"published receipt rejected: "+flag);
        }
        check(!open.current(before,snapshot(report().put("operation","revoked"))),"revoked task visible");
        check(!open.current(before,snapshot(report().put("operation","different"))),"changed operation accepted");
        check(!open.current(before,snapshot(report().put("createdAt",199L))),"new owner of reused task id");
        check(!open.current(before,snapshot(report().put("createdAt","99"))),"coerced creation receipt");
        check(!open.current(before,snapshot(report().put("id","S"))),"case folded identifier");
        check(!open.current(before,snapshot(report().put("id","q".repeat(201)))),"unbounded identifier");
        JSONObject removed=report();removed.remove("result");
        check(!open.current(before,snapshot(removed)),"withdrawn result");
        next.getJSONObject("work").put("revision",6L);
        check(!open.current(before,next),"rollback");
        next.getJSONObject("work").put("revision","8");
        check(!open.current(before,next),"string revision");
        JSONObject bounded=new JSONObject(){
            @Override public Object opt(String key){
                if("objective".equals(key)||"request".equals(key)||"result".equals(key)||"checkpoint".equals(key))
                    throw new AssertionError("inspected private task material");
                return super.opt(key);
            }
        };
        bounded.put("id","s").put("operation","synthetic").put("createdAt",99L).put("result",new JSONObject());
        check(open.current(before,snapshot(bounded)),"metadata-only evidence comparison failed");
        JSONArray isolated=new JSONArray(){
            @Override public JSONObject optJSONObject(int index){
                if(index!=0)throw new AssertionError("unexpected task lookup");
                return super.optJSONObject(index);
            }
        }.put(bounded).put(new JSONObject());
        check(open.current(before,snapshot(report()).put("tasks",isolated)),"row-local comparison failed");
    }

    private static void withdrawnCards()throws Exception{
        String op="cognition.language.translate";
        for(String flag:new String[]{"withheld","deletionPending","redacted","hidden","deleted","revoked","operation"}){
            JSONObject withdrawn=new JSONObject(){
                @Override public Object opt(String key){
                    if("result".equals(key)||"request".equals(key)||"objective".equals(key)||"checkpoint".equals(key)
                        ||"dependencies".equals(key))throw new AssertionError("Read withdrawn task data");
                    return super.opt(key);
                }
            }.put("id","old").put("operation",op).put("status","blocked").put("createdAt",1L);
            if("operation".equals(flag))withdrawn.put("operation","revoked");else withdrawn.put(flag,true);
            JSONObject visible=row("live","old").put("operation",op).put("status","blocked").put("createdAt",2L);
            JSONArray tasks=new JSONArray().put(withdrawn).put(visible);
            ControlCognitionActivity.WorkRows rows=new ControlCognitionActivity.WorkRows(tasks.length()+1);
            rows.links.collect(tasks);
            for(int i=0;i<tasks.length();i++)rows.visit(i,"blocked",tasks.getJSONObject(i));
            java.util.ArrayList<Integer> shown=new java.util.ArrayList<>();
            rows.display(40,shown::add);
            check(shown.equals(java.util.List.of(1)),"Withdrawal did not retire the card: "+flag);
            check(rows.links.resolved("old")==null&&rows.links.resolved("live")!=null,"Withdrawal left a dependency target: "+flag);
            check(ControlCognitionActivity.workResultPreview(op,withdrawn,1200).isEmpty(),"Work preview read a withdrawn result: "+flag);
            // Reuse of the same ID cannot turn a withdrawn dependency into a valid target.
            rows.visit(2,"blocked",row("old").put("operation",op).put("status","blocked"));
            check(rows.links.resolved("old")==null,"A hidden duplicate resolved through another card");
        }
    }

    private static void bounded()throws Exception{
        JSONArray rows=new JSONArray().put(row("root"));
        for(int n=0;n<WorkLinks.LIMIT+11;n++)rows.put(row("task-"+n,"root"));
        WorkLinks links=read(rows);
        WorkLinks.Node root=links.resolved("root");
        check(links.limited&&root.size()==WorkLinks.LIMIT,"edge budget exceeded or truncation concealed");
        check(links.resolved("task-0")==null&&root.at(0).row==rows.length()-1,"newest connections omitted");
        rows.put(row("root"));
        check(read(rows).resolved("root")==null,"duplicate outside edge budget silently accepted");
        JSONArray exact=new JSONArray().put(row("a"));
        for(int n=0;n<WorkLinks.LIMIT;n++)exact.put(row("t-"+n,"a"));
        check(!read(exact).limited,"exactly full index labelled incomplete");
    }
    public static void main(String[] args)throws Exception{
        ordinary();absent();bounded();evidence();withdrawnCards();
        System.out.println(cases+" dependency index assertions passed");
    }
}
