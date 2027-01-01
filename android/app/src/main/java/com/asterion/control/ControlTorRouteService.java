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
    record VerifiedRoute(long handle,String generation,boolean lockdown){}
    private static volatile ControlTorRouteService routeOwner;
    private volatile long verifiedHandle,lastRelayObservation=-1;
    private long nextAttachAt,lastProofAttempt;
    private static final String INTENT_PREF="owner_account_free_route";
    private boolean starting;
    static boolean ownerProtectionRequested(Context context){
        return context.getSharedPreferences(INTENT_PREF,MODE_PRIVATE).getBoolean("enabled",false);
    }
    private boolean ownerEnabled(){return ownerProtectionRequested(this);}
    private boolean saveOwnerEnabled(boolean enabled){return getSharedPreferences(INTENT_PREF,MODE_PRIVATE).edit().putBoolean("enabled",enabled).commit();}
    private boolean attachPending;
    private volatile boolean verifying;
    private volatile String routeGeneration="";
    private String tunAttachmentId="";
    private long statusProbe=0;
    private final Runnable livePoll=this::pollLive;
    static VerifiedRoute verifiedRoute(){
        ControlTorRouteService owner=routeOwner;
        if(owner==null||owner.closing||owner.tun==null||!owner.routeRunning||
            owner.verifiedHandle==0||!"ip_verified".equals(current.phase()))return null;
        long age=android.os.SystemClock.elapsedRealtime()-owner.lastRelayObservation;
        if(owner.lastRelayObservation<0||age<0||age>15000)return null;
        try{
            if(VpnService.prepare(owner)!=null||!available(owner))return null;
            return new VerifiedRoute(owner.verifiedHandle,owner.routeGeneration,
                owner.isAlwaysOn()&&owner.isLockdownEnabled());
        }catch(RuntimeException invalid){return null;}
    }
    private void pollLive(){
        if(closing||tun==null)return;
        long now=android.os.SystemClock.elapsedRealtime();
        if(lastRelayObservation>=0&&now-lastRelayObservation>15000){
            routeRunning=false;fail("Signed network component heartbeat expired; traffic remains held.");
        }
        try{
            if(relay!=null){
                Message probe=Message.obtain(null,1);Bundle data=new Bundle();data.putLong("status_probe",++statusProbe);
                probe.setData(data);probe.replyTo=inbound;relay.send(probe);
            }
        }catch(Exception unavailable){fail("Signed network component stopped responding.");}
        ui.postDelayed(livePoll,4000);
    }

    static boolean available(Context c){try{
        PackageManager pm=c.getPackageManager();if(pm.getPackageInfo(COMPANION,0).getLongVersionCode()<3)return false;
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
        @Override public void onServiceConnected(ComponentName name,IBinder binder){
            if(closing||!name.getPackageName().equals(COMPANION)||!available(ControlTorRouteService.this)){fail("Network component identity changed");return;}
            relay=new Messenger(binder);
            if(tun==null)poll();else{ui.removeCallbacks(livePoll);ui.post(livePoll);}
        }
        @Override public void onServiceDisconnected(ComponentName name){
            relay=null;routeRunning=false;attachPending=false;establishing=false;routeGeneration=java.util.UUID.randomUUID().toString();
            fail("Tor network component disconnected; traffic is held while the tunnel exists.");
        }
        @Override public void onBindingDied(ComponentName name){
            onServiceDisconnected(name);
            if(bound){try{unbindService(this);}catch(Exception ignored){}bound=false;}
            if(!closing)ui.postDelayed(ControlTorRouteService.this::rebind,4000);
        }
    };
    private final Runnable pollTask=this::poll;
    private void rebind(){
        if(closing||bound||!ownerEnabled())return;
        try{
            if(available(this)&&VpnService.prepare(this)==null)
                bound=bindService(new Intent().setComponent(new ComponentName(COMPANION,COMPONENT)),connection,Context.BIND_AUTO_CREATE);
        }catch(Exception unavailable){}
        if(!bound&&!closing)ui.postDelayed(this::rebind,10000);
    }
    /** Reattach only the same still-authorized retained TUN. Never tear
     * down protection or route applications directly to repair a daemon. */
    private void attachTunnel(){
        if(closing||tun==null||relay==null||attachPending||routeRunning)return;
        nextAttachAt=android.os.SystemClock.elapsedRealtime()+15000;attachPending=true;
        try{
            if(VpnService.prepare(this)!=null||!available(this))throw new SecurityException("route authority changed");
            try(ParcelFileDescriptor duplicate=ParcelFileDescriptor.dup(tun.getFileDescriptor())){
                Message message=Message.obtain(null,4);Bundle data=new Bundle();data.putParcelable("tun",duplicate);data.putString("tun_attachment",tunAttachmentId);
                message.setData(data);message.replyTo=inbound;relay.send(message);
            }
            ui.postDelayed(()->{if(!closing&&attachPending&&!routeRunning){attachPending=false;fail("Signed traffic path did not acknowledge; retrying safely.");}},15000);
        }catch(Exception unavailable){attachPending=false;fail("Signed traffic path could not be reattached.");}
    }

    @Override public void onCreate(){super.onCreate();routeOwner=this;getSystemService(NotificationManager.class).createNotificationChannel(new NotificationChannel(CHANNEL,"IP and location protection",NotificationManager.IMPORTANCE_LOW));}
    private void state(String phase,String detail,boolean tunnel,boolean replaced,String country,String ip,boolean foreign){
        if(!"ip_verified".equals(phase))verifiedHandle=0;
        current=new State(phase,detail,tunnel,replaced,country,ip,foreign);
        ControlNexusRoutePublisher.changed();
        Notification.Builder b=new Notification.Builder(this,CHANNEL).setSmallIcon(android.R.drawable.ic_lock_lock).setContentTitle("IP and location protection").setContentText(detail).setOngoing(tunnel||!phase.equals("off"));
        Intent show=new Intent(this,MainActivity.class).putExtra("open_public_ip_settings",true);b.setContentIntent(PendingIntent.getActivity(this,7812,show,PendingIntent.FLAG_IMMUTABLE|PendingIntent.FLAG_UPDATE_CURRENT));
        if(!closing){try{startForeground(7812,b.build());}catch(RuntimeException ignored){}}
    }
    private void fail(String reason){state("interrupted",reason,tun!=null,false,"","",false);}
    @Override public int onStartCommand(Intent intent,int flags,int startId){
        String action=intent==null?"":intent.getAction();
        if(ACTION_DISABLE.equals(action)){saveOwnerEnabled(false);closeRoute();return START_NOT_STICKY;}
        if(ACTION_ROTATE.equals(action)){if(tun!=null&&relay!=null&&"ip_verified".equals(current.phase())){String previous=current.ip();routeGeneration=java.util.UUID.randomUUID().toString();rotating=true;automaticExitAttempts=0;state("checking","Changing Tor circuit; traffic remains routed.",true,false,"","",false);send(2);ui.postDelayed(()->verifyRoutedExit(previous),12000);}return ownerEnabled()?START_STICKY:START_NOT_STICKY;}
        final boolean explicit=ACTION_ENABLE.equals(action);
        final boolean systemRestore=action==null||intent==null||VpnService.SERVICE_INTERFACE.equals(action);
        // Android may restart an already owner-enabled VPN with a null intent,
        // or launch its always-on service after boot. Do not treat either as
        // first-time owner approval and do not probe the bare connection then.
        if(!explicit&&(!systemRestore||!ownerEnabled())){if(!starting&&!bound&&tun==null)stopSelfResult(startId);return START_NOT_STICKY;}
        if(closing)return START_NOT_STICKY;
        if(starting||bound||tun!=null)return START_STICKY;
        if(VpnService.prepare(this)!=null){saveOwnerEnabled(false);fail("Android has not authorized system routing.");closeRoute();return START_NOT_STICKY;}
        if(explicit&&!saveOwnerEnabled(true)){fail("Could not retain owner network authorization.");closeRoute();return START_NOT_STICKY;}
        starting=true;
        state("connecting",explicit&&!isLockdownEnabled()?"Checking your connection before enabling account-free protection…":"Restoring the owner-enabled protected route…",false,false,"","",false);
        deadline=android.os.SystemClock.elapsedRealtime()+180000;
        // A public direct baseline is only measured during an explicit initial
        // activation with no system lockdown. Reconnection or reboot never
        // transmits a request through a newly exposed ordinary connection.
        if(explicit&&!isLockdownEnabled())io.execute(()->{
            try{String[] baseline=trace(Proxy.NO_PROXY);directIp=baseline[0];directCountry=baseline[1];if(directIp.isBlank())throw new IllegalStateException("public baseline missing");}
            catch(Exception unavailable){directIp="";directCountry="";android.util.Log.w("ControlTorRoute","Direct baseline unavailable",unavailable);}
            ui.post(this::connectRelay);
        });else connectRelay();
        return START_STICKY;
    }
    private void connectRelay(){
        if(closing||!ownerEnabled())return;
        if(VpnService.prepare(this)!=null){saveOwnerEnabled(false);closeRoute();return;}
        if(!available(this)){fail("The signed account-free network component is unavailable; waiting to restore protection.");ui.postDelayed(this::connectRelay,15000);return;}
        if(bound)return;
        state("connecting","Connecting to the account-free Tor network…",false,false,"","",false);
        deadline=android.os.SystemClock.elapsedRealtime()+180000;
        try{bound=bindService(new Intent().setComponent(new ComponentName(COMPANION,COMPONENT)),connection,Context.BIND_AUTO_CREATE);}
        catch(Exception denied){bound=false;}
        if(!bound){fail("The signed relay is unavailable; waiting to restore protection.");ui.postDelayed(this::connectRelay,10000);}
    }
    private void send(int what){if(relay==null||closing)return;try{Message m=Message.obtain(null,what);m.replyTo=inbound;relay.send(m);}catch(Exception unavailable){fail("The local Tor relay is unavailable.");}}
    private void poll(){ui.removeCallbacks(pollTask);if(closing||establishing||tun!=null)return;
        if(android.os.SystemClock.elapsedRealtime()>deadline){
            fail("Tor connection is not yet verified; retrying the signed relay.");
            // Reset the probe deadline, not owner intent or persisted work.
            // A temporarily blocked underlay must not require re-enabling VPN.
            deadline=android.os.SystemClock.elapsedRealtime()+180000;
            ui.postDelayed(pollTask,15000);return;
        }
        send(1);ui.postDelayed(pollTask,1000);
    }
    private boolean receive(Message message){
        if(closing||!available(this))return true;
        try{if(message.sendingUid!=getPackageManager().getPackageUid(COMPANION,0))return true;}catch(Exception invalid){return true;}
        if(message.what==1&&!establishing&&tun==null){
            int port=message.getData().getInt("socks_port",-1),http=message.getData().getInt("http_port",-1);
            if(port>0&&port<=65535&&http>0&&http<=65535){establishing=true;io.execute(()->bootstrap(port,http));}
        }else if(message.what==1&&tun!=null){
            Bundle data=message.getData();long observed=data.getLong("observed_elapsed",-1);
            long now=android.os.SystemClock.elapsedRealtime();
            if(data.getLong("status_probe",-1)!=statusProbe||observed<0||observed>now||now-observed>10000)return true;
            boolean wasRunning=routeRunning;
            routeRunning=data.getBoolean("tunnel_running",false)&&data.getBoolean("daemon_bound",false);
            if(!routeRunning){
                fail("The signed native traffic path stopped; retained tunnel holds traffic.");
                if(data.getBoolean("daemon_bound",false)&&data.getInt("socks_port",-1)>0&&now>=nextAttachAt)attachTunnel();
                return true;
            }
            lastRelayObservation=observed;
            // A recovered daemon requires a fresh exit proof. Never simply
            // revive the previous authenticated route after a loss.
            if(!wasRunning){
                routeGeneration=java.util.UUID.randomUUID().toString();
                state("checking","Rechecking the recovered Tor exit.",true,false,"","",false);
                ui.postDelayed(()->verifyRoutedExit(null),1500);
            }else if("interrupted".equals(current.phase())&&!verifying&&now-lastProofAttempt>=30000L)
                ui.postDelayed(()->verifyRoutedExit(null),1000);
        }else if(message.what==4&&tun!=null){
            String acknowledged=message.getData().getString("tun_attachment","");
            if(!acknowledged.isEmpty()&&!tunAttachmentId.equals(acknowledged))return true;
            attachPending=false;
            routeRunning=message.getData().getBoolean("tunnel_running",false);
            lastRelayObservation=android.os.SystemClock.elapsedRealtime();
            if(!routeRunning){fail("Signed network component could not start the protected traffic path.");return true;}
            state("checking","Android routing established; checking the public exit.",true,false,"","",false);
            ui.removeCallbacks(livePoll);ui.post(livePoll);
            ui.postDelayed(()->verifyRoutedExit(null),1800);
        }
        return true;
    }
    private void bootstrap(int port,int http){
        try{
            Proxy proxy=new Proxy(Proxy.Type.HTTP,new InetSocketAddress("127.0.0.1",http));JSONObject proof=torCheck(proxy);
            String exit=VpnEvidencePolicy.publicAddress(proof.optString("IP",""));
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
            tunAttachmentId=java.util.UUID.randomUUID().toString();
            routeGeneration=java.util.UUID.randomUUID().toString();
            // Transfer the existing owner-authorized descriptor to the
            // signed egress component. Keep polling if the first handoff
            // failed; app traffic remains in the TUN during recovery.
            state("connecting","Starting the signed account-free traffic path…",true,false,"","",false);
            attachTunnel();ui.removeCallbacks(livePoll);ui.post(livePoll);
        }catch(Exception|LinkageError failure){android.util.Log.w("ControlTorRoute","Native route failed",failure);fail("Account-free route could not start; no unverified connection is marked protected.");}
    }
    private void verifyRoutedExit(String previous){
        if(closing||tun==null||verifying)return;
        verifying=true;lastProofAttempt=android.os.SystemClock.elapsedRealtime();
        final String generation=routeGeneration;io.execute(()->{
            try{
                if(!routeRunning)throw new IllegalStateException("native transport stopped");
                Network routed=awaitVpnNetwork();
                JSONObject proof=new JSONObject(body(TorProofPolicy.CHECK_URL,Proxy.NO_PROXY,routed));
                String ip=VpnEvidencePolicy.publicAddress(proof.optString("IP",""));
                if(!TorProofPolicy.isTor(proof.optBoolean("IsTor",false),ip)||ip.equals(directIp))
                    throw new IllegalStateException("official Tor exit not established");
                IndependentExit measured=independentExit(this,routed,directIp.isBlank()?ip:directIp);
                String[] independent=new String[]{measured.ip(),measured.country()};
                if(!currentVerifiedNetwork(routed,generation))throw new IllegalStateException("protected network changed during verification");
                boolean comparable=VpnEvidencePolicy.samePublicFamily(directIp,independent[0]);
                android.util.Log.i("ControlTorRoute","VPN-bound proof: tor="+proof.optBoolean("IsTor",false)+"; torExit differs="+!directIp.equals(ip)+
                    "; independent source="+measured.provider()+"; independent address observed="+!independent[0].isBlank()+
                    "; independent family comparable="+comparable+"; independent exit differs="+(comparable&&!directIp.equals(independent[0]))+
                    "; independent geography observed="+!independent[1].isBlank());
                boolean replaced=VpnEvidencePolicy.independentlyReplacedTor(directIp,proof.optBoolean("IsTor",false),ip,independent[0]);
                // With no current direct baseline, admit only independent
                // agreement on the exact official Tor address. Do not claim
                // an actual change of the owner's public IP in this case.
                boolean restored=directIp.isBlank()&&VpnEvidencePolicy.independentlyConfirmedTor(proof.optBoolean("IsTor",false),ip,independent[0]);
                if(!replaced&&!restored)
                    throw new IllegalStateException("independent public exit not replaced");
                boolean foreign=!directCountry.isBlank()&&!independent[1].isBlank()&&!directCountry.equals(independent[1]);
                ui.post(()->{
                    if(closing||!generation.equals(routeGeneration))return;
                    if(!currentVerifiedNetwork(routed,generation)){fail("Protected network changed during verification; the protected verification will retry.");return;}
                    rotating=false;
                    // Do not request a particular country or encode the
                    // user's location. Compare independently observed exit
                    // geography with the actual direct baseline.
                    if(!foreign&&!directCountry.isBlank()&&!independent[1].isBlank()&&automaticExitAttempts<MAX_AUTOMATIC_EXIT_ATTEMPTS&&relay!=null){
                        automaticExitAttempts++;
                        state("geographic_check","Public IP replaced. Seeking a different observed exit country ("+automaticExitAttempts+"/"+MAX_AUTOMATIC_EXIT_ATTEMPTS+").",true,true,independent[1],ip,false);
                        send(2);ui.postDelayed(()->verifyRoutedExit(ip),14000);return;
                    }
                    String note=restored?"Protected Tor exit independently verified; no direct baseline measured during recovery.":
                        foreign?"Public IP and foreign exit verified; full leakage qualification pending.":
                        independent[1].isBlank()?"Public IP replaced; exit country unavailable. Full leakage qualification pending.":
                        previous!=null&&previous.equals(ip)?"Public IP replaced; Tor has not verified a changed exit or different country.":"Public IP replaced; a different country is not yet verified.";
                    verifiedHandle=routed.getNetworkHandle();
                    state("ip_verified",note,true,replaced,independent[1],ip,foreign);
                });
            }catch(Exception|LinkageError unavailable){android.util.Log.w("ControlTorRoute","Public exit verification unavailable",unavailable);ui.post(()->{if(!closing&&generation.equals(routeGeneration))fail("Public exit not verified. The route remains enabled without direct fallback; the protected verification will retry.");});}
            finally{verifying=false;}
        });
    }
    private static boolean controlOwnsCurrentNetwork(Context context,Network routed){
        if(routed==null)return false;
        try{
            ConnectivityManager cm=context.getSystemService(ConnectivityManager.class);
            NetworkCapabilities capability=cm.getNetworkCapabilities(routed);
            return routed.equals(cm.getActiveNetwork())&&capability!=null&&capability.hasTransport(NetworkCapabilities.TRANSPORT_VPN)
                &&capability.getOwnerUid()==context.getApplicationInfo().uid;
        }catch(Exception invalid){return false;}
    }
    private boolean currentVerifiedNetwork(Network routed,String generation){
        return !closing&&routeRunning&&generation.equals(routeGeneration)&&controlOwnsCurrentNetwork(this,routed);
    }
    record IndependentExit(String ip,String country,String provider){}
    /** The Tor authority and independent public service both go through
     * the exact admitted Android Network. If Cloudflare has a comparable
     * address, including an unchanged one, never replace that observation
     * to hide a leak. Only missing/mismatched-family evidence permits a
     * fixed independent same-family endpoint. No direct or unbound fallback.
     */
    static IndependentExit independentExit(Context context,Network network,String baseline)throws Exception{
        if(!controlOwnsCurrentNetwork(context,network)||VpnEvidencePolicy.publicAddress(baseline).isBlank())
            throw new IllegalArgumentException("exact protected route and baseline required");
        String[] trace=new String[]{"",""};
        try{trace=VpnEvidencePolicy.traceAddressObservation(body("https://www.cloudflare.com/cdn-cgi/trace",Proxy.NO_PROXY,network));}
        catch(Exception unavailable){android.util.Log.d("ControlTorRoute","Independent trace unavailable");}
        if(!controlOwnsCurrentNetwork(context,network))throw new IllegalStateException("protected network changed");
        if(VpnEvidencePolicy.samePublicFamily(baseline,trace[0]))
            return new IndependentExit(trace[0],trace[1],"cloudflare");
        boolean ipv6=baseline.contains(":");
        String endpoint=ipv6?"https://api6.ipify.org?format=json":"https://api.ipify.org?format=json";
        String alternate=VpnEvidencePolicy.publicAddress(new JSONObject(body(endpoint,Proxy.NO_PROXY,network)).optString("ip",""));
        if(!controlOwnsCurrentNetwork(context,network)||!VpnEvidencePolicy.samePublicFamily(baseline,alternate))
            throw new IllegalStateException("independent same-family protected address unavailable");
        // Country from an incomparable or unavailable trace cannot be
        // assigned to this alternate exit.
        return new IndependentExit(alternate,"","ipify");
    }
    private Network awaitVpnNetwork()throws Exception{
        ConnectivityManager manager=getSystemService(ConnectivityManager.class);long end=android.os.SystemClock.elapsedRealtime()+15000;
        while(!closing&&android.os.SystemClock.elapsedRealtime()<end){
            Network network=manager.getActiveNetwork();NetworkCapabilities cap=network==null?null:manager.getNetworkCapabilities(network);
            if(cap!=null&&cap.hasTransport(NetworkCapabilities.TRANSPORT_VPN)&&cap.getOwnerUid()==android.os.Process.myUid())return network;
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
    private static String[] trace(Proxy proxy)throws Exception{return VpnEvidencePolicy.traceAddressObservation(body("https://www.cloudflare.com/cdn-cgi/trace",proxy));}
    private void closeRoute(){if(closing)return;closing=true;ui.removeCallbacksAndMessages(null);
        routeRunning=false;verifiedHandle=0;lastRelayObservation=-1;
        current=new State("off","Protection off",false,false,"","",false);ControlNexusRoutePublisher.changed();
        if(tun!=null){try{tun.close();}catch(Exception ignored){}tun=null;}
        if(relay!=null){try{relay.send(Message.obtain(null,3));}catch(Exception ignored){}}
        relay=null;if(bound){try{unbindService(connection);}catch(Exception ignored){}bound=false;}
        current=new State("off","Protection off",false,false,"","",false);stopForeground(STOP_FOREGROUND_REMOVE);stopSelf();
    }
    @Override public void onRevoke(){saveOwnerEnabled(false);closeRoute();super.onRevoke();}
    @Override public void onDestroy(){closeRoute();if(routeOwner==this)routeOwner=null;io.shutdownNow();super.onDestroy();}
}
