package com.asterion.control;

import android.app.Activity;
import android.app.AlertDialog;
import android.content.Context;
import android.content.SharedPreferences;
import android.graphics.Bitmap;
import android.graphics.BitmapFactory;
import android.graphics.Matrix;
import android.text.InputFilter;
import android.text.InputType;
import android.text.TextWatcher;
import android.text.Editable;
import android.net.ConnectivityManager;
import android.net.Network;
import android.os.Bundle;
import android.os.Handler;
import android.os.Looper;
import android.os.SystemClock;
import android.view.Gravity;
import android.view.MotionEvent;
import android.view.View;
import android.widget.*;
import org.json.JSONArray;
import org.json.JSONObject;
import java.io.*;
import java.net.*;
import java.nio.ByteBuffer;
import java.nio.charset.StandardCharsets;
import java.util.ArrayList;
import java.util.UUID;
import java.util.concurrent.*;
import java.util.concurrent.atomic.*;
import javax.net.ssl.SSLParameters;
import javax.net.ssl.SSLSocket;

/** Owner-operated Windows remote view on the original provisioned pinned TLS identity.
 * No cloud proxy, new credentials, queued/replayed input or static screenshot fallback. */
public final class WindowsRemoteActivity extends Activity {
  private final Handler ui=new Handler(Looper.getMainLooper());
  private final ExecutorService inventory=Executors.newSingleThreadExecutor();
  private final ArrayList<Monitor> monitors=new ArrayList<>();
  private TextView status;
  private Spinner selector;
  private ImageView image;
  private LinearLayout controls;
  private SharedPreferences pcPrefs,agentPrefs;
  private final java.util.concurrent.atomic.AtomicLong authorityEpoch=new java.util.concurrent.atomic.AtomicLong();
  private final SharedPreferences.OnSharedPreferenceChangeListener authorityChanged=(store,key)->{
    if(!(store==pcPrefs&&(key==null||"token".equals(key)||"url".equals(key))||
        store==agentPrefs&&(key==null||"token".equals(key)||AgentService.PREF_REMOTE_ENABLED.equals(key))))return;
    authorityEpoch.incrementAndGet();
    ui.post(this::retireChangedAuthority);
  };
  private ConnectivityManager manager;
  private volatile Connection current;
  private volatile boolean visible;
  private int generation=0,tapMode=0;
  private boolean inventoryActive=false,uncertainInput=false,selectionRequired=false;
  private Monitor selectedMonitor;
  private String sessionWindows="",sessionPhone="",sessionOrigin="";
  private volatile DisplayRoute admittedRoute;
  private boolean explicitReconnectRequired,preferReverseForNextInventory;
  /** Rotation keeps only the process-local owner draft, original pairing and
   * monitor selection. No input request or displayed frame is ever restored. */
  private record ViewContinuity(String windows,String phone,String origin,Monitor monitor,String draft,long revision,boolean uncertain,int tapMode,boolean reconnectRequired,DesktopViewContinuity.State view){}
  private final DesktopViewContinuity viewContinuity=new DesktopViewContinuity();
  private final DesktopReconnectPolicy retry=new DesktopReconnectPolicy();
  private final Runnable watchdog=new Runnable(){
    public void run(){
      if(!visible)return;
      maintainSession();
      if(visible)ui.postDelayed(this,500);
    }
  };
  private volatile FrameData displayed;
  private long gestureFrame=0,gestureTime=0;
  private int[] gestureStart;
  private float gestureX,gestureY;
  private int gestureMode;
  private double precisionScale;
  private boolean precisionMoved;
  private DesktopCursorFrame.Position precisionTarget;
  private final android.graphics.Paint cursorPaint=new android.graphics.Paint(android.graphics.Paint.ANTI_ALIAS_FLAG);
  private final DesktopViewport viewport=new DesktopViewport();
  private boolean multiTouch=false;
  private float pinchX,pinchY,pinchSpan;
  private TextView zoomLabel,draftCount;
  private EditText quickText;
  private Button quickSend,quickClipboard;
  private long draftRevision=0;
  private record PreparedDraft(DesktopTextDraft draft,DesktopUtf8Draft.Extent extent){}
  private final AtomicLong draftPreparationEpoch=new AtomicLong();
  private final ExecutorService textPreparation=Executors.newSingleThreadExecutor(r->{
    Thread thread=new Thread(r,"asterion-desktop-text-preparation");thread.setDaemon(true);return thread;
  });
  private PreparedDraft preparedDraft;
  private Future<?> draftPreparationTask;
  private boolean invalidDraft;
  private final Runnable prepareDraftLater=()->prepareDraft(draftPreparationEpoch.get(),true);

  private int dp(float value){return DesignSystem.dp(this,value);}
  private LinearLayout row(){LinearLayout r=new LinearLayout(this);r.setGravity(Gravity.CENTER_VERTICAL);return r;}
  private TextView label(String value,int size,int color){
    TextView t=new TextView(this);t.setText(value);t.setTextSize(size);t.setTextColor(color);return t;
  }
  private Button button(LinearLayout parent,String text,Runnable action){
    Button b=new Button(this);b.setText(text);b.setAllCaps(false);b.setTextSize(12);b.setTextColor(DesignSystem.TEXT);
    b.setBackground(DesignSystem.shape(this,DesignSystem.SURFACE2,DesignSystem.EDGE,10));
    LinearLayout.LayoutParams lp=new LinearLayout.LayoutParams(-2,dp(48));lp.setMargins(dp(3),0,dp(3),0);
    parent.addView(b,lp);b.setOnClickListener(v->action.run());return b;
  }
  private LinearLayout strip(LinearLayout root){
    HorizontalScrollView scroll=new HorizontalScrollView(this);scroll.setHorizontalScrollBarEnabled(false);
    LinearLayout r=row();scroll.addView(r,new android.widget.FrameLayout.LayoutParams(-2,-2));
    root.addView(scroll,new LinearLayout.LayoutParams(-1,-2));return r;
  }

  @Override public void onCreate(Bundle saved){
    super.onCreate(saved);
    DesignSystem.configure(this);
    getWindow().setSoftInputMode(android.view.WindowManager.LayoutParams.SOFT_INPUT_ADJUST_RESIZE);
    pcPrefs=getSharedPreferences("control",MODE_PRIVATE);agentPrefs=getSharedPreferences("agent",MODE_PRIVATE);
    pcPrefs.registerOnSharedPreferenceChangeListener(authorityChanged);agentPrefs.registerOnSharedPreferenceChangeListener(authorityChanged);
    manager=getSystemService(ConnectivityManager.class);
    ViewContinuity previous=getLastNonConfigurationInstance() instanceof ViewContinuity savedView?savedView:null;
    if(previous!=null){
      sessionWindows=previous.windows();sessionPhone=previous.phone();sessionOrigin=previous.origin();selectedMonitor=previous.monitor();
      uncertainInput=previous.uncertain();tapMode=DesktopPointerGesture.mode(previous.tapMode());
      explicitReconnectRequired=previous.reconnectRequired()||!sessionWindows.equals(savedPc())||!sessionPhone.equals(savedPhone())||!sessionOrigin.equals(savedOrigin());
      viewContinuity.restore(previous.view());
      if(!sessionWindows.equals(savedPc())||!sessionPhone.equals(savedPhone())||!sessionOrigin.equals(savedOrigin()))viewContinuity.resetIdentity();
    }
    LinearLayout root=new LinearLayout(this);root.setOrientation(LinearLayout.VERTICAL);
    root.setBackgroundColor(DesignSystem.BG);root.setPadding(dp(12),dp(10),dp(12),dp(8));
    LinearLayout header=row();button(header,"Back",this::finish);
    LinearLayout heading=DesignSystem.vertical(this);
    heading.setPadding(dp(8),0,dp(8),0);
    heading.addView(DesignSystem.eyebrow(this,"REMOTE VIEW"));
    heading.addView(DesignSystem.text(this,"Windows desktop",20,DesignSystem.TEXT,true));
    header.addView(heading,new LinearLayout.LayoutParams(0,-2,1));
    button(header,"Reconnect",this::loadMonitors);root.addView(header);
    status=label("Connecting to your paired computer…",12,DesignSystem.MUTED);
    status.setPadding(dp(7),dp(9),dp(7),dp(9));root.addView(status);
    selector=new Spinner(this);selector.setBackground(DesignSystem.shape(this,DesignSystem.SURFACE2,DesignSystem.EDGE,10));
    root.addView(selector,new LinearLayout.LayoutParams(-1,dp(46)));
    image=new ImageView(this){
      @Override protected void onDraw(android.graphics.Canvas canvas){super.onDraw(canvas);drawWindowsCursor(canvas);}
    };image.setBackground(DesignSystem.shape(this,0xFF080B10,DesignSystem.EDGE,16));
    image.setClipToOutline(true);image.setScaleType(ImageView.ScaleType.MATRIX);
    image.setContentDescription("Live Windows screen. Pinch to zoom and use two fingers to pan. Choose a pointer mode for click, hover, targeted scrolling or precision relative movement.");
    LinearLayout.LayoutParams displayParams=new LinearLayout.LayoutParams(-1,0,1);
    displayParams.setMargins(0,dp(8),0,0);root.addView(image,displayParams);
    image.addOnLayoutChangeListener((v,l,t,r,b,ol,ot,orr,ob)->{if(r-l!=orr-ol||b-t!=ob-ot){gestureStart=null;updateViewport();}});
    LinearLayout zoomBar=row();
    zoomLabel=label("100% · Pinch to zoom",12,DesignSystem.MUTED);
    zoomBar.addView(zoomLabel,new LinearLayout.LayoutParams(0,-2,1));
    button(zoomBar,"Reset zoom",()->{gestureStart=null;viewport.reset();updateViewport();});
    root.addView(zoomBar);updateViewport();
    controls=new LinearLayout(this);controls.setOrientation(LinearLayout.VERTICAL);
    LinearLayout pointer=strip(controls);
    Button mode=new Button(this);mode.setAllCaps(false);mode.setText("Pointer: "+DesktopPointerGesture.SHORT[tapMode]);mode.setTextColor(DesignSystem.TEXT);
    mode.setContentDescription("Select pointer mode. Current: "+DesktopPointerGesture.LABELS[tapMode]);
    mode.setTextSize(12);mode.setBackground(DesignSystem.shape(this,DesignSystem.SURFACE2,DesignSystem.EDGE,10));
    pointer.addView(mode,new LinearLayout.LayoutParams(-2,dp(48)));
    mode.setOnClickListener(v->{
      gestureStart=null;
      new AlertDialog.Builder(this).setTitle("Pointer interaction")
        .setSingleChoiceItems(DesktopPointerGesture.LABELS,tapMode,(dialog,selected)->{
          gestureStart=null;tapMode=DesktopPointerGesture.mode(selected);
          mode.setText("Pointer: "+DesktopPointerGesture.SHORT[tapMode]);
          mode.setContentDescription("Select pointer mode. Current: "+DesktopPointerGesture.LABELS[tapMode]);
          updateViewport();dialog.dismiss();
        }).setNegativeButton("Cancel",null).show();
    });
    button(pointer,"Center ↑",()->scroll(3));button(pointer,"Center ↓",()->scroll(-3));
    LinearLayout keys=strip(controls);
    for(String k:new String[]{"enter","esc","tab","backspace","left","right","up","down","delete"})
      button(keys,k,()->key("press",k));
    button(keys,"Ctrl+C",()->key("hotkey","ctrl","c"));
    button(keys,"Paste",()->key("hotkey","ctrl","v"));
    button(keys,"Switch",()->key("hotkey","alt","tab"));
    button(keys,"Keyboard…",this::showKeyboard);
    root.addView(controls,new LinearLayout.LayoutParams(-1,-2));
    LinearLayout composer=DesignSystem.card(this);
    composer.setPadding(dp(12),dp(10),dp(12),dp(10));
    composer.addView(DesignSystem.eyebrow(this,"QUICK INPUT"));
    quickText=new EditText(this);
    quickText.setInputType(InputType.TYPE_CLASS_TEXT|InputType.TYPE_TEXT_FLAG_MULTI_LINE|InputType.TYPE_TEXT_FLAG_NO_SUGGESTIONS);
    quickText.setSingleLine(false);quickText.setMinLines(3);quickText.setMaxLines(7);
    quickText.setGravity(Gravity.TOP|Gravity.START);
    quickText.setHint("Write or paste text for Windows");
    quickText.setTextSize(15);quickText.setTextColor(DesignSystem.TEXT);quickText.setHintTextColor(DesignSystem.MUTED);
    quickText.setPadding(dp(12),dp(10),dp(12),dp(10));
    quickText.setBackground(DesignSystem.shape(this,DesignSystem.BG,DesignSystem.EDGE,12));
    quickText.setFilters(new InputFilter[0]);quickText.setSaveEnabled(false);
    quickText.setHorizontallyScrolling(false);quickText.setVerticalScrollBarEnabled(true);
    composer.addView(quickText,new LinearLayout.LayoutParams(-1,-2));
    LinearLayout footer=row();
    draftCount=label("0 characters",11,DesignSystem.MUTED);
    footer.addView(draftCount,new LinearLayout.LayoutParams(0,-2,1));
    quickClipboard=button(footer,"Copy on PC",this::reviewClipboardWrite);
    quickClipboard.setContentDescription("Review copying this exact phone draft onto Windows clipboard");
    quickClipboard.setVisibility(View.GONE);
    quickSend=button(footer,"Send →",this::sendQuickText);
    quickSend.setTextColor(android.graphics.Color.WHITE);
    quickSend.setBackground(DesignSystem.gradient(this,0xFF6546C7,0xFF357CA6,12));
    quickText.addTextChangedListener(new TextWatcher(){
      public void beforeTextChanged(CharSequence value,int start,int count,int after){}
      public void onTextChanged(CharSequence value,int start,int before,int count){draftRevision++;}
      public void afterTextChanged(Editable value){scheduleDraftPreparation();}
    });
    composer.addView(footer);root.addView(composer,new LinearLayout.LayoutParams(-1,-2));
    if(previous!=null){quickText.setText(previous.draft());quickText.setSelection(quickText.length());draftRevision=previous.revision();}
    refreshQuickComposer();
    setContentView(root);
    selector.setOnItemSelectedListener(new AdapterView.OnItemSelectedListener(){
      public void onNothingSelected(AdapterView<?> p){}
      public void onItemSelected(AdapterView<?> p,View v,int position,long id){
        if(!visible||inventoryActive||!pairingCurrent()||selector.getSelectedItemPosition()!=position)return;
        // The adapter always starts with an explicit unselected item.
        if(position<=0||position>monitors.size())return;
        Monitor selected=monitors.get(position-1);Connection old=current;
        selectedMonitor=selected;selectionRequired=false;
        if(old==null||!old.monitor.same(selected))open(selected);
      }
    });
    image.setOnTouchListener(this::touch);
  }

  @Override public Object onRetainNonConfigurationInstance(){
    Connection connection=current;
    PreparedDraft prepared=currentPreparedDraft();
    String retainedDraft=prepared==null?quickText.getText().toString():prepared.draft().value;
    return new ViewContinuity(sessionWindows,sessionPhone,sessionOrigin,selectedMonitor,retainedDraft,draftRevision,
      uncertainInput||connection!=null&&connection.pending!=null,tapMode,explicitReconnectRequired,viewContinuity.snapshot());
  }
  @Override protected void onResume(){
    super.onResume();visible=true;scheduleDraftPreparation();
    if(!explicitReconnectRequired&&sessionWindows.isEmpty()&&sessionPhone.isEmpty())loadMonitors();
    else{retry.reset();maintainSession();}
    ui.removeCallbacks(watchdog);ui.post(watchdog);
  }
  @Override protected void onPause(){
    visible=false;invalidateDraftPreparation();generation++;ui.removeCallbacks(watchdog);stopCurrent();super.onPause();
  }
  @Override protected void onDestroy(){
    authorityEpoch.incrementAndGet();
    if(pcPrefs!=null)pcPrefs.unregisterOnSharedPreferenceChangeListener(authorityChanged);
    if(agentPrefs!=null)agentPrefs.unregisterOnSharedPreferenceChangeListener(authorityChanged);
    invalidateDraftPreparation();textPreparation.shutdownNow();inventory.shutdownNow();
    ui.removeCallbacksAndMessages(null);stopCurrent();super.onDestroy();
  }
  private String savedPc(){return pcPrefs.getString("token","");}
  private String savedPhone(){return agentPrefs.getString("token","");}
  private String savedOrigin(){return pcPrefs.getString("url","").replaceAll("/+$","");}
  private boolean remoteEnabled(){return AgentService.running&&agentPrefs.getBoolean(AgentService.PREF_REMOTE_ENABLED,false);}
  private void retireChangedAuthority(){
    if(isDestroyed())return;
    generation++;admittedRoute=null;stopCurrent();explicitReconnectRequired=true;
    note("Original pairing or remote grant changed. Reconnect explicitly before sending input.");
  }
  private void note(String text){status.setText(uncertainInput?text+" · Previous input unconfirmed; inspect the screen before acting.":text);}
  private void clearImage(){
    gestureStart=null;gestureFrame=0;
    multiTouch=false;pinchSpan=0;viewport.configure(0,0,0,0);
    image.setImageDrawable(null);
    updateViewport();
    // RenderThread can still own the old drawable. Do not recycle a displayed bitmap.
    displayed=null;refreshQuickComposer();
  }
  private void stopCurrent(){
    Connection old=current;current=null;
    if(old!=null){if(old.pending!=null)uncertainInput=true;old.close();}
    if(image!=null)clearImage();
  }
  private boolean originalPairingCurrent(){
    return sessionWindows.length()>=32&&sessionPhone.length()>=32&&sessionWindows.equals(savedPc())&&
      sessionPhone.equals(savedPhone())&&sessionOrigin.equals(savedOrigin());
  }
  private boolean pairingCurrent(){return remoteEnabled()&&originalPairingCurrent();}
  private Network activeNetwork(){return manager==null?null:PhoneDirectMcp.authenticatedNetwork(this);}
  /** Exactly one independently admitted route supplies both the monitor
   * inventory and fresh frame stream. Never transfer an input attempt or
   * fallback within an already opened stream. */
  private final class DisplayRoute {
    final ControlPrivateVpn.DesktopLanRoute lan;
    final Network reverse;
    final String windows,phone,origin;
    final long epoch;
    DisplayRoute(ControlPrivateVpn.DesktopLanRoute lan,Network reverse,String windows,String phone,String origin,long epoch){
      this.lan=lan;this.reverse=reverse;this.windows=windows;this.phone=phone;this.origin=origin;this.epoch=epoch;
    }
    boolean isLan(){return lan!=null;}
    boolean current(){
      if(!visible||epoch!=authorityEpoch.get()||!pairingCurrent()||!windows.equals(sessionWindows)||!phone.equals(sessionPhone)||!origin.equals(sessionOrigin))return false;
      return isLan()?ControlPrivateVpn.desktopLanCurrent(WindowsRemoteActivity.this,lan,windows,phone):
        reverse!=null&&reverse.equals(activeNetwork());
    }
    String label(){return isLan()?"Verified private LAN":"Pinned secure WSS";}
  }
  private record InventoryReceipt(DisplayRoute route,JSONObject body){}
  private InventoryReceipt acquireDisplayInventory(String windows,String phone,String origin,long epoch,boolean preferReverse)throws Exception{
    java.util.function.BooleanSupplier permit=()->visible&&epoch==authorityEpoch.get()&&pairingCurrent();
    if(!permit.getAsBoolean())throw new IOException("Original desktop authority changed");
    Exception lanFailure=null,reverseFailure=null;
    if(preferReverse&&activeNetwork()!=null){
      try{return readReverseInventory(windows,phone,origin,epoch);}
      catch(Exception unavailable){reverseFailure=unavailable;}
    }
    if(!permit.getAsBoolean())throw new IOException("Original desktop authority changed");
    try{
      ControlPrivateVpn.DesktopLanRoute lan=ControlPrivateVpn.reviewDesktopLan(this,origin,windows,phone,permit);
      if(lan!=null){
        DisplayRoute route=new DisplayRoute(lan,null,windows,phone,origin,epoch);
        if(!route.current())throw new IOException("Original desktop LAN changed");
        JSONObject receipt=ControlPrivateVpn.desktopLanInventory(this,lan,windows,phone,route::current);
        if(receipt.getInt("status")!=200||!route.current())throw new IOException("Original desktop LAN inventory unavailable");
        return new InventoryReceipt(route,receipt.getJSONObject("body"));
      }
    }catch(Exception unavailable){lanFailure=unavailable;}
    // Inventory is a read, not a possibly executed input. It may independently
    // use the other existing authenticated route before a fresh stream opens.
    if(!permit.getAsBoolean())throw new IOException("Original desktop authority changed");
    if(preferReverse&&reverseFailure!=null)throw reverseFailure;
    if(activeNetwork()!=null)return readReverseInventory(windows,phone,origin,epoch);
    throw lanFailure==null?new IOException("No verified private LAN or pinned WSS"):lanFailure;
  }
  private InventoryReceipt readReverseInventory(String windows,String phone,String origin,long epoch)throws Exception{
    Network network=activeNetwork();
    if(network==null)throw new IOException("No pinned secure WSS");
    DisplayRoute route=new DisplayRoute(null,network,windows,phone,origin,epoch);
    if(!route.current())throw new IOException("Original secure WSS changed");
    JSONObject receipt=WindowsReverseRpc.requestWindows(this,"GET","/api/v1/monitors",windows,null);
    if(receipt.getInt("status")!=200||!route.current())throw new IOException("Original secure inventory unavailable");
    return new InventoryReceipt(route,receipt.getJSONObject("body"));
  }
  private void loadMonitors(){
    if(!visible)return;
    generation++;stopCurrent();admittedRoute=null;selectionRequired=false;explicitReconnectRequired=false;
    String windows=savedPc(),phone=savedPhone(),origin=savedOrigin();
    if(!sessionWindows.isEmpty()&&(!windows.equals(sessionWindows)||!phone.equals(sessionPhone)||!origin.equals(sessionOrigin))){
      selectedMonitor=null;viewContinuity.resetIdentity();
    }else viewContinuity.reprobe();
    sessionWindows=windows;sessionPhone=phone;sessionOrigin=origin;preferReverseForNextInventory=false;retry.reset();
    maintainSession();
  }
  private void maintainSession(){
    if(!visible)return;
    if(explicitReconnectRequired||!originalPairingCurrent()||!agentPrefs.getBoolean(AgentService.PREF_REMOTE_ENABLED,false)){
      if(current!=null)stopCurrent();explicitReconnectRequired=true;
      note("Pairing or remote access changed. Reconnect explicitly after authorizing access.");
      return;
    }
    if(!AgentService.running){if(current!=null)stopCurrent();note("Waiting for the existing authorized phone remote service…");return;}
    Connection c=current;
    if(c!=null){
      long now=SystemClock.elapsedRealtime();
      if(!c.valid()||!DesktopReconnectPolicy.fresh(now,c.lastFrameAt,c.openedAt)){
        c.terminate("Display interrupted. Restoring the authenticated connection…");
      }
      return;
    }
    if(selectionRequired||inventoryActive)return;
    if(activeNetwork()==null&&!ControlPrivateVpn.desktopLanPossible(this,sessionOrigin,sessionWindows,sessionPhone)){
      note("Waiting for the original verified LAN or pinned secure connection…");return;
    }
    if(retry.ready(SystemClock.elapsedRealtime()))refreshMonitors();
  }
  private void refreshMonitors(){
    if(!visible||inventoryActive||!pairingCurrent())return;
    int ticket=++generation;stopCurrent();admittedRoute=null;monitors.clear();selector.setAdapter(null);
    String windows=sessionWindows,phone=sessionPhone,origin=sessionOrigin;
    long epoch=authorityEpoch.get();
    boolean preferReverse=preferReverseForNextInventory;
    inventoryActive=true;
    note("Verifying paired Windows and reading its displays…");
    inventory.execute(()->{
      try{
        InventoryReceipt receipt=acquireDisplayInventory(windows,phone,origin,epoch,preferReverse);
        DisplayRoute route=receipt.route();
        JSONArray items=receipt.body().getJSONArray("items");
        if(items.length()<1||items.length()>17)throw new IOException("Invalid monitor inventory");
        ArrayList<Monitor> found=new ArrayList<>();java.util.HashSet<Integer> ids=new java.util.HashSet<>();
        for(int i=0;i<items.length();i++){
          Monitor m=new Monitor(items.getJSONObject(i));
          if(!ids.add(m.index))throw new IOException("Duplicate monitor identity");
          found.add(m);
        }
        ui.post(()->{
          if(!visible||generation!=ticket||!route.current()){
            inventoryActive=false;return;
          }
          admittedRoute=route;
          monitors.addAll(found);ArrayList<String> names=new ArrayList<>();int chosen=-1,primary=0;
          names.add("Select a display");
          for(int i=0;i<found.size();i++){
            Monitor m=found.get(i);names.add(m.label());if(m.index==1)primary=i;
            if(selectedMonitor!=null&&selectedMonitor.same(m))chosen=i;
          }
          if(selectedMonitor==null)chosen=primary;
          ArrayAdapter<String> adapter=new ArrayAdapter<>(this,android.R.layout.simple_spinner_item,names);
          adapter.setDropDownViewResource(android.R.layout.simple_spinner_dropdown_item);
          selector.setAdapter(adapter);selector.setSelection(chosen+1);
          inventoryActive=false;
          if(chosen<0){
            selectionRequired=true;
            note("The previous display changed. Select the intended monitor.");
            return;
          }
          selectedMonitor=found.get(chosen);
          open(selectedMonitor);
        });
      }catch(Exception error){ui.post(()->{
        inventoryActive=false;
        if(visible&&generation==ticket){
          retry.failed(SystemClock.elapsedRealtime());
          note("Windows display inventory unavailable. Retrying the secure link…");
        }
      });}
    });
  }
  private void open(Monitor monitor){
    if(!visible||!pairingCurrent())return;
    Connection existing=current;
    if(existing!=null&&existing.valid()&&existing.monitor.same(monitor))return;
    stopCurrent();
    DisplayRoute route=admittedRoute;
    selectedMonitor=monitor;
    if(route==null||!route.current()){admittedRoute=null;note("Rechecking the original paired display route…");maintainSession();return;}
    Connection connection=new Connection(monitor,route,sessionWindows,sessionPhone,viewContinuity.nextAttempt());
    current=connection;note("Opening "+monitor.label()+" · "+route.label()+"…");
    Thread reader=new Thread(connection::read,"asterion-native-desktop");reader.setDaemon(true);reader.start();
  }

  private static final class Monitor {
    final int index,left,top,width,height;
    Monitor(JSONObject row)throws Exception{
      if(row.length()!=5)throw new IOException("Invalid monitor receipt");
      index=exact(row,"index");left=exact(row,"left");top=exact(row,"top");
      width=exact(row,"width");height=exact(row,"height");
      if(index<0||index>16||width<1||height<1||width>16384||height>16384||(long)width*height>32_000_000L)
        throw new IOException("Monitor extent is not supported");
    }
    static int exact(JSONObject row,String field)throws Exception{
      Object value=row.get(field);if(!(value instanceof Integer))throw new IOException("Invalid monitor geometry");
      return (Integer)value;
    }
    JSONObject json()throws Exception{return new JSONObject().put("index",index).put("left",left).put("top",top)
      .put("width",width).put("height",height);}
    boolean same(Monitor m){return index==m.index&&left==m.left&&top==m.top&&width==m.width&&height==m.height;}
    boolean matches(JSONObject other)throws Exception{return same(new Monitor(other));}
    String label(){return (index==0?"All displays":"Display "+index)+" · "+width+" × "+height;}
  }
  private static final class FrameData {
    final long id,received;final Bitmap bitmap;final DesktopCursorFrame.Position cursor;
    FrameData(long id,Bitmap bitmap,DesktopCursorFrame.Position cursor){this.id=id;this.bitmap=bitmap;this.cursor=cursor;received=SystemClock.elapsedRealtime();}
  }

  private final class Connection {
    final Monitor monitor;final DisplayRoute route;final Network network;final String windows,phone,viewAttempt;
    final AtomicReference<FrameData> latest=new AtomicReference<>();
    final AtomicBoolean rendering=new AtomicBoolean(false);
    final ExecutorService writer=Executors.newSingleThreadExecutor(r->{Thread t=new Thread(r,"asterion-desktop-input");t.setDaemon(true);return t;});
    volatile Socket socket;
    volatile OutputStream output;
    volatile boolean closed=false;
    volatile String pending=null;
    volatile DesktopTextDraft pendingDraft;
    volatile String pendingTextDigest;volatile long pendingTextBytes,pendingTextCharacters;
    volatile boolean pendingClipboard;
    volatile long pendingFrameId,afterInputFloor;
    volatile boolean waitingPostInput;
    boolean bound=false,postInputFrame=false;volatile boolean textStream=false,clipboardWrite=false,cursorFrame=false;long lastSequence=0;
    final long openedAt=SystemClock.elapsedRealtime();
    volatile long lastFrameAt=0;
    volatile double decodeScreenScale=0;
    Connection(Monitor monitor,DisplayRoute route,String windows,String phone,String viewAttempt){
      this.monitor=monitor;this.route=route;this.network=route.reverse;this.windows=windows;this.phone=phone;this.viewAttempt=viewAttempt;
    }
    boolean valid(){
      return !closed&&visible&&current==this&&route.current()&&
        windows.length()>=32&&phone.length()>=32&&windows.equals(savedPc())&&phone.equals(savedPhone())&&remoteEnabled();
    }
    void close(){
      closed=true;writer.shutdownNow();
      Socket s=socket;if(s!=null)try{s.close();}catch(IOException ignored){}
      synchronized(latest){
        FrameData unshown=latest.getAndSet(null);if(unshown!=null)unshown.bitmap.recycle();
      }
    }
    private final class ContinuityUpgradeRefused extends IOException{
      ContinuityUpgradeRefused(IOException cause){super("Desktop view continuity upgrade unavailable",cause);}
    }
    Socket dial()throws Exception{
      if(route.isLan()){
        Socket opened=ControlPrivateVpn.openDesktopLanSocket(WindowsRemoteActivity.this,route.lan,windows,phone,this::valid,openedSocket->socket=openedSocket);
        socket=opened;
        try{
          if(!valid())throw new IOException("Original native LAN changed");
          PhoneDirectMcp.handshakePairedDesktopLan(opened,route.lan.authority());
          if(!valid())throw new IOException("Original native LAN changed");
          return opened;
        }catch(Exception failure){try{opened.close();}catch(IOException ignored){}throw failure;}
      }
      boolean offer=viewContinuity.offer(viewAttempt);
      try{return dialRoute(offer);}
      catch(ContinuityUpgradeRefused unavailable){
        // Compatibility with old ingress is only allowed before the initial
        // worker request or any input. A known new relay never falls back.
        if(!valid()||!viewContinuity.mayFallbackBeforeInitial(viewAttempt))throw unavailable;
        SSLSocket legacy=dialRoute(false);
        if(valid())viewContinuity.negotiated(viewAttempt,false);
        return legacy;
      }
    }
    SSLSocket dialRoute(boolean offer)throws Exception{
      CellularEndpoint endpoint=CellularEndpoint.load(WindowsRemoteActivity.this);
      IOException failure=null;
      for(InetAddress address:endpoint.addresses(network)){
        if(!valid())throw new IOException("Remote session changed");
        Socket plain=null;SSLSocket tls=null;
        try{
          plain=network.getSocketFactory().createSocket();socket=plain;
          if(!valid())throw new IOException("Remote session changed");
          plain.setTcpNoDelay(true);plain.connect(new InetSocketAddress(address,endpoint.port),4000);
          tls=(SSLSocket)endpoint.factory.createSocket(plain,endpoint.host,endpoint.port,true);
          socket=tls;if(!valid())throw new IOException("Remote session changed");
          SSLParameters parameters=tls.getSSLParameters();parameters.setEndpointIdentificationAlgorithm("HTTPS");tls.setSSLParameters(parameters);
          tls.setSoTimeout(6000);tls.startHandshake();
          if(!valid())throw new IOException("Remote session changed");
          if(offer){
            boolean supported;
            try{supported=PhoneDirectMcp.handshakeDesktop(tls,phone,endpoint.authority(),viewAttempt);}
            catch(IOException refused){throw new ContinuityUpgradeRefused(refused);}
            if(!valid())throw new IOException("Remote session changed");
            viewContinuity.negotiated(viewAttempt,supported);
          }else PhoneDirectMcp.handshake(tls,phone,endpoint.authority(),"/phone/desktop");
          return tls;
        }catch(IOException error){
          failure=error;
          if(tls!=null)try{tls.close();}catch(IOException ignored){}
          if(plain!=null)try{plain.close();}catch(IOException ignored){}
          if(error instanceof ContinuityUpgradeRefused)throw error;
        }
      }
      throw failure==null?new IOException("No owner endpoint route"):failure;
    }
    void sendJson(JSONObject value)throws Exception{
      byte[] raw=value.toString().getBytes(StandardCharsets.UTF_8);
      if(raw.length>DesktopTextDraft.MAX_WIRE_BYTES||!valid()||output==null)throw new IOException("Desktop session unavailable");
      PhoneDirectMcp.writeMasked(output,1,raw);
    }
    void read(){
      String reason="Secure display disconnected. Reconnect for a fresh screen.";
      try(Socket stream=dial()){
        if(!valid())return;
        output=stream.getOutputStream();
        sendJson(new JSONObject().put("token",windows).put("monitor",monitor.index).put("fps",10)
          .put("monitor_binding",monitor.json()));
        InputStream input=stream.getInputStream();
        while(valid()){
          PhoneDirectMcp.Frame frame=PhoneDirectMcp.readFrame(input);
          if(!valid())break;
          if(frame.opcode==8)break;
          if(frame.opcode==9){PhoneDirectMcp.writeMasked(output,10,frame.payload);continue;}
          if(frame.opcode==10)continue;
          if(frame.opcode==1){
            JSONObject event=new JSONObject(new String(frame.payload,StandardCharsets.UTF_8));
            String type=event.optString("type","");
            if("stream_binding".equals(type)&&!bound&&monitor.matches(event.getJSONObject("monitor"))){bound=true;textStream=event.optBoolean("text_stream_v1",false);clipboardWrite=textStream&&Boolean.TRUE.equals(event.opt("clipboard_write_v1"));postInputFrame=Boolean.TRUE.equals(event.opt("post_input_frame_v1"));cursorFrame=Boolean.TRUE.equals(event.opt("cursor_frame_v1"));ui.post(()->refreshQuickComposer());continue;}
            if("input_ack".equals(type)){
              String id=event.getString("id");Object ok=event.opt("ok");
              if(!(ok instanceof Boolean)||!id.equals(pending))throw new IOException("Unmatched input acknowledgement");
              final boolean clipboard=pendingClipboard;
              final boolean applied=(Boolean)ok&&(!textStream||pendingDraft==null||(pendingTextDigest!=null&&pendingTextDigest.equals(event.optString("text_sha256"))&&pendingTextBytes==event.optLong("text_bytes",-1)&&pendingTextCharacters==event.optLong("requested_characters",-1)))&&
                (!clipboard||pendingDraft!=null&&Boolean.TRUE.equals(event.opt("clipboard_write_admitted"))&&Boolean.FALSE.equals(event.opt("clipboard_readback_verified"))&&pendingDraft.value.length()==event.optLong("clipboard_utf16_units",-1));
              if(applied){
                // The worker floor is ordered with the wire frames. It does
                // not say the client has displayed any post-acknowledgement pixels.
                Object floor=event.opt("after_frame_id");
                if(postInputFrame&&(!(floor instanceof Integer||floor instanceof Long)||((Number)floor).longValue()!=lastSequence||lastSequence<pendingFrameId))
                  throw new IOException("Unbound post-input frame receipt");
                afterInputFloor=lastSequence;waitingPostInput=true;
              }
              ui.post(()->{
                if(current!=this||!id.equals(pending))return;
                pending=null;pendingTextDigest=null;pendingTextBytes=0;pendingTextCharacters=0;pendingClipboard=false;
                DesktopTextDraft submitted=pendingDraft;pendingDraft=null;
                if(applied){
                  if(!clipboard&&submitted!=null&&submitted.consume(quickText.getText(),draftRevision,true))
                    quickText.setText("");
                  gestureStart=null;
                  note((clipboard?"Windows accepted clipboard write · paste explicitly; draft retained":(submitted==null?"Input":"Text")+" acknowledged by Windows")+" · waiting for refreshed display");
                  if(clipboard)android.widget.Toast.makeText(WindowsRemoteActivity.this,"Windows accepted the clipboard write. Draft retained; paste explicitly.",android.widget.Toast.LENGTH_LONG).show();
                  if(displayed!=null&&displayed.id>afterInputFloor){waitingPostInput=false;note("Live · "+monitor.label()+" · "+route.label());}
                }else {uncertainInput=true;terminate("Input not confirmed. Draft retained; inspect Windows before retrying.");}
                refreshQuickComposer();
              });continue;
            }
            if("error".equals(type)){reason="Windows display or input changed. Reconnect to verify the current screen.";break;}
            throw new IOException("Invalid native display receipt");
          }
          if(frame.opcode!=2||!bound||frame.payload.length<12||frame.payload.length>4_000_008)
            throw new IOException("Invalid native display frame");
          long sequence=ByteBuffer.wrap(frame.payload,0,8).getLong();
          if(sequence<=lastSequence)throw new IOException("Non-current desktop frame");
          DesktopCursorFrame.Position cursor=cursorFrame?DesktopCursorFrame.parse(frame.payload,8,monitor.width,monitor.height):null;
          BitmapFactory.Options options=new BitmapFactory.Options();options.inJustDecodeBounds=true;
          BitmapFactory.decodeByteArray(frame.payload,8,frame.payload.length-8,options);
          if(options.outWidth!=monitor.width||options.outHeight!=monitor.height)throw new IOException("Monitor geometry changed");
          options.inJustDecodeBounds=false;
          options.inSampleSize=DesktopViewport.decodeSample(monitor.width,monitor.height,
              decodeScreenScale,Runtime.getRuntime().maxMemory());
          Bitmap pixels=BitmapFactory.decodeByteArray(frame.payload,8,frame.payload.length-8,options);
          if(pixels==null)throw new IOException("Desktop pixels could not be decoded");
          pixels.setDensity(Bitmap.DENSITY_NONE);
          lastSequence=sequence;
          FrameData frameData=new FrameData(sequence,pixels,cursor);
          synchronized(latest){
            if(closed||!valid()){pixels.recycle();break;}
            FrameData previous=latest.getAndSet(frameData);
            if(previous!=null)previous.bitmap.recycle();
            lastFrameAt=frameData.received;
            if(rendering.compareAndSet(false,true))ui.post(this::render);
          }
        }
      }catch(Exception error){/* No raw credentials, addresses or worker details in the interface. */}
      finally{
        close();
        final String detail=pending==null?reason:"Input outcome unknown. Reconnect and inspect the screen; no action was replayed.";
        ui.post(()->{if(current==this)terminate(detail);});
      }
    }
    void render(){
      FrameData frame=latest.getAndSet(null);
      if(frame!=null){
        if(valid()){
          boolean first=displayed==null;displayed=frame;image.setImageBitmap(frame.bitmap);
          updateViewport();refreshQuickComposer();
          if(first){retry.reset();note("Live · "+monitor.label()+" · "+route.label());}
          if(waitingPostInput&&pending==null&&frame.id>afterInputFloor){waitingPostInput=false;note("Live · "+monitor.label()+" · "+route.label());}
        }else frame.bitmap.recycle();
      }
      rendering.set(false);
      if(latest.get()!=null&&rendering.compareAndSet(false,true))ui.post(this::render);
    }
    void terminate(String reason){
      if(current!=this)return;
      // A failed stream is never reused. A later fresh view may admit the
      // alternate route, but may not replay any uncertain input.
      preferReverseForNextInventory=route.isLan();
      stopCurrent();retry.failed(SystemClock.elapsedRealtime());note(reason);
    }
    private JSONObject textEnvelope(String id,long frame,JSONObject payload)throws Exception{
      return new JSONObject().put("type","input").put("id",id).put("frame_id",frame).put("payload",payload.put("monitor",monitor.index));
    }
    void dispatchTextStream(DesktopTextDraft draft,long frame,long received)throws Exception{
      dispatchTextStream(draft,frame,received,false);
    }
    private JSONObject scopedTextPayload(JSONObject payload,boolean clipboard,String scope)throws Exception{
      return clipboard?payload.put("purpose","clipboard").put("scope_pin",scope):payload;
    }
    private String clipboardScope(String id)throws Exception{
      return NexusLibraryProtocol.hash(("desktop-clipboard-write/1\0"+id+"\0"+
        NexusLibraryProtocol.hash(phone.getBytes(StandardCharsets.UTF_8))+"\0"+
        NexusLibraryProtocol.hash(windows.getBytes(StandardCharsets.UTF_8))).getBytes(StandardCharsets.UTF_8));
    }
    void dispatchTextStream(DesktopTextDraft draft,long frame,long received,boolean clipboard)throws Exception{
      PreparedDraft prepared=currentPreparedDraft();
      if(prepared==null||prepared.draft()!=draft)throw new IOException("Exact original text preparation unavailable");
      DesktopUtf8Draft.Extent extent=prepared.extent();
      if(clipboard&&(!clipboardWrite||extent.containsNul()))throw new IOException("Clipboard text unavailable");
      if(!valid()||output==null||pending!=null||!textStream||frame<=afterInputFloor||SystemClock.elapsedRealtime()-received>1800)
        throw new IOException("Current display and previous acknowledgement required");
      String id=UUID.randomUUID().toString().replace("-","");
      String scope=clipboard?clipboardScope(id):"";
      pendingTextDigest=extent.sha256();pendingTextBytes=extent.bytes();pendingTextCharacters=extent.characters();
      pendingDraft=draft;pendingClipboard=clipboard;uncertainInput=false;pendingFrameId=frame;pending=id;
      note(clipboard?"Staging exact Windows clipboard text…":"Staging exact Unicode text…");refreshQuickComposer();
      writer.execute(()->{
        try{
          // Extent/hash were established locally before the owner's input
          // confirmation. Bind the original fresh focus immediately rather
          // than encoding a potentially huge draft after the click.
          if(!id.equals(pending)||SystemClock.elapsedRealtime()-received>1800)throw new IOException("Displayed frame expired");
          sendJson(textEnvelope(id,frame,scopedTextPayload(new JSONObject().put("action","text_stage").put("bytes",extent.bytes()).put("sha256",extent.sha256()),clipboard,scope)));
          int[] sequence={0};
          DesktopUtf8Draft.stream(draft.value,()->valid()&&id.equals(pending),(bytes,count)->{
            String chunk=android.util.Base64.encodeToString(bytes,0,count,android.util.Base64.NO_WRAP);
            sendJson(textEnvelope(id,frame,scopedTextPayload(new JSONObject().put("action","text_part").put("sequence",sequence[0]++).put("data",chunk),clipboard,scope)));
          });
          FrameData latestShown=displayed;
          if(latestShown==null||!valid()||!id.equals(pending)||latestShown.id<=afterInputFloor||SystemClock.elapsedRealtime()-latestShown.received>1800)
            throw new IOException("No current display to apply staged text");
          pendingFrameId=latestShown.id;sendJson(textEnvelope(id,latestShown.id,scopedTextPayload(new JSONObject().put("action","text_apply"),clipboard,scope)));
        }catch(Exception error){ui.post(()->terminate("Text input not confirmed. Draft retained; inspect Windows before retrying."));}
      });
      ui.postDelayed(()->{if(current==this&&id.equals(pending))terminate("Input outcome unknown. Draft retained. Inspect the screen; no replay.");},draft.ackTimeout());
    }
    void dispatch(JSONObject payload,long frameId,long received)throws Exception{
      dispatch(payload,frameId,received,null);
    }
    void dispatch(JSONObject payload,long frameId,long received,DesktopTextDraft draft)throws Exception{
      if(!valid()||output==null||pending!=null||frameId<=afterInputFloor||SystemClock.elapsedRealtime()-received>1800)
        throw new IOException("Current display and previous acknowledgement required");
      String id=UUID.randomUUID().toString().replace("-","");
      JSONObject request=new JSONObject().put("type","input").put("id",id).put("frame_id",frameId)
        .put("payload",payload.put("monitor",monitor.index));
      pendingDraft=draft;pendingClipboard=false;uncertainInput=false;pendingFrameId=frameId;pending=id;
      note(draft==null?"Applying input…":"Sending text · awaiting Windows acknowledgement…");
      refreshQuickComposer();
      writer.execute(()->{
        try{
          if(!id.equals(pending)||SystemClock.elapsedRealtime()-received>1800)throw new IOException("Displayed frame expired");
          sendJson(request);
        }catch(Exception error){ui.post(()->terminate("Input not confirmed. Reconnect; no replay."));}
      });
      ui.postDelayed(()->{if(current==this&&id.equals(pending))terminate("Input outcome unknown. Draft retained. Inspect the screen; no replay.");},draft==null?7000:draft.ackTimeout());
    }
  }

  private boolean fresh(){
    Connection c=current;return c!=null&&c.valid()&&displayed!=null&&displayed.id>c.afterInputFloor&&SystemClock.elapsedRealtime()-displayed.received<=1800;
  }
  private int[] point(MotionEvent event){
    Connection c=current;FrameData f=displayed;
    if(c==null||f==null)return null;
    return viewport.point(event.getX(),event.getY(),c.monitor.width,c.monitor.height);
  }
  private void updateViewport(){
    if(image==null)return;
    FrameData f=displayed;
    Connection c=current;
    if(c!=null&&f!=null&&image.getDrawable()!=null){
      // Geometry belongs to the physical monitor, not to an intermediate
      // JPEG sample; changing decode resolution must never reset a pinch/pan
      // or alter a pointer target.
      viewport.configure(image.getWidth(),image.getHeight(),c.monitor.width,c.monitor.height);
      c.decodeScreenScale=viewport.scale();
      Matrix matrix=new Matrix();
      matrix.setScale((float)viewport.sampledScaleX(f.bitmap.getWidth()),
                      (float)viewport.sampledScaleY(f.bitmap.getHeight()));
      matrix.postTranslate((float)viewport.left(),(float)viewport.top());image.setImageMatrix(matrix);
    }
    if(zoomLabel!=null){
      String hint=tapMode==DesktopPointerGesture.PRECISION?"Swipe to aim · tap to click":
        tapMode==DesktopPointerGesture.WHEEL?"Swipe on the pane to scroll":
        tapMode==DesktopPointerGesture.HOVER?"Tap where the pointer should hover":"Pinch / two-finger pan";
      zoomLabel.setText(Math.round(viewport.zoom*100)+"% · "+hint);
    }
    image.invalidate();
  }
  private void drawWindowsCursor(android.graphics.Canvas canvas){
    FrameData frame=displayed;Connection c=current;
    // Rendering never performs network/authority queries on the UI hot path.
    // Actual dispatch still uses fresh() and the worker's exact checks.
    if(!visible||c==null||c.closed||frame==null||!viewport.ready()||frame.id<=c.afterInputFloor||
      SystemClock.elapsedRealtime()-frame.received>1800)return;
    if(frame.cursor!=null)drawCursorMark(canvas,frame.cursor,false);
    if(gestureStart!=null&&gestureMode==DesktopPointerGesture.PRECISION&&precisionTarget!=null)
      drawCursorMark(canvas,precisionTarget,true);
  }
  private void drawCursorMark(android.graphics.Canvas canvas,DesktopCursorFrame.Position point,boolean target){
    float x=(float)(viewport.left()+point.x()*viewport.scale()),y=(float)(viewport.top()+point.y()*viewport.scale());
    float r=dp(target?9:6);
    cursorPaint.setStyle(android.graphics.Paint.Style.STROKE);
    cursorPaint.setStrokeWidth(dp(4));cursorPaint.setColor(0xE0202020);
    canvas.drawCircle(x,y,r,cursorPaint);
    cursorPaint.setStrokeWidth(dp(2));cursorPaint.setColor(target?DesignSystem.PURPLE:0xFFFFFFFF);
    canvas.drawCircle(x,y,r,cursorPaint);
    if(!target){canvas.drawLine(x-r-dp(3),y,x+r+dp(3),y,cursorPaint);canvas.drawLine(x,y-r-dp(3),x,y+r+dp(3),cursorPaint);}
  }
  private DesktopCursorFrame.Position precisionTarget(MotionEvent event,Connection connection){
    if(gestureStart==null||connection==null)return null;
    DesktopCursorFrame.Position target=DesktopCursorFrame.target(new DesktopCursorFrame.Position(gestureStart[0],gestureStart[1]),
      event.getX()-gestureX,event.getY()-gestureY,precisionScale,connection.monitor.width,connection.monitor.height);
    if(target==null||connection.monitor.index!=0)return target;
    long x=(long)connection.monitor.left+target.x(),y=(long)connection.monitor.top+target.y();
    for(Monitor physical:monitors)if(physical.index!=0&&x>=physical.left&&x<(long)physical.left+physical.width&&
      y>=physical.top&&y<(long)physical.top+physical.height)return target;
    return null; // A virtual-desktop gap is not a Windows pointer target.
  }
  private void readPinch(MotionEvent e,boolean apply){
    if(e.getPointerCount()!=2){pinchSpan=0;return;}
    float x=(e.getX(0)+e.getX(1))/2,y=(e.getY(0)+e.getY(1))/2;
    float span=(float)Math.hypot(e.getX(0)-e.getX(1),e.getY(0)-e.getY(1));
    if(apply&&pinchSpan>dp(4)&&span>dp(4)&&fresh()){
      viewport.transform(pinchX,pinchY,x,y,span/pinchSpan);updateViewport();
    }
    pinchX=x;pinchY=y;pinchSpan=span;
  }
  private boolean touch(View view,MotionEvent event){
    int eventType=event.getActionMasked();
    if(eventType==MotionEvent.ACTION_CANCEL){gestureStart=null;multiTouch=false;pinchSpan=0;image.invalidate();return true;}
    if(eventType==MotionEvent.ACTION_POINTER_DOWN){
      multiTouch=true;gestureStart=null;image.invalidate();readPinch(event,false);return true;
    }
    if(multiTouch||event.getPointerCount()>1){
      gestureStart=null;
      if(eventType==MotionEvent.ACTION_MOVE)readPinch(event,true);
      if(eventType==MotionEvent.ACTION_POINTER_UP)pinchSpan=0;
      if(eventType==MotionEvent.ACTION_UP){multiTouch=false;pinchSpan=0;}
      return true;
    }
    if(eventType==MotionEvent.ACTION_DOWN){
      if(!fresh()||current.pending!=null){gestureStart=null;return true;}
      gestureFrame=displayed.id;gestureTime=displayed.received;
      gestureX=event.getX();gestureY=event.getY();gestureMode=tapMode;
      if(gestureMode==DesktopPointerGesture.PRECISION){
        DesktopCursorFrame.Position cursor=displayed.cursor;
        if(!current.cursorFrame||cursor==null){
          gestureStart=null;note("Actual Windows pointer unavailable in this display. Use direct touch or reconnect an updated worker.");return true;
        }
        gestureStart=new int[]{cursor.x(),cursor.y()};precisionScale=viewport.scale();
        precisionMoved=false;precisionTarget=cursor;image.invalidate();
      }else gestureStart=point(event);
      return true;
    }
    if(eventType==MotionEvent.ACTION_MOVE&&gestureMode==DesktopPointerGesture.PRECISION&&gestureStart!=null){
      precisionMoved|=Math.hypot(event.getX()-gestureX,event.getY()-gestureY)>dp(9);
      precisionTarget=precisionTarget(event,current);image.invalidate();return true;
    }
    if(event.getActionMasked()==MotionEvent.ACTION_UP){
      int[] start=gestureStart;
      if(gestureMode==DesktopPointerGesture.PRECISION&&start!=null){
        Connection c=current;FrameData frame=displayed;
        DesktopCursorFrame.Position target=precisionTarget(event,c);
        boolean moved=precisionMoved||Math.hypot(event.getX()-gestureX,event.getY()-gestureY)>dp(9);
        gestureStart=null;image.invalidate();
        if(!fresh()||c==null||frame==null||target==null||frame.cursor==null||
          frame.cursor.x()!=start[0]||frame.cursor.y()!=start[1]){
          note("Original Windows pointer changed. Aim again on the current screen.");return true;
        }
        try{
          // A longer owner swipe may use a fresh frame only after that frame
          // independently observes the exact same original cursor position.
          JSONObject payload=new JSONObject().put("action",moved?"move":"click")
            .put("x",moved?target.x():start[0]).put("y",moved?target.y():start[1])
            .put("expected_cursor",new JSONObject().put("x",start[0]).put("y",start[1]));
          c.dispatch(payload,frame.id,frame.received);
        }catch(Exception e){note("Wait for the current pointer and confirmed previous input.");}
        view.performClick();return true;
      }
      gestureStart=null;image.invalidate();
      int[] end=point(event);
      if(start==null||!fresh()||SystemClock.elapsedRealtime()-gestureTime>1800)return true;
      DesktopPointerGesture.Command command=DesktopPointerGesture.finish(gestureMode,start,end,
        event.getX()-gestureX,event.getY()-gestureY,getResources().getDisplayMetrics().density);
      if(command==null)return true;
      try{
        JSONObject p=new JSONObject().put("action",command.action()).put("x",command.x()).put("y",command.y());
        if("drag".equals(command.action()))p.put("to_x",command.toX()).put("to_y",command.toY()).put("seconds",.25);
        if("scroll".equals(command.action()))p.put("amount",command.amount());
        current.dispatch(p,gestureFrame,gestureTime);
      }catch(Exception e){note("Wait for a current screen and confirmed previous input.");}
      view.performClick();return true;
    }
    return true;
  }
  private void action(JSONObject payload){
    try{
      if(!fresh())throw new IOException("No fresh frame");
      current.dispatch(payload,displayed.id,displayed.received);
    }catch(Exception e){note("Wait for a current screen and confirmed previous input.");}
  }
  private void scroll(int amount){
    try{
      Connection c=current;if(c==null)return;
      int[] focus=viewport.point(image.getWidth()/2f,image.getHeight()/2f,c.monitor.width,c.monitor.height);
      if(focus==null){note("Wait for a current screen before scrolling.");return;}
      action(new JSONObject().put("action","scroll").put("amount",amount)
        .put("x",focus[0]).put("y",focus[1]));
    }catch(Exception ignored){}
  }
  private void key(String mode,String... values){
    try{
      JSONArray keys=new JSONArray();for(String value:values)keys.put(value);
      action(new JSONObject().put("action",mode).put("keys",keys));
    }catch(Exception ignored){}
  }
  private void showKeyboard(){
    final Connection original=current;
    if(!fresh()||original==null||original.pending!=null){
      note("Wait for a current screen and confirmed previous input.");return;
    }
    LinearLayout panel=DesignSystem.vertical(this);panel.setPadding(dp(18),dp(10),dp(18),dp(10));
    panel.addView(label("Select modifiers and the physical Windows key. Literal text and symbols use Quick Input.",13,DesignSystem.MUTED));
    LinearLayout toggles=row();
    android.widget.CheckBox[] modifiers=new android.widget.CheckBox[DesktopKeyChord.MODIFIERS.size()];
    for(int i=0;i<modifiers.length;i++){
      android.widget.CheckBox check=new android.widget.CheckBox(this);check.setText(DesktopKeyChord.LABELS.get(i));check.setTextColor(DesignSystem.TEXT);
      modifiers[i]=check;toggles.addView(check,new LinearLayout.LayoutParams(0,-2,1));
    }
    panel.addView(toggles);
    Spinner choose=new Spinner(this);
    java.util.List<String> labels=new ArrayList<>();
    for(String key:DesktopKeyChord.KEYS)labels.add(DesktopKeyChord.label(key));
    ArrayAdapter<String> adapter=new ArrayAdapter<>(this,android.R.layout.simple_spinner_item,labels);
    adapter.setDropDownViewResource(android.R.layout.simple_spinner_dropdown_item);
    choose.setAdapter(adapter);panel.addView(choose,new LinearLayout.LayoutParams(-1,dp(52)));
    TextView preview=label("Enter",15,DesignSystem.TEXT);preview.setPadding(0,dp(10),0,dp(10));panel.addView(preview);
    java.util.function.Supplier<String[]> selection=()->{
      boolean[] checked=new boolean[modifiers.length];
      for(int i=0;i<checked.length;i++)checked[i]=modifiers[i].isChecked();
      int position=choose.getSelectedItemPosition();
      return DesktopKeyChord.keys(checked,DesktopKeyChord.KEYS.get(Math.max(0,position)));
    };
    Runnable update=()->{
      java.util.List<String> names=new ArrayList<>();
      for(String key:selection.get())names.add(DesktopKeyChord.label(key));
      preview.setText(String.join(" + ",names));
    };
    for(android.widget.CheckBox modifier:modifiers)modifier.setOnCheckedChangeListener((control,checked)->update.run());
    choose.setOnItemSelectedListener(new AdapterView.OnItemSelectedListener(){
      public void onNothingSelected(AdapterView<?> v){}
      public void onItemSelected(AdapterView<?> v,View row,int position,long item){update.run();}
    });
    new android.app.AlertDialog.Builder(this).setTitle("Windows keyboard").setView(panel)
      .setPositiveButton("Send key",(dialog,which)->{
        // A dialog opened on an old connection cannot send a chord through
        // a successor view. The ordinary frame admission remains mandatory.
        if(current!=original||!fresh()||original.pending!=null){
          note("Display changed. Reopen the keyboard on a fresh Windows screen.");return;
        }
        try{String[] chord=selection.get();key(chord.length==1?"press":"hotkey",chord);}
        catch(Exception unavailable){note("No Windows keyboard action sent.");}
      }).setNegativeButton("Cancel",null).show();
  }
  private void invalidateDraftPreparation(){
    draftPreparationEpoch.incrementAndGet();ui.removeCallbacks(prepareDraftLater);
    Future<?> old=draftPreparationTask;draftPreparationTask=null;
    if(old!=null)old.cancel(true);
    preparedDraft=null;invalidDraft=false;
  }
  private PreparedDraft currentPreparedDraft(){
    PreparedDraft prepared=preparedDraft;
    return prepared!=null&&prepared.draft().revision==draftRevision?prepared:null;
  }
  private void scheduleDraftPreparation(){
    invalidateDraftPreparation();
    if(visible&&quickText!=null&&quickText.length()>0){
      if(quickText.length()<=4096)prepareDraft(draftPreparationEpoch.get(),false);
      else ui.postDelayed(prepareDraftLater,180);
    }
    refreshQuickComposer();
  }
  private void prepareDraft(long epoch,boolean background){
    if(!visible||epoch!=draftPreparationEpoch.get()||quickText==null||quickText.length()==0)return;
    DesktopTextDraft snapshot=new DesktopTextDraft(quickText.getText().toString(),draftRevision);
    Runnable computation=()->{
      DesktopUtf8Draft.Extent observed=null;
      try{observed=DesktopUtf8Draft.inspect(snapshot.value,()->visible&&epoch==draftPreparationEpoch.get());}
      catch(Exception unavailable){/* No external effect; changed drafts are simply retired. */}
      DesktopUtf8Draft.Extent extent=observed;
      Runnable accept=()->{
        if(!visible||epoch!=draftPreparationEpoch.get()||snapshot.revision!=draftRevision)return;
        preparedDraft=extent==null?null:new PreparedDraft(snapshot,extent);
        invalidDraft=extent==null;refreshQuickComposer();
      };
      if(background)ui.post(accept);else accept.run();
    };
    if(background){
      try{draftPreparationTask=textPreparation.submit(computation);}catch(java.util.concurrent.RejectedExecutionException stopped){}
    }else computation.run();
  }
  private void refreshQuickComposer(){
    if(quickText==null||quickSend==null||draftCount==null)return;
    int count=quickText.length();PreparedDraft prepared=currentPreparedDraft();
    draftCount.setText(count==0?"0 characters":prepared!=null?prepared.extent().characters()+" characters":
      invalidDraft?"Incomplete Unicode draft; edit before sending":count+" UTF-16 units · preparing");
    Connection c=current;
    boolean enabled=count>0&&prepared!=null&&fresh()&&c!=null&&c.pending==null&&
      (c.textStream||count<=DesktopTextDraft.MAX_CHARS);
    quickSend.setEnabled(enabled);quickSend.setAlpha(enabled?1f:.45f);
    if(quickClipboard!=null){
      boolean available=c!=null&&c.clipboardWrite;
      quickClipboard.setVisibility(available?View.VISIBLE:View.GONE);
      quickClipboard.setEnabled(available&&enabled&&prepared!=null&&!prepared.extent().containsNul());
    }
  }
  private void reviewClipboardWrite(){
    Connection original=current;
    if(original==null||!original.clipboardWrite||!fresh()||original.pending!=null)return;
    PreparedDraft prepared=currentPreparedDraft();
    if(prepared==null||prepared.extent().containsNul())return;
    DesktopTextDraft draft=prepared.draft();long revision=draft.revision;
    AlertDialog review=new AlertDialog.Builder(this).setTitle("Copy this draft onto Windows?")
      .setMessage(prepared.extent().characters()+" characters. This replaces the current Windows clipboard with this exact draft. Control will not read the previous clipboard, paste the text, or clear this phone draft.")
      .setNegativeButton("Cancel",null).setPositiveButton("Copy on PC",(dialog,which)->{
        if(current!=original||!fresh()||original.pending!=null||draftRevision!=revision||currentPreparedDraft()!=prepared||!draft.value.contentEquals(quickText.getText())){
          note("Original display or draft changed. Reopen clipboard review.");return;
        }
        try{original.dispatchTextStream(draft,displayed.id,displayed.received,true);}
        catch(Exception unavailable){note("Clipboard write not sent. Draft retained.");}
      }).create();
    review.show();
    if(review.getWindow()!=null)review.getWindow().addFlags(android.view.WindowManager.LayoutParams.FLAG_SECURE);
  }
  private void sendQuickText(){
    try{
      Connection c=current;
      if(!fresh()||c==null||c.pending!=null)throw new IOException("Fresh display required");
      PreparedDraft prepared=currentPreparedDraft();
      if(prepared==null){note("Wait for the exact local draft to finish preparing. No text sent.");return;}
      DesktopTextDraft draft=prepared.draft();
      if(c.textStream)c.dispatchTextStream(draft,displayed.id,displayed.received);
      else if(draft.value.length()<=DesktopTextDraft.MAX_CHARS)c.dispatch(new JSONObject().put("action","type").put("text",draft.value),displayed.id,displayed.received,draft);
      else note("Update the Windows worker to send long text. Draft retained.");
    }catch(Exception e){note("Text not sent. Draft retained; wait for a fresh Windows display.");}
  }
}
