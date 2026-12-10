package com.asterion.control;

import android.content.Context;
import android.content.SharedPreferences;
import android.os.SystemClock;
import android.net.ConnectivityManager;
import android.net.Network;
import android.net.NetworkCapabilities;
import android.net.LinkProperties;
import android.net.RouteInfo;
import java.net.Inet6Address;
import java.net.InetAddress;
import org.json.JSONObject;
import java.io.ByteArrayOutputStream;
import java.io.InputStream;
import java.net.HttpURLConnection;
import java.net.URL;
import java.nio.charset.StandardCharsets;
import java.util.Arrays;
import java.util.Locale;

/**
 * A deliberate, user-triggered public-IP / indicative throughput check.
 * This NEVER asserts successful VPN routing merely because VpnService is UP.
 * Uses public HTTPS endpoints; the external providers see this device's egress
 * address, so this operation is never performed silently in the background.
 * No bearer tokens, WireGuard keys, payloads or private app files are sent.
 */
final class ControlVpnVerification {
    private static final String PREFS="control_vpn_quality_v1";
    private static final long BASELINE_MAX_AGE_MS=24L*60*60*1000;
    private static final int SPEED_BYTES=1_048_576;
    private ControlVpnVerification(){}

    // Deliberately process-local: a previous boot or newly connected tunnel
    // must not inherit a positive status. No public addresses are retained here.
    private static final long EXIT_SUMMARY_AGE_MS=5*60*1000L;
    record ExitSummary(String country,String family,String target,String outcome){}
    private record ExitObservation(ExitSummary summary,RouteSnapshot route,String profile,
                                   long generation,long elapsed){}
    private static volatile ExitObservation latestExit;

    static ExitSummary currentExitSummary(Context c){
        ExitObservation saved=latestExit;
        if(saved==null)return null;
        long age=SystemClock.elapsedRealtime()-saved.elapsed();
        if(age<0||age>=EXIT_SUMMARY_AGE_MS)return null;
        try{
            if(!saved.route().stable(new RouteSnapshot(c))||
               !saved.summary().target().equals(ControlPrivateVpn.requestedExitCountry(c))||
               !ControlPrivateVpn.currentExitSampleAuthority(c,saved.profile(),saved.generation(),saved.route().underlay)||
               latestExit!=saved)return null;
            return saved.summary();
        }catch(Exception unavailable){return null;}
    }

    private static JSONObject summarizeExit(Context c,JSONObject receipt,RouteSnapshot route,String profile,
                                            long generation,long elapsed,String target,String comparison)throws Exception{
        String country=receipt.optString("observed_country_code","");
        String outcome=VpnEvidencePolicy.locationGoal(target,country,comparison,receipt.optString("dual_stack_egress"));
        receipt.put("exit_comparison",comparison).put("location_goal",outcome);
        if(ControlPrivateVpn.currentExitSampleAuthority(c,profile,generation,route.underlay)){
            ExitSummary summary=new ExitSummary(country,receipt.optString("country_observed_address_family",""),target,outcome);
            latestExit=new ExitObservation(summary,route,profile,generation,elapsed);
        }
        return receipt;
    }


    private static String fetchPublicIp(Network network,boolean ipv6) throws Exception {
        HttpURLConnection conn=null;
        try {
            conn=(HttpURLConnection)network.openConnection(new URL(
                ipv6?"https://api6.ipify.org?format=json":"https://api.ipify.org?format=json"),java.net.Proxy.NO_PROXY);
            conn.setConnectTimeout(6000);
            conn.setReadTimeout(7000);
            conn.setInstanceFollowRedirects(false);
            conn.setUseCaches(false);
            conn.setRequestProperty("Accept","application/json");
            if(conn.getResponseCode()!=200)
                throw new IllegalStateException("public_ip_http_"+conn.getResponseCode());
            try(InputStream stream=conn.getInputStream()){
                byte[] chunk=new byte[1024];
                ByteArrayOutputStream bytes=new ByteArrayOutputStream();
                int n;
                while((n=stream.read(chunk))!=-1){
                    if(bytes.size()+n>2048)
                        throw new IllegalStateException("ip_result_too_large");
                    bytes.write(chunk,0,n);
                }
                String ip=VpnEvidencePolicy.observedPublicAddress(new JSONObject(
                    new String(bytes.toByteArray(),StandardCharsets.UTF_8)).getString("ip"),ipv6);
                if(ip.isEmpty())throw new IllegalStateException("public_ip_response_not_global");
                return ip;
            }
        }finally{if(conn!=null)conn.disconnect();}
    }

    private static final class Egress {
        final String ipv4,ipv6;
        Egress(String ipv4,String ipv6){this.ipv4=ipv4;this.ipv6=ipv6;}
        boolean any(){return !ipv4.isEmpty()||!ipv6.isEmpty();}
        boolean stable(Egress after){return VpnEvidencePolicy.stableEgress(ipv4,ipv6,after.ipv4,after.ipv6);}
    }
    private static Egress readEgress(Network network){
        String ipv4="",ipv6="";
        try{ipv4=fetchPublicIp(network,false);}catch(Exception unavailable){}
        try{ipv6=fetchPublicIp(network,true);}catch(Exception unavailable){}
        return new Egress(ipv4,ipv6);
    }

    private record Countries(String ipv4,String ipv6){}
    private static Countries readCountries(Network network,Egress first)throws InterruptedException{
        final InetAddress[] addresses;
        try{addresses=network.getAllByName(VpnFamilyTrace.hostname());}
        catch(java.net.UnknownHostException unavailable){return new Countries("","");}
        java.util.concurrent.ExecutorService probes=java.util.concurrent.Executors.newFixedThreadPool(2);
        try{
            var v4=probes.submit(()->VpnFamilyTrace.observe(network,addresses,false,first.ipv4));
            var v6=probes.submit(()->VpnFamilyTrace.observe(network,addresses,true,first.ipv6));
            return new Countries(countryResult(v4),countryResult(v6));
        }finally{probes.shutdownNow();}
    }

    private static String countryResult(java.util.concurrent.Future<String> observation)throws InterruptedException{
        try{return observation.get(6500,java.util.concurrent.TimeUnit.MILLISECONDS);}
        catch(java.util.concurrent.ExecutionException|java.util.concurrent.TimeoutException unavailable){
            observation.cancel(true);return "";
        }
    }

    record RotationSample(String ipv4,String ipv6,String country,long physical,long underlay){}
    /** Exclusive switch worker sample, bound to an installed tunnel generation
     * rather than writing or reusing the normal direct-network baseline. */
    static RotationSample rotationSample(Context c,long generation)throws Exception{
        if(!MEASURING.compareAndSet(false,true))throw new IllegalStateException("vpn_measurement_already_active");
        try{
            latestExit=null;
            RouteSnapshot before=new RouteSnapshot(c);
            JSONObject tunnelBefore=ControlPrivateVpn.status(c);
            if(!before.fullTunnelRoute()||!tunnelBefore.optBoolean("active")||
                !tunnelBefore.optBoolean("transition_in_progress")||generation<0||
                tunnelBefore.optLong("tunnel_generation",-1)!=generation)
                throw new IllegalStateException("rotation_tunnel_unverified");
            Egress first=readEgress(before.network);
            Countries location=readCountries(before.network,first);
            if(!"IPv4 and IPv6".equals(VpnEvidencePolicy.countryFamilyEvidence(location.ipv4(),location.ipv6())))
                throw new IllegalStateException("rotation_exit_country_unverified");
            Egress last=readEgress(before.network);
            RouteSnapshot after=new RouteSnapshot(c);
            JSONObject tunnelAfter=ControlPrivateVpn.status(c);
            if(!before.stable(after)||!first.stable(last)||!measuredPeer(tunnelBefore,tunnelAfter)||
                tunnelAfter.optLong("tunnel_generation",-1)!=generation)
                throw new IllegalStateException("rotation_route_changed_during_check");
            return new RotationSample(first.ipv4,first.ipv6,location.ipv4(),before.physicalNetwork,before.underlay);
        }finally{MEASURING.set(false);}
    }

    static String retainedDirectCountry(Context context){
        try{
            RouteSnapshot now=new RouteSnapshot(context);
            SharedPreferences prefs=context.getSharedPreferences(PREFS,Context.MODE_PRIVATE);
            if(!VpnEvidencePolicy.sameBaseline(now.physicalHandle(),prefs.getLong("exit_normal_network",0),
                bootCount(context),prefs.getInt("exit_normal_boot",-1),
                SystemClock.elapsedRealtime()-prefs.getLong("exit_normal_time",-1),BASELINE_MAX_AGE_MS))return "";
            String c4=prefs.getString("exit_normal_ipv4_country",""),c6=prefs.getString("exit_normal_ipv6_country","");
            return "IPv4 and IPv6".equals(VpnEvidencePolicy.countryFamilyEvidence(c4,c6))?c4:"";
        }catch(Exception unavailable){return "";}
    }

    static boolean sameDirectCountryBaseline(Context context,String directCountry,long epoch){
        return VpnEvidencePolicy.validExitCountry(directCountry)&&directCountry.equals(retainedDirectCountry(context))&&
            epoch>=0&&epoch==context.getSharedPreferences(PREFS,Context.MODE_PRIVATE).getLong("exit_normal_time",-1);
    }

    /** Separate, quick owner-triggered egress observation. Cloudflare's
     * reported country is useful evidence, not proof of city/GPS location or
     * a guaranteed provider country. No speed or provider trust claim. */
    static JSONObject observeExit(Context context)throws Exception{
        if(!MEASURING.compareAndSet(false,true))throw new IllegalStateException("vpn_measurement_already_active");
        try{
            latestExit=null;
            RouteSnapshot before=new RouteSnapshot(context);
            long firstPhysicalHandle=before.physicalHandle();
            JSONObject tunnelBefore=ControlPrivateVpn.status(context);
            if(tunnelBefore.optBoolean("transition_in_progress"))throw new IllegalStateException("VPN is changing; retry the measurement");
            boolean active=tunnelBefore.optBoolean("active");
            String profile=before.vpn&&active?ControlPrivateVpn.exitProfileIdentity(context):"";
            String target=profile.isEmpty()?"":ControlPrivateVpn.requestedExitCountry(context);
            Egress first=readEgress(before.network);
            String ipv4=first.ipv4,ipv6=first.ipv6;
            if(!first.any())throw new IllegalStateException("Neither public IPv4 nor IPv6 could be observed");
            Countries locations=readCountries(before.network,first);
            String country=VpnEvidencePolicy.observedCountry(locations.ipv4(),locations.ipv6());
            String countryFamily=VpnEvidencePolicy.countryFamilyEvidence(locations.ipv4(),locations.ipv6());
            boolean matches=!locations.ipv4().isEmpty()||!locations.ipv6().isEmpty();
            Egress afterEgress=readEgress(before.network);
            RouteSnapshot after=new RouteSnapshot(context);
            JSONObject tunnelAfter=ControlPrivateVpn.status(context);
            if(!before.stable(after)||!first.stable(afterEgress)||!sameTunnel(tunnelBefore,tunnelAfter,active)||
                (!profile.isEmpty()&&(!profile.equals(ControlPrivateVpn.exitProfileIdentity(context))||
                  !target.equals(ControlPrivateVpn.requestedExitCountry(context)))))
                throw new IllegalStateException("Network, egress or tunnel changed during exit observation");
            JSONObject receipt=new JSONObject().put("ok",true).put("public_ipv4",ipv4).put("public_ipv6",ipv6)
                .put("observed_country_code",country).put("country_observed_address_family",countryFamily)
                .put("observed_ipv4_country",locations.ipv4()).put("observed_ipv6_country",locations.ipv6())
                .put("requested_country",target)
                .put("exit_ip_agreement",matches)
                .put("country_source",country.isEmpty()?JSONObject.NULL:"Cloudflare trace")
                .put("vpn_route_observed",before.vpn)
                .put("route_kind",!before.vpn?"direct":active?"control_vpn":"system_vpn")
                .put("public_route_coverage",before.covered4&&before.covered6)
                .put("configured_dns_routes_covered",before.dnsRoutesCovered)
                .put("physical_transport",before.transport).put("measurement_timestamp_ms",System.currentTimeMillis())
                .put("provider_country_verified",false).put("gps_location_measured",false);
            SharedPreferences prefs=context.getSharedPreferences(PREFS,Context.MODE_PRIVATE);
            long now=android.os.SystemClock.elapsedRealtime();
            long handle=after.physicalHandle();
            if(handle!=firstPhysicalHandle)throw new IllegalStateException("Physical network changed during exit observation");
            int boot=android.provider.Settings.Global.getInt(context.getContentResolver(),
                android.provider.Settings.Global.BOOT_COUNT,-1);
            if(!before.vpn){
                if(active||handle==0||boot<0)return receipt.put("exit_comparison","no_comparable_baseline_or_tunnel");
                if(!prefs.edit().putString("exit_normal_ipv4_country",locations.ipv4()).putString("exit_normal_ipv6_country",locations.ipv6())
                    .putString("exit_normal_ipv4",ipv4)
                    .putString("exit_normal_ipv6",ipv6)
                    .putLong("exit_normal_time",now).putLong("exit_normal_network",handle)
                    .putInt("exit_normal_boot",boot).commit())return receipt.put("exit_comparison","baseline_not_saved");
                return receipt.put("exit_comparison","normal_baseline").put("direct_evidence_epoch",now);
            }
            long age=now-prefs.getLong("exit_normal_time",-1);
            boolean comparable=VpnEvidencePolicy.sameBaseline(handle,prefs.getLong("exit_normal_network",0),
                boot,prefs.getInt("exit_normal_boot",-1),age,BASELINE_MAX_AGE_MS);
            boolean ourTunnel=measuredPeer(tunnelBefore,tunnelAfter);
            receipt.put("tunnel_traffic_observed_during_measurement",ourTunnel);
            boolean fullRoute=before.fullTunnelRoute();
            if(!profile.isEmpty()&&ourTunnel&&fullRoute&&matches&&handle!=0&&boot>=0){
                long generation=tunnelAfter.optLong("tunnel_generation",-1);
                JSONObject previousSample=null;
                try{previousSample=ControlPrivateVpn.previousExitSample(context);}catch(Exception unavailable){}
                boolean retained=false;
                try{
                    JSONObject sample=new JSONObject().put("boot",boot).put("network",handle).put("elapsed",now)
                        .put("ipv4",ipv4).put("ipv6",ipv6);
                    retained=ControlPrivateVpn.recordExitSample(context,profile,generation,before.underlay,sample);
                }catch(Exception unavailable){}
                receipt.put("verified_exit_sample_saved",retained).put("automatic_rotation_verified",false);
                if(retained&&previousSample!=null){
                    long elapsed=now-previousSample.optLong("elapsed",now);
                    String transition=VpnEvidencePolicy.observedExitTransition(
                        previousSample.optInt("boot",-1)==boot&&previousSample.optLong("network",0)==handle,elapsed,
                        previousSample.optString("ipv4",""),previousSample.optString("ipv6",""),ipv4,ipv6);
                    receipt.put("vpn_exit_transition",transition);
                    if(!"no_comparable_previous_exit".equals(transition))
                        receipt.put("vpn_exit_observation_interval_ms",elapsed);
                }
            }
            if(!profile.isEmpty()&&ourTunnel&&fullRoute){
                boolean retained=false;
                try{retained=ControlPrivateVpn.recordExitObservation(context,profile,tunnelAfter.optLong("tunnel_generation",-1),
                    before.underlay,country,receipt.getLong("measurement_timestamp_ms"),countryFamily);}catch(Exception unavailable){}
                receipt.put("profile_country_observation_saved",retained);
            }
            String oldCountry4=prefs.getString("exit_normal_ipv4_country",""),oldCountry6=prefs.getString("exit_normal_ipv6_country","");
            String previous=VpnEvidencePolicy.observedCountry(oldCountry4,oldCountry6);
            // Any owner-selected Android VPN can have its externally seen
            // country inspected. It cannot inherit Control's handshake,
            // connection proof, saved-profile receipt or route protection.
            boolean externalVpn=!active;
            if(!externalVpn&&(!ourTunnel||!fullRoute||profile.isEmpty()))
                return receipt.put("exit_comparison","no_comparable_baseline_or_tunnel");
            long exactGeneration=tunnelAfter.optLong("tunnel_generation",-1);
            if(!comparable){
                String result="conflict".equals(countryFamily)?"country_family_conflict":"no_comparable_baseline_or_tunnel";
                if(externalVpn)return receipt.put("exit_comparison",result).put("location_goal",
                    VpnEvidencePolicy.locationGoal("",country,result,""));
                return summarizeExit(context,receipt,after,profile,exactGeneration,now,target,result);
            }
            receipt.put("baseline_country_code",previous).put("direct_evidence_epoch",prefs.getLong("exit_normal_time",-1));
            String oldIpv4=VpnEvidencePolicy.observedPublicAddress(prefs.getString("exit_normal_ipv4",""),false);
            String oldIpv6=VpnEvidencePolicy.observedPublicAddress(prefs.getString("exit_normal_ipv6",""),true);
            String observedAddresses=externalVpn?VpnEvidencePolicy.observedAddressReplacement(oldIpv4,oldIpv6,ipv4,ipv6):
                VpnEvidencePolicy.dualStackAssessment(comparable,fullRoute,ourTunnel,oldIpv4,oldIpv6,ipv4,ipv6);
            receipt.put("dual_stack_egress",observedAddresses);
            if(!ipv4.isEmpty()&&!oldIpv4.isEmpty())receipt.put("ipv4_changed",!ipv4.equals(oldIpv4));
            if(!ipv6.isEmpty()&&!oldIpv6.isEmpty())receipt.put("ipv6_changed",!ipv6.equals(oldIpv6));
            String comparison=VpnEvidencePolicy.dualCountryChange(oldCountry4,oldCountry6,locations.ipv4(),
                locations.ipv6(),oldIpv4,oldIpv6,ipv4,ipv6);
            if(externalVpn)return receipt.put("exit_comparison",comparison).put("location_goal",
                VpnEvidencePolicy.locationGoal("",country,comparison,observedAddresses));
            return summarizeExit(context,receipt,after,profile,exactGeneration,now,target,comparison);
        }finally{MEASURING.set(false);}
    }

    private static final class SpeedSample {
        final double mbps,headerLatencyMs;
        SpeedSample(double mbps,double headerLatencyMs){this.mbps=mbps;this.headerLatencyMs=headerLatencyMs;}
    }
    private static SpeedSample sampleSpeedMbps(Network network,int trial) throws Exception {
        HttpURLConnection conn=null;
        try {
            conn=(HttpURLConnection)network.openConnection(new URL(
                "https://speed.cloudflare.com/__down?bytes="+SPEED_BYTES+
                "&asterion_trial="+trial));
            conn.setConnectTimeout(6000);
            conn.setReadTimeout(15000);
            conn.setInstanceFollowRedirects(false);
            conn.setUseCaches(false);
            conn.setRequestProperty("Cache-Control","no-store");
            conn.setRequestProperty("Accept-Encoding","identity");
            long requested=SystemClock.elapsedRealtimeNanos();
            int code=conn.getResponseCode();
            long start=SystemClock.elapsedRealtimeNanos();
            if(code!=200)throw new IllegalStateException("speed_http_"+code);
            int bytes=0;
            try(InputStream stream=conn.getInputStream()){
                byte[] buffer=new byte[32768];
                int n;
                while((n=stream.read(buffer))!=-1){
                    bytes+=n;
                    if(bytes>SPEED_BYTES)
                        throw new IllegalStateException("speed_payload_too_large");
                }
            }
            long elapsed=SystemClock.elapsedRealtimeNanos()-start;
            if(bytes!=SPEED_BYTES || elapsed<=0||start<=requested)
                throw new IllegalStateException("speed_sample_incomplete");
            return new SpeedSample((bytes*8.0)/(elapsed/1e9)/1_000_000.0,(start-requested)/1_000_000.0);
        }finally{if(conn!=null)conn.disconnect();}
    }

    private static SpeedSample medianSpeed(Network network) throws Exception {
        double[] values=new double[3],latencies=new double[3];
        for(int i=0;i<3;i++){SpeedSample sample=sampleSpeedMbps(network,i);values[i]=sample.mbps;latencies[i]=sample.headerLatencyMs;}
        Arrays.sort(values);Arrays.sort(latencies);
        return new SpeedSample(values[1],latencies[1]);
    }
    private static int bootCount(Context context){
        return android.provider.Settings.Global.getInt(context.getContentResolver(),android.provider.Settings.Global.BOOT_COUNT,-1);
    }
    private static boolean comparableBaseline(Context c,SharedPreferences prefs,String prefix,RouteSnapshot route,long handle,long maxAge){
        return VpnEvidencePolicy.comparable(prefs.getString(prefix+"_transport","unknown"),route.transport,
            SystemClock.elapsedRealtime()-prefs.getLong(prefix+"_elapsed_ms",-1),maxAge)&&
            VpnEvidencePolicy.sameBaseline(handle,prefs.getLong(prefix+"_network",0),bootCount(c),
                prefs.getInt(prefix+"_boot",-1),SystemClock.elapsedRealtime()-prefs.getLong(prefix+"_elapsed_ms",-1),maxAge);
    }
    private static SharedPreferences.Editor bindBaseline(Context c,SharedPreferences.Editor editor,String prefix,long handle){
        return editor.putLong(prefix+"_network",handle).putInt(prefix+"_boot",bootCount(c))
            .putLong(prefix+"_elapsed_ms",SystemClock.elapsedRealtime());
    }
    private static boolean sameTunnel(JSONObject before,JSONObject after,boolean active){
        return !before.optBoolean("transition_in_progress")&&!after.optBoolean("transition_in_progress")&&
            before.optBoolean("active")==active&&after.optBoolean("active")==active&&
            before.optLong("tunnel_generation",-1)>=0&&before.optLong("tunnel_generation")==after.optLong("tunnel_generation");
    }
    private static boolean measuredPeer(JSONObject before,JSONObject after){
        return after.optBoolean("verified_active_tunnel")&&after.optBoolean("peer_reachability_verified")&&
            before.optString("peer_statistics_error_code").isEmpty()&&after.optString("peer_statistics_error_code").isEmpty()&&
            after.optLong("real_bytes_received")>before.optLong("real_bytes_received")&&
            after.optLong("real_bytes_sent")>before.optLong("real_bytes_sent")&&
            (!after.optBoolean("paired_private_host_exception")||after.optBoolean("paired_lan_exception_current"));
    }

    private static final class RouteSnapshot{
        final Network network;final long underlay;final boolean vpn,validated,default4,default6,covered4,covered6,privateDns,dnsRoutesCovered;
        final String transport,privateDnsServer;final int dns;final byte[] pairedException;
        final java.util.List<String> routeIdentity,dnsIdentity;
        final long physicalNetwork;
        private static int physicalTransport(NetworkCapabilities caps){
            return (caps.hasTransport(NetworkCapabilities.TRANSPORT_WIFI)?1:0)|
                (caps.hasTransport(NetworkCapabilities.TRANSPORT_CELLULAR)?2:0)|
                (caps.hasTransport(NetworkCapabilities.TRANSPORT_ETHERNET)?4:0);
        }
        private static String transportName(int transport){
            return switch(transport){case 1->"wifi";case 2->"cellular";case 4->"ethernet";default->"unknown";};
        }
        long physicalHandle(){return physicalNetwork;}
        RouteSnapshot(Context context)throws Exception{
            underlay=ControlPrivateVpn.underlayGeneration();
            ConnectivityManager cm=(ConnectivityManager)context.getSystemService(Context.CONNECTIVITY_SERVICE);
            if(cm==null||(network=cm.getActiveNetwork())==null)throw new IllegalStateException("No active Android network");
            NetworkCapabilities caps=cm.getNetworkCapabilities(network);
            LinkProperties link=cm.getLinkProperties(network);
            if(caps==null||link==null)throw new IllegalStateException("Network route evidence unavailable");
            vpn=caps.hasTransport(NetworkCapabilities.TRANSPORT_VPN);
            validated=caps.hasCapability(NetworkCapabilities.NET_CAPABILITY_VALIDATED);
            int advertised=physicalTransport(caps),resolved=advertised;
            if(!vpn){
                physicalNetwork=network.getNetworkHandle();
            }else{
                Network[] known=cm.getAllNetworks();
                long[] handles=new long[known.length];int[] transports=new int[known.length];
                boolean[] validations=new boolean[known.length];
                int seen=0;
                for(Network candidate:known){
                    NetworkCapabilities underlying=cm.getNetworkCapabilities(candidate);
                    if(underlying==null||underlying.hasTransport(NetworkCapabilities.TRANSPORT_VPN)||
                        !underlying.hasCapability(NetworkCapabilities.NET_CAPABILITY_INTERNET))continue;
                    handles[seen]=candidate.getNetworkHandle();
                    transports[seen]=physicalTransport(underlying);
                    validations[seen]=underlying.hasCapability(NetworkCapabilities.NET_CAPABILITY_VALIDATED);
                    seen++;
                }
                physicalNetwork=VpnEvidencePolicy.uniquePhysicalNetwork(advertised,Arrays.copyOf(handles,seen),
                    Arrays.copyOf(transports,seen),Arrays.copyOf(validations,seen));
                if(advertised==0&&physicalNetwork!=0){
                    for(int i=0;i<seen;i++)if(handles[i]==physicalNetwork){resolved=transports[i];break;}
                }
            }
            transport=transportName(resolved);
            pairedException=vpn?ControlPrivateVpn.pairedLanException():null;
            boolean v4=false,v6=false;
            java.util.List<VpnRouteScope.Prefix> routes=new java.util.ArrayList<>();
            for(RouteInfo route:link.getRoutes()){
                boolean unicast=android.os.Build.VERSION.SDK_INT<33||route.getType()==RouteInfo.RTN_UNICAST;
                android.net.IpPrefix destination=route.getDestination();
                routes.add(new VpnRouteScope.Prefix(destination.getAddress().getAddress(),destination.getPrefixLength(),unicast));
                if(unicast&&route.isDefaultRoute()){
                    if(destination.getAddress() instanceof Inet6Address)v6=true;else v4=true;
                }
            }
            default4=v4;default6=v6;
            covered4=VpnRouteScope.coversExcept(routes,4,pairedException!=null&&pairedException.length==4?pairedException:null);
            covered6=VpnRouteScope.coversExcept(routes,16,pairedException!=null&&pairedException.length==16?pairedException:null);
            dns=link.getDnsServers().size();privateDns=link.isPrivateDnsActive();
            boolean resolversCovered=dns>0;
            for(InetAddress addr:link.getDnsServers())
                resolversCovered&=VpnRouteScope.unicastTo(routes,addr.getAddress());
            dnsRoutesCovered=resolversCovered;
            privateDnsServer=link.getPrivateDnsServerName();
            routeIdentity=new java.util.ArrayList<>();for(RouteInfo r:link.getRoutes())routeIdentity.add(r.toString());
            java.util.Collections.sort(routeIdentity);
            dnsIdentity=new java.util.ArrayList<>();for(InetAddress addr:link.getDnsServers())dnsIdentity.add(addr.getHostAddress());
        }
        boolean fullTunnelRoute(){
            return dnsRoutesCovered&&VpnEvidencePolicy.fullRoute(vpn,validated,covered4,covered6,dns);
        }
        boolean stable(RouteSnapshot other){return VpnEvidencePolicy.sameUnderlay(underlay,other.underlay)&&
            VpnEvidencePolicy.sameUnderlay(underlay,ControlPrivateVpn.underlayGeneration())&&
            network.equals(other.network)&&physicalNetwork==other.physicalNetwork&&vpn==other.vpn&&validated==other.validated&&
            transport.equals(other.transport)&&default4==other.default4&&default6==other.default6&&
            covered4==other.covered4&&covered6==other.covered6&&Arrays.equals(pairedException,other.pairedException)&&
            dns==other.dns&&dnsRoutesCovered==other.dnsRoutesCovered&&privateDns==other.privateDns&&java.util.Objects.equals(privateDnsServer,other.privateDnsServer)&&routeIdentity.equals(other.routeIdentity)&&dnsIdentity.equals(other.dnsIdentity);}
    }

    /** Local structural admission only; not a public leak test. Require
     * the installed Android routes, not just the intended WireGuard config. */
    static boolean installedFullRoute(Context context){
        try{
            RouteSnapshot first=new RouteSnapshot(context),after=new RouteSnapshot(context);
            return first.fullTunnelRoute()&&after.fullTunnelRoute()&&first.stable(after);
        }catch(Exception unavailable){return false;}
    }

    /** Must run off UI thread and only after an explicit owner button press. */
    static JSONObject measure(Context context, boolean baseline) throws Exception {
        if(!MEASURING.compareAndSet(false,true))throw new IllegalStateException("vpn_measurement_already_active");
        try{return measureShort(context,baseline);}finally{MEASURING.set(false);}
    }
    private static JSONObject measureShort(Context context,boolean baseline)throws Exception{
        RouteSnapshot beforeRoute=new RouteSnapshot(context);
        JSONObject vpn=ControlPrivateVpn.status(context);
        boolean active=vpn.optBoolean("active",false);
        long physicalHandle=beforeRoute.physicalHandle();
        if(vpn.optBoolean("transition_in_progress"))throw new IllegalStateException("vpn_transition_in_progress");
        if(baseline&&(active||beforeRoute.vpn))throw new IllegalStateException("Disconnect active VPN before baseline");
        if(!baseline&&(!active||!beforeRoute.vpn))throw new IllegalStateException("No active Asterion WireGuard network route");
        if(!beforeRoute.validated||!VpnEvidencePolicy.knownTransport(beforeRoute.transport))
            throw new IllegalStateException("validated_known_network_required");
        if(!baseline&&!beforeRoute.fullTunnelRoute())
            throw new IllegalStateException("full_vpn_route_not_observed");
        SharedPreferences prefs=context.getSharedPreferences(PREFS,Context.MODE_PRIVATE);
        if(baseline&&!prefs.edit().remove("baseline_timestamp_ms").remove("baseline_elapsed_ms").commit())
            throw new IllegalStateException("old_baseline_invalidation_failed");
        Egress first=readEgress(beforeRoute.network);
        if(!first.any())throw new IllegalStateException("Neither public IPv4 nor IPv6 could be observed");
        String ip=first.ipv4,ipv6=first.ipv6;
        String ipv6State=ipv6.isEmpty()?"unavailable":"observed";
        boolean dnsResolved=false;
        try{dnsResolved=beforeRoute.network.getAllByName("api.ipify.org").length>0;}catch(Exception ignored){}
        SpeedSample sample=medianSpeed(beforeRoute.network);
        double median=sample.mbps;
        Egress end=readEgress(beforeRoute.network);
        RouteSnapshot afterRoute=new RouteSnapshot(context);
        JSONObject afterVpn=ControlPrivateVpn.status(context);
        if(!beforeRoute.stable(afterRoute)||physicalHandle!=afterRoute.physicalHandle()||
            !first.stable(end)||!sameTunnel(vpn,afterVpn,active))
            throw new IllegalStateException("Network, egress or tunnel changed during measurement; repeat the test");
        long now=System.currentTimeMillis();
        boolean peer=measuredPeer(vpn,afterVpn);
        JSONObject result=new JSONObject()
            .put("ok",true)
            .put("test_scope","owner_requested_bound_network_ipv4_ipv6_route_and_short_https_throughput")
            .put("throughput_direction","download").put("upload_measured",false)
            .put("bidirectional_throughput_verified",false)
            .put("public_ipv4",ip).put("public_ipv6",ipv6).put("ipv6_probe",ipv6State)
            .put("physical_transport",beforeRoute.transport)
            .put("android_vpn_route_observed",beforeRoute.vpn)
            .put("android_network_validated",beforeRoute.validated)
            .put("default_ipv4_route_observed",beforeRoute.default4)
            .put("default_ipv6_route_observed",beforeRoute.default6)
            .put("public_ipv4_route_coverage",beforeRoute.covered4)
            .put("public_ipv6_route_coverage",beforeRoute.covered6)
            .put("paired_private_host_exception",beforeRoute.pairedException!=null)
            .put("configured_dns_server_count",beforeRoute.dns)
            .put("configured_dns_routes_covered",beforeRoute.dnsRoutesCovered)
            .put("android_private_dns_active",beforeRoute.privateDns)
            .put("dns_resolution_through_selected_network",dnsResolved)
            .put("external_dns_leak_test_verified",false)
            .put("ipv6_leak_free_verified",false)
            .put("median_sample_mbps",Math.round(median*100.0)/100.0)
            .put("median_https_response_headers_ms",Math.round(sample.headerLatencyMs*100.0)/100.0)
            .put("latency_scope","HTTPS request to response headers, not ICMP RTT")
            .put("physical_network_identity_observed",physicalHandle!=0)
            .put("tunnel_traffic_observed_during_measurement",peer)
            .put("vpn_backend_active",active)
            .put("peer_reachability_verified",peer)
            .put("sustained_25_percent_loss_verified",false)
            .put("provider_country_verified",false)
            .put("peer_trust_verified",false)
            .put("measurement_timestamp_ms",now);
        if(baseline){
            boolean saved=physicalHandle!=0&&bootCount(context)>=0;
            if(saved&&!bindBaseline(context,prefs.edit().putString("untunnelled_ipv4",ip).putString("untunnelled_ipv6",ipv6)
                    .putString("baseline_transport",beforeRoute.transport)
                    .putLong("baseline_timestamp_ms",now)
                    .putString("baseline_mbps",Double.toString(median))
                    .putString("baseline_https_ms",Double.toString(sample.headerLatencyMs)),"baseline",physicalHandle).commit())
                throw new IllegalStateException("baseline_persistence_failed");
            return result.put("phase","untunnelled_baseline").put("baseline_saved",saved)
                .put("ip_replacement_verified",false);
        }
        String oldIp=prefs.getString("untunnelled_ipv4","");
        String oldIpv6=prefs.getString("untunnelled_ipv6","");
        boolean valid=(!oldIp.isEmpty()||!oldIpv6.isEmpty())&&
            comparableBaseline(context,prefs,"baseline",beforeRoute,physicalHandle,BASELINE_MAX_AGE_MS);
        boolean route=beforeRoute.fullTunnelRoute();
        boolean different=VpnEvidencePolicy.exitReplaced(valid,route,peer,oldIp,ip);
        boolean different6=VpnEvidencePolicy.exitReplaced(valid,route,peer,oldIpv6,ipv6);
        String dualStack=VpnEvidencePolicy.dualStackAssessment(valid,route,peer,oldIp,oldIpv6,ip,ipv6);
        result.put("dual_stack_egress",dualStack).put("phase","tunnel_check").put("baseline_available",valid)
            .put("ip_replacement_verified",different)
            .put("ip_unchanged_against_baseline",valid&&!oldIp.isEmpty()&&oldIp.equals(ip))
            .put("ipv6_replacement_verified",different6)
            .put("ipv6_assessment",VpnEvidencePolicy.ipv6Assessment(valid,route,peer,oldIpv6,ipv6));
        if(valid){
            if(!oldIp.isEmpty())result.put("previous_public_ipv4",oldIp);
            if(!oldIpv6.isEmpty())result.put("previous_public_ipv6",oldIpv6);
            double previous=Double.parseDouble(prefs.getString("baseline_mbps","0"));
            double ratio=VpnEvidencePolicy.ratio(previous,median);
            result.put("short_sample_speed_ratio",Math.round(ratio*100.0)/100.0)
                .put("short_sample_within_25_percent_loss","both_public_addresses_changed".equals(dualStack)&&previous>0&&ratio>=0.75);
            double previousLatency=Double.parseDouble(prefs.getString("baseline_https_ms","0"));
            if(Double.isFinite(previousLatency)&&previousLatency>0)result.put("baseline_https_response_headers_ms",previousLatency);
        }
        return result;
    }

    // Owner-selected longer throughput measurement. A bounded data cap is
    // deliberately not evidence of a complete duration on a very fast network.
    private static final long SUSTAINED_NS=30_000_000_000L;
    private static final long SUSTAINED_CAP=512L*1024*1024;
    private static final int SUSTAINED_CHUNK=8*1024*1024;
    private static final long SUSTAINED_BASELINE_AGE=15L*60*1000;
    private static final java.util.concurrent.atomic.AtomicBoolean MEASURING=
        new java.util.concurrent.atomic.AtomicBoolean(false);

    /** Deliberate upload of generated measurement bytes only. The observer
     * proves exact ingress; ipify independently names the bound exit. */
    static JSONObject measureUpload(Context context,boolean baseline,boolean sustained)throws Exception{
        if(!MEASURING.compareAndSet(false,true))throw new IllegalStateException("vpn_measurement_already_active");
        try{return measureUploadLocked(context,baseline,sustained);}finally{MEASURING.set(false);}
    }
    private static JSONObject measureUploadLocked(Context context,boolean baseline,boolean sustained)throws Exception{
        VpnUploadObservation.Config observer=ControlPrivateVpn.uploadObserver(context);
        RouteSnapshot before=new RouteSnapshot(context);
        long handle=before.physicalHandle();
        JSONObject tunnel=ControlPrivateVpn.status(context);
        boolean active=tunnel.optBoolean("active");
        if(tunnel.optBoolean("transition_in_progress")||!before.validated||
            !VpnEvidencePolicy.knownTransport(before.transport)||
            (baseline?(active||before.vpn):(!active||!before.fullTunnelRoute())))
            throw new IllegalStateException("Incorrect network or tunnel phase for upload measurement");
        SharedPreferences prefs=context.getSharedPreferences(PREFS,Context.MODE_PRIVATE);
        String prefix=sustained?"upload_sustained":"upload";
        if(baseline&&!prefs.edit().remove(prefix+"_elapsed_ms").commit())
            throw new IllegalStateException("Previous upload baseline could not be retired");
        Egress first=readEgress(before.network);
        if(!first.any())throw new IllegalStateException("Public egress unavailable");
        java.util.function.BooleanSupplier authority=()->{
            try{
                RouteSnapshot route=new RouteSnapshot(context);
                return before.stable(route)&&handle==route.physicalHandle()&&
                    sameTunnel(tunnel,ControlPrivateVpn.status(context),active)&&
                    ControlPrivateVpn.uploadObserverCurrent(context,observer.revision);
            }catch(Exception unavailable){return false;}
        };
        VpnUploadObservation.Sample sample=sustained?VpnUploadObservation.sustained(before.network,observer,authority):
            VpnUploadObservation.median(before.network,observer,authority);
        boolean ipv6=sample.peer.contains(":");
        String independent=ipv6?first.ipv6:first.ipv4;
        if(!sample.peer.equals(independent))
            throw new IllegalStateException("Observer and independent public egress disagree");
        Egress finalEgress=readEgress(before.network);
        RouteSnapshot after=new RouteSnapshot(context);
        JSONObject tunnelAfter=ControlPrivateVpn.status(context);
        if(!before.stable(after)||handle!=after.physicalHandle()||!first.stable(finalEgress)||
            !sameTunnel(tunnel,tunnelAfter,active)||!ControlPrivateVpn.uploadObserverCurrent(context,observer.revision))
            throw new IllegalStateException("Observer, route, or egress changed during the upload");
        String family=ipv6?"IPv6":"IPv4";
        byte[] fingerprint=java.security.MessageDigest.getInstance("SHA-256").digest(
            (observer.revision+"\n"+sample.peer).getBytes(StandardCharsets.UTF_8));
        String peer=android.util.Base64.encodeToString(fingerprint,android.util.Base64.NO_WRAP);
        JSONObject result=new JSONObject().put("ok",true)
            .put("measurement",sustained?"sustained_acknowledged_upload":"short_acknowledged_upload")
            .put("acknowledged_bytes",sample.acknowledgedBytes).put("samples",sample.acceptedSamples)
            .put("complete_window",sample.complete).put("sample_seconds",sample.elapsedNs/1e9)
            .put("sample_mbps",sample.mbps).put("observed_family",family)
            .put("public_ipv4",first.ipv4).put("public_ipv6",first.ipv6)
            .put("physical_transport",before.transport).put("observer_peer_agreement",true)
            .put("external_dns_leak_test_verified",false).put("sustained_bidirectional_target_verified",false);
        if(baseline){
            boolean saved=sample.complete&&handle!=0&&bootCount(context)>=0;
            if(saved&&!bindBaseline(context,prefs.edit()
                .putString(prefix+"_transport",before.transport).putString(prefix+"_family",family)
                .putString(prefix+"_receiver_revision",observer.revision).putString(prefix+"_peer",peer)
                .putString(prefix+"_mbps",Double.toString(sample.mbps)),prefix,handle).commit())
                throw new IllegalStateException("Upload baseline could not be saved");
            return result.put("baseline_saved",saved);
        }
        boolean comparable=comparableBaseline(context,prefs,prefix,before,handle,SUSTAINED_BASELINE_AGE)&&
            family.equals(prefs.getString(prefix+"_family",""))&&
            observer.revision.equals(prefs.getString(prefix+"_receiver_revision",""));
        String previousPeer=prefs.getString(prefix+"_peer","");
        boolean replaced=comparable&&!previousPeer.isEmpty()&&!peer.equals(previousPeer)&&measuredPeer(tunnel,tunnelAfter);
        double previous=Double.parseDouble(prefs.getString(prefix+"_mbps","0"));
        double ratio=VpnEvidencePolicy.ratio(previous,sample.mbps);
        return result.put("baseline_available",comparable).put("address_replaced_for_measured_family",replaced)
            .put("upload_ratio",comparable?ratio:JSONObject.NULL)
            .put("upload_meets_75_percent",sample.complete&&replaced&&ratio>=0.75);
    }

    /** Bound Android DNS with a fresh authoritative challenge. Resolver
     * equality is not a leak: a correctly tunneled path may use the same
     * public recursive service as the direct connection. */
    static JSONObject observeDns(Context context,boolean baseline)throws Exception{
        if(!MEASURING.compareAndSet(false,true))throw new IllegalStateException("vpn_measurement_already_active");
        try{
            VpnUploadObservation.Config observer=ControlPrivateVpn.uploadObserver(context);
            RouteSnapshot before=new RouteSnapshot(context);
            long handle=before.physicalHandle();
            JSONObject tunnel=ControlPrivateVpn.status(context);
            boolean active=tunnel.optBoolean("active");
            if(tunnel.optBoolean("transition_in_progress")||!before.validated||
                !VpnEvidencePolicy.knownTransport(before.transport)||
                (baseline?(active||before.vpn):(!active||!before.fullTunnelRoute())))
                throw new IllegalStateException("Incorrect network or tunnel phase for DNS observation");
            SharedPreferences prefs=context.getSharedPreferences(PREFS,Context.MODE_PRIVATE);
            if(baseline&&!prefs.edit().remove("dns_elapsed_ms").commit())
                throw new IllegalStateException("Previous DNS baseline could not be retired");
            Egress first=readEgress(before.network);
            if(!first.any())throw new IllegalStateException("Independent public egress unavailable");
            VpnDnsObservation.Sample trace=VpnDnsObservation.observe(before.network,observer,()->{
                try{
                    RouteSnapshot route=new RouteSnapshot(context);
                    return before.stable(route)&&handle==route.physicalHandle()&&
                        sameTunnel(tunnel,ControlPrivateVpn.status(context),active)&&
                        ControlPrivateVpn.uploadObserverCurrent(context,observer.revision);
                }catch(Exception unavailable){return false;}
            });
            if(!trace.peer.equals(trace.peer.contains(":")?first.ipv6:first.ipv4))
                throw new IllegalStateException("DNS observer did not agree with public egress");
            Egress afterEgress=readEgress(before.network);
            RouteSnapshot after=new RouteSnapshot(context);
            JSONObject tunnelAfter=ControlPrivateVpn.status(context);
            if(!before.stable(after)||handle!=after.physicalHandle()||!first.stable(afterEgress)||
                !sameTunnel(tunnel,tunnelAfter,active)||!ControlPrivateVpn.uploadObserverCurrent(context,observer.revision))
                throw new IllegalStateException("Observer, route, or egress changed during the DNS check");
            java.util.Set<String> marks=new java.util.HashSet<>();
            for(String resolver:trace.resolvers){
                byte[] hash=java.security.MessageDigest.getInstance("SHA-256").digest(
                    (observer.revision+"\n"+resolver).getBytes(StandardCharsets.UTF_8));
                marks.add(android.util.Base64.encodeToString(hash,android.util.Base64.NO_WRAP));
            }
            boolean peer=measuredPeer(tunnel,tunnelAfter);
            String family=trace.peer.contains(":")?"IPv6":"IPv4";
            byte[] egressHash=java.security.MessageDigest.getInstance("SHA-256").digest(
                (observer.revision+"\n"+trace.peer).getBytes(StandardCharsets.UTF_8));
            String egressMark=android.util.Base64.encodeToString(egressHash,android.util.Base64.NO_WRAP);
            JSONObject result=new JSONObject().put("ok",true).put("scope","active_android_network_authoritative_probe")
                .put("observed_resolvers",new org.json.JSONArray(trace.resolvers))
                .put("a_query_observed",trace.ipv4QueryObserved).put("aaaa_query_observed",trace.ipv6QueryObserved)
                .put("control_tunnel_peer_traffic_observed",peer).put("external_resolver_observation",true)
                .put("whole_device_leak_free_verified",false);
            if(!baseline&&peer&&!observer.expectedResolvers.isEmpty()){
                java.util.List<String> outside=new java.util.ArrayList<>(trace.resolvers);
                outside.removeAll(observer.expectedResolvers);
                result.put("expected_resolver_list_checked",true)
                    .put("unexpected_resolvers",new org.json.JSONArray(outside));
            }else result.put("expected_resolver_list_checked",false);
            if(baseline){
                boolean saved=handle!=0&&bootCount(context)>=0;
                if(saved&&!bindBaseline(context,prefs.edit()
                    .putString("dns_transport",before.transport).putString("dns_observer_revision",observer.revision)
                    .putString("dns_egress_family",family).putString("dns_egress_mark",egressMark)
                    .putStringSet("dns_resolver_marks",marks),"dns",handle).commit())
                    throw new IllegalStateException("DNS baseline could not be saved");
                return result.put("baseline_saved",saved);
            }
            boolean comparable=peer&&comparableBaseline(context,prefs,"dns",before,handle,SUSTAINED_BASELINE_AGE)&&
                observer.revision.equals(prefs.getString("dns_observer_revision",""))&&
                family.equals(prefs.getString("dns_egress_family",""))&&
                !prefs.getString("dns_egress_mark","").isEmpty()&&!egressMark.equals(prefs.getString("dns_egress_mark",""));
            java.util.Set<String> previous=prefs.getStringSet("dns_resolver_marks",java.util.Collections.emptySet());
            if(!comparable||previous.isEmpty())return result.put("resolver_comparison","inconclusive");
            if(previous.equals(marks))return result.put("resolver_comparison","same_observed_resolver_set");
            return result.put("resolver_comparison",java.util.Collections.disjoint(previous,marks)?
                "different_observed_resolver_set":"partially_shared_resolvers");
        }finally{MEASURING.set(false);}
    }

    static JSONObject measureSustained(Context context,boolean baseline)throws Exception{
        if(!MEASURING.compareAndSet(false,true))throw new IllegalStateException("vpn_measurement_already_active");
        try{return measureSustainedLocked(context,baseline);}finally{MEASURING.set(false);}
    }
    private static JSONObject measureSustainedLocked(Context context,boolean baseline)throws Exception{
        RouteSnapshot initial=new RouteSnapshot(context);
        JSONObject vpn=ControlPrivateVpn.status(context);
        boolean active=vpn.optBoolean("active",false);
        long physicalHandle=initial.physicalHandle();
        if(vpn.optBoolean("transition_in_progress"))throw new IllegalStateException("vpn_transition_in_progress");
        if(!initial.validated||!VpnEvidencePolicy.knownTransport(initial.transport))
            throw new IllegalStateException("validated_known_network_required");
        if(baseline?(active||initial.vpn):(!active||!initial.vpn))
            throw new IllegalStateException("incorrect_vpn_measurement_phase");
        if(!baseline&&!initial.fullTunnelRoute())
            throw new IllegalStateException("full_vpn_route_not_observed");
        SharedPreferences prefs=context.getSharedPreferences(PREFS,Context.MODE_PRIVATE);
        if(baseline&&!prefs.edit().remove("long_timestamp_ms").remove("long_elapsed_ms").commit())
            throw new IllegalStateException("old_baseline_invalidation_failed");
        Egress first=readEgress(initial.network);
        if(!first.any())throw new IllegalStateException("Neither public IPv4 nor IPv6 could be observed");
        byte[] buffer=new byte[32768];
        long began=SystemClock.elapsedRealtimeNanos(),bytes=0;
        int attempts=0,finished=0;
        while(SystemClock.elapsedRealtimeNanos()-began<SUSTAINED_NS&&bytes<SUSTAINED_CAP){
            RouteSnapshot current=new RouteSnapshot(context);
            if(!initial.stable(current)||physicalHandle!=current.physicalHandle()||
                !sameTunnel(vpn,ControlPrivateVpn.status(context),active))throw new IllegalStateException("network_or_tunnel_changed");
            int wanted=(int)Math.min(SUSTAINED_CHUNK,SUSTAINED_CAP-bytes);
            HttpURLConnection conn=(HttpURLConnection)initial.network.openConnection(new URL(
                "https://speed.cloudflare.com/__down?bytes="+wanted+"&asterion_trial="+
                Long.toUnsignedString(began)+"-"+attempts++));
            int received=0;
            try{
                conn.setConnectTimeout(5000);conn.setReadTimeout(5000);
                conn.setInstanceFollowRedirects(false);conn.setUseCaches(false);
                conn.setRequestProperty("Cache-Control","no-store");
                conn.setRequestProperty("Accept-Encoding","identity");
                if(conn.getResponseCode()!=200)throw new IllegalStateException("throughput_http_"+conn.getResponseCode());
                try(InputStream input=conn.getInputStream()){
                    while(received<wanted&&SystemClock.elapsedRealtimeNanos()-began<SUSTAINED_NS){
                        int n=input.read(buffer,0,Math.min(buffer.length,wanted-received));
                        if(!VpnEvidencePolicy.sampleFitsWindow(SystemClock.elapsedRealtimeNanos()-began,SUSTAINED_NS))break;
                        if(n<0)break;
                        if(n==0)throw new IllegalStateException("empty_throughput_read");
                        received+=n;bytes+=n;
                    }
                }
                if(received==wanted)finished++;
                else if(SystemClock.elapsedRealtimeNanos()-began<SUSTAINED_NS)
                    throw new IllegalStateException("throughput_payload_incomplete");
            }finally{conn.disconnect();}
        }
        long elapsed=SystemClock.elapsedRealtimeNanos()-began;
        Egress end=readEgress(initial.network);
        RouteSnapshot finalRoute=new RouteSnapshot(context);
        JSONObject after=ControlPrivateVpn.status(context);
        boolean stable=initial.stable(finalRoute)&&first.stable(end)&&physicalHandle==finalRoute.physicalHandle()&&
            sameTunnel(vpn,after,active);
        boolean peer=measuredPeer(vpn,after);
        boolean complete=VpnEvidencePolicy.completeWindow(bytes,elapsed,SUSTAINED_NS,SUSTAINED_CAP,finished,stable);
        double mbps=elapsed>0?bytes*8.0/(elapsed/1e9)/1e6:0;
        long now=System.currentTimeMillis();
        JSONObject result=new JSONObject().put("ok",true)
            .put("test_scope","owner_requested_30_second_bound_https_throughput")
            .put("throughput_direction","download").put("upload_measured",false)
            .put("bidirectional_throughput_verified",false)
            .put("phase",baseline?"untunnelled_sustained_baseline":"tunnel_sustained_check")
            .put("sample_bytes",bytes).put("sample_seconds",elapsed/1e9)
            .put("complete_window",complete).put("completed_payloads",finished)
            .put("public_ipv4",first.ipv4).put("public_ipv6",first.ipv6)
            .put("route_and_egress_stable",stable).put("route_and_ipv4_stable",stable&&!first.ipv4.isEmpty())
            .put("measurement_timestamp_ms",now)
            .put("physical_transport",initial.transport)
            .put("peer_reachability_verified",peer).put("sample_mbps",mbps)
            .put("configured_dns_routes_covered",initial.dnsRoutesCovered)
            .put("external_dns_leak_test_verified",false)
            .put("ipv6_leak_free_verified",false)
            .put("provider_country_verified",false)
            .put("sustained_25_percent_loss_verified",false);
        if(baseline){
            boolean saved=complete&&physicalHandle!=0&&bootCount(context)>=0;
            if(saved&&!bindBaseline(context,prefs.edit().putString("long_transport",initial.transport)
                .putString("long_ipv4",first.ipv4).putString("long_ipv6",first.ipv6).putString("long_mbps",Double.toString(mbps))
                .putLong("long_timestamp_ms",now),"long",physicalHandle).commit())throw new IllegalStateException("baseline_persistence_failed");
            return result.put("baseline_saved",saved);
        }
        String previous4=prefs.getString("long_ipv4",""),previous6=prefs.getString("long_ipv6","");
        double old=Double.parseDouble(prefs.getString("long_mbps","0"));
        boolean comparable=comparableBaseline(context,prefs,"long",initial,physicalHandle,SUSTAINED_BASELINE_AGE)&&
            (!previous4.isEmpty()||!previous6.isEmpty())&&Double.isFinite(old)&&old>0;
        boolean route=stable&&initial.fullTunnelRoute();
        boolean replaced=VpnEvidencePolicy.exitReplaced(comparable,route,peer,previous4,first.ipv4);
        boolean replaced6=VpnEvidencePolicy.exitReplaced(comparable,route,peer,previous6,first.ipv6);
        double ratio=VpnEvidencePolicy.ratio(old,mbps);
        String dualStack=VpnEvidencePolicy.dualStackAssessment(comparable,route,peer,
            previous4,previous6,first.ipv4,first.ipv6);
        return result.put("baseline_available",comparable).put("ip_replacement_verified",replaced)
            .put("dual_stack_egress",dualStack)
            .put("ipv6_replacement_verified",replaced6)
            .put("speed_ratio",comparable?ratio:JSONObject.NULL)
            .put("matched_30_second_sample_threshold_met",complete&&comparable&&"both_public_addresses_changed".equals(dualStack)&&ratio>=0.75);
    }

    /** Pair both directions within one admitted network/egress epoch. A
     * standalone upload or download baseline can never replace half a pair. */
    static JSONObject measureBidirectional(Context context,boolean baseline)throws Exception{
        if(!MEASURING.compareAndSet(false,true))throw new IllegalStateException("vpn_measurement_already_active");
        try{
            VpnUploadObservation.Config observer=ControlPrivateVpn.uploadObserver(context);
            SharedPreferences prefs=context.getSharedPreferences(PREFS,Context.MODE_PRIVATE);
            RouteSnapshot before=new RouteSnapshot(context);
            long handle=before.physicalHandle();
            JSONObject tunnel=ControlPrivateVpn.status(context);
            boolean active=tunnel.optBoolean("active");
            if(handle==0||bootCount(context)<0)
                throw new IllegalStateException("Physical network identity is not unambiguous");
            if(baseline){
                if(!prefs.edit().remove("pair_download_epoch").remove("pair_upload_epoch").commit())
                    throw new IllegalStateException("Previous combined baseline could not be retired");
            }else if(!matchedPair(context,prefs,before,handle,observer.revision)){
                throw new IllegalStateException("Record a combined direct baseline on this connection first");
            }
            JSONObject down=measureSustainedLocked(context,baseline);
            RouteSnapshot between=new RouteSnapshot(context);
            if(!before.stable(between)||handle!=between.physicalHandle()||
                !sameTunnel(tunnel,ControlPrivateVpn.status(context),active)||
                !ControlPrivateVpn.uploadObserverCurrent(context,observer.revision))
                throw new IllegalStateException("Network or receiver changed between download and upload");
            JSONObject up=measureUploadLocked(context,baseline,true);
            RouteSnapshot after=new RouteSnapshot(context);
            if(!before.stable(after)||handle!=after.physicalHandle()||!down.optBoolean("route_and_egress_stable")||
                !sameTunnel(tunnel,ControlPrivateVpn.status(context),active)||
                !ControlPrivateVpn.uploadObserverCurrent(context,observer.revision)||
                !down.optString("public_ipv4").equals(up.optString("public_ipv4"))||
                !down.optString("public_ipv6").equals(up.optString("public_ipv6")))
                throw new IllegalStateException("The two directions used different network or egress evidence");
            JSONObject result=new JSONObject().put("ok",true).put("download",down).put("upload",up)
                .put("scope","matched_sequential_30_second_download_and_upload")
                .put("sustained_bidirectional_target_verified",false).put("whole_device_leak_free_verified",false);
            if(baseline){
                boolean ready=down.optBoolean("baseline_saved")&&up.optBoolean("baseline_saved");
                if(ready&&!prefs.edit().putLong("pair_download_epoch",prefs.getLong("long_elapsed_ms",-1))
                    .putLong("pair_upload_epoch",prefs.getLong("upload_sustained_elapsed_ms",-1)).commit())
                    throw new IllegalStateException("Combined baseline could not be saved");
                return result.put("baseline_saved",ready);
            }
            boolean qualified=matchedPair(context,prefs,after,handle,observer.revision)&&
                down.optBoolean("matched_30_second_sample_threshold_met")&&up.optBoolean("upload_meets_75_percent");
            return result.put("sustained_bidirectional_target_verified",qualified);
        }finally{MEASURING.set(false);}
    }
    private static boolean matchedPair(Context context,SharedPreferences prefs,RouteSnapshot route,long handle,String observer){
        long downEpoch=prefs.getLong("pair_download_epoch",-1),upEpoch=prefs.getLong("pair_upload_epoch",-1);
        return downEpoch>=0&&upEpoch>=downEpoch&&downEpoch==prefs.getLong("long_elapsed_ms",-1)&&
            upEpoch==prefs.getLong("upload_sustained_elapsed_ms",-1)&&
            observer.equals(prefs.getString("upload_sustained_receiver_revision",""))&&
            comparableBaseline(context,prefs,"long",route,handle,SUSTAINED_BASELINE_AGE)&&
            comparableBaseline(context,prefs,"upload_sustained",route,handle,SUSTAINED_BASELINE_AGE);
    }
}
