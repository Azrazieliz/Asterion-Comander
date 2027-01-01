package com.asterion.control;

import android.content.Context;
import android.text.InputType;
import android.view.View;
import android.view.ViewGroup;
import android.widget.AdapterView;
import android.widget.ArrayAdapter;
import android.widget.Button;
import android.widget.CheckBox;
import android.widget.EditText;
import android.widget.LinearLayout;
import android.widget.ScrollView;
import android.widget.Spinner;
import android.widget.TextView;
import java.math.BigDecimal;
import java.util.ArrayList;
import java.util.LinkedHashMap;
import org.json.JSONArray;
import org.json.JSONObject;
import org.json.JSONTokener;

/** A genuine typed input interface derived from the exact selected native
 * skill, without sample values, guessed requirements, or editable linked
 * ports. Produces the same JSON ultimately reviewed and run by Work. */
final class ControlSkillInputForm {
    private static final Object OMITTED=new Object();
    private final Context context;
    private final JSONObject shape;
    private final Node root;
    private final ScrollView scroll;
    private interface Reader{Object read()throws Exception;}
    private record Node(View view,Reader read){}
    ControlSkillInputForm(Context context,JSONObject shape)throws Exception{
        this.context=context;this.shape=shape;root=field("Inputs",shape,0,false);
        scroll=new ScrollView(context);scroll.setFillViewport(false);LinearLayout container=column();container.setPadding(16,8,16,8);
        if(root.view()!=null)container.addView(root.view());scroll.addView(container,new ScrollView.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT,ViewGroup.LayoutParams.WRAP_CONTENT));
    }
    View view(){return scroll;}
    JSONObject reviewedInputs()throws Exception{
        Object value=root.read().read();if(!(value instanceof JSONObject fields))throw new IllegalArgumentException("The selected skill requires an input object");
        ControlLocalSkillTypes.typed(fields,shape,0);return fields;
    }
    private LinearLayout column(){LinearLayout layout=new LinearLayout(context);layout.setOrientation(LinearLayout.VERTICAL);return layout;}
    private TextView label(String name){TextView text=new TextView(context);text.setText(name);text.setPadding(0,8,0,2);return text;}
    private CheckBox toggle(String text){CheckBox box=new CheckBox(context);box.setText(text);return box;}
    private static String kind(JSONObject shape){String type=shape.optString("kind");return switch(type){case "record"->"object";case "array"->"list";case "union"->"choose a type";case "unobserved"->"explicit JSON value";default->type;};}
    private Node field(String name,JSONObject spec,int depth,boolean optionalAllowed)throws Exception{
        if(depth>64)throw new IllegalArgumentException("The selected input contract exceeds the current UI nesting capacity");
        if("supplied-by-upstream".equals(spec.getString("kind")))return new Node(null,()->OMITTED);
        LinearLayout outer=column();outer.addView(label(name+" · "+kind(spec)));
        boolean optional=optionalAllowed&&spec.optBoolean("optional"),nullable=spec.optBoolean("nullable")&&!"null".equals(spec.optString("kind"));
        CheckBox include=optional?toggle("Supply this optional value"):null;if(include!=null)outer.addView(include);
        LinearLayout body=column();outer.addView(body);CheckBox nil=nullable?toggle("Use null"):null;if(nil!=null)body.addView(nil);
        Node actual=value(name,spec,depth);body.addView(actual.view());
        if(include!=null){body.setVisibility(View.GONE);include.setOnCheckedChangeListener((button,checked)->body.setVisibility(checked?View.VISIBLE:View.GONE));}
        if(nil!=null)nil.setOnCheckedChangeListener((button,checked)->actual.view().setVisibility(checked?View.GONE:View.VISIBLE));
        return new Node(outer,()->include!=null&&!include.isChecked()?OMITTED:nil!=null&&nil.isChecked()?JSONObject.NULL:actual.read().read());
    }
    private Spinner selector(java.util.List<String> values){Spinner selector=new Spinner(context);ArrayAdapter<String> adapter=new ArrayAdapter<>(context,android.R.layout.simple_spinner_item,values);adapter.setDropDownViewResource(android.R.layout.simple_spinner_dropdown_item);selector.setAdapter(adapter);return selector;}
    private EditText editor(String hint,int type){EditText input=new EditText(context);input.setHint(hint);input.setInputType(type);return input;}
    private Node value(String name,JSONObject spec,int depth)throws Exception{
        switch(spec.getString("kind")){
            case "record":{
                LinearLayout list=column();JSONObject fields=spec.getJSONObject("fields");LinkedHashMap<String,Node> children=new LinkedHashMap<>();
                for(var it=fields.keys();it.hasNext();){String key=it.next();Node child=field(key,fields.getJSONObject(key),depth+1,true);children.put(key,child);if(child.view()!=null)list.addView(child.view());}
                if(list.getChildCount()==0)list.addView(label("No external values required; linked inputs are supplied by earlier stages."));
                return new Node(list,()->{JSONObject record=new JSONObject();for(var child:children.entrySet()){Object item=child.getValue().read().read();if(item!=OMITTED)record.put(child.getKey(),item);}return record;});
            }
            case "array":{
                LinearLayout list=column(),rows=column();list.addView(rows);ArrayList<Node> values=new ArrayList<>();JSONObject item=spec.getJSONObject("item");Button add=new Button(context);add.setText("Add list item");list.addView(add);
                add.setOnClickListener(v->{try{Node node=field("Item",item,depth+1,false);if(node.view()==null)throw new IllegalArgumentException("Linked data cannot be entered as a list item");LinearLayout row=column();row.addView(node.view());Button remove=new Button(context);remove.setText("Remove item");row.addView(remove);rows.addView(row);values.add(node);remove.setOnClickListener(ignored->{values.remove(node);rows.removeView(row);});}catch(Exception failure){add.setError(failure.getMessage());}});
                return new Node(list,()->{JSONArray result=new JSONArray();for(Node node:values){Object itemValue=node.read().read();if(itemValue==OMITTED)throw new IllegalArgumentException(name+": list items cannot be omitted");result.put(itemValue);}return result;});
            }
            case "union":{
                LinearLayout list=column(),selectedView=column();JSONArray variants=spec.getJSONArray("variants");ArrayList<String> choices=new ArrayList<>();choices.add("Select input type");for(int i=0;i<variants.length();i++){JSONObject option=variants.getJSONObject(i);String title=kind(option);JSONObject members=option.optJSONObject("fields");if(members!=null){ArrayList<String> keys=new ArrayList<>();members.keys().forEachRemaining(keys::add);title+=" · "+String.join(", ",keys);}choices.add(title);}
                Spinner spinner=selector(choices);list.addView(spinner);list.addView(selectedView);java.util.HashMap<Integer,Node> cache=new java.util.HashMap<>();
                spinner.setOnItemSelectedListener(new AdapterView.OnItemSelectedListener(){public void onNothingSelected(AdapterView<?> v){selectedView.removeAllViews();}public void onItemSelected(AdapterView<?> v,View row,int index,long id){selectedView.removeAllViews();if(index<1)return;try{Node child=cache.get(index);if(child==null){child=field("Selected value",variants.getJSONObject(index-1),depth+1,false);cache.put(index,child);}if(child.view()!=null)selectedView.addView(child.view());}catch(Exception invalid){selectedView.addView(label("Unavailable input contract: "+invalid.getMessage()));}}});
                return new Node(list,()->{Node child=cache.get(spinner.getSelectedItemPosition());if(child==null)throw new IllegalArgumentException(name+": choose an input type");return child.read().read();});
            }
            case "boolean":{Spinner choice=selector(java.util.List.of("Select true or false","True","False"));return new Node(choice,()->{int i=choice.getSelectedItemPosition();if(i==0)throw new IllegalArgumentException(name+": choose true or false");return i==1;});}
            case "integer":{EditText input=editor("Whole number",InputType.TYPE_CLASS_NUMBER|InputType.TYPE_NUMBER_FLAG_SIGNED);return new Node(input,()->{try{return Long.parseLong(input.getText().toString().trim());}catch(NumberFormatException e){throw new IllegalArgumentException(name+": enter a signed whole number");}});}
            case "number":{EditText input=editor("Number",InputType.TYPE_CLASS_NUMBER|InputType.TYPE_NUMBER_FLAG_SIGNED|InputType.TYPE_NUMBER_FLAG_DECIMAL);return new Node(input,()->{try{String text=input.getText().toString().trim();char decimal=java.text.DecimalFormatSymbols.getInstance().getDecimalSeparator();if(decimal!='.')text=text.replace(decimal,'.');double result=new BigDecimal(text).doubleValue();if(!Double.isFinite(result))throw new NumberFormatException();return result;}catch(NumberFormatException e){throw new IllegalArgumentException(name+": enter a finite number");}});}
            case "string":{EditText input=editor("Text",InputType.TYPE_CLASS_TEXT|InputType.TYPE_TEXT_FLAG_MULTI_LINE);return new Node(input,()->input.getText().toString());}
            case "null":return new Node(label("This input is null."),()->JSONObject.NULL);
            case "unobserved":{EditText input=editor("Explicit JSON value (type not yet observed)",InputType.TYPE_CLASS_TEXT|InputType.TYPE_TEXT_FLAG_MULTI_LINE|InputType.TYPE_TEXT_FLAG_NO_SUGGESTIONS);return new Node(input,()->{try{JSONTokener parser=new JSONTokener(input.getText().toString());Object result=parser.nextValue();if(parser.nextClean()!=0)throw new IllegalArgumentException();return result;}catch(Exception invalid){throw new IllegalArgumentException(name+": enter one valid JSON value");}});}
            default:throw new IllegalArgumentException("Unsupported native input contract: "+spec.optString("kind"));
        }
    }
}
