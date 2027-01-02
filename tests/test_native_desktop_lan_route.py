"""Inert JVM tests of actual native desktop LAN admission and fixed wire upgrade."""
import pathlib
import subprocess
import tempfile
import shutil
import unittest

ROOT=pathlib.Path(__file__).resolve().parents[1]
JAVA=ROOT/'android/app/src/main/java/com/asterion/control'

def take(path,start,end):
    source=(JAVA/path).read_text()
    return source[source.index(start):source.index(end,source.index(start))]

class NativeDesktopLan(unittest.TestCase):
    @unittest.skipUnless(shutil.which('javac') and shutil.which('java'),'JVM required')
    def test_exact_route_and_fixed_upgrade(self):
        route=take('ControlPrivateVpn.java','  static final class DesktopLanRoute','  static DesktopLanRoute reviewDesktopLan')
        wire=take('PhoneDirectMcp.java','  private static String readLine','  static void writeMasked')
        harness=r'''
import java.net.*;
import java.util.*;
import java.util.concurrent.atomic.*;
import java.io.*;
import java.nio.charset.StandardCharsets;
import java.security.*;
import javax.net.ssl.*;
class DesktopLanHarness {
 static final AtomicBoolean TRANSITION=new AtomicBoolean();
 static final AtomicLong TUNNEL_GENERATION=new AtomicLong(),UNDERLAY_GENERATION=new AtomicLong();
 static LanException activeLan; static boolean attached=true,up=false,valid=true;
 static final String W="w".repeat(48), P="p".repeat(48), O="http://192.168.1.5:8911";
 static class SharedPreferences {
   String origin=O,token=W;
   String getString(String k,String d){return "url".equals(k)?origin:token;}
 }
 static class Context {
   static final int MODE_PRIVATE=0; SharedPreferences saved=new SharedPreferences(); ConnectivityManager cm=new ConnectivityManager();
   SharedPreferences getSharedPreferences(String k,int m){return saved;}
   <T>T getSystemService(Class<T> c){return c.cast(cm);}
 }
 static class Network {}
 static class ConnectivityManager {
   Network active=new Network(); NetworkCapabilities caps=new NetworkCapabilities();
   Network getActiveNetwork(){return active;} NetworkCapabilities getNetworkCapabilities(Network n){return caps;}
 }
 static class NetworkCapabilities {
   static final int TRANSPORT_VPN=4; boolean vpn; int uid=17;
   boolean hasTransport(int t){return vpn;} int getOwnerUid(){return uid;}
 }
 static class LanException {
   final InetAddress host; final String origin, pairingIdentity;
   LanException(InetAddress h,String o,String i){host=h;origin=o;pairingIdentity=i;}
 }
 static class ControlTorRouteService {
   static boolean requested,active;
   static boolean ownerProtectionRequested(Context c){return requested;}
   static ControlTorRouteService status(){return new ControlTorRouteService();}
   boolean tunnel(){return active;}
 }
 static class InetAddresses {static InetAddress parseNumericAddress(String s)throws Exception{return InetAddress.getByName(s);}}
 static boolean nativePhysicalFailoverAllowed(){return !up;}
 static boolean tunnelUp(){return up;}
 static boolean pairedLanStillValid(Context c){return valid;}
 static boolean directlyAttached(ConnectivityManager cm,Network n,InetAddress ip){return attached;}
 static String existingPhoneToken(Context c){return P;}
 static class Base64 {
   static final int NO_WRAP=2;
   static String encodeToString(byte[] b,int flags){return java.util.Base64.getEncoder().encodeToString(b);}
 }
 static final SecureRandom RANDOM=new SecureRandom();
 static final String PATH="/phone/live", GUID="258EAFA5-E914-47DA-95CA-C5AB0DC85B11";
 static void check(boolean b,String why){if(!b)throw new AssertionError(why);}
 static class MemorySocket extends Socket {
   final ByteArrayOutputStream request=new ByteArrayOutputStream();boolean bad, redirect;
   public OutputStream getOutputStream(){return request;}
   public InputStream getInputStream(){
     try {
       String text=request.toString("US-ASCII");
       String key=text.split("Sec-WebSocket-Key: ")[1].split("\r\n")[0];
       String reply=(redirect?"HTTP/1.1 302 Found":"HTTP/1.1 101 Switching Protocols")+"\r\nUpgrade: websocket\r\nConnection: Upgrade\r\nSec-WebSocket-Accept: "+(bad?"false":shaAccept(key))+"\r\n\r\n";
       return new ByteArrayInputStream(reply.getBytes(StandardCharsets.US_ASCII));
     }catch(Exception e){throw new AssertionError(e);}
   }
 }
 public static void main(String[] args)throws Exception{
   Context c=new Context();DesktopLanRoute r=desktopLanCandidate(c,O,W,P);
   check(r!=null&&!desktopLanCurrent(c,r,W,P),"unverified candidate cannot dispatch");
   r.verified=true; check(desktopLanCurrent(c,r,W,P),"exact private route");
   for(String o:List.of("http://8.8.8.8:8911","http://example.test:8911","http://192.168.1.5:8911/path","http://user@192.168.1.5:8911","http://100.64.1.5:8911")){
      c.saved.origin=o;check(desktopLanCandidate(c,o,W,P)==null,"reject "+o);
   }
   c.saved.origin=O;check(desktopLanCandidate(c,O,W+"x",P)==null,"worker changed");
   check(desktopLanCandidate(c,O,W,P+"x")==null,"phone changed");
   ControlTorRouteService.requested=true;check(desktopLanCandidate(c,O,W,P)==null,"Tor requested");
   ControlTorRouteService.requested=false;TRANSITION.set(true);check(desktopLanCandidate(c,O,W,P)==null,"transition");TRANSITION.set(false);
   Network old=c.cm.active;c.cm.active=new Network();check(!desktopLanCurrent(c,r,W,P),"network changed");
   c.cm.active=old;check(!desktopLanCurrent(c,r,W,P),"retired cannot revive");
   attached=false;check(desktopLanCandidate(c,O,W,P)==null,"not directly attached");attached=true;
   c.cm.caps.vpn=true;up=true;check(desktopLanCandidate(c,O,W,P)==null,"unapproved exception");
   activeLan=new LanException(InetAddress.getByName("192.168.1.5"),O,VpnEvidencePolicy.pairingIdentity(W,P));
   c.cm.caps.uid=77;check(desktopLanCandidate(c,O,W,P)==null,"different VPN UID");c.cm.caps.uid=17;
   r=desktopLanCandidate(c,O,W,P);check(r!=null,"existing exact host exception");
   r.verified=true;check(desktopLanCurrent(c,r,W,P),"existing exception current");
   valid=false;check(!desktopLanCurrent(c,r,W,P),"revoked exception");valid=true;
   r=desktopLanCandidate(c,O,W,P);r.verified=true;UNDERLAY_GENERATION.incrementAndGet();
   check(!desktopLanCurrent(c,r,W,P),"underlay changed");
   MemorySocket socket=new MemorySocket();handshakePairedDesktopLan(socket,"192.168.1.5:8911");
   String request=socket.request.toString("US-ASCII");
   check(request.startsWith("GET /api/v1/stream/desktop HTTP/1.1")&&!request.contains("Authorization:"),"fixed LAN initial message authentication");
   socket=new MemorySocket();handshake(socket,P,"owner.test:443","/phone/desktop",null);
   check(socket.request.toString("US-ASCII").contains("Authorization: Bearer "+P),"existing WSS bearer");
   for(int i=0;i<3;i++){socket=new MemorySocket();socket.bad=i==0;socket.redirect=i==1;boolean rejected=false;
     try{if(i==2)handshake(socket,null,"192.168.1.5:8911","/other",null);else handshakePairedDesktopLan(socket,"192.168.1.5:8911");}catch(IOException e){rejected=true;}
     check(rejected,"bad accept, redirect or arbitrary path");
   }
 }
'''
        with tempfile.TemporaryDirectory() as d:
            base=pathlib.Path(d);(base/'android/os').mkdir(parents=True)
            (base/'android/os/Process.java').write_text('package android.os; public class Process {public static int myUid(){return 17;}}')
            (base/'DesktopLanHarness.java').write_text(harness+route+wire+'\n}')
            for name in ['VpnRouteScope.java','VpnEvidencePolicy.java']:
                (base/name).write_text((JAVA/name).read_text().replace('package com.asterion.control;',''))
            subprocess.run(['javac','-d',d,'DesktopLanHarness.java','VpnRouteScope.java','VpnEvidencePolicy.java','android/os/Process.java'],cwd=d,check=True)
            subprocess.run(['java','-cp',d,'DesktopLanHarness'],cwd=d,check=True)

    def test_production_exact_route_and_no_replay(self):
        native=(JAVA/'WindowsRemoteActivity.java').read_text()
        policy=(JAVA/'ControlPrivateVpn.java').read_text()
        main=(JAVA/'MainActivity.java').read_text()
        self.assertIn('sessionOrigin=origin;preferReverseForNextInventory=false;',native)
        self.assertIn('preferReverseForNextInventory=route.isLan();',native)
        self.assertIn('authorityEpoch.incrementAndGet()',native)
        self.assertIn('new Connection(monitor,route,sessionWindows,sessionPhone',native)
        self.assertIn('ControlPrivateVpn.openDesktopLanSocket(WindowsRemoteActivity.this,route.lan',native)
        self.assertIn('if(old.pending!=null)uncertainInput=true',native)
        self.assertIn('proof.matches(evidence.getString("proof"),"challenge",source,nonce,challenge)',policy)
        self.assertIn('new java.net.Socket(java.net.Proxy.NO_PROXY)',policy)
        self.assertIn('if("desktop".equals(section)&&!compatibility)',main)
        self.assertIn('Legacy PC dashboard',main)
