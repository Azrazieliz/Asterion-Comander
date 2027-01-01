package com.asterion.control;

import android.content.Context;
import android.net.ConnectivityManager;
import android.net.Network;
import android.os.SystemClock;
import java.io.IOException;
import java.io.InputStream;
import java.io.OutputStream;
import java.net.InetAddress;
import java.net.InetSocketAddress;
import java.net.Socket;
import java.net.SocketTimeoutException;
import java.nio.ByteBuffer;
import javax.net.ssl.SSLParameters;
import javax.net.ssl.SSLSocket;

/** Separate bounded TLS display channel. It has no RPC or input dispatch.
 * Only the paired relay may request a fresh frame, and Android consent and
 * the exact active network are rechecked every time pixels leave the device.
 */
final class PhoneDisplayRelay implements AutoCloseable {
  private final AgentService owner;
  private final ConnectivityManager networkManager;
  private volatile boolean closed;
  private volatile Socket active;
  private volatile Network boundNetwork;
  private volatile long boundCaptureSession;
  private volatile String boundPairing="";
  private volatile long writingSince=-1L,lastSentAt=-1L;
  private volatile boolean authenticated;
  private Thread worker;

  PhoneDisplayRelay(AgentService owner){
    this.owner=owner;
    networkManager=owner.getSystemService(ConnectivityManager.class);
  }
  synchronized void start(){
    if(closed||worker!=null||networkManager==null)return;
    worker=new Thread(this::run,"asterion-phone-display");worker.setDaemon(true);worker.start();
  }
  void networkChanged(){
    Socket sock=active;Network source=boundNetwork;
    if(sock!=null&&source!=null&&!source.equals(PhoneDirectMcp.authenticatedNetwork(owner)))closeSocket(sock);
  }
  synchronized void retireCapture(long session){
    if(session<=0||session!=boundCaptureSession)return;
    authenticated=false;closeSocket(active);
  }
  org.json.JSONObject status()throws Exception{
    Network network=boundNetwork;
    boolean connected=authenticated&&authorized(network,
        PhoneDirectMcp.eligibleRoute(networkManager,network),boundPairing,boundCaptureSession);
    long sent=lastSentAt;
    long age=sent<0L?-1L:SystemClock.elapsedRealtime()-sent;
    return new org.json.JSONObject().put("separate_authenticated_wss",connected)
        .put("frame_write_age_ms",connected&&age>=0L?age:-1L)
        .put("control_input_on_display_channel",false)
        .put("receiver_presentation_verified",false);
  }
  void watchdog(){
    Socket sock=active;
    long started=writingSince;
    // A socket read deadline does not bound a blocked TLS write.
    if(sock!=null&&sock==active&&started>=0&&SystemClock.elapsedRealtime()-started>2500L)
      closeSocket(sock);
  }
  @Override public synchronized void close(){
    closed=true;authenticated=false;closeSocket(active);
    if(worker!=null)worker.interrupt();
  }
  private static void closeSocket(Socket sock){
    if(sock!=null)try{sock.close();}catch(IOException ignored){}
  }
  private synchronized void bind(Socket sock,Network network,String route,String pairing,long session)throws IOException{
    if(!authorized(network,route,pairing,session)){closeSocket(sock);throw new IOException("Phone display consent changed");}
    boundCaptureSession=session;boundPairing=pairing;boundNetwork=network;active=sock;
  }
  private String existingPairing(){
    return owner.getSharedPreferences("agent",Context.MODE_PRIVATE).getString("token","");
  }
  private boolean authorized(Network network,String route,String pairing,long session){
    return !closed&&session>0&&session==CaptureService.activeSession()&&owner.authenticatedSessionActive(pairing)&&
        ControlSecurityPolicy.canRemote(owner,"GET","/stream")&&
        ControlSecurityPolicy.canTool(owner,"control_phone_screen")&&
        network!=null&&!route.isEmpty()&&PhoneDirectMcp.boundToNetwork(owner,network,route);
  }
  private void run(){
    long retry=500L;
    while(!closed&&!Thread.currentThread().isInterrupted()){
      try{
        String pairing=existingPairing();
        long session=CaptureService.activeSession();
        Network network=PhoneDirectMcp.authenticatedNetwork(owner);
        String route=PhoneDirectMcp.eligibleRoute(networkManager,network);
        if(!authorized(network,route,pairing,session)||CaptureService.currentFrame(2500L)==null){
          retry=500L;Thread.sleep(retry);continue;
        }
        try(SSLSocket connection=dial(network,route,pairing,session)){
          retry=500L;lastSentAt=-1L;authenticated=true;
          publish(connection,network,route,pairing,session);
        }finally{authenticated=false;active=null;boundNetwork=null;boundCaptureSession=0L;boundPairing="";}
      }catch(InterruptedException stopped){Thread.currentThread().interrupt();return;}
      catch(Exception unavailable){active=null;boundNetwork=null;boundCaptureSession=0L;boundPairing="";}
      if(closed)return;
      try{Thread.sleep(retry);retry=Math.min(12000L,retry*2);}
      catch(InterruptedException stopped){Thread.currentThread().interrupt();return;}
    }
  }
  private SSLSocket dial(Network network,String route,String pairing,long session)throws Exception{
    CellularEndpoint endpoint=CellularEndpoint.load(owner);
    for(InetAddress address:endpoint.addresses(network)){
      Socket plain=null;SSLSocket tls=null;
      try{
        if(!authorized(network,route,pairing,session))throw new IOException("Phone display authorization changed");
        plain=network.getSocketFactory().createSocket();
        bind(plain,network,route,pairing,session);plain.setTcpNoDelay(true);
        plain.connect(new InetSocketAddress(address,endpoint.port),4000);
        tls=(SSLSocket)endpoint.factory.createSocket(plain,endpoint.host,endpoint.port,true);
        bind(tls,network,route,pairing,session);
        SSLParameters parameters=tls.getSSLParameters();parameters.setEndpointIdentificationAlgorithm("HTTPS");
        tls.setSSLParameters(parameters);tls.setSoTimeout(5000);tls.startHandshake();
        if(!authorized(network,route,pairing,session))throw new IOException("Phone display authorization changed");
        PhoneDirectMcp.handshake(tls,pairing,endpoint.authority(),"/phone/display");
        tls.setSoTimeout(2000);return tls;
      }catch(Exception unavailable){
        closeSocket(tls);closeSocket(plain);
        if(closed)throw unavailable;
      }
    }
    throw new IOException("No owner-pinned display route");
  }
  private CaptureService.Frame awaitFrame(Network network,String route,String pairing,long session,long lastSent)
      throws InterruptedException{
    long deadline=SystemClock.elapsedRealtime()+600L;
    while(authorized(network,route,pairing,session)){
      CaptureService.Frame frame=CaptureService.currentFrame(2500L);
      long now=SystemClock.elapsedRealtime();
      if(frame!=null&&CaptureService.currentCaptureGeneration(frame)&&PhoneDisplayPolicy.admit(
          frame.ageMs(now),frame.capturedElapsedMs,lastSent,frame.width,frame.height,frame.jpeg.length))
        return frame;
      long remaining=deadline-now;
      if(remaining<=0L)return null;
      Thread.sleep(Math.min(25L,remaining));
    }
    return null;
  }
  private void publish(SSLSocket source,Network network,String route,String pairing,long session)throws Exception{
    InputStream input=source.getInputStream();OutputStream output=source.getOutputStream();
    long lastSent=-1;
    while(authorized(network,route,pairing,session)){
      final PhoneDirectMcp.Frame demand;
      try{demand=PhoneDirectMcp.readFrame(input,125);}
      catch(SocketTimeoutException idle){continue;}
      if(!authorized(network,route,pairing,session)||demand.opcode==8)break;
      if(demand.opcode==9){PhoneDirectMcp.writeMasked(output,10,demand.payload);continue;}
      if(demand.opcode==10)continue;
      if(!PhoneDisplayPolicy.frameDemand(demand.opcode,demand.payload))
        throw new IOException("Unexpected display relay message");
      // Camera delivery and the host's demand clock are independent. Wait
      // briefly for a different admissible capture rather than dropping a
      // valid demand just because it landed between two previews.
      CaptureService.Frame frame=awaitFrame(network,route,pairing,session,lastSent);
      if(frame==null)continue;
      byte[] payload=ByteBuffer.allocate(8+frame.jpeg.length)
          .putLong(frame.capturedElapsedMs).put(frame.jpeg).array();
      if(!authorized(network,route,pairing,session)||!CaptureService.currentCaptureGeneration(frame))break;
      writingSince=SystemClock.elapsedRealtime();
      try{PhoneDirectMcp.writeMasked(output,2,payload);}
      finally{writingSince=-1L;}
      lastSent=frame.capturedElapsedMs;
      lastSentAt=SystemClock.elapsedRealtime();
    }
  }
}
