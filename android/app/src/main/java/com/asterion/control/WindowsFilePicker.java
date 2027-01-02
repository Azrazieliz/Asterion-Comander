package com.asterion.control;

import android.app.Activity;
import android.app.AlertDialog;
import android.view.View;
import android.widget.Button;
import android.widget.LinearLayout;
import android.widget.ScrollView;
import android.widget.TextView;
import org.json.JSONArray;
import org.json.JSONObject;
import java.util.ArrayList;
import java.util.LinkedHashSet;
import java.util.List;
import java.util.concurrent.Executor;
import java.util.function.BooleanSupplier;
import java.util.function.Consumer;

/** Contextual selection against the already-paired Windows worker. No file
 * mutation, download, replay, or additional authority is granted here. */
final class WindowsFilePicker {
  enum Mode { FILE, FILES, DIRECTORY }
  interface Browse { JSONObject request(JSONObject request)throws Exception; }
  private final Activity owner;
  private final Executor worker;
  private final BooleanSupplier current;
  private final Browse browse;
  private final Mode mode;
  private final Consumer<List<String>> committed;
  private final Runnable manual;
  private final LinkedHashSet<String> selected=new LinkedHashSet<>();
  private final LinearLayout body,rows;
  private final TextView label,count;
  private final Button up,more;
  private AlertDialog dialog;
  private String path,parent;
  private JSONObject next;
  private int generation;
  private volatile boolean closed;
  private boolean loading;
  WindowsFilePicker(Activity owner,Executor worker,BooleanSupplier current,Browse browse,Mode mode,
                    Consumer<List<String>> committed,Runnable manual){
    this.owner=owner;this.worker=worker;this.current=current;this.browse=browse;
    this.mode=mode;this.committed=committed;this.manual=manual;
    body=DesignSystem.vertical(owner);body.setPadding(dp(18),dp(10),dp(18),dp(8));
    label=DesignSystem.text(owner,"Reading Windows files…",14,DesignSystem.TEXT,true);
    count=DesignSystem.text(owner,"",12,DesignSystem.MUTED,false);
    body.addView(label);body.addView(count);
    LinearLayout nav=new LinearLayout(owner);
    Button roots=button("Roots",()->load(null,null,false));nav.addView(roots,new LinearLayout.LayoutParams(0,-2,1));
    up=button("Up",()->load(parent,null,false));nav.addView(up,new LinearLayout.LayoutParams(0,-2,1));
    more=button("More",()->{if(next!=null)load(path,next,true);});nav.addView(more,new LinearLayout.LayoutParams(0,-2,1));
    body.addView(nav);
    ScrollView scroll=new ScrollView(owner);rows=DesignSystem.vertical(owner);scroll.addView(rows);
    body.addView(scroll,new LinearLayout.LayoutParams(-1,dp(300)));
  }
  static void show(Activity owner,Executor worker,BooleanSupplier current,Browse browse,Mode mode,
                   Consumer<List<String>> committed,Runnable manual){
    if(!current.getAsBoolean())return;
    WindowsFilePicker picker=new WindowsFilePicker(owner,worker,current,browse,mode,committed,manual);
    picker.open();
  }
  static WindowsFilePicker showScoped(Activity owner,Executor worker,BooleanSupplier current,Browse browse,Mode mode,
                                       Consumer<List<String>> committed){
    if(!current.getAsBoolean())return null;
    WindowsFilePicker picker=new WindowsFilePicker(owner,worker,current,browse,mode,committed,null);
    picker.open();
    if(picker.dialog.getWindow()!=null)picker.dialog.getWindow().addFlags(android.view.WindowManager.LayoutParams.FLAG_SECURE);
    return picker;
  }
  void dismiss(){if(dialog!=null&&dialog.isShowing())dialog.dismiss();}
  private int dp(int value){return DesignSystem.dp(owner,value);}
  private Button button(String text,Runnable run){
    Button b=new Button(owner);b.setAllCaps(false);b.setText(text);b.setOnClickListener(v->run.run());return b;
  }
  private boolean valid(){return !closed&&!owner.isFinishing()&&!owner.isDestroyed()&&current.getAsBoolean();}
  private void open(){
    AlertDialog.Builder builder=new AlertDialog.Builder(owner)
      .setTitle(mode==Mode.DIRECTORY?"Choose Windows folder":mode==Mode.FILES?"Choose Windows files":"Choose Windows file")
      .setView(body).setNegativeButton("Cancel",null)
      .setPositiveButton(mode==Mode.DIRECTORY?"Use this folder":"Use selection",null);
    if(manual!=null)builder.setNeutralButton("Enter path",(d,w)->{if(valid())manual.run();});
    dialog=builder.create();
    dialog.setOnDismissListener(d->{closed=true;generation++;});
    dialog.show();
    dialog.getButton(AlertDialog.BUTTON_POSITIVE).setOnClickListener(v->{
      if(!valid()){dialog.dismiss();return;}
      if(loading)return;
      List<String> result=mode==Mode.DIRECTORY?(path==null?List.of():List.of(path)):new ArrayList<>(selected);
      if(result.isEmpty())return;
      dialog.dismiss();committed.accept(result);
    });
    load(".",null,false);
  }
  private String path(JSONObject object,String key,boolean nullable)throws Exception{
    if(object.isNull(key)&&nullable)return null;
    Object value=object.get(key);
    if(!(value instanceof String)||((String)value).isEmpty()||((String)value).length()>2048)
      throw new IllegalStateException("Invalid Windows path receipt");
    return (String)value;
  }
  private void load(String requested,JSONObject after,boolean append){
    if(!valid())return;
    int ticket=++generation;loading=true;refreshActions();
    if(!append){rows.removeAllViews();label.setText("Reading Windows files…");}
    try{
      worker.execute(()->{
        try{
          if(!valid())return;
          JSONObject query=new JSONObject().put("path",requested==null?JSONObject.NULL:requested)
            .put("mode",mode==Mode.DIRECTORY?"directories":"files");
          if(after!=null)query.put("after",after);
          JSONObject result=browse.request(query);
          owner.runOnUiThread(()->{
            if(!valid()||ticket!=generation)return;
            try{render(result,append);}catch(Exception invalid){unavailable();}
          });
        }catch(Exception e){owner.runOnUiThread(()->{if(valid()&&ticket==generation)unavailable();});}
      });
    }catch(Exception e){unavailable();}
  }
  private void render(JSONObject result,boolean append)throws Exception{
    String received=path(result,"path",true),previous=path(result,"parent",true);
    if(append&&!java.util.Objects.equals(path,received))throw new IllegalStateException("Directory changed");
    JSONArray items=result.getJSONArray("items");
    if(items.length()>32)throw new IllegalStateException("Invalid Windows directory page");
    ArrayList<String> names=new ArrayList<>(),paths=new ArrayList<>();
    ArrayList<Boolean> directories=new ArrayList<>();
    for(int i=0;i<items.length();i++){
      JSONObject row=items.getJSONObject(i);
      String itemPath=path(row,"path",false),name=row.getString("name");
      Object dir=row.get("directory");
      if(name.isEmpty()||!(dir instanceof Boolean)||mode==Mode.DIRECTORY&&!((Boolean)dir))
        throw new IllegalStateException("Invalid Windows directory member");
      names.add(name);paths.add(itemPath);directories.add((Boolean)dir);
    }
    JSONObject continuation=result.optJSONObject("next");
    if(continuation!=null&&(items.length()==0||continuation.optString("name").isEmpty()||
       !(continuation.opt("directory") instanceof Boolean)))throw new IllegalStateException("Invalid directory continuation");
    path=received;parent=previous;next=continuation;
    if(!append)rows.removeAllViews();
    for(int i=0;i<names.size();i++){
      String item=paths.get(i),name=names.get(i);
      if(directories.get(i)){
        rows.addView(button("▸ "+name,()->load(item,null,false)));
      }else{
        android.widget.CheckBox check=new android.widget.CheckBox(owner);
        check.setText(name);check.setTextColor(DesignSystem.TEXT);check.setChecked(selected.contains(item));
        check.setOnCheckedChangeListener((w,on)->{
          if(on&&mode==Mode.FILE){
            selected.clear();
            for(int j=0;j<rows.getChildCount();j++)if(rows.getChildAt(j) instanceof android.widget.CheckBox other&&other!=w)
              other.setChecked(false);
          }
          if(on){
            if(selected.size()>=64&&!selected.contains(item)){w.setChecked(false);return;}
            selected.add(item);
          }else selected.remove(item);
          refreshActions();
        });
        rows.addView(check);
      }
    }
    label.setText(path==null?"Authorized Windows locations":path);
    if(items.length()==0&&!append)rows.addView(DesignSystem.text(owner,"No matching files or folders.",13,DesignSystem.MUTED,false));
    loading=false;refreshActions();
  }
  private void unavailable(){
    loading=false;path=null;parent=null;next=null;
    rows.removeAllViews();label.setText("Windows file list unavailable. Reconnect or enter the authorized path.");
    refreshActions();
  }
  private void refreshActions(){
    up.setEnabled(!loading&&path!=null);
    more.setEnabled(!loading&&next!=null);
    count.setText(mode==Mode.DIRECTORY?"Choose a current folder":selected.size()+" selected");
    if(dialog!=null)dialog.getButton(AlertDialog.BUTTON_POSITIVE)
      .setEnabled(!loading&&(mode==Mode.DIRECTORY?path!=null:!selected.isEmpty()));
  }
}
