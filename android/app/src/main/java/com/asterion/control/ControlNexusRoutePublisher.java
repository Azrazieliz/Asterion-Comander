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
    private static volatile Snapshot admitted;
    private static volatile String activation="";
    private static volatile long lastSent=-1;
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
            if(tor!=null&&tor.handle()==handle){
                // The signed Tor companion intentionally maps hostname DNS
                // answers into 240/4. Attest this only when Android exposes
                // the exact private map-DNS endpoint installed by that path.
                if(props.getDnsServers().size()!=1||!"198.18.0.2".equals(props.getDnsServers().get(0).getHostAddress()))return null;
                return new Snapshot(handle,"tor",tor.generation(),tor.lockdown(),"tor_mapdns_v1");
            }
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
                wireguard.equals(admitted)&&wg.optBoolean("active")&&wg.optBoolean("android_validated_vpn_route");
            if(established&&wg.optBoolean("active_profile_verified")&&
                wg.optBoolean("full_tunnel_owner_approved")&&!wg.optBoolean("transition_in_progress")&&
                !wg.optBoolean("paired_private_host_exception"))return wireguard;
        }catch(Exception|LinkageError unavailable){return null;}
        return null;
    }
    /** Android qualification can observe the real local route candidate
     * without implying the separately installed Nexus accepted its receipt. */
    static boolean hasCurrentRoute(Context context){return observation(context)!=null;}
    static boolean hasAcknowledgedCurrentRoute(Context context){
        Snapshot current=observation(context);long age=SystemClock.elapsedRealtime()-lastSent;
        return current!=null&&current.equals(admitted)&&lastSent>=0&&age>=0&&age<=30000L;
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
        Snapshot current=observation(context);
        return current!=null&&current.equals(admitted)&&activation.equals(packet.optString("activation_id"))
            &&current.handle==packet.optLong("network_handle")&&current.kind.equals(packet.optString("kind"))
            &&current.lockdown==packet.optBoolean("system_lockdown")&&current.dnsMode.equals(packet.optString("dns_mode"));
    }
    private static void tick(){
        Context context=app;if(context==null)return;
        try{
            Snapshot observed=observation(context);
            Snapshot old=admitted;
            if(old!=null&&!old.equals(observed)){
                String prior=activation;admitted=null;activation="";lastSent=-1;
                // The old exact activation is a tombstone; a delayed loss
                // cannot invalidate a newer observed handle.
                try{AppBridge.observeNexusDownloadRoute(context,packet(context,old,prior,"lost"));}catch(Exception ignored){}
            }
            if(observed==null)return;
            if(!observed.equals(admitted)){
                admitted=observed;activation=UUID.randomUUID().toString();lastSent=-1;
            }
            long now=SystemClock.elapsedRealtime();
            // After a prolonged provider/approval failure use a fresh
            // activation. A local owner revocation tombstone cannot be
            // overwritten by replaying the old activation after reapproval.
            if(lastSent>=0&&now-lastSent>25000L){activation=UUID.randomUUID().toString();lastSent=-1;}
            if(lastSent>=0&&now-lastSent<8000L)return;
            JSONObject request=packet(context,observed,activation,"active");
            JSONObject receipt=AppBridge.observeNexusDownloadRoute(context,request);
            if(receipt.optBoolean("full_tunnel")&&receipt.optBoolean("control_owner_verified")&&
                request.getString("activation_id").equals(receipt.optString("activation_id"))&&
                request.getLong("network_handle")==receipt.optLong("network_handle")&&
                (!receipt.has("dns_mode")||request.getString("dns_mode").equals(receipt.optString("dns_mode")))&&
                request.getLong("elapsed_realtime_ms")==receipt.optLong("observation_elapsed_realtime_ms"))lastSent=now;
        }catch(Exception|LinkageError unavailable){
            // Expiry on Nexus is authoritative. Never manufacture an
            // acknowledgement to extend a disconnected or rejected lease.
        }
    }
}
