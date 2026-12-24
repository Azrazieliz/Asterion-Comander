package com.asterion.control;

import android.app.Notification;
import android.app.NotificationChannel;
import android.app.NotificationManager;
import android.app.PendingIntent;
import android.content.ComponentName;
import android.content.Context;
import android.content.Intent;
import android.content.ServiceConnection;
import android.content.pm.PackageManager;
import android.net.VpnService;
import android.net.ConnectivityManager;
import android.net.Network;
import android.net.NetworkCapabilities;
import android.os.Bundle;
import android.os.Handler;
import android.os.IBinder;
import android.os.Looper;
import android.os.Message;
import android.os.Messenger;
import android.os.ParcelFileDescriptor;
import org.json.JSONObject;
import java.io.InputStream;
import java.net.HttpURLConnection;
import java.net.InetSocketAddress;
import java.net.Proxy;
import java.net.URL;
import java.nio.charset.StandardCharsets;
import java.io.ByteArrayOutputStream;
import java.util.concurrent.ExecutorService;
import java.util.concurrent.Executors;

/** Account-free system routing through a signed, separate-UID Tor relay.
 * Only that daemon is excluded from the Android route; Control and ordinary
 * apps remain inside the TUN. There is no profile, login or provider key.
 * Tor carries TCP, not arbitrary UDP. MapDNS keeps name resolution inside
 * the route. An established route is not by itself a complete leak proof. */
public final class ControlTorRouteService extends VpnService {
    static final String COMPANION="com.asterion.control.egress";
    static final String COMPONENT=COMPANION+".EgressService";
    static final String ACTION_ENABLE="com.asterion.control.TOR_ROUTE_ENABLE",ACTION_DISABLE="com.asterion.control.TOR_ROUTE_DISABLE",ACTION_ROTATE="com.asterion.control.TOR_ROUTE_ROTATE";
    private static volatile State current=new State("off","Protection off",false,false,"","",false);
    record State(String phase,String detail,boolean tunnel,boolean ipReplaced,String country,String ip,boolean foreign){}
    static State status(){return current;}
    static boolean available(Context c){try{
        PackageManager pm=c.getPackageManager();if(pm.getPackageInfo(COMPANION,0).getLongVersionCode()<2)return false;
        return pm.checkSignatures(c.getPackageName(),COMPANION)==PackageManager.SIGNATURE_MATCH&&pm.getServiceInfo(new ComponentName(COMPANION,COMPONENT),0).permission.equals("com.asterion.control.permission.TOR_EGRESS");
    }catch(Exception invalid){return false;}}
    private final Handler ui=new Handler(Looper.getMainLooper());
    private final ExecutorService io=Executors.newSingleThreadExecutor();
    private volatile boolean closing,establishing,routeRunning;
    private ParcelFileDescriptor tun;
    private Messenger relay;
    private boolean bound,rotating;
    private int automaticExitAttempts;
    private static final int MAX_AUTOMATIC_EXIT_ATTEMPTS=3;
    private String directIp="",directCountry="";
    private long deadline;
    private static final String CHANNEL="asterion_ip_protection";
    private final Messenger inbound=new Messenger(new Handler(Looper.getMainLooper(),this::receive));
    private final ServiceConnection connection=new ServiceConnection(){
        @Override public void onServiceConnected(ComponentName name,IBinder binder){if(closing||!name.getPackageName().equals(COMPANION)||!available(ControlTorRouteService.this)){fail("Network component identity changed");return;}relay=new Messenger(binder);poll();}
        @Override public void onServiceDisconnected(ComponentName name){relay=null;fail("Tor network component disconnected; traffic is held while the tunnel exists.");}
        @Override public void onBindingDied(ComponentName name){onServiceDisconnected(name);}
    };
    private final Runnable pollTask=this::poll;
    @Override public void onCreate(){super.onCreate();getSystemService(NotificationManager.class).createNotificationChannel(new NotificationChannel(CHANNEL,"IP and location protection",NotificationManager.IMPORTANCE_LOW));}
    private void state(String phase,String detail,boolean tunnel,boolean replaced,String country,String ip,boolean foreign){
        current=new State(phase,detail,tunnel,replaced,country,ip,foreign);
        Notification.Builder b=new Notification.Builder(this,CHANNEL).setSmallIcon(android.R.drawable.ic_lock_lock).setContentTitle("IP and location protection").setContentText(detail).setOngoing(tunnel||!phase.equals("off"));
        Intent show=new Intent(this,MainActivity.class).putExtra("open_public_ip_settings",true);b.setContentIntent(PendingIntent.getActivity(this,7812,show,PendingIntent.FLAG_IMMUTABLE|PendingIntent.FLAG_UPDATE_CURRENT));
        if(!closing){try{startForeground(7812,b.build());}catch(RuntimeException ignored){}}
    }
    private void fail(String reason){state("interrupted",reason,tun!=null,false,"","",false);}
    @Override public int onStartCommand(Intent intent,int flags,int startId){
        String action=intent==null?"":intent.getAction();
        if(ACTION_DISABLE.equals(action)){closeRoute();return START_NOT_STICKY;}
        if(ACTION_ROTATE.equals(action)){if(tun!=null&&relay!=null&&"ip_verified".equals(current.phase())){String previous=current.ip();rotating=true;automaticExitAttempts=0;state("checking","Changing Tor circuit; traffic remains routed.",true,false,"","",false);send(2);ui.postDelayed(()->verifyRoutedExit(previous),12000);}return START_NOT_STICKY;}
        if(!ACTION_ENABLE.equals(action)||closing||bound||tun!=null)return START_NOT_STICKY;
        if(!available(this)){fail("The signed account-free network component is unavailable.");closeRoute();return START_NOT_STICKY;}
        if(VpnService.prepare(this)!=null){fail("Android has not authorized system routing.");closeRoute();return START_NOT_STICKY;}
        state("connecting","Checking your connection before enabling account-free protection…",false,false,"","",false);
        deadline=android.os.SystemClock.elapsedRealtime()+180000;
        io.execute(()->{
            try{String[] baseline=trace(Proxy.NO_PROXY);directIp=baseline[0];directCountry=baseline[1];if(directIp.isBlank())throw new IllegalStateException("public baseline missing");}
            catch(Exception unavailable){android.util.Log.w("ControlTorRoute","Direct baseline unavailable",unavailable);ui.post(()->{fail("Could not establish the direct public IP baseline.");});return;}
            ui.post(()->{if(closing)return;state("connecting","Connecting to the account-free Tor network…",false,false,"","",false);
                Intent i=new Intent().setComponent(new ComponentName(COMPANION,COMPONENT));
                try{bound=bindService(i,connection,Context.BIND_AUTO_CREATE);if(!bound)fail("Could not bind the signed relay component.");}
                catch(Exception denied){fail("Could not start the signed relay component.");}
            });
        });
        return START_NOT_STICKY;
    }
    private void send(int what){if(relay==null||closing)return;try{Message m=Message.obtain(null,what);m.replyTo=inbound;relay.send(m);}catch(Exception unavailable){fail("The local Tor relay is unavailable.");}}
    private void poll(){ui.removeCallbacks(pollTask);if(closing||establishing||tun!=null)return;
        if(android.os.SystemClock.elapsedRealtime()>deadline){fail("Tor connection timed out. No unverified route is marked protected.");return;}
        send(1);ui.postDelayed(pollTask,1000);
    }
    private boolean receive(Message message){
        if(closing||!available(this))return true;
        try{if(message.sendingUid!=getPackageManager().getPackageUid(COMPANION,0))return true;}catch(Exception invalid){return true;}
        if(message.what==1&&!establishing&&tun==null){
            int port=message.getData().getInt("socks_port",-1),http=message.getData().getInt("http_port",-1);
            if(port>0&&port<=65535&&http>0&&http<=65535){establishing=true;io.execute(()->bootstrap(port,http));}
        }else if(message.what==4&&tun!=null){
            routeRunning=message.getData().getBoolean("tunnel_running",false);
            if(!routeRunning){fail("Signed network component could not start the protected traffic path.");return true;}
            state("checking","Android routing established; checking the public exit.",true,false,"","",false);
            ui.postDelayed(()->verifyRoutedExit(null),1800);
        }
        return true;
    }
    private void bootstrap(int port,int http){
        try{
            Proxy proxy=new Proxy(Proxy.Type.HTTP,new InetSocketAddress("127.0.0.1",http));JSONObject proof=torCheck(proxy);String exit=proof.optString("IP","");
            if(!TorProofPolicy.isTor(proof.optBoolean("IsTor",false),exit)||directIp.equals(exit))throw new IllegalStateException("Tor exit not established");
            ui.post(()->{if(!closing)openRoute(port);});
        }catch(Exception pending){android.util.Log.d("ControlTorRoute","Tor bootstrap pending",pending);ui.post(()->{establishing=false;poll();});}
    }
    private void openRoute(int port){
        try{
            if(VpnService.prepare(this)!=null||!available(this))throw new SecurityException("route authority changed");
            // Exactly one required daemon UID can reach the underlay. No
            // allowBypass, direct DNS fallback, IPv4/IPv6 family exclusion,
            // or exclusion of the Control app itself is permitted.
            tun=new Builder().setSession("Asterion IP protection").setMtu(1500).addAddress("198.18.0.1",32)
                .addAddress("fd71:6173:7465:7269::1",128).addRoute("0.0.0.0",0).addRoute("::",0)
                .addDnsServer("198.18.0.2").addDisallowedApplication(COMPANION).setBlocking(false).establish();
            if(tun==null)throw new IllegalStateException("Android route unavailable");
            // Transfer a duplicated owner-authorized system descriptor to
            // the same excluded UID that owns the actual Tor relay.
            try(ParcelFileDescriptor duplicate=ParcelFileDescriptor.dup(tun.getFileDescriptor())){
                Message message=Message.obtain(null,4);Bundle data=new Bundle();data.putParcelable("tun",duplicate);message.setData(data);message.replyTo=inbound;
                relay.send(message);
            }
            state("connecting","Starting the signed account-free traffic path…",true,false,"","",false);
            ui.postDelayed(()->{if(!closing&&tun!=null&&!routeRunning)fail("Signed network component did not acknowledge the traffic path.");},15000);
        }catch(Exception|LinkageError failure){android.util.Log.w("ControlTorRoute","Native route failed",failure);fail("Account-free route could not start; no unverified connection is marked protected.");}
    }
    private void verifyRoutedExit(String previous){
        if(closing||tun==null)return;io.execute(()->{
            try{
                if(!routeRunning)throw new IllegalStateException("native transport stopped");
                Network routed=awaitVpnNetwork();
                JSONObject proof=new JSONObject(body(TorProofPolicy.CHECK_URL,Proxy.NO_PROXY,routed));String[] independent=VpnEvidencePolicy.traceObservation(body("https://www.cloudflare.com/cdn-cgi/trace",Proxy.NO_PROXY,routed));String ip=proof.optString("IP","");
                android.util.Log.i("ControlTorRoute","VPN-bound proof: tor="+proof.optBoolean("IsTor",false)+"; torExit differs="+!directIp.equals(ip)+"; independent exit differs="+!directIp.equals(independent[0])+"; independent address observed="+!independent[0].isBlank());
                if(!TorProofPolicy.isTor(proof.optBoolean("IsTor",false),ip)||ip.equals(directIp)||independent[0].isBlank()||independent[0].equals(directIp))throw new IllegalStateException("public exit not replaced");
                boolean foreign=!directCountry.isBlank()&&!independent[1].isBlank()&&!directCountry.equals(independent[1]);
                ui.post(()->{
                    if(closing)return;rotating=false;
                    // Do not request a particular country or encode the
                    // user's location. Compare independently observed exit
                    // geography with the actual direct baseline.
                    if(!foreign&&!directCountry.isBlank()&&!independent[1].isBlank()&&automaticExitAttempts<MAX_AUTOMATIC_EXIT_ATTEMPTS&&relay!=null){
                        automaticExitAttempts++;
                        state("geographic_check","Public IP replaced. Seeking a different observed exit country ("+automaticExitAttempts+"/"+MAX_AUTOMATIC_EXIT_ATTEMPTS+").",true,true,independent[1],ip,false);
                        send(2);ui.postDelayed(()->verifyRoutedExit(ip),14000);return;
                    }
                    String note=foreign?"Public IP and foreign exit verified; full leakage qualification pending.":previous!=null&&previous.equals(ip)?"Public IP replaced; Tor has not verified a changed exit or different country.":"Public IP replaced; a different country is not yet verified.";
                    state("ip_verified",note,true,true,independent[1],ip,foreign);
                });
            }catch(Exception|LinkageError unavailable){android.util.Log.w("ControlTorRoute","Public exit verification unavailable",unavailable);ui.post(()->{if(!closing)fail("Public exit not verified. The route remains enabled without direct fallback; disable to return to the direct connection.");});}
        });
    }
    private Network awaitVpnNetwork()throws Exception{
        ConnectivityManager manager=getSystemService(ConnectivityManager.class);long end=android.os.SystemClock.elapsedRealtime()+15000;
        while(!closing&&android.os.SystemClock.elapsedRealtime()<end){
            Network network=manager.getActiveNetwork();NetworkCapabilities cap=network==null?null:manager.getNetworkCapabilities(network);
            if(cap!=null&&cap.hasTransport(NetworkCapabilities.TRANSPORT_VPN))return network;
            Thread.sleep(250);
        }
        throw new IllegalStateException("Android did not select the protected network");
    }
    private static String body(String address,Proxy proxy)throws Exception{return body(address,proxy,null);}
    private static String body(String address,Proxy proxy,Network network)throws Exception{
        URL url=new URL(address);
        HttpURLConnection c=(HttpURLConnection)(network==null?url.openConnection(proxy):network.openConnection(url,proxy));
        c.setRequestProperty("Connection","close");c.setInstanceFollowRedirects(false);c.setConnectTimeout(20000);c.setReadTimeout(20000);c.setUseCaches(false);
        try{if(c.getResponseCode()!=200)throw new IllegalStateException("verification response unavailable");try(InputStream in=c.getInputStream()){ByteArrayOutputStream raw=new ByteArrayOutputStream();byte[] buffer=new byte[2048];for(int count;(count=in.read(buffer))!=-1;){if(raw.size()+count>8192)throw new IllegalStateException("verification response too large");raw.write(buffer,0,count);}return new String(raw.toByteArray(),StandardCharsets.UTF_8);}}finally{c.disconnect();}
    }
    private static JSONObject torCheck(Proxy proxy)throws Exception{return new JSONObject(body(TorProofPolicy.CHECK_URL,proxy));}
    private static String[] trace(Proxy proxy)throws Exception{return VpnEvidencePolicy.traceObservation(body("https://www.cloudflare.com/cdn-cgi/trace",proxy));}
    private void closeRoute(){if(closing)return;closing=true;ui.removeCallbacksAndMessages(null);
        routeRunning=false;
        if(tun!=null){try{tun.close();}catch(Exception ignored){}tun=null;}
        if(relay!=null){try{relay.send(Message.obtain(null,3));}catch(Exception ignored){}}
        relay=null;if(bound){try{unbindService(connection);}catch(Exception ignored){}bound=false;}
        current=new State("off","Protection off",false,false,"","",false);stopForeground(STOP_FOREGROUND_REMOVE);stopSelf();
    }
    @Override public void onRevoke(){closeRoute();super.onRevoke();}
    @Override public void onDestroy(){closeRoute();io.shutdownNow();super.onDestroy();}
}
