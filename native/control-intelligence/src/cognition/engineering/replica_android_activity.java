package __PACKAGE__;
import android.app.Activity;
import android.os.Bundle;
import android.content.SharedPreferences;
import android.graphics.Color;
import android.view.View;
import android.widget.*;
import org.json.*;
import java.io.*;
import java.net.*;
import java.nio.charset.StandardCharsets;
import java.util.*;
import java.util.concurrent.*;
public final class MainActivity extends Activity {
    private static final String TITLE=__TITLE__;
    private final ExecutorService worker=Executors.newSingleThreadExecutor();
    private ReplicaStore store;private String site,selected="";
    private Set<GeneratedReplicaMerge.Version> observed=Collections.emptySet();
    private EditText name,content,endpoint;private TextView status;private LinearLayout list,conflicts;private Button sync;
    private int dp(int x){return Math.round(x*getResources().getDisplayMetrics().density);}
    private LinearLayout column(){LinearLayout v=new LinearLayout(this);v.setOrientation(LinearLayout.VERTICAL);v.setPadding(dp(16),dp(12),dp(16),dp(12));return v;}
    private TextView text(String value,int sp,boolean bold){TextView v=new TextView(this);v.setText(value);v.setTextSize(sp);v.setTextColor(Color.rgb(23,45,50));if(bold)v.setTypeface(null,1);v.setPadding(0,dp(6),0,dp(6));return v;}
    private EditText field(String hint,boolean multi){EditText e=new EditText(this);e.setHint(hint);e.setTextColor(Color.rgb(23,45,50));e.setSingleLine(!multi);e.setMinHeight(dp(48));if(multi){e.setMinLines(5);e.setGravity(48);}return e;}
    private Button button(String label,Runnable action){Button b=new Button(this);b.setText(label);b.setMinHeight(dp(48));b.setAllCaps(false);b.setOnClickListener(v->action.run());return b;}
    @Override public void onCreate(Bundle state){
      super.onCreate(state);SharedPreferences p=getSharedPreferences("replica",MODE_PRIVATE);site=p.getString("site",null);
      if(site==null){site=UUID.randomUUID().toString();if(!p.edit().putString("site",site).commit())throw new IllegalStateException("Could not retain replica identity");}
      try{store=new ReplicaStore(new File(getFilesDir(),"records.json"),site);}catch(Exception e){TextView failure=text("Local storage could not be opened: "+e.getMessage(),17,true);setContentView(failure);return;}
      LinearLayout root=column();root.setBackgroundColor(Color.rgb(242,247,247));root.addView(text(TITLE,26,true));root.addView(text("Offline workspace • "+site.substring(0,8),13,false));
      endpoint=field("Explicit HTTPS peer endpoint",false);endpoint.setInputType(android.text.InputType.TYPE_CLASS_TEXT|android.text.InputType.TYPE_TEXT_VARIATION_URI);endpoint.setText(p.getString("endpoint",""));root.addView(endpoint);
      sync=button("Synchronize",this::synchronize);root.addView(sync);status=text("Ready · edits are saved locally",14,false);root.addView(status);
      LinearLayout body=new LinearLayout(this);boolean wide=getResources().getConfiguration().screenWidthDp>=700;body.setOrientation(wide?LinearLayout.HORIZONTAL:LinearLayout.VERTICAL);
      LinearLayout library=column();library.setBackgroundColor(Color.WHITE);library.addView(text("Local records",19,true));library.addView(button("New record",()->select("")));
      list=column();library.addView(list);LinearLayout editor=column();editor.setBackgroundColor(Color.WHITE);editor.addView(text("Edit or resolve",19,true));name=field("Record name",false);content=field("Record content",true);editor.addView(name);editor.addView(content);editor.addView(button("Save locally",()->save(content.getText().toString())));editor.addView(button("Delete record",()->save(null)));conflicts=column();editor.addView(conflicts);
      if(wide){body.addView(library,new LinearLayout.LayoutParams(0,-2,1));body.addView(editor,new LinearLayout.LayoutParams(0,-2,2));}else{body.addView(library,new LinearLayout.LayoutParams(-1,-2));body.addView(editor,new LinearLayout.LayoutParams(-1,-2));}
      root.addView(body);ScrollView scroll=new ScrollView(this);scroll.addView(root);setContentView(scroll);refreshList();
      if(state!=null){selected=state.getString("selected","");name.setText(state.getString("draftName",""));content.setText(state.getString("draftContent",""));endpoint.setText(state.getString("draftEndpoint",endpoint.getText().toString()));try{observed=ReplicaStore.parseVersions(new JSONArray(state.getString("observed","[]")));}catch(Exception e){observed=Collections.emptySet();}renderConflicts();}else select("");
    }
    @Override protected void onSaveInstanceState(Bundle state){super.onSaveInstanceState(state);if(name==null)return;state.putString("selected",selected);state.putString("draftName",name.getText().toString());state.putString("draftContent",content.getText().toString());state.putString("draftEndpoint",endpoint.getText().toString());try{state.putString("observed",ReplicaStore.encodeVersions(observed).toString());}catch(Exception ignored){}}
    private void refreshList(){list.removeAllViews();for(var row:store.snapshot().entrySet()){var v=row.getValue();if(v.size()==1&&v.iterator().next().value()==null)continue;String key=row.getKey();list.addView(button(key+(v.size()>1?" · "+v.size()+" conflicting changes":""),()->select(key)));}}
    private void select(String key){selected=key;observed=store.versions(key);name.setText(key);content.setText(observed.size()==1?Objects.toString(observed.iterator().next().value(),""):"");renderConflicts();}
    private void renderConflicts(){conflicts.removeAllViews();if(observed.size()<2)return;conflicts.addView(text("Concurrent changes",18,true));conflicts.addView(text("Choose a version or save a new combined value.",14,false));for(var v:observed){conflicts.addView(text(v.value()==null?"Deleted version":v.value(),15,false));conflicts.addView(button(v.value()==null?"Resolve as deletion":"Use this text",()->{if(v.value()==null)save(null);else content.setText(v.value());}));}}
    private void save(String value){String key=name.getText().toString().trim();try{store.edit(key,value,key.equals(selected)?observed:Collections.emptySet());refreshList();select(key);status.setText(value==null?"Deleted locally":"Saved locally");}catch(Exception e){status.setText(e.getMessage());refreshList();}}
    private void synchronize(){
      String raw=endpoint.getText().toString().trim();final URL url;
      try{URI u=URI.create(raw);if(!"https".equalsIgnoreCase(u.getScheme())||u.getHost()==null||u.getUserInfo()!=null||u.getQuery()!=null||u.getFragment()!=null)throw new IllegalArgumentException("Explicit HTTPS endpoint required");url=URI.create(raw.replaceAll("/+$","")+"/merge").toURL();}
      catch(Exception e){status.setText("Enter a valid explicit HTTPS peer");return;}
      getSharedPreferences("replica",MODE_PRIVATE).edit().putString("endpoint",raw).apply();sync.setEnabled(false);status.setText("Synchronizing…");
      worker.execute(()->{try{
        HttpURLConnection conn=(HttpURLConnection)url.openConnection();conn.setInstanceFollowRedirects(false);conn.setConnectTimeout(15000);conn.setReadTimeout(15000);conn.setRequestMethod("POST");conn.setDoOutput(true);conn.setRequestProperty("Content-Type","application/json");
        try{try(OutputStream out=conn.getOutputStream()){out.write(store.payload().toString().getBytes(StandardCharsets.UTF_8));}int code=conn.getResponseCode();if(code!=200)throw new IOException("Peer returned "+code);try(InputStream in=conn.getInputStream()){store.incorporate(new JSONObject(ReplicaStore.readUtf8(in)));}}finally{conn.disconnect();}
        runOnUiThread(()->{if(!isFinishing()&&!isDestroyed()){refreshList();status.setText("Synchronized · review any new conflict");sync.setEnabled(true);}});
      }catch(Exception e){runOnUiThread(()->{if(!isFinishing()&&!isDestroyed()){status.setText("Still offline: "+e.getMessage());sync.setEnabled(true);}});}});
    }
    @Override protected void onDestroy(){worker.shutdownNow();super.onDestroy();}
}
