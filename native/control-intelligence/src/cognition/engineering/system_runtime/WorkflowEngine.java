package __PACKAGE__;
import org.json.JSONObject;
import java.util.ArrayList;
import java.util.Collections;
import java.util.Iterator;
import java.util.TreeMap;

/** Named, source-derived compound business transactions. Its execution
 * semantics are implemented independently of the native requirement oracle. */
public final class WorkflowEngine {
    public static DomainEngine.Result transition(JSONObject original,JSONObject command)throws Exception{
        Schema.Workflow flow=Schema.WORKFLOWS.get(command.optString("workflow",""));
        if(flow==null)return DomainEngine.no(original,"unknown-workflow");
        JSONObject values=command.optJSONObject("values");if(values==null)return DomainEngine.no(original,"invalid-values");
        Iterator<String> keys=values.keys();while(keys.hasNext())if(!flow.inputs.containsKey(keys.next()))return DomainEngine.no(original,"invalid-field");
        for(Schema.Field input:flow.inputs.values())if(!values.has(input.name))return DomainEngine.no(original,"missing-field");
        for(Schema.Field input:flow.inputs.values())if(!DomainEngine.valid(input,values.opt(input.name)))return DomainEngine.no(original,"invalid-type");
        for(Schema.Binding binding:flow.bindings.values()){
            Schema.Entity entity=Schema.ENTITIES.get(binding.entity);
            if(!DomainEngine.index(original,entity).containsKey(DomainEngine.identity(values.get(binding.parameter))))return DomainEngine.no(original,"not-found");
        }
        for(Schema.Guard guard:flow.guards){
            Object left=values.get(guard.left);boolean pass;
            switch(guard.kind){
                case "positive":pass=((Number)left).intValue()>0;break;
                case "nonnegative":pass=((Number)left).intValue()>=0;break;
                case "distinct":pass=!DomainEngine.equal(left,values.get(guard.right));break;
                case "field-equals":{Schema.Binding b=flow.bindings.get(guard.left);JSONObject row=DomainEngine.index(original,Schema.ENTITIES.get(b.entity)).get(DomainEngine.identity(left));pass=DomainEngine.equal(row.get(guard.field),values.get(guard.right));break;}
                case "at-least":case "at-most":{
                    Schema.Binding b=flow.bindings.get(guard.left);
                    JSONObject row=DomainEngine.index(original,Schema.ENTITIES.get(b.entity)).get(DomainEngine.identity(left));
                    int a=row.getInt(guard.field),r=values.getInt(guard.right);pass=guard.kind.equals("at-least")?a>=r:a<=r;break;
                }
                default:throw new IllegalStateException("unknown compiled workflow guard");
            }
            if(!pass)return DomainEngine.no(original,"workflow-precondition");
        }
        JSONObject next=new JSONObject(original.toString());
        for(Schema.Effect effect:flow.effects){
            Schema.Binding b=flow.bindings.get(effect.reference);Schema.Entity entity=Schema.ENTITIES.get(b.entity);
            TreeMap<String,JSONObject> rows=DomainEngine.index(next,entity);
            String key=DomainEngine.identity(values.get(b.parameter));JSONObject record=rows.get(key);
            Object result;
            if(effect.kind.equals("set"))result=effect.hasConstant?effect.constant:values.get(effect.operand);
            else{
                int a=record.getInt(effect.field),v=values.getInt(effect.operand);
                try{result=effect.kind.equals("add")?Math.addExact(a,v):Math.subtractExact(a,v);}
                catch(ArithmeticException overflow){return DomainEngine.no(original,"integer-overflow");}
            }
            record.put(effect.field,result);rows.put(key,Schema.normalize(entity.name,record));next.put(entity.name,DomainEngine.ordered(rows));
        }
        for(Schema.Entity entity:Schema.ENTITIES.values())for(JSONObject row:DomainEngine.index(next,entity).values())
            if(!DomainEngine.referencesExist(next,entity,row))return DomainEngine.no(original,"foreign-key");
        DomainEngine.validateSnapshot(next);
        return new DomainEngine.Result(DomainEngine.success().put("workflow",flow.name),next,true);
    }
}
