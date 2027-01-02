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
    record State(String phase,String detail,boolean tunnel,boolean ipReplaced,String country,String ip,boolean foreign,String independentIp){
        State(String phase,String detail,boolean tunnel,boolean ipReplaced,String country,String ip,boolean foreign){
            this(phase,detail,tunnel,ipReplaced,country,ip,foreign,"");
        }
    }
    static State status(){return current;}
    record VerifiedRoute(long handle,String generation,boolean lockdown){}
    private static volatile ControlTorRouteService routeOwner;
    private volatile long verifiedHandle,lastRelayObservation=-1;
    private volatile ControlTorRouteIdentity.Observation verifiedUnderlay,invalidatedUnderlay;
    private record DirectBaseline(String ip,String country,ControlTorRouteIdentity.Physical physical){}
    private volatile DirectBaseline directBaseline;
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
    private boolean attachmentAcknowledged;
    private int observedSocksPort=-1,attachedSocksPort=-1,attachExpectedPort=-1;
    private long attachAttempt,bootstrapAttempt;
    private long statusProbe=0;
    private final Runnable heldRouteRetry=this::restoreHeldRoute;
    private final Runnable livePoll=this::pollLive;
    static VerifiedRoute verifiedRoute(){
        ControlTorRouteService owner=routeOwner;
        if(owner==null||owner.closing||owner.tun==null||!owner.routeRunning||
            owner.verifiedHandle==0||!"ip_verified".equals(current.phase()))return null;
        long age=android.os.SystemClock.elapsedRealtime()-owner.lastRelayObservation;
        if(owner.lastRelayObservation<0||age<0||age>15000)return null;
        try{
            if(VpnService.prepare(owner)!=null||!available(owner))return null;
            long handle=owner.verifiedHandle;String generation=owner.routeGeneration;
            ControlTorRouteIdentity.Observation proof=owner.verifiedUnderlay;
            if(proof==null||owner.invalidatedUnderlay==proof)return null;
            ControlTorRouteIdentity.Observation observed=ControlTorRouteIdentity.observe(owner);
            if(!proof.stable(observed)){
                // A failed live admission check cannot revive an earlier
                // proof if the same physical route reappears before pollLive.
                owner.markInvalidated(proof,observed);
                return null;
            }
            if(routeOwner!=owner||owner.closing||owner.verifiedUnderlay!=proof||owner.invalidatedUnderlay==proof||
                owner.verifiedHandle!=handle||handle==0||!generation.equals(owner.routeGeneration)||!"ip_verified".equals(current.phase()))return null;
            return new VerifiedRoute(handle,generation,owner.isAlwaysOn()&&owner.isLockdownEnabled());
        }catch(RuntimeException invalid){return null;}
    }
    private synchronized void markInvalidated(ControlTorRouteIdentity.Observation proof,ControlTorRouteIdentity.Observation observed){
        if(verifiedUnderlay!=proof)return;
        comparableBaseline(observed);invalidatedUnderlay=proof;
    }
    private synchronized void clearVerifiedUnderlay(){
        verifiedHandle=0;verifiedUnderlay=null;invalidatedUnderlay=null;
    }
    private synchronized void setVerifiedUnderlay(ControlTorRouteIdentity.Observation proof,long handle){
        invalidatedUnderlay=null;verifiedUnderlay=proof;verifiedHandle=handle;
    }
    private synchronized DirectBaseline comparableBaseline(ControlTorRouteIdentity.Observation currentNetwork){
        DirectBaseline before=directBaseline;
        if(before!=null&&(currentNetwork==null||!currentNetwork.matchesBaseline(before.physical()))){
            // A prior direct address never becomes valid again merely
            // because a physical route later returns to its old name.
            directBaseline=null;return null;
        }
        return before;
    }
    private void observeHeldUnderlay(){
        ControlTorRouteIdentity.Observation actual=ControlTorRouteIdentity.observe(this);
        comparableBaseline(actual);
        ControlTorRouteIdentity.Observation proof=verifiedUnderlay;
        if(proof!=null&&(invalidatedUnderlay==proof||!proof.stable(actual))){
            routeGeneration=java.util.UUID.randomUUID().toString();
            rotating=false;
            state("checking","Observed Android network changed; traffic remains held while the protected exit is reverified.",tun!=null,false,"","",false);
            if(routeRunning)scheduleProof(null,1000);
        }
    }
    private void pollLive(){
        if(closing||tun==null)return;
        observeHeldUnderlay();
        long now=android.os.SystemClock.elapsedRealtime();
        if(routeRunning&&lastRelayObservation>=0&&now-lastRelayObservation>15000){
            loseRouteObservation("Signed network component heartbeat expired; traffic remains held.");
        }
        sendStatusProbe();
        ui.postDelayed(livePoll,4000);
    }
    private void loseRouteObservation(String reason){
        if(routeRunning||verifiedHandle!=0)routeGeneration=java.util.UUID.randomUUID().toString();
        routeRunning=false;fail(reason);
    }
    private void sendStatusProbe(){
        if(relay==null||closing)return;
        try{
            Message probe=Message.obtain(null,1);Bundle data=new Bundle();data.putLong("status_probe",++statusProbe);
            probe.setData(data);probe.replyTo=inbound;relay.send(probe);
        }catch(Exception unavailable){
            loseRouteObservation(tun!=null?"Signed network component stopped responding; traffic remains held.":"Signed network component stopped responding; no Android traffic hold established.");
        }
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
            relay=null;routeRunning=false;attachPending=false;establishing=false;attachmentAcknowledged=false;
            attachedSocksPort=observedSocksPort=attachExpectedPort=-1;statusProbe++;attachAttempt++;bootstrapAttempt++;
            routeGeneration=java.util.UUID.randomUUID().toString();
            fail(tun!=null?"Tor network component disconnected; retained tunnel holds traffic.":"Tor network component disconnected; Android traffic hold not established.");
        }
        @Override public void onBindingDied(ComponentName name){
            onServiceDisconnected(name);
            if(bound){try{unbindService(this);}catch(Exception ignored){}bound=false;}
            if(!closing)ui.postDelayed(ControlTorRouteService.this::rebind,4000);
        }
        @Override public void onNullBinding(ComponentName name){onBindingDied(name);}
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
        if(closing||tun==null||relay==null||attachPending||routeRunning||observedSocksPort<1||observedSocksPort>65535)return;
        nextAttachAt=android.os.SystemClock.elapsedRealtime()+15000;attachPending=true;
        attachmentAcknowledged=false;attachedSocksPort=-1;attachExpectedPort=observedSocksPort;
        long attempt=++attachAttempt;
        try{
            if(VpnService.prepare(this)!=null||!available(this))throw new SecurityException("route authority changed");
            try(ParcelFileDescriptor duplicate=ParcelFileDescriptor.dup(tun.getFileDescriptor())){
                Message message=Message.obtain(null,4);Bundle data=new Bundle();data.putParcelable("tun",duplicate);data.putString("tun_attachment",tunAttachmentId);
                data.putLong("attach_attempt",attempt);data.putInt("expected_socks_port",attachExpectedPort);
                message.setData(data);message.replyTo=inbound;relay.send(message);
            }
            ui.postDelayed(()->{if(!closing&&attempt==attachAttempt&&attachPending&&!routeRunning){attachPending=false;fail("Signed traffic path did not acknowledge; retrying safely.");}},15000);
        }catch(Exception unavailable){attachPending=false;fail("Signed traffic path could not be reattached.");}
    }

    @Override public void onCreate(){super.onCreate();routeOwner=this;getSystemService(NotificationManager.class).createNotificationChannel(new NotificationChannel(CHANNEL,"IP and location protection",NotificationManager.IMPORTANCE_LOW));}
    private void state(String phase,String detail,boolean tunnel,boolean replaced,String country,String ip,boolean foreign){
        state(phase,detail,tunnel,replaced,country,ip,foreign,"");
    }
    private void state(String phase,String detail,boolean tunnel,boolean replaced,String country,String ip,boolean foreign,String independentIp){
        if(!"ip_verified".equals(phase))clearVerifiedUnderlay();
        current=new State(phase,detail,tunnel,replaced,country,ip,foreign,independentIp);
        ControlNexusRoutePublisher.changed();
        Notification.Builder b=new Notification.Builder(this,CHANNEL).setSmallIcon(android.R.drawable.ic_lock_lock).setContentTitle("IP and location protection").setContentText(detail).setOngoing(tunnel||!phase.equals("off"));
        Intent show=new Intent(this,MainActivity.class).putExtra("open_public_ip_settings",true);b.setContentIntent(PendingIntent.getActivity(this,7812,show,PendingIntent.FLAG_IMMUTABLE|PendingIntent.FLAG_UPDATE_CURRENT));
        if(!closing){try{startForeground(7812,b.build());}catch(RuntimeException ignored){}}
    }
    private void fail(String reason){state("interrupted",reason,tun!=null,false,"","",false);}
    @Override public int onStartCommand(Intent intent,int flags,int startId){
        String action=intent==null?"":intent.getAction();
        if(ACTION_DISABLE.equals(action)){
            boolean saved=saveOwnerEnabled(false);
            closeRoute(saved?"Protection off":"Protection stopped; disabling preference was not saved. Check Android network settings before restarting.");
            return START_NOT_STICKY;
        }
        if(ACTION_ROTATE.equals(action)){if(tun!=null&&relay!=null&&verifiedRoute()!=null&&ControlNexusRoutePublisher.hasCurrentRoute(this)){String previous=current.ip();routeGeneration=java.util.UUID.randomUUID().toString();rotating=true;automaticExitAttempts=0;state("checking","Changing Tor circuit; traffic remains routed.",true,false,"","",false);send(2);scheduleProof(previous,12000);}return ownerEnabled()?START_STICKY:START_NOT_STICKY;}
        final boolean explicit=ACTION_ENABLE.equals(action);
        final boolean systemRestore=action==null||intent==null||VpnService.SERVICE_INTERFACE.equals(action);
        // Android may restart an already owner-enabled VPN with a null intent,
        // or launch its always-on service after boot. Do not treat either as
        // first-time owner approval and do not probe the bare connection then.
        if(!explicit&&(!systemRestore||!ownerEnabled())){if(!starting&&!bound&&tun==null)stopSelfResult(startId);return START_NOT_STICKY;}
        if(closing)return START_NOT_STICKY;
        if(starting||bound||tun!=null)return START_STICKY;
        if(VpnService.prepare(this)!=null){saveOwnerEnabled(false);closeRoute("Android has not authorized system routing.");return START_NOT_STICKY;}
        boolean previouslyRequested=ownerEnabled();
        if(explicit&&!previouslyRequested&&!saveOwnerEnabled(true)){closeRoute("Could not retain owner network authorization.");return START_NOT_STICKY;}
        boolean initial=ControlTorRecoveryPolicy.initialBaseline(explicit,previouslyRequested,isLockdownEnabled());
        starting=true;
        state("connecting",initial?"Checking your connection before enabling account-free protection…":"Restoring the owner-enabled protected route…",false,false,"","",false);
        deadline=android.os.SystemClock.elapsedRealtime()+180000;
        // A public direct baseline is only measured during an explicit initial
        // activation with no system lockdown. Reconnection or reboot never
        // transmits a request through a newly exposed ordinary connection.
        if(initial)io.execute(()->{
            try{
                ControlTorRouteIdentity.Observation before=ControlTorRouteIdentity.observe(this);
                if(before==null||before.vpn()||before.physical()==null||closing||!ownerEnabled())throw new IllegalStateException("Direct baseline network unavailable");
                // This is the existing one explicit initial observation,
                // now bound to its exact non-VPN Android Network.
                String[] baseline=VpnEvidencePolicy.traceAddressObservation(body("https://www.cloudflare.com/cdn-cgi/trace",Proxy.NO_PROXY,before.active()));
                ControlTorRouteIdentity.Observation after=ControlTorRouteIdentity.observe(this);
                if(baseline[0].isBlank()||!before.stable(after)||closing||!ownerEnabled())throw new IllegalStateException("Direct baseline network changed");
                directBaseline=new DirectBaseline(baseline[0],baseline[1],before.physical());
            }
            catch(Exception unavailable){directBaseline=null;android.util.Log.w("ControlTorRoute","Direct baseline unavailable",unavailable);}
            ui.post(this::connectRelay);
        });else restoreHeldRoute();
        return START_STICKY;
    }
    /** For an already requested route, first recover the Android packet
     * boundary. Never wait for public proof through an exposed direct path. */
    private void restoreHeldRoute(){
        ui.removeCallbacks(heldRouteRetry);
        if(closing||!ownerEnabled())return;
        if(VpnService.prepare(this)!=null){saveOwnerEnabled(false);closeRoute("Android system routing authorization was revoked.");return;}
        if(tun==null&&!establishHeldRoute()){
            ui.postDelayed(heldRouteRetry,10000);return;
        }
        connectRelay();
    }
    private void connectRelay(){
        if(closing||!ownerEnabled())return;
        if(VpnService.prepare(this)!=null){saveOwnerEnabled(false);closeRoute();return;}
        if(!available(this)){fail(tun!=null?"Signed network component unavailable; retained tunnel holds traffic while waiting.":"Signed account-free component unavailable; no Android traffic hold established.");ui.postDelayed(this::connectRelay,15000);return;}
        if(bound)return;
        state("connecting",tun!=null?"Android traffic hold established; connecting to Tor…":"Connecting to the account-free Tor network; Android traffic hold not established yet…",tun!=null,false,"","",false);
        deadline=android.os.SystemClock.elapsedRealtime()+180000;
        try{bound=bindService(new Intent().setComponent(new ComponentName(COMPANION,COMPONENT)),connection,Context.BIND_AUTO_CREATE);}
        catch(Exception denied){bound=false;}
        if(!bound){fail(tun!=null?"Signed relay unavailable; retained tunnel holds traffic while waiting.":"Signed relay unavailable; no Android traffic hold established.");ui.postDelayed(this::connectRelay,10000);}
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
        sendStatusProbe();ui.postDelayed(pollTask,1000);
    }
    private boolean receive(Message message){
        if(closing||!available(this))return true;
        try{if(message.sendingUid!=getPackageManager().getPackageUid(COMPANION,0))return true;}catch(Exception invalid){return true;}
        Bundle data=message.getData();
        if(message.what==1){
            long observed=data.getLong("observed_elapsed",-1),now=android.os.SystemClock.elapsedRealtime();
            if(relay==null||!ControlTorRecoveryPolicy.statusCurrent(statusProbe,data.getLong("status_probe",-1),observed,now))return true;
            int port=data.getInt("socks_port",-1),http=data.getInt("http_port",-1);
            observedSocksPort=port>0&&port<=65535?port:-1;
            if(tun==null){
                if(!establishing&&observedSocksPort>0&&http>0&&http<=65535){
                    establishing=true;long attempt=++bootstrapAttempt;Messenger source=relay;
                    io.execute(()->bootstrap(http,attempt,source));
                }
                return true;
            }
            boolean wasRunning=routeRunning;
            if(attachmentAcknowledged&&attachedSocksPort>0&&observedSocksPort>0&&attachedSocksPort!=observedSocksPort){
                // Even a previously installed v3 companion that does not
                // echo its STATUS attachment must not mistake a new daemon
                // port for an idempotent retry of its old native engine.
                loseRouteObservation("Tor SOCKS port changed; restarting the retained TUN traffic path.");
                tunAttachmentId=java.util.UUID.randomUUID().toString();
                attachmentAcknowledged=false;attachedSocksPort=-1;attachPending=false;attachAttempt++;
                nextAttachAt=now;routeGeneration=java.util.UUID.randomUUID().toString();
                attachTunnel();return true;
            }
            String attached=data.containsKey("tun_attachment")?data.getString("tun_attachment",""):null;
            boolean live=data.getBoolean("tunnel_running",false)&&data.getBoolean("daemon_bound",false)&&
                ControlTorRecoveryPolicy.liveAttachment(tunAttachmentId,attached,attachmentAcknowledged,attachedSocksPort,observedSocksPort);
            if(!live){
                loseRouteObservation("Signed native traffic path not established for the current attachment; retained tunnel holds traffic.");
                // A stale companion engine or changed SOCKS port requires a
                // fresh handoff of the same already-authorized descriptor.
                if(data.getBoolean("daemon_bound",false)&&observedSocksPort>0&&now>=nextAttachAt)attachTunnel();
                return true;
            }
            routeRunning=true;attachmentAcknowledged=true;attachedSocksPort=observedSocksPort;attachPending=false;
            lastRelayObservation=observed;
            if(!wasRunning){
                routeGeneration=java.util.UUID.randomUUID().toString();
                state("checking","Rechecking the recovered Tor exit.",true,false,"","",false);
                scheduleProof(null,1500);
            }else if(("interrupted".equals(current.phase())||"checking".equals(current.phase()))&&!verifying&&now-lastProofAttempt>=30000L)
                scheduleProof(null,1000);
        }else if(message.what==4&&tun!=null){
            String acknowledged=data.getString("tun_attachment","");
            if(!attachPending||relay==null||!ControlTorRecoveryPolicy.sameAttachment(tunAttachmentId,acknowledged)||
                data.containsKey("attach_attempt")&&data.getLong("attach_attempt",-1)!=attachAttempt)return true;
            attachPending=false;
            int port=data.getInt("socks_port",attachExpectedPort);
            attachmentAcknowledged=data.getBoolean("tunnel_running",false)&&port==attachExpectedPort&&port==observedSocksPort;
            attachedSocksPort=attachmentAcknowledged?port:-1;
            routeRunning=false;
            if(!attachmentAcknowledged){fail("Signed network component could not acknowledge the current protected traffic path; retrying.");return true;}
            // The attach response alone is not a live route proof. Require
            // the next fresh signed STATUS observation before testing IP.
            state("connecting","Android routing held; confirming signed traffic path.",true,false,"","",false);
            ui.removeCallbacks(livePoll);ui.post(livePoll);
        }
        return true;
    }
    private void bootstrap(int http,long attempt,Messenger source){
        try{
            Proxy proxy=new Proxy(Proxy.Type.HTTP,new InetSocketAddress("127.0.0.1",http));JSONObject proof=torCheck(proxy);
            String exit=VpnEvidencePolicy.publicAddress(proof.optString("IP",""));
            DirectBaseline direct=comparableBaseline(ControlTorRouteIdentity.observe(this));
            if(!TorProofPolicy.isTor(proof.optBoolean("IsTor",false),exit)||direct!=null&&direct.ip().equals(exit))throw new IllegalStateException("Tor exit not established");
            ui.post(()->{
                if(!ControlTorRecoveryPolicy.bootstrapCurrent(closing,ownerEnabled(),relay==source,attempt,bootstrapAttempt,tun!=null))return;
                establishing=false;
                if(establishHeldRoute())return;
                // A successfully selected but temporarily unavailable Android
                // route is retried under the existing owner intent, not by
                // restarting direct baseline measurement or requesting consent.
                ui.removeCallbacks(heldRouteRetry);ui.postDelayed(heldRouteRetry,10000);
            });
        }catch(Exception pending){android.util.Log.d("ControlTorRoute","Tor bootstrap pending",pending);ui.post(()->{
            if(ControlTorRecoveryPolicy.bootstrapCurrent(closing,ownerEnabled(),relay==source,attempt,bootstrapAttempt,tun!=null)){
                establishing=false;poll();
            }
        });}
    }
    private boolean establishHeldRoute(){
        if(tun!=null)return true;
        if(closing||!ownerEnabled())return false;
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
            attachmentAcknowledged=false;attachedSocksPort=-1;
            state("connecting","Android traffic hold established; starting signed account-free traffic path…",true,false,"","",false);
            attachTunnel();ui.removeCallbacks(livePoll);ui.post(livePoll);
            return true;
        }catch(Exception|LinkageError failure){
            establishing=false;
            android.util.Log.w("ControlTorRoute","Native route failed",failure);
            fail(tun!=null?"Traffic boundary retained; waiting for the signed route.":"Android traffic hold could not start; retrying the authorized route. Ordinary traffic is not confirmed held.");
            if(tun!=null){ui.removeCallbacks(livePoll);ui.post(livePoll);return true;}
            return false;
        }
    }
    private void scheduleProof(String previous,long delay){
        String generation=routeGeneration;
        lastProofAttempt=android.os.SystemClock.elapsedRealtime();
        ui.postDelayed(()->{if(!closing&&generation.equals(routeGeneration))verifyRoutedExit(previous);},delay);
    }
    private void verifyRoutedExit(String previous){
        if(closing||tun==null||verifying)return;
        verifying=true;lastProofAttempt=android.os.SystemClock.elapsedRealtime();
        final String generation=routeGeneration;io.execute(()->{
            try{
                if(!routeRunning)throw new IllegalStateException("native transport stopped");
                Network routed=awaitVpnNetwork();
                ControlTorRouteIdentity.Observation physical=ControlTorRouteIdentity.observe(this);
                if(physical==null||!physical.protectedOn(routed))throw new IllegalStateException("Protected Android network observation unavailable");
                DirectBaseline baseline=comparableBaseline(physical);
                String directIp=baseline==null?"":baseline.ip(),directCountry=baseline==null?"":baseline.country();
                JSONObject proof=new JSONObject(body(TorProofPolicy.CHECK_URL,Proxy.NO_PROXY,routed));
                String ip=VpnEvidencePolicy.publicAddress(proof.optString("IP",""));
                if(!TorProofPolicy.isTor(proof.optBoolean("IsTor",false),ip)||ip.equals(directIp))
                    throw new IllegalStateException("official Tor exit not established");
                IndependentExit measured=independentExit(this,routed,directIp.isBlank()?ip:directIp);
                String[] independent=new String[]{measured.ip(),measured.country()};
                ControlTorRouteIdentity.Observation after=ControlTorRouteIdentity.observe(this);
                if(!currentVerifiedNetwork(routed,generation)||!physical.stable(after)||baseline!=null&&baseline!=comparableBaseline(after))throw new IllegalStateException("protected network changed during verification");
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
                    ControlTorRouteIdentity.Observation currentNetwork=ControlTorRouteIdentity.observe(this);
                    if(!currentVerifiedNetwork(routed,generation)||!physical.stable(currentNetwork)||
                        baseline!=null&&baseline!=comparableBaseline(currentNetwork)){fail("Protected network changed during verification; the protected verification will retry.");return;}
                    rotating=false;
                    // Do not request a particular country or encode the
                    // user's location. Compare independently observed exit
                    // geography with the actual direct baseline.
                    if(!foreign&&!directCountry.isBlank()&&!independent[1].isBlank()&&automaticExitAttempts<MAX_AUTOMATIC_EXIT_ATTEMPTS&&relay!=null){
                        automaticExitAttempts++;
                        state("geographic_check","Public IP replaced. Seeking a different observed exit country ("+automaticExitAttempts+"/"+MAX_AUTOMATIC_EXIT_ATTEMPTS+").",true,true,independent[1],ip,false,independent[0]);
                        send(2);scheduleProof(ip,14000);return;
                    }
                    String note=restored?"Protected Tor exit independently verified; no current comparable direct-network baseline.":
                        foreign?"Public IP replacement observed; independent exit country differs from the direct baseline. Full leakage qualification pending.":
                        independent[1].isBlank()?"Public IP replaced; exit country unavailable. Full leakage qualification pending.":
                        previous!=null&&previous.equals(ip)?"Public IP replaced; Tor has not verified a changed exit or different country.":"Public IP replaced; a different country is not yet verified.";
                    setVerifiedUnderlay(physical,routed.getNetworkHandle());
                    state("ip_verified",note,true,replaced,independent[1],ip,foreign,independent[0]);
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
    private void closeRoute(){closeRoute("Protection off");}
    private void closeRoute(String detail){if(closing)return;closing=true;ui.removeCallbacksAndMessages(null);
        routeRunning=false;clearVerifiedUnderlay();directBaseline=null;lastRelayObservation=-1;
        current=new State("off",detail,false,false,"","",false);ControlNexusRoutePublisher.changed();
        if(tun!=null){try{tun.close();}catch(Exception ignored){}tun=null;}
        if(relay!=null){try{relay.send(Message.obtain(null,3));}catch(Exception ignored){}}
        relay=null;if(bound){try{unbindService(connection);}catch(Exception ignored){}bound=false;}
        current=new State("off",detail,false,false,"","",false);stopForeground(STOP_FOREGROUND_REMOVE);stopSelf();
    }
    @Override public void onRevoke(){saveOwnerEnabled(false);closeRoute();super.onRevoke();}
    @Override public void onDestroy(){closeRoute();if(routeOwner==this)routeOwner=null;io.shutdownNow();super.onDestroy();}
}
