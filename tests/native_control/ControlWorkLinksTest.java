package com.asterion.control;

import com.asterion.control.ControlCognitionActivity.WorkLinks;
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
        ordinary();absent();bounded();
        System.out.println(cases+" dependency index assertions passed");
    }
}
