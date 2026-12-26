package __GENERATED_PACKAGE__;

import android.content.Context;
import android.graphics.Color;
import android.text.InputType;
import android.view.*;
import android.widget.*;
import java.util.*;
import org.json.*;

/** Generic reusable typed widget infrastructure. Field grouping, screen
 * ownership and navigation are generated independently from source ports. */
final class TypedEditors {
    interface Editor{View view();Object value()throws Exception;Object draft()throws Exception;}
    final Context context;final int fg,muted,accent,card;
    TypedEditors(Context c,JSONObject theme){context=c;fg=color(theme,"text",Color.BLACK);muted=color(theme,"muted",Color.DKGRAY);accent=color(theme,"accent",Color.BLUE);card=color(theme,"card",Color.WHITE);}
    static int color(JSONObject t,String key,int fallback){try{return Color.parseColor(t.getString(key));}catch(Exception e){return fallback;}}
    int dp(float v){return Math.round(v*context.getResources().getDisplayMetrics().density);}
    LinearLayout column(){LinearLayout r=new LinearLayout(context);r.setOrientation(LinearLayout.VERTICAL);r.setLayoutParams(new LinearLayout.LayoutParams(-1,-2));return r;}
    TextView text(String text,int size,int color){TextView v=new TextView(context);v.setText(text);v.setTextSize(size);v.setTextColor(color);return v;}
    TextView heading(String label){TextView t=text(label,17,fg);t.setTypeface(null,android.graphics.Typeface.BOLD);t.setPadding(0,dp(8),0,dp(3));return t;}
    Button button(String title,Runnable onClick){Button b=new Button(context);b.setText(title);b.setAllCaps(false);b.setContentDescription(title);b.setOnClickListener(v->onClick.run());return b;}
    Editor make(String label,JSONObject shape,Object initial,String path)throws Exception{
        String kind=shape.getString("kind");LinearLayout root=column();root.setPadding(dp(4),dp(5),dp(4),dp(8));root.addView(heading(label));
        if("record".equals(kind)){
            JSONObject fields=shape.getJSONObject("fields");Map<String,Editor> children=new LinkedHashMap<>();Iterator<String> keys=fields.keys();
            while(keys.hasNext()){String k=keys.next();Object v=initial instanceof Map<?,?> m?m.get(k):null;Editor e=make(AppModel.human(k),fields.getJSONObject(k),v,path+"/"+k);children.put(k,e);root.addView(e.view());}
            return new Editor(){public View view(){return root;}public Object value()throws Exception{Map<String,Object> v=new LinkedHashMap<>();for(var item:children.entrySet())v.put(item.getKey(),item.getValue().value());return v;}public Object draft()throws Exception{Map<String,Object> v=new LinkedHashMap<>();for(var item:children.entrySet())v.put(item.getKey(),item.getValue().draft());return v;}};
        }
        if("array".equals(kind)){
            LinearLayout rows=column();root.addView(rows);List<Editor> children=new ArrayList<>();JSONObject member=shape.getJSONObject("items");int fixed=shape.optInt("length",-1);if(fixed>256)throw new IllegalArgumentException("Declared array exceeds the current editor extent");
            class Rows{void add(Object value){if(children.size()>=256){Toast.makeText(context,"Maximum 256 visible items",Toast.LENGTH_SHORT).show();return;}try{
                Editor e=make(label+" item "+(children.size()+1),member,value,path+"/item");LinearLayout row=column();row.addView(e.view());if(fixed<0)row.addView(button("Remove item",()->{children.remove(e);rows.removeView(row);}));children.add(e);rows.addView(row);
            }catch(Exception error){Toast.makeText(context,error.getMessage(),Toast.LENGTH_LONG).show();}}}
            Rows add=new Rows();if(initial instanceof List<?> a){for(Object v:a)add.add(v);}if(fixed>=0){while(children.size()<fixed)add.add(null);}else root.addView(button("Add "+label+" item",()->add.add(null)));
            return new Editor(){public View view(){return root;}public Object value()throws Exception{List<Object> v=new ArrayList<>();for(Editor e:children)v.add(e.value());return v;}public Object draft()throws Exception{List<Object> v=new ArrayList<>();for(Editor e:children)v.add(e.draft());return v;}};
        }
        if("boolean".equals(kind)){
            RadioGroup choices=new RadioGroup(context);choices.setOrientation(RadioGroup.HORIZONTAL);RadioButton yes=new RadioButton(context),no=new RadioButton(context);
            yes.setId(View.generateViewId());no.setId(View.generateViewId());yes.setText("Yes");no.setText("No");yes.setTextColor(fg);no.setTextColor(fg);
            yes.setContentDescription(label+": Yes");no.setContentDescription(label+": No");choices.addView(yes);choices.addView(no);if(initial instanceof Boolean b)choices.check(b?yes.getId():no.getId());root.addView(choices);
            return new Editor(){public View view(){return root;}public Object value(){if(choices.getCheckedRadioButtonId()==-1)throw new IllegalArgumentException("Choose "+label);return choices.getCheckedRadioButtonId()==yes.getId();}public Object draft(){return choices.getCheckedRadioButtonId()==-1?null:choices.getCheckedRadioButtonId()==yes.getId();}};
        }
        EditText edit=new EditText(context);edit.setTextColor(fg);edit.setHintTextColor(muted);edit.setContentDescription(label);edit.setHint(label);edit.setMinHeight(dp(48));
        if("integer".equals(kind)||"unsignedInteger".equals(kind))edit.setInputType(InputType.TYPE_CLASS_NUMBER|(kind.equals("integer")?InputType.TYPE_NUMBER_FLAG_SIGNED:0));
        else if("number".equals(kind))edit.setInputType(InputType.TYPE_CLASS_NUMBER|InputType.TYPE_NUMBER_FLAG_SIGNED|InputType.TYPE_NUMBER_FLAG_DECIMAL);
        else if("string".equals(kind))edit.setInputType(InputType.TYPE_CLASS_TEXT|InputType.TYPE_TEXT_FLAG_CAP_SENTENCES|InputType.TYPE_TEXT_FLAG_MULTI_LINE);
        else{edit.setInputType(InputType.TYPE_CLASS_TEXT|InputType.TYPE_TEXT_FLAG_MULTI_LINE);root.addView(text("Enter an explicit JSON value for this source-declared flexible input.",13,muted));}
        if(initial!=null){if(initial instanceof String v&&("string".equals(kind)||"integer".equals(kind)||"number".equals(kind)||"unsignedInteger".equals(kind)))edit.setText(v);else edit.setText(String.valueOf(AppModel.toJson(initial)));}
        root.addView(edit,new LinearLayout.LayoutParams(-1,-2));
        return new Editor(){public View view(){return root;}public Object value()throws Exception{String raw=edit.getText().toString();try{
            if("string".equals(kind))return raw;
            if("integer".equals(kind)||"unsignedInteger".equals(kind)){Long n=Long.valueOf(raw.trim());if(!AppModel.matches(shape,n))throw new NumberFormatException();return n;}
            if("number".equals(kind)){Double n=Double.valueOf(raw.trim());if(!Double.isFinite(n))throw new NumberFormatException();return n;}
            if("null".equals(kind))return null;if(raw.isBlank())throw new IllegalArgumentException("Enter "+label);Object v=AppModel.fromJson(new JSONTokener(raw).nextValue());if(!AppModel.matches(shape,v))throw new IllegalArgumentException("Incorrect value for "+label);return v;
        }catch(NumberFormatException e){throw new IllegalArgumentException("Enter a valid number for "+label);}}public Object draft(){return edit.getText().toString();}};
    }
}
