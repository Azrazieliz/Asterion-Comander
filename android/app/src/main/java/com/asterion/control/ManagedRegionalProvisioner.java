package com.asterion.control;

import android.content.Context;
import android.net.InetAddresses;
import android.util.Base64;
import org.json.JSONArray;
import org.json.JSONObject;

import java.io.IOException;
import java.net.Inet6Address;
import java.net.InetAddress;
import java.util.ArrayList;
import java.util.HashSet;
import java.util.Set;

/** WireGuard lease over the existing authenticated paired-Windows channel.
 * The phone's WireGuard private key never leaves its encrypted local store. */
final class ManagedRegionalProvisioner {
    static final String ROUTE="/api/v1/vpn/default-regional";
    private static final long MIN_LEASE_MS=120_000L,MAX_LEASE_MS=24L*60*60*1000;
    private static final Set<String> FIELDS=Set.of("attempt_id","public_key","country",
        "peer_public_key","endpoint","client_ipv4","client_ipv6","dns","expires_at_ms");
    record Pending(String id,String publicKey,String privateKey,String priorProfile,String pairing){
        @Override public String toString(){return "Pending regional lease "+id;}
    }
    record Lease(String country,String configuration,long expiry){
        @Override public String toString(){return "Regional lease "+country;}
    }
    static class Rejected extends IOException{
        Rejected(String error){super(error);}
    }
    private static final class LeaseTooSoon extends Rejected {
        final long seconds;
        LeaseTooSoon(long remainingMillis){
            super("The lease has too little time left to connect.");
            seconds=(remainingMillis+999L)/1000L;
        }
    }
    static final class EnrollmentEnded extends IOException {
        EnrollmentEnded(){super("The previous VPN request has ended. Try again to start a new one.");}
    }
    private ManagedRegionalProvisioner(){}

    static boolean available(){
        WindowsReverseRpc.Session session=WindowsReverseRpc.currentSession();
        return session!=null&&session.current();
    }

    static String configuredCountry(Context c,String expectedPairing)throws Exception{
        String token=ControlPrivateVpn.regionalEnrollmentBearer(c,expectedPairing);
        JSONObject result=WindowsReverseRpc.requestWindows(c,"GET",ROUTE,token,null);
        ControlPrivateVpn.regionalEnrollmentBearer(c,expectedPairing);
        int status=result.optInt("status",-1);
        JSONObject body=result.getJSONObject("body");
        if(status==503&&body.length()==1&&"not_configured".equals(body.opt("state")))
            throw new Rejected("Your computer is online, but it has no VPN location available. Your connection is unchanged.");
        String country=body.optString("country","");
        if(status!=200||body.length()!=2||!"configured".equals(body.opt("state"))||
            !VpnEvidencePolicy.validExitCountry(country))
            throw new Rejected("Your computer could not confirm a VPN location. Try again later.");
        return country;
    }

    static Lease request(Context c,Pending pending,String directCountry)throws Exception{
        String token=ControlPrivateVpn.regionalEnrollmentBearer(c,pending.pairing());
        JSONObject result=WindowsReverseRpc.requestWindows(c,"POST",ROUTE,token,
            new JSONObject().put("attempt_id",pending.id()).put("public_key",pending.publicKey()));
        // A lease or retirement receipt cannot outlast the owner’s approval.
        ControlPrivateVpn.regionalEnrollmentBearer(c,pending.pairing());
        int status=result.optInt("status",-1);
        if(status==410){
            JSONObject ended=result.getJSONObject("body");
            if(ended.length()==3&&pending.id().equals(ended.opt("attempt_id"))&&
                pending.publicKey().equals(ended.opt("public_key"))&&
                "enrollment_ended".equals(ended.opt("state")))throw new EnrollmentEnded();
        }
        if(status!=200)throw new Rejected(status==503?
            "No VPN location is available right now.":
            "Your computer could not confirm a VPN connection.");
        try{
            return parseLease(result.getJSONObject("body"),pending,directCountry,System.currentTimeMillis());
        }catch(LeaseTooSoon shortLease){
            // A valid but short lease is not a terminal receipt. Preserve
            // the original attempt until the broker confirms its retirement.
            throw new Rejected("No VPN was started. Wait about "+shortLease.seconds+
                (shortLease.seconds==1?" second":" seconds")+", then try again.");
        }catch(Rejected invalid){
            // Preserve the validation cause internally, never display field names
            // or protocol diagnostics on the owner's Connect screen.
            Rejected unavailable=new Rejected("Could not verify this VPN location. Your connection is unchanged. Try again.");
            unavailable.initCause(invalid);
            throw unavailable;
        }
    }

    static Lease parseLease(JSONObject body,Pending pending,String directCountry,long now)throws Exception{
        Set<String> fields=new HashSet<>();
        body.keys().forEachRemaining(fields::add);
        if(!FIELDS.equals(fields)||!pending.id().equals(body.get("attempt_id"))||
            !pending.publicKey().equals(body.get("public_key")))
            throw new Rejected("The lease did not match this phone’s request.");
        String country=body.getString("country");
        if(!VpnEvidencePolicy.validExitCountry(country)||!VpnEvidencePolicy.validExitCountry(directCountry)||
           country.equals(directCountry))throw new Rejected("The regional service did not offer a different country.");
        Object expiryValue=body.get("expires_at_ms");
        if(!(expiryValue instanceof Long)&&!(expiryValue instanceof Integer))
            throw new Rejected("The lease expiry was invalid.");
        long expiry=((Number)expiryValue).longValue();
        if(expiry<=now||expiry-now>MAX_LEASE_MS)
            throw new Rejected("The lease is expired or has an invalid lifetime.");

        String peer=body.getString("peer_public_key");
        if(!validKey(peer)||peer.equals(pending.publicKey()))
            throw new Rejected("The regional relay key was invalid.");
        String endpoint=validateEndpoint(body.getString("endpoint"));
        String ipv4=validateClient(body.getString("client_ipv4"),false);
        String ipv6=validateClient(body.getString("client_ipv6"),true);
        JSONArray dns=body.getJSONArray("dns");
        if(dns.length()<1||dns.length()>4)throw new Rejected("The regional DNS configuration was invalid.");
        ArrayList<String> resolvers=new ArrayList<>();
        for(int i=0;i<dns.length();i++){
            String literal=dns.getString(i);
            InetAddress address=literal(literal);
            byte[] raw=address.getAddress();
            if(address.isAnyLocalAddress()||address.isLoopbackAddress()||
                address.isLinkLocalAddress()||address.isMulticastAddress()||
                (!VpnRouteScope.privateSubnet(raw,raw.length*8)&&
                 VpnEvidencePolicy.observedPublicAddress(literal,raw.length==16).isEmpty()))
                throw new Rejected("The regional DNS configuration was invalid.");
            resolvers.add(address.getHostAddress());
        }
        // Only a fully validated receipt can establish when a retry is useful.
        if(expiry-now<MIN_LEASE_MS)throw new LeaseTooSoon(expiry-now);
        // Never install server-supplied routes, apps, commands or raw config.
        String config="[Interface]\nPrivateKey = "+pending.privateKey()+"\nAddress = "+ipv4+", "+ipv6+
            "\nDNS = "+String.join(", ",resolvers)+"\n\n[Peer]\nPublicKey = "+peer+"\nEndpoint = "+endpoint+
            "\nAllowedIPs = 0.0.0.0/0, ::/0\nPersistentKeepalive = 25\n";
        return new Lease(country,config,expiry);
    }
    private static boolean validKey(String key){
        if(!key.matches("[A-Za-z0-9+/]{43}="))return false;
        byte[] raw=Base64.decode(key,Base64.DEFAULT);
        boolean nonzero=false;
        for(byte b:raw)nonzero|=b!=0;
        return raw.length==32&&nonzero&&key.equals(Base64.encodeToString(raw,Base64.NO_WRAP));
    }
    private static InetAddress literal(String value)throws Rejected{
        if(value.length()>45||!value.matches("[0-9a-fA-F:.]+"))throw new Rejected("Invalid regional network address.");
        try{return InetAddresses.parseNumericAddress(value);}
        catch(IllegalArgumentException invalid){throw new Rejected("Invalid regional network address.");}
    }
    private static String validateClient(String value,boolean ipv6)throws Rejected{
        String suffix=ipv6?"/128":"/32";
        if(!value.endsWith(suffix))throw new Rejected("The regional address extent was invalid.");
        InetAddress address=literal(value.substring(0,value.length()-suffix.length()));
        byte[] raw=address.getAddress();
        if((address instanceof Inet6Address)!=ipv6||!VpnRouteScope.privateSubnet(raw,raw.length*8))
            throw new Rejected("The regional interface address was invalid.");
        return address.getHostAddress()+suffix;
    }
    private static String validateEndpoint(String endpoint)throws Rejected{
        if(endpoint.length()>60||!endpoint.matches("(?:[0-9.]+|\\[[0-9a-fA-F:]+\\]):[0-9]{1,5}"))
            throw new Rejected("The regional endpoint was invalid.");
        int cut=endpoint.lastIndexOf(':');
        String host=endpoint.substring(0,cut);
        boolean ipv6=host.startsWith("[");
        if(ipv6)host=host.substring(1,host.length()-1);
        int port=Integer.parseInt(endpoint.substring(cut+1));
        if(port<1||port>65535||VpnEvidencePolicy.observedPublicAddress(host,ipv6).isEmpty())
            throw new Rejected("The regional endpoint was invalid.");
        return endpoint;
    }
}
