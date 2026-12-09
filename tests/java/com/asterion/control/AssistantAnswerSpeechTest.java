package com.asterion.control;

public final class AssistantAnswerSpeechTest {
    private static void require(boolean passed,String check){if(!passed)throw new AssertionError(check);}
    public static void main(String[] args){
        AssistantAnswerSpeech control=new AssistantAnswerSpeech();
        Object chat1=new Object(),chat2=new Object(),answer1=new Object(),answer2=new Object();
        String a=control.begin(chat1,answer1,3);
        require(control.active()&&control.isFor(chat1,answer1),"same answer offers an interrupt, not a second start");
        require(!control.isFor(chat1,answer2)&&!control.isFor(chat2,answer1),"scope is exact");
        require(control.belongsTo(chat1,3)&&!control.belongsTo(chat1,4)&&!control.belongsTo(chat2,3),"revision and navigation revoke ownership");
        control.stop();
        require(!control.active()&&!control.started(a),"switch, background or stop cannot be undone by stale start");
        String b=control.begin(chat1,answer1,3);
        require(!a.equals(b),"same answer retry has new provider identity");
        require(control.finish(a,VoiceTransportPolicy.Playback.Event.DONE)==VoiceTransportPolicy.Playback.End.STALE&&control.current(b),"old completion cannot stop the replacement");
        require(control.finish(b,VoiceTransportPolicy.Playback.Event.DONE)==VoiceTransportPolicy.Playback.End.UNCONFIRMED&&!control.active(),"done without start is not a successful readback");
        String c=control.begin(chat1,answer2,3);
        require(control.started(c),"exact provider playback observed");
        require(control.finish(c,VoiceTransportPolicy.Playback.Event.STOP)==VoiceTransportPolicy.Playback.End.STOPPED&&!control.active(),"provider stops are terminal");
    }
}
