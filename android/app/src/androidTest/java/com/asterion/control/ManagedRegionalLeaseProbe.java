package com.asterion.control;

import org.json.JSONArray;
import org.json.JSONObject;

/** Fixture only. No enrollment, sockets, live VPN, or device configuration. */
final class ManagedRegionalLeaseProbe {
    private static void require(boolean good,String label){if(!good)throw new AssertionError(label);}
    static void verify()throws Exception{
        long now=200000L;
        String publicKey="AQAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA=";
        String peer="AgAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA=";
        ManagedRegionalProvisioner.Pending pending=new ManagedRegionalProvisioner.Pending(
            "c".repeat(32),publicKey,"local-test-only", "original", "pair");
        JSONObject row=new JSONObject().put("attempt_id",pending.id()).put("public_key",publicKey)
            .put("country","JP").put("peer_public_key",peer).put("endpoint","8.8.8.8:51820")
            .put("client_ipv4","10.84.0.2/32").put("client_ipv6","fd00:ab::2/128")
            .put("dns",new JSONArray().put("1.1.1.1")).put("expires_at_ms",now+180000L);
        ManagedRegionalProvisioner.Lease lease=ManagedRegionalProvisioner.parseLease(row,pending,"FR",now);
        require(lease.configuration().contains("PrivateKey = local-test-only"),"private key is provided by phone");
        require(lease.configuration().contains("AllowedIPs = 0.0.0.0/0, ::/0"),"fixed dual-stack scope");
        require(!lease.toString().contains("local-test-only")&&!pending.toString().contains("local-test-only"),"no private key in debug text");
        for(String bad:new String[]{"country","attempt_id","endpoint","client_ipv6","expires_at_ms","dns","extra"}){
            JSONObject changed=new JSONObject(row.toString());
            switch(bad){
                case "country"->changed.put(bad,"FR");
                case "attempt_id"->changed.put(bad,"e".repeat(32));
                case "endpoint"->changed.put(bad,"192.168.3.2:53");
                case "client_ipv6"->changed.put(bad,"2001:4860::1/128");
                case "expires_at_ms"->changed.put(bad,now+1L);
                case "dns"->changed.put(bad,new JSONArray().put("127.0.0.1"));
                default->changed.put(bad,"arbitrary config");
            }
            try{ManagedRegionalProvisioner.parseLease(changed,pending,"FR",now);throw new AssertionError("accepted "+bad);}
            catch(ManagedRegionalProvisioner.Rejected expected){}
        }
    }
}
