package com.asterion.control;

import java.io.BufferedReader;
import java.io.InputStreamReader;
import java.nio.charset.StandardCharsets;
import java.util.HashMap;
import java.util.List;
import java.util.Map;
import org.json.JSONArray;
import org.json.JSONObject;
import static com.asterion.control.ControlFilesOperator.*;

/** No Android or native implementation is replaced by this class in production. */
public final class ControlFilesOperatorTest {
    static final String REV="a".repeat(64),HASH="b".repeat(64);
    static void check(boolean ok){if(!ok)throw new AssertionError();}
    interface Check {void execute()throws Exception;}
    static void refuse(Check check)throws Exception{
        try{check.execute();}catch(InvalidInput|Changed|UnsupportedOperationException|org.json.JSONException expected){return;}
        throw new AssertionError("Unexpected typed operation acceptance");
    }
    static final class Sample implements Source {
        JSONObject state,grants,object,receipt;
        int runs;
        Sample()throws Exception{
            state=new JSONObject("""
              {"manifest":{"version":2,"profile":"knowledge","id":"Estimate","dependencies":{},"embedded":{},
              "entrypoints":["cost"],"objects":{}}}
              """).put("revision",REV);
            state.getJSONObject("manifest").getJSONObject("objects").put("cost",HASH);
            grants=new JSONObject("""
              {"grants":{"edit":false,"compute.wasm":false}}
              """);
            object=new JSONObject("""
              {"id":"cost","type":"core:operator","refs":[],"value":{
               "inputs":{"units":"int","active":"bool"},"output":"int","requires":[],"ensures":[],
               "body":{"op":"if","cond":{"op":"input","name":"active"},
               "then":{"op":"input","name":"units"},"else":{"op":"lit","value":0}}}}
              """);
            receipt=new JSONObject("""
              {"version":2,"entrypoint":"Estimate/cost","numeric":"safe-int-v1","steps":4,
              "inputs":{"active":true,"units":7},"result":7,"seed":0,"dependencies":{},
              "configuration":{"grants":[]},"trace":[{"enter":"Estimate/cost"},{"exit":"Estimate/cost"}]}
              """);
            receipt.getJSONObject("dependencies").put("Estimate",REV);
        }
        public String request(String json)throws Exception{
            JSONObject q=new JSONObject(json);
            return switch(q.getString("method")){
                case "inspect"->{check(q.length()==1);yield state.toString();}
                case "capabilities"->{check(q.length()==1);yield grants.toString();}
                case "object"->{check(q.length()==2&&"cost".equals(q.get("id")));yield object.toString();}
                case "run"->{
                    check(q.length()==3&&"Estimate/cost".equals(q.get("entry")));
                    JSONObject in=q.getJSONObject("inputs");
                    check(in.length()==2&&Boolean.TRUE.equals(in.get("active"))&&in.getInt("units")==7);
                    runs++;yield receipt.toString();
                }
                default->throw new AssertionError("Out-of-scope request "+q);
            };
        }
    }

    private static void testBoundary()throws Exception{
        Sample s=new Sample();List<Entry> entries=catalog(s);
        check(entries.size()==1&&s.runs==0);
        Entry e=entries.get(0);
        Map<String,Object> input=values(e,Map.of("active","true","units","7"));
        Result result=run(s,e,input);
        check(result.entry().equals(e)&&result.inputs().equals(input)&&result.value().equals(7)&&s.runs==1);
        for(String bad:List.of(""," 42","0.1","+1","1e10","9007199254740992","-9007199254740992","１２３")){
            refuse(()->values(e,Map.of("active","true","units",bad)));
        }
        refuse(()->values(e,Map.of("active","TRUE","units","7")));
        refuse(()->values(e,Map.of("active","true")));
        refuse(()->run(s,e,Map.of("active","true","units",7)));
        refuse(()->run(s,e,Map.of("active",true,"units",7,"path","ignored")));
        check(s.runs==1);
        for(String key:List.of("edit","compute.wasm","newGrant")){
            Sample changed=new Sample();changed.grants.getJSONObject("grants").put(key,true);
            refuse(()->run(changed,e,input));check(changed.runs==0);
        }
        for(String item:List.of("revision","object","root","deps","entry","profile","wasm","ref","abi","requires","ensures")){
            Sample changed=new Sample();
            JSONObject manifest=changed.state.getJSONObject("manifest");
            switch(item){
                case "revision"->changed.state.put("revision",HASH);
                case "object"->manifest.getJSONObject("objects").put("cost",REV);
                case "root"->manifest.put("id","Other");
                case "deps"->manifest.put("dependencies",new JSONObject().put("Other",REV));
                case "entry"->manifest.put("entrypoints",new JSONArray());
                case "profile"->manifest.put("profile","model");
                case "wasm"->changed.object.put("type","component:wasm");
                case "ref"->changed.object.getJSONArray("refs").put("Other/resource");
                case "abi"->changed.object.getJSONObject("value").put("abi","component");
                case "requires","ensures"->changed.object.getJSONObject("value").getJSONArray(item).put(new JSONObject().put("op","read"));
            }
            refuse(()->run(changed,e,input));check(changed.runs==0);
        }
        for(String op:List.of("call","read","component:wasm","map","random32","field","unknown")){
            Sample changed=new Sample();
            // The false branch is unselected; it must still be checked.
            changed.object.getJSONObject("value").getJSONObject("body").put("else",new JSONObject().put("op",op));
            check(catalog(changed).isEmpty());refuse(()->run(changed,e,input));check(changed.runs==0);
        }
        for(String item:List.of("revision","address","trace","grant","input","output","steps","seed","version","numeric")){
            Sample changed=new Sample();
            JSONObject r=changed.receipt;
            switch(item){
                case "revision"->r.getJSONObject("dependencies").put("Estimate",HASH);
                case "address"->r.put("entrypoint","Elsewhere/cost");
                case "trace"->r.getJSONArray("trace").put(new JSONObject().put("enter","Other/run"));
                case "grant"->r.getJSONObject("configuration").getJSONArray("grants").put("compute.wasm");
                case "input"->r.getJSONObject("inputs").put("units","7");
                case "output"->r.put("result",true);
                case "steps"->r.put("steps",0);
                case "seed"->r.put("seed",1);
                case "version"->r.put("version","2");
                case "numeric"->r.put("numeric","float");
            }
            refuse(()->run(changed,e,input));check(changed.runs==1);
        }
    }

    /** Test-only pipe to the pinned host C ABI. Java produces each request;
     * Python supplies the two fresh handles and passes each response back. */
    private static final BufferedReader replies=new BufferedReader(new InputStreamReader(System.in,StandardCharsets.UTF_8));
    private static Source source(String phase){
        return q->{
            System.out.println(new JSONObject().put("phase",phase).put("q",new JSONObject(q)));
            String line=replies.readLine();if(line==null)throw new AssertionError("Host closed");
            return line;
        };
    }
    public static void main(String[] args)throws Exception{
        if(args.length==0){testBoundary();System.out.println("passed");return;}
        List<Entry> options=catalog(source("catalog"));
        JSONArray names=new JSONArray();
        Entry selected=null;
        for(Entry item:options){names.put(item.name());if(item.name().equals(args[0]))selected=item;}
        check(selected!=null);
        Map<String,String> form=new HashMap<>();
        JSONObject provided=new JSONObject(args[1]);
        for(var it=provided.keys();it.hasNext();){String name=(String)it.next();form.put(name,provided.getString(name));}
        JSONObject report=new JSONObject().put("offered",names).put("revision",selected.pin().revision())
            .put("hash",selected.objectHash()).put("address",selected.address());
        try{
            Result output=run(source("run"),selected,values(selected,form));
            report.put("result",output.value()).put("steps",output.steps());
        }catch(Changed stale){report.put("changed",true);}
        System.out.println(new JSONObject().put("done",report));
    }
}
