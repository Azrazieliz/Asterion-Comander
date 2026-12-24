package com.asterion.generated.protocol;
import android.app.Activity;
import android.content.ContentValues;
import android.content.Context;
import android.database.Cursor;
import android.database.sqlite.SQLiteDatabase;
import android.database.sqlite.SQLiteOpenHelper;
import android.graphics.Color;
import android.graphics.Typeface;
import android.graphics.drawable.GradientDrawable;
import android.os.Bundle;
import android.view.Gravity;
import android.view.View;
import android.widget.*;
import org.json.*;
import java.util.ArrayList;
import java.util.concurrent.ExecutorService;
import java.util.concurrent.Executors;

/** Generated persistent local protocol workspace. The original inferred
 * transition machine is the actual event implementation; this Activity
 * intentionally has no network/background effect permission. */
public final class MainActivity extends Activity {
    private static final int PAPER=Color.rgb(246,247,250), INK=Color.rgb(20,30,46), MUTED=Color.rgb(77,88,108), BORDER=Color.rgb(215,221,231);
    private static final int PAGE=12;
    private final ExecutorService worker=Executors.newSingleThreadExecutor();
    private Store store;private LinearLayout root,actions,history;private TextView stateText,notice,totalText;
    private Button older,newer;private boolean busy,disposed;private int offset,accent;
    private record Row(String event,String output,int from,int to){}
    private record Snapshot(int state,long count,ArrayList<Row> rows){}
    private final class Store extends SQLiteOpenHelper{
        Store(Context c){super(c,"inferred-protocol.db",null,1);}
        public void onCreate(SQLiteDatabase db){
            db.execSQL("CREATE TABLE session(id INTEGER PRIMARY KEY CHECK(id=1), model TEXT NOT NULL, state INTEGER NOT NULL)");
            db.execSQL("CREATE TABLE history(id INTEGER PRIMARY KEY AUTOINCREMENT, event TEXT NOT NULL, output TEXT NOT NULL, from_state INTEGER NOT NULL, to_state INTEGER NOT NULL)");
        }
        public void onUpgrade(SQLiteDatabase db,int before,int after){throw new IllegalStateException("Unsupported generated protocol store revision");}
        private void bind(SQLiteDatabase db)throws Exception{
            try(Cursor c=db.rawQuery("SELECT model,state FROM session WHERE id=1",null)){
                if(c.moveToFirst()){
                    if(!Protocol.MODEL_DIGEST.equals(c.getString(0)))throw new IllegalStateException("The saved protocol model changed");
                    return;
                }
            }
            ContentValues v=new ContentValues();v.put("id",1);v.put("model",Protocol.MODEL_DIGEST);v.put("state",Protocol.initialState());db.insertOrThrow("session",null,v);
        }
        private int state(SQLiteDatabase db){
            try(Cursor c=db.rawQuery("SELECT state FROM session WHERE id=1",null)){if(!c.moveToFirst())throw new IllegalStateException("Missing protocol session");return c.getInt(0);}
        }
        Snapshot read(int pageOffset)throws Exception{
            SQLiteDatabase db=getWritableDatabase();db.beginTransaction();
            try{
                bind(db);int state=state(db);long count;
                try(Cursor c=db.rawQuery("SELECT COUNT(*) FROM history",null)){c.moveToFirst();count=c.getLong(0);}
                ArrayList<Row> rows=new ArrayList<>();
                try(Cursor c=db.rawQuery("SELECT event,output,from_state,to_state FROM history ORDER BY id DESC LIMIT ? OFFSET ?",new String[]{Integer.toString(PAGE),Integer.toString(pageOffset)})){
                    while(c.moveToNext())rows.add(new Row(c.getString(0),c.getString(1),c.getInt(2),c.getInt(3)));
                }
                db.setTransactionSuccessful();return new Snapshot(state,count,rows);
            }finally{db.endTransaction();}
        }
        void apply(Object event)throws Exception{
            SQLiteDatabase db=getWritableDatabase();db.beginTransaction();
            try{
                bind(db);int before=state(db);JSONObject result=Protocol.step(before,event);
                if(!result.getBoolean("known"))throw new IllegalArgumentException("This event is not represented by the inferred protocol");
                int after=result.getInt("state");
                ContentValues entry=new ContentValues();entry.put("event",Protocol.json(event));entry.put("output",Protocol.json(result.get("output")));entry.put("from_state",before);entry.put("to_state",after);db.insertOrThrow("history",null,entry);
                ContentValues update=new ContentValues();update.put("state",after);
                if(db.update("session",update,"id=1",null)!=1)throw new IllegalStateException("Protocol session update failed");
                db.setTransactionSuccessful();
            }finally{db.endTransaction();}
        }
        void reset()throws Exception{
            SQLiteDatabase db=getWritableDatabase();db.beginTransaction();
            try{db.delete("history",null,null);db.delete("session",null,null);bind(db);db.setTransactionSuccessful();}
            finally{db.endTransaction();}
        }
    }
    private static String jsonText(Object x){return x instanceof String s?s:String.valueOf(x);}
    private static String label(Object x){
        if(!(x instanceof String s))return jsonText(x);
        String clean=s.replace('-',' ').replace('_',' ').replaceAll("(?<=[a-z])(?=[A-Z])"," ").trim();
        if(clean.isEmpty())return s;
        return Character.toUpperCase(clean.charAt(0))+clean.substring(1);
    }
    private static Object decode(String value){try{return new JSONTokener(value).nextValue();}catch(Exception malformed){return value;}}
    private static String readable(Object value)throws JSONException{
        if(value==null||JSONObject.NULL.equals(value))return "None";
        if(value instanceof Boolean b)return b?"Yes":"No";
        if(value instanceof JSONObject o){
            ArrayList<String> entries=new ArrayList<>();java.util.Iterator<String> keys=o.keys();
            while(keys.hasNext()){String k=keys.next();entries.add(label(k)+": "+readable(o.get(k)));}return String.join("\n",entries);
        }
        if(value instanceof JSONArray a){ArrayList<String> entries=new ArrayList<>();for(int i=0;i<a.length();i++)entries.add(readable(a.get(i)));return String.join(" · ",entries);}
        return label(value);
    }
    private int dp(float v){return Math.round(v*getResources().getDisplayMetrics().density);}
    private GradientDrawable shape(int color,int border,int radius){GradientDrawable d=new GradientDrawable();d.setColor(color);d.setCornerRadius(dp(radius));if(border!=0)d.setStroke(dp(1),border);return d;}
    private TextView text(String value,int sp,int color,boolean bold){
        TextView t=new TextView(this);t.setText(value);t.setTextSize(sp);t.setTextColor(color);t.setTypeface(Typeface.DEFAULT,bold?Typeface.BOLD:Typeface.NORMAL);t.setLineSpacing(dp(2),1);return t;
    }
    private LinearLayout column(){LinearLayout l=new LinearLayout(this);l.setOrientation(LinearLayout.VERTICAL);return l;}
    private void add(LinearLayout parent,View child,int top){
        LinearLayout.LayoutParams lp=new LinearLayout.LayoutParams(-1,-2);lp.topMargin=dp(top);parent.addView(child,lp);
    }
    private LinearLayout panel(){LinearLayout l=column();l.setPadding(dp(16),dp(15),dp(16),dp(15));l.setBackground(shape(Color.WHITE,BORDER,16));return l;}
    private Button button(String label,boolean primary){
        Button b=new Button(this);b.setAllCaps(false);b.setText(label);b.setTextSize(15);b.setTextColor(primary?Color.WHITE:INK);b.setMinHeight(dp(48));b.setBackground(shape(primary?accent:Color.WHITE,primary?0:BORDER,12));b.setPadding(dp(14),dp(9),dp(14),dp(9));return b;
    }
    @Override public void onCreate(Bundle saved){
        super.onCreate(saved);accent=Color.parseColor(Protocol.accent());store=new Store(this);
        getWindow().setStatusBarColor(accent);getWindow().setNavigationBarColor(PAPER);
        ScrollView scroll=new ScrollView(this);scroll.setFillViewport(true);scroll.setBackgroundColor(PAPER);root=column();root.setPadding(dp(18),dp(20),dp(18),dp(30));scroll.addView(root);setContentView(scroll);
        LinearLayout header=column();header.setBackground(shape(accent,0,20));header.setPadding(dp(18),dp(18),dp(18),dp(20));
        add(header,text("LEARNED LOCAL WORKSPACE",12,Color.WHITE,true),0);add(header,text(Protocol.title(),28,Color.WHITE,true),8);
        add(header,text(Protocol.objective(),15,Color.WHITE,false),8);add(root,header,0);
        notice=text("Opening the local state journal…",14,MUTED,false);add(root,notice,12);
        stateText=text("",22,INK,true);add(root,stateText,16);
        actions=column();add(root,actions,12);
        LinearLayout panel=panel();add(panel,text("Activity journal",20,INK,true),0);
        totalText=text("",14,MUTED,false);add(panel,totalText,4);
        history=column();add(panel,history,8);
        LinearLayout pages=new LinearLayout(this);pages.setOrientation(LinearLayout.HORIZONTAL);pages.setGravity(Gravity.CENTER_HORIZONTAL);
        newer=button("Newer",false);older=button("Older",false);
        pages.addView(newer,new LinearLayout.LayoutParams(0,-2,1));LinearLayout.LayoutParams lp=new LinearLayout.LayoutParams(0,-2,1);lp.leftMargin=dp(8);pages.addView(older,lp);
        newer.setOnClickListener(v->{offset=Math.max(0,offset-PAGE);load(null,false);});older.setOnClickListener(v->{offset+=PAGE;load(null,false);});
        add(panel,pages,10);add(root,panel,16);
        Button reset=button("Reset local journal",false);reset.setOnClickListener(v->new android.app.AlertDialog.Builder(this).setTitle("Reset local journal?").setMessage("Remove this generated app’s local simulation history and return to the initial state.").setNegativeButton("Keep",null).setPositiveButton("Reset",(d,w)->{offset=0;load(null,true);}).show());add(root,reset,14);
        add(root,text("This workspace executes the inferred local protocol only. Learned output is not authorization to contact services or perform external actions.",12,MUTED,false),12);
        load(null,false);
    }
    private void load(Object event,boolean reset){
        if(busy||disposed)return;busy=true;notice.setText("Updating the local state journal…");
        actions.setEnabled(false);older.setEnabled(false);newer.setEnabled(false);
        worker.execute(()->{
            try{
                if(reset){store.reset();}else if(event!=null){store.apply(event);}
                int page=event!=null||reset?0:offset;Snapshot s=store.read(page);
                runOnUiThread(()->{if(disposed)return;busy=false;offset=page;try{render(s);}catch(Exception e){notice.setText("Unable to render the learned protocol: "+e.getMessage());}});
            }catch(Exception e){runOnUiThread(()->{if(disposed)return;busy=false;notice.setText("Local journal error: "+e.getMessage());actions.setEnabled(true);});}
        });
    }
    private void render(Snapshot s)throws Exception{
        notice.setText("Local journal ready · "+Protocol.stateCount()+" inferred states");
        stateText.setText(Protocol.stateName(s.state()));actions.removeAllViews();actions.setEnabled(true);
        LinearLayout overview=panel();add(overview,text("State overview",17,INK,true),0);
        if("state-map".equals(Protocol.layout())){
            for(int i=0;i<Protocol.stateCount();i+=2){LinearLayout row=new LinearLayout(this);row.setOrientation(LinearLayout.HORIZONTAL);
                for(int j=i;j<Math.min(i+2,Protocol.stateCount());j++){TextView chip=text(Protocol.stateName(j),14,j==s.state()?Color.WHITE:INK,true);chip.setPadding(dp(10),dp(11),dp(10),dp(11));chip.setBackground(shape(j==s.state()?accent:PAPER,0,10));LinearLayout.LayoutParams lp=new LinearLayout.LayoutParams(0,-2,1);if(j>i)lp.leftMargin=dp(6);row.addView(chip,lp);}add(overview,row,7);}
        }else{
            HorizontalScrollView h=new HorizontalScrollView(this);h.setHorizontalScrollBarEnabled(false);LinearLayout row=new LinearLayout(this);row.setOrientation(LinearLayout.HORIZONTAL);
            for(int i=0;i<Protocol.stateCount();i++){TextView chip=text(Protocol.stateName(i),14,i==s.state()?Color.WHITE:INK,true);chip.setPadding(dp(12),dp(11),dp(12),dp(11));chip.setBackground(shape(i==s.state()?accent:PAPER,0,12));LinearLayout.LayoutParams lp=new LinearLayout.LayoutParams(-2,-2);if(i>0)lp.leftMargin=dp(6);row.addView(chip,lp);}h.addView(row);add(overview,h,8);
        }
        add(actions,overview,0);
        LinearLayout available=panel();add(available,text("Available events",19,INK,true),0);
        JSONArray transitions=Protocol.transitions(s.state());
        for(String group:new String[]{"primary","observation","rejected"}){
            LinearLayout choices=column();int count=0;
            for(int i=0;i<transitions.length();i++){
                JSONObject t=transitions.getJSONObject(i);Object event=t.get("event");
                if(!group.equals(Protocol.actionGroup(s.state(),event)))continue;count++;
                Button b=button(label(event),"primary".equals(group));b.setContentDescription(label(event)+" · "+Protocol.stateName(t.getInt("nextState")));b.setOnClickListener(v->{if(!busy){offset=0;load(event==JSONObject.NULL?JSONObject.NULL:event,false);}});add(choices,b,8);
                add(choices,text("rejected".equals(group)?"Observed rejection · state unchanged":"Next: "+Protocol.stateName(t.getInt("nextState")),12,MUTED,false),3);
            }
            if(count==0)continue;
            if("rejected".equals(group)){
                Button reveal=button("Rejected in this state ("+count+")",false);choices.setVisibility(View.GONE);
                reveal.setOnClickListener(v->choices.setVisibility(choices.getVisibility()==View.GONE?View.VISIBLE:View.GONE));add(available,reveal,12);
            }else add(available,text("primary".equals(group)?"Change state":"Local observations and operations",13,MUTED,true),10);
            add(available,choices,0);
        }
        if(transitions.length()==0)add(available,text("No original event is represented for this state.",14,MUTED,false),8);
        add(actions,available,12);
        totalText.setText(s.count()+" observed local events");history.removeAllViews();
        if(s.rows().isEmpty())add(history,text("No event has been recorded yet.",14,MUTED,false),7);
        for(Row row:s.rows()){
            LinearLayout entry=column();entry.setPadding(dp(12),dp(10),dp(12),dp(10));entry.setBackground(shape(PAPER,0,10));
            add(entry,text(label(decode(row.event()))+" · "+Protocol.stateName(row.from())+" → "+Protocol.stateName(row.to()),15,INK,true),0);
            add(entry,text(readable(decode(row.output())),13,MUTED,false),5);add(history,entry,7);
        }
        newer.setEnabled(offset>0);older.setEnabled((long)offset+PAGE<s.count());
    }
    @Override protected void onDestroy(){disposed=true;if(store!=null)worker.execute(()->store.close());worker.shutdown();super.onDestroy();}
}
