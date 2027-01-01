package com.asterion.control;

import android.app.Activity;
import android.app.AlertDialog;
import android.content.SharedPreferences;
import android.os.Handler;
import android.os.Looper;
import android.widget.Button;
import android.widget.LinearLayout;
import android.widget.TextView;
import org.json.JSONObject;
import java.nio.charset.StandardCharsets;
import java.security.MessageDigest;
import java.util.Set;
import java.util.UUID;
import java.util.concurrent.Executor;
import java.util.function.BooleanSupplier;
import java.util.function.Consumer;

/** Contextual Windows folder prepare/restore on the existing authenticated
 * worker. Every mutation is a separately reviewed, retained request. */
final class WindowsFolderWorkspace {
  private static final String API="/api/v1/phone/folder-operations";
  private static final String ID="windows_folder_operation_v1", ACTION=ID+"_action",
    PAIR=ID+"_pairing", CANCEL=ID+"_cancel_claim";
  private static final Object ADMISSION=new Object();
  private static final Set<String> PHASES=Set.of("queued","packing","verifying","restoring",
    "checking_restored_bytes","completed","failed","cancelled","outcome_unknown");
  interface Rpc { JSONObject request(String method,String path,JSONObject body)throws Exception; }
  private final Activity owner;
  private final Executor worker;
  private final SharedPreferences prefs;
  private final String pairingTag;
  private final BooleanSupplier current,maySubmit;
  private final Rpc rpc;
  private final Consumer<String> prepared;
  private final Handler ui=new Handler(Looper.getMainLooper());
  private final LinearLayout body;
  private final TextView message;
  private final Button prepare,restore,check,stop,send,clear;
  private AlertDialog dialog;
  private String id="",action="",bundlePath;
  private volatile boolean closed;
  private boolean busy,observed,active;
  private volatile int generation;
  private final Runnable poll=()->read(false);
  private WindowsFolderWorkspace(Activity owner,Executor worker,SharedPreferences prefs,String pairingTag,
                                BooleanSupplier current,BooleanSupplier maySubmit,Rpc rpc,Consumer<String> prepared){
    this.owner=owner;this.worker=worker;this.prefs=prefs;this.pairingTag=pairingTag;
    this.current=current;this.maySubmit=maySubmit;this.rpc=rpc;this.prepared=prepared;
    body=DesignSystem.vertical(owner);body.setPadding(dp(18),dp(10),dp(18),dp(10));
    message=DesignSystem.text(owner,"Prepare a Windows folder for transfer, or restore a received folder bundle.",14,DesignSystem.TEXT,false);
    message.setTextIsSelectable(true);body.addView(message);
    prepare=button("Prepare Windows folder",()->select("prepare"));
    restore=button("Restore folder on Windows",()->select("restore"));
    check=button("Check retained operation",()->read(true));
    stop=button("Request cancellation",this::confirmStop);
    send=button("Transfer verified bundle to phone",this::offerBundle);
    clear=button("Clear local monitor",this::confirmClear);
  }
  static String pairingTag(String url,String bearer){
    try{
      MessageDigest digest=MessageDigest.getInstance("SHA-256");
      digest.update(url.getBytes(StandardCharsets.UTF_8));digest.update((byte)0);
      byte[] bytes=digest.digest(bearer.getBytes(StandardCharsets.UTF_8));
      StringBuilder text=new StringBuilder(64);
      for(byte b:bytes){int value=b&255;text.append(Character.forDigit(value>>>4,16)).append(Character.forDigit(value&15,16));}
      return text.toString();
    }catch(Exception e){throw new IllegalStateException("Cannot bind Windows operation to pairing",e);}
  }
  static void show(Activity owner,Executor worker,SharedPreferences prefs,String pairingTag,BooleanSupplier current,
                   BooleanSupplier maySubmit,Rpc rpc,Consumer<String> prepared){
    if(!current.getAsBoolean())return;
    new WindowsFolderWorkspace(owner,worker,prefs,pairingTag,current,maySubmit,rpc,prepared).open();
  }
  /** One local receipt for the active/retained Windows folder operation.
   * It stores no user paths or credentials and cannot authenticate a request. */
  static boolean hasRetained(SharedPreferences prefs){return !prefs.getString(ID,"").isEmpty();}
  private int dp(int value){return DesignSystem.dp(owner,value);}
  private Button button(String text,Runnable run){
    Button b=new Button(owner);b.setAllCaps(false);b.setText(text);b.setOnClickListener(v->run.run());body.addView(b);return b;
  }
  private boolean viewCurrent(){return !closed&&!owner.isFinishing()&&!owner.isDestroyed()&&current.getAsBoolean();}
  private boolean receiptCurrent(){
    return viewCurrent()&&id.matches("[a-f0-9]{32}")&&id.equals(prefs.getString(ID,""))
      &&pairingTag.equals(prefs.getString(PAIR,""))&&action.equals(prefs.getString(ACTION,""));
  }
  private void open(){
    id=prefs.getString(ID,"");action=prefs.getString(ACTION,"");
    android.widget.ScrollView scroll=new android.widget.ScrollView(owner);scroll.addView(body);
    dialog=new AlertDialog.Builder(owner).setTitle("Windows folder operations").setView(scroll)
      .setNegativeButton("Close",null).create();
    dialog.setOnDismissListener(ignored->{closed=true;generation++;ui.removeCallbacks(poll);});
    dialog.show();
    if(!id.isEmpty()){
      if(!receiptCurrent())message.setText("An operation belongs to a different or unavailable Windows pairing. Reconnect its original worker, or clear only its local monitor.");
      else read(false);
    }
    refresh();
  }
  private void refresh(){
    boolean empty=id.isEmpty(),owned=receiptCurrent();
    prepare.setEnabled(empty&&!busy&&viewCurrent()&&maySubmit.getAsBoolean());
    restore.setEnabled(empty&&!busy&&viewCurrent()&&maySubmit.getAsBoolean());
    check.setEnabled(owned&&!busy);
    stop.setEnabled(owned&&observed&&active&&!busy&&!id.equals(prefs.getString(CANCEL,"")));
    send.setEnabled(owned&&observed&&!active&&!busy&&bundlePath!=null&&maySubmit.getAsBoolean());
    clear.setEnabled(!empty&&!busy&&!active&&viewCurrent());
  }
  private void select(String operation){
    if(!viewCurrent()||!maySubmit.getAsBoolean()||!id.isEmpty()||busy)return;
    WindowsFilePicker.Mode mode="prepare".equals(operation)?WindowsFilePicker.Mode.DIRECTORY:WindowsFilePicker.Mode.FILE;
    selectPath(mode,source->{
      if("restore".equals(operation)&&!source.toLowerCase(java.util.Locale.ROOT).endsWith(".control-folder.zip")){
        message.setText("Choose an Asterion folder bundle (.control-folder.zip).");return;
      }
      selectPath(WindowsFilePicker.Mode.DIRECTORY,destination->review(operation,source,destination));
    });
  }
  private void selectPath(WindowsFilePicker.Mode mode,Consumer<String> selected){
    if(!viewCurrent()||!maySubmit.getAsBoolean())return;
    WindowsFilePicker.show(owner,worker,()->viewCurrent()&&maySubmit.getAsBoolean(),
      query->rpc.request("POST","/api/v1/phone/file-picker",query),mode,
      values->{if(viewCurrent()&&values.size()==1)selected.accept(values.get(0));},
      ()->manualPath(selected));
  }
  private void manualPath(Consumer<String> selected){
    if(!viewCurrent()||!maySubmit.getAsBoolean())return;
    android.widget.EditText field=new android.widget.EditText(owner);field.setSingleLine(true);field.setHint("Authorized Windows path");
    new AlertDialog.Builder(owner).setTitle("Enter exact Windows path").setView(field)
      .setPositiveButton("Use path",(d,w)->{
        String value=field.getText().toString().trim();
        if(viewCurrent()&&!value.isEmpty()&&value.length()<=2048)selected.accept(value);
      }).setNegativeButton("Cancel",null).show();
  }
  private void review(String operation,String source,String destination){
    if(!viewCurrent()||!maySubmit.getAsBoolean()||!id.isEmpty())return;
    boolean packing="prepare".equals(operation);
    new AlertDialog.Builder(owner).setTitle(packing?"Prepare Windows folder?":"Restore folder on Windows?")
      .setMessage("Source: "+source+"\nDestination: "+destination+"\n\n"+
        (packing?"Create and verify a single bundle outside the original source. Original files remain unchanged.":
        "Verify the entire archive then create a fresh destination tree. Existing files are not overwritten or merged."))
      .setPositiveButton(packing?"Prepare":"Verify and restore",(d,w)->submit(operation,source,destination))
      .setNegativeButton("Cancel",null).show();
  }
  private void submit(String operation,String source,String destination){
    if(!viewCurrent()||!maySubmit.getAsBoolean()||busy||!id.isEmpty())return;
    String fresh=UUID.randomUUID().toString().replace("-","");
    synchronized(ADMISSION){
      if(!prefs.getString(ID,"").isEmpty())return;
      if(!prefs.edit().putString(ID,fresh).putString(ACTION,operation).putString(PAIR,pairingTag)
          .remove(CANCEL).commit()){message.setText("Cannot retain operation identity. Nothing submitted.");return;}
      id=fresh;action=operation;
    }
    observed=false;active=false;bundlePath=null;
    try{
      JSONObject request=new JSONObject().put("request_id",id).put("action",operation)
        .put("source_path",source).put("destination_folder",destination);
      launch("POST",API,request,true);
    }catch(Exception error){message.setText("Submission not confirmed. Retained identity can be checked; no automatic replay.");refresh();}
  }
  private void read(boolean explicit){
    if(!receiptCurrent()||busy)return;
    launch("GET",API+"/"+id,null,false);
  }
  private void launch(String method,String endpoint,JSONObject body,boolean submission){
    if(!receiptCurrent()||busy)return;
    ui.removeCallbacks(poll);busy=true;refresh();
    if(submission)message.setText("Submitting exact folder operation…");
    int ticket=++generation;
    String requestId=id,requestAction=action;
    try{
      worker.execute(()->{
        try{
          if(!current.getAsBoolean()||!requestId.equals(prefs.getString(ID,""))||
             !pairingTag.equals(prefs.getString(PAIR,""))||!requestAction.equals(prefs.getString(ACTION,"")))
            throw new SecurityException("Original Windows receipt changed");
          JSONObject row=rpc.request(method,endpoint,body);
          owner.runOnUiThread(()->{
            if(!receiptCurrent()||ticket!=generation)return;
            busy=false;
            try{accept(row);}catch(Exception invalid){unknown();}
          });
        }catch(Exception unavailable){
          owner.runOnUiThread(()->{if(receiptCurrent()&&ticket==generation)unknown();});
        }
      });
    }catch(Exception unavailable){unknown();}
  }
  private static long count(JSONObject row,String field)throws Exception{
    Object value=row.get(field);
    if(!(value instanceof Integer||value instanceof Long))throw new IllegalStateException("Invalid folder extent");
    long n=((Number)value).longValue();
    if(n<0||n>((1L<<53)-1))throw new IllegalStateException("Invalid folder extent");
    return n;
  }
  /** Validate only the worker's actual folder receipt; progress isn't a result. */
  static String verifiedBundle(JSONObject row,String id,String action)throws Exception{
    if(!id.matches("[a-f0-9]{32}")||!("prepare".equals(action)||"restore".equals(action))||
       !id.equals(row.get("id"))||!action.equals(row.get("action"))||
       !Boolean.FALSE.equals(row.get("replay_allowed"))||
       !(row.get("worker_active") instanceof Boolean)||!PHASES.contains(row.get("state")))
      throw new IllegalStateException("Invalid folder receipt");
    count(row,"phase_bytes");
    if(!"completed".equals(row.get("state"))||!Boolean.FALSE.equals(row.get("worker_active")))return null;
    JSONObject result=row.getJSONObject("result");
    if(!Boolean.TRUE.equals(result.get("verified"))||!(result.get("root") instanceof String)||
       result.getString("root").isEmpty()||count(result,"directories")<1)
      throw new IllegalStateException("Folder result not verified");
    count(result,"files");
    if(count(result,"bytes")!=count(row,"phase_bytes"))throw new IllegalStateException("Folder extent changed");
    if("prepare".equals(action)){
      String path=result.getString("bundle_path");
      if(path.isEmpty()||path.length()>2048||!path.endsWith(".control-folder.zip")||
         count(result,"bundle_bytes")<1||!result.getString("bundle_sha256").matches("[a-f0-9]{64}"))
        throw new IllegalStateException("Prepared bundle identity unavailable");
      return path;
    }
    if(!"restore".equals(action)||result.getString("restored_path").isEmpty())
      throw new IllegalStateException("Restored folder identity unavailable");
    return null;
  }
  private void accept(JSONObject row)throws Exception{
    bundlePath=verifiedBundle(row,id,action);
    String phase=row.getString("state");
    active=row.getBoolean("worker_active");observed=true;
    if(active)message.setText("Windows "+phase+" · "+count(row,"phase_bytes")+" bytes in this phase.");
    else if("completed".equals(phase)){
      JSONObject result=row.getJSONObject("result");
      message.setText(("prepare".equals(action)?"Verified bundle ready: "+bundlePath:"Verified restored folder: "+result.getString("restored_path"))+
        "\n"+count(result,"files")+" files · "+count(result,"directories")+" folders · "+count(result,"bytes")+" bytes.");
    }else message.setText("Windows operation "+phase+". "+row.optString("error","Check the original destination. No operation was repeated."));
    refresh();
    if(active)ui.postDelayed(poll,1200);
  }
  private void unknown(){
    busy=false;bundlePath=null;observed=false;active=false;
    message.setText("Retained Windows operation unconfirmed. Check its original receipt; nothing is automatically replayed.");refresh();
  }
  private void confirmStop(){
    if(!receiptCurrent()||!observed||!active||busy||id.equals(prefs.getString(CANCEL,"")))return;
    new AlertDialog.Builder(owner).setTitle("Request folder cancellation?")
      .setMessage("The Windows worker may already be completing the operation. Existing files and receipts are unchanged.")
      .setPositiveButton("Request cancellation",(d,w)->{
        if(!receiptCurrent()||!active||busy)return;
        if(!prefs.edit().putString(CANCEL,id).commit()){message.setText("Cannot retain cancellation claim. Nothing submitted.");return;}
        busy=true;refresh();ui.removeCallbacks(poll);
        String requested=id;
        try{worker.execute(()->{
          try{if(current.getAsBoolean()&&requested.equals(prefs.getString(ID,""))&&pairingTag.equals(prefs.getString(PAIR,"")))
            rpc.request("POST",API+"/"+requested+"/cancel",new JSONObject());}
          catch(Exception ignored){}
          owner.runOnUiThread(()->{if(receiptCurrent()){busy=false;read(false);}});
        });}catch(Exception unavailable){unknown();}
      }).setNegativeButton("Keep operation",null).show();
  }
  private void offerBundle(){
    if(!receiptCurrent()||bundlePath==null||active||busy||!maySubmit.getAsBoolean())return;
    String path=bundlePath;
    // The existing file transfer performs its own source/digest admission.
    // The next dialog/operation explicitly authorizes that separate transfer.
    dialog.dismiss();prepared.accept(path);
  }
  private void confirmClear(){
    if(id.isEmpty()||busy||active||!viewCurrent())return;
    new AlertDialog.Builder(owner).setTitle("Clear local monitor?")
      .setMessage("This only forgets the local operation identifier. It does not cancel, delete, repeat or change the Windows operation.")
      .setPositiveButton("Clear monitor",(d,w)->{
        synchronized(ADMISSION){
          if(!id.equals(prefs.getString(ID,""))||!prefs.edit().remove(ID).remove(ACTION).remove(PAIR).remove(CANCEL).commit())return;
        }
        id="";action="";bundlePath=null;observed=false;active=false;
        message.setText("Monitor cleared. Existing files and worker receipts are unchanged.");refresh();
      }).setNegativeButton("Keep receipt",null).show();
  }
}
