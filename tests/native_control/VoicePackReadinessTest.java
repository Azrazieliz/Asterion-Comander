package com.asterion.control;

import android.app.Activity;
import android.app.AlertDialog;
import android.os.Handler;
import android.speech.RecognitionSupport;
import android.speech.SpeechRecognizer;
import android.speech.tts.TextToSpeech;
import android.speech.tts.Voice;
import android.widget.TextView;
import java.util.Locale;
import java.util.Set;

/** Real dialog control flow; callbacks and displayed text only, no speech engine. */
public final class VoicePackReadinessTest {
    private static void require(boolean value,String reason){if(!value)throw new AssertionError(reason);}
    private static void verify(String expected){
        require(TextView.report.contains(expected)&&!TextView.report.contains("private host detail"),
            "Incorrect terminal evidence: "+TextView.report);
        require(SpeechRecognizer.destroys==1&&TextToSpeech.shutdowns==1,"Expected both queries released exactly once");
    }
    public static void main(String[] args){
        String mode=args[0];
        if(mode.equals("active_session")){
            VoiceDialogueService.active=new Object();
            VoicePackReadiness.show(new Activity());
            require(Handler.queued==null&&Handler.timer==null&&SpeechRecognizer.callback==null,
                "Inventory started while a voice session was already active");
            return;
        }
        String playback="1 installed exact-locale offline voices; 0 network voices; 0 not installed.";
        if(mode.startsWith("voices_")){
            var remote=new Voice(Locale.US,true,false);
            var missing=new Voice(Locale.US,true,true);
            var otherAccent=new Voice(Locale.UK,false,false);
            switch(mode){
                case "voices_invalid_only":
                    TextToSpeech.inventory=Set.of(new Voice(Locale.US,false,false,null),
                        new Voice(Locale.US,false,false,""),new Voice(Locale.US,false,false," \t\u3000"));
                    playback="0 installed exact-locale offline voices; 0 network voices; 0 not installed.";break;
                case "voices_valid_and_invalid":
                    TextToSpeech.inventory=Set.of(new Voice(Locale.US,false,false),new Voice(Locale.US,false,false,null),
                        new Voice(Locale.US,true,false,""),new Voice(Locale.US,false,true," "),otherAccent);
                    break;
                case "voices_mixed":
                    TextToSpeech.inventory=Set.of(new Voice(Locale.US,false,false),remote,missing,otherAccent);
                    playback="1 installed exact-locale offline voices; 1 network voices; 1 not installed.";break;
                case "voices_remote":
                    TextToSpeech.inventory=Set.of(remote,otherAccent);
                    playback="0 installed exact-locale offline voices; 1 network voices; 0 not installed.";break;
                case "voices_empty":
                    TextToSpeech.inventory=Set.of();
                    playback="0 installed exact-locale offline voices; 0 network voices; 0 not installed.";break;
                case "voices_unknown":
                    TextToSpeech.inventory=null;
                    playback="Engine did not report a voice inventory; readiness unknown.";break;
                default:throw new AssertionError("Unexpected inventory fixture");
            }
            mode="installed"; // Hold recognition constant across independent playback inventories.
        }
        SpeechRecognizer.reject=mode.equals("rejected");
        SpeechRecognizer.reenter=mode.equals("reentrant");
        VoicePackReadiness.show(new Activity());
        var callback=SpeechRecognizer.callback;
        var tts=Handler.queued;
        require(callback!=null&&tts!=null,"Missing inventory query");
        if(mode.equals("dismissed")){
            String before=TextView.report;
            AlertDialog.dismiss.run();tts.run();
            callback.onSupportResult(new RecognitionSupport("installed"));callback.onError(41);
            require(before.equals(TextView.report)&&Handler.timer==null,"Closed inventory changed");
            verify("Checking Android on-device speech service");return;
        }
        boolean ttsTimeout=mode.equals("tts_timeout");
        if(!ttsTimeout)tts.run();
        String expected;
        switch(mode){
            case "error":callback.onError(17);expected="Android error 17";break;
            case "timeout":Handler.timer.run();expected="Locale-pack query timed out";break;
            case "rejected":expected="Locale-pack query unavailable";break;
            case "null":case "throws":
                callback.onSupportResult(mode.equals("null")?null:new RecognitionSupport(mode));
                expected="Locale-pack query unavailable";break;
            default:
                callback.onSupportResult(new RecognitionSupport(ttsTimeout||SpeechRecognizer.reenter?"installed":mode));
                expected=switch(mode){
                    case "installed","tts_timeout","reentrant"->"Exact locale reported installed";
                    case "pending"->"Exact locale pack pending";
                    case "supported"->"Exact locale supported, not reported installed";
                    case "other_locale"->"Exact locale not reported as installed or supported offline";
                    default->throw new AssertionError("Unexpected fixture");
                };
        }
        if(!mode.equals("timeout"))Handler.timer.run();
        if(ttsTimeout)tts.run();
        verify(expected);
        if(args[0].startsWith("voices_")&&args[0].contains("invalid"))
            require(TextView.report.contains("Excluded entries without a usable voice ID: 3."),
                "Excluded voices were not distinguished from absent packs");
        require(TextView.report.contains(ttsTimeout?"Voice inventory query timed out":playback)
            &&TextView.report.contains("Android speech packs, not Asterion")
            &&TextView.report.contains("not proof of correct transcription or audible output"),
            "Incorrect playback readiness or misplaced evidence: "+TextView.report);
        String before=TextView.report;
        int reads=RecognitionSupport.reads;
        if(mode.equals("installed")){
            callback.onError(98);
            require(before.equals(TextView.report),"Late error replaced a successful inventory");
        }
        callback.onSupportResult(new RecognitionSupport("installed"));
        require(before.equals(TextView.report),"Late inventory replaced settled support: "+TextView.report);
        require(reads==RecognitionSupport.reads,"Settled query reopened the provider payload");
        callback.onError(98);
        require(before.equals(TextView.report),"Late error replaced terminal evidence");
        AlertDialog.dismiss.run();verify(expected);
    }
}
