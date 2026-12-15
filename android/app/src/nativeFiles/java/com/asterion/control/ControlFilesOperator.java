package com.asterion.control;

import java.nio.charset.StandardCharsets;
import java.util.ArrayList;
import java.util.Collections;
import java.util.LinkedHashMap;
import java.util.List;
import java.util.Map;
import java.util.Set;
import java.util.TreeMap;
import org.json.JSONArray;
import org.json.JSONObject;

/**
 * Read-only typed surface over WP09 v2 core. No model, source compiler, component
 * grant, document mutation, dependency access, indirect call or fallback evaluator.
 * The SDK executes the computation; this host only admits the shape and checks the
 * returned native receipt against the selection and exact submitted values.
 */
final class ControlFilesOperator {
    private ControlFilesOperator(){}
    interface Source { String request(String request)throws Exception; }
    record Pin(String document,String profile,String revision){}
    record Entry(Pin pin,String name,String objectHash,Map<String,String> inputs,String output){
        Entry {inputs=Collections.unmodifiableMap(new TreeMap<>(inputs));}
        String address(){return pin.document()+"/"+name;}
    }
    record Result(Entry entry,Map<String,Object> inputs,Object value,long steps){
        Result {inputs=Collections.unmodifiableMap(new LinkedHashMap<>(inputs));}
    }
    private record Root(Pin pin,JSONObject objects,List<String> names){}
    private static final long SAFE=9_007_199_254_740_991L;
    private static final Set<String> TYPES=Set.of("int","bool","string");
    static final class Changed extends Exception {}
    static final class InvalidInput extends Exception {
        final String field;
        InvalidInput(String field){this.field=field;}
    }

    private static void require(boolean valid){
        if(!valid)throw new UnsupportedOperationException("Unsupported Asterion calculation");
    }
    private static boolean whole(Object raw){return raw instanceof Integer||raw instanceof Long;}
    private static long integer(Object raw){
        require(whole(raw));long n=((Number)raw).longValue();require(n>=-SAFE&&n<=SAFE);return n;
    }
    private static String text(Object raw){require(raw instanceof String);return (String)raw;}
    private static String id(Object raw){
        String name=text(raw);require(name.matches("[A-Za-z][A-Za-z0-9._-]{0,127}"));return name;
    }
    private static String digest(Object raw){
        String hash=text(raw);require(hash.matches("[0-9a-f]{64}"));return hash;
    }
    private static void keys(JSONObject value,String...names){
        require(value.length()==names.length);
        for(String name:names)require(value.has(name));
    }
    private static String kind(Object raw){
        if(whole(raw)){integer(raw);return "int";}
        if(raw instanceof Boolean)return "bool";
        String s=text(raw);
        require(s.length()<=8192&&StandardCharsets.UTF_8.newEncoder().canEncode(s));
        return "string";
    }
    private static JSONObject request(Source source,JSONObject q)throws Exception{
        String raw=source.request(q.toString());
        require(raw!=null&&raw.length()<=1_048_576);
        return new JSONObject(raw);
    }
    private static JSONObject method(String name)throws Exception{return new JSONObject().put("method",name);}

    private static Root root(Source source)throws Exception{
        JSONObject state=request(source,method("inspect"));
        JSONObject manifest=state.getJSONObject("manifest");
        require(integer(manifest.get("version"))==2);
        String profile=text(manifest.get("profile"));
        require(Set.of("intelligence","knowledge","asset").contains(profile));
        require(manifest.getJSONObject("dependencies").length()==0&&manifest.getJSONObject("embedded").length()==0);
        Pin pin=new Pin(id(manifest.get("id")),profile,digest(state.get("revision")));
        JSONObject grants=request(source,method("capabilities")).getJSONObject("grants");
        keys(grants,"edit","compute.wasm");
        require(Boolean.FALSE.equals(grants.get("edit"))&&Boolean.FALSE.equals(grants.get("compute.wasm")));
        JSONArray entries=manifest.getJSONArray("entrypoints");
        // Form and catalogue limits bound this phone view, never native reasoning or stored work.
        require(entries.length()<=256);
        List<String> names=new ArrayList<>();
        for(int i=0;i<entries.length();i++){
            String name=id(entries.get(i));require(!names.contains(name));names.add(name);
        }
        return new Root(pin,manifest.getJSONObject("objects"),names);
    }

    /** Check every branch, not just the one that would run for the current inputs. */
    private static String type(JSONObject node,Map<String,String> fields,int depth)throws Exception{
        require(depth<=48);
        String op=text(node.get("op"));
        switch(op){
            case "lit":keys(node,"op","value");return kind(node.get("value"));
            case "input":{
                keys(node,"op","name");
                String name=id(node.get("name"));require(fields.containsKey(name));return fields.get(name);
            }
            case "if":{
                keys(node,"op","cond","then","else");
                require("bool".equals(type(node.getJSONObject("cond"),fields,depth+1)));
                String yes=type(node.getJSONObject("then"),fields,depth+1);
                require(yes.equals(type(node.getJSONObject("else"),fields,depth+1)));return yes;
            }
        }
        require(Set.of("length","not","and","or","eq","lt","add","sub","mul","mod","quot").contains(op));
        keys(node,"op","args");
        JSONArray args=node.getJSONArray("args");
        boolean unary=op.equals("length")||op.equals("not");
        require(args.length()==(unary?1:2));
        String first=type(args.getJSONObject(0),fields,depth+1);
        if(!unary)require(first.equals(type(args.getJSONObject(1),fields,depth+1)));
        return switch(op){
            case "length"->{require("string".equals(first));yield "int";}
            case "not","and","or"->{require("bool".equals(first));yield "bool";}
            case "eq"->"bool";
            default->{require("int".equals(first));yield op.equals("lt")?"bool":"int";}
        };
    }

    private static Entry inspect(Source source,Root root,String name)throws Exception{
        require(root.names.contains(name));
        String hash=digest(root.objects.get(name));
        JSONObject obj=request(source,method("object").put("id",name));
        keys(obj,"id","refs","type","value");
        require(name.equals(obj.get("id"))&&"core:operator".equals(obj.get("type"))&&obj.getJSONArray("refs").length()==0);
        JSONObject op=obj.getJSONObject("value");
        keys(op,"inputs","body","requires","ensures","output");
        // An assertion can run an arbitrary second expression. Do not ignore it.
        require(op.getJSONArray("requires").length()==0&&op.getJSONArray("ensures").length()==0);
        JSONObject signature=op.getJSONObject("inputs");require(signature.length()<=32);
        Map<String,String> fields=new TreeMap<>();
        for(var it=signature.keys();it.hasNext();){
            String key=id(it.next()), field=text(signature.get(key));require(TYPES.contains(field));fields.put(key,field);
        }
        String output=type(op.getJSONObject("body"),fields,0);
        require(output.equals(op.get("output")));
        return new Entry(root.pin,name,hash,fields,output);
    }

    static List<Entry> catalog(Source source)throws Exception{
        Root root=root(source);
        List<Entry> supported=new ArrayList<>();
        for(String name:root.names){
            try{supported.add(inspect(source,root,name));}
            catch(UnsupportedOperationException ignored){/* Never offer unsupported entries. */}
        }
        return List.copyOf(supported);
    }

    static Map<String,Object> values(Entry selected,Map<String,String> form)throws InvalidInput{
        require(selected.inputs.keySet().equals(form.keySet()));
        Map<String,Object> fields=new LinkedHashMap<>();
        for(var field:selected.inputs.entrySet()){
            String name=field.getKey(),raw=form.get(name);
            try{
                require(raw!=null);
                Object value=switch(field.getValue()){
                    case "int"->{require(raw.matches("-?[0-9]{1,16}"));yield Long.parseLong(raw);}
                    case "bool"->{require(raw.equals("true")||raw.equals("false"));yield Boolean.valueOf(raw);}
                    case "string"->raw;
                    default->throw new UnsupportedOperationException();
                };
                require(kind(value).equals(field.getValue()));fields.put(name,value);
            }catch(UnsupportedOperationException|NumberFormatException invalid){throw new InvalidInput(name);}
        }
        return Collections.unmodifiableMap(fields);
    }

    static Entry recheck(Source fresh,Entry selected)throws Exception{
        Root current=root(fresh);
        if(!selected.pin.equals(current.pin)||!current.names.contains(selected.name)
                ||!selected.equals(inspect(fresh,current,selected.name)))throw new Changed();
        return selected;
    }

    /** Open a fresh read-only handle for this callback. No user-supplied method,
     * entry address, grants or native options can be forwarded. */
    static Result run(Source fresh,Entry selected,Map<String,Object> submitted)throws Exception{
        recheck(fresh,selected);
        Map<String,Object> inputs=new LinkedHashMap<>(submitted);
        require(inputs.keySet().equals(selected.inputs.keySet()));
        JSONObject wire=new JSONObject();
        for(var field:inputs.entrySet()){
            require(kind(field.getValue()).equals(selected.inputs.get(field.getKey())));
            wire.put(field.getKey(),field.getValue());
        }
        String address=selected.address();
        JSONObject receipt=request(fresh,method("run").put("entry",address).put("inputs",wire));
        require(integer(receipt.get("version"))==2&&"safe-int-v1".equals(receipt.get("numeric"))
            &&address.equals(receipt.get("entrypoint"))&&integer(receipt.get("seed"))==0);
        JSONObject dependencies=receipt.getJSONObject("dependencies");
        keys(dependencies,selected.pin.document);
        require(selected.pin.revision.equals(dependencies.get(selected.pin.document)));
        require(receipt.getJSONObject("configuration").getJSONArray("grants").length()==0);
        JSONArray trace=receipt.getJSONArray("trace");
        require(trace.length()==2);
        JSONObject enter=trace.getJSONObject(0),exit=trace.getJSONObject(1);keys(enter,"enter");keys(exit,"exit");
        require(address.equals(enter.get("enter"))&&address.equals(exit.get("exit")));
        JSONObject echoed=receipt.getJSONObject("inputs");require(echoed.length()==inputs.size());
        for(var field:inputs.entrySet()){
            Object a=field.getValue(),b=echoed.get(field.getKey());
            require(whole(a)?integer(a)==integer(b):a.equals(b));
        }
        Object value=receipt.get("result");long steps=integer(receipt.get("steps"));
        require(steps>0&&selected.output.equals(kind(value)));
        return new Result(selected,inputs,value,steps);
    }
}
