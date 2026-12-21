package com.asterion.control;
public final class TorProofPolicyTest {
    private static void check(boolean value){if(!value)throw new AssertionError();}
    public static void main(String[] args){
        check(TorProofPolicy.isTor(true,"192.0.2.1"));
        check(TorProofPolicy.isTor(true,"2001:db8::1"));
        check(!TorProofPolicy.isTor(false,"192.0.2.1"));
        check(!TorProofPolicy.isTor(true,"example.com"));
        check(!TorProofPolicy.isTor(true,"999.1.1.1"));
        check(!TorProofPolicy.isTor(true,""));
        check(!TorProofPolicy.isTor(true,"2001:db8::bad%wlan0"));
        check(TorProofPolicy.allowRequest(false,true,false,false,"GET",true));
        check(!TorProofPolicy.allowRequest(false,false,false,false,"GET",true));
        check(TorProofPolicy.allowRequest(false,false,true,true,"GET",true));
        check(!TorProofPolicy.allowRequest(false,true,true,false,"GET",true));
        check(!TorProofPolicy.allowRequest(true,true,true,true,"GET",true));
        check(!TorProofPolicy.allowRequest(false,true,false,false,"POST",true));
        check(!TorProofPolicy.allowRequest(false,true,false,false,"GET",false));
        String proof="https://check.torproject.org/api/ip", first="https://first.example/page", second="https://second.example/";
        check(TorProofPolicy.internalProof(proof));
        check(TorProofPolicy.internalProof(proof+"#result"));
        check(!TorProofPolicy.internalProof("https://check.torproject.org/"));
        check(!TorProofPolicy.internalProof("https://other.example/api/ip"));
        check(!TorProofPolicy.reveal(false,true,false,proof,proof,true));
        check(!TorProofPolicy.reveal(false,false,false,first,first,true));
        check(!TorProofPolicy.reveal(false,true,true,first,first,true));
        check(!TorProofPolicy.reveal(false,true,false,first,second,true));
        check(!TorProofPolicy.reveal(true,true,false,first,first,true));
        check(!TorProofPolicy.reveal(false,true,false,first,first,false));
        check(TorProofPolicy.reveal(false,true,false,first,first,true));
        String[] visits={proof,first,second,proof,second};
        check(TorProofPolicy.backOffset(4,i->visits[i],u->u.startsWith("https://"))==-3);
        check(TorProofPolicy.backOffset(1,i->visits[i],u->true)==0);
        check(TorProofPolicy.backOffset(-1,i->visits[i],u->true)==0);
        System.out.println("Tor proof policy passed");
    }
}
