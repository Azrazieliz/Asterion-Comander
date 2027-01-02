package com.asterion.control;

import android.Manifest;
import android.app.Activity;
import android.app.AlertDialog;
import android.app.ActivityManager;


import android.content.Context;
import android.content.ClipData;
import android.content.ClipDescription;
import android.content.ClipboardManager;
import android.content.Intent;
import android.content.IntentFilter;
import android.content.SharedPreferences;
import android.content.pm.PackageManager;
import android.graphics.Color;
import android.graphics.drawable.GradientDrawable;
import android.media.projection.MediaProjectionManager;
import android.net.ConnectivityManager;
import android.net.Network;
import android.net.NetworkCapabilities;
import android.net.Uri;
import android.os.BatteryManager;
import android.os.Build;
import android.os.Bundle;
import android.os.Environment;
import android.os.Handler;
import android.os.Looper;
import android.os.PowerManager;
import android.os.StatFs;
import android.provider.Settings;
import android.text.InputType;
import android.view.Gravity;
import android.view.View;
import android.view.ViewGroup;
import android.webkit.WebResourceRequest;
import android.webkit.WebSettings;
import android.webkit.WebView;
import android.webkit.WebViewClient;
import android.widget.EditText;
import android.widget.ArrayAdapter;
import android.widget.CheckBox;
import android.widget.ListView;
import android.widget.Spinner;
import android.widget.FrameLayout;
import android.widget.LinearLayout;
import android.widget.ScrollView;
import android.widget.TextView;
import android.widget.Toast;
import org.json.JSONObject;
import org.json.JSONArray;
import java.io.OutputStream;
import java.net.HttpURLConnection;
import java.net.Inet4Address;
import java.net.InetSocketAddress;
import java.net.Socket;
import java.net.NetworkInterface;
import java.net.URL;
import java.net.InetAddress;
import java.net.DatagramSocket;
import java.net.DatagramPacket;
import java.nio.charset.StandardCharsets;
import java.util.Collections;
import java.util.ArrayList;
import java.util.List;
import java.util.Map;
import java.util.Comparator;
import java.util.Locale;
import java.util.concurrent.ExecutorService;
import java.util.concurrent.Executors;
import java.util.concurrent.ExecutorCompletionService;
import java.util.concurrent.CompletionService;
import java.util.concurrent.Future;
import java.util.concurrent.TimeUnit;

/** Asterion Control · native, phone-first command surface. Technical APIs remain hidden. */
public final class MainActivity extends Activity {
  private static volatile java.lang.ref.WeakReference<MainActivity> visibleActivity =
      new java.lang.ref.WeakReference<>(null);
  static Activity foregroundActivity() {
    MainActivity current=visibleActivity.get();
    return current==null||current.isFinishing()||current.isDestroyed()?null:current;
  }
  private static final int CAPTURE_REQUEST=112,NOTIFICATION_REQUEST=113,MICROPHONE_REQUEST=115,VPN_REQUEST=119,HUB_MICROPHONE_REQUEST=120,HUB_NOTIFICATION_REQUEST=121,PHONE_EXPORT_REQUEST=123,HUB_SETTINGS_REQUEST=124,
      PHONE_FOLDER_EXPORT_REQUEST=125,PHONE_FOLDER_BUNDLE_REQUEST=126,PHONE_FOLDER_RESTORE_REQUEST=127,MANUAL_TALK_PERMISSION_REQUEST=128;
  private static final int VPN_PROVIDER_DOCUMENT_REQUEST=129, VPN_PROVIDER_ENROLLMENT_REQUEST=130, ACCOUNT_FREE_ROUTE_REQUEST=131;
  private String pendingProviderCountry="";
  private Uri pendingFolderBundle;
  private String folderMonitorId="";
  private boolean returnToPermissionHubAfterCapture=false;
  private boolean pendingVpnKeepLan=false;
  private String pendingExitProfile="",pendingExitCountry="",pendingDirectCountry="";
  private long pendingDirectExitEpoch=-1L;
  private boolean pendingProviderWithoutBaseline;
  private boolean pendingVpnApproved;
  private final Handler handler=new Handler(Looper.getMainLooper());
  private final ExecutorService io=Executors.newSingleThreadExecutor();
  private final RounderOriginalDocumentWorkspace originalRounderDocument=new RounderOriginalDocumentWorkspace(this,io,()->foregroundActivity()==this);
  // The one-time claim must finish or fail on its original request
  // even when Android recreates the Connections screen.
  private static final java.util.concurrent.atomic.AtomicBoolean PAIRING_REQUEST_ACTIVE=
      new java.util.concurrent.atomic.AtomicBoolean();
  private static final ExecutorService PAIRING_IO=Executors.newSingleThreadExecutor(r->{
    Thread thread=new Thread(r,"asterion-owner-pairing");thread.setDaemon(true);return thread;
  });

  // Read-only health observations must not queue behind owner transfers, VPN
  // measurements or other slow user operations.
  private final ExecutorService healthIo=Executors.newSingleThreadExecutor();
  private final ExecutorService vpnObservationIo=Executors.newSingleThreadExecutor();
  // The admitted Connect attempt is process-owned; dismissing its UI or
  // rotating the activity must not suppress the location check or rollback.
  private static final ExecutorService regionalVerificationIo=Executors.newSingleThreadExecutor();
  private SharedPreferences prefs;
  private LinearLayout root,navbar,content,homeBody,healthBody,devicesBody;
  private FrameLayout stage;
  private final View[] pages=new View[5];
  private final LinearLayout[] tabButtons=new LinearLayout[5];
  private final DesignSystem.Icon[] tabIcons=new DesignSystem.Icon[5];
  private final TextView[] tabLabels=new TextView[5];
  private TextView headerStatus,pcName,pcConnection,homeAgent,homeConnectionIssue,connectionIssue;
  private TextView healthBattery,healthTemp,healthMemory,healthStorage,healthThermal,healthWifi,healthActionStatus,pcPerformanceActionStatus;
  private TextView remoteConnection,screenConnection,remoteHeading,remotePlaceholder,agentConnection,captureConnection,accessConnection,phoneAddress,hostHealth,pairingFeedback,transferFeedback,updateFeedback,phoneBridgeFeedback;
  private OwnerWorkspace fileTransferWorkspace;
  private String transferNotice="";
  private String activeTransferId=null;
  private static final String TRANSFER_EVIDENCE="retained_transfer_observation_v1";
  private int transferPollGeneration=0;
  private String observedActiveTransferId;
  private TransferCapacityPolicy.PollWindow transferWindow;
  private boolean transferSubmitting=false;
  private LinearLayout phoneAccessAction,phoneCaptureAction,phoneStopAction,transferCancelAction,voiceStartAction,voiceStopAction;
  private DesignSystem.Meter batteryMeter,memoryMeter,storageMeter;
  private EditText serverUrl,serverToken,localAddress;
  private WebView web;
  private LinearLayout emptyRemote;
  private boolean advancedSetupVisible=false,pairingInProgress=false;
  private TextView pairingFormState;
  private LinearLayout advancedSetup;
  private TextView privacyStatus;
  private TextView securitySummary,vpnSummary;
  private long lastRemoteStatusObservation;
  private int currentTab=0;
  private String pendingRemoteSection="desktop";
  // The primary PC entry always uses the same native owner controls on LAN
  // or pinned WSS. A legacy embedded PC dashboard is only explicitly chosen.
  private boolean legacyDesktopRequested;
  private boolean webStarted=false,remoteReady=false,hostRefreshing=false,remoteHostResumed=false;
  private String remoteLoadedOrigin="",remoteLoadedToken="";
  private long remoteLastAttempt=0,remotePageGeneration=0;
  private boolean fullRepairInProgress=false;
  private String fullRepairTicket="";
  private String workerPhoneState="Windows-to-phone connection not checked yet";
  private long lastHostRefresh=0;
  // A Windows telemetry receipt, a phone reachability check and a native
  // phone relay connection are separate observations. Never persist a key
  // to identify the receipt or renew its age when the UI thread wakes.
  private Network hostEvidenceNetwork;
  private long hostEvidenceElapsed=-1;
  private volatile long hostPairingGeneration;
  private boolean hostVerifiedPhone;
  private String lastHostPresentation="";
  private final SharedPreferences.OnSharedPreferenceChangeListener hostPairingChanged=(settings,key)->{
    if(this.destroyed||!(key==null||"url".equals(key)||"token".equals(key)))return;
    hostPairingGeneration++;
    forgetHostEvidence(!settings.getString("url","").isEmpty()&&!settings.getString("token","").isEmpty());
    updateConnectionIssue();
  };
  private void forgetHostEvidence(boolean paired){
    hostEvidenceNetwork=null;hostEvidenceElapsed=-1;hostVerifiedPhone=false;
    workerPhoneState=paired?"Windows-to-phone check unverified":"Windows not paired";
    if(pcName!=null)pcName.setText(paired?"Paired Windows computer":"No computer linked");
    String status=paired?"Windows status unverified":"Not linked yet · Connect to start";
    if(pcConnection!=null)pcConnection.setText(status);
    if(hostHealth!=null)hostHealth.setText(paired?"Windows telemetry unavailable":"Windows agent not paired.");
    // Pairing, discovery and VPN notices share this view. Only retire our own label.
    if(remoteConnection!=null&&!lastHostPresentation.isEmpty()&&lastHostPresentation.contentEquals(remoteConnection.getText()))
      remoteConnection.setText(status);
    lastHostPresentation="";
  }
  private boolean freshHostObservation(long observedAt){
    long age=android.os.SystemClock.elapsedRealtime()-observedAt;
    return age>=0&&age<=25000;
  }
  private boolean currentPhoneVerification(boolean wanted){
    if(hostEvidenceElapsed<0)return false;
    ConnectivityManager cm=getSystemService(ConnectivityManager.class);
    if(!freshHostObservation(hostEvidenceElapsed)||hostEvidenceNetwork==null||cm==null||!hostEvidenceNetwork.equals(cm.getActiveNetwork())){
      forgetHostEvidence(true);
      return false;
    }
    if(hostVerifiedPhone&&(!wanted||!AgentService.running)){
      hostVerifiedPhone=false;
      workerPhoneState="Phone agent inactive · reachability unverified";
    }
    return hostVerifiedPhone;
  }
  private boolean destroyed=false;
  private boolean runVoiceTestAfterPermission=false;
  private TextView voiceTestStatus;
  private final Runnable ticker=new Runnable(){@Override public void run(){if(destroyed)return;suspendChangedPairedLan();updateHealth();handler.postDelayed(this,3500);}};

  private int dp(float x){return DesignSystem.dp(this,x);}
  private LinearLayout v(){return DesignSystem.vertical(this);}
  private LinearLayout h(){return DesignSystem.horizontal(this);}
  private TextView t(String value,float size,int color,boolean bold){return DesignSystem.text(this,value,size,color,bold);}
  private void gap(LinearLayout parent,int size){View g=new View(this);parent.addView(g,new LinearLayout.LayoutParams(1,dp(size)));}
  private void wide(LinearLayout p,View v){p.addView(v,new LinearLayout.LayoutParams(-1,-2));}
  private void margin(LinearLayout p,View v,int top){LinearLayout.LayoutParams a=new LinearLayout.LayoutParams(-1,-2);a.topMargin=dp(top);p.addView(v,a);}
  private void pad(LinearLayout l,int x,int y){l.setPadding(dp(x),dp(y),dp(x),dp(y));}
  private void toast(String msg){Toast.makeText(this,msg,Toast.LENGTH_SHORT).show();}
  private DesignSystem.Icon icon(String name,int color,int size){DesignSystem.Icon icon=new DesignSystem.Icon(this,name,color);icon.setLayoutParams(new LinearLayout.LayoutParams(dp(size),dp(size)));return icon;}
  private TextView eyebrow(String value){return DesignSystem.eyebrow(this,value);}
  private LinearLayout card(){return DesignSystem.card(this);}
  private LinearLayout clickableCard(Runnable run){LinearLayout c=card();DesignSystem.clickable(c,this,DesignSystem.SURFACE,DesignSystem.EDGE,22);c.setOnClickListener(w->run.run());return c;}
  private void mark(LinearLayout target,int size){DesignSystem.AsterionMark icon=new DesignSystem.AsterionMark(this);target.addView(icon,new LinearLayout.LayoutParams(dp(size),dp(size)));}
  private View line(){View divider=new View(this);divider.setBackgroundColor(DesignSystem.EDGE);return divider;}
  private void sectionTitle(LinearLayout parent,String title,String subtitle){TextView a=t(title,27,DesignSystem.TEXT,true);margin(parent,a,3);if(subtitle!=null&&!subtitle.isEmpty()){TextView b=t(subtitle,12.5f,DesignSystem.MUTED,false);margin(parent,b,7);}}
  private TextView action(LinearLayout row,String name,String iconName,boolean primary,Runnable run){
    LinearLayout wrap=h();wrap.setGravity(Gravity.CENTER);wrap.setPadding(dp(13),dp(12),dp(13),dp(12));
    if(primary)DesignSystem.clickable(wrap,this,0xFF6045BE,0,15);
    else DesignSystem.clickable(wrap,this,DesignSystem.SURFACE2,DesignSystem.EDGE,15);
    if(iconName!=null){wrap.addView(icon(iconName,primary?Color.WHITE:DesignSystem.PURPLE,17));View space=new View(this);wrap.addView(space,new LinearLayout.LayoutParams(dp(8),1));}
    TextView label=t(name,12.5f,primary?Color.WHITE:DesignSystem.TEXT,true);wrap.addView(label);wrap.setOnClickListener(w->run.run());
    wrap.setMinimumHeight(dp(48));row.addView(wrap,new LinearLayout.LayoutParams(0,-2,1));return label;
  }
  private void button(LinearLayout parent,String label,String iconName,boolean primary,Runnable run){LinearLayout outer=h();action(outer,label,iconName,primary,run);wide(parent,outer);}
  private void twoActions(LinearLayout parent,String label1,String icon1,Runnable click1,String label2,String icon2,Runnable click2){
    LinearLayout r=h();action(r,label1,icon1,true,click1);View sp=new View(this);r.addView(sp,new LinearLayout.LayoutParams(dp(9),1));action(r,label2,icon2,false,click2);wide(parent,r);
  }
  private LinearLayout squareIcon(String name,int tint){LinearLayout box=h();box.setGravity(Gravity.CENTER);box.setBackground(DesignSystem.shape(this,DesignSystem.SURFACE2,0,16));box.addView(icon(name,tint,25));box.setLayoutParams(new LinearLayout.LayoutParams(dp(52),dp(52)));return box;}
  private void rowTitle(LinearLayout parent,String head,String sub,View trailing){
    LinearLayout r=h();LinearLayout labels=v();labels.addView(t(head,17,DesignSystem.TEXT,true));
    if(sub!=null&&!sub.isBlank()){TextView detail=t(sub,12,DesignSystem.MUTED,false);detail.setMaxLines(2);margin(labels,detail,5);}
    r.addView(labels,new LinearLayout.LayoutParams(0,-2,1));
    if(trailing!=null){r.addView(trailing);}wide(parent,r);
  }
  private void metricRow(LinearLayout parent,String title,String desc,TextView current,int color){
    LinearLayout r=h();DesignSystem.Icon ic=icon("activity",color,19);r.addView(ic);LinearLayout values=v();values.setPadding(dp(12),0,0,0);values.addView(t(title,13,DesignSystem.MUTED,false));margin(values,current,4);r.addView(values,new LinearLayout.LayoutParams(0,-2,1));if(desc!=null){TextView tag=t(desc,11,DesignSystem.MUTED,false);r.addView(tag);}wide(parent,r);
  }
  static boolean opensLandingChat(Intent entry,boolean newInstance,boolean root){
    return newInstance&&root&&entry!=null&&Intent.ACTION_MAIN.equals(entry.getAction())
      &&entry.hasCategory(Intent.CATEGORY_LAUNCHER)&&!entry.getBooleanExtra("assistant_settings",false)
      &&!entry.getBooleanExtra("open_schedules",false)&&!entry.getBooleanExtra("open_public_ip_settings",false);
  }
  @Override public void onCreate(Bundle b){super.onCreate(b);DesignSystem.configure(this);
    if(getLastNonConfigurationInstance() instanceof IncidentDestination retainedIncident)incidentDestination=retainedIncident;
    if(b!=null){
      ControlIncidentSnapshotExport.restoreFloor(b.getInt("incident_export_request_floor",ControlIncidentSnapshotExport.floor()));
      pendingProviderCountry=b.getString("pending_vpn_provider_country","");
      pendingVpnKeepLan=b.getBoolean("pending_vpn_keep_lan",false);
      pendingExitProfile=b.getString("pending_vpn_exit_profile","");
      pendingExitCountry=b.getString("pending_vpn_exit_country","");
      pendingDirectCountry=b.getString("pending_vpn_direct_country","");
      pendingDirectExitEpoch=b.getLong("pending_vpn_exit_epoch",-1L);
      pendingProviderWithoutBaseline=b.getBoolean("pending_vpn_no_baseline");
      String pending=b.getString("pending_folder_bundle");
      if(pending!=null)pendingFolderBundle=Uri.parse(pending);
    }
    getWindow().setStatusBarColor(DesignSystem.BG);getWindow().setNavigationBarColor(DesignSystem.BG);
    prefs=getSharedPreferences("control",MODE_PRIVATE);
    prefs.registerOnSharedPreferenceChangeListener(hostPairingChanged);
    // Existing pre-v0.6 keys may have been exposed on the former connections page.
    // Migrate once, revoke that key and re-register privately on next pairing.
    if(!prefs.getBoolean("agent_key_rotated_v06",false)){
      AgentService.rotateToken(this);
      prefs.edit().putBoolean("agent_key_rotated_v06",true).apply();
    }
    root=v();root.setBackgroundColor(DesignSystem.BG);
    // Android 15+ forces edge-to-edge. Honor live system-bar insets instead
    // of covering the brand/header or burying navigation behind Samsung's bar.
    root.setOnApplyWindowInsetsListener((view,insets)->{
      int top=Math.max(0,insets.getSystemWindowInsetTop());
      int bottom=Math.max(0,insets.getSystemWindowInsetBottom());
      root.setPadding(0,top,0,bottom);
      return insets;
    });
    setContentView(root);
    buildHeader();stage=new FrameLayout(this);root.addView(stage,new LinearLayout.LayoutParams(-1,0,1));
    pages[0]=scrollHome();pages[1]=remotePage();pages[2]=scrollHealth();pages[3]=scrollDevices();pages[4]=scrollTools();
    for(View page:pages){page.setVisibility(View.GONE);stage.addView(page,new FrameLayout.LayoutParams(-1,-1));}
    buildNav();show(getIntent().getBooleanExtra("assistant_settings",false)?4:0);updateHealth();handler.postDelayed(ticker,3500);
    if(b==null&&getIntent().getBooleanExtra("assistant_settings",false))handler.post(()->{if(!destroyed)showAssistantSettingsWorkspace();});
    if(getIntent().getBooleanExtra("open_schedules",false))handler.post(()->AssistantScheduleUi.show(this));
    if(b==null&&getIntent().getBooleanExtra("open_public_ip_settings",false))handler.post(this::showVpnDetails);
    String savedRepair=prefs.getString("pending_repair_receipt","");
    if(savedRepair.matches("[a-f0-9]{32}")){
      RepairBinding savedBinding=captureRepairBinding();
      String originalPair=prefs.getString("pending_repair_pair_v1",""),mode=prefs.getString("pending_repair_mode_v1","");
      if(savedBinding!=null&&!originalPair.isEmpty()&&originalPair.equals(savedBinding.pair())&&repairBindingCurrent(savedBinding)&&validRepairMode(mode)){
        fullRepairInProgress=true;followRepair(savedRepair,mode,savedBinding,false);
      }else setPairingFeedback("An earlier repair receipt is retained. Review it from Connections; no operation was repeated.");
    }
    String savedTransfer=prefs.getString("active_transfer_id","");
    if(savedTransfer.matches("[a-f0-9]{32}")){
      activeTransferId=savedTransfer;
      if(retainedReadAllowed(savedTransfer)){
        transferStatus("Checking the original transfer receipt…");
        byte[] evidence=b!=null&&savedTransfer.equals(prefs.getString("last_transfer_id",""))
          ?b.getByteArray(TRANSFER_EVIDENCE):null;
        beginTransferPolling(savedTransfer,true,evidence);
      }else transferStatus("Original transfer retained. Automatic checks need the original paired access.");
    }else if(prefs.getBoolean("transfer_submission_uncertain",false)){
      transferStatus(TransferCapacityPolicy.unconfirmedReceipt(prefs.getString("last_transfer_id",""),
        prefs.getString("last_transfer_direction","")));
    }
    // Folder work is process-owned; a recreated Activity only observes its
    // retained receipt and never replays the original SAF selection.
    if(FolderLocalOperation.active()){
      try{
        JSONObject folder=FolderLocalOperation.status(this);
        if(folder.optBoolean("worker_active",false)){
          transferSubmitting=true;folderMonitorId=folder.getString("id");
          monitorLocalFolder(folderMonitorId,false);
        }
      }catch(Exception ignored){toast("Active folder receipt unavailable; review folder operations");}
    }
    if(b!=null&&b.getBoolean("file_transfer_workspace_visible",false))handler.post(()->{
      if(foregroundActivity()==this)showFileTransferWorkspace();
    });
    // Owner-authorized continuation is persistent and controlled by the internal
    // ledger. No diagnostic/transport toggles belong on the everyday UI.
    if(!prefs.getBoolean("continuation_initial_default_v0913",false)){
      try{ContinuationLedger.get(this).configure(true);}catch(Exception ignored){}
      prefs.edit().putBoolean("continuation_initial_default_v0913",true).apply();
    }
    // Only check periodically; Android continues to approve every APK install.
    long checked=prefs.getLong("last_auto_update_check_ms",0L);
    if(System.currentTimeMillis()-checked>86400000L){
      prefs.edit().putLong("last_auto_update_check_ms",System.currentTimeMillis()).apply();
      handler.postDelayed(()->{if(!destroyed)UpdateManager.check(this,this::showUpdateFeedback);},3000);
    }
    if(!prefs.getString("url","").isEmpty()&&!prefs.getString("token","").isEmpty()){
      handler.postDelayed(()->{if(AgentService.running)registerPhone();},1500);
    }
    // Keep Control's dashboard underneath chat for explicit access to paired
    // devices and tools. Do not steal a restored task or a named entry route.
    if(opensLandingChat(getIntent(),b==null,isTaskRoot()))
      startActivity(new Intent(this,AssistantActivity.class).putExtra(AssistantActivity.FROM_LAUNCHER,true));
  }
  private void buildHeader(){
    LinearLayout header=h();header.setPadding(dp(20),dp(16),dp(20),dp(14));mark(header,43);
    LinearLayout brand=v();brand.setPadding(dp(12),0,0,0);
    TextView name=t("ASTERION",17,DesignSystem.TEXT,true);name.setLetterSpacing(.13f);brand.addView(name);
    TextView sub=t("C O N T R O L",10.2f,DesignSystem.TEAL,true);margin(brand,sub,4);
    header.addView(brand,new LinearLayout.LayoutParams(0,-2,1));
    headerStatus=DesignSystem.pill(this,"ON DEVICE",DesignSystem.TEAL);header.addView(headerStatus);wide(root,header);
  }
  private void buildNav(){
    View separator=line();root.addView(separator,new LinearLayout.LayoutParams(-1,dp(1)));
    navbar=h();navbar.setBackgroundColor(DesignSystem.BG);navbar.setPadding(dp(9),dp(7),dp(9),dp(9));
    String[] names={"Home","Screen","Health","Connect","Tools"};String[] images={"home","monitor","pulse","devices","settings"};
    for(int i=0;i<pages.length;i++){final int index=i;LinearLayout slot=v();slot.setGravity(Gravity.CENTER);slot.setPadding(dp(1),dp(7),dp(1),dp(6));
      DesignSystem.Icon ic=icon(images[i],DesignSystem.MUTED,22);slot.addView(ic);
      TextView label=t(names[i],10.6f,DesignSystem.MUTED,false);label.setGravity(Gravity.CENTER);margin(slot,label,5);
      slot.setFocusable(true);slot.setMinimumHeight(dp(57));
      slot.setOnClickListener(w->show(index));slot.setContentDescription(names[i]);
      navbar.addView(slot,new LinearLayout.LayoutParams(0,-2,1));tabButtons[i]=slot;tabIcons[i]=ic;tabLabels[i]=label;
    }
    wide(root,navbar);
  }
  private ScrollView scroll(LinearLayout body){ScrollView view=new ScrollView(this);view.setFillViewport(false);view.setVerticalScrollBarEnabled(false);body.setPadding(dp(19),dp(14),dp(19),dp(28));view.addView(body);return view;}
  private View scrollHome(){
    homeBody=v();
    sectionTitle(homeBody,"Control","");gap(homeBody,14);
    LinearLayout everyday=card();
    rowTitle(everyday,"Open workspace","",icon("activity",DesignSystem.PURPLE,23));gap(everyday,8);
    settingRow(everyday,"activity","Assistant","Continue a conversation or start a task",this::showPhoneAiChat);
    settingRow(everyday,"storage","Ongoing work","Review results, progress and task controls",this::showPhoneAiWork);
    settingRow(everyday,"globe","Browser","Open the web, bookmarks or private browsing",
      ()->startActivity(new Intent(this,BrowserActivity.class)));
    wide(homeBody,everyday);gap(homeBody,13);

    LinearLayout devices=card();
    rowTitle(devices,"Devices","",icon("devices",DesignSystem.TEAL,23));gap(devices,12);
    pcName=t(prefs.getString("url","").isEmpty()?"No computer linked":"Paired Windows computer",16,DesignSystem.TEXT,true);
    wide(devices,pcName);
    pcConnection=t("Checking connection…",13,DesignSystem.MUTED,false);margin(devices,pcConnection,5);
    gap(devices,9);
    button(devices,"Open remote desktop","monitor",true,()->showRemoteSection("desktop"));
    gap(devices,11);
    homeAgent=t("Checking phone access…",13,DesignSystem.MUTED,false);wide(devices,homeAgent);
    settingRow(devices,"phone","Connection settings","Pair, manage access, or repair a connection",()->show(3));
    homeConnectionIssue=t("",12,DesignSystem.MUTED,false);homeConnectionIssue.setMaxLines(5);
    wide(devices,homeConnectionIssue);wide(homeBody,devices);gap(homeBody,13);
    settingRow(homeBody,"globe","Public IP and location","Check which exit sites see",this::showVpnDetails);
    return scroll(homeBody);
  }
  private TextView smallMetric(LinearLayout p,String name,String initial,int color){
    LinearLayout card=v();card.setPadding(dp(11),dp(14),dp(8),dp(14));card.setBackground(DesignSystem.shape(this,DesignSystem.SURFACE,DesignSystem.EDGE,17));
    TextView caption=t(name,9.2f,DesignSystem.MUTED,true);caption.setLetterSpacing(.06f);card.addView(caption);
    TextView value=t(initial,17,color,true);margin(card,value,13);
    LinearLayout.LayoutParams lp=new LinearLayout.LayoutParams(0,dp(91),1);
    if(p.getChildCount()>0)lp.leftMargin=dp(8);p.addView(card,lp);return value;
  }
  private View remotePage(){LinearLayout layout=v();layout.setPadding(dp(17),dp(11),dp(17),dp(14));
    LinearLayout title=h();LinearLayout labels=v();labels.addView(eyebrow("REMOTE VIEW"));margin(labels,t("Remote control",21,DesignSystem.TEXT,true),7);title.addView(labels,new LinearLayout.LayoutParams(0,-2,1));
    LinearLayout refresh=h();refresh.setGravity(Gravity.CENTER);refresh.setPadding(dp(11),dp(11),dp(11),dp(11));DesignSystem.clickable(refresh,this,DesignSystem.SURFACE2,DesignSystem.EDGE,13);refresh.addView(icon("refresh",DesignSystem.PURPLE,20));refresh.setContentDescription("Refresh live remote view");refresh.setOnClickListener(w->retryRemoteView());title.addView(refresh);wide(layout,title);
    screenConnection=t("Checking Windows connection…",12,DesignSystem.MUTED,false);margin(layout,screenConnection,10);gap(layout,10);
    LinearLayout remoteTabs=h();
    action(remoteTabs,"PC","monitor",false,()->showRemoteSection("desktop"));
    action(remoteTabs,"Phone","phone",false,()->showRemoteSection("android"));
    action(remoteTabs,"More","settings",false,this::showRemoteWorkspaces);
    wide(layout,remoteTabs);gap(layout,10);
    FrameLayout frame=new FrameLayout(this);frame.setBackground(DesignSystem.shape(this,DesignSystem.SURFACE,DesignSystem.EDGE,21));
    web=new WebView(this);web.setBackgroundColor(DesignSystem.SURFACE);WebSettings settings=web.getSettings();settings.setJavaScriptEnabled(true);settings.setDomStorageEnabled(false);settings.setAllowFileAccess(false);
    settings.setMixedContentMode(WebSettings.MIXED_CONTENT_NEVER_ALLOW);settings.setCacheMode(WebSettings.LOAD_NO_CACHE);settings.setBuiltInZoomControls(false);settings.setDisplayZoomControls(false);
    web.setWebViewClient(new WebViewClient(){
      @Override public boolean shouldOverrideUrlLoading(WebView view,WebResourceRequest request){return !remoteBindingCurrent()||!sameOrigin(request.getUrl().toString(),remoteLoadedOrigin);}
      @Override public void onPageFinished(WebView view,String url){if(!webStarted||!remoteBindingCurrent()||!sameOrigin(url,remoteLoadedOrigin)||!url.equals(view.getUrl()))return;
        final long generation=remotePageGeneration;
        // A WebView can finish an internal error document as well as a real page.
        // Verify the actual dashboard shell before showing it or passing the saved key.
        view.evaluateJavascript("(function(){return !!document.querySelector('#token')&&!!document.querySelector('#connect')&&typeof showPage==='function'&&typeof state!=='undefined';})()",verified->{
          if(destroyed||generation!=remotePageGeneration||!webStarted||!remoteBindingCurrent()||!url.equals(view.getUrl()))return;
          if(!"true".equals(verified)){
            remoteUnavailable("Dashboard unavailable","The paired Windows dashboard did not load correctly. Retry the remote view.");return;
          }
        String token=remoteLoadedToken;
        remoteReady=true;
        if(emptyRemote!=null)emptyRemote.setVisibility(View.GONE);
        view.setVisibility(View.VISIBLE);
        if(screenConnection!=null)screenConnection.setText("Dashboard loaded · verifying live stream");
        String css="header,footer,.headline,.authbar,.notice,.tabs{display:none!important}.app{padding:7px 9px!important}main{margin:0!important}.tabs{margin:0 0 12px!important}.tabs button{padding:9px 14px!important}.tabs button[data-page=files],.tabs button[data-page=processes],.tabs button[data-page=system]{display:none!important}.sectiontitle{flex-wrap:wrap!important}body{background:#13192b!important}.phone-viewer{min-height:270px!important}";
        String script="(function(){if(!document.getElementById('asterion-embedded')){const st=document.createElement('style');st.id='asterion-embedded';st.textContent="+JSONObject.quote(css)+";document.head.appendChild(st);}const t=document.querySelector('#token');const b=document.querySelector('#connect');if(t&&b){t.value="+JSONObject.quote(token)+";b.click();}})()";
        updateEmbeddedScreenVisibility();
        view.evaluateJavascript(script,null);
        view.evaluateJavascript("(function(){if(typeof showPage==='function')showPage("+
           JSONObject.quote(pendingRemoteSection)+");})()",null);
        });
      }
      @Override public void onReceivedError(WebView view,WebResourceRequest request,android.webkit.WebResourceError error){
        if(request.isForMainFrame()&&webStarted&&sameOrigin(request.getUrl().toString(),remoteLoadedOrigin))
          remoteUnavailable("Dashboard unavailable","Could not load the paired Windows dashboard. Check the connection or retry.");
      }
      @Override public void onReceivedHttpError(WebView view,WebResourceRequest request,android.webkit.WebResourceResponse response){
        if(request.isForMainFrame()&&webStarted&&sameOrigin(request.getUrl().toString(),remoteLoadedOrigin))
          remoteUnavailable("Dashboard unavailable","Windows returned HTTP "+response.getStatusCode()+". Check the connection or retry.");
      }
      @Override public void onReceivedSslError(WebView view,android.webkit.SslErrorHandler handler,android.net.http.SslError error){
        handler.cancel();
        if(webStarted&&error!=null&&sameOrigin(error.getUrl(),remoteLoadedOrigin))
          remoteUnavailable("Certificate verification failed","The paired dashboard could not be verified.");
      }
    });frame.addView(web,new FrameLayout.LayoutParams(-1,-1));
    emptyRemote=v();emptyRemote.setGravity(Gravity.CENTER);pad(emptyRemote,24,16);
    DesignSystem.Icon big=icon("monitor",DesignSystem.PURPLE,42);emptyRemote.addView(big);
    remoteHeading=t("Connect to your PC",21,DesignSystem.TEXT,true);remoteHeading.setGravity(Gravity.CENTER);margin(emptyRemote,remoteHeading,18);
    remotePlaceholder=t("Pair your Windows agent to stream the desktop and control it remotely.",13,DesignSystem.MUTED,false);remotePlaceholder.setGravity(Gravity.CENTER);margin(emptyRemote,remotePlaceholder,12);
    gap(emptyRemote,22);button(emptyRemote,"Retry remote view","refresh",true,this::retryRemoteView);
    gap(emptyRemote,9);button(emptyRemote,"Connection settings","devices",false,()->show(3));frame.addView(emptyRemote,new FrameLayout.LayoutParams(-1,-1));
    layout.addView(frame,new LinearLayout.LayoutParams(-1,0,1));return layout;
  }
  private View scrollHealth(){healthBody=v();wide(healthBody,eyebrow("LIVE DEVICE DIAGNOSTICS"));sectionTitle(healthBody,"Health & performance","");gap(healthBody,21);
    LinearLayout therm=card();therm.setBackground(DesignSystem.shape(this,DesignSystem.SURFACE,DesignSystem.EDGE,22));
    rowTitle(therm,"Thermal pressure","Android operating-system status",icon("pulse",DesignSystem.TEAL,25));
    healthThermal=t("Reading…",27,DesignSystem.TEAL,true);margin(therm,healthThermal,19);
    TextView note=t("Thermal pressure is reported by Android; it is not a CPU-temperature estimate.",11,DesignSystem.MUTED,false);margin(therm,note,8);wide(healthBody,therm);gap(healthBody,11);
    LinearLayout gauges=h();gauges.setGravity(Gravity.TOP);healthBattery=smallMetric(gauges,"BATTERY","—",DesignSystem.TEAL);healthTemp=smallMetric(gauges,"BATTERY °C","—",DesignSystem.PURPLE);healthMemory=smallMetric(gauges,"FREE RAM","—",DesignSystem.WARNING);wide(healthBody,gauges);
    gap(healthBody,14);LinearLayout meters=card();rowTitle(meters,"Resource overview","Current load and available capacity",icon("activity",DesignSystem.PURPLE,23));
    gap(meters,17);wide(meters,t("BATTERY LEVEL",10,DesignSystem.MUTED,true));gap(meters,8);batteryMeter=new DesignSystem.Meter(this,DesignSystem.TEAL);wide(meters,batteryMeter);
    gap(meters,16);wide(meters,t("MEMORY IN USE",10,DesignSystem.MUTED,true));gap(meters,8);memoryMeter=new DesignSystem.Meter(this,DesignSystem.PURPLE);wide(meters,memoryMeter);
    gap(meters,16);wide(meters,t("INTERNAL STORAGE IN USE",10,DesignSystem.MUTED,true));gap(meters,8);storageMeter=new DesignSystem.Meter(this,DesignSystem.WARNING);wide(meters,storageMeter);
    wide(healthBody,meters);gap(healthBody,12);
    LinearLayout safety=card();rowTitle(safety,"Automatic protection",
      "Thermal and memory safeguards manage Control overhead",icon("activity",DesignSystem.TEAL,23));
    gap(safety,9);healthActionStatus=t("Reading performance configuration…",12,DesignSystem.MUTED,false);
    wide(safety,healthActionStatus);gap(safety,6);settingRow(safety,"settings","Performance controls","Adjust Control's resource use",this::showPerformanceWorkspace);wide(healthBody,safety);
    gap(healthBody,12);LinearLayout store=card();healthStorage=t("—",18,DesignSystem.TEXT,true);metricRow(store,"Internal storage",null,healthStorage,DesignSystem.PURPLE);margin(healthBody,store,0);
    gap(healthBody,12);LinearLayout network=card();healthWifi=t("Checking…",17,DesignSystem.TEXT,true);metricRow(network,"Network",null,healthWifi,DesignSystem.TEAL);wide(healthBody,network);
    gap(healthBody,24);wide(healthBody,eyebrow("REMOTE SERVICES"));gap(healthBody,10);
    LinearLayout services=card();agentConnection=serviceLine(services,"Phone agent","power");services.addView(line(),new LinearLayout.LayoutParams(-1,dp(1)));
    captureConnection=serviceLine(services,"Screen sharing","share");services.addView(line(),new LinearLayout.LayoutParams(-1,dp(1)));
    accessConnection=serviceLine(services,"Input access","shield");wide(healthBody,services);
    gap(healthBody,24);wide(healthBody,eyebrow("WINDOWS HEALTH"));gap(healthBody,10);
    LinearLayout windows=card();hostHealth=t("Connect your Windows agent to see its CPU, memory, storage and temperature sensors.",12,DesignSystem.MUTED,false);wide(windows,hostHealth);
    wide(healthBody,windows);
    gap(healthBody,18);settingRow(healthBody,"activity","Troubleshooting","Recent incidents and support tools",this::showSupportWorkspace);
    gap(healthBody,12);LinearLayout security=card();rowTitle(security,"Security level",
      "Enforced locally on both network and direct Control commands",icon("shield",DesignSystem.TEAL,23));
    securitySummary=t("Current: "+ControlSecurityPolicy.level(this),13,DesignSystem.TEXT,true);
    margin(security,securitySummary,12);gap(security,12);
    button(security,"Choose security level","shield",true,()->showSecurityChoices());
    gap(security,9);button(security,"Permissions","activity",false,
      ()->showPermissionDetails());wide(healthBody,security);
    gap(healthBody,12);LinearLayout connectivity=card();rowTitle(connectivity,"Private connectivity",
      "Account-free public IP routing and network controls",icon("shield",DesignSystem.TEAL,23));
    vpnSummary=t("Reading Android network state…",13,DesignSystem.TEXT,true);margin(connectivity,vpnSummary,9);
    gap(connectivity,11);button(connectivity,"IP protection","devices",false,this::showVpnDetails);
    wide(healthBody,connectivity);
    return scroll(healthBody);
  }

  private void setSecurityModeLocally(String mode,boolean[] flags){
    try{
      if(!ControlSecurityPolicy.configureLocally(this,mode,flags,3600000L))
        throw new IllegalStateException("Security settings not persisted");
      if(securitySummary!=null)securitySummary.setText("Current: "+ControlSecurityPolicy.level(this));
      toast("Security level updated: "+ControlSecurityPolicy.level(this));
    }catch(Exception e){toast("Security change rejected: "+e.getClass().getSimpleName());}
  }
  private void showSecurityChoices(){
    final String[] modes={ControlSecurityPolicy.NORMAL,ControlSecurityPolicy.DEVELOPER,ControlSecurityPolicy.LOCKDOWN,ControlSecurityPolicy.CUSTOM};
    final String[] names={"Normal","Developer","Lockdown","Custom"};
    final String[] details={"Existing authorized and paired control.","Temporary diagnostics for up to 60 minutes.","Remote status only; block remote operations.","Choose the remote capabilities you want to authorize."};
    String current=ControlSecurityPolicy.level(this);
    LinearLayout page=v();pad(page,16,10);
    wide(page,t("Current security level · "+current,15,DesignSystem.TEAL,true));gap(page,12);
    android.widget.RadioGroup group=new android.widget.RadioGroup(this);
    int[] ids=new int[modes.length];
    for(int i=0;i<modes.length;i++){
      ids[i]=View.generateViewId();
      android.widget.RadioButton item=scopeOption(ids[i],names[i],details[i]);
      android.widget.RadioGroup.LayoutParams lp=new android.widget.RadioGroup.LayoutParams(-1,-2);lp.bottomMargin=dp(8);group.addView(item,lp);
      if(modes[i].equals(current))group.check(ids[i]);
    }
    wide(page,group);ScrollView scroll=new ScrollView(this);scroll.addView(page);
    new AlertDialog.Builder(this).setTitle("Security").setView(scroll).setNegativeButton("Cancel",null)
      .setPositiveButton("Apply",(d,w)->{
        int selected=-1;for(int i=0;i<ids.length;i++)if(ids[i]==group.getCheckedRadioButtonId())selected=i;
        if(selected==0)setSecurityModeLocally(ControlSecurityPolicy.NORMAL,null);
        else if(selected==1)new AlertDialog.Builder(this).setTitle("Temporary Developer access")
          .setMessage("Developer access expires after 60 minutes. Android permissions remain required.")
          .setNegativeButton("Cancel",null).setPositiveButton("Enable",(x,y)->setSecurityModeLocally(ControlSecurityPolicy.DEVELOPER,null)).show();
        else if(selected==2)new AlertDialog.Builder(this).setTitle("Enable Lockdown?")
          .setMessage("Remote input, launches, file writes and automation will be denied. Restore Normal locally when needed.")
          .setNegativeButton("Cancel",null).setPositiveButton("Enable Lockdown",(x,y)->setSecurityModeLocally(ControlSecurityPolicy.LOCKDOWN,null)).show();
        else if(selected==3)showCustomSecurity();
      }).show();
  }
  private void showCustomSecurity(){
    final String[] names={"Remote touch and text","Launch applications","Authorized app engine actions","Remote file transfers","ChatGPT continuation and cycles","Developer diagnostics"};
    final String[] keys={"remote_input","app_launch","app_bridge","file_transfer","cycle_automation","developer_diagnostics"};
    final boolean[] selected=new boolean[keys.length];
    try{
      JSONObject capabilities=ControlSecurityPolicy.status(this).getJSONObject("capabilities");
      for(int i=0;i<keys.length;i++)selected[i]=capabilities.optBoolean(keys[i],false);
    }catch(Exception unavailable){toast("Current capability policy could not be read");return;}
    new AlertDialog.Builder(this).setTitle("Custom remote permissions")
      .setMultiChoiceItems(names,selected,(d,i,checked)->selected[i]=checked)
      .setNegativeButton("Cancel",null).setPositiveButton("Apply custom policy",(d,w)->setSecurityModeLocally(ControlSecurityPolicy.CUSTOM,selected)).show();
  }
  private String localExitMeaning(int code){
    switch(code){
      case 1:return "App closed itself";
      case 2:return "Android process signal";
      case 3:return "Android low-memory termination";
      case 4:return "Java crash";
      case 5:return "Native-code crash";
      case 6:return "App not responding (ANR)";
      case 7:return "App initialization failed";
      case 8:return "App permissions changed";
      case 9:return "Excessive system resource usage";
      case 10:return "Owner requested exit";
      case 11:return "App stopped by the owner";
      case 12:return "Dependency exited";
      case 14:return "Android process freezer termination";
      case 15:return "Package state changed";
      case 16:return "Package was updated";
      case 17:return "Android memory limiter";
      case 18:return "Android detected an anomaly";
      default:return "Other or unidentified Android exit";
    }
  }
  private String eventLabel(String s){
    return s==null||s.isEmpty()?"Not recorded":s.replace('_',' ').replace(':',' ');
  }
  private String incidentTime(long when){
    return when>0?android.text.format.DateFormat.format("dd MMM yyyy · HH:mm:ss",new java.util.Date(when)).toString():"Time unavailable";
  }
  private boolean requiresIncidentReview(JSONObject event){return ControlIncidentSnapshotExport.forReview(event);}
  private record IncidentDestination(int request,ControlIncidentSnapshotExport.Snapshot snapshot){}
  private IncidentDestination incidentDestination;
  private boolean incidentWriting;
  private void showLocalDiagnostics(){
    io.execute(()->{
      JSONObject log,exits;
      try{log=ControlEventJournal.snapshot(this,120);}
      catch(Exception e){runOnUiThread(()->{if(!destroyed)toast("Control event history unavailable.");});return;}
      try{exits=ControlCrashDiagnostics.recentOwnerExitHistory(this);}
      catch(Exception e){exits=new JSONObject();}
      final JSONObject data=log,exitData=exits;long capturedMs=System.currentTimeMillis();
      runOnUiThread(()->{if(!destroyed)renderLocalDiagnostics(data,exitData,capturedMs);});
    });
  }
  private void renderLocalDiagnostics(JSONObject data,JSONObject exits,long capturedMs){
    org.json.JSONArray events=data.optJSONArray("events"),history=exits.optJSONArray("exits");
    int n=events==null?0:events.length(),review=0,crashes=0;
    for(int i=0;i<n;i++){JSONObject e=events.optJSONObject(i);if(e!=null&&requiresIncidentReview(e))review++;}
    if(history!=null)for(int i=0;i<history.length();i++){
      JSONObject e=history.optJSONObject(i);int code=e==null?-1:e.optInt("reason_code",-1);
      if(code==4||code==5||code==6)crashes++;
    }
    LinearLayout page=v();pad(page,16,12);
    LinearLayout overview=card();
    rowTitle(overview,"Control incidents","Local process and connection evidence",icon("activity",DesignSystem.TEAL,24));
    margin(overview,t(data.optLong("retained_count")+" retained events · "+n+" shown",14,DesignSystem.TEXT,true),12);
    margin(overview,t(review+" recorded events for review · "+crashes+" crash/ANR exit records",12,review>0||crashes>0?DesignSystem.WARNING:DesignSystem.MUTED,true),6);
    margin(overview,t("This is historical evidence, not a live health guarantee. Repeated events may refer to the same incident.",12,DesignSystem.MUTED,false),8);
    wide(page,overview);gap(page,12);
    android.widget.Spinner filter=new android.widget.Spinner(this);
    android.widget.ArrayAdapter<String> options=new android.widget.ArrayAdapter<>(this,
      android.R.layout.simple_spinner_dropdown_item,new String[]{"All recorded activity","Events for review","Android process exits"});
    filter.setAdapter(options);wide(page,filter);gap(page,8);
    button(page,"Export this incident view","storage",false,()->reviewIncidentExport(data,exits,filter.getSelectedItemPosition(),capturedMs));
    gap(page,8);
    LinearLayout entries=v();wide(page,entries);
    Runnable render=()->{
      entries.removeAllViews();
      int mode=filter.getSelectedItemPosition(),shown=0;
      if(mode==2){
        if(history==null||!exits.optBoolean("supported")){
          wide(entries,t("Android process exit history is unavailable on this device or could not be read.",13,DesignSystem.MUTED,false));
          return;
        }
        for(int i=0;i<history.length();i++){
          JSONObject e=history.optJSONObject(i);if(e==null)continue;
          int reason=e.optInt("reason_code",-1);LinearLayout item=card();
          wide(item,t(localExitMeaning(reason),15,DesignSystem.TEXT,true));
          margin(item,t(incidentTime(e.optLong("timestamp_ms")),12,DesignSystem.MUTED,false),6);
          String role=ControlCrashIdentity.role(getPackageName(),e.optString("process"));
          margin(item,t(ControlCrashIdentity.label(role)+" · "+ControlCrashIdentity.importantLabel(e.optInt("importance",-1)),13,DesignSystem.TEXT,true),5);
          if(!role.isEmpty())margin(item,t(e.optString("process"),11,DesignSystem.MUTED,false),4);
          long pss=e.optLong("pss_kb",0),rss=e.optLong("rss_kb",0);
          String memory=pss>0||rss>0?(pss>0?"PSS "+android.text.format.Formatter.formatFileSize(this,pss*1024):"PSS unavailable")+
            " · "+(rss>0?"RSS "+android.text.format.Formatter.formatFileSize(this,rss*1024):"RSS unavailable"):
            "No Android exit memory sample recorded";
          margin(item,t(memory,12,DesignSystem.MUTED,false),5);
          JSONObject javaEvidence=e.optJSONObject("matched_java_evidence");
          boolean correlated=javaEvidence!=null&&"matching_process_pid_and_time".equals(javaEvidence.optString("correlation"));
          if(correlated){
            margin(item,t("Matching Java exception · "+javaEvidence.optString("exception_type"),13,DesignSystem.WARNING,true),8);
            JSONObject frame=javaEvidence.optJSONObject("control_frame");
            if(frame!=null)margin(item,t(frame.optString("class")+"."+frame.optString("method")+
              (frame.optString("source").isEmpty()?"":" · "+frame.optString("source"))+
              (frame.optInt("line",-1)>0?":"+frame.optInt("line"):""),12,DesignSystem.TEXT,false),4);
          }
          margin(item,t(ControlCrashIdentity.nextAction(reason,correlated),13,DesignSystem.TEXT,false),8);
          margin(item,t("Android exit code "+reason+" · status "+e.optInt("status"),11,DesignSystem.MUTED,false),5);
          wide(entries,item);gap(entries,8);shown++;
        }
      }else if(events!=null){
        for(int i=0;i<events.length();i++){
          JSONObject e=events.optJSONObject(i);if(e==null)continue;
          boolean attention=requiresIncidentReview(e);if(mode==1&&!attention)continue;
          LinearLayout item=card();
          wide(item,t(eventLabel(e.optString("kind")),15,attention?DesignSystem.WARNING:DesignSystem.TEXT,true));
          margin(item,t(incidentTime(e.optLong("utc_ms"))+" · "+eventLabel(e.optString("state")),12,DesignSystem.MUTED,false),6);
          margin(item,t("Stage: "+eventLabel(e.optString("stage")),12,DesignSystem.TEXT,false),6);
          margin(item,t("Recorded reason: "+eventLabel(e.optString("reason_code"))+
            (e.optLong("duration_ms")>0?" · "+e.optLong("duration_ms")+" ms":""),12,DesignSystem.MUTED,false),4);
          String actionable=ConnectionDiagnostics.eventDetail(e.optString("kind"),e.optString("stage"),e.optString("reason_code"),e.optString("state"));
          if(actionable.isEmpty())actionable=BrowserRendererEvidence.detail(e.optString("kind"),e.optString("stage"),e.optString("reason_code"),e.optString("state"));
          if(!actionable.isEmpty())margin(item,t(actionable,13,DesignSystem.TEXT,false),7);
          wide(entries,item);gap(entries,8);shown++;
        }
      }
      if(shown==0)wide(entries,t("No matching records in this snapshot.",13,DesignSystem.MUTED,false));
    };
    filter.setOnItemSelectedListener(new android.widget.AdapterView.OnItemSelectedListener(){
      @Override public void onItemSelected(android.widget.AdapterView<?> parent,View view,int position,long id){render.run();}
      @Override public void onNothingSelected(android.widget.AdapterView<?> parent){}
    });
    ScrollView scroll=new ScrollView(this);scroll.addView(page);render.run();
    new AlertDialog.Builder(this).setTitle("Incident investigation").setView(scroll)
      .setPositiveButton("Refresh",(d,w)->showLocalDiagnostics())
      .setNeutralButton("Other apps",(d,w)->showCrossAppDiagnostics())
      .setNegativeButton("Close",null).show();
  }
  private void reviewIncidentExport(JSONObject journal,JSONObject exits,int filter,long capturedMs){
    if(destroyed||incidentDestination!=null||incidentWriting){toast("An incident export is already open");return;}
    ControlIncidentSnapshotExport.Snapshot snapshot;
    try{snapshot=ControlIncidentSnapshotExport.prepare(journal,exits,filter,capturedMs);}catch(Exception unavailable){
      toast("The selected historical evidence is unavailable; no export prepared");return;
    }
    try{
      LinearLayout body=v();pad(body,16,10);
      wide(body,t(snapshot.count+" records · "+eventLabel(snapshot.selection),16,DesignSystem.TEXT,true));
      margin(body,t("Historical evidence only. Includes the selected redacted Control records and explicit numeric process exit detail if selected. No global logs, stack traces, exception messages, user files, or other-app content.",12,DesignSystem.MUTED,false),8);
      TextView digest=t("Snapshot file SHA-256: "+snapshot.sha256+"\nPayload SHA-256: "+snapshot.payloadSha256,12,DesignSystem.TEXT,false);digest.setTextIsSelectable(true);margin(body,digest,8);
      TextView exact=t(snapshot.preview(),12,DesignSystem.TEXT,false);exact.setTextIsSelectable(true);margin(body,exact,12);
      ScrollView content=new ScrollView(this);content.addView(body);
      final boolean[] handedOff={false};
      AlertDialog review=new AlertDialog.Builder(this).setTitle("Review redacted incident evidence").setView(content)
        .setNegativeButton("Cancel",null).setPositiveButton("Save local copy",(d,w)->{
          if(destroyed||incidentDestination!=null||incidentWriting)return;
          try{
            int request=ControlIncidentSnapshotExport.next();
            incidentDestination=new IncidentDestination(request,snapshot);handedOff[0]=true;
            Intent create=new Intent(Intent.ACTION_CREATE_DOCUMENT).setType("application/json").addCategory(Intent.CATEGORY_OPENABLE)
              .addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION|Intent.FLAG_GRANT_WRITE_URI_PERMISSION)
              .putExtra(Intent.EXTRA_LOCAL_ONLY,true).putExtra(Intent.EXTRA_TITLE,snapshot.filename);
            startActivityForResult(create,request);
          }catch(Exception failure){
            if(incidentDestination!=null&&incidentDestination.snapshot()==snapshot)incidentDestination=null;
            snapshot.wipe();toast("Incident export could not open a destination");
          }
        }).create();
      review.setOnDismissListener(d->{if(!handedOff[0])snapshot.wipe();});review.show();
    }catch(Exception unavailable){snapshot.wipe();toast("Incident export preview unavailable");}
  }
  private void receiveIncidentExport(int request,int result,Intent data){
    IncidentDestination staged=incidentDestination;
    if(staged==null||staged.request()!=request){
      if(result==RESULT_OK)toast("Incident export was interrupted; reopen the incident view. Nothing written by Control.");
      return;
    }
    incidentDestination=null;
    ControlIncidentSnapshotExport.Snapshot snapshot=staged.snapshot();
    if(result!=RESULT_OK||destroyed||data==null){snapshot.wipe();return;}
    Uri destination;
    try{
      destination=data.getData();
      final int flags=Intent.FLAG_GRANT_READ_URI_PERMISSION|Intent.FLAG_GRANT_WRITE_URI_PERMISSION;
      if(destination==null||!ControlIncidentSnapshotExport.localDestination(destination.getScheme(),destination.getAuthority())||
          !android.provider.DocumentsContract.isDocumentUri(this,destination)||(data.getFlags()&flags)!=flags||
          checkUriPermission(destination,android.os.Process.myPid(),android.os.Process.myUid(),flags)!=android.content.pm.PackageManager.PERMISSION_GRANTED)
        throw new SecurityException("Choose local device storage");
    }catch(Exception rejected){snapshot.wipe();toast("Choose Internal storage or Downloads with read and write access. Nothing written by Control.");return;}
    incidentWriting=true;
    try{io.execute(()->{
      boolean written=false,verified=false;byte[] source=null,readback=null;
      try{
        if(destroyed||Thread.currentThread().isInterrupted())throw new InterruptedException();
        source=snapshot.copy();
        if(!snapshot.verifies(source))throw new SecurityException("Incident snapshot changed");
        // The original reviewed bytes only; never reacquire newer private
        // incidents or follow the selected destination through another app.
        written=true;
        try(java.io.OutputStream out=getContentResolver().openOutputStream(destination,"wt")){
          if(out==null)throw new java.io.IOException("Destination unavailable");out.write(source);out.flush();
        }
        try(java.io.InputStream in=getContentResolver().openInputStream(destination)){
          if(in==null)throw new java.io.IOException("Readback unavailable");
          readback=in.readNBytes(source.length+1);verified=snapshot.verifies(readback);
        }
      }catch(Exception unavailable){/* A provider may have written partial bytes. Never report verified unless exact. */}
      finally{
        if(source!=null)java.util.Arrays.fill(source,(byte)0);if(readback!=null)java.util.Arrays.fill(readback,(byte)0);snapshot.wipe();
      }
      final boolean exact=verified,attempted=written;
      runOnUiThread(()->{
        incidentWriting=false;if(destroyed)return;
        new AlertDialog.Builder(this).setTitle(exact?"Incident evidence saved and verified":"Incident export not verified")
          .setMessage(exact?"The selected device-local snapshot was reopened and its bytes matched.\nSHA-256: "+snapshot.sha256:
            attempted?"The selected file may contain partial or complete bytes. Inspect it before retrying. No verified export established.":"No incident data was written by Control.")
          .setPositiveButton("Close",null).show();
      });
    });}catch(java.util.concurrent.RejectedExecutionException closed){incidentWriting=false;snapshot.wipe();toast("Incident export was not started.");}
  }
  /** A single readable incident UI, not competing raw JSON dialogs. */
  /** Phone-head diagnostics: query the installed Android partner catalog
   * directly. Windows event analysis is optional, never a prerequisite.
   */
  /** Owner-facing app health, not an API/command matrix.
   * Every visible status reflects actual installed package/provider/approval.
   * Engine health is not inferred from a successful bridge discovery.
   */
  private void showCrossAppDiagnostics(){
    io.execute(()->{
      try{
        java.util.Map<String,String> installed=AppCatalog.launchable(this);
        org.json.JSONArray providers=AppBridge.list(this).getJSONArray("apps");
        java.util.Map<String,Boolean> approved=new java.util.HashMap<>();
        for(int i=0;i<providers.length();i++){
          JSONObject item=providers.getJSONObject(i);
          approved.put(item.getString("package"),item.optBoolean("approved",false));
        }
        java.util.List<String> packages=new ArrayList<>();
        java.util.List<String> labels=new ArrayList<>();
        int ready=0,needsApproval=0,observed=0;
        for(java.util.Map.Entry<String,String> app:installed.entrySet()){
          String pkg=app.getKey(),label=app.getValue();
          if(!(label.toLowerCase(Locale.ROOT).startsWith("asterion")||
               pkg.startsWith("com.asterion.")||
               pkg.startsWith("com.azrael.pixivdumpsync")||
               pkg.equals("com.ailm.android")))continue;
          if(pkg.equals(getPackageName()))continue;
          packages.add(pkg);labels.add(label);
          if(!approved.containsKey(pkg))observed++;
          else if(Boolean.TRUE.equals(approved.get(pkg)))ready++;
          else needsApproval++;
        }
        final int integrated=ready,pending=needsApproval,external=observed;
        runOnUiThread(()->{
          if(destroyed)return;
          LinearLayout page=v();pad(page,15,12);
          LinearLayout overview=card();
          rowTitle(overview,"Application health",
            "Installed apps, actual access and diagnostic coverage",
            icon("activity",DesignSystem.TEAL,24));
          gap(overview,12);
          TextView totals=t(integrated+" approved   ·   "+
            pending+" need access   ·   "+external+" observation only",
            12,DesignSystem.TEXT,true);
          wide(overview,totals);gap(overview,7);
          wide(overview,t("A connected app bridge does not prove its engine is healthy. "+
            "Open an app to inspect its real permissions, incidents and supported actions.",
            11,DesignSystem.MUTED,false));
          wide(page,overview);gap(page,12);
          EditText search=input("",false,"Find an Asterion app");
          wide(page,search);gap(page,10);
          ScrollView scroll=new ScrollView(this);
          scroll.setFillViewport(false);
          scroll.setVerticalScrollBarEnabled(false);
          LinearLayout entries=v();entries.setPadding(0,0,0,dp(10));
          scroll.addView(entries);
          page.addView(scroll,new LinearLayout.LayoutParams(-1,0,1));
          final AlertDialog dialog=new AlertDialog.Builder(this)
            .setTitle("Asterion apps & diagnostics")
            .setView(page)
            .setPositiveButton("Windows incidents",(d,w)->showRemoteSection("diagnostics"))
            .setNegativeButton("Close",null)
            .setNeutralButton("Refresh",(d,w)->showCrossAppDiagnostics())
            .create();
          Runnable render=()->{
            entries.removeAllViews();
            String filter=search.getText().toString().trim().toLowerCase(Locale.ROOT);
            int shown=0;
            for(int n=0;n<packages.size();n++){
              String pkg=packages.get(n),label=labels.get(n);
              if(!filter.isEmpty()&&!label.toLowerCase(Locale.ROOT).contains(filter)
                  &&!pkg.toLowerCase(Locale.ROOT).contains(filter))continue;
              boolean available=approved.containsKey(pkg);
              boolean authorized=Boolean.TRUE.equals(approved.get(pkg));
              String headline=authorized?"Bridge approved":available?
                "Permission needed":"Observation only";
              String description=authorized?
                "Native access approved; engine result still requires verification":
                available?"Authorize access to use this app's own capabilities":
                "No signed partner bridge in this installed version";
              LinearLayout item=clickableCard(()->{
                dialog.dismiss();
                showAppIntegrationActions(pkg,label,available,authorized);
              });
              LinearLayout top=h();
              LinearLayout copy=v();
              copy.addView(t(label,15,DesignSystem.TEXT,true));
              margin(copy,t(headline,11,authorized?DesignSystem.TEAL:
                available?DesignSystem.WARNING:DesignSystem.MUTED,true),6);
              top.addView(copy,new LinearLayout.LayoutParams(0,-2,1));
              top.addView(icon("arrow",DesignSystem.MUTED,18));
              wide(item,top);gap(item,9);
              wide(item,t(description,11,DesignSystem.MUTED,false));
              wide(entries,item);gap(entries,8);
              shown++;
              if(shown>=80)break;
            }
            if(shown==0){
              LinearLayout empty=card();
              wide(empty,t(packages.isEmpty()?"No Asterion apps discovered":
                "No apps match this search",13,DesignSystem.MUTED,false));
              wide(entries,empty);
            }
          };
          search.addTextChangedListener(new android.text.TextWatcher(){
            @Override public void beforeTextChanged(CharSequence x,int start,int count,int after){}
            @Override public void onTextChanged(CharSequence x,int start,int before,int count){
              render.run();
            }
            @Override public void afterTextChanged(android.text.Editable x){}
          });
          render.run();
          dialog.show();
          if(dialog.getWindow()!=null){
            int height=getResources().getDisplayMetrics().heightPixels;
            dialog.getWindow().setLayout(-1,Math.min(dp(700),Math.max(dp(240),height-dp(72))));
          }
        });
      }catch(Exception e){
        runOnUiThread(()->{
          if(destroyed)return;
          new AlertDialog.Builder(this)
            .setTitle("Application health unavailable")
            .setMessage("Installed-app discovery could not complete ("+
              e.getClass().getSimpleName()+"). This does not indicate that "+
              "other Asterion applications are healthy or missing.")
            .setPositiveButton("Close",null).show();
        });
      }
    });
  }
  /** One owner-facing authorization hub; Android remains the only authority
   * that may actually grant each permission. Required and optional are distinct.
   */
  private void showPermissionDetails(){showPermissionsHub();}
  private void openOwnAppSettings(){
    try{startActivity(new Intent(Settings.ACTION_APPLICATION_DETAILS_SETTINGS,
      Uri.parse("package:"+getPackageName())));}
    catch(Exception e){toast("Android app settings unavailable");}
  }
  private static String permissionState(JSONObject state,String key,String yes,String no){
    Object measured=state.opt(key);
    return measured instanceof Boolean?((Boolean)measured?yes:no):"Status unavailable";
  }
  private enum HubMicrophone {
    UNKNOWN(false,"Permission status unavailable"),
    DENIED(false,"Denied · Voice input blocked"),
    MUTED(true,"Granted · Microphone muted"),
    UNMUTED(true,"Granted · Unmuted"),
    MUTE_UNKNOWN(true,"Granted · Mute status unavailable");
    final boolean granted;
    final String label;
    HubMicrophone(boolean granted,String label){this.granted=granted;this.label=label;}
  }
  // Neither a grant nor a running voice service establishes that Control is
  // listening. Query only Android's permission and mute indicators, not audio.
  private HubMicrophone hubMicrophone(){
    try{
      if(checkSelfPermission(Manifest.permission.RECORD_AUDIO)!=PackageManager.PERMISSION_GRANTED)
        return HubMicrophone.DENIED;
    }catch(RuntimeException unavailable){return HubMicrophone.UNKNOWN;}
    try{
      android.media.AudioManager audio=getSystemService(android.media.AudioManager.class);
      if(audio!=null)return audio.isMicrophoneMute()?HubMicrophone.MUTED:HubMicrophone.UNMUTED;
    }catch(RuntimeException unavailable){/* The grant is independent of the mute indicator. */}
    return HubMicrophone.MUTE_UNKNOWN;
  }
  private OwnerWorkspace permissionHub;
  private boolean hubMicrophoneCurrent(OwnerWorkspace page,HubMicrophone shown){
    if(permissionHub!=page||!page.dialog.isShowing())return false;
    if(destroyed||isDestroyed()||isFinishing()){page.dialog.dismiss();return false;}
    HubMicrophone current=hubMicrophone();
    if(current==shown)return true;
    page.dialog.dismiss();toast("Microphone: "+current.label);return false;
  }
  private void watchHubMicrophone(OwnerWorkspace page,HubMicrophone shown){
    if(!page.dialog.isShowing())return;
    permissionHub=page;
    Runnable check=new Runnable(){public void run(){
      if(hubMicrophoneCurrent(page,shown)&&!handler.postDelayed(this,1000L))page.dialog.dismiss();
    }};
    page.dialog.setOnDismissListener(ignored->{
      handler.removeCallbacks(check);
      if(permissionHub==page)permissionHub=null;
    });
    check.run();
  }
  private void openHubSettings(Intent intent){
    startActivityForResult(intent,HUB_SETTINGS_REQUEST);
  }
  private void openHubAppSettings(){
    openHubSettings(new Intent(Settings.ACTION_APPLICATION_DETAILS_SETTINGS,Uri.parse("package:"+getPackageName())));
  }
  private void showPermissionsHub(){
    if(destroyed||isFinishing()||isDestroyed())return;
    if(permissionHub!=null)permissionHub.dialog.dismiss();
    try{
      JSONObject state=ControlPermissionMatrix.status(this);
      boolean accessibility=state.optBoolean("accessibility_running");
      long shareSession=CaptureService.activeSession();
      boolean capture=shareSession>0;
      boolean notifications=state.optBoolean("notifications_enabled")&&state.optBoolean("notifications_granted");
      boolean usage=state.optBoolean("usage_stats_granted");
      HubMicrophone mic=hubMicrophone();
      boolean installs=state.optBoolean("package_install_allowed"),battery=state.optBoolean("battery_optimization_exempt");
      OwnerWorkspace page=new OwnerWorkspace(this,"Permissions & access");
      page.topAction("Refresh",()->{page.dialog.dismiss();showPermissionsHub();});
      page.add(page.body,page.text("Checked "+java.text.DateFormat.getTimeInstance().format(new java.util.Date(state.optLong("observed_at_ms"))),12,DesignSystem.MUTED,false));
      page.heading("Remote control");
      permissionRow(page,0,"Remote touch",accessibility?"Service running":permissionState(state,"accessibility_service_granted","Granted · service stopped","Not granted"),accessibility);
      permissionRow(page,1,"Screen sharing",capture?(state.optBoolean("media_projection_frame_ready")?"Live frames":"Active · waiting for pixels"):"Not sharing",capture&&state.optBoolean("media_projection_frame_ready"),shareSession);
      page.heading("App permissions");
      permissionRow(page,2,"Notifications",notifications?"Allowed":permissionState(state,"notifications_granted","Blocked or unavailable","Not granted"),notifications);
      permissionRow(page,3,"Microphone",mic.label,mic.granted,0L,mic);
      permissionRow(page,4,"Usage access",permissionState(state,"usage_stats_granted","Allowed","Not granted"),usage);
      permissionRow(page,5,"Battery restrictions",permissionState(state,"battery_optimization_exempt","Exempt","Standard restrictions"),battery);
      permissionRow(page,6,"Install APK updates",permissionState(state,"package_install_allowed","Allowed","Not granted"),installs);
      boolean vpn=state.optBoolean("asterion_vpn_active");
      page.heading("Network & system");
      permissionRow(page,7,"Android network protection",ControlTorRouteService.status().tunnel()?"Active":permissionState(state,"asterion_vpn_active","Active","Inactive"),vpn||ControlTorRouteService.status().tunnel());
      permissionRow(page,8,"Android app settings","Camera: "+permissionState(state,"camera_granted","Granted","Denied")+" · Location: "+permissionState(state,"location_approximate_granted","Granted","Denied"),false);
      page.gap(12);
      page.add(page.body,page.text("Microphone access and mute status do not indicate listening. Check Live voice session for audio activity. Tap a row to review its setting.",12,DesignSystem.MUTED,false));
      page.show();watchHubMicrophone(page,mic);
    }catch(Exception e){toast("Permission status unavailable: "+e.getClass().getSimpleName());}
  }
  private void permissionRow(OwnerWorkspace page,int index,String title,String status,boolean granted){
    permissionRow(page,index,title,status,granted,0L,null);
  }
  private void permissionRow(OwnerWorkspace page,int index,String title,String status,boolean granted,long shareSession){
    permissionRow(page,index,title,status,granted,shareSession,null);
  }
  private void permissionRow(OwnerWorkspace page,int index,String title,String status,boolean granted,long shareSession,HubMicrophone mic){
    LinearLayout row=h();row.setPadding(dp(9),dp(11),dp(9),dp(11));row.setMinimumHeight(dp(58));
    DesignSystem.clickable(row,this,DesignSystem.SURFACE,0,12);
    row.addView(icon(index==1?"share":index==7?"globe":index==5?"battery":"shield",DesignSystem.MUTED,22));
    LinearLayout words=v();words.setPadding(dp(12),0,dp(8),0);wide(words,t(title,15,DesignSystem.TEXT,true));
    boolean available=granted&&(mic==null||mic==HubMicrophone.UNMUTED);
    margin(words,t(status,12,available?DesignSystem.TEAL:DesignSystem.MUTED,false),5);row.addView(words,new LinearLayout.LayoutParams(0,-2,1));
    String action=index==1?(shareSession>0?"Stop":"Start"):index==7?"Manage":
        mic==HubMicrophone.UNKNOWN?"Refresh":mic==HubMicrophone.DENIED?"Allow":"Settings";
    TextView target=t(action,12,DesignSystem.PURPLE,true);target.setGravity(Gravity.CENTER);target.setMinWidth(dp(48));row.addView(target,new LinearLayout.LayoutParams(-2,-2));
    row.setContentDescription(title+", "+status+", "+action);row.setFocusable(true);
    row.setOnClickListener(w->{
      // Recheck at tap time: a stale Settings row must not become an Allow request.
      if(mic!=null&&!hubMicrophoneCurrent(page,mic))return;
      page.dialog.dismiss();
      if(mic==HubMicrophone.UNKNOWN)showPermissionsHub();
      else openPermissionStep(index,shareSession);
    });page.add(page.body,row);page.gap(3);
  }
  private void openPermissionStep(int selected){openPermissionStep(selected,0L);}
  private void openPermissionStep(int selected,long expectedShareSession){
    try{
      switch(selected){
        case 0:
          openHubSettings(new Intent(Settings.ACTION_ACCESSIBILITY_SETTINGS));
          break;
        case 1:
          long currentShare=CaptureService.activeSession();
          if(currentShare!=expectedShareSession){
            toast("Screen sharing changed. Review the current session.");showPermissionsHub();break;
          }
          if(expectedShareSession>0){
            startService(CaptureService.stopIntent(this,expectedShareSession));
            handler.postDelayed(this::showPermissionsHub,450);
          }else{
            returnToPermissionHubAfterCapture=true;beginCapture();
          }
          break;
        case 2:
          if(Build.VERSION.SDK_INT>=33&&checkSelfPermission(
             Manifest.permission.POST_NOTIFICATIONS)!=PackageManager.PERMISSION_GRANTED)
            requestPermissions(new String[]{Manifest.permission.POST_NOTIFICATIONS},
              HUB_NOTIFICATION_REQUEST);
          else openHubSettings(new Intent(Settings.ACTION_APP_NOTIFICATION_SETTINGS).putExtra(Settings.EXTRA_APP_PACKAGE,getPackageName()));
          break;
        case 3:
          if(checkSelfPermission(Manifest.permission.RECORD_AUDIO)!=
             PackageManager.PERMISSION_GRANTED)
            requestPermissions(new String[]{Manifest.permission.RECORD_AUDIO},
              HUB_MICROPHONE_REQUEST);
          else openHubAppSettings();
          break;
        case 4:
          openHubSettings(new Intent(Settings.ACTION_USAGE_ACCESS_SETTINGS));
          break;
        case 5:
          openHubAppSettings();break;
        case 6:
          if(Build.VERSION.SDK_INT>=26)
            openHubSettings(new Intent(Settings.ACTION_MANAGE_UNKNOWN_APP_SOURCES,
              Uri.parse("package:"+getPackageName())));
          else openHubAppSettings();
          break;
        case 7:
          showVpnDetails();break;
        case 8:
          openHubAppSettings();break;
        case 9:
          openHubSettings(new Intent(Settings.ACTION_APPLICATION_DEVELOPMENT_SETTINGS));
          break;
        default:break;
      }
    }catch(Exception e){
      // Never misreport a Settings action as a granted permission.
      new AlertDialog.Builder(this)
        .setTitle("Android setting unavailable")
        .setMessage("The requested Android settings panel could not open on "+
          "this device. You can open Asterion Control's own app settings "+
          "and navigate to the permission manually.")
        .setPositiveButton("App settings",(d,w)->openHubAppSettings())
        .setNegativeButton("Close",null).show();
    }
  }
  private void showVpnVerification(){
    // The explicit Verify IP tap authorizes this small external observation;
    // no speed sample, hidden background probe, or extra selection menu.
    showVpnExitObservation();
  }
  private void showVpnShortMeasurement(boolean baseline){
        new AlertDialog.Builder(this)
          .setTitle("Owner-approved external network test")
          .setMessage("This check contacts ipify IPv4/IPv6 and Cloudflare over HTTPS. "+
            "Those services will see your public IP, and about 3 MiB "+
            "of test data will be downloaded. No WireGuard keys or "+
            "Asterion files are shared.\n\n"+
            "It checks the selected Android route, actual egress addresses, DNS resolution and short downloads. Upload is not measured. This does not certify external DNS leaks, provider trust, rotation or sustained performance.")
          .setPositiveButton("Run on this phone",(d,w)->{
            io.execute(()->{
              String report;
              try{
                JSONObject evidence=ControlVpnVerification.measure(
                  getApplicationContext(),baseline);
                StringBuilder builder=new StringBuilder();
                builder.append("Observed public IPv4: ")
                  .append(evidence.optString("public_ipv4","").isEmpty()?"Unavailable":evidence.optString("public_ipv4"))
                  .append("\nMeasured median short download: ")
                  .append(evidence.optDouble("median_sample_mbps",0))
                  .append(" Mbps\n")
                  .append("HTTPS response headers (median): ").append(evidence.optDouble("median_https_response_headers_ms")).append(" ms\n")
                  .append("Physical transport: ").append(evidence.optString("physical_transport","unknown"))
                  .append("\nObserved public IPv6: ").append(evidence.optString("public_ipv6","").isEmpty()?"Unavailable":evidence.optString("public_ipv6"))
                  .append("\nAndroid VPN route: ").append(evidence.optBoolean("android_vpn_route_observed")?"Observed":"No")
                  .append("\nPublic IPv4/IPv6 route coverage: ").append(evidence.optBoolean("public_ipv4_route_coverage")?"yes":"no").append(" / ").append(evidence.optBoolean("public_ipv6_route_coverage")?"yes":"no")
                  .append("\nSelected-network DNS resolution: ").append(evidence.optBoolean("dns_resolution_through_selected_network")?"Observed":"Unavailable").append("\n");
                if(baseline)builder.append(evidence.optBoolean("baseline_saved")?
                  "\nBaseline recorded on this physical network and boot for the next 24 hours. Activate VPN, then run step 2.":
                  "\nPhysical network or boot identity unavailable; baseline not accepted. Repeat on a single known connection.");
                else{
                  boolean known=evidence.optBoolean("baseline_available",false);
                  builder.append("\nPrevious baseline: ")
                    .append(known?
                      evidence.optString("previous_public_ipv4",evidence.optString("previous_public_ipv6","unknown")):
                      "Unavailable, stale, different network or boot")
                    .append("\nPublic IPv4 replacement verified: ")
                    .append(evidence.optBoolean("ip_replacement_verified",false)?
                      "YES for this measurement":"NO")
                    .append("\nPublic IPv6 replacement verified: ")
                    .append(evidence.optBoolean("ipv6_replacement_verified",false)?"YES for this measurement":"NO")
                    .append("\nShort download vs baseline: ");
                  if(known)builder.append(Math.round(
                    evidence.optDouble("short_sample_speed_ratio",0)*100))
                    .append("%, 25% loss sample threshold: ")
                    .append(evidence.optBoolean(
                      "short_sample_within_25_percent_loss",false)?
                      "met":"not established");
                  else builder.append("cannot compare");
                  builder.append("\nMeasured tunnel traffic and peer evidence: ").append(evidence.optBoolean("tunnel_traffic_observed_during_measurement")?"Observed":"Not established");
                  builder.append("\n").append(vpnAddressComparison(evidence));
                  builder.append("\nIPv6 assessment: ").append(evidence.optString("ipv6_assessment","inconclusive").replace('_',' '));
                }
                builder.append("\n\nExternal DNS leakage, leak-free IPv6 routing, provider trust, exit country, IP rotation and sustained throughput are NOT certified.");
                report=builder.toString();
              }catch(Exception error){
                report="Live VPN measurement failed: "+
                  error.getClass().getSimpleName()+
                  ". No IP replacement, country or speed result is claimed.";
              }
              final String result=report;
              runOnUiThread(()->{
                if(destroyed)return;
                new AlertDialog.Builder(this).setTitle("VPN test evidence")
                  .setMessage(result).setPositiveButton("Close",null).show();
              });
            });
          }).setNegativeButton("Cancel",null).show();
  }

  private void showVpnExitObservation(){
    final android.content.Context app=getApplicationContext();
    LinearLayout page=v();pad(page,18,14);
    LinearLayout result=card();rowTitle(result,"Public IP","Live observation from this phone",icon("globe",DesignSystem.TEAL,23));
    gap(result,14);
    TextView state=t("Checking current connection…",14,DesignSystem.PURPLE,true);
    wide(result,state);gap(result,12);
    TextView ipv4=t("—",23,DesignSystem.TEXT,true),ipv6=t("—",15,DesignSystem.TEXT,false);
    TextView country=t("—",17,DesignSystem.TEXT,true),route=t("—",14,DesignSystem.TEXT,false);
    for(TextView value:new TextView[]{ipv4,ipv6,country,route})value.setTextIsSelectable(true);
    wide(result,eyebrow("PUBLIC IPV4"));margin(result,ipv4,5);gap(result,14);
    wide(result,eyebrow("PUBLIC IPV6"));margin(result,ipv6,5);gap(result,14);
    wide(result,eyebrow("EXIT COUNTRY"));margin(result,country,5);gap(result,14);
    wide(result,eyebrow("NETWORK ROUTE"));margin(result,route,5);
    TextView compare=t("",12,DesignSystem.MUTED,false);margin(result,compare,12);
    wide(page,result);gap(page,12);
    TextView info=t("ipify and Cloudflare see the public IP used for this check. Country is the provider's report, not GPS.",11,DesignSystem.MUTED,false);wide(page,info);
    gap(page,14);
    LinearLayout speeds=card();rowTitle(speeds,"Speed & VPN comparison","Optional measurements on the current connection",icon("activity",DesignSystem.PURPLE,22));
    gap(speeds,8);
    final AlertDialog[] holder=new AlertDialog[1];
    boolean[] running={false};
    Runnable refresh=()->{
      if(running[0]||destroyed||holder[0]==null||!holder[0].isShowing())return;
      running[0]=true;
      state.setText("Checking your public address…");state.setTextColor(DesignSystem.PURPLE);
      ipv4.setText("—");ipv6.setText("—");country.setText("—");route.setText("—");compare.setText("");
      holder[0].getButton(AlertDialog.BUTTON_NEUTRAL).setEnabled(false);
      holder[0].getButton(AlertDialog.BUTTON_POSITIVE).setEnabled(false);
      try{vpnObservationIo.execute(()->{
        JSONObject evidence=null;
        try{evidence=ControlVpnVerification.observeExit(app);}
        catch(Exception unavailable){}
        final JSONObject row=evidence;
        runOnUiThread(()->{
          running[0]=false;
          if(destroyed||!holder[0].isShowing())return;
          holder[0].getButton(AlertDialog.BUTTON_NEUTRAL).setEnabled(true);
          if(row==null||!row.optBoolean("ok")){
            state.setText("Current IP unavailable");state.setTextColor(DesignSystem.WARNING);
            compare.setText("Make sure you’re online, then tap Refresh to try again.");return;
          }
          String ip=row.optString("public_ipv4",""),v6=row.optString("public_ipv6","");
          String code=row.optString("observed_country_code","");
          String countryName=code.isEmpty()?"Not established":new Locale("",code).getDisplayCountry();
          ipv4.setText(ip.isEmpty()?"Unavailable":ip);
          ipv6.setText(v6.isEmpty()?"Unavailable":v6);
          String c4=row.optString("observed_ipv4_country",""),c6=row.optString("observed_ipv6_country","");
          if("conflict".equals(row.optString("country_observed_address_family")))
            country.setText("Different exits · IPv4 "+c4+" / IPv6 "+c6);
          else country.setText(code.isEmpty()?countryName:countryName+" ("+code+")");
          boolean systemVpn="system_vpn".equals(row.optString("route_kind"));
          route.setText((systemVpn?"Other Android VPN":row.optBoolean("vpn_route_observed")?"Control VPN":"Direct")+" · "+row.optString("physical_transport","unknown")+
            (row.optBoolean("vpn_route_observed")?(row.optBoolean("public_route_coverage")?" · IPv4/IPv6 routes covered":" · Partial/unverified public routes"):"")+
            (row.optBoolean("vpn_route_observed")&&!row.optBoolean("configured_dns_routes_covered")?
              " · Configured DNS routing not confirmed":""));
          String outcome=row.optString("exit_comparison"),previous=row.optString("baseline_country_code","");
          compare.setText(("normal_baseline".equals(outcome)?"Direct-network baseline saved":
            "different_country".equals(outcome)?"Observed country changed from "+previous+" to "+code:
            "same_country".equals(outcome)?"Observed country unchanged":
            "No comparable exit-country baseline")+(row.has("ipv4_changed")?
            "\nIPv4 address "+(row.optBoolean("ipv4_changed")?"changed":"unchanged"):"")+(row.has("ipv6_changed")?
            "\nIPv6 address "+(row.optBoolean("ipv6_changed")?"changed":"unchanged"):""));
          String transition=row.optString("vpn_exit_transition","");
          switch(transition){
            case "both_families_changed_between_30_and_60_minute_observations":
              compare.append("\nBoth VPN addresses changed between checks 30–60 minutes apart. Automatic rotation not verified.");break;
            case "both_families_changed":
              compare.append("\nBoth VPN addresses changed since the previous comparable check.");break;
            case "one_address_family_changed":
              compare.append("\nOnly one VPN address changed since the previous comparable check.");break;
            case "single_measured_family_changed":
              compare.append("\nThe observed VPN address changed. The other address family could not be compared.");break;
            case "observed_addresses_unchanged":
              compare.append("\nNo observed VPN address changed since the previous comparable check.");break;
            default:break;
          }
          String goal=row.optString("location_goal","");
          boolean foreignExit="foreign_exit_observed".equals(goal);
          String observation=!row.optBoolean("vpn_route_observed")?"Direct connection measured":
              foreignExit?"Public country changed to "+countryName:
              "wrong_country".equals(goal)?"Requested country not reached":
              "country_family_conflict".equals(goal)?"IPv4 and IPv6 report different countries":
              "same_country".equals(goal)?"Public country stayed the same":
              "Country change not established";
          String target=row.optString("requested_country","");
          if(VpnEvidencePolicy.validExitCountry(target)&&row.optBoolean("vpn_route_observed"))
            compare.append("\nRequested: "+exitCountryName(target)+".");
          state.setText(observation);state.setTextColor(foreignExit?DesignSystem.TEAL:DesignSystem.WARNING);
          if(row.optBoolean("vpn_route_observed"))compare.append("\n"+vpnAddressComparison(row)+" GPS not assessed.");
          if(systemVpn)compare.append("\nPublic observations only. Control did not verify this provider’s privacy, GPS or Windows link.");
          holder[0].getButton(AlertDialog.BUTTON_POSITIVE).setEnabled(!ip.isEmpty()||!v6.isEmpty());
        });
      });}catch(java.util.concurrent.RejectedExecutionException stopped){
        running[0]=false;
        state.setText("Current IP unavailable");
        state.setTextColor(DesignSystem.WARNING);
        holder[0].getButton(AlertDialog.BUTTON_NEUTRAL).setEnabled(true);
      }
    };
    button(speeds,"Short speed measurement","activity",false,()->{
      if(running[0]){toast("Current IP measurement is still running");return;}
      holder[0].dismiss();showVpnShortMeasurement(!activeVpnRoute());
    });
    gap(speeds,7);
    button(speeds,"30-second download test","activity",false,()->{
      if(running[0]){toast("Current IP measurement is still running");return;}
      holder[0].dismiss();showVpnSustainedMeasurement(!activeVpnRoute());
    });
    gap(speeds,7);
    if(ControlPrivateVpn.hasUploadObserver(this)){
      button(speeds,"Upload and DNS checks","activity",false,()->{
        if(running[0]){toast("Current IP measurement is still running");return;}
        holder[0].dismiss();showVpnUploadActions();
      });
    }else{
      wide(speeds,t("Upload and DNS checks are not available.",12,DesignSystem.MUTED,false));
    }
    wide(page,speeds);
    ScrollView scroll=new ScrollView(this);scroll.addView(page);
    holder[0]=new AlertDialog.Builder(this).setView(scroll).setNegativeButton("Close",null)
      .setNeutralButton("Refresh",null).setPositiveButton("Copy IP",null).create();
    holder[0].setOnShowListener(d->{
      holder[0].getButton(AlertDialog.BUTTON_NEUTRAL).setOnClickListener(w->refresh.run());
      holder[0].getButton(AlertDialog.BUTTON_POSITIVE).setOnClickListener(w->{
        String value=ipv4.getText().toString();
        if("Unavailable".equals(value))value=ipv6.getText().toString();
        if("Unavailable".equals(value)||"—".equals(value))return;
        android.content.ClipboardManager clipboard=(android.content.ClipboardManager)getSystemService(CLIPBOARD_SERVICE);
        if(clipboard!=null){clipboard.setPrimaryClip(android.content.ClipData.newPlainText("Public IP",value));toast("Public IP copied");}
      });
      refresh.run();
    });holder[0].show();
    fitWorkspace(holder[0],680);
  }
  private boolean activeVpnRoute(){
    android.net.ConnectivityManager cm=getSystemService(android.net.ConnectivityManager.class);
    android.net.Network active=cm==null?null:cm.getActiveNetwork();
    android.net.NetworkCapabilities caps=active==null?null:cm.getNetworkCapabilities(active);
    return caps!=null&&caps.hasTransport(android.net.NetworkCapabilities.TRANSPORT_VPN);
  }
  private void fitWorkspace(AlertDialog dialog,int maxHeight){
    if(dialog.getWindow()==null)return;
    android.util.DisplayMetrics metrics=getResources().getDisplayMetrics();
    dialog.getWindow().setLayout(Math.min(metrics.widthPixels-dp(20),dp(620)),
      Math.min(metrics.heightPixels-dp(64),dp(maxHeight)));
    dialog.getWindow().setSoftInputMode(android.view.WindowManager.LayoutParams.SOFT_INPUT_ADJUST_RESIZE|
      android.view.WindowManager.LayoutParams.SOFT_INPUT_STATE_ALWAYS_HIDDEN);
  }
  private void showVpnUploadActions(){
    OwnerWorkspace page=new OwnerWorkspace(this,"Independent VPN checks");
    if(!ControlPrivateVpn.hasUploadObserver(this)){
      toast("Upload and DNS checks are not available.");return;
    }
    page.add(page.body,page.text("Independent checks are available.",15,DesignSystem.TEXT,true));
    page.gap(8);
    page.add(page.body,page.text("The receiver confirms the exact bytes it gets. No files or Control pairing credentials are uploaded.",13,DesignSystem.MUTED,false));
    page.heading("Measurement");
    page.row("activity",activeVpnRoute()?"Compare VPN upload":"Record direct upload baseline",
      "Three 4 MiB samples on this connection",()->{
        page.dialog.dismiss();confirmVpnUpload(!activeVpnRoute(),false);
      });
    page.row("activity",activeVpnRoute()?"Compare sustained VPN upload":"Record sustained direct upload",
      "30-second sample with a 512 MiB ceiling",()->{
        page.dialog.dismiss();confirmVpnUpload(!activeVpnRoute(),true);
      });
    page.row("activity",activeVpnRoute()?"Compare both VPN directions":"Record combined direct baseline",
      "Two matched 30-second samples · up to 1 GiB total",()->{
        page.dialog.dismiss();confirmVpnBidirectional(!activeVpnRoute());
      });
    page.row("globe",activeVpnRoute()?"Observe VPN DNS resolvers":"Record direct DNS resolvers",
      "Fresh challenge in your delegated test zone",()->{
        page.dialog.dismiss();confirmVpnDns(!activeVpnRoute());
      });
    page.heading("Privacy");
    page.row("shield","Remove receiver","Stop new uploads to this receiver",()->{
      try{ControlPrivateVpn.removeUploadObserver(this);page.dialog.dismiss();showVpnUploadActions();}
      catch(Exception error){toast("Receiver could not be removed");}
    });
    page.show();
  }
  private void showAdvancedVpnFiles(){
    try{
      if(activeVpnRoute()||ControlPrivateVpn.status(this).optBoolean("transition_in_progress")){
        toast("Disconnect the VPN before changing provider files.");showVpnDetails();return;
      }
      OwnerWorkspace page=new OwnerWorkspace(this,"Optional provider files");
      page.add(page.body,page.text("Use a WireGuard .conf from your VPN provider. The file may contain a private key. Control reads it from Android's picker, encrypts the saved profile on this phone and does not send its contents to Windows or any website.",14,DesignSystem.MUTED,false));
      page.row("folder","Import WireGuard file","Save a dual-stack profile without connecting",()->{
        String[] countries=Locale.getISOCountries();
        java.util.Arrays.sort(countries,Comparator.comparing(this::exitCountryName));
        String[] labels=new String[countries.length];
        for(int i=0;i<countries.length;i++)labels[i]=exitCountryName(countries[i])+" ("+countries[i]+")";
        new AlertDialog.Builder(this).setTitle("Which country did your provider list?")
          .setItems(labels,(choice,index)->{
            pendingProviderCountry=countries[index];
            try{startActivityForResult(VpnProviderDocument.picker(),VPN_PROVIDER_DOCUMENT_REQUEST);page.dialog.dismiss();}
            catch(Exception unavailable){pendingProviderCountry="";toast("Android's file picker is unavailable.");}
          }).setNegativeButton("Cancel",null).show();
      });
      for(String label:ControlPrivateVpn.providerDocumentNames(this)){
        String country=ControlPrivateVpn.savedExitTarget(this,label);
        page.row("globe",label,"Declared country: "+exitCountryName(country),()->{
          try{ControlPrivateVpn.selectProviderDocument(this,label);page.dialog.dismiss();showVpnDetails();}
          catch(Exception unavailable){toast("The saved profile could not be selected. Existing settings are unchanged.");}
        });
      }
      page.show();
    }catch(Exception unavailable){toast("Provider files are unavailable.");}
  }
  private void importVpnProviderDocument(Uri uri,String country){
    if(uri==null||!VpnEvidencePolicy.validExitCountry(country))return;
    if(activeVpnRoute()){toast("Disconnect the existing VPN first.");return;}
    try{vpnObservationIo.execute(()->{
      String text;
      try{text=VpnProviderDocument.read(getContentResolver(),uri);}
      catch(Exception unreadable){runOnUiThread(()->{
        if(!destroyed){toast("Could not read the selected WireGuard file.");showVpnDetails();}
      });return;}
      runOnUiThread(()->{
        if(destroyed||foregroundActivity()!=this)return;
        try{
          if(activeVpnRoute())throw new IllegalStateException("Another VPN is active");
          ControlPrivateVpn.importProviderDocument(this,text,country);
          toast("Provider file saved on this phone. No connection started.");
        }catch(Exception rejected){toast("Could not save this profile. Use a current WireGuard file with IPv4, IPv6 and DNS; disconnect any active VPN.");}
        showVpnDetails();
      });
    });}catch(java.util.concurrent.RejectedExecutionException stopped){toast("Provider file import is unavailable.");}
  }

  private void showVpnUploadObserverConfig(){
    OwnerWorkspace page=new OwnerWorkspace(this,"Upload receiver");
    page.heading("Independent HTTPS service");
    EditText endpoint=input("",false,"https://receiver.example/vpn-upload/v1");
    endpoint.setInputType(InputType.TYPE_CLASS_TEXT|InputType.TYPE_TEXT_VARIATION_URI);
    page.add(page.body,endpoint);
    page.gap(9);page.heading("Observer key");
    EditText credential=input("",true,"Separate observer key");
    credential.setImportantForAutofill(View.IMPORTANT_FOR_AUTOFILL_NO);
    credential.setSaveEnabled(false);
    page.add(page.body,credential);page.gap(9);
    page.heading("Optional DNS test zone");
    EditText dnsZone=input("",false,"probe.example (delegated to this observer)");
    page.add(page.body,dnsZone);page.gap(9);
    page.heading("Optional expected VPN resolvers");
    EditText expected=input("",false,"Public resolver IPs, separated by commas");
    page.add(page.body,expected);page.gap(9);
    TextView feedback=page.text("Do not enter your pairing token or WireGuard private key.",13,DesignSystem.MUTED,false);
    feedback.setAccessibilityLiveRegion(View.ACCESSIBILITY_LIVE_REGION_POLITE);
    page.add(page.body,feedback);
    page.bottomAction("Save receiver",()->{
      try{
        ControlPrivateVpn.configureUploadObserver(this,endpoint.getText().toString().strip(),
            credential.getText().toString().strip(),dnsZone.getText().toString().strip(),expected.getText().toString().strip());
        credential.setText("");page.dialog.dismiss();showVpnUploadActions();
      }catch(IllegalArgumentException invalid){
        feedback.setText("Check the HTTPS receiver URL, observer key, and optional DNS zone and resolver addresses.");
      }catch(Exception unavailable){feedback.setText("Could not save the receiver securely.");}
    });
    page.show();
  }
  private void confirmVpnUpload(boolean baseline,boolean sustained){
    new AlertDialog.Builder(this).setTitle(baseline?"Record direct upload baseline":"Compare VPN upload")
      .setMessage((sustained?"Send generated data for about 30 seconds, up to 512 MiB.":
          "Send 12 MiB of generated data.")+" The configured HTTPS receiver sees your public address. "+
        "Use the same physical network for both checks and compare within 15 minutes. "+
        "This measures upload only; it is not a DNS leak test.")
      .setNegativeButton("Cancel",null).setPositiveButton("Measure upload",(dialog,which)->{
        final android.content.Context app=getApplicationContext();
        try{vpnObservationIo.execute(()->{
          String summary;
          try{
            JSONObject row=ControlVpnVerification.measureUpload(app,baseline,sustained);
            summary=String.format(Locale.ROOT,"%s acknowledged upload: %.2f Mbps · %s",sustained?"Sustained":"Median short",
                row.getDouble("sample_mbps"),row.getString("observed_family"));
            if(sustained)summary+=String.format(Locale.ROOT,"\n%.1f s · %d MiB independently received%s",
                row.getDouble("sample_seconds"),row.getLong("acknowledged_bytes")/(1024*1024),
                row.optBoolean("complete_window")?"":" · incomplete comparison window");
            if(baseline)summary+=row.optBoolean("baseline_saved")?
                "\nDirect baseline saved for this network and boot.":"\nMeasurement or physical network identity did not qualify; baseline not saved.";
            else if(row.optBoolean("baseline_available")){
              summary+=String.format(Locale.ROOT,"\n%.0f%% of direct upload.",100*row.getDouble("upload_ratio"));
              summary+=row.optBoolean("upload_meets_75_percent")?
                "\nThe measured upload met the 75% target.":"\nThe upload target was not established.";
            }else summary+="\nNo matched direct baseline for this observer, network and address family.";
          }catch(Exception unavailable){
            summary="No acknowledged upload comparison. Check that the receiver, observed egress and network are stable.";
          }
          final String message=summary;
          runOnUiThread(()->{
            if(!destroyed&&!isFinishing())new AlertDialog.Builder(this).setTitle("Upload evidence").setMessage(message)
                .setPositiveButton("Close",null).show();
          });
        });}catch(java.util.concurrent.RejectedExecutionException stopped){toast("Upload measurement unavailable.");}
      }).show();
  }
  private void confirmVpnBidirectional(boolean baseline){
    new AlertDialog.Builder(this).setTitle(baseline?"Record combined direct baseline":"Compare VPN upload and download")
      .setMessage("Download and upload in sequence for roughly one minute, at most 1 GiB in total. "+
        "Cloudflare and your observer see the public address. Use the same physical network and compare within 15 minutes.")
      .setNegativeButton("Cancel",null).setPositiveButton("Measure both",(dialog,which)->{
        final android.content.Context app=getApplicationContext();
        try{vpnObservationIo.execute(()->{
          String summary;
          try{
            JSONObject row=ControlVpnVerification.measureBidirectional(app,baseline);
            JSONObject down=row.getJSONObject("download"),up=row.getJSONObject("upload");
            summary=String.format(Locale.ROOT,"Download: %.2f Mbps\nUpload: %.2f Mbps",
                down.getDouble("sample_mbps"),up.getDouble("sample_mbps"));
            if(baseline)summary+=row.optBoolean("baseline_saved")?
                "\nCombined baseline saved on this network.":"\nBoth directions did not complete a qualifying window.";
            else{
              if(!down.isNull("speed_ratio")&&!up.isNull("upload_ratio"))summary+=String.format(Locale.ROOT,
                "\nCompared with direct: %.0f%% down, %.0f%% up.",100*down.getDouble("speed_ratio"),100*up.getDouble("upload_ratio"));
              summary+=row.optBoolean("sustained_bidirectional_target_verified")?
                "\nBoth measured directions met the 75% target.":"\nThe two-direction target was not established.";
            }
          }catch(Exception unavailable){
            String reason=unavailable.getMessage();
            summary=reason!=null&&reason.startsWith("Record a combined direct baseline")?reason:
                "No matched two-direction result. Check the observer and network, then record a direct baseline first.";
          }
          final String message=summary;
          runOnUiThread(()->{
            if(!destroyed&&!isFinishing())new AlertDialog.Builder(this).setTitle("Two-direction VPN evidence")
                .setMessage(message).setPositiveButton("Close",null).show();
          });
        });}catch(java.util.concurrent.RejectedExecutionException stopped){toast("Measurement unavailable.");}
      }).show();
  }
  private void confirmVpnDns(boolean baseline){
    new AlertDialog.Builder(this).setTitle(baseline?"Observe direct DNS":"Observe VPN DNS")
      .setMessage("Use Android DNS on this connection to look up a random name in your delegated test zone. "+
        "Your observer will see which recursive resolvers reach it. This cannot certify every app or prove there are no leaks.")
      .setNegativeButton("Cancel",null).setPositiveButton("Check DNS",(dialog,which)->{
        final android.content.Context app=getApplicationContext();
        try{vpnObservationIo.execute(()->{
          String summary;
          try{
            JSONObject row=ControlVpnVerification.observeDns(app,baseline);
            JSONArray list=row.getJSONArray("observed_resolvers");
            java.util.List<String> resolvers=new java.util.ArrayList<>();
            for(int i=0;i<list.length();i++)resolvers.add(list.getString(i));
            summary="Observed recursive resolvers: "+String.join(", ",resolvers);
            summary+="\nDNS records requested: "+
                (row.optBoolean("a_query_observed")?(row.optBoolean("aaaa_query_observed")?"A and AAAA":"A"):"AAAA");
            if(baseline)summary+=row.optBoolean("baseline_saved")?
                "\nDirect baseline saved for this connection.":"\nDirect baseline not saved.";
            else summary+=switch(row.optString("resolver_comparison","")){
              case "same_observed_resolver_set"->"\nThe same resolvers reached the observer. That does not establish a leak.";
              case "different_observed_resolver_set"->"\nDifferent resolvers reached the observer. That does not establish leak-free routing.";
              case "partially_shared_resolvers"->"\nSome resolvers were shared with the direct sample.";
              default->"\nNo matched direct sample or verified tunnel evidence.";
            };
            if(row.optBoolean("expected_resolver_list_checked")){
              JSONArray unexpected=row.getJSONArray("unexpected_resolvers");
              if(unexpected.length()==0)summary+="\nThe observed resolvers matched your configured list.";
              else{
                java.util.List<String> outside=new java.util.ArrayList<>();
                for(int i=0;i<unexpected.length();i++)outside.add(unexpected.getString(i));
                summary+="\nUnexpected DNS resolvers: "+String.join(", ",outside);
              }
            }
          }catch(Exception unavailable){
            summary="No authoritative DNS observation. Check the delegated zone, observer and current network.";
          }
          final String message=summary;
          runOnUiThread(()->{
            if(!destroyed&&!isFinishing())new AlertDialog.Builder(this).setTitle("DNS evidence").setMessage(message)
                .setPositiveButton("Close",null).show();
          });
        });}catch(java.util.concurrent.RejectedExecutionException stopped){toast("DNS observation unavailable.");}
      }).show();
  }
  private static String vpnAddressComparison(JSONObject evidence){
    switch(evidence.optString("dual_stack_egress")){
      case "both_public_addresses_changed":return "Both public addresses changed.";
      case "unchanged_public_address_detected":return "At least one public address stayed the same.";
      case "one_or_more_families_unobserved":return "Could not compare both IPv4 and IPv6.";
      default:return "No valid dual-stack comparison.";
    }
  }
  private void showVpnSustainedMeasurement(boolean baseline){
    new AlertDialog.Builder(this).setTitle(baseline?"Record longer normal baseline":"Compare longer VPN sample")
      .setMessage("This deliberate network test contacts ipify and Cloudflare and downloads up to 512 MiB over about 30 seconds. "+
        "Use the same physical network for both checks and complete the comparison within 15 minutes. "+
        "A capped, interrupted or changed-network sample is not a valid comparison. "+
        "No private files, keys or credentials are sent. External DNS/IPv6 leak, provider trust and indefinite throughput are not certified.")
      .setNegativeButton("Cancel",null).setPositiveButton("Run measurement",(dialog,which)->io.execute(()->{
        String report;
        try{
          JSONObject evidence=ControlVpnVerification.measureSustained(getApplicationContext(),baseline);
          StringBuilder out=new StringBuilder();
          out.append("Observed download throughput: ").append(String.format(java.util.Locale.ROOT,"%.2f",evidence.optDouble("sample_mbps"))).append(" Mbps")
            .append("\nDuration: ").append(String.format(java.util.Locale.ROOT,"%.1f",evidence.optDouble("sample_seconds"))).append(" s")
            .append("\nDownloaded: ").append(evidence.optLong("sample_bytes")/(1024*1024)).append(" MiB")
            .append("\nComplete stable window: ").append(evidence.optBoolean("complete_window")?"yes":"no");
          if(baseline)out.append(evidence.optBoolean("baseline_saved")?
            "\nBaseline saved; activate VPN and compare within 15 minutes.":"\nBaseline not accepted.");
          else if(evidence.optBoolean("baseline_available")){
            out.append("\nMeasured ratio: ").append(Math.round(evidence.optDouble("speed_ratio")*100)).append("%")
              .append("\nPublic IPv4 replacement: ").append(evidence.optBoolean("ip_replacement_verified")?"observed":"not verified")
              .append("\nPublic IPv6 replacement: ").append(evidence.optBoolean("ipv6_replacement_verified")?"observed":"not verified")
              .append("\n").append(vpnAddressComparison(evidence))
              .append("\nMatched download meets 75% target: ").append(evidence.optBoolean("matched_30_second_sample_threshold_met")?"yes":"not established");
          }else out.append("\nNo comparable recent baseline.");
          report=out+"\n\nUpload was not measured. This download sample does not verify the bidirectional speed target or leak-free routing.";
        }catch(Exception failure){report="Longer throughput check did not establish a result. "+failure.getClass().getSimpleName();}
        String result=report;runOnUiThread(()->{
          if(!destroyed)new AlertDialog.Builder(this).setTitle("Longer VPN test evidence").setMessage(result).setPositiveButton("Close",null).show();
        });
      })).show();
  }

  private void showVpnDetails(){
    final OwnerWorkspace page=new OwnerWorkspace(this,"IP and location protection");
    final LinearLayout privacy=card();rowTitle(privacy,"IP and location protection",null,icon("globe",DesignSystem.TEAL,23));gap(privacy,12);
    ControlTorRouteService.State state=ControlTorRouteService.status();
    TextView title=t(state.detail(),18,DesignSystem.TEXT,true);wide(privacy,title);gap(privacy,8);
    TextView verification=t("",13,DesignSystem.MUTED,false);wide(privacy,verification);gap(privacy,10);
    TextView nexusRoute=t("",13,DesignSystem.MUTED,false);wide(privacy,nexusRoute);gap(privacy,10);
    boolean requested=ControlTorRouteService.ownerProtectionRequested(this);
    boolean starting=requested||!"off".equals(state.phase());
    if(starting){
      button(privacy,"Disable protection","power",true,()->{page.dialog.dismiss();startService(new Intent(this,ControlTorRouteService.class).setAction(ControlTorRouteService.ACTION_DISABLE));handler.postDelayed(this::showVpnDetails,500);});
      if("off".equals(state.phase())&&requested)
        button(privacy,"Resume protection","shield",false,()->{page.dialog.dismiss();beginAccountFreeProtection();});
      if(state.tunnel())button(privacy,"Change exit","globe",false,()->{
        if(ControlTorRouteService.verifiedRoute()==null||!ControlNexusRoutePublisher.hasCurrentRoute(this)){toast("Wait for the current protected exit to be verified.");return;}
        startService(new Intent(this,ControlTorRouteService.class).setAction(ControlTorRouteService.ACTION_ROTATE));
      });
    }else{
      wide(privacy,t("Account-free Tor routing conceals your public IP without provider accounts or manual profiles. Android’s network permission is used only to route the phone’s connections. Some UDP-dependent apps may not work through Tor.",14,DesignSystem.MUTED,false));gap(privacy,10);
      button(privacy,"Enable whole-phone protection","shield",true,()->{page.dialog.dismiss();beginAccountFreeProtection();});
    }
    page.add(page.body,privacy);
    // Keep an explicit independent IP observation alongside the actual
    // protection state, regardless of which screen opened this workspace.
    page.row("globe","Verify public IP","Check the exit seen by external sites now",()->{page.dialog.dismiss();showVpnVerification();});
    page.heading("Protection scope");
    if(!starting)page.row("globe","Private web · no setup","Use the already verified account-free browser route. Other apps remain direct.",()->{page.dialog.dismiss();startActivity(new Intent(this,TorActivity.class));});
    else page.row("globe","Open protected browser","Use the normal browser after the current account-free exit is verified.",()->{
      if(ControlTorRouteService.verifiedRoute()==null||!ControlNexusRoutePublisher.hasCurrentRoute(this)){
        toast("The current protected route is not yet verified. Wait for recovery.");return;
      }
      page.dialog.dismiss();startActivity(new Intent(this,BrowserActivity.class));
    });
    page.row("settings","Android network permission","Inspect the Android system routing authorization. GPS permissions remain separate.",()->{try{startActivity(new Intent(Settings.ACTION_VPN_SETTINGS));}catch(Exception ignored){toast("Android network settings unavailable.");}});
    // Existing owner-owned private links remain accessible, but are no
    // longer the automatic IP concealment system or a setup prerequisite.
    try{if(ControlPrivateVpn.status(this).optBoolean("active")||ControlPrivateVpn.providerDocumentNames(this).length>0)
      page.row("settings","Existing private connection","Manage an earlier authorized connection separately.",()->{page.dialog.dismiss();showLegacyVpnDetails();});}catch(Exception unavailable){/* Unreadable legacy state is not a new account-free route. */}
    page.show();
    Runnable refresh=new Runnable(){public void run(){if(destroyed||!page.dialog.isShowing())return;ControlTorRouteService.State now=ControlTorRouteService.status();
      boolean held=ControlTorRouteService.ownerProtectionRequested(MainActivity.this);
      title.setText(held&&"off".equals(now.phase())?"Protection requested; restoration pending. "+now.detail():now.detail());
      verification.setText("ip_verified".equals(now.phase())&&ControlTorRouteService.verifiedRoute()!=null&&ControlNexusRoutePublisher.hasCurrentRoute(MainActivity.this)?ControlTorRouteIdentity.describeExit(now.ip(),now.independentIp(),now.country())+" "+(now.ipReplaced()?"IP replacement measured against the initial direct baseline on the comparable observed network. ":"No current comparable direct-network baseline. ")+"DNS/IPv6 leak qualification remains separate.":now.tunnel()?"Android TUN retained; public exit and complete traffic coverage are not yet verified.":"No verified whole-phone public exit or Android traffic hold yet.");
      nexusRoute.setText(switch(ControlNexusRoutePublisher.nexusRouteStatus(MainActivity.this)){
        case LOCAL_UNAVAILABLE -> "Nexus Download: no verified current Control protection route.";
        case PEER_UNAVAILABLE -> "Nexus Download: current approved partner identity unavailable. Review existing partner approval.";
        case AWAITING_ACKNOWLEDGEMENT -> "Nexus Download: current route not yet acknowledged. Protected Browser download handoff waits for the signed receipt.";
        case ACKNOWLEDGED -> "Nexus Download: current protected route acknowledged by the approved partner. Actual download traffic has not been measured here.";
      });
      handler.postDelayed(this,1500);}};
    page.dialog.setOnDismissListener(d->handler.removeCallbacks(refresh));refresh.run();
  }
  private void beginAccountFreeProtection(){
    try{if(activeVpnRoute()||ControlPrivateVpn.status(this).optBoolean("active")){toast("Disconnect the existing Android connection before enabling account-free protection.");showVpnDetails();return;}}
    catch(Exception unavailable){toast("Existing network route could not be verified.");return;}
    if(!ControlTorRouteService.available(this)){
      boolean bundled=UpdateManager.bundledNetworkComponent(this);
      AlertDialog.Builder install=new AlertDialog.Builder(this).setTitle("Asterion network component required")
        .setMessage("One-time Android installation of the signed Asterion relay component. No VPN provider, account or manual profile. The component has no separate launcher and is controlled from this screen.")
        .setNegativeButton("Close",(d,w)->showVpnDetails()).setNeutralButton("Private web",(d,w)->startActivity(new Intent(this,TorActivity.class)));
      if(bundled)install.setPositiveButton("Install component",(d,w)->UpdateManager.installBundledNetworkComponent(this,this::toast));
      install.show();return;
    }
    try{Intent permission=android.net.VpnService.prepare(this);if(permission==null)enableAccountFreeProtection();else startActivityForResult(permission,ACCOUNT_FREE_ROUTE_REQUEST);}
    catch(Exception unavailable){toast("Android network authorization unavailable.");}
  }
  private void enableAccountFreeProtection(){
    try{startForegroundService(new Intent(this,ControlTorRouteService.class).setAction(ControlTorRouteService.ACTION_ENABLE));handler.postDelayed(this::showVpnDetails,500);}
    catch(Exception unavailable){toast("Could not begin the account-free route.");}
  }
  private void showLegacyVpnDetails(){
    try{
      JSONObject tunnel=vpnDisplaySnapshot();
      boolean active=tunnel.optBoolean("active"),full=tunnel.optBoolean("full_tunnel_owner_approved");
      boolean systemVpn=!active&&activeVpnRoute();
      boolean changing=tunnel.optBoolean("transition_in_progress");
      OwnerWorkspace page=new OwnerWorkspace(this,"IP and location protection");
      LinearLayout privacy=card();
      rowTitle(privacy,"IP and location protection",null,icon("globe",DesignSystem.TEAL,23));
      gap(privacy,12);
      String current=changing?"Connection changing…":
        systemVpn?"An external Android tunnel is active. Its public exit has not been checked here.":
        active?(tunnel.optBoolean("active_profile_verified")?
          full?"Whole-phone protection active. Location not checked.":"Private routes only. Public location is not protected.":
          "Tunnel active; the current public exit could not be verified."):
        "Protection off";
      TextView publicStatus=t(current,19,DesignSystem.TEXT,true);wide(privacy,publicStatus);
      TextView exitEvidence=t("",13,DesignSystem.MUTED,false);
      exitEvidence.setVisibility(View.GONE);wide(privacy,exitEvidence);
      gap(privacy,9);
      if(!changing){
        if(!active&&!systemVpn){
          wide(privacy,t("Control can hide your public IP using a verified network exit. Whole-phone protection uses a free provider or existing regional connection; private web access needs no account or VPN profile.",14,DesignSystem.MUTED,false));
          gap(privacy,6);
          wide(privacy,t("Connect checks your addresses with ipify and Cloudflare before and after connecting. Your GPS location won’t change.",12,DesignSystem.MUTED,false));
        }
        gap(privacy,12);
        if(active||systemVpn)button(privacy,"Check location","globe",true,()->{page.dialog.dismiss();showVpnVerification();});
        else button(privacy,"Enable protection","shield",true,()->{
          if(!page.dialog.isShowing())return;
          page.dialog.dismiss();beginDefaultRegionalExit();
        });
      }
      page.add(page.body,privacy);
      page.heading("Protection scope");
      page.row("globe","Private web · no setup","Alternative: protect websites through Tor without Android tunnel consent. Other apps are not protected; active content is restricted.",()->{
        page.dialog.dismiss();startActivity(new Intent(this,TorActivity.class));
      });
      if(active&&full&&!changing){
        if(ControlPrivateVpn.canSwitchProtected(this)&&ControlPrivateVpn.defaultProtectedAlternative(this)!=null)
          page.row("globe","Change location","Use the next eligible location automatically",()->{
            page.dialog.dismiss();switchDefaultRegion();
          });
        else if(!tunnel.optBoolean("android_blocks_traffic_without_vpn")&&ControlPrivateVpn.defaultProtectedAlternative(this)!=null)
          page.row("shield","Protect location changes","Use Android’s block-without-VPN setting during handoff",()->{
            page.dialog.dismiss();showProtectedSwitchSetup();
          });
      }
      if(active){
        boolean blocks=tunnel.optBoolean("android_blocks_traffic_without_vpn");
        page.row("power","Disable protection",blocks?"Android will still block access without a VPN":"Return to your direct connection",()->{
          Runnable stop=()->{
            page.dialog.dismiss();ControlPrivateVpn.disconnect(this,message->{
              if(!destroyed){toast(message);showVpnDetails();}
            });
          };
          try{
            if(ControlPrivateVpn.status(this).optBoolean("android_blocks_traffic_without_vpn"))
              new AlertDialog.Builder(this).setTitle("Disconnect the VPN?")
                .setMessage("Android will continue blocking internet traffic without a VPN. This also clears Control’s saved approval to restart this profile.")
                .setNegativeButton("Keep VPN",null).setPositiveButton("Disconnect",(d,w)->stop.run()).show();
            else stop.run();
          }catch(Exception unavailable){toast("VPN protection state unavailable. No disconnect was requested.");}
        });
      }
      page.heading("More");
      if(!active&&!systemVpn&&!changing&&ControlPrivateVpn.providerDocumentNames(this).length>1)
        page.row("globe","Saved locations","Use another location already on this phone",()->{
          page.dialog.dismiss();showVpnSavedLocations();
        });
      if(systemVpn)page.row("settings","Android VPN settings","Inspect Android’s existing connection; Control will not replace it",()->{
        try{startActivity(new Intent(Settings.ACTION_VPN_SETTINGS));}
        catch(Exception unavailable){toast("Android VPN settings unavailable.");}
      });
      page.row("settings","Android location settings","Manage actual location access separately from the VPN",()->{
        try{startActivity(new Intent(Settings.ACTION_LOCATION_SOURCE_SETTINGS));}
        catch(Exception unavailable){toast("Android location settings unavailable.");}
      });
      page.row("activity","Connection details","Windows link, route and tunnel evidence",()->{page.dialog.dismiss();showVpnConnectionEvidence();});
      page.show();
      Runnable showLatest=new Runnable(){
        @Override public void run(){
          if(destroyed||!page.dialog.isShowing())return;
          if(remoteHostResumed){
            // After Android settings or a completed transition, refresh the
            // available actions as well as the label. Never start a connection
            // here or replace a sheet under a consent/confirmation dialog.
            if(page.root.hasWindowFocus()){
              boolean changed=ControlPrivateVpn.menuChanged(tunnel);
              if(!active&&!changing)try{changed|=systemVpn!=activeVpnRoute();}
              catch(RuntimeException unknown){/* Unknown is not a disconnect. */}
              if(changed){page.dialog.dismiss();showVpnDetails();return;}
            }
            applyExitSummary(publicStatus,exitEvidence,current,systemVpn||(active&&full));
          }else{
            publicStatus.setText(systemVpn?"Waiting for current VPN status…":current);
            publicStatus.setTextColor(DesignSystem.TEXT);
            exitEvidence.setVisibility(View.GONE);
          }
          // Revalidate local route and freshness only. Never send another probe from here.
          handler.postDelayed(this,2500);
        }
      };
      page.dialog.setOnDismissListener(dialog->handler.removeCallbacks(showLatest));
      showLatest.run();
    }catch(Exception e){toast("VPN status unavailable.");}
  }
  // Keep installations with existing private locations usable without
  // sending a new owner through a provider or document picker.
  private void showVpnSavedLocations(){
    try{
      if(!vpnRouteStillFree()){showVpnDetails();return;}
      OwnerWorkspace page=new OwnerWorkspace(this,"Saved locations");
      for(String label:ControlPrivateVpn.providerDocumentNames(this)){
        String country=ControlPrivateVpn.savedExitTarget(this,label);
        page.row("globe",exitCountryName(country),label,()->{
          try{
            if(!vpnRouteStillFree()){page.dialog.dismiss();showVpnDetails();return;}
            ControlPrivateVpn.selectProviderDocument(this,label);page.dialog.dismiss();showVpnDetails();
          }catch(Exception unavailable){toast("Could not select that location. Nothing was changed.");}
        });
      }
      page.show();
    }catch(Exception unavailable){toast("Saved locations are unavailable.");}
  }

  private void applyExitSummary(TextView status,TextView detail,String initial,boolean expectsVpnRoute){
    ControlVpnVerification.ExitSummary summary=ControlVpnVerification.currentExitSummary(this);
    if(summary==null){
      String current=initial;
      if(expectsVpnRoute){
        boolean present;
        try{present=activeVpnRoute();}catch(RuntimeException unavailable){present=false;}
        if(!present)current="VPN route unavailable. Public exit not verified.";
      }
      status.setText(current);status.setTextColor(DesignSystem.TEXT);
      detail.setText("");detail.setVisibility(View.GONE);
      return;
    }
    boolean foreign="foreign_exit_observed".equals(summary.outcome());
    String where=VpnEvidencePolicy.validExitCountry(summary.country())?exitCountryName(summary.country()):"Not established";
    status.setText(switch(summary.outcome()){
      case "foreign_exit_observed"->"Foreign exit observed: "+where;
      case "wrong_country"->"Requested country not reached";
      case "same_country"->"Public country stayed the same";
      case "country_family_conflict"->"IPv4 and IPv6 report different countries";
      case "address_replacement_unverified"->"Foreign exit observed · IP replacement incomplete";
      default->"Country change not established";
    });
    status.setTextColor(foreign?DesignSystem.TEAL:DesignSystem.WARNING);
    detail.setText("Last check on this connection: "+where+(summary.family().isEmpty()?"":" ("+summary.family()+")")+
      ". This does not verify how a particular site sees your location.");
    detail.setVisibility(View.VISIBLE);
  }
  private void showVpnConnectionEvidence(){
    // The menu can outlive a disconnect or the Windows return proof.
    // Read local status once on tap; never initiate a measurement here.
    JSONObject tunnel;
    try{tunnel=vpnDisplaySnapshot();}
    catch(Exception unavailable){toast("VPN status unavailable.");return;}
    OwnerWorkspace page=new OwnerWorkspace(this,"VPN connection details");
    page.add(page.body,page.text("Snapshot when opened. Reopen for the latest status.",13,DesignSystem.MUTED,false));
    boolean active=tunnel.optBoolean("active");
    page.heading("Control access");
    page.add(page.body,page.text(!active?"Not measured with VPN off.":tunnel.optBoolean("control_coexistence_roundtrip_verified")?
      "Windows link verified in both directions.":"Waiting for a verified Windows return connection.",14,DesignSystem.TEXT,true));
    page.heading("Tunnel");
    page.add(page.body,page.text(active?"WireGuard running":"WireGuard stopped",14,DesignSystem.TEXT,true));
    if(!tunnel.optString("peer_statistics_error_code","").isEmpty()){
      page.add(page.body,page.text("Peer handshake and transfer totals unavailable. Reopen to check again.",13,DesignSystem.WARNING,false));
    }else{
      page.add(page.body,page.text(tunnel.optBoolean("peer_reachability_verified")?"Peer handshake verified.":"Peer handshake not verified.",13,DesignSystem.MUTED,false));
      page.add(page.body,page.text("Data transferred: "+tunnel.optLong("real_bytes_received",0)/1024+
          " KiB received / "+tunnel.optLong("real_bytes_sent",0)/1024+" KiB sent",13,DesignSystem.MUTED,false));
    }
    if(!tunnel.optString("error_code","").isEmpty())
      page.add(page.body,page.text("The last connection check found a problem. Recheck your VPN status.",13,DesignSystem.WARNING,false));
    page.show();
  }
  private JSONObject vpnDisplaySnapshot()throws Exception{
    JSONObject tunnel=ControlPrivateVpn.status(this);
    // The backend reports state and statistics errors in the same field.
    // If the state read failed, false is the default, not evidence of a stop.
    // A statistics error after a confirmed UP still leaves that state usable.
    if(!tunnel.optBoolean("active")&&!tunnel.optString("peer_statistics_error_code","").isEmpty())
      throw new IllegalStateException("Tunnel state unavailable");
    return tunnel;
  }
  private String exitCountryName(String country){return new Locale("",country).getDisplayCountry();}
  private void confirmImportedProviderWithoutBaseline(ControlPrivateVpn.DefaultRegionalConnection plan){
    new AlertDialog.Builder(this).setTitle("Try your saved VPN location?")
      .setMessage("Control couldn’t check both of your internet addresses. Your saved location is "+
        exitCountryName(plan.country())+". If you continue, Control will check that the tunnel's IPv4 and IPv6 both report that country. It cannot prove a country change or IP replacement without the direct baseline.")
      .setNegativeButton("Cancel",(d,w)->showVpnDetails()).setPositiveButton("Connect",(d,w)->{
        pendingExitProfile=plan.profile();pendingExitCountry=plan.country();
        pendingDirectCountry="";pendingDirectExitEpoch=-1L;pendingProviderWithoutBaseline=true;
        requestVpnConsentAndConnect();
      }).show();
  }

  // This wait belongs to the visible Connect action, not the process-owned
  // verification of a tunnel already admitted by Android.
  @Override protected void onStop(){
    if(vpnSetup!=null)vpnSetup.cancel();
    super.onStop();
  }
  private void beginDefaultRegionalExit(){
    if(destroyed||!remoteHostResumed||foregroundActivity()!=this||
        vpnSetup!=null||pendingVpnKeepLan||pendingVpnApproved)return;
    try{
      JSONObject tunnel=vpnDisplaySnapshot();
      if(activeVpnRoute()||tunnel.optBoolean("active")||tunnel.optBoolean("transition_in_progress")){
        showVpnDetails();return;
      }
      VpnSetup setup=new VpnSetup(ControlPrivateVpn.regionalPairing(this));
      vpnSetup=setup;
      setup.page.show();
      // Discover the actual direct exit first. No configured PC relay
      // or manually imported document is required to start provider setup.
      checkRegionalExit(setup,false);
    }catch(Exception unavailable){
      if(vpnSetup!=null)vpnSetup.cancel();
      toast("Could not check your VPN connection.");
    }
  }

  private VpnSetup vpnSetup;
  private final class VpnSetup implements Runnable {
    final String pairing;
    final OwnerWorkspace page=new OwnerWorkspace(MainActivity.this,"Connecting to VPN");
    final TextView message=page.text("Checking your connection…",16,DesignSystem.TEXT,true);
    volatile boolean cancelled;
    String directCountry="";
    long directEpoch=-1L,deadline;
    boolean waiting;

    VpnSetup(String pairing){
      this.pairing=pairing;
      page.add(page.body,message);
      page.bottomAction("Cancel",this::cancel);
      page.dialog.setOnDismissListener(ignored->cancel());
    }
    void cancel(){
      cancelled=true;waiting=false;
      handler.removeCallbacks(this);
      if(vpnSetup==this)vpnSetup=null;
      if(page.dialog.isShowing())page.dialog.dismiss();
    }
    boolean current(){
      if(!cancelled&&vpnSetup==this&&!destroyed&&remoteHostResumed&&
          foregroundActivity()==MainActivity.this&&page.dialog.isShowing())return true;
      cancel();return false;
    }
    void failed(String reason,boolean link){
      if(!current())return;
      cancel();
      OwnerWorkspace issue=new OwnerWorkspace(MainActivity.this,"VPN not started");
      issue.add(issue.body,issue.text(reason,16,DesignSystem.TEXT,true));
      if(link)issue.row("devices","Connections","Check your computer and phone access",()->{
        issue.dialog.dismiss();show(3);
      });
      issue.bottomAction("Try again",()->{
        if(!issue.dialog.isShowing())return;
        issue.dialog.dismiss();beginDefaultRegionalExit();
      });
      issue.show();
    }
    void awaitLink(){
      if(!current())return;
      if(pairing.isEmpty()){
        failed("Connect your computer and allow phone access in Connections first.",true);return;
      }
      try{
        if(!pairing.equals(ControlPrivateVpn.regionalPairing(MainActivity.this))){
          failed("Your computer connection changed. Try again.",true);return;
        }
        // Never call startAgent/fullRepair: those can change owner settings.
        // Wake only the previously enabled service. It rechecks consent itself.
        if(!ManagedRegionalProvisioner.available()){
          message.setText("Waiting for your computer. Keep it online and leave this screen open.");
          if(AgentService.running)PhoneDirectMcp.networkChanged();
          else startForegroundService(new Intent(MainActivity.this,AgentService.class));
        }
        deadline=android.os.SystemClock.elapsedRealtime()+25_000L;
        waiting=true;run();
      }catch(Exception unavailable){failed("Could not reach your computer.",true);}
    }
    @Override public void run(){
      if(!waiting||!current())return;
      try{
        if(!pairing.equals(ControlPrivateVpn.regionalPairing(MainActivity.this))){
          failed("Your computer connection changed. Try again.",true);return;
        }
        if(android.os.SystemClock.elapsedRealtime()>=deadline){
          failed("Your computer did not reconnect. Check that it is online and try again.",true);return;
        }
        // Poll local session state only. Never replay a lease request here.
        if(!ManagedRegionalProvisioner.available()){handler.postDelayed(this,1000L);return;}
        waiting=false;
        if(!vpnRouteStillFree()){cancel();showVpnDetails();return;}
        checkRegionalExit(this,true);
      }catch(Exception unavailable){failed("Could not confirm your computer connection.",true);}
    }
  }
  private boolean vpnRouteStillFree()throws Exception{
    JSONObject tunnel=vpnDisplaySnapshot();
    return !activeVpnRoute()&&!tunnel.optBoolean("active")&&!tunnel.optBoolean("transition_in_progress");
  }
  private void checkRegionalExit(VpnSetup setup,boolean checkManagedFirst){
    if(!setup.current())return;
    boolean needBaseline=setup.directCountry.isEmpty();
    setup.message.setText(checkManagedFirst?"Checking for a VPN location…":"Checking your current location…");
    try{vpnObservationIo.execute(()->{
      JSONObject observed=null;
      String offered="",failure="";
      try{
        if(setup.cancelled)return;
        if(checkManagedFirst)offered=ManagedRegionalProvisioner.configuredCountry(getApplicationContext(),setup.pairing);
        if(needBaseline&&!setup.cancelled)observed=ControlVpnVerification.observeExit(getApplicationContext());
      }catch(ManagedRegionalProvisioner.Rejected unavailable){failure=unavailable.getMessage();}
      catch(Exception unavailable){if(checkManagedFirst&&offered.isEmpty())
        failure="Could not check VPN locations on your computer. Make sure it is online.";}
      final JSONObject direct=observed;
      final String relayCountry=offered,preflightFailure=failure;
      runOnUiThread(()->{
        if(!setup.current())return;
        try{
          if(!preflightFailure.isEmpty()){
            // A paired computer without an eligible exit is not a reason
            // to give a manual-profile workflow to the owner.
            setup.cancel();offerAutomaticVpnProvider(setup.directCountry);return;
          }
          if(!vpnRouteStillFree()){setup.cancel();showVpnDetails();return;}
          if(needBaseline){
            if(direct==null||!"normal_baseline".equals(direct.optString("exit_comparison"))||
                direct.optLong("direct_evidence_epoch",-1)<0||
                !"IPv4 and IPv6".equals(direct.optString("country_observed_address_family"))){
              ControlPrivateVpn.DefaultRegionalConnection imported=ControlPrivateVpn.importedProviderConnection(this);
              if(imported==null){
                String known=direct==null?"":direct.optString("observed_country_code","");
                setup.cancel();offerAutomaticVpnProvider(known);return;
              }
              setup.cancel();confirmImportedProviderWithoutBaseline(imported);return;
            }
            String country=direct.getString("observed_country_code");
            long epoch=direct.getLong("direct_evidence_epoch");
            if(!ControlVpnVerification.sameDirectCountryBaseline(this,country,epoch)){
              setup.failed("Your network changed. Try again.",false);return;
            }
            ControlPrivateVpn.DefaultRegionalConnection plan=ControlPrivateVpn.prepareRegionalDefault(this,country);
            if(plan!=null){setup.cancel();continueDefaultRegionalExit(plan,country,epoch);return;}
            setup.directCountry=country;setup.directEpoch=epoch;
          }
          // An expired or same-country saved connection cannot skip relay
          // readiness. Reuse this exact recent baseline instead of probing twice.
          if(!checkManagedFirst){
            if(ManagedRegionalProvisioner.available()){checkRegionalExit(setup,true);return;}
            setup.cancel();offerAutomaticVpnProvider(setup.directCountry);return;
          }
          if(setup.directCountry.equals(relayCountry)){
            setup.cancel();offerAutomaticVpnProvider(setup.directCountry);return;
          }
          prepareManagedRegionalExit(setup,relayCountry);
        }catch(Exception unavailable){setup.failed("Could not prepare the VPN connection. Try again.",false);}
      });
    });}catch(java.util.concurrent.RejectedExecutionException stopped){setup.failed("Location check unavailable.",false);}
  }
  private void offerAutomaticVpnProvider(String directCountry){
    if(destroyed||foregroundActivity()!=this)return;
    String country=VpnEvidencePolicy.validExitCountry(directCountry)?directCountry:"";
    new AlertDialog.Builder(this).setTitle("Set up free VPN")
      .setMessage("Control will use Proton VPN’s official free WireGuard setup. Sign in or create a free account with Proton if required. Control selects a free foreign server, generates and saves the connection privately, then checks your public IP and location. No purchased plan or manual configuration file.")
      .setNegativeButton("Cancel",(d,w)->showVpnDetails())
      .setNeutralButton("Private web",(d,w)->startActivity(new Intent(this,TorActivity.class)))
      .setPositiveButton("Set up",(d,w)->{
        try{
          if(!vpnRouteStillFree()){showVpnDetails();return;}
          startActivityForResult(new Intent(this,VpnProviderEnrollmentActivity.class)
              .putExtra("direct_country",country),VPN_PROVIDER_ENROLLMENT_REQUEST);
        }catch(Exception unavailable){toast("Could not open private provider setup.");}
      }).show();
  }
  private void prepareManagedRegionalExit(VpnSetup setup,String offered)throws Exception{
    String country=setup.directCountry;
    long epoch=setup.directEpoch;
    if(!setup.current())return;
    if(!ControlVpnVerification.sameDirectCountryBaseline(this,country,epoch)){
      setup.failed("Your network changed. Try again.",false);return;
    }
    if(!ManagedRegionalProvisioner.available()||!setup.pairing.equals(ControlPrivateVpn.regionalPairing(this))){
      setup.failed("The computer connection changed. Try again.",true);return;
    }
    ManagedRegionalProvisioner.Pending attempt=ControlPrivateVpn.reserveManagedDefault(this,setup.pairing);
    setup.message.setText("Preparing your private connection…");
    try{vpnObservationIo.execute(()->{
      ManagedRegionalProvisioner.Lease lease=null;
      String error="Could not confirm a VPN location. Try again to check the same request.";
      boolean ended=false;
      try{
        if(setup.cancelled)return;
        if(ControlVpnVerification.sameDirectCountryBaseline(getApplicationContext(),country,epoch)&&!setup.cancelled)
          lease=ManagedRegionalProvisioner.request(getApplicationContext(),attempt,country);
        else error="Your network changed. Try again.";
      }catch(ManagedRegionalProvisioner.EnrollmentEnded retired){ended=true;error=retired.getMessage();}
      catch(ManagedRegionalProvisioner.Rejected unavailable){error=unavailable.getMessage();}
      catch(Exception unavailable){}
      final ManagedRegionalProvisioner.Lease admitted=lease;
      final String issue=error;
      final boolean retired=ended;
      runOnUiThread(()->{
        if(!setup.current())return;
        if(admitted==null){
          if(retired)try{ControlPrivateVpn.forgetEndedRegionalAttempt(this,attempt);}
          catch(Exception unavailable){setup.failed("Could not clear the expired request.",false);return;}
          setup.failed(issue,false);return;
        }
        try{
          if(!offered.equals(admitted.country())||!vpnRouteStillFree()||
              !setup.pairing.equals(ControlPrivateVpn.regionalPairing(this))){
            setup.failed("The VPN location or connection changed. Try again.",false);return;
          }
          ControlPrivateVpn.DefaultRegionalConnection plan=
              ControlPrivateVpn.acceptManagedDefault(this,attempt,admitted,country,epoch);
          setup.cancel();continueDefaultRegionalExit(plan,country,epoch);
        }catch(Exception unavailable){setup.failed("Could not verify the VPN location. Try again.",false);}
      });
    });}catch(java.util.concurrent.RejectedExecutionException stopped){setup.failed("VPN service unavailable.",false);}
  }
  private void continueDefaultRegionalExit(ControlPrivateVpn.DefaultRegionalConnection plan,String directCountry,long epoch){
    pendingExitProfile=plan.profile();pendingExitCountry=plan.country();
    pendingDirectCountry=directCountry;pendingDirectExitEpoch=epoch;pendingProviderWithoutBaseline=false;
    requestVpnConsentAndConnect();
  }
  private void clearPendingExitCheck(){
    pendingVpnKeepLan=false;pendingVpnApproved=false;
    pendingExitProfile="";pendingExitCountry="";pendingDirectCountry="";pendingDirectExitEpoch=-1L;pendingProviderWithoutBaseline=false;
  }
  private void showProtectedSwitchSetup(){
    new AlertDialog.Builder(this).setTitle("Protect traffic during a country switch")
      .setMessage("Android’s Always-on VPN and Block connections without VPN settings pause ordinary traffic during a switch. "+
        "Control needs a verified Windows relay instead of a paired LAN exception. "+
        "If you enable both settings, this exact approved profile can also resume when Android restarts the VPN. Other apps may have no internet until the tunnel comes up.")
      .setNegativeButton("Cancel",(d,w)->showVpnDetails())
      .setPositiveButton("Open Android VPN settings",(d,w)->{
        try{
          if(!ControlPrivateVpn.rememberForAndroidLockdown(this)){toast("Start a verified full-phone profile first.");return;}
          startActivity(new Intent(Settings.ACTION_VPN_SETTINGS));
        }catch(Exception unavailable){toast("Android VPN settings could not be opened.");}
      }).show();
  }
  private void switchDefaultRegion(){
    try{
      ControlPrivateVpn.RegionalExit choice=ControlPrivateVpn.defaultProtectedAlternative(this);
      if(choice==null||!ControlPrivateVpn.canSwitchProtected(this)){toast("No alternative location is ready.");showVpnDetails();return;}
      new AlertDialog.Builder(this).setTitle("Change location?")
        .setMessage("Control will try "+exitCountryName(choice.country())+
          " and check both public IPs using ipify and Cloudflare. Internet access may briefly pause.")
        .setNegativeButton("Cancel",(d,w)->showVpnDetails()).setPositiveButton("Change location",(dialog,which)->{
          OwnerWorkspace progress=new OwnerWorkspace(this,"Changing location");
          progress.add(progress.body,progress.text("Checking the old and new exit and the Windows relay…",15,DesignSystem.TEXT,true));
          progress.show();
          ControlPrivateVpn.switchProtected(this,choice,result->{
            if(destroyed)return;
            if(progress.dialog.isShowing())progress.dialog.dismiss();
            new AlertDialog.Builder(this).setTitle("Location change result").setMessage(result)
              .setPositiveButton("Done",(d,w)->showVpnDetails()).show();
          });
        }).show();
    }catch(Exception unavailable){toast("Could not find an alternative location.");showVpnDetails();}
  }
  private android.widget.RadioButton scopeOption(int id,String title,String description){
    android.widget.RadioButton option=new android.widget.RadioButton(this);
    option.setId(id);option.setText(title+"\n"+description);option.setTextSize(14);option.setTextColor(DesignSystem.TEXT);
    option.setButtonTintList(android.content.res.ColorStateList.valueOf(DesignSystem.PURPLE));
    option.setPadding(dp(12),dp(12),dp(12),dp(12));option.setMinimumHeight(dp(88));
    option.setBackground(DesignSystem.shape(this,DesignSystem.SURFACE2,DesignSystem.EDGE,14));return option;
  }
  private void requestVpnConsentAndConnect(){
    requestVpnConsentAndConnect(true);
  }
  private void requestVpnConsentAndConnect(boolean keepLan){
    try{
      if(!keepLan||destroyed||!remoteHostResumed||foregroundActivity()!=this||pendingExitProfile.isEmpty()){
        clearPendingExitCheck();return;
      }
      Intent permission=ControlPrivateVpn.consentIntent(this);
      if(permission!=null){
        pendingVpnKeepLan=true;
        startActivityForResult(permission,VPN_REQUEST);
      }else connectPreservedVpn();
    }catch(Exception e){clearPendingExitCheck();toast("Could not start the VPN. Try again.");}
  }
  private void resumeApprovedVpn(){
    // Android may return the permission result before onResume restores
    // foreground ownership. Do not persist approvals or consume them twice.
    if(!pendingVpnApproved||!remoteHostResumed)return;
    pendingVpnApproved=false;
    if(destroyed||foregroundActivity()!=this||pendingExitProfile.isEmpty()){
      clearPendingExitCheck();return;
    }
    try{connectPreservedVpn();}
    catch(Exception unavailable){clearPendingExitCheck();toast("Could not start the VPN. Try again.");}
  }
  private void connectPreservedVpn(){
    final String expectedProfile=pendingExitProfile,targetCountry=pendingExitCountry,directCountry=pendingDirectCountry;
    final long directEpoch=pendingDirectExitEpoch;
    final boolean noDirectBaseline=pendingProviderWithoutBaseline;
    clearPendingExitCheck();
    boolean exactImported=false;
    if(noDirectBaseline){
      try{
        ControlPrivateVpn.DefaultRegionalConnection current=ControlPrivateVpn.importedProviderConnection(this);
        exactImported=current!=null&&expectedProfile.equals(current.profile())&&targetCountry.equals(current.country());
      }catch(Exception unavailable){}
    }
    if(expectedProfile.isEmpty()||(noDirectBaseline?!exactImported:!ControlVpnVerification.sameDirectCountryBaseline(this,directCountry,directEpoch))){
      toast("The location check expired or the network changed. Connect again.");return;
    }
    OwnerWorkspace page=new OwnerWorkspace(this,"VPN connection");
    TextView title=page.text("Connecting…",23,DesignSystem.TEXT,true);
    page.add(page.body,title);page.gap(12);
    TextView details=page.text("Checking the saved Windows pairing, tunnel and return connection.",14,DesignSystem.MUTED,false);
    page.add(page.body,details);page.gap(18);
    android.widget.ProgressBar progress=new android.widget.ProgressBar(this);page.body.addView(progress,new LinearLayout.LayoutParams(dp(42),dp(42)));
    LinearLayout actions=v();actions.setVisibility(View.GONE);
    settingRow(actions,"refresh","Recheck connection","Check the current exit or try Connect again",()->{
      page.dialog.dismiss();
      try{
        if(ControlPrivateVpn.status(this).optBoolean("active")){showVpnVerification();return;}
        beginDefaultRegionalExit();
      }catch(Exception unavailable){toast("Connection status unavailable.");}
    });
    settingRow(actions,"devices","Repair Windows connection","Recover the existing paired link",()->{page.dialog.dismiss();fullRepair(false);});
    settingRow(actions,"shield","VPN status","Inspect the actual tunnel and network state",()->{page.dialog.dismiss();showVpnDetails();});
    page.add(page.body,actions);page.show();
    final boolean[] checking={false};
    java.util.function.Consumer<Long> verifyAdmitted=exactGeneration->{
      checking[0]=true;
      regionalVerificationIo.execute(()->finishVpnExitCheck(page,title,details,expectedProfile,targetCountry,directEpoch,exactGeneration,noDirectBaseline));
    };
    java.util.function.Consumer<String> connectionResult=message->{
      if(destroyed)return;
      if(!page.dialog.isShowing()){toast(message);return;}
      progress.setVisibility(View.GONE);details.setText(message);actions.setVisibility(View.VISIBLE);
      try{
        JSONObject state=ControlPrivateVpn.status(this);
        boolean up=state.optBoolean("active");
        title.setText(checking[0]?"Checking the new public exit…":up?"An existing VPN is active":"VPN not connected");
        title.setTextColor(DesignSystem.WARNING);
        String code=state.optString("error_code","");
        if(!code.isBlank()){
          String reason=switch(code){
            case "paired_lan_no_attached_route"->"The saved computer is not directly reachable on the current Wi-Fi or Ethernet network.";
            case "paired_lan_proof_rejected"->"Windows rejected the existing pairing proof.";
            case "paired_lan_worker_registration_missing"->"Windows could not find its saved phone registration.";
            case "paired_lan_timeout","paired_lan_connection_refused"->"The Windows worker did not answer the private network check.";
            case "paired_lan_post_activation_unverified"->"The return connection could not be confirmed after VPN activation.";
            case "authenticated_control_route_unverified"->"Check that your computer is online and paired with this phone.";
            case "vpn_rollback_unverified","default_exit_disconnect_unverified"->"Check the VPN in Android settings before continuing.";
            default->"Confirm your internet connection and try again.";
          };
          details.setText(message+"\n\n"+reason);
        }
      }catch(Exception unavailable){title.setText("Connection status unavailable");}
      updateHealth();checkHost();
    };
    ControlPrivateVpn.connect(this,true,expectedProfile,verifyAdmitted,connectionResult);
  }

  private void finishVpnExitCheck(OwnerWorkspace page,TextView title,TextView details,String profile,
                                  String target,long directEpoch,long generation,boolean noDirectBaseline){
    String line="Public location not verified.",description="Check the public exit again on a stable connection.";
    boolean confirmed=false;
    try{
      JSONObject observed=ControlVpnVerification.observeExit(getApplicationContext());
      JSONObject state=ControlPrivateVpn.status(this);
      if(generation<0||state.optLong("tunnel_generation",-1)!=generation||!state.optBoolean("active")||
          !profile.equals(ControlPrivateVpn.exitProfileIdentity(this))||
          !target.equals(ControlPrivateVpn.requestedExitCountry(this))||
          !noDirectBaseline&&observed.optLong("direct_evidence_epoch",-1)!=directEpoch){
        line="Network changed. Public exit not verified.";
      }else if(noDirectBaseline){
        confirmed=VpnEvidencePolicy.importedCountryObserved(target,observed.optString("observed_ipv4_country"),
          observed.optString("observed_ipv6_country"),observed.optString("country_observed_address_family"),
          "control_vpn".equals(observed.optString("route_kind")),observed.optBoolean("tunnel_traffic_observed_during_measurement"),
          observed.optBoolean("public_route_coverage"),observed.optBoolean("configured_dns_routes_covered"));
        line=confirmed?"Public exit observed in "+exitCountryName(target):"Requested public exit not verified";
        description="There was no comparable direct baseline. This check does not establish a country change or IP replacement.";
      }else{
        String code=observed.optString("observed_country_code","");
        String where=VpnEvidencePolicy.validExitCountry(code)?new Locale("",code).getDisplayCountry():"Not observed";
        String goal=observed.optString("location_goal");
        confirmed="foreign_exit_observed".equals(goal);
        line=switch(goal){
          case "foreign_exit_observed"->"Public country changed to "+where;
          case "wrong_country"->"Requested country not reached";
          case "same_country"->"Public country stayed the same";
          case "country_family_conflict"->"IPv4 and IPv6 report different countries";
          case "address_replacement_unverified"->"Foreign exit observed · IP replacement incomplete";
          default->"Country change not established";
        };
        String family=observed.optString("country_observed_address_family","");
        String location="conflict".equals(family)?
          "IPv4: "+exitCountryName(observed.optString("observed_ipv4_country"))+
            ". IPv6: "+exitCountryName(observed.optString("observed_ipv6_country")):
          "Observed: "+where+(family.isEmpty()?"":" ("+family+")");
        description=(target.isEmpty()?"":"Requested: "+exitCountryName(target)+". ")+
          location+". "+vpnAddressComparison(observed);
      }
    }catch(Exception ignored){}
    final String headline=line,note=description;final boolean verified=confirmed;
    java.util.function.Consumer<String> display=rollback->{
      if(destroyed||!page.dialog.isShowing())return;
      title.setText(headline);title.setTextColor(verified?DesignSystem.TEAL:DesignSystem.WARNING);
      details.setText(details.getText()+"\n\n"+note+(rollback.isEmpty()?"":"\n"+rollback)+
        "\nGPS was not changed or hidden by this check. A site may use a different country database or account region.");
    };
    if(verified)runOnUiThread(()->display.accept(""));
    else ControlPrivateVpn.rejectUnverifiedDefault(getApplicationContext(),profile,generation,display);
  }

  private TextView serviceLine(LinearLayout card,String title,String iconName){LinearLayout row=h();row.setPadding(0,dp(11),0,dp(11));row.addView(icon(iconName,DesignSystem.PURPLE,20));TextView titleText=t(title,13,DesignSystem.TEXT,true);titleText.setPadding(dp(14),0,0,0);row.addView(titleText,new LinearLayout.LayoutParams(0,-2,1));TextView value=t("Checking",12,DesignSystem.MUTED,false);row.addView(value);wide(card,row);return value;}
  /** Explicit owner action: re-arm existing agent and re-register with the same Windows worker.
      Android must still grant Accessibility and MediaProjection when unavailable. */
  private void forceActivateConnection(){
    if(homeConnectionIssue!=null)homeConnectionIssue.setText("Activating the existing native control link…");
    if(connectionIssue!=null)connectionIssue.setText("Activating the existing native control link…");
    startAgent(); // onStartCommand also wakes the already installed direct transport.
    String url=prefs.getString("url",""),token=prefs.getString("token","");
    if(url.isEmpty()||token.isEmpty()){
      ConnectionDiagnostics.failure(this,"not_paired","No saved Windows pairing; connect your computer once");
      updateConnectionIssue();
      return;
    }
    handler.postDelayed(()->{
      if(destroyed)return;
      if(!AgentService.running||!AgentService.listenerReady){
        ConnectionDiagnostics.failure(this,"agent_listener_unavailable",
          "Android phone control listener is not active; service may be restricted or recovering");
        updateConnectionIssue();
      }else{
        registerPhone();
      }
      checkHost();
    },1300);
    if(!CaptureService.active) {
      beginCapture(); // Android itself asks for fresh user consent; no silent recording.
    } else if(ControlAccessibilityService.active==null) {
      toast("Android input access needs your approval");
      try{startActivity(new Intent(Settings.ACTION_ACCESSIBILITY_SETTINGS));}
      catch(Exception e){ConnectionDiagnostics.failure(this,"accessibility_settings",
        "Android Accessibility settings could not be opened");}
    }
    updateConnectionIssue();
  }
  private void updateConnectionIssue(){
    boolean direct=false;
    String path="unknown";
    try{
      direct=PhoneDirectMcp.status().optBoolean("connected",false);
      path=TransportConnectivity.report(this).optString("network","unknown");
    }catch(Exception ignored){}
    boolean wanted=getSharedPreferences("agent",MODE_PRIVATE)
      .getBoolean(AgentService.PREF_REMOTE_ENABLED,false);
    boolean verified=currentPhoneVerification(wanted);
    String issue;
    if(direct){
      // A native phone-outbound authenticated WSS is a distinct route to the Windows
      // connection because optional private-LAN screen sharing is unavailable.
      issue=verified?"Windows verified this phone on "+path:"Phone relay connected over "+path;
      if(ControlAccessibilityService.active==null)
        issue+="\nRemote touch requires Android Accessibility consent";
      if(!CaptureService.active)
        issue+="\nScreen streaming is off (Android approval required)";
    }else if(verified)issue="Windows verified this phone on "+path;
    else if(!wanted)issue="Phone control agent is disabled";
    else if(!AgentService.running)issue="Android Control agent is stopped";
    else if(prefs.getString("url","").isEmpty()||prefs.getString("token","").isEmpty())
      issue="Windows private-LAN pairing is not configured";
    else if(!AgentService.listenerReady)
      issue="Private-LAN listener is unavailable; native WSS recovering";
    else issue="Private-LAN phone listener active; checking Windows";
    String detail=issue;
    if(!direct)detail+="\nWindows: "+workerPhoneState+"\n"+
      ConnectionDiagnostics.lastFailure(this);
    if(connectionIssue!=null)connectionIssue.setText(detail);
    // Home communicates the primary state, not a permanent incident log.
    // Screen/Permissions/Incidents own capture, OS approval and stack traces.
    String homeSummary=verified?"Windows verified this phone · "+path:
      direct?"Phone relay connected · "+path:
      !wanted?"Phone access off · Enable it from Connections":
      !AgentService.running?"Phone control service stopped · Open Connections":
      "Windows link reconnecting · Open Connections for details";
    if(homeConnectionIssue!=null){
      homeConnectionIssue.setText(homeSummary);
      homeConnectionIssue.setMaxLines(2);
      homeConnectionIssue.setTextColor(direct||verified?DesignSystem.TEAL:
          wanted?DesignSystem.WARNING:DesignSystem.MUTED);
    }
  }
  // Recovery is the existing owner-directed operation, not a transfer or
  // a generic Windows command. Original credentials stay process-local.
  private record RepairBinding(String url,String token,String pair,String phoneKey,long generation){}
  private static boolean validRepairMode(String mode){return "auto".equals(mode)||"force".equals(mode);}
  private RepairBinding captureRepairBinding(){
    try{
      String url=prefs.getString("url",""),windows=prefs.getString("token",""),phone=getSharedPreferences("agent",MODE_PRIVATE).getString("token","");
      if(url.isBlank()||windows.length()<32||phone.length()<32)return null;
      String pair=WindowsFolderWorkspace.pairingTag(url,windows+"\0"+phone);
      return new RepairBinding(url,windows,pair,NexusLibraryProtocol.hash(phone.getBytes(StandardCharsets.UTF_8)),hostPairingGeneration);
    }catch(Exception unavailable){return null;}
  }
  private boolean repairPairCurrent(RepairBinding binding){
    if(binding==null||destroyed||binding.generation()!=hostPairingGeneration)return false;
    RepairBinding current=captureRepairBinding();
    return binding.equals(current);
  }
  private boolean repairBindingCurrent(RepairBinding binding){return repairPairCurrent(binding)&&retainedReadEnabled();}
  static String repairScopePin(String id,String mode,String phoneKey,String workerKey)throws Exception{
    if(!id.matches("[a-f0-9]{32}")||!validRepairMode(mode)||!phoneKey.matches("[a-f0-9]{64}")||!workerKey.matches("[a-f0-9]{64}"))
      throw new SecurityException("Invalid original repair admission");
    return NexusLibraryProtocol.hash(("control-full-repair-scope/1\0"+id+"\0"+mode+"\0"+phoneKey+"\0"+workerKey).getBytes(StandardCharsets.UTF_8));
  }
  private JSONObject repairRequest(RepairBinding binding,String path,String method,JSONObject body)throws Exception{
    if(!repairBindingCurrent(binding)||!WindowsReverseRpc.supportsWindowsOperation(method,path))
      throw new TransferRequestFailure(403,"Original repair pairing unavailable");
    boolean mutate="POST".equals(method);
    if(mutate&&(!"/api/v1/recovery/start".equals(path)||body==null||body.length()!=3||
        !validRepairMode(body.optString("mode"))||!body.optString("request_id").matches("[a-f0-9]{32}")||
        !body.optString("scope_pin").matches("[a-f0-9]{64}")||
        !body.optString("request_id").equals(prefs.getString("pending_repair_receipt",""))||
        !binding.pair().equals(prefs.getString("pending_repair_pair_v1",""))||
        !body.optString("mode").equals(prefs.getString("pending_repair_mode_v1",""))))
      throw new TransferRequestFailure(403,"Exact original repair admission unavailable");
    if(useReverseWindowsRoute()){
      if(mutate&&"force".equals(body.optString("mode")))throw new TransferRequestFailure(403,"Force recovery requires verified private LAN");
      if(authenticatedNativeRoute().isEmpty()||!repairBindingCurrent(binding))throw new TransferRequestFailure(503,"Original native Windows route unavailable");
      JSONObject receipt=WindowsReverseRpc.requestWindows(this,method,path,binding.token(),body);
      int code=receipt.getInt("status");JSONObject result=receipt.getJSONObject("body");
      if(!repairBindingCurrent(binding))throw new TransferRequestFailure(403,"Original repair pairing changed");
      if(code<200||code>=300)throw new TransferRequestFailure(code,result.optString("detail","Repair request refused"));
      return result;
    }
    if(!ControlPrivateVpn.pairedLanStillValid(this))throw new TransferRequestFailure(503,"Verified private Windows route unavailable");
    HttpURLConnection conn=ControlPrivateVpn.openPairedPc(this,new URL(binding.url().replaceAll("/+$","")+path));
    try{
      conn.setRequestMethod(method);conn.setConnectTimeout(4000);conn.setReadTimeout(9000);conn.setInstanceFollowRedirects(false);
      conn.setRequestProperty("Authorization","Bearer "+binding.token());
      if(!repairBindingCurrent(binding)||useReverseWindowsRoute())throw new TransferRequestFailure(403,"Original LAN repair route changed");
      if(mutate){
        byte[] bytes=body.toString().getBytes(StandardCharsets.UTF_8);
        conn.setDoOutput(true);conn.setRequestProperty("Content-Type","application/json");conn.setFixedLengthStreamingMode(bytes.length);
        if(!repairBindingCurrent(binding)||useReverseWindowsRoute())throw new TransferRequestFailure(403,"Original repair route changed");
        try(OutputStream out=conn.getOutputStream()){out.write(bytes);}
      }
      int code=conn.getResponseCode();JSONObject result=TransferReceiptCodec.read(code<400?conn.getInputStream():conn.getErrorStream());
      if(!repairBindingCurrent(binding))throw new TransferRequestFailure(403,"Original repair pairing changed");
      if(code<200||code>=300)throw new TransferRequestFailure(code,result.optString("detail","Repair request refused"));
      return result;
    }finally{conn.disconnect();}
  }
  private boolean retainRepair(String id,String mode,RepairBinding binding){
    if(!id.matches("[a-f0-9]{32}")||!validRepairMode(mode)||!repairBindingCurrent(binding))return false;
    String previous=prefs.getString("pending_repair_receipt","");
    if(!previous.isEmpty()&&!previous.equals(id))return false;
    return prefs.edit().putString("pending_repair_receipt",id).putString("pending_repair_mode_v1",mode)
      .putString("pending_repair_pair_v1",binding.pair()).commit();
  }
  private void fullRepair(boolean force){
    if(fullRepairInProgress){setPairingFeedback("Recovery already in progress. Checking its original receipt.");return;}
    RepairBinding binding=captureRepairBinding();
    String pending=prefs.getString("pending_repair_receipt","");
    if(pending.matches("[a-f0-9]{32}")){
      if(binding==null||!repairBindingCurrent(binding)){setPairingFeedback("Reconnect the original paired devices to review the retained repair.");return;}
      String pair=prefs.getString("pending_repair_pair_v1",""),mode=prefs.getString("pending_repair_mode_v1","");
      if(!pair.isEmpty()&&(!pair.equals(binding.pair())||!validRepairMode(mode))){
        setPairingFeedback("Original recovery pairing changed. Retained receipt preserved; no replay.");return;
      }
      if(pair.isEmpty()){
        new AlertDialog.Builder(this).setTitle("Review earlier unbound recovery receipt?")
          .setMessage("This legacy repair receipt has no recorded original pairing. This action reads its exact ID only; it cannot start another repair.")
          .setPositiveButton("Check status",(d,w)->{if(repairBindingCurrent(binding)){fullRepairInProgress=true;followRepair(pending,"",binding,true);}})
          .setNegativeButton("Cancel",null).show();return;
      }
      fullRepairInProgress=true;followRepair(pending,mode,binding,false);return;
    }
    if(binding==null){
      setPairingFeedback("Saved Windows pairing unavailable. Discover your existing computer; nothing reset.");discoverComputer();return;
    }
    if(force){
      if(useReverseWindowsRoute()||!ControlPrivateVpn.pairedLanStillValid(this)){
        setPairingFeedback("Force reinitialize requires verified private LAN. Automatic repair and original receipt checks can use the native link.");return;
      }
      new AlertDialog.Builder(this).setTitle("Force reinitialize Asterion Control?")
        .setMessage("Request the existing Windows worker recovery. Existing pairing, credentials, data and files are preserved. Force requires verified private LAN and the worker's existing idle check. Android may request screen-sharing consent again.")
        .setPositiveButton("Reinitialize",(d,w)->beginFullRepair("force",binding))
        .setNegativeButton("Cancel",null).show();
    }else beginFullRepair("auto",binding);
  }
  private void beginFullRepair(String mode,RepairBinding binding){
    if(fullRepairInProgress||!repairPairCurrent(binding)||!prefs.getString("pending_repair_receipt","").isEmpty())return;
    if("force".equals(mode)&&(useReverseWindowsRoute()||!ControlPrivateVpn.pairedLanStillValid(this))){
      setPairingFeedback("Original verified LAN route unavailable. No force repair submitted.");return;
    }
    fullRepairInProgress=true;fullRepairTicket="";
    setPairingFeedback("Checking paired Windows, native connection, phone listener and video…");
    // Preserve the existing explicit owner-started Android recovery path.
    startAgent();registerPhone();awaitRepairWorker(mode,binding,0);
  }
  private void awaitRepairWorker(String mode,RepairBinding binding,int attempt){
    if(destroyed||!fullRepairInProgress)return;
    if(!repairBindingCurrent(binding)){fullRepairInProgress=false;setPairingFeedback("Original repair pairing or access changed; nothing submitted.");return;}
    io.execute(()->{
      JSONObject current;
      try{current=repairRequest(binding,"/api/v1/recovery/status","GET",null);}
      catch(Exception offline){
        runOnUiThread(()->{
          if(destroyed||!fullRepairInProgress)return;
          if(attempt<15&&repairBindingCurrent(binding)){
            setPairingFeedback("Waiting for the original Windows worker. Phone recovery active.");
            handler.postDelayed(()->awaitRepairWorker(mode,binding,attempt+1),4000);
          }else{fullRepairInProgress=false;setPairingFeedback("Original Windows worker unavailable. No remote repair submitted.");}
        });return;
      }
      if(!"control-full-repair-scope/1".equals(current.optString("scope_protocol"))){
        runOnUiThread(()->{fullRepairInProgress=false;setPairingFeedback("Windows worker has no exact recovery admission protocol. No new repair submitted.");});return;
      }
      if(Boolean.TRUE.equals(current.opt("admission_blocked"))){
        runOnUiThread(()->{fullRepairInProgress=false;setPairingFeedback("An earlier recovery is active or unconfirmed. No new repair submitted.");});return;
      }
      String existing=current.optString("id",""),phase=current.optString("phase",""),existingMode=current.optString("mode","");
      if(existing.matches("[a-f0-9]{32}")&&java.util.Set.of("running","restarting","stale","outcome_unknown").contains(phase)){
        runOnUiThread(()->{
          if(destroyed||!fullRepairInProgress)return;
          if(Boolean.TRUE.equals(current.opt("scope_bound"))&&validRepairMode(existingMode)&&retainRepair(existing,existingMode,binding))
            followRepair(existing,existingMode,binding,false);
          else{fullRepairInProgress=false;setPairingFeedback("An earlier repair is active or unconfirmed; no new operation submitted.");}
        });return;
      }
      String id=java.util.UUID.randomUUID().toString().replace("-","");
      if(!retainRepair(id,mode,binding)){
        runOnUiThread(()->{fullRepairInProgress=false;setPairingFeedback("Could not retain original repair scope. Nothing submitted.");});return;
      }
      try{
        String workerKey=NexusLibraryProtocol.hash(binding.token().getBytes(StandardCharsets.UTF_8));
        String pin=repairScopePin(id,mode,binding.phoneKey(),workerKey);
        JSONObject ack=repairRequest(binding,"/api/v1/recovery/start","POST",new JSONObject().put("mode",mode).put("request_id",id).put("scope_pin",pin));
        if(!id.equals(ack.optString("id"))||!mode.equals(ack.optString("mode"))||
            !Boolean.TRUE.equals(ack.opt("scope_bound")))throw new IllegalStateException("Different repair receipt");
      }catch(Exception uncertain){/* A lost reply can follow an admitted repair. Never issue another start. */}
      runOnUiThread(()->followRepair(id,mode,binding,false));
    });
  }
  private void followRepair(String ticket,String mode,RepairBinding binding,boolean legacy){
    if(destroyed||!fullRepairInProgress)return;
    if(!repairBindingCurrent(binding)||!ticket.equals(prefs.getString("pending_repair_receipt",""))||
        !legacy&&(!mode.equals(prefs.getString("pending_repair_mode_v1",""))||!binding.pair().equals(prefs.getString("pending_repair_pair_v1","")))){
      fullRepairInProgress=false;setPairingFeedback("Original recovery monitor unavailable. Receipt retained; no replay.");return;
    }
    fullRepairTicket=ticket;setPairingFeedback("Checking original Windows repair receipt…");pollFullRepair(ticket,0,mode,binding,legacy);
  }
  private void pollFullRepair(String ticket,int attempt,String mode,RepairBinding binding,boolean legacy){
    if(destroyed||!fullRepairInProgress||!ticket.equals(fullRepairTicket))return;
    if(!repairBindingCurrent(binding)){
      fullRepairInProgress=false;setPairingFeedback("Original recovery pairing unavailable. Receipt retained; no replay.");return;
    }
    io.execute(()->{
      String phase="running",detail="Waiting for original recovery verification";
      try{
        JSONObject result=repairRequest(binding,"/api/v1/recovery/status?request_id="+ticket,"GET",null);
        if(!ticket.equals(result.optString("id"))||!legacy&&(!mode.equals(result.optString("mode"))||!Boolean.TRUE.equals(result.opt("scope_bound"))))
          throw new IllegalStateException("Different original repair receipt");
        phase=result.optString("phase","running");JSONObject steps=result.optJSONObject("steps");
        detail="Windows: "+(steps==null?"unchecked":steps.optString("windows_worker","checking"))+
          "\nPhone: "+(steps==null?"unchecked":steps.optString("phone_listener","checking"))+
          "\nControl link: "+(steps==null?"unchecked":steps.optString("control_link","checking"))+
          "\nTransport: "+(steps==null?"unchecked":steps.optString("control_transport","unknown"))+
          "\nDirect WebSocket: "+(steps==null?"unchecked":steps.optString("native_websocket","checking"))+
          "\nInput: "+(steps==null?"unchecked":steps.optString("accessibility","checking"))+
          "\nVideo: "+(steps==null?"unchecked":steps.optString("live_video","checking"));
        if(result.has("error")&&!result.optString("error").isEmpty())detail+="\n"+result.optString("error","");
        if("verified".equals(phase)&&!Boolean.TRUE.equals(result.opt("ok"))){phase="outcome_unknown";detail="Recovery completion evidence inconsistent";}
      }catch(TransferRequestFailure e){
        if(e.status==404&&attempt>=2){phase="unrecorded";detail="Original Windows repair receipt unrecorded or unavailable.";}
        else detail="Waiting for original Windows repair receipt";
      }catch(Exception unavailable){detail="Original repair receipt unavailable";}
      final String state=phase,summary=detail;
      runOnUiThread(()->{
        if(destroyed||!fullRepairInProgress||!ticket.equals(fullRepairTicket))return;
        if(!repairBindingCurrent(binding)){fullRepairInProgress=false;setPairingFeedback("Original pairing changed. Repair receipt retained.");return;}
        boolean terminal=java.util.Set.of("verified","permission_required","link_verified","partial","failed").contains(state);
        if(terminal&&ticket.equals(prefs.getString("pending_repair_receipt",""))){
          prefs.edit().remove("pending_repair_receipt").remove("pending_repair_pair_v1").remove("pending_repair_mode_v1").commit();
        }
        if(terminal){
          fullRepairInProgress=false;
          String heading="verified".equals(state)?"RECOVERY CHECKS VERIFIED":"permission_required".equals(state)?
            "Windows/phone link verified. Android consent required.":"link_verified".equals(state)?
            "Control link verified. Remaining components not verified.":"Full repair NOT verified. Pairing preserved.";
          setPairingFeedback(heading+"\n"+summary);checkHost();updateConnectionIssue();
        }else if(java.util.Set.of("unrecorded","stale","outcome_unknown").contains(state)||attempt>=45){
          fullRepairInProgress=false;setPairingFeedback("Repair outcome unconfirmed. Original receipt retained; no replay. Review from Connections.\n"+summary);updateConnectionIssue();
        }else{
          setPairingFeedback("Checking original recovery ("+(attempt+1)+"/46)\n"+summary);
          handler.postDelayed(()->pollFullRepair(ticket,attempt+1,mode,binding,legacy),2000);
        }
      });
    });
  }
  private void clearRepairMonitor(){
    if(fullRepairInProgress){toast("Wait for the current repair receipt check");return;}
    String id=prefs.getString("pending_repair_receipt","");
    if(!id.matches("[a-f0-9]{32}")){toast("No retained repair monitor");return;}
    new AlertDialog.Builder(this).setTitle("Clear local recovery monitor?")
      .setMessage("This forgets the local monitor only. It never cancels, repeats or changes the Windows repair. If a repair remains unconfirmed, check it independently before asking for another.")
      .setNegativeButton("Keep receipt",null).setPositiveButton("Clear monitor",(d,w)->{
        if(!fullRepairInProgress&&id.equals(prefs.getString("pending_repair_receipt",""))&&prefs.edit().remove("pending_repair_receipt")
          .remove("pending_repair_pair_v1").remove("pending_repair_mode_v1").commit())setPairingFeedback("Local monitor cleared. No remote operation was submitted.");
      }).show();
  }
  private void repairDeviceLink(){
    if(!prefs.getString("token","").isEmpty()&&!prefs.getString("url","").isEmpty()){
      startAgent();
      handler.postDelayed(()->{if(AgentService.running)registerPhone();
        else setPairingFeedback("Phone service did not start; enable phone access.");},1500);
    }else discoverComputer();
  }
  private View scrollDevices(){
    devicesBody=v();wide(devicesBody,eyebrow("SECURE DEVICE ACCESS"));
    sectionTitle(devicesBody,"Connections","");gap(devicesBody,18);

    // Clear device status first. No access tokens, IPs, terminals or logs in this primary view.
    LinearLayout summary=card();summary.setBackground(DesignSystem.gradient(this,0xFF28334B,0xFF182A38,23));
    rowTitle(summary,"Windows computer","Your remote desktop and device resources",icon("monitor",DesignSystem.PURPLE,25));
    gap(summary,12);remoteConnection=t("Checking saved connection…",12,DesignSystem.MUTED,false);wide(summary,remoteConnection);
    gap(summary,16);
    if(prefs.getString("url","").isEmpty())
      button(summary,"Find Windows computer","devices",true,this::discoverComputer);
    else button(summary,"Auto-repair connection","refresh",true,()->fullRepair(false));
    gap(summary,9);
    LinearLayout recovery=v();recovery.setVisibility(View.GONE);
    button(summary,"Advanced recovery","settings",false,()->recovery.setVisibility(recovery.getVisibility()==View.VISIBLE?View.GONE:View.VISIBLE));
    button(recovery,"Force reinitialize all components","power",false,()->fullRepair(true));
    button(recovery,"Clear retained repair monitor","activity",false,this::clearRepairMonitor);
    gap(recovery,6);button(recovery,"Cycle status","check",false,this::showCycleStatus);
    wide(summary,recovery);
    gap(summary,10);pairingFeedback=t("Your phone is the controller. Connect once; the Windows worker follows.",12,DesignSystem.MUTED,false);
    pairingFeedback.setMaxLines(13);wide(summary,pairingFeedback);
    gap(summary,10);connectionIssue=t("Checking last disconnection…",12,DesignSystem.MUTED,false);
    connectionIssue.setMaxLines(9);wide(summary,connectionIssue);
    wide(devicesBody,summary);

    gap(devicesBody,12);LinearLayout phone=card();
    rowTitle(phone,"This Android phone","Optional incoming screen and touch access",icon("phone",DesignSystem.TEAL,23));
    gap(phone,12);phoneAddress=t("Checking phone access…",12,DesignSystem.MUTED,false);wide(phone,phoneAddress);
    gap(phone,9);button(phone,"Check direct Control link","activity",false,this::showAwayFromHomeStatus);
    gap(phone,13);phoneAccessAction=v();
    button(phoneAccessAction,"Grant phone access","shield",true,this::enablePhoneControl);
    wide(phone,phoneAccessAction);
    phoneCaptureAction=v();
    button(phoneCaptureAction,"Start screen sharing","share",false,this::beginCapture);
    wide(phone,phoneCaptureAction);
    phoneStopAction=v();
    button(phoneStopAction,"Stop phone access","power",false,
      ()->{stopService(new Intent(this,CaptureService.class));stopAgent();});
    wide(phone,phoneStopAction);
    wide(devicesBody,phone);

    // Tools has its own persistent navigation destination; pairing stays
    // focused on connection status, consent and recovery.
    gap(devicesBody,12);
    button(devicesBody,"All Android authorizations","shield",false,
      this::showPermissionsHub);
    gap(devicesBody,12);LinearLayout security=card();
    rowTitle(security,"Access & privacy","Only connected devices you authorize can control this phone",icon("shield",DesignSystem.TEAL,24));
    gap(security,12);privacyStatus=t("Access is off until you enable it. Android may request accessibility and screen-sharing permission.",12,DesignSystem.MUTED,false);
    wide(security,privacyStatus);wide(devicesBody,security);

    gap(devicesBody,24);LinearLayout advanced=clickableCard(()->toggleAdvancedSetup());
    rowTitle(advanced,"Pair or change computer","One-time setup · saved for later sessions",icon("settings",DesignSystem.PURPLE,21));
    wide(devicesBody,advanced);gap(devicesBody,10);
    advancedSetup=card();advancedSetup.setVisibility(View.GONE);
    wide(advancedSetup,eyebrow("COMPUTER ADDRESS"));gap(advancedSetup,8);
    serverUrl=input(prefs.getString("url",""),false,"Windows computer · private network address");wide(advancedSetup,serverUrl);
    gap(advancedSetup,13);wide(advancedSetup,eyebrow("ONE-TIME PAIRING CODE"));gap(advancedSetup,8);
    serverToken=input("",true,"8-digit code shown by Windows");configurePairingCode(serverToken);wide(advancedSetup,serverToken);
    pairingFormState=t("",13,DesignSystem.MUTED,false);
    pairingFormState.setAccessibilityLiveRegion(View.ACCESSIBILITY_LIVE_REGION_POLITE);
    pairingFormState.setVisibility(View.GONE);wide(advancedSetup,pairingFormState);
    gap(advancedSetup,13);button(advancedSetup,"Pair this computer","check",true,()->
      completePairing(serverUrl.getText().toString().trim(),serverToken.getText().toString().trim(),null));
    gap(advancedSetup,13);TextView notice=t("Advanced pairing details stay hidden in everyday use. For connections outside your local network, use your private encrypted VPN; never expose the current HTTP service to the public internet.",11,DesignSystem.MUTED,false);wide(advancedSetup,notice);
    wide(devicesBody,advancedSetup);
    // Retained internally for registration; never displayed as a plain-text access credential.
    localAddress=input(prefs.getString("phoneip",ipAddress()),false,"");
    return scroll(devicesBody);
  }
  /** One navigation surface for Control capabilities.
   * Existing features are moved here, not cloned or removed.
   */
  private View scrollTools(){
    LinearLayout toolsBody=v();sectionTitle(toolsBody,"Tools","");gap(toolsBody,12);
    // Home already owns Chat, Work and Browser. Tools opens the additional
    // owner operations directly rather than repeating those three destinations.
    settingRow(toolsBody,"activity","Tasks & approvals","Run approved workflows and manage schedules",this::showWorkflowWorkspace);
    gap(toolsBody,10);
    LinearLayout privacyTools=card();rowTitle(privacyTools,"Network & privacy","",icon("shield",DesignSystem.TEAL,23));gap(privacyTools,8);
    settingRow(privacyTools,"shield","IP protection","Conceal your public IP and check the connection",this::showVpnDetails);
    settingRow(privacyTools,"shield","Security","Current policy and remote permissions",this::showSecurityChoices);
    settingRow(privacyTools,"shield","Inspect Windows file safety","Read-only scan and original worker evidence",this::showWindowsFileSafety);
    settingRow(privacyTools,"shield","Passwords & Sessions","Manage saved logins and device authentication",()->startActivity(new Intent(this,BrowserActivity.class).putExtra(BrowserActivity.EXTRA_OPEN_PASSWORDS,true)));
    settingRow(privacyTools,"settings","Android permissions","Review grants and running services",this::showPermissionsHub);
    wide(toolsBody,privacyTools);gap(toolsBody,10);
    LinearLayout voice=card();rowTitle(voice,"Voice","",icon("activity",DesignSystem.TEAL,22));gap(voice,8);
    voiceStartAction=v();voiceStopAction=v();
    settingRow(voice,"mic","Voice & wake word","Talk to Asterion, enable wake listening, or change language",this::showVoiceSettingsWorkspace);
    wide(toolsBody,voice);gap(toolsBody,10);
    LinearLayout apps=card();rowTitle(apps,"Applications","",icon("devices",DesignSystem.TEAL,22));gap(apps,8);
    settingRow(apps,"devices","Manage applications","Installed apps and authorized integrations",this::showAppBridgeApprovals);
    settingRow(apps,"storage","My added apps","Your saved application shortcuts",this::showMyAddedApps);wide(toolsBody,apps);
    gap(toolsBody,10);
    // Original retrieval, transport and receipt reconciliation are internal
    // service operations. User tasks request their outputs, not the plumbing.
    LinearLayout settings=card();rowTitle(settings,"Settings","",icon("settings",DesignSystem.PURPLE,22));gap(settings,8);
    settingRow(settings,"settings","Assistant settings","Reasoning, memories and history",this::showAssistantSettingsWorkspace);
    settingRow(settings,"refresh","Check for updates","Official signed Control releases",()->UpdateManager.check(this,this::showUpdateFeedback));
    updateFeedback=t("",12,DesignSystem.MUTED,false);updateFeedback.setMaxLines(5);wide(settings,updateFeedback);wide(toolsBody,settings);
    return scroll(toolsBody);
  }
  private void showWorkflowWorkspace(){
    OwnerWorkspace page=new OwnerWorkspace(this,"Tasks & approvals");
    page.heading("Review and run");
    page.row("activity","Approved workflows","Review exact steps and execution results",()->{page.dialog.dismiss();WorkflowRunnerUi.show(this);});
    page.row("activity","Scheduled tasks","Local reminders and approved workflow schedules",()->{page.dialog.dismiss();AssistantScheduleUi.show(this);});
    page.heading("Manage workflows");
    page.row("monitor","Workflow studio","Edit or authorize saved workflows on paired Windows",()->{page.dialog.dismiss();showRemoteSection("workflows");});
    page.row("activity","Development cycles","Review and manage an existing development task",()->{page.dialog.dismiss();showCycleStatus();});
    page.show();
  }
  private void showRemoteWorkspaces(){
    OwnerWorkspace page=new OwnerWorkspace(this,"Remote tools");
    // PC and Phone already have visible tabs. Workflow authoring is in
    // Tasks & approvals, incident review in Health → Troubleshooting.
    page.row("activity","Inspect Windows controls","Read foreground controls by name and confirm one exact action",()->{page.dialog.dismiss();showWindowsSemanticUi();});
    page.row("activity","Windows tasks","Switch to an actual window or request its normal close",()->{page.dialog.dismiss();showWindowsDesktopTasks();});
    page.row("storage","File transfers","Send, receive and check verified file receipts",()->{
      page.dialog.dismiss();showFileTransferWorkspace();
    });
    if(!useReverseWindowsRoute()&&ControlPrivateVpn.pairedLanStillValid(this)&&
        !ControlTorRouteService.ownerProtectionRequested(this)&&!ControlTorRouteService.status().tunnel())
      page.row("monitor","Legacy PC dashboard","Compatibility for older paired LAN workers; native PC is the normal view",()->{
        page.dialog.dismiss();showRemoteSection("desktop",true);
      });
    page.show();
  }
  private void showPerformanceWorkspace(){
    try{
      JSONObject state=PerformanceManager.status(this);
      OwnerWorkspace page=new OwnerWorkspace(this,"Performance");
      String requested=state.optString("requested_mode","automatic"),effective=state.optString("effective_mode",requested);
      page.add(page.body,page.text("Phone · "+effective,23,DesignSystem.TEXT,true));
      page.gap(8);page.add(page.body,page.text("Selected: "+requested+" · "+state.optString("reason","").replace('_',' '),13,DesignSystem.MUTED,false));
      if(state.optBoolean("measurement_available")&&!state.isNull("measured_fps"))page.add(page.body,page.text(String.format(Locale.US,"%.1f measured frames/s",state.optDouble("measured_fps")),15,DesignSystem.TEAL,true));
      page.heading("Resource mode");
      android.widget.RadioGroup choices=new android.widget.RadioGroup(this);
      String[] modes={"automatic","foreground","full","quiet"},names={"Automatic","Foreground priority","Full performance","Quiet"};
      String[] notes={"Adapt to actual resource pressure","Prioritize foreground activity","Higher Control capture budget within safety limits","Reduce background capture overhead"};
      int[] ids=new int[modes.length];
      for(int i=0;i<modes.length;i++){
        ids[i]=View.generateViewId();choices.addView(scopeOption(ids[i],names[i],notes[i]),new android.widget.RadioGroup.LayoutParams(-1,-2));
        if(modes[i].equals(requested))choices.check(ids[i]);
      }
      page.add(page.body,choices);
      page.add(page.body,page.action("Apply mode",()->{
        for(int i=0;i<ids.length;i++)if(ids[i]==choices.getCheckedRadioButtonId()){
          applyPerformanceAction(modes[i]);page.dialog.dismiss();showPerformanceWorkspace();return;
        }
      }));
      page.gap(8);
      page.row("activity","Temporary foreground boost","Preserve your selected base mode",()->{applyPerformanceAction("boost");page.dialog.dismiss();showPerformanceWorkspace();});
      page.heading("Windows");
      page.row("activity","Running processes and services","Observe actual CPU, memory, process identity and service relationships.",this::showWindowsSystemInventory);
      page.add(page.body,page.text("Priority changes affect only jobs started by Control.",13,DesignSystem.MUTED,false));
      page.row("activity","Review Windows work","Control-owned durable jobs, results and explicit stop requests",this::showWindowsManagedJobs);
      pcPerformanceActionStatus=page.text("",13,DesignSystem.TEXT,false);
      page.row("activity","Favor foreground work","Reduce priority of Control's background jobs",()->managePcPerformance("favor_foreground"));
      page.row("settings","Restore job priority","Restore Control-started jobs' previous priority",()->managePcPerformance("restore"));
      page.add(page.body,pcPerformanceActionStatus);page.show();
    }catch(Exception e){toast("Performance state unavailable");}
  }
  private void showAssistantSettingsWorkspace(){
    OwnerWorkspace page=new OwnerWorkspace(this,"Assistant settings");
    AssistantPreferencesWorkspace common=new AssistantPreferencesWorkspace(this,io,
      ()->!destroyed&&foregroundActivity()==this,()->true,()->{},"General");
    common.addPreferences(page);
    page.row("activity","Native runtime","Check the local kernel and device qualification",()->{page.dialog.dismiss();showPhoneAiStatus();});
    page.row("info","Language sources","Native dictionary attribution and licences",()->{page.dialog.dismiss();LanguageSourceCredits.show(this);});
    common.addMemory(page);
    page.show();
  }
  private void showSupportWorkspace(){
    OwnerWorkspace page=new OwnerWorkspace(this,"Troubleshooting");
    page.heading("Incident history");
    page.row("activity","Control incidents","Android exits and recorded Control events",()->{page.dialog.dismiss();showLocalDiagnostics();});
    page.row("devices","Application incidents","Available signed application evidence",()->{page.dialog.dismiss();showCrossAppDiagnostics();});
    page.row("monitor","Windows incidents","Open the paired computer's incident archive",()->{page.dialog.dismiss();showRemoteSection("diagnostics");});
    page.heading("Connection");
    page.row("refresh","Repair connection","Recover the saved Control connection",()->{page.dialog.dismiss();fullRepair(false);});
    page.row("activity","Direct Control link","Live authenticated relay state",()->{page.dialog.dismiss();showAwayFromHomeStatus();});
    // Optional service checks are available to the owner on demand, never
    // exposed as normal actions or left permanently on the Tools dashboard.
    LinearLayout advanced=v();advanced.setVisibility(View.GONE);
    page.add(page.body,page.action("Advanced diagnostics",()->advanced.setVisibility(advanced.getVisibility()==View.VISIBLE?View.GONE:View.VISIBLE)));
    settingRow(advanced,"activity","Check app diagnostic coverage","Inspect which installed apps expose diagnostic data",()->{page.dialog.dismiss();showIntegrationCoverage();});
    settingRow(advanced,"activity","Test speaker and microphone now","Run the local audio self-test",this::testVoiceDialogue);
    voiceTestStatus=t("",12,DesignSystem.MUTED,false);wide(advanced,voiceTestStatus);
    settingRow(advanced,"storage","Check installed speech packs","Inspect speech engine support",()->{page.dialog.dismiss();VoicePackReadiness.show(this);});
    settingRow(advanced,"folder","Optional custom connection","Advanced override only; automatic protection does not require a file",()->{
      page.dialog.dismiss();showAdvancedVpnFiles();
    });
    settingRow(advanced,"settings","VPN test receiver","Manage the optional independent upload and DNS service",()->{
      page.dialog.dismiss();showVpnUploadObserverConfig();
    });
    settingRow(advanced,"settings","Android developer options","Open system developer settings",()->{page.dialog.dismiss();openPermissionStep(9);});
    page.add(page.body,advanced);page.show();
  }

  /** Explicit owner action. Preferences stay in this signed app's private data. */
  /** Phone is the AI head. No PC or cloud model endpoint is consulted. */
  private void showPhoneAiStatus(){ModelStatusWorkspace.show(this,io);}
  private void showPhoneAiChat(){startActivity(AssistantActivity.conversationIntent(this));}
  private void showPhoneAiWork(){startActivity(ControlCognitionActivity.overviewIntent(this));}

  private void showWindowsIntelligence(){
    String host=prefs.getString("url","").replaceAll("/+$","");
    String token=prefs.getString("token","");
    if(host.isEmpty()||token.isEmpty()){
      toast("Windows Control is not paired");return;
    }
    io.execute(()->{
      HttpURLConnection connection=null;
      String message;
      try{
        connection=ControlPrivateVpn.openPairedPc(this,new URL(host+
          "/api/v1/intelligence/capabilities"));
        connection.setConnectTimeout(4000);
        connection.setReadTimeout(8000);
        connection.setRequestProperty("Authorization","Bearer "+token);
        int status=connection.getResponseCode();
        if(status!=200)throw new IllegalStateException("HTTP "+status);
        byte[] raw=connection.getInputStream().readNBytes(16385);
        if(raw.length>16384)throw new IllegalStateException("Response too large");
        JSONObject data=new JSONObject(new String(raw,StandardCharsets.UTF_8));
        if(!data.optBoolean("ok",false))throw new IllegalStateException("Invalid status");
        message="Local model configured: "+
          (data.optBoolean("local_model_configured")?"Yes":"No")+
          "\\nLocal inference reachability verified: "+
          (data.optBoolean("local_model_reachable_verified")?"Yes":"No")+
          "\\nRegistered cycles (recent): "+data.optInt("registered_cycles_visible",0)+
          "\\nVerified work executor bound: "+
          (data.optBoolean("work_executor_bound")?"Yes":"No")+
          "\\nAutomatic development running: "+
          (data.optBoolean("automatic_project_work_running")?"Yes":"No")+
          "\\n\\n"+data.optString("reason",
            "A verified model and executor are required.");
      }catch(Exception e){
        message="Intelligence capability unavailable: "+
          e.getClass().getSimpleName()+
          ". No autonomous work or inference is claimed.";
      }finally{if(connection!=null)connection.disconnect();}
      final String output=message;
      runOnUiThread(()->{
        if(destroyed)return;
        new AlertDialog.Builder(this).setTitle("AI & development readiness")
          .setMessage(output).setPositiveButton("Close",null).show();
      });
    });
  }
  private JSONObject readOwnerStatus(String path)throws Exception{
    String host=prefs.getString("url","").replaceAll("/+$","");
    String token=prefs.getString("token","");
    if(host.isEmpty()||token.isEmpty())throw new IllegalStateException("Not paired");
    // Only predetermined app-owned authenticated paths may reach this method.
    if(!("/api/v1/diagnostics/coverage".equals(path)||
          "/api/v1/v2/models".equals(path)||
          "/api/v1/v2/skills".equals(path)))
      throw new IllegalArgumentException("Unsupported owner status route");
    HttpURLConnection conn=null;
    try{
      conn=ControlPrivateVpn.openPairedPc(this,new URL(host+path));
      conn.setInstanceFollowRedirects(false);
      conn.setRequestMethod("GET");
      conn.setConnectTimeout(4000);conn.setReadTimeout("/api/v1/diagnostics/coverage".equals(path)?16000:8000);
      conn.setRequestProperty("Authorization","Bearer "+token);
      if(conn.getResponseCode()!=200)throw new IllegalStateException(
        "Windows HTTP "+conn.getResponseCode());
      byte[] raw=conn.getInputStream().readNBytes(32769);
      if(raw.length>32768)throw new IllegalStateException("Response too large");
      JSONObject obj=new JSONObject(new String(raw,StandardCharsets.UTF_8));
      if(!obj.optBoolean("ok",false))throw new IllegalStateException(
        "Unverified owner status");
      if(!host.equals(prefs.getString("url","").replaceAll("/+$",""))||!token.equals(prefs.getString("token","")))
        throw new IllegalStateException("Pairing changed during status read");
      return obj;
    }finally{if(conn!=null)conn.disconnect();}
  }
  private void showWindowsRegistry(String kind){
    if(!"models".equals(kind)&&!"skills".equals(kind))return;
    io.execute(()->{
      String message;
      try{
        JSONObject response=readOwnerStatus("/api/v1/v2/"+kind);
        org.json.JSONArray rows=response.optJSONArray("items");
        int count=rows==null?0:rows.length();
        StringBuilder summary=new StringBuilder()
          .append(count).append(" saved ").append(kind).append("\\n");
        if(count==0)summary.append(
          "\\nNo locally registered entries. This does not install or train a model.");
        else for(int i=0;i<Math.min(12,count);i++){
          JSONObject item=rows.optJSONObject(i);
          if(item!=null)summary.append("\\n• ")
            .append(item.optString("id",item.optString("repo","unknown")))
            .append(" · ").append(item.optString("state","recorded"));
        }
        if("models".equals(kind))summary.append(
          "\\n\\nModel inventory is not evidence of working inference or training.");
        else summary.append(
          "\\n\\nOnly owner-approved deterministic skills can be executed.");
        message=summary.toString();
      }catch(Exception e){
        message="Registry unavailable: "+e.getClass().getSimpleName()+
          ". No missing data or model status is inferred.";
      }
      final String result=message;
      runOnUiThread(()->{
        if(destroyed)return;
        new AlertDialog.Builder(this).setTitle(
          "models".equals(kind)?"Model Laboratory":"Skill Studio")
          .setMessage(result).setPositiveButton("Close",null).show();
      });
    });
  }
  private void showIntegrationCoverage(){
    final String pairedHost=prefs.getString("url",""),pairedToken=prefs.getString("token","");
    if(pairedHost.isEmpty()||pairedToken.isEmpty()){
      new AlertDialog.Builder(this).setTitle("Application evidence")
        .setMessage("Connect to your Windows worker to inspect its retained diagnostic evidence.")
        .setPositiveButton("Connections",(d,w)->show(3))
        .setNeutralButton("Local apps",(d,w)->showCrossAppDiagnostics()).setNegativeButton("Close",null).show();
      return;
    }
    io.execute(()->{
      try{
        JSONObject response=readOwnerStatus("/api/v1/diagnostics/coverage");
        if(response.optBoolean("phone_app_catalog_available")&&response.optJSONArray("apps")==null)
          throw new IllegalStateException("Invalid coverage catalog");
        runOnUiThread(()->{
          if(destroyed||!pairedHost.equals(prefs.getString("url",""))||!pairedToken.equals(prefs.getString("token","")))return;
          renderIntegrationCoverage(response);
        });
      }catch(Exception error){
        runOnUiThread(()->{
          if(destroyed||!pairedHost.equals(prefs.getString("url",""))||!pairedToken.equals(prefs.getString("token","")))return;
          new AlertDialog.Builder(this).setTitle("Application evidence unavailable")
            .setMessage("Windows diagnostic coverage could not be read ("+error.getClass().getSimpleName()+"). No app coverage is inferred.")
            .setPositiveButton("Retry",(d,w)->showIntegrationCoverage())
            .setNeutralButton("Local apps",(d,w)->showCrossAppDiagnostics()).setNegativeButton("Close",null).show();
        });
      }
    });
  }
  private void renderIntegrationCoverage(JSONObject response){
    boolean catalog=response.optBoolean("phone_app_catalog_available"),bridges=response.optBoolean("partner_bridge_catalog_available");
    org.json.JSONArray apps=response.optJSONArray("apps");
    LinearLayout page=v();pad(page,15,12);
    LinearLayout summary=card();
    rowTitle(summary,"Diagnostic evidence","Windows worker · retained event window",icon("activity",DesignSystem.TEAL,23));
    gap(summary,8);
    wide(summary,t(response.optInt("events_examined",0)+" events examined · "+response.optInt("recent_event_source_count",0)+" sources",14,DesignSystem.TEXT,true));
    gap(summary,7);
    wide(summary,t("Window: "+response.optInt("lookback_minutes",0)+" minutes"+
      (response.optBoolean("events_window_may_be_truncated")?" · results may be truncated":""),12,DesignSystem.MUTED,false));
    gap(summary,7);
    wide(summary,t(catalog?"App catalog available":"App catalog unavailable",12,catalog?DesignSystem.TEAL:DesignSystem.WARNING,true));
    wide(summary,t(bridges?response.optInt("native_partner_count",0)+" native bridge providers":"Bridge inventory unavailable",
      12,bridges?DesignSystem.TEXT:DesignSystem.WARNING,false));
    gap(summary,7);
    wide(summary,t("No observed event does not establish health, failure or absence of instrumentation.",11,DesignSystem.MUTED,false));
    wide(page,summary);gap(page,10);
    EditText search=input("",false,"Find an app by name or package");wide(page,search);gap(page,8);
    TextView matches=t("",12,DesignSystem.MUTED,false);wide(page,matches);gap(page,8);
    ScrollView scroll=new ScrollView(this);LinearLayout rows=v();scroll.addView(rows);
    page.addView(scroll,new LinearLayout.LayoutParams(-1,0,1));
    AlertDialog dialog=new AlertDialog.Builder(this).setTitle("Application evidence")
      .setView(page).setPositiveButton("Local apps",(d,w)->showCrossAppDiagnostics())
      .setNeutralButton("Refresh",(d,w)->showIntegrationCoverage()).setNegativeButton("Close",null).create();
    Runnable render=()->{
      rows.removeAllViews();
      String term=search.getText().toString().strip().toLowerCase(Locale.ROOT);
      int count=0;
      if(catalog&&apps!=null)for(int i=0;i<apps.length();i++){
        JSONObject app=apps.optJSONObject(i);if(app==null)continue;
        String pkg=app.optString("package",""),name=app.optString("name",pkg);
        if(!pkg.matches("[A-Za-z0-9_.]{3,180}")||
            (!term.isEmpty()&&!pkg.toLowerCase(Locale.ROOT).contains(term)&&!name.toLowerCase(Locale.ROOT).contains(term)))continue;
        boolean observed=app.optBoolean("recent_instrumented_event_observed"),discovered=app.optBoolean("partner_bridge_discovered"),approved=app.optBoolean("partner_bridge_approved");
        String bridgeStatus=!bridges?"Bridge status unavailable":approved&&discovered?"Bridge approved":discovered?"Requires local approval":"Bridge not discovered";
        LinearLayout row=clickableCard(()->{
          dialog.dismiss();inspectCoverageApp(pkg,name);
        });
        rowTitle(row,name,pkg,icon("arrow",DesignSystem.MUTED,18));gap(row,7);
        wide(row,t(bridgeStatus,12,bridges&&approved&&discovered?DesignSystem.TEAL:DesignSystem.MUTED,true));
        gap(row,4);wide(row,t(observed?"Recent instrumented event observed":"No recent instrumented event observed",12,DesignSystem.MUTED,false));
        wide(rows,row);gap(rows,7);count++;
      }
      matches.setText(count+(count==1?" app":" apps"));
      if(count==0)wide(rows,t(!catalog?"App catalog unavailable. Refresh or inspect local apps.":term.isEmpty()?"No matching Asterion apps in the returned catalog.":"No apps match this search.",13,DesignSystem.MUTED,false));
    };
    search.addTextChangedListener(new android.text.TextWatcher(){
      public void beforeTextChanged(CharSequence value,int start,int count,int after){}
      public void onTextChanged(CharSequence value,int start,int before,int count){render.run();}
      public void afterTextChanged(android.text.Editable value){}
    });
    render.run();dialog.show();
    if(dialog.getWindow()!=null){
      int height=getResources().getDisplayMetrics().heightPixels;
      dialog.getWindow().setLayout(-1,Math.min(dp(700),Math.max(dp(240),height-dp(72))));
      dialog.getWindow().setSoftInputMode(android.view.WindowManager.LayoutParams.SOFT_INPUT_ADJUST_RESIZE|
        android.view.WindowManager.LayoutParams.SOFT_INPUT_STATE_ALWAYS_HIDDEN);
    }
    page.setFocusableInTouchMode(true);page.requestFocus();
  }
  /** Windows evidence is a snapshot, not permission to dispatch to an app.
   * Re-discover the local package and current signed provider before opening
   * the existing action workspace. */
  private void inspectCoverageApp(String pkg,String name){
    io.execute(()->{
      try{
        String local=AppCatalog.launchable(this).get(pkg);
        if(local==null)throw new IllegalStateException("App no longer discovered");
        org.json.JSONArray providers=AppBridge.list(this).getJSONArray("apps");
        boolean found=false,approved=false;
        for(int i=0;i<providers.length();i++){
          JSONObject provider=providers.optJSONObject(i);
          if(provider!=null&&pkg.equals(provider.optString("package"))){found=true;approved=provider.optBoolean("approved");break;}
        }
        final boolean available=found,authorized=approved;
        runOnUiThread(()->{if(!destroyed)showAppIntegrationActions(pkg,local,available,authorized);});
      }catch(Exception error){runOnUiThread(()->{
        if(destroyed)return;
        new AlertDialog.Builder(this).setTitle(name).setMessage("Current installed-app access could not be verified. No action was dispatched.")
          .setPositiveButton("Local apps",(d,w)->showCrossAppDiagnostics()).setNegativeButton("Close",null).show();
      });}
    });
  }
  private void retryRemoteView(){
    if("desktop".equals(pendingRemoteSection)&&!legacyDesktopRequested){
      showRemoteSection("desktop");return;
    }
    if(web!=null&&remoteReady&&remoteBindingCurrent()&&web.getVisibility()==View.VISIBLE){
      web.evaluateJavascript("(function(){if(typeof state!=='undefined'&&typeof showPage==='function'){showPage(state.page);}else{location.reload();}})()",null);
    }else connectRemote(true);
    if(!hostRefreshing)checkHost();
  }
  private void showRemoteSection(String section){showRemoteSection(section,false);}
  private void showRemoteSection(String section,boolean compatibility){
    if(!java.util.Arrays.asList("desktop","android","diagnostics","workflows").contains(section))return;
    if(compatibility&&(!"desktop".equals(section)||useReverseWindowsRoute()||!ControlPrivateVpn.pairedLanStillValid(this)||
        ControlTorRouteService.ownerProtectionRequested(this)||ControlTorRouteService.status().tunnel())){
      toast("The original paired LAN dashboard is unavailable.");return;
    }
    pendingRemoteSection=section;legacyDesktopRequested=compatibility;
    lastRemoteStatusObservation=0;
    if("desktop".equals(section)&&!compatibility){
      if(webStarted||remoteReady)remoteUnavailable("Windows desktop","Open PC for the native paired remote display.");
      String windows=prefs.getString("token",""),phone=getSharedPreferences("agent",MODE_PRIVATE).getString("token","");
      if(windows.length()>=32&&phone.length()>=32){startActivity(new Intent(this,WindowsRemoteActivity.class));return;}
      if(currentTab!=1)show(1);
      remoteUnavailable("Connect to your PC","Pair Windows and authorize phone remote access before opening PC.");return;
    }
    String name=switch(section){case "desktop"->"Windows";case "android"->"phone";case "workflows"->"workflow studio";default->"incidents";};
    if(screenConnection!=null)screenConnection.setText("Opening "+name+" workspace…");
    if(currentTab!=1)show(1);
    if(web!=null&&remoteReady&&remoteBindingCurrent()&&web.getVisibility()==View.VISIBLE)
      web.evaluateJavascript(
        "(function(){if(typeof showPage==='function')showPage("+
        JSONObject.quote(section)+");})()",value->observeRemoteScreenStatus());
    else if(!webStarted)connectRemote(true);
  }
  private void showFileTransferWorkspace(){
    if(destroyed||isFinishing()||fileTransferWorkspace!=null)return;
    OwnerWorkspace page=new OwnerWorkspace(this,"File transfers");
    fileTransferWorkspace=page;
    page.heading("Windows to this phone");
    page.row("storage","Receive a Windows file","Select an authorized path. Saves in Downloads/Asterion Control.",this::promptWifiTransfer);
    page.row("storage","Receive several Windows files","Review the list before sending. Each file has its own receipt.",this::promptWindowsBatch);
    page.heading("This phone to Windows");
    page.row("phone","Choose phone files","Select local documents, then confirm which copies Control may prepare.",()->{
      if(transferReady())pickPhoneFiles();
    });
    page.row("storage","Prepared phone files","Review file size and SHA-256, then choose the Windows destination.",this::promptPhoneExport);
    page.row("storage","Send several prepared phone files","Select prepared copies and one authorized Windows folder.",this::promptPhoneBatch);
    page.row("storage","Transfer a folder","Prepare a folder for Windows or restore a received bundle.",this::showFolderTransferActions);
    page.heading("Manage Windows files");
    page.row("search","Find Windows files","Search a selected folder by filename; open or receive only after choosing.",this::showWindowsFileSearch);
    page.row("storage","Read a Windows text file","Read exact original text without saving a phone copy.",this::showWindowsFilePreview);
    page.row("storage","Rename or move a Windows file","Select an exact file and destination, then confirm. No overwrite.",this::showWindowsFileMove);
    page.heading("Status and recovery");
    transferFeedback=page.text(transferNotice.isEmpty()?"No transfer status checked in this session.":transferNotice,
      14,DesignSystem.TEXT,false);
    transferFeedback.setTextIsSelectable(true);
    transferFeedback.setAccessibilityLiveRegion(View.ACCESSIBILITY_LIVE_REGION_POLITE);
    page.add(page.body,transferFeedback);page.gap(8);
    page.row("refresh","Check retained receipt","Read status only. This does not start, resume or install anything.",this::checkLastTransfer);
    page.row("activity","Transfer history","Review earlier exact receipts, including interrupted files and batches.",this::openTransferHistory);
    page.row("activity","Review last multi-file receipt","Open the individual file outcomes.",this::reviewLastBatch);
    page.row("activity","Review local preparation","Check prepared copies, folder operations and cancel active local work.",this::reviewFolderOperation);
    page.row("refresh","Resume retained transfer","Only after an interruption. Uses the original files and receipt.",this::promptResumeTransfer);
    transferCancelAction=DesignSystem.vertical(this);
    transferCancelAction.addView(page.action("Request cancellation",this::confirmTransferCancellation));
    page.add(page.body,transferCancelAction);
    refreshFileTransferActions();
    page.dialog.setOnDismissListener(ignored->{
      if(fileTransferWorkspace!=page)return;
      fileTransferWorkspace=null;transferFeedback=null;transferCancelAction=null;
    });
    page.show();
  }
  private boolean transferWritesAllowed(){
    if(!retainedReadEnabled()){toast("Enable paired phone access before transferring files");return false;}
    if(!transferPolicyAllowsWrites()){
      toast("The current Control security policy does not allow remote file transfers");return false;
    }
    return true;
  }
  private boolean transferPolicyAllowsWrites(){
    return retainedReadEnabled()&&ControlSecurityPolicy.canRemote(this,"POST","/transfer/start");
  }
  private void refreshFileTransferActions(){
    if(transferCancelAction!=null)transferCancelAction.setVisibility(
      activeTransferId==null||!activeTransferId.equals(observedActiveTransferId)||transferSubmitting||
      activeTransferId.equals(prefs.getString("transfer_cancel_claim_v1",""))?
        View.GONE:View.VISIBLE);
  }
  private void transferStatus(String message){
    transferNotice=message;
    if(transferFeedback!=null)transferFeedback.setText(message);
    refreshFileTransferActions();
  }
  private void enablePrivatePhoneRelay(){
    // Credentials are entered directly into the native app, never in a chat or
    // GitHub command file. Existing encrypted credentials can be reused.
    try{
      JSONObject state=PhoneGitBridge.status(this);
      if(state.optBoolean("enabled")){
        showPrivatePhoneRelayStatus();return;
      }
      if(state.optBoolean("token_present")){
        new AlertDialog.Builder(this)
          .setTitle("Enable direct phone relay")
          .setMessage("Reuse the existing encrypted repository credential for the optional private queue? This does not install a gateway or create a callable ChatGPT tool.")
          .setPositiveButton("Enable",(dialog,which)->configurePrivatePhoneRelay("",true))
          .setNegativeButton("Cancel",null).show();
        return;
      }
    }catch(Exception e){toast("Phone bridge status unavailable");return;}
    EditText credential=input("",true,"Fine-grained GitHub token");
    LinearLayout layout=v();layout.setPadding(dp(18),dp(10),dp(18),0);
    wide(layout,t("Create a GitHub token restricted to the private "
      +"Azrazieliz/Asterion-Control-Bridge repository, with Contents: Read and write. "
      +"Paste it here only. It is encrypted in Android Keystore storage.",
      12,DesignSystem.MUTED,false));
    gap(layout,12);wide(layout,credential);
    new AlertDialog.Builder(this).setTitle("Enable direct phone relay")
      .setView(layout)
      .setPositiveButton("Enable",(dialog,which)->{
        String token=credential.getText().toString().trim();
        credential.setText("");
        if(token.isEmpty()){toast("A repository-scoped token is required");return;}
        configurePrivatePhoneRelay(token,true);
      }).setNegativeButton("Cancel",null).show();
  }
  private void configurePrivatePhoneRelay(String token,boolean enabled){
    if(phoneBridgeFeedback!=null)phoneBridgeFeedback.setText("Configuring private phone relay...");
    io.execute(()->{
      try{
        JSONObject state=PhoneGitBridge.configure(this,token,enabled);
        runOnUiThread(()->{
          if(destroyed)return;
          if(phoneBridgeFeedback!=null)phoneBridgeFeedback.setText(
            state.optBoolean("enabled")?"Enabled · checking private command queue":"Relay disabled");
          if(enabled)startAgent();
          showPrivatePhoneRelayStatus();
        });
      }catch(Exception e){
        runOnUiThread(()->{
          if(phoneBridgeFeedback!=null)phoneBridgeFeedback.setText(
            "Unable to configure relay: "+e.getClass().getSimpleName());
        });
      }
    });
  }
  private void showPrivatePhoneRelayStatus(){
    try{
      JSONObject state=PhoneGitBridge.status(this);
      boolean enabled=state.optBoolean("enabled");
      long polled=state.optLong("last_poll_ms",0);
      long success=state.optLong("last_success_ms",0);
      String text=(enabled?"Enabled":"Disabled")
        +" · credential: "+(state.optBoolean("token_present")?"saved":"missing")
        +" · phone service: "+(AgentService.running?"running":"stopped")
        +"\nLast poll: "+(polled>0?new java.util.Date(polled).toString():"never")
        +"\nLast success: "+(success>0?new java.util.Date(success).toString():"never")
        +"\nCompleted commands: "+state.optLong("completed",0)
        +"\nLast error: "+state.optString("last_error","none");
      if(phoneBridgeFeedback!=null)phoneBridgeFeedback.setText(
        enabled?(polled>0L&&System.currentTimeMillis()-polled<30000L&&
           success>0L&&System.currentTimeMillis()-success<30000L?
           "Recently active · live connection not guaranteed":
           success>0L?"Enabled · historical success only":"Enabled · not yet verified"):
        "Disabled");
      new AlertDialog.Builder(this).setTitle("Private phone relay status")
        .setMessage(text).setPositiveButton("Close",null).show();
    }catch(Exception e){toast("Relay status unavailable");}
  }
  private void disablePrivatePhoneRelay(){
    new AlertDialog.Builder(this).setTitle("Disable phone relay")
      .setMessage("Stop polling the private command queue? The encrypted token will remain saved for later reactivation.")
      .setPositiveButton("Disable",(dialog,which)->configurePrivatePhoneRelay("",false))
      .setNegativeButton("Cancel",null).show();
  }

  private void promptPhoneExport(){promptPhoneExport("");}
  private void promptPhoneExport(String resumeId){
    if(!transferReady())return;
    OwnerWorkspace ownerView=fileTransferWorkspace;
    io.execute(()->{
      try{
        JSONObject inventory=PhoneExportStore.list(this);
        JSONArray exports=inventory.getJSONArray("exports");
        int unavailable=inventory.optInt("unavailable_count",0);
        runOnUiThread(()->{
          if(destroyed||!mayShowTransferPrompt(ownerView))return;
          if(exports.length()==0&&unavailable==0){
            if(resumeId.isEmpty())pickPhoneFiles();
            else transferStatus("The original prepared file has expired or was revoked.");
            return;
          }
          String[] names=new String[exports.length()];
          for(int i=0;i<names.length;i++){
            JSONObject row=exports.optJSONObject(i);
            names[i]=row.optString("name")+" · "+android.text.format.Formatter.formatFileSize(this,row.optLong("size"));
          }
          AlertDialog.Builder chooser=new AlertDialog.Builder(this)
            .setTitle(unavailable==0?"Prepared phone files":
              exports.length()+" ready · "+unavailable+" unavailable")
            .setItems(names,(d,i)->showPhoneExport(exports.optJSONObject(i),resumeId))
            .setNegativeButton("Close",null);
          if(resumeId.isEmpty()){
            chooser.setPositiveButton("Choose more files",(d,w)->pickPhoneFiles());
            if(unavailable>0)chooser.setNeutralButton("Clear copies",(d,w)->confirmClearPreparedPhoneFiles());
          }
          chooser.show();
        });
      }catch(Exception e){runOnUiThread(()->toast("Prepared files unavailable: "+e.getClass().getSimpleName()));}
    });
  }
  private boolean mayShowTransferPrompt(OwnerWorkspace ownerView){
    return ownerView==null||(fileTransferWorkspace==ownerView&&ownerView.dialog.isShowing()&&foregroundActivity()==this);
  }
  private void confirmClearPreparedPhoneFiles(){
    new AlertDialog.Builder(this).setTitle("Revoke every prepared copy?")
      .setMessage("This removes all Control-prepared snapshots, including unavailable ones. Original documents are unchanged. Incomplete receives cannot resume from these copies.")
      .setPositiveButton("Revoke all",(d,w)->io.execute(()->{
        try{
          PhoneExportStore.revoke(this);
          runOnUiThread(()->{if(!destroyed)transferStatus("All prepared copies revoked");});
        }catch(Exception e){runOnUiThread(()->toast("Some private copies could not be removed"));}
      })).setNegativeButton("Cancel",null).show();
  }
  private boolean localFolderReady(){
    if(FolderLocalOperation.active()){toast("Review the active local preparation first");return false;}
    if(transferSubmitting||transferClaimed()){toast("Check the active transfer first");return false;}
    return true;
  }
  private void showFolderTransferActions(){
    if(FolderLocalOperation.active()){reviewFolderOperation();return;}
    new AlertDialog.Builder(this).setTitle("Transfer a folder")
      .setItems(new String[]{"Prepare a phone folder for Windows","Restore a received folder bundle on this phone","Review last folder operation","Prepare or restore folders on Windows"},(d,index)->{
        if(index==2){reviewFolderOperation();return;}
        if(index==3){showWindowsFolderWorkspace();return;}
        if(!localFolderReady())return;
        if(index==0){
          if(!transferReady())return;
          launchFolderTree(PHONE_FOLDER_EXPORT_REQUEST,false);
        }else{
          pendingFolderBundle=null;
          Intent picker=new Intent(Intent.ACTION_OPEN_DOCUMENT);
          picker.addCategory(Intent.CATEGORY_OPENABLE);
          picker.setType("*/*");picker.addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION);
          try{startActivityForResult(picker,PHONE_FOLDER_BUNDLE_REQUEST);}
          catch(Exception unavailable){toast("Android document picker unavailable");}
        }
      }).setNegativeButton("Close",null).show();
  }
  private WindowsFileSearchWorkspace windowsFileSearch;
  private void closeWindowsFileSearch(){
    WindowsFileSearchWorkspace old=windowsFileSearch;windowsFileSearch=null;
    if(old!=null)old.close();
  }
  private void showWindowsFileSearch(){
    closeWindowsFileSearch();
    WindowsWorkBinding binding=captureWindowsWork();
    if(binding==null)return;
    String pair=windowsSafetyPair(binding),phone=getSharedPreferences("agent",MODE_PRIVATE).getString("token","");
    WindowsTransientObservation.Scope scope=new WindowsTransientObservation.Scope(this);
    java.util.function.BooleanSupplier read=()->scope.current()&&windowsSafetyPairCurrent(binding,pair)&&foregroundActivity()==this;
    if(!read.getAsBoolean()){scope.close();toast("Connect the original authorized Windows worker first");return;}
    String scopePin;
    try{scopePin=windowsFileScopePin(binding.token(),phone);}catch(Exception unavailable){scope.close();return;}
    windowsFileSearch=WindowsFileSearchWorkspace.show(this,io,scopePin,read,scope,(path,body)->{
      if(!WindowsFileSearchWorkspace.validRequest(path,body)||!WindowsFileSearchWorkspace.PICKER.equals(path)&&!scopePin.equals(body.opt("scope_pin")))
        throw new SecurityException("Unsupported Windows filename search");
      return pcVerifiedWindowsFileRequest(binding,phone,path,body,read);
    },path->showWindowsFilePreview(path,binding,pair),path->confirmSearchedWindowsFile(path,binding,pair));
  }
  private void confirmSearchedWindowsFile(String path,WindowsWorkBinding original,String pair){
    if(foregroundActivity()!=this||!windowsSafetyPairCurrent(original,pair)||!transferReady())return;
    TransferPickerBinding binding=new TransferPickerBinding(original.url(),original.token(),original.generation());
    if(!pickerCanSelect(binding))return;
    new AlertDialog.Builder(this).setTitle("Receive this Windows file?")
      .setMessage(path+"\n\nReceive in Downloads/Asterion Control. The current original file is checked by the existing transfer protocol.")
      .setPositiveButton("Transfer",(d,w)->{
        if(windowsSafetyPairCurrent(original,pair)&&pickerCanSelect(binding))submitWifiTransfer(path,binding,pair);
        else toast("Original pairing or transfer authority changed. Reopen the selection.");
      }).setNegativeButton("Cancel",null).show();
  }
  private WindowsFilePreviewWorkspace windowsFilePreview;
  private void closeWindowsFilePreview(){
    WindowsFilePreviewWorkspace old=windowsFilePreview;windowsFilePreview=null;
    if(old!=null)old.close();
  }
  private void showWindowsFilePreview(){showWindowsFilePreview(null,null,"");}
  private void showWindowsFilePreview(String chosenSource,WindowsWorkBinding original,String originalPair){
    closeWindowsFilePreview();
    if(original!=null&&(foregroundActivity()!=this||!windowsSafetyPairCurrent(original,originalPair)))return;
    WindowsWorkBinding binding=original==null?captureWindowsWork():original;
    if(binding==null)return;
    String pair=windowsSafetyPair(binding),phone=getSharedPreferences("agent",MODE_PRIVATE).getString("token","");
    WindowsTransientObservation.Scope scope=new WindowsTransientObservation.Scope(this);
    java.util.function.BooleanSupplier read=()->scope.current()&&windowsSafetyPairCurrent(binding,pair)&&foregroundActivity()==this;
    if(!read.getAsBoolean()){scope.close();toast("Connect the original authorized Windows worker first");return;}
    String scopePin;
    try{scopePin=windowsFileScopePin(binding.token(),phone);}catch(Exception unavailable){scope.close();return;}
    windowsFilePreview=WindowsFilePreviewWorkspace.show(this,io,scopePin,read,scope,(path,body)->{
      if(!WindowsFilePreviewWorkspace.validRequest(path,body)||!WindowsFilePreviewWorkspace.PICKER.equals(path)&&!scopePin.equals(body.opt("scope_pin")))
        throw new SecurityException("Unsupported Windows text operation");
      return pcVerifiedWindowsFileRequest(binding,phone,path,body,read);
    },chosenSource);
  }
  private static String windowsFileScopePin(String windows,String phone)throws Exception{
    return NexusLibraryProtocol.hash((NexusLibraryProtocol.hash(windows.getBytes(StandardCharsets.UTF_8))+"\0"+phone).getBytes(StandardCharsets.UTF_8));
  }
  private void showWindowsFileMove(){
    WindowsWorkBinding binding=captureWindowsWork();
    if(binding==null)return;
    String pair=windowsSafetyPair(binding);
    WindowsTransientObservation.Scope scope=new WindowsTransientObservation.Scope(this);
    java.util.function.BooleanSupplier read=()->scope.current()&&windowsSafetyPairCurrent(binding,pair)&&foregroundActivity()==this;
    java.util.function.BooleanSupplier move=()->read.getAsBoolean()&&transferPolicyAllowsWrites()&&!transferSubmitting&&!transferClaimed()&&!FolderLocalOperation.active();
    if(!read.getAsBoolean()){scope.close();toast("Connect the original authorized Windows worker first");return;}
    String scopePin;
    String phone=getSharedPreferences("agent",MODE_PRIVATE).getString("token","");
    try{
      scopePin=windowsFileScopePin(binding.token(),phone);
    }catch(Exception unavailable){scope.close();return;}
    WindowsFileMoveWorkspace.show(this,io,getSharedPreferences("windows_file_move",MODE_PRIVATE),pair,scopePin,read,move,scope,(path,body)->{
      if(!WindowsFileMoveWorkspace.validRequest(path,body)||!WindowsFileMoveWorkspace.PICKER.equals(path)&&!scopePin.equals(body.opt("scope_pin")))throw new SecurityException("Unsupported Windows file operation");
      return pcVerifiedWindowsFileRequest(binding,phone,path,body,WindowsFileMoveWorkspace.STATUS.equals(path)?read:move);
    });
  }
  /** An exact owner file request must not send its reusable Windows bearer
   * to a reassigned private IP. Prove the paired worker before every direct
   * request, or use the existing pinned reverse route. Only a read-only
   * identity probe may fall back; a dispatched move is never retried. */
  private record VerifiedWindowsFileRoute(boolean reverse,java.util.function.BooleanSupplier current){}
  private VerifiedWindowsFileRoute admitVerifiedWindowsFileRoute(WindowsWorkBinding binding,String phone,
      java.util.function.BooleanSupplier permitted)throws Exception{
    if(!permitted.getAsBoolean())throw new SecurityException("Original file operation authorization changed");
    String origin=binding.url().replaceAll("/+$","");
    if(!useReverseWindowsRoute()){
      ControlPrivateVpn.DesktopLanRoute lan=null;
      try{lan=ControlPrivateVpn.reviewDesktopLan(this,origin,binding.token(),phone,permitted);}
      catch(Exception unavailable){/* only the read-only identity challenge may fall back */}
      if(lan!=null){
        ControlPrivateVpn.DesktopLanRoute verified=lan;
        return new VerifiedWindowsFileRoute(false,
          ()->permitted.getAsBoolean()&&ControlPrivateVpn.desktopLanCurrent(this,verified,binding.token(),phone));
      }
    }
    WindowsReverseRpc.Session reverse=WindowsReverseRpc.currentSession();
    if(reverse==null||PhoneDirectMcp.authenticatedNetwork(this)==null||!permitted.getAsBoolean())
      throw new SecurityException("Original authenticated Windows route unavailable");
    return new VerifiedWindowsFileRoute(true,
      ()->permitted.getAsBoolean()&&reverse==WindowsReverseRpc.currentSession()&&PhoneDirectMcp.authenticatedNetwork(this)!=null);
  }
  private JSONObject pcVerifiedWindowsFileRequest(WindowsWorkBinding binding,String phone,String path,JSONObject body,
      java.util.function.BooleanSupplier permitted)throws Exception{
    VerifiedWindowsFileRoute route=admitVerifiedWindowsFileRoute(binding,phone,permitted);
    return pcBoundWindowsRequest(binding,"POST",path,body,route.reverse(),route.current());
  }
  private void showWindowsFolderWorkspace(){
    TransferPickerBinding binding=captureTransferPicker();
    if(binding==null)return;
    WindowsFolderWorkspace.show(this,io,prefs,WindowsFolderWorkspace.pairingTag(binding.url(),binding.token()),
      ()->pickerPairingCurrent(binding),()->pickerCanSelect(binding),
      (method,path,body)->pcTransferRequest(path,method,body,binding),path->{
        if(!pickerCanSelect(binding))return;
        new AlertDialog.Builder(this).setTitle("Receive verified Windows folder bundle?")
          .setMessage(path+"\n\nReceive in Downloads/Asterion Control, then restore using the phone folder workspace.")
          .setPositiveButton("Transfer",(d,w)->{
            if(pickerCanSelect(binding))submitWifiTransfer(path,binding);
            else toast("Pairing or transfer state changed. Reopen the operation.");
          }).setNegativeButton("Cancel",null).show();
      });
  }
  private void launchFolderTree(int request,boolean write){
    Intent picker=new Intent(Intent.ACTION_OPEN_DOCUMENT_TREE);
    picker.addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION|
      (write?Intent.FLAG_GRANT_WRITE_URI_PERMISSION:0));
    try{startActivityForResult(picker,request);}
    catch(Exception unavailable){pendingFolderBundle=null;toast("Android folder picker unavailable");}
  }
  private String folderReceiptSummary(JSONObject row){
    JSONObject result=row.optJSONObject("result");
    if("prepare_files".equals(row.optString("action"))){
      int prepared=row.optInt("prepared_count",0),selected=row.optInt("selected_count",0),failed=row.optInt("failed_count",0),unknown=row.optInt("unknown_count",0);
      if(row.optBoolean("worker_active",false))
        return "Preparing selected files · "+prepared+" / "+selected+" verified · File "+row.optInt("file_index",0)+" · "+
          row.optString("state").replace('_',' ')+" · "+android.text.format.Formatter.formatFileSize(this,row.optLong("phase_bytes",0));
      return prepared+" / "+selected+" prepared · "+failed+" failed · "+row.optInt("remaining_count",0)+" not prepared"+
        (unknown>0?" · "+unknown+" receipt(s) unconfirmed":"")+"\n"+row.optInt("available_count",0)+" currently available under the original pairing. No file was automatically replayed.";
    }
    if("completed".equals(row.optString("state"))&&result!=null&&result.optBoolean("verified",false)){
      if("prepare".equals(row.optString("action")))
        return "Folder bundle prepared and verified · "+result.optString("name");
      return "Verified restored folder · "+result.optString("root")+" · "+result.optInt("files")+" files · "+
        result.optInt("directories")+" folders · "+result.optLong("bytes")+" bytes";
    }
    if(row.optBoolean("worker_active",false))return "Folder "+row.optString("state")+" · "+row.optLong("phase_bytes",0)+" bytes";
    return row.optString("error","No verified folder result. Inspect the selected destination.");
  }
  private void monitorLocalFolder(String id,boolean offerResult){
    if(destroyed||!id.equals(folderMonitorId))return;
    try{
      JSONObject row=FolderLocalOperation.status(this);
      if(!id.equals(row.optString("id"))){
        folderMonitorId="";transferSubmitting=false;transferStatus("Folder receipt changed; review retained operation.");return;
      }
      transferStatus(folderReceiptSummary(row));
      if(row.optBoolean("worker_active",false)){
        handler.postDelayed(()->monitorLocalFolder(id,offerResult),750);return;
      }
      folderMonitorId="";transferSubmitting=false;
      if("prepare_files".equals(row.optString("action"))){
        if(offerResult&&row.optInt("available_count",0)>0&&foregroundActivity()==this)promptPhoneExport();
        return;
      }
      if(offerResult&&"completed".equals(row.optString("state"))&&row.optJSONObject("result")!=null&&
          row.optJSONObject("result").optBoolean("verified",false)){
        if("prepare".equals(row.optString("action")))promptPhoneExport();
        else{
          AlertDialog.Builder restored=new AlertDialog.Builder(this).setTitle("Folder restored and verified")
            .setMessage(folderReceiptSummary(row)+"\nEvery restored file was read back and checked.")
            .setPositiveButton("Done",null);
          if(hasLiveRestoredRoot(id))
            restored.setNeutralButton("Review repository",(d,w)->openRestoredRepository(id));
          restored.show();
        }
      }
    }catch(Exception unavailable){
      transferStatus("Folder receipt temporarily unavailable. Review retained operation; no replay.");
      if(FolderLocalOperation.active())handler.postDelayed(()->monitorLocalFolder(id,offerResult),1500);
      else{folderMonitorId="";transferSubmitting=false;}
    }
  }
  private boolean hasLiveRestoredRoot(String id){
    try{return FolderLocalOperation.liveRestoredRoot(this,id)!=null;}catch(Exception unavailable){return false;}
  }
  private void openRestoredRepository(String id){
    try{
      if(FolderLocalOperation.liveRestoredRoot(this,id)==null){toast("The original live folder grant ended. Select the folder again in Native Work.");return;}
      startActivity(new Intent(this,ControlCognitionActivity.class).putExtra(FolderLocalOperation.REPOSITORY_RECEIPT_EXTRA,id));
    }catch(Exception unavailable){toast("The original restored folder is unavailable.");}
  }
  private void reviewFolderOperation(){
    try{
      JSONObject row=FolderLocalOperation.status(this);
      if("idle".equals(row.optString("state"))){toast("No retained local preparation");return;}
      String id=row.getString("id");
      boolean filePreparation="prepare_files".equals(row.optString("action"));
      StringBuilder detail=new StringBuilder(folderReceiptSummary(row));
      if(filePreparation){
        JSONArray members=row.getJSONArray("members");
        for(int i=0;i<members.length();i++){
          JSONObject member=members.getJSONObject(i);
          detail.append("\nFile ").append(i+1).append(" · ").append(member.optString("state").replace('_',' '));
          if("completed".equals(member.optString("state")))detail.append(" · ").append(android.text.format.Formatter.formatFileSize(this,member.optLong("size",0)));
        }
      }
      AlertDialog.Builder dialog=new AlertDialog.Builder(this).setTitle(filePreparation?"Selected file preparation":"Folder operation receipt")
        .setMessage(detail+"\n\nReceipt: "+id)
        .setNegativeButton("Close",null);
      if(row.optBoolean("worker_active",false)){
        dialog.setNeutralButton("Cancel operation",(d,w)->{
          new AlertDialog.Builder(this).setTitle(filePreparation?"Cancel file preparation?":"Cancel folder operation?")
            .setMessage(filePreparation?"Stop future preparation. Verified private copies remain available under their existing grants. No original file is deleted.":"Stop future work. Any new partial destination remains for inspection. No original file is deleted.")
            .setPositiveButton("Cancel operation",(d2,w2)->{
              if(FolderLocalOperation.cancel(id))transferStatus("Cancellation requested. Waiting for the actual worker.");
              else toast("Operation already ended; review its receipt.");
            }).setNegativeButton("Keep working",null).show();
        });
        dialog.setPositiveButton("Refresh",(d,w)->reviewFolderOperation());
      }else if((filePreparation&&row.optInt("available_count",0)>0)||("completed".equals(row.optString("state"))&&"prepare".equals(row.optString("action"))))
        dialog.setPositiveButton("Prepared files",(d,w)->promptPhoneExport());
      else if("completed".equals(row.optString("state"))&&"restore".equals(row.optString("action"))&&hasLiveRestoredRoot(id))
        dialog.setPositiveButton("Review repository",(d,w)->openRestoredRepository(id));
      dialog.show();
    }catch(Exception unavailable){toast("Retained local preparation receipt unavailable");}
  }
  private void startLocalFolder(String action,FolderLocalOperation.Work work){
    try{
      String id=FolderLocalOperation.start(this,action,work);
      transferSubmitting=true;folderMonitorId=id;
      transferStatus("Folder operation accepted · "+id);monitorLocalFolder(id,true);
    }catch(Exception unavailable){transferStatus("Folder operation could not be admitted. Check its retained receipt.");}
  }
  private void prepareSelectedFolder(Uri uri){
    if(!localFolderReady()||!transferReady())return;
    new AlertDialog.Builder(this).setTitle("Prepare selected folder?")
      .setMessage("All documents and subfolders in the selected tree are read. The paired Windows computer can retrieve the verified private bundle for 24 hours. Original documents are unchanged. Unsupported names or incomplete provider inventories are refused.")
      .setPositiveButton("Prepare",(d,w)->{
        if(!localFolderReady()||!transferReady())return;
        startLocalFolder("prepare",(app,progress)->PhoneExportStore.prepareFolder(app,uri,progress).put("verified",true));
      }).setNegativeButton("Cancel",null).show();
  }
  private void restoreSelectedFolder(Uri source,Uri destination){
    if(!localFolderReady())return;
    new AlertDialog.Builder(this).setTitle("Restore received folder?")
      .setMessage("Control verifies the complete folder manifest and all file checksums before creating a new root in the selected directory. Existing folders are never merged or replaced. If interrupted, inspect the new partial tree; no automatic deletion or replay.")
      .setPositiveButton("Verify and restore",(d,w)->{
        if(!localFolderReady())return;
        startLocalFolder("restore",(app,progress)->{
          FolderBundle.Summary summary=FolderDocuments.restoreSelected(app,source,destination,progress);
          try{FolderLocalOperation.retainLiveRestoredRoot(destination,summary);}catch(Exception unavailable){/* Verified restore remains valid without optional live handoff. */}
          return new JSONObject().put("verified",true).put("root",summary.root).put("files",summary.files)
            .put("directories",summary.directories).put("bytes",summary.bytes);
        });
      }).setNegativeButton("Cancel",null).show();
  }
  private void pickPhoneFiles(){
    if(!transferReady())return;
    Intent picker=new Intent(Intent.ACTION_OPEN_DOCUMENT);
    picker.addCategory(Intent.CATEGORY_OPENABLE);
    picker.setType("*/*");picker.putExtra(Intent.EXTRA_ALLOW_MULTIPLE,true);
    picker.addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION);
    try{startActivityForResult(picker,PHONE_EXPORT_REQUEST);}
    catch(Exception unavailable){toast("Android document picker unavailable");}
  }
  private void preparePhoneExports(Intent selection){
    if(!transferReady())return;
    java.util.LinkedHashSet<Uri> files=new java.util.LinkedHashSet<>();
    ClipData items=selection.getClipData();
    if(items!=null)for(int i=0;i<items.getItemCount();i++){
      Uri uri=items.getItemAt(i).getUri();if(uri!=null)files.add(uri);
    }
    if(selection.getData()!=null)files.add(selection.getData());
    if(files.isEmpty())return;
    if(files.size()>PhoneExportStore.MAX_EXPORTS){toast("Choose up to 64 files at a time");return;}
    final PhoneExportStore.PreparationScope original;
    try{original=PhoneExportStore.capturePreparationScope(this);}
    catch(Exception unavailable){toast("Original phone and Windows pairing unavailable");return;}
    final java.util.concurrent.atomic.AtomicBoolean admitted=new java.util.concurrent.atomic.AtomicBoolean();
    AlertDialog confirmation=new AlertDialog.Builder(this).setTitle(files.size()==1?"Prepare selected file?":"Prepare "+files.size()+" files?")
      .setMessage("Your original paired Windows computer can retrieve each verified private copy for 24 hours. Preparation can continue while you rotate or leave this screen. You can cancel or revoke the prepared copies separately.")
      .setPositiveButton("Prepare",(dialog,which)->{
        if(!transferReady())return;
        try{
          original.require(this);
          String id=FolderLocalOperation.startFiles(this,new ArrayList<>(files),original);
          admitted.set(true);
          transferSubmitting=true;folderMonitorId=id;
          transferStatus("Selected file preparation accepted · "+id);monitorLocalFolder(id,true);
        }catch(Exception unavailable){transferStatus("Original selection or pairing changed; no new preparation was admitted. Review the retained receipt.");}
      }).setNegativeButton("Cancel",null).create();
    confirmation.setOnDismissListener(dialog->{if(!admitted.get())original.close();});
    confirmation.show();
  }
  private void showPhoneExport(JSONObject entry,String resumeId){
    String id=entry.optString("id"),name=entry.optString("name");
    if(!id.matches("[a-f0-9]{32}")){toast("Invalid prepared file");return;}
    new AlertDialog.Builder(this).setTitle(name)
      .setMessage(entry.optLong("size")+" bytes ready for the paired Windows worker.\n\nSHA-256: "+entry.optString("sha256")+
        "\n\nUse Receive on Windows when its paired LAN API is reachable. The Windows worker can also retrieve this same authorized file through its native WSS session. To resume, choose the same Windows destination.")
      .setPositiveButton(resumeId.isEmpty()?"Receive on Windows":"Resume on Windows",(dialog,which)->promptPhoneExportDestination(entry,resumeId))
      .setNeutralButton("Revoke",(dialog,which)->new AlertDialog.Builder(this)
        .setTitle("Revoke prepared copy?").setMessage("This removes only Control's private snapshot, not the original document. Incomplete receives cannot resume after revocation.")
        .setPositiveButton("Revoke",(d,w)->{
          io.execute(()->{
            try{PhoneExportStore.revoke(this,id);runOnUiThread(()->{if(!destroyed)transferStatus("Prepared copy revoked");});}
            catch(Exception e){runOnUiThread(()->toast("Could not remove prepared copy: "+e.getClass().getSimpleName()));}
          });
        }).setNegativeButton("Cancel",null).show())
      .setNegativeButton("Close",null).show();
  }
  private void promptPhoneExportDestination(JSONObject entry,String resumeId){
    TransferPickerBinding binding=captureTransferPicker();
    if(binding==null)return;
    String name=entry.optString("name","phone-file");
    String initial="Downloads\\"+name;
    if(!resumeId.isEmpty()){
      // Resume requires the original exact destination, not a new directory.
      promptPhoneExportDestinationManual(entry,resumeId,initial,binding);return;
    }
    openWindowsPicker(binding,WindowsFilePicker.Mode.DIRECTORY,paths->{
      String destination=windowsDestination(paths.get(0),name);
      if(destination==null){toast("Choose a valid Windows destination");return;}
      promptPhoneExportDestinationManual(entry,resumeId,destination,binding);
    },()->promptPhoneExportDestinationManual(entry,resumeId,initial,binding));
  }
  static String windowsDestination(String folder,String name){
    if(folder==null||folder.isBlank()||folder.length()>2048||folder.codePoints().anyMatch(Character::isISOControl)||name==null||name.isBlank()||".".equals(name)||"..".equals(name)
      ||name.codePoints().anyMatch(c->Character.isISOControl(c)||"/\\:*?\"<>|".indexOf(c)>=0))return null;
    String path=folder+(folder.endsWith("\\")||folder.endsWith("/")?"":"\\")+name;
    return path.length()<=2048?path:null;
  }
  private void promptPhoneExportDestinationManual(JSONObject entry,String resumeId,String initial,TransferPickerBinding binding){
    if(!pickerCanSelect(binding))return;
    String id=entry.optString("id");
    EditText field=input(initial,false,"Authorized Windows file path");
    AlertDialog.Builder choice=new AlertDialog.Builder(this).setTitle("Windows destination")
      .setMessage("Review the authorized Windows path, including the filename. Existing files are never overwritten. For an interrupted receive, select the same path.")
      .setView(field).setPositiveButton("Receive",(dialog,which)->{
        String path=field.getText().toString().trim();
        if(path.isEmpty()||path.length()>2048){toast("Choose a destination filename");return;}
        if(!pickerCanSelect(binding)){toast("Pairing or transfer state changed. Reopen the selection.");return;}
        submitPhoneExport(id,path,resumeId,binding);
      }).setNegativeButton("Cancel",null);
    if(resumeId.isEmpty())choice.setNeutralButton("Check receipt",(d,w)->{
      String path=field.getText().toString().trim();
      if(path.isEmpty()){toast("Enter the original Windows filename");return;}
      if(!pickerCanSelect(binding)||!transferReady())return;
      transferSubmitting=true;transferStatus("Reading the original Windows receipt…");
      io.execute(()->publishPhoneExportLookup(readPhoneExportReceipt(id,path,binding),binding));
    });
    choice.show();
  }
  private String readPhoneExportReceipt(String exportId,String pcPath,TransferPickerBinding binding){
    try{
      JSONObject reply=pcTransferRequest("/api/v1/phone/exports/receipt","POST",
        new JSONObject().put("export_id",exportId).put("pc_path",pcPath),binding);
      String id=reply.getString("id");
      if(Boolean.TRUE.equals(reply.opt("receipt_only"))&&"phone_to_pc".equals(reply.opt("direction"))&&
          id.matches("[a-f0-9]{32}"))return id;
    }catch(Exception unavailable){}
    return "";
  }
  private void publishPhoneExportLookup(String id,TransferPickerBinding binding){
    runOnUiThread(()->{
      transferSubmitting=false;
      if(destroyed||!retainedReadEnabled()||transferClaimed())return;
      if(!pickerPairingCurrent(binding)||!id.isEmpty()&&!phoneReceivePinCurrent(id)){
        transferStatus("Pairing changed. Check the original Windows worker before retrying; no receive was resent.");return;
      }
      if(id.isEmpty()){
        transferStatus("Original Windows receipt unavailable. Check the exact destination; no receive was resent.");
        return;
      }
      rememberTransfer(id);
      prefs.edit().putString("last_transfer_direction","phone_to_pc").commit();
      transferStatus("Found the original Windows receipt. Checking status without sending again…");
      beginTransferPolling(id,true);
    });
  }
  // The worker canonicalizes a Windows path; Android cannot safely derive
  // that identity from the typed path. Resolve it read-only first and keep
  // only the canonical receipt/parent and original paired scope, not the path.
  private String phoneReceivePair(TransferPickerBinding binding){
    String phone=getSharedPreferences("agent",MODE_PRIVATE).getString("token","");
    String url=binding==null?prefs.getString("url",""):binding.url();
    String token=binding==null?prefs.getString("token",""):binding.token();
    return url.isEmpty()||token.length()<32||phone.length()<32?"":WindowsFolderWorkspace.pairingTag(url,token+"\0"+phone);
  }
  private boolean phoneReceivePinCurrent(String id){
    String saved=prefs.getString("phone_receive_pair_v1:"+id,"");
    // Legacy receipts retain their original explicit review path; new
    // receives never replace an existing admission's original pair pin.
    return saved.isEmpty()||saved.equals(phoneReceivePair(null));
  }
  private boolean retainResolvedPhoneReceive(String id,String parent,String pair,String label){
    if(!id.matches("[a-f0-9]{32}")||!parent.matches("[a-f0-9]{64}")||!pair.matches("[a-f0-9]{64}")||
        !pair.equals(phoneReceivePair(null))||!phoneReceivePinCurrent(id))return false;
    String previousParent=prefs.getString("phone_receive_parent_v1:"+id,"");
    if(!previousParent.isEmpty()&&!parent.equals(previousParent))return false;
    SharedPreferences.Editor review=prefs.edit().putString("active_transfer_id",id).putString("last_transfer_id",id).putString("last_transfer_direction","phone_to_pc")
        .putString("phone_receive_pair_v1:"+id,pair).putString("phone_receive_parent_v1:"+id,parent)
        .putBoolean("transfer_submission_uncertain",true)
        .putString("active_transfer_attempt_v1",java.util.UUID.randomUUID().toString().replace("-",""));
    if(!stageTransferHistory(review,id,pair,"phone_to_pc",false,label)||!review.commit())return false;
    activeTransferId=id;return true;
  }
  private void submitPhoneExport(String exportId,String pcPath,String resumeId,TransferPickerBinding binding){
    if(!pickerCanSelect(binding)||!transferReady())return;
    if(!resumeId.isEmpty()&&(!resumeId.equals(prefs.getString("last_transfer_id",""))||!phoneReceivePinCurrent(resumeId))){
      toast("The retained receive or original pairing changed. Check its receipt first.");return;
    }
    String pair=phoneReceivePair(binding);
    if(pair.isEmpty()||!pair.equals(phoneReceivePair(null))){toast("Original phone and Windows pairing unavailable");return;}
    transferSubmitting=true;
    if(!resumeId.isEmpty()){
      // This is the same known receipt, never a new operation. Persist the
      // monitor before an explicitly approved resume too.
      if(!retainBeforeDispatch(resumeId,"phone_to_pc",false)){transferSubmitting=false;return;}
      transferStatus("Checking the original Windows receive…");
      dispatchResolvedPhoneExport(exportId,pcPath,resumeId,binding,pair,null,null,true);return;
    }
    transferStatus("Resolving exact Windows destination and recoverable receipt…");
    io.execute(()->{
      try{
        JSONObject identity=pcTransferRequest("/api/v1/phone/exports/identity","POST",
            new JSONObject().put("export_id",exportId).put("pc_path",pcPath),binding);
        String id=identity.getString("id"),parent=identity.getString("destination_parent_key"),scope=identity.getString("scope_pin");
        if(!Boolean.TRUE.equals(identity.opt("identity_only"))||!"phone_to_pc".equals(identity.opt("direction"))||
            !id.matches("[a-f0-9]{32}")||!parent.matches("[a-f0-9]{64}")||!scope.matches("[a-f0-9]{64}"))
          throw new IllegalStateException("Invalid canonical receive identity");
        runOnUiThread(()->{
          if(destroyed||!pickerPairingCurrent(binding)||!pair.equals(phoneReceivePair(null))||activeTransferId!=null||
              !prefs.getString("active_transfer_id","").isEmpty()||!retainResolvedPhoneReceive(id,parent,pair,TransferReceiptHistory.fileLabel(pcPath))){
            transferSubmitting=false;if(!destroyed)transferStatus("Original destination or pairing changed; no receive submitted.");return;
          }
          transferStatus("Original Windows receipt retained · "+id);
          dispatchResolvedPhoneExport(exportId,pcPath,id,binding,pair,parent,scope,false);
        });
      }catch(Exception unavailable){runOnUiThread(()->{
        transferSubmitting=false;if(!destroyed)transferStatus("Canonical Windows receive identity unavailable. No receive submitted; reconnect the original worker.");
      });}
    });
  }
  private void dispatchResolvedPhoneExport(String exportId,String pcPath,String id,TransferPickerBinding binding,String pair,String parent,String scope,boolean resume){
    io.execute(()->{
      try{
        if(!pickerPairingCurrent(binding)||!pair.equals(phoneReceivePair(null))||!phoneReceivePinCurrent(id)||
            !id.equals(prefs.getString("last_transfer_id",""))||!id.equals(prefs.getString("active_transfer_id","")))throw new SecurityException("Original receive scope changed before dispatch");
        String endpoint=resume?"/api/v1/phone/exports/"+id+"/resume":"/api/v1/phone/exports/receive";
        JSONObject request=new JSONObject().put("export_id",exportId).put("pc_path",pcPath);
        if(!resume){
          if(!id.equals(prefs.getString("active_transfer_id",""))||!parent.equals(prefs.getString("phone_receive_parent_v1:"+id,"")))
            throw new SecurityException("Original durable receive admission missing");
          request.put("expected_id",id).put("destination_parent_key",parent).put("scope_pin",scope);
        }
        JSONObject result=pcTransferRequest(endpoint,"POST",request,binding);
        if(!id.equals(result.optString("id"))||!"phone_to_pc".equals(result.optString("direction")))
          throw new IllegalStateException("Invalid receive receipt");
        runOnUiThread(()->{
          transferSubmitting=false;
          if(!id.equals(prefs.getString("last_transfer_id",""))||!phoneReceivePinCurrent(id))return;
          if(id.equals(prefs.getString("active_transfer_id","")))prefs.edit().putBoolean("transfer_submission_uncertain",false).commit();
          if(!destroyed&&pickerPairingCurrent(binding)&&pair.equals(phoneReceivePair(null))&&id.equals(activeTransferId)){
            transferStatus("Windows receive accepted · verifying file");beginTransferPolling(id,true);
          }
        });
      }catch(Exception failure){runOnUiThread(()->{
        transferSubmitting=false;if(destroyed)return;
        if(id.equals(activeTransferId)&&phoneReceivePinCurrent(id)&&pickerPairingCurrent(binding)){
          transferStatus("Receive acknowledgement unconfirmed. Checking retained original receipt; no resend.");beginTransferPolling(id,true);
        }else transferStatus("Original Windows receive unconfirmed. Check its retained receipt; nothing was resent.");
      });}
    });
  }
  private boolean transferClaimed(){
    return activeTransferId!=null||!prefs.getString("active_transfer_id","").isEmpty();
  }
  private boolean forwardAttemptCurrent(String id,String attempt){
    return id!=null&&attempt!=null&&attempt.matches("[a-f0-9]{32}")&&
      id.equals(prefs.getString("active_transfer_id",""))&&id.equals(prefs.getString("last_transfer_id",""))&&
      "pc_to_phone".equals(prefs.getString("last_transfer_direction",""))&&
      attempt.equals(prefs.getString("active_transfer_attempt_v1",""))&&phoneReceivePinCurrent(id);
  }
  private boolean transferReady(){
    if(FolderLocalOperation.active()){toast("Review the active local preparation first");return false;}
    if(transferSubmitting||transferClaimed()){toast("Check the active transfer first");return false;}
    return transferWritesAllowed();
  }
  /** A picker lease is only the existing pairing, not additional file or
   * transfer authority. Bind browse and final confirmation to its owner. */
  private record TransferPickerBinding(String url,String token,long generation){}
  private TransferPickerBinding captureTransferPicker(){
    if(!transferReady())return null;
    String url=prefs.getString("url",""),token=prefs.getString("token","");
    if(url.isBlank()||token.isBlank()){toast("Pair Windows first");return null;}
    return new TransferPickerBinding(url,token,hostPairingGeneration);
  }
  private boolean pickerPairingCurrent(TransferPickerBinding binding){
    return binding!=null&&!destroyed&&binding.generation()==hostPairingGeneration&&
        binding.url().equals(prefs.getString("url",""))&&binding.token().equals(prefs.getString("token",""))&&transferPolicyAllowsWrites();
  }
  private boolean pickerCanSelect(TransferPickerBinding binding){
    return pickerPairingCurrent(binding)&&!isFinishing()&&!transferSubmitting&&!transferClaimed()&&!FolderLocalOperation.active();
  }
  private void openWindowsPicker(TransferPickerBinding binding,WindowsFilePicker.Mode mode,java.util.function.Consumer<java.util.List<String>> selected,Runnable manual){
    if(!pickerCanSelect(binding))return;
    WindowsFilePicker.show(this,io,()->pickerCanSelect(binding),query->{
      if(!pickerCanSelect(binding))throw new SecurityException("Windows selection expired");
      return pcTransferRequest("/api/v1/phone/file-picker","POST",query,binding);
    },mode,paths->{
      if(!pickerCanSelect(binding)){toast("Pairing or transfer state changed. Reopen the selection.");return;}
      selected.accept(paths);
    },()->{if(pickerCanSelect(binding))manual.run();});
  }
  private void promptWindowsBatch(){
    TransferPickerBinding binding=captureTransferPicker();
    if(binding==null)return;
    openWindowsPicker(binding,WindowsFilePicker.Mode.FILES,paths->confirmWindowsBatch(paths,binding),()->promptWindowsBatchManual(binding));
  }
  private void promptWindowsBatchManual(TransferPickerBinding binding){
    if(!pickerCanSelect(binding))return;
    EditText field=input("",false,"One authorized Windows file path per line");
    field.setSingleLine(false);
    field.setInputType(InputType.TYPE_CLASS_TEXT|InputType.TYPE_TEXT_FLAG_MULTI_LINE);
    field.setMinLines(4);field.setMaxLines(8);
    new AlertDialog.Builder(this).setTitle("Receive selected Windows files")
      .setMessage("Enter up to 64 existing file paths, one per line. Each file is verified separately in Downloads/Asterion Control. This selection does not include folders.")
      .setView(field).setPositiveButton("Review and receive",(d,w)->{
        java.util.ArrayList<String> paths=new java.util.ArrayList<>();
        for(String line:field.getText().toString().split("\r?\n")){
          String value=line.trim();if(!value.isEmpty())paths.add(value);
        }
        confirmWindowsBatch(paths,binding);
      }).setNegativeButton("Cancel",null).show();
  }
  private void confirmWindowsBatch(java.util.List<String> paths,TransferPickerBinding binding){
    if(!pickerCanSelect(binding)||!transferReady())return;
    java.util.LinkedHashSet<String> unique=new java.util.LinkedHashSet<>();
    for(String path:paths)if(path==null||path.isBlank()||path.length()>2048||!unique.add(path)||unique.size()>64){
      toast("Use at most 64 distinct valid file paths");return;
    }
    if(unique.isEmpty()){toast("Select at least one file");return;}
    try{
      JSONArray list=new JSONArray();for(String path:unique)list.put(path);
      confirmBatch(new JSONObject().put("direction","pc_to_phone").put("paths",list),unique.size(),binding);
    }catch(Exception e){toast("Invalid file selection");}
  }
  private void promptPhoneBatch(){
    if(!transferReady())return;
    io.execute(()->{
      try{
        JSONArray offers=PhoneExportStore.list(this).getJSONArray("exports");
        runOnUiThread(()->{
          if(destroyed||!transferReady())return;
          if(offers.length()==0){
            new AlertDialog.Builder(this).setTitle("Prepare phone files")
              .setMessage("Select the original documents and approve their private prepared copies first.")
              .setPositiveButton("Choose files",(d,w)->pickPhoneFiles())
              .setNegativeButton("Cancel",null).show();return;
          }
          String[] labels=new String[offers.length()];boolean[] checked=new boolean[offers.length()];
          for(int i=0;i<labels.length;i++){
            JSONObject row=offers.optJSONObject(i);
            labels[i]=row.optString("name")+" · "+android.text.format.Formatter.formatFileSize(this,row.optLong("size"));
          }
          new AlertDialog.Builder(this).setTitle("Select prepared copies")
            .setMultiChoiceItems(labels,checked,(d,i,on)->checked[i]=on)
            .setPositiveButton("Choose destination",(d,w)->{
              JSONArray ids=new JSONArray();
              for(int i=0;i<checked.length;i++)if(checked[i])ids.put(offers.optJSONObject(i).optString("id"));
              if(ids.length()==0){toast("Select at least one prepared file");return;}
              TransferPickerBinding binding=captureTransferPicker();
              if(binding==null)return;
              openWindowsPicker(binding,WindowsFilePicker.Mode.DIRECTORY,paths->confirmPhoneBatchDestination(ids,paths.get(0),binding),
                ()->promptPhoneBatchDestinationManual(ids,binding));
            }).setNegativeButton("Cancel",null).show();
        });
      }catch(Exception unavailable){runOnUiThread(()->toast("Prepared phone files unavailable"));}
    });
  }
  private void promptPhoneBatchDestinationManual(JSONArray ids,TransferPickerBinding binding){
    if(!pickerCanSelect(binding))return;
    EditText folder=input("Downloads",false,"Existing authorized Windows directory");
    new AlertDialog.Builder(this).setTitle("Destination folder").setView(folder)
      .setMessage("Existing files will not be overwritten. Files are saved under their prepared names.")
      .setPositiveButton("Review and send",(d,w)->confirmPhoneBatchDestination(ids,folder.getText().toString().trim(),binding))
      .setNegativeButton("Cancel",null).show();
  }
  private void confirmPhoneBatchDestination(JSONArray ids,String path,TransferPickerBinding binding){
    if(!pickerCanSelect(binding)||!transferReady())return;
    if(path==null||path.isBlank()||path.length()>2048||ids.length()==0){toast("Choose a valid folder and prepared files");return;}
    try{confirmBatch(new JSONObject().put("direction","phone_to_pc").put("export_ids",ids).put("destination_folder",path),ids.length(),binding);}
    catch(Exception e){toast("Invalid file selection");}
  }
  private void confirmBatch(JSONObject body,int count,TransferPickerBinding binding){
    if(!pickerCanSelect(binding)||!transferReady())return;
    final String pair,id,scopePin;
    try{
      String phone=getSharedPreferences("agent",MODE_PRIVATE).getString("token","");
      if(phone.length()<32||binding.token().length()<32)throw new SecurityException("Original pairing unavailable");
      pair=WindowsFolderWorkspace.pairingTag(binding.url(),binding.token()+"\0"+phone);
      if(!pair.equals(phoneReceivePair(null)))throw new SecurityException("Original pairing changed");
      id=java.util.UUID.randomUUID().toString().replace("-","");
      scopePin=batchScopePin(id,body.getString("direction"),phone,binding.token());
    }catch(Exception invalid){toast("Original phone and Windows pairing unavailable");return;}
    StringBuilder review=new StringBuilder("The paired Windows worker checks all selected files first, then processes one at a time. Interrupted files have separate retained receipts. A batch is never automatically replayed.");
    JSONArray paths=body.optJSONArray("paths");
    if(paths!=null){review.append("\n\nSelected Windows files:\n");for(int i=0;i<paths.length();i++)review.append(paths.optString(i)).append('\n');}
    String destination=body.optString("destination_folder");
    if(!destination.isEmpty())review.append("\n\nWindows destination: ").append(destination).append("\nExisting files will not be overwritten.");
    new AlertDialog.Builder(this).setTitle("Transfer "+count+" selected file(s)?")
      .setMessage(review.toString())
      .setPositiveButton("Transfer",(d,w)->{if(pickerCanSelect(binding)&&pair.equals(phoneReceivePair(null)))submitBatch(body,binding,pair,id,scopePin);else toast("Pairing or transfer state changed. Reopen the selection.");})
      .setNegativeButton("Cancel",null).show();
  }
  // Same atomic preference transaction as the original pre-dispatch ID.
  // Never invent a historical pair from the currently installed credentials.
  private boolean stageTransferHistory(SharedPreferences.Editor edit,String id,String pair,String direction,boolean batch,String label){
    try{
      String existingPair=prefs.getString("phone_receive_pair_v1:"+id,"");
      if(!pair.equals(phoneReceivePair(null))||(!existingPair.isEmpty()&&!pair.equals(existingPair)))return false;
      String original=prefs.getString(TransferReceiptHistory.key(id),null);
      TransferReceiptHistory.Entry entry=TransferReceiptHistory.admit(id,original,pair,direction,batch,System.currentTimeMillis(),label);
      edit.putString(TransferReceiptHistory.key(id),entry.encoded()).putString("phone_receive_pair_v1:"+id,pair);
      return true;
    }catch(Exception invalid){return false;}
  }
  private boolean retainBeforeDispatch(String id,String direction,boolean batch){
    return retainBeforeDispatch(id,direction,batch,"","File");
  }
  private boolean retainBeforeDispatch(String id,String direction,boolean batch,String pair,String label){
    return retainBeforeDispatch(id,direction,batch,pair,label,false);
  }
  private static String verifiedSearchTransferKey(String id){return "verified_search_transfer_v1:"+id;}
  private boolean retainBeforeDispatch(String id,String direction,boolean batch,String pair,String label,boolean verifiedSearch){
    if(!id.matches("[a-f0-9]{32}")||!phoneReceivePinCurrent(id))return false;
    if(batch&&pair.isEmpty())return false;
    if(verifiedSearch&&(batch||!"pc_to_phone".equals(direction)||!pair.matches("[a-f0-9]{64}")))return false;
    SharedPreferences.Editor edit=prefs.edit().putString("active_transfer_id",id).putString("last_transfer_id",id)
      .putString("last_transfer_direction",direction).putBoolean("transfer_submission_uncertain",true)
      .putString("active_transfer_attempt_v1",java.util.UUID.randomUUID().toString().replace("-",""));
    if(!pair.isEmpty()&&!stageTransferHistory(edit,id,pair,direction,batch,label)){
      toast("Original transfer history or pairing changed; nothing submitted");return false;
    }
    if(batch)edit.putString("last_batch_id",id);
    if(verifiedSearch)edit.putString(verifiedSearchTransferKey(id),pair);
    if(!edit.commit()){toast("Cannot retain transfer identity; nothing submitted");return false;}
    activeTransferId=id;return true;
  }
  // Cross-language equality witness for the worker's actual registered
  // phone and authenticated bearer. No raw phone credential is transmitted.
  static String batchScopePin(String id,String direction,String phone,String windows)throws Exception{
    if(!id.matches("[a-f0-9]{32}")||!("phone_to_pc".equals(direction)||"pc_to_phone".equals(direction))||
        phone.length()<32||windows.length()<32)throw new SecurityException("Invalid reviewed batch pairing");
    String phoneKey=NexusLibraryProtocol.hash(phone.getBytes(StandardCharsets.UTF_8));
    String windowsKey=NexusLibraryProtocol.hash(windows.getBytes(StandardCharsets.UTF_8));
    return NexusLibraryProtocol.hash(("phone-transfer-batch-scope/1\0"+id+"\0"+direction+"\0"+phoneKey+"\0"+windowsKey).getBytes(StandardCharsets.UTF_8));
  }
  private void submitBatch(JSONObject body,TransferPickerBinding binding,String pair,String id,String scopePin){
    if(!pickerCanSelect(binding)||!transferReady()||!pair.equals(phoneReceivePair(null)))return;
    String direction=body.optString("direction");
    try{body.put("request_id",id).put("scope_pin",scopePin);}catch(Exception invalid){toast("Invalid batch");return;}
    JSONArray selected=body.optJSONArray("paths");if(selected==null)selected=body.optJSONArray("export_ids");
    String label=selected==null?"File batch":selected.length()+" selected files";
    if(!retainBeforeDispatch(id,direction,true,pair,label))return;
    transferSubmitting=true;transferStatus("Checking selected files · Receipt "+id);
    io.execute(()->{
      try{
        if(!pair.equals(phoneReceivePair(null))||!phoneReceivePinCurrent(id))throw new SecurityException("Original batch pairing changed");
        JSONObject ack=pcTransferRequest("/api/v1/phone/transfer-batches","POST",body,binding);
        if(!id.equals(ack.optString("id"))||!"batch".equals(ack.optString("kind"))||
           !direction.equals(ack.optString("direction")))throw new IllegalStateException("Different batch receipt");
        runOnUiThread(()->{
          transferSubmitting=false;
          if(id.equals(prefs.getString("active_transfer_id",""))&&phoneReceivePinCurrent(id))
            prefs.edit().putBoolean("transfer_submission_uncertain",false).commit();
          if(!destroyed&&id.equals(activeTransferId)){
            if(pickerPairingCurrent(binding)&&phoneReceivePinCurrent(id)){transferStatus("Batch accepted · "+id);beginTransferPolling(id,true);}
            else transferStatus("Pairing changed. Original batch receipt retained; reconnect the original worker.");
          }
        });
      }catch(Exception e){runOnUiThread(()->{
        transferSubmitting=false;
        if(!destroyed&&id.equals(activeTransferId)){
          if(pickerPairingCurrent(binding)&&phoneReceivePinCurrent(id)){
            transferStatus("Batch acknowledgement unconfirmed. Checking retained receipt; no resend.");
            beginTransferPolling(id,true);
          }else transferStatus("Pairing changed. Original batch receipt retained; no resend.");
        }
      });}
    });
  }
  private boolean batchReviewCurrent(TransferPickerBinding binding,String id){
    return !destroyed&&retainedReadEnabled()&&binding.generation()==hostPairingGeneration&&
        binding.url().equals(prefs.getString("url",""))&&binding.token().equals(prefs.getString("token",""))&&phoneReceivePinCurrent(id);
  }
  private boolean historyCurrent(TransferReceiptHistory.Entry entry){
    return entry!=null&&retainedReadEnabled()&&entry.pair().equals(phoneReceivePair(null))&&
      entry.pair().equals(prefs.getString("phone_receive_pair_v1:"+entry.id(),""))&&
      entry.equals(TransferReceiptHistory.decode(entry.id(),prefs.getString(TransferReceiptHistory.key(entry.id()),null)));
  }
  private void openTransferHistory(){
    if(!retainedReadEnabled()){toast("Paired access is required to review transfer history");return;}
    String pair=phoneReceivePair(null);
    java.util.List<TransferReceiptHistory.Entry> entries=TransferReceiptHistory.forPair(prefs.getAll(),pair);
    if(entries.isEmpty()){toast("No indexed receipts for this original pairing. Legacy last-receipt review remains available.");return;}
    TransferPickerBinding binding=new TransferPickerBinding(prefs.getString("url",""),prefs.getString("token",""),hostPairingGeneration);
    showTransferHistoryPage(entries,0,binding,fileTransferWorkspace);
  }
  private void showTransferHistoryPage(java.util.List<TransferReceiptHistory.Entry> entries,int page,TransferPickerBinding binding,OwnerWorkspace ownerView){
    if(!mayShowTransferPrompt(ownerView)||!transferRequestBindingCurrent(binding,"GET"))return;
    final int stride=24,start=page*stride,end=Math.min(entries.size(),start+stride);
    if(start<0||start>=end)return;
    String[] labels=new String[end-start];
    java.text.DateFormat time=java.text.DateFormat.getDateTimeInstance(java.text.DateFormat.SHORT,java.text.DateFormat.SHORT);
    for(int i=start;i<end;i++){
      TransferReceiptHistory.Entry entry=entries.get(i);
      labels[i-start]=entry.label()+" · "+("pc_to_phone".equals(entry.direction())?"Windows → phone":"Phone → Windows")+
        "\n"+time.format(new java.util.Date(entry.created()))+" · "+entry.id().substring(0,8);
    }
    AlertDialog.Builder picker=new AlertDialog.Builder(this).setTitle("Transfer history · "+(start+1)+"–"+end+" of "+entries.size())
      .setItems(labels,(d,which)->{
        TransferReceiptHistory.Entry entry=entries.get(start+which);
        if(!historyCurrent(entry)||!transferRequestBindingCurrent(binding,"GET")){toast("Original transfer pairing changed");return;}
        if(entry.batch())reviewBatch(entry.id(),entry);else reviewHistoricalSingle(entry,binding,ownerView);
      }).setNegativeButton("Close",null);
    if(start>0)picker.setNeutralButton("Previous",(d,w)->showTransferHistoryPage(entries,page-1,binding,ownerView));
    if(end<entries.size())picker.setPositiveButton("More",(d,w)->showTransferHistoryPage(entries,page+1,binding,ownerView));
    picker.show();
  }
  private void reviewHistoricalSingle(TransferReceiptHistory.Entry entry,TransferPickerBinding binding,OwnerWorkspace ownerView){
    if(!historyCurrent(entry)||!transferRequestBindingCurrent(binding,"GET"))return;
    io.execute(()->{
      try{
        if(!historyCurrent(entry)||!transferRequestBindingCurrent(binding,"GET"))return;
        JSONObject job=pcTransferRequest("/api/v1/phone/transfers/"+entry.id(),"GET",null,binding);
        if(!historyCurrent(entry)||!transferRequestBindingCurrent(binding,"GET"))return;
        TransferReceiptCodec.Single file=TransferReceiptCodec.single(job,entry.id(),entry.direction());
        if(file==null)throw new SecurityException("Original receipt incomplete or inconsistent");
        String state=job.optString("state");
        String text=entry.label()+"\nReceipt "+entry.id()+"\n"+state+" · "+file.sent+" / "+file.total+" bytes";
        if(file.digest!=null)text+="\nSHA-256: "+file.digest;
        if(file.publication!=null)text+="\nVerified destination: "+file.publication.optString("location",file.publication.optString("name"));
        else if(file.awaitingPublication)text+="\nAndroid publication is not yet confirmed.";
        else if(file.recoveryBound)text+="\nThis receipt has an original resumable identity. The worker must still revalidate the original bytes and committed offset.";
        else if("outcome_unknown".equals(state))text+="\nOutcome unknown. Inspect the original destination before retrying; no new transfer is authorized.";
        final String detail=text;
        runOnUiThread(()->{
          if(!mayShowTransferPrompt(ownerView)||!historyCurrent(entry)||!transferRequestBindingCurrent(binding,"GET"))return;
          AlertDialog.Builder review=new AlertDialog.Builder(this).setTitle("Original transfer receipt").setMessage(detail).setNegativeButton("Close",null);
          if(file.recoveryBound&&!job.optBoolean("worker_active",false))review.setPositiveButton("Review resume",(d,w)->{
            if(!historyCurrent(entry)||!transferRequestBindingCurrent(binding,"GET")||!transferReady())return;
            // Only choose an already observed original receipt for the existing
            // resume UI. This does not issue a resume or transfer request.
            if(!prefs.edit().putString("last_transfer_id",entry.id()).putString("last_transfer_direction",entry.direction())
                .putBoolean("transfer_submission_uncertain",false).commit()){toast("Original receipt could not be selected");return;}
            promptResumeTransfer();
          });
          review.show();
        });
      }catch(Exception failure){runOnUiThread(()->{if(mayShowTransferPrompt(ownerView)&&historyCurrent(entry))
        toast("Original receipt unavailable or inconsistent. No transfer or retry was sent.");});}
    });
  }
  private void reviewLastBatch(){reviewBatch(prefs.getString("last_batch_id",""),null);}
  private void reviewBatch(String id,TransferReceiptHistory.Entry historical){
    if(!retainedReadEnabled()){toast("Paired access is required to read remote receipts");return;}
    if(!id.matches("[a-f0-9]{32}")){toast("No retained batch receipt");return;}
    if(historical!=null&&(!historical.batch()||!id.equals(historical.id())||!historyCurrent(historical))){toast("Original batch review unavailable");return;}
    String originalPair=prefs.getString("phone_receive_pair_v1:"+id,"");
    if(!phoneReceivePinCurrent(id)){toast("Reconnect the original batch pairing");return;}
    TransferPickerBinding binding=new TransferPickerBinding(prefs.getString("url",""),prefs.getString("token",""),hostPairingGeneration);
    OwnerWorkspace ownerView=fileTransferWorkspace;
    io.execute(()->{
      try{
        if(!batchReviewCurrent(binding,id))return;
        JSONObject job=pcTransferRequest("/api/v1/phone/transfers/"+id,"GET",null,binding);
        if(!batchReviewCurrent(binding,id))return;
        if(!id.equals(job.optString("id"))||historical!=null&&(!historyCurrent(historical)||!historical.direction().equals(job.optString("direction"))))throw new IllegalStateException("Different receipt");
        String summary=TransferReceiptCodec.summarizeBatch(job);
        JSONArray files=job.getJSONArray("children");
        String[] labels=new String[files.length()];
        for(int i=0;i<labels.length;i++){
          JSONObject row=files.getJSONObject(i);
          labels[i]=row.getString("name")+" · "+row.getString("state")+" · "+row.getLong("bytes_sent")+"/"+row.getLong("size")+" bytes";
        }
        runOnUiThread(()->{
          if(destroyed||!mayShowTransferPrompt(ownerView)||!batchReviewCurrent(binding,id))return;
          new AlertDialog.Builder(this).setTitle(summary).setItems(labels,(d,i)->{
            JSONObject child=files.optJSONObject(i);
            String childId=child.optString("id"),phase=child.optString("state");
            if(job.optBoolean("worker_active",false)||transferClaimed()||transferSubmitting){
              toast("Wait for the current batch or transfer to stop");return;
            }
            if("not_submitted".equals(phase)||"pending".equals(phase)){
              toast("This file was not submitted. Select it in a new operation if needed.");return;
            }
            if(!batchReviewCurrent(binding,id)||!phoneReceivePinCurrent(childId)||
                !childId.matches("[a-f0-9]{32}")||(historical==null?!id.equals(prefs.getString("last_batch_id","")):!historyCurrent(historical))||
                !originalPair.equals(prefs.getString("phone_receive_pair_v1:"+id,""))){
              toast("Original batch or child pairing changed");return;
            }
            SharedPreferences.Editor childReceipt=prefs.edit().putString("active_transfer_id",childId)
               .putString("last_transfer_id",childId).putString("last_transfer_direction",job.optString("direction"))
              .putString("last_batch_id",id).remove("active_transfer_attempt_v1").putBoolean("transfer_submission_uncertain",false);
            if(!originalPair.isEmpty()&&!stageTransferHistory(childReceipt,childId,originalPair,job.optString("direction"),false,TransferReceiptHistory.fileLabel(child.optString("name")))){
              toast("Original child history or pairing changed");return;
            }
            if(!childReceipt.commit()){toast("Cannot retain the original child receipt");return;}
            activeTransferId=childId;
            transferStatus("Checking the original file receipt "+childId);beginTransferPolling(childId,true);
          }).setNegativeButton("Close",null).show();
        });
      }catch(Exception e){runOnUiThread(()->toast("Batch receipt unavailable or inconsistent"));}
    });
  }
  private void promptWifiTransfer(){
    TransferPickerBinding binding=captureTransferPicker();
    if(binding==null)return;
    openWindowsPicker(binding,WindowsFilePicker.Mode.FILE,paths->{
      if(paths.size()!=1)return;
      String path=paths.get(0);
      if(path.isBlank()||path.length()>2048)return;
      new AlertDialog.Builder(this).setTitle("Receive this Windows file?")
        .setMessage(path+"\n\nReceive in Downloads/Asterion Control through the existing paired connection.")
        .setPositiveButton("Transfer",(d,w)->{if(pickerCanSelect(binding))submitWifiTransfer(path,binding);else toast("Pairing or transfer state changed. Reopen the selection.");})
        .setNegativeButton("Cancel",null).show();
    },()->promptWifiTransferManual(binding));
  }
  private void promptWifiTransferManual(TransferPickerBinding binding){
    if(!pickerCanSelect(binding))return;
    EditText field=input("",false,"PC path, for example Downloads\\report.zip");
    new AlertDialog.Builder(this)
      .setTitle("Send PC file over the paired connection")
      .setMessage("Enter the path of an existing Windows file inside the authorized Asterion Control PC root. The phone receives it in Downloads/Asterion Control.")
      .setView(field)
      .setPositiveButton("Transfer",(d,w)->{
        String pcPath=field.getText().toString().trim();
        if(pcPath.isEmpty()||pcPath.length()>2048){toast("Choose a Windows file path");return;}
        if(pickerCanSelect(binding))submitWifiTransfer(pcPath,binding);
        else toast("Pairing or transfer state changed. Reopen the selection.");
      })
      .setNegativeButton("Cancel",null).show();
  }
  private void promptResumeTransfer(){
    if(!transferReady())return;
    if(prefs.getString("last_transfer_id","").equals(prefs.getString("last_batch_id",""))&&
        !prefs.getString("last_batch_id","").isEmpty()){
      reviewLastBatch();return;
    }
    if("phone_to_pc".equals(prefs.getString("last_transfer_direction",""))){
      String original=prefs.getString("last_transfer_id","");
      if(!original.matches("[a-f0-9]{32}")){toast("No retained receive receipt");return;}
      promptPhoneExport(original);return;
    }
    String id=prefs.getString("last_transfer_id","");
    if(!id.matches("[a-f0-9]{32}")){
      toast("No retained transfer identity. Check Downloads; no automatic replay.");return;
    }
    TransferPickerBinding binding=captureTransferPicker();
    if(binding==null||!phoneReceivePinCurrent(id))return;
    EditText field=input("",false,"Original authorized PC file path");
    new AlertDialog.Builder(this)
      .setTitle("Resume the retained transfer")
      .setMessage("Select the original Windows file. Control will recheck its SHA-256, the original Android transfer identity and committed bytes. It will never start a second transfer from this action.")
      .setView(field)
      .setPositiveButton("Resume",(dialog,which)->{
        String path=field.getText().toString().trim();
        if(path.isEmpty()){toast("Choose the original Windows file");return;}
        submitWifiResume(id,path,binding);
      })
      .setNegativeButton("Cancel",null).show();
  }
  private void submitWifiResume(String id,String pcPath,TransferPickerBinding binding){
    if(!pickerCanSelect(binding)||!transferReady()||!phoneReceivePinCurrent(id))return;
    if(!id.equals(prefs.getString("last_transfer_id",""))){
      toast("Retained transfer changed; check its status");return;
    }
    if(!retainBeforeDispatch(id,"pc_to_phone",false))return;
    String attempt=prefs.getString("active_transfer_attempt_v1","");
    transferSubmitting=true;
    transferStatus("Checking retained Android identity and source file…");
    io.execute(()->{
      try{
        if(!forwardAttemptCurrent(id,attempt))throw new SecurityException("Original resume attempt changed");
        JSONObject out=pcTransferRequest("/api/v1/phone/transfers/"+id+"/resume","POST",
            new JSONObject().put("pc_path",pcPath),binding);
        if(!id.equals(out.optString("id"))||!out.optBoolean("resuming"))
          throw new IllegalStateException("Resume identity unconfirmed");
        runOnUiThread(()->{
          transferSubmitting=false;
          if(destroyed||!id.equals(activeTransferId)||!forwardAttemptCurrent(id,attempt))return;
          if(!pickerPairingCurrent(binding)){
            transferStatus("Original pairing changed. Resume receipt retained; no replay.");return;
          }
          prefs.edit().putBoolean("transfer_submission_uncertain",false).commit();
          transferStatus("Resume accepted · verifying the original file and offset");
          beginTransferPolling(id,true);
        });
      }catch(Exception e){runOnUiThread(()->{
        transferSubmitting=false;
        if(destroyed||!id.equals(activeTransferId)||!forwardAttemptCurrent(id,attempt))return;
        boolean refused=e instanceof TransferRequestFailure&&
            java.util.Arrays.asList(400,401,403,404,409,413,422,429).contains(((TransferRequestFailure)e).status);
        if(refused){
          prefs.edit().putBoolean("transfer_submission_uncertain",false).commit();
          releaseTransferMonitor();
          transferStatus("Resume refused: "+e.getMessage()+". Original receipt retained.");
        }else{
          transferStatus("Resume outcome uncertain. Checking the original receipt; no replay.");
          beginTransferPolling(id,true);
        }
      });}
    });
  }
  private boolean transferRequestBindingCurrent(TransferPickerBinding binding,String method){
    if(!"GET".equals(method))return pickerPairingCurrent(binding);
    return binding!=null&&!destroyed&&retainedReadEnabled()&&binding.generation()==hostPairingGeneration&&
      binding.url().equals(prefs.getString("url",""))&&binding.token().equals(prefs.getString("token",""));
  }
  private JSONObject pcTransferRequest(String path,String method,JSONObject body)throws Exception{
    return pcTransferRequest(path,method,body,null);
  }
  private JSONObject pcTransferRequest(String path,String method,JSONObject body,TransferPickerBinding binding)throws Exception{
    java.util.regex.Matcher retainedPhoneReceive=java.util.regex.Pattern.compile("/api/v1/phone/(?:transfers|exports)/([a-f0-9]{32})(?:/(?:cancel|resume))?").matcher(path);
    String retainedId=retainedPhoneReceive.matches()?retainedPhoneReceive.group(1):"";
    if(!retainedId.isEmpty()&&!phoneReceivePinCurrent(retainedId))throw new TransferRequestFailure(403,"Original Windows receive pairing unavailable");
    if(binding!=null&&!transferRequestBindingCurrent(binding,method))throw new TransferRequestFailure(403,"Original Windows selection is no longer authorized");
    // Revocation between a phone confirmation and the queued Windows request
    // must not be bypassed. The worker independently enforces the paired scope.
    if("POST".equals(method)&&path.startsWith("/api/v1/phone/")&&!transferPolicyAllowsWrites())
      throw new TransferRequestFailure(403,"Current Control policy does not allow this file operation");
    String searchId=retainedId;
    if(searchId.isEmpty()&&"POST".equals(method)&&"/api/v1/phone/transfers".equals(path)&&body!=null)
      searchId=body.optString("request_id","");
    String verifiedSearchPair=searchId.matches("[a-f0-9]{32}")?
      prefs.getString(verifiedSearchTransferKey(searchId),""):"";
    // Only the newly reviewed Search→Receive path opts into this exact
    // route fence. Its original receipt keeps the requirement on recovery.
    if(!verifiedSearchPair.isEmpty())return pcVerifiedSearchTransferRequest(path,method,body,binding,searchId,verifiedSearchPair);
    String url=(binding==null?prefs.getString("url",""):binding.url()).replaceAll("/+$","");
    String token=binding==null?prefs.getString("token",""):binding.token();
    if(url.isEmpty()||token.isEmpty())throw new IllegalStateException("Windows not paired");
    if(binding!=null&&!transferRequestBindingCurrent(binding,method))throw new TransferRequestFailure(403,"Original Windows selection is no longer authorized");
    if(useReverseWindowsRoute()&&WindowsReverseRpc.supportsWindowsOperation(method,path)){
      JSONObject receipt=WindowsReverseRpc.requestWindows(this,method,path,token,body);
      int code=receipt.getInt("status");JSONObject parsed=receipt.getJSONObject("body");
      if((binding!=null&&!transferRequestBindingCurrent(binding,method))||(!retainedId.isEmpty()&&!phoneReceivePinCurrent(retainedId))){
        if("POST".equals(method))throw new java.io.IOException("Original scope changed after dispatch; outcome unconfirmed");
        throw new TransferRequestFailure(403,"Original Windows receipt pairing changed");
      }
      if(code<200||code>=300)throw new TransferRequestFailure(code,parsed.optString("detail","transfer request refused"));
      return parsed;
    }
    HttpURLConnection conn=ControlPrivateVpn.openPairedPc(this,new URL(url+path));
    try{
      conn.setConnectTimeout(4000);conn.setReadTimeout(9000);
      conn.setInstanceFollowRedirects(false);
      conn.setRequestMethod(method);
      conn.setRequestProperty("Authorization","Bearer "+token);
      if(body!=null){
        conn.setDoOutput(true);conn.setRequestProperty("Content-Type","application/json");
        try(OutputStream out=conn.getOutputStream()){out.write(body.toString().getBytes(StandardCharsets.UTF_8));}
      }
      int code=conn.getResponseCode();
      java.io.InputStream input=code<400?conn.getInputStream():conn.getErrorStream();
      JSONObject parsed=TransferReceiptCodec.read(input);
      if((binding!=null&&!transferRequestBindingCurrent(binding,method))||(!retainedId.isEmpty()&&!phoneReceivePinCurrent(retainedId))){
        if("POST".equals(method))throw new java.io.IOException("Original scope changed after dispatch; outcome unconfirmed");
        throw new TransferRequestFailure(403,"Original Windows receipt pairing changed");
      }
      if(code<200||code>=300)throw new TransferRequestFailure(code,parsed.optString("detail","transfer request refused"));
      return parsed;
    }finally{conn.disconnect();}
  }
  private JSONObject pcVerifiedSearchTransferRequest(String path,String method,JSONObject body,TransferPickerBinding binding,
      String id,String originalPair)throws Exception{
    String endpoint="/api/v1/phone/transfers/"+id;
    boolean submit="POST".equals(method)&&"/api/v1/phone/transfers".equals(path)&&body!=null&&id.equals(body.optString("request_id"));
    boolean resume="POST".equals(method)&&(endpoint+"/resume").equals(path)&&body!=null;
    boolean cancel="POST".equals(method)&&(endpoint+"/cancel").equals(path)&&body!=null;
    boolean status="GET".equals(method)&&endpoint.equals(path)&&body==null;
    if(!(submit||resume||cancel||status))throw new TransferRequestFailure(403,"Unsupported original search receipt operation");
    String url=binding==null?prefs.getString("url",""):binding.url();
    String token=binding==null?prefs.getString("token",""):binding.token();
    String phone=getSharedPreferences("agent",MODE_PRIVATE).getString("token","");
    String attempt=prefs.getString("active_transfer_attempt_v1","");
    WindowsWorkBinding original=new WindowsWorkBinding(url,token,binding==null?hostPairingGeneration:binding.generation());
    java.util.function.BooleanSupplier permitted=()->!destroyed&&originalPair.equals(prefs.getString(verifiedSearchTransferKey(id),""))&&
      originalPair.equals(prefs.getString("phone_receive_pair_v1:"+id,""))&&originalPair.equals(phoneReceivePair(null))&&
      original.generation()==hostPairingGeneration&&url.equals(prefs.getString("url",""))&&token.equals(prefs.getString("token",""))&&
      phone.equals(getSharedPreferences("agent",MODE_PRIVATE).getString("token",""))&&
      (binding==null||transferRequestBindingCurrent(binding,method))&&
      (status?retainedReadEnabled():transferPolicyAllowsWrites())&&
      (!(submit||resume)||forwardAttemptCurrent(id,attempt))&&
      (!cancel||id.equals(prefs.getString("transfer_cancel_claim_v1",""))&&id.equals(prefs.getString("active_transfer_id","")));
    VerifiedWindowsFileRoute route;
    try{route=admitVerifiedWindowsFileRoute(original,phone,permitted);}
    catch(Exception unavailable){throw new TransferRequestFailure(403,"Original verified Windows route unavailable before dispatch");}
    if(!route.current().getAsBoolean())throw new TransferRequestFailure(403,"Original verified Windows route changed before dispatch");
    int code;JSONObject parsed;
    if(route.reverse()){
      if(!WindowsReverseRpc.supportsWindowsOperation(method,path)||!route.current().getAsBoolean())
        throw new TransferRequestFailure(403,"Original reverse transfer route unavailable before dispatch");
      JSONObject receipt=WindowsReverseRpc.requestWindows(this,method,path,token,body);
      code=receipt.getInt("status");parsed=receipt.getJSONObject("body");
    }else{
      HttpURLConnection connection=ControlPrivateVpn.openPairedPc(this,new URL(url.replaceAll("/+$","")+path));
      try{
        connection.setConnectTimeout(4000);connection.setReadTimeout(9000);connection.setInstanceFollowRedirects(false);
        connection.setRequestMethod(method);connection.setRequestProperty("Authorization","Bearer "+token);
        if(body!=null){
          byte[] payload=body.toString().getBytes(StandardCharsets.UTF_8);
          connection.setDoOutput(true);connection.setRequestProperty("Content-Type","application/json");
          connection.setFixedLengthStreamingMode(payload.length);
          if(!route.current().getAsBoolean())throw new TransferRequestFailure(403,"Original verified LAN changed before dispatch");
          try(OutputStream out=connection.getOutputStream()){
            if(!route.current().getAsBoolean())throw new java.io.IOException("Original verified LAN changed after opening request");
            out.write(payload);
          }
        }else if(!route.current().getAsBoolean())throw new TransferRequestFailure(403,"Original verified LAN changed before read");
        code=connection.getResponseCode();
        parsed=TransferReceiptCodec.read(code<400?connection.getInputStream():connection.getErrorStream());
      }finally{connection.disconnect();}
    }
    if(!route.current().getAsBoolean())throw new java.io.IOException("Original verified transfer route changed after dispatch; check retained receipt");
    if(code<200||code>=300)throw new TransferRequestFailure(code,parsed.optString("detail","transfer request refused"));
    return parsed;
  }
  private static final class TransferRequestFailure extends Exception{
    final int status;
    TransferRequestFailure(int code,String detail){super("HTTP "+code+": "+detail);status=code;}
  }
  private void rememberTransfer(String id){
    activeTransferId=id;
    prefs.edit().putString("active_transfer_id",id).putString("last_transfer_id",id)
      .remove("active_transfer_attempt_v1").putBoolean("transfer_submission_uncertain",false).commit();
  }
  private void releaseTransferMonitor(){releaseTransferMonitor(null);}
  private void releaseTransferMonitor(String settledId){
    String id=activeTransferId;
    activeTransferId=null;observedActiveTransferId=null;transferPollGeneration++;transferWindow=null;
    if(id==null||!id.equals(prefs.getString("active_transfer_id","")))return;
    // A final, validated receipt can settle a lost submission acknowledgement.
    // Clear both markers together, never another operation's uncertainty.
    if(TransferCapacityPolicy.settlesSubmission(id,prefs.getString("last_transfer_id",""),settledId))
      prefs.edit().remove("active_transfer_id").remove("active_transfer_attempt_v1").putBoolean("transfer_submission_uncertain",false).commit();
    else prefs.edit().remove("active_transfer_id").remove("active_transfer_attempt_v1").commit();
  }
  private void beginTransferPolling(String id,boolean readOnly){beginTransferPolling(id,readOnly,null);}
  private void beginTransferPolling(String id,boolean readOnly,byte[] evidence){
    int generation=++transferPollGeneration;
    transferWindow=new TransferCapacityPolicy.PollWindow(id,readOnly,evidence);
    pollWifiTransfer(id,transferWindow.spentAttempts(),generation);
  }
  private boolean retainedReadEnabled(){
    return prefs!=null&&getSharedPreferences("agent",MODE_PRIVATE)
      .getBoolean(AgentService.PREF_REMOTE_ENABLED,false)&&
      !prefs.getString("url","").isEmpty()&&!prefs.getString("token","").isEmpty();
  }
  private boolean retainedReadAllowed(String id){
    return retainedReadEnabled()&&phoneReceivePinCurrent(id)&&id.equals(prefs.getString("active_transfer_id",""));
  }
  private void recheckPausedTransfer(){
    if(destroyed||transferSubmitting||transferWindow==null||!transferWindow.paused()||prefs==null||
       foregroundActivity()!=this)return;
    String id=activeTransferId;
    int attempts=transferWindow.claimPausedCheck(id,prefs.getString("active_transfer_id",""),retainedReadEnabled());
    if(attempts<0)return;
    // One foreground read at the saved budget, never a restart or automatic resume.
    transferStatus("Checking the original transfer receipt…");
    pollWifiTransfer(id,attempts,++transferPollGeneration);
  }
  // UI thread only: automatic observations cannot consume a terminal receipt
  // or keep rearming timers while this Activity is hidden.
  private boolean transferPollCurrent(String id,int attempts,int generation,TransferCapacityPolicy.PollWindow window){
    if(destroyed||generation!=transferPollGeneration||!id.equals(activeTransferId)||
       window==null||window!=transferWindow)return false;
    return !window.readOnly()||(retainedReadAllowed(id)&&!window.deferIfHidden(foregroundActivity()==this,attempts));
  }
  private void checkLastTransfer(){
    if(transferSubmitting){toast("Submission is still being checked");return;}
    if(!retainedReadEnabled()){toast("Paired access is required to read remote receipts");return;}
    String durable=prefs.getString("active_transfer_id","");
    String id=!durable.isEmpty()?durable:activeTransferId!=null?activeTransferId:prefs.getString("last_transfer_id","");
    if(!id.matches("[a-f0-9]{32}")){toast("No retained transfer receipt to check");return;}
    if(!phoneReceivePinCurrent(id)){toast("Reconnect the original Windows and phone pairing before checking this receipt");return;}
    if(transferWindow!=null&&id.equals(activeTransferId)&&!transferWindow.paused()){
      toast("The original transfer receipt is already being checked.");return;
    }
    // Preserve a possibly lost submission acknowledgement. A read cannot
    // authorize transfer replay, resume, cancel, or an installer prompt.
    if(!prefs.edit().putString("active_transfer_id",id).commit()){
      toast("The retained transfer identity could not be opened");return;
    }
    activeTransferId=id;transferStatus("Checking the original transfer receipt…");beginTransferPolling(id,true);
  }
  private void submitWifiTransfer(String pcPath,TransferPickerBinding binding){submitWifiTransfer(pcPath,binding,"");}
  private void submitWifiTransfer(String pcPath,TransferPickerBinding binding,String originalSearchPair){
    boolean verifiedSearch=!originalSearchPair.isEmpty();
    if(!pickerCanSelect(binding)||!transferReady())return;
    String id=java.util.UUID.randomUUID().toString().replace("-","");
    String phone=getSharedPreferences("agent",MODE_PRIVATE).getString("token","");
    String pair=phone.length()<32?"":WindowsFolderWorkspace.pairingTag(binding.url(),binding.token()+"\0"+phone),scopePin;
    try{scopePin=TransferReceiptHistory.forwardScopePin(id,phone,binding.token());}
    catch(Exception invalid){toast("Original transfer pairing unavailable");return;}
    if(pair.isEmpty()||verifiedSearch&&!pair.equals(originalSearchPair)||!pair.equals(phoneReceivePair(null))||
      !retainBeforeDispatch(id,"pc_to_phone",false,pair,TransferReceiptHistory.fileLabel(pcPath),verifiedSearch))return;
    String attempt=prefs.getString("active_transfer_attempt_v1","");
    transferSubmitting=true;
    transferStatus("Preparing authenticated transfer · "+id);
    io.execute(()->{
      try{
        if(!pair.equals(phoneReceivePair(null))||!forwardAttemptCurrent(id,attempt))throw new SecurityException("Original transfer pairing changed");
        JSONObject out=pcTransferRequest("/api/v1/phone/transfers","POST",
          new JSONObject().put("pc_path",pcPath).put("request_id",id).put("scope_pin",scopePin),binding);
        if(!id.equals(out.getString("id")))throw new IllegalStateException("Invalid transfer identity");
        runOnUiThread(()->{
          transferSubmitting=false;
          if(destroyed||!id.equals(activeTransferId)||!forwardAttemptCurrent(id,attempt))return;
          // Identity already committed before dispatch. A late ACK cannot
          // overwrite a successor receipt or another resume of the same ID.
          prefs.edit().putBoolean("transfer_submission_uncertain",false).commit();
          if(pickerPairingCurrent(binding)){transferStatus("Transfer accepted · awaiting first progress");beginTransferPolling(id,true);}
          else transferStatus("Pairing changed. Original transfer accepted; receipt retained.");
        });
      }catch(Exception e){runOnUiThread(()->{
        transferSubmitting=false;
        if(destroyed||!id.equals(activeTransferId)||!forwardAttemptCurrent(id,attempt))return;
        boolean refused=e instanceof TransferRequestFailure&&
          java.util.Arrays.asList(400,401,403,404,409,413,422,429).contains(((TransferRequestFailure)e).status);
        if(refused){
          prefs.edit().putBoolean("transfer_submission_uncertain",false).commit();
          releaseTransferMonitor();
          if(!destroyed)transferStatus("Transfer refused: "+e.getMessage());
        }else if(!destroyed&&id.equals(activeTransferId)){
          if(pickerPairingCurrent(binding)){
            transferStatus("Submission outcome unknown. No automatic resend. Checking the retained receipt.");
            beginTransferPolling(id,true);
          }else transferStatus("Pairing changed. Original transfer receipt retained; no resend.");
        }
      });}
    });
  }
  private void pollWifiTransfer(String id,int attempts,int generation){
    TransferCapacityPolicy.PollWindow window=transferWindow;
    if(!transferPollCurrent(id,attempts,generation,window))return;
    if(window.pauseIfIdle(attempts)){
      transferStatus("Status checks paused. Return to Control with paired access enabled to check the original receipt.");
      return;
    }
    boolean readOnly=window.readOnly();
    io.execute(()->{
      try{
        if(readOnly&&!retainedReadAllowed(id))return;
        if(readOnly&&foregroundActivity()!=this){
          // Pause may race an already queued worker. Recheck on the UI thread;
          // it can safely defer or observe that foreground has already returned.
          runOnUiThread(()->pollWifiTransfer(id,attempts,generation));
          return;
        }
        window.chargeRead();
        JSONObject job=pcTransferRequest("/api/v1/phone/transfers/"+id,"GET",null);
        TransferReceiptCodec.Batch batch="batch".equals(job.optString("kind"))?TransferReceiptCodec.batch(job):null;
        String batchSummary=batch==null?null:batch.summary();
        runOnUiThread(()->{
          if(!transferPollCurrent(id,attempts+1,generation,window))return;
          if(!id.equals(job.opt("id"))){
            observedActiveTransferId=null;transferWindow=null;
            transferStatus("Different transfer identity received. Polling stopped; no action repeated.");
            return;
          }
          String state=job.optString("state","unknown");
          Object workerActive=job.opt("worker_active");
          observedActiveTransferId=null;
          if(TransferCapacityPolicy.awaitingFinalReceipt(state,workerActive)){
            // Keep the original monitor until the worker has released the job.
            // A provisional result must not trigger the verified-update prompt.
            boolean running=Boolean.TRUE.equals(workerActive);
            transferStatus(running?"Waiting for the transfer worker to finish.":
              "Final status unconfirmed. Checking the original transfer receipt.");
            handler.postDelayed(()->pollWifiTransfer(id,attempts+1,generation),
              running?750L:Math.min(10000L,1500L+attempts*250L));
            return;
          }
          boolean retained=id.equals(prefs.getString("last_transfer_id",""));
          String expected=retained?prefs.getString("last_transfer_direction",""):"";
          TransferReceiptCodec.Single file=batchSummary==null?TransferReceiptCodec.single(job,id,expected):null;
          boolean inconsistent=batchSummary==null
            ?file==null||id.equals(prefs.getString("last_batch_id",""))
            :!expected.isEmpty()&&!expected.equals(job.opt("direction"));
          TransferCapacityPolicy.Observation observation=inconsistent?TransferCapacityPolicy.Observation.CONFLICT:
            window.observe(state,workerActive,file==null?job.opt("direction"):file.direction,
              batch==null?null:batch.members(),job.opt("bytes_sent"),job.opt("size"),file==null?null:file.digest,
              file!=null&&file.awaitingPublication&&retained&&retainedReadAllowed(id));
          if(observation==TransferCapacityPolicy.Observation.AWAITING_PUBLICATION){
            transferStatus("Android is finishing the file. Publication is not yet confirmed.");
            handler.postDelayed(()->pollWifiTransfer(id,attempts+1,generation),Math.min(10000L,1500L+attempts*250L));
            return;
          }
          if(observation==TransferCapacityPolicy.Observation.CONFLICT){
            transferStatus(!inconsistent?"Receipt conflicts with earlier progress. Checking the original transfer receipt.":
              "completed".equals(state)?"Completion receipt incomplete: file publication not verified.":
              "Transfer progress unconfirmed. Checking the original receipt.");
            handler.postDelayed(()->pollWifiTransfer(id,attempts+1,generation),Math.min(10000L,1500L+attempts*250L));
            return;
          }
          if(Boolean.TRUE.equals(workerActive)&&TransferCapacityPolicy.isActive(state))observedActiveTransferId=id;
          int next=window.nextAttempt(attempts,
            observation==TransferCapacityPolicy.Observation.ADVANCED&&retainedReadAllowed(id));
          if(batchSummary!=null){
            if(retained)prefs.edit().putString("last_batch_id",id).putBoolean("transfer_submission_uncertain",false).apply();
            if(!job.optBoolean("worker_active",false)){
              releaseTransferMonitor();
              transferStatus(batchSummary+" · "+state+". Review multi-file receipt for individual outcomes; no automatic replay.");
            }else{
              transferStatus(batchSummary+" · "+state);
              handler.postDelayed(()->pollWifiTransfer(id,next,generation),750);
            }
            return;
          }
          boolean reverse="phone_to_pc".equals(file.direction);
          if(retained)prefs.edit().putString("last_transfer_direction",file.direction).apply();
          long sent=file.sent,total=file.total;
          if(file.publication!=null){
            JSONObject receipt=file.publication;
            releaseTransferMonitor(id);
            if(reverse){
              transferStatus("Windows file verified · "+receipt.optString("name")+"\nSHA-256: "+receipt.optString("sha256"));
              return;
            }
            transferStatus("Verified transfer · "+receipt.optString("location")+"\nSHA-256: "+receipt.optString("sha256"));
            if(!readOnly){offerVerifiedControlUpdate(receipt);offerVerifiedTextTransfer(job,id);}
          }else if(state.equals("failed")||state.equals("cancelled")){
            releaseTransferMonitor(id);
            transferStatus("Transfer "+state+": "+job.optString("error",""));
          }else if(state.equals("outcome_unknown")){
            if(Boolean.TRUE.equals(job.opt("cancellation_requested"))){
              transferStatus("Cancellation not confirmed. Checking the original receipt.");
              handler.postDelayed(()->pollWifiTransfer(id,attempts+1,generation),Math.min(10000L,1500L+attempts*250L));
              return;
            }
            releaseTransferMonitor();
            if(!file.recoveryBound)transferStatus("Transfer outcome unknown. Check the original destination before retrying.");
            else transferStatus(reverse?"Receive unconfirmed. A resume check needs the original prepared file and Windows destination.":
              "Transfer unconfirmed. A resume check needs the original Windows file and retained Android identity.");
          }else{
            // A rounded 100.0% can still leave whole chunks on a large file.
            double percent=total==0?0:sent==total?100.0:Math.min(99.9,100.0*sent/total);
            transferStatus(state+" · "+sent+" / "+total+" bytes · "+
              String.format(Locale.US,"%.1f",percent)+"%"+
              (job.optString("transport","").isEmpty()?"":" · "+job.optString("transport")));
            handler.postDelayed(()->pollWifiTransfer(id,next,generation),750);
          }
        });
      }catch(Exception e){runOnUiThread(()->{
        if(!transferPollCurrent(id,attempts+1,generation,window))return;
        if(e instanceof TransferRequestFailure&&((TransferRequestFailure)e).status==404){
          releaseTransferMonitor();
          String retained=id.equals(prefs.getString("last_transfer_id",""))?id:"";
          transferStatus("Windows returned no receipt for this ID. "+
            TransferCapacityPolicy.unconfirmedReceipt(retained,prefs.getString("last_transfer_direction","")));
          return;
        }
        transferStatus("Transfer status temporarily unavailable. Original receipt retained.");
        handler.postDelayed(()->pollWifiTransfer(id,attempts+1,generation),Math.min(10000L,1500L+attempts*250L));
      });}
    });
  }
  /** Reuse the owner's existing private authenticated transfer and Android
   * package installer. Large GGUF releases exceed ordinary GitHub raw limits;
   * this is NOT a second transfer engine or silent installation.
   */
  private void offerVerifiedTextTransfer(JSONObject job,String id){
    TransferTextPin pin=TransferTextPin.reviewed(job,id);
    if(pin==null)return;
    AssistantSession session=AssistantSession.INSTANCE;AssistantConversation owner=session.conversation;
    if(session.busy())return;
    AssistantConversation.Review review=owner.review();
    new AlertDialog.Builder(this).setTitle("Verified text received")
      .setMessage("Retain "+pin.name()+" as an encrypted source in the current Chat project, "+owner.project+"? The original transferred file remains unchanged. Nothing is sent.")
      .setNegativeButton("Later",null).setPositiveButton("Review in Chat",(d,w)->{
        if(!session.importVerifiedTransfer(this,review,pin)){toast("Chat or transfer source changed. Select the file again.");return;}
        startActivity(new Intent(this,AssistantActivity.class).addFlags(Intent.FLAG_ACTIVITY_REORDER_TO_FRONT));
      }).show();
  }
  private void offerVerifiedControlUpdate(JSONObject receipt){
    String name=receipt.optString("name","");
    String sha=receipt.optString("sha256","");
    String raw=receipt.optString("android_uri","");
    long size=receipt.optLong("size",0);
    if(!receipt.optBoolean("verified",false)||
        !name.matches("Asterion-Control-v[0-9]+\\.[0-9]+\\.[0-9]+-release\\.apk")||
        !sha.matches("[a-fA-F0-9]{64}")||size<20000L||size>2147483647L||
        raw.length()>240)return;
    Uri uri;
    try{
      uri=Uri.parse(raw);
      if(!"content".equals(uri.getScheme())||
         !"media".equals(uri.getAuthority()))return;
    }catch(Exception ignored){return;}
    new AlertDialog.Builder(this)
      .setTitle("Verified Asterion Control APK received")
      .setMessage("The original private transfer verified this file's size and SHA-256. "+
         "Android will independently check its signing identity and ask you to approve "+
         "the in-place update. Existing pairing and application data are preserved."+
         "\n\nFile: "+name+"\nSize: "+(size/1024/1024)+" MiB"+
         "\nSHA-256: "+sha)
      .setPositiveButton("Open Android installer",(d,w)->
         UpdateManager.installReceived(this,uri,this::showUpdateFeedback))
      .setNegativeButton("Later",null).show();
  }

  private void confirmTransferCancellation(){
    String id=activeTransferId;
    if(id==null||!id.equals(observedActiveTransferId)||transferSubmitting||!phoneReceivePinCurrent(id)||!transferWritesAllowed())return;
    new AlertDialog.Builder(this).setTitle("Request cancellation?")
      .setMessage("Stop the transfer with receipt "+id+"? Check its final status before selecting another file.")
      .setNegativeButton("Keep transfer",null).setPositiveButton("Request cancellation",(d,w)->cancelWifiTransfer(id)).show();
  }
  private void cancelWifiTransfer(String id){
    if(destroyed||transferSubmitting||!id.equals(activeTransferId)||!id.equals(observedActiveTransferId)||
        !phoneReceivePinCurrent(id)||!transferWritesAllowed())return;
    if(id.equals(prefs.getString("transfer_cancel_claim_v1",""))){
      toast("Cancellation was already requested. Check the retained receipt.");return;
    }
    if(!prefs.edit().putString("transfer_cancel_claim_v1",id).commit()){
      toast("Could not retain the cancellation request. No request was sent.");return;
    }
    transferStatus("Requesting cancellation…");
    io.execute(()->{
      try{JSONObject receipt=pcTransferRequest("/api/v1/phone/transfers/"+id+"/cancel","POST",new JSONObject());
        runOnUiThread(()->{if(!destroyed&&id.equals(activeTransferId))transferStatus(Boolean.TRUE.equals(receipt.opt("ok"))?
          "Cancellation requested. Waiting for the final receipt.":"Cancellation unconfirmed. Check the retained receipt.");});
      }catch(Exception e){runOnUiThread(()->{if(!destroyed&&id.equals(activeTransferId))
        transferStatus("Cancellation unconfirmed. Check the retained receipt; nothing was resent.");});}
    });
  }

  private void showUpdateFeedback(String message){
    if(updateFeedback!=null)updateFeedback.setText(message);
    else toast(message);
  }

  /** Native private-network peer discovery; no ADB or remote-desktop dependency. */
  private void discoverComputer(){
    if(remoteConnection!=null)remoteConnection.setText("Searching for your Windows computer…");
    io.execute(()->{
      try(DatagramSocket socket=new DatagramSocket()){
        socket.setBroadcast(true);socket.setSoTimeout(2200);
        byte[] bytes="ASTERION_CONTROL_DISCOVER_V1".getBytes(StandardCharsets.UTF_8);
        socket.send(new DatagramPacket(bytes,bytes.length,InetAddress.getByName("255.255.255.255"),8912));
        byte[] replyBytes=new byte[512];DatagramPacket reply=new DatagramPacket(replyBytes,replyBytes.length);
        socket.receive(reply);
        JSONObject info=new JSONObject(new String(reply.getData(),0,reply.getLength(),StandardCharsets.UTF_8));
        if(!"asterion-control".equals(info.optString("service"))||info.optInt("version")!=1)throw new IllegalArgumentException("Unexpected service");
        InetAddress peer=reply.getAddress();
        if(!(peer.isSiteLocalAddress()||peer.isLoopbackAddress()||peer.getHostAddress().startsWith("100.")))throw new IllegalArgumentException("Not private LAN");
        String address="http://"+peer.getHostAddress()+":"+info.optInt("port",8911);
        runOnUiThread(()->showPairingPrompt(address,info.optString("name","Windows computer")));
      }catch(Exception e){
        if(discoverByPrivateTcp())return;
        runOnUiThread(()->{
        if(remoteConnection!=null)remoteConnection.setText("Computer discovery not available on this network");
        new AlertDialog.Builder(this).setTitle("Computer not found")
          .setMessage("Start the Windows agent on the same private network or VPN. Advanced pairing remains available if discovery is blocked.")
          .setPositiveButton("Advanced pairing",(d,w)->{
            advancedSetupVisible=true;if(advancedSetup!=null)advancedSetup.setVisibility(View.VISIBLE);
          }).setNegativeButton("Cancel",null).show();
      });}
    });
  }
  /** TCP fallback for Windows installations whose private firewall blocks UDP discovery.
      Tries the phone's current /24 subnet, limited by timeouts and a bounded pool. */
  private boolean discoverByPrivateTcp(){
    String local=ipAddress();
    String[] octets=local.split("\\.");
    if(octets.length!=4)return false;
    final String prefix=octets[0]+"."+octets[1]+"."+octets[2]+".";
    java.util.concurrent.ExecutorService scan=Executors.newFixedThreadPool(24);
    CompletionService<JSONObject> completions=new ExecutorCompletionService<>(scan);
    int count=0;
    for(int host=1;host<=254;host++){
      final String ip=prefix+host;
      if(ip.equals(local))continue;
      completions.submit(()->{
        HttpURLConnection connection=null;
        try{
          connection=(HttpURLConnection)new URL("http://"+ip+":8911/api/v1/discovery").openConnection();
          connection.setConnectTimeout(350);
          connection.setReadTimeout(350);
          if(connection.getResponseCode()!=200)return null;
          JSONObject response=new JSONObject(new String(connection.getInputStream().readNBytes(1024),StandardCharsets.UTF_8));
          if(!"asterion-control".equals(response.optString("service"))||response.optInt("version")!=1)return null;
          return new JSONObject().put("address","http://"+ip+":8911").put("name",response.optString("name","Windows computer"));
        }catch(Exception error){return null;}
        finally{if(connection!=null)connection.disconnect();}
      });
      count++;
    }
    boolean found=false;
    try{
      long deadline=System.nanoTime()+TimeUnit.SECONDS.toNanos(6);
      for(int i=0;i<count;i++){
        long remaining=deadline-System.nanoTime();
        if(remaining<=0)break;
        Future<JSONObject> result=completions.poll(remaining,TimeUnit.NANOSECONDS);
        if(result==null)break;
        JSONObject response=result.get();
        if(response!=null){
          String address=response.getString("address"),name=response.getString("name");
          runOnUiThread(()->showPairingPrompt(address,name));
          found=true;break;
        }
      }
    }catch(Exception ignored){}
    finally{scan.shutdownNow();}
    return found;
  }
  private void configurePairingCode(EditText code){
    code.setInputType(InputType.TYPE_CLASS_NUMBER|InputType.TYPE_NUMBER_VARIATION_PASSWORD);
    code.setFilters(new android.text.InputFilter[]{new android.text.InputFilter.LengthFilter(8)});
    code.setImportantForAutofill(View.IMPORTANT_FOR_AUTOFILL_NO);
  }
  private void showPairingPrompt(String address,String name){
    if(destroyed||isFinishing()||pairingInProgress)return;
    EditText code=input("",true,"8-digit code on your Windows computer");configurePairingCode(code);
    AlertDialog dialog=new AlertDialog.Builder(this).setTitle("Connect to "+name)
      .setMessage("Enter the one-time code shown by Asterion Control on Windows.")
      .setView(code).setNegativeButton("Cancel",null).setPositiveButton("Connect",null).create();
    dialog.show();
    dialog.getButton(AlertDialog.BUTTON_POSITIVE).setOnClickListener(v->{
      if(!code.getText().toString().matches("[0-9]{8}")){code.setError("Enter the eight-digit code");return;}
      if(completePairing(address,code.getText().toString(),failure->{
        if(!dialog.isShowing())return;
        if(failure==null){dialog.dismiss();return;}
        code.setEnabled(true);code.setError(failure);
        dialog.getButton(AlertDialog.BUTTON_POSITIVE).setText("Connect");
        dialog.getButton(AlertDialog.BUTTON_POSITIVE).setEnabled(true);
        dialog.getButton(AlertDialog.BUTTON_NEGATIVE).setEnabled(true);
        dialog.setCancelable(true);dialog.setCanceledOnTouchOutside(true);
      })){
        code.setEnabled(false);
        dialog.getButton(AlertDialog.BUTTON_POSITIVE).setText("Checking…");
        dialog.getButton(AlertDialog.BUTTON_POSITIVE).setEnabled(false);
        dialog.getButton(AlertDialog.BUTTON_NEGATIVE).setEnabled(false);
        dialog.setCancelable(false);
      }
    });
  }
  private void pairingFormFeedback(String text,boolean error){
    if(pairingFormState==null)return;
    pairingFormState.setVisibility(View.VISIBLE);
    pairingFormState.setText(text);pairingFormState.setTextColor(error?DesignSystem.WARNING:DesignSystem.MUTED);
  }
  private boolean completePairing(String address,String code,java.util.function.Consumer<String> result){
    if(pairingInProgress){toast("A pairing request is already in progress");return false;}
    if(!code.matches("[0-9]{8}")){
      pairingFormFeedback("Enter the eight-digit code.",true);
      if(serverToken!=null)serverToken.requestFocus();
      return false;
    }
    ConnectivityManager manager=getSystemService(ConnectivityManager.class);
    Network authorizedNetwork=manager==null?null:manager.getActiveNetwork();
    if(authorizedNetwork==null){
      pairingFormFeedback("Connect to your computer’s private network.",true);
      toast("Connect to your computer’s private network");return false;
    }
    if(!PAIRING_REQUEST_ACTIVE.compareAndSet(false,true)){
      pairingFormFeedback("Wait for the existing pairing request.",true);
      toast("A pairing request is already in progress");return false;
    }
    pairingInProgress=true;
    if(serverUrl!=null)serverUrl.setEnabled(false);
    if(serverToken!=null)serverToken.setEnabled(false);
    pairingFormFeedback("Checking the pairing code…",false);
    try{PAIRING_IO.execute(()->{
      HttpURLConnection conn=null;
      try{
        conn=(HttpURLConnection)authorizedNetwork.openConnection(new URL(address+"/api/v1/pair"),java.net.Proxy.NO_PROXY);
        conn.setInstanceFollowRedirects(false);
        conn.setRequestMethod("POST");conn.setDoOutput(true);conn.setConnectTimeout(4500);conn.setReadTimeout(6000);
        conn.setRequestProperty("Content-Type","application/json");
        byte[] body=new JSONObject().put("name",Build.MODEL).put("code",code).toString().getBytes(StandardCharsets.UTF_8);
        try(OutputStream out=conn.getOutputStream()){out.write(body);}
        int codeResponse=conn.getResponseCode();
        if(codeResponse!=200){
          String reason=codeResponse==401?"Incorrect or expired code":codeResponse==403?"The Windows agent rejected this network":codeResponse==429?"Too many attempts; request a new code":codeResponse==404?"The Windows agent needs updating":("Windows returned HTTP "+codeResponse);
          throw new IllegalStateException(reason);
        }
        JSONObject response=new JSONObject(new String(conn.getInputStream().readNBytes(16384),StandardCharsets.UTF_8));
        String token=response.getString("token");
        if(token.length()<32)throw new IllegalArgumentException("Invalid token");
        if(!prefs.edit().putString("url",address).putString("token",token).commit())
          throw new IllegalStateException("Could not save Windows authorization on this phone");
        runOnUiThread(()->{
          pairingInProgress=false;
          if(destroyed)return;
          if(serverUrl!=null){serverUrl.setEnabled(true);serverUrl.setText(address);}
          if(serverToken!=null){serverToken.setEnabled(true);serverToken.setText("");}
          if(pairingFormState!=null)pairingFormState.setVisibility(View.GONE);
          if(advancedSetupVisible)toggleAdvancedSetup();
          if(result!=null)result.accept(null);
          setPairingFeedback("Windows paired. Starting phone control and registering this device…");
          checkHost();toast("Windows paired; checking device registration");show(3);
          startAgent();
          handler.postDelayed(()->{if(AgentService.running)registerNewPhone(address,token,authorizedNetwork);else if(remoteConnection!=null)remoteConnection.setText("Windows paired; turn on phone access to register this device");},1400);
        });
      }catch(Exception e){
        String message=e instanceof java.net.SocketTimeoutException?"Windows connection timed out":e instanceof java.net.ConnectException?"Cannot reach Windows on this network":e.getMessage()==null?e.getClass().getSimpleName():e.getMessage();
        runOnUiThread(()->{
          pairingInProgress=false;
          if(destroyed)return;
          if(serverUrl!=null)serverUrl.setEnabled(true);
          if(serverToken!=null)serverToken.setEnabled(true);
          pairingFormFeedback(message,true);
          setPairingFeedback("Pairing failed: "+message);
          if(result!=null)result.accept(message);
        });
      }
      finally{
        try{if(conn!=null)conn.disconnect();}finally{PAIRING_REQUEST_ACTIVE.set(false);}
      }
    });}catch(java.util.concurrent.RejectedExecutionException stopped){
      PAIRING_REQUEST_ACTIVE.set(false);pairingInProgress=false;
      if(serverUrl!=null)serverUrl.setEnabled(true);
      if(serverToken!=null)serverToken.setEnabled(true);
      pairingFormFeedback("Pairing is unavailable. Reopen Connections to try again.",true);
      return false;
    }
    return true;
  }
  private void setPairingFeedback(String message){
    if(pairingFeedback!=null)pairingFeedback.setText(message);
    if(remoteConnection!=null)remoteConnection.setText(message);
  }
  private void toggleAdvancedSetup(){
    advancedSetupVisible=!advancedSetupVisible;
    if(advancedSetup!=null) advancedSetup.setVisibility(advancedSetupVisible?View.VISIBLE:View.GONE);
  }
  private void enablePhoneControl(){
    startAgent();
    if(ControlAccessibilityService.active==null){
      toast("Enable Asterion Control under Installed accessibility apps");
      try{startActivity(new Intent(Settings.ACTION_ACCESSIBILITY_SETTINGS));}
      catch(Exception e){toast("Accessibility settings unavailable");}
    }else{
      toast("Phone remote control enabled");
    }
    handler.postDelayed(this::updateHealth,550);
    if(!prefs.getString("url","").isEmpty() && !prefs.getString("token","").isEmpty())
      handler.postDelayed(()->{if(AgentService.running)registerPhone();},1100);
  }
  private void labeledInput(LinearLayout parent,String label,String hint,boolean secret,int mode){wide(parent,eyebrow(label));gap(parent,7);}
  private EditText input(String value,boolean secret,String hint){EditText field=new EditText(this);field.setSingleLine(true);field.setText(value);field.setHint(hint);field.setTextColor(DesignSystem.TEXT);field.setHintTextColor(DesignSystem.MUTED);field.setTextSize(13);field.setPadding(dp(15),dp(14),dp(13),dp(14));
    field.setBackground(DesignSystem.shape(this,0xFF0D1527,DesignSystem.EDGE,13));
    if(secret)field.setInputType(InputType.TYPE_CLASS_TEXT|InputType.TYPE_TEXT_VARIATION_PASSWORD);return field;}
  private void show(int page){currentTab=page;for(int i=0;i<pages.length;i++){
      pages[i].setVisibility(i==page?View.VISIBLE:View.GONE);boolean selected=i==page;
      tabButtons[i].setSelected(selected);
      tabLabels[i].setTextColor(selected?DesignSystem.TEXT:DesignSystem.MUTED);tabIcons[i].tint(selected?DesignSystem.PURPLE:DesignSystem.MUTED);
      if(selected)tabButtons[i].setBackground(DesignSystem.shape(this,0xFF292743,0,15));else tabButtons[i].setBackgroundColor(Color.TRANSPARENT);
    }
    updateEmbeddedScreenVisibility();
    if(page==1){connectRemote(false);if(!hostRefreshing)checkHost();}if(page==0||page==2||page==3||page==4)updateHealth();
  }
  private void save(){prefs.edit().putString("url",serverUrl.getText().toString().trim())
    .putString("phoneip",localAddress.getText().toString().trim()).apply();updateHealth();}
  private boolean legacyDesktopProtectionBlocked(){
    return legacyDesktopRequested&&"desktop".equals(pendingRemoteSection)&&
      (ControlTorRouteService.ownerProtectionRequested(this)||ControlTorRouteService.status().tunnel());
  }
  private boolean retireProtectedLegacyDesktop(){
    if(!legacyDesktopProtectionBlocked())return false;
    legacyDesktopRequested=false;
    remoteUnavailable("Windows desktop","Protection is requested. Open PC for the native paired display over the secure connection.");
    return true;
  }
  private boolean remoteBindingCurrent(){
    return !legacyDesktopProtectionBlocked()&&!remoteLoadedOrigin.isEmpty()&&!remoteLoadedToken.isEmpty()&&
      remoteLoadedOrigin.equals(prefs.getString("url","").replaceAll("/+$",""))&&
      remoteLoadedToken.equals(prefs.getString("token",""))&&ControlPrivateVpn.pairedLanStillValid(this)&&!useReverseWindowsRoute();
  }
  private void remoteUnavailable(String heading,String detail){
    remotePageGeneration++;
    webStarted=false;remoteReady=false;lastRemoteStatusObservation=0;remoteLoadedOrigin="";remoteLoadedToken="";
    if(web!=null){web.stopLoading();web.loadUrl("about:blank");web.setVisibility(View.INVISIBLE);}
    if(remoteHeading!=null)remoteHeading.setText(heading);
    if(remotePlaceholder!=null)remotePlaceholder.setText(detail+("desktop".equals(pendingRemoteSection)&&!authenticatedNativeRoute().isEmpty()?"\n\nRetry remote view to open the existing secure native PC display.":""));
    if(emptyRemote!=null)emptyRemote.setVisibility(View.VISIBLE);
    if(screenConnection!=null)screenConnection.setText(heading);
  }
  void suspendChangedPairedLan(){
    if(retireProtectedLegacyDesktop())return;
    if(useReverseWindowsRoute()){
      if(webStarted||remoteReady)remoteUnavailable("Secure native connection","Open PC for the native Windows display.");
      return;
    }
    if(ControlPrivateVpn.pairedLanStillValid(this)){
      if(webStarted&&!remoteBindingCurrent())
        remoteUnavailable("Pairing changed","Reload the dashboard for the current authorized Windows computer.");
      return;
    }
    if(webStarted||remoteReady||emptyRemote!=null&&emptyRemote.getVisibility()!=View.VISIBLE)
      remoteUnavailable("Private connection changed","Restore the original paired LAN or verified VPN route before using the Windows dashboard.");
    if(remoteConnection!=null)remoteConnection.setText("Original paired LAN changed · reconnect VPN before using Windows LAN");
  }
  private void connectRemote(boolean force){
    if(retireProtectedLegacyDesktop())return;
    String url=prefs.getString("url","").replaceAll("/+$",""),token=prefs.getString("token","");
    if("desktop".equals(pendingRemoteSection)&&!legacyDesktopRequested){
      // Do not create a second embedded desktop stream when Screen returns
      // from native PC. Phone and other explicit compatibility tabs use the
      // ordinary paired dashboard as before.
      boolean paired=token.length()>=32&&getSharedPreferences("agent",MODE_PRIVATE).getString("token","").length()>=32;
      String heading=paired?"Windows desktop":"Connect to your PC";
      if(webStarted||remoteReady||force||emptyRemote!=null&&emptyRemote.getVisibility()!=View.VISIBLE||
          remoteHeading!=null&&!heading.contentEquals(remoteHeading.getText()))
        remoteUnavailable(heading,paired?"Open PC for the native remote display over verified private LAN or pinned secure connection.":
          "Pair Windows and authorize phone remote access before opening PC.");
      return;
    }
    if(useReverseWindowsRoute()&&!url.isEmpty()&&!token.isEmpty()){
      remoteLastAttempt=android.os.SystemClock.elapsedRealtime();
      remoteUnavailable("Secure remote connection","Open PC for the native live Windows display. Other dashboard workspaces still require the private LAN.");return;
    }
    if(!ControlPrivateVpn.pairedLanStillValid(this)){
      remoteUnavailable("Private connection changed","Restore the original paired LAN or verified VPN route before using the Windows dashboard.");return;
    }
    if(!url.matches("(?i)^https?://[^\\s/]+(?:/.*)?$")||token.isEmpty()){
      remoteUnavailable("Connect to your PC","Pair the Windows agent in Connections to open the remote workspace.");return;
    }
    if(!force&&webStarted&&remoteBindingCurrent())return;
    remoteLastAttempt=android.os.SystemClock.elapsedRealtime();
    remotePageGeneration++;
    remoteReady=false;webStarted=true;remoteLoadedOrigin=url;remoteLoadedToken=token;
    web.stopLoading();web.setVisibility(View.INVISIBLE);
    if(remoteHeading!=null)remoteHeading.setText("Opening paired dashboard");
    if(remotePlaceholder!=null)remotePlaceholder.setText("Waiting for the Windows workspace to load.");
    if(screenConnection!=null)screenConnection.setText("Connecting to paired Windows worker…");
    if(emptyRemote!=null)emptyRemote.setVisibility(View.VISIBLE);
    final long generation=remotePageGeneration;
    web.loadUrl(url+"/?embedded=1");
    handler.postDelayed(()->{
      if(!destroyed&&generation==remotePageGeneration&&webStarted&&!remoteReady)
        remoteUnavailable("Dashboard timed out","The Windows dashboard did not respond. Retry the remote view or check the connection.");
    },12000);
  }
  private void updateEmbeddedScreenVisibility(){
    if(web==null||!remoteReady||!sameOrigin(web.getUrl(),remoteLoadedOrigin))return;
    boolean active=remoteHostResumed&&currentTab==1&&remoteBindingCurrent();
    final long generation=remotePageGeneration;
    final String origin=remoteLoadedOrigin,token=remoteLoadedToken;
    web.evaluateJavascript("(function(){return typeof setEmbeddedScreenVisible==='function'&&setEmbeddedScreenVisible("+
      active+");})()",value->{
        if(active||"true".equals(value)||destroyed||!remoteReady||generation!=remotePageGeneration||
           !origin.equals(remoteLoadedOrigin)||!token.equals(remoteLoadedToken))return;
        // An older paired Windows bundle cannot pause its viewer reliably.
        // Retire that page instead of leaving a hidden screen stream running.
        remoteUnavailable("Screen paused","Return to Screen to reopen the paired view.");
        if(remoteHostResumed&&currentTab==1)connectRemote(false);
    });
  }
  private void observeRemoteScreenStatus(){
    if(currentTab!=1||!remoteReady||!remoteBindingCurrent()||web==null||web.getVisibility()!=View.VISIBLE)return;
    long observation=android.os.SystemClock.elapsedRealtime();
    if(observation-lastRemoteStatusObservation<1000)return;
    lastRemoteStatusObservation=observation;
    final String origin=remoteLoadedOrigin,token=remoteLoadedToken,section=pendingRemoteSection;
    web.evaluateJavascript("(function(){try{if(typeof state==='undefined'||!state.token)return 'Connecting to worker';"+
      "if(state.page==='diagnostics')return 'Incident workspace';"+
      "if(state.page==='workflows')return document.body.classList.contains('paired')?'Paired Windows workspace':'Connecting to paired Windows workspace';"+
      "if(typeof freshFrame!=='function')return 'Dashboard loaded · display evidence unavailable';"+
      "const phone=state.page==='android',image=document.getElementById(phone?'android-image':'desktop-image');"+
      "if(image&&freshFrame(image))return (phone?'Phone':'Windows')+' · fresh screen '+image.naturalWidth+' × '+image.naturalHeight;"+
      "if(phone&&state.phoneInfo&&state.phoneInfo.capture===false)return 'Phone · screen sharing not active';"+
      "return (phone?'Phone':'Windows')+' · waiting for fresh screen pixels';}catch(e){return 'Display evidence unavailable';}})()",value->{
        if(destroyed||currentTab!=1||!remoteReady||!remoteBindingCurrent()||!origin.equals(remoteLoadedOrigin)||!token.equals(remoteLoadedToken)||!section.equals(pendingRemoteSection)||observation!=lastRemoteStatusObservation)return;
        try{
          Object decoded=new org.json.JSONTokener(value).nextValue();
          if(decoded instanceof String&&((String)decoded).length()<=160&&screenConnection!=null)screenConnection.setText((String)decoded);
        }catch(Exception ignored){}
      });
  }
  private void updateHealth(){try{
    Intent b=registerReceiver(null,new IntentFilter(Intent.ACTION_BATTERY_CHANGED));int level=b==null?-1:b.getIntExtra(BatteryManager.EXTRA_LEVEL,-1);
    int scale=b==null?-1:b.getIntExtra(BatteryManager.EXTRA_SCALE,-1);double percent=level>=0&&scale>0?100.0*level/scale:-1;
    int rawTemp=b==null?-1:b.getIntExtra(BatteryManager.EXTRA_TEMPERATURE,-1);
    boolean plugged=b!=null&&b.getIntExtra(BatteryManager.EXTRA_PLUGGED,0)!=0;
    ActivityManager.MemoryInfo m=new ActivityManager.MemoryInfo();((ActivityManager)getSystemService(ACTIVITY_SERVICE)).getMemoryInfo(m);
    StatFs fs=new StatFs(Environment.getDataDirectory().getAbsolutePath());
    PowerManager power=(PowerManager)getSystemService(POWER_SERVICE);int thermal=power.getCurrentThermalStatus();String thermalText=thermalName(thermal);
    int tint=thermal>=PowerManager.THERMAL_STATUS_SEVERE?DesignSystem.BAD:thermal>=PowerManager.THERMAL_STATUS_MODERATE?DesignSystem.WARNING:DesignSystem.TEAL;
    if(homeAgent!=null)homeAgent.setText(AgentService.running?
       (AgentService.listenerReady?"Phone listener active · Windows link checked separately":"Phone agent starting · listener unverified"):
       "Phone agent stopped");
    if(healthBattery!=null)healthBattery.setText(percent<0?"—":Math.round(percent)+"%");
    if(healthTemp!=null)healthTemp.setText(rawTemp<0?"—":String.format(Locale.US,"%.1f°",rawTemp/10.0));
    if(healthMemory!=null)healthMemory.setText(String.format(Locale.US,"%.1f GB",m.availMem/1e9));
    if(healthThermal!=null){healthThermal.setText(thermalText);healthThermal.setTextColor(tint);}
    if(healthActionStatus!=null){
      JSONObject p=PerformanceManager.status(this);
      int every=p.optInt("capture_interval_ms",90);
      String configured=p.optString("requested_mode","automatic");
      String effective=p.optString("effective_mode",configured);
      String details=configured.equals(effective)?configured:configured+" · Temporary "+effective;
      details+=" · "+p.optString("reason","normal")+"\nCapture budget: "+every+" ms/frame";
      if(p.optBoolean("measurement_available")&&!p.isNull("measured_fps")){
        details+=String.format(Locale.US," · %.1f measured FPS",p.getDouble("measured_fps"));
        if(!p.isNull("capture_encode_duty_percent"))
          details+=String.format(Locale.US,"\nCapture encoding occupied %.1f%% of the observed window",
            p.getDouble("capture_encode_duty_percent"));
      }else details+=" · Waiting for a measured capture interval";
      healthActionStatus.setText(details);
    }
    if(healthStorage!=null)healthStorage.setText(String.format(Locale.US,"%.1f GB free of %.0f GB",fs.getAvailableBytes()/1e9,fs.getTotalBytes()/1e9));
    if(healthWifi!=null)healthWifi.setText(networkName());
    if(batteryMeter!=null)batteryMeter.setProgress(percent<0?0:(float)(percent/100));
    if(memoryMeter!=null)memoryMeter.setProgress((float)(1.0-(double)m.availMem/(double)m.totalMem));
    if(storageMeter!=null)storageMeter.setProgress((float)(1.0-(double)fs.getAvailableBytes()/(double)fs.getTotalBytes()));
    // Touch authorization and the phone transport are independent. Stopping
    // the agent does not revoke Accessibility, so always expose the local
    // start action when the listener needs recovery, regardless of permission.
    if(phoneAccessAction!=null)phoneAccessAction.setVisibility(
      (!AgentService.running||!AgentService.listenerReady||ControlAccessibilityService.active==null)
        ?View.VISIBLE:View.GONE);
    if(phoneCaptureAction!=null)phoneCaptureAction.setVisibility(
      CaptureService.active?View.GONE:View.VISIBLE);
    if(phoneStopAction!=null)phoneStopAction.setVisibility(
      (AgentService.running||CaptureService.active)?View.VISIBLE:View.GONE);
    if(voiceStartAction!=null)voiceStartAction.setVisibility(
      !VoiceDialogueService.wakeRequested(this)?View.VISIBLE:View.GONE);
    if(voiceStopAction!=null)voiceStopAction.setVisibility(
      VoiceDialogueService.active==null&&!VoiceDialogueService.wakeRequested(this)?View.GONE:View.VISIBLE);
    if(agentConnection!=null){agentConnection.setText(AgentService.running?(AgentService.listenerReady?"Listener active":"Starting / unavailable"):"Stopped");agentConnection.setTextColor(AgentService.running?DesignSystem.TEAL:DesignSystem.MUTED);}
    // All status surfaces observe the same authorized monotonic frame,
    // not a wall-clock timestamp that can move during clock corrections.
    CaptureService.Frame observedFrame=CaptureService.currentFrame(5000L);
    boolean captureFresh=observedFrame!=null;
    if(captureConnection!=null){
       captureConnection.setText(!CaptureService.active?"Off":captureFresh?"Fresh frames on phone":"Capture active · frames stale");
       captureConnection.setTextColor(captureFresh?DesignSystem.TEAL:DesignSystem.MUTED);}
    if(accessConnection!=null){accessConnection.setText(ControlAccessibilityService.active!=null?"Authorized":"Not enabled");accessConnection.setTextColor(ControlAccessibilityService.active!=null?DesignSystem.TEAL:DesignSystem.MUTED);}
    if(phoneAddress!=null){
      boolean requested=getSharedPreferences("agent",MODE_PRIVATE)
        .getBoolean(AgentService.PREF_REMOTE_ENABLED,false);
      phoneAddress.setText(AgentService.running?
        (AgentService.listenerReady?"Phone listener active · Windows reachability checked separately":
         "Phone service starting · listener unverified"):
        requested?"Phone access requested but agent stopped":"Remote phone access disabled");
    }
    if(privacyStatus!=null)privacyStatus.setText(
      AgentService.running?"Phone agent running · "+(ControlAccessibilityService.active!=null?
          "input authorized":"touch permission needed")+" · "+(CaptureService.active?
          (captureFresh?"fresh local capture (remote delivery unverified)":"capture active · no fresh frame"):"screen capture off"):
       "Phone agent stopped · "+(CaptureService.active?"local capture still running":"capture off")+
       " · input permission "+(ControlAccessibilityService.active!=null?"granted":"not granted"));
    if(headerStatus!=null)headerStatus.setText(
       captureFresh?"LOCAL CAPTURE LIVE":AgentService.running?"PHONE SERVICE ON":"ON DEVICE");
    updateConnectionIssue();
    if(securitySummary!=null)securitySummary.setText("Current: "+ControlSecurityPolicy.level(this));
    if(vpnSummary!=null)vpnSummary.setText(activeVpnRoute()?"Android VPN route active · verify public exit":"No active Android VPN route");
    observeRemoteScreenStatus();
    long observedNow=android.os.SystemClock.elapsedRealtime();
    if(!hostRefreshing&&observedNow-lastHostRefresh>12000){checkHost();}
    if(currentTab==1&&!webStarted&&!prefs.getString("token","").isEmpty()&&ControlPrivateVpn.pairedLanStillValid(this)&&observedNow-remoteLastAttempt>15000)connectRemote(false);
  }catch(Exception ignored){} }
  private void applyPerformanceAction(String mode){
    try{
      JSONObject result="boost".equals(mode)?
        PerformanceManager.prioritizeForegroundNow(this):
        PerformanceManager.setMode(this,mode);
      if(result.optBoolean("ok")){
        updateHealth();
        toast("Control workload: "+result.optString("reason","updated"));
      }else toast("Control performance action did not complete");
    }catch(Exception e){toast("Performance action rejected: "+e.getClass().getSimpleName());}
  }
  private record WindowsWorkBinding(String url,String token,long generation){}
  private WindowsWorkBinding captureWindowsWork(){
    if(!retainedReadEnabled()||!ControlSecurityPolicy.canRemote(this,"GET","/health")){
      toast("Enable authorized paired Windows status access first");return null;
    }
    String url=prefs.getString("url",""),token=prefs.getString("token","");
    if(url.isBlank()||token.isBlank())return null;
    return new WindowsWorkBinding(url,token,hostPairingGeneration);
  }
  private boolean windowsWorkCurrent(WindowsWorkBinding binding){
    return binding!=null&&!destroyed&&binding.generation()==hostPairingGeneration&&
        binding.url().equals(prefs.getString("url",""))&&binding.token().equals(prefs.getString("token",""))&&
        retainedReadEnabled()&&ControlSecurityPolicy.canRemote(this,"GET","/health");
  }
  private boolean windowsWorkOutput(WindowsWorkBinding binding){
    return windowsWorkCurrent(binding)&&ControlSecurityPolicy.canRemote(this,"GET","/ui");
  }
  private boolean windowsWorkStop(WindowsWorkBinding binding){
    return windowsWorkCurrent(binding)&&ControlSecurityPolicy.canRemote(this,"POST","/performance/optimize");
  }
  // The installed worker already owns the actual scanner. A dedicated
  // read-only request queue avoids blocking ordinary file transfers or health
  // reads during an optional local antivirus scan.
  private static final ExecutorService WINDOWS_FILE_SAFETY_IO=Executors.newSingleThreadExecutor(job->{
    Thread thread=new Thread(job,"control-windows-file-safety");thread.setDaemon(true);return thread;
  });
  private WindowsFileSafetyWorkspace windowsFileSafety;
  private WindowsWorkBinding windowsSafetyBinding;
  private String windowsSafetyPair(WindowsWorkBinding binding){
    String phone=getSharedPreferences("agent",MODE_PRIVATE).getString("token","");
    if(binding==null||phone.length()<32||binding.token().length()<32)return "";
    return WindowsFolderWorkspace.pairingTag(binding.url(),binding.token()+"\0"+phone);
  }
  private boolean windowsSafetyCurrent(WindowsWorkBinding binding){
    return windowsWorkOutput(binding)&&(useReverseWindowsRoute()? !authenticatedNativeRoute().isEmpty():ControlPrivateVpn.pairedLanStillValid(this));
  }
  private boolean windowsSafetyPairCurrent(WindowsWorkBinding binding,String pin){
    return !pin.isEmpty()&&pin.equals(windowsSafetyPair(binding))&&windowsSafetyCurrent(binding);
  }
  private void showWindowsFileSafety(){
    WindowsWorkBinding binding=captureWindowsWork();
    if(binding==null)return;
    if(!windowsWorkOutput(binding)){toast("The current security policy does not permit inspecting Windows file content");return;}
    if(!windowsSafetyCurrent(binding)){toast("Connect the original paired Windows worker first");return;}
    String pin=windowsSafetyPair(binding);
    if(windowsFileSafety==null||!binding.equals(windowsSafetyBinding)||!pin.equals(windowsFileSafety.pairingPin())){
      windowsSafetyBinding=binding;
      windowsFileSafety=new WindowsFileSafetyWorkspace(this,io,WINDOWS_FILE_SAFETY_IO,()->windowsSafetyCurrent(binding),
        query->pcFileSafetyRequest(binding,false,query),(path,profile)->pcFileSafetyRequest(binding,true,new JSONObject().put("path",path).put("profile",profile)),
        getSharedPreferences("windows_file_safety",MODE_PRIVATE),pin,()->windowsSafetyPairCurrent(binding,pin),
        this::useReverseWindowsRoute,(method,path,body)->pcDurableFileSafetyRequest(binding,pin,method,path,body));
    }
    windowsFileSafety.open();
  }
  static boolean validDurableFileSafetyRequest(String method,String path,JSONObject body){
    if(path==null)return false;
    if("GET".equals(method))return body==null&&path.matches("/api/v1/phone/file-safety/scans/[a-f0-9]{32}");
    if(!"POST".equals(method)||body==null)return false;
    if("/api/v1/phone/file-safety/scans".equals(path))
      return body.length()==3&&body.opt("request_id") instanceof String id&&id.matches("[a-f0-9]{32}")&&
        body.opt("path") instanceof String source&&WindowsFileSafetyWorkspace.validPath(source)&&
        body.opt("profile") instanceof String profile&&WindowsFileSafetyWorkspace.validProfile(profile);
    return path.matches("/api/v1/phone/file-safety/scans/[a-f0-9]{32}/cancel")&&body.length()==1&&
      body.opt("request_fingerprint") instanceof String fingerprint&&fingerprint.matches("[a-f0-9]{64}");
  }
  private JSONObject pcDurableFileSafetyRequest(WindowsWorkBinding binding,String pin,String method,String path,JSONObject body)throws Exception{
    if(!validDurableFileSafetyRequest(method,path,body))throw new SecurityException("Unsupported durable security scan operation");
    return pcBoundWindowsRequest(binding,method,path,body,()->windowsSafetyPairCurrent(binding,pin));
  }
  static boolean validFileSafetyRequest(boolean scan,JSONObject body){
    if(body==null)return false;
    Object path=body.opt("path");
    if(scan)return body.length()==2&&path instanceof String name&&WindowsFileSafetyWorkspace.validPath(name)&&
      body.opt("profile") instanceof String profile&&WindowsFileSafetyWorkspace.validProfile(profile);
    return body.length()==(body.has("after")?3:2)&&body.has("path")&&"files".equals(body.opt("mode"))&&
      (path==JSONObject.NULL||path instanceof String name&&WindowsFileSafetyWorkspace.validPath(name))&&
      (!body.has("after")||body.optJSONObject("after")!=null);
  }
  private JSONObject pcFileSafetyRequest(WindowsWorkBinding binding,boolean scan,JSONObject body)throws Exception{
    if(!windowsSafetyCurrent(binding)||!validFileSafetyRequest(scan,body))
      throw new SecurityException("Original file scan scope unavailable");
    String route=scan?"/api/v1/v2/security/scan":"/api/v1/phone/file-picker";
    if(!scan)return pcBoundWindowsRequest(binding,"POST",route,body,()->windowsSafetyCurrent(binding));
    if(useReverseWindowsRoute()||!ControlPrivateVpn.pairedLanStillValid(this))
      throw new SecurityException("Synchronous scan requires verified LAN");
    HttpURLConnection connection=ControlPrivateVpn.openPairedPc(this,new URL(binding.url().replaceAll("/+$","")+route));
    try{
      connection.setRequestMethod("POST");connection.setConnectTimeout(4000);connection.setReadTimeout(120000);
      connection.setInstanceFollowRedirects(false);connection.setRequestProperty("Authorization","Bearer "+binding.token());
      connection.setRequestProperty("Content-Type","application/json");connection.setDoOutput(true);
      byte[] payload=body.toString().getBytes(StandardCharsets.UTF_8);connection.setFixedLengthStreamingMode(payload.length);
      if(!windowsSafetyCurrent(binding)||useReverseWindowsRoute())throw new SecurityException("Original file scan scope changed before dispatch");
      try(OutputStream out=connection.getOutputStream()){out.write(payload);}
      int status=connection.getResponseCode();
      if(status<200||status>=300)throw new IllegalStateException("File safety request refused");
      JSONObject receipt=TransferReceiptCodec.read(connection.getInputStream());
      if(!windowsSafetyCurrent(binding)||useReverseWindowsRoute())throw new SecurityException("Original scan scope changed before receipt");
      return receipt;
    }finally{connection.disconnect();}
  }
  private boolean windowsSemanticRead(WindowsWorkBinding binding){return windowsWorkOutput(binding);}
  private boolean windowsSemanticAct(WindowsWorkBinding binding){
    return windowsSemanticRead(binding)&&ControlSecurityPolicy.canRemote(this,"POST","/input");
  }
  private void showWindowsSemanticUi(){
    WindowsWorkBinding binding=captureWindowsWork();
    if(binding==null)return;
    if(!windowsSemanticRead(binding)){toast("The current security policy does not permit reading Windows UI content");return;}
    WindowsSemanticUi.show(this,io,()->windowsSemanticRead(binding),()->windowsSemanticAct(binding),
      (method,path,body)->pcWindowsSemanticRequest(binding,method,path,body));
  }
  private void showWindowsDesktopTasks(){
    WindowsWorkBinding binding=captureWindowsWork();
    if(binding==null)return;
    if(!windowsSemanticRead(binding)){toast("The current security policy does not permit reading Windows tasks");return;}
    WindowsTransientObservation.Scope scope=new WindowsTransientObservation.Scope(this);
    java.util.function.BooleanSupplier read=()->scope.current()&&windowsSemanticRead(binding)&&foregroundActivity()==this;
    java.util.function.BooleanSupplier act=()->read.getAsBoolean()&&windowsSemanticAct(binding);
    WindowsDesktopWindows.show(this,io,read,act,scope,this::showWindowsInstalledApps,(method,path,body)->{
      if(!WindowsDesktopWindows.validRequest(method,path,body))throw new SecurityException("Unsupported Windows task operation");
      return pcBoundWindowsRequest(binding,method,path,body,path.endsWith("/action")?act:read);
    });
  }
  private void showWindowsInstalledApps(){
    WindowsWorkBinding binding=captureWindowsWork();
    if(binding==null)return;
    if(!windowsSemanticRead(binding)){toast("The current security policy does not permit reading Windows app registrations");return;}
    WindowsTransientObservation.Scope scope=new WindowsTransientObservation.Scope(this);
    java.util.function.BooleanSupplier read=()->scope.current()&&windowsSemanticRead(binding)&&foregroundActivity()==this;
    java.util.function.BooleanSupplier launch=()->read.getAsBoolean()&&ControlSecurityPolicy.canRemote(this,"POST","/apps/launch");
    WindowsInstalledApps.show(this,io,read,launch,scope,(method,path,body)->{
      if(!WindowsInstalledApps.validRequest(method,path,body))throw new SecurityException("Unsupported Windows app operation");
      return pcBoundWindowsRequest(binding,method,path,body,WindowsInstalledApps.ACTIVATE.equals(path)?launch:read);
    });
  }
  static boolean validSemanticUiRequest(String method,String path,JSONObject body){
    if(!"POST".equals(method)||body==null)return false;
    Object ticket=body.opt("ticket");
    boolean ticketPresent=ticket instanceof String pin&&pin.matches("[a-f0-9]{32}");
    if("/api/v1/phone/windows-ui/observe".equals(path)){
      if(body.length()!=(body.has("ticket")?1:0)+(body.has("after")?1:0))return false;
      Object after=body.opt("after");
      boolean ticketAbsent=ticket==null||ticket==JSONObject.NULL;
      boolean afterAbsent=after==null||after==JSONObject.NULL;
      return (ticketAbsent||ticketPresent)&&(afterAbsent||ticketPresent&&after instanceof String cursor&&cursor.matches("[a-f0-9]{32}"));
    }
    if(!"/api/v1/phone/windows-ui/action".equals(path)||!ticketPresent||!(body.opt("action") instanceof String action))return false;
    if(body.length()!=(body.has("value")?3:2))return false;
    Object value=body.opt("value");
    if("set_value".equals(action))return value instanceof String text&&text.codePointCount(0,text.length())<=131072&&
      text.codePoints().noneMatch(code->code>=0xd800&&code<=0xdfff);
    return java.util.Set.of("focus","invoke","toggle").contains(action)&&(value==null||value==JSONObject.NULL);
  }
  private JSONObject pcWindowsSemanticRequest(WindowsWorkBinding binding,String method,String path,JSONObject body)throws Exception{
    if(!validSemanticUiRequest(method,path,body))throw new SecurityException("Unsupported Windows semantic operation");
    boolean action="/api/v1/phone/windows-ui/action".equals(path);
    return pcBoundWindowsRequest(binding,method,path,body,()->action?windowsSemanticAct(binding):windowsSemanticRead(binding));
  }
  private WindowsSystemInventoryWorkspace windowsSystemInventory;
  private void closeWindowsSystemInventory(){
    WindowsSystemInventoryWorkspace old=windowsSystemInventory;windowsSystemInventory=null;
    if(old!=null)old.close();
  }
  private void showWindowsSystemInventory(){
    closeWindowsSystemInventory();
    WindowsWorkBinding binding=captureWindowsWork();
    if(binding==null)return;
    String pair=windowsSafetyPair(binding),phone=getSharedPreferences("agent",MODE_PRIVATE).getString("token","");
    WindowsTransientObservation.Scope scope=new WindowsTransientObservation.Scope(this);
    java.util.function.BooleanSupplier read=()->scope.current()&&windowsSafetyPairCurrent(binding,pair)&&foregroundActivity()==this;
    if(!read.getAsBoolean()){scope.close();toast("Connect the original authorized Windows worker first");return;}
    String scopePin;
    try{scopePin=windowsFileScopePin(binding.token(),phone);}catch(Exception unavailable){scope.close();return;}
    windowsSystemInventory=WindowsSystemInventoryWorkspace.show(this,io,scopePin,read,scope,(path,body)->{
      if(!WindowsSystemInventoryWorkspace.validRequest(path,body)||!scopePin.equals(body.opt("scope_pin")))
        throw new SecurityException("Unsupported Windows system observation");
      return pcVerifiedWindowsFileRequest(binding,phone,path,body,read);
    });
  }
  private void showWindowsManagedJobs(){
    WindowsWorkBinding binding=captureWindowsWork();
    if(binding==null)return;
    WindowsManagedJobs.show(this,io,()->windowsWorkCurrent(binding),()->windowsWorkOutput(binding),
      ()->windowsWorkStop(binding),(method,path,body)->pcManagedJobRequest(binding,method,path,body));
  }
  // The phone's existing capability meanings are reused, independently of
  // file transfer permission. Only these owner-facing managed-job routes exist.
  static String windowsWorkCapability(String method,String path,JSONObject body){
    if(method==null||path==null)return "";
    if("GET".equals(method)&&body==null){
      if(path.matches("/api/v1/phone/managed-jobs\\?scope=(active|history)(&before=[a-f0-9]{32})?")||
         path.matches("/api/v1/phone/managed-jobs/[a-f0-9]{32}")||"/api/v1/performance/jobs".equals(path))return "status";
      if(path.matches("/api/v1/phone/managed-jobs/[a-f0-9]{32}\\?output=1"))return "content";
    }
    if("POST".equals(method)&&body!=null&&body.length()==1){
      if(path.matches("/api/v1/phone/managed-jobs/[a-f0-9]{32}/stop")&&
          body.opt("request_fingerprint") instanceof String pin&&pin.matches("[a-f0-9]{64}"))return "normal_only";
      if("/api/v1/performance/jobs".equals(path)&&body.opt("mode") instanceof String mode&&
          ("favor_foreground".equals(mode)||"restore".equals(mode)))return "normal_only";
    }
    return "";
  }
  private boolean windowsWorkPermitted(WindowsWorkBinding binding,String capability){
    return switch(capability){
      case "status"->windowsWorkCurrent(binding);
      case "content"->windowsWorkOutput(binding);
      case "normal_only"->windowsWorkStop(binding);
      default->false;
    };
  }
  private JSONObject pcManagedJobRequest(WindowsWorkBinding binding,String method,String path,JSONObject body)throws Exception{
    String capability=windowsWorkCapability(method,path,body);
    return pcBoundWindowsRequest(binding,method,path,body,()->windowsWorkPermitted(binding,capability));
  }
  /** Used only by narrow route validators, with their own
   * independent current pairing and permission predicates. */
  private JSONObject pcBoundWindowsRequest(WindowsWorkBinding binding,String method,String path,JSONObject body,java.util.function.BooleanSupplier permitted)throws Exception{
    return pcBoundWindowsRequest(binding,method,path,body,useReverseWindowsRoute(),permitted);
  }
  private JSONObject pcBoundWindowsRequest(WindowsWorkBinding binding,String method,String path,JSONObject body,boolean reverse,
      java.util.function.BooleanSupplier permitted)throws Exception{
    if(!permitted.getAsBoolean())throw new SecurityException("Windows operation not authorized");
    JSONObject result;
    if(reverse){
      if(!WindowsReverseRpc.supportsWindowsOperation(method,path)||!permitted.getAsBoolean())
        throw new SecurityException("Original Windows operation scope changed");
      JSONObject receipt=WindowsReverseRpc.requestWindows(this,method,path,binding.token(),body);
      int code=receipt.getInt("status");
      if(code<200||code>=300)throw new IllegalStateException("Windows HTTP "+code);
      result=receipt.getJSONObject("body");
    }else{
      HttpURLConnection connection=ControlPrivateVpn.openPairedPc(this,new URL(binding.url().replaceAll("/+$","")+path));
      try{
        connection.setRequestMethod(method);connection.setConnectTimeout(4000);connection.setReadTimeout(9000);
        connection.setInstanceFollowRedirects(false);connection.setRequestProperty("Authorization","Bearer "+binding.token());
        if(!permitted.getAsBoolean())throw new SecurityException("Original Windows operation scope changed");
        if(body!=null){
          byte[] payload=body.toString().getBytes(StandardCharsets.UTF_8);
          connection.setDoOutput(true);connection.setRequestProperty("Content-Type","application/json");
          connection.setFixedLengthStreamingMode(payload.length);
          if(!permitted.getAsBoolean())throw new SecurityException("Original Windows operation scope changed");
          try(OutputStream out=connection.getOutputStream()){out.write(payload);}
        }
        int code=connection.getResponseCode();
        if(code<200||code>=300)throw new IllegalStateException("Windows HTTP "+code);
        result=TransferReceiptCodec.read(connection.getInputStream());
      }finally{connection.disconnect();}
    }
    if(!permitted.getAsBoolean())throw new SecurityException("Original Windows operation scope changed");
    return result;
  }
  private void managePcPerformance(String mode){
    if(!"favor_foreground".equals(mode)&&!"restore".equals(mode))return;
    WindowsWorkBinding binding=captureWindowsWork();
    if(binding==null)return;
    if(!windowsWorkStop(binding)){toast("The current security policy does not allow Windows priority changes");return;}
    TextView target=pcPerformanceActionStatus;
    io.execute(()->{
      String result;
      try{
        JSONObject reply=pcManagedJobRequest(binding,"POST","/api/v1/performance/jobs",new JSONObject().put("mode",mode));
        JSONArray applied=reply.optJSONArray("applied"),skipped=reply.optJSONArray("skipped");
        if(!Boolean.TRUE.equals(reply.opt("ok"))||applied==null||skipped==null)throw new IllegalStateException("No confirmed priority action");
        result="PC jobs adjusted: "+applied.length()+" · unchanged: "+skipped.length()+"\nScope: Control-started Windows processes only";
      }catch(Exception e){result="PC job priority unconfirmed. Review the current Windows jobs before trying again.";}
      final String receipt=result;
      runOnUiThread(()->{
        if(target!=null&&pcPerformanceActionStatus==target&&!destroyed)
          target.setText(windowsWorkCurrent(binding)?receipt:"Pairing changed. No priority outcome from another worker is shown.");
      });
    });
  }
  private String thermalName(int level){switch(level){case PowerManager.THERMAL_STATUS_NONE:return "Nominal";case PowerManager.THERMAL_STATUS_LIGHT:return "Light";case PowerManager.THERMAL_STATUS_MODERATE:return "Moderate";case PowerManager.THERMAL_STATUS_SEVERE:return "Severe";case PowerManager.THERMAL_STATUS_CRITICAL:return "Critical";case PowerManager.THERMAL_STATUS_EMERGENCY:return "Emergency";case PowerManager.THERMAL_STATUS_SHUTDOWN:return "Shutdown";default:return "Unavailable";}}
  private String networkName(){try{ConnectivityManager cm=(ConnectivityManager)getSystemService(CONNECTIVITY_SERVICE);Network n=cm.getActiveNetwork();NetworkCapabilities cap=cm.getNetworkCapabilities(n);if(cap==null)return "Offline";if(cap.hasTransport(NetworkCapabilities.TRANSPORT_VPN))return "VPN connected";if(cap.hasTransport(NetworkCapabilities.TRANSPORT_WIFI))return "Wi-Fi connected";if(cap.hasTransport(NetworkCapabilities.TRANSPORT_CELLULAR))return "Mobile data";if(cap.hasTransport(NetworkCapabilities.TRANSPORT_ETHERNET))return "Ethernet";return "Connected";}catch(Exception e){return "Unavailable";}}
  private String authenticatedNativeRoute(){
    try{
      JSONObject direct=PhoneDirectMcp.status();
      JSONObject network=TransportConnectivity.report(this);
      String mode=network.optString("network","");
      String route=direct.optString("route","");
      if(!direct.optBoolean("connected")||!network.optBoolean("connected")||
         !route.equals("self_hosted_"+mode))return "";
      return mode;
    }catch(Exception unavailable){return "";}
  }
  private boolean useReverseWindowsRoute(){
    try{
      String mode=TransportConnectivity.report(this).optString("network","");
      return "cellular".equals(mode)||ControlPrivateVpn.requiresNativeWindowsRoute()||!ControlPrivateVpn.pairedLanStillValid(this);
    }catch(Exception unavailable){return false;}
  }
  private JSONObject windowsHealthRequest(String url,String token,String path,boolean reverse,int connectMs,int readMs,int limit)throws Exception{
    if(reverse)return WindowsReverseRpc.requestWindows(this,"GET",path,token,null);
    HttpURLConnection c=ControlPrivateVpn.openPairedPc(this,new URL(url+path));
    try{
      c.setInstanceFollowRedirects(false);c.setConnectTimeout(connectMs);c.setReadTimeout(readMs);
      c.setRequestProperty("Authorization","Bearer "+token);
      int code=c.getResponseCode();JSONObject body=new JSONObject();
      if(code==200){
        byte[] bytes=c.getInputStream().readNBytes(limit+1);
        if(bytes.length>limit)throw new java.io.IOException("Health response too large");
        body=new JSONObject(new String(bytes,StandardCharsets.UTF_8));
      }
      return new JSONObject().put("status",code).put("body",body);
    }finally{c.disconnect();}
  }
  private void checkHost(){
    if(destroyed||hostRefreshing)return;
    lastHostRefresh=android.os.SystemClock.elapsedRealtime();
    // Avoid a doomed private HTTP request on cellular or after the one
    // approved VPN LAN exception has become invalid. Do not suppress
    // working LAN telemetry merely because WSS is also connected.
    final boolean reverse=useReverseWindowsRoute();
    String url=prefs.getString("url","").replaceAll("/+$",""),token=prefs.getString("token","");
    if(url.isEmpty()||token.isEmpty()){
      forgetHostEvidence(false);
      updateConnectionIssue();return;
    }
    final long checkedPairing=hostPairingGeneration;
    hostRefreshing=true;
    final Network checkedNetwork=getSystemService(ConnectivityManager.class).getActiveNetwork();
    try{healthIo.execute(()->{
      boolean phoneVerified=false;
      boolean effectiveReverse=reverse;
      long observedAt=-1;
      String status="Windows status unverified · Check connection",metric="Windows telemetry unavailable";
      String peer="Worker not reachable",hostLabel="Paired Windows computer",failureCode="";
      try{
        {
          JSONObject receipt;
          try{
            receipt=windowsHealthRequest(url,token,"/api/v1/device-health",effectiveReverse,2400,2600,500000);
          }catch(Exception lanFailure){
            // A saved LAN address may become unreachable even on Wi-Fi. Only
            // retry this read-only operation over the already authenticated
            // native session, never after an explicit HTTP rejection.
            if(effectiveReverse||authenticatedNativeRoute().isEmpty())throw lanFailure;
            effectiveReverse=true;
            receipt=windowsHealthRequest(url,token,"/api/v1/device-health",true,2400,2600,500000);
          }
          int code=receipt.getInt("status");
          if(code==200){
            JSONObject data=receipt.getJSONObject("body");
            if(data.optString("host","").isBlank()||data.optJSONObject("memory")==null)throw new java.io.IOException("Invalid Windows telemetry");
            observedAt=android.os.SystemClock.elapsedRealtime();
            status=effectiveReverse?"Online · Authenticated Windows relay":"Online · Secure key accepted";
            String observedHost=data.optString("host","").strip();
            if(!observedHost.isEmpty()&&observedHost.length()<=128&&observedHost.chars().noneMatch(c1->c1<32||c1==127))hostLabel=observedHost;
            double cpu=data.optDouble("cpu_percent",-1);
            JSONObject mem=data.optJSONObject("memory");
            metric="CPU "+(cpu>=0?String.format(Locale.US,"%.1f%%",cpu):"—")
              +"  ·  RAM "+(mem!=null?mem.optInt("percent")+"%":"—")+"\n\n";
            JSONObject thermal=data.optJSONObject("thermals");
            metric+=thermal!=null&&thermal.optBoolean("available")
              ?"Thermal sensors available":"No OS thermal sensors reported";
          }else{
            status="Windows rejected request · HTTP "+code;
            peer=code==401||code==403?"Windows rejected the saved authorization (HTTP "+code+")"
              :"Windows worker health returned HTTP "+code;
            failureCode="windows_http_"+code;
          }
        }
        if(status.startsWith("Online")){
          {
            JSONObject receipt=windowsHealthRequest(url,token,"/api/v1/phone",effectiveReverse,2800,4500,16384);
            int code=receipt.getInt("status");
            if(code==200){
              JSONObject p=receipt.getJSONObject("body");
              if(p.optBoolean("reachable")&&(!effectiveReverse||"native_wss".equals(p.optString("transport")))){
                phoneVerified=true;
                peer="Windows verified native phone agent reachable";
                failureCode="";
              }else{
                String why=p.optString("reason","");
                peer=why.isEmpty()?"Windows worker cannot reach Android agent":why;
                failureCode="worker_phone_unreachable";
              }
            }else{
              peer="Windows-to-phone status returned HTTP "+code;
              failureCode="worker_probe_http_"+code;
            }
          }
        }
      }catch(Exception ex){
        peer="Windows link probe failed: "+ex.getClass().getSimpleName();
        failureCode="worker_probe_failed";
      }
      final boolean checkedPhone=phoneVerified,verifiedReverse=effectiveReverse;
      final long receivedAt=observedAt;
      final String state=status,details=metric,phoneStatus=peer,computer=hostLabel,incidentCode=failureCode;
      runOnUiThread(()->{
        hostRefreshing=false;if(destroyed)return;
        if(checkedPairing!=hostPairingGeneration||
           !java.util.Objects.equals(checkedNetwork,getSystemService(ConnectivityManager.class).getActiveNetwork())||
           !url.equals(prefs.getString("url","").replaceAll("/+$",""))||
           !token.equals(prefs.getString("token",""))){updateConnectionIssue();return;}
        // Never publish stale text, even momentarily, to accessibility listeners.
        if(receivedAt>=0&&(checkedNetwork==null||!freshHostObservation(receivedAt))){
          forgetHostEvidence(true);
          updateConnectionIssue();return;
        }
        // A live phone WSS still appears in updateConnectionIssue. It does
        // not supply Windows telemetry or override a Windows HTTP rejection.
        // The accepted exact pairing/network generation owns its own
        // failure or recovery receipt. Never classify any other component
        // or a discarded old probe as recovered.
        if(checkedPhone)ConnectionDiagnostics.success(this);
        else if(!incidentCode.isEmpty())ConnectionDiagnostics.failure(this,incidentCode,phoneStatus);
        hostEvidenceNetwork=checkedNetwork;
        hostEvidenceElapsed=receivedAt;
        hostVerifiedPhone=checkedPhone;
        workerPhoneState=phoneStatus;
        if(pcName!=null)pcName.setText(computer);
        if(pcConnection!=null)pcConnection.setText(state);
        if(hostHealth!=null)hostHealth.setText(details);
        lastHostPresentation=state.startsWith("Online")?
          (verifiedReverse?"Windows worker online via relay · desktop dashboard separate":"Windows worker online"):state;
        if(remoteConnection!=null)remoteConnection.setText(lastHostPresentation);
        updateConnectionIssue();
      });
    });}catch(java.util.concurrent.RejectedExecutionException stopped){hostRefreshing=false;}
  }
  private void startAgent(){try{
    // Notification permission is not a prerequisite for a user-started foreground agent.
    // Android can run the service even if notification posting is denied.
    if(Build.VERSION.SDK_INT>=33&&
       checkSelfPermission(Manifest.permission.POST_NOTIFICATIONS)!=PackageManager.PERMISSION_GRANTED&&
       !prefs.getBoolean("asked_notification",false)){
      prefs.edit().putBoolean("asked_notification",true).apply();
      requestPermissions(new String[]{Manifest.permission.POST_NOTIFICATIONS},NOTIFICATION_REQUEST);
    }
    getSharedPreferences("agent",MODE_PRIVATE).edit().putBoolean(AgentService.PREF_REMOTE_ENABLED,true).apply();
    startForegroundService(new Intent(this,AgentService.class));handler.postDelayed(()->{updateHealth();toast(AgentService.running?"Phone agent enabled":"Agent could not start; check device permissions");},700);
    }catch(Exception e){toast("Unable to start agent: "+e.getClass().getSimpleName());}}
  private void stopAgent(){
    getSharedPreferences("agent",MODE_PRIVATE).edit().putBoolean(AgentService.PREF_REMOTE_ENABLED,false).apply();
    stopService(new Intent(this,AgentService.class));
    handler.postDelayed(this::updateHealth,450);
    toast("Phone agent disabled");
  }
  private void showAwayFromHomeStatus(){
    LinearLayout body=v();pad(body,16,12);
    LinearLayout summary=card();rowTitle(summary,"Direct Control link","Live authenticated relay observations",icon("devices",DesignSystem.TEAL,24));
    TextView title=t("",18,DesignSystem.TEXT,true),networkText=t("",13,DesignSystem.MUTED,false),last=t("",13,DesignSystem.TEXT,false),error=t("",12,DesignSystem.WARNING,false);
    margin(summary,title,12);margin(summary,networkText,8);margin(summary,last,8);margin(summary,error,7);wide(body,summary);
    AlertDialog dialog=new AlertDialog.Builder(this).setTitle("Connection status").setView(body)
      .setNegativeButton("Close",null).setNeutralButton("Repair",(d,w)->fullRepair(false)).create();
    Runnable refresh=new Runnable(){public void run(){
      if(destroyed||!dialog.isShowing())return;
      try{
        JSONObject network=TransportConnectivity.report(MainActivity.this),direct=network.getJSONObject("direct_mcp");
        boolean ready=direct.optBoolean("connected"),validated=network.optBoolean("validated");
        title.setText(ready?"Authenticated relay connected":direct.optString("phase","offline").replace('_',' '));
        title.setTextColor(ready?DesignSystem.TEAL:DesignSystem.WARNING);
        JSONObject route=network.optJSONObject("route_evidence");
        String topology="\nRoute details unavailable";
        if(route!=null&&route.optBoolean("available")){
          String transports=(route.optBoolean("wifi_present")?" Wi-Fi":"")+(route.optBoolean("cellular_present")?" Cellular":"")+(route.optBoolean("vpn_present")?" VPN":"");
          topology="\nObserved routes:"+(transports.isEmpty()?" none":transports);
          if(route.optBoolean("link_properties_available")){
            String families=(route.optBoolean("ipv4_default_route")?" IPv4":"")+(route.optBoolean("ipv6_default_route")?" IPv6":"");
            topology+="\nDefault route:"+(families.isEmpty()?" none observed":families)+
              " · MTU "+(route.optInt("mtu")>0?String.valueOf(route.optInt("mtu")):"unknown")+
              " · DNS "+route.optInt("dns_count");
          }
          topology+="\nNAT and independent reachability: not measured";
        }
        networkText.setText((network.optBoolean("network_observation_available")?network.optString("network","offline")+" · "+(validated?"OS internet validated":"OS internet not validated"):"OS network observation unavailable")+
          (network.optBoolean("metered")?" · Metered":"")+topology+
          "\nLocal agent: "+(network.optBoolean("local_agent_ready")?"Ready":AgentService.running?"Starting":"Stopped")+
          "\nLocal phone operations do not require a PC. Windows worker: not measured.");
        long time=direct.optLong("wire_last_authenticated_frame_ms",0);
        last.setText("Last authenticated response\n"+(time>0?incidentTime(time):"None observed"));
        String failure=direct.optString("last_error","");
        error.setText(!ready&&!failure.isEmpty()?"Last failure · "+direct.optString("last_stage","connection").replace('_',' ')+" / "+failure:"");
      }catch(Exception unavailable){title.setText("Connection evidence unavailable");title.setTextColor(DesignSystem.WARNING);networkText.setText("");last.setText("");error.setText("");}
      handler.postDelayed(this,1500);
    }};
    dialog.setOnDismissListener(d->handler.removeCallbacks(refresh));dialog.show();refresh.run();
  }
  private void showCycleStatus(){
    try{
      JSONObject ledger=ContinuationLedger.get(this).status();
      JSONObject cycle=ContinuationCycle.get(this).status();
      LinearLayout body=v();pad(body,16,12);
      LinearLayout summary=card();rowTitle(summary,"Development cycle",cycle.optString("state","idle").replace('_',' '),icon("activity",DesignSystem.PURPLE,23));
      margin(summary,t(cycle.optBoolean("active")?"Active":"Not running",18,cycle.optBoolean("active")?DesignSystem.TEAL:DesignSystem.MUTED,true),10);
      margin(summary,t("Current turn · "+cycle.optInt("index")+"    Verified replies · "+cycle.optInt("ack_count"),14,DesignSystem.TEXT,true),8);
      margin(summary,t("Messages in chat · "+cycle.optInt("messages_in_chat")+"/"+cycle.optInt("chat_rollover_messages",20),13,DesignSystem.MUTED,false),8);
      margin(summary,t("Rollovers · "+cycle.optInt("rollover_count"),13,DesignSystem.MUTED,false),6);
      margin(summary,t("Continuation · "+(ledger.optBoolean("enabled")?"Enabled":"Disabled")+"   Checkpoint · "+ledger.optString("state","idle"),13,DesignSystem.TEXT,false),8);
      String failure=cycle.optString("last_error","");
      if(!failure.isEmpty())margin(summary,t("Last error · "+failure,12,DesignSystem.WARNING,false),8);
      wide(body,summary);
      AlertDialog.Builder dialog=new AlertDialog.Builder(this).setTitle("Continuous development cycle status")
        .setView(body).setPositiveButton("Close",null).setNeutralButton("Refresh",(d,w)->showCycleStatus());
      if(cycle.optBoolean("active"))dialog.setNegativeButton("Manage cycle",(d,w)->manageCurrentCycle());
      dialog.show();
    }catch(Exception e){toast("Cycle status unavailable: "+e.getClass().getSimpleName());}
  }
  private void manageCurrentCycle(){
    try{
      ContinuationCycle cycle=ContinuationCycle.get(this);
      JSONObject current=cycle.status();
      if(!current.optBoolean("active",false)){toast("No active development cycle");return;}
      String phase=current.optString("state","");
      boolean paused="paused".equals(phase)||"needs_review".equals(phase);
      String[] options={paused?"Resume verified checkpoint":"Pause development cycle","Stop development cycle"};
      new AlertDialog.Builder(this).setTitle("Manage active development cycle")
        .setItems(options,(dialog,which)->{
          if(which==1){new AlertDialog.Builder(this).setTitle("Stop this cycle?")
            .setMessage("Stops further continuation. Already submitted work is not replayed or silently cancelled.")
            .setPositiveButton("Stop",(d,w)->{try{cycle.stop();showCycleStatus();}catch(Exception e){toast("Cycle stop unavailable");}})
            .setNegativeButton("Cancel",null).show();return;}
          try{if(paused)cycle.resume();else cycle.pause();showCycleStatus();}
          catch(Exception e){toast("Cycle state unchanged: "+e.getMessage());}
        }).setNegativeButton("Close",null).show();
    }catch(Exception e){toast("Cycle controls unavailable");}
  }
  private void testVoiceDialogue(){
    if(checkSelfPermission(Manifest.permission.RECORD_AUDIO)!=PackageManager.PERMISSION_GRANTED){
      runVoiceTestAfterPermission=true;
      requestPermissions(new String[]{Manifest.permission.RECORD_AUDIO},MICROPHONE_REQUEST);
      return;
    }
    try {
      String id="selftest-"+java.util.UUID.randomUUID();
      Intent test=new Intent(this,VoiceDialogueService.class).setAction("TEST").putExtra("test_id",id);
      startForegroundService(test);
      if(voiceTestStatus!=null)voiceTestStatus.setText("Starting audible test question…");
      monitorVoiceTest(id,android.os.SystemClock.elapsedRealtime()+145000L);
    }catch(Exception e){
      if(voiceTestStatus!=null)voiceTestStatus.setText("Test start failed: "+e.getClass().getSimpleName());
    }
  }
  private void monitorVoiceTest(String id,long until){
    handler.postDelayed(()->{
      if(destroyed||voiceTestStatus==null)return;
      VoiceDialogueService service=VoiceDialogueService.active;
      try {
        if(service!=null){
          JSONObject report=service.report().optJSONObject("local_test_receipt");
          if(report==null||!id.equals(report.optString("id"))){
            if(android.os.SystemClock.elapsedRealtime()<until)monitorVoiceTest(id,until);
            else voiceTestStatus.setText("No matching voice test receipt received.");
            return;
          }
          String phase=report.optString("phase","initializing");
          String answer=report.optString("transcript","");
          String problem=report.optString("error","");
          String backend=report.optString("recognizer_backend","none");
          String speaker=report.optBoolean("speaker_finished")?
            "Speaker completed":report.optBoolean("speaker_started")?
            "Speaker started":"Speaker not confirmed";
          voiceTestStatus.setText("Voice test: "+phase+" | "+speaker+" | speech: "+backend+
            (answer.isEmpty()?"":" — heard: "+answer)+
            (problem.isEmpty()?"":" — "+problem));
          if("answered".equals(phase)||"failed".equals(phase)||
             "unavailable".equals(phase)||"rejected".equals(phase)||"interrupted".equals(phase)||
             "permission_required".equals(phase))return;
        }
      }catch(Exception ignored){}
      if(android.os.SystemClock.elapsedRealtime()<until)monitorVoiceTest(id,until);
      else voiceTestStatus.setText("Voice test timed out; no matching terminal receipt.");
    },350);
  }
  private void showOwnerVoiceRoute(){
    if(VoiceDialogueService.active!=null){
      toast("Stop the voice session before changing its route");return;
    }
    String[] routes={"Native Asterion assistant","Existing ChatGPT operator (explicit external route)"};
    new android.app.AlertDialog.Builder(this).setTitle("Voice assistant route")
      .setSingleChoiceItems(routes,VoiceDialogueService.nativeOwnerRoute(this)?0:1,(dialog,which)->{
        getSharedPreferences("voice_style",MODE_PRIVATE).edit()
          .putString("owner_voice_route",which==0?"native":"chatgpt").apply();
        dialog.dismiss();toast("Voice route saved");
      }).setNegativeButton("Cancel",null).show();
  }
  private void showVoicePrivacy(){
    if(VoiceDialogueService.active!=null){toast("Stop the voice session before changing speech privacy.");return;}
    boolean allowed=VoiceDialogueService.systemSpeechAllowed(this);
    String[] choices={"On-device speech only","Allow Android system speech (may use network)"};
    new AlertDialog.Builder(this).setTitle("Speech transport").setSingleChoiceItems(choices,allowed?1:0,(d,i)->{
      d.dismiss();
      if(i==0){saveSpeechPrivacy(false);return;}
      new AlertDialog.Builder(this).setTitle("Allow network-capable speech?")
        .setMessage("Android's selected speech engine may process audio or text using an external service. This does not change the selected assistant route. No automatic download is requested.")
        .setPositiveButton("Allow Android system speech",(x,y)->saveSpeechPrivacy(true))
        .setNegativeButton("Cancel",null).show();
    }).setNegativeButton("Cancel",null).show();
  }
  private void saveSpeechPrivacy(boolean allowed){
    if(VoiceDialogueService.active!=null){toast("Stop the voice session first.");return;}
    boolean saved=getSharedPreferences("voice_style",MODE_PRIVATE).edit()
      .putBoolean(VoiceDialogueService.SYSTEM_SPEECH_PREF,allowed).commit();
    toast(saved?(allowed?"Android system speech allowed":"On-device speech only"):"Speech preference not saved");
  }
  private String observedAudioTime(JSONObject timing,String field){
    return timing!=null&&timing.has(field)&&!timing.isNull(field)?timing.optLong(field)+" ms":"Not observed";
  }
  private static boolean sessionOnlyWakePause(JSONObject live){
    return live!=null&&live.optBoolean("enabled")&&live.optBoolean("wake_requested")
        &&live.optBoolean("wake_paused_by_owner")&&live.optBoolean("wake_pause_persistence_unconfirmed");
  }
  // Keep the opening epoch through dialog dismissal: dismissing a row can
  // synchronously open another workspace before its action is dispatched.
  private OwnerWorkspace wakeSettingsPage;
  private long wakeSettingsEpoch;
  private JSONObject currentWakeEvidence(VoiceDialogueService session){
    if(session==null||VoiceDialogueService.active!=session)return null;
    try{
      JSONObject current=session.wakeDisplay();
      return VoiceDialogueService.active==session?current:null;
    }catch(Exception unavailable){return null;}
  }
  // Pin action semantics by value. Ordinary changes in the ambient recognizer
  // update the banner, but must not silently repurpose an existing button.
  private record WakeChoices(boolean enabled,boolean requested,boolean paused,boolean unsaved,
                             boolean blocked,boolean permission){
    static WakeChoices from(JSONObject r){
      return r==null?null:new WakeChoices(r.optBoolean("enabled"),r.optBoolean("wake_requested"),
          r.optBoolean("wake_paused_by_owner"),r.optBoolean("wake_pause_persistence_unconfirmed"),
          r.optBoolean("wake_blocked_for_permission"),r.optBoolean("microphone_permission"));
    }
  }
  private boolean wakeChoicesCurrent(long epoch,VoiceDialogueService session,boolean requested,
      boolean paused,boolean granted,WakeChoices shown,JSONObject current){
    if(wakeSettingsEpoch!=epoch||destroyed||!remoteHostResumed)return false;
    if(!java.util.Objects.equals(shown,WakeChoices.from(current)))return false;
    try{
      return VoiceDialogueService.wakeRequested(this)==requested&&VoiceDialogueService.wakePaused(this)==paused
          &&(checkSelfPermission(Manifest.permission.RECORD_AUDIO)==PackageManager.PERMISSION_GRANTED)==granted
          &&VoiceDialogueService.active==session&&wakeSettingsEpoch==epoch;
    }catch(RuntimeException unavailable){return false;}
  }
  private static String wakeStatus(boolean requested,boolean paused,boolean granted,boolean running,JSONObject live){
    if(requested&&running&&sessionOnlyWakePause(live))
      return "Saved wake setting: Unconfirmed\nWake listening: Paused for this session only";
    String saved=!requested?"Off":paused?"Paused":"On";
    String now;
    if(!requested||paused)now="Off";
    else if(!granted)now="Blocked: microphone permission missing";
    else if(!running)now="Service not running";
    else if(live==null||!live.has("enabled"))now="Status unavailable";
    else if(!live.optBoolean("enabled"))now="Session ending";
    else if(live.optBoolean("wake_blocked_for_permission")||!live.optBoolean("microphone_permission"))
      now="Blocked: check microphone access";
    else if(!live.optBoolean("always_listening_enabled"))now="Not active";
    else now=live.optBoolean("ambient_recognizer_active")&&live.optBoolean("microphone_active")?"Listening":"Not currently listening";
    return "Saved wake setting: "+saved+"\nWake listening: "+now;
  }
  private void showVoiceSettingsWorkspace(){
    if(destroyed||!remoteHostResumed)return;
    long epoch=++wakeSettingsEpoch;
    if(wakeSettingsPage!=null)wakeSettingsPage.dialog.dismiss();
    if(wakeSettingsEpoch!=epoch)return;
    boolean requested,paused,granted;
    try{
      requested=VoiceDialogueService.wakeRequested(this);paused=VoiceDialogueService.wakePaused(this);
      granted=checkSelfPermission(Manifest.permission.RECORD_AUDIO)==PackageManager.PERMISSION_GRANTED;
    }catch(RuntimeException unavailable){toast("Voice settings unavailable. Please try again.");return;}
    OwnerWorkspace page=new OwnerWorkspace(this,"Voice settings");
    wakeSettingsPage=page;
    VoiceDialogueService session=VoiceDialogueService.active;
    boolean running=session!=null;
    JSONObject live=currentWakeEvidence(session);
    WakeChoices shown=WakeChoices.from(live);
    page.heading("Voice");
    page.row("mic","Talk to Asterion","Start a voice conversation",()->{page.dialog.dismiss();startManualTalk();});
    String wake=wakeStatus(requested,paused,granted,running,live);
    var status=page.text(wake,15,DesignSystem.TEXT,true);
    page.add(page.body,status);
    page.gap(9);
    java.util.function.Consumer<Boolean> changePause=pause->{
      if(wakeSettingsPage!=page||!page.dialog.isShowing())return;
      page.dialog.dismiss();
      JSONObject current=currentWakeEvidence(session);
      boolean valid=wakeChoicesCurrent(epoch,session,requested,paused,granted,shown,current)
          &&(!running||current!=null&&current.optBoolean("enabled"));
      if(valid)setWakeListeningFromOwner(pause);
      else if(wakeSettingsEpoch==epoch&&!destroyed&&remoteHostResumed)
        toast("Voice settings changed. Review them before trying again.");
    };
    boolean sessionOnly=requested&&sessionOnlyWakePause(live);
    if(sessionOnly){
      page.row("mic","Retry saving pause","Keep wake listening paused after this session",()->changePause.accept(true));
      if(granted)page.row("mic","Resume wake listening","Listen for Asterion when no voice turn is active",()->changePause.accept(false));
    }else page.row("mic",requested&&!paused?"Pause wake listening":paused?"Resume wake listening":"Enable wake listening",
      !granted?"Microphone permission is required for voice input":
      requested&&!paused?"Manual Talk remains available":"Listen for Asterion when no voice turn is active",
      ()->changePause.accept(requested&&!paused));
    if(!sessionOnly&&requested&&!paused&&granted&&live!=null&&live.optBoolean("enabled")
        &&live.optBoolean("wake_requested")&&!live.optBoolean("wake_paused_by_owner")&&live.optBoolean("wake_blocked_for_permission"))
      page.row("mic","Retry wake listening","Try again when audio is idle",()->changePause.accept(false));
    if(running)page.row("activity","Live voice session","Current microphone and speech state",()->{
      if(wakeSettingsPage!=page||!page.dialog.isShowing())return;
      page.dialog.dismiss();
      if(wakeChoicesCurrent(epoch,session,requested,paused,granted,shown,currentWakeEvidence(session)))
        showVoiceAnswerStatus();
    });
    if(requested||running)page.row("power","Turn off voice","Stop the session and disable wake listening",()->{
      page.dialog.dismiss();requestVoiceStop();
    });
    if(PendingVoiceStore.hasSaved(this)||PendingVoiceStore.hasNativeClaim(this))
      page.row("activity","Review saved voice request","Inspect the retained status or clear it locally",()->{
        page.dialog.dismiss();reviewRetainedVoiceRequest();
      });
    page.heading("Language and privacy");
    page.row("activity","Assistant route",VoiceDialogueService.nativeOwnerRoute(this)?"Native assistant":"ChatGPT",()->{page.dialog.dismiss();showOwnerVoiceRoute();});
    page.row("globe","Language",VoiceLanguageSettings.locale(this),()->{page.dialog.dismiss();VoiceLanguageSettings.show(this,this::showVoiceSettingsWorkspace);});
    page.row("shield","Speech privacy",VoiceDialogueService.systemSpeechAllowed(this)?"System speech allowed":"On-device speech only",()->{page.dialog.dismiss();showVoicePrivacy();});
    page.show();
    if(!page.dialog.isShowing()){if(wakeSettingsPage==page)wakeSettingsPage=null;return;}
    Runnable refresh=new Runnable(){public void run(){
      if(wakeSettingsPage!=page||!page.dialog.isShowing())return;
      if(destroyed||!remoteHostResumed){page.dialog.dismiss();return;}
      JSONObject current=currentWakeEvidence(session);
      if(!wakeChoicesCurrent(epoch,session,requested,paused,granted,shown,current)){
        page.dialog.dismiss();
        if(wakeSettingsEpoch==epoch)toast("Voice settings changed. Reopen to review them.");
        return;
      }
      String next=wakeStatus(requested,paused,granted,running,current);
      if(!next.contentEquals(status.getText()))status.setText(next);
      if(!handler.postDelayed(this,1000L))page.dialog.dismiss();
    }};
    page.dialog.setOnDismissListener(ignored->{
      handler.removeCallbacks(refresh);
      if(wakeSettingsPage==page)wakeSettingsPage=null;
    });
    refresh.run();
  }
  private void requestVoiceStop(){
    try{
      JSONObject result=VoiceDialogueService.stopFromOwnerApi(this);
      if(!result.optBoolean("ok"))toast("Stop requested, but the voice preferences or review hold could not be saved.");
      else if(result.optBoolean("retained_voice_requires_review"))
        toast("Voice stop requested. Saved request kept for review.");
      else toast("Voice stop requested.");
      updateHealth();
    }catch(Exception e){toast("Voice could not stop.");}
  }
  private void setWakeListeningFromOwner(boolean pause){
    VoiceDialogueService session=VoiceDialogueService.active;
    if(session==null){
      if(!pause){startVoiceQuestions();return;}
      if(VoiceDialogueService.pauseWakeBeforeServiceStart(this))toast("Wake listening paused. Manual Talk is still available.");
      else toast("Wake preference could not be saved.");
      return;
    }
    try{
      if(!VoiceDialogueService.wakeRequested(this)&&!pause){startVoiceQuestions();return;}
      session.setWakePausedFromOwner(pause);
      toast(pause?"Wake listening paused. Manual Talk is still available.":"Wake listening will resume when audio is idle.");
      updateHealth();
    }catch(Exception unavailable){toast(unavailable.getMessage());}
  }
  private void settingRow(LinearLayout parent,String kind,String title,String subtitle,Runnable action){
    LinearLayout row=h();row.setPadding(dp(10),dp(12),dp(10),dp(12));row.setMinimumHeight(dp(58));
    DesignSystem.clickable(row,this,DesignSystem.SURFACE,0,10);
    row.addView(icon(kind,DesignSystem.PURPLE,22));
    LinearLayout words=v();words.setPadding(dp(12),0,dp(9),0);wide(words,t(title,15,DesignSystem.TEXT,true));margin(words,t(subtitle,12,DesignSystem.MUTED,false),5);
    row.addView(words,new LinearLayout.LayoutParams(0,-2,1));row.addView(icon("arrow",DesignSystem.MUTED,17));
    row.setContentDescription(title+", "+subtitle);row.setFocusable(true);row.setOnClickListener(w->action.run());wide(parent,row);
    parent.addView(line(),new LinearLayout.LayoutParams(-1,dp(1)));
  }
  private void reviewRetainedVoiceRequest(){
    VoiceDialogueService session=VoiceDialogueService.active;
    PendingVoiceStore.ReviewSnapshot record=session==null?PendingVoiceStore.reviewSnapshot(this):session.retainedVoiceForOwnerReview();
    if(record==null){toast("No retained voice request is ready for review.");return;}
    String route="native".equals(record.route)?"Native Asterion assistant":
      "chatgpt".equals(record.route)?"ChatGPT":"Unknown destination";
    final String detail;
    switch(record.kind){
      case CLAIMED:
        detail="Submission outcome is uncertain. Check the original conversation before repeating the instruction. "+
          "Removing this local record does not cancel anything that may already have been submitted.";break;
      case HELD:
        detail="Voice was turned off before this request was sent. It will not be sent automatically.";break;
      case UNBOUND:
        detail="This older voice request has no verified destination. It will not be sent automatically.";break;
      default:
        detail="This saved voice request has no active submission. Removing it prevents later delivery.";break;
    }
    new AlertDialog.Builder(this).setTitle("Review saved voice request")
      .setMessage("Recorded destination: "+route+"\n\n"+detail)
      .setNegativeButton("Keep record",null)
      .setPositiveButton("Remove local record",(d,w)->{
        VoiceDialogueService active=VoiceDialogueService.active;
        PendingVoiceStore.ReviewRemoval result=active==null?PendingVoiceStore.removeReviewedRecord(this,record):
          active.removeReviewedVoiceFromOwner(record);
        switch(result){
          case REMOVED: toast("Local voice record removed. Nothing was sent or cancelled.");break;
          case STORAGE_FAILURE: toast("Voice record removal could not be saved.");break;
          default: toast("Voice state changed. Reopen review before removing a record.");break;
        }
      }).show();
  }
  private void showVoiceAnswerStatus(){
    VoiceDialogueService session=VoiceDialogueService.active;
    if(session==null){toast("Speech session not enabled");return;}
    LinearLayout content=v();
    content.setPadding(DesignSystem.dp(this,20),DesignSystem.dp(this,12),DesignSystem.dp(this,20),DesignSystem.dp(this,12));
    TextView phase=t("",18,DesignSystem.TEXT,true),route=t("",13,DesignSystem.MUTED,false),
        audio=t("",14,DesignSystem.TEXT,false),timings=t("",13,DesignSystem.MUTED,false),
        transcript=t("",15,DesignSystem.TEXT,false),error=t("",13,DesignSystem.WARNING,false);
    wide(content,phase);gap(content,8);wide(content,transcript);gap(content,8);wide(content,error);
    LinearLayout diagnostics=v();diagnostics.setVisibility(View.GONE);
    wide(diagnostics,route);wide(diagnostics,audio);wide(diagnostics,timings);
    button(content,"Technical details","settings",false,()->diagnostics.setVisibility(diagnostics.getVisibility()==View.VISIBLE?View.GONE:View.VISIBLE));wide(content,diagnostics);
    LinearLayout acknowledgeRow=v(),reviewRow=v();
    final String[] displayedAnswer={""};
    acknowledgeRow.setVisibility(View.GONE);reviewRow.setVisibility(View.GONE);
    wide(content,acknowledgeRow);wide(content,reviewRow);
    android.widget.ScrollView scroll=new android.widget.ScrollView(this);scroll.addView(content);
    AlertDialog dialog=new AlertDialog.Builder(this).setTitle("Live voice session").setView(scroll)
      .setPositiveButton("Close",null).setNeutralButton("Interrupt audio",null).create();
    // A live view is not a history. Retire the entire snapshot, including
    // partially updated fields, whenever this session can no longer vouch for it.
    java.util.function.Consumer<String> clearLive=reason->{
      phase.setText(reason);route.setText("");audio.setText("Current audio status unavailable");
      timings.setText("");transcript.setText("");error.setText("");
      displayedAnswer[0]="";acknowledgeRow.setVisibility(View.GONE);reviewRow.setVisibility(View.GONE);
      dialog.getButton(AlertDialog.BUTTON_NEUTRAL).setEnabled(false);
    };
    Runnable refresh=new Runnable(){public void run(){
      if(destroyed||!dialog.isShowing())return;
      if(VoiceDialogueService.active!=session){clearLive.accept("Session ended");return;}
      try{
        JSONObject r=session.report(),timing=r.optJSONObject("audio_timing");
        if(VoiceDialogueService.active!=session){clearLive.accept("Session ended");return;}
        if(!r.getBoolean("enabled")){clearLive.accept("Session ending");return;}
        phase.setText(r.optBoolean("microphone_active")?"Listening":r.optString("phase").equals("ambient_retry")?"Wake word unavailable":r.optString("phase").equals("offline_language_download")?"Preparing offline speech":r.optString("phase").replace('_',' '));
        route.setText("Language: "+r.optString("locale")+"\nAssistant route: "+r.optString("owner_voice_route")+
          "\nDispatch: "+r.optString("last_voice_dispatch").replace('_',' '));
        audio.setText("Microphone permission: "+(r.optBoolean("microphone_permission")?"Granted":"Missing")+
          "\nListening: "+(r.optBoolean("enabled")&&r.optBoolean("microphone_permission")&&r.optBoolean("microphone_active")&&
            (!r.optBoolean("ambient_recognizer_active")||r.optBoolean("always_listening_enabled"))?"Active":"Not confirmed")+
          "\nRecognition engine: "+r.optString("recognizer_backend")+
          "\nOffline recognition available: "+(r.isNull("on_device_recognition")?"Not verified":
            r.optBoolean("on_device_recognition")?"Engine reported":"Engine unavailable")+
          "\nOffline locale recognized: "+(r.optBoolean("offline_locale_recognition_observed")?"Observed":"Not yet observed")+
          "\n"+wakeStatus(VoiceDialogueService.wakeRequested(MainActivity.this),VoiceDialogueService.wakePaused(MainActivity.this),
            r.optBoolean("microphone_permission"),true,r)+
          "\nWake detections: "+r.optInt("recognized_wake_count")+
          "\nSpeaker: "+(r.optBoolean("speaker_active")?"Playing":r.optBoolean("speaker_finished")?"Completed":r.optBoolean("speaker_started")?"Stopped before completion":"Not confirmed")+
          "\nVoice: "+(r.optBoolean("applied_voice_confirmed")?r.optString("voice"):"Not confirmed")+
          "\nSystem speech: "+(r.optBoolean("system_speech_explicitly_allowed")?"Allowed":"Not authorized"));
        timings.setText("Actual audio timing\nSpeaker start: "+observedAudioTime(timing,"speaker_start_ms")+
          "\nPlayback duration: "+observedAudioTime(timing,"speaker_playback_ms")+
          "\nMicrophone ready: "+observedAudioTime(timing,"microphone_ready_ms")+
          "\nSpeech duration: "+observedAudioTime(timing,"speech_duration_ms")+
          "\nFinal recognition: "+observedAudioTime(timing,"final_recognition_after_speech_ms"));
        String heard=r.optString("transcript",""),spoken=r.optString("question","");
        transcript.setText(!heard.isBlank()?"You: "+heard:!spoken.isBlank()?spoken:r.optBoolean("microphone_active")?"Say Asterion, then your request.":"Waiting for voice readiness.");
        error.setText(r.optString("error",""));
        displayedAnswer[0]=r.optBoolean("answer_pending_ack")?r.optString("question_id",""):"";
        acknowledgeRow.setVisibility(displayedAnswer[0].isEmpty()?View.GONE:View.VISIBLE);
        reviewRow.setVisibility(r.optBoolean("retained_voice_review_available")?View.VISIBLE:View.GONE);
        dialog.getButton(AlertDialog.BUTTON_NEUTRAL).setEnabled(r.optBoolean("audio_interruptible"));
      }catch(Exception unavailable){
        if(VoiceDialogueService.active!=session){clearLive.accept("Session ended");return;}
        clearLive.accept("Live voice status temporarily unavailable");
      }
      handler.postDelayed(this,500);
    }};
    // Stop retires the session before Android releases the service instance.
    // A queued tap must not rely on either that instance or the last timer tick.
    java.util.function.BooleanSupplier liveTap=()->{
      if(destroyed||!dialog.isShowing())return false;
      if(VoiceDialogueService.active==session)try{
        if(session.wakeDisplay().getBoolean("enabled")&&VoiceDialogueService.active==session)return true;
      }catch(Exception unavailable){
        if(VoiceDialogueService.active==session){
          clearLive.accept("Live voice status temporarily unavailable");return false;
        }
      }
      handler.removeCallbacks(refresh);
      clearLive.accept(VoiceDialogueService.active==session?"Session ending":"Session ended");
      return false;
    };
    button(acknowledgeRow,"Acknowledge this answer","check",false,()->{
      if(!liveTap.getAsBoolean()||displayedAnswer[0].isEmpty())return;
      try{session.acknowledge(displayedAnswer[0]);toast("Voice answer acknowledged.");}
      catch(Exception stale){toast("This answer changed. Check its current status before acknowledging.");}
    });
    button(reviewRow,"Review saved voice request","activity",false,()->{
      if(liveTap.getAsBoolean())reviewRetainedVoiceRequest();
    });
    dialog.setOnDismissListener(d->handler.removeCallbacks(refresh));
    dialog.setOnShowListener(d->{
      dialog.getButton(AlertDialog.BUTTON_NEUTRAL).setOnClickListener(v->{
        if(!liveTap.getAsBoolean())return;
        try{session.interruptAudioFromOwner();toast("Audio interrupted. Wake preference unchanged.");}
        catch(Exception unavailable){toast(unavailable.getMessage());}
      });
      refresh.run();
    });dialog.show();
  }
  private void startManualTalk(){
    if(checkSelfPermission(Manifest.permission.RECORD_AUDIO)!=PackageManager.PERMISSION_GRANTED){
      requestPermissions(new String[]{Manifest.permission.RECORD_AUDIO},MANUAL_TALK_PERMISSION_REQUEST);
      return;
    }
    try{
      VoiceDialogueService service=VoiceDialogueService.active;
      if(service!=null){service.beginOwnerVoiceControl(VoiceLanguageSettings.locale(this));showVoiceAnswerStatus();return;}
      startForegroundService(new Intent(this,VoiceDialogueService.class).setAction("TALK"));
      toast("Manual voice requested. Wake preference unchanged.");
      handler.postDelayed(this::updateHealth,750);
    }catch(Exception unavailable){toast("Voice: "+unavailable.getMessage());}
  }
  private void startVoiceQuestions(){
    if(checkSelfPermission(Manifest.permission.RECORD_AUDIO)!=PackageManager.PERMISSION_GRANTED){
      requestPermissions(new String[]{Manifest.permission.RECORD_AUDIO},MICROPHONE_REQUEST);
      return;
    }
    try{
      JSONObject receipt=VoiceDialogueService.enableFromOwnerApi(this);
      toast(receipt.optBoolean("already_listening",false) ?
        "Asterion wake listening is already enabled" :
        "Asterion wake listening requested; check live microphone state");
      handler.postDelayed(this::updateHealth,750);
    }catch(Exception e){
      toast("Asterion wake activation failed: "+e.getClass().getSimpleName());
    }
  }
  private void startAsterionObservation(){
    // The user selects an installed app by its actual label, not by typing
    // implementation package identifiers. Control remains a tool interface.
    List<Map.Entry<String,String>> all=new ArrayList<>();
    for(Map.Entry<String,String> item:AppCatalog.launchable(this).entrySet()){
      String pkg=item.getKey();
      if(pkg.equals("com.openai.chatgpt")||pkg.equals("com.asterion.control")
        ||pkg.startsWith("com.android.")||pkg.startsWith("com.google.android.")
        ||pkg.startsWith("com.samsung.android.")||pkg.startsWith("com.sec.android."))
        continue;
      all.add(item);
    }
    all.sort(Comparator.comparing(x->x.getValue().toLowerCase(Locale.ROOT)));
    if(all.isEmpty()){toast("No eligible installed applications found");return;}
    LinearLayout container=v();pad(container,12,10);
    EditText search=input("",false,"Search installed applications");
    wide(container,search);
    gap(container,9);
    ListView selection=new ListView(this);
    selection.setFastScrollEnabled(true);
    container.addView(selection,new LinearLayout.LayoutParams(-1,dp(370)));
    List<Map.Entry<String,String>> visible=new ArrayList<>(all);
    List<String> names=new ArrayList<>();
    for(Map.Entry<String,String> item:visible)names.add(item.getValue());
    ArrayAdapter<String> adapter=new ArrayAdapter<>(this,
      android.R.layout.simple_list_item_1,names);
    selection.setAdapter(adapter);
    search.addTextChangedListener(new android.text.TextWatcher(){
      @Override public void beforeTextChanged(CharSequence s,int start,int count,int after){}
      @Override public void onTextChanged(CharSequence s,int start,int before,int count){
        String term=s.toString().trim().toLowerCase(Locale.ROOT);
        visible.clear();
        adapter.clear();
        for(Map.Entry<String,String> item:all){
          if(term.isEmpty()||item.getValue().toLowerCase(Locale.ROOT).contains(term)){
            visible.add(item);
            adapter.add(item.getValue());
          }
        }
        adapter.notifyDataSetChanged();
      }
      @Override public void afterTextChanged(android.text.Editable editable){}
    });
    AlertDialog browse=new AlertDialog.Builder(this)
      .setTitle("Select application to observe").setView(container)
      .setNegativeButton("Cancel",null).create();
    selection.setOnItemClickListener((parent,view,position,id)->{
      if(position<0||position>=visible.size())return;
      Map.Entry<String,String> chosen=visible.get(position);
      browse.dismiss();
      new AlertDialog.Builder(this).setTitle("Observe "+chosen.getValue())
        .setMessage("Record this application only while it is foreground. Android will request screen capture approval if needed. Protected screens remain protected.")
        .setPositiveButton("Start",(d,w)->{
          try{
            AppObservation.configure(this,true,chosen.getKey());
            toast("Observation enabled for "+chosen.getValue());
            if(!CaptureService.active)beginCapture();
          }catch(Exception e){toast("Could not enable selected app observation");}
        }).setNegativeButton("Cancel",null).show();
    });
    browse.show();
  }
  private void stopAsterionObservation(){
    try{AppObservation.configure(this,false,"");toast("Observation stopped");}
    catch(Exception e){toast("Observation could not stop");}
  }
  /** An owner-facing installed-app chooser, not just the handful of apps
   * already providing a bridge. No unsupported app is presented as connected.
   */
  private java.util.Set<String> trackedApps(){
    java.util.Set<String> result=new java.util.LinkedHashSet<>();
    try{
      org.json.JSONArray saved=new org.json.JSONArray(
        prefs.getString("tracked_apps_v1","[]"));
      for(int i=0;i<Math.min(saved.length(),150);i++){
        String pkg=saved.optString(i,"");
        if(pkg.matches("[A-Za-z][A-Za-z0-9_]*(\\.[A-Za-z][A-Za-z0-9_]*){1,12}"))
          result.add(pkg);
      }
    }catch(Exception ignored){}
    return result;
  }
  private boolean markTrackedApp(String pkg,boolean added){
    if(!AppCatalog.launchable(this).containsKey(pkg))return false;
    java.util.Set<String> stored=trackedApps();
    if(added)stored.add(pkg);else stored.remove(pkg);
    org.json.JSONArray out=new org.json.JSONArray();
    for(String item:stored)out.put(item);
    return prefs.edit().putString("tracked_apps_v1",out.toString()).commit();
  }
  private void showAppBridgeApprovals(){
    io.execute(()->{
      try{
        java.util.Map<String,String> installed=AppCatalog.launchable(this);
        org.json.JSONArray providers=AppBridge.list(this).getJSONArray("apps");
        java.util.Map<String,Boolean> bridged=new java.util.HashMap<>();
        for(int i=0;i<providers.length();i++){
          JSONObject entry=providers.getJSONObject(i);
          bridged.put(entry.getString("package"),entry.optBoolean("approved"));
        }
        java.util.Set<String> favorites=trackedApps();
        java.util.List<java.util.Map.Entry<String,String>> all=
          new ArrayList<>(installed.entrySet());
        all.removeIf(entry->entry.getKey().equals(getPackageName()));
        all.sort((left,right)->{
          boolean a=favorites.contains(left.getKey()),b=favorites.contains(right.getKey());
          if(a!=b)return a?-1:1;
          return left.getValue().compareToIgnoreCase(right.getValue());
        });
        runOnUiThread(()->{
          if(destroyed)return;
          LinearLayout layout=v();pad(layout,14,10);
          TextView explanation=t("Choose an app to manage its shortcut and permissions. Apps without a native bridge cannot be remotely controlled or diagnosed automatically.",
            12,DesignSystem.MUTED,false);
          wide(layout,explanation);gap(layout,10);
          EditText search=input("",false,"Search installed apps");
          wide(layout,search);gap(layout,8);
          android.widget.RadioGroup filter=new android.widget.RadioGroup(this);
          filter.setOrientation(LinearLayout.HORIZONTAL);
          int allId=View.generateViewId(),bridgeId=View.generateViewId(),savedId=View.generateViewId();
          for(int n=0;n<3;n++){
            android.widget.RadioButton item=new android.widget.RadioButton(this);
            item.setId(n==0?allId:n==1?bridgeId:savedId);
            item.setText(n==0?"All":n==1?"Bridges":"Saved");
            item.setTextSize(12);item.setTextColor(DesignSystem.TEXT);
            item.setButtonTintList(android.content.res.ColorStateList.valueOf(DesignSystem.PURPLE));
            item.setMinHeight(dp(44));filter.addView(item,new android.widget.RadioGroup.LayoutParams(0,-2,1));
          }
          filter.check(allId);wide(layout,filter);
          final java.util.List<String> partnerPackages=new ArrayList<>(),partnerNames=new ArrayList<>();
          for(var entry:all)if(Boolean.TRUE.equals(bridged.get(entry.getKey()))){partnerPackages.add(entry.getKey());partnerNames.add(entry.getValue());}
          if(!partnerPackages.isEmpty()){
            button(layout,"Review app dependency compatibility","activity",false,()->ControlPartnerDependencyPanel.show(this,io,
              ()->!destroyed&&foregroundActivity()==this,message->new AlertDialog.Builder(this).setMessage(message).setPositiveButton("Close",null).show(),partnerPackages,partnerNames));gap(layout,8);
          }
          TextView count=t("",12,DesignSystem.MUTED,false);margin(layout,count,4);gap(layout,8);
          ListView list=new ListView(this);
          list.setDivider(new android.graphics.drawable.ColorDrawable(DesignSystem.EDGE));list.setDividerHeight(dp(1));
          final java.util.List<String> shown=new ArrayList<>();
          final ArrayAdapter<String> adapter=new ArrayAdapter<String>(this,android.R.layout.simple_list_item_1,new ArrayList<>()){
            @Override public View getView(int position,View convertView,android.view.ViewGroup parent){
              String pkg=getItem(position);
              String name=installed.getOrDefault(pkg,pkg);
              boolean nativeBridge=bridged.containsKey(pkg),approved=Boolean.TRUE.equals(bridged.get(pkg));
              LinearLayout row=h();row.setPadding(dp(6),dp(10),dp(6),dp(10));row.setMinimumHeight(dp(68));
              android.widget.ImageView appIcon=new android.widget.ImageView(MainActivity.this);
              appIcon.setScaleType(android.widget.ImageView.ScaleType.FIT_CENTER);
              try{appIcon.setImageDrawable(getPackageManager().getApplicationIcon(pkg));}
              catch(Exception unavailable){appIcon.setImageDrawable(getPackageManager().getDefaultActivityIcon());}
              row.addView(appIcon,new LinearLayout.LayoutParams(dp(42),dp(42)));
              LinearLayout words=v();words.setPadding(dp(12),0,dp(8),0);
              TextView title=t(name,15,DesignSystem.TEXT,true);title.setMaxLines(1);title.setEllipsize(android.text.TextUtils.TruncateAt.END);wide(words,title);
              TextView detail=t(nativeBridge?(approved?"Native bridge authorized":"Native bridge · approval required"):
                favorites.contains(pkg)?"Saved shortcut · no native bridge":"Shortcut available",12,approved?DesignSystem.TEAL:DesignSystem.MUTED,false);
              margin(words,detail,5);row.addView(words,new LinearLayout.LayoutParams(0,-2,1));
              row.addView(icon("arrow",DesignSystem.MUTED,18));return row;
            }
          };
          list.setAdapter(adapter);
          layout.addView(list,new LinearLayout.LayoutParams(-1,0,1));
          Runnable update=()->{
            String query=search.getText().toString().trim().toLowerCase(Locale.ROOT);
            shown.clear();adapter.setNotifyOnChange(false);adapter.clear();
            int selected=filter.getCheckedRadioButtonId();
            for(java.util.Map.Entry<String,String> entry:all){
              String pkg=entry.getKey(),name=entry.getValue();
              if(selected==bridgeId&&!bridged.containsKey(pkg)||selected==savedId&&!favorites.contains(pkg))continue;
              if(!query.isEmpty()&&!name.toLowerCase(Locale.ROOT).contains(query)
                 &&!pkg.toLowerCase(Locale.ROOT).contains(query))continue;
              shown.add(pkg);adapter.add(pkg);
            }
            adapter.notifyDataSetChanged();
            count.setText(shown.isEmpty()?"No matching apps":shown.size()+(shown.size()==1?" app":" apps"));
          };
          search.addTextChangedListener(new android.text.TextWatcher(){
            @Override public void beforeTextChanged(CharSequence x,int start,int count,int after){}
            @Override public void onTextChanged(CharSequence x,int start,int before,int count){update.run();}
            @Override public void afterTextChanged(android.text.Editable x){}
          });
          filter.setOnCheckedChangeListener((group,checked)->update.run());
          update.run();
          AlertDialog dlg=new AlertDialog.Builder(this)
            .setTitle("Installed applications")
            .setView(layout)
            .setNeutralButton("Retained approvals",(d,w)->showRetainedBridgeApprovals())
            .setNegativeButton("Close",null).create();
          list.setOnItemClickListener((parent,view,position,id)->{
            if(position<0||position>=shown.size())return;
            String pkg=shown.get(position),label=installed.get(pkg);
            boolean provider=bridged.containsKey(pkg);
            boolean approved=Boolean.TRUE.equals(bridged.get(pkg));
            dlg.dismiss();
            showAppIntegrationActions(pkg,label,provider,approved);
          });
          dlg.show();fitWorkspace(dlg,720);
          layout.setFocusableInTouchMode(true);layout.requestFocus();
        });
      }catch(Exception e){
        runOnUiThread(()->{
          if(destroyed||foregroundActivity()!=this)return;
          new AlertDialog.Builder(this).setTitle("Installed application list unavailable")
            .setMessage("You can still review and revoke local retained bridge approvals without contacting a partner.")
            .setPositiveButton("Review retained approvals",(d,w)->showRetainedBridgeApprovals())
            .setNegativeButton("Close",null).show();
        });
      }
    });
  }
  private void showAppIntegrationActions(String pkg,String label,
                                        boolean bridge,boolean approved){
    if(!AppCatalog.launchable(this).containsKey(pkg)){
      toast("App is no longer installed");return;
    }
    boolean tracked=trackedApps().contains(pkg);
    String library=nexusLibraryNotice(pkg,null);
    String state=bridge?(approved?"Native bridge authorized":
      "Native bridge available — owner approval needed"):
      "No Asterion native bridge provided by this installed version";
    boolean writer=pkg.startsWith("com.asterion.writing.");
    String[] actions=writer?new String[]{
      tracked?"Remove from my Control apps":"Add to my Control apps",
      bridge?(approved?"Revoke native bridge":"Authorize native bridge"):
        "How to enable this app's bridge",
      "Read live process and crash evidence",
      "Check installed Writer models",
      "Open app · generic Accessibility control",
      "Open its Android app settings",
      "Choose another app",
      "Live capabilities & knowledge"
    }:new String[]{
      tracked?"Remove from my Control apps":"Add to my Control apps",
      bridge?(approved?"Revoke native bridge":"Authorize native bridge"):
        "How to enable this app's bridge",
      "Read live process and crash evidence",
      "Open app · generic Accessibility control",
      "Open its Android app settings",
      "Choose another app",
      "Live capabilities & knowledge"
    };
    java.util.function.IntConsumer selectAction=which->{
        if(which==0){
          if(markTrackedApp(pkg,!tracked))
            toast(tracked?"Removed from Control shortcuts":
              "Added to Control shortcuts (not automatically integrated)");
          else toast("Could not save the app");
          showAppIntegrationActions(pkg,label,bridge,approved);
        }else if(which==1){
          if(!bridge){
            new AlertDialog.Builder(this)
              .setTitle("Asterion partner bridge not installed")
              .setMessage(label+" has no exported "+pkg+
                ".asterion.bridge provider. Update THIS app to a build "+
                "containing the owner-signed v1 bridge, then reopen it "+
                "from Control's app picker. The shortcut already works "+
                "for launching but cannot read its private state.")
              .setPositiveButton("Open app settings",(d,w)->{
                try{startActivity(new Intent(
                  Settings.ACTION_APPLICATION_DETAILS_SETTINGS,
                  Uri.parse("package:"+pkg)));}
                catch(Exception e){toast("Settings unavailable");}
              })
              .setNegativeButton("Back",(d,w)->
                showAppIntegrationActions(pkg,label,false,false)).show();
          }else showLocalBridgeApprovalReview(pkg,label,approved,!library.isEmpty());
        }else if(which==2 || (writer&&which==3)){
          String action=writer&&which==3?"models.status":"diagnostics.summary";
          if(!bridge||!approved){
            new AlertDialog.Builder(this).setTitle("Native integration required")
              .setMessage("This installed app has not exposed and approved "+
                "the Asterion v1 bridge. Control cannot inspect its private "+
                "process or model information without the partner's cooperation.")
              .setPositiveButton("Configure app",(d,w)->
                showAppIntegrationActions(pkg,label,bridge,approved))
              .setNegativeButton("Close",null).show();
          }else showPartnerEvidence(pkg,label,action);
        }else if(which==(writer?4:3)){
          io.execute(()->{
            try{
              JSONObject outcome=AppCatalog.requestLaunch(this,pkg);
              runOnUiThread(()->{
                if(!outcome.optBoolean("intent_dispatched"))
                  toast(outcome.optString("reason","App launch unavailable"));
              });
            }catch(Exception e){
              runOnUiThread(()->toast("App launch rejected"));
            }
          });
        }else if(which==(writer?5:4)){
          try{
            startActivity(new Intent(Settings.ACTION_APPLICATION_DETAILS_SETTINGS,
              Uri.parse("package:"+pkg)));
          }catch(Exception e){toast("Android app settings unavailable");}
        }else if(which==(writer?6:5))showAppBridgeApprovals();
        else if(which==(writer?7:6))showPartnerKnowledge(pkg,label,bridge,approved);
      };
    LinearLayout content=v();pad(content,16,12);
    LinearLayout top=h();android.widget.ImageView logo=new android.widget.ImageView(this);
    try{logo.setImageDrawable(getPackageManager().getApplicationIcon(pkg));}catch(Exception unavailable){logo.setImageDrawable(getPackageManager().getDefaultActivityIcon());}
    top.addView(logo,new LinearLayout.LayoutParams(dp(54),dp(54)));
    LinearLayout words=v();words.setPadding(dp(13),0,0,0);wide(words,t(label,18,DesignSystem.TEXT,true));margin(words,t(pkg,11,DesignSystem.MUTED,false),5);top.addView(words,new LinearLayout.LayoutParams(0,-2,1));wide(content,top);
    margin(content,t(state,13,bridge&&approved?DesignSystem.TEAL:DesignSystem.WARNING,true),12);
    if(!library.isEmpty())margin(content,t(library,13,DesignSystem.WARNING,false),6);
    margin(content,t(tracked?"Saved in Control apps":"Not saved in Control apps",12,DesignSystem.MUTED,false),6);gap(content,12);
    ScrollView scroll=new ScrollView(this);scroll.addView(content);
    AlertDialog dialog=new AlertDialog.Builder(this).setView(scroll).setNegativeButton("Close",null).create();
    if(!library.isEmpty())settingRow(content,"storage","Open Assistant for local files",
      "Work → + New work → Import a text source (UTF-8, up to 8 MiB). To save JSON, open a result and choose Export result. You choose each file.",
      ()->{dialog.dismiss();showPhoneAiWork();});
    if(bridge&&approved)settingRow(content,"activity","Review original request receipts",
      "Open the local exact request journal; choose one status-only provider read. No request is repeated.",()->{
        dialog.dismiss();if(!destroyed&&foregroundActivity()==this)
          ControlPartnerReceiptPanel.show(this,io,()->!destroyed&&foregroundActivity()==this,message->new AlertDialog.Builder(this).setMessage(message).setPositiveButton("Close",null).show(),pkg,label);
      });
    for(int index=0;index<actions.length;index++){
      final int selected=index;
      boolean requiresBridge=index==2||(writer&&index==3)||index==(writer?7:6);
      if(index==1&&!bridge||requiresBridge&&(!bridge||!approved))continue;
      String description=index==0?"Manage this shortcut":index==1?"Local signed bridge permission":requiresBridge?"Read actual authorized partner response":index==(writer?4:3)?"Open the installed application":index==(writer?5:4)?"Open Android settings":"Return to the installed catalog";
      settingRow(content,index==1?"shield":requiresBridge?"activity":index==(writer?4:3)?"arrow":"settings",actions[index],description,()->{
        dialog.dismiss();selectAction.accept(selected);
      });
    }
    dialog.show();fitWorkspace(dialog,640);
  }

  private void showLocalBridgeApprovalReview(String pkg,String label,boolean expectedApproved,boolean nexus){
    if(destroyed||foregroundActivity()!=this)return;
    try{
      PartnerApprovalReview.Review review=AppBridge.reviewLocalApproval(this,pkg);
      if(review.approved()!=expectedApproved){toast("Bridge approval changed. Review it again.");showAppBridgeApprovals();return;}
      if(review.approved()){confirmRetainedBridgeRevocation(review,this::showAppBridgeApprovals);return;}
      var installed=review.installed();var retained=review.retained();
      String prior=retained.exists()?"\n\nPrevious stored signer pin: "+retained.displayPin()+
          "\nAuthorizing replaces that stored approval with the exact current signing identity.":"";
      new AlertDialog.Builder(this).setTitle("Authorize this exact signed app?")
        .setMessage(label+"\n"+installed.packageName()+"\nProvider: "+installed.authority()+
          "\nComponent: "+installed.component()+"\nInstalled version code: "+installed.version()+
          "\nCurrent APK signing certificate SHA-256 set: "+installed.signer()+prior+"\n\n"+
          (nexus?"Supported approved operations can include sending download requests to Nexus.":
            "Only explicitly supported approved partner operations are available; partner and Android permissions still apply.")+
          "\nThe current signer and installed version must still match when you confirm.")
        .setPositiveButton("Authorize",(d,w)->{
          if(destroyed||foregroundActivity()!=this)return;
          try{AppBridge.approveLocally(this,review);toast("Exact signed bridge authorized");}
          catch(Exception changed){toast("Approval not confirmed. Review the current app and stored approval again.");}
          showAppBridgeApprovals();
        }).setNegativeButton("Cancel",null).show();
    }catch(Exception unavailable){
      toast("Current signed provider identity could not be verified. No approval granted.");
      showAppBridgeApprovals();
    }
  }
  private void showRetainedBridgeApprovals(){
    if(destroyed||foregroundActivity()!=this)return;
    OwnerWorkspace page=new OwnerWorkspace(this,"Retained bridge approvals");
    page.add(page.body,page.text("Existing local signing pins only. No partner is contacted. Revocation is available even if an app or its provider is no longer installed.",13,DesignSystem.MUTED,false));
    try{
      var rows=AppBridge.retainedLocalApprovals(this);
      if(rows.isEmpty())page.add(page.body,page.text("No retained bridge approvals.",14,DesignSystem.MUTED,false));
      for(PartnerApprovalReview.Review row:rows){
        String state=row.installed()==null?"Installed provider unavailable":
          row.approved()?"Current signer matches retained approval":"Current signer differs; retained pin is not approved for this signer";
        page.row("shield",row.retained().packageName(),state,()->{
          page.dialog.dismiss();confirmRetainedBridgeRevocation(row,this::showRetainedBridgeApprovals);
        });
      }
    }catch(Exception unavailable){
      page.add(page.body,page.text("Retained approval inventory could not be verified. No policy was changed.",13,DesignSystem.WARNING,false));
    }
    page.topAction("Refresh",()->{page.dialog.dismiss();showRetainedBridgeApprovals();});
    page.show();
  }
  private void confirmRetainedBridgeRevocation(PartnerApprovalReview.Review row,Runnable onReturn){
    if(destroyed||foregroundActivity()!=this||row==null||!row.retained().exists())return;
    PartnerApprovalReview.Retained retained=row.retained();
    String state=row.installed()==null?"Installed provider unavailable; the retained pin can still be removed.":
        row.approved()?"Current installed signer matches this stored pin.":
          "Current installed signer does not match this stored pin.";
    new AlertDialog.Builder(this).setTitle("Revoke retained bridge approval?")
      .setMessage(retained.packageName()+"\nStored signer SHA-256 set: "+retained.displayPin()+"\n"+state+
        "\n\nRemove only this local approval. Future Control bridge calls under it will be denied. No app is uninstalled or contacted; work already executing is not automatically cancelled.")
      .setPositiveButton("Revoke",(d,w)->{
        if(destroyed||foregroundActivity()!=this)return;
        try{AppBridge.revokeLocally(this,retained);toast("Retained bridge approval revoked");}
        catch(Exception changed){toast("Revocation not confirmed. Review current approval again.");}
        onReturn.run();
      }).setNegativeButton("Cancel",(d,w)->onReturn.run()).show();
  }

  private void showPartnerKnowledge(String pkg,String label,boolean bridge,boolean approved){
    if(!bridge||!approved){
      new AlertDialog.Builder(this).setTitle(label+" · Knowledge pack unavailable")
        .setMessage(partnerMessage(pkg,null,"The installed partner must publish a signed capability pack and receive local approval. A shortcut or authorization alone does not establish a working integration."))
        .setPositiveButton("Configure",(d,w)->showAppIntegrationActions(pkg,label,bridge,approved))
        .setNegativeButton("Close",null).show();return;
    }
    io.execute(()->{
      JSONObject observed=null;
      try{observed=AppBridge.capabilities(this,pkg);}catch(Exception unavailable){}
      final JSONObject data=observed;
      runOnUiThread(()->{
        if(destroyed)return;
        if(data==null||!data.optBoolean("ok")){
          new AlertDialog.Builder(this).setTitle(label+" · Live pack unavailable")
            .setMessage(partnerMessage(pkg,data,data==null?"No signed capability response.":data.optString("reason","No supported pack.")))
            .setPositiveButton("Close",null).show();return;
        }
        LinearLayout panel=v();pad(panel,16,10);
        wide(panel,t("Installed "+data.optString("installed_version","unknown")+" · Pack v"+data.optInt("pack_version"),17,DesignSystem.TEXT,true));
        wide(panel,t("Observed from the locally authorized signed provider. Published metadata is not proof of executed workflows.",12,DesignSystem.MUTED,false));gap(panel,12);
        String library=nexusLibraryNotice(pkg,data);
        if(!library.isEmpty()){wide(panel,t(library,13,DesignSystem.WARNING,true));gap(panel,12);}
        // The signed registry exposes actual owner operations before technical
        // inventory. Selecting this view does not read the granted folder yet.
        if(RounderInventoryContract.PACKAGE.equals(pkg)&&Boolean.TRUE.equals(data.opt("owner_approved")))
          settingRow(panel,"storage","Open an original document in Rounder","Select one local PDF, Office, EPUB or text file. Review before sharing read access.",originalRounderDocument::begin);
        if(RounderInventoryWorkspace.supports(data))
          settingRow(panel,"storage","Review granted Rounder inventory","Read only the original folder metadata grant; no files are opened.",()->{
            if(!destroyed&&foregroundActivity()==this)RounderInventoryWorkspace.show(this,io,data);
          });
        showPartnerActions(panel,data);
        JSONArray knowledge=data.optJSONArray("knowledge");
        for(String category:new String[]{"mode","model","limit","known_issue","data_format","owner_change"}){
          gap(panel,10);wide(panel,t(category.replace('_',' '),15,DesignSystem.TEXT,true));
          boolean has=false;
          if(knowledge!=null)for(int i=0;i<knowledge.length();i++){
            JSONObject row=knowledge.optJSONObject(i);
            if(row!=null&&category.equals(row.optString("category"))){
              has=true;wide(panel,t(row.optString("id")+" · "+row.optString("description"),13,DesignSystem.TEXT,false));
            }
          }
          if(!has)wide(panel,t("Not published by this installed partner version.",12,DesignSystem.MUTED,false));
        }
        ScrollView scroll=new ScrollView(this);scroll.addView(panel);
        new AlertDialog.Builder(this).setTitle(label+" · Capability registry").setView(scroll)
          .setPositiveButton("Close",null).setNeutralButton("Refresh",(d,w)->showPartnerKnowledge(pkg,label,bridge,approved)).show();
      });
    });
  }

  private void showPartnerActions(LinearLayout panel,JSONObject data){
    // Binder v1 carries the name only. Check it against the entire vetted
    // inventory, not just other actions with the same intent or module.
    java.util.ArrayList<String> rows=new java.util.ArrayList<>();
    boolean ambiguous=false;
    try{
      JSONArray actions=data.getJSONArray("actions");
      for(int i=0;i<actions.length();i++){
        JSONObject row=actions.getJSONObject(i);
        String name=row.getString("name");
        if(!AppBridge.uniqueAction(actions,name)){ambiguous=true;continue;}
        String module=row.optString("module","");
        rows.add(name+" · "+row.getString("intent")+(module.isEmpty()?"":" · "+module));
      }
    }catch(Exception incomplete){
      wide(panel,t("Action inventory unavailable.",13,DesignSystem.WARNING,false));return;
    }
    wide(panel,t("Advertised actions · "+rows.size(),15,DesignSystem.TEXT,true));
    for(String row:rows)wide(panel,t(row,13,DesignSystem.TEXT,false));
    // The existing one-use partner bridge can actually execute an explicitly
    // reviewed signed typed observation; specialized grants stay elsewhere.
    try{JSONArray actions=data.getJSONArray("actions");for(int i=0;i<actions.length();i++){JSONObject action=actions.getJSONObject(i);if(ControlPartnerActionPanel.eligible(data,action)){
      settingRow(panel,"info","Use "+action.getString("name"),"Review exact typed inputs and one original partner receipt.",()->{if(!destroyed&&foregroundActivity()==this)ControlPartnerActionPanel.show(this,io,()->!destroyed&&foregroundActivity()==this,message->new AlertDialog.Builder(this).setMessage(message).setPositiveButton("Close",null).show(),data,action);});
    }}}catch(Exception unavailable){/* keep original verified inventory */}
    if(ambiguous)wide(panel,t("Some entries are hidden because they share the same action name. Control cannot choose between them.",13,DesignSystem.WARNING,false));
  }

  // The outbound v1 approval never confers a Library grant. This is a local
  // channel limit, not a claim about Nexus availability on another route.
  private static String nexusLibraryNotice(String pkg,JSONObject report){
    if(!BrowserDownloadContract.NEXUS.equals(pkg))return "";
    if(report!=null){
      JSONObject scope=report.optJSONObject("nexus_library_access");
      if(!pkg.equals(report.opt("package"))||scope==null||
          !AppBridge.NEXUS_LIBRARY_CONTRACT.equals(scope.opt("contract"))||
          !Boolean.FALSE.equals(scope.opt("read_granted_by_bridge"))||
          !Boolean.FALSE.equals(scope.opt("write_granted_by_bridge")))
        return "Nexus Library: no read or write access verified. Bridge approval alone is not a Library grant.";
    }
    return "Nexus Library is unavailable through this bridge. Approval does not let Control read originals or write to project collections.";
  }
  private static String partnerMessage(String pkg,JSONObject report,String message){
    String notice=nexusLibraryNotice(pkg,report);
    return notice.isEmpty()?message:message+"\n\n"+notice;
  }

  private void showPartnerEvidence(String pkg,String label,String action){
    if(!"diagnostics.summary".equals(action)&&!"models.status".equals(action))
      return;
    io.execute(()->{
      String display;
      try{
        JSONObject request=new JSONObject()
          .put("package",pkg)
          .put("action",action)
          .put("request_id",java.util.UUID.randomUUID().toString())
          .put("payload",new JSONObject());
        JSONObject response=AppBridge.invoke(this,request);
        JSONObject result=response.optJSONObject("result");
        JSONObject evidence=result==null?null:result.optJSONObject("evidence");
        if(!response.optBoolean("ok")||evidence==null)
          throw new IllegalStateException(response.optString("status","unavailable"));
        StringBuilder report=new StringBuilder();
        if("models.status".equals(action)){
          int count=evidence.optInt("installed_gguf_count",0);
          report.append("Completed GGUF model files: ").append(count)
            .append("\nTotal model bytes: ")
            .append(evidence.optLong("installed_bytes",0))
            .append("\n\n");
          org.json.JSONArray models=evidence.optJSONArray("models");
          if(models!=null)for(int i=0;i<Math.min(models.length(),12);i++){
            JSONObject model=models.optJSONObject(i);
            if(model!=null)report.append("• ")
              .append(model.optString("name","unknown"))
              .append(" · ").append(model.optLong("bytes",0))
              .append(" bytes\n");
          }
          report.append("\nThese are verified completed files in Writer's "+
            "private model directory. Control has not loaded or "+
            "benchmarked them, and cannot infer with them until "+
            "an explicit approved inference bridge exists.");
        }else{
          report.append("Live native bridge response: YES")
            .append("\nVersion: ").append(evidence.optString("version_name","unknown"))
            .append("\nApp process memory (PSS): ")
            .append(evidence.optInt("process_pss_kb",0)).append(" KiB")
            .append("\nApp process heap used: ")
            .append(evidence.optLong("process_heap_used_bytes",0)).append(" bytes");
          org.json.JSONArray exits=evidence.optJSONArray("android_historical_exits");
          report.append("\n\nAndroid process exits in history: ")
            .append(exits==null?0:exits.length());
          if(exits!=null)for(int i=0;i<Math.min(exits.length(),8);i++){
            JSONObject exit=exits.optJSONObject(i);
            if(exit==null)continue;
            report.append("\n• ")
              .append(localExitMeaning(exit.optInt("reason_code",-1)));
            long timestamp=exit.optLong("timestamp_ms",0);
            if(timestamp>0)report.append(" · ").append(
              android.text.format.DateFormat.format(
                "dd MMM HH:mm",new java.util.Date(timestamp)));
          }
          JSONObject video=evidence.optJSONObject("videoflow");
          if(video!=null){
            report.append("\n\nVideoFlow persisted queue snapshot");
            if(video.optBoolean("stored_queue_counts_verified")){
              JSONObject counts=video.optJSONObject("counts");
              report.append("\nQueued: ").append(counts==null?0:counts.optInt("queued",0))
                .append(" · Running in DB: ")
                .append(counts==null?0:counts.optInt("running",0))
                .append("\nDone: ").append(counts==null?0:counts.optInt("done",0))
                .append(" · Failed: ").append(counts==null?0:counts.optInt("error",0));
              org.json.JSONArray failed=video.optJSONArray("recent_failed_items");
              if(failed!=null&&failed.length()>0){
                report.append("\nRecent failures (sanitized):");
                for(int n=0;n<Math.min(failed.length(),8);n++){
                  JSONObject f=failed.optJSONObject(n);
                  if(f==null)continue;
                  report.append("\n• Item ").append(f.optLong("item_id"))
                    .append(": ").append(
                      f.optString("error_category","unclassified"));
                }
              }
              report.append("\nStored running/queued states may be stale. "+
                "The actual worker count is not verified by this snapshot.");
            }else report.append("\nVideoFlow database has no verified queue "+
              "snapshot. This does not mean there are no downloads.");
          }
          JSONObject work=evidence.optJSONObject("workmanager");
          if(work!=null){
            report.append("\n\nAndroid WorkManager history");
            if(work.optBoolean("stored_work_counts_verified")){
              JSONObject counts=work.optJSONObject("counts");
              if(counts!=null)for(String key:new String[]{
                "enqueued","running_in_stored_db","succeeded",
                "failed","blocked","cancelled"}){
                if(counts.has(key))
                  report.append("\n• ").append(key.replace('_',' '))
                    .append(": ").append(counts.optInt(key));
              }
              report.append("\nThese include all background WorkManager tasks, "+
                "not only AI or generation jobs. Live execution is unverified.");
            }else report.append("\nNo verified WorkManager history is available.");
          }
          if(video==null&&work==null)
            report.append("\n\nEngine request/queue telemetry is not yet "+
              "exposed by this partner version.");
          report.append("\nThis is real process evidence, not a diagnosis "+
            "of model quality or third-party sites.");
        }
        display=report.toString();
      }catch(Exception exc){
        display="Unable to inspect "+label+": "+
          exc.getClass().getSimpleName()+
          ". No result is fabricated. Verify the updated partner "+
          "app is installed and approved.";
      }
      final String report=display;
      runOnUiThread(()->{
        if(destroyed)return;
        new AlertDialog.Builder(this)
          .setTitle("models.status".equals(action)?
            label+" · Installed models":label+" · Live diagnostics")
          .setMessage(report)
          .setPositiveButton("Close",null).show();
      });
    });
  }

  private void showMyAddedApps(){
    java.util.Set<String> saved=trackedApps();
    java.util.Map<String,String> installed=AppCatalog.launchable(this);
    java.util.List<String> packages=new ArrayList<>();
    java.util.List<String> labels=new ArrayList<>();
    for(String pkg:saved){
      if(installed.containsKey(pkg)){
        packages.add(pkg);labels.add(installed.get(pkg));
      }
    }
    if(packages.isEmpty()){
      new AlertDialog.Builder(this).setTitle("My Control apps")
        .setMessage("No app shortcuts have been added yet. "+
          "Choose an installed app and tap Add to my Control apps.")
        .setPositiveButton("Browse apps",(d,w)->showAppBridgeApprovals())
        .setNegativeButton("Close",null).show();
      return;
    }
    new AlertDialog.Builder(this).setTitle("My Control apps")
      .setItems(labels.toArray(new String[0]),(d,index)->{
        String pkg=packages.get(index);
        io.execute(()->{
          boolean bridge=false,approved=false;
          try{
            org.json.JSONArray apps=AppBridge.list(this).getJSONArray("apps");
            for(int i=0;i<apps.length();i++){
              JSONObject entry=apps.getJSONObject(i);
              if(pkg.equals(entry.optString("package"))){
                bridge=true;approved=entry.optBoolean("approved");break;
              }
            }
          }catch(Exception ignored){}
          final boolean b=bridge,a=approved;
          runOnUiThread(()->showAppIntegrationActions(pkg,installed.get(pkg),b,a));
        });
      })
      .setPositiveButton("Browse installed apps",(d,w)->showAppBridgeApprovals())
      .setNegativeButton("Close",null).show();
  }

  private void enableCheckpointContinuation(){
    new AlertDialog.Builder(this).setTitle("Enable ChatGPT continuation")
      .setMessage("Asterion Control may send a saved continuation checkpoint in the ChatGPT Android app when you open ChatGPT. This uses your existing app access and is not an API subscription. It never erases an existing draft. You can pause it here at any time.")
      .setPositiveButton("Enable", (dialog,which)->{
        try { ContinuationLedger.get(this).configure(true);
          toast("Checkpoint continuation enabled"); }
        catch(Exception e){toast("Checkpoint setting could not be saved");}
      }).setNegativeButton("Cancel",null).show();
  }
  private void pauseCheckpointContinuation(){
    try { ContinuationLedger.get(this).configure(false);
      toast("Checkpoint continuation paused"); }
    catch(Exception e){toast("Checkpoint setting could not be saved");}
  }
  private void openChatGptCheckpoint(){
    try {
      JSONObject state=ContinuationLedger.get(this).status();
      if(!state.optBoolean("enabled") || !"queued".equals(state.optString("state"))){
        toast("Enable continuation and queue a checkpoint first");return;
      }
      ControlAccessibilityService access=ControlAccessibilityService.active;
      if(access==null){
        toast("Cannot restore existing ChatGPT task without Accessibility");return;
      }
      JSONObject restore=access.requestChatForeground();
      if(restore.optBoolean("already_foreground",false))
        toast("Existing ChatGPT task foreground; checkpoint still queued");
      else if(restore.optBoolean("requested",false))
        toast("Returning to existing ChatGPT conversation; delivery not verified");
      else toast("Existing ChatGPT task not verified; checkpoint remains queued. "+
        restore.optString("reason",""));
    }catch(Exception e){toast("Cannot open ChatGPT checkpoint");}
  }
  private void showBatterySetup(){
    new AlertDialog.Builder(this).setTitle("Keep Asterion Control active")
      .setMessage("For long unattended tests on Samsung: select Battery > Unrestricted for Asterion Control, and remove it from Sleeping/Deep sleeping apps. Android may still require screen-sharing permission again if capture is stopped.")
      .setPositiveButton("Open app settings",(dialog,which)->{
        try{Intent details=new Intent(Settings.ACTION_APPLICATION_DETAILS_SETTINGS,
          Uri.parse("package:"+getPackageName()));startActivity(details);}
        catch(Exception e){toast("Open Android Settings > Apps > Asterion Control > Battery");}
      }).setNegativeButton("Cancel",null).show();
  }
  @Override protected void onResume(){
    super.onResume();
    remoteHostResumed=true;updateEmbeddedScreenVisibility();
    visibleActivity = new java.lang.ref.WeakReference<>(this);
    originalRounderDocument.resume();
    resumeApprovedVpn();
    // Restore approved local reminder deadlines even when the owner has
    // deliberately stopped remote Control access.
    try{io.execute(()->ReminderAlarmReceiver.restore(getApplicationContext()));}
    catch(java.util.concurrent.RejectedExecutionException ignored){}
    // Never enable the microphone just because Android permission was granted.
    // A one-time migration clears legacy automatic listening; only an explicit
    // owner opt-in may start persistent wake-phrase monitoring.
    VoiceDialogueService.migrateMusicSafePreferences(this);
    if(checkSelfPermission(Manifest.permission.RECORD_AUDIO)==PackageManager.PERMISSION_GRANTED){
      VoiceDialogueService.ensureOwnerRequestedAlwaysOn(this);
      handler.postDelayed(()->{
        if(VoiceDialogueService.active!=null){
          android.app.NotificationManager nm=getSystemService(android.app.NotificationManager.class);
          if(nm!=null)nm.cancel(RestoreReceiver.VOICE_RECOVERY_NOTIFICATION);
        }
      },1800L);
    }
    if(prefs!=null&&!destroyed&&getSharedPreferences("agent",MODE_PRIVATE)
       .getBoolean(AgentService.PREF_REMOTE_ENABLED,false)){
      if(!AgentService.running)startAgent();
      if(!prefs.getString("url","").isEmpty()&&!prefs.getString("token","").isEmpty()){
        recheckPausedTransfer();
        handler.postDelayed(()->{if(!destroyed&&AgentService.running)registerPhone();},1400);
      }
    }
  }
  @Override public void onRequestPermissionsResult(int request,String[] permissions,int[] results){super.onRequestPermissionsResult(request,permissions,results);
    if(request==HUB_MICROPHONE_REQUEST||request==HUB_NOTIFICATION_REQUEST){
      // The result may already be obsolete when this activity regains focus.
      if(request==HUB_MICROPHONE_REQUEST)toast("Microphone: "+hubMicrophone().label);
      else toast(results.length>0&&results[0]==PackageManager.PERMISSION_GRANTED?
          "Notifications permission granted":"Notifications permission not granted");
      // A permission granted in this hub must NEVER start voice listening
      // or auto-enable a background service.
      handler.post(this::showPermissionsHub);
      return;
    }
    if(request==MANUAL_TALK_PERMISSION_REQUEST){
      if(results.length>0&&results[0]==PackageManager.PERMISSION_GRANTED)startManualTalk();
      else toast("Manual Talk not started: microphone permission was not granted.");
      return;
    }
    if(request==MICROPHONE_REQUEST){
      if(results.length>0&&results[0]==PackageManager.PERMISSION_GRANTED){
        if(runVoiceTestAfterPermission){runVoiceTestAfterPermission=false;testVoiceDialogue();}
        else startVoiceQuestions();
      }else{
        runVoiceTestAfterPermission=false;
        if(voiceTestStatus!=null)
          voiceTestStatus.setText("Voice test blocked: Android microphone permission denied");
        new AlertDialog.Builder(this).setTitle("Microphone permission required")
          .setMessage("Android did not grant microphone access. The speaker can run separately, but no spoken answer can be captured until microphone access is granted.")
          .setPositiveButton("App permissions",(dialog,which)->{
            startActivity(new Intent(Settings.ACTION_APPLICATION_DETAILS_SETTINGS,
              Uri.parse("package:"+getPackageName())));
          }).setNegativeButton("Close",null).show();
      }
      return;
    }
    if(request==NOTIFICATION_REQUEST)updateHealth();
  }
  private void beginCapture(){
    try{
      MediaProjectionManager p=(MediaProjectionManager)getSystemService(Context.MEDIA_PROJECTION_SERVICE);
      // The remote touchscreen needs coordinates in the actual display,
      // not a letterboxed app-only projection. Android still presents
      // its normal consent dialog and can decline or restrict sharing.
      Intent consent=Build.VERSION.SDK_INT>=34?
        p.createScreenCaptureIntent(android.media.projection.MediaProjectionConfig.createConfigForDefaultDisplay()):
        p.createScreenCaptureIntent();
      startActivityForResult(consent,CAPTURE_REQUEST);
    }catch(Exception e){
      toast("Screen capture not available");
      if(returnToPermissionHubAfterCapture){returnToPermissionHubAfterCapture=false;handler.post(this::showPermissionsHub);}
    }
  }
  @Override protected void onActivityResult(int request,int code,Intent data){super.onActivityResult(request,code,data);
    if(request==RounderOriginalDocumentWorkspace.REQUEST){originalRounderDocument.result(code,data);return;}
    if(ControlIncidentSnapshotExport.request(request)){receiveIncidentExport(request,code,data);return;}
    if(request==ACCOUNT_FREE_ROUTE_REQUEST){if(code==RESULT_OK)enableAccountFreeProtection();else{toast("Android network permission was not granted.");showVpnDetails();}return;}
    if(request==HUB_SETTINGS_REQUEST){
      handler.post(this::showPermissionsHub);
      return;
    }
    if(request==CAPTURE_REQUEST){
      if(code==RESULT_OK&&data!=null){
        try{Intent i=new Intent(this,CaptureService.class);i.putExtra("result",code);
          i.putExtra("data",data);startForegroundService(i);
          handler.postDelayed(this::updateHealth,450);
        }catch(Exception e){
          ConnectionDiagnostics.failure(this,"capture_launch_failed",
            "Android could not start screen sharing: "+e.getClass().getSimpleName());
          toast("Screen share could not start");
        }
      }else{
        ConnectionDiagnostics.failure(this,"capture_permission_denied",
          "Screen sharing authorization was not granted by Android");
      }
      handler.postDelayed(this::updateConnectionIssue,500);
      if(returnToPermissionHubAfterCapture){
        returnToPermissionHubAfterCapture=false;handler.postDelayed(this::showPermissionsHub,700);
      }
    }
    if(request==PHONE_EXPORT_REQUEST){
      if(code==RESULT_OK&&data!=null)preparePhoneExports(data);
      return;
    }
    if(request==PHONE_FOLDER_EXPORT_REQUEST){
      if(code==RESULT_OK&&data!=null&&data.getData()!=null)prepareSelectedFolder(data.getData());
      return;
    }
    if(request==PHONE_FOLDER_BUNDLE_REQUEST){
      pendingFolderBundle=code==RESULT_OK&&data!=null?data.getData():null;
      if(pendingFolderBundle!=null&&localFolderReady())launchFolderTree(PHONE_FOLDER_RESTORE_REQUEST,true);
      else pendingFolderBundle=null;
      return;
    }
    if(request==PHONE_FOLDER_RESTORE_REQUEST){
      Uri source=pendingFolderBundle;pendingFolderBundle=null;
      if(source!=null&&code==RESULT_OK&&data!=null&&data.getData()!=null)
        restoreSelectedFolder(source,data.getData());
      return;
    }
    if(request==VPN_PROVIDER_ENROLLMENT_REQUEST){
      if(code==RESULT_OK&&data!=null){
        String config=data.getStringExtra("provider_configuration");
        String country=data.getStringExtra("provider_country");
        data.removeExtra("provider_configuration");
        handler.post(()->{
          if(destroyed||foregroundActivity()!=this)return;
          try{
            if(!vpnRouteStillFree())throw new IllegalStateException("VPN already active");
            ControlPrivateVpn.importProviderDocument(this,config,country);
            beginDefaultRegionalExit();
          }catch(Exception rejected){toast("The provider configuration was not accepted. No VPN was started.");showVpnDetails();}
        });
      }else showVpnDetails();
      return;
    }
    if(request==VPN_PROVIDER_DOCUMENT_REQUEST){
      String country=pendingProviderCountry;pendingProviderCountry="";
      if(code==RESULT_OK&&data!=null)importVpnProviderDocument(data.getData(),country);
      else showVpnDetails();
      return;
    }
    if(request==VPN_REQUEST){
      if(!pendingVpnKeepLan)return;
      if(destroyed||pendingExitProfile.isEmpty()){clearPendingExitCheck();return;}
      pendingVpnKeepLan=false;
      if(code!=RESULT_OK){
        clearPendingExitCheck();toast("VPN permission declined. Your connection is unchanged.");return;
      }
      pendingVpnApproved=true;
      resumeApprovedVpn();
    }
  }
  private void registerPhone(){
    AgentService.refreshPairedAddress();
  }

  /** Initial exchange follows only an explicit, successful Windows pairing on this network. */
  private void registerNewPhone(String origin,String windowsToken,Network authorizedNetwork){
    if(authorizedNetwork==null)return;
    io.execute(()->{
      ConnectivityManager cm=getSystemService(ConnectivityManager.class);
      if(!AgentService.running||!authorizedNetwork.equals(cm.getActiveNetwork())||
         !origin.equals(prefs.getString("url",""))||!windowsToken.equals(prefs.getString("token","")))return;
      HttpURLConnection connection=null;
      try{
        String ip=localIpForPeer(origin);
        if("Unavailable".equals(ip))throw new java.io.IOException("No private route");
        if(!authorizedNetwork.equals(cm.getActiveNetwork()))return;
        connection=(HttpURLConnection)authorizedNetwork.openConnection(
          new URL(origin+"/api/v1/phone/register"),java.net.Proxy.NO_PROXY);
        connection.setInstanceFollowRedirects(false);
        connection.setConnectTimeout(3500);connection.setReadTimeout(6000);
        connection.setRequestMethod("POST");connection.setDoOutput(true);
        connection.setRequestProperty("Authorization","Bearer "+windowsToken);
        connection.setRequestProperty("Content-Type","application/json");
        JSONObject body=new JSONObject().put("base_url","http://"+ip+":"+AgentService.PORT)
          .put("token",AgentService.token(this)).put("device",Build.MODEL);
        try(OutputStream out=connection.getOutputStream()){out.write(body.toString().getBytes(StandardCharsets.UTF_8));}
        if(connection.getResponseCode()!=200)throw new java.io.IOException("Registration rejected");
        runOnUiThread(()->{if(!destroyed){setPairingFeedback("Phone registration accepted by Windows · testing live reachability");checkHost();}});
      }catch(Exception e){
        ConnectionDiagnostics.failure(this,"initial_registration","Windows could not verify the new phone registration");
        runOnUiThread(()->{if(!destroyed)setPairingFeedback("Windows pairing saved. Phone registration is unverified.");});
      }finally{if(connection!=null)connection.disconnect();}
    });
  }
  /** Select the phone address Windows can actually reach, not an arbitrary VPN/cellular interface. */
  private String localIpForPeer(String host){
    try{
      if(ControlPrivateVpn.requiresNativeWindowsRoute()||!ControlPrivateVpn.pairedLanStillValid(this))return "Unavailable";
      URL u=new URL(host);
      int port=u.getPort()<0?u.getDefaultPort():u.getPort();
      try(Socket sock=new Socket()){
        sock.connect(new InetSocketAddress(u.getHost(),port),1800);
        java.net.InetAddress addr=sock.getLocalAddress();
        if(VpnRouteScope.pairedPrivateHost(addr.getAddress()))
          return addr.getAddress().length==16?"["+addr.getHostAddress()+"]":addr.getHostAddress();
      }
    }catch(Exception ignored){}
    // Never register a guessed VPN/tunnel or unrelated interface address.
    return "Unavailable";
  }
  private static boolean sameOrigin(String a,String b){try{URL u=new URL(a),v=new URL(b);int p=u.getPort()<0?u.getDefaultPort():u.getPort();int q=v.getPort()<0?v.getDefaultPort():v.getPort();return u.getProtocol().equals(v.getProtocol())&&u.getHost().equalsIgnoreCase(v.getHost())&&p==q;}catch(Exception ex){return false;}}
  private static String ipAddress(){try{for(NetworkInterface n:Collections.list(NetworkInterface.getNetworkInterfaces())){if(!n.isUp()||n.isLoopback())continue;for(java.net.InetAddress a:Collections.list(n.getInetAddresses())){if(a instanceof Inet4Address&&!a.isLoopbackAddress()&&a.isSiteLocalAddress())return a.getHostAddress();}}}catch(Exception ignored){}return "Unavailable";}
  @Override public void onBackPressed(){if(currentTab==1&&web!=null&&web.canGoBack())web.goBack();else if(currentTab!=0)show(0);else super.onBackPressed();}
  @Override public Object onRetainNonConfigurationInstance(){
    // Retain the reviewed immutable bytes in memory across rotation while
    // the owner chooses a destination; never put the actual evidence into
    // the Bundle. Process death requires a new review, not a stale write.
    IncidentDestination retainedIncident=incidentDestination;incidentDestination=null;return retainedIncident;
  }
  @Override protected void onSaveInstanceState(Bundle out){
    out.putInt("incident_export_request_floor",ControlIncidentSnapshotExport.floor());
    out.putString("pending_vpn_provider_country",pendingProviderCountry);
    out.putBoolean("pending_vpn_keep_lan",pendingVpnKeepLan);
    out.putString("pending_vpn_exit_profile",pendingExitProfile);
    out.putString("pending_vpn_exit_country",pendingExitCountry);
    out.putString("pending_vpn_direct_country",pendingDirectCountry);
    out.putLong("pending_vpn_exit_epoch",pendingDirectExitEpoch);
    out.putBoolean("pending_vpn_no_baseline",pendingProviderWithoutBaseline);
    if(pendingFolderBundle!=null)out.putString("pending_folder_bundle",pendingFolderBundle.toString());
    if(fileTransferWorkspace!=null&&fileTransferWorkspace.dialog.isShowing())
      out.putBoolean("file_transfer_workspace_visible",true);
    if(transferWindow!=null&&activeTransferId!=null&&retainedReadAllowed(activeTransferId)){
      byte[] evidence=transferWindow.checkpoint(prefs.getString("last_transfer_id",""));
      if(evidence!=null)out.putByteArray(TRANSFER_EVIDENCE,evidence);
    }
    super.onSaveInstanceState(out);
  }
  @Override protected void onPause(){
    originalRounderDocument.pause();
    closeWindowsFilePreview();
    closeWindowsFileSearch();
    closeWindowsSystemInventory();
    if(permissionHub!=null)permissionHub.dialog.dismiss();
    remoteHostResumed=false;updateEmbeddedScreenVisibility();
    if(visibleActivity.get()==this)visibleActivity = new java.lang.ref.WeakReference<>(null);
    super.onPause();
  }
  @Override protected void onDestroy(){destroyed=true;originalRounderDocument.close();
    closeWindowsFilePreview();
    closeWindowsFileSearch();
    closeWindowsSystemInventory();
    if(incidentDestination!=null){incidentDestination.snapshot().wipe();incidentDestination=null;}
    if(fileTransferWorkspace!=null)fileTransferWorkspace.dialog.dismiss();
    if(prefs!=null)prefs.unregisterOnSharedPreferenceChangeListener(hostPairingChanged);
    handler.removeCallbacks(ticker);io.shutdownNow();healthIo.shutdownNow();vpnObservationIo.shutdownNow();remoteLoadedToken="";if(web!=null){web.destroy();}super.onDestroy();}
  @Override protected void onNewIntent(Intent intent){
    super.onNewIntent(intent);setIntent(intent);
    if(intent.getBooleanExtra("open_schedules",false))handler.post(()->AssistantScheduleUi.show(this));
    if(intent.getBooleanExtra("open_public_ip_settings",false))handler.post(this::showVpnDetails);
  }

}
