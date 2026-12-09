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
        wakeNeverPreemptsVoice();
        ownerCanStopAudioWithoutLosingAReply();
        playbackTerminalEventsAreSingleUse();
        System.out.println("VoiceTransportPolicy: "+assertions+" assertions passed");
    }
    private static void wakeNeverPreemptsVoice(){
        for(String busy:new String[]{"speaking","listening","processing","fallback","native_generating","awaiting_device","unknown"})
            require(!VoiceTransportPolicy.wakeMayStart(busy,true,false),"wake must not preempt "+busy);
        require(!VoiceTransportPolicy.wakeMayStart("answered",false,false),"unacknowledged answer retained");
        for(String idle:new String[]{"ready","acknowledged","failed","answered","ambient_retry","interrupted","permission_required"}){
            require(VoiceTransportPolicy.wakeMayStart(idle,true,false),"wake can rearm after "+idle);
            require(!VoiceTransportPolicy.wakeMayStart(idle,true,true),"admitted work always outranks wake in "+idle);
        }
    }
    private static void ownerCanStopAudioWithoutLosingAReply(){
        require(VoiceTransportPolicy.explicitAudioInterruptible("speaking",false,false,false),"foreground speaker can be stopped");
        require(VoiceTransportPolicy.explicitAudioInterruptible("initializing",false,true,false),"queued foreground speech can be cancelled");
        require(!VoiceTransportPolicy.explicitAudioInterruptible("listening",true,false,false),"wake microphone uses separate pause");
        require(!VoiceTransportPolicy.explicitAudioInterruptible("answered",false,true,false),"retain completed unacknowledged answer");
        require(!VoiceTransportPolicy.explicitAudioInterruptible("processing",false,false,true),"never cancel protected request through audio control");
        require(VoiceTransportPolicy.speakerPlaying("speaking",true,false),"current started playback is active");
        require(!VoiceTransportPolicy.speakerPlaying("failed",true,false),"old speaker start is evidence, not current playback");
        require(!VoiceTransportPolicy.speakerPlaying("speaking",true,true),"completed playback is not active");
    }
    private static void playbackTerminalEventsAreSingleUse(){
        VoiceTransportPolicy.Playback speech=new VoiceTransportPolicy.Playback();
        var done=VoiceTransportPolicy.Playback.Event.DONE;
        var stop=VoiceTransportPolicy.Playback.Event.STOP;
        var error=VoiceTransportPolicy.Playback.Event.ERROR;
        String first=speech.admit();
        require(speech.started(first),"confirm first utterance");
        require(!speech.started(first),"duplicate start ignored");
        require(speech.finish(first,stop)==VoiceTransportPolicy.Playback.End.STOPPED,"engine stop is terminal immediately");
        require(speech.finish(first,done)==VoiceTransportPolicy.Playback.End.STALE,"done after stop cannot open microphone");
        String second=speech.admit();
        require(!first.equals(second),"new engine token even if owner repeats the question ID");
        require(speech.finish(first,done)==VoiceTransportPolicy.Playback.End.STALE,"late first result cannot complete second utterance");
        require(speech.finish(second,done)==VoiceTransportPolicy.Playback.End.UNCONFIRMED,"done without start cannot open mic");
        String third=speech.admit();
        require(speech.started(third),"fresh start accepted after failure");
        require(speech.finish(third,done)==VoiceTransportPolicy.Playback.End.COMPLETED,"started playback can open mic once");
        require(speech.finish(third,done)==VoiceTransportPolicy.Playback.End.STALE,"duplicate done ignored");
        String fourth=speech.admit();
        require(speech.finish(fourth,error)==VoiceTransportPolicy.Playback.End.FAILED,"engine error releases exchange");
        String fifth=speech.admit();
        speech.invalidate();
        require(!speech.started(fifth),"owner interruption or timeout invalidates pending start");
        require(speech.finish(fifth,done)==VoiceTransportPolicy.Playback.End.STALE,"owner interruption or timeout invalidates completion");
    }
}
