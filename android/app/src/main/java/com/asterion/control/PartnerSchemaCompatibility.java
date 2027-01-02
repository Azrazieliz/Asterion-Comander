package com.asterion.control;

import java.util.ArrayList;
import java.util.List;
import java.util.Map;
import java.util.Set;

/** Prospective containment of signed structural data contracts. Not a
 * semantic mapping, provider performance check, execution or permission. */
final class PartnerSchemaCompatibility {
    record Scalar(String type,String serialized,double number,int characters){}
    record Shape(String type,Map<String,Shape> fields,Set<String> required,Shape item,
        double minimum,double maximum,int minSize,int maxSize,List<Scalar> enumeration){}
    record Port(String path,Shape shape,boolean alwaysPresent){}
    record Binding(String from,String to,boolean providerDeclared){}
    record Edge(Binding binding,boolean guaranteed,List<String> reasons){}
    record Review(List<Edge> edges,List<String> uncoveredRequired,List<String> conflicts,boolean completeStructuralCoverage){}
    private PartnerSchemaCompatibility(){}
    static List<Port> ports(Shape root){ArrayList<Port> results=new ArrayList<>();ports(root,"",true,results);return List.copyOf(results);}
    private static void ports(Shape root,String path,boolean present,List<Port> out){
        for(var e:root.fields.entrySet()){
            String next=path+"/"+e.getKey();boolean required=present&&root.required.contains(e.getKey());
            out.add(new Port(next,e.getValue(),required));ports(e.getValue(),next,required,out);
        }
    }
    private static boolean scalarAccepted(Scalar value,Shape target){
        if(!value.type.equals(target.type)&&!("integer".equals(value.type)&&"number".equals(target.type)))return false;
        if(("number".equals(value.type)||"integer".equals(value.type))&&(value.number<target.minimum||value.number>target.maximum))return false;
        if("string".equals(value.type)&&(value.characters<target.minSize||value.characters>target.maxSize))return false;
        return target.enumeration.isEmpty()||target.enumeration.stream().anyMatch(x->x.serialized.equals(value.serialized));
    }
    private static void containment(Shape source,Shape target,String at,List<String> reasons){
        if(!source.enumeration.isEmpty()){
            for(Scalar v:source.enumeration)if(!scalarAccepted(v,target)){reasons.add(at+": an allowed source enumeration value is not admitted by the destination");break;}
            return;
        }
        if(!source.type.equals(target.type)&&!("integer".equals(source.type)&&"number".equals(target.type))){
            reasons.add(at+": source "+source.type+" is not guaranteed to be destination "+target.type);return;
        }
        if(!target.enumeration.isEmpty()){
            boolean finiteCovered="boolean".equals(source.type)&&target.enumeration.stream().anyMatch(v->"true".equals(v.serialized))&&target.enumeration.stream().anyMatch(v->"false".equals(v.serialized))||
                "null".equals(source.type)&&target.enumeration.stream().anyMatch(v->"null".equals(v.serialized));
            if(!finiteCovered)reasons.add(at+": destination enum restricts the source domain");
        }
        switch(source.type){
            case "object"->{
                for(String required:target.required)if(!source.required.contains(required))reasons.add(at+"/"+required+": destination requires a member that source may omit");
                for(var field:source.fields.entrySet()){
                    Shape dst=target.fields.get(field.getKey());
                    if(dst==null)reasons.add(at+"/"+field.getKey()+": destination closed object does not permit this source member");
                    else containment(field.getValue(),dst,at+"/"+field.getKey(),reasons);
                }
            }
            case "array"->{
                if(source.minSize<target.minSize||source.maxSize>target.maxSize)reasons.add(at+": source array size range exceeds destination bounds");
                if(source.maxSize>0)containment(source.item,target.item,at+"/*",reasons);
            }
            case "string"->{if(source.minSize<target.minSize||source.maxSize>target.maxSize)reasons.add(at+": source text length range exceeds destination bounds");}
            case "number","integer"->{if(source.minimum<target.minimum||source.maximum>target.maximum)reasons.add(at+": source numeric range exceeds destination bounds");}
            default->{}
        }
    }
    private static Port port(List<Port> ports,String path){for(Port p:ports)if(p.path.equals(path))return p;return null;}
    private static boolean ancestor(String a,String b){return a.equals(b)||b.startsWith(a+"/");}
    static Review review(Shape source,Shape target,List<Binding> bindings){
        List<Port> outputs=ports(source),inputs=ports(target);List<Edge> results=new ArrayList<>();
        ArrayList<String> guaranteed=new ArrayList<>(),conflicts=new ArrayList<>(),missing=new ArrayList<>();
        for(int i=0;i<bindings.size();i++){
            Binding b=bindings.get(i);ArrayList<String> reasons=new ArrayList<>();
            Port from=port(outputs,b.from),to=port(inputs,b.to);
            if(from==null||to==null)reasons.add("Exact declared port does not exist in current selected contract");
            else{
                if(!from.alwaysPresent)reasons.add("Source may omit this field or an ancestor");
                containment(from.shape,to.shape,b.to,reasons);
            }
            for(int j=0;j<i;j++){
                String earlier=bindings.get(j).to;
                if(ancestor(earlier,b.to)||ancestor(b.to,earlier))conflicts.add("Overlapping destination mappings: "+earlier+" and "+b.to);
            }
            if(reasons.isEmpty())guaranteed.add(b.to);
            results.add(new Edge(b,reasons.isEmpty(),List.copyOf(reasons)));
        }
        required(target,"",guaranteed,missing);
        boolean all=conflicts.isEmpty()&&missing.isEmpty()&&results.stream().allMatch(Edge::guaranteed);
        return new Review(List.copyOf(results),List.copyOf(missing),List.copyOf(conflicts),all);
    }
    private static void required(Shape object,String path,List<String> guaranteed,List<String> missing){
        for(String name:object.fields.keySet()){
            String child=path+"/"+name;
            boolean constructed=guaranteed.stream().anyMatch(p->ancestor(child,p));
            if(!object.required.contains(name)&&!constructed)continue;
            if(guaranteed.stream().anyMatch(p->ancestor(p,child)))continue;
            Shape shape=object.fields.get(name);
            if(shape!=null&&"object".equals(shape.type)&&constructed){
                // Nested bindings can construct this object only when its
                // required child roles are all covered by guaranteed values.
                required(shape,child,guaranteed,missing);
            }else missing.add(child);
        }
    }
}
