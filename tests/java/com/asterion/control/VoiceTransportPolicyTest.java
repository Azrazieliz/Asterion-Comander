package com.asterion.control;

public final class VoiceTransportPolicyTest {
    private static int assertions;
    private static void require(boolean value,String label){
        assertions++;if(!value)throw new AssertionError(label);
    }
    public static void main(String[] args){
        for(boolean allowed:new boolean[]{false,true})for(boolean available:new boolean[]{false,true}){
            require(VoiceTransportPolicy.systemAllowed(allowed,available)==(allowed&&available),"explicit network consent");
            for(boolean offline:new boolean[]{false,true})
                require(VoiceTransportPolicy.canRecognize(offline,allowed,available)==(offline||allowed&&available),"only authorized recognition");
        }
        for(boolean network:new boolean[]{false,true})for(boolean absent:new boolean[]{false,true})
            for(boolean consent:new boolean[]{false,true}){
                require(VoiceTransportPolicy.voiceAllowed("en-GB","en-GB",network,absent,consent)==(!absent&&(!network||consent)),"locale and installed voice");
                require(!VoiceTransportPolicy.voiceAllowed("en-GB","en-US",network,absent,consent),"no silent accent substitution");
            }
        require(!VoiceTransportPolicy.voiceAllowed("ja-JP",null,false,false,true),"unknown voice rejected");
        require(!VoiceTransportPolicy.voiceAllowed(null,"ja-JP",false,false,true),"unknown requested locale rejected");
        for(int mask=0;mask<16;mask++)
            require(VoiceTransportPolicy.canInterrupt((mask&1)!=0,(mask&2)!=0,(mask&4)!=0,(mask&8)!=0)==(mask==0),"audio stop never cancels admitted dispatch");
        System.out.println("VoiceTransportPolicy: "+assertions+" assertions passed");
    }
}
