package com.asterion.control;

import android.app.Activity;
import android.app.AlertDialog;
import android.os.Handler;
import android.speech.RecognitionSupport;
import android.speech.SpeechRecognizer;
import android.speech.tts.TextToSpeech;
import android.widget.TextView;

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
        require(TextView.report.contains(ttsTimeout?"Voice inventory query timed out":"1 installed exact-locale offline voices"),
            "One query changed the other's evidence");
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
