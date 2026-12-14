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
    Network candidate=socketNetwork;
    return boundToNetwork(context,candidate,eligibleRoute(manager,candidate))?candidate:null;
  }
  private static volatile Context appContext;
  private static volatile long lastSuccess=0;
  private static volatile String sessionEpoch="";
  private static volatile long lastWireResponseMs=0;
  private static volatile long lastWireElapsed=0;
  private static volatile long unansweredSinceElapsed=0;
  private static volatile long lastPongMs=0;
  private static volatile long lastPongElapsed=0;
  private static volatile long outstandingPingAtMs=0;
  private static final long HEALTHY_WSS_WINDOW_MS=65000L;
  private static final long HEARTBEAT_GRACE_MS=35000L;
  private static final Object RETRY=new Object();
  private static volatile long networkRevision=0;
  private static java.util.List<Network> observedNetworks=java.util.Collections.emptyList();
  private static Thread worker;
  private static AgentService requestedOwner;
  private PhoneDirectMcp(){}

  static synchronized void start(AgentService owner){
    requestedOwner=owner;
    if(!STARTED.compareAndSet(false,true))return;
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
        if(invalid){connected=false;closeActiveSocket();}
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
    stop=true;
    connected=false;
    // Explicit service shutdown must close even an unchanged bound network.
    closeActiveSocket();
    Thread thread=worker;
    if(thread!=null)thread.interrupt();
  }
  static boolean boundToNetwork(Context context,Network expected,String route){
    ConnectivityManager manager=context.getSystemService(ConnectivityManager.class);
    long age=android.os.SystemClock.elapsedRealtime()-lastWireElapsed;
    return !stop&&connected&&VpnEvidencePolicy.freshNativeWire(lastWireResponseMs,age,HEALTHY_WSS_WINDOW_MS)&&
        expected!=null&&expected.equals(socketNetwork)&&route.equals(socketRoute)&&
        routeAllowed(manager,expected)&&route.equals(eligibleRoute(manager,expected));
  }
  static JSONObject status()throws Exception{
    long age=android.os.SystemClock.elapsedRealtime()-lastWireElapsed;
    Context context=appContext;
    ConnectivityManager manager=context==null?null:context.getSystemService(ConnectivityManager.class);
    boolean fresh=connected&&lastWireResponseMs>0&&
      age>=0&&age<=HEALTHY_WSS_WINDOW_MS&&routeAllowed(manager,socketNetwork);
    return new JSONObject().put("transport","direct_wss")
      .put("connected",fresh).put("socket_open",connected).put("phase",phase)
      .put("route",fresh?socketRoute:"").put("session_epoch",fresh?sessionEpoch:"")
      .put("wire_last_authenticated_frame_ms",lastWireResponseMs)
      .put("wire_last_authenticated_elapsed",lastWireElapsed)
      .put("last_heartbeat_pong_ms",lastPongMs)
      .put("last_heartbeat_pong_elapsed",lastPongElapsed)
      .put("last_unanswered_ping_ms",outstandingPingAtMs)
      .put("heartbeat_recent",fresh)
      .put("last_success_ms",lastSuccess).put("last_error",lastError)
      .put("last_stage",lastStage).put("last_error_detail",lastErrorDetail)
      .put("requires_github",false).put("phone_outbound_tls",true);
  }
  private static void loop(AgentService owner){
    ConnectivityManager manager=(ConnectivityManager)owner.getSystemService(Context.CONNECTIVITY_SERVICE);
    long retry=1000;
    try{
      while(!stop){
        long revision=networkRevision;
        java.util.List<Network> candidates=candidateNetworks(manager);
        if(candidates.isEmpty()){
          phase="waiting_for_network";lastStage="network";lastError="";lastErrorDetail="";
          retry=1000;
          pause(5000,revision);
          continue;
        }
        // Same Android-owned bearer credential registered with the Windows
        // Control gateway through /api/v1/phone/register. Do not require the
        // unrelated PC pairing preference for phone-first cellular access.
        String key=AgentService.token(owner);
        if(key==null||key.length()<32){
          phase="unpaired";pause(7000,revision);continue;
        }
        for(Network network:candidates){
          if(stop||!routeAllowed(manager,network))break;
          String route=eligibleRoute(manager,network);
          long previousSuccess=lastSuccess;
          try{
          phase="connecting";
          lastStage="endpoint";
          CellularEndpoint endpoint=CellularEndpoint.load(owner);
          socketRoute=route;
          session(owner,manager,network,endpoint,key);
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
          }finally{connected=false;closeActiveSocket();active=null;socketNetwork=null;socketRoute="";}
          boolean established=previousSuccess!=lastSuccess;
          if(established)retry=1000;
          // Switch only on pre-authentication reachability failure. TLS,
          // authorization and ambiguous command outcomes are never retried
          // automatically against another route.
          if(!NativeRoutePolicy.retryAlternate(lastStage,established))break;
        }
        pause(retry,revision);
        retry=Math.min(10000,retry*2);
      }
    }finally{
      synchronized(PhoneDirectMcp.class){
        connected=false;phase="stopped";worker=null;STARTED.set(false);
        // Android may recreate the service before its previous thread exits.
        // Start exactly one successor, not a second concurrent session.
        AgentService next=requestedOwner;
        if(next!=null)start(next);
      }
    }
  }
  private static void pause(long ms,long revision){
    synchronized(RETRY){
      if(stop||networkRevision!=revision)return;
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
    if(!PATH.equals(path)&&!"/phone/desktop".equals(path)&&!"/phone/display".equals(path))throw new IOException("Unsupported native upgrade");
    byte[] nonce=new byte[16];RANDOM.nextBytes(nonce);
    String wsKey=Base64.encodeToString(nonce,Base64.NO_WRAP);
    OutputStream out=sock.getOutputStream();
    String request="GET "+path+" HTTP/1.1\r\n"
      +"Host: "+authority+"\r\n"
      +"Upgrade: websocket\r\n"
      +"Connection: Upgrade\r\n"
      +"Sec-WebSocket-Key: "+wsKey+"\r\n"
      +"Sec-WebSocket-Version: 13\r\n"
      +"Authorization: Bearer "+bearer+"\r\n\r\n";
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
    boolean upgraded=false,connection=false,accepted=false;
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
    }
    if(!upgraded||!connection||!accepted)
      throw new java.io.IOException("Invalid authenticated WSS upgrade response");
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
  private static SSLSocket openBoundTlsSocket(ConnectivityManager manager,Network network,
      CellularEndpoint endpoint)throws Exception{
    lastStage="dns";
    IOException failure=null;
    for(InetAddress address:endpoint.addresses(network)){
      Socket plain=null;
      try{
        if(stop||!routeAllowed(manager,network))
          throw new IOException("Authenticated native route changed");
        lastStage="tcp";
        plain=network.getSocketFactory().createSocket();
        socketNetwork=network;
        active=plain;
        plain.setTcpNoDelay(true);plain.setKeepAlive(true);
        plain.connect(new InetSocketAddress(address,endpoint.port),4000);
        lastStage="tls_handshake";
        SSLSocket tls=(SSLSocket)endpoint.factory.createSocket(
          plain,endpoint.host,endpoint.port,true);
        active=tls;
        SSLParameters options=tls.getSSLParameters();
        options.setEndpointIdentificationAlgorithm("HTTPS");
        tls.setSSLParameters(options);
        tls.setSoTimeout(10000);
        tls.startHandshake();
        return tls;
      }catch(IOException e){
        failure=e;
        if(plain!=null)try{plain.close();}catch(Exception ignored){}
      }
    }
    if(failure!=null)throw failure;
    throw new IOException("No route to the authenticated Control endpoint");
  }
  private static void session(AgentService owner,ConnectivityManager manager,Network network,
      CellularEndpoint endpoint,String pairedToken)throws Exception{
    try(SSLSocket sock=openBoundTlsSocket(manager,network,endpoint)){
      if(stop||!routeAllowed(manager,network))
        throw new IOException("Authenticated native route changed");
      sock.setSoTimeout(20000);
      lastStage="wss_upgrade";handshake(sock,pairedToken,endpoint.authority());
      sessionEpoch=java.util.UUID.randomUUID().toString();connected=true;phase="connected";lastStage="connected";lastError="";lastErrorDetail="";lastSuccess=System.currentTimeMillis();
      lastWireResponseMs=lastSuccess;
      lastWireElapsed=android.os.SystemClock.elapsedRealtime();
      lastPongMs=0;lastPongElapsed=0;
      outstandingPingAtMs=0;
      ControlEventJournal.write(owner,"transport_connected","wss_upgrade","connected","authenticated",0);
      InputStream in=sock.getInputStream();OutputStream out=sock.getOutputStream();
      WindowsReverseRpc.Session reverse=WindowsReverseRpc.attach(owner,sock,out,
        ()->!stop&&connected&&active==sock&&routeAllowed(manager,network)&&owner.authenticatedSessionActive(pairedToken));
      try{while(!stop){
        Frame frame;
        try{frame=readFrame(in);}
        catch(SocketTimeoutException timeout){
          if(stop||!routeAllowed(manager,network)||!owner.authenticatedSessionActive(pairedToken))break;
          long now=android.os.SystemClock.elapsedRealtime();
          if(outstandingPingAtMs>0 &&
             now-unansweredSinceElapsed>HEARTBEAT_GRACE_MS)
            throw new IOException("Authenticated WSS heartbeat was not acknowledged");
          if(outstandingPingAtMs==0){
            outstandingPingAtMs=System.currentTimeMillis();
            unansweredSinceElapsed=now;
            writeMasked(out,9,new byte[0]);
          }
          continue;
        }
        if(stop||!routeAllowed(manager,network)||!owner.authenticatedSessionActive(pairedToken))break;
        if(frame.opcode==8)break;
        if(frame.opcode==9){
          lastWireResponseMs=System.currentTimeMillis();
          lastWireElapsed=android.os.SystemClock.elapsedRealtime();
          writeMasked(out,10,frame.payload);continue;
        }
        if(frame.opcode==10){
          lastPongMs=System.currentTimeMillis();lastPongElapsed=android.os.SystemClock.elapsedRealtime();
          lastWireResponseMs=lastPongMs;
          lastWireElapsed=android.os.SystemClock.elapsedRealtime();
          outstandingPingAtMs=0;
          continue;
        }
        if(frame.opcode!=1)throw new IllegalArgumentException("Unknown WebSocket frame type");
        lastWireResponseMs=System.currentTimeMillis();
        lastWireElapsed=android.os.SystemClock.elapsedRealtime();
        outstandingPingAtMs=0;
        JSONObject event=new JSONObject(new String(frame.payload,StandardCharsets.UTF_8));
        if(event.has("windows_response")){reverse.receive(event);continue;}
        String id=event.optString("id","");
        JSONObject rpc=event.optJSONObject("rpc");
        if(!id.matches("[a-f0-9]{32}")||rpc==null)continue;
        if(stop||!routeAllowed(manager,network)||!owner.authenticatedSessionActive(pairedToken))break;
        JSONObject answer=AndroidMcp.handle(owner,rpc);
        // Never release a result through a stopped or rotated pairing.
        if(stop||!routeAllowed(manager,network)||!owner.authenticatedSessionActive(pairedToken))break;
        if(answer==null)answer=new JSONObject().put("jsonrpc","2.0")
          .put("id",rpc.opt("id")).put("result",new JSONObject());
        JSONObject response=new JSONObject().put("id",id).put("rpc",answer);
        writeMasked(out,1,response.toString().getBytes(StandardCharsets.UTF_8));
        lastSuccess=System.currentTimeMillis();
      }}finally{
        WindowsReverseRpc.detach(reverse);
      }
    }
  }
}
