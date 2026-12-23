package __PACKAGE__;
import android.app.Activity;
import android.os.Bundle;
import android.widget.*;
import android.view.View;
import android.text.InputType;
import org.json.JSONObject;
import java.io.File;
import java.util.ArrayList;
import java.util.LinkedHashMap;
import java.util.Map;

/** UI constructed from compiled domain operations and their typed fields. */
public final class MainActivity extends Activity {
    private SystemService service;private Spinner entities,actions;private LinearLayout fields;private TextView output;
    private final Map<String,EditText> inputs=new LinkedHashMap<>();private final Map<String,CheckBox> optional=new LinkedHashMap<>();
    private final ArrayList<Schema.Operation> available=new ArrayList<>();private final ArrayList<Schema.Workflow> workflows=new ArrayList<>();private Schema.Operation current;private Schema.Workflow currentWorkflow;
    @Override public void onCreate(Bundle state){
        super.onCreate(state);ScrollView scroll=new ScrollView(this);LinearLayout panel=new LinearLayout(this);panel.setOrientation(LinearLayout.VERTICAL);panel.setPadding(24,24,24,24);scroll.addView(panel);setContentView(scroll);
        TextView heading=new TextView(this);heading.setText("Domain workspace");heading.setTextSize(24);panel.addView(heading);
        entities=new Spinner(this);actions=new Spinner(this);fields=new LinearLayout(this);fields.setOrientation(LinearLayout.VERTICAL);
        panel.addView(entities);panel.addView(actions);panel.addView(fields);
        Button run=new Button(this);run.setText("Execute");panel.addView(run);output=new TextView(this);output.setTextIsSelectable(true);panel.addView(output);
        try{service=new SystemService(Schema.PERSISTENT?new FileStore(new File(getFilesDir(),"domain-state.json")):new MemoryStore());}
        catch(Exception e){output.setText("Could not initialize domain state: "+e.getMessage());run.setEnabled(false);return;}
        ArrayList<String> groups=new ArrayList<>(Schema.ENTITIES.keySet());if(!Schema.WORKFLOWS.isEmpty())groups.add("Workflows");entities.setAdapter(adapter(groups));
        entities.setOnItemSelectedListener(new AdapterView.OnItemSelectedListener(){public void onNothingSelected(AdapterView<?> p){}public void onItemSelected(AdapterView<?> p,View v,int pos,long id){updateActions();}});
        actions.setOnItemSelectedListener(new AdapterView.OnItemSelectedListener(){public void onNothingSelected(AdapterView<?> p){}public void onItemSelected(AdapterView<?> p,View v,int pos,long id){if("Workflows".equals(entities.getSelectedItem())){if(pos>=0&&pos<workflows.size()){currentWorkflow=workflows.get(pos);current=null;showFields();}}else if(pos>=0&&pos<available.size()){current=available.get(pos);currentWorkflow=null;showFields();}}});
        run.setOnClickListener(v->run());updateActions();
    }
    private ArrayAdapter<String> adapter(ArrayList<String> values){ArrayAdapter<String> a=new ArrayAdapter<>(this,android.R.layout.simple_spinner_item,values);a.setDropDownViewResource(android.R.layout.simple_spinner_dropdown_item);return a;}
    private void updateActions(){
        available.clear();workflows.clear();current=null;currentWorkflow=null;fields.removeAllViews();Object selected=entities.getSelectedItem();if(selected==null)return;
        ArrayList<String> labels=new ArrayList<>();
        if("Workflows".equals(selected.toString())){for(Schema.Workflow workflow:Schema.WORKFLOWS.values()){workflows.add(workflow);labels.add(workflow.name);}
            actions.setAdapter(adapter(labels));if(!workflows.isEmpty()){currentWorkflow=workflows.get(0);showFields();}return;}
        for(Schema.Operation op:Schema.OPERATIONS)if(op.entity.equals(selected.toString())){available.add(op);labels.add(op.kind+(op.aggregate==null?"":" "+op.aggregate)+(op.field==null?"":" by "+op.field));}
        actions.setAdapter(adapter(labels));if(!available.isEmpty()){current=available.get(0);showFields();}
    }
    private void field(String slot,Schema.Field field,boolean patch){
        TextView label=new TextView(this);label.setText(field.name+" ("+field.kind+")");fields.addView(label);
        if(patch){CheckBox include=new CheckBox(this);include.setText("Change "+field.name);fields.addView(include);optional.put(slot,include);}
        EditText text=new EditText(this);text.setSingleLine(true);text.setHint(field.kind.equals("boolean")?"true or false":field.kind);
        if(field.kind.equals("integer"))text.setInputType(InputType.TYPE_CLASS_NUMBER|InputType.TYPE_NUMBER_FLAG_SIGNED);
        fields.addView(text);inputs.put(slot,text);
    }
    private void showFields(){
        fields.removeAllViews();inputs.clear();optional.clear();if(currentWorkflow!=null){for(Schema.Field f:currentWorkflow.inputs.values())field("value:"+f.name,f,false);return;}if(current==null)return;
        Schema.Entity e=Schema.ENTITIES.get(current.entity);
        if(current.kind.equals("create"))for(Schema.Field f:e.fields.values()){if(f.hasInitial){TextView initial=new TextView(this);initial.setText(f.name+" starts as "+f.initial);fields.addView(initial);}else field("value:"+f.name,f,false);}
        else if(current.kind.equals("update")){field("key",e.fields.get(e.key),false);for(Schema.Field f:e.fields.values())if(!f.name.equals(e.key))field("value:"+f.name,f,true);}
        else if(current.kind.equals("delete"))field("key",e.fields.get(e.key),false);
        else if(current.field!=null)field("query",e.fields.get(current.field),false);
    }
    private Object typed(Schema.Field field,String input){
        if(field.kind.equals("integer"))return Integer.valueOf(input.trim());
        if(field.kind.equals("boolean")){if(!input.equalsIgnoreCase("true")&&!input.equalsIgnoreCase("false"))throw new IllegalArgumentException("Expected true or false");return Boolean.valueOf(input);}
        return input;
    }
    private void run(){
        if(current==null&&currentWorkflow==null||service==null)return;
        try{
            if(currentWorkflow!=null){JSONObject values=new JSONObject();for(Map.Entry<String,EditText> item:inputs.entrySet()){
                String name=item.getKey().substring("value:".length());values.put(name,typed(currentWorkflow.inputs.get(name),item.getValue().getText().toString()));}
                JSONObject result=service.execute(new JSONObject().put("action","workflow").put("workflow",currentWorkflow.name).put("values",values));
                output.setText(result.toString(2)+"\n\nCurrent state:\n"+service.snapshot().toString(2));return;}

            Schema.Entity entity=Schema.ENTITIES.get(current.entity);JSONObject request=new JSONObject().put("action",current.kind).put("entity",current.entity);JSONObject values=new JSONObject();
            for(Map.Entry<String,EditText> item:inputs.entrySet()){
                String slot=item.getKey(),raw=item.getValue().getText().toString();
                if(optional.containsKey(slot)&&!optional.get(slot).isChecked())continue;
                if(slot.equals("key"))request.put("key",typed(entity.fields.get(entity.key),raw));
                else if(slot.equals("query"))request.put("field",current.field).put("value",typed(entity.fields.get(current.field),raw));
                else {String name=slot.substring("value:".length());values.put(name,typed(entity.fields.get(name),raw));}
            }
            if(current.aggregate!=null)request.put("aggregateField",current.aggregate);
            if(current.kind.equals("create")||current.kind.equals("update"))request.put("values",values);
            JSONObject result=service.execute(request);
            output.setText(result.toString(2)+"\n\nCurrent state:\n"+service.snapshot().toString(2));
        }catch(Exception e){output.setText("Unable to execute: "+e.getMessage());}
    }
}
