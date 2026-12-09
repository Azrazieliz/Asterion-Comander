package com.asterion.control;

import android.net.Network;
import android.os.SystemClock;
import org.json.JSONObject;
import java.io.InputStream;
import java.io.OutputStream;
import java.net.HttpURLConnection;
import java.net.Proxy;
import java.net.URI;
import java.net.URL;
import java.nio.charset.StandardCharsets;
import java.security.MessageDigest;
import java.security.SecureRandom;
import java.util.Arrays;
import java.util.concurrent.TimeUnit;

/** Exact acknowledged uplink to an owner-selected independent HTTPS receiver.
 * No private content, pairing credential, or WireGuard configuration is sent. */
final class VpnUploadObservation {
    private static final String CONTRACT="asterion_vpn_upload_v1";
    private static final String PATH="/vpn-upload/v1";
    private static final java.util.concurrent.ScheduledExecutorService DEADLINES=
        java.util.concurrent.Executors.newSingleThreadScheduledExecutor(r->{
            Thread t=new Thread(r,"vpn-upload-deadline");t.setDaemon(true);return t;
        });
    static final int BYTES=4*1024*1024;
    static final int SAMPLES=3;
    static final long WINDOW_NS=30_000_000_000L;
    static final long WINDOW_LIMIT=512L*1024*1024;
    private VpnUploadObservation(){}

    static URI endpoint(String supplied){
        URI uri=URI.create(supplied);
        if(supplied.length()>300||!"https".equals(uri.getScheme())||uri.getHost()==null||
           !uri.getHost().contains(".")||uri.getRawUserInfo()!=null||uri.getRawQuery()!=null||
           uri.getRawFragment()!=null||!PATH.equals(uri.getRawPath())||uri.getPort()==0||uri.getPort()>65535)
            throw new IllegalArgumentException("Use an HTTPS observer URL ending in "+PATH);
        return uri;
    }
    static void validateKey(String secret){
        if(!secret.matches("[A-Za-z0-9_-]{43,86}"))
            throw new IllegalArgumentException("Enter the separate observer key");
    }
    static final class Config {
        final URI uri;
        final String key,revision,dnsZone;
        final java.util.Set<String> expectedResolvers;
        Config(String uri,String key,String revision,String dnsZone,String expectedResolvers){
            this.uri=endpoint(uri);validateKey(key);this.key=key;this.revision=revision;
            this.dnsZone=VpnDnsObservation.zone(dnsZone);
            this.expectedResolvers=VpnDnsObservation.expectedResolvers(expectedResolvers);
        }
    }
    static final class Sample{
        final double mbps;
        final String peer;
        final long acknowledgedBytes,elapsedNs;
        final int acceptedSamples;
        final boolean complete;
        Sample(double mbps,String peer){this(mbps,peer,BYTES,0L,1,true);}
        Sample(double mbps,String peer,long acknowledgedBytes,long elapsedNs,int acceptedSamples,boolean complete){
            this.mbps=mbps;this.peer=peer;this.acknowledgedBytes=acknowledgedBytes;
            this.elapsedNs=elapsedNs;this.acceptedSamples=acceptedSamples;this.complete=complete;
        }
    }

    private static String hex(byte[] bytes){
        StringBuilder out=new StringBuilder(bytes.length*2);
        for(byte b:bytes)out.append(Character.forDigit((b&255)>>>4,16)).append(Character.forDigit(b&15,16));
        return out.toString();
    }
    static String verifiedPeer(JSONObject receipt,String nonce,String sha){
        Object size=receipt.opt("received_bytes");
        if(!CONTRACT.equals(receipt.optString("contract"))||!nonce.equals(receipt.optString("sample"))||
            !(size instanceof Integer||size instanceof Long)||((Number)size).longValue()!=BYTES||
            !MessageDigest.isEqual(sha.getBytes(StandardCharsets.US_ASCII),
                receipt.optString("sha256").getBytes(StandardCharsets.US_ASCII)))return "";
        String peer=receipt.optString("observed_peer","");
        return VpnEvidencePolicy.observedPublicAddress(peer,peer.contains(":"));
    }
    private static Sample upload(Network network,Config config,byte[] body,SecureRandom random,
                                 java.util.function.BooleanSupplier authority)throws Exception{
        random.nextBytes(body);
        byte[] nonceBytes=new byte[16];random.nextBytes(nonceBytes);
        String nonce=hex(nonceBytes),digest=hex(MessageDigest.getInstance("SHA-256").digest(body));
        URL endpoint=config.uri.toURL();
        HttpURLConnection conn=(HttpURLConnection)network.openConnection(endpoint,Proxy.NO_PROXY);
        try{
            conn.setInstanceFollowRedirects(false);conn.setUseCaches(false);
            conn.setConnectTimeout(5000);conn.setReadTimeout(6000);
            conn.setRequestMethod("POST");conn.setDoOutput(true);
            conn.setFixedLengthStreamingMode(BYTES);
            conn.setRequestProperty("Authorization","Bearer "+config.key);
            conn.setRequestProperty("Content-Type","application/octet-stream");
            conn.setRequestProperty("Accept","application/json");
            conn.setRequestProperty("Accept-Encoding","identity");
            conn.setRequestProperty("X-Asterion-Sample",nonce);
            if(!authority.getAsBoolean())throw new IllegalStateException("Observer or VPN route changed");
            java.util.concurrent.ScheduledFuture<?> deadline=DEADLINES.schedule(conn::disconnect,20,TimeUnit.SECONDS);
            long start=SystemClock.elapsedRealtimeNanos();
            try{
                try(OutputStream output=conn.getOutputStream()){output.write(body);}
                if(conn.getResponseCode()!=200)throw new IllegalStateException("Observer rejected upload");
                byte[] raw;
                try(InputStream input=conn.getInputStream()){raw=input.readNBytes(2049);}
                long elapsed=SystemClock.elapsedRealtimeNanos()-start;
                if(raw.length==0||raw.length>2048||elapsed<=0||elapsed>20_000_000_000L)
                    throw new IllegalStateException("Upload observation exceeded its budget");
                String peer=verifiedPeer(new JSONObject(new String(raw,StandardCharsets.UTF_8)),nonce,digest);
                if(peer.isEmpty())throw new IllegalStateException("Observer did not confirm the exact upload");
                return new Sample(BYTES*8000.0/elapsed,peer);
            }finally{deadline.cancel(false);}
        }finally{conn.disconnect();}
    }
    static Sample median(Network network,Config config,java.util.function.BooleanSupplier authority)throws Exception{
        SecureRandom random=new SecureRandom();
        byte[] body=new byte[BYTES];
        double[] speeds=new double[SAMPLES];
        String peer="";
        try{
            for(int i=0;i<SAMPLES;i++){
                Sample sample=upload(network,config,body,random,authority);
                if(i>0&&!peer.equals(sample.peer))throw new IllegalStateException("Observer saw the egress change");
                peer=sample.peer;speeds[i]=sample.mbps;
            }
        }finally{Arrays.fill(body,(byte)0);}
        Arrays.sort(speeds);
        return new Sample(speeds[SAMPLES/2],peer,(long)BYTES*SAMPLES,0L,SAMPLES,true);
    }

    static Sample sustained(Network network,Config config,java.util.function.BooleanSupplier authority)throws Exception{
        SecureRandom random=new SecureRandom();
        byte[] body=new byte[BYTES];
        long start=SystemClock.elapsedRealtimeNanos(),accepted=0,lastAck=0;
        int completed=0;
        String peer="";
        try{
            while(accepted<WINDOW_LIMIT&&SystemClock.elapsedRealtimeNanos()-start<WINDOW_NS){
                Sample received=upload(network,config,body,random,authority);
                if(!peer.isEmpty()&&!peer.equals(received.peer))throw new IllegalStateException("Observer saw the egress change");
                peer=received.peer;
                long elapsed=SystemClock.elapsedRealtimeNanos()-start;
                if(!VpnEvidencePolicy.sampleFitsWindow(elapsed,WINDOW_NS))break;
                accepted+=BYTES;completed++;lastAck=elapsed;
            }
        }finally{Arrays.fill(body,(byte)0);}
        long elapsed=SystemClock.elapsedRealtimeNanos()-start;
        if(completed==0||elapsed<=0)throw new IllegalStateException("No upload chunk was acknowledged within the measurement window");
        boolean complete=VpnEvidencePolicy.completeWindow(accepted,elapsed,WINDOW_NS,WINDOW_LIMIT,completed,true)&&
            lastAck>=WINDOW_NS-6_000_000_000L;
        return new Sample(accepted*8000.0/elapsed,peer,accepted,elapsed,completed,complete);
    }
}
