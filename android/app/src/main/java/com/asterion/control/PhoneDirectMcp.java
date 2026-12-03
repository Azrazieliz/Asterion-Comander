package com.asterion.control;

import android.content.Context;
import android.content.SharedPreferences;
import android.net.ConnectivityManager;
import android.net.Network;
import android.net.NetworkCapabilities;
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
import java.util.UUID;
import java.util.concurrent.CompletableFuture;
import java.util.concurrent.ConcurrentHashMap;
import java.util.concurrent.TimeUnit;
import java.util.concurrent.atomic.AtomicBoolean;
import javax.net.ssl.SSLParameters;
import javax.net.ssl.SSLSocket;

/** Pinned TLS RPC using the existing Android pairing. */
final class PhoneDirectMcp {
  private static final String PATH="/phone/live";
  private static final String GUID="258EAFA5-E914-47DA-95CA-C5AB0DC85B11";
  private static final SecureRandom RANDOM=new SecureRandom();
  private static final AtomicBoolean STARTED=new AtomicBoolean(false);
  private static volatile boolean stop=false,connected=false;
  private static volatile Socket active;
  private static volatile WindowsLink windowsLink;
  private static volatile String phase="stopped",lastError="",lastStage="idle",lastErrorDetail="";
  private static volatile Network socketNetwork;
  private static volatile Network vpnFallbackNetwork;
  private static volatile Context appContext;
  private static volatile long lastSuccess=0;
  private static volatile long lastWireResponseMs=0;
  private static volatile long lastPongMs=0;
  private static volatile long outstandingPingAtMs=0;
  private static final long HEALTHY_WSS_WINDOW_MS=65000L;
  private static final long HEARTBEAT_GRACE_MS=35000L;
  private static final Object RETRY=new Object();
  private static volatile long networkRevision=0;
  private static Thread worker;
  private static AgentService requestedOwner;
  private PhoneDirectMcp(){}

  static Network defaultNetwork(Context context){
    ConnectivityManager manager=context.getSystemService(ConnectivityManager.class);
    return manager==null?null:manager.getActiveNetwork();
  }

  static String routeMode(Context context){
    ConnectivityManager manager=context.getSystemService(ConnectivityManager.class);
    return routeMode(manager,manager==null?null:manager.getActiveNetwork());
  }

  private static String routeMode(ConnectivityManager manager,Network network){
    return PairedRoutePolicy.mode(CellularEndpoint.isCellular(manager,network),
      isVpn(manager,network),network!=null&&network.equals(vpnFallbackNetwork));
  }

  static boolean relayRoute(Context context){return !"lan".equals(routeMode(context));}

  private static boolean isVpn(ConnectivityManager manager,Network network){
    NetworkCapabilities capabilities=manager==null||network==null?null:manager.getNetworkCapabilities(network);
    return capabilities!=null&&capabilities.hasTransport(NetworkCapabilities.TRANSPORT_VPN);
  }

  static void privateRouteFailed(Context context,Network attemptedNetwork){
    ConnectivityManager manager=context.getSystemService(ConnectivityManager.class);
    Network current=manager==null?null:manager.getActiveNetwork();
    if(!isVpn(manager,current)||!current.equals(attemptedNetwork)||current.equals(vpnFallbackNetwork))return;
    vpnFallbackNetwork=current;
    networkChanged();
  }

  static JSONObject windowsRequest(String method,String path,String token,JSONObject body)throws Exception{
    WindowsLink link=windowsLink;
    Context owner=appContext;
    Network route=socketNetwork;
    if(link==null||!connected||owner==null||route==null||!route.equals(defaultNetwork(owner)))
      throw new IOException("Paired Windows relay is reconnecting");
    if(token==null||token.length()<32)throw new IOException("Windows pairing authorization unavailable");
    return link.request(new JSONObject().put("method",method).put("path",path)
      .put("token",token).put("body",body==null?JSONObject.NULL:body));
  }

  private static final class WindowsLink {
    final OutputStream output;
    final ConcurrentHashMap<String,CompletableFuture<JSONObject>> pending=new ConcurrentHashMap<>();
    private boolean closed;
    WindowsLink(OutputStream output){this.output=output;}
    JSONObject request(JSONObject request)throws Exception{
      String id=UUID.randomUUID().toString().replace("-","");
      CompletableFuture<JSONObject> result=new CompletableFuture<>();
      synchronized(this){
        if(closed)throw new IOException("Paired Windows relay is reconnecting");
        if(pending.size()>=4)throw new IOException("Windows request capacity reached");
        pending.put(id,result);
      }
      try{
        JSONObject message=new JSONObject().put("id",id).put("pc_request",request);
        writeMasked(output,1,message.toString().getBytes(StandardCharsets.UTF_8));
        return result.get(11,TimeUnit.SECONDS);
      }finally{pending.remove(id);}
    }
    void accept(String id,JSONObject answer){
      CompletableFuture<JSONObject> request=pending.get(id);
      if(request!=null)request.complete(answer);
    }
    synchronized void close(){
      closed=true;
      for(CompletableFuture<JSONObject> result:pending.values())
        result.completeExceptionally(new IOException("Paired Windows relay disconnected; outcome unknown"));
      pending.clear();
    }
  }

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
      Network current=manager==null?null:manager.getActiveNetwork();
      if(vpnFallbackNetwork!=null&&!vpnFallbackNetwork.equals(current))vpnFallbackNetwork=null;
      if(current!=null&&current.equals(socketNetwork)&&!"lan".equals(routeMode(manager,current)))return;
    }
    closeActiveSocket();
    synchronized(RETRY){
      networkRevision++;
      RETRY.notifyAll();
    }
  }
  private static void closeActiveSocket(){
    Socket sock=active;
    if(sock!=null)try{sock.close();}catch(Exception ignored){}
  }
  static synchronized void stop(){
    requestedOwner=null;
    stop=true;
    // Explicit service shutdown must close even an unchanged bound network.
    closeActiveSocket();
    Thread thread=worker;
    if(thread!=null)thread.interrupt();
  }
  static JSONObject status()throws Exception{
    long age=System.currentTimeMillis()-lastWireResponseMs;
    Context owner=appContext;
    ConnectivityManager manager=owner==null?null:owner.getSystemService(ConnectivityManager.class);
    Network current=manager==null?null:manager.getActiveNetwork();
    String mode=routeMode(manager,current);
    boolean fresh=owner!=null&&!"lan".equals(mode)&&connected&&
      current!=null&&current.equals(socketNetwork)&&lastWireResponseMs>0&&
      age>=0&&age<=HEALTHY_WSS_WINDOW_MS;
    return new JSONObject().put("transport","direct_wss")
      .put("connected",fresh).put("socket_open",connected).put("phase",phase)
      .put("route",fresh?("vpn".equals(mode)?"self_hosted_vpn":"self_hosted_cellular"):"")
      .put("wire_last_authenticated_frame_ms",lastWireResponseMs)
      .put("last_heartbeat_pong_ms",lastPongMs)
      .put("last_unanswered_ping_ms",outstandingPingAtMs)
      .put("heartbeat_recent",fresh)
      .put("last_success_ms",lastSuccess).put("last_error",lastError)
      .put("last_stage",lastStage).put("last_error_detail",lastErrorDetail)
      .put("requires_github",false).put("phone_outbound_tls",true);
  }
  private static void loop(AgentService owner){
    ConnectivityManager manager=(ConnectivityManager)owner.getSystemService(Context.CONNECTIVITY_SERVICE);
    long retry=2800;
    try{
      while(!stop){
        long revision=networkRevision;
        Network network=manager==null?null:manager.getActiveNetwork();
        if("lan".equals(routeMode(manager,network))){
          phase="waiting_for_cellular";lastStage="network";lastError="";lastErrorDetail="";
          retry=2800;
          pause(15000,revision);
          continue;
        }
        // Same Android-owned bearer credential registered with the Windows
        // Control gateway through /api/v1/phone/register. Do not require the
        // unrelated PC pairing preference for phone-first cellular access.
        String key=AgentService.token(owner);
        if(key==null||key.length()<32){
          phase="unpaired";pause(7000,revision);continue;
        }
        long previousSuccess=lastSuccess;
        try{
          phase="connecting";
          lastStage="endpoint";
          CellularEndpoint endpoint=CellularEndpoint.load(owner);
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
        }finally{connected=false;closeActiveSocket();active=null;socketNetwork=null;}
        if(previousSuccess!=lastSuccess)retry=2800;
        pause(retry,revision);
        retry=Math.min(30000,retry*2);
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
    byte[] nonce=new byte[16];RANDOM.nextBytes(nonce);
    String wsKey=Base64.encodeToString(nonce,Base64.NO_WRAP);
    OutputStream out=sock.getOutputStream();
    String request="GET "+PATH+" HTTP/1.1\r\n"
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
  private static void writeMasked(OutputStream out,int opcode,byte[] payload)throws Exception{
    if(payload.length>8_000_000)throw new IllegalArgumentException("WebSocket response too large");
    synchronized(out){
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
    byte[] block=new byte[Math.min(8192,payload.length)];
    for(int offset=0;offset<payload.length;offset+=block.length){
      int count=Math.min(block.length,payload.length-offset);
      for(int i=0;i<count;i++)block[i]=(byte)(payload[offset+i]^mask[(offset+i)%4]);
      out.write(block,0,count);
    }
    out.flush();
    }
  }
  private static long unsigned(InputStream in)throws Exception{
    int c=in.read();if(c<0)throw new java.io.EOFException("WSS disconnected");
    return c;
  }
  private static final class Frame {
    final int opcode;final byte[] payload;
    Frame(int op,byte[] b){opcode=op;payload=b;}
  }
  private static Frame readFrame(InputStream in)throws Exception{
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
    if(len<0||len>8_000_000)throw new IllegalArgumentException("WebSocket message exceeds limit");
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
        if(stop||!network.equals(manager.getActiveNetwork()))
          throw new IOException("Paired relay route changed");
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
      if(stop||!network.equals(manager.getActiveNetwork()))
        throw new IOException("Paired relay route changed");
      sock.setSoTimeout(20000);
      lastStage="wss_upgrade";handshake(sock,pairedToken,endpoint.authority());
      connected=true;phase="connected";lastStage="connected";lastError="";lastErrorDetail="";lastSuccess=System.currentTimeMillis();
      lastWireResponseMs=lastSuccess;
      lastPongMs=0;
      outstandingPingAtMs=0;
      ControlEventJournal.write(owner,"transport_connected","wss_upgrade","connected","authenticated",0);
      InputStream in=sock.getInputStream();OutputStream out=sock.getOutputStream();
      WindowsLink link=new WindowsLink(out);
      windowsLink=link;
      try{
      while(!stop){
        Frame frame;
        try{frame=readFrame(in);}
        catch(SocketTimeoutException timeout){
          if(stop||!pairedToken.equals(AgentService.token(owner)))break;
          long now=System.currentTimeMillis();
          if(outstandingPingAtMs>0 &&
             now-outstandingPingAtMs>HEARTBEAT_GRACE_MS)
            throw new IOException("Authenticated WSS heartbeat was not acknowledged");
          if(outstandingPingAtMs==0){
            outstandingPingAtMs=now;
            writeMasked(out,9,new byte[0]);
          }
          continue;
        }
        if(stop||!pairedToken.equals(AgentService.token(owner)))break;
        if(frame.opcode==8)break;
        if(frame.opcode==9){
          lastWireResponseMs=System.currentTimeMillis();
          writeMasked(out,10,frame.payload);continue;
        }
        if(frame.opcode==10){
          lastPongMs=System.currentTimeMillis();
          lastWireResponseMs=lastPongMs;
          outstandingPingAtMs=0;
          continue;
        }
        if(frame.opcode!=1)throw new IllegalArgumentException("Unknown WebSocket frame type");
        lastWireResponseMs=System.currentTimeMillis();
        outstandingPingAtMs=0;
        JSONObject event=new JSONObject(new String(frame.payload,StandardCharsets.UTF_8));
        String id=event.optString("id","");
        JSONObject pcAnswer=event.optJSONObject("pc_response");
        if(pcAnswer!=null){link.accept(id,pcAnswer);continue;}
        JSONObject rpc=event.optJSONObject("rpc");
        if(!id.matches("[a-f0-9]{32}")||rpc==null)continue;
        JSONObject answer=AndroidMcp.handle(owner,rpc);
        if(answer==null)answer=new JSONObject().put("jsonrpc","2.0")
          .put("id",rpc.opt("id")).put("result",new JSONObject());
        JSONObject response=new JSONObject().put("id",id).put("rpc",answer);
        writeMasked(out,1,response.toString().getBytes(StandardCharsets.UTF_8));
        lastSuccess=System.currentTimeMillis();
      }
      }finally{windowsLink=null;link.close();}
    }
  }
}
