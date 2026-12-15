package com.asterion.control;

import android.app.Activity;
import android.app.AlertDialog;
import android.content.Intent;
import android.os.Build;
import android.os.Handler;
import android.os.Looper;
import android.speech.RecognitionSupport;
import android.speech.RecognitionSupportCallback;
import android.speech.RecognizerIntent;
import android.speech.SpeechRecognizer;
import android.speech.tts.TextToSpeech;
import android.speech.tts.Voice;
import android.widget.TextView;
import java.util.List;
import java.util.Set;

/** Query actual installed-pack reports without opening the microphone,
 * requesting a download or synthesizing any content. */
final class VoicePackReadiness {
    private final Activity owner;
    private final String locale;
    private final Handler ui=new Handler(Looper.getMainLooper());
    private TextToSpeech tts;
    private SpeechRecognizer recognizer;
    private AlertDialog dialog;
    private TextView details;
    private boolean closed;
    private String recognition="Checking Android on-device speech service…";
    private String synthesis="Checking Android text-to-speech inventory…";
    private VoicePackReadiness(Activity owner){
        this.owner=owner;locale=VoiceLanguageSettings.locale(owner);
    }
    static void show(Activity owner){
        if(VoiceDialogueService.active!=null){
            new AlertDialog.Builder(owner).setTitle("Offline speech readiness")
                .setMessage("Stop the active voice session before checking the separate engine inventory.")
                .setPositiveButton("Close",null).show();return;
        }
        new VoicePackReadiness(owner).open();
    }
    private void refresh(){
        if(closed)return;
        details.setText("Locale: "+VoiceLanguageSettings.display(locale)+"\n\nRecognition\n"+recognition+
            "\n\nSpeech playback\n"+synthesis+
            "\n\nNetwork-capable Android speech: "+(VoiceDialogueService.systemSpeechAllowed(owner)?"explicitly allowed":"not authorized")+
            "\n\nThis checks Android speech packs, not Asterion’s native voice. Installed-pack reports are readiness evidence, not proof of correct transcription or audible output. Use the actual speaker/microphone test next.");
    }
    private static boolean contains(List<String> values,String locale){
        if(values!=null)for(String tag:values)if(locale.equalsIgnoreCase(tag))return true;
        return false;
    }
    private void open(){
        details=DesignSystem.text(owner,"",14,DesignSystem.TEXT,false);
        details.setPadding(DesignSystem.dp(owner,20),DesignSystem.dp(owner,12),DesignSystem.dp(owner,20),DesignSystem.dp(owner,12));
        android.widget.ScrollView scroll=new android.widget.ScrollView(owner);scroll.addView(details);
        dialog=new AlertDialog.Builder(owner).setTitle("Offline speech readiness")
            .setView(scroll).setPositiveButton("Close",null).create();
        dialog.setOnDismissListener(d->close());dialog.show();refresh();
        try{
            tts=new TextToSpeech(owner.getApplicationContext(),status->ui.post(()->inspectVoices(status)));
        }catch(RuntimeException unavailable){synthesis="Engine initialization unavailable";refresh();}
        try{
            if(Build.VERSION.SDK_INT<31||!SpeechRecognizer.isOnDeviceRecognitionAvailable(owner)){
                recognition="No on-device Android recognizer reported";
            }else if(Build.VERSION.SDK_INT<33){
                recognition="On-device engine present; this Android version cannot query locale pack readiness. Test actual recognition.";
            }else{
                recognizer=SpeechRecognizer.createOnDeviceSpeechRecognizer(owner);
                Intent request=new Intent(RecognizerIntent.ACTION_RECOGNIZE_SPEECH)
                    .putExtra(RecognizerIntent.EXTRA_LANGUAGE_MODEL,RecognizerIntent.LANGUAGE_MODEL_FREE_FORM)
                    .putExtra(RecognizerIntent.EXTRA_LANGUAGE,locale)
                    .putExtra(RecognizerIntent.EXTRA_PREFER_OFFLINE,true);
                recognizer.checkRecognitionSupport(request,owner.getMainExecutor(),new RecognitionSupportCallback(){
                    @Override public void onSupportResult(RecognitionSupport support){
                        // The dialog can stay open after the query times out or is retired.
                        if(closed||recognizer==null)return;
                        try{
                            if(support==null)recognition="Locale-pack query unavailable; readiness unknown";
                            else if(contains(support.getInstalledOnDeviceLanguages(),locale))
                                recognition="Exact locale reported installed for on-device recognition";
                            else if(contains(support.getPendingOnDeviceLanguages(),locale))
                                recognition="Exact locale pack pending; not ready";
                            else if(contains(support.getSupportedOnDeviceLanguages(),locale))
                                recognition="Exact locale supported, not reported installed";
                            else recognition="Exact locale not reported as installed or supported offline";
                        }catch(RuntimeException unavailable){
                            recognition="Locale-pack query unavailable; readiness unknown";
                        }finally{releaseRecognizer();refresh();}
                    }
                    @Override public void onError(int code){
                        if(closed||recognizer==null)return;
                        recognition="Locale-pack query unavailable (Android error "+code+"). No readiness assumed.";
                        releaseRecognizer();refresh();
                    }
                });
            }
        }catch(RuntimeException unavailable){
            recognition="Locale-pack query unavailable: "+unavailable.getClass().getSimpleName();
            releaseRecognizer();
        }
        refresh();
        ui.postDelayed(()->{
            if(closed)return;
            if(recognizer!=null){recognition="Locale-pack query timed out; readiness unknown";releaseRecognizer();}
            if(tts!=null){synthesis="Voice inventory query timed out; readiness unknown";releaseTts();}
            refresh();
        },8000);
    }
    private void inspectVoices(int status){
        if(closed||tts==null)return;
        try{
            if(status!=TextToSpeech.SUCCESS){synthesis="Android TTS engine initialization failed";return;}
            Set<Voice> voices=tts.getVoices();
            int installed=0,network=0,pending=0,unnamed=0;
            if(voices!=null)for(Voice voice:voices){
                if(voice==null||voice.getLocale()==null||!locale.equalsIgnoreCase(voice.getLocale().toLanguageTag()))continue;
                if(!VoiceTransportPolicy.hasVoiceId(voice.getName()))unnamed++;
                else if(voice.getFeatures()!=null&&voice.getFeatures().contains(TextToSpeech.Engine.KEY_FEATURE_NOT_INSTALLED))pending++;
                else if(voice.isNetworkConnectionRequired())network++;
                else installed++;
            }
            synthesis=installed+" installed exact-locale offline voices; "+network+" network voices; "+pending+" not installed.";
            if(unnamed>0)synthesis+=" Excluded entries without a usable voice ID: "+unnamed+".";
            if(voices==null)synthesis="Engine did not report a voice inventory; readiness unknown.";
        }catch(RuntimeException failure){synthesis="Voice inventory unavailable";}
        finally{releaseTts();refresh();}
    }
    private void releaseRecognizer(){
        SpeechRecognizer value=recognizer;recognizer=null;
        if(value!=null)try{value.destroy();}catch(RuntimeException ignored){}
    }
    private void releaseTts(){
        TextToSpeech value=tts;tts=null;
        if(value!=null)try{value.shutdown();}catch(RuntimeException ignored){}
    }
    private void close(){
        closed=true;ui.removeCallbacksAndMessages(null);releaseRecognizer();releaseTts();
    }
}
