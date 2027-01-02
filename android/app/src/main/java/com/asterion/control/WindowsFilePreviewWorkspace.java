package com.asterion.control;

import android.app.Activity;
import android.app.AlertDialog;
import android.graphics.Typeface;
import android.widget.Button;
import android.widget.LinearLayout;
import android.widget.ScrollView;
import android.widget.TextView;
import org.json.JSONObject;
import java.nio.charset.Charset;
import java.nio.charset.StandardCharsets;
import java.util.ArrayDeque;
import java.util.concurrent.Executor;
import java.util.function.BooleanSupplier;

/** Foreground private reader for one actual owner-selected Windows file.
 * Keeps only the current page and its opaque visited cursors in memory. */
final class WindowsFilePreviewWorkspace {
  static final String PICKER="/api/v1/phone/file-picker",START="/api/v1/phone/windows-files/text-preview",
    PAGE="/api/v1/phone/windows-files/text-page";
  private static final long PAGE_BYTES=24*1024;
  interface Rpc {JSONObject request(String path,JSONObject body)throws Exception;}
  private record Page(String ticket,String source,String revision,String encoding,int bom,long start,long end,long total,
      String text,String cursor,String next){}
  private final Activity owner;
  private final Executor worker;
  private final String scopePin;
  private final BooleanSupplier current;
  private final WindowsTransientObservation.Scope scope;
  private final Rpc rpc;
  private final TextView message,text;
  private final Button choose,previous,next;
  private final ScrollView scroll;
  private final LinearLayout body;
  private AlertDialog dialog;
  private WindowsFilePicker picker;
  private volatile boolean closed;
  private boolean busy;
  private int generation;
  private Page displayed;
  private final ArrayDeque<String> preceding=new ArrayDeque<>();

  private WindowsFilePreviewWorkspace(Activity owner,Executor worker,String scopePin,BooleanSupplier current,
      WindowsTransientObservation.Scope scope,Rpc rpc){
    this.owner=owner;this.worker=worker;this.scopePin=scopePin;this.current=current;this.scope=scope;this.rpc=rpc;
    body=DesignSystem.vertical(owner);body.setPadding(dp(18),dp(10),dp(18),dp(10));
    choose=button("Choose Windows text file",this::select);body.addView(choose);
    message=DesignSystem.text(owner,"Read an original Windows UTF-8 or BOM-marked UTF-16 file without transferring a copy.",14,DesignSystem.TEXT,false);
    message.setTextIsSelectable(true);body.addView(message);
    scroll=new ScrollView(owner);
    text=DesignSystem.text(owner,"",14,DesignSystem.TEXT,false);text.setTypeface(Typeface.MONOSPACE);text.setTextIsSelectable(true);
    text.setPadding(0,dp(8),0,dp(8));scroll.addView(text);
    body.addView(scroll,new LinearLayout.LayoutParams(-1,dp(300)));
    LinearLayout nav=new LinearLayout(owner);
    previous=button("Previous page",()->navigate(false));next=button("Next page",()->navigate(true));
    nav.addView(previous,new LinearLayout.LayoutParams(0,-2,1));nav.addView(next,new LinearLayout.LayoutParams(0,-2,1));
    body.addView(nav);
  }
  static WindowsFilePreviewWorkspace show(Activity owner,Executor worker,String scopePin,BooleanSupplier current,WindowsTransientObservation.Scope scope,Rpc rpc){
    return show(owner,worker,scopePin,current,scope,rpc,null);
  }
  static WindowsFilePreviewWorkspace show(Activity owner,Executor worker,String scopePin,BooleanSupplier current,WindowsTransientObservation.Scope scope,Rpc rpc,String selectedSource){
    if(!scopePin.matches("[a-f0-9]{64}")||!current.getAsBoolean()){scope.close();return null;}
    WindowsFilePreviewWorkspace workspace=new WindowsFilePreviewWorkspace(owner,worker,scopePin,current,scope,rpc);
    workspace.open();
    if(selectedSource!=null&&validPath(selectedSource))workspace.start(selectedSource);
    return workspace;
  }
  void close(){if(dialog!=null&&dialog.isShowing())dialog.dismiss();}
  private int dp(int value){return DesignSystem.dp(owner,value);}
  private Button button(String label,Runnable run){
    Button b=new Button(owner);b.setAllCaps(false);b.setText(label);b.setOnClickListener(v->run.run());return b;
  }
  private boolean valid(){return !closed&&!owner.isFinishing()&&!owner.isDestroyed()&&current.getAsBoolean();}
  private void open(){
    dialog=new AlertDialog.Builder(owner).setTitle("Read Windows file").setView(body).setNegativeButton("Close",null).create();
    dialog.setOnDismissListener(ignored->{closed=true;generation++;if(picker!=null)picker.dismiss();clearPage();scope.close();});
    dialog.show();
    if(dialog.getWindow()!=null)dialog.getWindow().addFlags(android.view.WindowManager.LayoutParams.FLAG_SECURE);
    scope.onRetire(()->owner.runOnUiThread(()->{if(!closed)dialog.dismiss();}));
    refresh();
  }
  private void clearPage(){displayed=null;preceding.clear();text.setText("");}
  private void refresh(){
    choose.setEnabled(valid()&&!busy);
    previous.setEnabled(valid()&&!busy&&displayed!=null&&!preceding.isEmpty());
    next.setEnabled(valid()&&!busy&&displayed!=null&&displayed.next()!=null);
  }
  private void select(){
    if(!valid()||busy)return;
    picker=WindowsFilePicker.showScoped(owner,worker,()->valid()&&!busy,
      query->{if(!validRequest(PICKER,query))throw new SecurityException("Invalid Windows text selection");return rpc.request(PICKER,query);},
      WindowsFilePicker.Mode.FILE,paths->{if(valid()&&paths.size()==1)start(paths.get(0));});
  }
  private void start(String source){
    if(!valid()||busy)return;
    clearPage();
    try{
      run(START,new JSONObject().put("source",source).put("scope_pin",scopePin),row->{
        if(!source.equals(row.source())||row.start()!=row.bom())throw new IllegalStateException("Different original source");
        showPage(row);
      });
    }catch(Exception invalid){unavailable();}
  }
  private void navigate(boolean forward){
    Page old=displayed;
    if(!valid()||busy||old==null)return;
    String cursor=forward?old.next():preceding.peekLast();if(cursor==null)return;
    try{
      run(PAGE,new JSONObject().put("ticket",old.ticket()).put("cursor",cursor).put("scope_pin",scopePin),row->{
        if(!old.ticket().equals(row.ticket())||!old.source().equals(row.source())||!old.revision().equals(row.revision())||
          !old.encoding().equals(row.encoding())||old.bom()!=row.bom()||old.total()!=row.total()||!cursor.equals(row.cursor())||
          (forward?row.start()!=old.end():row.end()!=old.start()))throw new IllegalStateException("Different original source revision");
        if(forward)preceding.addLast(old.cursor());else preceding.removeLast();
        showPage(row);
      });
    }catch(Exception invalid){unavailable();}
  }
  private void showPage(Page page){
    displayed=page;
    message.setText(page.source()+"\n"+page.encoding()+" · Bytes "+page.start()+"–"+page.end()+" of "+page.total()+
      (page.bom()>0?" · "+page.bom()+"-byte BOM": "")+
      (page.next()==null?" · End of file":" · More text available"));
    text.setText(page.text());scroll.scrollTo(0,0);
  }
  private void unavailable(){
    clearPage();busy=false;
    message.setText("Original text unavailable, changed, or not valid supported text. Select it again. No file was changed or saved here.");
    refresh();
  }
  private interface Delivery {void accept(Page row)throws Exception;}
  private void run(String path,JSONObject request,Delivery delivery){
    if(!valid()||busy||!validRequest(path,request))return;
    busy=true;int id=++generation;refresh();message.setText("Reading exact original Windows text bytes…");
    try{worker.execute(()->{
      try{
        if(!valid())throw new SecurityException("Original file reading authority changed");
        Page result=decode(rpc.request(path,request));
        owner.runOnUiThread(()->{
          if(!valid()||id!=generation)return;
          busy=false;try{delivery.accept(result);refresh();}catch(Exception invalid){unavailable();}
        });
      }catch(Exception error){owner.runOnUiThread(()->{if(valid()&&id==generation)unavailable();});}
    });}catch(Exception unavailable){unavailable();}
  }
  private static boolean validPath(Object value){
    return value instanceof String name&&!name.isEmpty()&&name.length()<=2048&&
      name.codePoints().noneMatch(c->c==0||c>=0xd800&&c<=0xdfff);
  }
  static boolean validRequest(String path,JSONObject body){
    if(body==null)return false;
    if(PICKER.equals(path))return WindowsFileMoveWorkspace.validRequest(path,body)&&"files".equals(body.opt("mode"));
    if(!(body.opt("scope_pin") instanceof String pin)||!pin.matches("[a-f0-9]{64}"))return false;
    if(START.equals(path))return body.length()==2&&validPath(body.opt("source"));
    return PAGE.equals(path)&&body.length()==3&&body.opt("ticket") instanceof String id&&id.matches("[a-f0-9]{32}")&&
      body.opt("cursor") instanceof String cursor&&cursor.matches("[a-f0-9]{16}\\.[a-f0-9]{64}");
  }
  private static boolean integer(Object value){return value instanceof Integer||value instanceof Long;}
  private static boolean cursorAt(String cursor,long offset){
    return cursor!=null&&cursor.matches("[a-f0-9]{16}\\.[a-f0-9]{64}")&&
      cursor.substring(0,16).equals(String.format(java.util.Locale.ROOT,"%016x",offset));
  }
  private static Page decode(JSONObject row)throws Exception{
    if(row.length()!=13||!row.has("next_cursor")||!Boolean.TRUE.equals(row.opt("read_only"))||
      !(row.opt("ticket") instanceof String ticket)||!ticket.matches("[a-f0-9]{32}")||
      !(row.opt("source") instanceof String source)||!validPath(source)||
      !(row.opt("source_revision") instanceof String revision)||!revision.matches("[a-f0-9]{64}")||
      !(row.opt("encoding") instanceof String encoding)||!(row.opt("text") instanceof String text)||
      !(row.opt("cursor") instanceof String cursor)||!(row.opt("page_sha256") instanceof String sha)||
      !sha.matches("[a-f0-9]{64}")||!integer(row.opt("bom_bytes"))||!integer(row.opt("start"))||
      !integer(row.opt("end"))||!integer(row.opt("total")))throw new IllegalStateException("Invalid Windows text page");
    long bom=row.getLong("bom_bytes"),start=row.getLong("start"),end=row.getLong("end"),total=row.getLong("total");
    Charset charset=switch(encoding){
      case "utf-8"->StandardCharsets.UTF_8;
      case "utf-16-le"->StandardCharsets.UTF_16LE;
      case "utf-16-be"->StandardCharsets.UTF_16BE;
      default->throw new IllegalStateException("Unsupported encoding");
    };
    if(("utf-8".equals(encoding)?bom!=0&&bom!=3:bom!=2)||start<bom||end<start||end>total||
        total>((1L<<53)-1)||end-start>PAGE_BYTES||end==start&&end<total||
        !cursorAt(cursor,start)||text.codePoints().anyMatch(c->c>=0xd800&&c<=0xdfff))
      throw new IllegalStateException("Invalid exact text page extent");
    Object continuation=row.opt("next_cursor");
    if(continuation!=JSONObject.NULL&&!(continuation instanceof String))throw new IllegalStateException("Invalid continuation type");
    String next=continuation==JSONObject.NULL?null:(String)continuation;
    if(end<total?!cursorAt(next,end):next!=null)throw new IllegalStateException("Invalid continuation");
    byte[] bytes=text.getBytes(charset);
    if(bytes.length!=end-start||!sha.equals(NexusLibraryProtocol.hash(bytes)))throw new IllegalStateException("Exact page bytes changed");
    return new Page(ticket,source,revision,encoding,(int)bom,start,end,total,text,cursor,next);
  }
}
