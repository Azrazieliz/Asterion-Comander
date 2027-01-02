package com.asterion.control;

import android.content.Context;
import android.content.SharedPreferences;
import android.net.ConnectivityManager;
import android.net.Network;
import android.util.Base64;
import android.util.Log;
import org.json.JSONObject;
import java.io.ByteArrayOutputStream;
import java.io.InputStream;
import java.io.OutputStream;
import java.net.SocketTimeoutException;
import java.net.InetAddress;
import java.net.InetSocketAddress;
import java.net.Socket;
import java.io.IOException;
import java.nio.charset.StandardCharsets;
import java.security.MessageDigest;
import java.security.SecureRandom;
import java.util.Arrays;
import java.util.concurrent.atomic.AtomicBoolean;
import javax.net.ssl.SSLParameters;
import javax.net.ssl.SSLSocket;

/** RPC over an admitted, actually reachable network using the existing TLS pin and pairing. */
final class PhoneDirectMcp {
  private static final String PATH="/phone/live";
  private static final String GUID="258EAFA5-E914-47DA-95CA-C5AB0DC85B11";
  private static final SecureRandom RANDOM=new SecureRandom();
  private static final AtomicBoolean STARTED=new AtomicBoolean(false);
  // One process-wide inbound tool, with no waiting queue. A phone operation
  // admitted on a lost connection may still have an uncertain effect; a
  // successor wire cannot run another inbound tool until that call returns.
  private static final InboundCommandSlot INBOUND=new InboundCommandSlot();
  private static final class InboundCommandSlot {
    private final AtomicBoolean occupied=new AtomicBoolean();
    boolean submit(Runnable work){
      if(!occupied.compareAndSet(false,true))return false;
      try{
        Thread command=new Thread(()->{
          try{work.run();}finally{occupied.set(false);}
        },"asterion-inbound-rpc");
        command.setDaemon(true);command.start();return true;
      }catch(RuntimeException unavailable){occupied.set(false);return false;}
    }
  }
  private static final java.util.concurrent.ScheduledThreadPoolExecutor RESPONSE_DEADLINES=
      new java.util.concurrent.ScheduledThreadPoolExecutor(1,r->{
        Thread thread=new Thread(r,"asterion-native-rpc-deadline");thread.setDaemon(true);return thread;
      });
  static { RESPONSE_DEADLINES.setRemoveOnCancelPolicy(true); }
  private static volatile boolean stop=false,connected=false;
  private static volatile Socket active;
  private static volatile String phase="stopped",lastError="",lastStage="idle",lastErrorDetail="";
  private static volatile Network socketNetwork;
  private static volatile String socketRoute="";
  static String eligibleRoute(ConnectivityManager manager,Network network){
    if(manager==null||network==null)return "";
    android.net.NetworkCapabilities caps=manager.getNetworkCapabilities(network);
    if(caps==null||!caps.hasCapability(android.net.NetworkCapabilities.NET_CAPABILITY_INTERNET))return "";
    // A VPN is itself the active network. Keep the existing pin and bearer;
    // never select an underlying bypass socket for this public TLS endpoint.
    if(caps.hasTransport(android.net.NetworkCapabilities.TRANSPORT_VPN))
      return "self_hosted_vpn";
    if(caps.hasTransport(android.net.NetworkCapabilities.TRANSPORT_WIFI))return "self_hosted_wifi";
    if(caps.hasTransport(android.net.NetworkCapabilities.TRANSPORT_ETHERNET))return "self_hosted_ethernet";
    return CellularEndpoint.isCellular(manager,network)?"self_hosted_cellular":"";
  }
  /** Only the OS default route, or an already-visible validated physical
   * alternative when no VPN is present or being established. No network
   * requests, process binding, VPN bypass, or credential changes. */
  static boolean routeAllowed(ConnectivityManager manager,Network network){
    if(manager==null||network==null||eligibleRoute(manager,network).isEmpty())return false;
    Network current=manager.getActiveNetwork();
    if(current==null)return false;
    if(network.equals(current))return true;
    try{
      android.net.NetworkCapabilities primary=manager.getNetworkCapabilities(current);
      android.net.NetworkCapabilities candidate=manager.getNetworkCapabilities(network);
      if(primary==null||candidate==null)return false;
      boolean anyVpn=false,visible=false;
      for(Network existing:manager.getAllNetworks()){
        if(existing.equals(network))visible=true;
        android.net.NetworkCapabilities caps=manager.getNetworkCapabilities(existing);
        if(caps!=null&&caps.hasTransport(android.net.NetworkCapabilities.TRANSPORT_VPN))
          anyVpn=true;
      }
      return visible&&NativeRoutePolicy.alternativeAllowed(
        primary.hasCapability(android.net.NetworkCapabilities.NET_CAPABILITY_NOT_VPN)
          &&!primary.hasTransport(android.net.NetworkCapabilities.TRANSPORT_VPN),
        anyVpn,ControlPrivateVpn.nativePhysicalFailoverAllowed(),
        candidate.hasCapability(android.net.NetworkCapabilities.NET_CAPABILITY_VALIDATED),
        candidate.hasCapability(android.net.NetworkCapabilities.NET_CAPABILITY_NOT_VPN)
          &&!candidate.hasTransport(android.net.NetworkCapabilities.TRANSPORT_VPN));
    }catch(Exception unavailable){return false;}
  }
  private static java.util.List<Network> candidateNetworks(ConnectivityManager manager){
    java.util.List<Network> routes=new java.util.ArrayList<>();
    if(manager==null)return routes;
    Network primary=manager.getActiveNetwork();
    if(!routeAllowed(manager,primary))return routes;
    routes.add(primary);
    try{
      for(Network alternative:manager.getAllNetworks()){
        if(!routes.contains(alternative)&&routeAllowed(manager,alternative))
          routes.add(alternative);
      }
    }catch(Exception unavailable){/* keep only the original route */}
    return routes;
  }
  static Network authenticatedNetwork(Context context){
    ConnectivityManager manager=context.getSystemService(ConnectivityManager.class);
    DirectWireHealth.Observation observation=WIRE.snapshot();
    return currentWire(manager,observation)?((SessionWitness)observation.identity()).network():null;
  }
  private static volatile Context appContext;
  private static volatile long lastSuccess=0;
  private static final DirectWireHealth WIRE=new DirectWireHealth();
  private record SessionWitness(AgentService owner,Socket socket,Network network,String route,
                                java.util.function.BooleanSupplier authorized){}
  private static volatile long authenticatedSessions=0;
  private static final long HEALTHY_WSS_WINDOW_MS=65000L;
  private static final long HEARTBEAT_GRACE_MS=35000L;
  private static final Object RETRY=new Object();
  private static volatile long networkRevision=0;
  private static java.util.List<Network> observedNetworks=java.util.Collections.emptyList();
  private static Thread worker;
  private static volatile AgentService requestedOwner;
  private PhoneDirectMcp(){}

  static synchronized void start(AgentService owner){
    AgentService previous=requestedOwner;requestedOwner=owner;
    if(!STARTED.compareAndSet(false,true)){
      if(previous!=owner)synchronized(RETRY){
        // A recreated service receives exactly one successor. Retire the
        // earlier owner's wire now instead of waiting for a stale socket.
        connected=false;WIRE.clear();closeActiveSocket();RETRY.notifyAll();
      }
      return;
    }
    stop=false;appContext=owner.getApplicationContext();
    worker=new Thread(()->loop(owner),"asterion-direct-mcp");
    worker.setDaemon(true);
    worker.start();
  }
  static void networkChanged(){
    // Ignore repeated capability callbacks for the currently bound network.
    Context context=appContext;
    if(context!=null){
      ConnectivityManager manager=(ConnectivityManager)context.getSystemService(
        Context.CONNECTIVITY_SERVICE);
      java.util.List<Network> candidates=candidateNetworks(manager);
      synchronized(RETRY){
        boolean invalid=socketNetwork!=null&&
          (!routeAllowed(manager,socketNetwork)||!socketRoute.equals(eligibleRoute(manager,socketNetwork)));
        if(candidates.equals(observedNetworks)&&!invalid)return;
        observedNetworks=candidates;
        networkRevision++;
        // Keep the successful alternative when the failing default reappears.
        // A VPN transition, revocation or route loss still retires it immediately.
        if(invalid){connected=false;WIRE.clear();closeActiveSocket();}
        RETRY.notifyAll();
      }
    }
  }
  private static void closeActiveSocket(){
    Socket sock=active;
    if(sock!=null)try{sock.close();}catch(Exception ignored){}
  }
  static synchronized void stop(AgentService owner){
    if(requestedOwner!=owner)return;
    requestedOwner=null;
    synchronized(RETRY){
      stop=true;connected=false;WIRE.clear();
      // Explicit service shutdown retires its exact authenticated evidence
      // before closing even an unchanged bound route.
      closeActiveSocket();RETRY.notifyAll();
    }
    Thread thread=worker;
    if(thread!=null)thread.interrupt();
  }
  private static boolean admittedSession(ConnectivityManager manager,SessionWitness session){
    try{
      return !stop&&connected&&requestedOwner==session.owner()&&active==session.socket()&&!session.socket().isClosed()&&
          session.network().equals(socketNetwork)&&session.route().equals(socketRoute)&&
          routeAllowed(manager,session.network())&&session.route().equals(eligibleRoute(manager,session.network()))&&session.authorized().getAsBoolean()&&
          WIRE.active(session);
    }catch(Exception unavailable){return false;}
  }
  private static boolean currentWire(ConnectivityManager manager,DirectWireHealth.Observation observed){
    return observed!=null&&observed.identity() instanceof SessionWitness session&&
        observed.fresh(android.os.SystemClock.elapsedRealtime(),HEALTHY_WSS_WINDOW_MS)&&admittedSession(manager,session);
  }
  static boolean boundToNetwork(Context context,Network expected,String route){
    ConnectivityManager manager=context.getSystemService(ConnectivityManager.class);
    DirectWireHealth.Observation observed=WIRE.snapshot();
    return observed!=null&&observed.identity() instanceof SessionWitness session&&expected!=null&&route!=null&&
        expected.equals(session.network())&&route.equals(session.route())&&currentWire(manager,observed);
  }
  static JSONObject status()throws Exception{
    Context context=appContext;
    ConnectivityManager manager=context==null?null:context.getSystemService(ConnectivityManager.class);
    DirectWireHealth.Observation observed=WIRE.snapshot();
    // One session admission observation drives every returned freshness
    // field. A second independent read could mix two connection epochs.
    boolean admitted=observed!=null&&observed.identity() instanceof SessionWitness witness&&admittedSession(manager,witness);
    boolean fresh=admitted&&observed.fresh(android.os.SystemClock.elapsedRealtime(),HEALTHY_WSS_WINDOW_MS);
    SessionWitness session=fresh?(SessionWitness)observed.identity():null;
    Socket socket=active;boolean open=admitted||socket!=null&&!socket.isClosed();String observedPhase=phase;
    // Current wire fields belong only to that still-admitted session;
    // historical success remains independently available after retirement.
    return new JSONObject().put("transport","direct_wss")
      .put("connected",fresh).put("socket_open",open).put("phase",!fresh&&"connected".equals(observedPhase)?"heartbeat_stale":observedPhase)
      .put("route",session==null?"":session.route())
      .put("wire_last_authenticated_frame_ms",admitted?observed.wireWall():0L)
      .put("last_heartbeat_pong_ms",admitted?observed.pongWall():0L)
      .put("last_unanswered_ping_ms",admitted&&observed.awaitingPing()?observed.pingWall():0L)
      .put("heartbeat_recent",fresh).put("last_success_ms",lastSuccess).put("last_error",lastError)
      .put("last_stage",lastStage).put("last_error_detail",lastErrorDetail)
      .put("requires_github",false).put("phone_outbound_tls",true);
  }
  private static void loop(AgentService owner){
    ConnectivityManager manager=(ConnectivityManager)owner.getSystemService(Context.CONNECTIVITY_SERVICE);
    long retry=1000;
    try{
      while(!stop&&requestedOwner==owner&&owner.ownsAuthorizedService()){
        long revision=networkRevision;
        java.util.List<Network> candidates=candidateNetworks(manager);
        if(candidates.isEmpty()){
          phase="waiting_for_network";lastStage="network";lastError="";lastErrorDetail="";
          retry=1000;
          pause(owner,5000,revision);
          continue;
        }
        // Same Android-owned bearer credential registered with the Windows
        // Control gateway through /api/v1/phone/register. Do not require the
        // unrelated PC pairing preference for phone-first cellular access.
        if(!owner.ownsAuthorizedService())break;
        String key=owner.getSharedPreferences("agent",Context.MODE_PRIVATE).getString("token","");
        if(key==null||key.length()<32){
          phase="unpaired";pause(owner,7000,revision);continue;
        }
        for(Network network:candidates){
          if(stop||requestedOwner!=owner||!routeAllowed(manager,network))break;
          String route=eligibleRoute(manager,network);
          long previousSession=authenticatedSessions;
          try{
          phase="connecting";
          lastStage="endpoint";
          CellularEndpoint endpoint=CellularEndpoint.load(owner);
          socketRoute=route;
          session(owner,manager,network,endpoint,key,route);
          lastError="";lastErrorDetail="";
        }catch(Exception e){
          if(!stop){
            String name=e.getClass().getSimpleName();
            lastError=name;
            String message=e.getMessage()==null?"":e.getMessage();
            // Connection exceptions can embed the provisioned network address.
            lastErrorDetail=message.matches("WSS upgrade HTTP [1-5][0-9][0-9]")
              ||message.equals("Self-hosted cellular endpoint not provisioned")?message:"";
            phase="reconnecting";
            ControlEventJournal.write(owner,"transport_error",lastStage,
              "disconnected",name,0);
            Log.w("AsterionDirectMcp","Direct cellular relay disconnected: "+name);
          }
          }finally{connected=false;WIRE.clear();closeActiveSocket();active=null;socketNetwork=null;socketRoute="";}
          boolean established=previousSession!=authenticatedSessions;
          if(established)retry=1000;
          // Switch only on pre-authentication reachability failure. TLS,
          // authorization and ambiguous command outcomes are never retried
          // automatically against another route.
          if(!NativeRoutePolicy.retryAlternate(lastStage,established))break;
        }
        if(requestedOwner!=owner)break;
        pause(owner,retry,revision);
        retry=Math.min(10000,retry*2);
      }
    }finally{
      synchronized(PhoneDirectMcp.class){
        connected=false;WIRE.clear();phase="stopped";worker=null;STARTED.set(false);
        // Android may recreate the service before its previous thread exits.
        // Start exactly one successor, not a second concurrent session.
        AgentService next=requestedOwner;
        if(next!=null&&next.ownsAuthorizedService())start(next);
      }
    }
  }
  private static void pause(AgentService owner,long ms,long revision){
    synchronized(RETRY){
      if(stop||requestedOwner!=owner||networkRevision!=revision)return;
      try{RETRY.wait(ms);}catch(InterruptedException ignored){Thread.currentThread().interrupt();}
    }
  }
  private static String readLine(InputStream in)throws Exception{
    ByteArrayOutputStream bytes=new ByteArrayOutputStream();
    while(true){
      int c=in.read();
      if(c<0)throw new java.io.EOFException("TLS handshake ended");
      if(c==10)break;
      if(c!=13)bytes.write(c);
      if(bytes.size()>8192)throw new IllegalArgumentException("Oversized WebSocket header");
    }
    return bytes.toString("UTF-8");
  }
  private static String shaAccept(String nonce)throws Exception{
    byte[] digest=MessageDigest.getInstance("SHA-1").digest(
      (nonce+GUID).getBytes(StandardCharsets.US_ASCII));
    return Base64.encodeToString(digest,Base64.NO_WRAP);
  }
  private static void handshake(SSLSocket sock,String bearer,String authority)throws Exception{
    handshake(sock,bearer,authority,PATH);
  }
  static void handshake(SSLSocket sock,String bearer,String authority,String path)throws Exception{
    handshake(sock,bearer,authority,path,null);
  }
  static boolean handshakeDesktop(SSLSocket sock,String bearer,String authority,String view)throws Exception{
    if(view==null||!view.matches("[0-9a-f]{32}\\.[1-9][0-9]{0,18}"))
      throw new IOException("Invalid desktop view continuity");
    try{Long.parseLong(view.substring(view.indexOf('.')+1));}
    catch(NumberFormatException invalid){throw new IOException("Invalid desktop view attempt");}
    return handshake(sock,bearer,authority,"/phone/desktop",view);
  }
  /** Only the already authenticated direct worker LAN route. Its bearer
   * stays in the existing worker initial message, never a new HTTP header. */
  static void handshakePairedDesktopLan(java.net.Socket sock,String authority)throws Exception{
    handshake(sock,null,authority,"/api/v1/stream/desktop",null);
  }
  private static boolean handshake(java.net.Socket sock,String bearer,String authority,String path,String desktopView)throws Exception{
    boolean lan="/api/v1/stream/desktop".equals(path);
    if(!lan&&!PATH.equals(path)&&!"/phone/desktop".equals(path)&&!"/phone/display".equals(path))throw new IOException("Unsupported native upgrade");
    if(lan!=(bearer==null)||desktopView!=null&&!"/phone/desktop".equals(path))throw new IOException("Invalid desktop upgrade authority");
    byte[] nonce=new byte[16];RANDOM.nextBytes(nonce);
    String wsKey=Base64.encodeToString(nonce,Base64.NO_WRAP);
    OutputStream out=sock.getOutputStream();
    String request="GET "+path+" HTTP/1.1\r\n"
      +"Host: "+authority+"\r\n"
      +"Upgrade: websocket\r\n"
      +"Connection: Upgrade\r\n"
      +"Sec-WebSocket-Key: "+wsKey+"\r\n"
      +"Sec-WebSocket-Version: 13\r\n"
      +(bearer==null?"":"Authorization: Bearer "+bearer+"\r\n")
      +(desktopView==null?"":"X-Asterion-Desktop-View: "+desktopView+"\r\n")+"\r\n";
    out.write(request.getBytes(StandardCharsets.US_ASCII));out.flush();
    InputStream in=sock.getInputStream();
    String line=readLine(in);
    if(!line.startsWith("HTTP/1.1 101 ")&&!line.startsWith("HTTP/1.0 101 ")){
      // Only expose numeric response status. Do not reveal headers, bearer,
      // endpoint credentials or an HTML error body in exported diagnostics.
      String[] parts=line.split(" ");
      String status=parts.length>=2&&parts[1].matches("[0-9]{3}")?parts[1]:"unknown";
      throw new java.io.IOException("WSS upgrade HTTP "+status);
    }
    boolean upgraded=false,connection=false,accepted=false,viewAccepted=false;
    for(int i=0;i<64;i++){
      line=readLine(in);
      if(line.isEmpty())break;
      int at=line.indexOf(':');
      if(at<0)continue;
      String key=line.substring(0,at).trim().toLowerCase(java.util.Locale.ROOT);
      String value=line.substring(at+1).trim();
      if("upgrade".equals(key)&&value.equalsIgnoreCase("websocket"))upgraded=true;
      if("connection".equals(key)&&value.toLowerCase(java.util.Locale.ROOT).contains("upgrade"))connection=true;
      if("sec-websocket-accept".equals(key)&&shaAccept(wsKey).equals(value))accepted=true;
      if("x-asterion-desktop-view".equals(key)){
        if(viewAccepted||desktopView==null||!desktopView.equals(value))
          throw new IOException("Invalid desktop view acknowledgement");
        viewAccepted=true;
      }
    }
    if(!upgraded||!connection||!accepted)
      throw new java.io.IOException("Invalid authenticated WSS upgrade response");
    return viewAccepted;
  }
  static void writeMasked(OutputStream out,int opcode,byte[] payload)throws Exception{
    synchronized(out){writeFrame(out,opcode,payload);}
  }
  private static void writeFrame(OutputStream out,int opcode,byte[] payload)throws Exception{
    if(payload.length>8_000_000)throw new IllegalArgumentException("WebSocket response too large");
    out.write(0x80|opcode);
    if(payload.length<126){
      out.write(0x80|payload.length);
    }else if(payload.length<=65535){
      out.write(0x80|126);
      out.write((payload.length>>8)&255);out.write(payload.length&255);
    }else{
      out.write(0x80|127);
      long length=payload.length;
      for(int b=7;b>=0;b--)out.write((int)(length>>>(b*8))&255);
    }
    byte[] mask=new byte[4];RANDOM.nextBytes(mask);out.write(mask);
    // Bounded bulk writes avoid a TLS write/record for every masked byte.
    // Keep RFC 6455 masking across buffer boundaries.
    byte[] block=new byte[Math.min(32768,payload.length)];
    for(int offset=0;offset<payload.length;){
      int n=Math.min(block.length,payload.length-offset);
      for(int i=0;i<n;i++)block[i]=(byte)(payload[offset+i]^mask[(offset+i)&3]);
      out.write(block,0,n);offset+=n;
    }
    out.flush();
  }
  private static long unsigned(InputStream in)throws Exception{
    int c=in.read();if(c<0)throw new java.io.EOFException("WSS disconnected");
    return c;
  }
  static final class Frame {
    final int opcode;final byte[] payload;
    Frame(int op,byte[] b){opcode=op;payload=b;}
  }
  static Frame readFrame(InputStream in)throws Exception{return readFrame(in,8_000_000);}
  static Frame readFrame(InputStream in,int maxPayload)throws Exception{
    int a=(int)unsigned(in);
    // Only an idle timeout BEFORE a frame is safe for a heartbeat.
    // Once a frame starts, a timeout is an incomplete protocol message.
    try{
    int b=(int)unsigned(in);
    if((a&0x80)==0)throw new IllegalArgumentException("Fragmented WSS frames not supported");
    if((b&0x80)!=0)throw new IllegalArgumentException("Server masked a WebSocket frame");
    int opcode=a&0x0f;
    long len=b&0x7f;
    if(len==126){len=(unsigned(in)<<8)|unsigned(in);}
    if(len==127){
      len=0;
      for(int i=0;i<8;i++)len=(len<<8)|unsigned(in);
    }
    if(len<0||len>maxPayload)throw new IllegalArgumentException("WebSocket message exceeds limit");
    byte[] data=in.readNBytes((int)len);
    if(data.length!=(int)len)throw new java.io.EOFException("Truncated WebSocket payload");
    return new Frame(opcode,data);
    }catch(SocketTimeoutException partial){
      throw new IOException("Incomplete authenticated WebSocket frame",partial);
    }
  }
  private static boolean dialCurrent(AgentService owner,ConnectivityManager manager,Network network,
      String route,String pairing){
    return !stop&&requestedOwner==owner&&owner.authenticatedSessionActive(pairing)&&
        routeAllowed(manager,network)&&route.equals(eligibleRoute(manager,network));
  }
  private static void bindDialSocket(AgentService owner,ConnectivityManager manager,Network network,
      String route,String pairing,Socket socket)throws IOException{
    synchronized(RETRY){
      if(!dialCurrent(owner,manager,network,route,pairing)){
        socket.close();throw new IOException("Authenticated native owner or route changed");
      }
      socketNetwork=network;socketRoute=route;active=socket;
    }
  }
  private static SSLSocket openBoundTlsSocket(AgentService owner,ConnectivityManager manager,Network network,
      CellularEndpoint endpoint,String route,String pairing)throws Exception{
    lastStage="dns";
    IOException failure=null;
    for(InetAddress address:endpoint.addresses(network)){
      Socket plain=null;SSLSocket tls=null;
      try{
        if(!dialCurrent(owner,manager,network,route,pairing))
          throw new IOException("Authenticated native owner or route changed");
        lastStage="tcp";
        plain=network.getSocketFactory().createSocket();
        bindDialSocket(owner,manager,network,route,pairing,plain);
        plain.setTcpNoDelay(true);plain.setKeepAlive(true);
        plain.connect(new InetSocketAddress(address,endpoint.port),4000);
        if(!dialCurrent(owner,manager,network,route,pairing))
          throw new IOException("Authenticated native owner or route changed");
        lastStage="tls_handshake";
        tls=(SSLSocket)endpoint.factory.createSocket(
          plain,endpoint.host,endpoint.port,true);
        bindDialSocket(owner,manager,network,route,pairing,tls);
        SSLParameters options=tls.getSSLParameters();
        options.setEndpointIdentificationAlgorithm("HTTPS");
        tls.setSSLParameters(options);
        tls.setSoTimeout(10000);
        tls.startHandshake();
        if(!dialCurrent(owner,manager,network,route,pairing))
          throw new IOException("Authenticated native owner or route changed");
        return tls;
      }catch(IOException e){
        failure=e;
        if(tls!=null)try{tls.close();}catch(Exception ignored){}
        if(plain!=null)try{plain.close();}catch(Exception ignored){}
        if(!dialCurrent(owner,manager,network,route,pairing))throw e;
      }
    }
    if(failure!=null)throw failure;
    throw new IOException("No route to the authenticated Control endpoint");
  }
  private static void writeSessionFrame(ConnectivityManager manager,SessionWitness witness,OutputStream out,
      int opcode,byte[] payload)throws Exception{
    // The existing relay has a bounded response deadline. A TLS write (or
    // waiting for another writer) must not hold that exact wire forever.
    java.util.concurrent.ScheduledFuture<?> deadline=RESPONSE_DEADLINES.schedule(()->{
      try{witness.socket().close();}catch(IOException ignored){}
    },22,java.util.concurrent.TimeUnit.SECONDS);
    try{
      synchronized(out){
        if(!admittedSession(manager,witness))throw new IOException("Original authenticated session changed");
        writeFrame(out,opcode,payload);
      }
    }finally{deadline.cancel(false);}
  }
  private static JSONObject inboundBusy(JSONObject rpc)throws Exception{
    return new JSONObject().put("jsonrpc","2.0").put("id",rpc.opt("id"))
        .put("error",new JSONObject().put("code",-32052)
          .put("message","Native phone command busy before admission")
          .put("data",new JSONObject().put("effect_dispatched",false)));
  }
  private static void replyInbound(ConnectivityManager manager,SessionWitness witness,OutputStream out,
      String requestId,JSONObject rpc,JSONObject answer)throws Exception{
    if(answer==null)answer=new JSONObject().put("jsonrpc","2.0")
        .put("id",rpc.opt("id")).put("result",new JSONObject());
    JSONObject response=new JSONObject().put("id",requestId).put("rpc",answer);
    writeSessionFrame(manager,witness,out,1,response.toString().getBytes(StandardCharsets.UTF_8));
    if(admittedSession(manager,witness))lastSuccess=System.currentTimeMillis();
  }
  private static void session(AgentService owner,ConnectivityManager manager,Network network,
      CellularEndpoint endpoint,String pairedToken,String route)throws Exception{
    try(SSLSocket sock=openBoundTlsSocket(owner,manager,network,endpoint,route,pairedToken)){
      if(!dialCurrent(owner,manager,network,route,pairedToken))
        throw new IOException("Authenticated native route changed");
      sock.setSoTimeout(20000);
      lastStage="wss_upgrade";handshake(sock,pairedToken,endpoint.authority());
      SessionWitness witness=new SessionWitness(owner,sock,network,route,()->owner.authenticatedSessionActive(pairedToken));
      synchronized(RETRY){
        if(stop||requestedOwner!=owner||active!=sock||sock.isClosed()||!network.equals(socketNetwork)||!route.equals(socketRoute)||
            !routeAllowed(manager,network)||!route.equals(eligibleRoute(manager,network))||!witness.authorized().getAsBoolean())
          throw new IOException("Authenticated native route or pairing changed");
        long wall=System.currentTimeMillis();
        WIRE.authenticated(witness,wall,android.os.SystemClock.elapsedRealtime());
        authenticatedSessions++;lastSuccess=wall;
        connected=true;phase="connected";lastStage="connected";lastError="";lastErrorDetail="";
      }
      ControlEventJournal.write(owner,"transport_connected","wss_upgrade","connected","authenticated",0);
      InputStream in=sock.getInputStream();OutputStream out=sock.getOutputStream();
      WindowsReverseRpc.Session reverse=WindowsReverseRpc.attach(owner,sock,out,
        ()->currentWire(manager,WIRE.snapshot())&&WIRE.active(witness));
      try{while(!stop){
        Frame frame;
        try{frame=readFrame(in);}
        catch(SocketTimeoutException timeout){
          if(!admittedSession(manager,witness))break;
          long now=android.os.SystemClock.elapsedRealtime();
          DirectWireHealth.Observation health=WIRE.snapshot();
          if(health==null||health.identity()!=witness)break;
          if(health.pingExpired(now,HEARTBEAT_GRACE_MS))
            throw new IOException("Authenticated WSS heartbeat was not acknowledged");
          if(!health.awaitingPing()&&WIRE.ping(witness,System.currentTimeMillis(),now))
            writeSessionFrame(manager,witness,out,9,new byte[0]);
          continue;
        }
        if(!admittedSession(manager,witness))break;
        if(frame.opcode==8)break;
        long wireWall=System.currentTimeMillis(),wireElapsed=android.os.SystemClock.elapsedRealtime();
        if(frame.opcode==9){
          if(!WIRE.frame(witness,wireWall,wireElapsed,false,false))break;
          writeSessionFrame(manager,witness,out,10,frame.payload);continue;
        }
        if(frame.opcode==10){
          if(!WIRE.frame(witness,wireWall,wireElapsed,true,true))break;
          continue;
        }
        if(frame.opcode!=1)throw new IllegalArgumentException("Unknown WebSocket frame type");
        if(!WIRE.frame(witness,wireWall,wireElapsed,false,true))break;
        JSONObject event=new JSONObject(new String(frame.payload,StandardCharsets.UTF_8));
        if(event.has("windows_response")){reverse.receive(event);continue;}
        String id=event.optString("id","");
        JSONObject rpc=event.optJSONObject("rpc");
        if(!id.matches("[a-f0-9]{32}")||rpc==null)continue;
        if(!admittedSession(manager,witness))break;
        // A ping is wire liveness only. All other inbound calls preserve
        // the original one-operation admission and never queue behind an
        // already-dispatched effect. The reader remains available for the
        // Windows reverse receipts on which that operation may depend.
        if("ping".equals(rpc.optString("method",""))){
          replyInbound(manager,witness,out,id,rpc,AndroidMcp.handle(owner,rpc));
          continue;
        }
        boolean accepted=INBOUND.submit(()->{
          try{
            if(!admittedSession(manager,witness))return;
            JSONObject answer=PartnerRemoteAuthority.incoming(owner,()->admittedSession(manager,witness),()->AndroidMcp.handle(owner,rpc));
            if(!admittedSession(manager,witness))return;
            replyInbound(manager,witness,out,id,rpc,answer);
          }catch(Exception unavailable){
            // Exact prior wire only. The caller must reconcile any admitted
            // operation; do not synthesize a receipt or resend on reconnect.
            try{witness.socket().close();}catch(IOException ignored){}
          }
        });
        if(!accepted)replyInbound(manager,witness,out,id,rpc,inboundBusy(rpc));
      }}finally{
        WIRE.retire(witness);WindowsReverseRpc.detach(reverse);
      }
    }
  }
}
