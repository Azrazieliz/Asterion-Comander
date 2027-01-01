package com.asterion.control;

import android.app.ActivityManager;
import android.app.Notification;
import android.app.NotificationChannel;
import android.app.NotificationManager;
import android.app.PendingIntent;
import android.app.Service;
import android.content.Context;
import android.content.Intent;
import android.content.IntentFilter;
import android.content.SharedPreferences;
import android.content.pm.ServiceInfo;
import android.os.BatteryManager;
import android.os.Build;
import android.os.IBinder;
import android.os.PowerManager;
import android.os.StatFs;
import android.util.DisplayMetrics;
import android.view.WindowManager;
import org.json.JSONObject;
import org.json.JSONArray;
import java.io.BufferedInputStream;
import java.io.BufferedOutputStream;
import java.io.ByteArrayOutputStream;
import java.io.InputStream;
import java.io.OutputStream;
import java.net.ServerSocket;
import java.net.Socket;
import java.nio.charset.StandardCharsets;
import java.security.SecureRandom;
import java.util.Base64;
import java.util.concurrent.ExecutorService;
import java.util.concurrent.Executors;

/** User-started LAN agent: bounded HTTP, bearer authentication, explicit foreground status. */
public final class AgentService extends Service {
  public static final int PORT = 8973;
  public static volatile boolean running = false;
  public static volatile boolean listenerReady = false;
  private volatile boolean alive = false;
  private final java.util.concurrent.atomic.AtomicLong remoteAuthorityRevision=new java.util.concurrent.atomic.AtomicLong();
  long remoteAuthorityRevision(){return remoteAuthorityRevision.get();}
  private volatile ServerSocket server;
  private static volatile AgentService listenerOwner;
  private Thread acceptThread;
  private final java.util.concurrent.ThreadPoolExecutor clients=new java.util.concurrent.ThreadPoolExecutor(
      6,6,0L,java.util.concurrent.TimeUnit.MILLISECONDS,
      new java.util.concurrent.ArrayBlockingQueue<>(8),
      new java.util.concurrent.ThreadPoolExecutor.AbortPolicy());
  private final java.util.Set<Socket> openClients=java.util.concurrent.ConcurrentHashMap.newKeySet();
  // Continuous native screen-sharing sessions cannot exhaust command workers.
  private final java.util.concurrent.atomic.AtomicInteger liveStreamClients=
      new java.util.concurrent.atomic.AtomicInteger(0);
  // These are actual admitted output sockets, not capture grants. Each
  // lease belongs to exactly one existing MediaProjection session and service.
  private static final java.util.concurrent.ConcurrentHashMap<Socket,ScreenOutputLease> screenOutputs=
      new java.util.concurrent.ConcurrentHashMap<>();
  private static final class ScreenOutputLease {
    final AgentService owner;
    final Socket socket;
    final long session;
    final String auth,path;
    volatile long writingSince=-1L;
    ScreenOutputLease(AgentService owner,Socket socket,long session,String auth,String path){
      this.owner=owner;this.socket=socket;this.session=session;this.auth=auth;this.path=path;
    }
    boolean current(){
      try{
        return session>0&&session==CaptureService.activeSession()&&!socket.isClosed()&&
            owner.requestAuthorized(auth,"GET",path);
      }catch(RuntimeException unavailable){return false;}
    }
    void close(){try{socket.close();}catch(java.io.IOException ignored){}}
    void beginWrite()throws java.io.IOException{
      writingSince=android.os.SystemClock.elapsedRealtime();
      if(!current()){close();throw new java.io.IOException("Screen sharing consent changed");}
    }
    void endWrite(){writingSince=-1L;}
    boolean stalled(long now){
      long start=writingSince;return start>=0L&&now-start>2500L;
    }
  }
  private ScreenOutputLease admitScreenOutput(Socket socket,long session,String auth,String path)throws java.io.IOException{
    ScreenOutputLease lease=new ScreenOutputLease(this,socket,session,auth,path);
    if(!lease.current())throw new java.io.IOException("Screen sharing consent changed");
    screenOutputs.put(socket,lease);
    // Revocation can happen between the first check and registration.
    if(!lease.current()){screenOutputs.remove(socket,lease);lease.close();throw new java.io.IOException("Screen sharing consent changed");}
    return lease;
  }
  private void watchdogScreenOutputs(){
    long now=android.os.SystemClock.elapsedRealtime();
    for(ScreenOutputLease lease:screenOutputs.values()){
      if(lease.owner==this&&(!lease.current()||lease.stalled(now)))lease.close();
    }
  }
  // A restored journal and its publisher have one process owner, even if
  // Android recreates this foreground service before a pending publication
  // settles. A process restart still performs the normal durable recovery.
  private static final Object TRANSFER_RECOVERY_LOCK=new Object();
  private static TransferStore processTransferStore;
  private volatile TransferStore transfers;
  private volatile ContinuationLedger continuation;
  private volatile ContinuationCycle cycles;
  private volatile boolean stopping,runtimeRegistered;
  private boolean loggedStartup;
  private boolean transportInfrastructureStarted;
  private final java.util.concurrent.ScheduledExecutorService durableRecovery=java.util.concurrent.Executors.newSingleThreadScheduledExecutor();
  private final java.util.concurrent.atomic.AtomicBoolean recoveryScheduled=new java.util.concurrent.atomic.AtomicBoolean();
  static final class SubsystemRecoveringException extends IllegalStateException {
    SubsystemRecoveringException(){super("Phone service recovering authorized durable state");}
  }
  TransferStore transferStore(){
    if(!ownsAuthorizedService())throw new SecurityException("Original phone service authorization changed");
    TransferStore ready=transfers;if(ready==null)throw new SubsystemRecoveringException();return ready;
  }
  ContinuationLedger continuationStore(){
    if(!ownsAuthorizedService())throw new SecurityException("Original phone service authorization changed");
    ContinuationLedger ready=continuation;if(ready==null)throw new SubsystemRecoveringException();return ready;
  }
  boolean ownsAuthorizedService(){
    return !stopping&&listenerOwner==this&&getSharedPreferences("agent",MODE_PRIVATE).getBoolean(PREF_REMOTE_ENABLED,false);
  }
  private TransferStore restoreProcessTransfers(){
    synchronized(TRANSFER_RECOVERY_LOCK){
      if(!ownsAuthorizedService())throw new SubsystemRecoveringException();
      if(processTransferStore==null)processTransferStore=new TransferStore(getApplicationContext());
      return processTransferStore;
    }
  }
  JSONObject recoveryStatus()throws Exception{
    boolean current=ownsAuthorizedService();
    return new JSONObject().put("transport_service_running",current&&running).put("lan_listener_ready",current&&listenerReady)
      .put("transfer_journal_loaded",current&&transfers!=null).put("continuation_recovered",current&&continuation!=null)
      .put("cycle_recovered",current&&cycles!=null).put("native_work_host_registered",current&&runtimeRegistered)
      .put("durable_recovery_pending",current&&(transfers==null||continuation==null||cycles==null||!runtimeRegistered));
  }
  private void scheduleDurableRecovery(long delay){
    if(!ownsAuthorizedService()||transfers!=null&&continuation!=null&&cycles!=null&&runtimeRegistered||!recoveryScheduled.compareAndSet(false,true))return;
    try{durableRecovery.schedule(()->{
      try{recoverDurableServices();}finally{recoveryScheduled.set(false);scheduleDurableRecovery(5000);}
    },delay,java.util.concurrent.TimeUnit.MILLISECONDS);}
    catch(java.util.concurrent.RejectedExecutionException stopped){recoveryScheduled.set(false);}
  }
  private void recoverDurableServices(){
    if(!ownsAuthorizedService())return;
    if(!loggedStartup){loggedStartup=true;ControlEventJournal.write(this,"service_started","lifecycle","running","user_enabled",0);}
    if(transfers==null)try{TransferStore loaded=restoreProcessTransfers();if(ownsAuthorizedService())transfers=loaded;}
      catch(Exception unavailable){android.util.Log.w("AsterionAgent","Private transfer receipt recovery deferred");}
    if(continuation==null&&ownsAuthorizedService())try{ContinuationLedger ledger=ContinuationLedger.get(this);ledger.recover();if(ownsAuthorizedService())continuation=ledger;}
      catch(Exception unavailable){android.util.Log.w("AsterionAgent","Continuation recovery deferred");}
    if(cycles==null&&continuation!=null&&ownsAuthorizedService())try{ContinuationCycle cycle=ContinuationCycle.get(this);cycle.recover();if(ownsAuthorizedService())cycles=cycle;}
      catch(Exception unavailable){android.util.Log.w("AsterionAgent","Cycle recovery deferred");}
    // Native Work initialization can be expensive or unavailable. It never
    // owns the already started authenticated socket or phone display route.
    if(!runtimeRegistered&&ownsAuthorizedService())try{runtimeRegistered=ControlCognitionRuntime.serviceAvailability(this,true,this::ownsAuthorizedService);}
      catch(RuntimeException failure){android.util.Log.w("AsterionCognition","Private native work remains unavailable");}
  }
  private final java.util.concurrent.ScheduledExecutorService observer =
      java.util.concurrent.Executors.newSingleThreadScheduledExecutor();
  private final java.util.concurrent.ScheduledExecutorService cycleSupervisor =
      java.util.concurrent.Executors.newSingleThreadScheduledExecutor();
  // Independent worker: GitHub HTTP never stalls local performance observation.
  // Does nothing until the owner explicitly enables the encrypted private bridge.
  private final java.util.concurrent.ScheduledExecutorService phoneBridgePoller =
      java.util.concurrent.Executors.newSingleThreadScheduledExecutor();
  // Recover the existing owner-approved Nexus Work and paired worker receipts
  // separately from perception and transfers. No new authorization is inferred.
  private final java.util.concurrent.ScheduledExecutorService nexusRepairReceipts =
      java.util.concurrent.Executors.newSingleThreadScheduledExecutor();
  private android.net.ConnectivityManager networkManager;
  private volatile PairedLanRefresh lanRefresh;
  private volatile PhoneDisplayRelay displayRelay;
  static ProjectSourceText reviewVerifiedTransferText(TransferTextPin pin)throws Exception{
    AgentService owner=listenerOwner;
    if(owner==null||!owner.alive)throw new IllegalStateException("original_transfer_owner_unavailable");
    ProjectSourceText source=owner.transferStore().reviewVerifiedText(pin);
    if(owner!=listenerOwner||!owner.alive)throw new SecurityException("original_transfer_owner_changed");
    return source;
  }
  static void refreshPairedAddress(){
    AgentService owner=listenerOwner;
    if(owner!=null&&owner.ownsAuthorizedService()&&owner.lanRefresh!=null)owner.lanRefresh.retryNow();
  }
  static void retirePhoneDisplayCapture(long session){
    if(session<=0)return;
    for(ScreenOutputLease lease:screenOutputs.values())if(lease.session==session)lease.close();
    AgentService owner=listenerOwner;
    PhoneDisplayRelay relay=owner==null?null:owner.displayRelay;
    if(relay!=null)relay.retireCapture(session);
  }
  private android.net.ConnectivityManager.NetworkCallback networkCallback,physicalLanCallback;
  private void wakePrivateBridge(){
    if(!ownsAuthorizedService())return;
    // The bound socket itself filters duplicate notifications. Throttling all
    // callbacks can suppress the actual second handover inside a five-second window.
    PhoneDirectMcp.networkChanged();
    if(ownsAuthorizedService()&&displayRelay!=null)displayRelay.networkChanged();
    if(ownsAuthorizedService()&&lanRefresh!=null)lanRefresh.networkChanged();
  }
  private void initializeTransportInfrastructure(){
    if(transportInfrastructureStarted)return;transportInfrastructureStarted=true;
    // Control owns the durable transport cycle; ChatGPT supplies the actual
    // reasoning and explicit ACK/DONE marker. Never infer success from a tap.
    cycleSupervisor.scheduleWithFixedDelay(()->{
      try{if(ownsAuthorizedService()&&cycles!=null)cycles.tick();}
      catch(Exception e){android.util.Log.w("AsterionCycle","Cycle tick deferred",e);}
      // Cycle work may have outlasted this service owner. The independent
      // reminder alarm still calls runDueReminders itself.
      try{if(ownsAuthorizedService())AssistantSchedules.tick(this);}catch(Exception e){android.util.Log.w("AsterionCycle","Local scheduled task deferred");}
    },5,4,java.util.concurrent.TimeUnit.SECONDS);
    observer.scheduleWithFixedDelay(()->{
      // Closing an expired output lease is safe even after this owner lost access.
      watchdogScreenOutputs();
      if(!ownsAuthorizedService())return;
      try{ensureListener();if(ownsAuthorizedService()&&displayRelay!=null)displayRelay.watchdog();}catch(Exception ignored){}
      try{if(ownsAuthorizedService())PerformanceManager.tick(this);if(ownsAuthorizedService())AppObservation.sample(this);}catch(Exception ignored){}
      ControlCognitionRuntime cognitive=ControlCognitionRuntime.existing();if(ownsAuthorizedService()&&cognitive!=null)cognitive.updateDeviceHealth();
    },3,3,java.util.concurrent.TimeUnit.SECONDS);
    // Optional direct phone-to-GitHub transport. No Windows worker, MCP or
    // tunnel required. All commands run inside AndroidMcp with local consent.
    // This scheduler is separate from performance sampling and survives UI close.
    phoneBridgePoller.scheduleWithFixedDelay(()->{
      try { if(ownsAuthorizedService()&&transfers!=null&&continuation!=null&&cycles!=null)PhoneGitBridge.poll(this); }
      catch(Exception e){android.util.Log.w("AsterionAgent","Phone bridge poll failed",e);}
    },1,3,java.util.concurrent.TimeUnit.SECONDS);
    nexusRepairReceipts.scheduleWithFixedDelay(()->{
      if(!alive||!ownsAuthorizedService())return;
      try{NexusOperationalLibraryClient.recoverPendingAsync(this,result->{});}catch(Exception unavailable){/* exact Knowledge receipt remains pending */}
      try{if(ownsAuthorizedService()&&NexusPreferenceClient.hasPendingAnswers(this)&&ownsAuthorizedService())NexusPreferenceClient.recoverAnswer(getApplicationContext());}catch(Exception unavailable){/* approved preference outbox remains sealed for reconnect */}
      try{
        if(!alive||!ownsAuthorizedService()||!NexusImprovementInvestigation.hasPending(this)||!ownsAuthorizedService())return;
        ControlCognitionRuntime cognitive=ControlCognitionRuntime.existing();
        if(ownsAuthorizedService()&&cognitive!=null)NexusImprovementInvestigation.recover(this,cognitive);
      }catch(Exception unavailable){/* exact Work and delivery state retained for reconnect */}
    },30,60,java.util.concurrent.TimeUnit.SECONDS);
    // The standard phone-initiated TLS transport remains separately available.
    lanRefresh=new PairedLanRefresh(this);lanRefresh.retryNow();
    try{
      networkManager=(android.net.ConnectivityManager)getSystemService(CONNECTIVITY_SERVICE);
      networkCallback=new android.net.ConnectivityManager.NetworkCallback(){
        @Override public void onAvailable(android.net.Network network){wakePrivateBridge();}
        @Override public void onLost(android.net.Network network){wakePrivateBridge();}
        @Override public void onLinkPropertiesChanged(android.net.Network network,
            android.net.LinkProperties properties){
          if(ownsAuthorizedService()&&lanRefresh!=null)lanRefresh.networkChanged();
        }
        @Override public void onCapabilitiesChanged(android.net.Network network,
            android.net.NetworkCapabilities caps){
          if(caps.hasCapability(android.net.NetworkCapabilities.NET_CAPABILITY_VALIDATED))
            wakePrivateBridge();
        }
      };
      networkManager.registerDefaultNetworkCallback(networkCallback);
      // A VPN can remain the default Network while its underlying Wi-Fi
      // disappears or returns. Observe existing physical routes separately;
      // registerNetworkCallback never requests or establishes a new network.
      physicalLanCallback=new android.net.ConnectivityManager.NetworkCallback(){
        private final java.util.Map<android.net.Network,Boolean> validated=new java.util.HashMap<>();
        @Override public void onAvailable(android.net.Network network){
          if(!ownsAuthorizedService())return;
          ControlPrivateVpn.observedPhysicalRouteChange(AgentService.this);
          wakePrivateBridge();
        }
        @Override public void onLost(android.net.Network network){
          validated.remove(network);
          if(!ownsAuthorizedService())return;
          ControlPrivateVpn.observedPhysicalLanLoss(network);
          if(ownsAuthorizedService())ControlPrivateVpn.observedPhysicalRouteChange(AgentService.this);
          wakePrivateBridge();
        }
        @Override public void onLinkPropertiesChanged(android.net.Network network,android.net.LinkProperties properties){
          if(ownsAuthorizedService()&&lanRefresh!=null)lanRefresh.networkChanged();
        }
        @Override public void onCapabilitiesChanged(android.net.Network network,android.net.NetworkCapabilities caps){
          boolean next=caps.hasCapability(android.net.NetworkCapabilities.NET_CAPABILITY_VALIDATED);
          Boolean prior=validated.put(network,next);
          if(ownsAuthorizedService()&&prior!=null&&prior!=next)ControlPrivateVpn.observedPhysicalRouteChange(AgentService.this);
          wakePrivateBridge();
        }
      };
      networkManager.registerNetworkCallback(new android.net.NetworkRequest.Builder()
        .addCapability(android.net.NetworkCapabilities.NET_CAPABILITY_NOT_VPN)
        .addTransportType(android.net.NetworkCapabilities.TRANSPORT_WIFI)
        .addTransportType(android.net.NetworkCapabilities.TRANSPORT_ETHERNET)
        .addTransportType(android.net.NetworkCapabilities.TRANSPORT_CELLULAR).build(),physicalLanCallback);
    }catch(Exception e){
      android.util.Log.w("AsterionAgent","Network callback unavailable; scheduled polling remains",e);
    }
  }
  public static final String PREF_REMOTE_ENABLED="remote_enabled";
  public static synchronized String token(Context c){
    SharedPreferences p=c.getSharedPreferences("agent",MODE_PRIVATE);
    String saved=p.getString("token",null);
    if(saved!=null && saved.length()>32)return saved;
    byte[] random=new byte[32];new SecureRandom().nextBytes(random);
    saved=Base64.getUrlEncoder().withoutPadding().encodeToString(random);
    if(!p.edit().putString("token",saved).commit())throw new IllegalStateException("Phone pairing identity could not be retained");return saved;
  }
  /** Revoke leaked/old access keys without displaying the replacement in UI. */
  public static synchronized String rotateToken(Context c){
    byte[] random=new byte[32];new SecureRandom().nextBytes(random);
    String value=Base64.getUrlEncoder().withoutPadding().encodeToString(random);
    if(!c.getSharedPreferences("agent",MODE_PRIVATE).edit().putString("token",value).commit())throw new IllegalStateException("Replacement phone pairing could not be retained");
    return value;
  }
  private Notification notification(){
    getSystemService(NotificationManager.class).createNotificationChannel(new NotificationChannel("asterion_agent","Asterion remote control",NotificationManager.IMPORTANCE_LOW));
    Intent open=new Intent(this,MainActivity.class);
    open.setFlags(Intent.FLAG_ACTIVITY_NEW_TASK|Intent.FLAG_ACTIVITY_SINGLE_TOP);
    PendingIntent resume=PendingIntent.getActivity(this,2101,open,PendingIntent.FLAG_UPDATE_CURRENT|PendingIntent.FLAG_IMMUTABLE);
    return new Notification.Builder(this,"asterion_agent").setSmallIcon(android.R.drawable.ic_menu_manage)
      .setContentTitle("Asterion Control active")
      .setContentText("Phone control stays active when this app is in the background. Tap to manage.")
      .setContentIntent(resume).setCategory(Notification.CATEGORY_SERVICE)
      .setOngoing(true).build();
  }
  @Override public synchronized int onStartCommand(Intent i,int f,int id){
    SharedPreferences remotePrefs=getSharedPreferences("agent",MODE_PRIVATE);
    if(i!=null&&"STOP".equals(i.getAction())){
      stopping=true;remotePrefs.edit().putBoolean(PREF_REMOTE_ENABLED,false).commit();
      closeRemoteSockets();
      PhoneDirectMcp.stop(this);
      if(displayRelay!=null){displayRelay.close();displayRelay=null;}
      if(listenerOwner==this){running=false;listenerReady=false;}
      stopSelf(id);return START_NOT_STICKY;
    }
    // START_STICKY is only honored for a service deliberately enabled by the owner.
    if(!remotePrefs.getBoolean(PREF_REMOTE_ENABLED,false)){
      stopping=true;closeRemoteSockets();PhoneDirectMcp.stop(this);stopSelf(id);return START_NOT_STICKY;
    }
    startForeground(2101,notification(),ServiceInfo.FOREGROUND_SERVICE_TYPE_CONNECTED_DEVICE);
    try{token(this);}catch(RuntimeException unavailable){stopSelf(id);return START_NOT_STICKY;}
    if(!remotePrefs.getBoolean(PREF_REMOTE_ENABLED,false)){stopSelf(id);return START_NOT_STICKY;}
    stopping=false;
    if(listenerOwner!=this){listenerOwner=this;listenerReady=false;}
    // Bind independent private transport before opening native cognition or
    // restoring file/work journals. Auth and owner opt-in are already live.
    ensureListener();PhoneDirectMcp.start(this);
    if(displayRelay==null)displayRelay=new PhoneDisplayRelay(this);
    displayRelay.start();
    initializeTransportInfrastructure();scheduleDurableRecovery(0);
    return START_STICKY;
  }
  private synchronized void ensureListener(){
    if(!ownsAuthorizedService())return;
    if(acceptThread!=null&&acceptThread.isAlive())return;
    alive=true;running=true;listenerReady=false;
    acceptThread=new Thread(this::serve,"asterion-agent");acceptThread.start();
  }
  /** Recover from a transient socket failure; do not silently disable the owner's session. */
  private boolean privatePeer(java.net.InetAddress peer){
    if(peer==null)return false;
    if(peer.isLoopbackAddress()||peer.isSiteLocalAddress())return true;
    byte[] bytes=peer.getAddress();
    if(bytes.length==4){
      int first=bytes[0]&255, second=bytes[1]&255;
      return first==100 && second>=64 && second<=127; // Private CGNAT/VPN
    }
    if(bytes.length==16)return (bytes[0]&254)==252; // IPv6 ULA fc00::/7
    return false;
  }
  private void serve(){
    while(alive){
      try(ServerSocket s=new ServerSocket()){
        server=s;s.setReuseAddress(true);
        if(!alive||listenerOwner!=this)break;
        s.bind(new java.net.InetSocketAddress(PORT));
        if(!alive||listenerOwner!=this)break;
        listenerReady=true;
        if(ownsAuthorizedService())ConnectionDiagnostics.success(this,"phone_agent");
        if(ownsAuthorizedService()&&lanRefresh!=null)lanRefresh.networkChanged();
        while(alive){
          Socket client=s.accept();
          if(!privatePeer(client.getInetAddress())){
            try{client.close();}catch(Exception ignored){}
            continue; // Never expose the native Control listener over public IP directly.
          }
          client.setSoTimeout(8500);
          long acceptedNanos=System.nanoTime();
          openClients.add(client);
          try{
            if(!alive||listenerOwner!=this)throw new java.util.concurrent.RejectedExecutionException();
            clients.execute(()->{try{handle(client,acceptedNanos);}finally{openClients.remove(client);}});
          }catch(java.util.concurrent.RejectedExecutionException saturated){
            openClients.remove(client);
            try{client.close();}catch(Exception ignored){}
          }
        }
      }catch(Exception e){
        if(listenerOwner==this)listenerReady=false;
        if(alive){
          ConnectionDiagnostics.failure(this,"listener_error","Phone listener failed: "+e.getClass().getSimpleName()+"; retrying");
          android.util.Log.w("AsterionAgent","Listener will retry after network failure",e);
          try{Thread.sleep(1800);}catch(InterruptedException interrupted){Thread.currentThread().interrupt();break;}
        }
      }
    }
    alive=false;
    if(listenerOwner==this){running=false;listenerReady=false;}
  }
  JSONObject nativeStreamStatus()throws Exception{
    CaptureService.Frame frame=CaptureService.lastFrameMetadata();
    long now=android.os.SystemClock.elapsedRealtime();
    long frameAge=frame==null?-1:frame.ageMs(now);
    boolean ready=frame!=null&&frame.fresh(now,5000L);
    PhoneDisplayRelay relay=displayRelay;
    return new JSONObject().put("ok",true).put("capture_authorized",CaptureService.active)
      .put("display_relay",relay==null?JSONObject.NULL:relay.status())
      .put("stream_ready",ready).put("stream_format","multipart/x-mixed-replace")
      .put("transport","native_android_mediaprojection_mjpeg")
      .put("stream_path","/stream")
      .put("requires_bearer_on_private_network",true)
      .put("frame_width",frame==null?0:frame.width).put("frame_height",frame==null?0:frame.height)
      .put("native_width",frame==null?0:frame.nativeWidth).put("native_height",frame==null?0:frame.nativeHeight)
      .put("detail_ready",ready).put("detail_max_pixels",131072)
      .put("captured_at_ms",frame==null?JSONObject.NULL:frame.capturedAtMs)
      .put("last_frame_age_ms",frameAge).put("frames_encoded",CaptureService.framesEncoded)
      .put("stream_clients",liveStreamClients.get()).put("stream_client_limit",2);
  }
  private String line(InputStream in)throws Exception{
    ByteArrayOutputStream b=new ByteArrayOutputStream();int c;
    while((c=in.read())!=-1){if(c==10)break;if(c!=13)b.write(c);if(b.size()>8192)throw new IllegalArgumentException("Header too long");}
    return b.toString("UTF-8");
  }
  private void write(OutputStream o,int status,String kind,byte[] body)throws Exception{
    String label=status==200?"OK":status==202?"Accepted":status==405?"Method Not Allowed":status==401?"Unauthorized":status==403?"Forbidden":status==404?"Not Found":status==503?"Unavailable":"Bad Request";
    String head="HTTP/1.1 "+status+" "+label+"\r\nContent-Type: "+kind+"\r\nContent-Length: "+body.length+"\r\nCache-Control: no-store\r\nConnection: close\r\n\r\n";
    o.write(head.getBytes(StandardCharsets.UTF_8));o.write(body);o.flush();
  }
  private void json(OutputStream o,int status,JSONObject body)throws Exception {write(o,status,"application/json; charset=utf-8",body.toString().getBytes(StandardCharsets.UTF_8));}
  private JSONObject error(String detail)throws Exception{return new JSONObject().put("error",detail);}
  boolean authenticatedSessionActive(String pairedToken){
    SharedPreferences p=getSharedPreferences("agent",MODE_PRIVATE);
    String saved=p.getString("token","");
    return !stopping&&alive&&listenerOwner==this&&p.getBoolean(PREF_REMOTE_ENABLED,false)&&
      pairedToken!=null&&saved.length()>32&&java.security.MessageDigest.isEqual(
        saved.getBytes(StandardCharsets.UTF_8),pairedToken.getBytes(StandardCharsets.UTF_8));
  }
  private boolean requestAuthorized(String auth,String method,String path){
    return auth.startsWith("Bearer ")&&authenticatedSessionActive(auth.substring(7))&&
      ControlSecurityPolicy.canRemote(this,method,path);
  }
  private void partnerHttp(Socket socket,OutputStream out,String auth,String method,String path,
      java.util.concurrent.Callable<JSONObject> operation)throws Exception{
    java.util.function.BooleanSupplier original=()->requestAuthorized(auth,method,path)&&!socket.isClosed();
    try{
      JSONObject result=PartnerRemoteAuthority.incoming(this,original,operation);
      // A revoked controller must not receive the old private receipt. An
      // already invoked action remains queryable under its durable receipt.
      if(!original.getAsBoolean()){socket.close();return;}
      json(out,200,result);
    }catch(SecurityException denied){
      if(!original.getAsBoolean()){socket.close();return;}
      json(out,403,error(denied.getMessage()));
    }catch(Exception unavailable){
      if(!original.getAsBoolean()){socket.close();return;}
      json(out,400,error(path.equals("/app-bridge/apps")?"App bridge discovery unavailable":unavailable.getMessage()));
    }
  }
  private void closeRemoteSockets(){
    remoteAuthorityRevision.incrementAndGet();
    alive=false;
    try{if(server!=null)server.close();}catch(Exception ignored){}
    for(Socket client:openClients)try{client.close();}catch(Exception ignored){}
    openClients.clear();
    clients.getQueue().clear();
  }
  private void handle(Socket socket,long acceptedNanos){try(Socket s=socket){
    NativeRequestInput bounded=new NativeRequestInput(s.getInputStream(),s::setSoTimeout,acceptedNanos,15000L);
    InputStream in=new BufferedInputStream(bounded);OutputStream out=new BufferedOutputStream(s.getOutputStream());
    String first=line(in);String[] request=first.split(" ");if(request.length<2){json(out,400,error("Malformed request"));return;}
    String method=request[0],path=request[1].split("\\?")[0];
    String auth="";int len=0;long offset=-1;
    for(int i=0;i<64;i++){String h=line(in);if(h.isEmpty())break;int at=h.indexOf(':');if(at<0)continue;
      String key=h.substring(0,at).trim().toLowerCase(),val=h.substring(at+1).trim();
      if(key.equals("authorization"))auth=val;
      if(key.equals("content-length"))len=Integer.parseInt(val);
      if(key.equals("x-transfer-offset"))offset=Long.parseLong(val);
    }
    if(!auth.startsWith("Bearer ")||!authenticatedSessionActive(auth.substring(7))){
      json(out,401,error("Unauthorized"));return;
    }
    if(!ControlSecurityPolicy.canRemote(this,method,path)){
      ControlEventJournal.write(this,"security_failure","remote_api","rejected",
        "owner_policy_denied",0);
      json(out,403,error("Denied by owner's local Control security level"));return;
    }
    if((path.startsWith("/transfer/")&&!path.startsWith("/transfer/export/")&&transfers==null)||
       (path.startsWith("/continuation/")&&continuation==null)||(path.startsWith("/cycles/")&&(continuation==null||cycles==null))){
      json(out,503,error("Phone service recovering authorized durable state"));return;
    }
    if(method.equals("PUT")&&path.startsWith("/transfer/chunk/")){
      String id=path.substring("/transfer/chunk/".length());
      try{
        if(len<=0||len>TransferStore.CHUNK_MAX||offset<0)
          throw new IllegalArgumentException("Invalid binary chunk headers");
        // Never hold the TransferStore monitor while waiting for a peer to
        // supply bytes. A truncated chunk is not admitted for publication.
        byte[] chunk=in.readNBytes(len);
        if(chunk.length!=len){json(out,400,error("Truncated transfer chunk"));return;}
        bounded.checkDeadline();
        if(!requestAuthorized(auth,method,path)){json(out,403,error("Transfer authorization changed"));return;}
        json(out,200,transfers.append(id,offset,new java.io.ByteArrayInputStream(chunk),len));
      }catch(Exception e){json(out,400,error(e.getMessage()));}
      return;
    }
    if(len<0||len>65536){json(out,400,error("Body too large"));return;}
    byte[] data=in.readNBytes(len);
    if(data.length!=len){json(out,400,error("Truncated JSON request"));return;}
    JSONObject body=len>0?new JSONObject(new String(data,StandardCharsets.UTF_8)):new JSONObject();
    bounded.checkDeadline();
    if(!requestAuthorized(auth,method,path)){
      json(out,403,error("Request authorization changed"));return;
    }
    // No MCP HTTP endpoint. Native authenticated Control APIs and the separate
    // phone-outbound WebSocket remain available through their original routes.
    // Phone-resident checkpoint state. Owner must first opt in using Control's
    // native UI; HTTP bearer possession alone cannot enable self-continuation.
    // User-enabled Asterion app recording; only native MediaProjection frames.
    // Foreground voice exchange is independently owner-enabled on Android.
    if(method.equals("GET")&&path.equals("/voice/settings")){
      try{VoiceDialogueService v=VoiceDialogueService.active;
        json(out,v==null?503:200,v==null?error("Enable voice session first"):v.voiceSettings());}
      catch(Exception e){json(out,400,error(e.getMessage()));}return;
    }
    if(method.equals("POST")&&path.equals("/voice/settings")){
      try{VoiceDialogueService v=VoiceDialogueService.active;
        json(out,v==null?503:200,v==null?error("Enable voice session first"):v.configureVoiceSettings(body));}
      catch(Exception e){json(out,400,error(e.getMessage()));}return;
    }
    if(method.equals("GET")&&path.equals("/voice/status")){
      try {
        VoiceDialogueService voice=VoiceDialogueService.active;
        json(out,200,voice==null?new JSONObject().put("enabled",false)
          .put("phase","stopped"):voice.report());
      } catch(Exception e){json(out,400,error("Voice status unavailable"));}
      return;
    }
    if(method.equals("POST")&&path.equals("/voice/enable")){
      try{json(out,200,VoiceDialogueService.enableFromOwnerApi(this));}
      catch(Exception e){json(out,409,error(e.getMessage()));}return;
    }
    if(method.equals("POST")&&path.equals("/voice/stop")){
      try{json(out,200,VoiceDialogueService.stopFromOwnerApi(this));}
      catch(Exception e){json(out,400,error(e.getMessage()));}return;
    }
    if(method.equals("POST")&&path.equals("/voice/command")){
      try {
        VoiceDialogueService voice=VoiceDialogueService.active;
        if(voice==null){json(out,503,error("Enable voice session first"));return;}
        json(out,200,voice.beginOwnerVoiceControl(body.optString("locale",VoiceLanguageSettings.locale(this))));
      }catch(Exception e){json(out,409,error(e.getMessage()));}
      return;
    }
    if(method.equals("POST")&&path.equals("/voice/say")){
      try {
        VoiceDialogueService voice=VoiceDialogueService.active;
        if(voice==null){json(out,503,error("Enable voice session first"));return;}
        json(out,200,voice.sayOnly(body.getString("text"),body.optString("locale",VoiceLanguageSettings.locale(this))));
      }catch(Exception e){json(out,409,error(e.getMessage()));}
      return;
    }
    if(method.equals("POST")&&path.equals("/voice/question")){
      try {
        VoiceDialogueService voice=VoiceDialogueService.active;
        if(voice==null){json(out,503,error("Enable voice dialogue from the phone"));return;}
        json(out,200,voice.ask(body.getString("text"),body.optString("locale",VoiceLanguageSettings.locale(this)),
            body.optString("question_id","")));
      } catch(Exception e){json(out,400,error(e.getMessage()));}
      return;
    }
    if(method.equals("POST")&&path.equals("/voice/ack")){
      try {
        VoiceDialogueService voice=VoiceDialogueService.active;
        if(voice==null){json(out,503,error("Voice not enabled"));return;}
        json(out,200,voice.acknowledge(body.getString("question_id")));
      }catch(Exception e){json(out,400,error(e.getMessage()));}return;
    }
    if(method.equals("GET")&&path.equals("/observation/timeline")){
      try{json(out,200,AppObservation.timeline(this,100));}
      catch(Exception e){json(out,400,error("Observation timeline unavailable"));}return;
    }
    if(method.equals("GET")&&path.startsWith("/observation/frame/")){
      String id=path.substring("/observation/frame/".length());
      byte[] jpeg=AppObservation.recordedFrame(this,id);
      if(jpeg==null){json(out,404,error("Recorded frame not available"));return;}
      write(out,200,"image/jpeg",jpeg);return;
    }
    if(method.equals("GET")&&path.equals("/observation/status")){
      try{json(out,200,AppObservation.status(this));}
      catch(Exception e){json(out,400,error("Observation status unavailable"));}return;
    }
    if(method.equals("GET")&&path.equals("/observation/events")){
      try{json(out,200,AppObservation.recentEvents(this,80));}
      catch(Exception e){json(out,400,error("Observation events unavailable"));}return;
    }
    if(method.equals("GET")&&path.equals("/observation/frame")){
      byte[] jpeg=AppObservation.latestRecordedFrame(this);
      if(jpeg==null){json(out,503,error("No recorded frame available"));return;}
      write(out,200,"image/jpeg",jpeg);return;
    }
    if(method.equals("GET")&&path.equals("/github-bridge/status")){
      try{json(out,200,PhoneDirectMcp.status());}
      catch(Exception e){json(out,400,error("Private bridge status unavailable"));}
      return;
    }
    if(method.equals("POST")&&path.equals("/app-bridge/operation")){
      partnerHttp(s,out,auth,method,path,()->AppBridge.operation(this,body.getString("package"),
        body.getString("request_id"),body.optBoolean("cancel",false)));return;
    }
    if(method.equals("GET")&&path.equals("/app-bridge/apps")){
      partnerHttp(s,out,auth,method,path,()->AppBridge.list(this));return;
    }
    if(method.equals("POST")&&path.equals("/app-bridge/capabilities")){
      partnerHttp(s,out,auth,method,path,()->AppBridge.capabilities(this,body.getString("package")));return;
    }
    if(method.equals("POST")&&path.equals("/app-bridge/invoke-pinned")){
      partnerHttp(s,out,auth,method,path,()->AppBridge.invokePinned(this,body));return;
    }
    if(method.equals("POST")&&path.equals("/app-bridge/invoke")){
      partnerHttp(s,out,auth,method,path,()->AppBridge.invoke(this,body));return;
    }
    if(method.equals("POST")&&path.equals("/intent/dispatch")){
      partnerHttp(s,out,auth,method,path,()->AppIntentFastPath.route(this,body));return;
    }
    if(method.equals("GET")&&path.equals("/apps")){
      try{json(out,200,AppCatalog.list(this));}
      catch(Exception e){json(out,400,error("Application catalogue unavailable"));}return;
    }
    if(method.equals("POST")&&path.equals("/apps/launch")){
      try{json(out,200,AppCatalog.requestLaunch(this,body.getString("package")));}
      catch(Exception e){json(out,400,error(e.getMessage()));}return;
    }
    if(method.equals("GET")&&path.equals("/network/status")){
      try{json(out,200,TransportConnectivity.report(this));}
      catch(Exception e){json(out,400,error("Network status unavailable"));}return;
    }
    if(method.equals("GET")&&path.equals("/cycles/status")){
      try{json(out,200,new JSONObject().put("controller","asterion-control")
        .put("android_autonomous_cycle",true)
        .put("cycle",cycles.status())
        .put("checkpoint",continuation.status().optString("state","idle")));}
      catch(Exception e){json(out,400,error("Cycle status unavailable"));}
      return;
    }
    if(method.equals("POST")&&path.equals("/cycles/start")){
      try{
        continuation.configure(true);
        json(out,200,cycles.start(body));
      }catch(Exception e){json(out,400,error(e.getMessage()));}
      return;
    }
    if(method.equals("POST")&&path.equals("/cycles/pause")){
      try{json(out,200,cycles.pause());}
      catch(Exception e){json(out,400,error(e.getMessage()));}
      return;
    }
    if(method.equals("POST")&&path.equals("/cycles/resume")){
      try{json(out,200,cycles.resume());}
      catch(Exception e){json(out,400,error(e.getMessage()));}
      return;
    }
    if(method.equals("POST")&&path.equals("/cycles/stop")){
      try{json(out,200,cycles.stop());}
      catch(Exception e){json(out,400,error(e.getMessage()));}
      return;
    }
    if(method.equals("POST")&&path.equals("/cycles/tick")){
      try{json(out,200,cycles.tick());}
      catch(Exception e){json(out,400,error(e.getMessage()));}
      return;
    }
    if(method.equals("POST")&&path.equals("/continuation/ack")){
      try{json(out,200,continuation.acknowledge(
        body.getString("checkpoint_id"),body.getString("response_receipt")));}
      catch(Exception e){json(out,400,error(e.getMessage()));}return;
    }
    if(method.equals("POST")&&path.equals("/continuation/cancel")){
      try{json(out,200,continuation.cancel());}
      catch(Exception e){json(out,400,error(e.getMessage()));}return;
    }
    if(method.equals("POST")&&path.equals("/chat/direct")){
      try{
        String message=body.optString("message","");
        if(message.isBlank()||message.length()>3000)
          throw new IllegalArgumentException("Direct ChatGPT message must be 1-3000 characters");
        ControlAccessibilityService control=ControlAccessibilityService.active;
        if(control==null){json(out,503,error("Accessibility permission unavailable"));return;}
        if(!"com.openai.chatgpt".equals(control.currentPackage())){
          JSONObject requested=control.requestChatForeground();
          json(out,200,new JSONObject().put("sent",false)
            .put("stage","foreground_requested").put("details",requested));
        }else{
          JSONObject keyboard=control.prepareChatKeyboard();
          if(!keyboard.optBoolean("ready",false)){
            json(out,200,new JSONObject().put("sent",false)
              .put("stage","writing_bar_focus_requested").put("details",keyboard));
          }else{
            JSONObject outcome=control.sendChatMessage(message);
            json(out,200,outcome.put("stage",
              outcome.optBoolean("sent",false)?"submitted_unverified":"input_not_submitted"));
          }
        }
      }catch(Exception e){json(out,400,error(e.getMessage()));}
      return;
    }
    if(method.equals("POST")&&path.equals("/chat/new")){
      ControlAccessibilityService control=ControlAccessibilityService.active;
      if(control==null){json(out,503,error("Android Accessibility unavailable"));return;}
      try{json(out,200,control.requestNewChat());}
      catch(Exception e){json(out,400,error("ChatGPT navigation unavailable"));}return;
    }
    if(method.equals("GET")&&path.equals("/continuation/status")){
      try { JSONObject state=continuation.status();state.remove("pending");json(out,200,state); }
      catch(Exception e){json(out,400,error("Continuation status unavailable"));}return;
    }
    if(method.equals("POST")&&path.equals("/continuation/queue")){
      try { json(out,200,continuation.queue(body)); }
      catch(Exception e){json(out,400,error(e.getMessage()));}return;
    }
    if(method.equals("POST")&&path.equals("/continuation/dispatch")){
      try { json(out,200,continuation.dispatch()); }
      catch(Exception e){json(out,400,error(e.getMessage()));}return;
    }
    // POST is deliberate: export reads must pass the owner's file-transfer
    // policy even though the immutable range read is idempotent.
    if(method.equals("POST")&&path.equals("/transfer/export/list")){
      try{if(body.length()!=0)throw new IllegalArgumentException("Invalid export list request");
        json(out,200,PhoneExportStore.list(this));}
      catch(Exception e){json(out,400,error("Prepared export unavailable"));}return;
    }
    if(method.equals("POST")&&path.equals("/transfer/export/chunk")){
      try{json(out,200,PhoneExportStore.chunk(this,body));}
      catch(Exception e){json(out,400,error("Export not authorized or invalid range"));}return;
    }
    if(method.equals("GET")&&path.startsWith("/transfer/status/")){
      try{json(out,200,transfers.status(path.substring("/transfer/status/".length())));}
      catch(Exception e){json(out,404,error("Transfer not found or expired"));}
      return;
    }
    if(method.equals("POST")&&path.equals("/transfer/start")){
      try{json(out,200,transfers.start(body));}catch(Exception e){json(out,400,error(e.getMessage()));}
      return;
    }
    if(method.equals("POST")&&path.startsWith("/transfer/finish/")){
      try{json(out,200,transfers.finish(path.substring("/transfer/finish/".length())));}
      catch(Exception e){json(out,400,error(e.getMessage()));}return;
    }
    if(method.equals("POST")&&path.startsWith("/transfer/cancel/")){
      try{json(out,200,transfers.cancel(path.substring("/transfer/cancel/".length())));}
      catch(Exception e){json(out,400,error(e.getMessage()));}return;
    }
    if(method.equals("GET")&&path.equals("/performance/status")){
      try{json(out,200,PerformanceManager.status(this));}
      catch(Exception e){json(out,400,error("Performance status unavailable"));}return;
    }
    if(method.equals("POST")&&path.equals("/performance/mode")){
      try{json(out,200,PerformanceManager.setMode(this,body.getString("mode")));}
      catch(Exception e){json(out,400,error(e.getMessage()));}return;
    }
    if(method.equals("POST")&&path.equals("/performance/optimize")){
      try{json(out,200,PerformanceManager.prioritizeForegroundNow(this));}
      catch(Exception e){json(out,400,error(e.getMessage()));}return;
    }
    if((method.equals("GET")||method.equals("POST"))&&path.equals("/diagnostics/events")){
      try{
        long since;int limit;
        if(method.equals("GET")){
          android.net.Uri requested=android.net.Uri.parse("http://localhost"+request[1]);
          String querySince=requested.getQueryParameter("since");
          String queryLimit=requested.getQueryParameter("limit");
          since=querySince==null?0:Long.parseLong(querySince);
          limit=queryLimit==null?100:Integer.parseInt(queryLimit);
        }else{
          since=body.optLong("since",0);
          limit=body.optInt("limit",100);
        }
        json(out,200,ControlEventJournal.recent(this,since,limit));
      }catch(Exception e){json(out,400,error("Invalid local diagnostic cursor"));}return;
    }
    if(method.equals("GET")&&path.equals("/diagnostics/vpn")){
      try{json(out,200,ControlPrivateVpn.status(this));}
      catch(Exception e){json(out,503,error("VPN status unavailable"));}return;
    }
    if(method.equals("GET")&&path.equals("/diagnostics/security")){
      try{json(out,200,ControlSecurityPolicy.status(this));}
      catch(Exception e){json(out,503,error("Owner security level unavailable"));}return;
    }
    if(method.equals("GET")&&path.equals("/diagnostics/permissions")){
      try{json(out,200,ControlPermissionMatrix.status(this));}
      catch(Exception e){json(out,503,error("Android permission matrix unavailable"));}return;
    }
    if(method.equals("GET")&&path.equals("/diagnostics/exit-history")){
      try{json(out,200,ControlCrashDiagnostics.recentExitHistory(this));}
      catch(Exception e){json(out,503,error("Control exit history unavailable"));}return;
    }
    if(method.equals("GET")&&path.equals("/diagnostics/installed-package")){
      if(body.length()!=0){json(out,400,error("Installed identity takes no arguments"));return;}
      try{JSONObject receipt=ControlInstalledIdentity.read(this);
        if(!requestAuthorized(auth,method,path)){json(out,403,error("Diagnostic authorization changed"));return;}
        json(out,200,receipt);
      }catch(Exception e){json(out,503,error("Installed Control package readback unavailable"));}return;
    }
    if(method.equals("GET")&&path.equals("/diagnostics/logcat")){
      try{json(out,200,ownLogcat());}
      catch(Exception e){json(out,503,error("Own-process logcat unavailable"));}return;
    }
    if(method.equals("GET")&&path.equals("/health")){json(out,200,health());return;}
    if(method.equals("GET")&&path.equals("/ui")){
      ControlAccessibilityService a=ControlAccessibilityService.active;
      json(out,a==null?503:200,a==null?error("Accessibility not enabled"):a.dump());return;
    }
    if(method.equals("POST")&&path.equals("/input")){
      ControlAccessibilityService a=ControlAccessibilityService.active;
      if(a==null){json(out,503,error("Enable Asterion accessibility service"));return;}
      boolean ok=a.action(body);json(out,ok?200:400,new JSONObject().put("ok",ok));return;
    }
    if(method.equals("GET")&&path.matches("/screen/detail/[0-9]{1,5}/[0-9]{1,5}/[0-9]{1,5}/[0-9]{1,5}")){
      String[] bounds=path.substring("/screen/detail/".length()).split("/");
      long session=CaptureService.activeSession();
      CaptureService.Frame geometry=CaptureService.currentFrame(5000L);
      byte[] png;
      try{
        if(geometry==null)throw new IllegalStateException("Screen unavailable");
        png=CaptureService.detailPng(Integer.parseInt(bounds[0]),Integer.parseInt(bounds[1]),
          Integer.parseInt(bounds[2]),Integer.parseInt(bounds[3]));
      }catch(IllegalArgumentException invalid){json(out,400,error("Invalid native-pixel region"));return;}
      catch(Exception unavailable){json(out,503,error("Fresh authorized native screen detail unavailable"));return;}
      if(!requestAuthorized(auth,method,path)){json(out,403,error("Screen authorization changed"));return;}
      if(session!=CaptureService.activeSession()||!CaptureService.currentCaptureGeneration(geometry)){
        json(out,503,error("Screen sharing consent or geometry changed"));return;
      }
      ScreenOutputLease lease=admitScreenOutput(s,session,auth,path);
      try{
        lease.beginWrite();
        if(!CaptureService.currentCaptureGeneration(geometry)){lease.close();return;}
        write(out,200,"image/png",png);
      }finally{lease.endWrite();screenOutputs.remove(s,lease);}
      return;
    }
    if(method.equals("GET")&&path.equals("/screen")){
      long session=CaptureService.activeSession();
      CaptureService.Frame frame=CaptureService.currentFrame(5000L);
      if(frame==null){json(out,503,error(CaptureService.active?
        "No fresh screen frame; wait for live capture":"Start screen sharing on the phone"));return;}
      if(!requestAuthorized(auth,method,path)){json(out,403,error("Screen authorization changed"));return;}
      if(session!=CaptureService.activeSession()||!CaptureService.currentCaptureGeneration(frame)){
        json(out,503,error("Screen sharing consent or geometry changed"));return;
      }
      ScreenOutputLease lease=admitScreenOutput(s,session,auth,path);
      try{
        lease.beginWrite();
        if(!CaptureService.currentCaptureGeneration(frame)){lease.close();return;}
        write(out,200,"image/jpeg",frame.jpeg);
      }finally{lease.endWrite();screenOutputs.remove(s,lease);}
      return;
    }
    if(method.equals("GET")&&path.equals("/stream/status")){
      json(out,200,nativeStreamStatus());return;
    }
    if(method.equals("GET")&&path.equals("/stream")){
      long session=CaptureService.activeSession();
      if(session<=0||CaptureService.currentFrame(5000L)==null){
        json(out,503,error("Native MediaProjection stream is inactive or stale"));return;
      }
      if(liveStreamClients.incrementAndGet()>2){
        liveStreamClients.decrementAndGet();
        json(out,503,error("Live stream viewer limit reached; commands remain available"));return;
      }
      ScreenOutputLease lease=null;
      try{
        lease=admitScreenOutput(s,session,auth,path);
        lease.beginWrite();
        out.write(("HTTP/1.1 200 OK\r\n"
          +"Content-Type: multipart/x-mixed-replace; boundary=asterionframe\r\n"
          +"Cache-Control: no-store\r\nX-Content-Type-Options: nosniff\r\n"
          +"Connection: close\r\n\r\n").getBytes(StandardCharsets.UTF_8));
        out.flush();lease.endWrite();
        CaptureService.Frame lastSent=null;
        while(lease.current()){
          CaptureService.Frame frame=CaptureService.currentFrame(5000L);
          if(frame==null)break;
          if(frame!=lastSent){
            if(!CaptureService.currentCaptureGeneration(frame))continue;
            lease.beginWrite();
            try{
              String headers="--asterionframe\r\nContent-Type: image/jpeg\r\nContent-Length: "
                +frame.jpeg.length+"\r\n\r\n";
              if(!CaptureService.currentCaptureGeneration(frame))break;
              out.write(headers.getBytes(StandardCharsets.UTF_8));
              if(!lease.current()||!CaptureService.currentCaptureGeneration(frame)){lease.close();break;}
              out.write(frame.jpeg);out.write("\r\n".getBytes(StandardCharsets.UTF_8));
              out.flush();lastSent=frame;
            }finally{lease.endWrite();}
          }
          Thread.sleep(35);
        }
      }finally{
        if(lease!=null){lease.endWrite();screenOutputs.remove(s,lease);}
        liveStreamClients.decrementAndGet();
      }
      return;
    }
    json(out,404,error("Unknown endpoint"));
  }catch(Exception e){android.util.Log.w("AsterionAgent","Client closed: "+e.getClass().getSimpleName());}}
  /** Owner-bearer-authenticated diagnostic, restricted to THIS app process.
   * Android does not grant ordinary apps other apps' or system-wide logcat.
   * Bounded output and redaction avoid leaking credentials into receipts.
   */
  JSONObject ownLogcat() throws Exception {
    int pid=android.os.Process.myPid();
    java.lang.Process process=new ProcessBuilder("logcat","-d","--pid="+pid,
      "-t","80","-v","brief").redirectErrorStream(true).start();
    boolean finished=process.waitFor(2,java.util.concurrent.TimeUnit.SECONDS);
    if(!finished){
      process.destroyForcibly();
      throw new IllegalStateException("Own-process logcat timed out");
    }
    byte[] raw=process.getInputStream().readNBytes(12288);
    String lines=new String(raw,StandardCharsets.UTF_8);
    if(process.exitValue()!=0)
      return new JSONObject().put("ok",false).put("scope","own_app_pid_only")
        .put("pid",pid).put("reason","Android logcat command unavailable");
    lines=lines.replaceAll("(?i)Bearer\\s+[A-Za-z0-9._=\\-]+","Bearer [REDACTED]")
      .replaceAll("(?i)(token|api_key|secret|password)\\s*[=:]\\s*[^\\s]+","$1=[REDACTED]")
      .replaceAll("(?i)github_pat_[A-Za-z0-9_]+","[REDACTED]");
    return new JSONObject().put("ok",true).put("scope","own_app_pid_only")
      .put("pid",pid).put("truncated",raw.length>=12288).put("log",lines);
  }
  JSONObject health()throws Exception {
    DisplayMetrics m=new DisplayMetrics();((WindowManager)getSystemService(WINDOW_SERVICE)).getDefaultDisplay().getRealMetrics(m);
    ActivityManager.MemoryInfo mem=new ActivityManager.MemoryInfo();((ActivityManager)getSystemService(ACTIVITY_SERVICE)).getMemoryInfo(mem);
    Intent battery=registerReceiver(null,new IntentFilter(Intent.ACTION_BATTERY_CHANGED));
    JSONObject b=new JSONObject();if(battery!=null){int level=battery.getIntExtra(BatteryManager.EXTRA_LEVEL,-1),scale=battery.getIntExtra(BatteryManager.EXTRA_SCALE,-1);
      b.put("percent",level>=0&&scale>0?level*100.0/scale:JSONObject.NULL);
      int temp=battery.getIntExtra(BatteryManager.EXTRA_TEMPERATURE,-1);
      b.put("temperature_c",temp>=0?temp/10.0:JSONObject.NULL);
      b.put("charging",battery.getIntExtra(BatteryManager.EXTRA_PLUGGED,0)!=0);}
    PowerManager pm=(PowerManager)getSystemService(POWER_SERVICE);
    JSONObject thermals=new JSONObject().put("status",pm.getCurrentThermalStatus());
    if(Build.VERSION.SDK_INT>=30){float headroom=pm.getThermalHeadroom(10);thermals.put("headroom",Float.isNaN(headroom)?JSONObject.NULL:headroom);}
    StatFs disk=new StatFs(getFilesDir().getPath());
    android.content.pm.PackageInfo packageInfo=
      getPackageManager().getPackageInfo(getPackageName(),0);
    return new JSONObject().put("ok",true).put("device",Build.MODEL).put("android",Build.VERSION.RELEASE)
      .put("control_package",getPackageName())
      .put("control_version_name",packageInfo.versionName)
      .put("control_version_code",Build.VERSION.SDK_INT>=28?
        packageInfo.getLongVersionCode():packageInfo.versionCode)
      .put("accessible",ControlAccessibilityService.active!=null).put("capture",CaptureService.active)
      .put("screen_width",m.widthPixels).put("screen_height",m.heightPixels)
      .put("screen_preview_input_v1",true)
      .put("exact_view_binding_v1",true)
      .put("transfer_client_identity_v2",true)
      .put("frame_width",CaptureService.width).put("frame_height",CaptureService.height)
      .put("battery",b).put("memory_available",mem.availMem).put("memory_total",mem.totalMem)
      .put("storage_available",disk.getAvailableBytes()).put("storage_total",disk.getTotalBytes())
      .put("thermals",thermals).put("performance",PerformanceManager.status(this))
      .put("remote_transport",TransportConnectivity.report(this)).put("service_recovery",recoveryStatus());
  }
  @Override public void onDestroy(){
    stopping=true;durableRecovery.shutdownNow();
    if(getSharedPreferences("agent",MODE_PRIVATE).getBoolean(PREF_REMOTE_ENABLED,false))
      ConnectionDiagnostics.failure(this,"agent_stopped","Android stopped the phone control service");
    closeRemoteSockets();
    if(listenerOwner==this){listenerOwner=null;running=false;listenerReady=false;}
    PhoneDirectMcp.stop(this);if(displayRelay!=null)displayRelay.close();
    ControlCognitionRuntime.serviceAvailability(this,false,()->listenerOwner==null);
    if(lanRefresh!=null)lanRefresh.close();
    if(networkManager!=null&&networkCallback!=null){
      try{networkManager.unregisterNetworkCallback(networkCallback);}catch(Exception ignored){}
    }
    if(networkManager!=null&&physicalLanCallback!=null){
      try{networkManager.unregisterNetworkCallback(physicalLanCallback);}catch(Exception ignored){}
    }
    clients.shutdownNow();observer.shutdownNow();
    cycleSupervisor.shutdownNow();phoneBridgePoller.shutdownNow();nexusRepairReceipts.shutdownNow();super.onDestroy();}
  @Override public IBinder onBind(Intent i){return null;}
}
