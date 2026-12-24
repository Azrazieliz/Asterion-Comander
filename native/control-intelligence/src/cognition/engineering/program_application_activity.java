// Reusable native typed control primitives. The compiler supplies the
// application-specific field graph, sections and original generated solver.
package @PACKAGE@;
import android.app.Activity;
import android.os.Bundle;
import android.graphics.Color;
import android.graphics.Typeface;
import android.graphics.drawable.GradientDrawable;
import android.content.res.ColorStateList;
import android.view.*;
import android.widget.*;
import android.text.InputType;
import org.json.*;
import java.util.*;
import java.util.concurrent.*;

public final class MainActivity extends Activity {
    private static final String TITLE=@TITLE@, PLAN=@PLAN@, DEFAULT=@DEFAULT@;
    private static final int PAPER=0xfff5f7fb, INK=0xff16243b, MUTED=0xff4c5f78, ACCENT=0xff244d88;
    private JSONObject plan;
    private LinearLayout body, navigation, result;
    private TextView status;
    private Button run,cancel;
    private Reader input;
    private final ExecutorService worker=Executors.newSingleThreadExecutor();
    private Future<?> running;
    private long revision;
    private final ArrayList<View> sections=new ArrayList<>();
    private final Map<String,Reader> sectionReaders=new LinkedHashMap<>();
    private interface Reader { Object read() throws Exception; }
    private int dp(int px){return Math.round(getResources().getDisplayMetrics().density*px);}
    private LinearLayout column(){LinearLayout v=new LinearLayout(this);v.setOrientation(LinearLayout.VERTICAL);return v;}
    private TextView text(String value,int sp,int color){TextView v=new TextView(this);v.setText(value);v.setTextSize(sp);v.setTextColor(color);v.setPadding(0,dp(5),0,dp(5));return v;}
    private TextView heading(String value,int sp){TextView v=text(value,sp,INK);v.setTypeface(null,Typeface.BOLD);return v;}
    private String label(String key){String n=key.replace('_',' ').replace('-',' ').trim();return n.isEmpty()?"Value":n.substring(0,1).toUpperCase(Locale.ROOT)+n.substring(1);}
    private GradientDrawable background(int fill,int outline,int radius){GradientDrawable b=new GradientDrawable();b.setColor(fill);b.setCornerRadius(dp(radius));if(outline!=0)b.setStroke(dp(1),outline);return b;}
    private LinearLayout card(LinearLayout parent){LinearLayout c=column();c.setPadding(dp(16),dp(12),dp(16),dp(12));c.setBackground(background(Color.WHITE,0xffdce2ec,14));LinearLayout.LayoutParams lp=new LinearLayout.LayoutParams(-1,-2);lp.setMargins(0,0,0,dp(12));parent.addView(c,lp);return c;}
    private Button button(String text,boolean primary){Button b=new Button(this);b.setText(text);b.setAllCaps(false);b.setMinHeight(dp(48));if(primary){b.setBackgroundTintList(ColorStateList.valueOf(ACCENT));b.setTextColor(Color.WHITE);}return b;}
    private static Object decode(Object source)throws JSONException{if(source==null||source==JSONObject.NULL)return null;if(source instanceof JSONObject j){Map<String,Object> v=new LinkedHashMap<>();Iterator<String> it=j.keys();while(it.hasNext()){String k=it.next();v.put(k,decode(j.get(k)));}return v;}if(source instanceof JSONArray j){ArrayList<Object> v=new ArrayList<>();for(int i=0;i<j.length();i++)v.add(decode(j.get(i)));return v;}if(source instanceof Integer i)return i.longValue();return source;}
    private static Object encode(Object source)throws JSONException{if(source==null)return JSONObject.NULL;if(source instanceof Map<?,?> m){JSONObject j=new JSONObject();for(var e:m.entrySet())j.put(String.valueOf(e.getKey()),encode(e.getValue()));return j;}if(source instanceof List<?> l){JSONArray j=new JSONArray();for(Object o:l)j.put(encode(o));return j;}return source;}
    private Object saved(){try{return decode(new JSONTokener(getPreferences(MODE_PRIVATE).getString("input",DEFAULT)).nextValue());}catch(Exception e){try{return decode(new JSONTokener(DEFAULT).nextValue());}catch(Exception impossible){return null;}}}
    private Object zero(JSONObject shape){String kind=shape.optString("kind");return switch(kind){case "record" -> new LinkedHashMap<String,Object>();case "array" -> new ArrayList<Object>();case "boolean" -> false;case "integer" -> 0L;case "number" -> 0.0;case "null" -> null;default -> "";};}
    private JSONObject child(JSONObject shape,String field){JSONObject v=shape.optJSONObject(field);if(v==null)throw new IllegalArgumentException("Unobserved field shape: "+field);return v;}
    private void save(Object value)throws JSONException{getPreferences(MODE_PRIVATE).edit().putString("input",String.valueOf(encode(value))).apply();}
    @Override public void onCreate(Bundle state){
        super.onCreate(state);getWindow().setStatusBarColor(PAPER);getWindow().setNavigationBarColor(PAPER);getWindow().getDecorView().setSystemUiVisibility(View.SYSTEM_UI_FLAG_LIGHT_STATUS_BAR|View.SYSTEM_UI_FLAG_LIGHT_NAVIGATION_BAR);
        try{plan=new JSONObject(PLAN);}catch(JSONException bad){throw new IllegalStateException(bad);}
        LinearLayout root=column();root.setPadding(dp(18),dp(15),dp(18),dp(12));root.setBackgroundColor(PAPER);setContentView(root);
        root.addView(heading(TITLE,27));root.addView(text("Local workspace",13,MUTED));
        HorizontalScrollView navScroll=new HorizontalScrollView(this);navScroll.setHorizontalScrollBarEnabled(false);navigation=new LinearLayout(this);navScroll.addView(navigation);root.addView(navScroll);
        ScrollView scroll=new ScrollView(this);scroll.setFillViewport(true);body=column();body.setPadding(0,dp(12),0,dp(12));scroll.addView(body);root.addView(scroll,new LinearLayout.LayoutParams(-1,0,1));
        Object data=saved();JSONObject schema=child(plan,"inputShape");
        if(schema.optString("kind").equals("record")&&child(schema,"fields").length()>1){
            JSONObject fields=child(schema,"fields");Map<?,?> present=data instanceof Map<?,?> m?m:Collections.emptyMap();LinkedHashMap<String,Reader> readers=new LinkedHashMap<>();
            JSONArray order=plan.optJSONArray("sections");for(int position=0;position<order.length();position++){JSONObject entry=order.optJSONObject(position);String key=entry.optString("field");String display=label(entry.optString("label",key));JSONObject spec=child(fields,key);LinearLayout section=card(body);sections.add(section);section.addView(heading(display,22));
                String description=entry.optString("description");if(!description.isEmpty())section.addView(text(description,14,MUTED));
                Reader reader=editor(section,spec,present.containsKey(key)?present.get(key):zero(spec),display,present.containsKey(key));readers.put(key,reader);sectionReaders.put(key,reader);
                int index=sections.size()-1;Button tab=button(display,false);navigation.addView(tab);tab.setOnClickListener(v->select(index));}
            input=()->{Map<String,Object> value=new LinkedHashMap<>();for(var e:readers.entrySet()){Object v=e.getValue().read();if(v!=MISSING)value.put(e.getKey(),v);}return value;};select(0);
        }else{LinearLayout section=card(body);input=editor(section,schema,data,"Input",true);}
        result=card(body);result.setVisibility(View.GONE);
        status=text("Inputs remain on this device.",14,MUTED);root.addView(status);
        LinearLayout toolbar=new LinearLayout(this);run=button("Evaluate",true);cancel=button("Cancel",false);cancel.setEnabled(false);toolbar.addView(run,new LinearLayout.LayoutParams(0,-2,1));toolbar.addView(cancel);root.addView(toolbar);
        run.setOnClickListener(v->execute());cancel.setOnClickListener(v->cancel());
    }
    private void select(int selected){for(int i=0;i<sections.size();i++){sections.get(i).setVisibility(i==selected?View.VISIBLE:View.GONE);navigation.getChildAt(i).setAlpha(i==selected?1f:.56f);}}
    private static final Object MISSING=new Object();
    private Reader editor(LinearLayout parent,JSONObject spec,Object value,String name,boolean present){
        if(spec.optBoolean("optional")||spec.optBoolean("nullable")){
            LinearLayout container=column();parent.addView(container);CheckBox enabled=new CheckBox(this);enabled.setText("Include "+name);enabled.setChecked(present);container.addView(enabled);
            CheckBox empty=new CheckBox(this);empty.setText("No value");empty.setChecked(value==null&&present);if(spec.optBoolean("nullable"))container.addView(empty);
            LinearLayout content=column();container.addView(content);Reader nested=core(content,spec,value==null?zero(spec):value,name);
            Runnable visibility=()->{empty.setVisibility(enabled.isChecked()&&spec.optBoolean("nullable")?View.VISIBLE:View.GONE);content.setVisibility(enabled.isChecked()&&!empty.isChecked()?View.VISIBLE:View.GONE);};
            enabled.setOnCheckedChangeListener((b,c)->visibility.run());empty.setOnCheckedChangeListener((b,c)->visibility.run());visibility.run();
            return ()->{if(!enabled.isChecked()){if(spec.optBoolean("optional"))return MISSING;return null;}if(empty.isChecked())return null;return nested.read();};
        }return core(parent,spec,value,name);
    }
    private Reader core(LinearLayout parent,JSONObject spec,Object value,String name){
        String kind=spec.optString("kind");
        if(kind.equals("record")){
            JSONObject fields=child(spec,"fields");Map<?,?> old=value instanceof Map<?,?> m?m:Collections.emptyMap();Map<String,Reader> readers=new LinkedHashMap<>();Iterator<String> it=fields.keys();
            while(it.hasNext()){String key=it.next();JSONObject ch=child(fields,key);readers.put(key,editor(parent,ch,old.containsKey(key)?old.get(key):zero(ch),label(key),old.containsKey(key)||!ch.optBoolean("optional")));}
            return ()->{Map<String,Object> m=new LinkedHashMap<>();for(var e:readers.entrySet()){Object v=e.getValue().read();if(v!=MISSING)m.put(e.getKey(),v);}return m;};
        }
        if(kind.equals("array")){
            JSONObject item=child(spec,"item");LinearLayout rows=column();parent.addView(text(name,15,INK));parent.addView(rows);ArrayList<Reader> readers=new ArrayList<>();
            java.util.function.Consumer<Object> append=v->{LinearLayout row=card(rows);row.addView(heading("Item "+(readers.size()+1),15));Reader entry=editor(row,item,v,"Value",true);readers.add(entry);Button remove=button("Remove item",false);row.addView(remove);remove.setOnClickListener(w->{readers.remove(entry);rows.removeView(row);});};
            if(value instanceof List<?> list)for(Object v:list)append.accept(v);
            Button add=button("Add item",false);parent.addView(add);if(item.optString("kind").equals("unobserved")){add.setEnabled(false);parent.addView(text("Element type has not been established by the original program evidence.",13,MUTED));}else add.setOnClickListener(v->append.accept(zero(item)));
            return ()->{ArrayList<Object> a=new ArrayList<>();for(Reader entry:readers)a.add(entry.read());return a;};
        }
        if(kind.equals("boolean")){Switch sw=new Switch(this);sw.setText(name);sw.setChecked(Boolean.TRUE.equals(value));parent.addView(sw);return sw::isChecked;}
        if(kind.equals("null")){parent.addView(text(name+": no value",14,MUTED));return ()->null;}
        parent.addView(text(name,14,INK));JSONObject reference=spec.optJSONObject("referenceSuggestion");EditText field=reference==null?new EditText(this):new AutoCompleteTextView(this);field.setSingleLine(!kind.equals("string"));field.setText(value==null?"":String.valueOf(value));field.setTextColor(INK);field.setBackground(background(PAPER,0xffdce2ec,9));field.setPadding(dp(11),dp(8),dp(11),dp(8));field.setMinHeight(dp(48));field.setContentDescription(name);
        if(kind.equals("integer"))field.setInputType(InputType.TYPE_CLASS_NUMBER|InputType.TYPE_NUMBER_FLAG_SIGNED);
        else if(kind.equals("number"))field.setInputType(InputType.TYPE_CLASS_NUMBER|InputType.TYPE_NUMBER_FLAG_DECIMAL|InputType.TYPE_NUMBER_FLAG_SIGNED);
        else field.setInputType(InputType.TYPE_CLASS_TEXT|InputType.TYPE_TEXT_FLAG_MULTI_LINE);
        parent.addView(field);
        if(reference!=null&&field instanceof AutoCompleteTextView auto){auto.setThreshold(0);auto.setSingleLine(true);Runnable choices=()->{try{Reader source=sectionReaders.get(reference.optString("section"));if(source==null)return;Object rows=source.read();if(!(rows instanceof List<?> list))return;Set<String> ids=new LinkedHashSet<>();for(Object valueRow:list)if(valueRow instanceof Map<?,?> m&&m.get(reference.optString("identityField")) instanceof String identity&&!identity.isBlank())ids.add(identity);auto.setAdapter(new ArrayAdapter<>(this,android.R.layout.simple_dropdown_item_1line,new ArrayList<>(ids)));if(!ids.isEmpty())auto.showDropDown();}catch(Exception invalid){if(status!=null)status.setText("Complete the referenced collection to see identity suggestions.");}};auto.setOnFocusChangeListener((v,focus)->{if(focus)choices.run();});auto.setOnClickListener(v->choices.run());}
        return ()->{String raw=field.getText().toString();try{if(kind.equals("integer"))return Long.parseLong(raw.trim());if(kind.equals("number")){double n=Double.parseDouble(raw.trim());if(!Double.isFinite(n))throw new NumberFormatException();return n;}return raw;}catch(NumberFormatException e){field.setError("Enter a valid "+kind);throw new IllegalArgumentException(name+" requires a valid "+kind);}};
    }
    private void output(LinearLayout parent,Object value,String key){if(value instanceof Map<?,?> m){for(var e:m.entrySet()){Object v=e.getValue();if(v instanceof Map<?,?>||v instanceof List<?>){parent.addView(heading(label(String.valueOf(e.getKey())),17));output(parent,v,"");}else output(parent,v,label(String.valueOf(e.getKey())));}}else if(value instanceof List<?> l){if(l.isEmpty())parent.addView(text("No entries",14,MUTED));for(int i=0;i<l.size();i++){LinearLayout row=card(parent);row.addView(heading("Result "+(i+1),15));output(row,l.get(i),"");}}else parent.addView(text((key.isEmpty()?"":key+": ")+String.valueOf(value),16,INK));}
    private void execute(){
        if(running!=null)return;
        final Object payload;
        try{Object draft=input.read();save(draft);if(plan.optBoolean("problemEnvelope")){Map<String,Object> env=new LinkedHashMap<>();env.put("problem",draft);payload=env;}else payload=draft;}
        catch(Exception invalid){status.setText("Check the inputs: "+invalid.getMessage());return;}
        result.setVisibility(View.GONE);status.setText("Evaluating locally…");run.setEnabled(false);cancel.setEnabled(true);long token=++revision;
        running=worker.submit(()->{try{Object answer=GeneratedProgram.solve(payload);runOnUiThread(()->{if(token!=revision||isFinishing())return;running=null;run.setEnabled(true);cancel.setEnabled(false);result.removeAllViews();result.addView(heading("Result",22));output(result,answer,"");result.setVisibility(View.VISIBLE);status.setText("Evaluation completed. Inputs saved.");});}
        catch(Throwable failure){runOnUiThread(()->{if(token!=revision||isFinishing())return;running=null;run.setEnabled(true);cancel.setEnabled(false);status.setText("Evaluation stopped: "+failure.getClass().getSimpleName());});}});
    }
    private void cancel(){revision++;if(running!=null){running.cancel(true);running=null;}run.setEnabled(true);cancel.setEnabled(false);status.setText("Evaluation cancelled. Inputs preserved.");}
    @Override protected void onPause(){super.onPause();try{if(input!=null)save(input.read());}catch(Exception invalid){}}
    @Override protected void onDestroy(){revision++;if(running!=null)running.cancel(true);worker.shutdownNow();super.onDestroy();}
}
