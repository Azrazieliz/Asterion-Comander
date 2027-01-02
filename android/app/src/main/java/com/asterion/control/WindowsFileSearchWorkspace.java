package com.asterion.control;

import android.app.Activity;
import android.app.AlertDialog;
import android.widget.Button;
import android.widget.EditText;
import android.widget.LinearLayout;
import android.widget.ScrollView;
import android.widget.TextView;
import org.json.JSONArray;
import org.json.JSONObject;
import java.util.ArrayList;
import java.util.Set;
import java.util.concurrent.Executor;
import java.util.function.BooleanSupplier;
import java.util.function.Consumer;

/** Explicit filename search of one selected Windows folder. No background
 * search or opening/receiving matched contents without another owner choice. */
final class WindowsFileSearchWorkspace {
  static final String PICKER="/api/v1/phone/file-picker",START="/api/v1/phone/windows-files/search",
    PAGE="/api/v1/phone/windows-files/search-page",CLOSE="/api/v1/phone/windows-files/search-close";
  private record Match(String path,String name,long size){}
  private record Result(String ticket,String directory,String query,long sequence,String state,long scanned,long matched,long excluded,long unavailable,ArrayList<Match> items){}
  interface Rpc {JSONObject request(String path,JSONObject body)throws Exception;}
  private final Activity owner;
  private final Executor worker;
  private final String scopePin;
  private final BooleanSupplier current;
  private final WindowsTransientObservation.Scope scope;
  private final Rpc rpc;
  private final Consumer<String> preview,receive;
  private final LinearLayout body,rows;
  private final TextView message;
  private final Button choose,more,stop;
  private AlertDialog dialog,child;
  private WindowsFilePicker picker;
  private volatile boolean closed;
  private boolean busy;
  private int generation;
  private Result result;
  private WindowsFileSearchWorkspace(Activity owner,Executor worker,String scopePin,BooleanSupplier current,
      WindowsTransientObservation.Scope scope,Rpc rpc,Consumer<String> preview,Consumer<String> receive){
    this.owner=owner;this.worker=worker;this.scopePin=scopePin;this.current=current;this.scope=scope;this.rpc=rpc;this.preview=preview;this.receive=receive;
    body=DesignSystem.vertical(owner);body.setPadding(dp(18),dp(10),dp(18),dp(10));
    choose=button("Choose Windows folder and search",this::select);body.addView(choose);
    message=DesignSystem.text(owner,"Find regular files by name inside one selected Windows folder. File contents are not read.",14,DesignSystem.TEXT,false);
    body.addView(message);
    ScrollView scroll=new ScrollView(owner);rows=DesignSystem.vertical(owner);scroll.addView(rows);
    body.addView(scroll,new LinearLayout.LayoutParams(-1,dp(300)));
    more=button("Continue search",this::more);stop=button("Stop searching",this::stop);
    body.addView(more);body.addView(stop);
  }
  static WindowsFileSearchWorkspace show(Activity owner,Executor worker,String scopePin,BooleanSupplier current,
      WindowsTransientObservation.Scope scope,Rpc rpc,Consumer<String> preview,Consumer<String> receive){
    if(!scopePin.matches("[a-f0-9]{64}")||!current.getAsBoolean()){scope.close();return null;}
    WindowsFileSearchWorkspace workspace=new WindowsFileSearchWorkspace(owner,worker,scopePin,current,scope,rpc,preview,receive);
    workspace.open();return workspace;
  }
  void close(){if(dialog!=null&&dialog.isShowing())dialog.dismiss();}
  private int dp(int value){return DesignSystem.dp(owner,value);}
  private Button button(String text,Runnable run){Button b=new Button(owner);b.setAllCaps(false);b.setText(text);b.setOnClickListener(v->run.run());return b;}
  private boolean valid(){return !closed&&!owner.isFinishing()&&!owner.isDestroyed()&&current.getAsBoolean();}
  private void open(){
    dialog=new AlertDialog.Builder(owner).setTitle("Find Windows files").setView(body).setNegativeButton("Close",null).create();
    dialog.setOnDismissListener(ignored->{closed=true;generation++;if(picker!=null)picker.dismiss();if(child!=null)child.dismiss();rows.removeAllViews();result=null;scope.close();});
    dialog.show();if(dialog.getWindow()!=null)dialog.getWindow().addFlags(android.view.WindowManager.LayoutParams.FLAG_SECURE);
    scope.onRetire(()->owner.runOnUiThread(()->{if(!closed)dialog.dismiss();}));refresh();
  }
  private void refresh(){
    choose.setEnabled(valid()&&!busy&&(result==null||!"scanning".equals(result.state())));
    more.setEnabled(valid()&&!busy&&result!=null&&"scanning".equals(result.state()));
    stop.setEnabled(valid()&&!busy&&result!=null&&"scanning".equals(result.state()));
  }
  private void select(){
    if(!valid()||busy)return;
    picker=WindowsFilePicker.showScoped(owner,worker,()->valid()&&!busy,
      query->{if(!validRequest(PICKER,query))throw new SecurityException("Invalid Windows folder selection");return rpc.request(PICKER,query);},
      WindowsFilePicker.Mode.DIRECTORY,paths->{if(valid()&&paths.size()==1)query(paths.get(0));});
  }
  private void query(String directory){
    EditText field=new EditText(owner);field.setSingleLine(true);field.setHint("Part of a filename");
    child=new AlertDialog.Builder(owner).setTitle("Search filename").setMessage(directory).setView(field)
      .setPositiveButton("Find",null).setNegativeButton("Cancel",null).create();
    child.show();if(child.getWindow()!=null)child.getWindow().addFlags(android.view.WindowManager.LayoutParams.FLAG_SECURE);
    child.getButton(AlertDialog.BUTTON_POSITIVE).setOnClickListener(v->{
      String value=field.getText().toString();
      if(!validQuery(value)){field.setError("Enter part of a filename (1–120 characters)");return;}
      if(!valid()){child.dismiss();return;}
      child.dismiss();result=null;rows.removeAllViews();
      try{request(START,new JSONObject().put("directory",directory).put("query",value).put("scope_pin",scopePin),row->{
        if(!directory.equals(row.directory())||!value.equals(row.query())||row.sequence()!=0)throw new IllegalStateException("Different search");
        display(row);
      });}catch(Exception e){unavailable();}
    });
  }
  private void more(){
    Result old=result;if(!valid()||busy||old==null||!"scanning".equals(old.state()))return;
    try{request(PAGE,new JSONObject().put("ticket",old.ticket()).put("after",old.sequence()).put("scope_pin",scopePin),row->{
      if(!old.ticket().equals(row.ticket())||!old.directory().equals(row.directory())||!old.query().equals(row.query())||
        row.sequence()!=old.sequence()+1||row.scanned()<old.scanned()||row.matched()<old.matched()||
        row.excluded()<old.excluded()||row.unavailable()<old.unavailable())throw new IllegalStateException("Different search continuation");
      display(row);
    });}catch(Exception e){unavailable();}
  }
  private void stop(){
    Result old=result;if(!valid()||busy||old==null)return;
    busy=true;int id=++generation;refresh();message.setText("Ending the original read-only search…");
    try{worker.execute(()->{
      boolean confirmed=false;
      try{
        JSONObject request=new JSONObject().put("ticket",old.ticket()).put("scope_pin",scopePin);
        if(valid()&&validRequest(CLOSE,request)){
          JSONObject reply=rpc.request(CLOSE,request);
          confirmed=old.ticket().equals(reply.opt("ticket"))&&"closed".equals(reply.opt("state"))&&Boolean.TRUE.equals(reply.opt("read_only"));
        }
      }catch(Exception ignored){}
      boolean ended=confirmed;
      owner.runOnUiThread(()->{
        if(!valid()||id!=generation)return;
        busy=false;result=null;
        message.setText(ended?"Search stopped. No file was opened.":"No further search pages requested. Worker cursor expiry will release its metadata handles.");refresh();
      });
    });}catch(Exception e){busy=false;result=null;refresh();}
  }
  private void display(Result row){
    result=row;
    String status=switch(row.state()){
      case "complete"->"Selected regular tree traversal finished";
      case "root_changed"->"Original directory changed; search stopped";
      default->"Search can continue";
    };
    message.setText(status+" · "+row.scanned()+" entries observed · "+row.matched()+" matches\n"+
      row.excluded()+" excluded links/special entries · "+row.unavailable()+" unavailable entries\n"+
      "Showing "+row.items().size()+" matches in this slice. Continue replaces this page.");
    // Keep only one result page resident in the UI for arbitrarily large
    // searches. The worker's exact renewable traversal is independent.
    rows.removeAllViews();
    if(row.items().isEmpty()&&row.matched()==0&&"complete".equals(row.state()))
      rows.addView(DesignSystem.text(owner,"No matching regular files were observed.",13,DesignSystem.TEXT,false));
    for(Match item:row.items()){
      Button match=button(item.path()+" · "+android.text.format.Formatter.formatFileSize(owner,item.size()),()->chooseMatch(item));
      rows.addView(match);
    }
  }
  private void chooseMatch(Match item){
    if(!valid()||busy)return;
    child=new AlertDialog.Builder(owner).setTitle("Selected Windows file")
      .setMessage(item.path()+"\n\nObserved by name only. The next operation independently checks the current original file. Choose what to do.")
      .setPositiveButton("Read text",(d,w)->dispatch(item,preview))
      .setNeutralButton("Receive file",(d,w)->dispatch(item,receive))
      .setNegativeButton("Cancel",null).create();
    child.show();if(child.getWindow()!=null)child.getWindow().addFlags(android.view.WindowManager.LayoutParams.FLAG_SECURE);
  }
  private void dispatch(Match item,Consumer<String> action){
    if(!valid())return;
    // Explicit choice; search itself never opens or receives contents.
    close();action.accept(item.path());
  }
  private interface Delivery {void accept(Result row)throws Exception;}
  private void request(String path,JSONObject body,Delivery delivery){
    if(!valid()||busy||!validRequest(path,body))return;
    busy=true;int id=++generation;refresh();message.setText("Reading directory entry metadata…");
    try{worker.execute(()->{
      try{
        if(!valid())throw new SecurityException("Original search changed");
        Result row=decode(rpc.request(path,body));
        owner.runOnUiThread(()->{if(valid()&&id==generation){busy=false;try{delivery.accept(row);refresh();}catch(Exception e){unavailable();}}});
      }catch(Exception e){owner.runOnUiThread(()->{if(valid()&&id==generation)unavailable();});}
    });}catch(Exception e){unavailable();}
  }
  private void unavailable(){
    busy=false;
    message.setText(result==null?"Search unavailable. Select the original folder again.":
      "Search continuation unconfirmed. Existing names are earlier observations; retry the same continuation or stop.");
    refresh();
  }
  private static boolean validPath(Object value){return value instanceof String name&&!name.isEmpty()&&name.length()<=2048&&name.codePoints().noneMatch(c->c==0||c>=0xd800&&c<=0xdfff);}
  private static boolean validQuery(String text){return validPath(text)&&!text.isBlank()&&text.length()<=120;}
  private static boolean integer(Object value){return value instanceof Integer||value instanceof Long;}
  static boolean validRequest(String path,JSONObject body){
    if(body==null)return false;
    if(PICKER.equals(path))return WindowsFileMoveWorkspace.validRequest(path,body)&&"directories".equals(body.opt("mode"));
    if(!(body.opt("scope_pin") instanceof String pin)||!pin.matches("[a-f0-9]{64}"))return false;
    if(START.equals(path))return body.length()==3&&validPath(body.opt("directory"))&&body.opt("query") instanceof String q&&validQuery(q);
    if(!(body.opt("ticket") instanceof String id)||!id.matches("[a-f0-9]{32}"))return false;
    return CLOSE.equals(path)?body.length()==2:PAGE.equals(path)&&body.length()==3&&integer(body.opt("after"))&&
      ((Number)body.opt("after")).longValue()>=0&&((Number)body.opt("after")).longValue()<=((1L<<53)-1);
  }
  private static long count(JSONObject row,String name)throws Exception{
    if(!integer(row.opt(name)))throw new IllegalStateException("Invalid search count");
    long value=row.getLong(name);if(value<0||value>((1L<<53)-1))throw new IllegalStateException("Invalid search count");return value;
  }
  private static Result decode(JSONObject row)throws Exception{
    if(row.length()!=11||!Boolean.TRUE.equals(row.opt("read_only"))||
      !(row.opt("ticket") instanceof String id)||!id.matches("[a-f0-9]{32}")||
      !(row.opt("directory") instanceof String directory)||!validPath(directory)||
      !(row.opt("query") instanceof String query)||!validQuery(query)||
      !(row.opt("state") instanceof String state)||!Set.of("scanning","complete","root_changed").contains(state))
      throw new IllegalStateException("Invalid Windows search result");
    long seq=count(row,"sequence"),scanned=count(row,"scanned"),matched=count(row,"matched"),excluded=count(row,"excluded"),unavailable=count(row,"unavailable");
    JSONArray items=row.getJSONArray("items");if(items.length()>24||items.length()>matched||matched>scanned||excluded>scanned)throw new IllegalStateException("Invalid search extent");
    ArrayList<Match> found=new ArrayList<>();java.util.HashSet<String> seen=new java.util.HashSet<>();
    String root=directory.replace('\\','/');
    for(int i=0;i<items.length();i++){
      JSONObject item=items.getJSONObject(i);
      if(item.length()!=3||!(item.opt("path") instanceof String path)||!validPath(path)||!seen.add(path)||
        !(item.opt("name") instanceof String name)||!validPath(name))throw new IllegalStateException("Invalid search entry");
      String canonical=path.replace('\\','/');
      if(!canonical.substring(canonical.lastIndexOf('/')+1).equals(name)||java.util.Arrays.asList(canonical.split("/")).contains("..")||
        (root.equals(".")?(canonical.startsWith("/")||canonical.matches("^[A-Za-z]:.*")):!canonical.startsWith(root.endsWith("/")?root:root+"/")))
        throw new IllegalStateException("Entry outside original selection");
      found.add(new Match(path,name,count(item,"size")));
    }
    return new Result(id,directory,query,seq,state,scanned,matched,excluded,unavailable,found);
  }
}
