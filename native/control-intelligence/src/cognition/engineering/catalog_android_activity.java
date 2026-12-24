package __PACKAGE__;
import android.app.*;
import android.os.Bundle;
import android.graphics.Color;
import android.graphics.Typeface;
import android.graphics.drawable.GradientDrawable;
import android.text.*;
import android.view.*;
import android.widget.*;
import java.nio.file.Path;
import java.util.*;
import java.util.concurrent.*;
import org.json.*;

public final class MainActivity extends Activity {
    private static final String TITLE=__TITLE__, ENTITY=__ENTITY__, PRIMARY=__PRIMARY__;
    private static final boolean GALLERY=__GALLERY__;
    private static final int ACCENT=Color.parseColor(__ACCENT__);
    private final ExecutorService worker=Executors.newSingleThreadExecutor();
    private __CLASS__ catalog;private Path path;
    private LinearLayout results;private EditText search;private TextView status,count;private volatile long queryRevision=0;
    private int dp(int n){return Math.round(n*getResources().getDisplayMetrics().density);}
    private TextView text(String value,int sp,int color){TextView v=new TextView(this);v.setText(value);v.setTextSize(sp);v.setTextColor(color);return v;}
    private String label(String s){return s.isEmpty()?s:s.substring(0,1).toUpperCase(Locale.ROOT)+s.substring(1).replace('_',' ');}
    private GradientDrawable paper(int color,int radius){GradientDrawable b=new GradientDrawable();b.setColor(color);b.setCornerRadius(dp(radius));b.setStroke(dp(1),Color.rgb(220,225,230));return b;}
    @Override public void onCreate(Bundle b){super.onCreate(b);
        path=getFilesDir().toPath().resolve("records.catalog");
        LinearLayout app=new LinearLayout(this);app.setOrientation(LinearLayout.VERTICAL);app.setPadding(dp(18),dp(18),dp(18),dp(12));app.setBackgroundColor(GALLERY?Color.rgb(248,246,249):Color.rgb(245,247,248));
        TextView eyebrow=text(label(ENTITY)+" collection",13,ACCENT);eyebrow.setTypeface(null,Typeface.BOLD);app.addView(eyebrow);
        TextView title=text(TITLE,30,Color.rgb(23,33,42));title.setTypeface(null,Typeface.BOLD);app.addView(title);
        TextView description=text("Search "+String.join(", ",__CLASS__.SEARCH)+" across saved records",14,Color.rgb(88,101,110));app.addView(description);
        Button create=new Button(this);create.setText("Add "+ENTITY);create.setTextColor(Color.WHITE);create.setBackgroundTintList(android.content.res.ColorStateList.valueOf(ACCENT));create.setMinHeight(dp(48));create.setOnClickListener(v->editor(null,null));app.addView(create);
        search=new EditText(this);search.setSingleLine(true);search.setHint("Search by words");search.setContentDescription("Search collection");search.setMinHeight(dp(48));app.addView(search);
        count=text("",13,Color.rgb(100,111,120));app.addView(count);
        ScrollView scroll=new ScrollView(this);results=new LinearLayout(this);results.setOrientation(LinearLayout.VERTICAL);scroll.addView(results);app.addView(scroll,new LinearLayout.LayoutParams(-1,0,1));
        status=text("Loading saved collection…",13,Color.rgb(88,101,110));app.addView(status);setContentView(app);
        create.setEnabled(false);worker.submit(()->{try{catalog=__CLASS__.open(path);runOnUiThread(()->{create.setEnabled(true);refresh();});}catch(Exception e){runOnUiThread(()->status.setText("Unable to read saved collection: "+e.getMessage()));}});
        search.addTextChangedListener(new TextWatcher(){public void beforeTextChanged(CharSequence s,int a,int c,int f){}public void onTextChanged(CharSequence s,int a,int before,int count){refresh();}public void afterTextChanged(Editable e){}});
    }
    private void refresh(){long rev=++queryRevision;String query=search.getText().toString();worker.submit(()->{if(catalog==null)return;var rows=catalog.search(query);runOnUiThread(()->{if(rev==queryRevision&&!isFinishing())render(rows);});});}
    private void render(NavigableMap<String,Map<String,List<String>>> rows){
        results.removeAllViews();count.setText(rows.size()+" "+(rows.size()==1?"record":"records"));status.setText("Saved collection is current.");
        if(rows.isEmpty()){results.addView(text("No matching records. Try another search or add one.",15,Color.rgb(95,107,117)));return;}
        LinearLayout line=null;int i=0;
        for(var e:rows.entrySet()){
            if(GALLERY&&i%2==0){line=new LinearLayout(this);line.setOrientation(LinearLayout.HORIZONTAL);results.addView(line,new LinearLayout.LayoutParams(-1,-2));}
            LinearLayout card=new LinearLayout(this);card.setOrientation(LinearLayout.VERTICAL);card.setPadding(dp(12),dp(12),dp(12),dp(10));card.setBackground(paper(Color.WHITE,GALLERY?14:7));
            String id=e.getKey(),name=String.join(" ",e.getValue().get(PRIMARY));if(name.isEmpty())name=id;
            if(GALLERY){TextView tile=text(name.substring(0,name.offsetByCodePoints(0,1)).toUpperCase(Locale.ROOT),30,Color.WHITE);tile.setGravity(Gravity.CENTER);tile.setBackground(paper(ACCENT,12));card.addView(tile,new LinearLayout.LayoutParams(-1,dp(78)));}
            TextView title=text(name,18,Color.rgb(23,33,42));title.setTypeface(null,Typeface.BOLD);card.addView(title);
            card.addView(text(id,12,Color.rgb(90,105,115)));
            for(String field:__CLASS__.FIELDS)if(!PRIMARY.equals(field)){TextView v=text(label(field)+": "+String.join(", ",e.getValue().get(field)),13,Color.rgb(70,83,92));card.addView(v);}
            Button detail=new Button(this);detail.setText("Details");detail.setMinHeight(dp(48));detail.setContentDescription("Details for "+id);detail.setOnClickListener(v->editor(id,e.getValue()));card.addView(detail);
            LinearLayout.LayoutParams lp=GALLERY?new LinearLayout.LayoutParams(0,-2,1):new LinearLayout.LayoutParams(-1,-2);lp.setMargins(dp(4),dp(5),dp(4),dp(5));if(GALLERY)line.addView(card,lp);else results.addView(card,lp);i++;
        }
        if(GALLERY&&i%2==1){View spacer=new View(this);line.addView(spacer,new LinearLayout.LayoutParams(0,1,1));}
    }
    private void editor(String id,Map<String,List<String>> row){
        LinearLayout body=new LinearLayout(this);body.setOrientation(LinearLayout.VERTICAL);body.setPadding(dp(16),dp(8),dp(16),dp(8));ScrollView sc=new ScrollView(this);sc.addView(body);
        body.addView(text("Record identity",13,Color.DKGRAY));EditText key=new EditText(this);key.setSingleLine(true);key.setText(id==null?"":id);key.setEnabled(id==null);body.addView(key);
        EditText[] inputs=new EditText[__CLASS__.FIELDS.length];
        for(int i=0;i<inputs.length;i++){String field=__CLASS__.FIELDS[i];body.addView(text(label(field),13,Color.DKGRAY));EditText input=new EditText(this);input.setSingleLine(!__CLASS__.MANY[i]);if(__CLASS__.MANY[i])input.setHint("Separate entries with commas");if(row!=null)input.setText(String.join(", ",row.get(field)));body.addView(input);inputs[i]=input;}
        AlertDialog.Builder builder=new AlertDialog.Builder(this).setTitle((id==null?"New ":"Edit ")+ENTITY).setView(sc).setNegativeButton("Cancel",null).setPositiveButton("Save",(d,w)->{
            String identity=key.getText().toString().trim();Map<String,List<String>> values=new LinkedHashMap<>();
            for(int i=0;i<inputs.length;i++){String v=inputs[i].getText().toString();List<String> items=new ArrayList<>();if(__CLASS__.MANY[i]){for(String item:v.split(","))if(!item.trim().isEmpty())items.add(item.trim());}else items.add(v);values.put(__CLASS__.FIELDS[i],items);}
            change(identity,values,false);
        });
        if(id!=null)builder.setNeutralButton("Remove",(d,w)->change(id,null,true));builder.show();
    }
    private void change(String key,Map<String,List<String>> values,boolean remove){worker.submit(()->{
        try{if(remove)catalog.remove(key);else catalog.put(key,values);catalog.save(path);runOnUiThread(this::refresh);}
        catch(Exception e){try{catalog=__CLASS__.open(path);}catch(Exception ignored){}runOnUiThread(()->status.setText("Unable to save record: "+e.getMessage()));}
    });}
    @Override protected void onDestroy(){worker.shutdown();super.onDestroy();}
}
