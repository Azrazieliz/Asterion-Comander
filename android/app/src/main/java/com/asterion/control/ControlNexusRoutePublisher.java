package com.asterion.control;

import android.content.Context;
import android.net.ConnectivityManager;
import android.net.Network;
import android.net.NetworkCapabilities;
import android.net.LinkProperties;
import android.net.RouteInfo;
import android.net.IpPrefix;
import android.os.Process;
import android.os.SystemClock;
import org.json.JSONObject;
import java.util.ArrayList;
import java.util.List;
import java.util.UUID;
import java.util.concurrent.ScheduledThreadPoolExecutor;
import java.util.concurrent.TimeUnit;
import java.util.concurrent.atomic.AtomicBoolean;

/** Observe only the actual Control-owned Android VPN. Renew local peer
 * authority while an owner-approved protected route exists; never start
 * a tunnel, fetch content, or use ordinary network from this service. */
final class ControlNexusRoutePublisher {
    private static final ScheduledThreadPoolExecutor worker=new ScheduledThreadPoolExecutor(1,r->{
        Thread t=new Thread(r,"nexus-route-observation");t.setDaemon(true);return t;
    });
    private static final AtomicBoolean installed=new AtomicBoolean(),queued=new AtomicBoolean();
    private static volatile Context app;
    private static final String NEXUS_PACKAGE="com.asterion.nexus";
    // Local route continuity is separate from the peer's permission and
    // acknowledgement. The immutable activation binds all three values.
    // Even if an Android handle or backend generation is reused after
    // main-process restart, an old protected Browser receipt cannot revive.
    private static final String LOCAL_ROUTE_EPOCH=UUID.randomUUID().toString();
    private static volatile Snapshot locallyAdmitted;
    private static volatile ControlNexusRouteLease.Activation<Snapshot> admitted;
    private record Snapshot(long handle,String kind,String ownerGeneration,boolean lockdown,String dnsMode){}
    static void install(Context context){
        app=context.getApplicationContext();
        if(!installed.compareAndSet(false,true))return;
        worker.setRemoveOnCancelPolicy(true);
        ConnectivityManager manager=app.getSystemService(ConnectivityManager.class);
        try{if(manager!=null)manager.registerDefaultNetworkCallback(new ConnectivityManager.NetworkCallback(){
            @Override public void onAvailable(Network n){changed();}
            @Override public void onLost(Network n){changed();}
            @Override public void onCapabilitiesChanged(Network n,NetworkCapabilities caps){changed();}
            @Override public void onLinkPropertiesChanged(Network n,LinkProperties lp){changed();}
        });}catch(RuntimeException ignored){}
        worker.scheduleWithFixedDelay(ControlNexusRoutePublisher::tick,0,5,TimeUnit.SECONDS);
    }
    static void changed(){
        if(app!=null&&queued.compareAndSet(false,true))worker.execute(()->{
            queued.set(false);tick();
        });
    }
    private static Snapshot observation(Context context){
        try{
            ConnectivityManager cm=context.getSystemService(ConnectivityManager.class);
            Network network=cm==null?null:cm.getActiveNetwork();
            if(network==null)return null;
            NetworkCapabilities caps=cm.getNetworkCapabilities(network);
            LinkProperties props=cm.getLinkProperties(network);
            if(caps==null||props==null||props.getDnsServers().isEmpty()||!caps.hasTransport(NetworkCapabilities.TRANSPORT_VPN)
                ||caps.hasCapability(NetworkCapabilities.NET_CAPABILITY_NOT_VPN)||!caps.hasCapability(NetworkCapabilities.NET_CAPABILITY_INTERNET)
                ||caps.getOwnerUid()!=Process.myUid())return null;
            List<byte[]> addresses=new ArrayList<>();List<Integer> lengths=new ArrayList<>();
            for(RouteInfo route:props.getRoutes()){
                if(android.os.Build.VERSION.SDK_INT>=33&&route.getType()!=RouteInfo.RTN_UNICAST&&route.getType()!=RouteInfo.RTN_UNREACHABLE)return null;
                IpPrefix prefix=route.getDestination();if(prefix==null)return null;
                addresses.add(prefix.getAddress().getAddress());lengths.add(prefix.getPrefixLength());
            }
            if(!ControlNexusRoutePolicy.fullTunnel(addresses,lengths))return null;
            long handle=network.getNetworkHandle();
            ControlTorRouteService.VerifiedRoute tor=ControlTorRouteService.verifiedRoute();
            boolean mapDnsPresent=props.getDnsServers().stream().anyMatch(address->"198.18.0.2".equals(address.getHostAddress()));
            boolean mappedDns=props.getDnsServers().size()==1&&mapDnsPresent;
            if(tor!=null&&tor.handle()==handle){
                // The signed Tor companion intentionally maps hostname DNS
                // answers into 240/4. Attest this only when Android exposes
                // the exact private map-DNS endpoint installed by that path.
                if(!mappedDns)return null;
                return new Snapshot(handle,"tor",tor.generation(),tor.lockdown(),"tor_mapdns_v1");
            }
            // Both native backends belong to the same Android UID. A Tor
            // TUN awaiting fresh proof (including a rotating/recovering
            // circuit) is not evidence that an old WireGuard backend's
            // handshake describes Android's currently selected route.
            if(mapDnsPresent||ControlTorRouteService.status().tunnel()||
                ControlTorRouteService.ownerProtectionRequested(context))return null;
            // WireGuard has its own real userspace backend, independently
            // verified handshake and approved full-route configuration. Never
            // mistake an unrelated generic VPN or a split private-host route
            // for that backend.
            JSONObject wg=ControlPrivateVpn.status(context);
            Snapshot wireguard=new Snapshot(handle,"wireguard",wg.getLong("tunnel_generation")+":"+ControlPrivateVpn.underlayGeneration(),
                wg.optBoolean("android_blocks_traffic_without_vpn"),"ordinary_ip");
            // A previously admitted exact still-UP tunnel can be idle long
            // enough to age its handshake. Do not deadlock the next protected
            // request waiting for itself to refresh peer traffic. The actual
            // Android route, backend, and underlay all still have to agree.
            boolean established=wg.optBoolean("verified_active_tunnel")||
                wireguard.equals(locallyAdmitted)&&wg.optBoolean("active")&&wg.optBoolean("android_validated_vpn_route");
            if(established&&wg.optBoolean("active_profile_verified")&&
                wg.optBoolean("full_tunnel_owner_approved")&&!wg.optBoolean("transition_in_progress")&&
                !wg.optBoolean("paired_private_host_exception"))return wireguard;
        }catch(Exception|LinkageError unavailable){return null;}
        return null;
    }
    /** Android qualification can observe the real local route candidate
     * without implying the separately installed Nexus accepted its receipt. */
    static boolean hasCurrentRoute(Context context){return observation(context)!=null;}
    private static String peerAuthority(Context context){
        try{return AppBridge.approvedExternalIdentity(context,NEXUS_PACKAGE);}
        catch(Exception|LinkageError unavailable){return "";}
    }
    enum NexusRouteStatus { LOCAL_UNAVAILABLE, PEER_UNAVAILABLE, AWAITING_ACKNOWLEDGEMENT, ACKNOWLEDGED }
    /** Read-only presentation of the same proof used for dispatch admission.
     * A current local route and a peer acknowledgement are distinct and
     * neither proves that a Nexus download has transferred any bytes. */
    static NexusRouteStatus nexusRouteStatus(Context context){
        Snapshot observed=observation(context);
        if(observed==null)return NexusRouteStatus.LOCAL_UNAVAILABLE;
        ControlNexusRouteLease.Activation<Snapshot> lease=admitted;
        String authority=peerAuthority(context);
        if(authority.isBlank())return NexusRouteStatus.PEER_UNAVAILABLE;
        return lease!=null&&lease.current(observed,authority)&&
            lease.acknowledged(SystemClock.elapsedRealtime())&&admitted==lease?
            NexusRouteStatus.ACKNOWLEDGED:NexusRouteStatus.AWAITING_ACKNOWLEDGEMENT;
    }
    static boolean hasAcknowledgedCurrentRoute(Context context){
        return nexusRouteStatus(context)==NexusRouteStatus.ACKNOWLEDGED;
    }
    /** Browser's local reviewed route is independent of Nexus approval.
     * Null means requested/transitioning protection is not locally verified.
     * An ordinary value means no Control-owned public-IP protection is
     * requested; it is not proof of an Internet connection or public IP. */
    record LocalBrowserRoute(Snapshot observed){
        boolean protectedRoute(){return observed!=null;}
        long networkHandle(){return observed==null?0:observed.handle();}
    }
    static LocalBrowserRoute localBrowserDownloadRoute(Context context){
        try{
            Snapshot actual=observation(context);
            boolean torRequested=ControlTorRouteService.ownerProtectionRequested(context);
            if(actual!=null){
                if(torRequested&&!"tor".equals(actual.kind()))return null;
                return new LocalBrowserRoute(actual);
            }
            if(torRequested||ControlTorRouteService.status().tunnel())return null;
            JSONObject wg=ControlPrivateVpn.status(context);
            if(wg.optBoolean("full_tunnel_owner_approved")&&
                (wg.optBoolean("active")||wg.optBoolean("transition_in_progress")))return null;
            return new LocalBrowserRoute(null);
        }catch(Exception|LinkageError unavailable){return null;}
    }
    static boolean matchesLocalBrowserDownloadRoute(Context context,LocalBrowserRoute reviewed){
        return reviewed!=null&&reviewed.equals(localBrowserDownloadRoute(context));
    }
    /** Same-UID Browser provider response from the process that owns the
     * actual tunnels and peer proof. No source URL, IP, peer invocation or
     * tunnel activation is needed. Browser cannot construct this proof from
     * its isolated process's copies of the service statics/preferences. */
    static JSONObject localBrowserRouteReceipt(Context context)throws Exception{
        LocalBrowserRoute route=localBrowserDownloadRoute(context);
        if(route==null)return new JSONObject().put("ok",false).put("mode","unavailable");
        if(!route.protectedRoute())return new JSONObject().put("ok",true).put("mode","ordinary")
            .put("identity","ordinary").put("network_handle",0L);
        Snapshot observed=route.observed();
        JSONObject identity=new JSONObject().put("epoch",LOCAL_ROUTE_EPOCH).put("handle",observed.handle())
            .put("kind",observed.kind()).put("generation",observed.ownerGeneration())
            .put("lockdown",observed.lockdown()).put("dns",observed.dnsMode());
        byte[] digest=java.security.MessageDigest.getInstance("SHA-256")
            .digest(identity.toString().getBytes(java.nio.charset.StandardCharsets.UTF_8));
        StringBuilder hex=new StringBuilder(64);
        for(byte b:digest)hex.append(Character.forDigit((b&255)>>>4,16)).append(Character.forDigit(b&15,16));
        return new JSONObject().put("ok",true).put("mode","protected").put("identity",hex.toString())
            .put("network_handle",route.networkHandle());
    }
    /** Ephemeral route authority for one Nexus Browser owner review, not
     * proof that Nexus transferred any bytes. Local protection alone does
     * not establish peer acknowledgement. */
    static String browserDownloadRouteReview(Context context){
        try{
            LocalBrowserRoute local=localBrowserDownloadRoute(context);
            if(local==null)return "";
            if(!local.protectedRoute())return "ordinary";
            ControlNexusRouteLease.Activation<Snapshot> lease=admitted;
            if(lease!=null&&lease.current(local.observed(),peerAuthority(context))&&
                lease.acknowledged(SystemClock.elapsedRealtime())&&admitted==lease)
                return "protected:"+lease.id();
            return "";
        }catch(Exception|LinkageError unavailable){return "";}
    }
    static boolean matchesBrowserDownloadRoute(Context context,String reviewed){
        return reviewed!=null&&!reviewed.isBlank()&&reviewed.equals(browserDownloadRouteReview(context));
    }
    private static JSONObject packet(Context context,Snapshot snapshot,String activation,String state)throws Exception{
        int boot=android.provider.Settings.Global.getInt(context.getContentResolver(),"boot_count",-1);
        if(boot<0)throw new SecurityException("Android boot identity unavailable");
        return new JSONObject().put("version",1).put("state",state).put("owner_uid",Process.myUid())
            .put("boot_count",boot).put("elapsed_realtime_ms",SystemClock.elapsedRealtime())
            .put("network_handle",snapshot.handle).put("kind",snapshot.kind)
            .put("activation_id",activation).put("system_lockdown",snapshot.lockdown)
            .put("transport",snapshot.kind.equals("tor")?"tcp_only":"ip").put("dns_mode",snapshot.dnsMode);
    }
    static boolean stillCurrent(Context context,JSONObject packet){
        ControlNexusRouteLease.Activation<Snapshot> lease=admitted;
        Snapshot current=observation(context);
        return lease!=null&&lease.current(current,peerAuthority(context))&&lease.id().equals(packet.optString("activation_id"))
            &&"active".equals(packet.optString("state"))&&packet.optInt("version")==1&&packet.optLong("owner_uid")==Process.myUid()
            &&current.handle==packet.optLong("network_handle")&&current.kind.equals(packet.optString("kind"))
            &&current.lockdown==packet.optBoolean("system_lockdown")&&current.dnsMode.equals(packet.optString("dns_mode"))
            &&(current.kind.equals("tor")?"tcp_only":"ip").equals(packet.optString("transport"))&&admitted==lease;
    }
    private static void tick(){
        Context context=app;if(context==null)return;
        try{
            Snapshot observed=observation(context);locallyAdmitted=observed;
            ControlNexusRouteLease.Activation<Snapshot> old=admitted;
            if(observed==null&&old==null)return;
            String authority=peerAuthority(context);
            if(old!=null&&!old.current(observed,authority)){
                admitted=null;
                // The old exact activation is a tombstone. Deliver a loss
                // only to the same still-approved peer authority. Revoking
                // approval immediately invalidates our local receipt; the
                // peer's authoritative lease expiry covers an unavailable
                // or no-longer-authorized Binder endpoint.
                if(ControlNexusRouteLease.lostUnderSameAuthority(old,authority))
                    try{AppBridge.observeNexusDownloadRoute(context,packet(context,old.route(),old.id(),"lost"),old.authority());}
                    catch(Exception ignored){}
            }
            if(observed==null||authority.isBlank())return;
            long now=SystemClock.elapsedRealtime();
            ControlNexusRouteLease.Activation<Snapshot> lease=admitted;
            if(lease==null||lease.rotate(now)){
                lease=ControlNexusRouteLease.fresh(observed,authority,UUID.randomUUID().toString(),now);
                admitted=lease;
            }
            if(!lease.renew(now))return;
            JSONObject request=packet(context,observed,lease.id(),"active");
            JSONObject receipt=AppBridge.observeNexusDownloadRoute(context,request,lease.authority());
            // A late route receipt cannot survive a changed local route,
            // approval epoch, installed peer build, or activation.
            if(Boolean.TRUE.equals(receipt.opt("full_tunnel"))&&Boolean.TRUE.equals(receipt.opt("control_owner_verified"))&&
                request.getString("activation_id").equals(receipt.optString("activation_id"))&&
                request.getLong("network_handle")==receipt.optLong("network_handle")&&
                ControlNexusRouteLease.dnsReceiptMatches(request.getString("dns_mode"),receipt.has("dns_mode"),receipt.optString("dns_mode"))&&
                request.getLong("elapsed_realtime_ms")==receipt.optLong("observation_elapsed_realtime_ms")&&
                admitted==lease&&stillCurrent(context,request))
                admitted=lease.confirmed(request.getLong("elapsed_realtime_ms"));
        }catch(Exception|LinkageError unavailable){
            // Expiry on Nexus is authoritative. Never manufacture an
            // acknowledgement to extend a disconnected or rejected lease.
        }
    }
}
