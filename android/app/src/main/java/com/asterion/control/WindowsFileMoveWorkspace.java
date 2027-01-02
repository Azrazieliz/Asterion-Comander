package com.asterion.control;

import android.app.Activity;
import android.app.AlertDialog;
import android.content.SharedPreferences;
import android.widget.Button;
import android.widget.EditText;
import android.widget.LinearLayout;
import android.widget.ScrollView;
import android.widget.TextView;
import org.json.JSONObject;
import java.util.Set;
import java.util.concurrent.Executor;
import java.util.function.BooleanSupplier;

/** One explicitly reviewed Windows file move. A retained local ticket only
 * allows checking its original worker receipt; it cannot re-dispatch. */
final class WindowsFileMoveWorkspace {
  static final String PICKER="/api/v1/phone/file-picker",REVIEW="/api/v1/phone/windows-files/move-review",
    APPLY="/api/v1/phone/windows-files/move-apply",STATUS="/api/v1/phone/windows-files/move-status";
  private static final String TICKET="file_move_ticket",PAIR="file_move_pair";
  private static final Object ADMISSION=new Object();
  private static final Set<String> STATES=Set.of("reviewed","dispatching","verified_moved","not_applied","outcome_unknown");
  interface Rpc {JSONObject request(String path,JSONObject body)throws Exception;}
  private record Receipt(String ticket,String state,String source,String destination,long size){}
  private final Activity owner;
  private final Executor worker;
  private final SharedPreferences prefs;
  private final String pair,scopePin;
  private final BooleanSupplier read,move;
  private final WindowsTransientObservation.Scope scope;
  private final Rpc rpc;
  private final LinearLayout body;
  private final TextView message;
  private final Button choose,check,clear;
  private AlertDialog dialog,child;
  private WindowsFilePicker picker;
  private volatile boolean closed;
  private boolean busy;
  private int generation;

  private WindowsFileMoveWorkspace(Activity owner,Executor worker,SharedPreferences prefs,String pair,String scopePin,
      BooleanSupplier read,BooleanSupplier move,WindowsTransientObservation.Scope scope,Rpc rpc){
    this.owner=owner;this.worker=worker;this.prefs=prefs;this.pair=pair;this.scopePin=scopePin;this.read=read;this.move=move;this.scope=scope;this.rpc=rpc;
    body=DesignSystem.vertical(owner);body.setPadding(dp(18),dp(10),dp(18),dp(10));
    message=DesignSystem.text(owner,"Rename or move one selected Windows file. Existing files are never overwritten.",14,DesignSystem.TEXT,false);
    message.setTextIsSelectable(true);body.addView(message);
    choose=button("Choose file and destination",this::select);
    check=button("Check original move receipt",this::check);
    clear=button("Clear local receipt monitor",this::clear);
  }
  static void show(Activity owner,Executor worker,SharedPreferences prefs,String pair,String scopePin,BooleanSupplier read,
      BooleanSupplier move,WindowsTransientObservation.Scope scope,Rpc rpc){
    if(pair.isEmpty()||!scopePin.matches("[a-f0-9]{64}")||!read.getAsBoolean()){scope.close();return;}
    new WindowsFileMoveWorkspace(owner,worker,prefs,pair,scopePin,read,move,scope,rpc).open();
  }
  private int dp(int value){return DesignSystem.dp(owner,value);}
  private Button button(String text,Runnable run){
    Button b=new Button(owner);b.setAllCaps(false);b.setText(text);b.setOnClickListener(v->run.run());body.addView(b);return b;
  }
  private boolean valid(){return !closed&&!owner.isFinishing()&&!owner.isDestroyed()&&read.getAsBoolean();}
  private String retained(){return prefs.getString(TICKET,"");}
  private boolean retainedCurrent(String ticket){
    return valid()&&ticket.matches("[a-f0-9]{32}")&&ticket.equals(retained())&&pair.equals(prefs.getString(PAIR,""));
  }
  private void open(){
    ScrollView scroll=new ScrollView(owner);scroll.addView(body);
    dialog=new AlertDialog.Builder(owner).setTitle("Windows file management").setView(scroll).setNegativeButton("Close",null).create();
    dialog.setOnDismissListener(ignored->{closed=true;generation++;if(picker!=null)picker.dismiss();if(child!=null)child.dismiss();scope.close();});
    dialog.show();
    if(dialog.getWindow()!=null)dialog.getWindow().addFlags(android.view.WindowManager.LayoutParams.FLAG_SECURE);
    scope.onRetire(()->owner.runOnUiThread(()->{if(!closed)dialog.dismiss();}));
    if(!retained().isEmpty())message.setText(retainedCurrent(retained())?
      "A previously confirmed move may have completed. Check its exact receipt; no move will be replayed.":
      "A local receipt belongs to a different or unavailable pairing. Reconnect its original Windows worker or clear only its local monitor.");
    refresh();
  }
  private void refresh(){
    String id=retained();boolean empty=id.isEmpty(),owned=retainedCurrent(id);
    choose.setEnabled(!busy&&empty&&valid()&&move.getAsBoolean());
    check.setEnabled(!busy&&owned);
    clear.setEnabled(!busy&&!empty&&valid());
  }
  private void select(){
    if(!valid()||busy||!retained().isEmpty()||!move.getAsBoolean())return;
    selectPath(WindowsFilePicker.Mode.FILE,source->selectPath(WindowsFilePicker.Mode.DIRECTORY,directory->name(source,directory)));
  }
  private void selectPath(WindowsFilePicker.Mode mode,java.util.function.Consumer<String> selected){
    if(!valid()||!move.getAsBoolean()||!retained().isEmpty())return;
    picker=WindowsFilePicker.showScoped(owner,worker,()->valid()&&move.getAsBoolean()&&retained().isEmpty(),
      query->{if(!validRequest(PICKER,query))throw new SecurityException("Invalid Windows file selection");return rpc.request(PICKER,query);},
      mode,paths->{if(valid()&&move.getAsBoolean()&&paths.size()==1)selected.accept(paths.get(0));});
  }
  private void name(String source,String directory){
    if(!valid()||!move.getAsBoolean()||!retained().isEmpty())return;
    String normalized=source.replace('\\','/');
    EditText field=new EditText(owner);field.setSingleLine(true);field.setText(normalized.substring(normalized.lastIndexOf('/')+1));
    field.setSelectAllOnFocus(true);
    child=new AlertDialog.Builder(owner).setTitle("Destination filename").setMessage(directory).setView(field)
      .setPositiveButton("Review",null).setNegativeButton("Cancel",null).create();
    child.show();if(child.getWindow()!=null)child.getWindow().addFlags(android.view.WindowManager.LayoutParams.FLAG_SECURE);
    child.getButton(AlertDialog.BUTTON_POSITIVE).setOnClickListener(v->{
      String name=field.getText().toString();
      if(!validName(name)){field.setError("Enter one valid Windows filename");return;}
      if(!valid()||!move.getAsBoolean()){child.dismiss();return;}
      child.dismiss();
      try{
        JSONObject request=new JSONObject().put("source",source).put("directory",directory).put("name",name).put("scope_pin",scopePin);
        review(request,source,directory,name);
      }catch(Exception e){message.setText("Invalid selection. Nothing was moved.");}
    });
  }
  private void review(JSONObject request,String source,String directory,String name){
    if(!valid()||busy||!move.getAsBoolean()||!retained().isEmpty())return;
    run(REVIEW,request,false,receipt->{
      if(!"reviewed".equals(receipt.state())||!source.equals(receipt.source())||
          !destination(directory,name).equals(receipt.destination().replace('\\','/'))){
        message.setText("Windows did not return the exact selected file and destination. Nothing was moved.");return;
      }
      confirm(receipt);
    });
  }
  private void confirm(Receipt receipt){
    if(!valid()||!move.getAsBoolean()||!retained().isEmpty())return;
    child=new AlertDialog.Builder(owner).setTitle("Move this exact Windows file?")
      .setMessage(receipt.source()+"\n\n→ "+receipt.destination()+"\n\n"+
        android.text.format.Formatter.formatFileSize(owner,receipt.size())+
        "\nWindows must still prove the same file and destination directory. Existing files are not overwritten. No cross-drive copies or deletion.")
      .setPositiveButton("Move file",(d,w)->apply(receipt)).setNegativeButton("Cancel",null).create();
    child.show();if(child.getWindow()!=null)child.getWindow().addFlags(android.view.WindowManager.LayoutParams.FLAG_SECURE);
  }
  private void apply(Receipt receipt){
    if(!valid()||!move.getAsBoolean()||busy)return;
    synchronized(ADMISSION){
      if(!retained().isEmpty())return;
      if(!prefs.edit().putString(TICKET,receipt.ticket()).putString(PAIR,pair).commit()){
        message.setText("Cannot retain the original review identity. Nothing was dispatched.");return;
      }
    }
    try{
      run(APPLY,new JSONObject().put("ticket",receipt.ticket()).put("scope_pin",scopePin),true,result->{
        if(!receipt.ticket().equals(result.ticket())||!receipt.source().equals(result.source())||
          !receipt.destination().equals(result.destination())||receipt.size()!=result.size()){
          message.setText("Exact move result unconfirmed. Check the original receipt; no retry.");return;
        }
        showReceipt(result);
      });
    }catch(Exception e){message.setText("Move outcome unconfirmed. Check the retained receipt; no retry.");refresh();}
  }
  private void check(){
    String ticket=retained();if(!retainedCurrent(ticket)||busy)return;
    try{run(STATUS,new JSONObject().put("ticket",ticket).put("scope_pin",scopePin),false,result->{
      if(ticket.equals(result.ticket()))showReceipt(result);
      else message.setText("Original move receipt unavailable. No action was replayed.");
    });}catch(Exception e){message.setText("Original receipt unavailable. No action was replayed.");}
  }
  private void showReceipt(Receipt receipt){
    String result=switch(receipt.state()){
      case "reviewed"->"The worker has a review, not a received move result. An earlier unconfirmed request must not be replayed.";
      case "dispatching"->"The original worker is processing the one-use move. Check the receipt again later; no replay.";
      case "verified_moved"->"Windows verified the same file identity at the reviewed destination.";
      case "not_applied"->"The worker refused the move before dispatch. Nothing was applied by that request.";
      default->"Windows move outcome unknown. Inspect the original and destination before another action.";
    };
    message.setText(result+"\n\n"+receipt.source()+"\n→ "+receipt.destination());
  }
  private void clear(){
    String ticket=retained();if(ticket.isEmpty()||busy||!valid())return;
    child=new AlertDialog.Builder(owner).setTitle("Clear local move monitor?")
      .setMessage("This does not cancel, repeat, undo or establish the result of a Windows move. Inspect an unconfirmed outcome before authorizing a different move.")
      .setPositiveButton("Clear monitor",(d,w)->{
        boolean cleared=false;
        synchronized(ADMISSION){if(valid()&&ticket.equals(retained()))cleared=prefs.edit().remove(TICKET).remove(PAIR).commit();}
        message.setText(cleared?"Local monitor cleared. No Windows operation was issued.":
          "Local monitor could not be cleared. No Windows operation was issued.");refresh();
      }).setNegativeButton("Cancel",null).create();
    child.show();
  }
  private void run(String path,JSONObject body,boolean mutation,java.util.function.Consumer<Receipt> delivered){
    if(!valid()||busy||mutation&&!move.getAsBoolean()||!validRequest(path,body)){
      if(mutation&&valid()){message.setText("Original admission changed before submission. No new request was sent; retained receipt can be checked.");refresh();}
      return;
    }
    busy=true;int id=++generation;refresh();
    message.setText(mutation?"Submitting the reviewed one-use move…":"Reading exact Windows move information…");
    try{worker.execute(()->{
      try{
        if(!valid()||mutation&&(!move.getAsBoolean()||!retainedCurrent(body.getString("ticket"))))
          throw new SecurityException("Original file move scope changed");
        Receipt result=decode(rpc.request(path,body));
        owner.runOnUiThread(()->{
          if(!valid()||id!=generation)return;
          busy=false;delivered.accept(result);refresh();
        });
      }catch(Exception error){owner.runOnUiThread(()->{
        if(!valid()||id!=generation)return;
        busy=false;message.setText(mutation||STATUS.equals(path)?
          "Original move receipt unavailable or unconfirmed. Inspect Windows; nothing was replayed.":
          "Windows review unavailable or destination occupied. No move was dispatched.");refresh();
      });}
    });}catch(Exception unavailable){
      busy=false;message.setText(mutation?"Move unconfirmed. Check original receipt; no retry.":"Windows review unavailable.");refresh();
    }
  }
  private static String destination(String directory,String name){
    String parent=directory.replace('\\','/');
    return parent.equals(".")?name:parent.endsWith("/")?parent+name:parent+"/"+name;
  }
  static boolean validName(String name){
    if(name==null||name.isEmpty()||name.length()>255||name.endsWith(".")||name.endsWith(" ")||
      name.codePoints().anyMatch(c->c<32||c>=0xd800&&c<=0xdfff||"\\/:*?\"<>|".indexOf(c)>=0))return false;
    String stem=name.split("\\.",2)[0].replaceAll(" +$","").toUpperCase(java.util.Locale.ROOT);
    return !stem.matches("CON|PRN|AUX|NUL|CONIN\\$|CONOUT\\$|COM[1-9¹²³]|LPT[1-9¹²³]");
  }
  private static boolean validPath(Object value){
    return value instanceof String text&&!text.isEmpty()&&text.length()<=2048&&
      text.codePoints().noneMatch(c->c==0||c>=0xd800&&c<=0xdfff);
  }
  static boolean validRequest(String path,JSONObject body){
    if(body==null)return false;
    if(PICKER.equals(path)){
      Object p=body.opt("path"),mode=body.opt("mode");JSONObject after=body.optJSONObject("after");
      return body.length()==(body.has("after")?3:2)&&(p==JSONObject.NULL||validPath(p))&&
        ("files".equals(mode)||"directories".equals(mode))&&(!body.has("after")||
          after!=null&&after.length()==2&&validPath(after.opt("name"))&&after.opt("directory") instanceof Boolean);
    }
    if(!(body.opt("scope_pin") instanceof String pin)||!pin.matches("[a-f0-9]{64}"))return false;
    if(REVIEW.equals(path))return body.length()==4&&validPath(body.opt("source"))&&validPath(body.opt("directory"))&&
      body.opt("name") instanceof String name&&validName(name);
    return (APPLY.equals(path)||STATUS.equals(path))&&body.length()==2&&
      body.opt("ticket") instanceof String id&&id.matches("[a-f0-9]{32}");
  }
  private static Receipt decode(JSONObject row)throws Exception{
    if(row.length()!=7||!Boolean.FALSE.equals(row.opt("overwrite"))||!Boolean.FALSE.equals(row.opt("automatic_replay"))||
      !(row.opt("ticket") instanceof String id)||!id.matches("[a-f0-9]{32}")||
      !(row.opt("state") instanceof String state)||!STATES.contains(state)||
      !(row.opt("source") instanceof String source)||!validPath(source)||
      !(row.opt("destination") instanceof String destination)||!validPath(destination)||
      !(row.opt("size") instanceof Integer||row.opt("size") instanceof Long))throw new IllegalStateException("Invalid move receipt");
    long size=row.getLong("size");if(size<0||size>((1L<<53)-1))throw new IllegalStateException("Invalid file size");
    return new Receipt(id,state,source,destination,size);
  }
}
