package __GENERATED_PACKAGE__;

import android.content.Context;
import android.view.*;
import android.text.InputType;
import android.widget.*;
import java.util.*;
import org.json.*;

/** Recursive Android-native value editors for exact inferred source types. */
final class StateEditors {
    interface Editor{View view();Object value()throws Exception;}
    final Context c;
    StateEditors(Context c){this.c=c;}
    int dp(int px){return Math.round(px*c.getResources().getDisplayMetrics().density);}
    LinearLayout column(){LinearLayout l=new LinearLayout(c);l.setOrientation(LinearLayout.VERTICAL);return l;}
    TextView title(String s){TextView v=new TextView(c);v.setText(s);v.setTextSize(17);v.setPadding(0,dp(9),0,dp(4));return v;}
    Button button(String text,Runnable run){Button b=new Button(c);b.setAllCaps(false);b.setText(text);b.setMinHeight(dp(48));b.setOnClickListener(v->run.run());return b;}
    Editor make(String name,JSONObject shape,Object initial)throws Exception{
        String kind=shape.getString("kind");LinearLayout root=column();root.addView(title(name));
        if(kind.equals("record")){List<String> order=new ArrayList<>();shape.getJSONObject("fields").keys().forEachRemaining(order::add);return makeNamedRecord(name,shape,initial,order,false);}
        if(kind.equals("array")){
            // Collections are edited in pages, preserving offscreen members
            // and explicit ordered insertion/deletion. No fixed row cap.
            List<Object> values=new ArrayList<>();if(initial instanceof List<?> a)values.addAll(a);int fixed=shape.optInt("length",-1);if(fixed>=0){while(values.size()<fixed)values.add(AppModel.MISSING);if(values.size()!=fixed)throw new IllegalArgumentException("Invalid declared fixed collection");}
            LinearLayout rows=column();root.addView(rows);TextView count=title("");root.addView(count);
            class Page {int page;final List<Editor> active=new ArrayList<>();int start;
                void save()throws Exception{for(int i=0;i<active.size();i++)values.set(start+i,active.get(i).value());}
                void refresh(){try{rows.removeAllViews();active.clear();int pages=Math.max(1,(values.size()+11)/12);page=Math.min(page,pages-1);start=page*12;count.setText(values.size()+" items · "+(page+1)+"/"+pages);
                    for(int i=start;i<Math.min(start+12,values.size());i++){final int index=i;Editor ed=make("Item "+(i+1),shape.getJSONObject("items"),values.get(i));active.add(ed);rows.addView(ed.view());if(fixed<0)rows.addView(button("Remove item "+(i+1),()->{try{
                        for(int j=0;j<active.size();j++)if(start+j!=index)values.set(start+j,active.get(j).value());values.remove(index);refresh();
                    }catch(Exception e){error(e);}}));}
                }catch(Exception e){error(e);}}
                void move(int delta){try{save();page=Math.max(0,page+delta);refresh();}catch(Exception e){error(e);}}
            }
            Page page=new Page();page.refresh();root.addView(button("Previous items",()->page.move(-1)));root.addView(button("Next items",()->page.move(1)));
            if(fixed<0)root.addView(button("Add item",()->{try{page.save();values.add(AppModel.MISSING);page.page=(values.size()-1)/12;page.refresh();}catch(Exception e){error(e);}}));
            return new Editor(){public View view(){return root;}public Object value()throws Exception{page.save();if(!AppModel.matches(shape,values))throw new IllegalArgumentException("Complete all "+name+" items");return new ArrayList<>(values);}};
        }
        if(kind.equals("boolean")){RadioGroup group=new RadioGroup(c);RadioButton yes=new RadioButton(c),no=new RadioButton(c);yes.setText("Yes");no.setText("No");yes.setId(View.generateViewId());no.setId(View.generateViewId());group.addView(yes);group.addView(no);if(initial instanceof Boolean b)group.check(b?yes.getId():no.getId());root.addView(group);return new Editor(){public View view(){return root;}public Object value(){if(group.getCheckedRadioButtonId()==-1)throw new IllegalArgumentException("Choose "+name);return group.getCheckedRadioButtonId()==yes.getId();}};}
        if(kind.equals("null")){root.addView(title("None"));return new Editor(){public View view(){return root;}public Object value(){return null;}};}
        EditText text=new EditText(c);text.setMinHeight(dp(48));text.setContentDescription(name);text.setHint(name);
        if(kind.equals("integer")||kind.equals("unsignedInteger"))text.setInputType(InputType.TYPE_CLASS_NUMBER|(kind.equals("integer")?InputType.TYPE_NUMBER_FLAG_SIGNED:0));
        else if(kind.equals("number"))text.setInputType(InputType.TYPE_CLASS_TEXT);
        else text.setInputType(InputType.TYPE_CLASS_TEXT|InputType.TYPE_TEXT_FLAG_MULTI_LINE);
        if(!Set.of("integer","unsignedInteger","number","string").contains(kind))root.addView(title("Enter the original JSON value"));
        if(initial!=AppModel.MISSING)text.setText(kind.equals("string")&&initial instanceof String s?s:AppModel.encode(initial));root.addView(text);
        return new Editor(){public View view(){return root;}public Object value()throws Exception{String raw=text.getText().toString();Object v=kind.equals("string")?raw:AppModel.parse(raw.trim());if(!AppModel.matches(shape,v))throw new IllegalArgumentException("Invalid "+name);return v;}};
    }
    Editor makeStructured(String name,JSONObject shape,Object initial,String[] fieldOrder,boolean compactGrid)throws Exception{
        if(!"record".equals(shape.getString("kind"))){if(fieldOrder.length!=0)throw new IllegalArgumentException("Original source argument role order changed");return make(name,shape,initial);}
        return makeNamedRecord(name,shape,initial,Arrays.asList(fieldOrder),compactGrid);
    }
    private Editor makeNamedRecord(String name,JSONObject shape,Object initial,List<String> order,boolean compactGrid)throws Exception{
        JSONObject fields=shape.getJSONObject("fields");Set<String> exact=new HashSet<>();fields.keys().forEachRemaining(exact::add);
        if(order.size()!=exact.size()||!exact.equals(new HashSet<>(order)))throw new IllegalArgumentException("Original source field layout no longer names every declared role");
        LinearLayout root=column();root.addView(title(name));Map<String,Editor> children=new LinkedHashMap<>();Map<String,CheckBox> optional=new HashMap<>();
        Map<String,Object> initialRecord=initial instanceof Map<?,?>?AppModel.record(initial):AppModel.map();
        boolean grid=compactGrid&&c.getResources().getConfiguration().screenWidthDp>=600;LinearLayout line=null;int index=0;
        for(String k:order){Editor ed=make(AppModel.human(k),fields.getJSONObject(k),initialRecord.getOrDefault(k,AppModel.MISSING));children.put(k,ed);LinearLayout wrapper=column();
            if(AppModel.optional(shape,k)){CheckBox toggle=new CheckBox(c);toggle.setText("Include "+AppModel.human(k));toggle.setChecked(initialRecord.containsKey(k));ed.view().setVisibility(toggle.isChecked()?View.VISIBLE:View.GONE);toggle.setOnCheckedChangeListener((v,set)->ed.view().setVisibility(set?View.VISIBLE:View.GONE));wrapper.addView(toggle);optional.put(k,toggle);}
            wrapper.addView(ed.view());if(grid){if(index%2==0){line=new LinearLayout(c);line.setOrientation(LinearLayout.HORIZONTAL);root.addView(line,new LinearLayout.LayoutParams(-1,-2));}LinearLayout.LayoutParams lp=new LinearLayout.LayoutParams(0,-2,1);lp.setMargins(0,0,index%2==0&&index+1<order.size()?dp(10):0,0);line.addView(wrapper,lp);if(index%2==0&&index+1==order.size())line.addView(new Space(c),new LinearLayout.LayoutParams(0,1,1));}else root.addView(wrapper);
            index++;
        }
        // Open records retain extra original fields; grouping changes
        // presentation only and never the exact native value encoding.
        EditText extras=null;if(shape.optBoolean("additional")){extras=new EditText(c);extras.setContentDescription("Additional source record fields as JSON");extras.setHint("Additional fields: JSON object");Map<String,Object> extra=AppModel.map();for(var e:initialRecord.entrySet())if(!fields.has(e.getKey()))extra.put(e.getKey(),e.getValue());extras.setText(AppModel.encode(extra));root.addView(extras);}
        final EditText actualExtras=extras;return new Editor(){public View view(){return root;}public Object value()throws Exception{Map<String,Object> result=AppModel.map();if(actualExtras!=null){result.putAll(AppModel.record(AppModel.parse(actualExtras.getText().toString())));for(String k:result.keySet())if(fields.has(k))throw new IllegalArgumentException("Additional field duplicates original named field");}for(var e:children.entrySet())if(!optional.containsKey(e.getKey())||optional.get(e.getKey()).isChecked())result.put(e.getKey(),e.getValue().value());if(!AppModel.matches(shape,result))throw new IllegalArgumentException("Invalid "+name);return result;}};
    }
    void error(Exception e){Toast.makeText(c,e.getMessage()==null?"Original value unresolved":e.getMessage(),Toast.LENGTH_LONG).show();}
}
