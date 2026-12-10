package com.asterion.control;

import android.net.Network;
import android.net.DnsResolver;
import android.os.CancellationSignal;
import java.net.HttpURLConnection;
import java.net.InetAddress;
import java.net.Proxy;
import java.nio.charset.StandardCharsets;
import java.util.ArrayList;
import java.util.List;
import java.util.Locale;
import java.util.TreeSet;
import java.util.concurrent.CountDownLatch;
import java.util.concurrent.TimeUnit;
import java.util.function.BooleanSupplier;
import org.json.JSONArray;
import org.json.JSONObject;

/** An external observation of actual Android resolver egress, not an
 * assertion about unrelated apps, split DNS, or encrypted DNS settings. */
final class VpnDnsObservation {
    private static final String PATH="/vpn-dns/v1";
    private static final String CONTRACT="asterion_vpn_dns_v1";
    private VpnDnsObservation(){}

    static String zone(String raw){
        String name=raw.strip().toLowerCase(Locale.ROOT);
        if(name.endsWith("."))name=name.substring(0,name.length()-1);
        if(name.isEmpty())return "";
        if(name.length()>160||!name.contains("."))throw new IllegalArgumentException("Invalid delegated DNS zone");
        for(String label:name.split("\\.",-1))
            if(!label.matches("[a-z0-9](?:[a-z0-9-]{0,61}[a-z0-9])?"))
                throw new IllegalArgumentException("Invalid delegated DNS zone");
        return name;
    }
    static java.util.Set<String> expectedResolvers(String raw){
        TreeSet<String> exact=new TreeSet<>();
        if(raw.strip().isEmpty())return java.util.Collections.unmodifiableSet(exact);
        String[] parts=raw.split(",",-1);
        if(parts.length>16)throw new IllegalArgumentException("Expected at most 16 resolver addresses");
        for(String part:parts){
            String ip=publicAddress(part.strip());
            if(ip.isEmpty())throw new IllegalArgumentException("Expected a numeric public resolver address");
            exact.add(ip);
        }
        return java.util.Collections.unmodifiableSet(exact);
    }
    private static JSONObject request(Network network,VpnUploadObservation.Config observer,String path,
                                      boolean create,BooleanSupplier authority)throws Exception{
        if(!authority.getAsBoolean())throw new IllegalStateException("Observer or DNS route changed");
        HttpURLConnection conn=(HttpURLConnection)network.openConnection(observer.uri.resolve(path).toURL(),Proxy.NO_PROXY);
        try{
            conn.setInstanceFollowRedirects(false);conn.setUseCaches(false);
            conn.setConnectTimeout(4000);conn.setReadTimeout(4500);
            conn.setRequestProperty("Authorization","Bearer "+observer.key);
            conn.setRequestProperty("Accept","application/json");
            if(create){
                conn.setRequestMethod("POST");conn.setDoOutput(true);conn.setFixedLengthStreamingMode(0);
                conn.getOutputStream().close();
            }
            if(conn.getResponseCode()!=200)throw new IllegalStateException("DNS observer did not acknowledge the request");
            byte[] raw;
            try(java.io.InputStream input=conn.getInputStream()){raw=input.readNBytes(4097);}
            if(raw.length==0||raw.length>4096||!authority.getAsBoolean())
                throw new IllegalStateException("DNS observer or receipt changed");
            return new JSONObject(new String(raw,StandardCharsets.UTF_8));
        }finally{conn.disconnect();}
    }
    static String publicAddress(String address){
        return VpnEvidencePolicy.observedPublicAddress(address,address.contains(":"));
    }
    static final class Sample{
        final String peer;
        final List<String> resolvers;
        final boolean ipv4QueryObserved,ipv6QueryObserved;
        Sample(String peer, List<String> resolvers,boolean ipv4,boolean ipv6){
            this.peer=peer;this.resolvers=resolvers;this.ipv4QueryObserved=ipv4;this.ipv6QueryObserved=ipv6;
        }
    }
    static Sample observe(Network network,VpnUploadObservation.Config observer,BooleanSupplier authority)throws Exception{
        if(observer.dnsZone.isEmpty())throw new IllegalStateException("Configure the delegated DNS zone");
        JSONObject entry=request(network,observer,PATH,true,authority);
        String mark=entry.optString("challenge",""),name=entry.optString("name","");
        String peer=publicAddress(entry.optString("observed_peer",""));
        if(!CONTRACT.equals(entry.optString("contract"))||!mark.matches("[a-f0-9]{32}")||
            !name.equals(mark+"."+observer.dnsZone)||peer.isEmpty()||!authority.getAsBoolean())
            throw new IllegalStateException("DNS challenge did not match the authorized zone");
        // The authoritative observer returns NODATA. DNS lookup success is
        // not evidence here; the separate authenticated receiver is.
        CountDownLatch finished=new CountDownLatch(1);
        CancellationSignal cancel=new CancellationSignal();
        try{
            DnsResolver.getInstance().query(network,name+".",
                DnsResolver.FLAG_NO_CACHE_LOOKUP|DnsResolver.FLAG_NO_CACHE_STORE,
                Runnable::run,cancel,new DnsResolver.Callback<List<InetAddress>>(){
                    @Override public void onAnswer(List<InetAddress> answer,int rcode){finished.countDown();}
                    @Override public void onError(DnsResolver.DnsException error){finished.countDown();}
                });
            finished.await(7,TimeUnit.SECONDS);
        }finally{cancel.cancel();}
        if(!authority.getAsBoolean())throw new IllegalStateException("DNS route changed");
        // Query completion can precede one family or a resolver retry.
        // Wait briefly for the authenticated observer to collect both.
        Thread.sleep(800L);
        JSONObject result=request(network,observer,PATH+"/"+mark,false,authority);
        if(!CONTRACT.equals(result.optString("contract"))||!mark.equals(result.optString("challenge"))||
            !peer.equals(publicAddress(result.optString("observed_peer","")))||!result.optBoolean("untruncated"))
            throw new IllegalStateException("DNS evidence did not match the original challenge");
        JSONArray observed=result.getJSONArray("observations");
        if(observed.length()<1||observed.length()>8)
            throw new IllegalStateException("No resolver reached the configured authoritative zone");
        TreeSet<String> addresses=new TreeSet<>();
        boolean ipv4=false,ipv6=false;
        for(int i=0;i<observed.length();i++){
            JSONObject row=observed.getJSONObject(i);
            String address=publicAddress(row.optString("resolver",""));
            if(address.isEmpty()||!addresses.add(address))throw new IllegalStateException("Invalid resolver evidence");
            JSONArray types=row.getJSONArray("types");
            if(types.length()<1||types.length()>2)throw new IllegalStateException("Invalid observed DNS types");
            for(int j=0;j<types.length();j++){
                Object value=types.opt(j);
                if(!(value instanceof Integer))throw new IllegalStateException("Invalid DNS type");
                int kind=(Integer)value;
                if(kind==1)ipv4=true;else if(kind==28)ipv6=true;else throw new IllegalStateException("Invalid DNS type");
            }
        }
        return new Sample(peer,new ArrayList<>(addresses),ipv4,ipv6);
    }
}
