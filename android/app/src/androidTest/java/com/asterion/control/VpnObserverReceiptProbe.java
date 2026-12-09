package com.asterion.control;

import org.json.JSONObject;

/** Isolated receipt fixture. Never opens a network, VPN, or device profile. */
final class VpnObserverReceiptProbe {
    private static void require(boolean value,String name){
        if(!value)throw new AssertionError(name);
    }
    static void verify()throws Exception{
        verifyFamilyTraceFraming();
        String nonce="a".repeat(32),digest="b".repeat(64);
        JSONObject valid=new JSONObject().put("contract","asterion_vpn_upload_v1")
            .put("sample",nonce).put("received_bytes",VpnUploadObservation.BYTES)
            .put("sha256",digest).put("observed_peer","1.1.1.1");
        require("1.1.1.1".equals(VpnUploadObservation.verifiedPeer(valid,nonce,digest)),"exact upload receipt");
        require(VpnUploadObservation.verifiedPeer(valid,"c".repeat(32),digest).isEmpty(),"old challenge rejected");
        require(VpnUploadObservation.verifiedPeer(valid,nonce,"c".repeat(64)).isEmpty(),"wrong bytes rejected");
        JSONObject stringLength=new JSONObject(valid.toString()).put("received_bytes",String.valueOf(VpnUploadObservation.BYTES));
        require(VpnUploadObservation.verifiedPeer(stringLength,nonce,digest).isEmpty(),"coerced count not accepted");
        JSONObject privateAddr=new JSONObject(valid.toString()).put("observed_peer","192.168.1.2");
        require(VpnUploadObservation.verifiedPeer(privateAddr,nonce,digest).isEmpty(),"LAN cannot act as public egress");
        require("probe.example.org".equals(VpnDnsObservation.zone("Probe.Example.Org.")),"exact DNS zone canonicalized");
        require(VpnDnsObservation.expectedResolvers("1.1.1.1, 2001:4860:4860::8888").size()==2,"distinct allowed resolvers");
        try{
            VpnDnsObservation.expectedResolvers("1.1.1.1,192.168.0.2");
            throw new AssertionError("Private resolver egress accepted");
        }catch(IllegalArgumentException expected){}
        try{
            VpnUploadObservation.endpoint("https://receiver.example/vpn-upload/v1?redirect=x");
            throw new AssertionError("Query-bearing observer URL accepted");
        }catch(IllegalArgumentException expected){}
    }
    private static String trace(String response)throws Exception{
        return VpnFamilyTrace.readResponse(new java.io.ByteArrayInputStream(
            response.getBytes(java.nio.charset.StandardCharsets.US_ASCII)));
    }
    private static void verifyFamilyTraceFraming()throws Exception{
        String status="HTTP/1.1 200 OK\r\n";
        String payload="ip=1.1.1.1\nloc=JP\n";
        String fixed=status+"Content-Length: "+payload.length()+"\r\n\r\n"+payload;
        require(payload.equals(trace(fixed)),"known-length trace");
        String chunks=status+"Transfer-Encoding: chunked\r\n\r\n"+
            Integer.toHexString(payload.length())+"\r\n"+payload+"\r\n0\r\n\r\n";
        require(payload.equals(trace(chunks)),"chunked trace");
        require("JP".equals(VpnEvidencePolicy.traceObservation(trace(chunks))[1]),"chunked body reaches country parser");
        require(VpnEvidencePolicy.traceObservation("ip=1.1.1.1\nloc=XX\n")[1].isEmpty(),"unknown country not accepted");
        for(String invalid:new String[]{
            "HTTP/1.1 302 Found\r\nLocation: https://unrelated.example/\r\n\r\n",
            status+"Content-Length: 8192\r\n\r\n",
            status+"Content-Length: 20\r\nTransfer-Encoding: chunked\r\n\r\n"+payload,
            status+"Content-Length: 128\r\n\r\n"+payload,
            status+"Transfer-Encoding: chunked\r\n\r\n1001\r\n",
            status+"Content-Encoding: gzip\r\n\r\n"+payload
        })try{trace(invalid);throw new AssertionError("Invalid trace framing accepted");}
        catch(java.io.IOException expected){}
    }

}
